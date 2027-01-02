"""Lungs worn outside, held in a machine: two of flesh, three lobes on their right and two on the heart's side, hang from brass clamps before a dark tray and come down into a
steel lip at its foot; between them a block with a dial and a lamp. A thick ribbed tube goes from each over the shoulder to a louvred housing on the back, and one more hangs in a
loop from the housing's foot. They breathe: `self.beat` is how full they are, 0 to 3. Gun-metal, whatever metal the rest of them is of."""
import exact
import functools
from hook import *
from lib_iron import *
from lib_gear import broad, smooth, spline_, tube_, without_
listing.OWN_COLOUR.append('lung')                                      # no metal's dye reaches it

GUN = ('#0c0d0f', '#191b1e', '#292c30', '#3d4145', '#565b60', '#757b7f', '#9ca1a4', '#c8cbcc')
SKIN_ = ('#0b0c0d', '#16181a', '#272a2d', '#3d4145', '#5a5f63', '#7d8386', '#a3a8aa')             # a tube's rings: thin metal, oiled
MEAT = ('#150506', '#2b0a09', '#481210', '#6b1b16', '#8c281d', '#a93a29', '#bd4f38', '#f0d4b6')     # liver, and what is wet on it
LIVER = ('#140605', '#260c09', '#3f140f', '#591f17', '#732b20', '#8a3a2a', '#a04c39')                # and where it is browner
made(lu_gun=M(GUN, 1, 7, 0, 1.0), lu_skin=M(SKIN_, 0, 6, 0, 1.0), lu_brass=M(look.BRASS, 1.2, 4.8, .04, 1.5, gloss=.8), lu_rust=M(('#2a1710', '#46281a', '#643a24', '#80502f'), 0, 3, 0, 1.0),
     lu_meat=M(MEAT, 0, 6, 0, 1.0), lu_liver=M(LIVER, 0, 6, 0, 1.0))
TUBE, RIB, PITCH = .74, .13, .98

# ---- a full lung, by side: (how far across from the breastbone, how high). The heart's side is the smaller, with a notch for the heart
TOP_ = 31.4
LOW_ = {1: 24.88, -1: 25.6}
ROUND = {1: [(.95, 26.8), (.9, 28.4), (.95, 30.3), (1.3, 31.1), (1.95, 31.4), (2.4, 31.1), (2.8, 30.4), (3.12, 29.6), (3.28, 29.0), (3.1, 28.7), (3.5, 28.35), (3.88, 27.4), (4.08, 26.3), (4.12, 25.3), (3.95, 24.8), (3.5, 24.95), (2.8, 25.4), (2.1, 25.8), (1.4, 26.05)],
         -1: [(1.05, 29.2), (.95, 30.3), (1.3, 31.1), (1.95, 31.4), (2.35, 31.1), (2.7, 30.4), (2.98, 29.8), (3.12, 29.3), (2.95, 29.0), (3.34, 28.65), (3.66, 27.7), (3.82, 26.7), (3.84, 25.9), (3.65, 25.5), (3.1, 25.7), (2.4, 26.2), (1.8, 26.55), (1.25, 26.85), (1.42, 27.6), (1.5, 28.4)]}
CLEFT = {1: [[(.8, 29.05), (2.0, 28.95), (3.2, 28.7)], [(3.2, 28.7), (2.85, 27.8), (2.5, 26.8), (2.25, 25.3)]],
         -1: [[(3.05, 29.0), (2.6, 28.2), (2.15, 27.2), (1.85, 26.2)]]}
VEIN = {1: [[(2.95, 28.25), (3.3, 27.5), (3.75, 26.9), (4.0, 26.3)], [(3.3, 27.5), (3.1, 26.7), (2.9, 25.9)]],             # one, and where it forks
        -1: [[(1.5, 29.3), (2.0, 28.9), (2.55, 28.2), (2.95, 27.5), (3.4, 26.9), (3.6, 26.2)], [(2.95, 27.5), (2.6, 26.9), (2.45, 26.3)]]}
WET = {1: (2.4, 30.15), -1: (2.4, 30.35)}
TRAY = {1: [(.8, 24.9), (1.2, 24.4), (3.6, 24.4), (4.15, 24.8), (4.42, 25.6), (4.46, 26.8), (4.2, 28.3), (3.8, 29.5), (3.35, 30.5), (2.95, 31.3), (.8, 31.4)],
        -1: [(.8, 25.6), (1.2, 25.1), (3.5, 25.1), (4.05, 25.5), (4.25, 26.2), (4.22, 27.4), (3.98, 28.6), (3.62, 29.6), (3.25, 30.5), (2.9, 31.3), (.8, 31.4)]}
FOOT = {1: (24.95, 4.2), -1: (25.65, 3.95)}                                   # its lip: how high, how far out
STEP, V0, WIDE_, HIGH_ = .05, 24.0, 104, 156                                 # the map a lung is read from


def off_(lines):
    """How far a place is from the nearest of some lines."""
    S = [(np.array(a, float), np.array(b, float)) for l in lines for a, b in zip(l, l[1:])]

    def dist(u, v):
        best = np.full(np.shape(u), np.inf)
        for a, b in S:
            d = b - a
            t = clamp(((u - a[0]) * d[0] + (v - a[1]) * d[1]) / (exact.by(d, d)))
            best = np.minimum(best, exact.hypot(u - a[0] - t * d[0], v - a[1] - t * d[1]))
        return best
    return dist


def loop_(points, n=4):
    """A closed outline drawn smooth through its points."""
    P, out = np.array(points, float), []
    for i in range(len(P)):
        a, b, c, d = P[i - 1], P[i], P[(i + 1) % len(P)], P[(i + 2) % len(P)]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * exact.cube(t)))
    return [tuple(p) for p in out]


@functools.lru_cache(maxsize=None)
def swelling(s):
    """Maps of a full lung: how far outside its outline a place is; how high its lobes stand there, 0 to 1; and its broad form, without the clefts' edges. A lobe is a skin blown up
    between the outline and the clefts."""
    u, v = np.meshgrid(STEP * np.arange(WIDE_), V0 + STEP * np.arange(HIGH_), indexing='ij')
    out = poly(loop_(ROUND[s]))(u, v)
    inside = (out < 0) & (off_(CLEFT[s])(u, v) > .05)
    h = np.where(inside, .3, 0.0)
    odd = (np.add.outer(np.arange(WIDE_), np.arange(HIGH_)) % 2).astype(bool)
    for _ in range(260):
        for m in (odd, ~odd):
            n = np.zeros_like(h)
            n[1:-1, 1:-1] = (h[2:, 1:-1] + h[:-2, 1:-1] + h[1:-1, 2:] + h[1:-1, :-2] + 4 * STEP * STEP) / 4
            h = np.where(m & inside, h + 1.9 * (n - h), h)
    h = np.sqrt(np.maximum(h, 0))
    h = h / h.max()

    def soft(h, times_):
        for _ in range(times_):
            q = np.pad(h, 1, mode='edge')
            h = (q[1:-1, 1:-1] * 4 + q[2:, 1:-1] + q[:-2, 1:-1] + q[1:-1, 2:] + q[1:-1, :-2]) / 8
        return h
    return out, soft(h, 3), soft(h, 24)


def read(grid, u, v):
    a, b = clamp(u / STEP, 0, WIDE_ - 1.001), clamp((v - V0) / STEP, 0, HIGH_ - 1.001)
    i, j = a.astype(int), b.astype(int)
    a, b = a - i, b - j
    return (grid[i, j] * (1 - a) + grid[i + 1, j] * a) * (1 - b) + (grid[i, j + 1] * (1 - a) + grid[i + 1, j + 1] * a) * b


EMPTY = .28                                                                    # how full they still are when empty: there is always more flesh than hole


class Breath:
    """One lung, `f` full, 0 to 1: a place on it when it is full to where that is now, and back. Its top and the side beside the block are held; it grows out, down and forward.
    Its shape and all that is marked on it go by this, so they stretch together."""

    def __init__(self, s, f):
        self.s, self.f = s, f
        self.down, self.long_ = 1 - .15 * (1 - f), TOP_ - LOW_[s]
        self.out, self.h, self.form = swelling(s)
        self.bed, self.rise = .95 + .10 * f, .90 + .75 * f

    def wide(self, v):
        return 1 - (1 - self.f) * exact.interp((TOP_ - v) / self.long_, [0, .25, .6, 1], [.08, .24, .35, .31])

    def now(self, u, v):
        return 1 + (u - 1) * self.wide(v), TOP_ - (TOP_ - v) * self.down

    def full(self, x, z):
        v = TOP_ - (TOP_ - z) / self.down
        return 1 + (x - 1) / self.wide(v), v

    def off(self, x, z):
        return read(self.out, *self.full(x, z)) * .76

    def high(self, x, z):
        return self.bed + self.rise * read(self.h, *self.full(x, z))

    def slope(self, x, z, e=.08):
        """How its broad form rises outward and upward there."""
        f = lambda x, z: self.rise * read(self.form, *self.full(x, z))
        return (f(x + e, z) - f(x - e, z)) / (2 * e), (f(x, z + e) - f(x, z - e)) / (2 * e)

    def lines(self, ls):
        return [[tuple(float(c) for c in self.now(*p)) for p in l] for l in ls]

    def on(self, person, u, v):
        """The rest point on its skin that is at (u, v) of the full one."""
        x, z = (float(c) for c in self.now(u, v))
        return person.on_front(x * self.s, z, float(self.high(np.array([x]), np.array([z]))[0]))


@draws(Person, 'lung')
def lung(self):
    L = 'lung'
    q_ = lambda p: self.q('chest', p)
    for s in SIDES:                                                          # a shoulder is before what goes down behind it, wherever its arm is
        self.add('core', 'k shoulder', 'chest', sdf.sphere(plus(SHOULDER[s], (.35 * s, 0, -.3)), 1.9), 'cloth', (SHOULDER[s], 2.6))
    if self.facing in ('se', 'e', 'ne'):                                      # and the sleeve that hangs there is before the tube round the side
        self.add('core', 'k sleeve', 'chest', sdf.cone(plus(SHOULDER[1], (.3, 0, 0)), plus(ELBOW[1], (.2, 0, .3)), 1.8, 1.75), 'cloth', (mix(SHOULDER[1], ELBOW[1], .5), 5.4))

    def plate_on(f, out, low=-99, high=99, bevel=.35, back=False):
        """Plate that follows the body `out` off it, inside an outline f(x, z), its edge cut back."""
        def dist(p):
            q = q_(p)
            x, y, z = q[..., 0], q[..., 1], q[..., 2]
            d = f(x, z)
            y = -y if back else y
            return np.maximum(np.maximum(self.trunk(p) - out + np.maximum(d + bevel, 0) * .9, d), np.maximum(np.maximum(low - z, z - high), .4 - y)) * .7
        return dist
    self.lungs = {s: Breath(s, EMPTY + (1 - EMPTY) * getattr(self, 'beat', 0) / 3) for s in SIDES}
    ways = {}
    for s in SIDES:
        a, b = self.on_front(2.05 * s, 31.0, 1.75), self.on_front(1.55 * s, 31.6, 1.3, back=True)
        ways[s] = [a, (2.2 * s, a[1] - .1, 32.5), (2.45 * s, 1.5, 34.0), (2.5 * s, -.8, 34.3), (2.2 * s, -2.6, 33.4), b]

    def flesh(s):
        """A lung lies on the body as high as its map says, and runs up into its clamp."""
        B = self.lungs[s]
        c, u = along(spline_(ways[s]), .12)
        stalk = sdf.cone(plus(c, times(u, -.1)), plus(ways[s][0], (0, -.35, -.5)), .74, .95)
        room = cornered((2.6 * s, 3.7, 28.9), (1.75, 2.6, 4.1))               # away from it this is the truer measure, and the same however full it is: no light moves on the tubes

        def dist(p):
            q = q_(p)
            x, y, z = q[..., 0] * s, q[..., 1], q[..., 2]
            return np.maximum(np.maximum(smin(np.maximum(self.trunk(p) - B.high(x, z), B.off(x, z)), stalk(q), .45), .4 - y) * .5, room(q) * .9)
        return dist

    def tray(s, f):
        """A dish behind it, its rim turned up."""
        def dist(p):
            q = q_(p)
            d = f(q[..., 0] * s, q[..., 2])
            return np.maximum(np.maximum(self.trunk(p) - .8 - .42 * ramp(d, -.42, -.28), d), .4 - q[..., 1]) * .7
        return dist
    m_, skin = np.array(self.b.seg['chest'].m), smooth(self, self.trunk)
    for s in SIDES:
        B, edge, cleft = self.lungs[s], poly(TRAY[s]), off_(self.lungs[s].lines(CLEFT[s]))
        at = lambda p, s=s: (lambda q: (q[..., 0] * s, q[..., 2]))(q_(p))
        self.add(L, 'lu_tray', 'chest', tray(s, edge), 'lu_gun', ((2.5 * s, 2.6, 27.8), 5.0), free=True)
        FIELD[self.parts[-1].name] = {'edge': lambda p, at=at, f=edge: f(*at(p))}
        self.add(L, 'lu_lung', 'chest', flesh(s), 'lu_meat', ((2.3 * s, 3.2, 28.4), 5.2), free=True)

        def way_out(p, i, B=B, at=at, s=s):
            """The way out of its broad form, which is what the light falls on."""
            a, b = B.slope(*at(p))
            return skin['n' + 'xyz'[i]](p) - .9 * (a * s * m_[i, 0] + b * m_[i, 2])
        FIELD[self.parts[-1].name] = {**{'n' + 'xyz'[i]: (lambda p, i=i, w=way_out: w(p, i)) for i in range(3)}, 'cleft': lambda p, c=cleft, at=at: c(*at(p)), 'full': lambda p, B=B: np.full(len(p), float(B.f)),
                                      'u': lambda p, B=B, at=at: B.full(*at(p))[0], 'v': lambda p, B=B, at=at: B.full(*at(p))[1]}
        z, k = FOOT[s]
        lip = poly([(.6, z + .4), (1.3, z + .1), (k - .8, z + .1), (k - .45, z + .6), (k - .1, z + .6), (k, z - .1), (k - .6, z - .62), (2.1, z - .62), (1.4, z - .5), (.6, z - .05)])
        self.add(L, 'lu_foot', 'chest', plate_on(lambda x, z, f=lip, s=s: f(x * s, z), 1.5, bevel=.25), 'lu_gun', ((2.5 * s, 3.2, z - .2), 3.0), free=True)
    block = poly([(-.95, 25.7), (-.6, 25.2), (.6, 25.2), (.95, 25.7), (.95, 31.0), (-.95, 31.0)])
    self.add(L, 'lu_block', 'chest', plate_on(block, 2.55, bevel=.2), 'lu_gun', ((0, 3.6, 28.6), 4.6), free=True)
    self.dial_at = c = self.on_front(0, 30.6, 2.35)
    self.add(L, 'lu_dial', 'chest', sdf.cylinder(plus(c, (0, -1.6, 0)), plus(c, (0, .55, 0)), 1.35, .08), 'lu_gun', (c, 2.4))
    # the housing behind
    hold = poly([(-2.3, 29.0), (-1.7, 28.2), (1.7, 28.2), (2.3, 29.0), (2.3, 31.6), (1.8, 32.3), (-1.8, 32.3), (-2.3, 31.6)])
    self.add(L, 'lu_house', 'chest', plate_on(hold, 1.95, back=True), 'lu_gun', ((0, -3.2, 30.3), 4.0), free=True)

    def tube(way, name='lu_tube', r=TUBE, start=-9.0):
        way = spline_(way)
        f, long_ = tube_(way, r)
        c = exact.middle(way, 0)

        def dist(q):
            d, u = f(q)
            return np.maximum(d - RIB * exact.cos(2 * np.pi * u / PITCH), start - u) * .85
        self.add(L, name, 'chest', dist, 'lu_skin', (tuple(c), float(np.sqrt(exact.total(exact.sq(way - c), -1)).max()) + r + RIB + .1))
        FIELD[self.parts[-1].name] = {'u': lambda p: f(q_(p))[1]}
        return way

    def ring(way, k, r=1.0, half=.30, mat='lu_brass', name='lu_clamp'):
        f, c = collar_(way, k, r, half)
        self.add(L, name, 'chest', f, mat, (c, 1.5))
    for s in SIDES:
        way = tube(ways[s], start=1.2)                                       # below its clamp it is flesh
        ring(way, .12)
        ring(way, .90)
    if self.turn == 'lying':                                                  # it is under them
        return self
    behind = lambda x, z, t: self.on_front(x, z, t, back=True)                # the third leaves the housing's foot and comes back into it: all of it lies between the arms
    way = tube([behind(-1.35, 28.7, 1.0), behind(-1.75, 26.9, 1.0), behind(-1.0, 25.3, .95), behind(.65, 24.9, .95), behind(1.75, 26.2, .95), behind(1.35, 28.7, 1.0)], r=.60)
    ring(way, .08, .86, .26)
    ring(way, .93, .86, .26)
    return self


@paints('lu_tube')
def _(P):
    tube = P.on('lu_tube')
    lit = ink.lit(P.frame)
    u = np.mod(P.field('u') / PITCH, 1)
    P.place[tube] = (1.0 + 4.6 * lit - 2.2 * (np.abs(u - .5) < .20))[tube]


@paints('lu_lung')
def _(P):
    on, fr, full = P.on('lu_lung'), P.frame, P.field('full')
    lit = (.30 + .70 * broad(P, .40)) * (.72 + .28 * fr.shadow) * (.72 + .28 * fr.occlusion)
    its = np.stack([P.field('u') + 8 * (P.x < 0), P.field('v'), 0 * P.x], -1)            # its own places, which swell with it
    place = 1.0 + 4.8 * lit + .6 * full + (P.noise(its, 1.5, 5) - .5) * .6             # the fuller, the tighter and lighter
    P.place[on] = np.where(P.field('cleft', 9.0) < .15 + .08 * full, 1.1 - .5 * full, place)[on]
    P.as_(on & (P.noise(its, .95, 21) > .68), 'lu_liver')


@paints('lu_block', 'lu_foot', 'lu_house', 'lu_dial')
def _(P):
    on, mid = P.on('lu_block', 'lu_foot', 'lu_house', 'lu_dial'), P.on('lu_block')
    any_, lit_ = MK.rims(P.frame.part, on)
    out_, in_ = MK.facets(P.frame, on)
    lit = ink.lit(P.frame)
    n = P.fbm(.8, 5)
    P.place[on] = (1.7 + 3.0 * lit + (n - .5) * 1.2 - .7 * P.on('lu_foot'))[on]
    P.place[on & (out_ | lit_)] = (3.4 + 2.8 * lit - .9 * P.on('lu_foot'))[on & (out_ | lit_)]
    dark = on & any_ & ~lit_
    P.place[dark] = (1.2 + 1.6 * lit)[dark]
    P.dark(mid & ~out_ & ~lit_, 1.0)
    P.as_(on & ~mid & ~out_ & ~lit_ & ~P.on('lu_dial') & (P.fbm(.75, 33) > .66), 'lu_rust')


@paints('lu_tray')
def _(P):
    on, lit = P.on('lu_tray'), ink.lit(P.frame)
    P.place[on] = np.where(P.field('edge', -9.0) > -.36, 1.5 + 3.4 * lit + (P.fbm(.8, 33) - .5) * 1.8, .5 + 1.7 * lit)[on]      # the rim worn, the dish black


AMB = look.AMBER
SET = dict(a=GUN[7], b=GUN[6], c=GUN[4], d=GUN[2], k=GUN[0], i=GUN[1], w=look.BONE[4], v=look.BONE[3], r='#7a1a14', L=AMB[4], l=AMB[3], m=AMB[2], g=look.BRASS[5], h=look.BRASS[3])
DIAL = {'s': ('..aaa..', '.awwwb.', 'awwwwwc', 'awwwwwc', 'bvvkvvc', '.vvvvc.', '..ccc..'), 'se': ('..aa..', '.awwb.', 'awwwwc', 'awwwwc', 'bvkvvc', '.vvvc.', '..cc..')}
NEEDLE = {'s': (((2, 4), (1, 4)), ((3, 3), (2, 2)), ((3, 3), (4, 2)), ((4, 4), (5, 4))), 'se': (((1, 4), (0, 4)), ((2, 3), (1, 2)), ((2, 3), (3, 2)), ((3, 4), (4, 4)))}      # empty to full
LAMP_ = {'s': ('.ii.', 'iLli', 'ilmi', '.ii.'), 'se': ('.ii.', 'iLli', 'ilmi', '.ii.')}
SLOT = {'s': ('kkkk', 'cccc', 'kkkk', 'cccc'), 'se': ('kkk', 'ccc', 'kkk', 'ccc')}
VENT = {'n': ('bbbbbbbbb', 'bkkkkkkkd', 'bcccccccd', 'bkkkkkkkd', 'bcccccccd', 'bkkkkkkkd', 'bcccccccd', 'ddddddddd'), 'ne': ('bbbbbbb', 'bkkkkkd', 'bcccccd', 'bkkkkkd', 'bcccccd', 'bkkkkkd', 'bcccccd', 'ddddddd')}
BOLT = ('b', 'k')
VEINED = ('#8c4031', '#9a4f3c', '#a75e48', '#b36f55', '#bd8063', '#c69071')         # a vein, from deep in the flesh to the top of it
RUNS = (5, 4, 3), (4, 3)                                                     # the vein and its branch: each sinks in toward its end, and the emptier the lung the deeper
GLINT = (('.v', 'v.'), ('.w', 'vw'), ('.w', 'ww', 'w.'), ('.ww', 'ww.', 'w..'))      # the wet light, empty to full
WETS = dict(w=MEAT[7], v='#d9ab8c')


def thread(E, pts, steps, on, beside=()):
    """A vein one texel wide through texels, with no corner in it; it goes from the first step of `VEINED` to the last, and is sunk where it runs close along one there is. Its texels."""
    way = []
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        for t in np.linspace(0, 1, int(3 * max(abs(x1 - x0), abs(y1 - y0))) + 2):
            c = int(np.floor(x0 + (x1 - x0) * t)), int(np.floor(y0 + (y1 - y0) * t))
            if not way or way[-1] != c:
                way.append(c)
    i = 1
    while i < len(way) - 1:
        (a, b), (c, d) = way[i - 1], way[i + 1]
        if abs(a - c) == 1 and abs(b - d) == 1:
            del way[i]
        else:
            i += 1
    for i, (x, y) in enumerate(way):
        if (x, y) not in beside:
            close = any((x + a, y + b) in beside for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)))
            E.put(x, y, VEINED[max(steps[min(i * len(steps) // len(way), len(steps) - 1)] - 3 * close, 0)], on)
    return way


def dial_(f, beat):
    rows = [list(r) for r in DIAL[f]]
    for i, j in NEEDLE[f][beat]:
        rows[j][i] = 'r'
    return tuple(''.join(r) for r in rows)


@ends('lung')
def _(E):
    s, beat = E.s, getattr(E.s, 'beat', 0)
    if E.facing in ('ne', 'n') and E.name != 'lying':                          # what is before them is hid by their arm, which this is drawn over
        y, z = E.frame.rest[..., 1], E.frame.rest[..., 2]
        without_(E, E.frame.hit & (y > np.where(z < 32, .3, 2.2)))
    if E.name == 'lying' and E.facing in ('s', 'se'):                         # no corner of the housing beside the back that lies on it
        without_(E, E.frame.hit & (E.frame.rest[..., 1] < -1.2) & (E.frame.rest[..., 2] < 32.4))
    at = lambda x, z, t, back=False: E.texel('chest', s.on_front(x, z, t, back=back))
    for k in SIDES:                                                          # on each lung that is turned to the viewer a wet light and, but where only a strip of it shows beside the block, a vein
        B, turned = s.lungs[k], E.seen('chest', (.6 * k, .8, 0))
        if turned < .2:
            continue
        its = where_is(E, 'lu_lung') & (E.img[..., 3] > 0) & ~(E.img[..., :3] == [int(OUT_[i:i + 2], 16) for i in (1, 3, 5)]).all(-1) & (E.frame.rest[..., 0] * k > 0)      # its flesh, not the ink round it
        if turned > .42:
            faces, way = its & (exact.by(E.frame.normal, np.array(sdf.TOWARD)) > .4), ()
            for l, steps in zip(VEIN[k], RUNS):
                way = thread(E, [E.texel('chest', B.on(s, *p)) for p in l], [i - max(2 - beat, 0) for i in steps], faces, way)
        laid(E, middle(E.texel('chest', B.on(s, *WET[k])), GLINT[beat]), GLINT[beat], WETS, on=its, lit='')
    if E.seen('chest', (0, 1, 0)) > .3:
        f = 's' if E.facing == 's' else 'se'
        for z, rows in ((28.15, LAMP_[f]), (26.5, SLOT[f])):
            laid(E, middle(at(0, z, 2.55), rows), rows, SET)
        rows = dial_(f, beat)
        laid(E, middle(E.texel('chest', plus(s.dial_at, (0, .55, 0))), rows), rows, SET)
    if E.seen('chest', (0, -1, 0)) > .3:
        f = E.facing if E.facing in VENT else 'ne'
        laid(E, middle(at(0, 30.3, 1.95, True), VENT[f]), VENT[f], SET)
        for x in (-1.6, 1.6):
            laid(E, middle(at(x, 28.75, 1.95, True), BOLT), BOLT, SET)
    tidy(E)
    no_lumps(E)
