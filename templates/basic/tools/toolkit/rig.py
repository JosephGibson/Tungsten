"""Rigs: limbs posed from their bones' lengths.

Use it to pose a figure from a skeleton rather than draw each frame by hand:
a limb of two bones takes its middle joint from its two ends and the side
it bends toward, so a pose is a few end points a frame.
"""
from .trace import dot, unit


def knee(hip, ankle, out, lengths):
    """The knee of a two-bone leg from `hip` to `ankle` in 3D, its bones'
    `lengths` (thigh, shin), bending toward `out`; an ankle out of reach
    straightens the leg toward it."""
    thigh, shin = lengths
    dx = [ankle[i] - hip[i] for i in range(3)]
    dist = max(1e-6, dot(dx, dx) ** 0.5)
    reach = min(dist, thigh + shin - 1e-3)
    along = (thigh * thigh - shin * shin + reach * reach) / (2 * reach)
    side = max(0.0, thigh * thigh - along * along) ** 0.5
    axis = [c / dist for c in dx]
    perp = [out[i] - dot(out, axis) * axis[i] for i in range(3)]
    perp = unit(perp)
    return tuple(hip[i] + axis[i] * along + perp[i] * side for i in range(3))
