"""What a priest has in place of hair: two ribbed cables let in at the brow under brass, running up over the skull to one brass cap on the
crown, and one thick cable from there down the back of the skull into the nape."""
import exact
from hook import *
from lib_iron import *
adds('graft', 'wires')

R_, FAT = .34, .52


def over(x, turn, off):
    """The place over the skull in the plane `x` from the middle: `turn` 0 straight ahead, 90 up, 180 behind; `off` the skin."""
    a = math.radians(turn)
    r = np.linspace(5.0, .5, 451)
    p = np.stack([np.full(451, float(x)), -.15 + r * math.cos(a), 38.5 + r * math.sin(a)], -1)
    d = S.skull(p, 'man', nose=False, ears=False) - off
    return tuple(float(v) for v in p[int(np.argmax(d <= 0))])


WAYS = {s: curve([over(1.62 * s, 34, .02), over(1.42 * s, 50, .0), over(1.02 * s, 68, -.04), over(.55 * s, 84, -.04), over(.15 * s, 96, -.04)], 4) for s in SIDES}
CROWN = over(0, 98, -.10)
DOWN = curve([over(0, 98, .0), over(0, 118, .34), over(0, 140, .52), over(0, 162, .60), (0, -3.72, 37.3), (0, -3.36, 36.2), (0, -2.2, 35.4), (0, -1.2, 35.0)], 5)      # it stands off the skull and sags before it goes in: a hose, not hair


def reach_(way):
    """How far along a run of points the nearest of it is."""
    P = np.array(way, float)
    step = np.concatenate([[0], exact.running(exact.length(np.diff(P, axis=0), axis=1))])

    def at(q):
        best, s = np.full(q.shape[:-1], 9.0), np.zeros(q.shape[:-1])
        for i, (a, b) in enumerate(zip(P, P[1:])):
            ab, w = b - a, q - a
            t = clamp((exact.by(w, ab)) / (exact.by(ab, ab)))
            d = ln(w - t[..., None] * ab)
            s, best = np.where(d < best, step[i] + t * (step[i + 1] - step[i]), s), np.minimum(d, best)
        return s
    return at


@draws(Head, 'wires')
def wires(self):
    under_skull(self)
    L, b = 'wires', 'head'
    front = float(exact.by(exact.by(np.array(self.b.seg[b].m), np.array([0.0, 1.0, 0.0])), np.array(sdf.TOWARD))) > -.1      # the brow is on our side
    for s in SIDES:
        f, c = collar_(WAYS[s], .05, R_ + .20, .36)                                # let in under a ferrule
        way = WAYS[s] if front else WAYS[s][7:]                                    # from behind, only what comes over the crown
        self.add(L, 'wr_cable', b, bar(way, R_), 'rubber', ((.9 * s, .6, 40.4), 3.4))
        told(self, reach_(WAYS[s]), b)
        if front:
            self.add(L, 'wr_staple', b, f, 'brass', (c, 1.0))
    down = DOWN[:21] if abs(self.b.pose.lean) > 1 else DOWN                         # on their back the rest of it lies under the neck, not out of the throat over the clothes
    self.add(L, 'wr_trunk', b, bar(down, FAT), 'rubber', ((0, -2.5, 38.2), 4.6))
    told(self, reach_(DOWN), b)
    x, y, z = CROWN
    self.add(L, 'wr_cap', b, sdf.ellipsoid((0, y, z + .02), (1.22, 1.22, .62)), 'brass', ((0, y, z), 1.5))
    f, c = collar_(DOWN, .50, FAT + .15, .26)                                       # clamped to the bone half way
    self.add(L, 'wr_clamp', b, f, 'brass', (c, 1.1))
    return self


def told(self, way, bone):
    FIELD[self.parts[-1].name] = {'way': lambda p: way(self.q(bone, p))}


@paints('wr_cable', 'wr_staple', 'wr_cap', 'wr_clamp', 'wr_trunk')
def _(P):
    c = P.on('wr_cable') | P.on('wr_trunk')
    w = P.field('way')
    P.dark(c & (np.mod(w, .84) < .36), 1.2)                                      # its ribs, a texel light and a texel dark
    lit = P.light_on('head', np.where(c[..., None], P.n, np.array([0., 0., 1.])))
    P.light(c & (np.mod(w, .84) >= .36), .9)
    P.light(c & (np.mod(w, .84) >= .36) & (lit > .42), 1.1)                       # on its lit half, or there is only a black plait
    P.light(P.on('wr_staple') | P.on('wr_clamp'), .5)
    k = P.on('wr_cap')
    P.dark(k & (np.abs(P.x) < .17) & (np.abs(P.y - CROWN[1]) < .8), 1.8)         # the slot it is turned home by


RAW = '#6d413b'                                                               # flesh that never took to the brass: a red line under each ferrule


@ends('wires')
def raw(E):
    """One row of raw skin under each ferrule, no wider than it is: more of it was a mask round the eyes."""
    fr = E.frame
    of = lambda name: np.array([n.startswith(name) for n in fr.names] + [False])[np.where(fr.part >= 0, fr.part, len(fr.names))]
    skin, brass = of('u skull') & (E.img[..., 3] == 0), of('wr_staple') & fr.hit
    if not brass.any():
        return
    ys, xs = np.nonzero(brass)
    low = {x: ys[xs == x].max() for x in set(xs.tolist())}                      # the lowest of its brass in each column; under it a texel of ink, and under that
    for y, x in ((y + 2, x) for x, y in low.items() if y + 2 < brass.shape[0] and skin[y + 2, x]):
        E.put(x, y, RAW, np.ones_like(brass))
