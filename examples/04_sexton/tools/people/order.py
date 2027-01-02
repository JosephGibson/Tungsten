"""Of two things in two hands, whose is drawn first: `order.json`.

A value is the arm whose thing is drawn first, `r` or `l`; a capital is drawn
even before the near arm and the head, as what is wholly beyond the body is. It
is measured once for every pair of holds the actions put together, in every
facing, from how near each is where they lie over one another.

    python3 -B tools/people/order.py            what the table lacks
    python3 -B tools/people/order.py sword,mace shield      those again

The table is the one the accepted people were put together by: what is in it
stays as it is until it is named.
"""
import sys
import time

import exact
import fast
import store
from bake import *
from compose import ORDER, plan
from fast import TOWARD, point

WAIT, K = 70, 1                                                            # steps of a ray, and rays a px
RAY = point((-TOWARD[0], -TOWARD[1], -TOWARD[2]))                           # from the eye
OFFS = ('shield', 'claw', 'lantern', 'slugger', 'revolver', 'beampistol')
BOTH = 'LHMXBV'                                                            # kinds that leave no hand for anything else


def depth(s, layers, room=ROOMY):
    return fast.trace(s.model(layers), *room, texels=K, steps=WAIT).depth


def thing(job):
    """How near a held thing is, by px of the roomy frame: less is nearer."""
    piece, hold, facing = job
    pose, _, h = pose_of(piece, hold, 0)
    s, over, _ = solid_of(piece, pose, facing, hold, h, 0, cutters=False)
    return job, (depth(s, (over,)), s.b.at('chest', SHOULDER[side_of(piece, hold)]))


def arm(job):
    """The two halves of an arm in a pose."""
    side, name, facing = job
    pose, _ = POSES[side][name]
    out = []
    for bones in (('up',), ('fore', 'hand')):
        h = Held(pose, facing, side)
        h.arms((side,))
        h.parts = [q for q in h.parts if q.name.split('#')[0].rstrip('1-') in bones]
        out.append(depth(h, ('under',)))
    return job, (out[0], out[1], h.b.at('chest', SHOULDER[side]))


def body(job):
    clip, k, facing = job
    s = mass(Person(CLIPS[clip].poses[k], facing))
    return job, (depth(s, ('under',)), {q: s.b.at('chest', SHOULDER[q]) for q in SIDES})


def moved(d, was, to):
    """A picture hung on another shoulder: as far across and down, and as much nearer as that one is higher."""
    a, b = screen(was), screen(to)
    dx, dy = round((b[0] - a[0]) * K), round((b[1] - a[1]) * K)
    out = np.full(d.shape, np.inf)
    H, W = d.shape
    ys, xs = slice(max(dy, 0), min(H + dy, H)), slice(max(dx, 0), min(W + dx, W))
    out[ys, xs] = d[slice(max(-dy, 0), min(H - dy, H)), slice(max(-dx, 0), min(W - dx, W))]
    return out + (to[2] - was[2]) / RAY[2]


def nearer(a, b):
    """(how many px `a` is over `b` on less those `b` is over `a` on, how many both are on)."""
    both = np.isfinite(a) & np.isfinite(b)
    over = int(exact.total(a[both] < b[both]))
    return 2 * over - int(exact.total(both)), int(exact.total(both))


def pairs(tools=None, offs=None):
    """Every pair of holds the actions put together: {its key: (clip, k, facing, right arm, left arm, hands)}"""
    out = {}
    for tool in tools or [t for t in RIGHT if KIND[t] not in BOTH and not t.startswith(XL)] + ['hammer']:      # the champion's own go by these too
        for off in offs or OFFS:
            if off == 'shield' and KIND[tool] not in SHIELDED:
                continue
            kind = KIND[tool]
            acts = ACTS[AS_BROAD.get(kind, kind) if off == 'shield' else kind]
            states = [dict(state='held'), dict(state='ready'), dict(state='held', move='walk')]
            states += [dict(act=v, step=i) for v in ('light', 'heavy', 'shot', 'strike') for i in range(len(acts.get(v, ())))]
            for st in states:
                for f in FACINGS:
                    for west in (False, True) if off == 'shield' and f in MIRRORED else (False,):
                        (clip, k), R, L, hands, _, _ = plan(tool=tool, off=off, west=west, **st)
                        if len(hands) == 2:
                            (t, h), (o, i) = hands
                            out.setdefault(f'{t}_{h}|{o}_{i}|{f}', (clip, k, f, R, L, hands))
    return out


def measured(asked, jobs=4):
    """({key: whose first}, [(px in doubt, px both are on, key)]) of some pairs."""
    things = {(t, h, v[2]) for v in asked.values() for t, h in v[5]}
    arms = {(s, v[3] if s == 1 else v[4], v[2]) for v in asked.values() for s in SIDES}
    bodies_ = {v[:3] for v in asked.values()}
    with store.pool(jobs) as pool:
        T = dict(pool.imap_unordered(thing, sorted(things), chunksize=4))
        A = dict(pool.imap_unordered(arm, sorted(arms), chunksize=4))
        B = dict(pool.imap_unordered(body, sorted(bodies_), chunksize=2))
    out, torn = {}, []
    for key, (clip, k, f, R, L, hands) in asked.items():
        trunk, at = B[clip, k, f]
        side = {}
        for t, h in hands:
            s = side_of(t, h)
            d, was = T[t, h, f]
            up, fore, was2 = A[s, R if s == 1 else L, f]
            side[s] = moved(d, was, at[s]), moved(up, was2, at[s]), moved(fore, was2, at[s])
        score = met = 0
        for a, b in ((0, 0), (0, 2), (2, 0)):                               # thing on thing, thing on the other's forearm, forearm on the other's thing
            n, m = nearer(side[1][a], side[-1][b])
            score, met = score + n, met + m
        if met < 6:                                                        # they do not meet: the nearer shoulder's last
            score = (at[1][0] + at[1][1]) - (at[-1][0] + at[-1][1]) or 1
        first = -1 if score > 0 else 1                                       # the right is the nearer: the left first
        if met > 30 and abs(score) < .5 * met:
            torn.append((met - abs(score), met, key))
        n, m = nearer(side[first][0], np.minimum(trunk, side[-first][1]))      # over the body, and over the nearer side's upper arm
        out[key] = {1: 'r', -1: 'l'}[first] if n >= 0 or m < 12 else {1: 'R', -1: 'L'}[first]
    return out, torn


def main():
    t, asked = time.time(), pairs(*[a.split(',') for a in sys.argv[1:]])
    if not sys.argv[1:]:
        asked = {k: v for k, v in asked.items() if k not in ORDER}
    got, torn = measured(asked) if asked else ({}, [])
    store.table('order.json', {**ORDER, **got})
    print(f'{len(asked)} pairs in {time.time() - t:.0f} s;', {v: list(got.values()).count(v) for v in 'rlRL'}, sum(ORDER.get(k) not in (None, v) for k, v in got.items()), 'of them otherwise than they were')
    for row in sorted(torn, reverse=True)[:14]:
        print('  neither is over the other:', *row)


if __name__ == '__main__':
    main()
