"""A linen coif: a kerchief drawn over the head and the ears, its front turned back in a stitched band, its folds all run to the knot behind,
and two short ends hang from that."""
import exact
from lib_cloth import *
KNOT = (0.0, -3.25, 36.7)
line_ = lambda a: exact.interp(a, [0, .45, .80, 1.05, 1.30, 1.7, 2.3, 3.15], [40.15, 40.05, 39.45, 37.9, 36.55, 36.1, 35.7, 35.4])


def round_(q):
    return np.abs(exact.angle(q[..., 0], q[..., 1] + .15))


def cap_(q):
    d = S.E_((0, -.06, 38.75), (2.80, 3.06, 3.00))(q)
    d = smin(d, S.E_((0, -1.2, 36.6), (1.95, 1.75, 1.9))(q), .8)
    for s in SIDES:
        d = smin(d, S.E_((2.42 * s, -.2, 38.0), (.52, .85, 1.15))(q), .4)
    return d


def pull(q):
    """(1 on a fold to 0 between two, how deep): rays from the knot, forward over the crown and the ears."""
    x, y, z = np.abs(q[..., 0]), q[..., 1] - KNOT[1], q[..., 2] - KNOT[2]
    a = exact.angle(exact.hypot(x, np.minimum(z, 0) * .3) * np.sign(1), np.maximum(z, -1.5) + 1.7)          # 0 over the crown's middle, more toward the ears
    k = a * 4.3 + .35
    r = np.sqrt(x * x + y * y + z * z)
    return exact.raised(np.abs(exact.cos(np.pi * k)), 1.2), (.5 + .7 * hash1(np.floor(k + .5), 1.4)) * ramp(r, .6, 1.6) * ramp(r, 6.4, 3.6)


@draws(Head, 'cloth_head')
def cloth_head(self):
    self.parts.clear()
    self.add('under', 'u skull', 'head', lambda q: S.skull(q, 'man', ears=False) + .06, 'skin', ((0, .7, 38.0), 4.8))
    L = 'hat'

    def shell(q):
        g, k = pull(q)
        return np.maximum(cap_(q) + np.minimum(.30 * k * (1 - g), .24), (line_(round_(q)) - q[..., 2]) * .8) * .8
    self.add(L, 'cf_shell', 'head', shell, 'cloth', ((0, -.4, 38.4), 4.8))
    band = lambda q: np.maximum(np.maximum(cap_(q) - .34, (line_(round_(q)) - .12 - q[..., 2]) * .75), np.maximum((q[..., 2] - line_(round_(q)) - .95) * .75, -.9 - q[..., 1])) * .8
    self.add(L, 'cf_band', 'head', band, 'cloth', ((0, .6, 38.4), 4.4))
    self.add(L, 'cf_knot', 'head', S.E_(KNOT, (.98, .62, .72)), 'cloth', (KNOT, 1.2))
    for s, to, r in ((1, (1.35, -3.75, 33.9), .52), (-1, (-.75, -3.85, 33.3), .56)):
        a = (.25 * s, KNOT[1] - .15, KNOT[2] - .3)
        f = sdf.cone(a, to, .34, r)
        self.add(L, f'cf_end{s}', 'head', lambda q, f=f, to=to: np.maximum(f(q), to[2] + .1 - .5 * (q[..., 0] - to[0]) - q[..., 2]) * .85, 'cloth', (mix(a, to, .5), 2.4))
    return self


joined('cf_shell', 'cf_band')


@paints('cf_shell', 'cf_band', 'cf_knot', 'cf_end1', 'cf_end-1')
def _(P):
    s, b, k_ = P.on('cf_shell'), P.on('cf_band'), P.on('cf_knot')
    g, k = pull(P.r)
    P.shift += np.where(s, (P.fbm(.4, 3) - .5) * .3, 0)
    P.dark(s & (g < .22) & (k > .3), 1.2)
    P.light(s & (g > .88) & (k > .4), .45)
    a = round_(P.r)
    up = P.z - line_(a)
    P.light(b, .55)
    P.dark(s & (up > .95) & (up < 1.32) & (P.y > -1.0), 1.3)                     # the band's shadow on the crown
    P.dark(b & (np.abs(up - .58) < .16) & (np.mod(a * 4.2 + .3, 1.0) < .55), 1.3)          # its stitches
    P.dark(k_ & (np.abs(P.x + .15) < .16), 1.5)                                 # one end over the other
    P.light(k_ & (P.z > KNOT[2] + .2), .5)
    for n in ('cf_end1', 'cf_end-1'):
        P.dark(P.on(n) & (P.z > 35.4), .7)
