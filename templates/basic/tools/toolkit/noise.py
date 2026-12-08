"""Deterministic noise: a 32-bit hash of whole numbers, value noise on a
lattice, two octaves of it that tile, and cracks that wander.

Use it for every random choice a script makes, so each run writes the same
bytes: `rand(...)` for a number from a few whole numbers (a seed, a cell, a
step), `noise` for smooth variation, and `tiled_fbm` for texture that meets
its neighbours unbroken across a tile of `cell` units. `unit(*keys)` gives a
number from any names and whole numbers (`unit("stone", x, y)`), and `fbm`
octaves of value noise on it, for art keyed by names rather than seeds.
"""
import hashlib
import math


def hash32(*values):
    """A 32-bit hash of whole numbers, the one source of noise here."""
    h = 0x811C9DC5
    for value in values:
        h = ((h ^ (value & 0xFFFFFFFF)) * 0x01000193) & 0xFFFFFFFF
        h ^= h >> 15
        h = (h * 0x2C1B3C6D) & 0xFFFFFFFF
        h ^= h >> 12
        h = (h * 0x297A2D39) & 0xFFFFFFFF
        h ^= h >> 15
    return h


def rand(*values):
    """A number in [0, 1) from whole numbers."""
    return hash32(*values) / 4294967296.0


def noise(x, y, seed, period_x, period_y=1 << 20):
    """Smooth value noise in [0, 1) on a lattice of cells 1 across, repeating
    every `period_x` cells across and `period_y` down."""
    xi, yi = math.floor(x), math.floor(y)
    fx, fy = x - xi, y - yi
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    x0, x1 = xi % period_x, (xi + 1) % period_x
    y0, y1 = yi % period_y, (yi + 1) % period_y
    a, b = rand(x0, y0, seed), rand(x1, y0, seed)
    c, d = rand(x0, y1, seed), rand(x1, y1, seed)
    return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy


def tiled_fbm(u, v, seed, size, cell, wrap_v=True):
    """Two octaves of `noise` over ground units, features about `size`
    across, repeating every `cell` units along u, and along v when `wrap_v`,
    so a tile meets its neighbours unbroken; `size` divides `cell`."""
    cells = cell // size
    py = cells if wrap_v else 1 << 20
    return (0.65 * noise(u / size, v / size, seed, cells, py)
            + 0.35 * noise(2 * u / size, 2 * v / size, seed + 7, 2 * cells, 2 * py))


def segment_distance(p, a, b):
    """The distance from point p to the segment a–b, in 2D."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)))
    ex, ey = p[0] - a[0] - t * dx, p[1] - a[1] - t * dy
    return (ex * ex + ey * ey) ** 0.5


def polyline_distance(p, points):
    """The distance from point p to the nearest leg of `points`, in 2D."""
    return min(segment_distance(p, a, b) for a, b in zip(points, points[1:]))


def crack(seed, start, heading, steps, step, bounds, wander=1.4):
    """A crack's points: from `start`, `steps` legs of about `step` units
    wandering about `heading` (radians) by up to `wander`, kept inside
    `bounds` (u0, v0, u1, v1)."""
    u0, v0, u1, v1 = bounds
    points = [start]
    angle = heading
    for n in range(steps):
        angle += (rand(seed, n, 1) - 0.5) * wander
        length = step * (0.7 + 0.6 * rand(seed, n, 2))
        u = min(u1, max(u0, points[-1][0] + length * math.cos(angle)))
        v = min(v1, max(v0, points[-1][1] + length * math.sin(angle)))
        points.append((u, v))
    return points


def unit(*keys):
    """Deterministic value in [0, 1) for any tuple of names and integers."""
    digest = hashlib.sha256(repr(keys).encode()).digest()
    return int.from_bytes(digest[:8], 'big') / 2 ** 64


def fbm(x, y, seed, octaves=3, _lattice={}):
    """Smooth value noise in [0, 1) at (`x`, `y`), `octaves` of it summed at
    doubling frequencies and halving weights (e01hollow): a flame's
    tongues, a crater's glow, rock's soft masses."""
    def corner(o, i, j):
        key = (seed, o, i, j)
        if key not in _lattice:
            _lattice[key] = unit('lattice', seed, o, i, j)
        return _lattice[key]

    total = norm = 0.0
    for o in range(octaves):
        u, v = x * 2 ** o, y * 2 ** o
        i, j = math.floor(u), math.floor(v)
        fx, fy = u - i, v - j
        sx, sy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        top = corner(o, i, j) + (corner(o, i + 1, j) - corner(o, i, j)) * sx
        low = corner(o, i, j + 1) + (corner(o, i + 1, j + 1) - corner(o, i, j + 1)) * sx
        total += (top + (low - top) * sy) / 2 ** o
        norm += 1 / 2 ** o
    return total / norm
