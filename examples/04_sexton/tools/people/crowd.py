"""Random people, by a seed: someone of a kind, by the odds of `kinds.json`, and
someone in whatever may be worn at all, each doing something.

One seed is always one person. Of a kind, each row of the table has a draw of
its own, keyed by its name, so a new row moves nobody else's. `places.py` learns
from both sorts what covers what, and is held to others of them.
"""
import functools
import json
import pathlib
import random

import bodies
from bake import *
from compose import COVER, INKED, OFF, TURNED, UNDER_HAT, acts_of, shows

HERE = pathlib.Path(__file__).parent
KINDS = json.loads((HERE / 'kinds.json').read_text())
HEIGHT = {'short': 15 / 16, 'middling': 1.0, 'tall': 17 / 16}
EVEN = ('dye', 'dye2', 'metal', 'boots', 'hat', 'mask', 'chest', 'back', 'belt', 'grafts', 'tool', 'off')      # a list in an outfit is drawn from evenly
MANY = ('chest', 'back', 'belt', 'grafts')


# ---- of a kind
def draw(key):
    """A number from 0 to 1 that hangs on a word alone."""
    h = 2166136261
    for c in key:
        h = (h ^ ord(c)) * 16777619 & 0xffffffff
    for shift, by in ((16, 2246822507), (13, 3266489909), (16, 1)):
        h = (h ^ h >> shift) * by & 0xffffffff
    return h / 4294967296


def pick(row, u):
    """A value of a row of odds."""
    its = [(k, v) for k, v in row.items() if v > 0]
    t = u * sum(v for _, v in its)
    for k, v in its:
        t -= v
        if t < 0:
            return k
    return its[-1][0]


def odds(kind, name, sex, build=None):
    """A kind's row, or everybody's; `height.gaunt` is that build's own."""
    k, all_ = KINDS['kinds'][kind], KINDS['anyone']
    r = next(t[n] for t in (k, all_) for n in (f'{name}.{build}', name) if n in t)
    return r[sex] if any(isinstance(r.get(s), dict) for s in ('man', 'woman')) else r


def person(kind, seed):
    """Someone of a kind, as a `look` of `compose.py` with what they hold in it."""
    of = lambda name: draw(f'{seed}/{name}')
    sex = pick(odds(kind, 'sex', None), of('sex'))
    build = pick(odds(kind, 'build', sex), of('build'))
    v = {n: pick(odds(kind, n, sex, build), of(n)) for n in ('height', 'skin', 'hue', 'hair', 'beard', 'scars')}
    outs = KINDS['kinds'][kind]['outfits']
    o = outs[int(pick({str(i): x['odds'] for i, x in enumerate(outs)}, of('outfit')))]
    wear = {}
    for k, x in o.items():
        if k == 'odds':
            continue
        if isinstance(x, list) and (k in EVEN or isinstance(x[0], list)):        # two arms or two legs are a pair: a list of pairs is drawn from
            x = x[int(of('outfit.' + k) * len(x))]
        if x != '':
            wear[k] = (x if isinstance(x, list) else x.split('+')) if k in MANY else x
    return {'sex': sex, 'body': f'{sex}_{build}' if build in ('lean', 'heavy') else build, 'height': HEIGHT[v['height']], 'skin': v['skin'], 'hue': v['hue'], 'hair': v['hair'],
            'beard': None if v['beard'] == 'none' else v['beard'], 'scars': () if v['scars'] == 'none' else (v['scars'],), **{k: tuple(x) if isinstance(x, list) else x for k, x in wear.items()}}


# ---- in whatever may be worn
WEARS = ((('smock',), 5), (('smock', 'apron'), 2), (('overall',), 3), (('overall', 'apron'), 2), (('coat',), 5), (('habit',), 4), (('plate',), 5), ((), 1))
# on the chest, in the order they are put on: what goes round someone under an arm, what hangs from the neck over both, and what hangs before that
CHESTS = ('plated_ribs', 'lung', 'flak', 'bandolier', 'satchel', 'mantle', 'hood_down', 'cape', 'rig', 'collar', 'chain', 'rosary', 'seals', 'page', 'conduits')
BELTS = ('patches', 'office', 'kit', 'keys', 'book', 'censer')
BACKS = ('pack', 'organ', 'frame', 'tome', 'halfcape')
ARMS, LEGS_ = (tuple(dict.fromkeys(p.rsplit('_', 1)[0] for p in ps)) for ps in (BARE, LEGS))
BEARDED = tuple(p.removeprefix('beard_') for p in HAIRY if p.startswith('beard_'))
MOVES = (('stand', 14), ('walk', 8), ('run', 3), ('sit', 4), ('kneel', 4), ('crouch', 4), ('sneak', 5), ('lie', 2), ('work', 2), ('stoop', 2), ('reach', 2), ('throw', 2), ('shovel', 2), ('haul', 2), ('eat', 1), ('talk', 2), ('hurt', 1), ('fall', 2))
NO_LOAD = 'BTVY'                                                          # what no Warden carries, by its kind


class Draws:
    """Draws by one word: nothing else moves them. `random()` alone is used, whose numbers for a seed Python promises."""
    def __init__(self, key):
        self.at = random.Random(key).random

    def some(self, p):
        return self.at() < p

    def one(self, xs):
        return xs[int(self.at() * len(xs))]

    def by(self, rows):
        return pick(dict(rows), self.at())


def anyone(body, by):
    """A `look` of a body in anything its kind of body may wear."""
    if body == 'giant':
        return dict(body=body, wear=('plate',), hat='visor')
    sex = 'woman' if body.startswith('woman') else by.one(('man', 'woman')) if body == 'gaunt' else 'man'
    wear = by.by(WEARS)
    look = dict(body=body, sex=sex, wear=wear, hair=by.one((*UNDER_HAT, 'bald')), beard=by.one((None, *BEARDED)) if sex == 'man' else None, skin=by.one(('fair', 'dark')), hue=by.one(('straw', 'jet')), dye=by.one(('rust', 'grey', 'bone')),
                dye2=by.one(('bone', 'moss')), metal=by.one(('iron', 'brass')), scars=(by.one(INKED),) if by.some(.3) else (), boots='black' if by.some(.3) else None)
    hats = [h for h in COVER if h != 'habit_hood']
    if wear == ('plate',):
        look['hat'] = by.one((None, 'visor', 'visor', 'commander', 'peaked', by.one(hats)))
    elif by.some(.5):
        look['hat'] = by.one(hats)
    chest = {c for c in CHESTS if c not in ('mantle', 'hood_down') and by.some(.11)}
    if wear == ('habit',) and by.some(.8):                                  # its own mantle, and the hood down or up
        chest |= {'mantle'}
        if by.some(.4):
            look['hat'] = 'habit_hood'
        elif look.get('hat') is None or by.some(.5):
            chest |= {'hood_down'}
    look['chest'] = tuple(c for c in CHESTS if c in chest)
    look['mask'] = by.one(tuple(FACES)) if by.some(.22) else None
    look['grafts'] = tuple(g for g in (by.one(('eye', 'lenses')) if by.some(.2) else None, *(g if by.some(.14) else None for g in ('ear', 'jaw', 'wires'))) if g)
    look['back'] = (by.one(BACKS),) if by.some(.35) else ()
    look['belt'] = tuple(b for b in BELTS if by.some(.16))
    look['arms'] = tuple('flesh' if by.some(.55) else by.one(ARMS) for _ in 'rl')
    look['legs'] = tuple('boot' if by.some(.7) else by.one(LEGS_) for _ in 'rl')
    if by.some(.1):
        look['face'] = by.one(('', '_gaunt', '_full'))
    return look


def has(body, t):
    """Whether a body ever carries a thing of this size."""
    return t not in MADE_FOR if body == 'giant' else not t.startswith(XL)


def doing(look, by, tool=None, off=None):
    """What someone does with what they have: words for `order_of`, and a facing."""
    plate, giant = 'plate' in look['wear'], look['body'] == 'giant'
    while True:
        move = by.by(MOVES)
        if not (plate and move in NO_WARDENS):
            break
    if plate and KIND.get(tool, '-') in NO_LOAD:
        tool = None
    A, wall = acts_of(tool, off)
    w = dict(tool=tool, off=off, move=move, state=by.one(('held', 'ready', 'ready', 'away')))
    blows = [a for a in A if a not in ('held', 'ready')]
    if blows and by.some(.35):
        act = by.one(blows)
        w.update(move='stand', state='ready', act=act, step=int(by.at() * len(A[act])))
    else:
        w['k'] = int(by.at() * len(shows('idle' if move == 'stand' else move)))
    w['beat'] = int(by.at() * 4)
    facing = by.one(FACINGS)
    if wall and facing in MIRRORED and by.some(.5):
        w['west'] = True
    return w, facing


def someone(body, seed):
    """(look, facing, what they do): every second seed of a kind, where a kind has such a body, and the others in anything."""
    by = Draws(f'{body}/{seed}')
    if seed % 2 == 0:
        kinds = [k for k, v in KINDS['kinds'].items() if (body == 'giant') == ('giant' in v.get('build', ()))]
        for n in range(400):
            look = person(by.one(kinds), f'{body}/{seed}/{n}')
            if look['body'] == body:
                tool, off = look.pop('tool', None), look.pop('off', None)
                return look, *reversed(doing(look, by, tool, off))
        raise ValueError(f'no kind has the body {body}')
    look = anyone(body, by)
    things = [t for t in KIND if has(body, t)]
    tool = by.one([t for t in things if KIND[t] != 'Q']) if by.some(.6) else None
    off = by.one([t for t in things if KIND[t] in OFF]) if by.some(.35) else None
    return look, *reversed(doing(look, by, tool, off))


# ---- the two hundred
NOBODYS = 1_000_000_000                                                     # seeds from here on are theirs: nobody is learned from or checked by these


@functools.cache
def cases():
    """[(a body, the look, the facing, what they do)]: 200 people who are held to the painter one by one, here and in the game. The sixteen of the owner's sheet,
    who stand, and with them enough to make forty lean men and 32 of each other body."""
    plain = lambda v: tuple(v) if isinstance(v, list) else v
    out = []
    for its in json.loads((HERE / 'sixteen.json').read_text()):
        look = {k: plain(v) for k, v in its['look'].items()}
        tool, off, facing = look.pop('tool', None), look.pop('off', None), its['facing']
        west = {'west': True} if facing in TURNED and acts_of(tool, off)[1] else {}
        out.append((look['body'], look, TURNED.get(facing, facing), dict(tool=tool, off=off, state='held', move='stand', k=0, **west)))
    for body in bodies.BODIES:
        for n in range((40 if body == 'man_lean' else 32) - sum(c[0] == body for c in out)):
            look, facing, w = someone(body, NOBODYS + n)
            out.append((body, look, facing, {k: v for k, v in w.items() if k != 'beat'}))
    return out
