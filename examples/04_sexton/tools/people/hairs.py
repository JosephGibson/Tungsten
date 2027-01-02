"""What every head of hair is made with: a scalp grown off the skull and cut by
its own hairline, a fall that hangs from the nape, and the strands: a place
across them (`FIELD`'s `c`) that the model is grooved by and the marks are laid
by, so that both agree. The brows are a stamp on every one.
"""
import exact
import functools
import skull as S
from hook import *

STRAND = ('#26262a', '#4c4b50', '#7a7879', '#aba7a4', '#dcd8d2')
made(strand=M(STRAND, .3, 4.0, .0, 2.0))
WIDE = .92                                                                # a lock across, three texels
hash_ = lambda k, s=0.0: np.mod(exact.sin((k + s) * 12.9898) * 43758.5453, 1.0)


def round_(q):
    """(how far round from ahead, 0 to pi; x's side)."""
    return np.abs(exact.angle(q[..., 0], q[..., 1] + .15)), np.sign(q[..., 0])


def locks(c, wide=WIDE):
    """(0 between two locks to 1 on one, the lock's own number)."""
    return np.abs(exact.sin(np.pi * c / wide)), np.floor(c / wide)


def flow(q, part=0.0, back=.10, crown=-.9, wide=2.3):
    """The lock a point is in where hair falls from a parting at `part`: across it over the top and down the side, swept `back` as it
    goes, and from behind the crown round to the nape."""
    x, y = q[..., 0] - part, q[..., 1] - crown
    off = np.abs(x)
    ahead = y + back * off
    behind = -wide * exact.angle(np.maximum(-y, 0), np.maximum(off, .05))
    return np.where(y > 0, ahead, behind + back * off) * np.where(x < 0, -1, 1) + 40


def thrown(q, part, back=.34):
    """`flow` for a forelock: down the steep of the brow its locks keep their width."""
    y, z = q[..., 1] + .9, q[..., 2]
    front = ramp(q[..., 1], .6, 1.7)
    m = np.array(q, float)
    m[..., 1] = q[..., 1] + (3.0 * exact.angle(y, np.maximum(z - 37.2, .3)) + .25 - y) * front
    return flow(m, part, back)


def lobes(*of, k=.5):
    """Ellipsoids run together, each (its middle, its half widths)."""
    es = [S.E_(m, r) for m, r in of]
    return lambda q: functools.reduce(lambda a, b: smin(a, b, k), (e(q) for e in es))


CAP = ((0, -.05, 38.8), (2.5, 2.78, 2.72))
NAPE = ((0, -1.12, 36.35), (1.42, 1.12, 1.75))                            # where it runs down on to the neck, narrower
cap_ = lobes(CAP, NAPE, k=.6)


def tufts(q, d, *of, k=.18):
    """Locks that stand off the rest: each a cone, (from, to, how thick at the root)."""
    for a, b, r in of:
        d = smin(d, sdf.cone(a, b, r, .07)(q), k)
    return d


def points_(a, s, step, low, high, seed, way=1):
    """How far below its line each lock's end hangs: a row of points `step` round, each longest where it ends, going `way`."""
    u = a * s * way / step
    k = np.floor(u)
    return (low + (high - low) * hash_(k, seed)) * (u - k)


NAPE_DOWN = [0.0]                                                         # how much lower the picture being drawn has its hair at the nape: on a bowed head that is what is seen


def scalp(q, off, line, c, wide=WIDE, deep=.12, uneven=.35, lift=None, shape=cap_):
    """`shape` (the skull's cap) grown by `off`, kept above `line(round, side)`; `c(q)` says which lock a point is in."""
    a, s = round_(q)
    g, k = locks(c(q), wide)
    o = off if lift is None else off + lift(q)
    d = shape(q) - o - deep * (g - .6)
    edge = line(a, s) - NAPE_DOWN[0] * ramp(a, 1.8, 2.5) - uneven * (hash_(k) - .35) - q[..., 2]
    return np.maximum(d, edge * .9) * .85


def fall(q, top, low, c, half, r=(2.55, 2.75), spread=(.5, .75), thick=.42, wide=WIDE, uneven=.9, middle=-.35):
    """What hangs below the scalp: a sheet round the neck and down the back, open `half` either side of ahead."""
    x, y, z = q[..., 0], q[..., 1] - middle, q[..., 2]
    t = clamp((top - z) / (top - low))
    g, k = locks(c(q), wide)
    rx, ry = r[0] + spread[0] * exact.sin(t * 1.9), r[1] + spread[1] * t
    d = (exact.hypot(x / rx, y / ry) - 1) * min(r)
    d = np.abs(d) - thick * (1 - .45 * t) - .10 * (g - .6)
    a = np.abs(exact.angle(x, y + 1e-9))
    return np.maximum(np.maximum(d, (half(t) if callable(half) else half) - a), np.maximum(low + uneven * hash_(k, 3.0) + .5 * (a < 1.7) - z, z - top)) * .7


def nape(self, p):
    """Where a point is on what hangs from the head to the shoulders: the head's own place at the top, the chest's below, so it bends with a bow."""
    c, h = self.q('chest', p), self.q('head', p)
    return c + (h - c) * ramp(c[..., 2], 34.2, 36.6)[..., None]


def under_head(self, kind='man', core=False, ears=True):
    NAPE_DOWN[0] = .85 if self.b.pose.nod > .5 else 0.0
    self.add('under', 'u skull', 'head', lambda q: S.skull(q, kind, ears=ears), 'skin', ((0, .7, 38.0), 4.6))                      # `ears=False`: hair that lies over them
    if core:
        self.core()
        for q in self.parts:
            if q.layer == 'core':
                q.layer = 'under'
    return self


def tangle(r, crown=-.9):
    """0 where every lock meets, at the crown, 1 clear of it."""
    return ramp(exact.hypot(r[..., 0], r[..., 1] - crown) + 3.0 * (r[..., 2] < 40.6), .35, 1.3)


def strands(P, parts, c, wide=WIDE, base=.55, span=3.3, gloss=1.0, bone='head', part_line=None, rough=1.0, sheet=(37.4, 35.6)):
    """The locks' light: the head's broad light, a step up on a lock and down between two, a shine where the light is full.
    `sheet`: between which heights it stops being lit as a head and is lit as what hangs."""
    on = P.on(*parts)
    if not on.any():
        return on
    r_ = np.where(on[..., None], P.r, 1.0)
    out = np.stack([r_[..., 0], r_[..., 1] + .35, np.full(on.shape, .5)], -1)
    t = ramp(-r_[..., 2], -sheet[0], -sheet[1])[..., None]
    n = S.form_normal(r_) * (1 - t) + out / ln(out)[..., None] * t                                       # what hangs is lit as a sheet
    L = P.light_on(bone, n)
    g, k = locks(c(P.r), wide)
    s = base + span * exact.raised(L, .9)
    f = tangle(P.r)
    c_ = c(P.r) / wide
    deep = np.clip(1.75 * hash_(np.round(c_), 11.0) - .15, 0, 1.45)                                      # some locks lie apart, some together
    s += (np.where(g > .80, .30 + .75 * hash_(k, 13.0), 0) - np.where(g < .42, deep, 0) + (hash_(k, 7.0) - .5) * 1.0) * f * rough
    s += np.where((L > .80) & (g > .35), gloss, 0)
    if part_line is not None:
        s -= np.where(part_line(P.r), 1.9, 0)
    P.place[on] = s[on]
    return on


BROW = {'s': ('ccc', 'ccc'), 'se': ('ccc', 'cc'), 'e': ('cc', None)}


def brows(E, thick=False):
    """A lock's width of hair over each eye, two texels over the lid."""
    if E.name in ('bowed', 'lying'):
        return
    ex, ez = S.EYE
    free = np.ones(E.img.shape[:2], bool)
    for s in SIDES:
        rows = BROW.get(E.facing)
        rows = rows and rows[0 if s == 1 else 1]
        if rows and E.seen('head', S.way(ex * s, ez)) > .12:
            x, y = E.texel('head', S.on(ex * s, ez))
            w = len(rows)
            x0, y0 = int(np.floor(x - (w - 1) / 2 + .001)), int(np.floor(y - .5 + .001)) - 2
            for i in range(w):
                if not E.img[y0, x0 + i, 3]:
                    E.put(x0 + i, y0, STRAND[1], free)


# ---- one head of hair by one call, for a model of its own
def shut(E):
    brows(E)


def style(name, build, parts, c, person=False, wide=WIDE, marks=None, **k):
    """One head of hair: what builds it, the parts its strands are on, and what is marked on it after them."""
    draws(Person if person else Head, name)(build)

    def paint(P):
        on = strands(P, parts, c, wide=wide, **k)
        if marks and on.any():
            marks(P, on)
    paints(*parts)(paint)
    adds('hair', name, cut=('under',))
    ends(name)(shut)
    if person:
        listing.NEEDS_CHEST.append(name)


def tucked(line, c, off=.34, brim=39.2, **k):
    """A scalp for under a hat: close to the skull where the hat sits, itself below that."""
    return lambda q: scalp(q, off, line, c, lift=lambda p: -(off - .06) * ramp(p[..., 2], brim - .9, brim), **k)


def part_of(name, build, was, *drop, kind='hair'):
    """Some of a head of hair or a beard by itself, a piece of its own: what hangs out below a coif, or over a hood's roll. `build` makes the whole,
    in layer `was`; the parts named in `drop` are left out."""
    def fn(self):
        build(self)
        self.parts = [q for q in self.parts if q.name.split('#')[0] not in drop]
        for q in self.parts:
            if q.layer == was:
                q.layer = name
        return self
    draws(Person, name)(fn)
    adds(kind, name, cut=('under',))
    listing.NEEDS_CHEST.append(name)


def metal_of(name, build, was, mat, *its):
    """The metal on a head of hair or a beard, which no hair's dye may reach: the whole is made again, and only the texels of the parts named in
    `its` are kept, in `mat`."""
    def fn(self):
        build(self)
        for q in self.parts:
            if q.layer == was:
                q.layer = name
            if q.name.split('#')[0] in its:
                q.mat = mat
        return self
    draws(Person, name)(fn)
    adds('eyes', name, cut=('under',))
    listing.NEEDS_CHEST.append(name)

    def last(E):
        fr = E.frame
        m = np.array([n.split('#')[0] in its for n in fr.names] + [False])[np.where(fr.part >= 0, fr.part, len(fr.names))] & fr.hit
        m &= (E.img[..., :3] != [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).any(-1)
        E.img[~m], E.nrm[~m], E.glow[~m] = 0, 0, False
    ends(name)(last)
