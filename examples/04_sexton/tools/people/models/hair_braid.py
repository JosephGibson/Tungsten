"""Hair parted, drawn down over the tops of the ears to the nape, and plaited from there to the shoulder blades; what shows of it under a hat."""
import exact
from lib_hair import *

PART = .42                                                                 # where it is parted: to their right of the middle


def braid_c(q):
    """The lock a point is in: from the parting down over the brow's corner and the top of the ear, back to the nape; behind, from the
    crown down to it."""
    x = np.abs(q[..., 0] - PART * ramp(q[..., 1], -1.2, .4))
    y, z = q[..., 1], q[..., 2]
    side = 6.5 * exact.angle(z + .55 * x - 37.7, np.maximum(y + 3.0, .3))      # seen from the side, the spokes of a fan about the nape
    back = 8.9 - 2.9 * exact.angle(x, .78 * (z - 38.7) - .63 * y)               # seen from behind, the same about the nape
    k = ramp(y, -1.3, .9)
    return (back + (side - back) * k) * np.where(q[..., 0] < PART * ramp(y, -1.2, .4), -1, 1) + 40


BRAID = lobes(CAP, ((0, -1.05, 36.75), (1.62, 1.35, 1.55)), ((1.20, .55, 39.35), (1.42, 1.75, 1.50)), ((-1.20, .55, 39.35), (1.42, 1.75, 1.50)), k=.5)
STRAY = (((.85, -1.75, 36.7), (1.25, -2.15, 35.2), .30), ((-.95, -1.65, 36.6), (-1.20, -2.05, 35.5), .28))         # short ones that got away, at the nape


def braid_line(a, s):
    """Highest at the parting, two curtains back over the temples, clear of the eyes, over the ears and round under to the nape."""
    u = a * s
    front = exact.interp(u, [-1.30, -1.05, -.80, -.55, -.28, .0, .17, .30, .55, .80, 1.05, 1.30], [38.60, 39.45, 40.00, 40.15, 40.00, 40.45, 41.00, 40.55, 40.10, 40.00, 39.50, 38.60])
    rest = exact.interp(a, [0, 1.30, 1.62, 1.95, 2.3, 3.15], [40, 38.60, 38.6, 37.9, 36.6, 35.9])
    return np.where(a < 1.30, front, rest) - points_(a, s, .31, .0, .26, 81.0) * (a < 1.35)


def parted(q):
    """The parting, a texel wide and not quite straight, from the brow to the crown: a dark line in the hair. Down to the skin it was a crack in the head."""
    return exact.exp(-exact.sq((q[..., 0] - PART - .24 * exact.sin(q[..., 1] * 1.5 + .6)) / .20)) * ramp(q[..., 2], 40, 40.8) * ramp(q[..., 1], -.7, .0)


WISPS = (((2.28, 38.75), (2.36, 37.6), .30, .22), ((2.36, 37.6), (2.20, 36.5), .22, .15), ((-2.26, 38.6), (-2.34, 37.2), .30, .16))           # come loose at the temple, before the ear


def scalp_of(self, name, part, tight=False):
    if tight:
        fn = tucked(braid_line, braid_c, .30, shape=BRAID)
    else:
        seen = self.facing in ('s', 'se') or self.b.pose.nod > .5 or laid(self)          # from behind and beside, the parting is no notch in the outline
        fn = lambda q: scalp(q, .20, braid_line, braid_c, uneven=.22, deep=.10, lift=lambda q: -.12 * parted(q) * seen + .08 * ramp(q[..., 2], 40, 41), shape=lambda q: tufts(q, BRAID(q), *STRAY))
    self.add(name, part, 'head', fn, 'strand', ((0, -.1, 38.6), 4.6), 'h', .2)
    for a, b, r0, r1 in () if tight or laid(self) else WISPS:
        a, b = S.on(*a, grow=.08), S.on(*b, grow=.08)
        self.add(name, 'bd_wisp', 'head', sdf.cone(a, b, r0, r1), 'strand', (mix(a, b, .5), 1.4), 'h', .2)


# ---- the plait: three strands, each over the next in turn
WIDE_, DEEP_, THICK_, TURN, TUFT = .76, .36, .56, 6.0, 2.35                           # how far a strand goes to the side and in and out, how thick it is, how long a full turn


def slim(s, tie):
    """How thick the plait is there: narrow where it leaves the head, thinner to its end."""
    return 1.0 - .20 * ramp(s, 2.0, tie) - .25 * ramp(s, .8, .0)


def strands_at(s, k):
    """Each of the three strands, `s` down the plait: where it is in its turn, how far to the side, how far out."""
    a = np.stack([2 * np.pi * (s / TURN + i / 3) for i in range(3)])
    return a, WIDE_ * k * exact.sin(a), -DEEP_ * k * exact.sin(2 * a)


def plait(self, layer):
    """From the nape down the back; for someone lying, out beside the neck and round on the ground."""
    b = self.b
    if laid(self):
        way = [('head', (.3, -1.5, 37.2), (.5, .9, 0)), ('head', (1.7, -1.95, 37.0), (.3, 1, 0)), ('head', (2.9, -1.95, 37.5), (.1, 1, 0)), ('head', (3.55, -2.0, 38.7), (0, 1, 0)),
               ('head', (3.75, -2.1, 40.2), (0, 1, 0)), ('head', (3.75, -2.2, 41.8), (0, 1, 0)), ('head', (4.1, -2.3, 43.3), (0, 1, 0)), ('head', (4.8, -2.3, 44.6), (0, 1, 0))]          # along the head and touching it: apart, it was not theirs
    else:
        way = [('head', (0, -1.5, 37.5), (0, -1, -.2)), ('head', (0, -2.75, 36.35), (0, -1, .1)), ('chest', (0, -3.45, 34.5), (0, -1, .2)), ('chest', (0, -3.85, 32.5), (0, -1, .1)),
               ('chest', (0, -4.15, 30.4), (0, -1, 0)), ('chest', (.05, -4.15, 28.4), (0, -1, 0)), ('chest', (.16, -3.9, 26.3), (0, -1, 0))]
    at = [np.array(b.at(o, p), float) for o, p, _ in way]
    out = [exact.by(np.array(b.seg[o].m), np.array(n, float)) for o, _, n in way]
    L = Line(at, out)
    tie = L.long - TUFT

    def body(p):
        s, side, o, past = L.at(p)
        k = slim(s, tie)
        _, u, v = strands_at(s, k)
        d = exact.hypot(side - u, (o - v) * 1.08).min(0)
        return np.maximum(exact.hypot(d, past) - THICK_ * k, s - tie - .1) * .62
    hung(self, layer, 'bd_plait', body, L, 1.6)

    def tuft(p):                                                           # below the cord: a brush of it, every lock an end of its own
        s, side, o, past = L.at(p)
        t = clamp((s - tie) / TUFT)
        g, k = locks(side + .3 * o + 5, .62)
        r = .46 + .46 * exact.sin(np.minimum(t * 2.2, 1.9)) - .34 * t
        low = tie + TUFT - 1.05 * hash_(k, 5.0)
        d = exact.hypot(side / 1.15, o / .8) - r - .10 * (g - .6)
        return np.maximum(np.maximum(d, tie - s), s + past - low) * .7
    hung(self, layer, 'bd_tuft', tuft, L, 1.6)

    def cord(p):
        s, side, o, past = L.at(p)
        return np.maximum(exact.hypot(side / 1.08, o) - .60, np.abs(s - tie) - .34) * .85
    hung(self, layer, 'bd_cord', cord, L, 1.6)
    b.plait, b.tie = L, tie
    return self


def braid(self):
    under_head(self, core=True)
    scalp_of(self, 'hair_braid', 'bd_scalp')
    return plait(self, 'hair_braid')


def under_braid(self):
    under_head(self, core=True)
    scalp_of(self, 'under_braid', 'bd_under', tight=True)
    return plait(self, 'under_braid')


line_of = lambda r: (parted(r) > .55) & (r[..., 1] > -.5)
style('hair_braid', braid, ('bd_scalp', 'bd_wisp'), braid_c, person=True, base=.45, span=3.1, gloss=.5, rough=1.15, part_line=line_of)
style('under_braid', under_braid, ('bd_under', 'bd_wisp'), braid_c, person=True, base=.45, span=3.1, gloss=.5, rough=1.15)
joined('bd_scalp', 'bd_plait', 'bd_wisp')
joined('bd_under', 'bd_plait', 'bd_wisp')


@paints('bd_plait')
def _(P):
    """Each crossing by itself: lit where it comes over, darker to where it dives, and a line where it lies on the next."""
    on = P.on('bd_plait')
    s, side, out = P.field('s'), P.field('side'), P.field('out')
    a, u, v = strands_at(s, slim(s, P.frame.bones.tie))
    d = exact.hypot(side - u, (out - v) * 1.08)
    k = np.where(on, np.argmin(d, 0), -1)
    mine = lambda m: np.take_along_axis(m, np.maximum(k, 0)[None], 0)[0]
    high, t = mine(v), np.mod(mine(a), np.pi) / (np.pi / 2) - 1                # 0 at the edge it comes round to 1 at the middle, where it goes under
    L = day(P)
    p = 1.5 + 2.3 * exact.raised(L, .9) + .7 * exact.exp(-exact.sq((t - .35) / .30)) - 1.0 * ramp(t, .72, 1.0) - .9 * ramp(t, .0, -.35)
    under = np.zeros(on.shape, bool)
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        o = ink.beside(k, dy, dx, -1)
        under |= on & (o >= 0) & (o != k) & (high < ink.beside(high, dy, dx, 9.0))
    p = np.where(under, .2, np.maximum(p, 1.0))
    P.place[on] = p[on]


@paints('bd_tuft', 'bd_cord')
def _(P):
    t, c = P.on('bd_tuft'), P.on('bd_cord')
    side, out, s = P.field('side'), P.field('out'), P.field('s')
    g, k = locks(side + .3 * out, .62)
    L = day(P)
    P.place[t] = (1.5 + 2.4 * L + np.where(g > .8, .6, 0) - np.where(g < .45, 1.3, 0))[t]
    P.place[c] = np.where(np.abs(s - P.frame.bones.tie) < .12, 1.6 * L, 0.0)[c]                # wound twice


TAG = ('.kkk.', 'kAhak', 'kaamk', 'kamdk', '.kkk.')
LEAD = dict(k=look.OUT, A=look.METAL[4], a=look.SOOT[7], m=look.SOOT[5], d=look.SOOT[4], h=look.SOOT[1])


def finish(E):
    tidy(E)
    shut_(E)


def tag(E):
    """The lead tag hung from the cord's end, by itself: no hair's dye reaches it."""
    if E.name != 'lying' and E.find('bd_cord', side=(0, 1.0), out=(.6, 1.0)):
        L = E.s.b.plait
        E.stamp(texel_of(E, L.place(E.s.b.tie + 1.3, side=-1.45, out=.4)), TAG, LEAD, on=np.ones(E.img.shape[:2], bool))
    E.only()


ends('hair_braid', 'under_braid')(finish)
part_of('fall_braid', under_braid, 'under_braid', 'bd_under', 'bd_wisp')             # out below a coif


@draws(Person, 'bound_braid')
def bound(self):
    under_braid(self)
    for q in self.parts:
        if q.layer == 'under_braid':
            q.layer = 'bound_braid'
    return self


adds('eyes', 'bound_braid', cut=('under',))
listing.NEEDS_CHEST.append('bound_braid')
ends('bound_braid')(tag)
