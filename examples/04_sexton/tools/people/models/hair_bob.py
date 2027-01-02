"""Hair cut to the jaw with a heavy straight fringe, by a neighbour with a knife: neither end is level, and the ends swing out;
what shows of it under a hat."""
import exact
from lib_hair import *

TOP, OPEN = 39.3, .93                                                      # where it leaves the skull; how far round from ahead the fringe ends


def bob_c(q):
    """The lock a point is in: every one falls from the crown, and below it keeps its place round the head."""
    x, y, z = q[..., 0], q[..., 1], q[..., 2]
    a = exact.angle(x, y + .15 + .75 * ramp(z, 39.4, 40.9))
    return a * 2.75 + .16 * exact.sin(z * .9 + a * 3) * ramp(z, 39.5, 38.0) + 40


def swung(self):
    """How far ahead the ends hang of where they hang on a head held up, (beside the face, at the nape): bowed, the sides swing out before
    the cheeks and the back lies on the neck; lying, all of it falls back to the ground."""
    return (-1.0, -.35) if laid(self) else (1.25, .55) if self.b.pose.nod > .5 else (0.0, 0.0)


CROWN = lobes(CAP, ((0, .95, 39.85), (2.22, 1.90, 1.70)), k=.5)


def fringe_line(u):
    """Not level: it climbs to over their right eye, and one lock of it is cut too short."""
    return exact.interp(u, [-1.0, -.50, -.20, .10, .28, .40, .52, .66, 1.0], [39.18, 39.30, 39.42, 39.50, 39.62, 40.0, 40.02, 39.72, 39.70])


def cap(q, tight=False):
    """From the crown to the fringe's edge, and at the sides to where the rest hangs from; `tight`, pressed to the skull where a hat sits."""
    a, s = round_(q)
    g, k = locks(bob_c(q))
    d = S.E_(*CAP)(q) - .30 + .24 * ramp(q[..., 2], 38.3, 39.2) if tight else CROWN(q) - .25 - .08 * ramp(q[..., 2], 40, 41)
    d = d - .11 * (g - .6)
    edge = np.where(a < OPEN, fringe_line(a * s) - .24 * (g - .5) + .20 * (hash_(k, 31.0) - .5), TOP - .3)
    return np.maximum(d, (edge - q[..., 2]) * .9) * .85


def wall(q, sway=(0.0, 0.0)):
    """What hangs from the crown to the jaw, round from one side of the fringe to the other: over the ears, in to the neck, and out at the ends."""
    low0 = 35.3
    t = clamp((TOP - q[..., 2]) / (TOP - low0))
    p = np.stack([q[..., 0], q[..., 1] - (sway[1] + (sway[0] - sway[1]) * ramp(q[..., 1], -2.2, -.4)) * exact.raised(t, 1.6), q[..., 2]], -1)
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    a, s = round_(p)
    g, k = locks(bob_c(p))
    behind = ramp(a, 1.7, 2.6)
    out = .02 + .27 * ramp(t, .0, .32) - (.26 + .20 * behind) * ramp(t, .36, .74) + (.62 + .20 * behind + .42 * hash_(k, 23.0)) * ramp(t, .70, 1.04)
    d = (exact.hypot(x / (2.5 + out), (y + .05) / (2.78 + out)) - 1) * 2.6
    d = np.abs(d) - .28 - (.08 + .12 * t) * (g - .6)
    ahead = OPEN - .05 + .22 * ramp(t, .15, 1.0)
    low = low0 + .24 * s * exact.sin(a) + .62 * ramp(a, 1.5, 2.7) + .42 * hash_(k, 17.0) - .62 * (g - .5)
    return np.maximum(np.maximum(d, (ahead - a) * 2.4), np.maximum(low - z, z - TOP)) * .72


def nape_(self, p):
    """What lies on the nape: over the back of the skull and the neck together, however the head is bent."""
    q = self.q('head', p)
    a, s = round_(q)
    g, k = locks(bob_c(q))
    d = smin(NO_FACE(q), S.neck_of(self.q('chest', p)), .5) - .36 - .10 * (g - .6)
    low = (34.85 if self.b.pose.nod > .5 else 35.75) + .24 * s * exact.sin(a) + .42 * hash_(k, 17.0) - .62 * (g - .5)
    return np.maximum(np.maximum(d, (1.7 - a) * 2.0), np.maximum(low - q[..., 2], q[..., 2] - TOP)) * .8


NO_FACE = S.bone_of('man')


def bob(self, name='hair_bob'):
    under_head(self, core=True)
    sway = swung(self)
    self.add(name, 'bb_cap', 'head', lambda q: cap(q, name != 'hair_bob'), 'strand', ((0, 0, 39.4), 4.4), 'h', .25)
    self.add(name, 'bb_wall', 'head', lambda q: wall(q, sway), 'strand', ((0, 0, 37.4), 5.2), 'h', .25)
    self.add(name, 'bb_nape', 'head', lambda p: nape_(self, p), 'strand', ((0, -1.4, 37.4), 3.6), 'h', .25, free=True)
    return self


for name in ('hair_bob', 'under_bob'):
    draws(Person, name)(lambda self, name=name: bob(self, name))
    adds('hair', name, cut=('under',))
    listing.NEEDS_CHEST.append(name)                           # the neck and the shoulders cut it
joined('bb_cap', 'bb_wall', 'bb_nape')


@paints('bb_cap', 'bb_wall', 'bb_nape')
def _(P):
    ring = lambda r, k: (40.35 + .9 * (hash_(k, 3.0) - .5), .36, 1.5 * (hash_(k, 19.0) > .22))
    on = combed(P, ('bb_cap', 'bb_wall', 'bb_nape'), bob_c, base=.45, span=3.0, ring=ring)
    a, s = round_(P.r)
    P.dark(on & (np.abs(a - OPEN) < .06) & (P.z > 39.2) & (P.y > -.4), 1.4)                     # where the fringe was combed forward from the rest


@ends('hair_bob', 'under_bob')
def _(E):
    tidy(E)
    shut_(E)


# ---- in a hood: the fringe, and a lock down beside each cheek
@draws(Head, 'hooded_bob')
def hooded_bob(self):
    under_head(self)

    def shape(q):
        a, s = round_(q)
        g, k = locks(bob_c(q))
        edge = np.where(a < 1.3, fringe_line(a * s) + .22 - .62 * (g - .5) + .36 * (hash_(k, 31.0) - .5), 60)
        d = np.maximum(NO_FACE(q) - .30 - .10 * (g - .6), (edge - q[..., 2]) * .9)
        for i in SIDES:
            d = smin(d, sdf.cone((1.92 * i, 1.72, 39.5), (1.72 * i, 1.88, 35.4 + .4 * (i > 0)), .54, .40)(q), .2)
        return d * .85
    self.add('hooded_bob', 'bb_hooded', 'head', shape, 'strand', ((0, 0, 38.2), 5.0))
    return self


adds('hair', 'hooded_bob')


@paints('bb_hooded')
def _(P):
    on = combed(P, ('bb_hooded',), bob_c, base=.6, span=3.0, rough=1.5)
    P.dark(on & ((P.z > 40.1) | (P.z < 38.6)), 1.0)                        # in the hood's own shade


@ends('hooded_bob')
def _(E):
    """So little of it is seen that ink would be most of it: its edge is a dark step of its own."""
    tidy(E, 14)
    dark, a = [int(STRAND[1][i:i + 2], 16) for i in (1, 3, 5)], E.img
    a[(a[..., 3] > 0) & (a[..., :3] == [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).all(-1), :3] = dark
    shut_(E)
