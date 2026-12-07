#!/usr/bin/env python3
"""Deterministic offline authoring of the fixtures crate's sprites: the
window frame, the HUD icon and the inventory's ten item icons, the
isometric view's `iso` family, its tiles, the walker's sheets and their
clips, the walker again as an Aseprite file in the `hand` family, and the
`house` sketch's placeholders; never invoked by Cargo or the engine.
Standard library only: the PNGs are written by hand (zlib + the PNG chunk
layout) and the Aseprite file by `aseprite.py`, so no Pillow is needed.

    python3 -B examples/03_fixtures/tools/generate.py           # write the sprites
    python3 -B examples/03_fixtures/tools/generate.py --check   # compare bytes, the locked family too
"""
import argparse
import hashlib
import math
import struct
import sys
import zlib
from pathlib import Path

import aseprite

TOOLS = Path(__file__).resolve().parent
SPRITES = TOOLS.parent / "assets" / "sprites"
ITEMS = SPRITES / "items"
ISO = SPRITES / "iso"

FRAME_SIZE = 48
FRAME_INSET = 12  # the nine-slice inset the manifest declares
ICON_SIZE = 32

# sRGB colours (r, g, b, a).
FRAME_EDGE = (124, 130, 160, 255)
FRAME_RIM = (62, 66, 90, 255)
FRAME_FILL = (34, 36, 48, 150)
FRAME_CORNER = (91, 141, 239, 255)
ICON_FILL = (91, 141, 239, 255)
ICON_EDGE = (240, 240, 245, 255)
CLEAR = (0, 0, 0, 0)


def png_bytes(width, height, pixels):
    """A PNG of `pixels`, a row-major list of (r, g, b, a), as bytes."""

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter: none
        for x in range(width):
            raw.extend(pixels[y * width + x])
    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


def frame_pixels():
    """A 48×48 frame: a 2 px edge, a 1 px rim inside it, a translucent fill
    and accent marks in the four 12 px corners, so a stretched nine-slice
    shows whether the corners kept their size."""
    size = FRAME_SIZE
    out = []
    for y in range(size):
        for x in range(size):
            d = min(x, y, size - 1 - x, size - 1 - y)
            in_corner = (x < FRAME_INSET or x >= size - FRAME_INSET) and (
                y < FRAME_INSET or y >= size - FRAME_INSET
            )
            if d < 2:
                out.append(FRAME_EDGE)
            elif d == 2:
                out.append(FRAME_RIM)
            elif in_corner and 4 <= d <= 6:
                out.append(FRAME_CORNER)
            else:
                out.append(FRAME_FILL)
    return out


def icon_pixels():
    """A 32×32 diamond with a 2 px light edge on a transparent ground."""
    size = ICON_SIZE
    half = size / 2
    out = []
    for y in range(size):
        for x in range(size):
            d = abs(x + 0.5 - half) + abs(y + 0.5 - half)
            if d > half - 1:
                out.append(CLEAR)
            elif d > half - 3:
                out.append(ICON_EDGE)
            else:
                out.append(ICON_FILL)
    return out


# The item icons: 32×32, each a few flat shapes painted in order on a
# transparent ground. A shape is (kind, colour, *params) in pixel units.
def inside(shape, x, y):
    kind = shape[0]
    if kind == "circle":
        _, _, cx, cy, r = shape
        return (x - cx) ** 2 + (y - cy) ** 2 <= r * r
    if kind == "ellipse":
        _, _, cx, cy, rx, ry = shape
        return ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0
    if kind == "rect":
        _, _, x0, y0, x1, y1 = shape
        return x0 <= x < x1 and y0 <= y < y1
    if kind == "line":
        _, _, x0, y0, x1, y1, width = shape
        dx, dy = x1 - x0, y1 - y0
        t = max(0.0, min(1.0, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)))
        px, py = x0 + t * dx, y0 + t * dy
        return (x - px) ** 2 + (y - py) ** 2 <= (width / 2) ** 2
    if kind == "ring":
        _, _, cx, cy, r, width = shape
        d = ((x - cx) ** 2 + (y - cy) ** 2) ** 0.5
        return abs(d - r) <= width / 2
    if kind == "arc":
        # The left half of a ring: a bow's limb.
        _, _, cx, cy, r, width = shape
        d = ((x - cx) ** 2 + (y - cy) ** 2) ** 0.5
        return abs(d - r) <= width / 2 and x <= cx
    if kind == "poly":
        _, _, points = shape
        hit = False
        for i in range(len(points)):
            (ax, ay), (bx, by) = points[i], points[i - 1]
            if (ay > y) != (by > y) and x < (bx - ax) * (y - ay) / (by - ay) + ax:
                hit = not hit
        return hit
    raise ValueError(kind)


def item_pixels(shapes):
    out = []
    for y in range(ICON_SIZE):
        for x in range(ICON_SIZE):
            color = CLEAR
            for shape in shapes:
                if inside(shape, x + 0.5, y + 0.5):
                    color = shape[1]
            out.append(color)
    return out


GLASS = (215, 225, 240, 255)
STEEL = (190, 196, 210, 255)
WOOD = (140, 92, 52, 255)
GOLD = (236, 190, 70, 255)

ITEM_SHAPES = {
    "draught": [
        ("rect", GLASS, 13, 4, 19, 12),
        ("rect", WOOD, 12, 2, 20, 5),
        ("circle", GLASS, 16, 20, 10),
        ("circle", (214, 64, 72, 255), 16, 21, 8),
    ],
    "sword": [
        ("line", STEEL, 9, 23, 27, 5, 4),
        ("line", (120, 126, 140, 255), 12, 20, 27, 5, 1.2),
        ("line", GOLD, 6, 15, 17, 26, 3),
        ("line", WOOD, 4, 28, 10, 22, 3),
    ],
    "cap": [
        ("ellipse", (150, 102, 60, 255), 16, 18, 11, 10),
        ("rect", CLEAR, 0, 18, 32, 32),
        ("rect", (110, 72, 40, 255), 3, 17, 29, 21),
    ],
    "lantern": [
        ("ring", (90, 90, 100, 255), 16, 7, 4, 2),
        ("rect", (70, 70, 80, 255), 9, 9, 23, 28),
        ("rect", (255, 214, 102, 255), 11, 11, 21, 26),
        ("circle", (255, 244, 200, 255), 16, 18, 3),
    ],
    "ore": [
        ("poly", (110, 110, 118, 255), [(5, 20), (10, 9), (20, 6), (28, 14), (26, 25), (13, 28)]),
        ("circle", (214, 132, 70, 255), 13, 15, 2.5),
        ("circle", (214, 132, 70, 255), 21, 19, 2),
        ("circle", (214, 132, 70, 255), 15, 23, 1.5),
    ],
    "herb": [
        ("line", (70, 120, 50, 255), 16, 29, 16, 12, 2),
        ("ellipse", (92, 176, 84, 255), 11, 13, 6, 9),
        ("ellipse", (120, 200, 100, 255), 21, 15, 6, 9),
    ],
    "elixir": [
        ("rect", GLASS, 13, 3, 19, 11),
        ("poly", GLASS, [(13, 10), (19, 10), (28, 28), (4, 28)]),
        ("poly", (80, 140, 255, 255), [(10, 17), (22, 17), (26, 26), (6, 26)]),
    ],
    "bow": [
        ("arc", WOOD, 24, 16, 13, 3),
        ("line", (230, 230, 230, 255), 24, 3.5, 24, 28.5, 1),
        ("line", STEEL, 7, 16, 27, 16, 1.5),
    ],
    "mail": [
        ("rect", (176, 196, 222, 255), 9, 8, 23, 28),
        ("poly", (176, 196, 222, 255), [(9, 8), (3, 14), (6, 18), (9, 15)]),
        ("poly", (176, 196, 222, 255), [(23, 8), (29, 14), (26, 18), (23, 15)]),
        ("rect", (120, 140, 170, 255), 13, 6, 19, 10),
        ("line", (140, 160, 190, 255), 9, 18, 23, 18, 1),
    ],
    "moonstone": [
        ("ring", (196, 170, 255, 255), 16, 16, 12, 2),
        ("circle", (228, 220, 255, 255), 16, 16, 8),
        ("circle", (255, 255, 255, 255), 13, 13, 2.5),
    ],
}

OUTPUTS = {
    "frame.png": lambda: png_bytes(FRAME_SIZE, FRAME_SIZE, frame_pixels()),
    "icon.png": lambda: png_bytes(ICON_SIZE, ICON_SIZE, icon_pixels()),
}
for _name, _shapes in ITEM_SHAPES.items():
    OUTPUTS[f"items/{_name}.png"] = (
        lambda shapes=_shapes: png_bytes(ICON_SIZE, ICON_SIZE, item_pixels(shapes))
    )


# The isometric view's `iso` family (redo 8.12), listed as `iso_<name>`: an
# original crypt's set and its hooded walker, drawn by the view's asset
# session within the contract `tests/integration/iso_art.rs` reads. The
# sizes, anchors, counts and timings here are the contract's; the look is
# the art's. Every image is nearest-filtered and lit, through a normal map
# of its own size. A cell is 32 ground units, so its diamond is 64 × 32,
# and a tile draws with its bottom-centre on its cell's bottom vertex: a
# tile's bottom 32 rows hold its cell's diamond. A pixel takes a shape when
# its centre, (x + 0.5, y + 0.5), lies inside it. A floor's 2:1 edges pass
# through whole points, which no pixel centre lies on, so a floor is opaque
# exactly on its diamond, (32, 0), (64, 16), (32, 32), (0, 16), and floors
# 32 px across and 16 px down from one another meet with no gap or overlap.
#
# The set is drawn in ground terms: a pixel of a floor or of a block's top
# is a ground point (u, v) of its cell, 0 to 32 each way, and a pixel of a
# block's side a point `a` ground units along it and `h` px up. The round
# things (the pillar, the brazier and the walker) are modelled in 3D and
# traced along the view: a model unit is a px of height, a ground unit
# √1.5 of them, and the view looks 30° down the ground's diagonal, so the
# ground draws at 2:1. The colours bake a light from the screen's top left
# (tops lightest, left sides mid, right sides darkest); the normal maps
# carry each surface's direction in the view, x right, y down and z toward
# the viewer, so the game's lights play over the same faces. Every random
# choice comes from `hash32`, so each run writes the same bytes.
ISO_W = 64  # every tile's width, its cell's diamond's
FLOOR_H = 32
CELL = 32  # a cell's side, in ground units
BLACK = (0, 0, 0, 255)
G = 1.5 ** 0.5  # model units in a ground unit


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def unit(a):
    length = dot(a, a) ** 0.5
    return (a[0] / length, a[1] / length, a[2] / length)


def lean(n, d, k):
    """`n` leaned toward `d` by `k`: unit(n + k d)."""
    return unit((n[0] + k * d[0], n[1] + k * d[1], n[2] + k * d[2]))


def normal_bytes(x, y, z):
    """A normal map's bytes for the direction (x, y, z): x right, y down, z
    toward the viewer, a component's -1, 0 and 1 at 0, 128 and 255."""
    length = (x * x + y * y + z * z) ** 0.5
    return tuple(round((v / length + 1) * 127.5) for v in (x, y, z)) + (255,)


FLAT = normal_bytes(0, 0, 1)  # (128, 128, 255)
# The view in model terms (x along the ground's x, y along its y, z up):
# the screen's right, the screen's down, and the way toward the viewer.
VIEW_R = (0.5 ** 0.5, -(0.5 ** 0.5), 0.0)
VIEW_D = (0.125 ** 0.5, 0.125 ** 0.5, -(0.75 ** 0.5))
VIEW_V = (G / 2, G / 2, 0.5)


def to_view(n):
    """A model direction in a normal map's terms."""
    return (dot(n, VIEW_R), dot(n, VIEW_D), dot(n, VIEW_V))


# A block's faces in the view: a top faces up the screen and toward the
# viewer, a left or right side toward the viewer and the screen's lower
# left or lower right. A floor keeps the flat normal, the ground's own term
# in the lit shader (`assets/shaders/lit_sprite.wgsl`).
FACE_NORMALS = {
    "top": to_view((0.0, 0.0, 1.0)),
    "left": to_view((0.0, 1.0, 0.0)),
    "right": to_view((1.0, 0.0, 0.0)),
}
# Directions within the faces, in the view: the ground's axes as they lie
# in a block's top, and as a floor's flat normal reads them on the screen.
TOP_U, TOP_V = to_view((1.0, 0.0, 0.0)), to_view((0.0, 1.0, 0.0))
UP_VIEW = FACE_NORMALS["top"]
FLOOR_U, FLOOR_V = (0.8944, 0.4472, 0.0), (-0.8944, 0.4472, 0.0)
# The baked light, in the view: from the screen's top left, toward the viewer.
BAKE = unit((-0.6, -0.6, 0.55))
BAKE_MODEL = unit(tuple(BAKE[0] * r + BAKE[1] * d + BAKE[2] * v for r, d, v in zip(VIEW_R, VIEW_D, VIEW_V)))


def hash32(*values):
    """A 32-bit hash of whole numbers, the family's one source of noise."""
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


def fbm(u, v, seed, size, wrap_v=True):
    """Two octaves of `noise` over ground units, features about `size`
    across, repeating every cell (32 units) along u, and along v when
    `wrap_v`, so a tile meets its neighbours unbroken."""
    cells = CELL // size
    py = cells if wrap_v else 1 << 20
    return (0.65 * noise(u / size, v / size, seed, cells, py)
            + 0.35 * noise(2 * u / size, 2 * v / size, seed + 7, 2 * cells, 2 * py))


# Cold blue-grey stone, darkest to lightest, and moss for its joints.
STONE = [
    (22, 24, 32), (31, 34, 44), (40, 44, 56), (50, 55, 67), (60, 65, 78), (70, 76, 90),
    (80, 87, 101), (91, 98, 112), (103, 110, 124), (116, 123, 137), (130, 137, 150),
    (145, 151, 163), (161, 167, 178), (178, 183, 193), (196, 200, 208),
]
MOSS = [(30, 40, 32), (40, 54, 40), (52, 70, 48), (66, 88, 58), (84, 106, 70), (104, 124, 84)]
BONE = [(120, 114, 100), (168, 162, 146), (206, 200, 184)]


def stone(level):
    return STONE[max(0, min(len(STONE) - 1, round(level)))] + (255,)


def from_ramp(ramp, level):
    return ramp[max(0, min(len(ramp) - 1, round(level)))] + (255,)


def ground_of(x, y, top):
    """The ground point (u, v) of a cell, 0 to 32 each way, under pixel
    (x, y)'s centre, for a diamond whose top vertex is (32, top)."""
    sx, sy = x + 0.5 - 32, y + 0.5 - top
    return sy + sx / 2, sy - sx / 2


def segment_distance(p, a, b):
    """The distance from point p to the segment a–b, in 2D."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)))
    ex, ey = p[0] - a[0] - t * dx, p[1] - a[1] - t * dy
    return (ex * ex + ey * ey) ** 0.5


def polyline_distance(p, points):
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


# ---- the floors ----
#
# Each floor is a cell of flagstones: (u0, v0, u1, v1) slabs in ground
# units. A joint runs along a slab's back sides (−u and −v), so a cell's
# own back edges carry the joints it shares with the cells behind it; lit
# from the top left, a joint's far wall catches the light (a light band
# after it) and a slab's front edges fall into shadow.
FLOOR_SLABS = {
    "flags": [(0, 0, 20, 16), (20, 0, 32, 16), (0, 16, 10, 32), (10, 16, 32, 32)],
    "ledger": [(0, 0, 32, 32)],
    "pavers": [
        (0, 0, 16, 8), (16, 0, 32, 8), (0, 8, 8, 16), (8, 8, 24, 16), (24, 8, 32, 16),
        (0, 16, 16, 24), (16, 16, 32, 24), (0, 24, 8, 32), (8, 24, 24, 32), (24, 24, 32, 32),
    ],
}
# Each floor: seed, slabs, base level, moss (the share of joint length it
# takes), its cracks as (slab, start, heading, steps) and its extras.
FLOORS = [
    (101, "flags", 7.0, 0.30, [(0, (3.0, 2.0), 0.6, 4), (3, (28.0, 18.0), 2.3, 3)], ()),
    (211, "ledger", 7.4, 0.22, [], ("ledger",)),
    (307, "pavers", 6.6, 0.38, [(3, (10.0, 9.0), 0.9, 2), (8, (18.0, 25.0), 0.4, 2)], ()),
    (401, "flags", 6.2, 0.55, [(0, (2.0, 3.0), 0.8, 5), (1, (30.0, 2.0), 2.0, 3)], ("broken", "debris")),
]
LEDGER_INSET = 4.5
BROKEN_SLAB = 3  # the lair's slab split into pieces
BROKEN_SEEDS = [(14.0, 21.0), (25.0, 19.5), (20.0, 28.5), (29.0, 28.0)]
DEBRIS = [  # the lair's rubble and bone: (u, v, kind)
    (6.0, 7.0, "pebble"), (24.5, 6.5, "pebble"), (5.0, 26.0, "bone"), (27.0, 11.0, "pebble"),
    (13.0, 12.5, "bone"), (17.5, 23.5, "pebble"), (3.5, 19.5, "pebble"),
]


def slab_of(slabs, u, v):
    for index, (u0, v0, u1, v1) in enumerate(slabs):
        if u0 <= u < u1 and v0 <= v < v1:
            return index
    raise ValueError((u, v))


def floor_pixels(index):
    """A floor's colours and normals: opaque exactly on its cell's diamond."""
    seed, layout, base, moss, cracks, extras = FLOORS[index]
    slabs = FLOOR_SLABS[layout]
    lines = [
        (slab, crack(seed * 31 + n, start, heading, steps, 3.0, slabs[slab]))
        for n, (slab, start, heading, steps) in enumerate(cracks)
    ]
    colours, normals = [], []
    for y in range(FLOOR_H):
        for x in range(ISO_W):
            u, v = ground_of(x, y, 0)
            if not (0 < u < CELL and 0 < v < CELL):
                colours.append(CLEAR)
                normals.append(FLAT)
                continue
            colour, normal = floor_point(index, seed, slabs, base, moss, lines, extras, u, v, x, y)
            colours.append(colour)
            normals.append(normal_bytes(*normal))
    return colours, normals


def floor_point(index, seed, slabs, base, moss, lines, extras, u, v, x, y):
    k = slab_of(slabs, u, v)
    u0, v0, u1, v1 = slabs[k]
    du, dv, eu, ev = u - u0, v - v0, u1 - u, v1 - v
    level = base + (rand(seed, k, 3) - 0.5) * 1.4 + (fbm(u, v, seed, 8) - 0.5) * 2.0
    grain = rand(seed, x, y, 5)
    level += 1 if grain < 0.04 else -1 if grain > 0.96 else 0
    # a slab is worn smooth and pale toward its middle
    mid = min(du, dv, eu, ev) / max(1.0, min(u1 - u0, v1 - v0) / 2)
    level += 0.5 * min(1.0, mid)
    normal = (0.0, 0.0, 1.0)
    bump = fbm(u + 0.5, v, seed + 9, 4) - fbm(u - 0.5, v, seed + 9, 4), fbm(u, v + 0.5, seed + 9, 4) - fbm(u, v - 0.5, seed + 9, 4)
    normal = unit((-(bump[0] * FLOOR_U[0] + bump[1] * FLOOR_V[0]) * 1.6,
                   -(bump[0] * FLOOR_U[1] + bump[1] * FLOOR_V[1]) * 1.6, 1.0))
    joint = False
    if "broken" in extras and k == BROKEN_SLAB:
        piece, gap = broken_piece(u, v)
        if gap:
            joint = True
        else:
            level += (rand(seed, piece, 11) - 0.5) * 2.4
    if du < 1 or dv < 1 or joint:
        level = 3.0 if du < 1 and dv < 1 else 3.5
        normal = (0.0, 0.0, 1.0)
        joint = True
    elif du < 2:
        level += 2.0
        normal = lean(normal, (-FLOOR_U[0], -FLOOR_U[1], 0.0), 0.7)
    elif dv < 2:
        level += 1.3
        normal = lean(normal, (-FLOOR_V[0], -FLOOR_V[1], 0.0), 0.6)
    elif eu < 1:
        level -= 1.2
        normal = lean(normal, FLOOR_U, 0.5)
    elif ev < 1:
        level -= 0.8
        normal = lean(normal, FLOOR_V, 0.4)
    if not joint:
        if "ledger" in extras:
            level, normal = ledger(u, v, level, normal)
        for slab, points in lines:
            if slab != k:
                continue
            if polyline_distance((u, v), points) < 0.42:
                level, normal = level - 2.4, (0.0, 0.0, 1.0)
            elif polyline_distance((u - 0.8, v - 0.8), points) < 0.42:
                level += 0.8
                normal = lean(normal, (-0.6, -0.8, 0.0), 0.5)
    # moss gathers in the joints and spills over their edges
    near = min(du, dv) < 2.4 or min(eu, ev) < 1.2
    if near and fbm(u, v, seed + 3, 4) > 1.0 - moss:
        # the shade's noise is finer than a cell's period, so it can step at
        # the cell's edge, where the joint's groove hides it
        m = fbm(u * 1.7, v * 1.7, seed + 5, 4)
        return from_ramp(MOSS, 1 + m * 4.2 - (1.2 if joint else 0)), lean((0.0, 0.0, 1.0), (m - 0.5, 0.3 - m, 0.0), 0.8)
    if "debris" in extras:
        found = debris(u, v)
        if found:
            return found
    return stone(level), normal


def ledger(u, v, level, normal):
    """The nave's ledger slabs: an incised border inset from the slab's
    edge, its far wall lit, and the panel inside it worn a shade paler."""

    def groove(p, q):
        return abs(max(abs(p - 16), abs(q - 16)) - (16 - LEDGER_INSET)) < 0.5

    if groove(u, v):
        return level - 2.6, (0.0, 0.0, 1.0)
    if groove(u - 0.9, v - 0.9):
        return level + 1.2, lean(normal, (-0.6, -0.8, 0.0), 0.5)
    if max(abs(u - 16), abs(v - 16)) < 16 - LEDGER_INSET:
        return level + 0.5, normal
    return level, normal


def broken_piece(u, v):
    """The lair's broken slab: the piece (u, v) lies on, and whether it lies
    in a gap between pieces."""
    dists = sorted(((u - su) ** 2 + (v - sv) ** 2, n) for n, (su, sv) in enumerate(BROKEN_SEEDS))
    (d1, piece), (d2, _) = dists[0], dists[1]
    return piece, d2 ** 0.5 - d1 ** 0.5 < 0.9


def debris(u, v):
    for n, (du, dv, kind) in enumerate(DEBRIS):
        if kind == "pebble":
            d = ((u - du) ** 2 + (v - dv) ** 2) ** 0.5
            if d < 1.0:
                return stone(11 if u + v < du + dv else 9), lean((0.0, 0.0, 1.0), (-0.5, -0.6, 0.0), 0.6)
            if ((u - du - 0.9) ** 2 + (v - dv - 0.9) ** 2) ** 0.5 < 1.0:
                return stone(2), (0.0, 0.0, 1.0)
        else:
            if segment_distance((u, v), (du - 2.2, dv + 0.8), (du + 2.2, dv - 0.8)) < 0.55:
                return from_ramp(BONE, 2 if u - v < du - dv else 1), lean((0.0, 0.0, 1.0), (-0.4, -0.6, 0.0), 0.5)
            if segment_distance((u, v), (du - 1.4, dv + 1.6), (du + 2.8, dv + 0.1)) < 0.5:
                return stone(2), (0.0, 0.0, 1.0)
    return None


# ---- the blocks: walls and their cut ----
#
# A block fills its cell's diamond and rises `rise` px: its top the diamond
# lifted that far, its left and right sides down to the bottom vertex. The
# sides are dressed stone in courses; a course's stones run between its
# head joints, `a` ground units along a side from its back end to the front
# corner, and a stone that passes the corner turns it (both sides meet it
# at the same `a`), so a run of walls joins its cells unbroken and its end
# shows quoins. Each joint is a groove lit on its far wall: a shadow, the
# groove, then a light line, reading left to right and top to bottom.
WALL_TOPS = (10, 28, 46, 64)  # each course's top, px above the ground
WALL_HEADS = ((6, 22), (12, 28), (4, 20), (12, 28))  # each course's head joints along a side
# Each wall: seed, base levels of its top and sides, moss, cracked stones as
# (side, course, stone) and its extras.
WALLS = {
    "wall_0": (503, {"top": 10.6, "left": 8.0, "right": 5.0}, 0.32, [], ()),
    "wall_1": (617, {"top": 10.2, "left": 7.7, "right": 4.8}, 0.48, [("left", 3, 1)], ("frieze",)),
}
CUT_RISE = 16  # the cut's height, px


def block_point(x, y, height, rise):
    """Where pixel (x, y)'s centre falls on a block standing on its cell's
    diamond in a tile `height` px tall, rising `rise` px: ("top", u, v),
    ("left", a, h) or ("right", a, h), or None."""
    px, py = x + 0.5, y + 0.5
    cy = height - 16  # the cell's ground centre's row
    if abs(px - 32) / 32 + abs(py - (cy - rise)) / 16 < 1:
        u, v = ground_of(x, y, cy - rise - 16)
        return "top", u, v
    if px < 32:
        h = cy + px / 2 - py
        if 0 < h < rise:
            return "left", px, h
    else:
        h = cy + 32 - px / 2 - py
        if 0 < h < rise:
            return "right", 64 - px, h
    return None


def wall_side(name, side, a, h):
    """A wall side's colour level and normal at `a` along it, `h` up."""
    seed, bases, moss, cracked, extras = WALLS[name]
    face = FACE_NORMALS[side]
    low = WALLS["wall_0"]
    along = TOP_U if side == "left" else TOP_V  # +a in the view
    to_left = (-along[0], -along[1], -along[2]) if side == "left" else along
    course = 0
    while h >= WALL_TOPS[course]:
        course += 1
    lo, hi = (0 if course == 0 else WALL_TOPS[course - 1]), WALL_TOPS[course]
    if course < 2:  # the lower courses are every wall's, as the cut shows them
        seed, bases, moss = low[0], low[1], low[2]
    j1, j2 = WALL_HEADS[course]
    if j1 <= a < j2:
        k, start, end, at = 0, j1, j2, a
    else:
        k, start, end, at = 1, j2, j1 + CELL, a if a >= j2 else a + CELL
    from_left, from_right = (at - start, end - at) if side == "left" else (end - at, at - start)
    from_top, from_bottom = hi - h, h - lo
    level = bases[side] + (rand(seed, course, k, 1 if side == "left" else 2) - 0.5) * 1.6
    level += (fbm(a, h, seed + 1, 8, wrap_v=False) - 0.5) * 1.8
    grain = rand(seed, round(a * 2), round(h * 2), 7)
    level += 0.8 if grain < 0.05 else -0.8 if grain > 0.95 else 0
    normal = face
    groove = False
    top_course = course == len(WALL_TOPS) - 1
    if not top_course and from_top < 1:
        level, groove = 2.4, True
    elif from_left < 1:
        level, groove = 2.8, True
    elif (not top_course and from_top < 2) or (top_course and from_top < 1):
        level += 1.5
        normal = lean(face, UP_VIEW, 0.7)
    elif from_left < 2:
        level += 1.0
        normal = lean(face, to_left, 0.7)
    elif from_bottom < 1:
        level -= 2.6 if course == 0 else 1.1
        normal = lean(face, UP_VIEW, -0.6)
    elif from_right < 1:
        level -= 0.9
        normal = lean(face, to_left, -0.6)
    if not groove:
        # a corner knocked off here and there
        if from_left < 3.2 and from_top < 3.2 and from_left + from_top < 4.2 and rand(seed, course, k, side == "left", 13) < 0.45:
            level -= 2.2
            normal = lean(face, UP_VIEW, -0.5)
        for c_side, c_course, c_stone in cracked:
            if (c_side, c_course, c_stone) != (side, course, k):
                continue
            points = crack(seed * 7 + course * 3 + k, (start + (end - start) * 0.55, hi - 2.0), -1.75, 3, 3.6,
                           (start + 1.5, lo + 1.5, end - 1.5, hi - 2.0), wander=0.9)
            if polyline_distance((at, h), points) < 0.5:
                level, normal = level - 2.6, face
            elif polyline_distance((at - 0.8 if side == "left" else at + 0.8, h + 0.8), points) < 0.5:
                level += 0.8
        if "frieze" in extras and course == 2:
            level, normal = frieze(at, h, level, normal)
        # rising damp darkens the foot of the wall
        if h < 4.0 + 5.0 * fbm(a, 0.0, seed + 4, 8):
            level -= 0.9
    # moss in the lower joints and over the foot
    lower = h < 30 and (groove or from_top < 2.4 or from_bottom < 1.4 or from_left < 2.0)
    if (lower or h < 3.2) and fbm(a, h * 1.3, seed + 3, 4, wrap_v=False) > 1.0 - moss * (1.25 if h < 14 else 0.8):
        # the shade's noise is finer than a cell's period, so it can step
        # where two cells' sides meet; the moss there is too sparse to show it
        m = fbm(a * 1.7, h * 1.7, seed + 5, 4, wrap_v=False)
        shade = 1.6 if side == "left" else 0.6
        return from_ramp(MOSS, shade + m * 3.4 - (1.0 if groove else 0)), lean(face, (m - 0.5, -0.4, 0.2), 0.6)
    return stone(level), normal


def frieze(at, h, level, normal):
    """The screen wall's string course: a band standing proud of its third
    course, its top lit and its foot shadowed, a chevron cut along it."""
    if 41 <= h < 42:
        return level + 2.2, lean(normal, UP_VIEW, 0.8)
    if 35 <= h < 36:
        return level - 2.6, lean(normal, UP_VIEW, -0.7)
    if 36 <= h < 41:
        t = (at % 16) / 16
        chevron = 37.2 + 3.0 * abs(2 * t - 1)
        if abs(h - chevron) < 0.6:
            return 3.0, normal
        if abs(h + 1.0 - chevron) < 0.6:
            return level + 1.6, lean(normal, UP_VIEW, 0.6)
        return level + 0.6, normal
    return level, normal


def wall_top(name, u, v):
    """A wall's capstone: worn, lit, its joints on its back edges."""
    seed, bases, moss, cracked, extras = WALLS[name]
    face = FACE_NORMALS["top"]
    level = bases["top"] + (fbm(u, v, seed + 21, 8) - 0.5) * 1.8
    grain = rand(seed, round(u * 2), round(v * 2), 23)
    level += 0.8 if grain < 0.05 else -0.8 if grain > 0.95 else 0
    normal = face
    if u < 1 or v < 1:
        return stone(3.2), face
    if u < 2:
        level += 1.2
        normal = lean(face, TOP_U, -0.6)
    elif v < 2:
        level += 0.8
        normal = lean(face, TOP_V, -0.6)
    # the front arrises worn a little
    if (CELL - u < 1.2 and rand(seed, round(v / 4), 29) < 0.25) or (CELL - v < 1.2 and rand(seed, round(u / 4), 31) < 0.25):
        level -= 1.2
    return stone(level), normal


# The cut: the wall sawn 16 px up through its second course, the section a
# flat, pale face of that course's dressed stones, laid in two rows along u
# with their head joints staggered. The joints meet the sides' own: u 12 and
# 28 on the left side, v 12 and 28 on the right. It tiles every way, so a
# run of cut walls shows one unbroken section.
CUT_HEADS = (4, 12)  # each row's head joints, every 16 along u, from v 12 then from v 28


def cut_top(u, v):
    face = FACE_NORMALS["top"]
    row = 0 if 12 <= v < 28 else 1
    head = CUT_HEADS[row]
    along = (u - head) % 16
    across = (v - 12) % 16
    stone_at = int((u - head) // 16) % 2
    if across < 1 or along < 1:  # the mortar, sawn flush
        return stone(8.0 + (fbm(u, v, 53, 8) - 0.5) * 0.8), face
    level = 11.0 + (rand(row, stone_at, 47) - 0.5) * 1.4 + (fbm(u, v, 51, 8) - 0.5) * 0.9
    if across < 2 or along < 2:  # the saw left each stone's edge crisp
        level += 0.5
    grain = rand(round(u * 2), round(v * 2), 49)
    level += 0.7 if grain < 0.06 else -0.7 if grain > 0.94 else 0
    return stone(level), face


def block_pixels(name, height, rise):
    """A wall or the cut: its colours and its normals."""
    colours, normals = [], []
    for y in range(height):
        for x in range(ISO_W):
            point = block_point(x, y, height, rise)
            if point is None:
                colours.append(CLEAR)
                normals.append(FLAT)
                continue
            face, p, q = point
            if face == "top":
                colour, normal = cut_top(p, q) if name == "wall_cut" else wall_top(name, p, q)
            else:
                colour, normal = wall_side("wall_0" if name == "wall_cut" else name, face, p, q)
            colours.append(colour)
            normals.append(normal_bytes(*normal))
    return colours, normals


# ---- the tracer: the pillar, the brazier and the walker ----
#
# Each shape is traced along the view: a pixel's ray leaves the viewer and
# meets the nearest shape. A tile's or frame's `anchor` is the pixel point
# of its ground origin; a ray through pixel (x, y) crosses the ground at the
# model point under (x + 0.5, y + 0.5).

def ray(x, y, anchor):
    sx, sy = x + 0.5 - anchor[0], y + 0.5 - anchor[1]
    base = (G * (sy + sx / 2), G * (sy - sx / 2), 0.0)
    origin = (base[0] + 400 * VIEW_V[0], base[1] + 400 * VIEW_V[1], base[2] + 400 * VIEW_V[2])
    return origin, (-VIEW_V[0], -VIEW_V[1], -VIEW_V[2])


def project(p):
    """A model point's screen offset from its anchor."""
    return (p[0] - p[1]) / G, (p[0] + p[1]) / (2 * G) - p[2]


def quadratic(a, b, c):
    """The roots of a s² + 2 b s + c, smallest first, or ()."""
    if abs(a) < 1e-12:
        return () if abs(b) < 1e-12 else (-c / (2 * b),)
    h = b * b - a * c
    if h < 0:
        return ()
    h = h ** 0.5
    s1, s2 = (-b - h) / a, (-b + h) / a
    return (s1, s2) if s1 <= s2 else (s2, s1)


def at_ray(o, d, s):
    return (o[0] + d[0] * s, o[1] + d[1] * s, o[2] + d[2] * s)


class Shape:
    """A traced shape: its material, a bounding sphere, and `hit(o, d)`, the
    nearest point along the ray past 0 as (s, model normal, material)."""

    def __init__(self, material, centre, radius):
        self.material, self.centre, self.radius = material, centre, radius

    def near(self, o, d):
        oc = (o[0] - self.centre[0], o[1] - self.centre[1], o[2] - self.centre[2])
        b = dot(oc, d)
        return b * b - (dot(oc, oc) - self.radius * self.radius) >= 0


class Ellipsoid(Shape):
    """An ellipsoid of `radii` along the orthonormal `axes`; `cut(q)`, on
    the unit sphere's point q in those axes, opens a hole, through which
    its inside shows as `inner`."""

    def __init__(self, material, centre, axes, radii, cut=None, inner=None, paint=None):
        super().__init__(material, centre, max(radii))
        self.axes, self.radii, self.cut, self.inner, self.paint = axes, radii, cut, inner, paint

    def hit(self, o, d):
        oc = (o[0] - self.centre[0], o[1] - self.centre[1], o[2] - self.centre[2])
        lo = [dot(oc, e) / r for e, r in zip(self.axes, self.radii)]
        ld = [dot(d, e) / r for e, r in zip(self.axes, self.radii)]
        for n, s in enumerate(quadratic(dot(ld, ld), dot(lo, ld), dot(lo, lo) - 1)):
            if s <= 0:
                continue
            q = (lo[0] + ld[0] * s, lo[1] + ld[1] * s, lo[2] + ld[2] * s)
            if self.cut and self.cut(q):
                continue
            g = [sum(q[i] / self.radii[i] * self.axes[i][k] for i in range(3)) for k in range(3)]
            normal = unit(g)
            material = self.material
            if n == 1 or dot(normal, d) > 0:
                if self.inner is None:
                    continue
                normal, material = (-normal[0], -normal[1], -normal[2]), self.inner
            if self.paint:
                material = self.paint(q, material)
            return s, normal, material
        return None


def sphere(material, centre, radius, paint=None):
    return Ellipsoid(material, centre, ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)), (radius,) * 3, paint=paint)


class Capsule(Shape):
    def __init__(self, material, a, b, radius, paint=None):
        mid = tuple((p + q) / 2 for p, q in zip(a, b))
        half = dot(tuple(q - p for p, q in zip(a, b)), tuple(q - p for p, q in zip(a, b))) ** 0.5 / 2
        super().__init__(material, mid, half + radius)
        self.a, self.b, self.r, self.paint = a, b, radius, paint

    def hit(self, o, d):
        a, b, r = self.a, self.b, self.r
        ba = (b[0] - a[0], b[1] - a[1], b[2] - a[2])
        oa = (o[0] - a[0], o[1] - a[1], o[2] - a[2])
        baba, bard, baoa = dot(ba, ba), dot(ba, d), dot(ba, oa)
        rdoa, oaoa = dot(d, oa), dot(oa, oa)
        qa = baba - bard * bard
        s = None
        if qa > 1e-9:
            qb = baba * rdoa - baoa * bard
            qc = baba * oaoa - baoa * baoa - r * r * baba
            h = qb * qb - qa * qc
            if h >= 0:
                t = (-qb - h ** 0.5) / qa
                y = baoa + t * bard
                if 0 < y < baba and t > 0:
                    s = t
                else:
                    oc = oa if y <= 0 else (o[0] - b[0], o[1] - b[1], o[2] - b[2])
                    cb = dot(d, oc)
                    cc = dot(oc, oc) - r * r
                    hh = cb * cb - cc
                    if hh > 0:
                        t = -cb - hh ** 0.5
                        if t > 0:
                            s = t
        else:
            for end in (a, b):
                oc = (o[0] - end[0], o[1] - end[1], o[2] - end[2])
                cb = dot(d, oc)
                hh = cb * cb - (dot(oc, oc) - r * r)
                if hh > 0:
                    t = -cb - hh ** 0.5
                    if t > 0 and (s is None or t < s):
                        s = t
        if s is None:
            return None
        p = at_ray(o, d, s)
        pa = (p[0] - a[0], p[1] - a[1], p[2] - a[2])
        k = max(0.0, min(1.0, dot(pa, ba) / baba))
        normal = unit((pa[0] - ba[0] * k, pa[1] - ba[1] * k, pa[2] - ba[2] * k))
        material = self.paint(p, k, self.material) if self.paint else self.material
        return s, normal, material


class Box(Shape):
    """A box along the model's axes, from `lo` to `hi`."""

    def __init__(self, material, lo, hi, paint=None):
        centre = tuple((p + q) / 2 for p, q in zip(lo, hi))
        super().__init__(material, centre, dot(tuple(q - p for p, q in zip(lo, hi)), tuple(q - p for p, q in zip(lo, hi))) ** 0.5 / 2)
        self.lo, self.hi, self.paint = lo, hi, paint

    def hit(self, o, d):
        near, far, axis = -1e9, 1e9, 0
        for i in range(3):
            if abs(d[i]) < 1e-12:
                if not self.lo[i] <= o[i] <= self.hi[i]:
                    return None
                continue
            t1, t2 = (self.lo[i] - o[i]) / d[i], (self.hi[i] - o[i]) / d[i]
            if t1 > t2:
                t1, t2 = t2, t1
            if t1 > near:
                near, axis = t1, i
            far = min(far, t2)
        if near > far or near <= 0:
            return None
        normal = [0.0, 0.0, 0.0]
        normal[axis] = -1.0 if d[axis] > 0 else 1.0
        p = at_ray(o, d, near)
        material = self.paint(p, tuple(normal), self.material) if self.paint else self.material
        return near, tuple(normal), material


class Lathe(Shape):
    """A turned solid about the vertical through `axis`: frusta (z0, z1,
    r0, r1) stacked, each with flat caps."""

    def __init__(self, material, axis, segments, paint=None):
        top = max(s[1] for s in segments)
        bottom = min(s[0] for s in segments)
        reach = max(max(s[2], s[3]) for s in segments)
        super().__init__(material, (axis[0], axis[1], (top + bottom) / 2),
                         (reach * reach + ((top - bottom) / 2) ** 2) ** 0.5)
        self.axis, self.segments, self.paint = axis, segments, paint

    def hit(self, o, d):
        ox, oy = o[0] - self.axis[0], o[1] - self.axis[1]
        best = None
        for z0, z1, r0, r1 in self.segments:
            m = (r1 - r0) / (z1 - z0)
            k0, k1 = r0 + m * (o[2] - z0), m * d[2]
            for s in quadratic(d[0] * d[0] + d[1] * d[1] - k1 * k1, ox * d[0] + oy * d[1] - k0 * k1,
                               ox * ox + oy * oy - k0 * k0):
                z = o[2] + d[2] * s
                if s > 0 and z0 <= z <= z1 and k0 + k1 * s >= 0 and (best is None or s < best[0]):
                    x, y = ox + d[0] * s, oy + d[1] * s
                    rho = max(1e-9, (x * x + y * y) ** 0.5)
                    best = (s, unit((x / rho, y / rho, -m)))
                    break
            for z, r, up in ((z1, r1, 1.0), (z0, r0, -1.0)):
                if abs(d[2]) < 1e-12:
                    continue
                s = (z - o[2]) / d[2]
                x, y = ox + d[0] * s, oy + d[1] * s
                if s > 0 and x * x + y * y <= r * r and (best is None or s < best[0]):
                    best = (s, (0.0, 0.0, up))
        if best is None:
            return None
        p = at_ray(o, d, best[0])
        material = self.paint(p, best[1], self.material) if self.paint else self.material
        return best[0], best[1], material


def trace(width, height, anchor, shapes, shadows=False):
    """Each pixel's nearest hit as (s, model normal, material, shadowed),
    or None: a frame of rays through `shapes`, each tried where its bounding
    sphere reaches the pixel."""
    out = [None] * (width * height)
    for shape in shapes:
        cx, cy = project(shape.centre)
        reach = shape.radius * 1.1547 + 1.5
        x0 = max(0, math.floor(anchor[0] + cx - reach))
        x1 = min(width - 1, math.ceil(anchor[0] + cx + reach))
        y0 = max(0, math.floor(anchor[1] + cy - reach))
        y1 = min(height - 1, math.ceil(anchor[1] + cy + reach))
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                o, d = ray(x, y, anchor)
                if not shape.near(o, d):
                    continue
                found = shape.hit(o, d)
                if found and (out[y * width + x] is None or found[0] < out[y * width + x][0]):
                    out[y * width + x] = found + (False,)
    if shadows:
        for i, hit in enumerate(out):
            if hit is None:
                continue
            x, y = i % width, i // width
            o, d = ray(x, y, anchor)
            p = at_ray(o, d, hit[0])
            start = (p[0] + hit[1][0] * 0.05, p[1] + hit[1][1] * 0.05, p[2] + hit[1][2] * 0.05)
            for shape in shapes:
                if shape.near(start, BAKE_MODEL) and shape.hit(start, BAKE_MODEL):
                    out[i] = hit[:3] + (True,)
                    break
    return out


def bake(normal):
    """The baked light on a model normal, 0 to 1."""
    return max(0.0, dot(to_view(normal), BAKE))


# ---- the pillar ----
#
# A column on a plinth, inside its cell's diamond: a square plinth and
# abacus along the ground's axes, and a turned base, shaft, necking and
# capital, all in the set's stone; a crack down the shaft and moss at the
# foot. It has no cut variant: it fades.
PILLAR_H = 112
PILLAR_PROFILE = [  # (z0, z1, r0, r1) in model units, the radius a ground half-size times √1.5
    (8.0, 10.0, 11.6, 11.6), (10.0, 11.5, 11.6, 10.6), (11.5, 13.0, 10.6, 9.2), (13.0, 14.0, 9.2, 8.6),
    (14.0, 66.0, 8.6, 8.0), (66.0, 67.5, 8.0, 9.0), (67.5, 69.0, 9.0, 8.4), (69.0, 72.0, 8.4, 9.6),
    (72.0, 76.0, 9.6, 12.2), (76.0, 78.5, 12.2, 13.0),
]


def pillar_shapes():
    plinth = 10.0 * G  # half-sizes in model units
    abacus = 8.9 * G
    return [
        Box("plinth", (-plinth, -plinth, 0.0), (plinth, plinth, 8.0)),
        Lathe("shaft", (0.0, 0.0), PILLAR_PROFILE),
        Box("abacus", (-abacus, -abacus, 78.5), (abacus, abacus, 86.5)),
    ]


def pillar_pixels():
    anchor = (32, PILLAR_H - 16)
    hits = trace(ISO_W, PILLAR_H, anchor, pillar_shapes(), shadows=True)
    colours, normals = [], []
    for i, hit in enumerate(hits):
        if hit is None:
            colours.append(CLEAR)
            normals.append(FLAT)
            continue
        s, normal, material, shadowed = hit
        x, y = i % ISO_W, i // ISO_W
        o, d = ray(x, y, anchor)
        p = at_ray(o, d, s)
        light = bake(normal) * (0.45 if shadowed else 1.0)
        level = 4.2 + 7.4 * light
        if normal[2] > 0.9:
            level = 9.6 + 1.6 * (0.45 if shadowed else 1.0)
        level += (fbm(p[0] + p[1], p[2], 811, 8, wrap_v=False) - 0.5) * 1.6
        grain = rand(x, y, 813)
        level += 0.8 if grain < 0.05 else -0.8 if grain > 0.95 else 0
        view = to_view(normal)
        if material == "shaft" and 14 < p[2] < 66:
            angle = math.atan2(p[1], p[0])
            # a crack runs down the shaft's lit side
            seam = -2.25 + 0.05 * math.sin(p[2] * 0.9) + 0.03 * (p[2] - 40) / 26
            if 30 < p[2] < 62 and abs(angle - seam) < 0.055:
                level = 2.4
            elif 30 < p[2] < 62 and 0 < angle - seam < 0.14:
                level += 1.2
            # drum joints
            if abs(p[2] - 40.5) < 0.6:
                level -= 2.6
            elif abs(p[2] - 41.5) < 0.5:
                level += 1.0
        if p[2] < 3.2 + 3.0 * fbm(p[0] + p[1], 0.0, 815, 4, wrap_v=False) and fbm(p[0] * 1.4, p[1] * 1.4 + p[2], 817, 4) > 0.42:
            m = fbm(p[0] * 2.0, p[1] * 2.0 + p[2], 819, 4)
            colours.append(from_ramp(MOSS, 1.2 + m * 3.6 + light * 1.2))
            normals.append(normal_bytes(*view))
            continue
        colours.append(stone(level))
        normals.append(normal_bytes(*view))
    return colours, normals


# ---- the brazier ----
#
# A fire bowl on a stand, inside its cell's diamond: a square stone foot,
# an iron stem with a knop, a hammered iron bowl with a rolled rim, and a
# heap of coals in it, their cracks and the bowl's lip glowing in the
# emissive mask. Three low tongues of flame lick over the coals.
BRAZIER_H = 64
IRON = [(18, 18, 22), (30, 30, 36), (44, 44, 52), (60, 60, 70), (80, 80, 92), (104, 102, 112)]
COAL = [(20, 16, 16), (34, 26, 24), (52, 38, 32)]
EMBERS = [(120, 34, 12), (196, 72, 18), (240, 128, 36), (255, 196, 84), (255, 240, 170)]
BRAZIER_STEM = [(7.0, 9.0, 3.6, 3.0), (9.0, 12.0, 3.0, 2.6), (12.0, 13.5, 2.6, 4.2), (13.5, 15.0, 4.2, 2.6),
                (15.0, 19.0, 2.6, 2.9), (19.0, 20.5, 2.9, 5.0)]
BOWL = [(20.5, 22.0, 5.0, 8.8), (22.0, 24.0, 8.8, 11.6), (24.0, 26.5, 11.6, 13.4), (26.5, 28.5, 13.4, 14.2),
        (28.5, 29.5, 14.2, 14.6), (29.5, 30.5, 14.6, 14.0)]
COAL_TOP = 30.0
FLAMES = [  # (x, base y, height, half width) in pixels of the tile
    (28.5, 14.0, 7.0, 2.0), (34.5, 14.5, 5.0, 1.6), (31.5, 12.5, 9.0, 2.3),
]


def brazier_shapes():
    foot = 6.2 * G
    return [
        Box("foot", (-foot, -foot, 0.0), (foot, foot, 7.0)),
        Lathe("iron", (0.0, 0.0), BRAZIER_STEM + BOWL),
        Ellipsoid("coal", (0.0, 0.0, COAL_TOP - 1.0), ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)),
                  (13.6, 13.6, 4.2)),
    ]


def coal_glow(p):
    """A coal's glow at model point p: 0 on a lump's dull top to 1 in the
    cracks between lumps, hotter toward the heap's middle."""
    best = []
    for i in range(-3, 4):
        for j in range(-3, 4):
            cu = i * 4.2 + 2.6 * (rand(i, j, 901) - 0.5)
            cv = j * 4.2 + 2.6 * (rand(i, j, 903) - 0.5)
            best.append((p[0] - cu) ** 2 + (p[1] - cv) ** 2)
    best.sort()
    edge = best[1] ** 0.5 - best[0] ** 0.5
    heat = max(0.0, 1.0 - ((p[0] ** 2 + p[1] ** 2) ** 0.5) / 15.0)
    crack_glow = max(0.0, 1.0 - edge / 1.3)
    return min(1.0, crack_glow * (0.55 + 0.6 * heat) + 0.25 * heat)


def brazier_images():
    """The brazier's colours, normals and emissive mask."""
    anchor = (32, BRAZIER_H - 16)
    hits = trace(ISO_W, BRAZIER_H, anchor, brazier_shapes(), shadows=True)
    colours, normals, glow = [], [], []
    for i, hit in enumerate(hits):
        x, y = i % ISO_W, i // ISO_W
        if hit is None:
            colours.append(CLEAR)
            normals.append(FLAT)
            glow.append(BLACK)
            continue
        s, normal, material, shadowed = hit
        o, d = ray(x, y, anchor)
        p = at_ray(o, d, s)
        light = bake(normal) * (0.5 if shadowed else 1.0)
        view = to_view(normal)
        emit = BLACK
        if material == "foot":
            level = 4.0 + 7.0 * light + (fbm(p[0] + p[1], p[2], 921, 4, wrap_v=False) - 0.5) * 1.4
            if p[2] > 6.0:
                level += 1.0
            colour = stone(level)
        elif material == "coal":
            heat = coal_glow(p)
            if heat > 0.55:
                k = min(len(EMBERS) - 1, round((heat - 0.55) / 0.45 * (len(EMBERS) - 1)))
                colour = EMBERS[k] + (255,)
                emit = tuple(round(c * (0.55 + 0.45 * heat)) for c in EMBERS[k]) + (255,)
            else:
                colour = from_ramp(COAL, 0.4 + light * 2.2)
                if heat > 0.3:
                    emit = tuple(round(c * (heat - 0.3) * 1.2) for c in EMBERS[1]) + (255,)
        else:
            rim = p[2] > 28.0
            level = 0.6 + light * 4.4 + (0.6 if rim else 0)
            dent = rand(round(math.atan2(p[1], p[0]) * 6), round(p[2] / 2), 931)
            level += 0.8 if dent < 0.12 else -0.6 if dent > 0.9 else 0
            colour = from_ramp(IRON, level)
            if rim and normal[2] > 0.5:
                emit = (70, 26, 6, 255)  # the coals light the lip
        colours.append(colour)
        normals.append(normal_bytes(*view))
        glow.append(emit)
    # low tongues of flame over the coals, drawn on the screen
    for fx, base, tall, half in FLAMES:
        for y in range(BRAZIER_H):
            for x in range(ISO_W):
                px, py = x + 0.5, y + 0.5
                t = (base - py) / tall
                if not 0 <= t <= 1:
                    continue
                width = half * (1 - t) ** 0.7 * (1 + 0.4 * math.sin(t * 6.0))
                lean_x = fx + 1.2 * t * t
                if abs(px - lean_x) <= width:
                    core = abs(px - lean_x) < width * 0.45 and t < 0.6
                    k = 4 if core else 3 if t < 0.5 else 2
                    colours[y * ISO_W + x] = EMBERS[k] + (255,)
                    normals[y * ISO_W + x] = FLAT
                    glow[y * ISO_W + x] = tuple(round(c * 0.95) for c in EMBERS[k]) + (255,)
    return colours, normals, glow


# ---- the walker ----
#
# An original hooded wanderer: a deep hood with a peak, a short cloak
# fastened by a brass clasp (the one warm accent), a tunic, trousers,
# boots and gloves, and a crooked staff in the right hand. It is a model of
# ellipsoids, capsules and an open cone (the cloak), posed per frame,
# turned to each facing and traced: shaded in a few steps of its
# materials' ramps from the baked light, outlined, and its normals kept for
# the map. Light materials let each prefab's tint read.
WALKER_FRAME = (48, 64)
WALKER_ANCHOR = (24, 60)
WALKER_FACINGS = {  # the screen direction faced, y down: `s` toward the viewer
    "e": (1, 0), "se": (1, 1), "s": (0, 1), "sw": (-1, 1),
    "w": (-1, 0), "nw": (-1, -1), "n": (0, -1), "ne": (1, -1),
}
WALKER_CLIPS = {"idle": (400, 2), "walk": (100, 6)}  # each frame's time in ms, and the frames
SHADOW = (0, 0, 0, 96)
OUTLINE = (20, 20, 28, 255)
WALKER_RAMPS = {
    "cloak": [(32, 36, 56), (54, 62, 92), (80, 92, 130), (108, 122, 164), (138, 152, 192)],
    "lining": [(30, 32, 42), (44, 48, 62), (62, 68, 84)],
    "hood_in": [(16, 16, 22), (26, 25, 32)],
    "face": [(24, 21, 25), (40, 33, 35), (62, 51, 49)],
    "tunic": [(32, 34, 40), (48, 52, 60), (66, 71, 80), (86, 92, 102)],
    "belt": [(26, 22, 22), (44, 38, 36), (64, 56, 52)],
    "trousers": [(30, 31, 40), (45, 48, 59), (62, 66, 79), (80, 84, 97)],
    "leather": [(26, 23, 24), (44, 39, 38), (64, 57, 53), (86, 77, 70)],
    "wood": [(44, 36, 32), (68, 56, 46), (96, 82, 66), (126, 110, 90)],
    "brass": [(104, 70, 26), (170, 120, 44), (226, 178, 84), (252, 228, 150)],
}
STRIDE = 6.0
# The walk's frames: hip height, sway (the upper body over the stance
# foot), each foot as (forward, lift, toe pitch) for the right then the
# left, the right arm's swing (-1 back to 1 forward) and the cloak's hem
# (side, back).
WALK_POSES = [
    (20.9, 0.0, (STRIDE, 0.0, 0.3), (-STRIDE, 0.6, -0.5), -1.0, (-1.0, -2.3)),
    (20.3, 0.45, (STRIDE / 3, 0.0, 0.0), (-STRIDE / 2, 2.6, -0.35), -0.5, (0.3, -1.6)),
    (21.5, 0.45, (-STRIDE / 3, 0.0, 0.0), (STRIDE / 3, 2.8, 0.1), 0.5, (1.4, -1.2)),
    (20.9, 0.0, (-STRIDE, 0.6, -0.5), (STRIDE, 0.0, 0.3), 1.0, (1.0, -2.3)),
    (20.3, -0.45, (-STRIDE / 2, 2.6, -0.35), (STRIDE / 3, 0.0, 0.0), 0.5, (-0.3, -1.6)),
    (21.5, -0.45, (STRIDE / 3, 2.8, 0.1), (-STRIDE / 3, 0.0, 0.0), -0.5, (-1.4, -1.2)),
]
IDLE_POSES = [0.0, 0.7]  # the breath: the upper body's drop
HIP_HALF, THIGH, SHIN, ANKLE = 2.3, 10.3, 9.6, 1.8


def knee(hip, ankle, out):
    """The knee of a two-bone leg from `hip` to `ankle`, bending toward
    `out`, in local terms."""
    dx = [ankle[i] - hip[i] for i in range(3)]
    dist = max(1e-6, dot(dx, dx) ** 0.5)
    reach = min(dist, THIGH + SHIN - 1e-3)
    along = (THIGH * THIGH - SHIN * SHIN + reach * reach) / (2 * reach)
    side = max(0.0, THIGH * THIGH - along * along) ** 0.5
    axis = [c / dist for c in dx]
    perp = [out[i] - dot(out, axis) * axis[i] for i in range(3)]
    perp = unit(perp)
    return tuple(hip[i] + axis[i] * along + perp[i] * side for i in range(3))


class Cloak(Shape):
    """The cloak: an open elliptic cone hung from the shoulders, its axis
    sheared as the hem swings, its front open below the clasp, its hem
    rippling, and its lining showing through the opening and under the hem."""

    def __init__(self, material, inner, frame, top, hem, a_top, a_hem, depth, swing, ripple, opening=None,
                 dip=1.6, folds=0.0):
        self.frame = frame  # (right, forward, origin): the local axes and the axis's foot
        self.top, self.hem, self.a_top, self.a_hem, self.k = top, hem, a_top, a_hem, depth
        self.swing, self.ripple, self.inner, self.opening = swing, ripple, inner, opening
        self.dip, self.folds = dip, folds  # the hem's rise in front, and the folds' depth
        right, forward, origin = frame
        centre = (origin[0], origin[1], (top + hem) / 2)
        super().__init__(material, centre, max(a_hem, (top - hem) / 2) + 4.0)

    def hit(self, o, d):
        right, forward, origin = self.frame
        lo = (dot((o[0] - origin[0], o[1] - origin[1], 0.0), right), dot((o[0] - origin[0], o[1] - origin[1], 0.0), forward), o[2])
        ld = (dot((d[0], d[1], 0.0), right), dot((d[0], d[1], 0.0), forward), d[2])
        span = self.top - self.hem
        g = (self.a_hem - self.a_top) / span
        sr, sf = self.swing[0] / span, self.swing[1] / span
        # the axis at height z: (sr, sf) × (top − z); the half-width a(z)
        x0 = lo[0] - sr * (self.top - lo[2])
        x1 = ld[0] + sr * ld[2]
        y0 = (lo[1] - sf * (self.top - lo[2])) / self.k
        y1 = (ld[1] + sf * ld[2]) / self.k
        a0 = self.a_top + g * (self.top - lo[2])
        a1 = -g * ld[2]
        for n, s in enumerate(quadratic(x1 * x1 + y1 * y1 - a1 * a1, x0 * x1 + y0 * y1 - a0 * a1,
                                        x0 * x0 + y0 * y0 - a0 * a0)):
            if s <= 0:
                continue
            z = lo[2] + ld[2] * s
            if z > self.top:
                continue
            xr, yf, a = x0 + x1 * s, y0 + y1 * s, a0 + a1 * s
            if a <= 0:
                continue
            theta = math.atan2(xr, yf)
            w = (self.top - z) / span
            hem = (self.hem + self.dip * math.cos(theta) + 0.7 * math.sin(3 * theta + self.ripple)
                   + 0.45 * math.sin(8 * theta + 1.3 * self.ripple))
            if z < hem:
                continue
            if self.opening and abs(theta) < self.opening[0] + self.opening[1] * w:
                continue
            gz = xr * sr + yf * sf / self.k + a * g
            nr, nf = xr, yf / self.k
            if self.folds:
                turn = self.folds * math.sin(7 * theta + 0.8 + 0.5 * self.ripple) * (0.35 + 0.65 * w)
                c, s_ = math.cos(turn), math.sin(turn)
                nr, nf = nr * c - nf * s_, nr * s_ + nf * c
            local_n = (nr, nf, gz)
            normal = unit(tuple(local_n[0] * right[i] + local_n[1] * forward[i] for i in range(2)) + (local_n[2],))
            if n == 1 or dot(normal, d) > 0:
                return s, (-normal[0], -normal[1], -normal[2]), self.inner
            return s, normal, self.material
        return None


def walker_shapes(clip, frame, facing):
    """The walker's shapes in model terms, posed for `clip`'s `frame` and
    turned to `facing`."""
    sx, sy = WALKER_FACINGS[facing]
    fx, fy = sy + sx / 2, sy - sx / 2
    length = (fx * fx + fy * fy) ** 0.5
    fx, fy = fx / length, fy / length
    right, forward = (-fy, fx, 0.0), (fx, fy, 0.0)

    def at(p):
        lr, lf, lz = p
        return (lr * right[0] + lf * forward[0], lr * right[1] + lf * forward[1], lz)

    if clip == "walk":
        hz, sway, foot_r, foot_l, arm, (side, back) = WALK_POSES[frame]
        breath, lean_f = 0.0, 0.9
    else:
        hz, sway, foot_r, foot_l, arm, (side, back) = 21.3, 0.0, (0.9, 0.0, 0.0), (-0.7, 0.0, 0.0), 0.0, (0.0, -0.4)
        breath, lean_f = IDLE_POSES[frame], 0.0
    sh = hz + 11.8 - breath  # the shoulders
    up = sway * 1.3, lean_f  # the upper body's shift
    shapes = []
    shapes.append(Ellipsoid("tunic", at((sway, 0.0, hz + 1.0)), (right, forward, (0.0, 0.0, 1.0)), (4.1, 3.0, 3.4),
                            paint=lambda q, m: "belt" if hz + 0.6 < q[2] * 3.4 + hz + 1.0 < hz + 1.8 else m))
    shapes.append(Ellipsoid("tunic", at((up[0], up[1] * 0.6, hz + 6.6 - breath * 0.6)), (right, forward, (0.0, 0.0, 1.0)),
                            (4.5, 3.1, 6.6),
                            paint=lambda q, m: "belt" if hz + 0.6 < q[2] * 6.6 + hz + 6.6 - breath * 0.6 < hz + 1.8 else m))
    # the tunic's skirt, closed, to the knee
    skirt_top, skirt_hem = hz + 1.6, hz - 7.6
    shapes.append(Cloak("tunic", "trousers", (right, forward, at((sway, 0.0, 0.0))), skirt_top, skirt_hem, 4.3, 5.7,
                        0.82, (side * 0.35, back * 0.3), frame * 1.1, dip=0.4, folds=0.25))
    # legs and boots
    for sign, (f_fwd, lift, pitch) in ((1, foot_r), (-1, foot_l)):
        hip = (sign * HIP_HALF + sway * 0.5, 0.0, hz - 0.4)
        ankle = (sign * (HIP_HALF + 0.3), f_fwd, ANKLE + lift)
        kn = knee(hip, ankle, (0.0, 1.0, 0.0))
        shapes.append(Capsule("trousers", at(hip), at(kn), 2.0))
        shapes.append(Capsule("trousers", at(kn), at(ankle), 1.6,
                              paint=lambda p, k, m: "leather" if p[2] < ANKLE + 4.6 + (k * 0) else m))
        cp, sp = math.cos(pitch), math.sin(pitch)
        toe = (ankle[0], ankle[1] + 3.2 * cp, ankle[2] - 0.5 + 3.2 * sp)
        heel = (ankle[0], ankle[1] - 1.0 * cp, ankle[2] - 0.3 - 1.0 * sp)
        if pitch < 0:  # toe-off: the toe stays down, the heel rises
            drop = toe[2] - 1.2
            toe, heel = (toe[0], toe[1], toe[2] - drop), (heel[0], heel[1], heel[2] - drop)
        shapes.append(Capsule("leather", at(heel), at(toe), 1.65))
    # arms: the left under the cloak, the right holding the staff
    for sign in (1, -1):
        swing = arm if sign == 1 else -arm
        shoulder = (sign * 4.6 + up[0], up[1], sh - 1.0)
        if sign == 1:
            hand = (5.8 + up[0], 6.2 + swing * 1.3 + up[1], sh - 7.6)
            elbow = (6.8 + up[0], 2.6 + swing * 0.6 + up[1], sh - 5.4)
        else:
            hand = (-5.4 + up[0], 0.6 + swing * 1.8 + up[1], sh - 10.6)
            elbow = (-5.8 + up[0], -0.2 + swing * 0.7 + up[1], sh - 5.8)
        shapes.append(Capsule("tunic", at(shoulder), at(elbow), 1.5))
        shapes.append(Capsule("tunic", at(elbow), at(hand), 1.35))
        shapes.append(sphere("leather", at(hand), 1.5))
        if sign == 1:
            grip = hand
    # the staff through the right hand, its crook forward
    tilt = unit((0.06, -0.10 - arm * 0.09, 1.0))
    bottom_k = (grip[2] - 0.5) / tilt[2]
    top_k = (51.0 - grip[2]) / tilt[2]
    bottom = tuple(grip[i] - tilt[i] * bottom_k for i in range(3))
    top = tuple(grip[i] + tilt[i] * top_k for i in range(3))
    shapes.append(Capsule("wood", at(bottom), at(top), 0.85))
    knob = (top[0], top[1], top[2] + 0.2)
    shapes.append(sphere("wood", at(knob), 1.25))
    bend = [(0.1, 0.9, 2.2), (0.3, 2.4, 3.2), (0.5, 3.9, 2.6), (0.6, 4.6, 1.0)]
    last = knob
    for i, (dr, df, dz) in enumerate(bend):
        point = (top[0] + dr, top[1] + df, top[2] + dz)
        shapes.append(Capsule("wood", at(last), at(point), 0.85 if i < 2 else 0.75))
        last = point
    # the mantle over the shoulders, the clasp, the cloak
    mantle_c = (up[0], up[1] - 0.3, sh - 0.4)
    shapes.append(Ellipsoid("cloak", at(mantle_c), (right, forward, (0.0, 0.0, 1.0)), (6.9, 4.9, 3.9)))
    shapes.append(sphere("brass", at((up[0], up[1] - 0.3 + 4.7, sh + 0.1)), 1.05))
    shapes.append(Cloak("cloak", "lining", (right, forward, at((up[0], up[1] - 0.3, 0.0))), sh - 0.6, hz - 2.6,
                        6.3, 8.6, 0.8, (side, back), frame * 1.05, opening=(0.34, 0.5), dip=1.9, folds=0.45))
    bag = (-5.0 + sway * 0.6, -0.9, hz - 0.2)
    shapes.append(Ellipsoid("leather", at(bag), (right, forward, (0.0, 0.0, 1.0)), (1.5, 2.6, 2.3)))
    shapes.append(Capsule("belt", at((3.2 + up[0], up[1] + 2.9, sh - 1.6)), at((-3.6 + sway, 2.5, hz + 3.0)), 0.5))
    # the head in the hood, its face in shadow; the hood's peak behind
    head = (up[0] * 1.1, up[1] * 1.2 - 0.8, sh + 6.5)
    shapes.append(sphere("face", at(head), 2.9))
    hood_c = (head[0], head[1] + 0.5, head[2] + 0.9)
    shapes.append(Ellipsoid("cloak", at(hood_c), (right, forward, (0.0, 0.0, 1.0)), (4.4, 5.2, 5.2),
                            cut=lambda q: q[1] > 0.05 and (q[0] / 0.74) ** 2 + ((q[2] + 0.1) / 0.74) ** 2 < 1,
                            inner="hood_in"))
    peak1 = (hood_c[0], hood_c[1] - 3.8, hood_c[2] + 1.6)
    peak2 = (hood_c[0], hood_c[1] - 5.5, hood_c[2] - 1.2)
    peak3 = (hood_c[0] + side * 0.2, hood_c[1] - 5.9 + back * 0.15, hood_c[2] - 5.2)
    shapes.append(Capsule("cloak", at(peak1), at(peak2), 1.3))
    shapes.append(Capsule("cloak", at(peak2), at(peak3), 0.85))
    return shapes


def shadowed(x, y):
    """Whether pixel (x, y) of a walker frame lies in its shadow, an
    ellipse 16 × 8 about the anchor."""
    ax, ay = WALKER_ANCHOR
    return ((x + 0.5 - ax) / 8) ** 2 + ((y + 0.5 - ay) / 4) ** 2 <= 1


def walker_frame(clip, frame, facing):
    """A frame's colours and normals, row-major, 48 × 64."""
    width, height = WALKER_FRAME
    hits = trace(width, height, WALKER_ANCHOR, walker_shapes(clip, frame, facing))
    colours = [CLEAR] * (width * height)
    normals = [FLAT] * (width * height)
    for y in range(height):
        for x in range(width):
            if shadowed(x, y):
                colours[y * width + x] = SHADOW
    inside = [hit is not None for hit in hits]
    for i, hit in enumerate(hits):
        if hit is None:
            continue
        s, normal, material, _ = hit
        view = to_view(normal)
        ramp = WALKER_RAMPS[material]
        light = max(0.0, min(1.0, 0.22 + 0.85 * dot(view, BAKE)))
        level = min(len(ramp) - 1, int(light * len(ramp)))
        # a part behind a nearer one, at its edge, takes a line
        x, y = i % width, i // width
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < width and 0 <= ny < height:
                other = hits[ny * width + nx]
                if other is not None and other[0] < s - 3.0:
                    level = 0 if material != "brass" else level
                    break
        colours[i] = ramp[level] + (255,)
        normals[i] = normal_bytes(*view)
    for y in range(height):
        for x in range(width):
            i = y * width + x
            if inside[i]:
                continue
            out = [(dx, dy) for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1))
                   if 0 <= x + dx < width and 0 <= y + dy < height and inside[(y + dy) * width + x + dx]]
            if out:
                colours[i] = OUTLINE
                ox = -sum(dx for dx, _ in out)
                oy = -sum(dy for _, dy in out)
                normals[i] = normal_bytes(ox, oy, 1.2)
    return colours, normals


def sheet_pixels(frames):
    """Frames side by side, each 48 × 64, as one row-major image."""
    width, height = WALKER_FRAME
    out = []
    for y in range(height):
        for frame in frames:
            out.extend(frame[y * width:(y + 1) * width])
    return out


def clip_json(sheet, count, ms):
    """A looping clip of a sheet's first `count` frames, `ms` each."""
    frames = ",\n".join(
        f'    {{ "sprite": "{sheet}_{n}", "duration_ms": {ms} }}' for n in range(count)
    )
    return f'{{\n  "looping": true,\n  "frames": [\n{frames}\n  ]\n}}\n'.encode()


def cached(make):
    """`make()`, run once however many files read it."""
    store = []

    def get():
        if not store:
            store.append(make())
        return store[0]

    return get


for _n in range(len(FLOORS)):
    _floor = cached(lambda n=_n: floor_pixels(n))
    OUTPUTS[f"iso/floor_{_n}.png"] = lambda f=_floor: png_bytes(ISO_W, FLOOR_H, f()[0])
    OUTPUTS[f"iso/floor_{_n}_n.png"] = lambda f=_floor: png_bytes(ISO_W, FLOOR_H, f()[1])
for _name, (_height, _rise) in {"wall_0": (96, 64), "wall_1": (96, 64), "wall_cut": (48, CUT_RISE)}.items():
    _block = cached(lambda name=_name, height=_height, rise=_rise: block_pixels(name, height, rise))
    OUTPUTS[f"iso/{_name}.png"] = lambda b=_block, h=_height: png_bytes(ISO_W, h, b()[0])
    OUTPUTS[f"iso/{_name}_n.png"] = lambda b=_block, h=_height: png_bytes(ISO_W, h, b()[1])
_pillar = cached(pillar_pixels)
OUTPUTS["iso/pillar.png"] = lambda: png_bytes(ISO_W, PILLAR_H, _pillar()[0])
OUTPUTS["iso/pillar_n.png"] = lambda: png_bytes(ISO_W, PILLAR_H, _pillar()[1])
_brazier = cached(brazier_images)
OUTPUTS["iso/brazier.png"] = lambda: png_bytes(ISO_W, BRAZIER_H, _brazier()[0])
OUTPUTS["iso/brazier_n.png"] = lambda: png_bytes(ISO_W, BRAZIER_H, _brazier()[1])
OUTPUTS["iso/brazier_e.png"] = lambda: png_bytes(ISO_W, BRAZIER_H, _brazier()[2])
WALKER_FRAMES = {}  # (clip, facing): its frames' colours and normals, made once
for _clip, (_ms, _count) in WALKER_CLIPS.items():
    for _facing in WALKER_FACINGS:
        _sheet = f"walker_{_clip}_{_facing}"
        _frames = cached(lambda clip=_clip, facing=_facing, count=_count: [
            walker_frame(clip, n, facing) for n in range(count)
        ])
        WALKER_FRAMES[_clip, _facing] = _frames
        _width = WALKER_FRAME[0] * _count
        OUTPUTS[f"iso/{_sheet}.png"] = lambda f=_frames, w=_width: png_bytes(
            w, WALKER_FRAME[1], sheet_pixels([frame[0] for frame in f()])
        )
        OUTPUTS[f"iso/{_sheet}_n.png"] = lambda f=_frames, w=_width: png_bytes(
            w, WALKER_FRAME[1], sheet_pixels([frame[1] for frame in f()])
        )
        OUTPUTS[f"iso/{_sheet}.json"] = (
            lambda sheet=_sheet, ms=_ms, count=_count: clip_json(f"iso_{sheet}", count, ms)
        )


# ---- the `hand` family (redo 8.3) ----
#
# The walker again as one Aseprite file, `hand/walker.aseprite`, listed as
# `hand_walker`, which the engine reads as it is (`D-336`). It is written
# from the walker's frames above, so its frames, clips and anchor are the
# locked sheets', and nothing in `iso/` changes:
#
# - RGBA at 48 × 64, its 64 frames clip by clip and facing by facing,
#   `idle_e` to `walk_ne`, each at its clip's duration, a tag a clip;
# - the opaque pixels on a `body` layer over a `shade` layer holding the
#   shadow, the same ellipse each frame, so the two compose to the sheets'
#   cells exactly; frame 1's shade links frame 0's, the file's one linked
#   cel;
# - a hidden `guide` layer on top, a magenta grid every 8 px that the
#   engine must not draw;
# - slices: `anchor` with its pivot at (24, 60), `hurt` a box over the body
#   and `head` a point at the hood (the engine takes a point and a box from
#   every slice but `anchor`, so `hurt` has a point and `head` a box too).
#
# Each frame must split into the two layers: every pixel opaque, or the
# shade's own (the shadow inside the ellipse, clear outside it); a redraw
# that breaks that stops the run, naming the pixel.
#
# It is not locked: an asset session may redraw it.
HAND = SPRITES / "hand"
WALKER_HURT = (14, 12, 20, 48)  # x, y, width, height
WALKER_HEAD = ((20, 10, 8, 8), (4, 4))  # its bounds, and the point from their origin
GUIDE = (255, 0, 255, 255)


def cel_of(layer, pixels, keep):
    """Layer `layer`'s cel of the pixels of `pixels`, a walker frame's
    size, that `keep` takes, cropped to their bounds, the rest clear; None
    when it takes none, so the frame has no cel on the layer."""
    width, _ = WALKER_FRAME
    kept = [i for i, pixel in enumerate(pixels) if keep(pixel)]
    if not kept:
        return None
    xs = [i % width for i in kept]
    ys = [i // width for i in kept]
    x0, y0, x1, y1 = min(xs), min(ys), max(xs) + 1, max(ys) + 1
    data = bytearray()
    for y in range(y0, y1):
        for x in range(x0, x1):
            pixel = pixels[y * width + x]
            data.extend(pixel if keep(pixel) else CLEAR)
    return aseprite.Cel(layer, x0, y0, x1 - x0, y1 - y0, bytes(data))


def split(colours, what):
    """Holds a walker frame to the two layers: each pixel opaque, for the
    body, or the shade's own beneath it."""
    width, _ = WALKER_FRAME
    for i, pixel in enumerate(colours):
        x, y = i % width, i // width
        under = SHADOW if shadowed(x, y) else CLEAR
        if pixel[3] != 255 and pixel != under:
            raise ValueError(f"{what}: pixel ({x}, {y}) is {pixel}, neither opaque nor the shade's {under}")


def walker_aseprite():
    """The walker's Aseprite file's bytes."""
    width, height = WALKER_FRAME
    every = [(x, y) for y in range(height) for x in range(width)]
    shade = cel_of(0, [SHADOW if shadowed(x, y) else CLEAR for x, y in every], lambda p: p[3] > 0)
    guide = cel_of(2, [GUIDE if x % 8 == 0 or y % 8 == 0 else CLEAR for x, y in every],
                   lambda p: p[3] > 0)
    layers = [aseprite.Layer("shade"), aseprite.Layer("body"), aseprite.Layer("guide", visible=False)]
    frames, tags = [], []
    for clip, (ms, _) in WALKER_CLIPS.items():
        for facing in WALKER_FACINGS:
            start = len(frames)
            for n, (colours, _) in enumerate(WALKER_FRAMES[clip, facing]()):
                split(colours, f"walker {clip}_{facing} frame {n}")
                under = aseprite.Link(0, shade.x, shade.y, 0) if len(frames) == 1 else shade
                body = cel_of(1, colours, lambda p: p[3] == 255)
                cels = [cel for cel in (under, body, guide) if cel is not None]
                frames.append(aseprite.Frame(ms, cels))
            tags.append(aseprite.Tag(f"{clip}_{facing}", start, len(frames) - 1))
    slices = [
        aseprite.Slice("anchor", (0, 0, width, height), WALKER_ANCHOR),
        aseprite.Slice("hurt", WALKER_HURT),
        aseprite.Slice("head", *WALKER_HEAD),
    ]
    return aseprite.write(width, height, layers, frames, tags, slices)


OUTPUTS["hand/walker.aseprite"] = walker_aseprite


# ---- the `house` family (redo 8.13) ----
#
# The `house` sketch's placeholders, listed as `house_<name>` and lit
# through a normal map of each image's size, drawn flat in the `iso`
# family's terms: a stair of four steps rising a storey (64 px) toward the
# cell's -y side, a ladder standing a storey tall, the hatch over it (a
# floor, 64 x 32) and a roof slab 16 px thick. They are not locked: an asset
# session redraws them from a brief (the floors plan's Q12).
HOUSE = SPRITES / "house"
STOREY = 64  # a storey's rise in px: an isometric room's default, twice its 32 px cell
WOOD = [(40, 26, 18), (56, 37, 25), (74, 50, 33), (92, 63, 41), (112, 78, 51), (134, 95, 63),
        (158, 114, 76), (182, 136, 92)]
CLAY = [(62, 26, 21), (84, 36, 28), (108, 48, 35), (132, 62, 43), (156, 78, 53), (180, 96, 65)]
STEPS = 4


def stair_point(x, y):
    """The face of the stair nearest the viewer under pixel (x, y)'s centre,
    as (face, u, v, z) in ground units and px up, or None. Step k covers v
    from 8k to 8k + 8 at 64 - 16k px; its riser faces +y (the tile's left)
    and the steps' side faces +x (its right)."""
    sx, row = x + 0.5 - 32, y + 0.5
    ground = STOREY + FLOOR_H - 16 - 16  # the ground diamond's top vertex row
    hits = []
    for k in range(STEPS):
        top = STOREY - 16 * k
        u, v = ground_of(x, y, ground - top)
        if 0 <= u < 32 and 8 * k <= v < 8 * k + 8:
            hits.append((u + v, "top", u, v, top))
        v = 8 * k + 8
        u = v + sx
        z = ground + (u + v) / 2 - row
        if 0 <= u < 32 and top - 16 <= z < top:
            hits.append((u + v, "left", u, v, z))
    u = 32
    v = u - sx
    z = ground + (u + v) / 2 - row
    if 0 <= v < 32 and 0 <= z < STOREY - 16 * int(v // 8):
        hits.append((u + v, "right", u, v, z))
    if not hits:
        return None
    _, face, u, v, z = max(hits, key=lambda hit: (hit[0], hit[1] == "top"))
    return face, u, v, z


def stair_pixels():
    """The stair: pale treads with a lit nosing, mid risers and a dark side."""
    colours, normals = [], []
    for y in range(STOREY + FLOOR_H):
        for x in range(ISO_W):
            point = stair_point(x, y)
            if point is None:
                colours.append(CLEAR)
                normals.append(FLAT)
                continue
            face, u, v, z = point
            grain = 0.6 * (rand(int(u // 4), int(v), 811) - 0.5)
            if face == "top":
                level = 6.4 + grain + (0.8 if v % 8 >= 6.5 else 0.0)
            elif face == "left":
                level = 4.2 + grain - (0.9 if z % 16 < 1.5 else 0.0)
            else:
                level = 2.4 + grain - (1.0 if z % 16 < 1.0 else 0.0)
            colours.append(from_ramp(WOOD, level))
            normals.append(normal_bytes(*FACE_NORMALS[face]))
    return colours, normals


def ladder_pixels():
    """The ladder: two rails and a rung every 12 px on the cell's middle,
    facing +y, a storey tall."""
    colours, normals = [], []
    ground = STOREY + FLOOR_H - 32  # the ground diamond's top vertex row
    for y in range(STOREY + FLOOR_H):
        for x in range(ISO_W):
            v = 16
            u = v + x + 0.5 - 32
            z = ground + (u + v) / 2 - (y + 0.5)
            rail = 8 <= u < 11 or 21 <= u < 24
            rung = 11 <= u < 21 and z % 12 >= 8.5 and z < STOREY - 2
            if 0 <= z < STOREY and (rail or rung):
                colours.append(from_ramp(WOOD, (5.2 if rail else 4.0) + 0.5 * rand(int(z), 907)))
                normals.append(normal_bytes(*FACE_NORMALS["left"]))
            else:
                colours.append(CLEAR)
                normals.append(FLAT)
    return colours, normals


def hatch_pixels():
    """The hatch: a floor's diamond of planks along u in a dark frame, an
    iron ring near its +y edge."""
    colours, normals = [], []
    for y in range(FLOOR_H):
        for x in range(ISO_W):
            if abs(x + 0.5 - 32) / 32 + abs(y + 0.5 - 16) / 16 >= 1:
                colours.append(CLEAR)
                normals.append(FLAT)
                continue
            u, v = ground_of(x, y, 0)
            frame = min(u, v, 32 - u, 32 - v) < 3
            seam = (u - 3) % 6.5 < 0.9
            ring = 1.6 <= math.hypot(u - 16, v - 24) < 3.0
            if ring:
                colour = stone(5)
            elif frame:
                colour = from_ramp(WOOD, 1.6 + 0.5 * rand(int(u), int(v), 913))
            else:
                colour = from_ramp(WOOD, (2.6 if seam else 4.6) + 0.6 * (rand(int((u - 3) // 6.5), int(v // 3), 917) - 0.5))
            colours.append(colour)
            normals.append(FLAT)
    return colours, normals


def roof_pixels():
    """The roof slab: clay courses every 6 ground units along v on its top,
    darker sides."""
    colours, normals = [], []
    height = FLOOR_H + 16
    for y in range(height):
        for x in range(ISO_W):
            point = block_point(x, y, height, 16)
            if point is None:
                colours.append(CLEAR)
                normals.append(FLAT)
                continue
            face, p, q = point
            if face == "top":
                level = 4.2 + (-1.4 if q % 6 < 1.0 else 0.0) + 0.6 * (rand(int(p // 5), int(q // 6), 929) - 0.5)
            elif face == "left":
                level = 2.6 + (-0.8 if q % 8 < 1.0 else 0.0)
            else:
                level = 1.4 + (-0.6 if q % 8 < 1.0 else 0.0)
            colours.append(from_ramp(CLAY, level))
            normals.append(normal_bytes(*FACE_NORMALS[face]))
    return colours, normals


for _name, (_make, _height) in {
    "stair": (stair_pixels, STOREY + FLOOR_H),
    "ladder": (ladder_pixels, STOREY + FLOOR_H),
    "hatch": (hatch_pixels, FLOOR_H),
    "roof": (roof_pixels, FLOOR_H + 16),
}.items():
    _house = cached(_make)
    OUTPUTS[f"house/{_name}.png"] = lambda h=_house, height=_height: png_bytes(ISO_W, height, h()[0])
    OUTPUTS[f"house/{_name}_n.png"] = lambda h=_house, height=_height: png_bytes(ISO_W, height, h()[1])


# The `iso` family as the owner accepted it in the view's asset session
# (2026-12-05), locked by each file's SHA-256 (`D-223`'s pattern): a run,
# writing or `--check`, that would change a locked file (a byte changed, a
# file gained or lost) fails before it writes, naming the files, and
# `--check` holds the tree's files to the same bytes. Redrawing the family
# starts from the owner's unlock: this table emptied.
LOCKED = {
    "iso/brazier.png": "aa9d7eff4e93734fd4c4860ce70d6149964fb4fd17fb4dfb33eb684a17014178",
    "iso/brazier_e.png": "3eed968d5e862e8edf53498aaa831c450bb56a32ca626dc7063d24620f7d92cf",
    "iso/brazier_n.png": "43189978c308f2fb8c658712b32f7418b7b5d113d09b645bb4be8311dd5ca280",
    "iso/floor_0.png": "4e07a9ea4f3f2acdc42f73b2c0d82216a5bfa888a69e813f0d403d980c77f827",
    "iso/floor_0_n.png": "a4d59836e69c7b711656e9e632bd5004abfc485ca168d6582ddeefee938c7245",
    "iso/floor_1.png": "07f114b044ad904a5cf025454412c7c67c4d3b11251280481491a62928f5211b",
    "iso/floor_1_n.png": "ac1b7162cec8ac7f20bc3ea57c90d18cfe650f5b5dbac4cae6b7ea0ac4978ef7",
    "iso/floor_2.png": "0760f098afad28307a74eade13a2424fb91c79adee14cf29c29ee8491cefa5af",
    "iso/floor_2_n.png": "19f5eada16ffeb9aea2c2c5ac6d07d27c6a1f8c5f10368736628eb7da4c46fc6",
    "iso/floor_3.png": "3db3c4653807485d170f7da51ca302811c464cdbf10a7b7135d01975975334a0",
    "iso/floor_3_n.png": "f12c97504454654bee2de9f1bb2bc5acd747ac81ce9386687a32a45fa06c9fcb",
    "iso/pillar.png": "049fb19099208e35921f61b90ad05bfee8d3d9ca0d404a0fea0357d1df1c0853",
    "iso/pillar_n.png": "90b86c35acc378742be7576a9d78c96ebf34fd4702f95801500f3bcfdda26506",
    "iso/walker_idle_e.json": "bbba6cd8b2553fe7bda9ceb30caf2c562fa18d2c779b8928b8aa400abca2be8d",
    "iso/walker_idle_e.png": "d23082f46cd8fa9cbf4fba540c35f16bbb344395b9d124fe5e071d9e3c255866",
    "iso/walker_idle_e_n.png": "02a6f8614958068d8b41df6da5378fd039657b24452af2a5261b556f23b9eb59",
    "iso/walker_idle_n.json": "284d615df5fb6aeb41ace79fca6d6e741e2bba0d7f02da91415f0e23d144cb43",
    "iso/walker_idle_n.png": "bcd54f29aff4d0a548100b70ba855f965d6661ae51a0be2f4ebc4a411366c03e",
    "iso/walker_idle_n_n.png": "6d0380b5abd3897c13aa6352fcadf0845537de485dc244301e514a9737a834e3",
    "iso/walker_idle_ne.json": "1e43c78dfcc73fabcd4f5d4097a303354ef767240f78e4518af28091fea1a8d6",
    "iso/walker_idle_ne.png": "6bddde60cf9e9e20858502b1a3146909651ecbda990b0553aa7a71fca6330046",
    "iso/walker_idle_ne_n.png": "a7deccd022e2264747dca122986ca0eeec3b967f28c7084ebf71af2b51751cfc",
    "iso/walker_idle_nw.json": "4e385694c211b0b506f67405a12d2e857ec8110d3c7482270d8b8654e94359a8",
    "iso/walker_idle_nw.png": "1bb093ee02bbfba791f75d44c00701ca6ba2d64c1dd0725160950cc0b9e2fa5a",
    "iso/walker_idle_nw_n.png": "0942bd50e352c43ae6c87fda4c814479a65d5ec36ad95416338067c9b1897e68",
    "iso/walker_idle_s.json": "3a54548b60a3ef7b32e2e61686364eb45d2a0d4f13c8944efbe5fb37d4529192",
    "iso/walker_idle_s.png": "bc28adabe77b05a334442a45fa45090ad7c5deb43f9a08609414b5cff8ea06dc",
    "iso/walker_idle_s_n.png": "197e475e5bda8627c2fb0d11845deeb7eb98f8dd3dcb4c77456f33ab73e3f99c",
    "iso/walker_idle_se.json": "af444cb2aeedce68338f4d6f47ab6adee1a9d79c80c30abeecaf296ee039609e",
    "iso/walker_idle_se.png": "e40e8069dd36c2370779f8cc15971c4d3488af80a2a018ef3d2ca239f3697146",
    "iso/walker_idle_se_n.png": "9bda2b26960eae4bc34b7022348148bf1de5d3c879d49bd544d7cef966ff8057",
    "iso/walker_idle_sw.json": "36e9eec253c626f9c0260bfcda5ea5d53a1698c39ab47eb20172d05c04b3af7f",
    "iso/walker_idle_sw.png": "13249dc647e06b6833b05dabc008c65222cee8c5335bc55686ffceb41c8395f2",
    "iso/walker_idle_sw_n.png": "6ceea4f6bc32af4fe958577a1ba788f999f01e09e21e815bb7b5928d47f568bf",
    "iso/walker_idle_w.json": "4bb5022a69aa3f4f1ddbd718b1dc18ab92f7d8564449bbf808cd8570078052cc",
    "iso/walker_idle_w.png": "0a17d9efb39357ec453e702aaf1ce58e85ae2d4eb3e97d59de82f993a4dd214e",
    "iso/walker_idle_w_n.png": "482fcb9e38ce92b70ec9e9e66f40a10bb6cda20ab632e49defc3929c60734999",
    "iso/walker_walk_e.json": "a51e2e5f4df3bb4be9a453dc14575fd3a3a95fc0685bfb7bff4e631d81be17b2",
    "iso/walker_walk_e.png": "a5ae818c2f565f1d5c4b53398c1998c7c6fefb86fd2568cb198261dc346a1a38",
    "iso/walker_walk_e_n.png": "cdc685c3ab7f9eb89f93fb4a4b6b168641713732e4f72bdba707df0ea4923015",
    "iso/walker_walk_n.json": "e8e63e42ca0bfdec393e189ece6063ef2bd34aa828ae1d892b66033322da31a4",
    "iso/walker_walk_n.png": "e4c59c114ad16acc4fccafc050b9321100c5ae4a958edcbdf3b9013bb2f75a1c",
    "iso/walker_walk_n_n.png": "9c0af04cb43e23fce4fd689095ad99564e7b6463b54bf1afe0df1d0269313b81",
    "iso/walker_walk_ne.json": "1026031a796314641151a33f9ffc14135008be2a1fc01e45a5e8f0f6ae29d61b",
    "iso/walker_walk_ne.png": "4967a7792d0187e4862c2316f3a9db330ad6721441551547ad8dde9e2b77275a",
    "iso/walker_walk_ne_n.png": "bc8f10975ae70f982e95b5559d22ff985f406d847019f4553a8dd21b3e775b42",
    "iso/walker_walk_nw.json": "250aa21efe13cd3358b64d6bdb342cce88de5d78ee4545f1f5f223f023f94b85",
    "iso/walker_walk_nw.png": "9c2c8ba047ad3357e8597b3448afbe0ad3439ba657f51ee70dc09c5e125e1df9",
    "iso/walker_walk_nw_n.png": "d16dd7db26dbcdff710f43ceb56f92ed2573a619b10ca994e2c9860a1308a8ee",
    "iso/walker_walk_s.json": "3e60b2ceaf6a58b3c7d8bff87e23a7d2dd7197c3c501bfb7e806cb05b9f485b1",
    "iso/walker_walk_s.png": "2b449cc54c93c1c24eff4fbda1fad917fe947ef8da974649bd6235cd192c0cad",
    "iso/walker_walk_s_n.png": "84c14b17761befc7c09ca6d1ce8708ff1bbb7d96bd0d5a0beb72f6edd6c9667d",
    "iso/walker_walk_se.json": "8c7aa83a9e6d1c4f6b11662aca35d416c36749b7331b8cb05d51b5c8ee9d65c4",
    "iso/walker_walk_se.png": "74c3853b9fb89513d465335b2f6cc99265b74ca0c3165484db5d2730e0ad8dbd",
    "iso/walker_walk_se_n.png": "f9f58c3df4e28ce2ea782f53f0284c2c43317afe200efab84f42ffb99b34f8ed",
    "iso/walker_walk_sw.json": "18bca3c807c8c583ef4e218782ab48ce4da179565dafdbc45bab3e14c56d2567",
    "iso/walker_walk_sw.png": "fd1c833b4d75c516b7a1c1aba84715b10a6f9fd0e0af80b8641ddec42102a8b3",
    "iso/walker_walk_sw_n.png": "8d30f05d7c4da70baf2863745438d13e590c5773708b97da789852d0065dc7a5",
    "iso/walker_walk_w.json": "fdb96d466df05fc6ed093ebd89da6bebee7ebb20a31762ac64aab0646a52392e",
    "iso/walker_walk_w.png": "eff14c1ff22b48a787751878849a43d3b6c9fe93662537c4bb9a9a39c9e4fef3",
    "iso/walker_walk_w_n.png": "9cfaa7cfaa2e07eba28cd6c178bca501148f4131101e6b47d05b14a6b4611fd9",
    "iso/wall_0.png": "5e560c12aab9e6f312ed1d63ca6e4b3c421caea6bdc5a185090a2c63235c0cc9",
    "iso/wall_0_n.png": "553fd73c7ab8e0f9f5553fd3abb209257ebd9c44ae06f673c937e2ac16847cfa",
    "iso/wall_1.png": "05f59e9516979b8c89e0a9478d71b5b13e9eaa4ea69cf008759aea877006a0e2",
    "iso/wall_1_n.png": "3d9411305437f481038d760b1df5f658f520fd24002af98bcc5f1a2c8d352f21",
    "iso/wall_cut.png": "511cc56e4453297967d22c5692d025efb854317ad4ba9299075b3620f31d5fac",
    "iso/wall_cut_n.png": "e7287ae55ef5c029068d9a94e58782164d19ebbff0a72de339c8c339899de335",
}


def lock_breaks(made):
    """The locked files a run's outputs `made` would change, as (name, why):
    each locked file whose bytes differ from its hash, and each gained or
    lost; none while `LOCKED` is empty."""
    if not LOCKED:
        return []
    family = {name for name in made if name.startswith("iso/")}
    breaks = [(name, "lost") for name in sorted(LOCKED.keys() - family)]
    for name in sorted(family):
        digest = LOCKED.get(name)
        if digest is None:
            breaks.append((name, "gained"))
        elif hashlib.sha256(made[name]).hexdigest() != digest:
            breaks.append((name, "changed"))
    return breaks


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="compare the files on disk with what would be written")
    args = parser.parse_args()
    if not args.check:
        ITEMS.mkdir(parents=True, exist_ok=True)
        ISO.mkdir(parents=True, exist_ok=True)
        HAND.mkdir(parents=True, exist_ok=True)
        HOUSE.mkdir(parents=True, exist_ok=True)
    made = {name: make() for name, make in OUTPUTS.items()}
    breaks = lock_breaks(made)
    if breaks:
        print("the iso family is locked (LOCKED), an unlock is the owner's: "
              + ", ".join(f"{name} {why}" for name, why in breaks), file=sys.stderr)
        return 1
    stale = []
    for name, data in made.items():
        path = SPRITES / name
        if args.check:
            if not path.exists() or path.read_bytes() != data:
                stale.append(name)
        else:
            path.write_bytes(data)
            print(f"wrote {path.relative_to(TOOLS.parent.parent.parent)} ({len(data)} bytes)")
    if stale:
        print("stale: " + ", ".join(stale), file=sys.stderr)
        return 1
    if args.check:
        print("up to date")
    return 0


if __name__ == "__main__":
    sys.exit(main())
