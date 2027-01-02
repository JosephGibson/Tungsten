"""The scenes the people's families are judged in: people of the painter's, as the
game is told of them (`dress.person`), in files the engine stages.

    python3 -B tools/people/scene.py [family=people_cloth]

writes `tools/families/<family>/people.json`, the scene its review shoots, and a
`people_2.json` where there are more than a screen holds: a few of the crowd who
between them show every piece of that family on each body that has it as its own,
and are turned every way, in plain light on an empty stage.
The bodies' own family has `sixteen.json` too, the people of the owner's sheet. A
piece more in a family, or a body more in the game, asks for them to be written
again. It says how large a picture each wants for a texel to be a pixel of it,
and which pieces nobody was found in.

    python3 -B tools/people/scene.py yard=people_cloth,sixteen

writes, in `target/tungsten/review/people/`, what shoots those same people in the
town's yard, at noon and at nine in the evening round prayer-lamps, and the
sixteen at a walk besides: each line it says is a `tungsten run` to make.
"""
import functools
import json
import math
import pathlib
import sys

import bake
import compose
import crowd
import dress
import library
import names
import store

HERE = pathlib.Path(__file__).resolve().parent
GAME, FAMILIES = HERE.parents[1], HERE.parent / 'families'
SHOTS = pathlib.PurePosixPath('target/tungsten/review/people')              # from the game's folder
AMONG, AT_MOST = 3000, 30_000                                              # people of each body that are looked through, and on to so many while something is on none of them
MOST = 48                                                                  # people in a scene: a window is no larger than the screen, and a texel is to be a pixel of its picture
WIDE, TALL, ROOM = 60, 76, 96                                              # px of the screen between people in a row and between rows, and what is kept clear over the first
YARD = 1020                                                                # how far down the screen the middle of them stands, px: under the town's own things, over its south corner
APART = 50, 90                                                             # px between the sixteen in their two rows, where there is no ground
NOON, NIGHT = 43_200_000, 75_600_000                                       # ms from a run's first midnight
WALKS = range(80, 152, 3)                                                  # the frames a walk is shot on, 60 to a second: two steps of each leg, at twenty pictures a second
UNDER = ('trunk', 'leg_boot_r', 'leg_boot_l')                              # what plate covers whole
LEFT = [-.0001, .0001]                                                     # a pace nobody sees, which is what turns a sprite over in a scene
LAMP = {'kind': 'point', 'radius': 160, 'color': [.72, .86, 1.0], 'intensity': .6}      # the game's own


def ground(x, y):
    """The point of the ground that is drawn there, px from the middle of the yard: it is seen 2:1."""
    return [round(YARD + y + x / 2, 2), round(YARD + y - x / 2, 2)]


def entity(look, facing, w, at, over=False, speed=0):
    """Somebody as a scene has them, there, and still at the start of what they do unless they are to go on. Turned over, they face what is left on the screen."""
    p, height = dress.person(look, facing, **w), look.get('height', 1.0)
    word, n = names.frame(*dress.clips()[p['clip']][0][0])
    frames = f'p_{p["body"]}'
    return {'transform': {'position': at, 'scale': [round(height / 3, 6)] * 2}, 'sprite': {'asset_id': f'{frames}_{word}_{facing}_{n}'},
            'components': {'animation': {'id': f'{frames}_{p["clip"]}_{facing}', 'speed': speed}, 'depth_sort': {}, 'tags': p['tags'],
                           'pieces': {'frames': frames, 'build': p['body'], 'wear': p['wear'], 'dyes': p['dyes']},
                           **({'facing': {'flip': True, 'min_speed': 0}, 'linear_motion': {'velocity': LEFT}} if over else {})}}


def seen(home, piece):
    """Whether anybody is ever seen in a piece. A sack over the shoulder is `slung`; the champion is never out of plate, has a claw of no size but their own, and
    carries no load."""
    return piece not in dress.NOBODYS and not (home == 'giant' and (piece in UNDER or piece.removesuffix('_l') in bake.MADE_FOR or piece == 'slung' or bake.KIND.get(piece) in (*crowd.NO_LOAD,)))


@functools.cache
def folk():
    """[({(whose, a piece)} that is seen on them, look, facing, what they do)] of the crowd. Each is at the start of what they do, and not turned over, since that is
    how a scene has them."""
    out, left = [], {(home, p) for family in library.FAMILIES for home, p in library.pieces(family) if seen(home, p)}
    for body in library.BUILT:
        for seed in range(AT_MOST):
            if seed >= AMONG and not any(home in (body, 'any') for home, _ in left):
                break
            look, facing, w = crowd.someone(body, seed)
            w = {k: v for k, v in w.items() if k != 'beat'}
            if not (w.get('k') or w.get('step') or w.get('west') or library.waits(body, w['move'])):
                its = {(bake.home(p[0], body, p[1]), p[0]) for p in compose.order_of(look, facing, **w)[1] if store.picture(*p[:4], body)['img'][..., 3].any()}
                if seed < AMONG or its & left:
                    out.append((its, look, facing, w))
                left -= its
    return out


def those_who_show(family):
    """[(look, facing, what they do)], few who show every piece of a family that anybody can: each in turn who has the most that none before has, and then one for each
    way nobody is turned yet."""
    of = {*library.pieces(family)}
    them = [(its & of, *who) for its, *who in folk()]
    out, had, faced = [], set(), dict.fromkeys(bake.FACINGS, 0)
    while True:
        its, look, facing, w = max(them, key=lambda f: (len(f[0] - had), -faced[f[2]], len(f[0])))
        if not its - had:
            if min(faced.values()):
                return out
            its, look, facing, w = max((f for f in them if not faced[f[2]]), key=lambda f: len(f[0]))
        had |= its
        faced[facing] += 1
        out.append((look, facing, w))


def rows(many):
    """Where each of so many stands, px of the screen from the middle of them all."""
    most = 8 if many <= 40 else 12
    across = [min(most, many - n) for n in range(0, many, most)]
    return [((i - (m - 1) / 2) * WIDE, (j - (len(across) - 1) / 2) * TALL) for j, m in enumerate(across) for i in range(m)]


def span(at):
    """From the first of some points to the last, across and down."""
    return tuple(max(v) - min(v) for v in zip(*at))


def size(many):
    """How large a picture of them is where the camera that fits them in stands three times as near: it fits the square of the ground they are on, which it sees 2:1."""
    x, y = span(rows(many))
    w = -(-int((2 * y + x) * 3 / .9) // 16) * 16 + 16
    return w, max(w // 2, int(3 * (y + 2 * ROOM)))


def sixteen(walk=False):
    """The people of the owner's sheet: as they stand, in two rows on no ground, or at a walk in the yard."""
    over = [its['facing'] in compose.TURNED for its in json.loads((HERE / 'sixteen.json').read_text(encoding='utf-8'))]
    return [entity(look, facing, {**w, 'move': 'walk'} if walk else w, [(n % 8 - 3.5) * APART[0], (n // 8 - .5) * APART[1]], o, int(walk))
            for n, ((_, look, facing, w), o) in enumerate(zip(crowd.cases(), over))]


def text(entities):
    """A scene's file, somebody a line."""
    return '{\n  "entities": [\n' + ',\n'.join(f'    {json.dumps(e)}' for e in entities) + '\n  ]\n}\n'


def write(path, its):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(its, encoding='utf-8')


def scenes(family):
    """The files of a family's scenes, in order."""
    return sorted((FAMILIES / family).glob('people*.json'), key=lambda p: (len(p.stem), p.stem))


def yard(name):
    """Writes what shoots some people in the yard: the scenes, and a script for each thing to be made of them."""
    if name == 'sixteen':
        sets = {name: [{**e, 'transform': {**e['transform'], 'position': ground(*at)}} for e, at in zip(sixteen(), rows(16))],
                f'{name}_walk': [{**e, 'transform': {**e['transform'], 'position': ground(*at)}} for e, at in zip(sixteen(walk=True), rows(16))]}
    else:
        sets = {name + p.stem.removeprefix('people'): json.loads(p.read_text(encoding='utf-8'))['entities'] for p in scenes(name)}
    for what, them in sets.items():
        at = rows(len(them))
        x, y = span(at)
        lamps = [(u, v) for v in sorted({v for _, v in at})[::2] for u in ((-2 * WIDE, 2 * WIDE) if x > 4 * WIDE else (0,))]
        lit = [{'transform': {'position': ground(u, v + TALL / 4), 'scale': [round(1 / 3, 6)] * 2}, 'sprite': {'asset_id': 'lamp'}, 'components': {'depth_sort': {}, 'light': LAMP}} for u, v in lamps]
        files = {part: str(SHOTS / f'{what}.{part}.json') for part in ('people', 'lamps')}
        write(GAME / files['people'], text(them))
        write(GAME / files['lamps'], text(lit))
        steps = [{'frame': 1, 'camera': {'center': ground(0, -ROOM / 4), 'zoom': 3}}, {'frame': 1, 'ui': False}, {'frame': 2, 'action': 'start_run'}]
        steps += [{'frame': n, 'action': 'sim_speed', 'args': {'speed': 1}} for n in range(3, 8)]                # until the run's clock has begun
        steps += [{'frame': 8, 'action': 'sim_skip', 'args': {'until': NOON}}, {'frame': 20, 'scene': files['people']}]
        if what.endswith('_walk'):
            steps += [{'frame': n, 'capture': str(SHOTS / what / f'{i:02}.png')} for i, n in enumerate(WALKS)]
        else:
            steps += [{'frame': 60, 'capture': str(SHOTS / f'{what}_noon.png')}, {'frame': 61, 'action': 'sim_skip', 'args': {'until': NIGHT}}, {'frame': 62, 'scene': files['lamps']},
                      {'frame': 110, 'capture': str(SHOTS / f'{what}_night.png')}]
        script = {'version': 1, 'frames': steps[-1]['frame'], 'resolution': [int(3 * (x + 2 * WIDE)) // 16 * 16, int(3 * (y + 1.5 * ROOM)) // 16 * 16], 'steps': steps}
        write(GAME / SHOTS / f'{what}.run.json', json.dumps(script, indent=1) + '\n')
        print(f'tungsten run --script {SHOTS / what}.run.json')


def main():
    args = dict(a.split('=', 1) for a in sys.argv[1:])
    if 'yard' in args:
        for name in args['yard'].split(','):
            yard(name)
        return
    store.current(library.BUILT)
    for family in args['family'].split(',') if 'family' in args else library.FAMILIES:
        if library.pieces(family):
            them = those_who_show(family)
            for old in scenes(family):
                old.unlink()
            parts = math.ceil(len(them) / MOST)                                 # alike in size: the camera fits itself to the ground between people, and there is none about one alone
            for n in range(parts):
                some = them[n * len(them) // parts:(n + 1) * len(them) // parts]
                write(FAMILIES / family / f'people{f"_{n + 1}" if n else ""}.json', text([entity(*who, ground(*at)) for who, at in zip(some, rows(len(some)))]))
                print(f'{family}: {len(some)} people, {"%dx%d" % size(len(some))}')
            on_nobody = sorted({p for home, p in {*library.pieces(family)}.difference(*(its for its, *_ in folk())) if seen(home, p)})
            if on_nobody:
                print(f'{family}: nobody has', *on_nobody)
        if family == library.BODIES:
            write(FAMILIES / family / 'sixteen.json', text(sixteen()))


if __name__ == '__main__':
    main()
