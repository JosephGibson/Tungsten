"""A line soldier's armour, pressed by the thousand and issued to whoever comes: a breastplate of two broad flats about a soft keel, a thick roll at its neck and an eagle
stamped on it, two lames over the belly, a back plate with a raised spine, the two hung
together by a broad strap over either shoulder, all in one field paint gone from the edges and rusting where it has been gone for long, over a quilted vest that shows at the collar, the
sides and the hem; and, a piece by itself because no sleeve may lie over it, a great round bell of a plate on either shoulder, over the strap and all one piece, its foot rolled thick: a number
on the right one and a stripe over the left."""
from cut import *
from cloth import *
import exact
import skull as S
import marks as MK
from shapes import poly
from lib_gear import own_, ahead, beneath, its_collar, own_texel, smooth, broad, tidy, without_

PAINT = ('#100f0f', '#1b1b19', '#292a27', '#3a3b36', '#4d4e47', '#65665b', '#848375', '#a7a492')        # a dark field grey, a hint of green in it: darker than the suit under it, and no kin to it
WEB = ('#15110c', '#241d14', '#382e20', '#51442f', '#6d5e42', '#8b7a57')
DRILL = ('#15130d', '#29251a', '#423c2b', '#5e573f', '#7b7355', '#98906c')      # canvas drill, khaki too
RUSTY = ('#26160e', '#472818', '#6b3f24', '#8f5930')
MUD = ('#16100b', '#261b12', '#3b2b1d', '#54402c', '#6e573d', '#897053')
made(fk_paint=M(PAINT, 0, 7, 0, 1.0), fk_quilt=M(look.DRAB, 0, 5, 0, 1.0), fk_web=M(WEB, 0, 5, 0, 1.0), fk_drill=M(DRILL, 0, 5, 0, 1.0), fk_rust=M(RUSTY, 0, 3, 0, 1.0), fk_mud=M(MUD, 0, 5, 0, 1.0), fk_bare=M(look.GREY, 0, 4, 0, 1.0), fk_bone=M(look.BONE, 0, 5, 0, 1.0))

HEM, ROW = 23.95, 1.50
YOKE = HEM + 4 * ROW                                                       # over this the vest is one plain piece across the shoulders
PADDING, THICK = .98, .66                                                  # how thick its quilting is, and how far the plates stand off it
STRAP_Z = 25.40                                                            # a web strap round the back, that holds the lames
TOP, THROAT = 33.15, 32.80                                                 # where the plates end on top of the shoulders, and the front one at the throat
OVER_X, OVER_W = 2.74, .50                                                 # the broad straps over the shoulders: how far out, and half how wide
# outlines, across and height as on the lean man
BREAST = [(0, 34.2), (3.5, 34.2), (3.45, 31.9), (3.9, 30.7), (4.7, 29.6), (4.75, 28.5), (4.3, 27.75), (2.6, 27.45), (0, 27.3)]
BACK = [(0, 34.2), (3.5, 34.2), (3.45, 31.9), (3.9, 30.7), (4.7, 29.6), (4.7, 27.9), (4.2, 27.0), (0, 26.7)]
BELLY = [(0, 28.1), (4.0, 28.1), (3.9, 26.4), (3.5, 25.2), (3.1, 24.75), (0, 24.6)]
LOW, LAME = 24.55, 1.66                                                    # where the lowest lame ends, and how high one is
NECK_Z, NECK_R = 34.55, (2.85, 2.42)                                       # what is cut out of both for the neck
# the slopes each flat may have: across, ahead, up
WAYS = [[(a, .92, t) for a in (.24, .29, .34) for t in (0, .1, .2)], [(.18, .85, t) for t in (.35, .45, .55)], [(.22, .90, t) for t in (-.38, -.28)], [(.80, .58, t) for t in (-.1, .05, .2)]]
BEHIND_ = [[(a, -.94, t) for a in (.16, .22, .28) for t in (0, .12, .24)], [(.14, -.85, t) for t in (.4, .55)], [(.20, -.92, t) for t in (-.3, -.2)], [(.80, -.58, t) for t in (-.1, .05, .2)]]
UNDER = [[(a, .92, t) for a in (.20, .28) for t in (-.3, -.15, 0, .15, .3)], [(.78, .62, t) for t in (-.1, .1)]]


def outline(half):
    """An outline's two halves, and how far inside it a place of the chest's is (less than nothing)."""
    f = poly(half + [(-x, z) for x, z in half[::-1] if x])
    return lambda q: f(q[..., 0], q[..., 2])


def neck_hole(q):
    """How far outside what is cut out for the neck."""
    a, b = q[..., 0] / NECK_R[0], (q[..., 2] - NECK_Z) / NECK_R[1]
    k0, k1 = np.sqrt(a * a + b * b), np.sqrt(exact.sq(a / NECK_R[0]) + exact.sq(b / NECK_R[1]))
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


def laid_on(self, f, half, ways_, thick, back=False):
    """Flats that hold a plate `thick` off what it lies on, whatever body that is: each as near as its own slope lets it. [(across, ahead, up), how far out]."""
    P, inside = [], outline(half)
    for z in np.linspace(min(z for _, z in half) + .1, min(max(z for _, z in half), 33.4) - .1, 9):
        for x in np.linspace(0, 4.0, 9):
            at = np.array([x, 0.0, z])
            if inside(at) < 0 and neck_hole(at) > 0:
                X_ = wide_(x, z)
                y = ahead(self, f, X_, float(z), back)
                if abs(y) < 7.9:
                    P.append((X_, y, float(z)))
    P, out = np.array(P), []
    for ways in ways_:
        best = None
        for n in ways:                                                        # of a few slopes the one that lies closest
            n = np.array(unit(n))
            d = exact.by(P, n)
            gap = float(exact.middle((d.max() - d) / abs(n[1])))
            if best is None or gap < best[0]:
                best = gap, (tuple(float(v) for v in n), float(d.max()) + thick)
        out.append(best[1])
    return out


def flats(planes):
    def dist(v):
        x, best = np.abs(v[..., 0]), None
        for (a, b, c), d in planes:
            e = x * a + v[..., 1] * b + v[..., 2] * c - d
            best = e if best is None else np.maximum(best, e)
        return best
    return dist


def wide_(x, z):
    """How far across this chest has what is at (x, z) on the lean man's."""
    return float(widen('chest', np.array([x, 0.0, z]))[0])


def half_round(t, at, w):
    """A roll's height over a flat, 0 to 1: `w` to either side of `at`."""
    return np.sqrt(clamp(1 - exact.sq((t - at) / w)))


def vest_(self, p):
    """The quilting, before it is cut: a pillow a row, plain over the shoulders."""
    z = self.q('chest', p)[..., 2]
    k = np.mod((z - HEM) / ROW, 1.0)
    return beneath(self, p) - .74 - np.where(z < YOKE, .30 * np.sqrt(clamp(4 * k * (1 - k))), .24)


def vest_cut(self, side=4.9):
    def vest(p):
        q = self.q('chest', p)
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        return np.maximum(np.maximum(vest_(self, p), HEM - .45 * (y < 0) - z), np.maximum(z - 34.0, np.abs(x) - side)) * .72
    return vest


def collar(q):
    """The vest's own collar, stood up all round and higher behind."""
    x, y, z = q[..., 0], q[..., 1] + .35, q[..., 2]
    r, a = exact.hypot(x, y), np.abs(exact.angle(x, y))
    lean = .22 * ramp(z, 33.0, 34.8)
    return np.maximum(np.maximum(np.abs(r - 2.70 - lean) - .34, 32.6 - z), z - 34.05 - .85 * (1 - exact.cos(a)) / 2) * .82


def plates(self):
    """The breastplate, the back plate and the lames, each as a distance over posed points."""
    whole = lambda p: vest_(self, p)
    round_ = .42                                                           # nearly half way from what is cut flat to what is round
    shell = lambda p, t: beneath(self, p) - PADDING - t
    edge, edge2, edge3 = outline(BREAST), outline(BACK), outline(BELLY)
    front, rear = flats(laid_on(self, whole, BREAST, WAYS, THICK)), flats(laid_on(self, whole, BACK, BEHIND_, THICK, True))
    under = flats(laid_on(self, whole, BELLY, UNDER, .34))
    bevel = lambda e: np.maximum(e + .34, 0) * .9

    def breast(p):
        q, v = self.q('chest', p), own_(self, p)
        e, nk = edge(q), neck_hole(q)
        f = front(v) * (1 - round_) + shell(p, THICK) * round_ - .36 * half_round(nk, .36, .44)
        return np.maximum(np.maximum(f + bevel(e), np.maximum(e, q[..., 2] - THROAT)), np.maximum(-nk, .9 - q[..., 1])) * .78

    def back(p):
        q, v = self.q('chest', p), own_(self, p)
        e, nk = edge2(q), neck_hole(q)
        f = rear(v) * (1 - round_) + shell(p, THICK) * round_ - .32 * half_round(nk, .36, .44) - .42 * ramp(np.abs(v[..., 0]), .95, .45) * ramp(q[..., 2], 32.6, 31.9)
        return np.maximum(np.maximum(f + bevel(e), np.maximum(e, q[..., 2] - TOP)), np.maximum(-nk, q[..., 1] + 1.1)) * .74

    def belly(p):
        q, v = self.q('chest', p), own_(self, p)
        e, k = edge3(q), np.mod((q[..., 2] - LOW) / LAME, 1.0)
        f = under(v) * (1 - round_) + shell(p, .34) * round_ - .34 * (1 - k)      # each stands out at its foot, over the next
        return np.maximum(np.maximum(f + bevel(e) * .6, e), .9 - q[..., 1]) * .72

    def over(p):
        q = self.q('chest', p)
        y, z = q[..., 1], q[..., 2]
        on = smin(beneath(self, p) - PADDING - .46, np.minimum(breast(p) / .78, back(p) / .74) - .24, .25)      # over the padding, and up on to either plate
        return np.maximum(np.maximum(on, np.abs(np.abs(q[..., 0]) - OVER_X) - OVER_W), np.where(y > 0, 31.55, 31.75) - z) * .70
    return breast, back, belly, over


@draws(Person, 'flak')
def flak(self):
    self.parts.clear()
    self.add('core', 'k trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
    self.add('core', 'k neck', 'chest', lambda q: S.neck_of(q), 'flesh', ((0, 0, 34.7), 3.4))
    self.add('core', 'k collar', 'chest', its_collar, 'cloth', ((0, -.3, 33.8), 3.4))
    L = 'flak'
    self.add(L, 'fk_vest', 'chest', vest_cut(self), 'fk_quilt', ((0, -.3, 29.1), 9.0), 'v', .25, free=True)
    FIELD[self.parts[-1].name] = smooth(self, lambda p: beneath(self, p))
    self.add(L, 'fk_collar', 'chest', collar, 'fk_quilt', ((0, -.35, 33.7), 3.6))
    breast, back, belly, over = self.plates_at = plates(self)
    at = lambda f: (lambda p: f(self.q('chest', p)))
    self.add(L, 'fk_breast', 'chest', breast, 'fk_paint', ((0, 2.0, 30.2), 6.6), free=True)
    FIELD[self.parts[-1].name] = {'nk': at(neck_hole), 'e': at(outline(BREAST))}
    self.add(L, 'fk_belly', 'chest', belly, 'fk_paint', ((0, 2.2, 26.2), 5.2), free=True)
    self.add(L, 'fk_back', 'chest', back, 'fk_paint', ((0, -2.2, 30.0), 6.6), free=True)
    FIELD[self.parts[-1].name] = {'nk': at(neck_hole), 'e': at(outline(BACK))}
    self.add(L, 'fk_over', 'chest', over, 'fk_drill', ((0, 0, 32.6), 5.2), free=True)
    FIELD[self.parts[-1].name] = {'edge': lambda p: np.abs(np.abs(self.q('chest', p)[..., 0]) - OVER_X) - OVER_W}
    self.pouch_at = []                                                     # two flat pouches hooked over the lowest lame, at the left
    for x, turn_ in ((-1.85, 0.0), (-3.30, -.16)):
        X_ = wide_(x, 24.9)
        y = max(ahead(self, lambda p: np.minimum(belly(p), vest_(self, p)), X_ + dx, z) for dx in (-.5, .5) for z in (24.3, 25.3))
        c, m = np.array([X_, y + .18, 24.75]), np.array([[1, turn_, 0], [-turn_, 1, 0], [0, 0, 1]])
        box = cornered((0, 0, 0), (.60, .36, .92), .10)
        self.pouch_at.append((X_, y + .60, 24.75))
        self.add(L, 'fk_pouch', 'chest', lambda p, c=c, m=m, box=box: box(exact.by(own_(self, p) - c, m.T)) * .9, 'fk_web', ((x, 3.2, 24.75), 2.2), free=True)
        FIELD[self.parts[-1].name] = {'h': lambda p, c=c: own_(self, p)[..., 2] - c[2]}
    return self


joined('fk_vest', 'fk_collar')


# ---- the shoulders
A_, B_, H_, FULL = 3.10, 3.05, 3.45, 2.5                                   # a bell: half its width and its depth, how high its crown is, and how full
IN_, OVER_, FOOT, LEAN = 1.16, .22, -1.55, (.090, .996)                     # where it is cut off towards the neck, and how much farther in for every unit up, so that it lies over the strap; where its foot is; and how far its axis leans out


def pads_of(self):
    """How large a shoulder's plate is on this body: a little of what its arm is thicker or thinner."""
    return min(max((1.5 * ARMK[0] + .62) / 2.12, .90), 1.10)


def bell(c, k, s):
    """A bell about `c`, its axis leant out: (how far outside it, how far over its foot, how far out of its middle, how far round it from straight out, ahead
    first, how far inside its edge toward the neck) at points of the chest's own rest."""
    def at(v):
        x, y, z = (v[..., 0] * s - c[0]) / k, (v[..., 1] - c[1]) / k, (v[..., 2] - c[2]) / k
        u, w = x * LEAN[1] - z * LEAN[0], x * LEAN[0] + z * LEAN[1]
        t = w - FOOT
        wide = 1 + .07 * ramp(t, 1.7, .2)                                   # it opens towards its foot
        up = exact.raised(exact.raised(exact.hypot(u / A_, y / B_) / wide, FULL) + exact.raised(np.maximum(w, 0) / H_, FULL), 1 / FULL) - 1
        inn = (x + IN_ + OVER_ * w) * .908
        d = np.maximum(np.maximum(up * A_ - .36 * np.maximum(half_round(t, .50, .58), .72 * half_round(inn, .40, .46)), -t), -inn)
        return d * k * .78, t, u, exact.angle(y, u) * 3.0, inn
    return at


@draws(Person, 'flak_pads')
def flak_pads(self):
    L, k = 'flak_pads', pads_of(self)
    self.parts.clear()                                                     # what they are cut by is the armour between them, and no shoulder comes through
    self.pads_at = {s: ((abs(OWN['shoulder'][s][0]) + .42 * k, OWN['shoulder'][s][1] + .05, OWN['shoulder'][s][2] - .80), k) for s in SIDES}
    bells = [bell(*self.pads_at[s], s) for s in SIDES]

    def within(f):
        """The armour as it is, with room in it for both bells: what of it is before them still hides them, and by its own outline."""
        return lambda p: (lambda v: np.maximum(f(p), .42 - np.minimum(bells[0](v)[0], bells[1](v)[0]) / .78) * .8)(own_(self, p))
    self.add('core', 'k trunk', 'chest', within(lambda p: self.trunk(p) - T1), 'cloth', ((0, 0, 26.5), 9.8), free=True)
    self.add('core', 'k vest', 'chest', within(vest_cut(self)), 'cloth', ((0, -.3, 29.1), 9.0), free=True)
    self.add('core', 'k neck', 'chest', lambda q: S.neck_of(q), 'flesh', ((0, 0, 34.7), 3.4))
    for c in (collar, its_collar):
        self.add('core', 'k collar', 'chest', c, 'cloth', ((0, -.35, 33.7), 3.6))
    for f in plates(self)[:2]:                                            # not the straps: a bell lies over its strap
        self.add('core', 'k plate', 'chest', within(f), 'cloth', ((0, 0, 30.2), 7.2), free=True)
    for s in SIDES:
        j, b = OWN['shoulder'][s], bell(*self.pads_at[s], s)
        at = ((abs(j[0]) + .7) * s / float(girth(31.2)[0]), -.45, 31.6)
        self.add(L, 'fp_bell', 'chest', lambda p, b=b: b(own_(self, p))[0], 'fk_paint', (at, 4.7), free=True)
        FIELD[self.parts[-1].name] = {'t': lambda p, b=b: b(own_(self, p))[1], 'u': lambda p, b=b: b(own_(self, p))[2], 'round': lambda p, b=b: b(own_(self, p))[3], 'inn': lambda p, b=b: b(own_(self, p))[4], 'side': lambda p, s=s: np.full(len(p), float(s))}
    return self


adds('chest', 'flak_pads')


# ---- marks
def other(P, where, material, step, lit):
    """Another stuff there, at that step of its own ramp: what is said of a texel is counted on the paint's."""
    P.as_(where, material)
    P.place[where] = (step + (7 - look.MATERIALS[material].hi) * lit)[where]


def worn(P, where, lit, least, seed):
    """The paint gone to bare steel there, here and there."""
    other(P, where & (P.fbm(.62, seed) > least), 'fk_bare', 2.4 + 2.0 * lit, lit)


def knocked(P, on, a, b, spots, lit, seed):
    """A group of knocks about places (a, b, how large): bare steel, in flakes."""
    near = np.min([exact.hypot(a - x, b - z) / w for x, z, w in spots], 0) + 1.5 * (P.fbm(1.5, seed) - .5)
    other(P, on & (near < 1), 'fk_bare', 2.5 + 1.9 * lit, lit)


def run(P, on, a, b, x, z, long, lit):
    """Rust that has run down from (x, z), in two streams, the nearer the middle the longer."""
    k, d = (z - b) / long, (a - x) * np.sign(x)
    wet = (k > 0) & ((np.abs(d - .10 * exact.sin(k * 6)) < .34 - .16 * k) & (k < 1) | (np.abs(d - .48) < .20) & (k < .45))
    other(P, on & wet, 'fk_rust', 1.4 - .5 * clamp(k) + 1.7 * lit, lit)


def dented(a, b, x, z, w, h):
    """What a dent does to the light there: dark under its upper edge, and lit at its foot."""
    r, k = exact.hypot((a - x) / w, (b - z) / h), (b - z) / h
    return np.where((r < 1) & (k > .10), -1.5, np.where((r < 1.1) & (k < -.35), 1.1, 0))


def faded(P, a, b, x, z, w, h, seed):
    """How much paler the paint is there: a patch the sun and the rain were at."""
    return .9 * (exact.hypot((a - x) / w, (b - z) / h) + 1.3 * (P.fbm(.9, seed) - .5) < 1)


@paints('fk_vest', 'fk_collar')
def _(P):
    v, c = P.on('fk_vest'), P.on('fk_collar')
    x, y, z = P.x, P.y, P.z
    k = np.mod((z - HEM) / ROW, 1.0)
    pillow = exact.interp(k, [0, .12, .30, .55, .78, .90, 1], [-1.9, -.9, -.3, .2, .8, .5, -1.9])
    P.place[v] = (.8 + 2.4 * broad(P) + np.where(z < YOKE, pillow, .35))[v]
    arm, round_ = (np.abs(z - 28.35) < .50) & (np.abs(y + .1) < 1.25), (np.abs(z - STRAP_Z) < .50) & (y < 1.1)      # under each arm from plate to plate, and round the back from the lames
    strap = v & (arm | round_)
    P.as_(strap, 'fk_web')
    P.place[strap] = (1.6 + 2.5 * broad(P) + .9 * np.where(arm, z > 28.5, z > STRAP_Z + .16))[strap]
    P.dark(v & ~strap & (np.abs(z - STRAP_Z) < .80) & (y < 1.1), .9)         # what it presses in
    P.dark(v & ~strap & (z < YOKE) & (np.abs(np.mod(about(P.r) * 3.6 + 1.0, 2.0) - 1.0) < .16), .8)
    n = np.stack([x, y + .35, 0 * x + .4], -1)
    P.place[c] = (1.6 + 1.9 * P.light_on('chest', n / np.sqrt(exact.total(n * n, -1))[..., None]))[c]
    up = 34.05 + .85 * (1 - exact.cos(np.abs(exact.angle(x, y + .35)))) / 2
    P.light(c & (z > up - .36), 1.1)
    P.dark(c & (z < up - .36) & (np.mod(exact.angle(x, y + .35) * 2.9 + .55, 1.1) < .30), 1.0)      # it is quilted too, upright


@paints('fk_over')
def _(P):
    on, lit, e = P.on('fk_over'), ink.lit(P.frame), P.field('edge', -9)
    any_, lit_ = MK.rims(P.frame.part, on)
    P.place[on] = np.where(any_ & ~lit_, .9, 1.2 + 3.6 * lit - .9 * (np.abs(e + .30) < .15))[on]      # stitched along either edge


@paints('fk_pouch')
def _(P):
    on, lit, h = P.on('fk_pouch'), ink.lit(P.frame), P.field('h')
    any_, lit_ = MK.rims(P.frame.part, on)
    P.place[on] = np.where(np.abs(h - .02) < .17, .8, 1.9 + 2.8 * lit + .9 * (h > .1) - .6 * (any_ & ~lit_))[on]      # the flap is over the rest


FRONT_, REAR_ = unit((.34, .90, .16)), unit((.26, -.92, .16))
coat = lambda P: 1.5 * (P.fbm(.45, 17) - .5)                               # the paint is not one even coat any more


@paints('fk_breast', 'fk_back', 'fk_belly')
def _(P):
    bk, be = P.on('fk_back'), P.on('fk_belly')
    plate = P.on('fk_breast') | bk
    on, lit = plate | be, ink.lit(P.frame)
    side = np.where(P.x < 0, -1.0, 1.0)
    n = np.where(bk[..., None], np.array(REAR_), np.array(FRONT_)) * np.stack([side, 0 * side + 1, 0 * side + 1], -1)
    nk, e = P.field('nk', 9), P.field('e', -9)
    any_, lit_ = MK.rims(P.frame.part, on)
    tone = np.minimum(2.6 + 3.2 * P.light_on('chest', n) + .8 * (lit - .5), 4.3) + coat(P)      # a flat is one tone: as lit as it is turned
    tone = np.where(be, tone - .4, tone + .2 - .8 * ramp(P.z, 31.2, 27.6))
    br = P.on('fk_breast')
    tone = tone + np.where(br, faded(P, P.x, P.z, 1.9, 30.2, 1.15, .95, 51), np.where(bk, faded(P, P.x, P.z, -1.9, 29.6, 1.3, 1.5, 52), 0))
    roll, under = nk < .80, (nk >= .80) & (nk < 1.10)
    tone = np.where(plate & roll, 1.9 + 4.3 * lit, np.where(plate & under, tone - 1.7, tone))
    tone = np.where(bk & (np.abs(P.x) < 1.05) & (nk >= 1.10), 1.0 + 4.6 * lit, tone)      # the spine
    tone = np.where(plate & (e > -.30) & (P.z < 29), 1.0, tone)                # it is thick, and dark from beneath
    k = np.mod((P.z - LOW) / LAME, 1.0)
    tone = np.where(be & (k < .25), tone + 1.2, np.where(be & (k > .68), 1.0, tone))
    P.place[on] = np.where(be & any_ & ~lit_, 1.0, tone)[on]
    worn(P, plate & roll & (np.abs(nk - .36) < .30) & (np.abs(P.x) < 1.9), lit, .50, 43)
    worn(P, plate & (e > -.66) & (P.z < 29), lit, .52, 12)
    worn(P, be & (k < .27), lit, .56, 29)
    knocked(P, br, P.x, P.z, [(2.95, 28.75, .50), (2.45, 28.25, .55), (3.5, 28.9, .40)], lit, 61)      # the corners that everything is carried against
    knocked(P, br, P.x, P.z, [(-2.75, 28.35, .50), (-2.25, 28.05, .36)], lit, 62)
    knocked(P, bk, P.x, P.z, [(2.2, 30.3, .60), (2.7, 29.9, .45), (1.75, 30.0, .36)], lit, 63)
    run(P, bk, P.x, P.z, 2.15, 29.80, 1.7, lit)
    dried = exact.hypot((P.x - 1.3) / 2.5, (P.z - LOW + .1) / 1.35) + 1.7 * (P.fbm(.85, 8) - .5) < 1
    other(P, be & (dried | (P.z < LOW + .9) & (P.fbm(.8, 7) > .54)), 'fk_mud', 1.5 + 2.4 * lit - 1.2 * (k > .68), lit)
    other(P, bk & (P.z < 28.2) & (P.fbm(.8, 7) > .46 + .2 * ramp(P.z, 27.0, 28.2)), 'fk_mud', 1.4 + 2.4 * lit, lit)


@paints('fp_bell')
def _(P):
    on, lit = P.on('fp_bell'), ink.lit(P.frame)
    t, u, side = P.field('t'), P.field('u'), P.field('side')
    inn = P.field('inn', 9)
    roll, groove = (t < 1.10) | (inn < .78), (t >= 1.10) & (t < 1.42) & (inn >= .78) | (inn >= .78) & (inn < 1.06) & (t >= 1.10)
    a, right, left = P.field('round'), on & (side > 0), on & (side < 0)
    pale = np.where(right, faded(P, a, t, .6, 3.3, 2.2, .95, 53), faded(P, a, t, 6.2, 2.9, 1.3, 1.0, 55) + faded(P, a, t, -1.6, 2.9, 1.6, 1.0, 56)) + np.where(left, dented(a, t, 2.5, 2.75, 1.05, .78), 0)
    P.place[on] = np.where(roll, 1.3 + 5.0 * lit, np.where(groove, .7 + 1.6 * lit, 1.1 + 4.7 * lit + coat(P) + pale))[on]
    other(P, left & (np.abs(u - .1) < .46) & (t > 1.42) & (P.fbm(.8, 31) < .70), 'fk_bone', 1.9 + 2.0 * lit, lit)
    out = np.abs(a + .9) / 2.2                                             # straight out is where a shoulder meets every door post: the paint is gone from the roll there, and scuffed over it
    worn(P, on & (np.abs(t - .58) < .42), lit, .50 + .07 * np.minimum(out, 1) - .16 * (out < 1), 41)
    knocked(P, right, a, t, [(-1.6, 1.80, .62), (-2.5, 2.10, .58), (-3.2, 1.85, .44)], lit, 64)
    knocked(P, left, a, t, [(.1, 2.1, .62), (-.8, 2.5, .58), (-1.6, 2.2, .50), (-2.4, 2.5, .44)], lit, 68)
    within = on & (t < .05)                                                # seen from beneath it is hollow, and dark
    P.place[within] = .8
    other(P, on & ~within & (t < .50) & (P.fbm(.8, 7) > .50), 'fk_mud', .9 + 2.4 * lit, lit)


# ---- what is set by hand
B, O = look.BRASS, look.BONE
INKS_ = dict(g=B[5], b=B[4], m=B[3], d=B[2], w=O[4], v=O[3], k=PAINT[0], s=PAINT[1], q=PAINT[2], o=PAINT[4], l=PAINT[6], i=look.GREY[3], j=look.GREY[4], r=RUSTY[2], R=RUSTY[1], **{'3': WEB[1]})
EAGLE_ = {'s': ('g...gg....m', 'gg...bb..bm', 'bgg.bbb.bbm', '.bggbbmbbms', '..bbbbmmms.', '....bmmss..', '...bb.mms..'),
          'se': ('g..gg..m', 'gg..b.bm', 'bggbbbbm', '.bgbbmms', '..bbmms.', '..bbmms.', '..b..ms.')}
DENT = ('.qq..', 'q..o.', 'q...l', '..ll.')
BUCKLE = {'n': ('jjii', 'j33i', 'j33i', 'iiii'), 'ne': ('jji', 'j3i', 'j3i', 'iii')}
EIGHT = ('.www.', 'wwqww', 'wwqww', '.www.', 'wwqww', 'wwqwv', '.wvv.')       # it reads the same where a facing is another's mirrored
NUMBER_AT = {'s': (.40, .88, .62), 'se': (.72, .68, .55), 'e': (.95, .28, .50)}
CLASP = ('jji', 'j3i', 'iii')
RUN = {1: ('jj', 'ii', 'rr', 'rr', '.R', '.R'), -1: ('jj', 'ii', 'rr', 'RR')}          # the rivet a bell hangs by in front, and the rust that has run from it
RIVET_AT = {'s': {1: (-.20, .84, 1.06), -1: (-.20, .84, 1.06)}, 'se': {1: (-.02, .84, 1.0), -1: (-.30, .80, 1.0)}}
# a shot went by: bare steel, and no more
GRAZE = {'e': ('.....jj', '..jjjj.', 'jjj....'), 'ne': ('....jj', '..jjj.', 'jjj...'), 'n': ('...jj', '.jjj.', 'jj...')}
GRAZE_AT = {'e': (.66, -.50, .95), 'ne': (.70, -.55, .75), 'n': (.45, -.70, .85)}


def on_it(self, x, z, back=False, f=None):
    """The place on the plates (or on `f`) at (x, z) of the lean man's, in this chest's own rest."""
    breast, rear, belly, _ = self.plates_at
    X_ = wide_(x, z)
    return X_, ahead(self, f or (rear if back else lambda p: np.minimum(breast(p), belly(p))), X_, z, back), z


def on_bell(self, s, way):
    """The place on a shoulder's plate straight out from its middle."""
    c, k = self.pads_at[s]
    q = np.array([c[0] * s, c[1], c[2]]) + np.linspace(0, 6, 601)[:, None] * np.array(unit(way)) * np.array([s, 1, 1])
    return tuple(q[int(np.flatnonzero(bell(c, k, s)(q)[0] <= 0)[-1])])


@ends('flak')
def _(E):
    s = E.s
    part = lambda name: np.array([n.split('#')[0] == name for n in E.frame.names] + [False])[E.frame.part] & E.frame.hit
    if E.name != 'lying' and E.facing in ('s', 'se'):                       # seen along the ground they would be crumbs
        breast = part('fk_breast')
        E.line([own_texel(E, on_it(s, 0, z)) for z in (31.2, 29.4, 27.6)], PAINT[5], breast)      # the keel
        E.stamp(own_texel(E, on_it(s, 0, 29.55)), EAGLE_[E.facing], INKS_, on=breast)
        for x in (OVER_X - .1, .1 - OVER_X):
            E.stamp(own_texel(E, on_it(s, x, 31.15)), CLASP, INKS_)           # the straps' buckles, on the plate's top edge
        for c in s.pouch_at:
            E.stamp(own_texel(E, c), ('ii',), INKS_)
    if E.name != 'lying' and E.facing in ('ne', 'n'):
        E.stamp(own_texel(E, on_it(s, -2.2, 29.4, True)), DENT, INKS_, on=part('fk_back'))
        E.stamp(own_texel(E, on_it(s, 1.5, STRAP_Z, True, lambda p: vest_(s, p))), BUCKLE[E.facing], INKS_)
    tidy(E)


@ends('flak_pads')
def _(E):
    if E.name != 'lying':
        # where the chest is before a bell, the bell ends in a line of its own ink: they are of one paint
        names = [n.split('#')[0] for n in E.frame.names] + ['']
        mine = np.array([n == 'fp_bell' for n in names])[np.where(E.frame.part >= 0, E.frame.part, len(names) - 1)] & E.frame.hit
        q = np.pad(E.frame.hit & ~mine, 1)
        line = mine & (E.img[..., 3] > 0) & (q[1:-1, :-2] | q[1:-1, 2:] | q[:-2, 1:-1] | q[2:, 1:-1])
        E.img[line], E.glow[line] = (*(int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)), 255), False
        if E.facing in NUMBER_AT:
            E.stamp(own_texel(E, on_bell(E.s, 1, NUMBER_AT[E.facing])), EIGHT, INKS_)
        for s, way in RIVET_AT.get(E.facing, {}).items():
            x, y = own_texel(E, on_bell(E.s, s, way))
            E.stamp((x, y + 1), RUN[s], INKS_)
        if E.facing in GRAZE:
            E.stamp(own_texel(E, on_bell(E.s, 1, GRAZE_AT[E.facing])), GRAZE[E.facing], INKS_)
    else:                                                                  # seen from the feet the arm comes out of it
        v = E.s.b.seg['chest'].back(E.frame.point.reshape(-1, 3)).reshape(E.frame.point.shape)
        gone = np.zeros(E.frame.hit.shape, bool)
        for s in SIDES:
            (c, k), j = E.s.pads_at[s], OWN['shoulder'][s]
            gone |= E.frame.hit & (bell(c, k, s)(v)[1] < .06) & (np.sign(v[..., 0]) == s) & (exact.hypot(v[..., 0] - j[0], v[..., 1] - j[1]) < 1.75 * k)
        if gone.any():
            without_(E, gone)
    tidy(E)
