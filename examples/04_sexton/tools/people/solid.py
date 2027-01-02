"""A person as parts on bones, each part with the layer it belongs to, and one
layer traced over what lies beneath it.
"""
import exact
import numpy as np
from rigging import *
from toolkit import ink, sdf

SIZE, ANCHOR = (64, 80), (32, 66)
N = SIZE[0] * 3, SIZE[1] * 3
TEX = 3 if SCALE == 1 else 3 * SCALE                  # texels a px of the model: the giant is drawn larger, his texels as everyone's
ROOMY = (184, 156), (92, 104)                         # a halberd at full stretch: more room than a body's frame gives


def cornered(centre, half, round_=0.0, rows=sdf.AXES):
    """A box that keeps its corners, whatever radius it is given."""
    return sdf.box(centre, half, min(round_, .06), rows)


def ln(v):
    return np.sqrt(exact.total(v * v, -1))


def clamp(a, lo=0.0, hi=1.0):
    return np.minimum(np.maximum(a, lo), hi)


def ramp(x, a, b):
    """0 at `a`, 1 at `b`, eased."""
    t = clamp((x - a) / (b - a))
    return t * t * (3 - 2 * t)


def smin(a, b, k):
    h = clamp(0.5 + 0.5 * (b - a) / k)
    return b * (1 - h) + a * h - k * h * (1 - h)


class Part:
    def __init__(self, layer, name, dist, mat, group, blend, bound, rest):
        self.__dict__.update(layer=layer, name=name, dist=dist, mat=mat, group=group, blend=blend, bound=bound, rest=rest, emblem=None)


class Solid:
    """Parts collected on a solved skeleton."""

    def __init__(self, bones):
        self.b, self.parts, self.n = bones, [], 0
        self.room = SIZE, ANCHOR
        self.cache = (None, {})

    def q(self, bone, p):
        """The points taken back to rest by a bone; the last points asked of
        every bone are kept, as many parts ask the same."""
        if self.cache[0] is not p:
            self.cache = (p, {})
        got = self.cache[1].get(bone)
        if got is None:
            got = self.cache[1][bone] = narrow(bone, self.b.seg[bone].back(p))
        return got

    def add(self, layer, name, bone, fn, mat, bound=None, group=None, blend=0.0, free=False):
        """`fn` takes rest points of `bone` (or, `free`, the posed points) to
        distances; `bound` is (rest point, radius) on that bone."""
        seg = self.b.seg[bone]
        if bound is not None:
            bound = (self.b.at(bone, bound[0]), bound[1] if LEAN else bound[1] * KMAX * 1.06 + .3)
        self.n += 1
        if LEAN:
            dist, rest = fn if free else (lambda p: fn(self.q(bone, p))), seg.back
        else:                                                      # a distance of the lean man's is less than the true one by no more than this
            k = KFREE if free else KMIN.get(bone, 1.0)
            dist, rest = (lambda p: fn(p) * k) if free else (lambda p: fn(self.q(bone, p)) * k), lambda p: narrow(bone, seg.back(p))
        self.parts.append(Part(layer, f'{name}#{self.n}', dist, mat, group, blend, bound, rest))

    def bears(self, kind, c, across, up, k, outline, one_side=False):
        """The last part is an emblem: what its marks are laid by (`marks.emblem_marks`)."""
        self.parts[-1].emblem = kind, np.array(c, float), np.array(across), np.array(up), k, outline, one_side

    def model(self, layers):
        m = sdf.Model()
        for part in self.parts:
            if part.layer in layers:
                m.add(part.name, part.dist, part.mat, part.group and f'{part.layer}:{part.group}', part.blend, part.bound, part.rest)
        return m

    def window(self, layers, grow=2.0):
        """The texels any part of `layers` can reach: the rays worth a march."""
        (w, h), anchor = self.room
        w, h = round(w * TEX), round(h * TEX)
        yy, xx = np.mgrid[0:h, 0:w]
        sx, sy = (xx + .5) / TEX - anchor[0], (yy + .5) / TEX - anchor[1]
        out = np.zeros((h, w), bool)
        for part in self.parts:
            if part.layer not in layers:
                continue
            if part.bound is None:
                return np.ones((h, w), bool)
            c = screen(part.bound[0])
            out |= exact.hypot(sx - c[0], sy - c[1]) < part.bound[1] * 1.1547 + grow
        return out
