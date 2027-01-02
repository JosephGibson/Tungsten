"""What the gear hung on a chest shares: places on this body in its own terms, how far out a padded field is, a hose along points, and no texel left alone."""
from cut import *
import exact
import look


def own_(self, p):
    """Posed points in this chest's own rest: its joints and its bust as they are, not the lean man's."""
    return self.b.seg['chest'].back(p)


def posed_(self, v):
    s = self.b.seg['chest']
    return exact.by(np.asarray(v, float), np.array(s.m).T) + np.array(s.b)


def lean_(self, pts):
    """Rest places as every piece names them, on the lean man, to where this body has them, posed."""
    s = self.b.seg['chest']
    return exact.by(np.asarray(widen('chest', np.asarray(pts, float)), float), np.array(s.m).T) + np.array(s.b)


def ahead(self, f, x, z, back=False, far=8):
    """How far ahead (or behind) a posed field's surface is at (x, z) of the chest's own rest."""
    y = np.linspace(far, -1, 451) * (-1 if back else 1)
    s = self.b.seg['chest']
    d = f(exact.by(np.stack([np.full(451, float(x)), y, np.full(451, float(z))], -1), np.array(s.m).T) + np.array(s.b))
    return float(y[int(np.argmax(d <= 0))])


def beneath(self, p):
    """What is laid over both shoulders lies on: whichever is nearer of the ribs with their shoulders and the trunk, and no hollow between."""
    d = smin(self.shoulders(self.q('chest', p)), self.trunk(p), .3)
    if BUST:
        v = own_(self, p)
        d = smin(d, sdf.ellipsoid((0, BUST[1] - .15, BUST[2] - .1), (BUST[0] + BUST[3] * .92, BUST[3] * 1.02, BUST[3] * 1.15))(v), .8)
    return d


def its_collar(q):
    """The clothes' own collar, which stands inside whatever is worn over them."""
    r = exact.hypot(q[..., 0], q[..., 1] + .35)
    return np.maximum(np.maximum(np.abs(r - 2.2) - .3, 32.8 - q[..., 2]), q[..., 2] - 34.9 + .95 * ramp(q[..., 1], .6, 2.0)) * .85


def own_texel(E, c):
    """The texel a place of the chest's own rest falls in."""
    x, y = screen(E.s.b.seg['chest'](c))
    return (x + E.anchor[0]) * TEX - E.x0, (y + E.anchor[1]) * TEX - E.y0


def texel_(E, P):
    """The texels posed points fall in, and whether each is seen: what was traced there is not nearer than `.6`."""
    P = np.atleast_2d(np.asarray(P, float))
    x, y = (P[:, 0] - P[:, 1]) / G, (P[:, 0] + P[:, 1]) / (2 * G) - P[:, 2]
    at = np.stack([(x + E.anchor[0]) * TEX - E.x0, (y + E.anchor[1]) * TEX - E.y0], -1)
    i = np.floor(at).astype(int)
    H, W = E.img.shape[:2]
    ok = (i[:, 0] >= 0) & (i[:, 1] >= 0) & (i[:, 0] < W) & (i[:, 1] < H)
    fr = E.frame
    for k in np.flatnonzero(ok):
        c, r = i[k]
        ok[k] = fr.hit[r, c] and exact.by(fr.point[r, c], np.array(sdf.TOWARD)) <= exact.by(P[k], np.array(sdf.TOWARD)) + .6
    return at, ok


def smooth(self, f):
    """A field's way out, for `FIELD`: the broad light of the smooth form a part is laid over."""
    e = np.eye(3) * .06
    return {n: (lambda p, i=i: (f(p + e[i]) - f(p - e[i])) / .12) for i, n in enumerate(('nx', 'ny', 'nz'))}


def broad(P, wrap=.45):
    n = np.stack([P.field('nx'), P.field('ny'), P.field('nz')], -1)
    n = n / np.maximum(ln(n), 1e-6)[..., None]
    return np.clip((exact.by(n, np.array(P.key)) + wrap) / (1 + wrap), 0, 1)


def spline_(points, n=10):
    w = np.array(points, float)
    ext = np.concatenate([[2 * w[0] - w[1]], w, [2 * w[-1] - w[-2]]])
    out = [w[0]]
    for i in range(len(w) - 1):
        a, b, c, d = ext[i:i + 4]
        for t in np.linspace(0, 1, n + 1)[1:]:
            out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * exact.cube(t)))
    return np.array(out)


def tube_(way, r):
    """A hose along points: points -> (how far off it, how far down it), and its length."""
    P = np.array(way, float)
    seg = P[1:] - P[:-1]
    ln_ = np.sqrt(exact.total(seg * seg, -1))
    at = np.concatenate([[0], exact.running(ln_)])

    def both_(p):
        best, u = np.full(len(p), 1e9), np.zeros(len(p))
        for a, s, l, s0 in zip(P[:-1], seg, ln_, at[:-1]):
            h = clamp(exact.by(p - a, s) / max(l * l, 1e-9))
            d = np.sqrt(exact.total(exact.sq(p - a - h[:, None] * s), -1))
            near = d < best
            best, u = np.where(near, d, best), np.where(near, s0 + h * l, u)
        return best - r, u
    return both_, at[-1]


def tidy(E, times_=6):
    """A texel unlike all eight round it takes their commonest colour, or is ink if they all are; what was set by hand stays."""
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


def without_(E, gone, far=2):
    """The picture without the texels `gone`, nor the ink that was only theirs; and what they covered the edge of has its own."""
    E.img[gone], E.nrm[gone], E.glow[gone] = 0, 0, False
    rgb = [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]
    on = E.img[..., 3] > 0
    dark = on & (E.img[..., :3] == rgb).all(-1)
    body = on & ~dark
    near = body.copy()
    for dy in range(-far, far + 1):
        for dx in range(-far, far + 1):
            if dx * dx + dy * dy <= far * far + 1:
                near |= ink.beside(body, dy, dx, False)
    E.img[dark & ~near], E.nrm[dark & ~near] = 0, 0
    ring = ~on & (ink.beside(body, 0, 1, False) | ink.beside(body, 1, 0, False) | ink.beside(body, 0, -1, False) | ink.beside(body, -1, 0, False))
    E.img[ring], E.nrm[ring] = (*rgb, 255), (128, 128, 255, 255)
