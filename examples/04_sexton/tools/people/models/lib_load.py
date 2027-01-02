"""What the things people carry share (censer, keys, kit, book, crate, sack): where one hangs on whoever wears it, clear of their clothes on any body; the
strap over the belt that holds it; a chain; and a `Lay`, on which a picture is put together from what was traced and what is set texel by texel, and
inked as one thing. Places are the lean man's at rest, round the hips from ahead (0) to their right (90) in degrees."""
import exact
from hook import *

TOWARD_ = np.array(sdf.TOWARD)
RGB = lambda h: tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
OUT_ = RGB(look.OUT)
S0, S1, S2, S3, S4, S5, S6, S7 = look.SOOT
B0, B1, B2, B3, B4, B5, B6 = look.GILT
L0, L1, L2, L3, L4, L5 = look.LEATHER
VERD, OX, PAGE, WOOD, SACK = look.R["verdigris"], look.R["oxblood"], look.MATERIALS["page"].ramp, look.MATERIALS["wood"].ramp, look.MATERIALS["sack"].ramp
BELT_Z = 22.9


# ---- where a thing is
def clothed(self):
    """How far off what they stand in: the trunk in a shirt and a skirt to the shin, as wide as the widest of the clothes."""
    return lambda p: np.minimum(self.trunk(p) - T1, self.sheath(p, 8.0, 22.5 + DOWN_, lambda t: 2.75 + .75 * t, over=.6))


def lying(self):
    return self.b.pose.lean < -1


def round_hips(self, turn, z, off, skin=None):
    """The posed place `off` their clothes, straight out from the middle of the hips at height `z`, `turn` degrees round from ahead to their right; and which way is out."""
    s, a = self.b.seg['hips'], math.radians(turn)
    m = np.array(s.m)
    way = m[:, 0] * math.sin(a) + m[:, 1] * math.cos(a)
    r = np.linspace(14, 0, 701)
    p = exact.by(m, np.array((0.0, 0.0, z))) + np.array(s.b) + r[:, None] * way
    d = (skin or clothed(self))(p) - off
    return p[int(np.argmax(d <= 0))], way


def hung(self, hook, way, z, off, skin=None):
    """Plumb under the posed `hook` at height `z`, and only as far out along `way` as leaves it `off` their clothes."""
    s, r = self.b.seg['hips'], np.linspace(0, 6, 301)
    up = np.array(s.m)[:, 2]
    p = hook + up * (z - float(exact.by(hook - np.array(s.b), up))) + r[:, None] * way
    d = (skin or clothed(self))(p)
    return p[int(np.argmax(d >= off))]


class Own:
    """A thing's own axes at a posed place: `u` to the right as one looks at it, `v` up, `w` out toward who looks. Its parts are functions of the three."""

    def __init__(self, s, layer, c, way, up=(0, 0, 1.0)):
        self.s, self.layer, self.c, up = s, layer, np.asarray(c, float), np.asarray(up, float)
        self.w = np.asarray(way, float) / exact.length(way)
        v = up - (exact.by(up, self.w)) * self.w
        self.v = v / exact.length(v)
        self.u = np.cross(self.w, self.v)

    def at(self, u=0, v=0, w=0):
        return self.c + u * self.u + v * self.v + w * self.w

    def part(self, name, fn, mat, m=(0, 0, 0), r=3.0):
        full = f'{name}#{len(self.s.parts)}'
        axis = lambda k: lambda p: exact.by(p - self.c, k)
        FIELD[full] = dict(u=axis(self.u), v=axis(self.v), w=axis(self.w))
        self.s.parts.append(Part(self.layer, full, lambda p: fn(exact.by(p - self.c, self.u), exact.by(p - self.c, self.v), exact.by(p - self.c, self.w)), mat, None, 0.0, (tuple(self.at(*m)), r), None))


def slab(u, v, w, a, b, d, r=.25):
    """A box of half sizes a, b, d, its edges rounded by r."""
    q = np.stack([np.abs(u) - a + r, np.abs(v) - b + r, np.abs(w) - d + r], -1)
    return np.sqrt(exact.total(exact.sq(np.maximum(q, 0)), -1)) + np.minimum(q.max(-1), 0) - r


def seen_from(way):
    """How squarely a posed way faces the viewer, -1 to 1."""
    return float(exact.by(np.asarray(way), TOWARD_)) / max(float(exact.length(way)), 1e-9)


# ---- a picture put together
class Lay:
    """A traced picture as a table to lay texels on: what was traced says what hides them; `take` keeps some of it as it was drawn."""

    def __init__(self, E):
        self.E, fr = E, E.frame
        self.h, self.w = E.img.shape[:2]
        self.rgb, self.on, self.glow = np.zeros((self.h, self.w, 3), np.uint8), np.zeros((self.h, self.w), bool), np.zeros((self.h, self.w), bool)
        self.n = np.zeros((self.h, self.w, 3))
        self.names = np.array([n.split('#')[0] for n in fr.names] + [''], dtype=object)[np.where(fr.hit, fr.part, len(fr.names))]
        self.near = np.where(fr.hit, exact.by(fr.point, TOWARD_), -1e9)                     # how far toward the viewer what was traced stands
        self.mine = np.full((self.h, self.w), -1e9)                               # and what is laid
        self.thin = np.zeros((self.h, self.w), bool)                              # what throws a texel of ink on every side, and no second one

    def at(self, P):
        """Posed points to texels, in fractions."""
        P = np.asarray(P, float)
        x, y = (P[..., 0] - P[..., 1]) / G, (P[..., 0] + P[..., 1]) / (2 * G) - P[..., 2]
        a = self.E.anchor
        return np.stack([(x + a[0]) * TEX - self.E.x0, (y + a[1]) * TEX - self.E.y0], -1)

    def put(self, x, y, colour, depth=None, slack=.9, n=None, glow=False, thin=False):
        x, y = int(x), int(y)
        if not (0 <= y < self.h and 0 <= x < self.w) or depth is not None and self.near[y, x] > depth + slack:
            return False
        self.rgb[y, x], self.on[y, x], self.glow[y, x], self.thin[y, x] = RGB(colour) if isinstance(colour, str) else colour, True, glow, thin
        self.mine[y, x] = -1e9 if depth is None else depth
        self.n[y, x] = (0, 0, 1) if n is None else n
        return True

    def stamp(self, at, rows, legend, P=None, slack=.9, lit='', n=None, thin=False, middle=None, cut=False):
        """Rows of letters with their middle (or the cell `middle`) on texel `at`; letters in `lit` glow; `n(column, row)` the way out there; `#` is ink. `cut`: a texel of ink between it and what it lies on."""
        w = max(len(r) for r in rows)
        mx, my = middle if middle else ((w - 1) / 2, (len(rows) - 1) / 2)
        x0, y0 = int(math.floor(at[0] - mx + .001)), int(math.floor(at[1] - my + .001))
        d = None if P is None else float(exact.by(np.asarray(P), TOWARD_))
        here = {(x0 + i, y0 + j) for j, r in enumerate(rows) for i, c in enumerate(r) if c in legend or c == '#'}
        for x, y in here if cut else ():
            for q in ((x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)):
                if q not in here and 0 <= q[1] < self.h and 0 <= q[0] < self.w and self.on[q[1], q[0]]:
                    self.put(*q, look.OUT, d, slack, thin=thin)
        for j, r in enumerate(rows):
            for i, c in enumerate(r):
                if c in legend or c == '#':
                    self.put(x0 + i, y0 + j, legend.get(c, look.OUT), d, slack, n(i, j) if n else None, c in lit, thin)
        return x0, y0

    def lay(self, cells, P=None, slack=.9, thin=True, cut=True, n=None):
        """Cells {(x, y): colour} at once, with a texel of ink between them and what they lie on."""
        d = None if P is None else float(exact.by(np.asarray(P), TOWARD_))
        for x, y in cells if cut else ():
            for q in ((x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)):
                if q not in cells and 0 <= q[1] < self.h and 0 <= q[0] < self.w and self.on[q[1], q[0]]:
                    self.put(*q, look.OUT, d, slack, thin=thin)
        for (x, y), c in cells.items():
            self.put(x, y, c, d, slack, n, thin=thin)

    def take(self, *parts, thin=False):
        """What was traced of these parts, as it was drawn, with the ink that lies on it."""
        E, m = self.E, np.isin(self.names, parts) & (self.E.img[..., 3] > 0)
        self.rgb[m], self.on[m], self.glow[m], self.thin[m] = E.img[m, :3], True, E.glow[m], thin
        self.mine[m], self.n[m] = self.near[m], E.frame.view_normal()[m]
        return m

    def inked(self, slack=.9, pin=3):
        """The picture done: what was laid, a texel of ink round it, a second to the right and below, holes of up to `pin` texels filled with ink, and nothing else."""
        E, on = self.E, self.on
        near = lambda m, dy, dx: ink.beside(m, dy, dx, False)
        ring, d = np.zeros(on.shape, bool), np.full(on.shape, -1e9)
        for m, ways in ((on, ((0, 1), (1, 0), (0, -1), (-1, 0))), (on & ~self.thin, ((-1, -1), (0, -2), (-2, 0)))):
            for dy, dx in ways:
                k = near(m, dy, dx)
                ring |= k
                d = np.maximum(d, np.where(k, ink.beside(self.mine, dy, dx, -1e9), -1e9))
        ring &= ~on & ((self.near <= d + slack) | (d < -1e8))
        for hole in pinholes(on | ring, pin):
            for y, x in hole:
                ring[y, x] = True
        for y, x in crumbs(on | ring, 12):
            on[y, x] = ring[y, x] = False
        E.img[:], E.nrm[:], E.glow[:] = 0, 0, False
        E.img[on, :3], E.img[on, 3] = self.rgb[on], 255
        E.img[ring, :3], E.img[ring, 3] = OUT_, 255
        size_ = np.sqrt(exact.total(exact.sq(self.n), -1, keepdims=True))
        lev = np.clip(np.floor((self.n / np.maximum(size_, 1e-9) + 1) * 127.5 + .5), 0, 255).astype(np.uint8)
        E.nrm[on, :3], E.nrm[on, 3] = lev[on], 255
        E.nrm[ring] = (128, 128, 255, 255)
        E.glow[on] = self.glow[on]


def crumbs(m, least):
    """The texels of what hangs together, eight ways, in fewer than `least`."""
    seen, out = ~m, []
    for y, x in zip(*np.nonzero(m)):
        if seen[y, x]:
            continue
        todo, got = [(y, x)], []
        seen[y, x] = True
        while todo:
            j, i = todo.pop()
            got.append((j, i))
            for q in ((j + b, i + a) for a in (-1, 0, 1) for b in (-1, 0, 1)):
                if 0 <= q[0] < m.shape[0] and 0 <= q[1] < m.shape[1] and not seen[q]:
                    seen[q] = True
                    todo.append(q)
        out += got if len(got) < least else []
    return out


def pinholes(m, most):
    """The clear places of `most` texels or fewer closed in on all four sides."""
    seen, h, w = m.copy(), *m.shape
    for y, x in zip(*np.nonzero(~m)):
        if seen[y, x]:
            continue
        todo, got, open_ = [(y, x)], [], False
        seen[y, x] = True
        while todo:
            j, i = todo.pop()
            got.append((j, i))
            for q in ((j + 1, i), (j - 1, i), (j, i + 1), (j, i - 1)):
                if not (0 <= q[0] < h and 0 <= q[1] < w):
                    open_ = True
                elif not seen[q]:
                    seen[q] = True
                    todo.append(q)
        if not open_ and len(got) <= most:
            yield got


def ball_out(cx, cy, rx, ry):
    """The way out of a ball, seen, at a sprite's cell."""
    def n(i, j):
        x, y = (i - cx) / rx, (j - cy) / ry
        k = min(x * x + y * y, .96)
        return x, y, math.sqrt(1 - k)
    return n


# ---- the strap over the belt, by how squarely it is seen: hide, a brass stud, and what hangs from it comes out below
LOOP = {5: ('.LLl.', 'LLllk', 'Lllkk', 'LhBlk', 'LBblk', 'Lllkk', '.lkk.'), 4: ('.Ll.', 'Llkk', 'Llkk', 'LhBk', 'LBbk', 'Llkk', '.lk.'), 3: ('Ll.', 'Llk', 'Llk', 'hBk', 'Bbk', 'Llk', '.lk')}
HIDE = dict(L=L4, l=L3, k=L2, q=L1, h=B6, B=B4, b=B2)


def loop_width(way):
    """A strap 5 texels wide as it is seen from where it faces; 0 on the far side."""
    k = seen_from(way) / .87
    return 0 if k < -.12 else 3 if k < .42 else 4 if k < .74 else 5


# ---- a ring and a key
STEEL, IRON_, BRASSY, RUSTY = (look.METAL[5], look.METAL[4], look.METAL[3]), (S7, S6, S5), (B6, B5, B4), (look.RUST[3], look.RUST[3], look.RUST[2])


def ring_cells(cx, cy, rx, ry, metal):
    """A ring one texel thick round (cx, cy), light above and at its left, dark below."""
    out = {}
    for a in np.linspace(0, 2 * math.pi, 240, endpoint=False):
        x, y = int(math.floor(cx + rx * math.cos(a) + .5)), int(math.floor(cy + ry * math.sin(a) + .5))
        up = -math.sin(a) - .55 * math.cos(a)
        out[x, y] = metal[0 if up > .45 else 1 if up > -.45 else 2]
    ends_ = {q for q in out if sum((q[0] + i, q[1] + j) in out for i, j in ((1, 0), (0, 1), (-1, 0), (0, -1))) == 2 and any((q[0] + i, q[1]) in out and (q[0], q[1] + j) in out for i in SIDES for j in SIDES)}
    return {q: c for q, c in out.items() if q not in ends_} or out               # no elbows


def key_cells(top, tip, metal, side, teeth=2, bow=3, tooth=2):
    """A key from the texel its bow hangs by to its tip: a bow with a hole, a shank, and a bit of `teeth` teeth to one `side`."""
    (x0, y0), (x1, y1) = (tuple(int(v) for v in q) for q in (top, tip))
    n, out = y1 - y0, {}
    at = lambda y: int(math.floor(x0 + (x1 - x0) * (y - y0) / max(n, 1) + .5))
    h = 3 if bow < 4 else 4
    for j in range(h):
        for i in range(bow):
            if 0 < j < h - 1 and 0 < i < bow - 1 or bow > 3 and j in (0, h - 1) and i in (0, bow - 1):
                continue
            out[at(y0) - (bow - 1) // 2 + i, y0 + j] = metal[0 if i + j < 2 else 1 if i + j < bow else 2]
    for y in range(y0 + h, y1 + 1):
        out[at(y), y] = metal[0 if y < y0 + h + 2 else 1]
    for t in range(teeth):
        y = y1 - 2 * t - (0 if teeth > 2 else 0)
        for i in range(1, tooth + 1):
            out[at(y) + side * i, y] = metal[1 if side < 0 or i == 1 else 2]
    return out


# ---- chains
def beads(T, a, b, P, Q, light, slack=.9, turn=0):
    """A thin chain from texel `a` down to texel `b`, whose posed ends are `P` and `Q`: a link is three texels down, broad at its head and dark at its foot. `light`: its four greys."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    rows = max(int(round(b[1] - a[1])), 1)
    y0 = int(math.floor(a[1]))
    for j in range(rows):
        i, k = divmod(j, 3)
        t = min((i * 3 + 1) / rows, 1)
        x, D = int(math.floor(a[0] + (b[0] - a[0]) * t)), float(exact.by(np.asarray(P) * (1 - t) + np.asarray(Q) * t, TOWARD_))
        if k == 0:
            T.put(x + (turn < 0), y0 + j, light[0], D, slack, thin=True)
            T.put(x + (turn >= 0), y0 + j, light[2], D, slack, thin=True)
        else:
            T.put(x + (turn < 0), y0 + j, light[1 if k == 1 else 2] if turn >= 0 else light[2 if k == 1 else 3], D, slack, thin=True)


FLAT = ('.h.', 'h.d', 'h.d', '.d.')                                              # a link seen flat, and the next on edge
EDGE = ('m', 'm')


def links(T, a, b, P, Q, legend, slack=.9):
    """A stout chain from texel `a` down to texel `b`: a flat link of three by four, then one on edge, so that they can be counted."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = max(int(round((abs(b[1] - a[1]) + 1) / 5)), 1)                              # a flat link and the one it holds: five texels down
    step = (b - a) / n
    for on_edge in (1, 0):
        for i in range(n):
            at = a + step * (i + (.82 if on_edge else .3))
            D = np.asarray(P) * (1 - i / n) + np.asarray(Q) * i / n
            T.stamp(at, EDGE if on_edge else FLAT, legend, D, slack, thin=True)


def strung(T, a, b, P, Q, light=(S7, S6, S4), slack=2.5):
    """A chain slack on the ground or over cloth, whichever way it runs from texel `a` to `b`: a link of two by two, then one on edge."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = max(int(round(float(exact.length(b - a)) / 1.9)), 1)
    for i in range(n + 1):
        t = i / n
        x, y = a + (b - a) * t + (0, 1.6 * math.sin(math.pi * t))                    # it sags a little
        D = np.asarray(P) * (1 - t) + np.asarray(Q) * t
        T.stamp((x, y), ('hm', 'md') if i % 2 == 0 else ('d',), dict(h=light[0], m=light[1], d=light[2]), D, slack, thin=True)


# ---- what is carried in both arms
OAK = ('#140d08', '#26190f', '#3c2817', '#553a22', '#6f4f30', '#8c6a45', '#a88660')      # the props' own wood, and the cloth of their sacks
HESSIAN = ('#291e14', '#41301f', '#5b452d', '#775d3f', '#947853', '#b0946c')
SOOTED = dict(k=S1, l=S2)                                                        # what is burnt or painted black on either
# the parish's sign, three bars under half a ring, as wide as a face is seen to be
BURNT = {11: ('...kkkkk...', '.kkkkkkkkk.', '.kk.....kk.', 'kk.......kk', 'kk..kkk..kk', '....kkk....', '.kk.kkk.kk.', '.kk.kkk.kk.', '.kk.kkk.kk.', '.kk.kkk.kk.'),
         9: ('..kkkkk..', '.kk...kk.', 'kk.....kk', 'k..kk...k', '...kk....', 'kk.kk.kk.', 'kk.kk.kk.', 'kk.kk.kk.', 'kk.kk.kk.'),
         7: ('..kkk..', '.k...k.', 'k.....k', 'k.kk..k', '..kk...', 'k.kk.k.', 'k.kk.k.', 'k.kk.k.', 'k.kk.k.')}


class Load:
    """A carried thing's own axes from its middle: `u` to their right, `v` ahead of them, `w` up."""

    def __init__(self, s, c):
        self.s, self.c, self.face = s, np.asarray(c, float), s.b.face

    def part(self, name, fn, mat, m=(0, 0, 0), r=6.0, group=None, blend=0.0):
        c, back = self.c, self.face.back
        self.s.world(name, lambda p: fn(p[..., 0] - c[0], p[..., 1] - c[1], p[..., 2] - c[2]), mat, tuple(self.c + m), r, group, blend)
        axis = lambda k: lambda p: back(p)[..., k] - c[k]
        FIELD[self.s.parts[-1].name] = dict(u=axis(0), v=axis(1), w=axis(2))

    def at(self, u=0, v=0, w=0):
        """The posed place of a point of it."""
        return np.array(self.face(tuple(self.c + (u, v, w))))

    def way(self, u=0, v=0, w=0):
        return self.at(u, v, w) - self.at()


def slant(E, at, rows, legend, rise=0.0, on=None):
    """Rows of letters on a face that runs down to the right by `rise` texels a texel, with their middle on `at`: each column stands upright."""
    w = max(len(r) for r in rows)
    x0, y0 = at[0] - (w - 1) / 2, at[1] - (len(rows) - 1) / 2
    for i in range(w):
        y = int(math.floor(y0 + rise * (i - (w - 1) / 2) + .501))
        for j, r in enumerate(rows):
            if i < len(r) and r[i] in legend:
                E.put(int(math.floor(x0 + .001)) + i, y + j, legend[r[i]], on)
