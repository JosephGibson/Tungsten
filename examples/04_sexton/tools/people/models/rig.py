"""A priest's: a round mantle of dark cloth over both shoulders, hemmed in brass and stitched in bone, two bands of the office down before it, and riveted to them the hymn-box, a
green glass over three bone keys, whose two hoses arch up the breast and go in under the chin."""
from cut import *
from lib_cloth import *
import exact
import skull as S
import marks as MK
from lib_small import sheared
from lib_gear import own_, posed_, ahead, beneath, its_collar, own_texel, lean_, texel_, smooth, broad, spline_, tube_, tidy, without_

PALL = ('#0d0d0f', '#161518', '#212024', '#2e2c31', '#3d3a40', '#4e4a50', '#645e62', '#80797a')          # the mantle's cloth, dust over it at the top
made(rg_pall=M(PALL, 0, 7, 0, 1.2), rg_brass=M(look.BRASS, 0, 5, 0, 1.0), rg_band=M(look.MATERIALS['page'].ramp, 0, 5, 0, 1.0), rg_hose=M(look.SOOT, 0, 6, 0, 1.0))
FOLDS = (13, .85, .34)
KEYS_ = 28.06
low_ = lambda x, y, g=.5: 29.62 + .16 * np.abs(x) - .10 * np.abs(y) - .16 * g


def down_(q):
    """How far down it, or out along a shoulder: 0 at the neck to 1 at the hem."""
    return clamp(np.maximum((33.7 - q[..., 2]) / 4.2, (np.abs(q[..., 0]) - 2.6) / 4.2))


def drape(self, p):
    """How far off the mantle: close at the neck, wide at the hem, a fold let in between every two ridges."""
    q = self.q('chest', p)
    z = q[..., 2]
    u, t = round_the_neck(q), down_(q)
    g, k = pleat(u, *FOLDS)
    return beneath(self, p) - (1.02 + .60 * ramp(z, 33, 29.8)) + .46 * k * (1 - g) * ramp(t, .10, .85), q, u, t, g


def hung_(self, p):
    """Where a thing laid down the front lies: on the mantle, and from its edge straight down, but never in a paunch."""
    q = self.q('chest', p)
    lift = np.maximum(low_(q[..., 0], q[..., 1]) + .35 - q[..., 2], 0)
    up = np.array(self.b.seg['chest'].m)[:, 2]
    return np.minimum(drape(self, p + lift[..., None] * up)[0], self.trunk(p) - T1 - .30)


@draws(Person, 'rig')
def rig(self):
    self.parts.clear()
    self.add('core', 'k trunk', 'chest', lambda p: self.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)
    self.add('core', 'k neck', 'chest', lambda q: S.neck_of(q), 'flesh', ((0, 0, 34.7), 3.4))
    self.add('core', 'k collar', 'chest', its_collar, 'cloth', ((0, -.3, 33.8), 3.4))
    L = 'rig'

    def mantle(p):
        d, q, u, t, g = drape(self, p)
        return np.maximum(np.maximum(d, low_(q[..., 0], q[..., 1], g) - q[..., 2]), q[..., 2] - 34.2) * .7
    self.add(L, 'rg_mantle', 'chest', mantle, 'rg_pall', ((0, -.3, 31.2), 8.8), free=True)
    FIELD[self.parts[-1].name] = smooth(self, lambda p: beneath(self, p))

    def hem(p):
        d, q, u, t, g = drape(self, p)
        lo = low_(q[..., 0], q[..., 1], g)
        return np.maximum(np.maximum(d - .12, lo - .10 - q[..., 2]), q[..., 2] - lo - .52) * .7
    self.add(L, 'rg_hem', 'chest', hem, 'rg_brass', ((0, -.3, 30.2), 8.8), free=True)

    def roll(q):                                                           # its collar, turned over on itself
        x, y, z = q[..., 0], q[..., 1] + .35, q[..., 2]
        r = exact.hypot(x, y)
        return (exact.hypot(r - 2.90, (z - 33.45 + .55 * y / np.maximum(r, .5)) * .8) - .52) * .9
    self.add(L, 'rg_roll', 'chest', roll, 'rg_pall', ((0, -.35, 33.4), 3.9))

    for s in SIDES:
        def band(p, s=s):
            q = self.q('chest', p)
            x, y, z = q[..., 0] * s, q[..., 1], q[..., 2]
            return np.maximum(np.maximum(np.abs(hung_(self, p) - .16) - .20, np.abs(x - 2.05 - .07 * (33 - z)) - .84), np.maximum(26.2 - z, .4 - y)) * .7
        self.add(L, 'rg_band', 'chest', band, 'rg_band', ((2.3 * s, 2.6, 29.8), 5.4), free=True)
    ground = lambda p: hung_(self, p) - .36
    # the box, seated so that no part of the cloth comes through it
    y0 = max(ahead(self, ground, x, z) for x in (-1.1, 0, 1.1) for z in (27.7, 29.0, 30.2)) + .62
    self.box_at = c = (0.0, y0, 29.05)
    box = cornered(c, (1.52, .80, 1.68), .10)
    self.add(L, 'rg_box', 'chest', lambda p: box(own_(self, p)), 'rg_brass', ((0, 4.1, 29.1), 3.2), free=True)
    g = plus(c, (0, .80, .52))
    glass = cornered(g, (1.02, .16, .66), .05)
    self.add(L, 'rg_glass', 'chest', lambda p: glass(own_(self, p)), 'greenlit', ((0, 4.9, 29.6), 2.0), free=True)
    self.ways = []
    for s in SIDES:
        a = lambda x, z, o: (x * s, ahead(self, ground, x * s, z) + o, z)
        way = [(.98 * s, y0 + .05, 30.6), a(2.10, 31.75, .62), a(2.05, 32.75, .72), (1.45 * s, 3.15, 33.75), (.80 * s, 2.05, 34.35)]
        hose, long_ = tube_(spline_([posed_(self, v) for v in way]), .47)
        self.add(L, 'rg_hose', 'chest', lambda p, hose=hose: hose(p)[0] * .92, 'rg_hose', ((1.6 * s, 3.4, 32.3), 3.8), free=True)
        FIELD[self.parts[-1].name] = {'u': lambda p, hose=hose: hose(p)[1]}
        self.ways.append(way)
    return self


joined('rg_mantle', 'rg_hem')


@paints('rg_mantle', 'rg_roll', 'rg_hem')
def _(P):
    m, r, h = P.on('rg_mantle'), P.on('rg_roll'), P.on('rg_hem')
    x, y, z = P.x, P.y, P.z
    u, t = round_the_neck(P.r), down_(P.r)
    g, k = pleat(u, *FOLDS)
    f = ramp(t, .15, .60)
    b = broad(P)
    P.place[m] = (1.35 + 2.7 * b + (P.fbm(.4, 3) - .5) * .5)[m]
    P.dark(m & (g < .16) & (f > .15), 1.7)
    P.shift -= np.where(m & (g >= .16) & (g < .42), .9 * f, 0)
    P.shift += np.where(m & (g > .80), .9 * f, 0)
    dust = P.fbm(.55, 23) + .30 * (b - .6) - .35 * t
    P.light(m & (dust > .56), .9)
    lo = low_(x, y, g)
    P.dark(m & (z - lo < .86), 1.4)
    lit = ink.lit(P.frame)
    P.place[h] = (1.2 + 3.2 * lit)[h]
    P.place[r] = (1.2 + 3.6 * lit)[r]


@paints('rg_band', 'rg_box', 'rg_hose')
def _(P):
    b, c, h = P.on('rg_band'), P.on('rg_box'), P.on('rg_hose')
    lit = ink.lit(P.frame)
    w = np.abs(P.ax - 2.05 - .07 * (33 - P.z))
    P.place[b] = (2.0 + 2.6 * lit)[b]
    P.as_(b & ((w > .52) | (P.z < 26.75)), 'rg_brass')
    P.dark(b & (P.z < 26.75) & (np.mod(P.x, .58) < .26), 1.4)
    row = np.floor(P.z / 1.12)
    P.dark(b & (w < .52) & (np.mod(P.z, 1.12) < .40) & (P.z > 27.1) & (P.z < 32.4) & (np.abs(P.ax - 2.05 - .07 * (33 - P.z) + .2 * hash1(row, 3.0)) < .40), 2.4)
    any_, lit_ = MK.rims(P.frame.part, c)
    P.place[c] = (1.3 + 2.8 * lit + .9 * lit_)[c]
    slot = c & (np.abs(P.x) < 1.24) & (np.abs(P.z - KEYS_) < .46) & (P.n[..., 1] > .6)
    P.place[slot] = 0
    P.place[h] = (.7 + 4.6 * lit - 1.8 * (np.mod(P.field('u'), .98) < .38))[h]


B_, W_ = look.BRASS, look.BONE
GREASE = ('.aaa....', 'aabbb.b.', '.bbbb.b.', '..b.b...', '..b.b...', '....b...')
DROP = ('bb', 'bb', '.b')
HYMN = {'s': ('LLLLLLLm', 'LddLdddm', 'LLLLLLLm', 'LdddLddm', 'lllllllm'), 'se': ('LLLLLm', 'LLLLlm', 'LLLllm', 'LLlllm', 'llmmmm')}           # a line of it and another, where it is seen square
TEAR = ('..k..', '.ttt.', '..k..', '..kk.', '.tttt', '...k.', '...kk', '..ttt', '....k')


def round_hem(s, up):
    """Posed places all round it, `up` over its edge."""
    u, r = np.linspace(-np.pi, np.pi, 361), np.linspace(9.5, 2, 150)
    X, Y = -exact.sin(u)[:, None] * 1.25 * r, exact.cos(u)[:, None] * r - .4
    P = lean_(s, np.stack([X, Y, low_(X, Y) + up], -1).reshape(-1, 3))
    d = drape(s, P)[0].reshape(X.shape)
    return P.reshape(*X.shape, 3)[np.arange(361), np.argmax(d <= 0, 1)]


def atop(s, x, y):
    """The place on it under (x, y), posed."""
    P = lean_(s, np.stack([np.full(300, float(x)), np.full(300, float(y)), np.linspace(36, 28, 300)], -1))
    return P[int(np.argmax(drape(s, P)[0] <= 0))]


@ends('rig')
def _(E):
    s = E.s
    names = np.array([n.split('#')[0] for n in E.frame.names] + [''])[E.frame.part]
    cloth, lit = names == 'rg_mantle', ink.lit(E.frame)
    if E.facing in ('ne', 'n') and E.name != 'lying':                          # what hangs before them is not seen past a sleeve it would lie over
        without_(E, np.isin(names, ('rg_band', 'rg_box', 'rg_glass')) & (E.frame.rest[..., 2] < 30.4))
    # its stitches: a bone thread over the hem, as far apart from every side
    P = round_hem(s, 1.05)
    way = np.concatenate([[0], exact.running(ln(np.diff(P, axis=0)))])
    (at, ok), over = texel_(E, P), texel_(E, round_hem(s, 1.75))[0]
    last = None
    for k in np.arange(.5, way[-1], .98):
        i = int(np.argmin(np.abs(way - k)))
        x, y = np.floor(at[i]).astype(int)
        if not ok[i] or not cloth[y, x] or (last and abs(last[0] - x) < 2 and abs(last[1] - y) < 4):
            continue
        last = x, y
        ink_ = W_[4 if lit[y, x] > .55 else 3 if lit[y, x] > .22 else 2]
        if E.name == 'lying':                                              # they run up it, whichever way that is seen
            E.line([at[i], over[i]], ink_, on=cloth)
            continue
        up = 3 if lit[y, x] > .30 else 2
        for j in range(up):
            E.put(x, y - j, ink_, on=cloth)
    for (x, y), rows in (((4.5, 1.2), GREASE), ((3.1, 2.3), DROP), ((-4.9, -.6), DROP)):
        p = atop(s, x, y)
        a, ok = texel_(E, p)
        if ok[0]:
            E.stamp(a[0] + (0, 1), rows, dict(a=W_[4], b=W_[3], c=W_[2]), on=cloth)
    a, ok = texel_(E, atop(s, 3.3, -2.6))
    if ok[0] and E.facing in ('n', 'ne'):
        E.stamp(a[0] + (0, 1), TEAR, dict(k=PALL[0], t=W_[3]), on=cloth)
    if E.seen('chest', (0, 1, 0)) > .3:
        x0, y0, z0 = s.box_at
        wide = E.facing == 's'
        glass = names == 'rg_glass'
        rows = HYMN['s'] if wide else sheared(HYMN['se'], 2)
        E.stamp(own_texel(E, (0, y0 + .96, z0 + .52)), rows, dict(L=look.PHOS[6], l=look.PHOS[5], m=look.PHOS[4], d=look.PHOS[3]), on=glass)
        for k in (-.84, 0, .84):
            E.stamp(own_texel(E, (k, y0 + .8, KEYS_)), ('ww', 'vv') if wide else ('w', 'w'), dict(w=W_[5], v=W_[3]))
    tidy(E)
