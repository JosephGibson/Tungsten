"""A lantern: a ring to carry it by, a peaked lid that stands clear of what is under it so the smoke gets out, four posts about a pane with a flame in it, a
foot. It hangs free, so it is built turned to whoever looks and set on whole texels: the same picture from every side, in either hand, at the hip and on
the ground. Along it is down from the fist; its grip is `FOOT_AT` over the ground when it stands."""
import exact
from hook import *
from arms import At

TURNED = 18                              # degrees its near face is off from whoever looks
FOOT_AT = 8.7
LID, EAVES, HEAD, GLASS, FOOT = 2.95, 4.80, 5.75, 5.98, 8.20                  # where each starts, down from the fist
AMB = look.AMBER


def squared(w):
    """The same place with its upper side to the right of whoever looks and across it toward them, moved less than a texel so that its middle falls between two."""
    room = ROOMY[1]
    at = np.array(w.there((0, 0, 0)), float)
    x, y = ((v + r) * TEX for v, r in zip(screen(at), room))
    back = lambda v: (np.asarray(w.into((at + v)[None]))[0] - np.asarray(w.into(at[None]))[0])
    right, up = np.array(sdf.RIGHT, float), np.array((0, 0, 1.0))
    k = 1 / (float(exact.hypot(*np.array(screen(right)))) * TEX)
    move = right * (round(x) - x) * k - up * (round(y) - y) / TEX
    a = w.R[0]
    if exact.by(a, back(np.array((0, 0, -1.0)))) > .9:                              # all but upright: plumb
        a = back(np.array((0, 0, -1.0)))
        a = a / exact.length(a)
    r = back(right)
    r = r - (exact.by(r, a)) * a
    out = At(w.s, w.L, w.into, w.out, w.o + back(move), tuple(a), tuple(r), w.k)
    o = np.array(screen(at + move)) * TEX
    return out, (lambda p: (np.stack(screen(np.moveaxis(p, -1, 0)), -1) * TEX - o))


def lantern(w):
    w, texel = squared(w)
    t = np.asarray(w.into(np.array([sdf.TOWARD]) * 1.0))[0] - np.asarray(w.into(np.zeros((1, 3))))[0]
    near_ = 1.0 if exact.by(t, w.R[2]) >= 0 else -1.0                                # which way across it is toward them
    c_, s_ = math.cos(math.radians(TURNED)), math.sin(math.radians(TURNED))

    def part(name, fn, mat, c, r):
        w.add(name, fn, mat, c, r)
        FIELD[w.s.parts[-1].name] = {'col': lambda p: texel(p)[..., 0], 'row': lambda p: texel(p)[..., 1], 'ridge': ridge}

    def four(q):
        """Down it, and across its two pairs of faces."""
        b, c = q[..., 1], q[..., 2] * near_
        return q[..., 0], b * c_ + c * s_, c * c_ - b * s_

    def ridge(p):
        """How far a place on the lid is from the corner between the near face and the one beside it: over 0 on the near one."""
        _, u, v = four(w.local(p))
        return v - u

    def block(a0, a1, half):
        def d(q):
            a, u, v = four(q)
            return np.maximum(np.maximum(np.abs(u), np.abs(v)) - half, np.maximum(a0 - a, a - a1))
        return d

    def lid(q):
        a, u, v = four(q)
        s = clamp((a - LID) / (EAVES - LID))
        return np.maximum((np.maximum(np.abs(u), np.abs(v)) - .26 - 1.14 * exact.raised(s, 1.25)) * .8, np.maximum(LID - a, a - EAVES))

    def posts(q):
        a, u, v = four(q)
        return np.maximum(np.maximum(np.abs(np.abs(u) - 1.06), np.abs(np.abs(v) - 1.06)) - .17, np.maximum(HEAD - a, a - FOOT))
    ring = lambda q: exact.hypot(exact.hypot((q[..., 0] - 1.67) / 1.08, q[..., 1]) - 1.27, q[..., 2]) - .16
    part('ln_ring', ring, 'iron', (1.67, 0, 0), 1.7)
    part('ln_knob', lambda q: ln(q - np.array((LID - .05, 0, 0))) - .42, 'iron', (LID, 0, 0), .6)
    part('ln_lid', lid, 'iron', (LID + .8, 0, 0), 2.6)
    part('ln_eaves', block(EAVES, EAVES + .20, 1.46), 'dark', (EAVES, 0, 0), 2.4)
    part('ln_neck', block(EAVES, HEAD + .1, .80), 'ln_fire', (EAVES + .4, 0, 0), 1.5)
    part('ln_head', block(HEAD, GLASS, 1.32), 'iron', (HEAD, 0, 0), 2.1)
    part('ln_post', posts, 'iron', (6.5, 0, 0), 2.4)
    part('ln_glass', block(GLASS, FOOT, 1.08), 'ln_fire', (6.6, 0, 0), 2.0)
    part('ln_foot', block(FOOT, FOOT_AT, 1.42), 'iron', (FOOT + .3, 0, 0), 2.3)


listing.THINGS['lantern'] = lantern
for n_ in ('lantern', 'lantern_l', 'st_lantern'):
    named(n_)

# ---- its marks, a texel each: rows down from the fist, columns to either side of its middle
FIRE = AMB + ('#fff6d8',)
made(ln_fire=M(FIRE, 0, 5, gloss=0, glow=True))
NEAR = {20: '233332', 21: '234432', 22: '245542', 23: '345543', 24: '------', 25: '223322', 26: '112211'}       # from column -4, and what the face beside it shows from column 3
SIDE = {19: '22', 20: '23', 21: '33', 22: '33', 23: '--', 24: '22', 25: '11'}


@paints('ln_glass', 'ln_neck')
def _(P):
    g, n = P.on('ln_glass'), P.on('ln_neck')
    r, c = np.floor(P.field('row')).astype(int), np.floor(P.field('col')).astype(int)
    P.as_(g | n, 'ln_fire')
    P.place[g] = 1
    P.place[n] = np.where(np.abs(c[n] + 1.5) < 1, 3, 2)
    for rows, first in (NEAR, -4), (SIDE, 3):
        for j, row in rows.items():
            for i, k in enumerate(row):
                m = g & (r == j) & (c == first + i)
                if k == '-':
                    P.as_(m, 'dark')
                P.place[m] = (2 if first < 0 else 1) if k == '-' else int(k)


@paints('ln_ring', 'ln_knob', 'ln_lid', 'ln_eaves', 'ln_head', 'ln_post', 'ln_foot')
def _(P):
    r, c = np.floor(P.field('row')), np.floor(P.field('col'))
    lit = c < 0
    P.place[P.on('ln_ring', 'ln_knob')] = 4
    P.place[P.on('ln_ring', 'ln_knob') & lit] = 5
    P.place[P.on('ln_ring') & (c == -5) & (r > 3)] = 6
    lid, k = P.on('ln_lid'), P.field('ridge')
    near_ = lid & (k > 0)
    P.place[lid] = 2
    P.place[near_] = 4
    P.place[near_ & (c < -1)] = 5
    P.place[near_ & (k < .42)] = 5
    P.place[near_ & (r == 9)] = 6
    P.place[near_ & (r == 13) & (k > .42)] -= 1                            # sheets lapped over one another
    P.place[lid & (k <= 0) & (r > 11) & (r < 14) & (c > 3)] = 3
    P.as_(near_ & (r > 13) & (np.abs(c + 3) < 2) & (P.fbm(.5, 5) > .5), 'rusted')
    P.place[P.on('ln_eaves')] = 3
    P.place[P.on('ln_eaves') & lit] = 6
    head, foot, post = P.on('ln_head'), P.on('ln_foot'), P.on('ln_post')
    P.place[head] = np.where(lit, 4, 3)[head]
    P.place[post] = np.where(c < 0, 4, 3)[post]
    P.place[foot] = np.where(lit, 4, 3)[foot]
    P.place[foot & (r > 26)] = 2


@ends('lantern', 'lantern_l', 'st_lantern')
def _(E):
    """Its outline is one texel wide toward the light, as everyone's."""
    hit = E.frame.hit
    by = lambda dy, dx: ink.beside(hit, dy, dx, False)
    near_ = by(0, 1) | by(0, -1) | by(1, 0) | by(-1, 0)
    shade = by(0, -2) | by(-2, 0) | by(-1, -1)                             # the thing is to the left of it or over it
    out = ~hit & ~near_ & ~shade & (E.img[..., 3] > 0)
    E.img[out], E.nrm[out], E.glow[out] = 0, 0, False
