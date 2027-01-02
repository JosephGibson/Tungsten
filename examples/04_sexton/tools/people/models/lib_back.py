"""What the things on someone's back share: the two loops of strap that carry them, the same on the breast as behind; where a stiff thing stands against
this body's back, in true units, so that it is one size on everyone; and small things set texel by texel with ink round them."""
import exact
from hook import *

HIDE_, BRS, IRN = look.LEATHER, look.GILT, look.SOOT
RGB_ = lambda h: tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
made(bk_hide=M(HIDE_, 1.1, 4.0, .05, 1.3, gloss=.15))
OFF, HALF = 1.02, .60                                                        # how far off the body a strap's middle lies: over a coat's lapels and an apron's own straps; half its width
turn_of = lambda self: getattr(self, 'turn', 'level')
behind = lambda self: self.facing in ('ne', 'n')


def smooth(points, n=4):
    """A run of places drawn through the ones given, `n` steps from each to the next."""
    P = np.array([points[0], *points, points[-1]], float)
    out = []
    for i in range(1, len(P) - 2):
        a, b, c, d = P[i - 1:i + 3]
        t = np.linspace(0, 1, n, endpoint=False)[:, None]
        out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * exact.cube(t)))
    return np.concatenate(out + [P[-1:]])


class Swept:
    """A flat thing swept along posed places `w`, whose way down there is `t`, out `n` and across `u`: a strap, a strip of cloth. What is asked of it is
    asked at posed points: `along` it from its first place, `across` it and `out` from it, in units. `knot[i]` is how far along the i-th place given is."""
    bone, slack = 'chest', .85

    def set_(self, W, N, half, thick, n):
        t = np.gradient(W, axis=0)
        self.t = t / ln(t)[:, None]
        N = N - exact.total(N * self.t, -1)[:, None] * self.t
        self.n = N / ln(N)[:, None]
        u = np.cross(self.n, self.t)                                             # to their right, of what hangs before them: from there it is read
        self.u = u / ln(u)[:, None]
        self.w, self.half, self.thick = W, half, thick
        self.at = np.concatenate([[0], exact.running(ln(np.diff(W, axis=0)))])
        self.knot, self.long = self.at[::n], float(self.at[-1])
        self.last = (None, None)

    def where(self, p):
        if self.last[0] is p:
            return self.last[1]
        out = [np.empty(len(p)) for _ in range(4)]
        a, ab = self.w[:-1], np.diff(self.w, axis=0)
        ll = exact.total(ab * ab, -1)
        for i in range(0, len(p), 20000):
            q = p[i:i + 20000]
            v = q[:, None] - a
            h = clamp(exact.total(v * ab, -1) / ll)
            v = v - h[..., None] * ab
            j = np.argmin(exact.total(v * v, -1), 1)
            k = np.arange(len(q))
            v, h = v[k, j], h[k, j]
            mix_ = lambda A: A[j] + h[:, None] * (A[j + 1] - A[j])
            for o, x in zip(out, (exact.total(v * mix_(self.u), -1), exact.total(v * mix_(self.n), -1), self.at[j] + h * (self.at[j + 1] - self.at[j]), exact.total(v * self.t[j], -1))):
                o[i:i + 20000] = x
        self.last = (p, out)
        return out

    def dist(self, p, start=None, stop=None):
        across, out, along, past = self.where(p)
        d = np.maximum(np.maximum(np.abs(across) - self.half, np.abs(out) - self.thick), np.abs(past) - .02)
        if start is not None:
            d = np.maximum(d, start - along)
        if stop is not None:
            d = np.maximum(d, along - stop)
        return d * self.slack

    def at_knot(self, k):
        return float(exact.interp(k, np.arange(len(self.knot)), self.knot))

    def on(self, s, across=0.0, out=0.0):
        """The posed place so far along it, and which way is out there."""
        f = lambda A: np.array([exact.interp(s, self.at, A[:, i]) for i in range(3)])
        return f(self.w) + across * f(self.u) + out * f(self.n), f(self.n)

    def place(self, k, across=0.0, out=0.0):
        """The same at knot `k`: a fraction is between two."""
        return self.on(self.at_knot(k), across, out)

    def add(self, me, layer, name, mat='bk_hide', start=None, stop=None, extra=None, group=None, blend=0.0):
        """As a part of a person's layer, between two knots."""
        s0, s1 = (None if k is None else self.at_knot(k) for k in (start, stop))
        on = (self.at >= (s0 or 0) - .8) & (self.at <= (1e9 if s1 is None else s1) + .8)
        c = (self.w[on].min(0) + self.w[on].max(0)) / 2
        fn = lambda p: self.dist(p, s0, s1) if extra is None else np.maximum(self.dist(p, s0, s1), extra(p))
        seg, bone = me.b.seg[self.bone], self.bone
        me.n += 1
        full = f'{name}#{me.n}'
        FIELD[full] = dict(across=lambda p: self.where(p)[0], along=lambda p: self.where(p)[2], out=lambda p: self.where(p)[1])
        me.parts.append(Part(layer, full, fn, mat, group, blend, (tuple(c), float(ln(self.w[on] - c).max()) + self.half + .4), lambda p: narrow(bone, seg.back(p))))
        return self


class Band(Swept):
    """A strap laid along places on this body, each brought to `off` its skin."""

    def __init__(self, me, way, off=OFF, half=HALF, thick=.17, n=4):
        s = me.b.seg['chest']
        W = exact.by(smooth(widen('chest', np.array(way, float)), n), np.array(s.m).T) + np.array(s.b)
        slope = lambda w: np.stack([(me.trunk(w + .03 * e) - me.trunk(w - .03 * e)) / .06 for e in np.eye(3)], -1)
        off = exact.interp(np.arange(len(W)), np.arange(len(way)) * n, off) if np.ndim(off) else off
        for _ in range(8):
            g = slope(W)
            W = W - (clamp(me.trunk(W) - off, -.8, .8) / np.maximum(exact.total(g * g, -1), .3))[:, None] * g
        g = slope(W)
        for _ in range(2):                                                    # it is drawn taut: no dent of the body is followed
            W[1:-1] = W[1:-1] * .5 + (W[:-2] + W[2:]) * .25
        self.set_(W, g, half, thick, n)


class Sheet(Swept):
    """A strip of cloth or paper along posed places, its face to `outward`; `fold(across, along)` is how far out of its plane it stands."""
    slack = .72

    def __init__(self, places, outward, half, thick=.18, n=4, fold=None, bone='hips'):
        W = smooth(places, n)
        N = np.broadcast_to(np.asarray(outward, float), W.shape) if np.ndim(outward) == 1 else np.stack([exact.interp(np.arange(len(W)), np.arange(len(places)) * n, np.asarray(outward)[:, i]) for i in range(3)], -1)
        self.bone, self.fold = bone, fold
        self.set_(W, N, half, thick, n)

    def where(self, p):
        if self.last[0] is not p:
            across, out, along, past = super().where(p)
            self.last = p, [across, out - (self.fold(across, along) if self.fold else 0), along, past]
        return self.last[1]


class Pipe:
    """A hose drawn through posed places: `near` its middle line and `along` it, in units. `knot[i]` is how far along the i-th place given is."""

    def __init__(self, places, r, rib=.10, pitch=.9, n=5):
        self.w, self.r, self.rib, self.pitch = smooth(places, n), r, rib, pitch
        self.at = np.concatenate([[0], exact.running(ln(np.diff(self.w, axis=0)))])
        self.knot, self.last = self.at[::n], (None, None)

    def where(self, p):
        if self.last[0] is not p:
            a, ab = self.w[:-1], np.diff(self.w, axis=0)
            v = p[:, None] - a
            h = clamp(exact.total(v * ab, -1) / exact.total(ab * ab, -1))
            d = ln(v - h[..., None] * ab)
            j, k = np.argmin(d, 1), np.arange(len(p))
            self.last = p, (d[k, j], self.at[j] + h[k, j] * (self.at[j + 1] - self.at[j]))
        return self.last[1]

    def at_knot(self, k):
        return float(exact.interp(k, np.arange(len(self.knot)), self.knot))

    def add(self, me, layer, name, mat, start=None, stop=None, extra=None):
        s0, s1 = (None if k is None else self.at_knot(k) for k in (start, stop))
        on = (self.at >= (s0 or 0) - .8) & (self.at <= (1e9 if s1 is None else s1) + .8)
        c = (self.w[on].min(0) + self.w[on].max(0)) / 2

        def fn(p):
            near, along = self.where(p)
            d = near - self.r - self.rib * exact.cos(2 * np.pi * along / self.pitch)
            for k in (s0 is not None and s0 - along, s1 is not None and along - s1, extra is not None and extra(p)):
                d = d if k is False else np.maximum(d, k)
            return d * .9
        seg = me.b.seg['chest']
        me.n += 1
        full = f'{name}#{me.n}'
        FIELD[full] = dict(along=lambda p: self.where(p)[1])
        me.parts.append(Part(layer, full, fn, mat, None, 0.0, (tuple(c), float(ln(self.w[on] - c).max()) + self.r + .4), lambda p: narrow('chest', seg.back(p))))
        return self


# a shoulder's strap, from under the arm up the breast, over the shoulder and down the back to the foot of what it carries: places near the lean man's skin
LOOP = ((3.95, .3, 27.0), (3.62, 1.7, 27.9), (3.22, 2.4, 29.0), (2.95, 2.6, 30.2), (2.82, 2.4, 31.4), (2.80, 1.6, 32.7), (2.88, .5, 33.6), (3.00, -.6, 33.9),
        (3.12, -1.7, 33.3), (3.24, -2.5, 32.0), (3.32, -2.7, 30.4), (3.30, -2.7, 28.6), (3.05, -2.6, 26.6))
CREST, HOLD = 6.6, 3.1                                                      # the knot at the top of the shoulder, and where its buckle is


def loop(self, s):
    """The strap over one shoulder."""
    return Band(self, [(x * s, y, z) for x, y, z in LOOP])


def carried(self, layer, name):
    """What of both straps belongs to the picture of what they carry: all that is behind the shoulders. From behind it goes over them, out of sight."""
    for s in SIDES:
        loop(self, s).add(self, layer, name, start=5.2 if behind(self) else CREST + .4)


def paint_band(P, *parts):
    """Old harness leather: pale along the edge to the light, sewn down one side, cracked where it bends."""
    b = P.on(*parts)
    if not b.any():
        return
    a, s = P.field('across'), P.field('along')
    lit_ = marks.rims(P.frame.part, b)[1]
    P.shift += np.where(b, (P.fbm(.8, 61) - .5) * 1.1, 0)
    P.light(b & lit_ & (np.abs(a) > HALF - .3), .8)
    P.dark(b & (np.abs(P.field('out')) < .1) & (np.abs(a) > HALF - .1), .6)
    P.dark(b & (np.mod(s + .3, 2.3) < .22) & (P.fbm(.5, 12) > .52), .9)


# ---- where a stiff thing stands
_STAND, _BACK = {}, {}


def standing():
    """This body, standing: what a thing's place against it is measured on, whatever the pose."""
    if BODY not in _STAND:
        _STAND[BODY] = Person(Pose(), 's')
    return _STAND[BODY]


def against(half, z0, z1, gap=.36, most=.10):
    """The plane a flat thing `2 half` wide leans on, clear of the clothes: (its y at height 0, how much y for each unit up), true units of the chest."""
    key = half, z0, z1, gap, most
    if key not in _BACK:
        me = standing()
        s = me.b.seg['chest']
        x, z, y = np.meshgrid((-half, 0, half), np.linspace(z0, z1, 13), np.linspace(-9, 0, 361), indexing='ij')
        d = me.trunk(exact.by(np.stack([x, y, z], -1).reshape(-1, 3), np.array(s.m).T) + np.array(s.b)).reshape(x.shape) - T1
        skin = np.where((d <= 0).any(-1), y[0, 0, np.argmax(d <= 0, -1)], 0).min(0) - gap
        zs = z[0, :, 0]
        best = None
        for k in np.linspace(-most, most, 21):
            c = float((skin - k * zs).min())
            off = float(exact.middle(skin - k * zs - c))
            if best is None or off < best[0]:
                best = off, c, float(k)
        _BACK[key] = best[1:]
    return _BACK[key]


def upright(self, layer, half, z0, z1, gap=.36, most=.10):
    """An `At` for a stiff thing on the back: along is up, from the height it is named by at rest; its upper side is outward; across is to their right."""
    from arms import At
    c, k = against(half, z0, z1, gap, most)
    s = self.b.seg['chest']
    return At(self, layer, s.back, s, (0.0, c, 0.0), (0.0, k, 1.0), (0.0, -1.0, 0.0))


# ---- what hangs before the clothes
def clothes_of(self):
    """How far off what is worn below the belt, as every belt piece is cut by it."""
    return lambda p: np.minimum(self.trunk(p) - T1, self.sheath(p, 8.0, 22.5 + DOWN_, lambda t: 2.75 + .75 * t, over=.6))


def plumb(self, x, zs, half, gap=.34, sway=.10):
    """Where cloth `2 half` wide hangs before the clothes at rest heights `zs` going down, `x` to their right of the middle: plumb, and pushed out where they
    stand out. (posed places, the posed way out)."""
    s, skin = self.b.seg['hips'], clothes_of(self)
    m, o = np.array(s.m), np.array(s.b)
    right, ahead, up = m[:, 0], m[:, 1], m[:, 2]
    r = np.linspace(9.5, 0, 381)

    def out_to(c, way, side):
        """How far along `way` from `c` the clothes reach, over its whole width."""
        q = c + r[:, None] * way
        return max(float(r[int(np.argmax(skin(q + k * half * side) - gap <= 0))]) for k in (-1, 0, 1))
    c = o + x * right + (zs[0] - .6) * up
    y = out_to(c, ahead, right * .01)
    e, p = .15, (c + y * ahead)[None]
    g = np.array([float(skin(p + e * k)[0] - skin(p - e * k)[0]) for k in (right, ahead)])
    way = g[0] * right + g[1] * ahead
    way = ahead if abs(x) < .3 else way / exact.length(way)
    side, W, was = np.cross(way, up), [], None
    c0 = c - (zs[0] - .6) * up + y * ahead - 5 * way
    for i, z in enumerate(zs):
        k = out_to(c0 + z * up, way, side)
        k = k if was is None else max(k, was - sway * (zs[i - 1] - z))
        was = k
        W.append(c0 + z * up + k * way)
    return np.array(W), way


# ---- set texel by texel
def spot(E, p):
    """The texel a posed place falls in, as fractions."""
    x, y = screen(tuple(float(v) for v in p))
    return (x + E.anchor[0]) * TEX - E.x0, (y + E.anchor[1]) * TEX - E.y0


def facing_(way):
    """How squarely a posed way faces the viewer, -1 to 1."""
    way = np.asarray(way, float)
    return float(exact.by(way, np.array(sdf.TOWARD))) / max(float(exact.length(way)), 1e-9)


def in_sight(E, p, slack=.7):
    """Whether nothing of the picture stands before a posed place."""
    x, y = (int(math.floor(v)) for v in spot(E, p))
    if not (0 <= y < E.img.shape[0] and 0 <= x < E.img.shape[1]) or not E.frame.hit[y, x]:
        return True
    return float(exact.by(np.array(E.frame.point[y, x]) - np.asarray(p, float), np.array(sdf.TOWARD))) < slack


def seat(E, at, rows, legend, lit='', ring='', middle=None, over=None, normal=(0, 0, 1)):
    """Rows of letters with their middle on texel `at`, on the piece or past its edge; `#` is ink. `ring`: the sides (`l r u d`) that throw a texel of ink on
    what is beside them. `over`: where alone it may go. `normal`: the way out there, or how a column and a row have it."""
    w = max(len(r) for r in rows)
    mx, my = middle if middle else ((w - 1) / 2, (len(rows) - 1) / 2)
    x0, y0 = int(math.floor(at[0] - mx + .001)), int(math.floor(at[1] - my + .001))
    H, W = E.img.shape[:2]
    level = lambda v: (*(int(min(max((k + 1) * 127.5 + .5, 0), 255)) for k in v), 255)
    cells = {(x0 + i, y0 + j): c for j, r in enumerate(rows) for i, c in enumerate(r) if c == '#' or c in legend}
    for (x, y), c in cells.items():
        for d, (i, j) in zip('lrud', ((-1, 0), (1, 0), (0, -1), (0, 1))):
            q = x + i, y + j
            if d in ring and c != '#' and q not in cells and 0 <= q[1] < H and 0 <= q[0] < W and (over is None or over[q[1], q[0]]):
                E.img[q[1], q[0]], E.nrm[q[1], q[0]], E.glow[q[1], q[0]] = (*RGB_(look.OUT), 255), (128, 128, 255, 255), False
    for (x, y), c in cells.items():
        if 0 <= y < H and 0 <= x < W and (over is None or over[y, x]):
            E.img[y, x], E.glow[y, x] = (*RGB_(look.OUT if c == '#' else legend[c]), 255), c in lit
            E.nrm[y, x] = level((0, 0, 1) if c == '#' else normal(x - x0, y - y0) if callable(normal) else normal)
            E.set[y, x] = True
    return x0, y0


def round_about(w, h=None):
    """The way out of an upright drum `w` texels wide (with `h`, of a ball), for `seat`."""
    def n(i, j):
        x, y = (i - (w - 1) / 2) / (w / 2), 0 if h is None else (j - (h - 1) / 2) / (h / 2)
        k = min(x * x + y * y, .94)
        return x, y, math.sqrt(1 - k)
    return n


def wipe(E, where):
    E.img[where], E.nrm[where], E.glow[where] = 0, 0, False


def let_go(E, *parts):
    """Takes parts out of a picture again, that stood there only to hide what is behind them, with the ink they threw: another picture has them."""
    fr = E.frame
    gone = fr.hit & np.array([n.split('#')[0] in parts for n in fr.names] + [False])[fr.part]
    kept = fr.hit & ~gone
    grown = lambda m, r: np.any([ink.beside(m, dy, dx, False) for dy in range(-2, 3) for dx in range(-2, 3) if 0 < dx * dx + dy * dy <= r * r], 0)
    wipe(E, gone | ~fr.hit & ~grown(kept, 1) & ~(grown(kept, 2.1) & ~grown(gone, 1)))


def calm(E, times_=4):
    """A traced texel unlike all eight round it takes their commonest colour; what was set by hand stays."""
    H, W = E.img.shape[:2]
    ink_ = int(look.OUT[1:7], 16)
    for _ in range(times_):
        a = E.img.astype(np.int32)
        c = np.where(a[..., 3] > 0, (a[..., 0] << 16) | (a[..., 1] << 8) | a[..., 2], -1)
        q = np.pad(c, 1, constant_values=-1)
        nb = np.stack([q[1 + dy:H + 1 + dy, 1 + dx:W + 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx])
        lone = (c >= 0) & (c != ink_) & ~E.glow & ~E.set & ~(nb == c).any(0)
        if not lone.any():
            return
        for y, x in np.argwhere(lone):
            v = [int(k) for k in nb[:, y, x] if k >= 0 and k != ink_]
            k = max(sorted(set(v)), key=v.count) if v else ink_
            E.img[y, x, :3] = k >> 16, k >> 8 & 255, k & 255


# ---- writing
def measured(E, part):
    """Which texels are a swept part's, and how far `across` and `along` it each of them is."""
    fr = E.frame
    idx = [i for i, n in enumerate(fr.names) if n.split('#')[0] == part]
    m = fr.hit & np.isin(fr.part, idx)
    out = [np.full(m.shape, np.inf) for _ in range(2)]
    if m.any():
        for a, k in zip(out, ('across', 'along')):
            a[m] = FIELD[fr.names[idx[0]]][k](fr.point[m])
    return m, *out


def written(E, part, half, lines, legend, wide=3.4641):
    """Lines of a hand no one can read at this size, each one texel high whichever way the cloth lies: `lines` is (how far along, its letters, one a texel
    from the left edge as it is read)."""
    m, across, along = measured(E, part)
    if not m.any():
        return
    step = lambda ax: np.nanmedian(np.abs(np.diff(np.where(m, along, np.nan), axis=ax))) if (exact.total(m, ax) > 1).any() else 0
    ax = 0 if np.nan_to_num(step(0)) >= np.nan_to_num(step(1)) else 1
    col = np.floor((half - np.where(m, across, 0)) * wide).astype(int)
    for at, letters in lines:
        d = np.where(m, np.abs(along - at), np.inf)
        a, b = np.roll(d, 1, ax), np.roll(d, -1, ax)
        on = m & (d <= a) & (d < b) & (d < .5)
        for y, x in np.argwhere(on):
            c = letters[col[y, x]] if 0 <= col[y, x] < len(letters) else '.'
            if c in legend:
                E.put(x, y, legend[c])
