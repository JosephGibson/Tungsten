"""Turns and rigid moves in three dimensions, as rows of plain numbers: how a
bone goes from rest to where a pose has it.

`turn_u`, `turn_v` and `turn_z` turn about a person's right, ahead and up;
`between` and `framed` take one direction, or a direction and the side it
shows, to another; `lay` gives a box its rows; and a `Rigid` is a turn and a
shift, which takes points there (`r(p)`), many points back (`r.back(P)`) and
another move before it (`a.after(b)`). `sexton.py` has the same sums for its
own model; the people keep theirs, so that a change there draws nothing here
again.
"""
import math

import numpy as np
from toolkit.vec import cross, inner, minus, plus, size, times, unit

IDENT = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))


def apply(m, v):
    return (inner(m[0], v), inner(m[1], v), inner(m[2], v))


def compose(a, b):
    """The turn `a` after `b`."""
    columns = tuple(zip(*b))
    return tuple(tuple(inner(row, column) for column in columns) for row in a)


def turn_u(angle):
    """About their right, positive taking ahead up."""
    c, s = math.cos(angle), math.sin(angle)
    return ((1.0, 0.0, 0.0), (0.0, c, -s), (0.0, s, c))


def turn_v(angle):
    """About ahead, positive taking their right side down."""
    c, s = math.cos(angle), math.sin(angle)
    return ((c, 0.0, s), (0.0, 1.0, 0.0), (-s, 0.0, c))


def turn_z(angle):
    """About their axis, positive taking ahead to their right."""
    c, s = math.cos(angle), math.sin(angle)
    return ((c, s, 0.0), (-s, c, 0.0), (0.0, 0.0, 1.0))


def between(a, b):
    """The least turn taking direction `a` to direction `b`."""
    a, b = unit(a), unit(b)
    k = cross(a, b)
    s, c = size(k), inner(a, b)
    if s < 1e-12:
        return IDENT
    k = times(k, 1.0 / s)
    m = ((0.0, -k[2], k[1]), (k[2], 0.0, -k[0]), (-k[1], k[0], 0.0))
    mm = compose(m, m)
    return tuple(tuple(IDENT[i][j] + s * m[i][j] + (1.0 - c) * mm[i][j] for j in range(3)) for i in range(3))


def framed(a, x, b, y):
    """The turn taking direction `a` to `b` and the plane of `a` and `x` to
    that of `b` and `y`."""
    def basis(d, w):
        d = unit(d)
        w = unit(minus(w, times(d, inner(w, d))))
        return (d, w, cross(d, w))
    p, q = basis(a, x), basis(b, y)
    return tuple(tuple(q[0][i] * p[0][j] + q[1][i] * p[1][j] + q[2][i] * p[2][j] for j in range(3))
                 for i in range(3))


def lay(axis, side):
    """A box's rows: `side` squared to `axis`, the third, `axis`."""
    ax = unit(axis)
    s = unit(minus(side, times(ax, inner(side, ax))))
    return (s, cross(ax, s), ax)


class Rigid:
    """x to m x + b: a turn `m`, its rows, and a shift `b`."""

    def __init__(self, m=IDENT, b=(0.0, 0.0, 0.0)):
        self.m, self.b = m, b

    def __call__(self, x):
        return plus(apply(self.m, x), self.b)

    def after(self, inner_):
        """This after `inner_`."""
        return Rigid(compose(self.m, inner_.m), self(inner_.b))

    def back(self, p):
        """Points (N, 3) taken back through it."""
        m, b = self.m, self.b
        d0, d1, d2 = p[:, 0] - b[0], p[:, 1] - b[1], p[:, 2] - b[2]
        return np.stack([m[0][k] * d0 + m[1][k] * d1 + m[2][k] * d2 for k in range(3)], -1)


def about(pivot, m):
    """The turn `m` about `pivot`."""
    return Rigid(m, minus(pivot, apply(m, pivot)))


def shift(v):
    return Rigid(IDENT, v)
