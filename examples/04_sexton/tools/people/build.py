"""Builds one family of the people's art: its sheets, and what the game is told
of them. `tungsten asset build` runs it as

    TUNGSTEN_ASSET_FAMILY=people_cloth python3 -B tools/people/build.py --out <folder>

A piece's sheets on a body are taken from the tree as they are while all their
keys hold (`sheets.py`); otherwise what is not kept of its pictures is drawn, and
they are laid anew. Where each picture stands comes from `places.json`, so a
change of that alone draws nothing. What each sheet was made of is left in
`target/tungsten/people/built/`, for `keys.py` once the build is in the tree.
The bodies' family draws twelve pictures first whatever the keys say
(`twelve.py`): so no build and no check passes where the painter draws otherwise.

With `PEOPLE_FRESH=1` neither the keys nor what is kept is read: every picture is
drawn again, in a folder of its own that is empty at the start and goes at the end.

`people_orders` asks after every piece there is, and what it reads may not change
under it: its family file has all the others to be built first.
"""
import json
import os
import pathlib
import shutil
import sys

HERE = pathlib.Path(__file__).resolve().parent
FAMILY, FRESH = os.environ.get('TUNGSTEN_ASSET_FAMILY', ''), os.environ.get('PEOPLE_FRESH') == '1'
if FRESH:                                                                  # before the store looks where it is
    os.environ['PEOPLE_KEPT'] = str(HERE.parents[1] / 'target' / 'tungsten' / 'people_fresh' / FAMILY)

import bake
import dress
import keys
import library
import names
import places
import png
import sheets
import store
import twelve

WORKERS = 4


# ---- sheets
def taken(frames, groups):
    """{sheet: its entry} of the pieces whose sheets in the tree are all as they would be drawn now: `frames` as `sheets.frames` has them, `groups` a piece's on a body."""
    had, there, out = keys.of(FAMILY), keys.manifest()['sheets'], {}
    named = {s: sheets.names_of(s, there[s]) for s in had if s in there}
    whose = {n: g for g, its in groups.items() for n in its}
    of = {}
    for s, ns in named.items():
        of.setdefault(whose.get(ns[0]), []).append(s)
    for g, its in groups.items():
        mine = of.get(g, ())
        if sorted(n for s in mine for n in named[s]) == sorted(its) and all(sheets.drawn_from(s, named[s], frames) == had[s][0] and keys.holds(s, had[s][1]) for s in mine):
            out |= {s: there[s] for s in mine}
    return out


def draw(which):
    """Draws what is not kept of some `(whose, a piece)`, a body after another; how many that was."""
    whose = {}
    for home, piece in which:
        whose.setdefault('man_lean' if home == 'any' else home, set()).add(piece)
    return sum(int(store.run(body, f'jobs={WORKERS}', 'pieces=' + ','.join(sorted(its))).split()[1]) for body, its in whose.items())


def lay(what):
    """Lays one piece's pictures on one body, writes its sheets and gives their entries."""
    out, folder, its = what
    drawn = {n: store.picture(*job, 'man_lean' if home == 'any' else home) for n, (job, home, _) in its.items()}
    made = {}
    for sheet, named in sheets.split({n: (names.sheets(job, home), drawn[n]['img'].shape[1::-1]) for n, (job, home, _) in its.items()}).items():
        img, nrm, glow, cell = sheets.lay([drawn[n] for n in named])
        recipe, mask = sheets.glowing(img, glow)
        made[sheet] = sheets.entry(sheet, named, folder, cell, [sheets.anchor(drawn[n], *its[n][:2]) for n in named], (recipe, mask))
        for path, picture in zip(sheets.files_of(made[sheet]), (img, nrm, mask)):
            write(out, path, png.write(picture))
    return made


def standing(sheet, entry, frames, where):
    """An entry with what hangs on no texel of it: where each picture stands, and of a body's frames their points."""
    its = [frames[n] for n in sheets.names_of(sheet, entry)]
    at = [where.place(home, job) for job, home, _ in its]
    out = {k: v for k, v in entry.items() if k not in ('place', 'points', 'expect')} | {'place': at[0] if len(set(at)) == 1 else at}
    if its[0][0][0] == 'trunk':
        hung = entry['anchor'] if isinstance(entry['anchor'][0], list) else [entry['anchor']] * len(its)
        spots = [{n: sheets.texels(v, home, sheets.corner(a, home)) for n, v in dress.spots(home, *job[1:]).items()} for (job, home, _), a in zip(its, hung)]
        every = {n: [s.get(n) for s in spots] for n in dict.fromkeys(n for s in spots for n in s)}
        out['points'] = {n: v[0] if all(p == v[0] for p in v) else v for n, v in every.items()}
    return out


def drawn(out, which, where):
    """Writes a family's sheets, and gives their entries."""
    frames, groups = {n: its for n, its in sheets.frames(which).items() if library.there(its[1], its[0])}, {}
    for n, its in frames.items():
        groups.setdefault(names.sprite(its[0][0], its[1]), {})[n] = its
    made = {} if FRESH else taken(frames, groups)
    for its in made.values():
        for path in sheets.files_of(its):
            write(out, path, keys.read(path))
    had = {n for s, its in made.items() for n in sheets.names_of(s, its)}
    anew = [its for its in groups.values() if had.isdisjoint(its)]
    many = draw({(home, job[0]) for its in anew for job, home, _ in its.values()})
    with store.pool(WORKERS) as them:
        for its in them.imap_unordered(lay, [(out, f'sprites/people/{FAMILY.removeprefix("people_")}', its) for its in anew], chunksize=1):
            made |= its
    keys.write(keys.BUILT / f'{FAMILY}.json', {s: [sheets.drawn_from(s, sheets.names_of(s, its), frames), sheets.made(its, lambda path: (out / 'assets' / path).read_bytes())] for s, its in made.items()})
    print(f'{len(frames)} names on {len(made)} sheets: {len(had)} as the tree has them, {len(frames) - len(had)} laid anew, {many} pictures drawn')
    return {s: standing(s, made[s], frames, where) for s in sorted(made)}


# ---- what the game is told
def clips(body):
    """{a clip's ID: what it is} of a body: five facings, and of someone turned over the three that are drawn so."""
    out = {}
    for name, (frames, ms, round_) in dress.clips().items():
        if body == 'giant' and name.removesuffix(dress.WEST) in bake.NO_WARDENS or library.waits(body, name.removesuffix(dress.WEST)):
            continue
        for f in bake.MIRRORED if name.endswith(dress.WEST) else bake.FACINGS:
            shown = [names.frame(c, k) for c, k in frames]
            out[f'p_{body}_{name}_{f}'] = {'looping': round_, 'frames': [{'sprite': f'p_{body}_{c}_{f}_{n}', 'duration_ms': t} for (c, n), t in zip(shown, ms)]}
    return out


def pieces(which):
    """{a piece's ID: what it is} of a family's: what the champion has beside the others' own is his family's."""
    out = {}
    for piece in dict.fromkeys(p for h, p in which if h != 'giant' or p.removeprefix('st_').startswith(bake.XL)):
        for name, its in dress.entries_of(piece).items():
            out[name] = {**its, **({'poses': dress.rows()[name]} if name in dress.rows() else {})}
    return out


def orders(where):
    """Every picture's rows that is in the game, as the one `piece_orders` entry has them."""
    out = {}
    for (home, job), rows in where.rows().items():
        its = [{'with': sorted(n for h, j in others if library.there(h, j) for n in names.names(j, h)), 'place': q} for q, others in rows]
        its = [r for r in its if r['with']]
        if library.there(home, job) and its:
            out |= dict.fromkeys(names.names(job, home), its)
    return dict(sorted(out.items()))


def write(out, path, its):
    """A file of the game's, as bytes, as text or as what JSON holds."""
    at = out / 'assets' / path
    at.parent.mkdir(parents=True, exist_ok=True)
    at.write_bytes(its if isinstance(its, bytes) else (its if isinstance(its, str) else json.dumps(its, indent=2) + '\n').encode())


def build(out):
    if FAMILY not in library.FAMILIES:
        sys.exit(f'{FAMILY!r} is no family of the people: TUNGSTEN_ASSET_FAMILY says which')
    if FAMILY == library.BODIES and (bad := twelve.check()):
        sys.exit('\n'.join(['the painter draws otherwise:'] + bad))
    where, told = places.Places(), {}

    def files(section, folder, its):
        """Entries that are a file each."""
        for name, v in its.items():
            write(out, f'{folder}/{name}.json', v)
        return section | {name: {'path': f'{folder}/{name}.json'} for name in its}
    if FAMILY == library.ORDERS:
        store.current()                                                      # of every body: a row is told by classes, and a class is of them all
        its = orders(where)
        line = lambda v: json.dumps(v, separators=(', ', ': '))
        told['data'] = {'piece_orders': files({}, 'data/piece_orders', {'people': '{\n  "places": {\n' + ',\n'.join(f'    {line(n)}: {line(r)}' for n, r in its.items()) + '\n  }\n}\n'})}
        print(f'{sum(map(len, its.values()))} rows for {len(its)} names')
    else:
        store.current(library.bodies_of(FAMILY), 'count', f'family={FAMILY}')
        which = library.pieces(FAMILY)
        told['sheets'] = drawn(out, which, where)
        told['data'] = {'pieces': files({}, 'data/pieces', pieces(which))}
        mine = {library.BODIES: [b for b in library.bodies_of(FAMILY) if b != 'giant'], library.CHAMPION: ['giant']}.get(FAMILY, ())
        for body in mine:
            told['animations'] = files(told.get('animations', {}), f'animations/people/{body}', clips(body))
    write(out, 'manifest.json', {k: v for k, v in told.items() if v and v != {'pieces': {}}})


def emptied():
    """Of what a family drew afresh nothing stays, or the next time would not draw it: not even of a run that was stopped."""
    if FRESH:
        shutil.rmtree(store.KEPT, ignore_errors=True)


def main():
    emptied()
    try:
        build(pathlib.Path(sys.argv[sys.argv.index('--out') + 1]))
    finally:
        emptied()


if __name__ == '__main__':
    main()
