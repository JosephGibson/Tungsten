"""The game's own signs, the `ui_signs` family's builder: one for each of his
four skills (`SKILLS`), each of his five pages (`PAGES`) and each of the 15
things a mark can say of him (`MARKS`), each a function of its size, 42 or 28
texels a side, so a page's is drawn anew for the rail.

- A sign is cut in relief: three tones of one colour, its face, its lit edge
  toward the top left and its shaded edge away from it (`tones`), chosen by
  6 x 6 samples a texel, and a rim a texel wide all round it (`coloured`).
- Most are flat shapes laid one over another (`relief`): each has a bevel and
  a dark line round it where it covers another, or is cut out of the rest, to
  what lies behind the sign or, `DEEP`, to its rim's dark.
- What he has himself is his own (`Limbs`, `traced`): his face and his boots
  are the `sexton` family's model, and his hands and arms are built on its
  bones at sizes a sign can hold, each seen from a side of its own, with a
  dark line round each piece that stands before another.
- A sign's colour is a tone of the direction's Relief by its state (`TONES`).
  At rest and shut a page's is its bright one, part clear. In ink the lines
  inside it are clear, so the rail's paper draws them.

Each run checks, beyond what `screens.save` holds of every picture, that a
sign leaves its outer texels to its rim, that the heart fills the rows his
health lights (`LIT`), that no more than `THIN` in a hundred of a sign's
texels lie in a line under two texels wide, and that no two signs of a size
share more than `ALIKE` in a hundred of the texels they fill, so each is told
by its shape alone; it writes nothing when one fails.

    python3 -B tools/ui_signs.py            # write the game's assets/
    python3 -B tools/ui_signs.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/ui_signs.json`, which `tungsten asset
build` runs, and needs numpy, as `screens.py` does.
"""
import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import numpy as np  # noqa: E402

import screens  # noqa: E402
import sexton  # noqa: E402
from screens import CLEAR, Sheet, shifted, slope  # noqa: E402
from sexton import minus, plus, times  # noqa: E402
from toolkit import sdf  # noqa: E402

LARGE, SMALL = 42, 28  # a sign's sizes: a skill's and a page's, a mark's and the rail's
SAMPLES = 6  # a texel's samples a side
TONES = {'bright': 0, 'noted': 3, 'failing': 6, 'once': 9, 'dim': 12, 'red': 15, 'low': 18, 'empty': 21, 'ink': 24}  # its three steps' first
GRADES = {'noted': 'noted', 'mind': 'bright', 'failing': 'failing', 'once': 'once'}
FAINT = {'rest': 148, 'shut': 66}  # a page's alpha at rest and shut
LIT, THIN, ALIKE = (2, 40), 8, 60
LINE = 1.1  # texels, the dark line round a shape that covers another
BOLT = -5  # the piece of a model that is cut out as a bolt's hole
DEEP = -2  # a texel's tone in a hole that no light comes through


# ---- distances ----
#
# How far each sample is from a shape's edge, in texels, under 0 inside it.


def dot(cx, cy, r):
    return lambda x, y: np.sqrt((x - cx) * (x - cx) + (y - cy) * (y - cy)) - r


def oval(cx, cy, rx, ry):
    """Near an ellipse's distance: exact on its edge."""
    least = min(rx, ry)

    def far(x, y):
        a, b = (x - cx) / rx, (y - cy) / ry
        return (np.sqrt(a * a + b * b) - 1.0) * least
    return far


def ring(cx, cy, r, width):
    middle = dot(cx, cy, r)
    return lambda x, y: np.abs(middle(x, y)) - width / 2.0


def box(x0, y0, x1, y1, r=0.0):
    """A rectangle, its corners rounded by `r` within it."""
    cx, cy, half, high = (x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0 - r, (y1 - y0) / 2.0 - r

    def far(x, y):
        a, b = np.abs(x - cx) - half, np.abs(y - cy) - high
        out, down = np.maximum(a, 0.0), np.maximum(b, 0.0)
        return np.sqrt(out * out + down * down) + np.minimum(np.maximum(a, b), 0.0) - r
    return far


def bar(points, width, foot=None):
    """The line through `points`, its ends round, `width` texels wide or from
    `width` at its first to `foot` at its last."""
    sizes = [math.sqrt((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])) for a, b in zip(points, points[1:])]
    whole, foot = sum(sizes), width if foot is None else foot

    def far(x, y):
        best, run = np.inf, 0.0
        for (ax, ay), (bx, by), size in zip(points, points[1:], sizes):
            dx, dy = (bx - ax) / size, (by - ay) / size
            t = np.minimum(np.maximum((x - ax) * dx + (y - ay) * dy, 0.0), size)
            ex, ey = x - ax - t * dx, y - ay - t * dy
            best = np.minimum(best, np.sqrt(ex * ex + ey * ey) - (width + (foot - width) * (run + t) / whole) / 2.0)
            run += size
        return best
    return far


def poly(*points, soft=0.0):
    """A polygon by its corners, even-odd, grown by `soft` with round
    corners."""
    edges = list(zip(points, points[1:] + points[:1]))

    def far(x, y):
        best, held = np.inf, np.zeros(x.shape, bool)
        for (ax, ay), (bx, by) in edges:
            dx, dy = bx - ax, by - ay
            t = np.minimum(np.maximum(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy), 0.0), 1.0)
            ex, ey = x - ax - t * dx, y - ay - t * dy
            best = np.minimum(best, np.sqrt(ex * ex + ey * ey))
            if ay != by:
                held ^= ((ay > y) != (by > y)) & (x < ax + (y - ay) * dx / dy)
        return np.where(held, -best, best) - soft
    return far


def drop(x, y, r, tall):
    """A drop: a disc about (x, y) drawn up to a point `tall` over it."""
    lean = math.degrees(math.acos(r / tall))
    turn = [math.radians(270.0 + lean + (360.0 - 2.0 * lean) * k / 24.0) for k in range(25)]
    return poly((x, y - tall), *((x + r * math.cos(a), y + r * math.sin(a)) for a in turn))


def under(row):
    return lambda x, y: row - y


def above(row):
    return lambda x, y: y - row


def any_of(*shapes):
    def far(x, y):
        best = np.inf
        for shape in shapes:
            best = np.minimum(best, shape(x, y))
        return best
    return far


def both(*shapes):
    def far(x, y):
        best = -np.inf
        for shape in shapes:
            best = np.maximum(best, shape(x, y))
        return best
    return far


def less(shape, *holes):
    return both(shape, *((lambda x, y, hole=hole: -hole(x, y)) for hole in holes))


def turned(degrees, cx, cy, shape):
    """`shape` turned about (cx, cy), the way a clock runs."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return lambda x, y: shape(cx + (x - cx) * c + (y - cy) * s, cy - (x - cx) * s + (y - cy) * c)


# ---- relief ----


def summed(field):
    """Each texel's samples of a field, added up."""
    total = np.zeros([n // SAMPLES for n in field.shape])
    for j in range(SAMPLES):
        for i in range(SAMPLES):
            total = total + field[j::SAMPLES, i::SAMPLES]
    return total


def tones(held, lean, lit, shaded, deep=None):
    """Each texel's tone, 0 shaded, 1 its face, 2 lit, `DEEP` or `CLEAR`, from
    its samples: those the sign holds, how far each faces the light, and those
    in a deep hole."""
    count = summed(held)
    light = summed(np.where(held, lean, 0.0)) / np.maximum(count, 1.0)
    empty = CLEAR if deep is None else np.where(summed(deep) * 2.0 >= SAMPLES * SAMPLES, DEEP, CLEAR)
    return np.where(count * 2.0 >= SAMPLES * SAMPLES, 1 + (light > lit).astype(np.int64) - (light < shaded), empty)


def laid(*shapes, line=LINE, cut=None, lean=0.0):
    """Shapes for `relief`, each over what is before it, with a dark line
    `line` texels wide round it there: its bevel `cut` texels wide, and
    `lean` how far its whole face is turned to the light."""
    return [(shape, line, cut, lean) for shape in shapes]


def gone(*shapes, deep=False):
    """Shapes for `relief` cut out of what is before them, `deep` or through."""
    return [(shape, None, deep, 0.0) for shape in shapes]


def relief(size, *pieces):
    """A flat sign's tones, from the shapes `laid` and `gone` one after
    another."""
    y, x = np.mgrid[0:size * SAMPLES, 0:size * SAMPLES]
    x, y = (x + 0.5) / SAMPLES, (y + 0.5) / SAMPLES
    height, held, turn, hole = np.zeros(x.shape), np.zeros(x.shape, bool), np.zeros(x.shape), np.zeros(x.shape, bool)
    for shape, line, cut, lean in pieces:
        far = shape(x, y)
        if line is None:  # a hole, `cut` whether it is a deep one
            held, height, hole = held & (far >= 0.0), np.where(far < 0.0, 0.0, height), hole | ((far < 0.0) & cut)
            continue
        cut = cut or (2.2 if size == LARGE else 1.7)
        height = np.where(far < 0.0, np.minimum(-far, cut), np.where(far < line, 0.0, height))
        turn = np.where(far < 0.0, lean, turn)
        held = (far < 0.0) | (held & (far >= line))
    return middled(tones(held, slope(height) * (SAMPLES / 2.0) + turn, 0.34, -0.34, hole), size)


def middled(tone, n):
    """A sign's tones in the middle of a picture `n` texels a side."""
    down, over = np.nonzero(tone != CLEAR)
    top, left = (int(int(v.min()) + int(v.max()) + 1 - n) // 2 + n for v in (down, over))
    return np.pad(tone, n, constant_values=CLEAR)[top:top + n, left:left + n]


def sized(n):
    """(k, at): how a sign drawn in a frame of 42 is held in one of `n`, a
    width's factor and a point's place."""
    k = n / LARGE
    return k, lambda *point: tuple(v * k for v in point)


# ---- his skills, but his fist ----


def gun(n):
    """A heavy sidearm, side on: a deep casing over a riveted plate, a thick
    barrel to a round muzzle turned enough to show its bore, a ribbed grip
    raked back and an upright magazine, clear of the count in its window's
    corner. Its long edges lie on whole texels, so none of them steps."""
    casing, plate = poly((4, 5), (24, 5), (24, 15), (0, 15), (0, 9)), poly((0, 15), (24, 15), (29, 17), (29, 22), (2, 22), (0, 20))
    sights, rivets = (box(4, 1, 9, 5), box(19, 2, 22, 5)), [box(x, 18, x + 2, 20) for x in (4, 13, 22)]
    barrel, muzzle = box(23, 6, 36, 18), any_of(box(29.6, 3.6, 36.6, 20.4), oval(36.6, 12, 3.4, 8.4))
    face, bore = oval(36.8, 12, 3.0, 7.6), oval(37.0, 12, 2.0, 5.4)
    guard, trigger = less(box(9, 21, 20, 30, 1.0), box(11, 21, 18, 28)), box(14, 21, 16, 26)
    grip = poly((4, 21), (12, 21), (9.4, 31.4), (10, 35), (0, 35), (0.4, 32))
    ribs = [box(x, y, x + 5, y + 1) for x, y in ((4.6, 24), (3.6, 27), (2.8, 30))]
    magazine, foot = box(21, 20, 29, 36), box(21, 36, 29, 39.4)
    # A lean of 9 is one tone all over, whatever its bevel.
    return relief(n, *laid(guard, trigger, line=0.0), *laid(grip, line=1.0), *gone(*ribs), *laid(magazine, foot, line=1.0),
                  *laid(barrel, muzzle, line=0.0, cut=3.0), *laid(face, line=0.0, lean=-9.0), *gone(bore, deep=True),
                  *laid(plate, line=1.0, lean=-1.0), *laid(casing, line=1.0), *laid(*sights, line=0.0), *gone(box(6, 6, 7, 14)),
                  *gone(box(9, 8, 20, 11), deep=True), *laid(box(11, 9, 17, 11), line=0.0), *laid(*rivets, line=0.0, lean=9.0))


def litany(n):
    """Two hands joined, the left one iron, the right one flesh."""
    def half(side):
        def at(*points):
            return [(21 + side * x, y) for x, y in points]
        hand = poly(*at((0.7, 2.4), (3.0, 2.6), (5.4, 8.6), (7.8, 15.5), (9.0, 21.0), (9.6, 25.6), (6.2, 30.6), (0.7, 25.4)), soft=0.2)
        thumb = bar(at((6.6, 25.2), (4.6, 19.6), (2.2, 14.4)), 4.0, 3.0)
        return hand, thumb, poly(*at((9.8, 24.2), (4.4, 29.8), (12.6, 39.8), (19.4, 34.2)), soft=0.2)
    (iron, iron_thumb, cuff), (flesh, thumb, sleeve) = half(-1), half(1)
    joints = [bar(((21.0, y), (21.0 - wide, y + wide * 0.32)), 1.5) for y, wide in ((8.4, 9), (13.4, 11))]
    band = turned(39, 7.4, 33.6, box(0, 32.6, 16, 34.6))
    return relief(n, *laid(iron), *gone(*joints), *laid(flesh), *laid(iron_thumb, thumb, cuff, line=1.2), *gone(band),
                  *laid(sleeve, line=1.2))


def wrack(n):
    """A round maw ringed with teeth, on the folds of the neck that lifts
    it."""
    cx, cy, rx, ry = 23.0, 17.8, 13.0, 12.2
    whole, mouth, throat, teeth = oval(cx, cy, 17.4, 16.2), oval(cx, cy, rx, ry), oval(cx, cy, 8.0, 7.4), []
    # Each fang: where it stands round the maw, half its width, its length.
    for angle, wide, tall in ((-20, 3.2, 10.0), (20, 3.2, 12.0), (-62, 2.6, 6.6), (62, 2.6, 6.6), (-136, 2.9, 8.8),
                              (136, 2.9, 7.2), (180, 2.8, 7.4)):
        dx, dy = math.sin(math.radians(angle)), -math.cos(math.radians(angle))
        x, y = cx + (rx + 1.2) * dx, cy + (ry + 1.2) * dy
        # It hangs or rises more than it points inward, as a mouth's do.
        px, py = -0.25 * dx, -0.25 * dy + math.copysign(0.75, -dy)
        reach = (tall + 1.2) / math.sqrt(px * px + py * py)
        teeth.append(poly((x + wide * dy, y - wide * dx), (x - wide * dy, y + wide * dx), (x + reach * px, y + reach * py), soft=0.1))
    return relief(n, *laid(oval(10.0, 32.4, 8.4, 7.4), oval(14.6, 26.8, 12.4, 11.4), whole, line=1.6), *laid(mouth, line=0.0, lean=-1.0),
                  *gone(throat, deep=True), *laid(*teeth, line=0.9, cut=1.7), *laid(less(whole, mouth), line=0.0))


# ---- his pages, but his hand ----


def heart(n):
    """A heart with two cut pipes, on the rows of `LIT`."""
    k, at = sized(n)
    whole = poly(*(at(*p) for p in ((21, 39.6), (7.4, 28.0), (3.6, 22.0), (3.2, 17.4), (5.8, 13.6), (10.6, 12.0), (15.8, 13.0),
                                    (20.6, 16.2), (26.0, 12.8), (31.0, 12.0), (36.0, 13.6), (38.8, 17.4), (38.4, 22.0),
                                    (34.6, 28.0))), soft=0.3)
    left = bar((at(17.6, 18), at(14.6, 7.0)), 6.4 * k)
    right = bar((at(24.6, 18), at(24.8, 10.2), at(28.4, 6.6)), 5.8 * k)
    ends = (turned(-15, *at(14.1, 5.2), box(*at(10.0, 3.5), *at(18.2, 6.9), 0.6)),
            turned(48, *at(30.2, 5.5), box(*at(26.6, 3.9), *at(33.8, 7.1), 0.6)))
    return relief(n, *laid(left, right), *laid(*ends, line=1.0 if n == LARGE else 0.0), *laid(whole, line=0.0))


def notebook(n):
    """An open book, a strap with its buckle across one leaf."""
    k, at = sized(n)

    def shape(*points):
        return poly(*(at(*p) for p in points))
    boards = shape((1.5, 11), (40.5, 11), (40.5, 36.5), (24, 36.5), (21, 38.5), (18, 36.5), (1.5, 36.5))
    leaves = [shape(*((21 + side * x, y) for x, y in ((18, 8), (12, 6.5), (6, 7.5), (0.8, 11), (0.8, 35), (6, 32), (12, 31), (18, 32.5))))
              for side in (-1, 1)]
    rows = (13.5, 19, 24.5) if n == LARGE else (15, 22.5)
    lines = [bar((at(6.5, y), at(16.5, y + 2.2)), max(1.5, 1.7 * k)) for y in rows]
    strap = box(*at(29.0, 5.2), *at(32.8, 38))
    buckle = less(box(*at(27.0, 17), *at(34.8, 25), 0.8), box(*at(29.6, 19.6), *at(32.2, 22.4)))
    return relief(n, *laid(boards, *leaves), *gone(*lines), *laid(strap, buckle))


def chart(n):
    """A sheet in three folds, a road across it to a place."""
    k, at = sized(n)

    def fold(x0, y0, x1, y1):
        return poly(at(x0, y0), at(x1, y1), at(x1, y1 + 25.5), at(x0, y0 + 25.5))
    road = bar([at(*p) for p in ((6, 28), (11, 24.5), (16, 26), (21, 22), (24, 16.5), (30, 17.5), (33, 23))], max(2.0, 2.4 * k))
    return relief(n, *laid(fold(3, 7, 14.4, 11.5)), *laid(fold(15.6, 11.5, 26.4, 7), lean=-0.6), *laid(fold(27.6, 7, 39, 11.5)),
                  *gone(road), *laid(dot(*at(33.2, 26.5), 3.0 * k), line=1.2))


def law(n):
    """A pair of scales, one pan low."""
    k, at = sized(n)

    def pan(x, y):
        """A pan hung from (x, y): by two chains, or by one on the rail."""
        feet = (x - 5.0, x + 5.0) if n == LARGE else (x,)
        chains = any_of(*(bar((at(x, y), at(foot, y + 13)), 1.6 if n == LARGE else 2.0) for foot in feet))
        return [*laid(chains, line=0.0), *laid(both(oval(*at(x, y + 13), 7.4 * k, 6.4 * k), under((y + 13) * k)))]
    post = any_of(bar((at(21, 6), at(21, 35)), 3.4 * k), poly(at(11, 39.5), at(14, 35.5), at(28, 35.5), at(31, 39.5)))
    beam = bar((at(6.5, 14.5), at(21, 9.8), at(35.5, 5.6)), 3.4 * k)
    return relief(n, *pan(8.5, 14.5), *pan(33.5, 6.0), *laid(post, beam, dot(*at(21, 7.5), 3.4 * k)))


# ---- what a mark says ----


def food(n):
    """A bowl heaped, a spoon stood in it."""
    heap = [dot(6.6, 12.8, 3.8), dot(12.4, 11.2, 4.5)]
    spoon = any_of(bar(((17.4, 15.0), (22.0, 6.4)), 2.2), turned(28, 23.2, 4.4, oval(23.2, 4.4, 2.7, 3.8)))
    bowl = any_of(both(oval(12.8, 15.6, 11.4, 8.2), under(15.6)), box(8.2, 22.2, 17.4, 25.2, 0.6))
    return relief(n, *laid(*heap, spoon, line=0.9), *laid(bowl, box(1.0, 13.8, 24.6, 17.0, 1.2), line=0.0))


def rest(n):
    """A cot, side on."""
    pillow, sleeper = box(5.2, 11.4, 11.2, 15.6, 1.6), poly((12, 16), (13, 12.6), (17, 11.0), (22.6, 13.2), (23.2, 16), soft=0.3)
    return relief(n, *laid(pillow, sleeper, box(3.0, 16.2, 25.4, 20.4, 0.6)),
                  *laid(box(1.4, 6.6, 4.6, 23.8, 0.8), box(23.2, 10.8, 26.4, 23.8, 0.8), line=0.8))


def spirit(n):
    """A lit candle in a dish with a loop to carry it by."""
    flame = poly((12.4, 0.6), (13.6, 3.6), (14.8, 6.0), (14.6, 8.4), (12.8, 9.8), (10.4, 9.8), (8.8, 8.2), (8.8, 5.8), (11.0, 3.4), soft=0.2)
    wax = any_of(box(7.6, 11.4, 16.0, 24.0, 0.8), bar(((7.6, 12.6), (7.6, 17.0)), 2.6))
    dish = both(oval(11.4, 21.4, 10.6, 5.2), under(21.4))
    return relief(n, *laid(ring(23.0, 20.4, 3.0, 2.2), flame, wax), *laid(dish, line=1.0))


def corruption(n):
    """One coil winding into a hole."""
    def at(k):
        angle, r = math.radians(250 + k / 60 * 1.8 * 360), 3.6 + 8.2 * k / 60
        return 14.0 + r * math.cos(angle), 13.8 + r * math.sin(angle)
    points = [at(k) for k in range(61)]
    return relief(n, *laid(any_of(bar(points[:37], 1.6, 4.0), bar(points[36:], 4.0, 1.6))))


def eye(n):
    """An eye under a heavy lid."""
    lens = both(dot(14, 22.5, 14.2), dot(14, 7.5, 14.2))
    white = less(lens, above(13.4), dot(14, 15, 5.0))
    iris = less(both(dot(14, 15, 3.9), under(13.4)), dot(14, 16, 1.2))
    brow = bar(((3.6, 7.6), (9, 3.8), (15, 2.8), (21, 4.0), (25.0, 7.2)), 2.4, 2.0)
    return relief(n, *laid(both(lens, above(13.4)), white, iris, brow))


def sought(n):
    """A hand bell, swung."""
    bell = poly((11.2, 7.4), (16.8, 7.4), (19.4, 11.0), (20.2, 16.4), (22.8, 20.0), (5.2, 20.0), (7.8, 16.4), (8.6, 11.0), soft=0.3)
    grip = any_of(bar(((14, 7), (14, 3)), 2.8), dot(14, 2.6, 2.3))
    grip, clapper, bell, lip = (turned(22, 14, 14, shape) for shape in (grip, dot(14, 24.0, 2.4), bell, box(4.2, 19.4, 23.8, 22.0, 1.0)))
    swing = [bar(points, 2.2) for points in (((2.2, 11.6), (2.6, 7.6), (5.0, 4.2)), ((25.6, 13.6), (25.8, 18.0), (24.8, 22.4)))]
    return relief(n, *laid(grip), *laid(clapper, bell, line=0.0), *laid(lip, line=1.0), *laid(*swing))


def bleeding(n):
    """Three drops, one large."""
    return relief(n, *laid(drop(10.0, 18.6, 7.1, 17.2), drop(22.4, 8.4, 3.5, 7.2), drop(21.8, 21.8, 4.2, 9.0)))


def torso(n):
    """His trunk, its arms cut short, and the arm on his back over it."""
    def at(side, *points):
        return [(10.0 + side * x, y) for x, y in points]
    half = (2.0, 3.6), (2.2, 6.6), (5.4, 8.4), (5.4, 13.4), (3.6, 18.6), (4.8, 24.0), (4.6, 26.6)
    trunk = poly(*at(1, *half), *at(-1, *reversed(half)), soft=0.2)
    stumps = [bar(at(side, (6.6, 10.6), (7.8, 17.4)), 5.0, 3.8) for side in (-1, 1)]
    jaws = [bar(((23.0, 5.6), (x, 8.8), (foot, 12.0)), 2.2, 2.0) for x, foot in ((20.8, 21.5), (24.8, 24.2))]
    arm = any_of(bar(((14.0, 9.6), (18.6, 2.6), (23.0, 5.6)), 3.0), *jaws)
    folds = [bar(at(side, *points), 1.2) for side in (-1, 1) for points in (((0.0, 13.6), (2.6, 14.9), (5.2, 13.2)), ((4.6, 21.8), (1.4, 26.0)))]
    return relief(n, *laid(arm, *stumps), *laid(trunk, line=0.9), *gone(*folds, box(9.4, 9.6, 10.6, 13.6)))


def supply(n):
    """A squat can with a screw cap."""
    can = poly((3.6, 16.2), (9.4, 10.4), (23.8, 10.4), (24.4, 11.0), (24.4, 26.0), (3.6, 26.0), soft=0.6)
    cap, neck = (turned(-45, 6.2, 12.8, shape) for shape in (box(2.6, 3.6, 9.8, 8.0, 0.6), box(3.8, 7.0, 8.6, 13.0)))
    handle = less(box(12.6, 3.6, 24.0, 13.0, 2.2), box(15.0, 6.0, 21.6, 13.0, 0.8))
    return relief(n, *laid(handle, neck), *laid(can, line=0.0), *laid(cap, line=1.0), *gone(drop(14.2, 20.6, 3.4, 7.4)))


def heat(n):
    """Three waves over a riveted plate."""
    waves = [bar([(x + 1.9 * math.sin(math.radians(k * 30.0)), 17.0 - k * 1.25) for k in range(13)], 3.0, 2.2) for x in (6.2, 14.0, 21.8)]
    return relief(n, *laid(*waves, box(1.4, 20.0, 26.6, 26.4, 0.8)), *gone(*(dot(x, 23, 1.2) for x in (6, 14, 22))))


# ---- what is himself ----

LIGHT = sdf.unit((-0.62, -0.70, 0.35))
KNUCKLES = (-0.98, -0.33, 0.33, 0.98)  # his iron hand's, across its palm


def traced(model, face, n, across, centre, right, toward, pieces, line, marks=None):
    """A model's tones by `screens.seen`, `across` of its units to the
    picture and `centre` near its middle. `pieces` numbers each part's piece
    of the sign, and a dark line `line` texels wide is cut round a piece where
    it stands before another, the lower number where the two meet level.
    `marks` is what else to cut, from the frame."""
    wide = (n + 8) * SAMPLES
    frame = screens.seen(model, face, wide, wide, n * SAMPLES / across, centre, right, toward)
    piece, depth = np.array([*pieces, -1], np.int64)[frame.part], frame.depth
    lean = frame.normal[..., 0] * LIGHT[0] + frame.normal[..., 1] * LIGHT[1] + frame.normal[..., 2] * LIGHT[2]
    lost, reach = np.zeros(frame.hit.shape, bool), int(line * SAMPLES + 0.5)
    for dy in range(-reach, reach + 1):
        for dx in range(-reach, reach + 1):
            if 0 < dx * dx + dy * dy <= reach * reach:
                other, far = shifted(piece, dy, dx), shifted(depth, dy, dx)
                apart = (other >= 0) & (piece >= 0) & (other != piece)
                lost |= apart & ((far < depth - 0.16) | ((far < depth + 0.16) & (other < piece)))
    if BOLT in pieces:
        lost |= bolt(piece == BOLT)
    if marks:
        lost |= marks(frame)
    return middled(tones(frame.hit & ~lost, lean, 0.50, -0.16), n)


def bolt(held):
    """The samples of a hole two texels wide, on whole texels, where a bolt's
    lie."""
    y, x = np.mgrid[0:held.shape[0], 0:held.shape[1]]
    down, over = np.nonzero(held)
    cx, cy = (int((int(v.min()) + int(v.max()) + 1) / 2.0 / SAMPLES + 0.5) * SAMPLES for v in (over, down))
    return (np.abs(x + 0.5 - cx) < SAMPLES) & (np.abs(y + 0.5 - cy) < SAMPLES)


class Limbs:
    """A part of him for a sign: pieces of his own figure, at rest, and what
    is built on it since, each part with the number of its piece."""

    def __init__(self):
        still = sexton.Pose()
        self.figure = sexton.Figure('s', still, still)
        self.upper, self.face = self.figure.body.upper, self.figure.face
        self.own = self.seen = len(self.figure.model.parts)
        self.picked = []

    def pick(self, piece, key=None, labels=None, material=None):
        """Takes his own parts of a limb, by label or by material."""
        for n, part in enumerate(self.figure.model.parts[:self.own]):
            if ((key is None or self.figure.keys[n] == key) and (labels is None or self.figure.labels.get(n) in labels)
                    and (material is None or part.material == material)):
                self.picked.append((n, piece))
        return self

    def add(self, piece):
        """Takes every part built since the last `add`."""
        count = len(self.figure.model.parts)
        self.picked += [(n, piece) for n in range(self.seen, count)]
        self.seen = count
        return self

    def sign(self, n, across, centre, right, toward, line=1.0, marks=None):
        model = sdf.Model()
        model.parts = [self.figure.model.parts[k] for k, _ in self.picked]
        return traced(model, self.face, n, across, centre, right, toward, [piece for _, piece in self.picked], line, marks)


def iron_hand(limbs, move, shut):
    """His iron hand built anew at its own sizes on `move`, his forearm's:
    shut to a fist, or open with its fingers spread. Its thumb is the lowest
    piece, its fingers the next four and its palm the sixth. Returns (its
    middle, the ways out of its palm, across it from the thumb and along
    it)."""
    figure, along = limbs.figure, sexton.unit(minus(sexton.IRON_WRIST, sexton.IRON_ELBOW))
    ways = (sexton.X, sexton.unit(sexton.cross(along, sexton.X)), along)
    middle = plus(sexton.IRON_WRIST, times(along, 1.6))

    def at(a, s, x):
        return move(plus(middle, way((x, s, a), *ways)))

    def finger(joints, r, tip):
        figure.capsule('gunmetal', 'hand', joints[0], joints[1], r)
        figure.sphere('steel', 'hand', joints[1], tip)
        figure.capsule('gunmetal', 'hand', joints[1], joints[2], r - 0.03)
    figure.box('gunmetal', 'hand', move(middle), (0.62, 1.3, 1.05), 0.32, [move.turn(row) for row in ways])
    limbs.add(5)
    for n, s in enumerate(KNUCKLES):
        if shut:
            joints = at(1.0, s, -0.12), at(1.25, s, 1.05), at(0.25, s, 1.35)
        else:
            tall, fan, s = (1.05, 1.25, 1.2, 0.95)[n], (-0.42, -0.14, 0.14, 0.44)[n], s * 1.05
            joints = at(1.0, s, 0.0), at(1.0 + tall, s + fan * tall, 0.0), at(1.0 + 1.9 * tall, s + 2.0 * fan * tall, 0.12)
        figure.sphere('steel', 'hand', joints[0], 0.5)
        finger(joints, *((0.37, 0.46) if shut else (0.34, 0.43)))
        limbs.add(1 + n)
    finger((at(-0.5, -1.25, 0.5), at(0.35, -1.45, 1.25), at(0.55, -0.1, 1.85)) if shut else
           (at(-0.45, -1.15, 0.15), at(0.35, -2.0, 0.35), at(1.2, -2.55, 0.35)), 0.42, 0.48)
    limbs.add(0)
    return middle, ways


def way(steps, out, across, along):
    """A step out of a palm, one across it and one along it, as one."""
    return plus(plus(times(out, steps[0]), times(across, steps[1])), times(along, steps[2]))


def bent(shoulder, elbow, upper, fore):
    """(the upper arm's turn, the forearm's, the forearm's move) of an arm
    whose bones are turned `upper` and `fore` degrees ahead and up."""
    turns = [sexton.turn_u(math.radians(angle)) for angle in (upper, fore)]
    at = plus(shoulder, sexton.apply(turns[0], minus(elbow, shoulder)))
    return (*turns, sexton.Rigid(turns[1], minus(at, sexton.apply(turns[1], elbow))))


def fist(n):
    """His iron fist, as he strikes."""
    limbs = Limbs()
    figure, move = limbs.figure, limbs.upper
    middle, ways = iron_hand(limbs, move, True)

    def wrist(back):
        return move(minus(sexton.IRON_WRIST, times(ways[2], back)))
    figure.cylinder('iron', 'fore', wrist(3.0), wrist(1.9), 1.4, 0.1)
    limbs.add(5)
    figure.cone('gunmetal', 'fore', wrist(2.2), wrist(0.0), 1.12, 0.94)
    limbs.add(7)
    return limbs.sign(n, 5.9, plus(middle, way((0.45, 0.0, -0.75), *ways)), way((0.15, 0.85, 0.5), *ways), way((0.6, -0.4, 0.7), *ways))


def palm(n):
    """His iron hand open, its palm out."""
    limbs = Limbs()
    figure, move = limbs.figure, limbs.upper
    middle, ways = iron_hand(limbs, move, False)

    def wrist(back):
        return move(minus(sexton.IRON_WRIST, times(ways[2], back)))
    figure.cylinder('gunmetal', 'fore', wrist(0.5), wrist(-0.7), 0.98, 0.1)
    limbs.add(5)
    figure.cylinder('iron', 'fore', wrist(1.3), wrist(0.5), 1.3, 0.12)
    limbs.add(4)
    return limbs.sign(n, 7.5, plus(middle, way((0.0, -0.4, 0.6), *ways)), way((0.0, 1.0, 0.0), *ways), way((1.0, 0.0, 0.1), *ways))


def head(n):
    """The plate over half his face."""
    limbs = Limbs()
    figure, up = limbs.figure, limbs.upper
    limbs.pick(1, material='faceplate').pick(0, material='lens')
    limbs.picked = limbs.picked[:-1]  # the lens at his eye, without the small one
    limbs.picked += [(k, 2) for k, part in enumerate(figure.model.parts) if part.group == 'face']
    figure.cylinder('flesh', 'neck', up((0.0, -0.4, 35.6)), up((0.0, -0.4, 33.0)), 1.7, 0.2)
    limbs.add(3)
    pieces = np.array([*(piece for _, piece in limbs.picked), -1], np.int64)

    def marks(frame):
        """His own eye and his mouth, and a ring round the lens."""
        point, piece = up.back(frame.point.reshape(-1, 3)).reshape(frame.point.shape), pieces[frame.part]
        a, b = (point[..., 0] - 1.25) / 0.72, (point[..., 2] - 38.7) / 0.46
        mouth = (np.abs(point[..., 2] - 36.0) < 0.27) & (np.abs(point[..., 0] - 0.35) < 1.25)
        y, x = np.mgrid[0:piece.shape[0], 0:piece.shape[1]]
        down, over = np.nonzero(piece == 0)
        far = dot((int(over.min()) + int(over.max())) / 2.0, (int(down.min()) + int(down.max())) / 2.0, 0.0)(x, y) / SAMPLES
        return ((piece == 2) & ((a * a + b * b < 1.0) | mouth)) | ((far > 2.3) & (far < 3.5))
    return limbs.sign(n, 9.7, (0.0, 0.6, 37.6), (-0.98, -0.17, 0.0), (-0.17, 0.98, 0.02), marks=marks)


def iron_arm(n):
    """His iron arm bent, its fist up."""
    upper, fore, bend = bent(sexton.IRON, sexton.IRON_ELBOW, 66.0, 156.7)
    limbs = Limbs()
    figure, up = limbs.figure, limbs.upper
    move, shoulder = up.after(bend), up.after(sexton.about(sexton.IRON, upper))(sexton.IRON)
    elbow, side = move(sexton.IRON_ELBOW), up.turn(sexton.X)
    along = sexton.unit(minus(sexton.IRON_WRIST, sexton.IRON_ELBOW))
    ways = (times(sexton.X, -1.0), sexton.unit(sexton.cross(along, sexton.X)), along)

    def beside(reach):
        return plus(elbow, times(side, reach))

    def at(out, s, high):
        return move(plus(sexton.IRON_WRIST, way((out, s, high), *ways)))

    def toward(share):
        return plus(elbow, times(minus(shoulder, elbow), share))
    figure.cylinder('gunmetal', 'hinge', beside(-1.9), beside(1.4), 1.75, 0.2)
    limbs.add(1)
    figure.cylinder('steel', 'hinge', beside(-2.1), beside(-1.8), 0.6, 0.0)
    limbs.add(BOLT)
    # A fist twice his own and simpler, for a sign so small: one mass under a
    # thumb, its fingers told by three notches a texel wide.
    figure.box('gunmetal', 'hand', at(0.0, 0.0, 1.9), (1.2, 2.62, 2.3), 0.75, [move.turn(row) for row in ways])
    limbs.add(3)
    figure.capsule('gunmetal', 'hand', at(1.3, 2.7, 0.4), at(1.7, -0.4, 0.8), 0.95)
    limbs.add(2)
    figure.cone('gunmetal', 'fore', elbow, at(0.0, 0.0, -0.8), 1.45, 1.35)
    limbs.add(8)
    figure.cone('gunmetal', 'up', toward(0.05), toward(1.1), 1.55, 2.3)
    limbs.add(9)

    def notches(frame):
        fist = np.array([*(piece for _, piece in limbs.picked), -1], np.int64)[frame.part] == 3
        down, over = np.nonzero(fist)
        top, left, right = (int(v / SAMPLES + 0.5) for v in (int(down.min()), int(over.min()), int(over.max()) + 1))
        y, x = (axis // SAMPLES for axis in np.mgrid[0:fist.shape[0], 0:fist.shape[1]])
        return fist & (y < top + 4) & np.isin(x, [left + (k * (right - left + 1) + 2) // 4 - 1 for k in (1, 2, 3)])
    return limbs.sign(n, 13.8, (-7.0, 3.34, 33.0), (0.0, -1.0, 0.0), (-1.0, 0.0, 0.0), line=0.85, marks=notches)


def flesh_arm(n):
    """His sleeved arm bent, its hand open."""
    upper, fore, bend = bent(sexton.SHOULDER, sexton.ELBOW, 60.0, 164.0)
    limbs = Limbs()
    figure, up, elbow = limbs.figure, limbs.upper, sexton.ELBOW
    sleeve, move = up.after(sexton.about(sexton.SHOULDER, upper)), up.after(bend)
    along = sexton.unit(minus(sexton.WRIST, elbow))
    ways = (sexton.X, sexton.unit(sexton.cross(along, sexton.X)), along)

    def at(s, a, x=0.0):
        return move(plus(sexton.WRIST, way((x, s, a + 1.55), *ways)))

    def down(a):
        return move(plus(elbow, times(along, a)))
    figure.cone('habit', 'sleeve', sleeve(sexton.SHOULDER), sleeve(elbow), 2.2, 1.9)
    figure.cone('habit', 'sleeve', down(0.0), down(1.6), 1.9, 1.7)
    limbs.add(3)
    figure.cylinder('habit', 'sleeve', down(1.5), down(2.7), 2.05, 0.3)
    limbs.add(2)
    # A hand a third larger than his own, for a sign so small.
    figure.cone('flesh', 'fore', down(2.0), at(0.0, -1.1), 1.35, 1.1)
    figure.box('flesh', 'fore', at(0.0, 0.0), (0.7, 1.8, 1.35), 0.35, [move.turn(row) for row in ways])
    for s, fan, tall in ((-1.75, -0.40, 1.7), (-0.6, -0.12, 2.3), (0.6, 0.14, 2.25), (1.75, 0.45, 1.65)):
        figure.capsule('flesh', 'fore', at(s, 0.8), at(s + fan * tall, 1.1 + tall), 0.44)
    figure.capsule('flesh', 'fore', at(1.35, -0.7), at(3.4, 0.7, 0.3), 0.57)
    limbs.add(4)
    return limbs.sign(n, 14.2, (5.4, 4.74, 35.0), (0.0, 1.0, 0.0), (1.0, 0.0, 0.0), line=0.9)


def boot(n, side):
    """One of his boots to the top of its shaft, `side` -1 the left and 1 the
    right."""
    limbs, (x, y, z) = Limbs(), sexton.ANKLE[side]
    figure, face = limbs.figure, limbs.face

    def at(out, ahead, over):
        return face((x + side * out, y + ahead, z + over))
    limbs.pick(3, f'foot{side}', ('toe cap',)).pick(4, f'foot{side}', ('boot', 'boot plate'))
    # The shaft without its pistons, taller than his, a heel and a flat sole.
    figure.cone('gunmetal', 'shaft', at(0.0, 0.0, 4.2), at(0.0, 0.0, 0.2), 1.6, 1.0)
    figure.sphere('gunmetal', 'shaft', at(0.0, -0.75, -0.9), 1.0)
    figure.box('gunmetal', 'shaft', at(0.0, 0.85, -1.6), (1.0, 2.45, 0.3), 0.1, [face.turn(row) for row in (sexton.X, sexton.Y, sexton.Z)])
    limbs.add(4)
    figure.cylinder('gunmetal', 'shaft', at(0.0, 0.0, 4.9), at(0.0, 0.0, 6.4), 1.95, 0.2)
    limbs.add(1)
    figure.cylinder('iron', 'hinge', at(0.0, 0.0, 0.0), at(2.0, 0.0, 0.0), 1.0, 0.1)
    limbs.add(2)
    figure.cylinder('steel', 'hinge', at(2.0, 0.0, 0.0), at(2.1, 0.0, 0.0), 0.3, 0.0)
    limbs.add(BOLT)
    return limbs.sign(n, 9.2, (x, y + 1.0, z + 2.4), (0.0, float(side), 0.0), (float(side), 0.0, 0.0), line=1.0)


def left_boot(n):
    return boot(n, -1)


def right_boot(n):
    return boot(n, 1)


# ---- the family ----

SKILLS = {'saw': fist, 'gun': gun, 'litany': litany, 'wrack': wrack}
PAGES = {'body': heart, 'skills': palm, 'notebook': notebook, 'map': chart, 'law': law}
MARKS = {'food': food, 'rest': rest, 'spirit': spirit, 'corruption': corruption, 'eye': eye, 'sought': sought, 'bleeding': bleeding,
         'head': head, 'torso': torso, 'arm_left': iron_arm, 'arm_right': flesh_arm, 'leg_left': left_boot, 'leg_right': right_boot,
         'supply': supply, 'heat': heat}
JOBS = [(name, LARGE) for name in (*SKILLS, *PAGES)] + [(name, SMALL) for name in (*PAGES, *MARKS)]


def one(job):
    """A sign's tones, as `draw_all` asks for them."""
    name, n = job
    return (SKILLS | PAGES | MARKS)[name](n)


def near(held):
    """The texels of a mask and those that touch it."""
    grown = held
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            grown = grown | shifted(held, dy, dx)
    return grown


def coloured(tone, name):
    """A sign's picture in the colour of one state, inside its rim: near
    black in the glass's green, or the ink's own on the rail's paper, where
    only the line round the whole sign is drawn."""
    held, first = tone >= 0, TONES[name]
    whole = near(held) | (tone == DEEP)
    rim, ramp, step = whole & ~held, 'glasslit', 0
    if name == 'ink':
        rim, ramp, step = rim & near(np.pad(~whole, 1, constant_values=True))[1:-1, 1:-1], 'relief', first
    return Sheet(tone.shape[1], tone.shape[0]).put(rim, ramp, step).put(held, 'relief', first + tone)


def faults(signs):
    """What is wrong with the signs' shapes, `{(name, size): its tones}`."""
    held, wrong = {job: tone != CLEAR for job, tone in signs.items()}, []
    for (name, n), mask in held.items():
        if mask[0].any() or mask[-1].any() or mask[:, 0].any() or mask[:, -1].any():
            wrong.append(f'{name} at {n}: it leaves no room for its rim')
        blocks = mask[:-1, :-1] & mask[1:, :-1] & mask[:-1, 1:] & mask[1:, 1:]
        wide = np.zeros(mask.shape, bool)
        for dy in (0, 1):
            for dx in (0, 1):
                wide[dy:dy + n - 1, dx:dx + n - 1] |= blocks
        lost, count = int(np.count_nonzero(mask & ~wide)), int(np.count_nonzero(mask))
        if lost * 100 > THIN * count:
            wrong.append(f'{name} at {n}: {lost} of its {count} texels lie in lines under two texels wide')
    rows = np.nonzero(held['body', LARGE])[0]
    if (int(rows.min()), int(rows.max()) + 1) != LIT:
        wrong.append(f'body: it fills the rows {rows.min()} to {rows.max() + 1}, not {LIT[0]} to {LIT[1]}')
    for k, job in enumerate(JOBS):
        for other in JOBS[:k]:
            if job[1] == other[1]:
                shared, filled = (int(np.count_nonzero(v)) for v in (held[job] & held[other], held[job] | held[other]))
                if shared * 100 > ALIKE * filled:
                    wrong.append(f'{job[0]} and {other[0]} at {job[1]} share {shared} of the {filled} texels they fill')
    return wrong


def draw():
    """(pictures by name, the masks that may be part clear, what is wrong)."""
    signs = dict(zip(JOBS, sdf.draw_all(one, JOBS)))
    pictures, thin = {}, {}
    for name in SKILLS:
        pictures |= {f'ui_sign_{name}': coloured(signs[name, LARGE], 'bright'), f'ui_sign_{name}_dim': coloured(signs[name, LARGE], 'dim')}
    for name in PAGES:
        large, small = signs[name, LARGE], signs[name, SMALL]
        pictures |= {f'ui_sign_{name}': coloured(large, 'bright'), f'ui_sign_{name}_rail': coloured(small, 'ink'),
                     f'ui_sign_{name}_rail_on': coloured(small, 'bright')}
        for state, alpha in FAINT.items():
            sheet = pictures[f'ui_sign_{name}_{state}'] = coloured(large, 'bright')
            sheet.alpha[:] = alpha
            thin[f'ui_sign_{name}_{state}'] = np.ones(large.shape, bool)
    for state in ('empty', 'low'):
        pictures[f'ui_sign_body_{state}'] = coloured(signs['body', LARGE], state)
    for name in MARKS:
        pictures |= {f'ui_sign_{name}_{grade}': coloured(signs[name, SMALL], tone) for grade, tone in GRADES.items()}
    pictures['ui_sign_eye_red'] = coloured(signs['eye', SMALL], 'red')
    return pictures, thin, faults(signs)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=screens.GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    pictures, thin, wrong = draw()
    return screens.save('ui_signs', pictures, args.out, thin=thin, wrong=wrong)


if __name__ == '__main__':
    sys.exit(main())
