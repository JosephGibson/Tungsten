"""A censer on a long chain from the belt at the right hip: a pierced brass ball on three chains from an iron ring, a coal alight in it behind its holes, and a thin smoke that climbs
from its lid and comes round again in four pictures. Whoever is low has taken the chain up."""
import exact
from lib_load import *
from shapes import poly
listing.LOW_BELT.append('censer')

AT, LOW, SHORT, R = 46, 9.0, 13.6, 2.17                                                      # how far round it hangs, how high the ball's middle is, and on someone low, how wide the ball
# half its outline as it is turned: (from its axis, up its axis)
FORM = ((0, 3.1), (.36, 3.05), (.45, 2.5), (.8, 2.2), (1.5, 1.7), (1.95, 1.15), (R, .95), (R, .7), (1.9, .62), (1.9, -.5), (R, -.58), (R, -.85), (1.75, -1.6), (1.0, -2.25), (.42, -2.45), (.42, -2.9), (0, -3.3))


@draws(Person, 'censer')
def censer(self):
    L = 'censer'
    self.hook, self.way = round_hips(self, AT, BELT_Z, .35)
    low = getattr(self, 'turn', '') == 'low'
    c, out = hung(self, self.hook, self.way, 20.6 - (20.6 - (SHORT if low else LOW)) * LEGS, R * .6), self.way
    ax = np.array((0.0, 0.0, 1.0))
    if lying(self):                                                                 # it has rolled off onto the ground beside them
        c, out = round_hips(self, 92, SHORT, R * 1.1)
        c[2] = R + .1
        ax = np.array(self.b.seg['hips'].m)[:, 2] * .8 - out                         # its lid toward the belt it is chained to
        ax = ax * (1, 1, 0) / exact.length(ax[:2])
    self.ball, self.axis = c, ax
    f = poly(FORM)

    def ball(p):
        q = p - c
        h = exact.by(q, ax)
        return f(np.sqrt(np.maximum(exact.total(q * q, -1) - h * h, 0)), h) * .95
    world = lambda name, fn, mat, m, r: self.parts.append(Part(L, f'{name}#{len(self.parts)}', fn, mat, None, 0.0, (tuple(m), r), None))
    world('ce_ball', ball, 'brass', c, 3.6)
    top = self.hook + out * .5 - ax * 2.4
    if not low and not lying(self):
        top = self.hook + (c + ax * 6.9 - self.hook) * 1.0                          # the three meet as far over the ball as they did; the rest is one chain
        world('ce_chain', sdf.capsule(tuple(self.hook), tuple(top), .3), 'iron', (self.hook + top) / 2, float(exact.length(self.hook - top)) / 2 + .5)
    self.ring = top
    world('ce_ring', sdf.torus(tuple(top), tuple(out), .75, .22), 'iron', top, 1.1)
    side = np.cross(ax, out)
    for k in (-1, 0, 1):
        e = c + (side * k * 1.9 + ax * .95 if k else ax * 3.1)
        world('ce_chain', sdf.capsule(tuple(top - ax * .7), tuple(e), .2), 'iron', (top + e) / 2, float(exact.length(top - e)) / 2 + .4)
    self.tall = 8.5 if low else 7.0 if lying(self) else TOP / 3                       # how high the smoke goes, and how far aside; a speck up there keeps the picture as wide as it
    self.drift = dict(s=(-12, 12), se=(-24, 9)).get(self.facing, (12, 12)) if lying(self) else (DRIFT[self.facing][0] * (.7 if low else 1), *DRIFT[self.facing][1:])
    speck = c + np.array((0, 0, R + 1.6 + self.tall)) + np.array(sdf.RIGHT) * (self.drift[0] + (6 if self.drift[0] > 0 else -6)) / 3
    world('ce_speck', sdf.sphere(tuple(speck), .25), 'iron', speck, .4)
    world('ce_loop', sdf.sphere(tuple(self.hook), 1.0), 'strap', self.hook, 1.1)
    return self


# the ball by hand: a knobbed lid pierced to let the smoke out, a rim, the coal behind seven narrow windows, a bowl gone green under its rims
BALL = ('......abc......',
        '......bcd......',
        '....aabbccd....',
        '..aabcbbbccde..',
        '.aabKbcKKbdKcd.',
        '.abbKbbKKbcKde.',
        'gaaabbbabbbcccd',
        '.f2ff232ff22ff.',
        '.b3ec343ce33df.',
        '.b4ec454ce43df.',
        '.b4ec454ce43df.',
        'aaabbbbbbbccddd',
        '.cbvvbbbbvvvde.',
        '.dcvbbbbccvdde.',
        '..dcbbcccddde..',
        '...eddccvdde...',
        '.....edvde.....',
        '......bcd......',
        '.......d.......')
BRASS_ = dict(g=B6, a=B5, b=B4, c=B3, d=B2, e=B1, f=B0, K=look.AMBER[0], v=VERD[2])
COAL = {str(i + 1): h for i, h in enumerate(look.AMBER)}
IRON = dict(h=S7, m=S6, d=S4)
RING = ('.hhm.', 'h...d', 'h...d', 'm...d', '.mdd.')


@ends('censer')
def _(E):
    T, s = Lay(E), E.s
    if E.name == 'lying':
        T.take('ce_ball', 'ce_ring', 'ce_chain', 'ce_loop')
        fallen(T, s)
        T.inked()
        smoke(T, T.at(s.ball), s.ball, s.tall, s.drift)
        return
    T.near[np.isin(T.names, ('ce_ball', 'ce_ring', 'ce_chain', 'ce_loop', 'ce_speck'))] = -1e9
    a, r = T.at(s.ball), T.at(s.ring)
    P = s.ball
    beads(T, r + (0, 3), a + (0, -9), s.ring, P, (S5, S4, S3, S2), slack=2.2)
    T.stamp(a, BALL, {**BRASS_, **COAL}, P, slack=2.2, lit='2345', n=ball_out(7, 9, 7.5, 8))
    for k in SIDES:
        beads(T, r + (2 * k, 3), a + (6.5 * k, -4), s.ring, P, (B6, B5, B3, B2), slack=2.2, turn=-k)
    T.stamp(r, RING, IRON, s.ring, thin=True)
    w, h = loop_width(s.way), T.at(s.hook)
    if r[1] - h[1] > 9:
        links(T, (h[0], h[1] + 4), (r[0], r[1] - 2.5), s.hook, s.ring, IRON, slack=2.2)
    if w:
        T.stamp(h + (0, 1), LOOP[w], HIDE, s.hook, slack=1.5)
    T.inked(2.2)
    smoke(T, a, P, s.tall, s.drift)


PALE, DIM = '#aaa5a3', '#77737a'                                                   # the smoke's two greys, the darker on its shadow side
WAVE, BODY, SWAY = 20, 19, 3.0                                                       # texels: how far up it is from one curl to the next, how much of it is one trail, how far it swings
# how far it has gone to a side at its top, away from the way they face and out past the clothes, and how soon: (texels, the higher the straighter). In profile what is behind them is all
# coat: there it stands clear of its front and leans back over it
DRIFT = dict(s=(-19, 40), se=(-25, 30), e=(4.5, 9, 7), ne=(12, 14), n=(17, 20))
TOP = 38


def smoke(T, a, P, tall, drift):
    """One trail out of the hole in the lid nearest where it goes: thin, then wider, in one slow S that climbs a quarter of itself a picture; its head comes off in puffs, the higher the smaller."""
    E, depth, beat = T.E, float(exact.by(np.asarray(P), TOWARD_)), getattr(T.E.s, 'beat', 0)
    near_ = 9.0 if seen_from(E.s.way) > -.12 else 2.4                                 # before the clothes it hangs before
    (end, soon, *lean), side = drift, 1 if drift[0] > 0 else -1
    x0, y0, k = math.floor(a[0]) + (4 if side > 0 else -3), math.floor(a[1]) - 5, tall * 3 / TOP
    lean = lean[0] if lean else 0
    wave = lambda h: min(h / 9, 1) * k * (SWAY * math.sin(2 * math.pi * (h / k / WAVE - beat / 4)) + (.6 if k > .9 else 0) * math.sin(2 * math.pi * (2 * h / k / WAVE - beat / 2) + 2.2))
    mid = lambda h: x0 + (end + lean - 3 * side) * (1 - math.exp(-h / k / soon)) / (1 - math.exp(-TOP / soon)) - lean * exact.sq(h / k / TOP) + wave(h)
    yy, xx = np.mgrid[:T.h, :T.w]
    on, dark, body = np.zeros(yy.shape, bool), np.zeros(yy.shape, bool), BODY * k
    for j in range(int(body) + 1):
        wide = 1.0 if j < 2 else (1.7 + 3.9 * exact.raised(j / body, 1.2)) * min(math.hypot(1, (mid(j + 1) - mid(j - 1)) / 2), 1.5)
        wide -= max(j - body + 2, 0) * .8                                            # its head is round
        l = int(math.floor(mid(j) - (wide - 1) / 2 + .5))
        n = max(int(wide + .5), 1)
        for i in range(n):
            if 0 <= y0 - j < T.h and 0 <= l + i < T.w:
                on[y0 - j, l + i], dark[y0 - j, l + i] = True, n > 1 and i > (n - 1) / 2
    for i in range(3):
        h = body + WAVE / 2 * (i + beat % 2 / 2) * k
        r = 3.4 - 1.9 * (h - body) / (TOP - BODY) / k
        if r < 1.4:
            continue
        u, v = xx - mid(h), yy - (y0 - h)
        puff = np.minimum(exact.sq(u / r) + exact.sq(v / (r * .8)), exact.sq((u + .5 * r) / (r * .7)) + exact.sq((v - .55 * r) / (r * .6))) <= 1
        on |= puff
        dark = np.where(puff, u + v * .7 > r * (.25 if i < 2 else -9), dark)
    ink_ = (E.img[..., :3] == OUT_).all(-1)
    here = on & ((E.img[..., 3] == 0) & (T.near <= depth + near_) | ink_ | (yy > y0 - 3))
    for y, x in zip(*np.nonzero(here)):
        E.img[y, x], E.nrm[y, x], E.glow[y, x] = (*RGB(DIM if dark[y, x] else PALE), 255), (128, 128, 255, 255), False


def fallen(T, s):
    """On its side: the same windows, rims, green and ribs where the ball's own shape puts them, and links along the chains."""
    p = T.E.frame.point - s.ball
    h = exact.by(p, s.axis)
    u = np.cross(s.axis, (0, 0, 1.0))
    round_ = exact.angle(exact.by(p, u), p[..., 2]) / (2 * math.pi) * 7
    k, on = round_ % 1, T.names == 'ce_ball'
    step = {RGB(c): i for i, c in enumerate(look.GILT)}

    def shade(m, by):
        for y, x in zip(*np.nonzero(on & m)):
            T.rgb[y, x] = RGB(look.GILT[min(max(step.get(tuple(int(v) for v in T.rgb[y, x]), 3) + by, 1), 6)])
    shade((h > -.95) & (h < -.5) | (h > .62) & (h < .98) | (h < -2.5), 1)              # both rims and the knob under it stand out
    shade((h > -1.45) & (h <= -.95), -1)
    shade((h > -2.5) & (h <= -1.45) & (np.abs(k - .5) > .36), -1)
    for y, x in zip(*np.nonzero(on & (h > -1.5) & (h <= -.95) & (np.floor(round_) % 2 == 0))):
        T.rgb[y, x] = RGB(VERD[2])
    for y, x in zip(*np.nonzero(on & (h > -.5) & (h < .62))):
        if .2 < k[y, x] < .8:
            T.rgb[y, x], T.glow[y, x] = RGB(look.AMBER[4 if h[y, x] < -.1 and .35 < k[y, x] < .65 else 3 if h[y, x] < .3 else 2]), True
        else:
            T.rgb[y, x] = RGB(B1)
    for y, x in zip(*np.nonzero(on & (h > 1.25) & (h < 1.75) & (k > .3) & (k < .7))):
        T.rgb[y, x] = RGB(look.AMBER[0])
    along = exact.by(T.E.frame.point - s.ring, s.axis)
    for y, x in zip(*np.nonzero(T.names == 'ce_chain')):
        T.rgb[y, x] = RGB((B5, B4, B2)[int(abs(along[y, x]) * 3.2) % 3])
