"""Finds a hold for someone in plate: `clear.json`.

It is the nearest one to a given hold in which neither the thing, the fist nor
the forearm is inside a Warden's shoulder, the helm or the breast, and no arm
reaches past its length.

    BODY=giant python3 -B tools/people/padfit.py M.guard=maul,storm left:C.low=claw

prints for each what it was, what it is and what is left of the clash, in cubic
units: the hold is fitted for all the things named with it at once. `keep` after
them writes what it found into `clear.json`, where `fight.py` reads it: a claw's
for everybody, the others' for a Warden or for the champion. What it finds is
judged by eye before it is kept.

    python3 -B tools/people/padfit.py check [thing ...]

lists every thing in every hold a Warden has it in that still goes through what
they wear, the worst first.
"""
import json
import sys

import exact
import store
from bake import *

GRID, FINE = .62, .34                                                     # how far apart the points are that are asked, in a fit and in a check, units
WORN_AS = {'pads': ('pauldron', 'shoulder_', 'rim_'), 'breast': ('breast', 'gorget', 'lames', 'feed', 'belt')}


def worn(pose):
    """The plate's own parts by what they are, and the helm's."""
    s, h = Person(pose, 's'), Head(pose, 's')
    s.plate()
    h.visor()
    named = lambda p: p.name.split('#')[0]
    return {**{k: [p for p in s.parts if named(p) in ns] for k, ns in WORN_AS.items()}, 'helm': list(h.parts)}


def least(parts, p):
    """How far each point is from the nearest of some parts, under nought inside one."""
    d = np.full(len(p), 99.0)
    for q in parts:
        c, r = q.bound
        near_ = exact.length(p - np.array(c), -1) < r + .1
        if near_.any():
            d[near_] = np.minimum(d[near_], q.dist(p[near_]))
    return d


def cloud(parts, step):
    """Points all through some parts' bounds."""
    at, r = np.array([q.bound[0] for q in parts]), np.array([q.bound[1] for q in parts])[:, None]
    lo, hi = (at - r).min(0), (at + r).max(0)
    return np.stack(np.meshgrid(*[np.arange(a, b, step) for a, b in zip(lo, hi)], indexing='ij'), -1).reshape(-1, 3)


def arm_of(pose, s):
    a = Person(pose, 's')
    a.arm_plate(s)
    return [p for p in a.parts if p.name.split('#')[0] in ('vambrace', 'vamplate', 'glove', 'thumb', 'knuckles')]


def inside(parts, points, step):
    """How much of what the points fill is inside some parts, cubic units."""
    return float(exact.total(least(parts, points) < 0)) * exact.cube(step)


def held_as(h, **more):
    """The same hold, otherwise in what is named."""
    n = Hold.__new__(Hold)
    n.__dict__.update(h.__dict__, **more)
    return n


class Fit:
    def __init__(self, name, things, hold, left=False):
        self.name, self.things, self.hold, self.left = name, things, hold, left
        pose = hold.pose()
        pose.grip = True
        self.pts = {}
        for k, ps in worn(pose).items():
            g = cloud(ps, GRID)
            self.pts[k] = g[least(ps, g) < (.35 if k == 'pads' else .1)]                       # a shoulder wants air about it

    def clash(self, h):
        """(cubic units inside each, how far an arm is too short)."""
        o, short = self.clash_of(h, self.things)
        if BODY == 'giant' and h.two is not None:                                   # and with the same things at their ordinary size, the hands closer
            o1, s1 = self.clash_of(held_as(h, two=h.two / SCALE), [t.removeprefix(XL) for t in self.things])
            o, short = {k: max(o[k], o1[k]) for k in o}, max(short, s1)
        return o, short

    def clash_of(self, h, things):
        pose, s_ = h.pose(), -1 if self.left else 1
        pose.grip = True
        out, b = {k: 0.0 for k in ('pads', 'helm', 'breast', 'fist')}, Bones(pose, 's')
        for t in things:
            own = Held(pose, 's', s_)
            own.in_hand(t, h, s_, None if t in BEATS else 0)
            for k in ('pads', 'helm', 'breast'):
                out[k] = max(out[k], inside(own.parts, self.pts[k], GRID))
        arms = [p for s in (SIDES if h.two is not None else (s_,)) for p in arm_of(pose, s)]
        for k in ('pads', 'helm'):
            out['fist'] += inside(arms, self.pts[k], GRID)
        return out, b.short

    def cost(self, h):
        o, short = self.clash(h)
        d = size(minus(h.at, self.hold.at))
        turn = size(minus(h.a, self.hold.a)) if h.a else 0
        return 1.0 * o['pads'] + 1.2 * o['fist'] + .8 * o['helm'] + .35 * o['breast'] + .22 * d * d + 9 * turn * turn + 60 * max(0, short - .03), o, short

    def like(self, h, at, a=None):
        n = held_as(h, at=tuple(at))
        if a is not None and h.a:
            n.a = unit(a)
            n.b = unit(minus(h.b, times(n.a, inner(h.b, n.a))))
        return n

    def run(self, rounds=3):
        """The hold, what it clashed with, what it still does, how short an arm is: each way a step at a time, and then half a step."""
        best = self.hold
        c, o, s = self.cost(best)
        first, step, twist = o, 1.6, .16
        for _ in range(rounds * 2):
            moved = False
            for i in range(3):
                for d in (step, -step):
                    n = self.like(best, [v + (d if j == i else 0) for j, v in enumerate(best.at)])
                    c1, o1, s1 = self.cost(n)
                    if c1 < c - .02:
                        best, c, o, s, moved = n, c1, o1, s1, True
            for i in range(3) if best.a else ():
                for d in (twist, -twist):
                    n = self.like(best, best.at, [v + (d if j == i else 0) for j, v in enumerate(best.a)])
                    c1, o1, s1 = self.cost(n)
                    if c1 < c - .02:
                        best, c, o, s, moved = n, c1, o1, s1, True
            if not moved:
                step, twist = step / 2, twist / 2
                if step < .3:
                    break
        return best, first, o, s


short_ = lambda v: tuple(round(float(x), 2) for x in v)


def fit(job):
    """(the hold's name, as it was, the clash it had, what `clear.json` is to have, the clash it has, how short an arm is)."""
    name, things, left = job
    table = LEFTS if left else HOLDS
    h = table[name + '^' if BODY != 'giant' and name + '^' in table else name]
    b, was, now, short = Fit(name, things, h, left).run()
    to = [short_(b.at)] + ([short_(b.a), short_(b.b)] if b.a else [short_(b.hint)] if BODY != 'giant' and b.hint else [])
    return ('left:' if left else '') + name, short_(h.at), was, to, now, short


def through(job):
    """How much of a thing, and of the fist on it, is inside what its bearer wears."""
    piece, name = job
    pose, _, hold = pose_of(piece, name, 0)
    own = solid_of(piece, pose, 's', name, hold, 0, cutters=False)[0].parts
    arms = [p for s in (SIDES if name in TWO or name == 'load' else (side_of(piece, name),)) for p in arm_of(pose, s)] if hold else []
    out = {}
    for k, ps in worn(pose).items():
        g = cloud(ps, FINE)
        g = g[least(ps, g) < -.12]
        out[k] = round(inside(own, g, FINE), 2)
        if arms and k != 'breast':
            out[k + ' fist'] = round(inside(arms, g, FINE), 2)
    return piece, name, out


def check(want, jobs=4):
    js = [(t, h) for t, hs in HELD.items() if t in KIND and KIND[t] not in 'BT' for h in dict.fromkeys(worn_hold(h, t) for h in hs if held_by(BODY, t, worn_hold(h, t)))
          if not h.startswith('work') and not h.endswith('~') and (not want or t in want or h in want)]
    js += [(t, 'level') for t in ST_BACK + ST_BELT if (not want or t in want) and (BODY == 'giant' or not t.startswith('st_' + XL))]
    with store.pool(jobs) as pool:
        got = pool.map(through, js, chunksize=2)
    got.sort(key=lambda g: -max(g[2]['pads'], g[2].get('pads fist', 0), g[2]['helm'], g[2]['breast'] * .5))
    for t, n, o in got:
        if max(o.values()) > .15:
            print(f'{t:14s}{n:10s}', '  '.join(f'{k} {v:5.2f}' for k, v in o.items() if v > .05))


def main():
    if 'check' in sys.argv:
        return check([a for a in sys.argv[1:] if a != 'check'])
    asked = [a.split('=') for a in sys.argv[1:] if '=' in a]
    jobs = [(n.removeprefix('left:'), [t for t in ts.split(',') if t], n.startswith('left:')) for n, ts in asked]
    found, some = {}, lambda o: {k: round(v, 1) for k, v in o.items() if v > .3}
    with store.pool(4) as pool:
        for n, at, was, to, now, short in pool.imap(fit, jobs, chunksize=1):
            print(f'{n:13s} at {at} {some(was)}\n{"":10s}-> {to} {some(now)} short {short:.2f}', flush=True)
            found[n] = to
    if 'keep' in sys.argv and found:
        kept = json.loads((store.HERE / 'clear.json').read_text())
        for n, v in found.items():
            kept.setdefault('giant' if BODY == 'giant' else 'claw' if len(v) == 2 else 'plate', {})[n] = v
        store.table('clear.json', kept)


if __name__ == '__main__':
    main()
