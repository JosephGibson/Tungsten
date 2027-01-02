"""The painter's arithmetic, the same on every machine.

numpy's sines, exponents, lengths and sums go through the machine's own
libraries and its widest registers, so their last digit, and with it a texel
now and then, is another elsewhere. What is here is `toolkit.vec`'s or is
made the same way, of `+ - * /`, square roots and whole steps alone, which
round the same everywhere, and a sum is taken one after another.

Use it in every module of the painter in place of numpy's own: `sin cos
angle arccos arcsin`, `exp` and `raised` (a power), `sq`, `hypot` and
`length`, `by` (a matrix product), `total`, `middle` (a mean) and `running`,
`interp`, `inverse` of a two by two, and `chance` for a draw of numbers.
`test_people.py` holds the files to it.
"""
import math
import pathlib
import random
import sys

import numpy as np

sys.dont_write_bytecode = True
sys.path.append(str(pathlib.Path(__file__).resolve().parents[1]))        # the toolkit, and the house's ramps
from toolkit import vec  # noqa: E402

LN2, LN2_LOW = 0.693147180369123816490, 1.90821492927058770002e-10      # its first 32 binary places, and the rest


def sin(x):
    return vec.wave(x)[()]                                              # a number for a number, as numpy's own


def cos(x):
    return vec.wave(x + vec.HALF_PI)[()]


def angle(y, x):
    """numpy's `arctan2`."""
    return vec.bearing(y, x)[()]


def arccos(x):
    return angle(np.sqrt((1.0 - x) * (1.0 + x)), x)


def arcsin(x):
    return angle(x, np.sqrt((1.0 - x) * (1.0 + x)))


def exp(x):
    """e to each of `x`: a power of two, and a series over what is left."""
    x = np.minimum(np.maximum(x, -745.0), 709.0)
    k = np.floor(x / math.log(2.0) + 0.5)
    r = (x - k * LN2) - k * LN2_LOW
    s = 1.0
    for n in range(13, 0, -1):
        s = 1.0 + s * r / n
    return np.ldexp(s, np.asarray(k, np.int64))


def log(x):
    """The natural logarithm of each of `x`, over nought: its power of two,
    and a series over what is left."""
    m, e = np.frexp(x)
    low = m < math.sqrt(0.5)
    m, e = np.where(low, 2.0 * m, m), e - low
    f = (m - 1.0) / (m + 1.0)
    s, out = f * f, 0.0
    for n in range(21, 0, -2):
        out = out * s + 1.0 / n
    return e * LN2 + (2.0 * f * out + e * LN2_LOW)


def raised(x, p):
    """Each of `x`, nought or over, to the power `p`, over nought."""
    x = np.asarray(x, np.float64)
    on = x > 0
    return np.where(on, exp(p * log(np.where(on, x, 1.0))), 0.0)[()]


def sq(x):
    return x * x


def cube(x):
    return x * x * x


def hypot(a, b):
    return np.sqrt(a * a + b * b)


def total(v, axis=None, keepdims=False):
    """The sum of `v`, or along one of its axes: whole numbers any way, for
    none of them rounds, and the others one after another."""
    v = np.asarray(v)
    if axis is None:
        v, axis = v.reshape(-1), 0
    if v.dtype.kind in 'bui':
        return np.add.reduce(v, axis, dtype=np.int64, keepdims=keepdims)
    parts = np.moveaxis(v, axis, 0)
    if len(parts) > 8:
        out = np.add.accumulate(parts, 0)[-1]
    else:
        out = np.zeros(parts.shape[1:]) if len(parts) == 0 else parts[0]
        for part in parts[1:]:
            out = out + part
    return np.expand_dims(out, axis) if keepdims else out


def middle(v, axis=None):
    """The mean."""
    v = np.asarray(v)
    return total(v, axis) / (v.size if axis is None else v.shape[axis])


def running(v, axis=0):
    """The sums so far."""
    return np.add.accumulate(v, axis)


def length(v, axis=None, keepdims=False):
    """How long a vector is, or each along an axis."""
    return np.sqrt(total(v * v, axis, keepdims))


def by(a, b):
    """The matrix product: rows of `a` into the columns of `b`, each sum one
    after another."""
    a, b = np.asarray(a), np.asarray(b)
    if b.ndim == 1:
        out = a[..., 0] * b[0]
        for k in range(1, len(b)):
            out = out + a[..., k] * b[k]
        return out
    if a.ndim == 1:
        out = a[0] * b[0]
        for k in range(1, len(a)):
            out = out + a[k] * b[k]
        return out
    return np.stack([by(a, b[:, j]) for j in range(b.shape[1])], -1)


def interp(x, xs, ys):
    """`ys` at `x`, straight between the places `xs`, which rise, and level
    outside them."""
    x, xs, ys = (np.asarray(v, np.float64) for v in (x, xs, ys))
    if len(xs) == 1:
        return np.zeros(x.shape) + ys[0]
    i = np.minimum(np.maximum(np.searchsorted(xs, x, side='right') - 1, 0), len(xs) - 2)
    wide = xs[1:] - xs[:-1]
    slope = (ys[1:] - ys[:-1]) / np.where(wide == 0, 1.0, wide)
    out = slope[i] * (x - xs[i]) + ys[i]
    return np.where(x < xs[0], ys[0], np.where(x >= xs[-1], ys[-1], out))[()]


def inverse(m):
    """Of a two by two."""
    (a, b), (c, d) = m
    return np.array(((d, -b), (-c, a))) / (a * d - b * c)


def chance(seed):
    """Numbers drawn for a whole number: each call of what it gives is the
    next, between its two ends. They are Python's own by `random()`, the one
    method whose numbers for a seed its documents promise never change."""
    draw = random.Random(seed).random
    return lambda a, b: a + (b - a) * draw()
