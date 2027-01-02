"""What the game's tests hold the engine to, by the painter: `tests/game/people_cases.json`.

- `people`: the 200 of `crowd.cases`, each as the game is told of them (`dress.person`),
  and the painter's own list beside it. `list`, from back to front: a picture's name,
  where its corner is from that of the body's own frame, texels, and its dye. `over`:
  for each of those, which before it in the list share three texels with it.
  `other_way`: the two of each pair that the places have the wrong way about.
- `holds`: what both hands do with every two things in them, in every clip and state.
  `things` and `lefts` say what someone wears for a thing in the right hand and in the
  left one; `answers`, what the limbs do, a pose or one a frame of the clip; `cases`,
  of some tags and some pairs of things, the answer's place in that list by clip.

    python3 -B tools/people/cases.py

`places.py` runs it at its end: both are what the same sources make.
"""
import hashlib
import json
import pathlib

import compose
import crowd
import dress
import names
import places
import store

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parents[1] / 'tests' / 'game' / 'people_cases.json'
ARMS = dict(body='man_lean', wear=('smock',), arms=('flesh', 'flesh'), legs=('boot', 'boot'), belt=(), back=(), chest=(), hat=None, mask=None, grafts=())


def key():
    """What the file is made from, in twelve digits."""
    h = hashlib.sha256(places.key().encode())
    for f in ('cases.py', 'dress.py', 'names.py', 'sheets.py'):
        h.update(store.bare(HERE / f).encode())
    return h.hexdigest()[:12]


def people():
    """Each of the 200, in the order of `crowd.cases`."""
    wrong, games, out = {}, {}, []
    for n, a, b, *_ in places.missed():
        wrong.setdefault(n, []).append([a, b])
    for n, (body, look, facing, w) in enumerate(crowd.cases()):
        places.see_of(body)
        its, xy = places.stand(body, look, facing, w)
        over = [[] for _ in its]
        for a, b, _ in places.meeting(its, xy):
            over[b].append(a)
        if body not in games:
            games = {body: dress.Game((body,))}
        shown = [[name, *at, dye and '#%02x%02x%02x' % tuple(dye[:3])] for name, at, dye in dress.painted(look, facing, games[body], **w)]
        out.append({**dress.person(look, facing, **w), 'list': shown, 'over': over, **({'other_way': wrong[n]} if n in wrong else {})})
    return out


def holds():
    """Every case of `dress.asked`, what is the same said once."""
    answers, by, things, lefts = {}, {}, {}, {}

    def worn(tool=None, off=None):
        return [p for p in dress.wears(ARMS, tool=tool, off=off) if 'limb' in dress.entries()[p] and not p.startswith(('upr_', 'arm_', 'hand_'))]
    for (tool, off, clip, tags), frames in dress.asked().items():
        limbs = {l: dress._case(frames, l) for l in sorted({l for f in frames for l in f})}
        said = json.dumps({l: names.word(p[0]) if len(p) == 1 else [names.word(x) for x in p] for l, p in limbs.items()})
        by.setdefault((tool, off, tuple(sorted(tags))), {}).setdefault(answers.setdefault(said, len(answers)), []).append(clip)
        if tool and tool not in things:
            things[tool] = worn(tool=tool)
        if off and off not in lefts:
            lefts[off] = worn(off=off)
    same = {}
    for (tool, off, tags), its in by.items():
        same.setdefault((tags, json.dumps({' '.join(clips): n for n, clips in its.items()})), []).append([tool, off])
    return {'things': things, 'lefts': lefts, 'answers': [json.loads(a) for a in answers], 'cases': [{'tags': list(tags), 'shown': json.loads(its), 'of': of} for (tags, its), of in same.items()]}


def write():
    """A line a person, an answer and a case."""
    line = lambda v: json.dumps(v, separators=(',', ':'))
    lines = lambda its: '[\n' + ',\n'.join(map(line, its)) + '\n]'
    h = holds()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(f'{{\n"key": {line(key())},\n"people": {lines(people())},\n"holds": {{\n"things": {line(h["things"])},\n"lefts": {line(h["lefts"])},\n"answers": {lines(h["answers"])},\n"cases": {lines(h["cases"])}\n}}\n}}\n')


if __name__ == '__main__':
    store.current()
    write()
