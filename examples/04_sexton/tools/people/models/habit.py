"""The Sexton's red habit, on whoever is one: a robe to the ankles with a gold hem, a gravedigger's leather scapular before it that carries
the parish's sign, a belt with a small bone skull; over it a domed mantle trimmed in gold and hung with six lead seals; and its hood,
down behind the neck or up. It is its own colours, undyed but for the skin above it; its sleeves are the coat's, dyed `oxblood`.
A seal is lead stamped with a ring, on a cord, and trails nothing (`direction.md`)."""
from cloth import *
import exact
import skull as S

OXBLOOD = (.50, .035, .033)
OX = tuple('#' + ''.join(f'{int(round(255 * exact.raised(exact.raised(int(h[i:i + 2], 16) / 255, 2.2) * d, 1 / 2.2))):02x}' for i, d in zip((1, 3, 5), OXBLOOD)) for h in look.CLOTH)
made(oxcloth=M(OX, .9, 4.9, .05, 1.3), oxdark=M(OX, .3, 3.2, .05, 1.3), gold=M(look.GILT, 1.6, 5.4, .04, 1.6, gloss=1.1), leadseal=M(look.SOOT, 4.2, 6.4, .0, 2.0, gloss=.5),
     hide=M(look.SOOT, .8, 3.7, .06, 1.2, gloss=.2))
HAB = 17.3
GIRD = 23.5
G1, G2, G3, G4 = look.BRASS[2], look.BRASS[3], look.BRASS[4], look.BRASS[5]
# ---- the parish's sign: three bars, the middle the tallest, under a half ring. By how wide it is seen
SIGN = {11: ('...ggggg...', '.gg.....dd.', 'g....h....d', 'g....h....d', 'g.g..h..d.d', '..g..h..d..', '..g..h..d..', '..g..h..d..', '..g..h..d..'),
        9: ('..ggggg..', '.g.....d.', 'g...h...d', 'g...h...d', '..g.h.d..', '..g.h.d..', '..g.h.d..', '..g.h.d..'),
        7: ('.ggggg.', 'g..h..d', 'g..h..d', '.g.h.d.', '.g.h.d.', '.g.h.d.')}
GOLD = {'g': G3, 'h': G4, 'd': G2, 'k': look.SOOT[1]}


def sign_on(E, part, at, widest, bias=0):
    """The sign on cloth, where its builder's measures say, as wide as that place is turned to be seen."""
    got = E.find(part, **at)
    if not got or got[1] < .42:
        return
    (x, y), n = got
    w = widest if n > .74 else widest - 2 if n > .55 else widest - 4
    if w in SIGN:
        rows = SIGN[w]
        E.stamp((x, y + bias), rows, GOLD)


@draws(Person, 'habit')
def habit(self):
    L, C = 'habit', 'oxcloth'

    def body(p):
        q = self.q('chest', p)
        z, u = q[..., 2], about(q)
        g, k = pleat(u, 13, .9, .5)
        fold = .28 * k * (1 - g) * np.sqrt(FOLDK) * ramp(z, 29.5, 25.0)
        blouse = .26 * exact.exp(-exact.sq((z - GIRD - 1.3) / .9)) - .10 * exact.exp(-exact.sq((z - GIRD) / .5))
        return np.maximum(self.trunk(p) - T1 - .12 + fold - blouse, z - 34.0) * .78
    self.add(L, 'hb_body', 'chest', body, C, ((0, 0, 26.5), 10.0), 'h', .5, free=True)
    wide = lambda t: 1.85 + 2.05 * exact.raised(t, .9)
    sk = hang(self, L, 'hb_skirt', C, HAB, wide, n=9, deep=(.20, 1.30), seed=2.2, gather=.26, top=GIRD - .1, group='h', over=.62, wind=1.4, ragged=.10)

    def panel(p):                                                          # the scapular: from the belt to the shin, stiff, over the folds
        d, t, u = sk.at(p)
        tc = clamp(t)
        if sk.low:                                                             # over the lap it lies on the robe, whatever shape that is in
            d = np.minimum(sk.laid(p)[0] - .20, self.trunk(p) - T1 - .50)
        else:
            rad = wide(tc) * HEMK + .16
            for s in SIDES:
                d = smin(d, self.leg(s, p) + rad - .95, 1.4)
            d = np.minimum(d - rad, self.trunk(p) - T1 - .50)
        w = (np.maximum(np.abs(sk.lap(p)[0]), -sk.lap(p)[1] + 2) if sk.low else np.abs(u) * 4.3) - 1.75 - .55 * tc
        return np.maximum(np.maximum(np.abs(d) - .22, w), np.maximum((t - .80 + .012 * exact.cos(u * 23)) * HAB, self.q('hips', p)[..., 2] - GIRD)) * .7
    self.add(L, 'hb_panel', 'hips', panel, 'hide', ((0, 0, 20.6), HAB + 6), free=True)
    FIELD[self.parts[-1].name] = {'t': lambda q: sk.at(q)[1], 'u': lambda q: sk.lap(q)[0] / 4.3 if sk.low else sk.at(q)[2], 'low': lambda q: np.full(q.shape[:-1], float(sk.low))}
    self.add(L, 'hb_belt', 'chest', lambda p: np.maximum(self.trunk(p) - T1 - .62, np.abs(self.q('chest', p)[..., 2] - GIRD) - .58) * .9, 'leather', ((0, 0, GIRD), 5.9), free=True)
    f = self.on_front(0, GIRD, T1 + .66)
    self.add(L, 'hb_buckle', 'chest', sdf.without(sdf.cylinder(plus(f, (0, -.25, 0)), plus(f, (0, .25, 0)), .98, .1), cornered(f, (.42, 1, .40))), 'gold', (f, 1.4))
    k = plus(self.on_front(2.75, 21.6, T1 + .72), (.25, .55, -.35))             # the bone skull, hung from the belt
    self.add(L, 'hb_cord', 'chest', sdf.capsule(plus(k, (-.1, -.35, 2.2)), k, .16), 'strap', (plus(k, (0, 0, 1)), 1.5))
    self.add(L, 'hb_skull', 'chest', E(k, (1.02, 1.02, 1.0)), 'bone', (k, 1.3), 'sk', .2)
    self.add(L, 'hb_skull', 'chest', cornered(plus(k, (0, .38, -1.02)), (.56, .52, .46), .1), 'bone', (plus(k, (0, .3, -1)), 1.0), 'sk', .2)
    self.skull_at = k
    return self


adds('wear', 'habit')
joined('hb_body', 'hb_skirt')


@paints('hb_body', 'hb_skirt', 'hb_panel', 'hb_belt')
def _(P):
    b, k, v, e = P.on('hb_body'), P.on('hb_skirt'), P.on('hb_panel'), P.on('hb_belt')
    x, y, z = P.x, P.y, P.z
    t, u = P.field('t'), P.field('u')
    P.shift += np.where(b | k, (P.fbm(.35, 3) - .5) * .6, 0)
    folds(P, k)
    lo, hi = .835, .965
    grime(P, k & (t < lo - .01) & (t > .5), t, u, .72, 1.1)
    h = (hi - t) / (hi - lo)                                                   # the hem: a gold band, pointed arches over it in thread
    a = np.abs(np.mod(u * 13 / (2 * np.pi), 1.0) - .5) * 2
    band = k & (h > -.02) & (h < .28)
    arch = k & (h >= .28) & (h < 1) & (np.abs(h - (.98 - .62 * exact.raised(a, 1.7))) < .095)
    rail = k & (np.abs(t - lo + .004) < .012)
    P.as_(band | arch | rail, 'gold')
    P.dark(k & (h >= .28) & (h < .36) & ~arch, 1.0)
    P.as_(band & (P.fbm(1.2, 5) > .66), 'oxcloth')                             # worn through where it drags
    P.dark(k & (t > .975), 1.0)
    w = np.abs(u) * 4.3 - 1.75 - .55 * clamp(t)
    P.as_(v & ((w > -.42) | (t > .772)), 'gold')
    P.dark(v & (w < -.42) & (w > -.72), .8)
    P.as_(v & (np.abs(u * 4.3) < .32) & (t < .30), 'gold')                      # a stole's end comes down it to the sign
    P.dark(v & (np.abs(np.abs(u * 4.3) - .46) < .15) & (t < .30), .8)
    sag = np.abs(exact.cos(t * HAB * .62 + 1.1 * u + .9 * exact.sin(u * 5)))          # laid over the knees it creases across
    P.dark(v & (P.field('low') > 0) & (w < -.42) & (sag < .16), .9)
    P.light(v & (P.field('low') > 0) & (w < -.42) & (sag > .90), .7)
    stain = P.fbm(.8, 31) + .5 * (t - .6)
    still = P.field('low') < 1
    P.dark(v & (stain > .62) & (t > .5) & still, .8)
    P.light(v & (np.abs(np.abs(u * 4.3) - 1.0) < .5) & (P.fbm(.7, 9) > .66) & still, .7)       # scuffs
    P.dark(e & (np.mod(exact.angle(x, y) * 3.4, 1.0) < .2), 1.0)
    P.light(e & (np.abs(z - GIRD - .42) < .14), .8)


SOCKET = {'s': ('kk.kk', 'kk.kk', '..k..'), 'se': ('k.kk', 'k.kk', '.k..'), 'e': ('.kk', '.kk', '...')}


@ends('habit')
def _(E):
    on_back = abs(E.s.b.pose.lean) > 1
    if not on_back:
        sign_on(E, 'hb_panel', dict(t=(.44, 17), u=(0, 4.3)), 11)
    sign_on(E, 'hb_skirt', dict(t=(.27, 17), u=(np.pi, 4.3)), 11)
    if E.facing in SOCKET and not on_back:
        k = E.s.skull_at
        x, y = E.texel('chest', plus(k, (0, .98, -.12)))
        free = np.array([n.startswith('hb_skull') for n in E.frame.names] + [False])[E.frame.part]
        E.stamp((x, y), SOCKET[E.facing], {'k': look.SOOT[1]}, on=free)


# ---- the mantle: a dome over the shoulders, its edge gold, a lead seal hung at each of six places along it
SEALS = (.50, -.50, 1.30, -1.30, 2.50, -2.50)
MT = (11, 1.7, .45)                                                        # its folds


def mantle_low(u):
    """How low its edge is, round: down over the breast and the shoulder blades, up over each arm."""
    return 27.55 - .35 * exact.cos(2 * u) + .16 * exact.cos(5 * u + .6)


def mantle_shell(self, q, grow=0.0):
    """How far off the dome: close at the neck, over the sleeves at its edge, a fold running down between each pair of seals."""
    z = q[..., 2]
    u = exact.angle(-q[..., 0] / 1.25, q[..., 1] + .4)
    t = clamp((33.4 - z) / 5.8)
    g, k = pleat(u, *MT)
    d = smin(self.rib(q), self.yoke(q), 1.8)
    for s in SIDES:
        d = smin(d, sdf.capsule(plus(SHOULDER[s], (0, 0, -.35)), plus(mix(SHOULDER[s], ELBOW[s], .72), (.05 * s, 0, 0)), 1.62)(q), 1.2)
    return d - (.62 + .50 * exact.raised(t, 1.3)) - grow + .46 * k * (1 - g) * ramp(t, .22, .95), u, t


@draws(Person, 'mantle')
def mantle(self):
    self.parts.clear()
    self.add('core', 'k trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
    self.add('core', 'k neck', 'chest', lambda q: S.neck_of(q), 'flesh', ((0, 0, 34.7), 3.4))
    L = 'mantle'

    def shell(q):
        d, u, t = mantle_shell(self, q)
        z = q[..., 2]
        return np.maximum(np.maximum(np.maximum(d, -d - .60), mantle_low(u) - z), z - 34.2) * .7
    self.add(L, 'mt_dome', 'chest', shell, 'oxcloth', ((0, -.3, 30.6), 9.2))
    self.seals = []
    for i, u in enumerate(SEALS):
        r = np.linspace(9.0, 2.0, 400)
        x0, y0 = -math.sin(u) * 1.25, math.cos(u)
        z = float(mantle_low(np.array(u))) + .15
        pts = np.stack([x0 * r, y0 * r - .4, np.full(400, z)], -1)
        c = tuple(float(v) for v in pts[int(np.argmax(mantle_shell(self, pts)[0] <= 0))])
        n = unit((x0, y0, 0.0))
        s = plus(plus(c, times(n, .10)), (0, 0, -1.25 - .35 * (i % 3 == 0)))
        self.add(L, 'mt_tie', 'chest', sdf.capsule(plus(c, (0, 0, .2)), s, .15), 'strap', (mix(c, s, .5), 1.2))
        self.add(L, 'mt_seal', 'chest', sdf.cylinder(plus(s, times(n, -.18)), plus(s, times(n, .20)), .92, .06), 'leadseal', (s, 1.1))
        self.seals.append((plus(s, times(n, .20)), n))
    y = [v for v in np.linspace(6, 2, 200) if mantle_shell(self, np.array([[0.0, v, 31.0]]))[0][0] <= 0]
    c = (0.0, float(y[0]) if y else 3.6, 31.0)
    self.clasp = c
    self.add(L, 'mt_clasp', 'chest', sdf.cylinder(plus(c, (0, -.3, 0)), plus(c, (0, .30, .10)), 1.30, .1), 'gold', (c, 1.6))
    return self


adds('chest', 'mantle')


@paints('mt_dome')
def _(P):
    d = P.on('mt_dome')
    u, z = exact.angle(-P.x / 1.25, P.y + .4), P.z
    lo = mantle_low(u)
    P.shift += np.where(d, (P.fbm(.4, 3) - .5) * .6, 0)
    g, k = pleat(u, *MT)
    f = ramp(clamp((33.4 - z) / 5.8), .3, .8)
    P.dark(d & (g < .12) & (f > .2), 1.0)
    P.shift -= np.where(d & (g >= .12) & (g < .36), .6 * f, 0)
    P.shift += np.where(d & (g > .86), .5 * f, 0)
    P.as_(d & (z - lo < .62), 'gold')
    P.dark(d & (z - lo >= .62) & (z - lo < .92), 1.1)
    P.as_(d & (np.abs(z - lo - 1.22) < .16), 'gold')
    P.dark(d & (z - lo >= 1.38) & (z - lo < 1.62), .5)


RING = {6: ('.aaab.', 'acccmb', 'acmmcm', 'acmmcm', 'bmcccd', '.bmmd.'), 5: ('.aab.', 'acccm', 'acmcm', 'bcccd', '.mmd.'), 4: ('.ab.', 'accm', 'accd', '.md.')}
LEAD_ = {'a': look.SOOT[7], 'b': look.SOOT[6], 'm': look.SOOT[5], 'd': look.SOOT[4], 'c': look.SOOT[3]}


@ends('mantle')
def _(E):
    names = np.array([n.split('#')[0] for n in E.frame.names] + [''])[E.frame.part]
    for c, n in E.s.seals:
        k = E.seen('chest', n)
        if k > .30:
            E.stamp(E.texel('chest', c), RING[6 if k > .7 else 5 if k > .5 else 4], LEAD_, on=names == 'mt_seal')
    c = plus(E.s.clasp, (0, .32, .05))
    k = E.seen('chest', (0, 1, .1))
    if k > .35:                                                               # the medallion: the sign in gold on a black face
        on = names == 'mt_clasp'
        x, y = E.texel('chest', c)
        rows = {'s': ('.kkkkk.', 'kkkhkkk', 'kkkhkkk', 'kgkhkdk', 'kgkhkdk', '.gkhkd.'), 'se': ('.kkk.', 'kkhkk', 'kkhkk', 'gkhkd', 'gkhkd', '.khk.')}.get(E.facing)
        if rows:
            E.stamp((x, y), rows, GOLD, on=on)


# ---- the hood, thrown back: a soft edge from the clasp round the neck, and its bag down between the shoulders
@draws(Person, 'hood_down')
def hood_down(self):
    self.parts.clear()
    self.add('core', 'k trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
    self.add('core', 'k neck', 'chest', lambda q: S.neck_of(q), 'flesh', ((0, 0, 34.7), 3.4))
    L = 'hood_down'

    def roll(q):
        """A ring of cloth, thin and low at the clasp, high and thick behind."""
        u, b, a, z0, w = lie(q)
        g, k = pleat(u, 7, .6, .6)
        return (exact.hypot(a, (q[..., 2] - z0 - .30 * a * b) * (1.0 + .15 * b)) - w + .26 * k * (1 - g) * b) * .72
    self.add(L, 'hd_roll', 'chest', roll, 'oxcloth', ((0, -.8, 32.8), 5.6), 'r', .5)
    bag_ = sdf.cone((0, -3.05, 32.3), (0, -4.35, 28.6), 2.35, .75)

    def bag(q):
        m = np.stack([q[..., 0] / 1.22, q[..., 1], q[..., 2]], -1)
        return (bag_(m) + .24 * (1 - drape(q)) - .0) * .78
    self.add(L, 'hd_bag', 'chest', bag, 'oxcloth', ((0, -3.9, 30.9), 4.6), 'r', .7)
    return self


def lie(q):
    """(round, 0 ahead to 1 behind, off the ring's line outward, its height, how thick)."""
    u = exact.angle(-q[..., 0], q[..., 1] + .5)
    b = (1 - exact.cos(u)) / 2
    s = b * b * (3 - 2 * b)
    return u, b, exact.hypot(q[..., 0], q[..., 1] + .5) - (2.30 + 1.05 * s) - .55 * exact.exp(-exact.sq(u / .40)), 32.45 + 1.25 * ramp(b, .0, .38) - .25 * s, .44 + .88 * s


def drape(q):
    """Folds hung in nested bows from shoulder to shoulder."""
    return np.abs(exact.cos(1.55 * (q[..., 2] - .16 * exact.sq(q[..., 0])) + .7))


adds('chest', 'hood_down')
joined('hd_roll', 'hd_bag')


@paints('hd_roll', 'hd_bag')
def _(P):
    r, s = P.on('hd_roll'), P.on('hd_bag')
    u, b, a, z0, w = lie(P.r)
    turn = exact.angle(P.z - z0, a)                                             # round the roll: its gold edge lies on top, toward the neck
    P.as_(r & (turn > 1.45) & (turn < 1.45 + .62 / w), 'gold')
    P.dark(r & ((turn > 1.45 + .62 / w) | (turn < -2.2)), 1.5)
    g, k = pleat(u, 7, .6, .6)
    P.dark(r & (g < .16) & (b > .3), .9)
    dr = drape(P.r)
    P.dark(s & (dr < .22), 1.1)
    P.light(s & (dr > .90), .45)


# ---- up
def hood_mouth(q):
    """Inside the opening: a lancet, wide enough at the eyes."""
    x, y, z = np.abs(q[..., 0]), q[..., 1], q[..., 2]
    arch = np.where(z > 37.4, exact.hypot(x + 1.55, z - 37.4) - 4.18, np.maximum(x - 2.63, 34.2 - z))
    return np.maximum(arch, .55 - y)


@draws(Head, 'habit_hood')
def habit_hood(self):
    """A deep hood with a pointed crown, its mouth an arch shod in gold, falling to the mantle in folds."""
    self.parts.clear()
    self.add('under', 'u skull', 'head', lambda q: S.skull(q, 'man', ears=False) + .10 - .16 * ramp(q[..., 2], 38.6, 39.6), 'skin', ((0, .7, 38.0), 4.8))
    L = 'hat'
    ax_ = lambda q: np.abs(q[..., 0])

    def dome(q):                                                              # an arch turned about the head: a ridge from brow to nape
        x, y, z = ax_(q) + .95, (q[..., 1] - .05) / 1.11, (q[..., 2] - 38.0) * 1.0
        return np.sqrt(x * x + y * y + z * z) - 4.40
    peak = sdf.cone((0, -2.0, 40.4), (0, -4.8, 38.7), 1.9, .5)
    neck = sdf.cone((0, -.9, 36.6), (0, -.8, 33.0), 2.8, 3.6)

    def whole(q):
        d = smin(smin(dome(q), peak(q), 1.5), neck(q), 1.1)
        return d + .24 * (1 - crown(q)) * ramp(ax_(q), .5, 1.8) * ramp(q[..., 2], 36, 37.5) - .26 * (gather(q) - .5) * ramp(q[..., 2], 37.0, 34.6)
    self.add(L, 'hu_shell', 'head', lambda q: np.maximum(np.maximum(whole(q), -hood_mouth(q)), 33.0 - q[..., 2]) * .75, 'oxcloth', ((0, -.7, 37.4), 6.8))
    self.add(L, 'hu_edge', 'head', lambda q: np.maximum(np.maximum(np.abs(hood_mouth(q) - .14) - .20, whole(q) - .12), np.maximum(34.4 - q[..., 2], .8 - q[..., 1])) * .75, 'gold', ((0, 2.0, 37.6), 5.0))
    self.add(L, 'hu_dark', 'head', sdf.without(E((0, -.6, 38.0), (3.0, 2.8, 3.5)), lambda q: hood_mouth(q) + .1), 'oxdark', ((0, -.6, 38.0), 3.7))
    return self


crown = lambda q: np.abs(exact.cos(4.5 * exact.angle(q[..., 2] - 36.4, q[..., 1] - 2.6) + .4))
gather = lambda q: np.abs(exact.cos(2.1 * q[..., 2] + 1.1 * q[..., 1]))
adds('hat', 'habit_hood')


@paints('hu_shell', 'hu_dark')
def _(P):
    s = P.on('hu_shell')
    P.shift += np.where(s, (P.fbm(.4, 3) - .5) * .5, 0)
    P.dark(P.on('hu_dark'), 2.6)
    P.light(s & (P.ax < .30) & (P.z > 39.0), .7)                                                # the ridge, and its seam
    P.dark(s & (np.abs(P.ax - .42) < .13) & (P.z > 37.5), 1.0)
    P.dark(s & (crown(P.r) < .14) & (P.ax > 1.4) & (P.z > 36.8), .9)
    P.dark(s & (gather(P.r) < .16) & (P.z < 36.2), 1.0)
