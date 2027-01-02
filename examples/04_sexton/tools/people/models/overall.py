"""The works' suit: buttoned across, pockets with flaps, a belt of its own, padded knees, a number sewn on the back, a rag out of a pocket,
and soot to the thighs."""
from cloth import *
from look import CLOTH
import exact
import skull as S_
BELT_Z = 23.1


@draws(Person, 'overall')
def overall(self):
    L, C = 'overall', 'cloth'

    def body(p):
        q = self.q('chest', p)
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        u = about(q)
        blouse = .42 * exact.exp(-exact.sq((z - BELT_Z - 1.55) / 1.0)) - .10 * exact.exp(-exact.sq((z - BELT_Z) / .5))
        g, k = pleat(u, 13, 2.1, .5)
        fold = .26 * k * (1 - g) * np.sqrt(FOLDK) * ramp(z, 28.4, 25.0)
        lap = .13 * ((x < 1.05) & (y > 0) & (z > BELT_Z)) - .0
        pk = np.maximum(np.abs(np.abs(x) - 2.15) - .98, np.abs(z - 28.55) - 1.0)
        fl = np.maximum(np.abs(np.abs(x) - 2.15) - 1.10, np.abs(z - 29.55) - .42)
        pocket = np.where(y > .4, .12 * (pk < 0) + .20 * (fl < 0), 0)
        fold = fold * np.where(y < 0, ramp(np.abs(x), 2.4, 3.2) + ramp(z, 26.4, 25.4), 1.0).clip(0, 1)                    # it lies flat under the number
        d = np.maximum(self.trunk(p) - np.maximum(T1 + .08 + blouse - fold, .37) - lap - pocket, z - 33.6)
        return d * .75
    self.add(L, 'ov_body', 'chest', body, C, ((0, 0, 26.5), 9.9), 'o', .6, free=True)

    def collar(q):
        r = exact.hypot(q[..., 0], q[..., 1] + .35)
        flare = .22 * ramp(q[..., 2], 33.4, 34.9)
        return np.maximum(np.maximum(np.abs(r - 2.02 - flare) - .30, 32.7 - q[..., 2]), q[..., 2] - 34.85 + .95 * ramp(q[..., 1], .6, 2.0)) * .85
    self.add(L, 'ov_collar', 'chest', collar, C, ((0, -.3, 33.7), 3.2))
    for s in SIDES:
        bent = self.knee_bend(s)

        def leg(p, s=s, bent=bent):
            qs, qt = self.q(f'shin{s}', p), self.q(f'thigh{s}', p)
            z = qs[..., 2]
            a = exact.angle(qs[..., 0] - 2.3 * s, qs[..., 1])
            bunch = .66 * exact.exp(-exact.sq((z - 8.9) / 1.0))
            rings = .17 * (np.abs(exact.cos(1.75 * z + .55 * exact.sin(a) + .4)) - .6) * exact.exp(-exact.sq((z - 9.2) / 1.9))
            back = (.12 + .22 * bent) * (np.abs(exact.cos(1.9 * z + .5 * a)) - .6) * exact.exp(-exact.sq((z - 11.6) / 1.5)) * (qs[..., 1] < .4)
            pad = .20 * ((np.abs(z - 11.75) < 1.75) & (qs[..., 1] > .55) & (np.abs(qs[..., 0] - 2.25 * s) < 1.15))
            zt = qt[..., 2]
            pull = .12 * (np.abs(exact.cos(1.1 * zt + 1.4 * (qt[..., 0] * s))) - .5) * ramp(zt, 14.5, 18.5)
            g = .44 + bunch + rings + back + pad + pull + .12 * ramp(zt, 14, 19)
            return np.maximum(self.leg(s, p) - g, np.where(self.shin[s](qs) < self.thigh[s](qt) + .3, 7.9 + .25 * exact.sin(3 * a) - z, -1.0)) * .75     # it ends down the shin, however sharply the knee is bent
        self.add(L, 'ov_leg', f'thigh{s}', leg, C, ((2.2 * s, .2, 15), 9.4), 'o', .5, free=True)
    def on_thigh(p, grow, y0, z0, h):                                         # a pocket sewn on the thigh, its flap down: on the cloth, however the leg is thick
        q = self.q('thigh1', p)
        return np.maximum(self.leg(1, p) - grow, np.maximum(np.maximum(np.abs(q[..., 1] - .15 - y0) - 1.15 - (.10 if h < 1 else 0), np.abs(q[..., 2] - z0) - h), 2.4 - q[..., 0])) * .8
    self.add(L, 'ov_pocket', 'thigh1', lambda p: on_thigh(p, .82, 0, 16.2, 1.45), C, ((3.7, .15, 16.3), 2.6), free=True)
    self.add(L, 'ov_flap', 'thigh1', lambda p: on_thigh(p, 1.02, 0, 17.35, .50), C, ((3.8, .15, 17.4), 2.2), free=True)
    by_the_neck(self, S_.neck_of)
    around = lambda p: smin(self.trunk(p) - T1 - .30, np.minimum(self.leg(1, p), self.leg(-1, p)) - .62, 1.4)          # its waist without the folds: what the belt lies on

    def belt(p):
        d = around(p)
        return np.maximum(np.maximum(d - .26, -d - .7), np.abs(self.q('chest', p)[..., 2] - BELT_Z) - .72) * .8
    self.add(L, 'ov_belt', 'chest', belt, C, ((0, 0, BELT_Z), 6.4), free=True)
    return self


def knee_bend(self, s):
    a, k, h = self.legs[s]
    c = float(exact.by(k - h, a - k) / max(exact.length(k - h) * exact.length(a - k), 1e-9))
    return min(max((1 - c) / 1.5, 0.0), 1.0)


Person.knee_bend = knee_bend
joined('ov_body', 'ov_leg', 'ov_belt')
NUMBER = ('.ddddddddddddd.', 'deeeeeeeeeeeeed', 'deeaeeaaaeeaeed', 'deaaeeaeaeaaeed', 'deeaeeaaaeeaeed', 'deeaeeaeaeeaeed', 'deeaeeaaaeeaeed', 'deeeeeeeeeeeeed', '.ddddddddddddd.')      # 181, the same whichever way about it is seen
POCKET = ('aaaaaaa', 'bbbcbbb', 'ddddddd', 'e.....e', 'e.....e', 'e.....e', '.eeeee.')
BUCKLE = ('.aaaaa.', 'a.ddd.b', 'a.aab.b', 'a.ddd.b', '.bbbbb.')
BUTTON = ('ab', 'bd')

RAG = ('ddddddd', 'cccdbd.', '..dabd.', '..dabbd', '..dabcd', '...dabd', '..dabcd', '..dabbd', '..dabcd', '...dacd', '....dd.')      # out of the slit of a back pocket


@ends('overall')
def _(E):
    """What is told by single texels: the number on its tab, the pockets, the buckle, and a rag."""
    soft_ink(E, 'ov_body', 'ov_leg', 'ov_belt', 'ov_pocket', 'ov_flap')
    shut(E)
    to = {'a': CLOTH[5], 'b': CLOTH[4], 'c': CLOTH[3], 'd': CLOTH[0], 'e': CLOTH[1]}
    if E.seen('chest', (0, -1, 0)) > .45:
        at = on_face(E, ('ov_body',), 0, 28.5, ahead=False)
        if at:
            E.stamp(at, NUMBER if E.facing == 'n' else tuple(r[1:-1] for r in NUMBER), to)
        at = on_face(E, ('ov_body', 'ov_leg'), 1.9, 20.6, ahead=False)
        if at:
            E.stamp(at, RAG, {**to, 'a': CLOTH[3], 'b': CLOTH[2], 'c': CLOTH[1]}, middle=(3, 2))         # oily, no brighter than the suit
    if E.seen('chest', (0, 1, 0)) > .3:
        for s in SIDES:
            at = on_face(E, ('ov_body',), 2.15 * s, 29.55)
            if at and at[0] > 5:
                E.stamp(at, POCKET, to, middle=(3, 0))
        for z in (24.9, 26.6, 28.3, 30.0, 31.7):
            at = on_face(E, ('ov_body',), .50, z)
            if at:
                E.stamp(at, BUTTON, to, middle=(0, 0))
        at = on_face(E, ('ov_belt',), .55, BELT_Z)
        if at:
            E.stamp(at, BUCKLE if E.facing == 's' else tuple(r[:3] + r[4:] for r in BUCKLE), to)


@paints('ov_body', 'ov_leg', 'ov_belt', 'ov_collar', 'ov_pocket', 'ov_flap')
def _(P):
    b, l, belt = P.on('ov_body'), P.on('ov_leg'), P.on('ov_belt')
    x, y, z, ax = P.x, P.y, P.z, P.ax
    P.shift += np.where(b | l, (P.fbm(.35, 3) - .5) * .5, 0)
    f = b & (y > 0)
    P.dark(f & (np.abs(x - 1.12) < .16) & (z > BELT_Z), 1.5)                                      # the lap, and its buttons
    P.light(f & (np.abs(x - .82) < .13) & (np.mod(z, .8) < .45), .9)
    P.dark(b & (np.abs(z - 31.15 + .12 * ax) < .16), 1.1)                                       # a yoke, sewn twice
    stitches(P, b, z - 30.70 + .12 * ax, exact.angle(x, y) * 3.4, .8, .9)
    # the legs: a seam inside and out, quilted knees, soot
    side = l & (np.abs(y + .1) < .17)
    P.dark(side, .9)
    P.dark(l & (np.abs(x) < .26) & (z < 20.6), 2.4)                                               # between the legs, before and behind
    P.dark(l & (y > 0) & (ax >= .26) & (ax < .62) & (z < 20.0) & (x > 0), .9)
    P.dark((l | b) & (y < 0) & (np.abs(x) < .17) & (z < 22.4) & (z > 18.6), 1.2)                    # the seat's seam, and two soft creases from it
    P.dark(l & (y < 0) & (np.abs(z - 18.9 + .55 * (ax - .3)) < .17) & (ax > .3) & (ax < 2.2), .9)
    kn = l & (y > .55) & (np.abs(z - 11.75) < 1.75) & (np.abs(ax - 2.25) < 1.15)
    P.light(kn, .9)
    P.dark(kn & ((np.abs(np.abs(z - 11.75) - 1.6) < .2) | (np.abs(np.abs(ax - 2.25) - 1.02) < .16)), 1.7)
    P.dark(kn & (np.abs(z - 11.75) < .16), 1.1)
    soot = P.fbm(.55, 77) + .034 * (13 - z)
    P.dark(l & (soot > .62), .8)
    P.dark(l & (soot > .78), .7)
    P.dark(l & (z < 8.5), .9)
    # what the work left: oil wiped on a thigh, sparks on the breast
    P.dark(l & (y > 0) & (exact.hypot((x - 2.4) / 1.0, (z - 16.6) / 1.5) < 1), 1.0)
    for sx, sz in ((-1.2, 27.0), (-2.9, 26.4), (-.5, 26.0)):
        P.dark(f & (exact.hypot(x - sx, z - sz) < .30), 1.8)
        P.light(f & (exact.hypot(x - sx, z - sz) >= .30) & (exact.hypot(x - sx, z - sz) < .52) & (z > sz), .7)
    # a strap of its own, held in loops, and what it presses into the cloth
    P.dark(belt, 2.7)
    P.light(belt & (z > BELT_Z + .36), 1.6)
    P.dark(belt & (z < BELT_Z - .40), .6)
    P.light(belt & (np.mod(exact.angle(x, y) * 3.4 + .6, 2.4) < .40), 2.3)
    P.dark((b | l) & (z > BELT_Z - 1.35) & (z < BELT_Z + 1.05), .9)
    P.dark(P.on('ov_collar'), .3)
    P.light(P.on('ov_collar') & (z > 34.3 - .95 * ramp(y, .6, 2.0)), .8)
    P.light(P.on('ov_flap'), .4)
    P.dark(P.on('ov_pocket'), .2)


named('overall')
