"""The people: one shared body cut at its elbows and knees, so that a graft takes
a limb's place; clothes and a Warden's plate as shells over it; and what hangs
on the chest, the back and the belt.
"""
import exact
from solid import *
from look import *

T1, T2 = 0.42, 0.80            # how far the first and the second shell stand off the body
E = sdf.ellipsoid


def seg2(u, v, a, b):
    """Distance in the plane to the segment between two moving points."""
    du, dv = b[0] - a[0], b[1] - a[1]
    pu, pv = u - a[0], v - a[1]
    h = clamp((pu * du + pv * dv) / np.maximum(du * du + dv * dv, 1e-9))
    return exact.hypot(pu - h * du, pv - h * dv), h


class Person(Solid):
    def __init__(self, pose, facing):
        super().__init__(Bones(pose, facing))
        self.facing = facing
        b = self.b
        self.legs = {}
        for s in SIDES:
            hip, knee, ankle = b.own_at('hips', HIP[s]) if LEAN else b.own_at(f'thigh{s}', HIP[s]), b.own_at(f'thigh{s}', KNEE[s]), b.own_at(f'foot{s}', ANKLE[s])
            self.legs[s] = np.array([ankle, knee, hip])
        self.rib = E((0, -.3, 29.0), (3.75, 2.6, 5.2))
        self.yoke = sdf.capsule((-3.3, -.5, 31.8), (3.3, -.5, 31.8), 1.55)
        self.belly = E((0, .05, 24.4), (3.1, 2.4, 4.2))
        self.pelvis = E((0, -.1, 20.6), (3.35, 2.65, 3.1))
        self.upper = {s: sdf.cone(SHOULDER[s], ELBOW[s], 1.5, 1.1) for s in SIDES}
        self.fore = {s: sdf.cone(ELBOW[s], WRIST[s], 1.12, .82) for s in SIDES}
        self.thigh = {s: sdf.cone(HIP[s], KNEE[s], 2.2, 1.45) for s in SIDES}
        self.shin = {s: sdf.cone(KNEE[s], ANKLE[s], 1.5, 1.0) for s in SIDES}

    # ---- the body's own distances
    def trunk(self, p):
        q, h = self.q('chest', p), self.q('hips', p)
        d = smin(self.rib(q), self.yoke(q), 1.6)
        d = smin(d, self.belly(q), 1.8)
        if BUST:                                                   # a place on this body and no other, so given in its own terms
            v = widen('chest', q)
            for s in SIDES:
                d = smin(d, (ln(v - np.array((BUST[0] * s, *BUST[1:3]))) - BUST[3]) / 1.0, .9)
        if PAUNCH:
            v = widen('chest', q)
            d = smin(d, ln((v - np.array((0.0, *PAUNCH[:2]))) / np.array((1.12, 1.0, 1.06))) - PAUNCH[2], 1.3)
        return smin(d, self.pelvis(h), 1.8)

    def arm(self, s, p):
        return smin(self.upper[s](self.q(f'up{s}', p)), self.fore[s](self.q(f'fore{s}', p)), .5)

    def leg(self, s, p):
        return smin(self.thigh[s](self.q(f'thigh{s}', p)), self.shin[s](self.q(f'shin{s}', p)), .5)

    def along(self, s, p):
        """How far down the arm: 0 at the shoulder, 1 at the elbow, 2 at the wrist."""
        a, w = self.q(f'up{s}', p), self.q(f'fore{s}', p)
        ab, wb = minus(ELBOW[s], SHOULDER[s]), minus(WRIST[s], ELBOW[s])
        t = (exact.by(a - np.array(SHOULDER[s]), np.array(ab))) / exact.sq(UPPER)
        u = (exact.by(w - np.array(ELBOW[s]), np.array(wb))) / exact.sq(FORE)
        near = self.upper[s](a) < self.fore[s](w)
        return np.where(near, np.minimum(t, 1.0), 1 + np.maximum(u, 0.0))

    def sleeve(self, s, p, t, end, start=-9.0):
        """The arm grown by `t` (a number, or a function of `along`), from
        `start` to `end` down it."""
        k = self.along(s, p)
        g = t(k) if callable(t) else t
        return np.maximum(np.maximum(self.arm(s, p) - g, (k - end) * 5.6), (start - k) * 5.6) * .85

    def own(self, p):
        return self.b.face.back(p)

    def sheath(self, p, hem, top, r, follow=.9, narrow=.25, folds=.2, waves=9, wind=1.0, wave0=.6, over=None, sheet=0):
        """A skirt: at each height the hull of the two legs there, `r` (from
        0 at the hips to 1 at the hem) thick, its folds deepening down. With
        `sheet` it is cloth that thick and hollow, not a solid."""
        o = self.own(p)
        u, v, z = o[..., 0], o[..., 1], o[..., 2]
        hipz = self.legs[1][2][2]
        t = clamp((hipz - z) / (hipz - hem))
        ends = []
        for s in SIDES:
            line = self.legs[s]
            order = np.argsort(line[:, 2])
            cu = exact.interp(z, line[order, 2], line[order, 0])
            cv = exact.interp(z, line[order, 2], line[order, 1])
            ends.append((cu, cv))
        mu, mv = (ends[0][0] + ends[1][0]) / 2, (ends[0][1] + ends[1][1]) / 2
        mu0, mv0 = self.legs[1][2][0] / 2 + self.legs[-1][2][0] / 2, self.legs[1][2][1] / 2 + self.legs[-1][2][1] / 2
        mu, mv = mu0 + (mu - mu0) * .8, mv0 + (mv - mv0) * .6
        w = self.b.pose.wind
        mu, mv = mu + w[0] * t * t * wind, mv + w[1] * t * t * wind
        f = 1 + (follow - 1) * t
        a, b = [(mu + (e[0] - (ends[0][0] + ends[1][0]) / 2) * f * (1 - narrow), mv + (e[1] - (ends[0][1] + ends[1][1]) / 2) * f) for e in ends]
        d, _ = seg2(u, v, a, b)
        th = exact.angle(v - mv, u - mu)
        press = lambda t: np.abs(np.mod(t / np.pi, 2.0) - 1.0) * 2 - 1                # pressed, not draped: a fold is two flats and an edge
        wave = press(waves * th + wave0) + .5 * press((waves * 2 - 5) * th + 1.3)
        rad = r(t) * HEMK + folds * t * wave
        hemz = hem + .35 * exact.cos(5 * th + .4) * min(folds * 3, 1)
        d = d - rad
        if over is not None:                                       # and never inside a leg: a knee pushes the cloth
            for s in SIDES:
                d = smin(d, self.leg(s, p) - over, 1.6)
        if sheet:
            d = np.maximum(d, -d - sheet)
        return np.maximum(np.maximum(d, hemz - z), z - top) * .8

    def neck(self, L):
        self.add(L, 'neck', 'chest', sdf.capsule((0, -.5, 33.0), (0, .3, 36.4), 1.42), 'flesh', ((0, 0, 34.7), 3.4))
        self.add(L, 'collar', 'chest', sdf.torus((0, -.3, 34.35), (0, -.22, 1), 1.75, .52), 'brass', ((0, -.3, 34.3), 2.6))

    def limb_axes(self, s):
        e, w, f = ELBOW[s], WRIST[s], self.b.fist(s)
        d = unit(minus(w, e))
        return e, w, f, d, unit(cross(d, X))

    def boot(self, L, s):
        g = f'boot{s}'
        self.add(L, 'foot', f'foot{s}', sdf.cone((2.35 * s, -.7, 1.25), (2.6 * s, 2.7, .95), 1.25, 1.0), 'boot', ((2.5 * s, 1, 1), 4), g, .5)
        self.add(L, 'shaft', f'shin{s}', sdf.cone((2.34 * s, -.35, 2.2), (2.29 * s, .2, 7.2), 1.28, 1.68), 'boot', ((2.3 * s, 0, 4.8), 4.6), g, .5)
        self.add(L, 'sole', f'foot{s}', cornered((2.5 * s, .9, .3), (1.25, 2.95, .32), .25), 'sole', ((2.5 * s, .9, .3), 3.3))
        self.add(L, 'cuff', f'shin{s}', sdf.torus((2.28 * s, .24, 7.4), (0, -.1, 1), 1.55, .42), 'strap', ((2.28 * s, .2, 7.4), 2.3))

    def leg_boot(self, s, cuffed=False):
        L = 'limb'
        self.add(L, 'hose', f'shin{s}', lambda p: np.maximum(self.leg(s, p), self.q(f'shin{s}', p)[..., 2] - 11.6), 'hose', ((2.3 * s, 0, 7), 6.2), free=True)
        self.boot(L, s)
        return self

    # ---- what stands in for the clothes beneath a piece
    def under(self, hem=8.0, arms=True, head=False, top=22.5 + DOWN_):
        """The body in a standard first shell: grown, sleeved to the elbow, skirted."""
        L = 'under'
        self.add(L, 'u trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
        if arms:
            for s in SIDES:
                self.add(L, 'u arm', f'up{s}', lambda p, s=s: self.sleeve(s, p, .62, 1.1), 'cloth', ((5.4 * s, -.5, 28.4), 6.2), free=True)
        self.add(L, 'u skirt', 'hips', lambda p: self.sheath(p, hem, top, lambda t: 2.75 + .75 * t, over=.6), 'cloth', ((0, 0, 14.5), 14), free=True)
        if head:
            self.add(L, 'u head', 'head', E((0, .2, 38.2), (2.7, 3.0, 3.3)), 'cloth', ((0, .2, 38.2), 3.4))
        return self

    def core(self):
        """The trunk and neck alone, in a first shell: what cuts a piece that rides on the chest."""
        self.add('core', 'k trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
        self.add('core', 'k neck', 'chest', sdf.capsule((0, -.5, 33.0), (0, .3, 36.4), 1.42), 'flesh', ((0, 0, 34.7), 3.4))
        return self

    def on_front(self, x, z, t=T2, bone='chest', back=False):
        """The rest point on the trunk's face at (x, z), grown by `t`."""
        ys = np.linspace(-6, 0, 200) if back else np.linspace(6, 0, 200)
        p = self.b.seg[bone]
        pts = np.stack([np.full(200, float(x)), ys, np.full(200, float(z))], -1)
        world = exact.by(pts if LEAN else widen(bone, pts), np.array(p.m).T) + np.array(p.b)
        d = self.trunk(world) - t
        i = int(np.argmax(d <= 0))
        return (float(x), float(ys[i]), float(z))

    def shoulders(self, q):
        d = smin(self.rib(q), self.yoke(q), 1.6)
        for s in SIDES:
            d = smin(d, sdf.sphere(plus(SHOULDER[s], (.35 * s, 0, -.1)), 1.85)(q), .9)
        return d

    # ---- small things worn about the neck and across the chest
    def bandolier(self):
        """A strap from the right shoulder to the left hip, brass rounds in it."""
        L = 'bandolier'
        n = unit((.72, 0.0, .69))
        off = lambda x, z: (x + .2) * n[0] + (z - 29.2) * n[2]
        def strap(q):
            x, y, z = q[..., 0], q[..., 1], q[..., 2]
            return np.maximum(np.maximum(self.shoulders(q) - T2 - .32, np.abs(off(x, z)) - .85), 25.2 - z) * .8
        self.add(L, 'strap_', 'chest', strap, 'strap', ((0, 0, 29.6), 7.4))
        for i in range(7):
            t = -3.6 + 1.05 * i
            x, z = -.2 + t * n[2] * -1, 29.2 + t * n[0]
            c = self.on_front(x, z, T2 + .62)
            u = times(n, .85)
            self.add(L, 'round', 'chest', sdf.capsule(minus(c, u), plus(c, u), .36), 'brass', (c, 1.4))
        return self
