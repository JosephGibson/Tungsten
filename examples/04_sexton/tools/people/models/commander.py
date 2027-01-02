"""The helm of whoever leads the Wardens: theirs, made open. The face is bare from the brows to the chin between two cheek plates edged in gilt; an
eagle spreads its wings on the brow, a small red lamp burns on the right earpiece, and over it all stands a legionary's crest: a thick brush of stiff
oxblood horsehair in a gilt holder, from the brow back over the crown, let fall behind the nape as a tail that two bars of rank hold to the steel."""
import exact
import functools
from hook import *
from lib_hats import settled
from cut import *
from shapes import poly

C = (0, .05, 38.7)
FLAT = hull(C, [((1, 0, 0), 2.80), ((.12, .12, .985), 2.86), ((0, .80, .60), 3.06), ((.10, .99, 0), 3.02), ((.74, .67, 0), 3.34), ((.74, -.67, 0), 3.30), ((.06, -.98, .12), 3.0), ((0, 0, -1), 2.75)])


def bell(q):
    x, y, z = q[..., 0], q[..., 1] - .1, q[..., 2]
    prof = exact.interp(z, [34.8, 36.4, 38.0, 39.4, 40.3, 41.1, 41.7, 42.1], [3.10, 3.06, 3.10, 3.02, 2.74, 2.18, 1.30, .2])
    return np.maximum(exact.hypot(x, y * .95) - prof, z - 42.1) * .8


crown = blend(FLAT, bell, .55)
half = lambda z: exact.interp(z, [34.4, 35.6, 36.7, 37.3, 38.2, 39.4], [1.30, 1.56, 1.70, 2.14, 2.32, 2.20])     # how far out the opening's edge is: wide at the eyes, close at the mouth
fore_ = lambda z: exact.interp(z, [34.6, 35.8, 36.7, 37.4, 39.0, 40.0], [1.85, 2.30, 2.25, 1.50, 1.42, 1.75])    # and how far ahead the steel goes, seen from the side
BROW = 39.92
edge = lambda q: np.maximum(np.minimum(np.abs(q[..., 0]) - half(q[..., 2]), fore_(q[..., 2]) - q[..., 1]), q[..., 2] - BROW)      # below 0 where the face is bare
open_ = lambda q: np.maximum(edge(q) * .75, .3 - q[..., 1])
JAW = blend(hull((0, .3, 36.4), [((.52, .85, -.06), 2.72), ((.86, .51, 0), 3.0), ((1, 0, 0), 2.86), ((0, .30, -.95), 2.05), ((.55, .3, -.78), 2.45), ((0, -1, 0), 1.6)]), E((0, .75, 36.3), (2.85, 2.75, 2.5)), .45)

# ---- the crest. Its hairs are lines in the helm's middle plane, each from its root in the holder to its tip: (how far along the holder, its five places (ahead, up)).
# Over the crown they stand like spokes; behind it each falls farther than the last
HAIRS = [
    (0.00, [(1.92, 41.50), (2.13, 42.24), (2.36, 42.96), (2.62, 43.68), (2.94, 44.36)]),
    (0.13, [(1.02, 42.02), (1.18, 42.78), (1.35, 43.54), (1.53, 44.28), (1.72, 45.02)]),
    (0.27, [(0.00, 42.20), (0.00, 43.00), (0.00, 43.80), (0.00, 44.60), (-.02, 45.40)]),
    (0.41, [(-1.00, 42.15), (-1.22, 42.90), (-1.47, 43.62), (-1.74, 44.33), (-2.04, 45.02)]),
    (0.54, [(-1.95, 41.75), (-2.42, 42.42), (-2.90, 43.03), (-3.38, 43.57), (-3.86, 44.00)]),
    (0.66, [(-2.62, 41.10), (-3.30, 41.66), (-3.96, 42.07), (-4.54, 42.25), (-4.94, 42.10)]),
    (0.76, [(-2.90, 40.55), (-3.56, 40.84), (-4.12, 40.86), (-4.58, 40.60), (-4.85, 40.10)]),
    (0.82, [(-2.98, 40.22), (-3.58, 40.32), (-4.02, 40.05), (-4.34, 39.45), (-4.48, 38.60)]),
    (0.87, [(-3.03, 40.00), (-3.56, 39.95), (-3.98, 39.35), (-4.30, 38.35), (-4.80, 37.00)]),
    (0.92, [(-3.06, 39.80), (-3.50, 39.62), (-3.86, 38.80), (-4.24, 37.30), (-5.05, 35.35)]),
    (1.00, [(-3.08, 39.50), (-3.28, 39.05), (-3.38, 38.20), (-3.52, 36.70), (-3.88, 34.85)]),
]


def bent(root, over, tip):
    """A hair from its root to its tip, drawn toward `over` on the way: its five places."""
    return [tuple(exact.sq(1 - t) * r + 2 * t * (1 - t) * o + t * t * e for r, o, e in zip(root, over, tip)) for t in (0, .25, .5, .75, 1)]


# seen from a corner before them, what goes back also goes up, and the crest of the side view ends in an upright edge: there it is longer behind and lies back, so that it goes down past the crown
SWEPT = [
    (0.00, bent((1.92, 41.50), (2.30, 42.95), (2.60, 44.30))),
    (0.13, bent((1.02, 42.02), (1.22, 43.55), (1.35, 45.00))),
    (0.27, bent((0.00, 42.20), (-.10, 43.80), (-.35, 45.30))),
    (0.41, bent((-1.00, 42.15), (-1.55, 43.60), (-2.10, 44.65))),
    (0.54, bent((-1.95, 41.75), (-2.95, 43.15), (-3.75, 43.45))),
    (0.66, bent((-2.62, 41.10), (-4.05, 42.45), (-5.25, 41.85))),
    (0.76, bent((-2.90, 40.55), (-4.75, 41.75), (-6.20, 39.90))),
    (0.82, bent((-2.98, 40.22), (-5.10, 41.20), (-6.85, 38.60))),
    (0.87, bent((-3.03, 40.00), (-5.25, 40.65), (-7.10, 37.40))),
    (0.92, bent((-3.06, 39.80), (-5.15, 40.00), (-6.80, 36.40))),
    (0.96, bent((-3.07, 39.65), (-4.60, 39.20), (-5.60, 35.60))),
    (1.00, [(-3.08, 39.50), (-3.28, 39.05), (-3.38, 38.20), (-3.52, 36.70), (-3.88, 34.95)]),
]
LOCKS = 14                                                                # from the front to the back
STRAY, PARTED = ((.335, .13),), ((.19, .17), (.47, .15))      # a hair or two out of line: (where, how much longer); and where it has parted deep
LOW_, STEP, SPAN = (-7.9, 33.6), .05, (258, 272)                          # the plane as a table: its corner, a cell, how many
FAN = {'s': ((-1.73, 3.0), [0, 1.3, 2.3, 3.3, 4.3, 8.3, 9.3, 10.3, 11.3, 12.3, 13.3, 17], [.35, .62, .84, 1.06, 1.25, 1.25, 1.12, 1.06, .98, .95, .88, .84]),        # a plume, round at its top
       'sb': ((-3.30, 1.05), [0, .8, 1.8, 2.8, 3.8, 15, 18, 21, 24], [.40, .64, .86, 1.06, 1.25, 1.25, 1.10, .98, .86])}
noise_ = lambda k, s=0.0: np.mod(exact.sin((k + s) * 12.9898) * 43758.5453, 1.0)
lock_ = lambda a: a * LOCKS + .30 * exact.sin(a * 37.0) + .2 + 5.6 * np.maximum(a - .82, 0)


def through(xs, ys, x):
    """A smooth way through (xs, ys) at `x`."""
    xs, ys = np.array(xs, float), np.array(ys, float)
    m = np.gradient(ys, xs, axis=0)
    i = np.clip(np.searchsorted(xs, x, 'right') - 1, 0, len(xs) - 2)
    sh = (len(x),) + (1,) * (ys.ndim - 1)
    h = (xs[i + 1] - xs[i]).reshape(sh)
    t = (x - xs[i]).reshape(sh) / h
    return ys[i] * (1 + 2 * t) * exact.sq(1 - t) + h * m[i] * t * exact.sq(1 - t) + ys[i + 1] * t * t * (3 - 2 * t) + h * m[i + 1] * t * t * (t - 1)


@functools.lru_cache(maxsize=None)
def crest_(upto=1.0, view='e'):
    """The plane's tables: how far a place is from the crest's outline, which hair it is on (0 in front to 1 behind), how far up that hair (0 to 1), how wide the
    brush is there, and the outline's way out. `upto`: no hair behind this one. `view`: what it is drawn for, upright or bowed; lying down it is the side's."""
    hairs = SWEPT if view == 'se' else HAIRS
    a, v = np.linspace(0, upto, 1101), np.linspace(-.04, 1.24, 361)
    K = through([k[0] for k in hairs], [k[1] for k in hairs], a)
    P = through([0, .25, .5, .75, 1], K.transpose(1, 0, 2), np.clip(v, 0, 1)).transpose(1, 0, 2)
    way = (P[:, np.argmin(np.abs(v - 1))] - P[:, np.argmin(np.abs(v - .97))]) / .03
    P = P + np.clip(v - 1, 0, None)[None, :, None] * way[:, None] + np.clip(v, None, 0)[None, :, None] * ((K[:, 1] - K[:, 0]) * 4)[:, None]
    long = exact.total(ln(np.diff(P, axis=1)), 1) / 1.28
    # where each lock ends
    c = lock_(a)
    k, g = np.floor(c), np.abs(exact.sin(np.pi * c))
    end = 1 + (noise_(k, 5.0) - .5) * .20 / long - .16 * exact.sq(1 - g) / long
    for at, more in STRAY if view != 'se' else ():                         # there it would make a peak of it
        end = np.maximum(end, 1 + more * (np.abs(a - at) < .015))
    for at, deep in PARTED:
        end = end - deep * exact.raised(np.clip(1 - np.abs(a - at) / .016, 0, 1), .7)
    j = np.clip(np.searchsorted(v, end), 0, len(v) - 1)
    tips = P[np.arange(len(a)), j]
    way_ = np.concatenate([P[0, 8:j[0]:12], tips[::3], P[-1, 8:j[-1]:12][::-1], P[::-22, 8]])
    outline = poly(way_[ln(way_ - np.roll(way_, 1, 0)) > 1e-3])
    yy, zz = np.meshgrid(LOW_[0] + STEP * np.arange(SPAN[0]), LOW_[1] + STEP * np.arange(SPAN[1]), indexing='ij')
    D = outline(yy, zz)
    A, V, on = np.zeros(SPAN), np.zeros(SPAN), np.zeros(SPAN, bool)
    iy, iz = np.round((P[..., 0] - LOW_[0]) / STEP).astype(int), np.round((P[..., 1] - LOW_[1]) / STEP).astype(int)
    ok = (iy >= 0) & (iz >= 0) & (iy < SPAN[0]) & (iz < SPAN[1])
    aa, vv = np.broadcast_to(a[:, None], ok.shape), np.broadcast_to(v[None], ok.shape)
    A[iy[ok], iz[ok]], V[iy[ok], iz[ok]], on[iy[ok], iz[ok]] = aa[ok], vv[ok], True
    for _ in range(26):                                                    # and a little way past it, as at its nearest edge
        for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
            m = ~on & ink.beside(on, dy, dx, False)
            A[m], V[m] = ink.beside(A, dy, dx, 0.0)[m], ink.beside(V, dy, dx, 0.0)[m]
            on |= m
    brush = .50 + exact.interp(A, [0, .12, .28, .45, .62], [.56, .66, .76, .78, .62]) * exact.raised(np.clip(V, 0, 1), .9)
    tail = exact.interp(zz, [34.7, 35.6, 36.6, 37.5, 38.5, 39.3, 40.4, 41.5], [1.24, 1.42, 1.22, .94, .74, .76, .94, 1.04] if view in ('n', 'ne') else [.80, 1.02, 1.04, .88, .74, .78, .96, 1.04])
    H = brush + (tail - brush) * ramp(A, .62, .84) * (ramp(V, .28, .55) if view == 'se' else 1)         # thin at the root, or it hides the holder where that goes round the crown
    if view in FAN:                                                          # from before, its outline is its width alone: by how many texels a place is under its top there
        (fy, fz), down, half = FAN[view]
        up = fy * yy + fz * zz
        H = exact.interp(up[D < 0].max() - up, down, half)
    gy, gz = np.gradient(D, STEP)
    return D, A, V, H, gy, gz, ({'n': (.45, 2.6)}.get(view, (.12, 3)) + (view in FAN,))                       # the last: how round its top is from side to side


def of_plane(q, T, *which):
    """Some of those tables at points."""
    y, z = np.clip((q[..., 1] - LOW_[0]) / STEP, 0, SPAN[0] - 1.001), np.clip((q[..., 2] - LOW_[1]) / STEP, 0, SPAN[1] - 1.001)
    i, j = y.astype(int), z.astype(int)
    f, g = y - i, z - j
    return [(T[n][i, j] * (1 - f) + T[n][i + 1, j] * f) * (1 - g) + (T[n][i, j + 1] * (1 - f) + T[n][i + 1, j + 1] * f) * g for n in which]


rows_ = lambda X: (X + 1) * 1.5                                                  # which of three locks across the brush


def hair(q, T):
    D, a, v, H = of_plane(q, T, 0, 1, 2, 3)
    if T[6][2]:                                                              # a texel more on its far side from the light, so that it widens by one at a time
        H = H * np.where(q[..., 0] > 0, 1.08, .97)
    X = q[..., 0] / H
    g, gx = np.abs(exact.sin(np.pi * lock_(a))), np.abs(exact.sin(np.pi * rows_(X)))
    up = ramp(v, .10, .55)
    side = np.abs(q[..., 0]) - H + .13 * exact.raised(1 - g, 1.5) * up
    d = D + (np.where(a < .7, .34, .10) * exact.raised(1 - gx, 2.5) + np.where(a < .7, T[6][0], .12) * exact.raised(np.clip(np.abs(X), 0, 1), T[6][1])) * up
    low = 34.70 + .55 * exact.sq(X) + np.minimum(exact.sq(q[..., 1] + 4.85), .9)                          # the tail's own ragged end, longest in the middle and behind
    d = np.maximum(d, low + .8 * noise_(np.floor(rows_(X) * 2), 9.0) * (1 - .6 * np.abs(exact.sin(np.pi * rows_(X) * 2))) - q[..., 2])
    return -smin(-side, -d, .22) * .72


angle = lambda q: exact.angle(q[..., 2] - 38.5, q[..., 1] + .05)                     # round the crown from ahead, over the top


@draws(Head, 'commander')
def commander(self):
    L, b = 'hat', 'head'
    self.add(L, 'dome', b, both(crown, hull(C, [((0, .52, -.854), 1.62), ((0, 0, -1), 2.75)]), lambda q: -open_(q)), 'ceramic', ((0, 0, 38.8), 5.2))
    cheek = both(JAW, lambda q: -.12 * np.abs(q[..., 0]) - .30 * (q[..., 1] - .3) + .947 * (q[..., 2] - 36.4) - .9, lambda q: -open_(q), lambda q: 34.7 + .30 * np.maximum(q[..., 1] - .6, 0) - q[..., 2])
    self.add(L, 'cm_cheek', b, cheek, 'ceramic', ((0, .8, 36.6), 4.2))
    brow = both(lambda q: crown(q) - .46, lambda q: BROW - .02 - q[..., 2], lambda q: q[..., 2] - 40.95 - .30 * np.maximum(0, 1.2 - np.abs(q[..., 0])), lambda q: .6 - q[..., 1])
    self.add(L, 'brow_', b, brow, 'ceramic', ((0, 1.7, 40.3), 3.6))
    self.add(L, 'nape', b, both(slab((0, -2.75, 35.9), (0, -.86, .51), 2.7, .34, 1.5, cut_=0, low=1.35), lambda q: exact.hypot(q[..., 0], q[..., 1] + .3) - 3.6), 'ceramic2', ((0, -2.8, 35.8), 3.4))
    for s in SIDES:
        self.add(L, 'earcup', b, beam((2.7 * s, .1, 38.0), (3.75 * s, .1, 38.0), 1.32, up=Z, cut_=1.14), 'iron', ((3.2 * s, .1, 38.0), 2.0))
        self.add(L, 'earmesh', b, beam((3.4 * s, .1, 37.55), (3.88 * s, .1, 37.55), .66, up=Z, cut_=1.14), 'brass', ((3.66 * s, .1, 37.55), 1.2))
    self.add(L, 'cm_lamp', b, cornered((3.42, .80, 39.10), (.40, .36, .36), .05), 'redlit', ((3.45, .85, 39.15), .9))
    lies = abs(self.b.pose.lean) > 1                                       # on someone's back the tail is under them, and so is what of the brush is behind the crown
    hid = self.b.pose.nod > .5 and self.facing in ('s', 'se')              # and on a bowed head, seen from before, it is behind the helm
    T = crest_(.58 if lies else .80 if hid and self.facing == 's' else 1.0, 'e' if lies else 'sb' if hid and self.facing == 's' else self.facing)
    brush = (lambda p: np.maximum(hair(self.q(b, p), T), .25 - p[..., 2])) if lies else (lambda q: hair(q, T))
    self.add(L, 'cm_hair', b, brush, 'cm_hair', ((0, -1.2, 40.3), 7.4), free=lies)
    thick = (lambda q: exact.interp(angle(q), [1.9, 2.8], [.82, .46])) if self.facing == 'se' and not lies else (lambda q: .82)      # from a corner it thins out as it goes over the crown
    hold = lambda q: np.maximum(np.maximum(crown(q) - thick(q), np.abs(q[..., 0]) - .78), np.maximum(1.0 - angle(q), angle(q) - 2.80)) * .85
    self.add(L, 'cm_hold', b, hold, 'gilt', ((0, -.4, 40.6), 4.4))
    self.add(L, 'cm_hold', b, cornered((0, 1.98, 41.78), (.80, .34, .34), .06), 'gilt', ((0, 1.98, 41.78), 1.2))
    if not (lies or hid):
        for z in (39.0, 38.0):
            self.add(L, 'cm_bar', b, cornered((0, -3.86, z), (.96, .86, .31), .06), 'gilt', ((0, -3.86, z), 1.5))
    return self


adds('hat', 'commander')
made(cm_hair=M(('#240806', '#430e0a', '#741a11', '#a32a1b', '#cb4029', '#e8694a'), 1.0, 4.6, .0, 1.0))


@paints('dome', 'cm_cheek', 'brow_')
def _(P):
    if getattr(P.frame, 'piece', None) != 'commander':
        return
    e, d, c, b = edge(P.r), P.on('dome'), P.on('cm_cheek'), P.on('brow_')
    out = (P.n[..., 2] > -.45) | (P.frame.turn != 'lying')                                 # on someone's back it is seen from below, and there it would be a yellow fringe
    P.as_((d | c) & (e < .40) & (P.y > .3) & (P.z < BROW) & out, 'gilt')                   # the opening is edged in gilt
    P.as_(b & (P.z < BROW + .36) & out, 'gilt')
    P.dark((b | d) & ~out, 1.6)
    P.over[d & (P.over == 'white')] = ''                                                   # a Warden's number has no place beside the crest
    P.dark((d | b) & (P.ax < 1.02) & (angle(P.r) > .80) & (angle(P.r) < 2.9), 2.0)         # the seam where the holder stands on the steel
    P.dark(c & (e > .40) & (e < .66), 1.4)
    for y, z in ((.35, 35.5), (.35, 36.6), (1.6, 35.4)):                                  # rivets
        P.light(c & (exact.hypot(P.y - y, P.z - z) < .24), 2.0)


def parting(c, on):
    """(the line between two locks, a texel wide whichever way they run; the texel on its lit side), where a lock is wide enough to be drawn."""
    v = np.where(on, c, np.nan)
    left, up = ink.beside(v, 0, -1, np.nan), ink.beside(v, -1, 0, np.nan)
    dx, dy = np.nan_to_num(np.abs(v - left), nan=0.0), np.nan_to_num(np.abs(v - up), nan=0.0)
    flat_ = dx >= dy
    line = on & np.where(flat_, np.floor(v) != np.floor(left), np.floor(v) != np.floor(up)) & np.where(flat_, ~np.isnan(left), ~np.isnan(up)) & (np.maximum(dx, dy) < .62)
    return line, on & ~line & np.where(flat_, ink.beside(line, 0, -1, False), ink.beside(line, -1, 0, False))


@paints('cm_hair')
def _(P):
    on, view = P.on('cm_hair'), P.frame.view
    q = np.where(on[..., None], P.r, 0.0)
    D, a, v, H, oy, oz = of_plane(q, crest_(.58, 'e') if P.frame.turn == 'lying' else crest_(1.0, 'sb' if view == 's' and P.frame.turn == 'bowed' else view), 0, 1, 2, 3, 4, 5)
    X, v = q[..., 0] / H, np.clip(v, 0, 1)
    flank = np.abs(q[..., 0]) > H - .17                                                      # its two flats; the rest is the cut edge, and the tail's outer side
    n = np.stack([np.where(flank, np.sign(X), X * .6), np.where(flank, .35 * v, 1) * oy, np.where(flank, .35 * v, 1) * oz], -1)
    L = P.light_on('head', n / np.maximum(ln(n), 1e-6)[..., None])
    c, r = lock_(a), rows_(X)
    k = np.floor(c / 2)
    # on a flat: partings from the root to the tip, between them shorter ones from the tip in; dark in the holder, a step lighter where it was cut
    deep, lit_ = parting(c / 2, on & flank)
    short, _ = parting(c, on & flank & (a < .78))
    f = np.select([v < .12 + .10 * noise_(k, 1.0), v < .46 + .16 * noise_(k, 2.0), v < .80 + .12 * noise_(np.floor(c), 3.0)], [.9, 2.0, 2.6], 3.2)
    f = np.where(deep, np.minimum(f - 1.1, 1.3), np.where(short & (v > (.40 if view == 'e' else .62)), f - .8, f + .5 * lit_))
    # the edge, seen from before, from above and from behind: the same hair end on, and the light on it
    line, lit_ = parting(c if view == 'e' else r, on & ~flank)
    own = noise_(np.floor(r * 2), 6.0) - .5                                                  # each strand turns from one tone to the next at a height of its own
    g = np.where(a < .06, np.select([v < .16 + .1 * own, v < .5 + .3 * own], [.9, 2.3], 3.0), 3.9 - .9 * ramp(a + .24 * own, .48, .76))
    g = np.where(line, g - 1.2, g + .5 * lit_)
    P.place[on] = (np.where(flank, f, g) + 1.4 * (L - .45) * ramp(v, .05, .4))[on]


@paints('cm_hold', 'cm_bar')
def _(P):
    if getattr(P.frame, 'piece', None) != 'commander':
        return
    h, b = P.on('cm_hold'), P.on('cm_bar')
    P.dark(h & (np.mod(angle(P.r) / .25, 1.0) < .30) & (P.y < 1.6), 1.7)                    # a socket for each lock
    P.place[h & (P.y > 1.95) & (P.z < 41.95)] = 2.4                                        # and its face keeps back from the eagle under it
    P.place[b] = np.where(np.mod(P.z + .5, 1.0) > .5, 4.4, 2.2)[b]


BIRD = {9: ('h.......d', 'gh.hh..gd', 'ggh.hhggd', '.gghhggd.', '..dghgd..', '...dgd...', '..d.g.d..'),
        7: ('h.....d', 'gh.hhgd', 'gghhggd', '.gghgd.', '..dgd..', '.d.g.d.')}
GOLD = dict(h=look.GILT[6], g=look.GILT[5], d=look.GILT[3])


@ends('commander')
def _(E):
    n = E.seen('head', (0, .9, .4))
    if n > .5:
        E.stamp(E.texel('head', (0, 3.1, 40.95)), BIRD[9 if n > .8 else 7], GOLD)
    if E.facing == 'n' and E.seen('head', (0, -1, .1)) > .5:                              # and two bars of rank for those who follow
        E.stamp(E.texel('head', (0, -2.95 if E.name == 'lying' else -4.72, 38.5)), ('hhggg', 'ddddd', '.....', 'hhggg', 'ddddd') if E.facing == 'n' else ('hggg', 'dddd', '....', 'hggg', 'dddd'), dict(h=look.GILT[5], g=look.GILT[4], d=look.GILT[2]))
    if E.facing == 'se' and E.name == 'up':                                                  # the gilt of the holder goes over the crown with it, thinning, and out of sight behind
        fr = E.frame
        of = lambda part: fr.hit & np.isin(fr.part, [i for i, n in enumerate(fr.names) if n.split('#')[0] == part])
        dark, hold, dome = E.img[..., :3].max(-1) < 24, of('cm_hold'), of('dome')
        ys, xs = np.nonzero(hold & ~dark)
        top, left = ys.min(), xs[ys == ys.min()].min()
        E.put(left, top, look.OUT)
        for k, step in ((1, 4), (2, 2), (3, 2)):
            row = np.nonzero((dome | hold)[top + k] & ~dark[top + k])[0]
            if len(row) and dark[top + k, row.min() - 1]:
                E.put(row.min() - 1, top + k, look.GILT[step])
    settled(E)
