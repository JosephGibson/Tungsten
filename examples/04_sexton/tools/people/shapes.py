"""Free outlines cut from plate, discs, cables, studs, a chain with its cutters,
and two emblems that sit on any plate.
"""
import exact
from cut import *
from pieces import *

THINGS = {}                                              # a thing for a hand: what builds it, fn(w), an `At` (`arms.py`)


def poly(points):
    """Signed distance to a closed outline: f(u, v)."""
    P = [(float(a), float(b)) for a, b in points]

    def dist(u, v):
        best, inside = np.full(np.shape(u), np.inf), np.zeros(np.shape(u), bool)
        for (ax, ay), (bx, by) in zip(P, P[1:] + P[:1]):
            ex, ey, wx, wy = bx - ax, by - ay, u - ax, v - ay
            t = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey))
            best = np.minimum(best, exact.sq(wx - ex * t) + exact.sq(wy - ey * t))
            if ay != by:
                inside ^= ((ay > v) != (by > v)) & (u < ax + (v - ay) / (by - ay) * ex)
        d = np.sqrt(best)
        return np.where(inside, -d, d)
    return dist


def union(*fs):
    def dist(*q):
        best = fs[0](*q)
        for f in fs[1:]:
            best = np.minimum(best, f(*q))
        return best
    return dist


def mirrored(f):
    return lambda u, v: f(np.abs(u), v)


# an eagle with its wings raised, its one head turned, and a skull, each about
# (0, 0) and one unit from the middle to a side
EAGLE = union(
    mirrored(poly([(.08, .10), (.20, .36), (.44, .50), (.66, .82), (1.0, 1.06), (.99, .72), (.86, .66), (.88, .42), (.73, .36), (.72, .14), (.56, .08), (.52, -.12), (.32, -.12), (.14, -.26)])),
    mirrored(poly([(0, .44), (.17, .30), (.20, -.06), (.11, -.38), (0, -.46)])),
    poly([(-.11, .28), (.12, .28), (.11, .62), (.0, .78), (-.18, .75), (-.40, .56), (-.18, .54)]),
    mirrored(poly([(0, -.36), (.08, -.36), (.30, -.80), (.10, -.70), (0, -.86)])))
SKULL = mirrored(poly([(0, 1.02), (.50, .94), (.86, .60), (.92, .12), (.70, -.24), (.48, -.34), (.46, -.86), (0, -.94)]))
OUTLINES = {'eagle': EAGLE, 'skull': SKULL}


def emblem(kind, c, across, up, size_, thick):
    """(distance over the points `c` is written in, bound): a relief of it."""
    c, A = np.array(c, float), np.array(unit(across))
    n = np.array(unit(tuple(np.cross(A, np.array(up, float)))))
    U = np.cross(n, A)
    f = OUTLINES[kind]

    def dist(q):
        p = q - c
        return np.maximum(f((exact.by(p, A)) / size_, (exact.by(p, U)) / size_) * size_, np.abs(exact.by(p, n)) - thick) * .9
    return dist, (tuple(A), tuple(U))


def plate_of(points, half, bevel=0.0, near=None):
    """An outline cut from plate, `half` to either side of the middle, its
    edges cut by `bevel`; with `near`, the two sheets from there out."""
    f = points if callable(points) else poly(points)

    def dist(q):
        d, c = f(q[..., 0], q[..., 1]), np.abs(q[..., 2])
        z = c - half
        out = np.maximum(d, z)
        if near is not None:
            out = np.maximum(out, near - c)
        return np.maximum(out, (d + z + bevel) * .7071) if bevel else out
    return dist


def disc_of(at, r, c1, c0=0.0, sides=8):
    """A flat-sided wheel about an axis across: from `c0` out to `c1`, both sides."""
    N = [(math.cos(2 * math.pi * k / sides + math.pi / sides), math.sin(2 * math.pi * k / sides + math.pi / sides)) for k in range(sides)]

    def dist(q):
        a, b, c = q[..., 0] - at[0], q[..., 1] - at[1], np.abs(q[..., 2])
        d = np.maximum(c - c1, c0 - c)
        for x, y in N:
            d = np.maximum(d, a * x + b * y - r)
        return d
    return dist


def cable(points, r):
    P = [(np.array(p, float), np.array(q, float)) for p, q in zip(points, points[1:])]

    def dist(q):
        best = None
        for a, b in P:
            ab, w = b - a, q - a
            t = clamp((exact.by(w, ab)) / (exact.by(ab, ab)))
            d = ln(w - t[..., None] * ab)
            best = d if best is None else np.minimum(best, d)
        return best - r
    return dist


def studded(rings, r0, high, half, sides=8, turn=0.5):
    """Square pyramids standing off a drum along `a`: `rings` where, `sides`
    round it, every other ring turned by `turn` of a step."""
    step = 2 * math.pi / sides

    def dist(q):
        a, th, r = q[..., 0], exact.angle(q[..., 1], q[..., 2]), exact.hypot(q[..., 1], q[..., 2])
        best = None
        for i, at in enumerate(rings):
            t = th - turn * step * (i % 2)
            t = t - np.round(t / step) * step
            u, h = r * exact.sin(t), r * exact.cos(t) - r0
            w = half * (1 - clamp(h / high, 0, 1.2))
            d = np.maximum(np.maximum(np.maximum(np.abs(u), np.abs(a - at)) - w, h - high), -h - .4) * .62
            best = d if best is None else np.minimum(best, d)
        return best
    return dist


# a cutter on its link, in (along the chain, off it): a fin that leans the way it runs
CUTTER = poly([(-.05, -.12), (1.30, -.12), (1.46, .55), (1.42, 1.32), (.98, .98), (.55, .66), (.12, .44)])


class Bar:
    """A saw's guide bar, straight with a round nose, from `a0` to the nose's
    middle `a1`, `R` to an edge: (how far along its chain, how far off it)."""

    def __init__(self, a0, a1, R):
        self.a0, self.a1, self.R, self.L = a0, a1, R, a1 - a0
        self.long = 2 * self.L + math.pi * R

    def at(self, a, b):
        R, L = self.R, self.L
        phi, r = exact.angle(b, a - self.a1), exact.hypot(b, a - self.a1)
        on = a > self.a1
        s = np.where(on, L + R * (math.pi / 2 - phi), np.where(b > 0, a - self.a0, L + math.pi * R + self.a1 - a))
        return s, np.where(on, r - R, np.abs(b) - R)

    def flat(self, a, b):
        return np.maximum(self.at(a, b)[1], self.a0 - a)


class Arc:
    """An axe bit's guide bar: a slice of a wheel about `c`, `R` to its edge,
    `wide` to either side of straight up (radians)."""

    def __init__(self, c, R, wide, inner=1.4):
        self.c, self.R, self.wide, self.inner = c, R, wide, inner

    def at(self, a, b):
        th, r = exact.angle(a - self.c[0], b - self.c[1]), exact.hypot(a - self.c[0], b - self.c[1])
        return self.R * (th + self.wide), np.maximum(r - self.R, self.R * (np.abs(th) - self.wide - .04))


def chain_of(bar, half=.46, deep=(-.12, .42)):
    """The links: a band about the bar's edge."""
    def dist(q):
        s, d = bar.at(q[..., 0], q[..., 1])
        lim = bar.a0 + .1 - q[..., 0] if isinstance(bar, Bar) else -1.0
        return np.maximum(np.maximum(np.maximum(d - deep[1], deep[0] - d), np.abs(q[..., 2]) - half), lim) * .9
    return dist


def cutters_of(bar, pitch=2.05, size_=1.0, half=.32, back=False):
    """The teeth, each a hook leaning the way the chain runs."""
    def dist(q):
        s, d = bar.at(q[..., 0], q[..., 1])
        u = np.mod(-s if back else s, pitch)
        e = np.minimum(CUTTER(u / size_, (d - .42) / size_), CUTTER((u - pitch) / size_, (d - .42) / size_)) * size_
        lim = bar.a0 + .5 - q[..., 0] if isinstance(bar, Bar) else -1.0
        return np.maximum(np.maximum(e, np.abs(q[..., 2]) - half), lim) * .62
    return dist


def sparks(w, p, q, beat, seed, kinks=5, wide=.7, r=.17, mat='bolt', name='w_arc'):
    """A crooked line of lightning from `p` to `q`, another every beat."""
    rnd = exact.chance(1000 * seed + beat)
    p, q = np.array(p, float), np.array(q, float)
    d = q - p
    n = np.array((-d[1], d[0], 0.0)) / max(float(exact.hypot(d[0], d[1])), 1e-6)
    pts = [p] + [p + d * ((k + rnd(-.25, .25)) / kinks) + n * rnd(-1, 1) * wide + np.array((0, 0, rnd(-.3, .3))) for k in range(1, kinks)] + [q]
    w.tube(name, [tuple(v) for v in pts], r, mat)
