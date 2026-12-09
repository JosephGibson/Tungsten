"""Symbol canvases: art drawn as `{(x, y): symbol}`, each symbol a key of a
palette, shaded from its parts' own silhouettes and turned into pixels last.

Use it for pixel art kept to a palette, as example 01's is: fill each part
as a set of pixels, shade it (`shade` by its edges, `grade` as a lit dome
through a few dithered steps), `compose` the parts back to front, each
rimming what it overlaps, `outline` the whole once and `despeckle` it, then
`to_rgba` through the palette. The symbols never leave the palette, so the
review's `palette` check passes by construction.
"""
import math

from .colour import ramp

NEIGHBOURS = ((1, 0), (-1, 0), (0, 1), (0, -1))


def add(a, b, scale=1.0):
    return (a[0] + b[0] * scale, a[1] + b[1] * scale)


def point(p):
    return (round(p[0]), round(p[1]))


def smoothstep(u):
    u = min(1.0, max(0.0, u))
    return u * u * (3 - 2 * u)


def shade(inside, base, light=None, shadow=None, back=None, trim=None, rim=None, trim_from=0):
    """Top edges catch the moon; bottom and back edges fall into shadow."""
    colors = {}
    for x, y in inside:
        symbol = base
        if shadow and (x, y + 1) not in inside:
            symbol = trim if trim and y >= trim_from else shadow
        if back and (x - 1, y) not in inside:
            symbol = back
        if rim and (x + 1, y) not in inside and y >= trim_from:
            symbol = rim
        if light and (x, y - 1) not in inside:
            symbol = light
        colors[(x, y)] = symbol
    return colors


def grade(inside, symbols, light=(-0.45, -0.8, 0.6), depth=None, spread=0.3, fall=0.0, bias=0.0):
    """Graded shading for a part, a few dithered steps from dark to light:
    its height rises as a rounded dome `depth` pixels in from its edge (by
    default all the way to its middle), so each pixel's slope turns it
    toward or away from `light` (screen x and y toward the light, then out
    of the picture), lit top-left to a shadowed underside; `fall` darkens it
    further toward its foot, `bias` lifts the whole. `symbols` run dark to
    light, picked by the ordered dither."""
    if not inside:
        return {}
    far = 10 ** 6
    order = sorted(inside, key=lambda p: (p[1], p[0]))
    dist = dict.fromkeys(inside, far)
    for pixels, steps in ((order, ((-1, 0, 3), (0, -1, 3), (-1, -1, 4), (1, -1, 4))),
                          (order[::-1], ((1, 0, 3), (0, 1, 3), (1, 1, 4), (-1, 1, 4)))):
        for x, y in pixels:  # a chamfer distance in from the edge, in thirds of a pixel
            dist[(x, y)] = min([dist[(x, y)]] + [dist.get((x + dx, y + dy), 0) + w for dx, dy, w in steps])
    depth = depth or max(1.0, max(dist.values()) / 3 - 0.5)

    def height(p):
        u = min(1.0, max(0.0, (dist.get(p, 0) / 3 - 0.5) / depth))
        return depth * math.sqrt(1 - (1 - u) ** 2)

    length = math.sqrt(sum(c * c for c in light))
    lx, ly, lz = (c / length for c in light)
    top = min(y for _, y in inside)
    tall = max(1, max(y for _, y in inside) - top)
    colors = {}
    for x, y in order:
        nx = (height((x - 1, y)) - height((x + 1, y))) / 2
        ny = (height((x, y - 1)) - height((x, y + 1))) / 2
        norm = math.sqrt(nx * nx + ny * ny + 1)
        facing = (nx * lx + ny * ly + lz) / norm
        value = 0.5 + 0.5 * (facing - lz) / (1 - lz) + bias - fall * (y - top) / tall
        colors[(x, y)] = ramp(value, symbols, x, y, spread)
    return colors


def compose(layers):
    """Paint parts back to front; each part rims what it overlaps."""
    canvas = {}
    for colors, separator in layers:
        if separator:
            for x, y in colors:
                for dx, dy in NEIGHBOURS:
                    n = (x + dx, y + dy)
                    if n in canvas and n not in colors:
                        canvas[n] = separator
        canvas.update(colors)
    return canvas


def despeckle(canvas):
    """Drop pixels with no 4-connected neighbour."""
    lonely = [p for p in canvas if not any((p[0] + dx, p[1] + dy) in canvas for dx, dy in NEIGHBOURS)]
    for p in lonely:
        del canvas[p]
    return canvas


def outline(canvas, symbol='o', size=(64, 64)):
    ring = {
        (x + dx, y + dy)
        for x, y in canvas
        for dx, dy in NEIGHBOURS
        if (x + dx, y + dy) not in canvas
    }
    for x, y in ring:
        if 0 <= x < size[0] and 0 <= y < size[1]:
            canvas[(x, y)] = symbol
    return canvas


def to_rgba(canvas, palette, size=(64, 64), clear='.'):
    """`canvas`'s pixels through `palette` (a symbol's (r, g, b, a)) at `size`,
    as (width, height, rows) for `png.encode`: `palette[clear]` where nothing
    is drawn, clear if the palette has no such symbol; a pixel past `size`
    is left out. A colour without four channels is a ValueError."""
    def colour(value, symbol):
        value = bytes(value)
        if len(value) != 4:
            raise ValueError(f'palette colour {symbol!r} is {tuple(value)}, not (r, g, b, a)')
        return value

    width, height = size
    data = bytearray(colour(palette.get(clear, (0, 0, 0, 0)), clear) * (width * height))
    pixels = {}
    for (x, y), symbol in canvas.items():
        if 0 <= x < width and 0 <= y < height:
            if symbol not in pixels:
                pixels[symbol] = colour(palette[symbol], symbol)
            at = (y * width + x) * 4
            data[at:at + 4] = pixels[symbol]
    return width, height, [bytes(data[y * width * 4:(y + 1) * width * 4]) for y in range(height)]
