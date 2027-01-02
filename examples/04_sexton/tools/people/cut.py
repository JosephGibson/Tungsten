"""Cut shapes: what is iron or fired clay is cut from flat planes, never turned.
"""
import exact
from solid import *


def hull(c, planes, side=0, grow=0.0):
    """A solid cut from flat planes: each (its normal, how far out from `c`).
    `side` 0 repeats to the left what is on the right of `c`; 1 or -1 builds it
    on that side alone, x counted outward (`c` is then the right one's)."""
    c = np.array((c[0] * (side or 1), c[1], c[2]), float)
    P = [(np.array(unit(n)), float(d)) for n, d in planes]

    def dist(p):
        q = p - c
        x = np.abs(q[..., 0]) if side == 0 else q[..., 0] * side
        best = None
        for n, d in P:
            v = x * n[0] + q[..., 1] * n[1] + q[..., 2] * n[2] - d - grow
            best = v if best is None else np.maximum(best, v)
        return best
    return dist


def both(*fs):
    """What all of them hold."""
    def dist(p):
        best = fs[0](p)
        for f in fs[1:]:
            best = np.maximum(best, f(p))
        return best
    return dist


def section(a, b, flat, corner):
    """Eight sides about an axis: `flat` from it to a face, `corner` to a cut one."""
    a, b = np.abs(a), np.abs(b)
    return np.maximum(np.maximum(a, b) - flat, (a + b) * .7071 - corner)


def beam(p0, p1, w0, w1=None, up=(1., 0., 0.), cut_=1.22, ratio=1.0, ends=0.0):
    """A square bar from `p0` to `p1`, its corners cut: `w0` and `w1` from its
    axis to a face at either end, `ratio` its other side to that one."""
    w1 = w0 if w1 is None else w1
    p0, ab = np.array(p0, float), np.array(minus(p1, p0), float)
    n = float(np.sqrt(exact.total(ab * ab)))
    d = ab / n
    a = np.array(unit(minus(up, times(tuple(d), inner(up, tuple(d))))))
    b = np.cross(d, a)

    def dist(p):
        q = p - p0
        t = exact.by(q, d)
        w = w0 + (w1 - w0) * clamp(t / n)
        return np.maximum(section(exact.by(q, a), (exact.by(q, b)) / ratio, w, w * cut_), np.maximum(-ends - t, t - n - ends)) * .95
    return dist


def slab(c, n, half, thick, rise, up=Z, cut_=0.0, low=None):
    """A flat plate about `c`, facing `n`: `half` to either side, `rise` up and
    `low` down, its lower corners cut by `cut_`."""
    n = np.array(unit(n))
    u = np.array(unit(minus(up, times(tuple(n), inner(up, tuple(n))))))
    s = np.cross(u, n)
    c, low = np.array(c, float), rise if low is None else low

    def dist(p):
        q = p - c
        a, b, t = np.abs(exact.by(q, s)), exact.by(q, u), np.abs(exact.by(q, n))
        d = np.maximum(np.maximum(a - half, t - thick), np.maximum(b - rise, -low - b))
        return np.maximum(d, (a - b - half - low + cut_) * .7071) if cut_ else d
    return dist


def blend(f, g, t=.5):
    """A solid part of the way from `f` to `g`."""
    return lambda *q: f(*q) * (1 - t) + g(*q) * t
