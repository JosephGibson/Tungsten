"""Heads of hair for those who answer to nobody: a mohawk, a mullet, spikes, a topknot over shaved sides, matted ropes. Each is painted without colour
and has its brows, as the others have, and is worn by man or woman. Where the sides are shaved the skin of the face's own skull shows."""
import exact
from lib_hair import *
MID = (0.0, -.15, 38.55)                                                  # what a ridge of hair runs round


def ridge(q):
    """(how far round the head's middle from straight ahead, over the top to the nape; how far out)."""
    y, z = q[..., 1] - MID[1], q[..., 2] - MID[2]
    return exact.angle(z, y), exact.hypot(y, z)


def past(t):
    """`ridge`'s turn, made to run on past the back of the head."""
    return np.where(t < -1.6, t + 2 * np.pi, t)


# ---- a mohawk: shaved to the skin but for a ridge from the brow to the nape, stood up in blades
BLADES = 4.2                                                              # blades to a radian


def blade_c(q):
    t, r = ridge(q)
    return past(t) * BLADES * WIDE - .16 * (r - 2.7) + 30


def moh_c(q):
    """From blade to blade over the top; behind, where they are seen edge on, down the strip."""
    t = past(ridge(q)[0])
    return np.where(t > 2.2, q[..., 0] * 1.55 + .22 * exact.sin(t * 5.0) + 60.33, blade_c(q))


def mohawk(self):
    under_head(self)

    def fin(q):
        t, r = ridge(q)
        t = past(t)
        g, k = locks(blade_c(q))
        behind = ramp(t, 1.95, 2.45)
        kx = locks(moh_c(q))[1]
        high = exact.interp(t, [.30, .62, 1.05, 1.55, 2.15, 2.75, 3.35, 3.75], [.7, 3.0, 4.3, 4.4, 3.4, 2.4, 1.35, .5])
        tip = 2.62 + high * ((.62 + .62 * hash_(k, 4.0)) * (1 - behind) + (.70 + .45 * hash_(kx, 2.0)) * behind) - 2.1 * exact.raised(1 - g, 1.3) * np.minimum(high / 2.4, 1) * (1 - behind)          # each comes to a point, no two as high
        up = clamp((r - 2.6) / 3.6)
        half = .74 - .50 * up - .10 * (1 - g) * (1 - behind)
        lean_ = (hash_(k, 9.0) - .5) * 1.5 * up                                  # and leans to its own side, so that from before and behind it is no post
        root = .16 + .42 * hash_(np.floor(q[..., 0] / .40 + .5), 3.0)             # over the brow it ends in points
        d = np.maximum(np.abs(q[..., 0] - lean_) - half, np.maximum(r - tip, 2.30 - r))
        return np.maximum(d, np.maximum(root - t, t - 3.72)) * .62
    self.add('hair_mohawk', 'w_moh', 'head', fin, 'strand', ((0, -.1, 40.2), 5.9))
    return self


style('hair_mohawk', mohawk, ('w_moh',), moh_c, base=.75, span=2.9, gloss=.7)

# ---- a mullet: chopped short over the brow, clipped to the skin over the ears, and let go down the back
_line = lambda a: exact.interp(a, [0, .55, .85, 1.02, 1.60, 1.80, 2.05, 2.3, 3.15], [40.70, 40.55, 40.25, 40.35, 40.40, 39.4, 38.2, 37.5, 37.2])


def mul_line(a, s):
    """Chopped over the brow in four or five big points, clipped over the ears, and behind in points at the nape."""
    u = a * s / .43 + .30
    chop = 1.15 * (u - np.floor(u)) * (.55 + .45 * hash_(np.floor(u), 51.0))
    return _line(a) - chop * (a < .95) - points_(a, s, .28, .0, .3, 53.0) * (a >= .95) * (a < 1.6) - points_(a, s, .30, .1, 1.3, 57.0) * (a >= 1.75)


def mul_c(q):
    a, s = round_(q)
    over = exact.angle(q[..., 0], exact.hypot(np.maximum(q[..., 2] - 36.9, 0), 1.15 * np.minimum(q[..., 1] + .3, 0)) + .05) * 3.1 + .16 * q[..., 1] + 20
    return np.where(q[..., 2] > 37.8, over, a * s * 2.75 + .22 * exact.sin(q[..., 2] * .8 + a * 3) + 40)


def tail_of(q):
    """The lock of the tail a point is in, round from the middle of the back."""
    return exact.angle(q[..., 0], -(q[..., 1] + .35) + 1e-9) * 2.3 + .30 * exact.sin(q[..., 2] * .9) + 41


MUL = lobes(CAP, NAPE, ((0, .55, 40.35), (2.05, 1.9, 1.5)), k=.55)
TUFTS_M = (((.5, 1.6, 41.2), (1.05, 2.75, 41.1), .42), ((-.55, 1.5, 41.3), (-.95, 2.55, 41.75), .42), ((.1, .3, 41.7), (.35, .7, 42.95), .44), ((-1.05, .2, 41.2), (-1.75, .4, 42.2), .42), ((1.15, .1, 41.2), (1.95, .0, 41.9), .42),
           ((-.3, -1.2, 41.4), (-.5, -2.2, 42.3), .44), ((.7, -1.3, 41.0), (1.2, -2.5, 41.5), .42),
           ((.75, 2.0, 41.0), (1.35, 2.75, 39.85), .36), ((1.55, 1.2, 40.9), (2.25, 1.75, 39.95), .34), ((-.15, 2.2, 41.0), (-.75, 2.95, 39.95), .36))          # and three thrown down over the brow


def mullet(self):
    under_head(self, core=True)
    self.add('hair_mullet', 'w_mul', 'head', lambda q: scalp(q, .42, mul_line, mul_c, uneven=.3, lift=lambda q: -.20 * ramp(round_(q)[0], 1.7, 1.3), shape=lambda q: tufts(q, MUL(q), *TUFTS_M, k=.22)), 'strand', ((0, 0, 38.8), 5.0))
    self.add('hair_mullet', 'w_mulf', 'chest', lambda p: tail_(nape(self, p)), 'strand', ((0, -1.6, 33.6), 6.4), free=True)
    return self


def tail_(q):
    """What was let go: narrow where it comes out under the chopped ends, wide over the shoulders, and to a ragged point between the blades."""
    x, y, z = q[..., 0], q[..., 1] + .35, q[..., 2]
    g, k = locks(tail_of(q), .80)
    rx = exact.interp(z, [28.0, 29.5, 31.5, 33.2, 34.6, 36.2, 38.4], [.70, 1.25, 2.00, 2.42, 2.12, 1.72, 1.80])
    ry = exact.interp(z, [28.0, 33.5, 36.5, 38.4], [3.55, 3.30, 2.75, 2.70])
    d = np.abs((exact.hypot(x / rx, y / ry) - 1) * np.minimum(rx, 2.3)) - exact.interp(z, [28, 34, 38], [.26, .42, .46]) - .22 * (g - .6)
    low = 28.3 + 3.2 * hash_(k, 3.0) + .5 * np.abs(x) - 1.3 * (g - .6)
    return np.maximum(np.maximum(d, exact.interp(z, [30, 34, 37], [2.3, 1.95, 1.80]) - np.abs(exact.angle(x, y))), np.maximum(low - z, z - 38.4)) * .55


style('hair_mullet', mullet, ('w_mul',), mul_c, person=True, rough=1.1)


@paints('w_mulf')
def _(P):
    strands(P, ('w_mulf',), tail_of, wide=.80, rough=1.15, base=.95, sheet=(39.0, 37.5))
    P.dark(P.on('w_mulf') & (P.z > 36.4), .9)                                        # in the shade of the ends above it

# ---- spikes: stood out stiff all over a cropped head, with whatever there was to do it with
SPIKES = [((.05, 1.75, 40.75), (.15, 4.15, 42.75)), ((-1.05, 1.35, 40.75), (-1.95, 3.15, 43.05)), ((1.15, 1.30, 40.75), (2.25, 2.95, 42.75)), ((.10, .35, 41.35), (.10, .95, 45.05)), ((-1.35, .05, 40.85), (-3.25, .15, 43.55)), ((1.40, -.05, 40.8), (3.35, -.15, 43.25)),
          ((-.75, -1.25, 41.0), (-1.75, -2.45, 44.05)), ((.85, -1.35, 40.9), (1.95, -2.65, 43.75)), ((-1.55, -1.35, 39.6), (-3.35, -2.75, 40.95)), ((1.55, -1.40, 39.6), (3.25, -2.95, 40.75)), ((0, -2.25, 39.6), (.05, -4.65, 41.35)), ((-.65, -2.20, 38.0), (-1.05, -4.05, 38.4)), ((.7, -2.2, 38.0), (1.15, -4.05, 38.2))]
LONG_ = (1.18, .72, 1.05, .95, 1.22, .78, 1.15, .74, 1.0, 1.22, .92, .8, .7)                              # no two the same length, nor as thick
THICK_ = (1.10, .85, 1.05, 1.15, 1.05, .85, 1.10, .85, .95, 1.05, 1.0, .8, .8)
SPIKES = [(a, tuple(x + (y - x) * k for x, y in zip(a, b))) for (a, b), k in zip(SPIKES, LONG_)]


def nearest(q):
    """(which spike a place is nearest the middle of, how far off that middle, how far along it)."""
    best = None
    for i, (a, b) in enumerate(SPIKES):
        a, v = np.array(a), np.array(b) - np.array(a)
        t = np.clip((exact.by(q - a, v)) / (exact.by(v, v)), 0, 1)
        d = ln(q - a - t[..., None] * v)
        best = (np.zeros(d.shape), d, t) if best is None else tuple(np.where(d < best[1], x, y) for x, y in zip((np.full(d.shape, float(i)), d, t), best))
    return best


def spi_c(q):
    k, d, t = nearest(q)
    side = q[..., 0] * .8 + q[..., 1] * .6
    a = np.array([p[0] for p in SPIKES])[k.astype(int)]
    v = (np.array([p[1] for p in SPIKES]) - np.array([p[0] for p in SPIKES]))[k.astype(int)]
    mid = a + t[..., None] * v
    return k * 3 * WIDE + (side - mid[..., 0] * .8 - mid[..., 1] * .6) * 1.5 + 20.5 * WIDE


def spiked(self):
    under_head(self)
    line = lambda a, s: exact.interp(a, [0, .55, .92, 1.12, 1.34, 1.52, 1.95, 2.3, 3.15], [40.35, 40.3, 39.9, 38.6, 38.3, 38.9, 38.4, 37.2, 36.9]) - points_(a, 1, .24, .05, .7, 61.0)
    cones = [(sdf.cone(a, b, r, .05), np.array(a), np.array(b)) for (a, b), r in zip(SPIKES, THICK_)]

    def mass(q):
        """One head of hair that ends in points, run together at the root, a groove or two along each: apart to the root they were leaves on a plant."""
        d = scalp(q, .18, line, spi_c, deep=.05, uneven=.25)
        for f, a, b in cones:
            v = b - a
            t = np.clip((exact.by(q - a, v)) / (exact.by(v, v)), 0, 1)
            e = q - a - t[..., None] * v
            u = np.cross(v / exact.length(v), (0, 0, 1.0) if abs(v[2]) < .8 * exact.length(v) else (0, 1.0, 0))
            u /= exact.length(u)
            d = smin(d, f(q) + .16 * np.abs(exact.sin(3.2 * (exact.by(e, u)) / .55)) * t, .42)
        return d * .8
    self.add('hair_spikes', 'w_spi', 'head', mass, 'strand', ((0, -.3, 40.0), 6.6))
    return self


def spi_marks(P, on):
    k, d, t = nearest(P.r)
    P.light(on & (t > .55) & (d < .5), .7)                                       # stiffened, and pale at the ends with it
    P.dark(on & (t < .12) & (P.z > 38.5), .8)


style('hair_spikes', spiked, ('w_spi',), spi_c, base=.85, span=2.8, gloss=.5, marks=spi_marks)

# ---- a topknot: the sides shaved, the rest drawn up through a thong and let fall behind
UP = (.05, -1.10, 41.75)
TAIL = ((.05, -1.25, 42.15), (-.15, -1.75, 43.15), (-.45, -2.90, 43.45), (-.25, -3.95, 42.35), (.35, -4.45, 40.4), (1.05, -4.40, 38.1), (1.35, -4.10, 35.9))
THIN = (.50, .90, 1.20, 1.22, 1.00, .66, .08)
THICK = (.60, 1.05, 1.18, 1.12, .98, .80, .10)
# from the tie it bursts to both sides before it falls
SHED = (((-.1, -1.45, 42.7), (-2.35, -1.05, 43.7), .56), ((.2, -1.45, 42.7), (2.30, -1.25, 43.9), .54), ((-.1, -1.4, 42.8), (-.95, -.75, 45.0), .52), ((.2, -1.5, 42.8), (.95, -1.0, 44.7), .46), ((-.3, -2.2, 43.1), (-2.30, -2.75, 41.9), .48), ((.3, -2.2, 43.1), (2.25, -2.9, 41.7), .46),
        ((-.2, -4.1, 41.3), (-1.25, -4.8, 38.9), .46), ((.7, -4.4, 39.4), (2.05, -4.8, 37.2), .40))
# on a bowed head it goes over to one side and down past the temple by its own weight
OVER = ((.05, -1.25, 42.35), (-.55, -1.05, 43.75), (-1.90, -.55, 43.85), (-3.05, .25, 42.55), (-3.50, 1.35, 40.75), (-3.55, 2.60, 39.10), (-3.45, 3.80, 37.75))
LIMP = ((.05, -1.25, 42.35), (.55, -1.75, 43.65), (1.75, -2.20, 44.05), (3.00, -2.45, 43.35), (3.90, -2.55, 41.9), (4.45, -2.6, 40.1), (4.70, -2.6, 38.0))   # on the ground beside a head that lies on it
FALLEN, WAY = [False], [TAIL]


def lies(self):
    """Whether the head this is drawn on lies down: its crown points along the ground."""
    return float((exact.by(np.array(self.b.seg['head'].m), np.array((0, 0, 1.0))))[2]) < .5


def along_tail(q):
    """(how far round the plume from its outer side; the nearest place along it)."""
    best, tail = None, WAY[0]
    for i, (a, b) in enumerate(zip(tail, tail[1:])):
        a, v = np.array(a), np.array(b) - np.array(a)
        t = np.clip((exact.by(q - a, v)) / (exact.by(v, v)), 0, 1)
        e = q - a - t[..., None] * v
        d = ln(e)
        n = np.array((0, v[2], -v[1])) / math.hypot(v[1], v[2])
        off = exact.angle(q[..., 0] - (a + t[..., None] * v)[..., 0], -(exact.by(e, n)) + 1e-9)          # round the plume, from its outer side
        if FALLEN[0]:                                                             # from its upper side
            w = np.cross(v, (0, 1.0, 0))
            off = exact.angle(exact.by(e, w / ln(w)), e[..., 1] + 1e-9)
        best = (d, off, i + t) if best is None else tuple(np.where(d < best[0], x, y) for x, y in zip((d, off, i + t), best))
    return best[1], best[2]


def top_c(q):
    r = exact.angle(q[..., 0] - UP[0], np.where(np.abs(q[..., 1] - UP[1]) < .05, .05, q[..., 1] - UP[1])) * 2.05
    return r + 20.5 * WIDE


tail_c = lambda q: along_tail(q)[0] * 1.12 * WIDE + 40.5 * WIDE


def topknot(self):
    under_head(self)
    FALLEN[0], bowed = lies(self), self.b.pose.nod > .5
    tail = WAY[0] = LIMP if FALLEN[0] else OVER if bowed else TAIL
    thick = THICK if FALLEN[0] or bowed else THIN
    line = lambda a, s: exact.interp(a, [0, .5, .85, 1.25, 1.9, 2.5, 3.15], [40.55, 40.40, 40.25, 40.30, 40.10, 39.5, 39.1]) - points_(a, 1, .26, .0, .55, 71.0)
    self.add('hair_topknot', 'w_top', 'head', lambda q: scalp(q, .12, line, top_c, deep=.09, uneven=.12, shape=lambda q: smin(cap_(q), sdf.cone((UP[0], UP[1] + .05, 40.9), UP, .95, .55)(q), .35)), 'strand', ((0, -.2, 40.2), 4.2), 'h', .15)
    cones = [sdf.cone(a, b, r0, r1) for a, b, r0, r1 in zip(tail, tail[1:], thick, thick[1:])]
    ends_ = (((1.6, -2.2, 44.0), (1.0, -2.3, 45.0)), ((3.6, -2.5, 42.6), (4.7, -2.6, 42.9)), ((4.3, -2.6, 40.6), (3.5, -2.6, 39.0)), ((4.5, -2.6, 39.6), (5.4, -2.6, 38.4))) if FALLEN[0] else \
        (((-.5, -1.1, 43.6), (-.1, -.7, 45.0)), ((-3.2, .5, 42.2), (-4.3, .7, 41.3)), ((-3.5, 1.6, 40.5), (-3.0, 2.9, 38.4)), ((-3.5, 2.2, 39.6), (-4.4, 3.4, 38.0)))
    loose = [sdf.cone(a, b, .44, .05) for a, b in ends_] if FALLEN[0] or bowed else [sdf.cone(a, b, r, .05) for a, b, r in SHED]

    def plume(q):
        d = functools.reduce(lambda a, b: smin(a, b, .3), (f(q) for f in cones))
        d = functools.reduce(lambda a, b: smin(a, b, .2), (f(q) for f in loose), d)
        return (d - .14 * (locks(tail_c(q))[0] - .6)) * .85
    self.add('hair_topknot', 'w_tail', 'head', plume, 'strand', ((2.4, -2.1, 41.2), 5.6) if FALLEN[0] else ((-1.9, .9, 41.0), 6.4) if bowed else ((.2, -3.1, 40.6), 6.4))
    self.add('hair_topknot', 'w_tie', 'head', sdf.cylinder((UP[0], UP[1] - .02, UP[2] - .15), (UP[0], UP[1] - .14, UP[2] + .75), .80, .1), 'strand', (UP, 1.3))
    return self


@paints('w_tail')
def _(P):
    on = P.on('w_tail')
    off, t = along_tail(np.where(on[..., None], P.r, 0.0))
    g, k = locks(tail_c(np.where(on[..., None], P.r, 0.0)))
    up = P.light_on('head', P.n, wrap=.75)                                     # a plume stands clear of the head: its own shape takes the light
    P.place[on] = (.7 + 2.7 * exact.raised(up, .8) + np.where(g > .8, .55, 0) - np.where(g < .40, .9, 0) + (hash_(k, 7.0) - .5) * .8 - .5 * ramp(t, 3.6, 5.6))[on]


style('hair_topknot', topknot, ('w_top',), top_c, base=.65, span=3.1, gloss=.8)


@paints('w_tie')
def _(P):
    P.place[P.on('w_tie')] = .35


# ---- matted: ropes of it, as thick as a thumb, none the same length
ROPE = 1.62
mat_line = lambda a, s: exact.interp(a, [0, .50, .82, 1.02, 1.26, 3.15], [40.5, 40.4, 39.9, 38.0, 35.6, 35.0])          # the front ropes start behind the eye, or from the side nobody has one


def over_ears(q):
    """Thicker there, so that no ear looks out between two ropes."""
    a, s = round_(q)
    return .62 * exact.exp(-exact.sq((a - 1.52) / .42) - exact.sq((q[..., 2] - 38.1) / 1.5))


def mat_c(q):
    a, s = round_(q)
    down = a * s * 2.62 + .18 * exact.sin(q[..., 2] * .7 + 2.1 * a) + 40
    over = exact.angle(q[..., 0], np.maximum(q[..., 2] - 36.9, .2) + .35 * np.maximum(-q[..., 1], 0)) * 3.0 + .10 * q[..., 1] + 40
    k = ramp(q[..., 2], 40.4, 38.9)
    return over + (down - over) * k


def matted(self):
    under_head(self, core=True)
    self.add('hair_matted', 'w_mat', 'head', lambda q: scalp(q, .30, mat_line, mat_c, wide=ROPE, deep=.50, uneven=.5, lift=over_ears, shape=lobes(CAP, NAPE, ((0, -.5, 39.4), (2.62, 2.65, 2.35)), k=.6)), 'strand', ((0, 0, 38.6), 4.9), 'h', .4)
    return ropes_of(self, 'hair_matted')


def under_matted(self):
    """The same ropes under a hat: combed out they were another person's."""
    under_head(self, core=True)
    self.add('under_matted', 'w_mat', 'head', lambda q: scalp(q, .34, mat_line, mat_c, wide=ROPE, deep=.42, uneven=.5, lift=lambda q: over_ears(q) - .30 * ramp(q[..., 2], 38.3, 39.2)), 'strand', ((0, 0, 38.6), 4.9), 'h', .4)
    return ropes_of(self, 'under_matted')


def ropes_of(self, layer):
    def ropes(p):
        q = nape(self, p)
        a, s = round_(q)
        g, k = locks(mat_c(q), ROPE)
        z = q[..., 2]
        t = clamp((37.6 - z) / 7.6)
        rx, ry = 2.75 + 1.05 * exact.sin(t * 1.9), 2.90 + .90 * t
        d = (exact.hypot(q[..., 0] / rx, (q[..., 1] + .35) / ry) - 1) * 2.75
        low = 29.6 + 4.6 * hash_(k, 9.0) + 1.3 * (a < 1.5)
        tip = ramp(z, low + .9, low)                                                 # each comes to a blunt end of its own
        body = np.abs(d) - (.78 - .16 * t) + (1.05 + .5 * tip) * exact.raised(1 - g, 1.25)          # round, and apart from the next
        return np.maximum(np.maximum(body, exact.interp(t, [0, .3, .8, 1], [1.14, 1.14, 1.40, 1.6]) - a), np.maximum(low - z, z - 37.6)) * .55
    self.add(layer, 'w_matf', 'chest', ropes, 'strand', ((0, -.6, 33.6), 7.0), 'h', .4, free=True)
    return self


def mat_marks(P, on):
    g, k = locks(mat_c(P.r), ROPE)
    knot = np.mod(P.z * .62 + 3.1 * hash_(k, 21.0), 1.0)
    P.dark(on & (knot < .21) & (g > .2), 1.5)                                      # where it has felted into itself
    P.light(on & (knot > .62) & (g > .72), .5)


style('hair_matted', matted, ('w_mat', 'w_matf'), mat_c, person=True, wide=ROPE, base=.45, span=3.0, gloss=.35, rough=.9, marks=mat_marks)
draws(Person, 'under_matted')(under_matted)
adds('hair', 'under_matted', cut=('under',))
ends('under_matted')(shut)
listing.NEEDS_CHEST.append('under_matted')
part_of('fall_matted', under_matted, 'under_matted', 'w_mat')                        # out below a coif
joined('w_mat', 'w_matf')


# ---- a topknot under a hat: let down, tied at the nape, and out from under the brim or the coif
def under_topknot(self):
    under_head(self, core=True)
    b = self.b
    way = [('head', (.1, -1.6, 38.2)), ('head', (.1, -2.75, 37.3)), ('head', (.15, -3.35, 36.0)), ('chest', (.25, -3.75, 34.2)), ('chest', (.4, -3.95, 32.5)), ('chest', (.6, -3.95, 30.9))]
    if laid(self):
        way = [('head', (.3, -1.5, 37.2)), ('head', (1.7, -2.15, 36.4)), ('head', (3.2, -2.25, 36.3)), ('head', (4.4, -2.25, 37.2)), ('head', (5.0, -2.3, 38.8))]
    L = Line([b.at(o, p) for o, p in way], [exact.by(np.array(b.seg[o].m), np.array((0, .9 if laid(self) else -1.0, 0))) for o, _ in way])

    def body(p):
        s, side, o, past = L.at(p)
        g, k = locks(side + .3 * o + 5, .62)
        r = exact.interp(clamp(s / L.long), [0, .15, .45, .75, 1], [.55, .80, .98, .80, .30])
        return np.maximum(exact.hypot(side / 1.1, o / .85) - r - .12 * (g - .6), np.maximum(-s, s + past - L.long + 1.5 * hash_(k, 5.0))) * .7
    hung(self, 'under_topknot', 'w_let', body, L, 1.6)

    def cord(p):
        s, side, o, past = L.at(p)
        return np.maximum(exact.hypot(side / 1.05, o) - .74, np.abs(s - 1.75) - .34) * .85
    hung(self, 'under_topknot', 'w_cord', cord, L, 1.6)
    return self


draws(Person, 'under_topknot')(under_topknot)
adds('hair', 'under_topknot', cut=('under',))
ends('under_topknot')(shut)
listing.NEEDS_CHEST.append('under_topknot')


@paints('w_let', 'w_cord')
def _(P):
    t = P.on('w_let')
    g, k = locks(P.field('side') + .3 * P.field('out') + 5, .62)
    P.place[t] = (1.5 + 2.4 * day(P) + np.where(g > .8, .6, 0) - np.where(g < .45, 1.3, 0))[t]
    c = P.on('w_cord')
    P.place[c] = np.where(np.abs(P.field('s') - 1.75) < .12, 1.5, .2)[c]


part_of('fall_topknot', under_topknot, 'under_topknot')
