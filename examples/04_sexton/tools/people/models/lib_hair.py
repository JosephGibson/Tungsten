"""What the later heads of hair and the beards share: a line that something hangs along, bent by a bow and laid beside them when they lie
down, and the light on what is put down texel by texel."""
import exact
from hairs import *


def laid(self):
    """Whether they lie on their back."""
    return abs(self.b.pose.lean) > 1


class Line:
    """A smooth line through places in the world, each with its way out from the body. `at(p)`: how far down the line a point's nearest
    place is, how far the point is to its side, out from the body, and past an end."""

    def __init__(self, places, outs, per=4):
        P, O = np.array(places, float), np.array(outs, float)
        E = np.concatenate([[2 * P[0] - P[1]], P, [2 * P[-1] - P[-2]]])
        t = np.linspace(0, len(P) - 1, (len(P) - 1) * per + 1)
        i = np.minimum(t.astype(int), len(P) - 2)
        f = (t - i)[:, None]
        a, b, c, d = E[i], E[i + 1], E[i + 2], E[i + 3]
        self.P = .5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * exact.sq(f) + (3 * b - a - 3 * c + d) * exact.cube(f))
        T = np.gradient(self.P, axis=0)
        self.T = T / ln(T)[:, None]
        o = O[i] * (1 - f) + O[i + 1] * f
        o = o - exact.total(o * self.T, -1)[:, None] * self.T
        self.N = o / ln(o)[:, None]
        self.B = np.cross(self.N, self.T)
        self.s = np.concatenate([[0], exact.running(ln(np.diff(self.P, axis=0)))])
        self.long = float(self.s[-1])
        self.last = (None, None)

    def at(self, p):
        if self.last[0] is p:
            return self.last[1]
        best = None
        for j in range(len(self.P) - 1):
            a, v = self.P[j], self.P[j + 1] - self.P[j]
            w = p - a
            t = clamp((exact.by(w, v)) / (exact.by(v, v)))
            e = w - t[..., None] * v
            d = exact.total(e * e, -1)
            best = (d, t, np.full(d.shape, j)) if best is None else tuple(np.where(d < best[0], x, y) for x, y in zip((d, t, j), best))
        _, t, j = best
        j = j.astype(int)
        t = t[..., None]
        e = p - self.P[j] - t * (self.P[j + 1] - self.P[j])
        B, N, T = (m[j] * (1 - t) + m[j + 1] * t for m in (self.B, self.N, self.T))
        out = self.s[j] + t[..., 0] * (self.s[j + 1] - self.s[j]), exact.total(e * B, -1), exact.total(e * N, -1), exact.total(e * T, -1)
        self.last = (p, out)
        return out

    def place(self, s, side=0.0, out=0.0):
        """The world point `s` down it."""
        k = [exact.interp(s, self.s, m[:, i]) for m in (self.P, self.B, self.N) for i in range(3)]
        return tuple(float(k[i] + side * k[3 + i] + out * k[6 + i]) for i in range(3))

    def bound(self, more):
        """(middle, radius) of what holds it."""
        c = (self.P.min(0) + self.P.max(0)) / 2
        return c, float(ln(self.P - c).max() + more)


def hung(self, layer, name, fn, line, more, mat='strand', group=None, blend=0.0):
    """A part along a line in the world: what it measures is what its marks are laid by."""
    c, r = line.bound(more)
    self.add(layer, name, 'chest', fn, mat, None, group, blend, free=True)
    self.parts[-1].bound = (tuple(float(v) for v in c), r)
    FIELD[self.parts[-1].name] = {k: (lambda q, i=i: line.at(q)[i]) for i, k in enumerate(('s', 'side', 'out'))}
    return self.parts[-1].name


def lying_on(self, layer, name, line, wide, more=.6, thick=.8, group=None, blend=0.0, mat='strand'):
    """A lock along a line on the head: `wide(how far down it, 0 to 1)` is half its width, and it stands off by `thick` of that."""
    c, r = line.bound(more)
    L = line

    def fn(q):
        s, side, out, past = L.at(q)
        w = wide(np.clip(s / L.long, 0, 1))
        return (np.sqrt(exact.sq(side) + exact.sq(out / thick) + exact.sq(past)) - w) * .8
    self.add(layer, name, 'head', fn, mat, (tuple(float(v) for v in c), r), group, blend)
    FIELD[self.parts[-1].name] = {k: (lambda q, i=i: L.at(q)[i]) for i, k in enumerate(('s', 'side', 'out'))}


# ---- what lies on a man's jaw
JAW = S.bone_of('man')


def far(q):
    """How far round from the chin, 0 at the middle of the face to 1.2 before the ear."""
    return exact.angle(np.abs(q[..., 0]), q[..., 1] + .4)


def cheek(a):
    """A beard's upper edge: from before the ear down the cheek, in at the mouth's corner, and over the lip."""
    return exact.interp(a, [0, .10, .30, .42, .56, .74, .90, 1.04, 1.14, 1.25], [36.80, 36.86, 36.72, 36.30, 36.12, 36.35, 36.85, 37.55, 38.3, 38.9])


def mouth(q):
    """Under 0 in the opening it leaves for the mouth."""
    return exact.hypot(q[..., 0] / .90, (q[..., 2] - 36.05) / .50) - 1


def day(P, wrap=.45):
    """How lit each texel is as it stands, 0 to 1: for what hangs clear, whose own shape takes the light."""
    d = np.clip((exact.by(P.frame.normal, np.array(P.key)) + wrap) / (1 + wrap), 0, 1)
    return d * (.62 + .38 * P.frame.shadow) * (.6 + .4 * P.frame.occlusion)


def clear(on, c):
    """1 where a lock is wide enough to be drawn lock by lock, 0 where it is seen edge on and would only flicker."""
    v = np.where(on, c, 1e6)
    step = [np.minimum(np.abs(v - ink.beside(v, dy, dx, 1e6)), np.abs(v - ink.beside(v, -dy, -dx, 1e6))) for dy, dx in ((0, 1), (1, 0))]
    return ramp(exact.hypot(*[np.where(q < 50, q, 0) for q in step]), .52, .36)


def combed(P, parts, c, wide=WIDE, base=.5, span=3.2, gloss=.0, rough=1.0, ring=None, bone='head'):
    """Straight, heavy hair: `strands`, whose locks run together by twos where they are too narrow to draw, up to the crown they fall
    from; and where it is lit a broken ring of light, at `ring(point, lock)`: (how high, how deep, how strong)."""
    on = P.on(*parts)
    if not on.any():
        return on
    r_ = np.where(on[..., None], P.r, 1.0)
    out = np.stack([r_[..., 0], r_[..., 1] + .35, np.full(on.shape, .5)], -1)
    t = ramp(-r_[..., 2], -37.4, -35.6)[..., None]
    n = S.form_normal(r_) * (1 - t) + out / ln(out)[..., None] * t
    L = P.light_on(bone, n)
    v = c(P.r)
    s, left = base + span * exact.raised(L, .9), np.ones(on.shape)
    for many in (1, 2, 4):
        g, k = locks(v, wide * many)
        f = np.minimum(left, clear(on, v / (wide * many)))
        left = left - f
        deep = np.clip(1.75 * hash_(np.round(v / (wide * many)) * many, 11.0) - .15, 0, 1.45)
        s += (np.where(g > .80, .30 + .75 * hash_(k * many, 13.0), 0) - np.where(g < .42 / exact.raised(many, .6), deep, 0) + (hash_(k * many, 7.0) - .5) * 1.0) * f * rough
        s += np.where((L > .80) & (g > .35), gloss, 0) * f
        if ring is not None:
            z, w, much = ring(P.r, k * many)
            s += much * exact.exp(-exact.sq(exact.sq((P.z - z) / w))) * (g > .30) * ramp(L, .50, .80) * f
    P.place[on] = s[on]
    return on


def texel_of(E, p):
    """Where a place in the world falls in a finished picture."""
    x, y = screen(p)
    return (x + E.anchor[0]) * TEX - E.x0, (y + E.anchor[1]) * TEX - E.y0


def stood(E):
    """What was put down off the piece itself takes the light of the face under it, not a light of its own."""
    on = (E.img[..., 3] > 0) & (E.nrm[..., 3] == 0)
    if on.any():
        v = np.floor((E.frame.view_normal() + 1) * 127.5 + .5).clip(0, 255).astype(np.uint8)
        E.nrm[on, :3] = np.where(E.frame.hit[..., None], v, (128, 128, 255))[on]
        E.nrm[on, 3] = 255


def tidy(E, most=8):
    """No crumb of it apart from the rest, and no texel unlike all round it."""
    out = [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]
    off = marks.swept_clean(E.img, most)
    E.img[off], E.nrm[off], E.glow[off] = 0, 0, False
    for _ in range(3):
        a = E.img
        on = a[..., 3] > 0
        c = np.where(on, (a[..., 0].astype(int) << 16) | (a[..., 1].astype(int) << 8) | a[..., 2], -1)
        black = c == (out[0] << 16 | out[1] << 8 | out[2])
        near = np.stack([ink.beside(c, dy, dx, -1) for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx])
        lone = on & ~black & ~(near == c).any(0) & ~E.set
        if not lone.any():
            break
        for y, x in np.argwhere(lone):
            v = [n for n in near[:, y, x].tolist() if n >= 0 and n != (out[0] << 16 | out[1] << 8 | out[2])]
            n = max(set(v), key=lambda q: (v.count(q), -q)) if v else out[0] << 16 | out[1] << 8 | out[2]
            a[y, x, :3] = n >> 16, n >> 8 & 255, n & 255
    lab, n = marks.pieces_of(E.img[..., 3] > 0)                 # and no line round nothing
    hair = np.bincount(lab[(E.img[..., 3] > 0) & (E.img[..., :3] != out).any(-1)], minlength=len(n))
    off = (lab > 0) & (hair[lab] == 0)
    E.img[off], E.nrm[off], E.glow[off] = 0, 0, False


RGB = lambda h: [int(h[i:i + 2], 16) for i in (1, 3, 5)]


def bare(E, over=2, under=1, where=None):
    """Takes its ink off the face: the line it throws on the skin goes, and where it ends there it has a step of its own instead, `over` where
    it ends upward and `under` where it ends downward, so that what lies close is no mask. Round the head and over the neck the ink stays.
    `where(rest point)`: only there."""
    fr = E.frame
    of = lambda *k: fr.hit & np.isin(fr.part, [i for i, n in enumerate(fr.names) if n.split('#')[0] in k])
    face, else_ = of('u skull'), of('k trunk', 'k neck') | ~fr.hit
    by = lambda m, *ways: np.any([ink.beside(m, dy, dx, False) for dy, dx in ways], 0)
    four = ((0, 1), (1, 0), (0, -1), (-1, 0))
    line = fr.hit & (E.img[..., 3] > 0) & (E.img[..., :3] == RGB(look.OUT)).all(-1) & ~E.set
    if where is not None:
        line &= where(np.where(fr.hit[..., None], fr.rest, 0.0))
    E.img[line & face], E.nrm[line & face], E.glow[line & face] = 0, 0, False
    own = line & ~face & ~else_ & by(face, *four, (1, 1), (1, -1), (-1, 1), (-1, -1)) & ~by(else_, *four)
    down = own & by(face, (1, 0)) & ~by(face, (-1, 0))
    E.img[own & ~down, :3], E.img[down, :3] = RGB(STRAND[over]), RGB(STRAND[under])


def shut_(E):
    """The brows, and their light."""
    brows(E)
    stood(E)
