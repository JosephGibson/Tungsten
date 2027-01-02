"""The scenes the people's families are judged in: people of the painter's, as the
game is told of them (`dress.person`), in files that `tungsten render --scene`
stages.

    python3 -B tools/people/scene.py [family=people_cloth]

writes `tools/families/<family>/people.json`, a few of the crowd who between them
show every piece of that family on each body that has it as its own, and are
turned every way; and `lamp.json`, the first of them round a prayer-lamp. Both
stand in the empty half of the town's yard, so a run is started first. The
bodies' own family has `lean.json` too, four of the sheet's sixteen side by side
where there is no town. A piece more in a family, or a body more in the game,
asks for them to be written again. It says how large a picture each wants for a
texel to be a pixel of it, and which pieces nobody was found in.
"""
import functools
import json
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
FAMILIES = HERE.parent / 'families'
AMONG, AT_MOST = 3000, 30_000                                              # people of each body that are looked through, and on to so many while something is on none of them
ACROSS, WIDE, TALL, ROOM = 8, 60, 76, 96                                    # people to a row, px of the screen between them and between rows, and what is kept clear over the first
YARD = 1135                                                                # how far down the screen the middle of the yard's empty half is, px
APART = 100                                                                # px between the four
LAMP = {'kind': 'point', 'radius': 160, 'color': [.72, .86, 1.0], 'intensity': .6}      # the game's own


def ground(x, y):
    """The point of the ground that is drawn there, px from the yard's middle: it is seen 2:1."""
    return [round(YARD + y + x / 2, 2), round(YARD + y - x / 2, 2)]


def entity(look, facing, w, at):
    """Somebody as a scene has them, there, and still at the start of what they do."""
    p, height = dress.person(look, facing, **w), look.get('height', 1.0)
    word, n = names.frame(*dress.clips()[p['clip']][0][0])
    frames = f'p_{p["body"]}'
    return {'transform': {'position': at, 'scale': [round(height / 3, 6)] * 2}, 'sprite': {'asset_id': f'{frames}_{word}_{facing}_{n}'},
            'components': {'animation': {'id': f'{frames}_{p["clip"]}_{facing}', 'speed': 0}, 'depth_sort': {}, 'tags': p['tags'],
                           'pieces': {'frames': frames, 'build': p['body'], 'wear': p['wear'], 'dyes': p['dyes']}}}


@functools.cache
def folk():
    """[({(whose, a piece)} that is seen on them, look, facing, what they do)] of the crowd. Each is at the start of what they do, and not turned over, since that is
    how a scene has them."""
    out, left = [], {(home, p) for family in library.FAMILIES for home, p in library.pieces(family) if p not in dress.NOBODYS}
    for body in library.BUILT:
        for seed in range(AT_MOST):
            if seed >= AMONG and not any(home in (body, 'any') for home, _ in left):
                break
            look, facing, w = crowd.someone(body, seed)
            w = {k: v for k, v in w.items() if k != 'beat'}
            if not (w.get('k') or w.get('step') or w.get('west')):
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


def rows(them):
    """Where each stands, px of the screen from the middle of them all."""
    across = [min(ACROSS, len(them) - n) for n in range(0, len(them), ACROSS)]
    return [((i - (many - 1) / 2) * WIDE, (j - (len(across) - 1) / 2) * TALL) for j, many in enumerate(across) for i in range(many)]


def size(them):
    """How large a picture of them is where the camera that fits them in stands three times as near: it fits the square of the ground they are on, which it sees 2:1."""
    at = rows(them)
    wide = 2 * (at[-1][1] - at[0][1]) + max(x for x, _ in at) - min(x for x, _ in at)
    w = -(-int(wide * 3 / .9) // 16) * 16 + 16
    return w, max(w // 2, int(3 * (at[-1][1] - at[0][1] + 2 * ROOM)))


def scene(them, lamp=False):
    """People in rows, the lamp before the middle of them."""
    out = [entity(*who, ground(*at)) for who, at in zip(them, rows(them))]
    if lamp:
        out.append({'transform': {'position': ground(0, TALL / 4), 'scale': [round(1 / 3, 6)] * 2}, 'sprite': {'asset_id': 'lamp'}, 'components': {'depth_sort': {}, 'light': LAMP}})
    return {'entities': out}


def lean():
    """Four lean men of the sixteen of the sheet, side by side."""
    them = [(look, facing, w) for body, look, facing, w in crowd.cases()[:16] if body == 'man_lean' and not w.get('west')][:4]
    return {'entities': [entity(*who, [n * APART, 0]) for n, who in enumerate(them)]}


def write(family, name, its):
    at = FAMILIES / family / f'{name}.json'
    at.parent.mkdir(parents=True, exist_ok=True)
    at.write_text('{\n  "entities": [\n' + ',\n'.join(f'    {json.dumps(e)}' for e in its['entities']) + '\n  ]\n}\n', encoding='utf-8')


def main():
    args = dict(a.split('=', 1) for a in sys.argv[1:])
    store.current(library.BUILT)
    for family in args['family'].split(',') if 'family' in args else library.FAMILIES:
        if library.pieces(family):
            them = those_who_show(family)
            write(family, 'people', scene(them))
            write(family, 'lamp', scene(them[:ACROSS * 2], lamp=True))
            on_nobody = sorted({p for _, p in {*library.pieces(family)}.difference(*(its for its, *_ in folk())) if p not in dress.NOBODYS})
            print(f'{family}: {len(them)} people, {"%dx%d" % size(them)}; {len(them[:ACROSS * 2])} by the lamp, {"%dx%d" % size(them[:ACROSS * 2])}', *(['- nobody has', *on_nobody] if on_nobody else []))
        if family == library.BODIES:
            write(family, 'lean', lean())


if __name__ == '__main__':
    main()
