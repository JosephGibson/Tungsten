"""The grey box's stand-in sprites: flat shapes that tell each kind apart.

The `skeleton`, `town` and `outside` families build their sprites here
until the art steps draw them, so a tester can read the screen: the site's
ground and the town's blighted ground are plain diamonds of a cell with a
faint rim, the site's wall a block of three flat faces, a townsperson a
russet tunic over legs, and the town's cot and refectory board each a few
boxes in their own colours; outside, a gaunt is bone-pale with long
red-clawed arms, a raider a rust coat behind a long gun, a slug a pale
round, a salvage cache a teal crate and the remains a shrouded body. The
`ui` family is the screens' parts: papers, glasses, pages, signs, lights and
the pointer, each flat in a step of its ramp in `tools/ui.md`, in the size
and under the name its art will have. They are not art: no direction holds
them and an art step replaces each one whole.

Every pixel is clear or opaque and no pattern is finer than a face, so
nothing shimmers as the camera moves, which a checker of 4 px squares did
on every pixel of the screen. The cells' stand-ins, the two grounds and the
wall, are drawn at three texels a px, as the tileset shows its tiles, so
each stands where it stood at one: a ground diamond is sampled at its
texels' middles, which gives rows 2, 6, 10 ... 190 texels wide, and
neighbours meet with no gap and no overlap. Each run checks that, that
every texel is clear or opaque and that a standing sprite's lowest row is
drawn, and writes nothing when one fails.

    python3 -B tools/placeholders.py                 # write assets/sprites/
    python3 -B tools/placeholders.py --out DIR town  # one family, to DIR

It is the builder of the four families (`tools/families/skeleton.json`,
`town.json`, `outside.json`, `ui.json`), which `tungsten asset build` runs
with the family's name.
"""

import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit import png  # noqa: E402
from toolkit.shapes import box, circle, polygon, render  # noqa: E402

SPRITES = pathlib.Path(__file__).resolve().parent.parent / 'assets' / 'sprites'
TEXELS = 3  # a cell's stand-in's texels a px, the tileset's


def both(first, second):
    """Where both shapes are."""
    return lambda x, y: first(x, y) and second(x, y)


def rgb(text):
    """`#rrggbb` as an opaque colour."""
    return tuple(int(text[i:i + 2], 16) for i in (1, 3, 5)) + (255,)


def at_texels(width, height, layers):
    """A drawing of `width` x `height` px at `TEXELS` texels a px, each
    shape read at its texels' middles."""
    return width * TEXELS, height * TEXELS, [
        (lambda x, y, shape=shape: shape(x / TEXELS, y / TEXELS), colour) for shape, colour in layers]


def diamond(top=0):
    """A cell's 64 x 32 px diamond, its top corner at row `top`."""
    return polygon((32, top), (64, top + 16), (32, top + 32), (0, top + 16))


def ground(fill, rim):
    """A cell's diamond in `fill`, its two near edges a px of `rim`."""
    return at_texels(64, 32, [
        (diamond(), rgb(rim)),
        (both(diamond(), diamond(-1)), rgb(fill)),
    ])


def wall(top, left, right, rim):
    """A block one cell high on a cell's diamond: its top and two faces."""
    return at_texels(64, 64, [
        (polygon((0, 16), (32, 32), (32, 64), (0, 48)), rgb(left)),
        (polygon((32, 32), (64, 16), (64, 48), (32, 64)), rgb(right)),
        (diamond(), rgb(rim)),
        (both(diamond(), diamond(-1)), rgb(top)),
    ])


def person():
    """A russet tunic over two legs, bare-headed, the feet at row 47."""
    line, legs = rgb('#2a1c12'), rgb('#4a3b2e')
    head = circle(16, 10.5, 5.5)
    return 32, 48, [
        (box(10, 35, 22, 48), line),
        (box(11, 36, 15, 47), legs),
        (box(17, 36, 21, 47), legs),
        (polygon((9, 16), (23, 16), (25, 39), (7, 39)), line),
        (polygon((10, 17), (22, 17), (24, 38), (8, 38)), rgb('#a8683a')),
        (box(9, 28, 23, 30), rgb('#6e4222')),
        (circle(16, 10.5, 6.5), line),
        (head, rgb('#d8b08c')),
        (both(head, lambda x, y: y < 8.5), rgb('#3a2a1e')),
    ]


def cot():
    """A bed seen from its side: a pillow, linen and a red blanket."""
    return 32, 16, [
        (box(1, 2, 31, 16), rgb('#4a3826')),
        (box(2, 3, 30, 12), rgb('#b9b4a4')),
        (box(11, 3, 30, 12), rgb('#7d2f2f')),
        (box(3, 4, 9, 11), rgb('#e2ded0')),
    ]


def board():
    """A long table seen from its side, three plates on it."""
    plate = rgb('#d9d4c4')
    return 64, 24, [
        (box(4, 18, 8, 24), rgb('#4a341e')),
        (box(56, 18, 60, 24), rgb('#4a341e')),
        (box(1, 3, 63, 20), rgb('#3c2816')),
        (box(2, 16, 62, 19), rgb('#684828')),
        (box(2, 4, 62, 16), rgb('#966c3e')),
        (circle(14, 10, 2.6), plate),
        (circle(32, 10, 2.6), plate),
        (circle(50, 10, 2.6), plate),
    ]


def gaunt():
    """A bone-pale thing, thin and stooped, its long arms ending in red
    claws, two red eyes in its head, its feet at row 47."""
    line, hide, red = rgb('#1c1a16'), rgb('#cfc9b4'), rgb('#b02a2a')
    return 32, 48, [
        (box(11, 30, 21, 48), line),
        (box(12, 31, 15, 47), hide),
        (box(17, 31, 20, 47), hide),
        (polygon((10, 14), (22, 14), (20, 33), (12, 33)), line),
        (polygon((11, 15), (21, 15), (19, 32), (13, 32)), hide),
        (box(4, 15, 10, 43), line),
        (box(22, 15, 28, 43), line),
        (box(5, 16, 9, 37), hide),
        (box(23, 16, 27, 37), hide),
        (box(5, 37, 9, 42), red),
        (box(23, 37, 27, 42), red),
        (circle(16, 9.5, 5.5), line),
        (circle(16, 9.5, 4.5), hide),
        (box(13, 8, 15, 10), red),
        (box(17, 8, 19, 10), red),
    ]


def raider():
    """A rust coat over dark legs, a black mask and a long grey gun held
    across the body, the feet at row 47."""
    line, legs = rgb('#1a1210'), rgb('#2c2622')
    head = circle(16, 10.5, 5.5)
    return 32, 48, [
        (box(10, 35, 22, 48), line),
        (box(11, 36, 15, 47), legs),
        (box(17, 36, 21, 47), legs),
        (polygon((8, 16), (24, 16), (26, 40), (6, 40)), line),
        (polygon((9, 17), (23, 17), (25, 39), (7, 39)), rgb('#8e2f24')),
        (box(2, 24, 30, 29), line),
        (box(3, 25, 29, 28), rgb('#9aa0a6')),
        (circle(16, 10.5, 6.5), line),
        (head, rgb('#d8b08c')),
        (both(head, lambda x, y: y > 10), rgb('#22201e')),
    ]


def slug():
    """A pale round, which a prefab's tint colours."""
    return 8, 8, [
        (circle(4, 4, 3.6), rgb('#3a3226')),
        (circle(4, 4, 2.6), rgb('#f4ecc8')),
    ]


def salvage():
    """A teal crate with a pale strap, seen from its side."""
    return 16, 16, [
        (box(1, 3, 15, 15), rgb('#12302e')),
        (box(2, 4, 14, 14), rgb('#2f7d78')),
        (box(7, 4, 9, 14), rgb('#d9d4c4')),
        (box(2, 7, 14, 8), rgb('#1f5a56')),
    ]


def remains():
    """A body lying in its shroud, bound once across the middle."""
    return 32, 16, [
        (box(1, 4, 31, 14, 5), rgb('#2a2620')),
        (box(2, 5, 30, 13, 4), rgb('#b9b4a4')),
        (circle(7, 9, 3), rgb('#dcd6c4')),
        (box(15, 5, 18, 13), rgb('#6e6a5e')),
    ]


class Flat:
    """A picture filled by rectangles and by shapes inside a box: a page of
    1280 x 720 px in moments, where `render` tries every layer at every
    pixel. A colour's fourth number is its alpha, which replaces what lay
    there."""

    def __init__(self, width, height, fill=(0, 0, 0, 0)):
        self.width, self.height = width, height
        self.rows = [bytearray(bytes(fill) * width) for _ in range(height)]

    def rect(self, x0, y0, x1, y1, colour):
        """Fills columns `x0` to `x1` and rows `y0` to `y1`, ends left out."""
        x0, x1 = max(x0, 0), min(x1, self.width)
        for y in range(max(y0, 0), min(y1, self.height)):
            self.rows[y][x0 * 4:x1 * 4] = bytes(colour) * max(x1 - x0, 0)
        return self

    def frame(self, x0, y0, x1, y1, colour, width=1):
        """The line round that rectangle, `width` px inside it."""
        self.rect(x0, y0, x1, y0 + width, colour).rect(x0, y1 - width, x1, y1, colour)
        return self.rect(x0, y0, x0 + width, y1, colour).rect(x1 - width, y0, x1, y1, colour)

    def put(self, x, y, colour):
        """Fills one pixel, if it is in the picture."""
        if 0 <= x < self.width and 0 <= y < self.height:
            self.rows[y][x * 4:x * 4 + 4] = bytes(colour)

    def shape(self, inside, colour, box):
        """Fills the pixels of `box`, (x0, y0, x1, y1), whose middles lie
        `inside`."""
        x0, y0, x1, y1 = box
        for y in range(y0, y1):
            for x in range(x0, x1):
                if inside(x + 0.5, y + 0.5):
                    self.put(x, y, colour)
        return self

    def outline(self, inside, colour, box):
        """Fills the pixels of `box` inside with one beside them outside."""
        def edge(x, y):
            return inside(x, y) and not all(
                inside(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        return self.shape(edge, colour, box)


# The steps of the ramps in `tools/ui.md` the parts stand in: each part's
# middle one, but for paper, whose fifth is the first its words read on.
IRON, IRON_LINE, IRON_LOW = rgb('#0d1012'), rgb('#232a31'), rgb('#07090a')
GLASS, GLASS_LINE = rgb('#0e1912'), rgb('#386043')
BRASS, BRASS_LIT, BRASS_LOW = rgb('#b89848'), rgb('#e6cf86'), rgb('#665021')
PAPER, PAPER_LIT, PAPER_LOW = rgb('#887a5f'), rgb('#a09275'), rgb('#7a6d54')
PAPER_LINE, PAPER_EDGE = rgb('#574c38'), rgb('#3c3324')
DARK, DARK_LIT, DARK_LINE = rgb('#211b12'), rgb('#393023'), rgb('#393023')
PICKED, PICKED_LINE, PICKED_LIT = rgb('#21442f'), rgb('#5c9463'), rgb('#dcf6cf')
EDGE = rgb('#050705')
TALLOW_LOW, TALLOW, TALLOW_LIT = rgb('#77664a'), rgb('#a8946e'), rgb('#d3c094')


def arches(sheet, x0, x1, y, wide=36, high=13, line=IRON_LINE):
    """A fringe of small arches along row `y`, each tipped in brass."""
    for x in range(x0, x1, wide):
        for at in range(wide):
            u = (at + 0.5) / wide * 2 - 1
            drop = round(high * (1 - math.sqrt(max(0.0, 1 - u * u))))
            if at < x1 - x:
                sheet.put(x + at, y + drop, line)
        sheet.rect(max(x - 1, x0), y + high - 2, x + 1, y + high + 1, BRASS)


def shaft(sheet, x, y0, y1):
    """An iron shaft 12 px wide, banded in brass at its ends and middle."""
    sheet.rect(x, y0, x + 12, y1, IRON_LOW).frame(x, y0, x + 12, y1, IRON_LINE)
    for at in (y0, (y0 + y1) // 2 - 4, y1 - 8):
        sheet.rect(x - 2, at, x + 14, at + 8, BRASS_LOW).frame(x - 2, at, x + 14, at + 8, BRASS)


def pane(sheet, x, y, width, height):
    """A pane of the glass, a fringe at its head, in a frame of iron and
    brass that stands 10 px round it."""
    for out, colour in ((10, EDGE), (9, IRON_LINE), (8, IRON), (3, BRASS), (2, BRASS_LOW), (1, EDGE), (0, GLASS)):
        sheet.rect(x - out, y - out, x + width + out, y + height + out, colour)
    arches(sheet, x, x + width, y, 30, 20, BRASS_LOW)
    for corner_x in (x - 8, x + width + 3):
        for corner_y in (y - 8, y + height + 3):
            sheet.rect(corner_x, corner_y, corner_x + 5, corner_y + 5, BRASS)
    return sheet


# The candles, by page: where each stands and how high. The screens' files
# put a halo and a flame at each.
CANDLES = {
    'title': ((772, 676, 96), (796, 680, 58), (750, 681, 40), (722, 677, 134), (697, 681, 62),
              (1088, 676, 78), (1064, 681, 42), (1112, 680, 112), (1138, 677, 58), (1163, 681, 92)),
    'menus': ((66, 677, 118), (90, 681, 70), (43, 681, 48), (116, 680, 40),
              (1214, 677, 104), (1190, 681, 60), (1237, 681, 74), (1164, 680, 38)),
    'column': ((196, 679, 24), (221, 681, 13), (243, 677, 33), (268, 681, 18), (292, 679, 10)),
}


def candles(sheet, place):
    """A page's candles without their light: a stick of tallow on its dish."""
    for x, foot, height in sorted(CANDLES[place], key=lambda candle: candle[1]):
        sheet.rect(x - 8, foot - height, x + 9, foot, TALLOW_LOW).rect(x - 7, foot - height, x + 5, foot, TALLOW)
        sheet.rect(x - 7, foot - height, x + 8, foot - height + 3, TALLOW_LIT).rect(x - 12, foot, x + 13, foot + 3, BRASS_LOW)
    return sheet


def page(layout):
    """A page's 1280 x 720 px of black iron: the fringe, and by its layout
    its shafts, its glass, its arches and its candles."""
    def draw():
        sheet = Flat(1280, 720, IRON)
        arches(sheet, 0, 1280, 0)
        if layout == 'menus':
            for x in (230, 1038):
                shaft(sheet, x, 69, 678)
            for x in (30, 1070):
                lancet = polygon((x, 684), (x, 190), (x + 28, 120), (x + 80, 72),
                                 (x + 132, 120), (x + 160, 190), (x + 160, 684))
                sheet.outline(lancet, IRON_LINE, (x, 70, x + 161, 684))
            pane(sheet, 260, 86, 760, 578)
        elif layout == 'notebook':
            shaft(sheet, 612, 69, 678)
            pane(sheet, 640, 86, 612, 578)
        else:
            for x in (610, 1238):
                shaft(sheet, x, 22, 678)
            rose = circle(930, 330, 236)
            sheet.shape(rose, GLASS, (690, 90, 1170, 570)).outline(rose, BRASS_LOW, (690, 90, 1170, 570))
            for turn in range(8):
                angle = turn * math.pi / 4 + math.pi / 8
                petal = circle(930 + 150 * math.cos(angle), 330 + 150 * math.sin(angle), 62)
                sheet.outline(petal, GLASS_LINE, (690, 90, 1170, 570))
            sheet.rect(800, 570, 1060, 598, IRON_LOW).frame(800, 570, 1060, 598, IRON_LINE)
            sheet.rect(824, 598, 1036, 684, IRON_LOW).frame(824, 598, 1036, 684, IRON_LINE)
        return candles(sheet, layout) if layout in CANDLES else sheet
    return draw


def column():
    """The iron beside the world, its shaft down its right edge, and the dark
    it throws on the world, in three steps."""
    sheet = Flat(526, 720).rect(0, 0, 504, 720, IRON)
    arches(sheet, 0, 504, 0)
    for x, alpha in ((504, 150), (512, 90), (520, 36)):
        sheet.rect(x, 0, x + 8, 720, (*EDGE[:3], alpha))
    shaft(sheet, 489, 22, 678)
    return candles(sheet, 'column')


def slip(width, height, fill, line, eyelet, bold=None):
    """A slip of paper: its left corners clipped, an eyelet there, its right
    edge torn. `bold` lights its corners, once it is glass."""
    def draw():
        torn = [0, 2, 1, 4, 2, 0, 3, 1, 5, 2, 1, 3]

        def inside(x, y):
            right = width - (torn[int(y / height * 24) % 12] if bold is None else 0)
            return 0 <= y <= height and max(0, 9 - min(y, height - y)) <= x <= right
        sheet = Flat(width, height)
        whole = (0, 0, width, height)
        sheet.shape(inside, fill, whole).outline(inside, line, whole)
        if bold:
            for x in (range(12, 26), range(width - 14, width)):
                for at in x:
                    sheet.put(at, 0, bold)
                    sheet.put(at, height - 1, bold)
        middle = height / 2
        ring = (6, int(middle) - 6, 20, int(middle) + 7)
        sheet.shape(circle(13, middle, 5.2), eyelet, ring).shape(circle(13, middle, 2.4), EDGE, ring)
        return sheet
    return draw


def papers(name, width, height, *more):
    """A paper's states: at rest, under the pointer, pressed, picked, dark."""
    made = {
        name: slip(width, height, PAPER, PAPER_LINE, BRASS),
        f'{name}_lit': slip(width, height, PAPER_LIT, PAPER_LINE, BRASS),
        f'{name}_low': slip(width, height, PAPER_LOW, PAPER_EDGE, BRASS_LOW),
        f'{name}_on': slip(width, height, PICKED, PICKED_LINE, BRASS_LIT, PICKED_LIT),
        f'{name}_dark': slip(width, height, DARK, DARK_LINE, BRASS_LOW),
        f'{name}_dark_lit': slip(width, height, DARK_LIT, PAPER_LINE, BRASS_LOW),
    }
    return {key: draw for key, draw in made.items() if key != f'{name}_dark_lit' or more}


def tabs():
    """The rail's strip of paper, an eyelet at each end."""
    sheet = Flat(660, 38, PAPER).frame(0, 0, 660, 38, PAPER_LINE)
    for x in (14, 646):
        sheet.shape(circle(x, 19, 4.5), BRASS, (x - 6, 12, x + 6, 26)).shape(circle(x, 19, 2), EDGE, (x - 6, 12, x + 6, 26))
    return sheet


def tile(fill, line, corner, width=46, height=46):
    """A tile in a line, its corners bright."""
    def draw():
        sheet = Flat(width, height, fill).frame(0, 0, width, height, line)
        for x, step_x in ((0, 1), (width - 1, -1)):
            for y, step_y in ((0, 1), (height - 1, -1)):
                for at in range(7):
                    sheet.put(x + at * step_x, y, corner)
                    sheet.put(x, y + at * step_y, corner)
        return sheet
    return draw


def corners():
    """The brass corners where the keys stand, clear between them."""
    sheet = Flat(48, 48)
    for x0, x1, edge_x in ((0, 14, 0), (34, 48, 46)):
        for y0, y1, edge_y in ((0, 14, 0), (34, 48, 46)):
            sheet.rect(x0, edge_y, x1, edge_y + 2, BRASS_LIT).rect(edge_x, y0, edge_x + 2, y1, BRASS_LIT)
    return sheet


def lancet(x, y, width=62, height=74, inset=0):
    """Whether a point lies in a skill's pointed window, `inset` px in."""
    half, top = width / 2 - inset, height * 0.42
    if not (inset <= y <= height - inset and abs(x - width / 2) <= half):
        return False
    if y >= top:
        return True
    rise = (top - y) / (top - inset)
    return abs(x - width / 2) <= half * (1 - rise ** 1.8)


def window(frame):
    """A skill's window, dark in a frame 3 px wide."""
    def draw():
        sheet = Flat(62, 74).shape(lancet, EDGE, (0, 0, 62, 74))
        sheet.shape(lambda x, y: lancet(x, y, inset=1), rgb(frame), (0, 0, 62, 74))
        return sheet.shape(lambda x, y: lancet(x, y, inset=4), rgb('#0e1a12'), (0, 0, 62, 74))
    return draw


def light(low, high):
    """The light in a skill's window, whole: the game shows as much of it as
    the fuel is high. Its lower half is the brighter."""
    def draw():
        sheet = Flat(62, 74).shape(lambda x, y: lancet(x, y, inset=4), rgb(low), (0, 0, 62, 74))
        return sheet.shape(lambda x, y: y > 37 and lancet(x, y, inset=8), rgb(high), (0, 0, 62, 74))
    return draw


def bead(fill):
    """A brass ring for a point of health, its bead `fill` or none."""
    def draw():
        sheet = Flat(26, 18)
        ring = box(1, 1, 25, 17, 8)
        sheet.shape(ring, BRASS, (0, 0, 26, 18)).shape(box(3, 3, 23, 15, 6), EDGE, (0, 0, 26, 18))
        if fill:
            sheet.shape(box(5, 4, 21, 14, 5), rgb(fill), (0, 0, 26, 18))
        return sheet.outline(ring, BRASS_LOW, (0, 0, 26, 18))
    return draw


def any_of(*shapes):
    """Where any of the shapes is."""
    return lambda x, y: any(shape(x, y) for shape in shapes)


def less(shape, *holes):
    """Where the shape is and none of the holes."""
    return lambda x, y: shape(x, y) and not any(hole(x, y) for hole in holes)


def coil(x, y):
    """A coil of two turns about the middle."""
    dx, dy = x - 21, y - 21
    far = math.hypot(dx, dy)
    return far <= 17 and (far / 7 - math.atan2(dy, dx) / (2 * math.pi)) % 1 < 0.55


# Each sign's shape, on 42 x 42 px with 4 clear at every side.
SIGNS = {
    'body': any_of(circle(14.5, 15, 8), circle(27.5, 15, 8), polygon((7.6, 19.5), (34.4, 19.5), (21, 37))),
    'skills': any_of(box(12, 20, 30, 37, 4), *(box(12 + 4.7 * n, 6 + abs(n - 1.4) * 2, 15.6 + 4.7 * n, 24, 1.6) for n in range(4)),
                     polygon((12, 32), (5, 23), (8, 20), (15, 26))),
    'notebook': less(any_of(polygon((4, 9), (20, 12), (20, 36), (4, 33)), polygon((38, 9), (22, 12), (22, 36), (38, 33))),
                     box(8, 17, 17, 19), box(8, 23, 17, 25), box(25, 17, 34, 19), box(25, 23, 34, 25)),
    'map': any_of(polygon((4, 8), (14, 12), (14, 36), (4, 32)), polygon((15.5, 12), (26.5, 8), (26.5, 32), (15.5, 36)),
                  polygon((28, 8), (38, 12), (38, 36), (28, 32))),
    'law': any_of(box(19.5, 5, 22.5, 34), box(13, 34, 29, 37), box(6, 9, 36, 12),
                  both(circle(9, 23, 6), lambda x, y: y > 23), both(circle(33, 23, 6), lambda x, y: y > 23),
                  polygon((8, 12), (10, 12), (14, 23), (12.5, 23)), polygon((8, 12), (10, 12), (5.5, 23), (4, 23)),
                  polygon((32, 12), (34, 12), (38, 23), (36.5, 23)), polygon((32, 12), (34, 12), (29.5, 23), (28, 23))),
    'saw': any_of(polygon((4, 12), (30, 16), (30, 24), (4, 22)), *(polygon((4 + 5 * n, 22), (9 + 5 * n, 22.6), (5 + 5 * n, 28)) for n in range(5)),
                  less(box(28, 12, 38, 32, 4), box(31.5, 17, 34.5, 27, 1.5))),
    'gun': any_of(box(4, 13, 36, 19), box(4, 11, 7, 14), polygon((24, 19), (35, 19), (38, 34), (30, 34)), box(18, 19, 24, 24, 2)),
    'litany': any_of(box(19, 4, 23, 9), polygon((14, 11), (28, 11), (32, 28), (36, 32), (6, 32), (10, 28)), circle(21, 34.5, 3.4),
                     circle(21, 12, 6.4)),
    'wrack': any_of(polygon((24, 3), (9, 22), (19, 22), (14, 39), (34, 17), (23, 17), (31, 3))),
    'food': any_of(both(circle(21, 20, 16), lambda x, y: y > 22), box(4, 19, 38, 22), box(14, 36, 28, 38),
                   box(14, 7, 16.5, 16), box(20, 5, 22.5, 16), box(26, 7, 28.5, 16)),
    'rest': less(circle(20, 21, 16), circle(27, 16, 13.5)),
    'spirit': polygon((21, 3), (25, 17), (39, 21), (25, 25), (21, 39), (17, 25), (3, 21), (17, 17)),
    'corruption': coil,
}
SIGN_TONE = '#9ccb95'


def mixed(colour, other, share):
    """`colour` moved `share` of the way to `other`."""
    return tuple(round(a + (b - a) * share) for a, b in zip(colour[:3], other[:3])) + (255,)


def sign(name, tone=SIGN_TONE, side=42, alpha=1.0, rim='#050705', lit='#fbfff4', shade='#04100a'):
    """A sign cut in relief: its face in `tone`, the edge the light meets a
    little over half way to `lit`, the edge away from it to `shade`, in a rim
    a pixel wide. `alpha` is the whole sign's."""
    def draw():
        scale, shape, face = 42 / side, SIGNS[name], rgb(tone)
        cut = [[shape((x + 0.5) * scale, (y + 0.5) * scale) for x in range(side)] for y in range(side)]

        def held(x, y):
            return 0 <= x < side and 0 <= y < side and cut[y][x]
        sheet = Flat(side, side)
        tones = {'face': face, 'lit': mixed(face, rgb(lit), 0.55), 'shade': mixed(face, rgb(shade), 0.55), 'rim': rgb(rim)}
        for y in range(side):
            for x in range(side):
                if held(x, y):
                    away = not (held(x + 1, y) and held(x, y + 1))
                    met = not (held(x - 1, y) and held(x, y - 1))
                    tone_of = 'lit' if met else 'shade' if away else 'face'
                elif any(held(x + dx, y + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)):
                    tone_of = 'rim'
                else:
                    continue
                sheet.put(x, y, tones[tone_of][:3] + (round(255 * alpha),))
        return sheet
    return draw


def him(frame):
    """The Sexton on his plinth: an oxblood cloak and hood over dark iron,
    one lens lit, his shoulders a pixel higher as he breathes in."""
    def draw():
        up = (0, 1, 2, 1)[frame]
        cloak, line, iron = rgb('#4a1614'), rgb('#120505'), rgb('#2a2f34')
        sheet, whole = Flat(200, 416), (0, 0, 200, 416)
        body = polygon((62, 96 - up), (138, 96 - up), (172, 372), (28, 372))
        hood = any_of(circle(100, 62 - up, 40), polygon((62, 70 - up), (138, 70 - up), (150, 112), (50, 112)))
        sheet.shape(any_of(box(64, 360, 92, 414, 4), box(108, 360, 136, 414, 4)), iron, whole)
        sheet.shape(body, cloak, whole).outline(body, line, whole)
        sheet.shape(polygon((92, 112), (108, 112), (118, 372), (82, 372)), iron, whole)
        sheet.shape(hood, mixed(cloak, rgb('#000000'), 0.15), whole).outline(hood, line, whole)
        sheet.shape(box(80, 48 - up, 120, 84 - up, 14), rgb('#0b0c0e'), whole)
        return sheet.shape(circle(110, 64 - up, 5), rgb('#7fe0e6'), whole)
    return draw


def flame(frame):
    """A candle's flame, leaning one way and the other through its frames."""
    def draw():
        lean, tall = (0, 1, 2, 1, 0, -1)[frame], (0, 2, 1, 3, 1, 2)[frame]

        def drop(wide, foot, head):
            def inside(x, y):
                if not head <= y <= foot:
                    return False
                up = (foot - y) / (foot - head)
                half = wide * math.sin(math.pi * min(1.0, 0.18 + up * 0.82))
                return abs(x - 9 - lean * up) <= half
            return inside
        sheet, whole = Flat(18, 34), (0, 0, 18, 34)
        for shape, colour in ((drop(6.4, 32, 2 + tall), '#b85a10'), (drop(4.4, 31, 9 + tall), '#ee9222'),
                              (drop(2.6, 30, 16 + tall), '#fff0c0')):
            sheet.shape(shape, rgb(colour), whole)
        return sheet
    return draw


def halo():
    """The light a candle throws: rings of amber, fainter outward."""
    sheet, whole = Flat(150, 150), (0, 0, 150, 150)
    for reach, alpha in ((74, 14), (58, 26), (42, 42), (26, 62)):
        sheet.shape(circle(75, 75, reach), rgb('#c86a1c')[:3] + (alpha,), whole)
    return sheet


def fixture_print():
    """A print between its four corners, over a scale: a jointed hand."""
    sheet = Flat(420, 160, rgb('#0a110b'))
    for x, step in ((6, 1), (413, -1)):
        for y, step_y in ((6, 1), (139, -1)):
            for at in range(14):
                sheet.put(x + at * step, y, PICKED_LINE)
                sheet.put(x, y + at * step_y, PICKED_LINE)
    for x in range(20, 400, 10):
        sheet.rect(x, 150 if x % 50 else 146, x + 1, 155, PICKED_LINE)
    hand = any_of(box(96, 54, 186, 108, 10), *(box(180, 52 + 15 * n, 300 - 16 * abs(n - 1), 63 + 15 * n, 5) for n in range(4)))
    return sheet.shape(hand, rgb('#3f6e4a'), (90, 40, 320, 120)).outline(hand, rgb('#b4dda6'), (90, 40, 320, 120))


def mark(shape, colour=BRASS):
    """A brass mark of 13 x 13 px in a dark edge."""
    def draw():
        sheet = Flat(13, 13)
        return sheet.shape(shape, colour, (0, 0, 13, 13)).outline(shape, BRASS_LOW, (0, 0, 13, 13))
    return draw


def pointer():
    """The pointer, a lancet's blade: its left leaf bone, its right brass,
    its tip at (2, 2)."""
    blade = polygon((1, 1), (25, 17), (15, 20), (18, 31), (13, 33), (9, 22), (3, 27))
    sheet, whole = Flat(30, 36), (0, 0, 30, 36)
    sheet.shape(blade, rgb('#f0e2bd'), whole)
    sheet.shape(lambda x, y: blade(x, y) and x > y * 0.72 + 1.2, BRASS, whole)
    return sheet.outline(blade, rgb('#040403'), whole)


def nothing():
    """The pointer's picture while the keys or a pad drive."""
    return Flat(1, 1)


PAGES = ('body', 'skills', 'notebook', 'map', 'law')
SKILLS = ('saw', 'gun', 'litany', 'wrack')
NEEDS = ('food', 'rest', 'spirit', 'corruption')
# A mark's grades: its tile, its line, its corners and its sign.
GRADES = {
    'noted': ('#0f1b14', '#2c4a36', '#5c9463', '#639b69'),
    'mind': ('#183024', '#4a7556', '#cdeebf', '#dcf2d2'),
    'failing': ('#42230a', '#a8641a', '#ffd27a', '#ffb84a'),
    'once': ('#501712', '#b0452a', '#ffc9b0', '#ffd0bc'),
}


def ui():
    """The screens' parts, by name: `tools/ui.md` says what each is."""
    paper_sign = {'rim': '#0a0603', 'lit': '#5b4c33', 'shade': '#0a0603'}
    drawn = {f'ui_page_{layout}': page(layout) for layout in ('title', 'menus', 'notebook')}
    drawn |= {'ui_column': column, 'ui_tabs': tabs, 'ui_tab_on': tile(PICKED, PICKED_LINE, PICKED_LINE, 46, 32)}
    drawn |= papers('ui_menu', 424, 60) | papers('ui_entry', 572, 58, 'dark_lit') | papers('ui_slip', 346, 74)
    drawn |= {
        'ui_focus': corners,
        'ui_pane': lambda: pane(Flat(455, 132), 10, 10, 435, 112),
        'ui_tile': tile(GLASS, GLASS_LINE, PICKED_LINE),
        'ui_skill': window('#3c5a44'), 'ui_skill_lit': window('#b89848'), 'ui_skill_no': window('#e0623c'),
        'ui_light_fuel': light('#2a563c', '#38704c'), 'ui_light_corruption': light('#7db47a', '#a4d49a'),
        'ui_bead': bead('#6fae6c'), 'ui_bead_low': bead('#d8522c'), 'ui_bead_off': bead(None),
        'ui_halo': halo, 'ui_print': fixture_print,
        'ui_diamond': mark(lambda x, y: abs(x - 6.5) + abs(y - 6.5) <= 6),
        'ui_diamond_red': mark(lambda x, y: abs(x - 6.5) + abs(y - 6.5) <= 6, rgb('#d9603c')),
        'ui_chevron': mark(lambda x, y: 3 <= y - abs(x - 6.5) <= 7),
        'ui_chevron_left': mark(lambda x, y: 3 <= x - abs(y - 6.5) <= 7),
        'ui_chevron_right': mark(lambda x, y: 6 <= x + abs(y - 6.5) <= 10),
        'ui_joint': mark(circle(6.5, 6.5, 4.6)),
        'ui_pointer': pointer, 'ui_pointer_none': nothing,
    }
    for name in PAGES:
        drawn[f'ui_sign_{name}'] = sign(name)
        # At 72 and 42 % as `ui.md` means them, to the eye: the engine blends
        # in linear light, where a pale sign on a dark ground takes less.
        drawn[f'ui_sign_{name}_rest'] = sign(name, alpha=0.58)
        drawn[f'ui_sign_{name}_shut'] = sign(name, alpha=0.26)
        drawn[f'ui_sign_{name}_rail'] = sign(name, '#1f160b', 28, **paper_sign)
        drawn[f'ui_sign_{name}_rail_on'] = sign(name, '#dcf2d2', 28)
    drawn['ui_sign_body_empty'] = sign('body', '#2a4634')
    drawn['ui_sign_body_low'] = sign('body', '#ff8a66')
    for name in SKILLS:
        drawn[f'ui_sign_{name}'] = sign(name, '#dcf2d2')
        drawn[f'ui_sign_{name}_dim'] = sign(name, '#4d7a55')
    for grade, (fill, line, corner, tone) in GRADES.items():
        drawn[f'ui_mark_{grade}'] = tile(rgb(fill), rgb(line), rgb(corner))
        drawn |= {f'ui_sign_{need}_{grade}': sign(need, tone, 28) for need in NEEDS}
    drawn |= {f'ui_him_{n}': him(n) for n in range(4)} | {f'ui_flame_{n}': flame(n) for n in range(6)}
    return {name: (draw, False) for name, draw in drawn.items()}


# The parts that are light or stand back, whose pixels are part clear.
TRANSLUCENT = ('ui_column', 'ui_halo', '_rest', '_shut')

# Each family's sprites: its name, its drawing and whether it stands on its
# lowest row.
FAMILIES = {
    'skeleton': {
        'person': (person, True),
        'town_blight': (lambda: ground('#4b3653', '#3a2941'), False),
        'site_ground': (lambda: ground('#6f6b4e', '#5b573f'), False),
        'site_wall': (lambda: wall('#8f8862', '#5e5a43', '#4a4735', '#7c7655'), False),
    },
    'town': {
        'cot': (cot, False),
        'board': (board, False),
    },
    'outside': {
        'gaunt': (gaunt, True),
        'raider': (raider, True),
        'slug': (slug, False),
        'salvage': (salvage, False),
        'remains': (remains, False),
    },
    'ui': ui(),
}


def opaque(row):
    """Which of a row's pixels are drawn."""
    return [row[i + 3] == 255 for i in range(0, len(row), 4)]


def problem(name, stands, image):
    """What is wrong with a drawn sprite, `None` when nothing is: a pixel
    neither clear nor opaque, a standing sprite with an empty lowest row, a
    ground diamond whose rows would not meet their neighbours'."""
    width, _height, rows = image
    for y, row in enumerate(rows):
        if name.endswith(TRANSLUCENT):
            break
        if any(row[i] not in (0, 255) for i in range(3, len(row), 4)):
            return f'{name}: row {y} holds a pixel neither clear nor opaque'
    if stands and not any(opaque(rows[-1])):
        return f'{name}: its lowest row is empty, so it would not stand on it'
    if name.endswith(('_ground', '_blight')):
        for y, row in enumerate(rows):
            drawn = opaque(row)
            run = 4 * min(y, len(rows) - 1 - y) + 2
            left = (width - run) // 2
            if drawn != [left <= x < left + run for x in range(width)]:
                return f'{name}: row {y} is not the diamond\'s {run} texels'
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=SPRITES,
                        help='the folder to write, assets/sprites/ by default')
    parser.add_argument('families', nargs='*', metavar='family',
                        help=f'the families to draw, of {", ".join(FAMILIES)}; '
                             'every one by default')
    args = parser.parse_args()
    unknown = [name for name in args.families if name not in FAMILIES]
    if unknown:
        parser.error(f'no family {", ".join(unknown)}')
    images = {}
    for family in args.families or FAMILIES:
        for name, (draw, stands) in FAMILIES[family].items():
            drawn = draw()
            if isinstance(drawn, Flat):
                image = (drawn.width, drawn.height, [bytes(row) for row in drawn.rows])
            else:
                width, height, layers = drawn
                image = (width, height, render(width, height, layers, grid=1))
            wrong = problem(name, stands, image)
            if wrong:
                print(f'placeholders: {wrong}', file=sys.stderr)
                return 1
            images[name] = image
    args.out.mkdir(parents=True, exist_ok=True)
    for name, image in images.items():
        (args.out / f'{name}.png').write_bytes(png.encode(*image))
    print(f'wrote {len(images)} sprites to {args.out}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
