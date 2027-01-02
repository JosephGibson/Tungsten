"""A working hood: a round crown sewn up the middle, a rolled hem round the face, drawn in at the throat by a cord, a short cape of it on the
shoulders, and its point let hang behind."""
import exact
from lib_cloth import *
THROAT = (1.5, 33.8)


def mouth(q):
    """How far inside its opening's edge: an egg, the wide end up."""
    x, z = np.abs(q[..., 0]), q[..., 2] - 37.8
    return np.maximum((exact.hypot(x / 2.36, z / np.where(z > 0, 2.75, 3.35)) - 1) * 2.4, .8 - q[..., 1])


def head_(q):
    d = S.E_((0, -.12, 38.30), (3.08, 3.40, 3.52))(q)
    d = smin(d, sdf.cone((0, -.70, 36.6), (0, -.35, 33.7), 2.80, 2.30)(q), 1.0)
    d = smin(d, sdf.cone((0, -2.5, 40.2), (.10, -4.25, 38.2), 1.45, .95)(q), 1.1)
    return smin(d, sdf.cone((.10, -4.25, 38.2), (.40, -4.50, 34.9), .92, .34)(q), .45)


def folds_(q):
    g, k = drawn_in(q, THROAT, 6.2, .35)
    r = exact.hypot(q[..., 1] - THROAT[0], q[..., 2] - THROAT[1])
    return g, k * ramp(r, .8, 2.0) * ramp(r, 7.8, 4.6) * ramp(np.abs(q[..., 0]), .2, 1.2)




def laid(q):
    """(how far down the short cape a place is, from the cord to its edge: over the shoulders and down the breast alike; round)."""
    u = round_the_neck(q)
    return (exact.hypot(q[..., 0] / 1.04, q[..., 1] + .4) - 2.3) * .85 + (33.8 - q[..., 2]) * .62 + .07 * exact.cos(5 * u + .7), u


LONG_ = 3.30


@draws(Head, 'hood')
def hood(self):
    me = Person(self.b.pose, self.facing)
    under_all(self, me)
    L = 'hat'

    def whole(q):
        g, k = folds_(q)
        return head_(q) + np.minimum(.46 * k * (1 - g), .34) * (1 - .45 * ramp(q[..., 2], 37.0, 38.2))

    def cape(p):
        q = self.q('chest', p)
        (t, u), z = laid(q), q[..., 2]
        t = t / LONG_
        g, k = pleat(u, 9, 1.3)
        d = shoulders(me, q, .2, 1.35) - (.70 + .34 * t) + .42 * k * (1 - g) * ramp(t, .15, .9)
        return np.maximum(np.maximum(np.maximum(d, -d - .55), (t - 1) * LONG_), np.maximum(z - 34.2, 29.5 - z)) * .7
    self.add(L, 'ho_cape', 'chest', cape, 'cloth', ((0, -.3, 31.6), 6.6), 'c', .35, free=True)
    self.add(L, 'ho_shell', 'head', lambda p: (lambda q: np.maximum(np.maximum(whole(q), -mouth(q)), 33.3 - q[..., 2]) * .75)(between(self, p)), 'cloth', ((0, -.7, 37.4), 6.4), 'c', .35, free=True)
    self.add(L, 'ho_hem', 'head', lambda p: (lambda q: np.maximum(np.maximum(np.abs(mouth(q) - .16) - .30, head_(q) - .24), .7 - q[..., 1]) * .75)(between(self, p)), 'cloth', ((0, 2.0, 37.4), 4.6), free=True)
    self.add(L, 'ho_dark', 'head', sdf.without(E((0, -.6, 38.0), (2.85, 2.9, 3.3)), lambda q: mouth(q) + .1), 'cloth', ((0, -.6, 38.0), 3.6))
    ring = lambda q: exact.hypot(exact.hypot(q[..., 0] / 1.0, q[..., 1] + .35) - 2.42 - .10 * exact.cos(exact.angle(q[..., 0], q[..., 1])), q[..., 2] - 33.95) - .24
    self.add(L, 'ho_cord', 'chest', lambda q: ring(q) * .85, 'linen', ((0, -.35, 33.95), 3.2))
    for x, z in ((.55, 31.2), (-.35, 31.7)):
        y = 1.7
        self.add(L, 'ho_cord', 'chest', sdf.capsule((.1, 2.25, 33.9), (x, self.lie(x, z, me), z), .22), 'linen', ((.2, 2.6, 32.6), 2.2))
    return self


def lie(self, x, z, me):
    """How far ahead the short cape's front is at (x, z)."""
    ys = np.linspace(7.5, 0, 301)
    q = np.stack([np.full(301, float(x)), ys, np.full(301, float(z))], -1)
    d = shoulders(me, q) - 1.05
    return float(ys[int(np.argmax(d <= 0))]) + .12 if (d <= 0).any() else 3.6


Head.lie = lie
joined('ho_shell', 'ho_hem')
joined('ho_cape', 'ho_cord')


@paints('ho_shell', 'ho_hem', 'ho_cape', 'ho_dark', 'ho_cord')
def _(P):
    s, h, c = P.on('ho_shell'), P.on('ho_hem'), P.on('ho_cape')
    P.shift += np.where(s | c, (P.fbm(.35, 3) - .5) * .35, 0)
    P.dark(P.on('ho_dark'), 3.2)
    m = mouth(P.r)
    P.light(h, .75)
    P.light(P.on('ho_cord'), .6)
    P.dark(s & (m < .78) & (P.y > .6), 1.2)                                    # the seam the hem is turned at
    g, k = folds_(P.r)
    P.dark(s & (g < .20) & (k > .30), 1.1)
    P.light(s & (g > .90) & (k > .45), .5)
    P.light(s & (P.x > .02) & (P.x < .34) & (P.z > 38.6), .6)                   # sewn up the middle, from the brow to the point
    P.dark(s & (P.x <= .02) & (P.x > -.30) & (P.z > 38.6), 1.0)
    side = s & (P.x > .5) & (P.y < -1.1)
    patch(P, side, P.y + 2.55 + .25 * (P.z - 39.6), P.z - 39.5 - .30 * (P.y + 2.5), .85, 1.05, .7, 1.6)      # mended behind, well clear of where an ear is
    t, u = laid(P.r)
    e = LONG_ - t
    g, k = pleat(u, 9, 1.3)
    f = ramp(t, .5, 1.8)
    P.dark(c & (g < .16) & (f > .2), 1.0)
    P.light(c & (g > .88) & (f > .3), .4)
    P.light(c & (e < .30), .7)                                                  # its edge, worn pale, and the stitches above it
    P.dark(c & (np.abs(e - .62) < .17) & (np.mod(u * 7.0, 1.0) < .62), 1.3)
