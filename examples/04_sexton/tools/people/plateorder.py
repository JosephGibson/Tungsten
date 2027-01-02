"""In what order someone in plate is drawn from the shoulders up: `over.json`.

For every hold and drawn facing the arm, what is in the hand, both of a Warden's
shoulders and the helm are struck by the same rays, and of all the orders they
could be drawn in the one is kept that shows something farther than what is
there at the fewest places. An entry says what is drawn after an arm or a thing
in a hold: `r`, `l` a shoulder, `h` the head and what is on it. A thing's is
`its own|the right arm's|the left arm's`. What has no entry lies over all three.

    BODY=man_lean python3 -B tools/people/plateorder.py measure     a body a process
    python3 -B tools/people/plateorder.py join

`measure` leaves its counts in `target/tungsten/people/measured/`, and `join`
writes the table: one part for the champion, one for the five others, whose
Warden's shoulders are one size. `new` after either takes only the holds that the
table knows nothing of, and adds them: the rest is the one the accepted Wardens
were put together by. `measure new of=claw,claw_l in=throw,eat` takes those of a
few things, where a hold is new to them and not to the arms.
"""
import functools
import itertools
import json
import sys
import time

import exact
import store
from bake import *
from compose import OVER
from fast import GROUND, TOWARD, along, ground_at, point

LEFT_AT = store.KEPT / 'measured'
EL = 'RLHrlt'                                                              # the shoulders, the helm, the arms, the thing: in the order they are drawn where nothing says otherwise
SLACK = .5                                                                 # what is only so much nearer is as good as level, units


@functools.cache
def orders_of(have):
    """Every order of some of them in which a thing comes after the arms that hold it."""
    base, out = [c for c in EL if c in have], []
    for p in itertools.permutations(have):
        s = ''.join(p)
        if not ('t' in s and any(a in s and s.index(a) > s.index('t') for a in 'rl')):
            out.append(s)
    out.sort(key=lambda s: sum(base.index(a) > base.index(b) for i, a in enumerate(s) for b in s[i + 1:]))
    return out, np.array([[s.index(c) for c in base] for s in out])


def depth(parts, room):
    """How far each ray of one a px goes before it meets one of the parts, inf where it meets none."""
    (w, h), (ax, ay) = room
    gx, gy = (g.reshape(-1) for g in ground_at((w, h), (ax, ay), 1))
    base = np.stack([GROUND * gx, GROUND * gy, np.zeros_like(gx)], -1)
    out = np.full(len(base), np.inf)
    parts = [p for p in parts if p.bound is not None]
    if not parts:
        return out
    d = point((-TOWARD[0], -TOWARD[1], -TOWARD[2]))
    m = sdf.Model()
    near_, far_ = np.full(len(base), np.inf), np.full(len(base), -np.inf)
    for p in parts:
        m.add(p.name, p.dist, p.mat, p.group and f'{p.layer}:{p.group}', p.blend, p.bound, p.rest)
        c, r = p.bound
        oc = base - np.array(c, float)
        b = along(oc, d)
        disc = b * b - (exact.total(oc * oc, -1) - r * r)
        on = disc > 0
        s = np.sqrt(disc[on])
        near_[on], far_[on] = np.minimum(near_[on], -b[on] - s), np.maximum(far_[on], -b[on] + s)
    live = np.nonzero(near_ < np.inf)[0]
    t = np.where(near_ < np.inf, near_, 0.0)
    for _ in range(80):
        if not len(live):
            break
        dist = m.distance(base[live] + t[live, None] * d)
        done = dist < .03
        out[live[done]] = t[live[done]]
        go = live[~done]
        t[go] += np.maximum(dist[~done] * .95, .02)
        live = go[t[go] <= far_[go]]
    return out


POSE_BY = {}


@functools.lru_cache(maxsize=None)
def body_at(pose_key, f):
    """What does not change with the arms in a stance: the window, and how deep the shoulders, the helm and the rest of the body lie."""
    pose = POSE_BY[pose_key]
    q = Person(pose, f)
    q.plate()
    pads_, sides, d = {'R': [], 'L': []}, iter(SIDES), None
    for p in q.parts:
        n = p.name.split('#')[0]
        if n == 'pauldron':
            d = 'R' if next(sides) == 1 else 'L'
        if d and (n in ('pauldron', 'shoulder_', 'rim_') or n == 'k_eagle'):
            pads_[d].append(p)
    h = Head(pose, f)
    h.visor()
    at = np.array([(*screen(p.bound[0]), p.bound[1] * 1.1547) for p in pads_['R'] + pads_['L'] + h.parts])
    lo, hi = np.floor((at[:, :2] - at[:, 2:]).min(0)).astype(int) - 1, np.ceil((at[:, :2] + at[:, 2:]).max(0)).astype(int) + 1
    room = (int(hi[0] - lo[0]), int(hi[1] - lo[1])), (int(-lo[0]), int(-lo[1]))
    rest = mass(Person(pose, f), plate=True, pads=False).parts
    return room, depth(pads_['R'], room), depth(pads_['L'], room), depth(h.parts, room), depth([p for p in rest if not p.name.startswith('u head')], room)


@functools.lru_cache(maxsize=None)
def arm_depth(s, name, f, room):
    pose = POSES[s][name][0]
    pose.grip = not pose.free
    a = Person(pose, f)
    a.arm_plate(s)
    return depth(a.parts, room)


def one(job):
    """What is wrong in every order, px: [which are there, costs]."""
    piece, name, f = job
    arm_alone = piece.startswith('mail_')
    s0 = 1 if piece == 'mail_r' else -1 if piece == 'mail_l' else side_of(piece, name)
    two = not arm_alone and (name in TWO or name == 'load')
    pose = POSES[s0][name][0]
    pose_key = repr(sorted((k, repr(v)) for k, v in vars(pose).items() if k in ('lean', 'bend', 'nod', 'twist', 'turn', 'lift', 'sway', 'feet', 'hips')))
    POSE_BY.setdefault(pose_key, pose)
    room, R, L, H, B = body_at(pose_key, f)
    D = {'R': R, 'L': L, 'H': H}
    for s in SIDES if two else (s0,):
        D['r' if s == 1 else 'l'] = arm_depth(s, name, f, room)
    if not arm_alone:
        posed, _, hold = pose_of(piece, name, 0)
        solid, over, _ = solid_of(piece, posed, f, name, hold, 0, cutters=False)
        D['t'] = depth([p for p in solid.parts if p.layer == over], room)
    lim = B + .3
    for k in D:                                                            # an arm's and a thing's picture is cut by the body, a shoulder's by what it grows from
        if k != 'H':
            D[k] = np.where(D[k] < (lim if k in 'rlt' else lim + .6), D[k], np.inf)
    if 't' in D:                                                           # and a thing's by the hands on it
        arms = np.min([D[k] for k in 'rl' if k in D], 0)
        D['t'] = np.where(D['t'] < arms + .3, D['t'], np.inf)
    have = ''.join(k for k in EL if k in D)
    M = np.stack([D[k] for k in have])
    M = M[:, exact.total(np.isfinite(M), 0) > 1]
    orders, rank = orders_of(have)
    if not M.shape[1]:
        return [have, [0] * len(orders)]
    there = np.isfinite(M)
    bad = np.where(there, M - M.min(0) > SLACK, False)
    top = (rank[:, :, None] * there[None] + there[None] * 1).argmax(1)       # order by order, which one is seen
    return [have, exact.total(np.take_along_axis(bad, top, 0), 1).tolist()]


def units():
    """What this process's body is measured in: each arm in each pose, each thing in each hold a Warden has it in."""
    out = [(p, n, f) for p in ('mail_r', 'mail_l') for n in POSES[1 if p == 'mail_r' else -1]
           if not n.startswith(NO_WARDENS) and (BODY == 'giant' and '^' not in n or BODY != 'giant' and '-' not in n) for f in FACINGS if f in MIRRORED or not n.endswith('~')]
    for t, hs in HELD.items():
        k = KIND.get(t.removesuffix('_l'))
        if k in ('B', 'T', 'V') or (BODY == 'giant') != t.startswith(XL) and not (BODY == 'giant' and k in ('N', 'C', 'Q')):
            continue
        for h in dict.fromkeys(worn_hold(h, t.removesuffix('_l')) for h in hs if '^' not in h and '-' not in h and not h.startswith(NO_WARDENS)):
            out += [(t, h, f) for f in FACINGS if f in MIRRORED or not h.endswith('~')]
    return out


def measure(jobs=4, new=False, of=(), in_=()):
    js, t = units(), time.time()
    if of:
        js = [j for j in js if j[0] in of and j[1].rstrip('0123456789') in in_]
    elif new:
        known = {k.rsplit('_', 1)[0] for k in OVER['giant' if BODY == 'giant' else 'any']}
        seen = {n for _, n, _ in js if any(k.endswith('_' + n) for k in known)}
        js = [j for j in js if j[1] not in seen]
    with store.pool(jobs) as pool:
        got = pool.map(one, js, chunksize=max(1, len(js) // 64))
    LEFT_AT.mkdir(parents=True, exist_ok=True)
    (LEFT_AT / f'over_{BODY}.json').write_text(json.dumps([[*j, *g] for j, g in zip(js, got)]))
    print(BODY, len(js), f'ways in {time.time() - t:.0f} s; wrong px in the plain order {sum(c[0] for _, c in got)}, at best {sum(min(c) for _, c in got)}')


def after(best, x):
    """What is drawn after an arm or a thing in an order: `r`, `l`, `h`."""
    return ''.join({'R': 'r', 'L': 'l', 'H': 'h'}[c] for c in 'RLH' if best.index(c) > best.index(x)) if x in best else ''


def join(new=False):
    sums, out, was, now, torn = {}, {'any': {}, 'giant': {}}, 0, 0, []
    for p in sorted(LEFT_AT.glob('over_*.json')):
        group = 'giant' if p.stem == 'over_giant' else 'any'
        for t, n, f, have, costs in json.loads(p.read_text()):
            k = group, t, n, f, have
            sums[k] = np.array(costs) + sums.get(k, 0)
    for (group, t, n, f, have), costs in sums.items():
        orders = orders_of(have)[0]
        i = int(np.argmin(costs + np.arange(len(costs)) * 1e-4))               # of equals the one nearest to the plain one
        was, now = was + int(costs[0]), now + int(costs[i])
        said = '|'.join(after(orders[i], x) for x in 'trl') if 't' in have else after(orders[i], 'r' if 'r' in have else 'l')
        if said.strip('|'):
            out[group][f'{t}_{n}_{f}'] = said
        if costs[i] > 12:
            torn.append((int(costs[i]), group, t, n, f, orders[i]))
    for group in out:
        out[group] = dict(sorted(({**OVER[group], **out[group]} if new else out[group]).items()))
    store.table('over.json', out)
    print({g: len(v) for g, v in out.items()}, 'entries; wrong px', was, '->', now)
    for c, *what in sorted(torn, reverse=True)[:14]:
        print(f'  no order is right for {" ".join(what)}: {c} px')


if __name__ == '__main__':
    if 'measure' in sys.argv:
        said = {k: tuple(v.split(',')) for k, v in (a.split('=', 1) for a in sys.argv if '=' in a)}
        measure(new='new' in sys.argv, of=said.get('of', ()), in_=said.get('in', ()))
    elif 'join' in sys.argv:
        join(new='new' in sys.argv)
    else:
        sys.exit(__doc__)
