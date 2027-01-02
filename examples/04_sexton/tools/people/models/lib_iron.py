"""What the irons of a head, a breast and a back share: places on the skull, plate that lies on it, how iron is worn, and a lens, which is set texel by
texel: a rim, dark glass, and a small light in it, brighter on one side."""
from hook import *
from cut import *
from shapes import poly
import exact
import skull as S
import marks as MK

# a metal's dye multiplies all of a graft, so hide and rust are drawn as pale as they must be to come out of it as themselves
HIDE = ('#271f19', '#46382d', '#6b5747', '#917a67', '#b7a08b', '#d6c5b2')
RUSTY = ('#4a2013', '#7a3a22', '#a8583a', '#c97b55')
made(ir_plate=M(METAL, .9, 3.5, .05, 1.5, gloss=.6), ir_dark=M(METAL, .2, 2.2, .05, 1.5, gloss=.4), ir_ring=M(METAL, 1.6, 4.7, .03, 2.0, gloss=1.0), ir_bright=M(METAL, 2.4, 5.0, .02, 2.0, gloss=1.0),
     ir_hide=M(HIDE, .6, 3.6, .07, 1.3, gloss=.15), ir_rust=M(RUSTY, .3, 2.6, .10, 1.6))
M0, M1, M2, M3, M4, M5 = METAL
G0, G1, G2, G3, G4, G5, G6, G7 = PHOS


# ---- places on a head
def under_skull(self, kind='man'):
    """What cuts a head's iron: the head as faces are drawn, not the older one."""
    self.parts.clear()
    self.add('under', 'u skull', 'head', lambda q: S.skull(q, kind), 'skin', ((0, .7, 38.0), 4.6))
    return self


def round_(q):
    """How far round the head from ahead, in units along the skin there: plus to their right."""
    return exact.angle(q[..., 0], q[..., 1] + .15) * 2.62


def at_skull(u, z, off=0.0, kind='man'):
    """The rest point `u` round from ahead at height `z`, `off` the skin."""
    a = u / 2.62
    r = np.linspace(5.5, 0, 551)
    p = np.stack([r * math.sin(a), r * math.cos(a) - .15, np.full(551, float(z))], -1)
    d = S.skull(p, kind, nose=False, ears=False) - off
    return tuple(float(v) for v in p[int(np.argmax(d <= 0))])


def way_skull(u, z, kind='man'):
    """The skin's way out there."""
    p, e = np.array(at_skull(u, z, 0.0, kind)), .05
    g = [float(S.skull((p + e * np.eye(3)[i])[None], kind, nose=False, ears=False)[0] - S.skull((p - e * np.eye(3)[i])[None], kind, nose=False, ears=False)[0]) for i in range(3)]
    return unit(tuple(g))


def panel(outline, thick, kind='man', nose=False):
    """Plate beaten to the skull inside an outline of (round, height)."""
    f = poly(outline)
    return lambda q: np.maximum(np.maximum(S.skull(q, kind, nose=nose, ears=False) - thick, f(round_(q), q[..., 2])), .1 - q[..., 1] - 2.4) * .85


def bar(way, r):
    """A cable or a rod along straight runs, `r` thick, or as thick at each place as a list of them says."""
    P = [np.array(p, float) for p in way]
    R = [float(r)] * len(P) if np.isscalar(r) else [float(v) for v in r]

    def dist(q):
        best = None
        for a, b, ra, rb in zip(P, P[1:], R, R[1:]):
            ab, w = b - a, q - a
            t = clamp((exact.by(w, ab)) / (exact.by(ab, ab)))
            d = ln(w - t[..., None] * ab) - ra - (rb - ra) * t
            best = d if best is None else np.minimum(best, d)
        return best * .94
    return dist


# ---- wear
def iron(P, on, edge=1.0, rub=.7, soot=.8, rust=.66, seed=0, scale=.9):
    """Old iron: bright along an edge to the light, dark where it is let in, soot in patches, rust where water stands."""
    any_, lit_ = MK.rims(P.frame.part, on)
    out_, in_ = MK.facets(P.frame, on)
    P.light(out_, edge)
    P.dark(in_, 1.0)
    P.light(lit_ & ~out_, rub)
    P.dark(any_ & ~lit_ & ~out_, .5)
    P.shift += np.where(on, (P.fbm(.7, 9 + seed) - .5) * soot, 0)
    P.dark(on & ~out_ & ~lit_ & (P.fbm(.8 * scale, 23 + seed) > .64), soot)
    if rust < 1:
        P.as_(on & ~out_ & ~lit_ & (P.fbm(.75 * scale, 33 + seed) > rust), 'ir_rust')


def where_is(E, *parts):
    """The texels of some of a piece's parts."""
    return np.array([n.split('#')[0] in parts for n in E.frame.names] + [False])[E.frame.part]


def sees(E, bone, p, slack=.6):
    """Whether a rest point is in sight: nothing of the frame stands before it."""
    x, y = (int(math.floor(v)) for v in E.texel(bone, p))
    if not (0 <= y < E.img.shape[0] and 0 <= x < E.img.shape[1]) or not E.frame.hit[y, x]:
        return True
    return float(exact.by(np.array(E.frame.point[y, x]) - np.array(E.s.b.at(bone, p)), np.array(sdf.TOWARD))) < slack


def tidy(E, times_=6):
    """A texel unlike all eight round it, left by what was drawn last, takes their commonest colour, or is ink if they all are."""
    H, W = E.img.shape[:2]
    ink_ = int(look.OUT[1:7], 16)
    for _ in range(times_):
        a = E.img.astype(np.int32)
        c = np.where(a[..., 3] > 0, (a[..., 0] << 16) | (a[..., 1] << 8) | a[..., 2], -1)
        q = np.pad(c, 1, constant_values=-1)
        nb = np.stack([q[1 + dy:H + 1 + dy, 1 + dx:W + 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx])
        lone = (c >= 0) & (c != ink_) & ~E.glow & ~(nb == c).any(0)
        if not lone.any():
            return
        for y, x in np.argwhere(lone):
            v = [int(k) for k in nb[:, y, x] if k >= 0 and k != ink_]
            k = max(sorted(set(v)), key=v.count) if v else ink_
            E.img[y, x, :3] = k >> 16, k >> 8 & 255, k & 255


def no_lumps(E, far=2):
    """Ink with nothing of the thing within `far` texels of it goes: what is left where a thin band turns edge on."""
    rgb = [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]
    on = E.img[..., 3] > 0
    dark = on & (E.img[..., :3] == rgb).all(-1)
    near = on & ~dark
    for dy in range(-far, far + 1):
        for dx in range(-far, far + 1):
            if dx * dx + dy * dy <= far * far + 1:
                near |= ink.beside(on & ~dark, dy, dx, False)
    gone = dark & ~near
    E.img[gone], E.nrm[gone], E.glow[gone] = 0, 0, False


# ---- set texel by texel
OUT_ = look.OUT
FLAT = (128, 128, 255, 255)


def alight(rows):
    """The glass about a light is lit by it: from afar a lens shines as wide as it is, and no longer as a pin's head."""
    at = lambda i, j: rows[j][i] if 0 <= j < len(rows) and 0 <= i < len(rows[j]) else '.'
    return tuple(''.join('m' if c in 'kg' and any(at(i + a, j + b) in 'Ll' for a in (-1, 0, 1) for b in (-1, 0, 1)) else c for i, c in enumerate(r)) for j, r in enumerate(rows))


def laid(E, at, rows, legend, lit='Llm', on=None):
    """Rows of letters, the letter at (`at[0]`, `at[1]`) of them on texel `at[2]`: (column, row, texel). Letters in `lit` glow; `#` is ink; a dot or a space leaves what is there."""
    rows = alight(rows)
    i0, j0, (x, y) = at
    x0, y0 = int(math.floor(x)) - i0, int(math.floor(y)) - j0
    H, W = E.img.shape[:2]
    free = np.ones((H, W), bool)
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            x, y = x0 + i, y0 + j
            if c in '. ' or not (0 <= y < H and 0 <= x < W) or on is not None and not on[y, x]:
                continue
            was = E.img[y, x, 3] > 0
            E.put(x, y, OUT_ if c == '#' else legend[c], free)
            E.glow[y, x] = c in lit
            if c == '#' or not was or not E.nrm[y, x, 3]:
                E.nrm[y, x] = FLAT
    return x0, y0


def only_with(E, *parts):
    """Leaves what was set and, of what was traced, these parts with the ink round them."""
    keep = where_is(E, *parts) & E.frame.hit
    near = keep.copy()
    for dy in range(-2, 3):
        for dx in range(-2, 3):
            if dx * dx + dy * dy < 4.5:
                near |= ink.beside(keep, dy, dx, False)
    dark = (E.img[..., :3] == [int(OUT_[i:i + 2], 16) for i in (1, 3, 5)]).all(-1)
    gone = ~E.set & ~keep & ~(near & dark)
    E.img[gone], E.nrm[gone], E.glow[gone] = 0, 0, False


# ---- a lens
# the rim lit from the top left (a b c d), the glass dark (k, g where it is seen into), the light L l m
LENS = {
    (5, 5): ('.aaa.', 'akkkc', 'akLlc', 'aklmc', '.ccc.'),
    (4, 5): ('.aa.', 'akkc', 'akLc', 'aklc', '.cc.'),
    (3, 5): ('aa.', 'akc', 'aLc', 'alc', '.cc'),
    (2, 5): ('a.', 'aL', 'al', 'am', 'a.'),
    (5, 4): ('.aaa.', 'akLlc', 'aklmc', '.ccc.'),
    (5, 3): ('.aaa.', 'akLlc', '.ccc.'),
    (5, 2): ('aaLlc', '.cccc'),
    (4, 4): ('.aa.', 'aLlc', 'almc', '.cc.'),
    (4, 3): ('.aa.', 'aLlc', '.cc.'),
    (4, 2): ('aaLl', '.ccc'),
    (3, 4): ('aa.', 'aLc', 'alc', '.cc'),
    (3, 3): ('aa.', 'aLc', '.cc'),
}
GLASS = {'a': M5, 'b': M4, 'c': M3, 'd': M2, 'k': G0, 'g': G2, 'L': G7, 'l': G6, 'm': G5}


def middle(at, rows):
    """`at` for `laid`, of rows whose middle is to be on a texel."""
    w = max(len(r) for r in rows)
    x0, y0 = int(math.floor(at[0] - (w - 1) / 2 + .001)), int(math.floor(at[1] - (len(rows) - 1) / 2 + .001))
    return 0, 0, (x0, y0)


def across(E, bone, n, r):
    """How wide and how high, in texels, a disc of radius `r` facing `n` is seen."""
    v = exact.by(np.array(E.s.b.seg[bone].m), np.array(unit(n)))
    x, y = float(exact.by(v, np.array(sdf.RIGHT))), float(exact.by(v, np.array(sdf.DOWN)))
    k = 2 * r * 3.4641
    return k * math.sqrt(max(1 - x * x, 0)), k * math.sqrt(max(1 - y * y, 0))


def disc(w, h):
    """A lens of any size past the table's: a rim one texel wide, the light a little right of and under its middle."""
    on = [[exact.sq((i - (w - 1) / 2) / (w / 2)) + exact.sq((j - (h - 1) / 2) / (h / 2)) <= 1.0 for i in range(w)] for j in range(h)]
    at = lambda i, j: 0 <= i < w and 0 <= j < h and on[j][i]
    rows = [['.' if not on[j][i] else 'k' if all(at(i + a, j + b) for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))) else 'a' if (i - (w - 1) / 2) / w + (j - (h - 1) / 2) / h < .02 else 'c' for i in range(w)] for j in range(h)]
    for i, j, c in ((w // 2 - 1, h // 2, 'L'), (w // 2, h // 2, 'l'), (w // 2 - 1, h // 2 + 1, 'l'), (w // 2, h // 2 + 1, 'm')):
        if at(i, j) and rows[j][i] == 'k':
            rows[j][i] = c
    return tuple(''.join(r) for r in rows)


def hole(w, h):
    """The mouth of a horn of any size: a rim, dark in it, the far side of the bell catching the light."""
    rows = [list(r) for r in disc(w, h)]
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            if c in 'kLlm':
                r[i] = 'e' if (i - (w - 1) / 2) / w + (j - (h - 1) / 2) / h > .12 else 'k'
    return tuple(''.join(r) for r in rows)


def lens(E, bone, c, n, r, least=2, most=5, legend=GLASS):
    """The lens whose rim's middle is at `c`, facing `n`, as wide as it is turned to be seen."""
    if E.seen(bone, n) < .10:
        return
    w, h = (min(max(int(v + .5), least), most) for v in across(E, bone, n, r))
    rows = LENS.get((w, h)) or (disc(w, h) if w > 5 or h > 5 else None)
    if rows:
        laid(E, middle(E.texel(bone, c), rows), rows, legend)


def stamp(E, bone, p, n, rows, legend=GLASS, least=.30, slack=.6, on=None):
    """Rows of letters with their middle on a place, where it faces the viewer and nothing stands before it."""
    if E.seen(bone, n) >= least and sees(E, bone, p, slack):
        laid(E, middle(E.texel(bone, p), rows), rows, legend, on=on)


# ---- pipes
def curve(points, n=8):
    """A smooth way through points, `n` steps between two."""
    P = np.array([points[0], *points, points[-1]], float)
    out = []
    for i in range(1, len(P) - 2):
        a, b, c, d = P[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * exact.cube(t)))
    return [tuple(float(v) for v in p) for p in out] + [tuple(float(v) for v in P[-1])]


def along(way, k):
    """The place `k` of the way (0 to 1) down a run of points, and which way it goes there."""
    P = np.array(way)
    d = np.concatenate([[0], exact.running(ln(np.diff(P, axis=0)))])
    s = k * d[-1]
    i = min(int(np.searchsorted(d, s, 'right')) - 1, len(P) - 2)
    u = (P[i + 1] - P[i]) / max(d[i + 1] - d[i], 1e-9)
    return tuple(float(v) for v in P[i] + u * (s - d[i])), unit(tuple(float(v) for v in u))


def collar_(way, k, r, half):
    """A ring about a pipe, `k` of the way down it."""
    c, u = along(way, k)
    return sdf.cylinder(plus(c, times(u, -half)), plus(c, times(u, half)), r, .03), c
