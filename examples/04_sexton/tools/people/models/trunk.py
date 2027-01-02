"""What clothes are cut by and lie over: a linen shirt closed to the root of the neck and bloused over a waistband, and hose to the knee."""
import exact
from cloth import *
from look import LINEN, SOOT
WAIST = 22.75                                                                # the top of the hose, over the shirt's tail


@draws(Person, 'trunk_')
def trunk_(self):
    L = 'trunk'
    full_ = getattr(self, 'unworn', 0)                                       # only when it is seen by itself

    def shirt(p):
        q = self.q('chest', p)
        z, u = q[..., 2], about(q)
        g, k = pleat(u, 6, 4.4, .8)
        full = .30 * full_ * exact.exp(-exact.sq((z - WAIST - 1.35) / 1.1))       # under clothes it is flat: they are cut by the body and not by its folds
        fold = .20 * k * (1 - g) * np.sqrt(FOLDK) * ramp(z, 28.0 + 2.2 * k, 24.2)
        return np.maximum(np.maximum(self.trunk(p) - full + fold, z - 33.6), WAIST - .35 - z) * .85
    self.add(L, 'tk_shirt', 'chest', shirt, 'linen', ((0, 0, 27.5), 8.6), free=True)
    self.add(L, 'tk_band', 'chest', lambda q: np.maximum(np.abs(exact.hypot(q[..., 0], q[..., 1] + .25) - 1.72) - .20, np.abs(q[..., 2] - 33.55 + .30 * ramp(q[..., 1], .4, 1.6)) - .62) * .9, 'linen', ((0, -.2, 33.5), 2.4))
    level = lambda p: self.q('chest', p)[..., 2] - WAIST
    self.add(L, 'tk_waist', 'chest', lambda p: np.maximum(np.maximum(self.trunk(p) - .20 * full_, level(p)), -1.0 - level(p)) * .85, 'hose', ((0, 0, WAIST), 6.0), free=True)
    self.add(L, 'tk_seat', 'hips', lambda p: np.maximum(self.trunk(p) - .03, level(p) + .9) * .85, 'hose', ((0, 0, 19.5), 6.4), free=True)

    def hose(p, s):
        qs, qt = self.q(f'shin{s}', p), self.q(f'thigh{s}', p)
        return np.maximum(self.leg(s, p), np.where(self.shin[s](qs) < self.thigh[s](qt), 10.8 - qs[..., 2], -1.0))          # below the knee the boots begin, however it is bent
    for s in SIDES:
        self.add(L, 'tk_hose', f'thigh{s}', lambda p, s=s: hose(p, s), 'hose', ((2.2 * s, 0, 16), 7.6), free=True)
    return self


joined('tk_hose', 'tk_seat', 'tk_waist')


@ends('trunk')
def _(E):
    soft_ink(E, 'tk_shirt', 'tk_band', steps=LINEN)
    soft_ink(E, 'tk_hose', 'tk_seat', 'tk_waist', steps=SOOT)
    if E.seen('chest', (0, 1, 0)) > .3:
        for z in (32.0, 30.2, 28.4):
            at = on_face(E, ('tk_shirt',), 0, z)
            if at:
                E.stamp(at, ('dd',), {'d': LINEN[0]}, middle=(0, 0))


@paints('tk_shirt', 'tk_band', 'tk_waist', 'tk_seat', 'tk_hose')
def _(P):
    b, x, y, z, ax = P.on('tk_shirt'), P.x, P.y, P.z, P.ax
    u = about(P.r)
    P.shift += np.where(b, (P.fbm(.4, 3) - .5) * .5, 0)
    f = b & (y > .3)
    # a placket, sewn down both edges, the shirt open no farther than its last button
    P.light(f & (ax < .50) & (z > 27.2), .7)
    P.dark(f & (np.abs(ax - .62) < .15) & (z > 27.2), 1.4)
    P.dark(f & (np.abs(z - 27.1) < .16) & (ax < .75), 1.4)
    # gathers out of the waistband, unequal, and two pulled out of each armhole
    g, k = pleat(u, 6, 4.4, .8)
    low = b & (z < 24.6 + 3.6 * k) & ((ax > .9) | (y < 0))
    P.dark(low & (g < .10), 1.3)
    P.dark(low & (g >= .10) & (g < .24) & (k > .5), .6)
    P.light(low & (g > .90) & (z < 25.6) & (k > .4), .6)
    for a, h, l in ((.62, 29.6, 2.0), (.30, 28.6, 1.5)):
        P.dark(b & (np.abs(z - h - a * (ax - 3.6)) < .15) & (ax > 3.6 - l) & (ax < 4.2), 1.0)
    P.dark(b & (z < WAIST + .35), 1.1)                                          # where it goes in
    # a darn on the belly; sweat under the arms and down the spine
    darn = f & (np.abs(x + 1.75) < .85) & (np.abs(z - 25.6) < .85)
    P.shift += np.where(darn, np.where(np.mod(np.floor((x + 9) * 3) + np.floor(z * 3), 2) < 1, -.4, -1.7), 0)
    P.dark(b & (exact.hypot((ax - 4.4) / 1.5, (z - 28.6) / 1.9) < 1), .9)
    P.dark(b & (y < 0) & (np.abs(x) < .72 + .3 * exact.sin(z * 1.3)) & (z > 25.5) & (z < 31.6), .9)
    P.light(P.on('tk_band'), .6)
    # the hose: a band with a drawstring let into it, a seam behind, knees gone pale
    w, h, s_ = P.on('tk_waist'), P.on('tk_hose'), P.on('tk_seat')
    P.light(w & (z > WAIST - .36), 1.2)
    P.dark(w & (z < WAIST - .72), .9)
    P.light(w & (y > 0) & (ax < .55), 2.2)
    P.dark((h | s_) & (np.abs(x) < .24) & (z < 21.4), 1.4)
    P.dark((h | s_) & (y < 0) & (np.abs(z - 18.9 + .5 * (ax - .3)) < .16) & (ax > .3) & (ax < 2.0), .8)
    P.light(h & (y > .3) & (exact.hypot((ax - 2.3) / .95, (z - 12.6) / 1.3) < 1), .9)
    P.light(h & (np.abs(y + .1) < .16) & (np.mod(z, 1.1) < .6), .7)


named('trunk')
