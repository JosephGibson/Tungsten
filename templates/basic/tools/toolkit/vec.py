"""Vectors, angles and powers that keep the numpy tools' determinism rule:
sums of 3-vectors as tuples, and sines, bearings and fractional powers from
elementwise float64 arithmetic alone, which rounds the same everywhere.

Use it to place and turn a model's parts for `sdf`: `plus`, `minus`,
`times`, `inner`, `cross`, `size`, `unit` and `mix` take a vector's parts as
Python numbers or arrays (`size` and `unit` numbers alone); `wave` is a
sine, `bearing` an angle from its two sides, `heading` that angle's cosine
and sine, `turns` a whole number of times it, and `power` a power in
sixteenths, for a pattern round a barrel or a cloak. `math`'s own do for a
number known before anything is drawn.
"""
import math

import numpy as np

HALF_PI = math.pi / 2
_ATAN = (0.9999993329, -0.3332985605, 0.1994653599, -0.1390853351, 0.0964200441, -0.0559098861, 0.0218612288,
         -0.0040540580)


def plus(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def minus(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def times(a, k):
    return (a[0] * k, a[1] * k, a[2] * k)


def inner(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def size(a):
    return math.sqrt(inner(a, a))


def unit(a):
    """`a` at length 1."""
    long = size(a)
    return (a[0] / long, a[1] / long, a[2] / long)


def mix(a, b, t):
    """The point `t` of the way from `a` to `b`."""
    return plus(a, times(minus(b, a), t))


def wave(x):
    """The sine of each of `x`, radians: its turn folded to within a quarter
    of nought and a Taylor series there, within 1e-9."""
    x = x - 2.0 * math.pi * np.floor((x + math.pi) / (2.0 * math.pi))
    x = np.where(x > HALF_PI, math.pi - x, np.where(x < -HALF_PI, -math.pi - x, x))
    s = x * x
    return x * (1.0 + s * (-1.0 / 6 + s * (1.0 / 120 + s * (-1.0 / 5040 + s * (
        1.0 / 362880 + s * (-1.0 / 39916800 + s / 6227020800.0))))))


def bearing(across, ahead):
    """The angle of (across, ahead) from ahead toward across, radians: an
    arctangent of the smaller over the larger, a polynomial within 1e-7."""
    a, b = np.abs(across), np.abs(ahead)
    t = np.minimum(a, b) / np.maximum(np.maximum(a, b), 1e-12)
    s = t * t
    p = _ATAN[-1]
    for c in _ATAN[-2::-1]:
        p = p * s + c
    angle = t * p
    angle = np.where(a > b, HALF_PI - angle, angle)
    angle = np.where(ahead < 0, math.pi - angle, angle)
    return np.where(across < 0, -angle, angle)


def heading(across, ahead):
    """The cosine and the sine of that angle, and how far (across, ahead)
    reaches."""
    reach = np.sqrt(across * across + ahead * ahead)
    safe = np.maximum(reach, 1e-9)
    return ahead / safe, across / safe, reach


def turns(c, s, n):
    """The cosine and the sine of `n` times an angle, from its own; `n` is 0
    or over."""
    cn, sn = 1.0, 0.0
    for _ in range(n):
        cn, sn = cn * c - sn * s, sn * c + cn * s
    return cn, sn


def power(t, sixteenths):
    """`t`, 0 or over, to the power `sixteenths` / 16, by products and square
    roots alone."""
    whole, part = divmod(sixteenths, 16)
    out, root = 1.0, t
    for _ in range(whole):
        out = out * t
    for bit in (8, 4, 2, 1):
        root = np.sqrt(root)
        if part & bit:
            out = out * root
    return out
