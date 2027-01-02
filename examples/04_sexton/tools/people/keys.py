"""Writes down which sheets in the tree are the ones last built, so the next
build takes them as they are.

    python3 -B tools/people/keys.py

A builder leaves `target/tungsten/people/built/<family>.json`: of each of its
sheets what it was drawn from and what was drawn (`sheets.py`). Once the
build has put them in the tree, this copies that to `keys/<family>.json`. It is no
builder and no family owns the keys: a lock holds pictures alone, and code that
changes and draws the same changes only these.
"""
import functools
import json
import sys

import sheets
import store

HERE, GAME = sheets.HERE, sheets.GAME
KEYS, BUILT = HERE / 'keys', store.KEPT / 'built'


@functools.cache
def manifest():
    return json.loads((GAME / 'assets' / 'manifest.json').read_text(encoding='utf-8'))


def read(path):
    """A file an entry names, as it is in the tree."""
    return (GAME / 'assets' / path).read_bytes()


def of(family):
    """{sheet: [the key of what it was drawn from, that of what was drawn]} as the tree has them."""
    path = KEYS / f'{family}.json'
    return json.loads(path.read_text(encoding='utf-8')) if path.exists() else {}


def holds(sheet, made, entries=None, read=read):
    """Whether what is in the tree is what was drawn."""
    its = (manifest()['sheets'] if entries is None else entries).get(sheet)
    try:
        return its is not None and sheets.made(its, read) == made
    except FileNotFoundError:
        return False


def stale():
    """What is not as the keys have it, a line each: a sheet the tree has otherwise, and one that would be drawn from something else by now."""
    out, families = [], sorted(p.stem for p in KEYS.glob('*.json'))
    if families:
        store.current()                                                      # names every picture's key, and draws none
        frames = sheets.frames(store.pieces_of())
    for family in families:
        for sheet, (source, made) in of(family).items():
            if not holds(sheet, made):
                out.append(f'{family}: {sheet} in the tree is not what was drawn')
                continue
            names = sheets.names_of(sheet, manifest()['sheets'][sheet])
            if any(n not in frames for n in names) or sheets.drawn_from(sheet, names, frames) != source:
                out.append(f'{family}: {sheet} would be drawn from something else')
    return out


def write(path, keys):
    """A sheet a line, so a change shows which."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text('{\n' + ',\n'.join(f'  {json.dumps(s)}: {json.dumps(keys[s])}' for s in sorted(keys)) + '\n}\n', encoding='utf-8')


def main():
    if not BUILT.exists():
        sys.exit('no family of the people has been built here')
    for path in sorted(BUILT.glob('*.json')):
        keys = json.loads(path.read_text(encoding='utf-8'))
        other = [s for s, (_, made) in keys.items() if not holds(s, made)]
        if other:
            sys.exit(f'{path.stem}: {len(other)} sheets in the tree are not those last built, {other[0]} the first: run `tungsten asset build`')
        new = keys != of(path.stem)
        if new:
            write(KEYS / path.name, keys)
        print(f'{path.stem}: {len(keys)} sheets', 'written' if new else 'as they were')


if __name__ == '__main__':
    main()
