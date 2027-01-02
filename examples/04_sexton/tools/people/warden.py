"""A Warden's plate and helm, marked with the eagle: forms swell, edges stay hard.
"""
import exact
import functools
from shapes import *


def relief(self, L, kind, bone, c, across, up, k, base, high, r, mat='gilt'):
    """An emblem that lies on `base` and follows it, `high` off it."""
    c, A = np.array(c, float), np.array(unit(across))
    n = np.array(unit(tuple(np.cross(A, np.array(up, float)))))
    U = np.cross(n, A)
    f = OUTLINES[kind]

    def dist(q):
        p = q - c
        return np.maximum(np.maximum(f((exact.by(p, A)) / k, (exact.by(p, U)) / k) * k, base(q) - high), -(exact.by(p, n)) - 2.2) * .85
    self.add(L, 'k_' + kind, bone, dist, mat, (tuple(c), r))
    self.bears(kind, c, A, U, k, f)


def plate(self):
    """A Warden: fired plate over a black suit."""
    L = 'plate'
    self.neck(L)
    self.add(L, 'suit', 'chest', lambda p: self.trunk(p) - T1, 'quilt', ((0, 0, 26.5), 9.8), free=True)
    for s in SIDES:
        self.add(L, 'suit', f'thigh{s}', lambda p, s=s: self.leg(s, p) - .4, 'quilt', ((2.2 * s, 0, 11.5), 12), free=True)
    # the breast: a swell under four faces about a keel, a yoke let into the top
    c = (0, -.3, 30.5)
    B = [((.36, .88, .30), 3.62), ((.34, .90, -.27), 3.62), ((.80, .58, .10), 4.1), ((.80, .58, -.14), 4.12), ((1, 0, 0), 4.2), ((.75, -.66, 0), 3.9),
         ((.12, -.99, 0), 3.05), ((.30, .16, .94), 3.25), ((.44, 0, -.90), 4.35)]
    cut_, swell = hull(c, B), E((0, -.1, 30.2), (4.75, 3.95, 5.0))
    breast = lambda q: np.maximum(blend(cut_, swell, .5)(q), np.maximum(26.0 + .30 * np.abs(q[..., 0]) - q[..., 2], q[..., 2] - 33.7)) * .92
    self.add(L, 'breast', 'chest', breast, 'ceramic', ((0, 0, 30), 6.6))
    self.add(L, 'yoke_', 'chest', both(lambda q: blend(cut_, swell, .5)(q) - .26, lambda q: 32.15 + .42 * np.abs(q[..., 0]) - q[..., 2], lambda q: np.abs(q[..., 0]) - 3.3, lambda q: q[..., 2] - 33.9), 'ceramic2', ((0, 0, 32.6), 4.4))
    relief(self, L, 'eagle', 'chest', (0, 3.4, 29.75), X, Z, 2.85, breast, .34, 4.2)
    def gorget(q):
        x, y, z = q[..., 0], q[..., 1] + .35, q[..., 2]
        wall = blend(lambda: section(x, y, exact.interp(z, [33.0, 35.4], [2.45, 2.8]), exact.interp(z, [33.0, 35.4], [2.75, 3.1])), lambda: exact.hypot(x, y) - exact.interp(z, [33.0, 35.4], [2.6, 2.9]))()
        return np.maximum(np.maximum(np.abs(wall) - .32, 32.6 - z), z - 34.85 + .15 * y) * .85
    self.add(L, 'gorget', 'chest', gorget, 'ceramic', ((0, -.3, 34.2), 4.3))
    self.add(L, 'hollow', 'chest', sdf.cylinder((0, -.35, 33.2), (0, -.35, 33.9), 2.6), 'ink', ((0, -.3, 33.6), 3.0))
    def lames(q):
        x, y, z = q[..., 0], q[..., 1] - .05, q[..., 2]
        k = np.mod((z - 22.5) / 1.5, 1.0)
        ax, ay = np.abs(x), np.abs(y)
        g = .46 * (1 - k)
        d = np.maximum(np.maximum(ax - 3.72, ay - 2.98), np.maximum((ax * .36 + ay * .93) - 3.12, (ax * .74 + ay * .67) - 3.48))
        d = .5 * d + .5 * (exact.hypot(x / 3.72, y / 3.05) - 1) * 3.2
        return np.maximum(np.maximum(d - g, 22.0 - z), z - 27.0) * .72
    self.add(L, 'lames', 'chest', lames, 'ceramic2', ((0, 0, 24.7), 6.0))
    def belt(q):
        ax, ay, z = np.abs(q[..., 0]), np.abs(q[..., 1] - .02), q[..., 2]
        d = np.maximum(np.maximum(ax - 4.0, ay - 3.3), (ax * .72 + ay * .69) - 3.85)
        return np.maximum(d, np.abs(z - 21.9) - .85)
    self.add(L, 'belt', 'hips', belt, 'black', ((0, 0, 21.9), 5.6))
    self.add(L, 'buckle', 'hips', hull((0, 3.45, 21.9), [((0, 1, 0), .5), ((0, -1, 0), .5), ((1, 0, 0), 1.35), ((0, 0, 1), 1.05), ((0, 0, -1), 1.05), ((.7, 0, .7), 1.4), ((.7, 0, -.7), 1.4)]), 'gilt', ((0, 3.45, 21.9), 1.9))
    for x, y in ((3.0, 2.75), (-4.35, .9), (4.2, -1.5), (-2.4, -3.15)):
        a = math.atan2(y, x) + math.pi / 2
        rows = ((math.cos(a), math.sin(a), 0.), (-math.sin(a), math.cos(a), 0.), Z)
        r = math.hypot(x, y)
        p = (x * (1 + .5 / r), y * (1 + .5 / r), 21.2)
        self.add(L, 'pouch', 'hips', cornered(p, (.95, .6, 1.2), .12, rows), 'black', (p, 1.8))
        self.add(L, 'flap__', 'hips', cornered(plus(p, (0, 0, .8)), (1.05, .72, .42), .08, rows), 'strap', (plus(p, (0, 0, .8)), 1.5))
    giant, low = BODY == 'giant', self.legs[1][2][2] <= 17.5 - DOWN_
    half = 1.65 * BUILD['x'][1]                                               # as wide as the hips are, so that its trim runs at its edges on every body
    crouched = low and abs(self.legs[1][1][2] - self.legs[-1][1][2]) > 5.5 * LEGS and self.legs[1][2][2] < 12
    def loin(p):
        """The law's cloth, before and behind. In a low pose, and between the champion's legs, its thickness is seen: there it is a strip and no block."""
        o = self.own(p)
        m = self.b.own_at('hips', PELVIS)
        d = self.sheath(p, 9.0, 22.2, lambda t: 3.2 + .85 * t, follow=.8, folds=.10, waves=7, wind=1.6, over=1.05, sheet=.5 * (giant or low))
        if crouched:                                                     # ahead it hangs from the belt to the ground between one knee and the other
            _, by, bz = self.b.own_at('hips', (0, 3.45, 21.9))
            way = ((by + .1, bz + .5), (by + 1.3, bz - .5), (by + 2.0, bz - 2.2), (by + 2.3, bz - 5.0), (by + 2.1, .3))
            hung = functools.reduce(np.minimum, (seg2(o[..., 1], o[..., 2], a, b)[0] for a, b in zip(way, way[1:]))) - .27
            d = np.minimum(np.maximum(d, o[..., 1] - m[1]), hung)
        return np.maximum(d, np.abs(o[..., 0] - m[0]) - half) * .9
    self.add(L, 'loin', 'hips', loin, 'lawcloth', ((0, 0, 16), 10.5), free=True)
    for s in SIDES:
        t = f'thigh{s}'
        self.add(L, 'tasset', t, slab((2.9 * s, 2.75, 18.2), (.34 * s, .92, .16), 1.6, .36, 2.9, cut_=1.7, low=3.4), 'ceramic', ((2.9 * s, 2.8, 18), 4.0))
        self.add(L, 'tasset', t, slab((4.55 * s, .1, 17.9), (.97 * s, 0, .22), 2.05, .38, 3.2, cut_=2.0, low=3.7), 'ceramic', ((4.5 * s, .1, 17.8), 4.6))
        self.add(L, 'tasset', t, slab((2.6 * s, -2.55, 18.4), (.30 * s, -.93, .14), 1.6, .34, 2.6, cut_=1.6, low=3.0), 'ceramic2', ((2.6 * s, -2.6, 18.2), 3.8))
        knee = hull((2.25 * s, 1.0, 11.5), [((.52, .74, .42), 1.45), ((.52, .74, -.42), 1.45), ((1, 0, 0), 1.72), ((0, -1, 0), 1.3), ((0, .1, 1), 2.15), ((0, .1, -1), 2.05)])
        self.add(L, 'knee', f'shin{s}', blend(knee, E(plus(KNEE[s], (0, .75, .1)), (1.85, 1.6, 2.1)), .55), 'ceramic', ((2.25 * s, 1.2, 11.5), 2.9))
        def greave(q, s=s):
            z = q[..., 2]
            k = clamp((z - 2.0) / 7.7)
            x_, dy = q[..., 0] * s - (2.35 - .10 * k), q[..., 1] + .4 - .95 * k
            ax = np.abs(x_)
            g = .24 * ramp(z, 8.0, 9.8)
            d = np.maximum(np.maximum(.62 * ax + .785 * dy - (1.22 + .52 * k), ax - (1.36 + .50 * k)), np.maximum(.66 * ax - .75 * dy - (1.36 + .52 * k), -dy - (1.40 + .46 * k)))
            d = .5 * d + .5 * (exact.hypot(x_, dy * .94) - (1.45 + .52 * k) - .30 * exact.exp(-exact.sq(x_ / .6)) * ramp(dy, 0, 1.2))
            return np.maximum(np.maximum(d - g, 2.3 - z), z - 9.9 + .25 * ax) * .88
        self.add(L, 'greave', f'shin{s}', greave, 'ceramic', ((2.3 * s, 0, 6), 5.6))
        toe = hull((2.5 * s, .7, .9), [((.10, .40, .91), 1.08), ((.97, 0, .24), 1.48), ((.66, .75, .05), 2.62), ((0, 1, .1), 2.75), ((0, -1, .12), 2.3), ((.7, -.7, .1), 2.4), ((0, 0, -1), .55), ((0, 0, 1), 1.9)])
        self.add(L, 'sabaton', f'foot{s}', blend(toe, sdf.cone((2.35 * s, -.8, 1.35), (2.62 * s, 2.75, 1.05), 1.5, 1.22), .45), 'ceramic2', ((2.5 * s, .9, 1.4), 3.9))
        self.add(L, 'sole', f'foot{s}', hull((2.5 * s, .9, .3), [((0, 0, 1), .32), ((0, 0, -1), .3), ((1, 0, 0), 1.45), ((0, 1, 0), 2.9), ((0, -1, 0), 2.5), ((.7, .7, 0), 2.7)]), 'sole', ((2.5 * s, .9, .3), 3.6))
        # the shoulder: a dome with one long flat down its outer side, cut off square below; the law's rim standing off its foot
        c = (5.05, -.45, 31.35)
        S = [((.36, 0, .933), 2.12), ((1, 0, 0), 2.36), ((0, 1, 0), 2.5), ((0, -1, 0), 2.56), ((-1, 0, 0), 1.42)]
        foot = ((-.24, 0, -.97), 1.90)
        dome = E((4.85 * s, -.45, 31.05), (3.05, 3.20, 3.45))
        def cap(q, s=s, dome=dome, grow=0.0):
            return blend(hull(c, S, s), dome, .52)(q) - grow
        self.add(L, 'pauldron', 'chest', both(cap, hull(c, [foot, ((-1, 0, 0), 1.6)], s)), 'ceramic', ((4.95 * s, -.4, 31.4), 4.1))
        self.add(L, 'shoulder_', 'chest', both(lambda q, cap=cap: cap(q, grow=.30), hull(c, [((-.30, 0, -.95), .10), ((-1, 0, 0), 1.6)], s)), 'ceramic', ((4.95 * s, -.4, 32.2), 3.9))
        self.add(L, 'rim_', 'chest', both(lambda q, cap=cap: cap(q, grow=.36), hull(c, [foot, ((.24, 0, .97), -.95), ((-1, 0, 0), 1.6)], s)), 'law', ((5.1 * s, -.4, 30.0), 4.0))
        if s == 1:                                                       # the arm that strikes bears it too
            relief(self, L, 'eagle', 'chest', (7.3, -.45, 31.55), (0, 1, 0), (-.30, 0, .95), 1.95, cap, .56, 3.1)
    self.add(L, 'haute', 'chest', slab((-3.35, -.2, 34.3), (-.94, .12, .30), 2.1, .30, 1.8, cut_=0, low=1.3), 'ceramic2', ((-3.35, -.2, 34.5), 3.0))
    # what feeds it, on the back
    pack = hull((0, -4.2, 29.7), [((0, -1, 0), 1.45), ((0, 1, 0), 1.4), ((1, 0, 0), 2.55), ((.75, -.66, 0), 2.45), ((0, 0, 1), 2.7), ((0, -.6, .8), 2.65), ((0, 0, -1), 2.6), ((0, -.6, -.8), 2.55)])
    self.add(L, 'feed', 'chest', pack, 'iron', ((0, -4.2, 29.7), 4.2))
    for s in SIDES:
        self.add(L, 'vent', 'chest', beam((1.45 * s, -4.5, 31.2), (1.45 * s, -5.0, 34.6), .82, cut_=1.1), 'iron', ((1.45 * s, -4.75, 32.9), 2.3))
        self.add(L, 'vent_in', 'chest', beam((1.45 * s, -4.98, 34.4), (1.45 * s, -5.02, 34.8), .5), 'ink', ((1.45 * s, -5.0, 34.6), .8))
        self.add(L, 'hose_', 'chest', sdf.capsule((2.3 * s, -4.4, 28.4), (3.9 * s, -1.6, 26.6), .42), 'rubber', ((3.1 * s, -3, 27.5), 2.3))
    self.add(L, 'lamp', 'chest', cornered((0, -5.6, 30.4), (.95, .2, .32), .03), 'redlit', ((0, -5.6, 30.4), 1.1))
    self.add(L, 'aerial', 'chest', sdf.capsule((-2.2, -4.5, 31.0), (-2.6, -4.9, 42.6), .19), 'iron', ((-2.4, -4.7, 36.8), 6.2))
    w = self.on_front(-2.55, 30.4, 1.55)
    self.add(L, 'seal', 'chest', sdf.cylinder(plus(w, (0, -.3, 0)), plus(w, (0, .3, 0)), .7, .1), 'wax', (w, 1.0))
    self.add(L, 'verse', 'chest', cornered(plus(w, (-.05, .05, -1.9)), (.52, .16, 1.6), .03), 'paper', (plus(w, (0, .05, -1.9)), 1.9))
    return self


def arm_plate(self, s):
    """A Warden's arm, from under the pauldron: two bands, a cop, a vambrace
    with a plate on it, a fist."""
    L = 'arm'
    thick = (lambda k: .45 - 1.2 * ramp(k, .45, .0)) if BODY == 'giant' else .45          # the champion's arm is as stout as their shoulder is high: it narrows under the pad, and does not come through it
    self.add(L, 'suit', f'up{s}', lambda p, s=s: self.sleeve(s, p, thick, 1.95), 'quilt', ((5.8 * s, -.4, 26), 8.6), free=True)
    a0, a1 = SHOULDER[s], ELBOW[s]
    self.add(L, 'under lame', f'up{s}', beam(mix(a0, a1, .26), mix(a0, a1, .56), 1.98, 2.12, cut_=1.10), 'ceramic2', (mix(a0, a1, .41), 3.0))
    self.add(L, 'under lame', f'up{s}', beam(mix(a0, a1, .54), mix(a0, a1, .80), 1.72, 1.86, cut_=1.10), 'ceramic2', (mix(a0, a1, .67), 2.8))
    cop = hull((5.5, -.95, 25.7), [((.74, -.50, .44), 1.50), ((.74, -.50, -.44), 1.50), ((-.55, -.70, .44), 1.45), ((-.55, -.70, -.44), 1.45), ((0, 1, 0), 1.5), ((1, 0, 0), 1.75), ((-1, 0, 0), 1.6), ((0, 0, 1), 1.75), ((0, 0, -1), 1.75)], s)
    self.add(L, 'elbow', f'fore{s}', blend(cop, E((5.5 * s, -.95, 25.7), (1.75, 1.7, 1.75)), .5), 'ceramic', ((5.5 * s, -.95, 25.7), 2.6))
    e, w, f, d, n = self.limb_axes(s)
    self.add(L, 'vambrace', f'fore{s}', beam(mix(e, w, .22), mix(e, w, .93), 1.80, 1.38, cut_=1.09), 'ceramic', (mix(e, w, .57), 3.4))
    o = plus(mix(e, w, .55), (1.62 * s, 0, 0))
    self.add(L, 'vamplate', f'fore{s}', cornered(o, (.34, 1.75, .85), .16, (X, d, n)), 'ceramic', (o, 2.3))
    self.add(L, 'glove', f'fore{s}', beam(plus(f, times(d, -1.15)), plus(f, times(d, 1.15)), 1.42, 1.25, ratio=.78, cut_=1.14), 'black', (f, 2.4), 'g%d' % s, .1)
    self.add(L, 'thumb', f'fore{s}', beam(plus(w, (-.55 * s, .75, -.2)), plus(plus(f, times(d, .8)), (-.6 * s, 1.1, .1)), .52), 'black', (f, 2.9), 'g%d' % s, .1)
    self.add(L, 'knuckles', f'fore{s}', cornered(plus(f, (1.18 * s, .1, .1)), (.36, .95, .85), .10, (X, d, n)), 'ceramic', (plus(f, (1.15 * s, .1, .1)), 1.5))
    return self


def visor(self):
    """A Warden's helm: a bell of a crown with its sides pressed flat, a
    straight comb, a hard brow over a lit slit, a prow of a mask."""
    L, b = 'hat', 'head'
    c = (0, .05, 38.7)
    C = [((1, 0, 0), 2.80), ((.12, .12, .985), 3.02), ((0, .80, .60), 3.10), ((.10, .99, 0), 3.02), ((.74, .67, 0), 3.34), ((.74, -.67, 0), 3.30), ((.06, -.98, .12), 3.0), ((0, 0, -1), 2.75)]
    flat_ = hull(c, C)

    def bell(q):
        x, y, z = q[..., 0], q[..., 1] - .1, q[..., 2]
        prof = exact.interp(z, [34.8, 36.4, 38.0, 39.4, 40.4, 41.3, 42.0, 42.5], [3.10, 3.06, 3.10, 3.02, 2.74, 2.18, 1.30, .2])
        return np.maximum(exact.hypot(x, y * .95) - prof, z - 42.5) * .8
    crown = blend(flat_, bell, .55)
    self.add(L, 'dome', b, both(crown, hull(c, [((0, .52, -.854), 1.62), ((0, 0, -1), 2.75)])), 'ceramic', ((0, 0, 38.8), 5.2))
    self.add(L, 'slit', b, both(lambda q: crown(q) - .12, lambda q: 37.1 + .06 * np.abs(q[..., 0]) - q[..., 2], lambda q: q[..., 2] - 38.6, lambda q: .2 - q[..., 1]), 'redlit', ((0, 1.6, 37.9), 3.6))
    jaw_ = hull((0, .3, 36.4), [((.52, .85, -.06), 2.72), ((.86, .51, 0), 3.0), ((1, 0, 0), 2.86), ((0, .30, -.95), 2.05), ((.55, .3, -.78), 2.45), ((0, -1, 0), 1.6)])
    self.add(L, 'mask', b, both(blend(jaw_, E((0, .75, 36.3), (2.85, 2.75, 2.5)), .45), lambda q: (-.12 * np.abs(q[..., 0]) - .30 * (q[..., 1] - .3) + .947 * (q[..., 2] - 36.4) - (-.02))), 'ceramic2', ((0, .8, 36.3), 4.0))
    brow = hull((0, .5, 39.3), [((.36, .93, 0), 3.0), ((.80, .60, 0), 3.22), ((1, 0, 0), 3.10), ((.10, .42, .90), 1.25), ((-.10, .30, -.95), 1.15), ((0, -1, 0), .9)])
    self.add(L, 'brow_', b, both(blend(brow, lambda q: crown(q) - .50, .45), hull((0, .5, 39.3), [((.10, .42, .90), 1.25), ((-.10, .30, -.95), 1.15), ((0, -1, 0), .9)])), 'ceramic', ((0, 1.6, 39.6), 4.2))
    fin = hull(c, [((0, .12, .985), 3.62), ((0, .957, .29), 3.40), ((0, -.98, .12), 2.9), ((0, 0, -1), -1.0)])
    self.add(L, 'crest', b, both(blend(fin, lambda q: crown(q) - .66, .45), lambda q: np.abs(q[..., 0]) - .5, lambda q: 39.9 - q[..., 2] - .5 * (q[..., 1] < -1)), 'law', ((0, 0, 41.0), 4.6))
    self.add(L, 'nape', b, both(slab((0, -2.75, 35.9), (0, -.86, .51), 2.7, .34, 1.5, cut_=0, low=1.35), lambda q: exact.hypot(q[..., 0], q[..., 1] + .3) - 3.6), 'ceramic2', ((0, -2.8, 35.8), 3.4))
    for s in SIDES:
        self.add(L, 'earcup', b, beam((2.7 * s, .1, 38.0), (3.75 * s, .1, 38.0), 1.32, up=Z, cut_=1.14), 'iron', ((3.2 * s, .1, 38.0), 2.0))
        self.add(L, 'earmesh', b, beam((3.4 * s, .1, 38.0), (3.88 * s, .1, 38.0), .78, up=Z, cut_=1.14), 'brass', ((3.66 * s, .1, 38.0), 1.2))
        self.add(L, 'cheekbar', b, slab((2.62 * s, 1.55, 36.1), (.86 * s, .50, 0), .95, .30, 1.35), 'ceramic', ((2.6 * s, 1.55, 36.1), 1.8))
    return self


Person.plate, Person.arm_plate, Head.visor = plate, arm_plate, visor
