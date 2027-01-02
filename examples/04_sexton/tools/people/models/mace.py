"""The Wardens' shock mace, for one hand with a shield in the other: six flanges of steel round a core that runs hot, shut like the leaves of a flower, each thick at its root and drawn
out to a point where it is broadest; a turned collar under them, a short point on top. The core is the maul's own (`maul.py`): dull iron run dark red, and down the middle of every gap a
line of it that still burns, broken where the coil has died. The haft is as it was. `a` along it, `b` and `c` across."""
import exact
from hook import *
from shapes import poly

CORE, OUT, N = 1.5, 4.1, 6                                                 # the core, and how far the points stand out; how many flanges
THICK, THIN = .50, .34                                                     # half a flange, at its root and at its edge
EDGE = ((6.2, 1.5), (7.0, 2.25), (7.9, 2.2), (8.7, 2.35), (9.7, OUT), (10.7, 2.35), (11.5, 2.2), (12.4, 2.25), (13.0, 1.45))      # where it ends: (along the haft, out from it): a shoulder, the point, a shoulder
NICKS = ((0, 11.3, .50), (2, 8.2, .46), (3, 11.9, .44), (5, 7.9, .50))     # bites out of that: whose, where along, how large
INK = (13, 13, 15)
COIL = ('#140807', '#2b0d0a', '#48140e', '#651a12', '#80241a')             # these two ramps are the maul's
HEAT = ('#3a0604', '#7a130b', '#b3200f', '#d42a17', '#f0502c')
made(mc_coil=M(COIL, 1.0, 3.0, .02, 1.6, gloss=.2), mc_hot=M(HEAT, 1.2, 2.4, 0, 1.2, glow=True),
     mc_steel=M(('#0d0d0f', '#19181c', '#28272c', '#3a383e', '#4f4c52', '#68646a', '#858083', '#a39e9f', '#c2bdb8'), 1.6, 8.0),
     mc_rust=M(('#1d0f0a', '#381d14', '#573021', '#784731', '#986244'), .5, 3.0, .10, 1.4))
flat_of = poly(((EDGE[0][0], .4),) + EDGE + ((EDGE[-1][0], .4),))


def flange(k):
    """One of them, standing out from the core at its own angle round the haft."""
    t = 2 * math.pi * k / N
    c, s = math.cos(t), math.sin(t)
    bites = [(a, float(exact.interp(a, *zip(*EDGE))) + .45 * r, r) for i, a, r in NICKS if i == k]

    def dist(q):
        a, out, off = q[..., 0], q[..., 1] * c + q[..., 2] * s, np.abs(q[..., 2] * c - q[..., 1] * s)
        d = flat_of(a, out)
        e = off - THICK + (THICK - THIN) * clamp((out - CORE) / (OUT - CORE))
        for a_, o_, r in bites:
            d = np.maximum(d, r - exact.hypot(a - a_, out - o_))
        return np.maximum(np.maximum(d, e), (d + e + .16) * .7071) * .9
    return dist, (9.6, 2.1 * c, 2.1 * s)


def turned(w, name, mat, *line):
    """What comes off a lathe: a line (along the haft, out from it) taken round it."""
    (a0, r0), (a1, r1) = line[0], line[-1]
    f = poly(((a0, -1),) + line + ((a1, -1),))
    w.add(name, lambda q: f(q[..., 0], exact.hypot(q[..., 1], q[..., 2])) * .95, mat, ((a0 + a1) / 2, 0, 0), math.hypot((a1 - a0) / 2, max(r for _, r in line)) + .1)


def mace(w):
    w.bar('w_haft', (-3.4, 0, 0), (7.4, 0, 0), .52, 'dark')
    w.bar('w_wrap', (-2.5, 0, 0), (1.9, 0, 0), .72, 'strap')
    w.bar('w_foot', (-4.5, 0, 0), (-3.1, 0, 0), 1.0, 'iron')
    w.bar('w_ring', (1.8, 0, 0), (2.5, 0, 0), .98, 'brass')
    turned(w, 'mc_neck', 'iron', (3.9, .9), (4.1, 1.15), (4.6, 1.15), (4.8, .84), (5.6, .84))
    turned(w, 'mc_collar', 'iron', (5.3, 1.3), (5.6, 1.85), (6.2, 1.85), (6.5, 1.5))
    turned(w, 'mc_core', 'mc_coil', (6.3, CORE), (12.9, CORE))
    for k in range(N):
        f, middle = flange(k)
        w.add('mc_flange', f, 'mc_steel', middle, 4.1)
    turned(w, 'mc_cap', 'iron', (12.5, 1.3), (12.8, 1.45), (13.1, 1.3))      # small, and a short point on it: a broad cap and a ball are a head in a helm when it points this way
    turned(w, 'mc_finial', 'mc_steel', (13.0, .8), (13.4, .95), (13.7, .8), (15.2, .16))


listing.THINGS['mace'] = mace
for n_ in ('mace', 'st_mace', 'xl_mace', 'st_xl_mace'):
    named(n_)


@paints('mc_core', 'mc_flange', 'mc_collar', 'mc_neck', 'mc_cap', 'mc_finial')
def _(P):
    a, step = P.x, 2 * math.pi / N
    t = exact.angle(P.z, P.y) / step                                        # how far round the haft, in flanges
    k = np.mod(np.round(t), N)                                             # the nearest one
    m = P.on('mc_core')
    P.shift += np.where(m, (P.fbm(.4, 11) - .5) * .9, 0)
    aside = exact.hypot(P.y, P.z) * exact.sin((t - np.floor(t) - .5) * step)     # of the middle of a gap
    alive = exact.sin(2.3 * a + 2.1 * np.floor(t)) + .8 * (P.fbm(.35, 23) - .5) > -.62
    P.as_(m & ~ink.overlaps(P.frame, .55) & (np.abs(aside) < .19) & (a > 7.2) & (a < 12.2) & alive, 'mc_hot')      # not where a flange before it throws its line
    s = P.on('mc_flange')
    out = P.y * exact.cos(k * step) + P.z * exact.sin(k * step)
    d = flat_of(a, out)
    L = exact.total(P.frame.normal * np.array(P.frame.key), -1)                   # flat steel: one step a side
    P.place[s] = (np.select([L > .36, L > .12, L > -.15], [6.1, 5.1, 4.1], 3.1) - (P.frame.shadow < .5))[s]
    P.light(s & (d > -.26), 1.0)                                           # the edges are worn bright
    P.light(s & (out > 2.85), 1.0)                                         # and the points brightest
    P.dark(s & (out < CORE + .45), 1.0)                                    # the roots are black with soot
    P.dark(s & (d < -.3) & (P.fbm(.45, 5) > .66), 1.0)
    near_ = np.where(k == 1, a - 6.2, np.where(k == 4, 12.9 - a, 9.0)) + 3.2 * (P.fbm(.7, 35) - .5)
    P.as_(s & (d < -.12) & (near_ < 1.6), 'mc_rust')                       # rust creeps in from the collar on one, from the cap on another
    P.as_(P.on('mc_collar', 'mc_cap', 'mc_neck', 'mc_finial') & (P.fbm(.5, 13) > .64), 'mc_rust')


@ends('mace', 'st_mace', 'xl_mace', 'st_xl_mace')
def _(E):
    """What shows of a flange behind another is broad enough to be one, or it is not there; a texel unlike all eight round it takes the commonest of their colours; a crumb goes."""
    img = E.img
    steel = lambda: (img[..., 3] > 0) & (img[..., :3] != INK).any(-1)      # all there is but ink

    def spread(m, lo, hi):
        q = np.pad(m, 3)
        return np.any([np.roll(q, (y, x), (0, 1)) for y in range(lo, hi + 1) for x in range(lo, hi + 1)], 0)[3:-3, 3:-3]
    on, clear = steel(), spread(img[..., 3] == 0, -2, 2)
    for i, n in enumerate(E.frame.names):
        if n.startswith('mc_flange'):
            lab, _ = marks.pieces_of(on & (E.frame.part == i))
            for j in range(1, lab.max() + 1):
                q = lab == j
                if exact.total(q[:-1, :-1] & q[1:, :-1] & q[:-1, 1:] & q[1:, 1:]) < 5:      # squares of four
                    img[q] = 0 if (q & clear).any() else (*INK, 255)
    on = steel()
    img[(img[..., 3] > 0) & ~on & ~spread(on, -1, 2)] = 0                  # ink that is round nothing any more
    img[marks.swept_clean(img, 14)] = 0
    gone = img[..., 3] == 0
    E.nrm[gone], E.glow[gone] = 0, False
    beside = [(y, x) for y in (-1, 0, 1) for x in (-1, 0, 1) if y or x]
    ink_ = INK[0] | INK[1] << 8 | INK[2] << 16 | 255 << 24
    for _ in range(3):
        v = np.pad(exact.by(img.astype(np.int64), (1, 256, 65536, 16777216)), 1)    # a colour a number, 0 where there is nothing
        near_ = np.stack([v[1 + y:v.shape[0] - 1 + y, 1 + x:v.shape[1] - 1 + x] for y, x in beside])
        v = v[1:-1, 1:-1]
        for y, x in np.argwhere((v > 0) & (v != ink_) & ~E.glow & ~(near_ == v).any(0)):
            of = [int(c) for c in near_[:, y, x] if c and c != ink_]
            if of:
                c = max(sorted(set(of)), key=of.count)
                img[y, x] = (c & 255, c >> 8 & 255, c >> 16 & 255, 255)
