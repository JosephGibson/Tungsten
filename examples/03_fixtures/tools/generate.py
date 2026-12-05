#!/usr/bin/env python3
"""Deterministic offline authoring of the fixtures crate's sprites: the
window frame, the HUD icon and the inventory's ten item icons, and the
isometric view's `iso` family, its tiles, the walker's sheets and their
clips; never invoked by Cargo or the engine. Standard library only: the PNGs
are written by hand (zlib + the PNG chunk layout), so no Pillow is needed.

    python3 -B examples/03_fixtures/tools/generate.py           # write the sprites
    python3 -B examples/03_fixtures/tools/generate.py --check   # compare bytes
"""
import argparse
import struct
import sys
import zlib
from pathlib import Path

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


# The isometric view's `iso` family (redo 8.12), listed as `iso_<name>`:
# placeholders, flat shapes at the contract's sizes, counts and timings, until
# the view's asset session draws each file in place. Every image is
# nearest-filtered and lit, through a normal map of its own size. A cell is 32
# ground units, so its diamond is 64 × 32, and a tile draws with its
# bottom-centre on its cell's bottom vertex: a tile's bottom 32 rows hold its
# cell's diamond. A pixel takes a shape when its centre, (x + 0.5, y + 0.5),
# lies inside it. Each edge here is a vertical line at a whole x or a 2:1 line
# through whole points, which no pixel centre lies on, so a floor is opaque
# exactly on its diamond, (32, 0), (64, 16), (32, 32), (0, 16), and floors 32
# px across and 16 px down from one another meet with no gap or overlap.
ISO_W = 64  # every tile's width, its cell's diamond's
FLOOR_H = 32
BLACK = (0, 0, 0, 255)


def normal_bytes(x, y, z):
    """A normal map's bytes for the direction (x, y, z): x right, y down, z
    toward the viewer, a component's -1, 0 and 1 at 0, 128 and 255."""
    length = (x * x + y * y + z * z) ** 0.5
    return tuple(round((v / length + 1) * 127.5) for v in (x, y, z)) + (255,)


FLAT = normal_bytes(0, 0, 1)  # (128, 128, 255)
# A block's faces as the view sees them: the ground drawn at half its height
# is a 30° look down and its axes run 45° across the screen, so a top faces up
# the screen and toward the viewer, and a left or right side toward the
# viewer and the screen's lower left or lower right. Lit from the screen's
# top left, the top is lightest, the left mid and the right darkest.
_SIN, _COS, _DIAG = 0.5, 0.75 ** 0.5, 0.5 ** 0.5  # sin 30°, cos 30°, cos 45°
FACE_NORMALS = {
    "top": normal_bytes(0, -_COS, _SIN),
    "left": normal_bytes(-_DIAG, _SIN * _DIAG, _COS * _DIAG),
    "right": normal_bytes(_DIAG, _SIN * _DIAG, _COS * _DIAG),
}

# Cold blue-grey stone, each block's faces flat-shaded as its normals light it.
FLOOR_GREYS = [(96, 102, 114, 255), (88, 94, 106, 255), (104, 110, 122, 255), (80, 86, 98, 255)]
WALL_0 = {"top": (160, 166, 178, 255), "left": (118, 124, 138, 255), "right": (80, 86, 100, 255)}
WALL_1 = {"top": (150, 158, 170, 255), "left": (110, 118, 132, 255), "right": (74, 82, 94, 255)}
SAWN = {"top": (184, 188, 196, 255), "left": WALL_0["left"], "right": WALL_0["right"]}
PILLAR = {"top": (154, 160, 174, 255), "left": (114, 120, 134, 255), "right": (78, 84, 98, 255)}
BRAZIER = {"top": (236, 124, 36, 255), "left": (92, 86, 84, 255), "right": (62, 58, 58, 255)}
EMBER = (255, 150, 60, 255)  # the brazier's coals, its top, in its emissive mask

# Each tile of blocks: its height and its blocks, painted back to front, each
# (half, lift, rise, colours): standing on its cell's ground centre lifted
# `lift` px, `half` px from its footprint's centre to its side vertices and
# half that to its top and bottom ones, and `rise` px tall.
ISO_BLOCKS = {
    "wall_0": (96, [(32, 0, 64, WALL_0)]),  # its top the diamond at rows 0–32
    "wall_1": (96, [(32, 0, 64, WALL_1)]),
    "wall_cut": (48, [(32, 0, 16, SAWN)]),  # the wall cut 16 px above the ground
    "pillar": (112, [(24, 0, 12, PILLAR), (16, 12, 76, PILLAR)]),  # a column on a plinth
    "brazier": (64, [(16, 0, 28, BRAZIER)]),
}


def floor_pixels(colour):
    """A floor: `colour` where a pixel's centre lies inside its cell's
    diamond, clear elsewhere."""
    return [
        colour if abs(x + 0.5 - 32) / 32 + abs(y + 0.5 - 16) / 16 < 1 else CLEAR
        for y in range(FLOOR_H)
        for x in range(ISO_W)
    ]


def block_face(x, y, cx, cy, half, rise):
    """The face of a block at the point (x, y), "top", "left" or "right", or
    None: the block stands on the diamond centred at (cx, cy), `half` across to
    its side vertices, and rises `rise` px."""
    dx = abs(x - cx)
    if dx >= half:
        return None
    if dx / half + abs(y - (cy - rise)) / (half / 2) < 1:
        return "top"
    base = cy + half / 2 - dx / 2  # the footprint's lower edge under x
    if base - rise < y < base:
        return "left" if x < cx else "right"
    return None


def block_faces(height, blocks):
    """Each pixel's face of a tile `height` px tall built of `blocks`, row by
    row, as (face, colours) or None."""
    cx, cy = ISO_W // 2, height - FLOOR_H // 2  # the cell's ground centre
    out = []
    for y in range(height):
        for x in range(ISO_W):
            hit = None
            for half, lift, rise, colours in blocks:
                face = block_face(x + 0.5, y + 0.5, cx, cy - lift, half, rise)
                if face:
                    hit = (face, colours)
            out.append(hit)
    return out


# The walker: a sheet a clip and facing, its 48 × 64 frames left to right, the
# anchor (24, 60) its feet on the ground point. A frame is the contact shadow,
# 16 × 8 at 2:1 centred on the anchor and on the ground, rows 56 to 63 (a
# 20 × 10 one would reach y 65, past the frame), then a capsule and a wedge
# pointing the facing, lifted by the frame's bob.
WALKER_FRAME = (48, 64)
WALKER_ANCHOR = (24, 60)
WALKER_FACINGS = {  # the screen direction faced, y down: `s` toward the viewer
    "e": (1, 0), "se": (1, 1), "s": (0, 1), "sw": (-1, 1),
    "w": (-1, 0), "nw": (-1, -1), "n": (0, -1), "ne": (1, -1),
}
WALKER_CLIPS = {  # each frame's time in ms, and each frame's lift in px
    "idle": (400, (0, 0)),
    "walk": (100, (0, 1, 1, 0, 1, 1)),
}
SHADOW = (0, 0, 0, 96)
CLOAK = (198, 202, 212, 255)  # light, so each prefab's tint reads
BRASS = (214, 168, 70, 255)


def walker_shapes(facing, lift):
    """A frame's shapes, in `inside`'s terms, painted in order."""
    ax, ay = WALKER_ANCHOR
    fx, fy = WALKER_FACINGS[facing]
    length = (fx * fx + fy * fy) ** 0.5
    ux, uy = fx / length, fy / length
    cx, cy = ax, 34 - lift  # the chest, which the wedge points from
    return [
        ("ellipse", SHADOW, ax, ay, 8, 4),
        ("line", CLOAK, ax, 22 - lift, ax, 53 - lift, 14),  # its foot at y 60
        ("poly", BRASS, [
            (cx + 16 * ux, cy + 16 * uy),
            (cx - 4 * ux - 8 * uy, cy - 4 * uy + 8 * ux),
            (cx - 4 * ux + 8 * uy, cy - 4 * uy - 8 * ux),
        ]),
    ]


def walker_pixels(facing, lifts):
    """A sheet of the walker facing `facing`: a frame a lift, left to right."""
    width, height = WALKER_FRAME
    frames = [walker_shapes(facing, lift) for lift in lifts]
    out = []
    for y in range(height):
        for x in range(width * len(lifts)):
            frame, fx = divmod(x, width)
            colour = CLEAR
            for shape in frames[frame]:
                if inside(shape, fx + 0.5, y + 0.5):
                    colour = shape[1]
            out.append(colour)
    return out


def clip_json(sheet, count, ms):
    """A looping clip of a sheet's first `count` frames, `ms` each."""
    frames = ",\n".join(
        f'    {{ "sprite": "{sheet}_{n}", "duration_ms": {ms} }}' for n in range(count)
    )
    return f'{{\n  "looping": true,\n  "frames": [\n{frames}\n  ]\n}}\n'.encode()


for _n, _grey in enumerate(FLOOR_GREYS):
    OUTPUTS[f"iso/floor_{_n}.png"] = (
        lambda grey=_grey: png_bytes(ISO_W, FLOOR_H, floor_pixels(grey))
    )
    OUTPUTS[f"iso/floor_{_n}_n.png"] = lambda: png_bytes(ISO_W, FLOOR_H, [FLAT] * (ISO_W * FLOOR_H))
for _name, (_height, _blocks) in ISO_BLOCKS.items():
    OUTPUTS[f"iso/{_name}.png"] = lambda height=_height, blocks=_blocks: png_bytes(
        ISO_W, height, [hit[1][hit[0]] if hit else CLEAR for hit in block_faces(height, blocks)]
    )
    OUTPUTS[f"iso/{_name}_n.png"] = lambda height=_height, blocks=_blocks: png_bytes(
        ISO_W, height, [FACE_NORMALS[hit[0]] if hit else FLAT for hit in block_faces(height, blocks)]
    )
OUTPUTS["iso/brazier_e.png"] = lambda: png_bytes(
    ISO_W, ISO_BLOCKS["brazier"][0], [EMBER if hit and hit[0] == "top" else BLACK for hit in block_faces(*ISO_BLOCKS["brazier"])]
)
for _clip, (_ms, _lifts) in WALKER_CLIPS.items():
    for _facing in WALKER_FACINGS:
        _sheet = f"walker_{_clip}_{_facing}"
        _width = WALKER_FRAME[0] * len(_lifts)
        OUTPUTS[f"iso/{_sheet}.png"] = lambda facing=_facing, lifts=_lifts, width=_width: png_bytes(
            width, WALKER_FRAME[1], walker_pixels(facing, lifts)
        )
        OUTPUTS[f"iso/{_sheet}_n.png"] = lambda width=_width: png_bytes(
            width, WALKER_FRAME[1], [FLAT] * (width * WALKER_FRAME[1])
        )
        OUTPUTS[f"iso/{_sheet}.json"] = (
            lambda sheet=_sheet, ms=_ms, count=len(_lifts): clip_json(f"iso_{sheet}", count, ms)
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="compare the files on disk with what would be written")
    args = parser.parse_args()
    if not args.check:
        ITEMS.mkdir(parents=True, exist_ok=True)
        ISO.mkdir(parents=True, exist_ok=True)
    stale = []
    for name, make in OUTPUTS.items():
        path = SPRITES / name
        data = make()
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
