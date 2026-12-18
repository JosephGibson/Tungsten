"""Filled shapes and the renderer that paints them: discs, rounded boxes and
polygons, each a test of a point, painted in order over clear pixels and
sampled `grid` × `grid` times per pixel, so their edges are smooth.

Use it for sprites drawn from shapes, as the template's `sprites.py` and
`icon.py` are. Only arithmetic and comparisons decide a pixel, so a render
repeats pixel for pixel. `render` blends on the sRGB levels by default, as
the template's sprites were drawn; `linear=True` blends in linear light, as
the engine does, which new art should use: an edge or a translucent layer
then mixes as light does.
"""
from . import colour

GRID = 4
CANVAS = 32


def circle(cx, cy, r):
    """A disc about (cx, cy)."""
    return lambda x, y: (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def box(x0, y0, x1, y1, radius=0.0):
    """A rectangle, its corners rounded by `radius`."""
    def inside(x, y):
        if not (x0 <= x <= x1 and y0 <= y <= y1):
            return False
        dx = max(x0 + radius - x, 0.0, x - (x1 - radius))
        dy = max(y0 + radius - y, 0.0, y - (y1 - radius))
        return dx * dx + dy * dy <= radius * radius
    return inside


def polygon(*points):
    """A polygon by its corners, even-odd."""
    edges = list(zip(points, points[1:] + points[:1]))

    def inside(x, y):
        hit = False
        for (ax, ay), (bx, by) in edges:
            if (ay > y) != (by > y) and x < ax + (y - ay) * (bx - ax) / (by - ay):
                hit = not hit
        return hit
    return inside


def centred(width, height, layers, canvas=CANVAS):
    """`layers`, drawn `width` × `height`, moved to the middle of a
    `canvas`-square canvas: returns (canvas, canvas, the moved layers)."""
    dx, dy = (canvas - width) / 2, (canvas - height) / 2
    moved = [(lambda x, y, shape=shape: shape(x - dx, y - dy), color)
             for shape, color in layers]
    return canvas, canvas, moved


def render(width, height, layers, linear=False, grid=GRID):
    """`layers`, each (shape, (r, g, b, a)), painted in order over clear
    pixels; returns the RGBA rows. With `linear`, the layers mix and the
    samples average in linear light."""
    if linear:
        layers = [(shape, tuple(colour.to_linear(c) for c in rgb) + (a,))
                  for shape, (*rgb, a) in layers]
    rows = []
    for py in range(height):
        row = bytearray()
        for px in range(width):
            sums = [0.0, 0.0, 0.0, 0.0]
            for sy in range(grid):
                for sx in range(grid):
                    x, y = px + (sx + 0.5) / grid, py + (sy + 0.5) / grid
                    r = g = b = a = 0.0
                    for shape, (lr, lg, lb, la) in layers:
                        if shape(x, y):
                            alpha = la / 255
                            keep = 1 - alpha
                            r, g, b = lr * alpha + r * keep, lg * alpha + g * keep, lb * alpha + b * keep
                            a = alpha + a * keep
                    for i, value in enumerate((r, g, b, a)):
                        sums[i] += value
            count = grid * grid
            alpha = sums[3] / count
            if alpha <= 0:
                row += bytes(4)
                continue
            if linear:
                row += bytes(colour.to_srgb(sums[i] / count / alpha) for i in range(3))
            else:
                row += bytes(min(255, round(sums[i] / count / alpha)) for i in range(3))
            row.append(round(alpha * 255))
        rows.append(bytes(row))
    return rows
