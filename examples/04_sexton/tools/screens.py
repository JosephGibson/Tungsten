"""What the screens' builders share: a picture of texels, each a step of one
of the direction's ramps, and the shapes, lights and noise that choose them.

The five families of the game's screens (`ui_iron`, `ui_paper`, `ui_glass`,
`ui_him` and `ui_signs`, each built by the script of its name) are drawn to
`ui.md` and to the direction's screens' palette. A texel of theirs is a px
of the window and is never scaled, so every edge is hard: a shape keeps a
texel when at least half of its 4 x 4 samples fall inside (`cover`).

- `Sheet` is a picture whose every texel is clear or a step of a ramp by its
  name, so nothing drawn on it can leave the palette. Black iron is drawn as
  steps of `iron`, no ramp of the direction's, until `Sheet.light` gives each
  texel the ramp of the light that owns it: `cabinet` by no light,
  `candlelit` by tallow, `glasslit` by the glass. A light picks a ramp and a
  step and never multiplies a colour.
- Shapes, each a list of pieces that add up with `+`: `disc`, `ellipse`,
  `ring`, an ellipse's line, `polygon`, `stroke`, a line of a width, and
  `arch`, the line of a pointed arch down its jambs. `pointed` is such an
  arch's height.
- Fields over a picture's texels (`texels`): `noise` and `grain`, value noise
  and a number a texel, from the toolkit's integer hash; `glow`, light from
  points; `fall`, a falloff; `dimples`, a hammered plate's; `slope`, how far a
  height faces the light at the top left. `steps` turns a field into a ramp's
  steps and `rows` darkens every third row, as the glass's are.
- `pane` is the glass every screen's words stand on, in its moulding and
  under its fringe; `glass`, `moulding` and `fringe` are its parts.
- `contrast` is how an ink reads on a picture, at the worst place a word of it
  can lie.
- `seen` traces a part of the Sexton from a side of its own: `View` turns a
  signed-distance model for `sdf.trace`, which has the iso view alone, and
  `axes` makes its three directions.
- `save` holds a family's pictures to its file, by name, size, colour and
  alpha, and writes them all or, when one fails, none.

It needs numpy, as `sdf` and `ink` do, and keeps to their rule: a texel's
every number is elementwise float64 arithmetic, so a picture repeats bit for
bit on any machine and numpy from 1.26. A builder imports it as it imports
`house.py` and lists it among its family's inputs. A helper two of the
builders use belongs here, and one a single builder uses stays with it.
"""
import json
import math
import pathlib
import sys
import types

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import numpy as np  # noqa: E402

import house  # noqa: E402
from toolkit import colour, ink, sdf  # noqa: E402

GAME = TOOLS.parent
SAMPLES = 4  # a texel's samples a side
IRON = 'iron'  # black iron before a light has picked its ramp

# Every ramp's colours in one table, each ramp from its `START` on.
START, COUNT, _levels = {}, {}, []
for _name in (IRON, *house.RAMPS):
    START[_name] = len(_levels)
    _levels.extend(house.rgb('cabinet' if _name == IRON else _name))
    COUNT[_name] = len(_levels) - START[_name]
LEVELS = np.array(_levels, np.uint8)
CLEAR = -1
WHITE = 1_000_000_000  # white's light, a whole number, so sums of lights are exact


# ---- the picture ----


class Sheet:
    """A picture of `width` x `height` texels, clear until it is drawn on:
    `tone`, each texel's place in `LEVELS` or `CLEAR`, and `alpha`, 255 but
    where a builder thins it. A paint's `step` is a number or one a texel,
    held to its ramp's ends; what falls outside the picture is left out."""

    def __init__(self, width, height):
        self.width, self.height = int(width), int(height)
        self.tone = np.full((self.height, self.width), CLEAR, np.int64)
        self.alpha = np.full((self.height, self.width), 255, np.int64)

    def _window(self, shape, at):
        """The part of the picture that an array of `shape` at `at` covers,
        and the part of the array that lies there."""
        x, y = at
        y0, y1 = max(y, 0), min(y + shape[0], self.height)
        x0, x1 = max(x, 0), min(x + shape[1], self.width)
        return ((slice(y0, max(y1, y0)), slice(x0, max(x1, x0))),
                (slice(y0 - y, max(y1, y0) - y), slice(x0 - x, max(x1, x0) - x)))

    def put(self, mask, ramp, step, at=(0, 0)):
        """Paints `step` of `ramp` on the texels of `mask`, an array whose top
        left lies at `at`."""
        there, here = self._window(mask.shape, at)
        held = START[ramp] + np.minimum(np.maximum(np.broadcast_to(step, mask.shape)[here], 0), COUNT[ramp] - 1)
        self.tone[there] = np.where(mask[here], held, self.tone[there])
        return self

    def rect(self, x0, y0, x1, y1, ramp, step):
        """Paints columns `x0` to `x1` and rows `y0` to `y1`, ends left out."""
        return self.put(np.ones((max(y1 - y0, 0), max(x1 - x0, 0)), bool), ramp, step, (x0, y0))

    def frame(self, x0, y0, x1, y1, ramp, step, width=1):
        """Paints the line round that rectangle, `width` texels inside it."""
        self.rect(x0, y0, x1, y0 + width, ramp, step).rect(x0, y1 - width, x1, y1, ramp, step)
        return self.rect(x0, y0, x0 + width, y1, ramp, step).rect(x1 - width, y0, x1, y1, ramp, step)

    def shape(self, pieces, ramp, step):
        """Paints a shape's texels."""
        at, mask = cover(pieces, self.width, self.height)
        return self.put(mask, ramp, step, at)

    def shift(self, mask, by, at=(0, 0)):
        """Moves each texel of `mask` `by` steps along the ramp it is on."""
        there, here = self._window(mask.shape, at)
        tone = self.tone[there]
        step, last = STEP_OF[tone], LAST_OF[tone]
        moved = tone - step + np.minimum(np.maximum(step + np.broadcast_to(by, mask.shape)[here], 0), last)
        self.tone[there] = np.where(mask[here] & (tone != CLEAR), moved, tone)
        return self

    def on(self, *ramps):
        """Which texels hold a step of one of `ramps`."""
        held = np.zeros(self.tone.shape, bool)
        for ramp in ramps:
            held |= (self.tone >= START[ramp]) & (self.tone < START[ramp] + COUNT[ramp])
        return held

    def light(self, warm, green, seed):
        """Gives each texel of iron its ramp: `candlelit` where the tallow's
        light, `warm`, is the stronger, `glasslit` where the glass's, `green`,
        is, and `cabinet` where neither reaches, their borders broken up by a
        noise three texels wide. Each keeps its step but the last of the
        eight, a lit arris, which takes the last of either light's seven.
        Where the tallow is weak, under 0.26, an edge from the sixth step up
        stays the day's, and one of the fifth stands a step lower, since
        tallow's ramp is the brighter there."""
        x, y = texels(self.width, self.height)
        rough = 1.0 + (noise(x, y, 3.0, seed) - 0.5) * 0.3
        iron = self.on(IRON)
        step = np.where(iron, self.tone - START[IRON], 0)
        amber, weak = warm * rough > np.maximum(green, 0.055), warm * rough < 0.26
        glass = ~amber & (green * rough > 0.055)
        amber = amber & ~(weak & (step > 4))
        self.put(iron & ~amber & ~glass, 'cabinet', step)
        self.put(iron & amber, 'candlelit', np.where(weak & (step == 4), 3, step))
        return self.put(iron & glass, 'glasslit', step)

    def image(self):
        """The picture as RGBA levels, every clear texel zero."""
        drawn = self.tone != CLEAR
        image = np.zeros((self.height, self.width, 4), np.uint8)
        image[..., :3] = np.where(drawn[..., None], LEVELS[np.maximum(self.tone, 0)], 0)
        image[..., 3] = np.where(drawn, self.alpha, 0)
        image[image[..., 3] == 0] = 0
        return image


# A place in `LEVELS` to its step on its ramp and to that ramp's last step;
# `CLEAR` reads the last of each, which `shift` leaves alone.
STEP_OF = np.array([step for ramp in START for step in range(COUNT[ramp])], np.int64)
LAST_OF = np.array([COUNT[ramp] - 1 for ramp in START for _ in range(COUNT[ramp])], np.int64)


# ---- shapes ----
#
# A shape is a list of pieces, ((x0, y0, x1, y1), inside): the box it lies in
# and a test of samples in it, so two shapes added are both.


def cover(pieces, width, height):
    """((x, y), mask): the texels, of a picture `width` x `height`, at least
    half of whose 4 x 4 samples fall inside a piece, as an array of the
    shape's own box and where its top left lies."""
    x0 = max(min(math.floor(box[0]) for box, _ in pieces), 0)
    y0 = max(min(math.floor(box[1]) for box, _ in pieces), 0)
    x1 = max(min(max(math.ceil(box[2]) for box, _ in pieces), width), x0)
    y1 = max(min(max(math.ceil(box[3]) for box, _ in pieces), height), y0)
    held = np.zeros(((y1 - y0) * SAMPLES, (x1 - x0) * SAMPLES), bool)
    for box, inside in pieces:
        left, right = (min(max(int(v), 0), held.shape[1]) for v in (
            math.floor((box[0] - x0) * SAMPLES), math.ceil((box[2] - x0) * SAMPLES)))
        top, foot = (min(max(int(v), 0), held.shape[0]) for v in (
            math.floor((box[1] - y0) * SAMPLES), math.ceil((box[3] - y0) * SAMPLES)))
        if left < right and top < foot:
            v, u = np.mgrid[top:foot, left:right]
            held[top:foot, left:right] |= inside(x0 + (u + 0.5) / SAMPLES, y0 + (v + 0.5) / SAMPLES)
    count = np.zeros((y1 - y0, x1 - x0), np.int64)
    for j in range(SAMPLES):
        for i in range(SAMPLES):
            count += held[j::SAMPLES, i::SAMPLES]
    return (x0, y0), count * 2 >= SAMPLES * SAMPLES


def ellipse(x, y, rx, ry):
    """An ellipse about (x, y)."""
    def inside(u, v):
        a, b = (u - x) / rx, (v - y) / ry
        return a * a + b * b <= 1.0
    return [((x - rx, y - ry, x + rx, y + ry), inside)]


def disc(x, y, r):
    """A disc about (x, y)."""
    return ellipse(x, y, r, r)


def ring(x, y, rx, ry, width):
    """The line of an ellipse about (x, y), `width` texels wide inside it."""
    (box, whole), = ellipse(x, y, rx, ry)
    (_, hole), = ellipse(x, y, rx - width, ry - width)
    return [(box, lambda u, v: whole(u, v) & ~hole(u, v))]


def polygon(*points):
    """A polygon by its corners, even-odd."""
    edges = [(a, b) for a, b in zip(points, points[1:] + points[:1]) if a[1] != b[1]]

    def inside(u, v):
        held = np.zeros(u.shape, bool)
        for (ax, ay), (bx, by) in edges:
            held ^= ((ay > v) != (by > v)) & (u < ax + (v - ay) * (bx - ax) / (by - ay))
        return held
    return [((min(p[0] for p in points), min(p[1] for p in points),
              max(p[0] for p in points), max(p[1] for p in points)), inside)]


def stroke(points, width):
    """The line through `points`, `width` texels wide, its ends round."""
    half = width / 2.0

    def leg(a, b):
        dx, dy = b[0] - a[0], b[1] - a[1]
        size = dx * dx + dy * dy

        def inside(u, v):
            t = np.minimum(np.maximum(((u - a[0]) * dx + (v - a[1]) * dy) / size, 0.0), 1.0) if size else 0.0
            ex, ey = u - a[0] - t * dx, v - a[1] - t * dy
            return ex * ex + ey * ey <= half * half
        return ((min(a[0], b[0]) - half, min(a[1], b[1]) - half, max(a[0], b[0]) + half, max(a[1], b[1]) + half), inside)
    return [leg(a, b) for a, b in zip(points, points[1:])]


def pointed(t, k=0.5):
    """How far a pointed arch's head has dropped at `t` of its half width, 0
    its point and 1 its springing: 0 to 1. A larger `k` is a sharper point."""
    def drop(q):
        a = (q + k) / (1.0 + k)
        return 1.0 - np.sqrt(np.maximum(1.0 - a * a, 0.0))
    first = drop(0.0)
    return (drop(np.minimum(np.maximum(t, 0.0), 1.0)) - first) / (1.0 - first)


def arch(x, y, half, rise, foot, width, inset=0.0, k=0.5):
    """The line of a pointed arch, `width` texels wide and `inset` texels in:
    its point at (x, y), `half` to each side at its springing `rise` under
    the point, and its jambs from there down to the row `foot`, cut square."""
    reach, points = half - inset, []
    count = max(int(reach), 12)
    for n in range(-count, count + 1):
        points.append((x + reach * n / count, y + inset + rise * float(pointed(abs(n) / count, k))))
    spring, thick, jambs = y + inset + rise, width / 2.0, []
    for at in (x - reach, x + reach):
        jambs += polygon((at - thick, spring), (at + thick, spring), (at + thick, foot), (at - thick, foot))
    return stroke(points, width) + jambs


# ---- fields ----


def texels(width, height, x0=0, y0=0):
    """The middles of a picture's texels, (x, y), its top left at (x0, y0)."""
    y, x = np.mgrid[0:height, 0:width]
    return x + 0.5 + x0, y + 0.5 + y0


def _points(x, y, scale):
    x, y = np.broadcast_arrays(x, y)
    return np.stack([x * scale, y * scale, np.zeros(x.shape)], -1)


def noise(x, y, cell, seed, octaves=1):
    """Smooth noise from 0 to 1, its features about `cell` texels across,
    each octave half as wide and half as strong."""
    return ink.fbm(_points(x, y, 1.0 / cell), 1.0, seed, octaves)


def grain(x, y, seed):
    """A number of its own from 0 to 1 for each texel, or each whole (x, y)."""
    return ink.noise(_points(np.floor(x), np.floor(y), 1.0), 1.0, seed)


def fall(d):
    """1 at 0 and falling as light does behind a lip, near to e to the -d."""
    d = np.maximum(d, 0.0)
    return 1.0 / (1.0 + d * (1.0 + d * (0.5 + d / 6.0)))


def glow(x, y, lights):
    """The light of points, each (x, y, reach, strength), at each texel."""
    out = np.zeros(np.broadcast_shapes(np.shape(x), np.shape(y)))
    for at_x, at_y, reach, strength in lights:
        dx, dy = (x - at_x) / reach, (y - at_y) / reach
        q = 1.0 + 3.4 * (dx * dx + dy * dy)
        out = out + strength / (q * np.sqrt(q))
    return out


def dimples(x, y, cell, seed):
    """A plate worked with a round hammer, a dimple about every `cell`
    texels: from -1 to 1, highest on the lip away from the light."""
    column, row = np.floor(x / cell), np.floor(y / cell)
    left, top = int(column.min()) - 1, int(row.min()) - 1
    v, u = np.mgrid[top:int(row.max()) + 2, left:int(column.max()) + 2]
    across, down = grain(u, v, seed), grain(u, v, seed + 1)
    i, j = column.astype(np.int64) - left, row.astype(np.int64) - top
    best = np.full(x.shape, np.inf)
    out = np.zeros(x.shape)
    for b in (-1, 0, 1):
        for a in (-1, 0, 1):
            dx = x - (column + a + across[j + b, i + a]) * cell
            dy = y - (row + b + down[j + b, i + a]) * cell
            far = dx * dx + dy * dy
            out = np.where(far < best, (0.75 * dx + dy) / (0.8 * cell), out)
            best = np.minimum(best, far)
    return np.minimum(np.maximum(out, -1.0), 1.0)


def shifted(field, dy, dx):
    """`field` read `dy` rows down and `dx` columns right of each texel, its
    own edge repeated past it."""
    height, width = field.shape[:2]
    down = np.minimum(np.maximum(np.arange(height) + dy, 0), height - 1)
    across = np.minimum(np.maximum(np.arange(width) + dx, 0), width - 1)
    return field[down][:, across]


def slope(height, reach=1):
    """How far a relief of `height` faces the light at the top left, over
    `reach` texels each way: over 0 where it rises away from it."""
    across = shifted(height, 0, reach) - shifted(height, 0, -reach)
    down = shifted(height, reach, 0) - shifted(height, -reach, 0)
    return 0.62 * across + 0.78 * down


def steps(field, count):
    """A field from 0 to 1 as the steps of a ramp of `count`."""
    return np.minimum(np.maximum(np.floor(field * count), 0.0), count - 1.0).astype(np.int64)


def rows(step, y):
    """`step`, one darker on every third row, as the lenses' glass is."""
    return np.where(np.floor(y).astype(np.int64) % 3 == 2, np.maximum(step - 1, 0), step)


# ---- the glass he reads by ----


def glass(sheet, x0, y0, x1, y1, seed, sheen=True, dark=True):
    """A pane's glass: near black where the words stand, light gathered along
    its lips and, with `sheen`, one long reflection across it; with `dark`,
    every third row a step darker."""
    wide, high = x1 - x0, y1 - y0
    x, y = texels(wide, high)
    lip = np.minimum(np.minimum(x, wide - x), np.minimum(y, high - y)) + (noise(x, y, 34.0, seed, 2) - 0.5) * 9.0
    step = 2.0 + 3.3 * fall(lip / 12.0) + 0.7 * fall(lip / 44.0)
    if sheen:
        dx, dy = (x - wide * 0.02) / (wide * 1.02), (y - high * 1.02) / (high * 0.97)
        step = step + ((dx * dx + dy * dy > 0.97) & (step < 3.0))
    step = np.floor(step).astype(np.int64)
    return sheet.put(np.ones(x.shape, bool), 'glass', rows(step, y) if dark else step, (x0, y0))


def moulding(sheet, x0, y0, x1, y1):
    """The iron round an opening, 10 texels of it that no light but the day's
    reaches: a dark step, a lit arris, a bead of brass on its lip, and a rivet
    at each corner."""
    for out, ramp, step in ((10, 'cabinet', 0), (9, 'cabinet', 6), (8, 'cabinet', 4), (7, 'cabinet', 3),
                            (6, 'cabinet', 2), (5, 'cabinet', 2), (4, 'cabinet', 5), (3, 'brass', 3), (2, 'brass', 1),
                            (1, 'cabinet', 0)):
        sheet.frame(x0 - out, y0 - out, x1 + out, y1 + out, ramp, step)
    sheet.rect(x0 - 9, y0 - 9, x1 + 9, y0 - 8, 'cabinet', 7).rect(x0 - 3, y0 - 3, x1 + 3, y0 - 2, 'brass', 4)
    for x in (x0 - 5.5, x1 + 5.5):
        for y in (y0 - 5.5, y1 + 5.5):
            sheet.shape(disc(x, y, 3.4), 'cabinet', 0).shape(disc(x, y, 2.6), 'brass', 3)
            sheet.shape(disc(x - 0.5, y - 0.5, 1.1), 'brass', 5)
    return sheet


def fringe(sheet, x0, y0, x1, depth=19, wide=31):
    """Lancet heads in iron along a pane's top, thin as leading, a drop of
    brass at each foot."""
    count = max(1, int((x1 - x0) / wide + 0.5))
    bay = (x1 - x0) / count
    x, y = texels(x1 - x0, depth + 8)
    t = np.abs(x % bay - bay / 2.0) / (bay / 2.0)
    drop = 1.0 + pointed(t) * depth
    sheet.put(y < drop, 'cabinet', 2, (x0, y0)).put(y < drop - 3.0, 'cabinet', 3, (x0, y0))
    eye_x, eye_y = (t - 0.8) * bay / 2.0, y - depth * 0.28
    sheet.put((y < drop - 3.0) & (eye_x * eye_x + eye_y * eye_y < 5.0), 'glass', 5, (x0, y0))
    sheet.put((y < drop) & (y + 1.5 >= drop), 'brass', 2, (x0, y0))
    for n in range(count + 1):
        at = min(max(x0 + n * bay, x0 + 1.0), x1 - 1.0)
        sheet.shape(disc(at, y0 + depth + 3.6, 2.4), 'brass', 1).shape(disc(at - 0.3, y0 + depth + 3.2, 1.7), 'brass', 4)
    return sheet


def pane(sheet, x0, y0, x1, y1, seed):
    """A page's pane: its glass in its moulding, the fringe at its head and
    two bright corners at its foot."""
    glass(sheet, x0, y0, x1, y1, seed)
    moulding(sheet, x0, y0, x1, y1)
    fringe(sheet, x0, y0, x1)
    sheet.rect(x0 + 3, y1 - 4, x0 + 19, y1 - 3, 'print', 5).rect(x0 + 3, y1 - 19, x0 + 4, y1 - 3, 'print', 5)
    return sheet.rect(x1 - 19, y1 - 4, x1 - 3, y1 - 3, 'print', 5).rect(x1 - 4, y1 - 19, x1 - 3, y1 - 3, 'print', 5)


# ---- what is read on it ----


def light_of(level):
    """The light of a colour, `(r, g, b)` levels, white's `WHITE`."""
    linear = [v / 255.0 / 12.92 if v <= 10 else math.pow((v / 255.0 + 0.055) / 1.055, 2.4) for v in level]
    return int(WHITE * (0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]) + 0.5)


def contrast(sheet, ink, x0, y0, x1, y1, wide=40, high=20):
    """The least contrast `ink`, `#rrggbb`, has with what lies under a word:
    over the mean light of any `wide` x `high` texels of columns `x0` to `x1`
    and rows `y0` to `y1`, as a ratio to one."""
    light = np.array([light_of(level) for level in _levels], np.int64)[sheet.tone[y0:y1, x0:x1]]
    total = np.pad(np.add.accumulate(np.add.accumulate(light, 0), 1), ((1, 0), (1, 0)))
    held = total[high:, wide:] - total[:-high, wide:] - total[high:, :-wide] + total[:-high, :-wide]
    under, own = held / (wide * high * WHITE), light_of(colour.rgba(ink)[:3]) / WHITE
    return float(((np.maximum(under, own) + 0.05) / (np.minimum(under, own) + 0.05)).min())


# ---- any side of a model ----

PX = sdf.GROUND / math.sqrt(2.0)  # model units a px of the iso view


class View:
    """`model` with `right`, `down` and `toward` (in the world's axes) as the
    picture's: a texel of `sdf.trace`'s iso view reads the model there, its
    point `centre` at the ground point and `scale` of its units to one of the
    view's. It answers what the tracer asks, `distance` and `parts`."""

    def __init__(self, model, centre, right, down, toward, scale):
        self.model, self.centre, self.scale, self.parts = model, centre, scale, model.parts
        self.rows = [tuple(scale * (right[i] * r + down[i] * d + toward[i] * t)
                           for r, d, t in zip(sdf.RIGHT, sdf.DOWN, sdf.TOWARD)) for i in range(3)]

    def place(self, p):
        """The model's points that the view's points `p` lie at."""
        x, y, z = p[..., 0], p[..., 1], p[..., 2]
        return np.stack([x * m[0] + y * m[1] + z * m[2] + c for m, c in zip(self.rows, self.centre)], -1)

    def distance(self, p, nearest=False):
        got = self.model.distance(self.place(p), nearest)
        return (got[0] / self.scale, got[1]) if nearest else got / self.scale


def axes(right, toward):
    """(right, down, toward) at length 1 and square to each other, from a
    view's right and about where its viewer stands. They are the Sexton's
    own frame's, which is right-handed: made before his turn, which takes
    them into the world's, which is not."""
    r = sdf.unit(right)
    k = sum(a * b for a, b in zip(toward, r))
    t = sdf.unit(tuple(a - k * b for a, b in zip(toward, r)))
    d = (r[1] * t[2] - r[2] * t[1], r[2] * t[0] - r[0] * t[2], r[0] * t[1] - r[1] * t[0])
    return r, d, t


def seen(model, face, width, height, size, centre, right, toward):
    """`model`, a part of the Sexton turned by `face`, traced from a side of
    its own in `width` x `height` texels, `size` of them to one of its units:
    `centre` in the middle, `right` to the right and the viewer about
    `toward`, all three in his own frame. Returns each texel's `hit`, `part`,
    `depth`, `occlusion`, `normal` in the picture's terms (x right, y down, z
    toward the viewer) and `point` in the model's, with the parts'
    `materials`."""
    texels_ = max(round(size * PX), 1)
    view = View(model, face(centre), *(face.turn(way) for way in axes(right, toward)), texels_ / (size * PX))
    wide, high = math.ceil(width / texels_), math.ceil(height / texels_)
    frame = sdf.trace(view, (wide, high), (wide / 2, high / 2), texels=texels_)
    top, left = (frame.height - height) // 2, (frame.width - width) // 2
    fields = {'hit': frame.hit, 'part': frame.part, 'depth': frame.depth, 'occlusion': frame.occlusion,
              'normal': frame.view_normal(), 'point': view.place(frame.point)}
    return types.SimpleNamespace(materials=frame.materials, **{
        name: field[top:top + height, left:left + width] for name, field in fields.items()})


# ---- writing ----


def off_palette(image, palette):
    """Which texels of `image` show, at any alpha, in none of `palette`'s
    colours, `#rrggbb` text."""
    held = image.astype(np.int64)
    code = held[..., 0] * 65536 + held[..., 1] * 256 + held[..., 2]
    known = [r * 65536 + g * 256 + b for r, g, b in (colour.rgba(text)[:3] for text in palette)]
    return (image[..., 3] > 0) & ~np.isin(code, np.array(known, np.int64))


def save(family, pictures, out, thin=None, painted=None, wrong=()):
    """Writes a family's pictures, `{id: a Sheet or an RGBA image}`, under
    `out`, once they are the family file's by name and each has its size
    there, shows only colours of the file's palette and has no texel neither
    clear nor opaque; when one fails, or `wrong` names a fault a builder
    found, it writes none. `thin` maps an id to the texels, a mask, that may
    be part clear and `painted` an id to a palette of its own. Returns the
    script's exit code."""
    held = json.loads((TOOLS / 'families' / f'{family}.json').read_text(encoding='utf-8'))
    entries, faults = held['assets']['sprites'], list(wrong)
    images = {name: picture.image() if isinstance(picture, Sheet) else picture for name, picture in pictures.items()}
    for name in sorted(set(entries) ^ set(images)):
        faults.append(f'{name}: ' + ('not drawn' if name in entries else f'no entry of tools/families/{family}.json'))
    for name in sorted(set(entries) & set(images)):
        image, size = images[name], entries[name]['expect']['size']
        if [image.shape[1], image.shape[0]] != size:
            faults.append(f'{name}: {image.shape[1]} x {image.shape[0]}, not {size[0]} x {size[1]}')
            continue
        lost = off_palette(image, (painted or {}).get(name, held['palette']))
        if lost.any():
            y, x = (int(v[0]) for v in np.nonzero(lost))
            faults.append(f'{name}: {int(np.count_nonzero(lost))} texels off its ramps, the first '
                          f'{colour.text(tuple(int(v) for v in image[y, x, :3]))} at ({x}, {y})')
        part = (image[..., 3] > 0) & (image[..., 3] < 255) & ~(thin or {}).get(name, np.zeros(image.shape[:2], bool))
        if part.any():
            y, x = (int(v[0]) for v in np.nonzero(part))
            faults.append(f'{name}: {int(np.count_nonzero(part))} texels neither clear nor opaque, the first at ({x}, {y})')
    if faults:
        for fault in faults:
            print(f'{family}: {fault}', file=sys.stderr)
        return 1
    folder = pathlib.Path(out) / 'assets'
    for name, image in images.items():
        ink.write(folder / entries[name]['path'], image)
    print(f'wrote {len(images)} pictures to {folder / "sprites"}')
    return 0
