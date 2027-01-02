"""What the small worn things share (chain, page, seals, collar, patches): how one settles on whoever wears it and which way it hangs, and a
`Lay`, on which it is set texel by texel with an ink of its own, so that a link is a link and a stamp a stamp at a texel a dot.
All in the model's own terms, posed: `where_` takes a place as every piece names it, on the lean man at rest, to where this body has it."""
import exact
from hook import *

TOWARD_ = np.array(sdf.TOWARD)
RGB = lambda h: tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
OUT_ = RGB(look.OUT)


def where_(self, bone, pts):
    """Rest points to this body in this pose."""
    s = self.b.seg[bone]
    return exact.by(np.asarray(widen(bone, np.asarray(pts, float)), float), np.array(s.m).T) + np.array(s.b)


def slope(self, P, skin=None):
    """Which way is out of the trunk (or of `skin`, any other field) at posed points, not at length 1."""
    f = skin or self.trunk
    return np.stack([f(P + e) - f(P - e) for e in np.eye(3) * .02], -1) / .04


def out_of(self, P, skin=None):
    g = slope(self, np.atleast_2d(np.asarray(P, float)), skin)
    return g / np.maximum(ln(g), 1e-9)[:, None]


def settle(self, P, off, rounds=16, skin=None):
    """Posed points brought to `off` from this body's trunk, each straight out of it."""
    P, f = np.array(np.atleast_2d(P), float), skin or self.trunk
    for _ in range(rounds):
        g = slope(self, P, f)
        P = P - ((f(P) - off) / np.maximum(exact.total(g * g, -1), .05) * .9)[:, None] * g
    return P


def lying(self):
    return self.b.pose.lean < -1


def falls(self):
    """Which way a thing hangs: down, or on someone lying toward their feet."""
    return -np.array(self.b.seg['chest'].m)[:, 2] if lying(self) else np.array((0.0, 0.0, -1.0))


def fall(self, P, length, off, step=.12, skin=None):
    """A line let down from a posed point, `length` long: over what of the body is in its way, and clear of it from where that draws back."""
    way, down, f = [np.array(P, float)], falls(self), skin or self.trunk
    for _ in range(int(math.ceil(length / step))):
        q = way[-1] + down * step
        if f(q[None])[0] < off:
            q = settle(self, q, off, 6, f)[0]
            d = q - way[-1]
            q = way[-1] + d * step / max(exact.length(d), 1e-9)
        way.append(q)
    return np.array(way)


def spline(points, n=24):
    """A smooth way through points."""
    w = np.array(points, float)
    ext = np.concatenate([[2 * w[0] - w[1]], w, [2 * w[-1] - w[-2]]])
    out = [w[0]]
    for i in range(len(w) - 1):
        p0, p1, p2, p3 = ext[i:i + 4]
        for t in np.linspace(0, 1, n + 1)[1:]:
            out.append(.5 * ((2 * p1) + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * exact.cube(t)))
    return np.array(out)


def evenly(at, way, every, start=0.0):
    """Places at equal distances, as they are seen, down a way: [(texel, the posed point there, its heading)]. `at` is the way in texels."""
    d = np.concatenate([[0], exact.running(ln(np.diff(at, axis=0)))])
    read = lambda v, k: np.stack([exact.interp(k, d, v[:, i]) for i in range(v.shape[1])], -1)
    out = []
    for k in np.arange(start, d[-1] + 1e-6, every):
        h = read(at, min(k + 2, d[-1])) - read(at, max(k - 2, 0))
        out.append((read(at, k), read(way, k), h / max(exact.length(h), 1e-9)))
    return out


class Lay:
    """A traced picture as a table to lay texels on. What was traced only says what hides them, how the light falls and which way they face."""

    def __init__(self, E):
        self.E, fr = E, E.frame
        self.h, self.w = E.img.shape[:2]
        self.rgb, self.on = np.zeros((self.h, self.w, 3), np.uint8), np.zeros((self.h, self.w), bool)
        self.view, self.lit = fr.view_normal(), ink.lit(fr)
        self.n = self.view.copy()
        self.near = np.where(fr.hit, exact.by(fr.point, TOWARD_), -1e9)                     # how far toward the viewer the body stands at each texel
        self.mine = np.full((self.h, self.w), -1e9)                               # and what is laid
        self.heavy = np.zeros((self.h, self.w), bool)                             # what throws two texels of ink on the shadow side
        self.late = []                                                            # what goes on over the ink: stitches

    def at(self, P):
        """Posed points to texels, in fractions."""
        P = np.asarray(P, float)
        x, y = (P[..., 0] - P[..., 1]) / G, (P[..., 0] + P[..., 1]) / (2 * G) - P[..., 2]
        a = self.E.anchor
        return np.stack([(x + a[0]) * TEX - self.E.x0, (y + a[1]) * TEX - self.E.y0], -1)

    def sees(self, P, slack=.9):
        """Whether nothing of the body is before a posed point."""
        x, y = np.floor(self.at(P)).astype(int)
        return not (0 <= y < self.h and 0 <= x < self.w) or self.near[y, x] <= float(exact.by(np.asarray(P), TOWARD_)) + slack

    def light(self, x, y):
        x, y = min(max(int(x), 0), self.w - 1), min(max(int(y), 0), self.h - 1)
        return float(self.lit[y, x])

    def put(self, x, y, colour, P=None, slack=.9, n=None, heavy=False):
        """One texel; with `P`, the posed point it stands for, only where the body does not hide it."""
        x, y = int(x), int(y)
        if not (0 <= y < self.h and 0 <= x < self.w):
            return False
        if P is not None:
            d = float(exact.by(np.asarray(P), TOWARD_))
            if self.near[y, x] > d + slack:
                return False
            self.mine[y, x] = d
        self.rgb[y, x], self.on[y, x], self.heavy[y, x] = RGB(colour) if isinstance(colour, str) else colour, True, heavy
        if n is not None:
            self.n[y, x] = n
        return True

    def tone(self, ramp, lo, hi, lit, relief=0.0):
        """A step of a ramp by how the light falls and how the thing itself stands."""
        i = int(math.floor(lo + (hi - lo) * lit + relief + .5))
        return ramp[min(max(i, 0), len(ramp) - 1)]

    def stamp(self, at, rows, legend, P=None, slack=.9, heavy=False, n=None):
        """Rows of letters with their middle at texel `at`. `legend` gives a letter's colour, or fn(x, y) for it; a space or a dot leaves what is there."""
        w = max(len(r) for r in rows)
        x0, y0 = int(math.floor(at[0] - (w - 1) / 2 + .001)), int(math.floor(at[1] - (len(rows) - 1) / 2 + .001))
        for j, r in enumerate(rows):
            for i, c in enumerate(r):
                if c in legend:
                    v = legend[c]
                    self.put(x0 + i, y0 + j, v(x0 + i, y0 + j) if callable(v) else v, P, slack, n, heavy)
        return x0, y0

    def sew(self, x, y, dx, dy, colour, P, slack=.9, lean=0):
        """A stitch three texels long over an edge: from the last texel within it, over the ink, to the cloth beyond; `lean` slants it."""
        ax, ay = (lean, 0) if dy else (0, lean)
        self.late.append(([(int(x) + k * dx + (k - 1) * ax, int(y) + k * dy + (k - 1) * ay) for k in range(3)], colour, float(exact.by(np.asarray(P), TOWARD_)) + slack))

    def gathered(self):
        """No colour stands alone: a texel unlike all round it takes the colour beside it that is nearest to its own."""
        c = self.rgb.astype(int)
        for y, x in np.argwhere(self.on):
            box = [(j, i) for j in range(max(y - 1, 0), min(y + 2, self.h)) for i in range(max(x - 1, 0), min(x + 2, self.w)) if (j, i) != (y, x) and self.on[j, i]]
            if box and not any((c[q] == c[y, x]).all() for q in box):
                c[y, x] = c[min(box, key=lambda q: (exact.total(abs(c[q] - c[y, x])), q))]
        self.rgb = c.astype(np.uint8)

    def inked(self, two=True):
        """The picture done: what was laid, one texel of ink round it, a second on the shadow side of what is heavy; and nothing else."""
        E, on = self.E, self.on
        near = lambda m, dy, dx: ink.beside(m, dy, dx, False)
        ring = near(on, 0, 1) | near(on, 1, 0) | near(on, 0, -1) | near(on, -1, 0)
        d = self.mine
        for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
            d = np.maximum(d, np.where(near(on, dy, dx), ink.beside(self.mine, dy, dx, -1e9), -1e9))
        if two:                                                                # the shadow falls right and down
            h = self.heavy & on
            far = near(h, 0, -1) | near(h, -1, 0) | near(h, -1, -1) | near(h, 0, -2) | near(h, -2, 0)
            for dy, dx in ((-1, -1), (0, -2), (-2, 0)):
                d = np.maximum(d, np.where(near(h, dy, dx), ink.beside(self.mine, dy, dx, -1e9), -1e9))
            ring |= far
        ring &= ~on & ((self.near <= d + .9) | (d < -1e8))
        laid = on.copy()
        for way, c, d in self.late:                                            # a stitch is whole or not there: none under the body, none over what else is laid
            if all(0 <= y < self.h and 0 <= x < self.w and self.near[y, x] <= d and laid[y, x] == (k == 0) for k, (x, y) in enumerate(way)):
                for x, y in way:
                    self.rgb[y, x], on[y, x], ring[y, x] = RGB(c), True, False
        self.gathered()
        E.img[:], E.nrm[:], E.glow[:] = 0, 0, False
        E.img[on, :3], E.img[on, 3] = self.rgb[on], 255
        E.img[ring, :3], E.img[ring, 3] = OUT_, 255
        lev = np.clip(np.floor((self.n + 1) * 127.5 + .5), 0, 255).astype(np.uint8)
        lev[exact.total(np.abs(self.n), -1) < 1e-6] = (128, 128, 255)
        E.nrm[on, :3], E.nrm[on, 3] = lev[on], 255
        E.nrm[ring] = (128, 128, 255, 255)


def sheared(rows, every, up=1):
    """Rows of letters set on a slope: every `every` columns to the right a texel higher (`up=-1`: lower)."""
    w, h = max(len(r) for r in rows), len(rows)
    k = [(i // every) * up for i in range(w)]
    lo, hi = min(k), max(k)
    out = [['.'] * w for _ in range(h + hi - lo)]
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            out[j + hi - k[i]][i] = c
    return [''.join(r) for r in out]


def flat(T, O, U, V, w, h, paint, slack=2.0, heavy=False):
    """A thing as flat as a page lying anyhow: every texel inside `O + a U + b V` (posed; 0 <= a < w, 0 <= b < h) takes `paint(a, b)`, or stays bare on None."""
    o, u, v = T.at(O), T.at(np.asarray(O) + U) - T.at(O), T.at(np.asarray(O) + V) - T.at(O)
    M = exact.inverse(np.stack([u, v], -1))
    c = np.stack([o + a * u + b * v for a in (0, w) for b in (0, h)])
    for y in range(int(c[:, 1].min()) - 1, int(c[:, 1].max()) + 2):
        for x in range(int(c[:, 0].min()) - 1, int(c[:, 0].max()) + 2):
            a, b = exact.by(M, np.array((x + .5, y + .5)) - o)
            if 0 <= a < w and 0 <= b < h:
                k = paint(a, b)
                if k:
                    T.put(x, y, k, np.asarray(O) + a * np.asarray(U) + b * np.asarray(V), slack, None, heavy)


def trail(T, way):
    """The texels a posed way goes through, each once and no square corners: [((x, y), which point of the way)]."""
    at, got = T.at(way), []
    for i in range(len(at) - 1):
        n = max(int(np.abs(at[i + 1] - at[i]).max() * 3), 1)
        for t in np.linspace(0, 1, n, endpoint=False):
            p = at[i] * (1 - t) + at[i + 1] * t
            c = int(math.floor(p[0])), int(math.floor(p[1]))
            if not got or got[-1][0] != c:
                got.append((c, i))
    out = []
    for g in got:
        if len(out) > 1 and max(abs(out[-2][0][0] - g[0][0]), abs(out[-2][0][1] - g[0][1])) == 1:
            out.pop()
        out.append(g)
    return out


def thread(T, way, colour, slack=.9, keep=None, heavy=False):
    """A cord a texel wide down a posed way, never two texels where one does. `colour(k, x, y)` for its k-th texel; `keep(i)` whether the i-th point shows."""
    out = trail(T, way)
    for k, ((x, y), i) in enumerate(out):
        if keep is None or keep(i):
            T.put(x, y, colour(k, x, y), way[i], slack, None, heavy)
    return [c for c, _ in out]


def rope(T, way, ramp, slack=.9, keep=None, heavy=True, start=0):
    """A rope two texels thick laid along a posed way, its strands slanting across it: thick below where it runs across, to the right where it runs down."""
    line = trail(T, way)
    for k, ((x, y), i) in enumerate(line):
        if keep is None or keep(i):
            a, b = line[max(k - 2, 0)][0], line[min(k + 2, len(line) - 1)][0]
            down = abs(b[1] - a[1]) > abs(b[0] - a[0])
            lit = T.light(x, y)
            for r in (0, 1):
                step = (4.0, 2.9, 1.3)[(k + start + (-r if down else r)) % 3] + (lit - .5) * 1.4 - .3 * r
                T.put(x + (r if down else 0), y + (0 if down else r), ramp[min(max(int(step + .5), 1), len(ramp) - 1)], way[i], slack, None, heavy)
