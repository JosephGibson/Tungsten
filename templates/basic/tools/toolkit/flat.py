"""Flat pictures on numpy: a sheet whose every texel is a step of a ramp by
its name, and the shapes, light and relief that choose the steps.

Use it for art that is no model's: a screen's iron, a paper, a sign, drawn a
texel a px and never scaled, so every edge is hard. `Ramps` holds the ramps
by name and `Sheet` a picture on them, so nothing drawn can leave them.

- Shapes, each a list of pieces that add up with `+`: `disc`, `ellipse`,
  `ring`, an ellipse's line, `polygon`, `stroke`, a line of a width, and
  `arch`, the line of a pointed arch down its jambs; `pointed` is such an
  arch's height. A shape keeps a texel when at least half of its 4 x 4
  samples fall inside (`cover`).
- Fields over a picture's texels (`texels`): `noise` and `grain`, value noise
  and a number a texel, on `ink`'s hash; `glow`, light from points; `fall`, a
  falloff; `dimples`, a hammered plate's; `slope`, how far a height faces the
  light at the top left. `steps` turns a field into a ramp's steps, `rows`
  darkens every third row, as a lens's glass, and `shifted` reads a
  neighbour.

It needs numpy and keeps `sdf`'s rule, so a picture repeats bit for bit.
"""
import math

import numpy as np

from . import colour
from .ink import fbm, noise as value_noise

CLEAR = -1
SAMPLES = 4  # a texel's samples a side


class Ramps:
    """Ramps by name, `{name: (`#rrggbb`, ...)}`, in one table: `levels`, every
    colour's; a ramp's first place there, `start`, and how many it has,
    `count`; and a place's step on its ramp, `step_of`, and that ramp's last,
    `last_of`, whose own last entries `CLEAR` reads."""

    def __init__(self, ramps):
        self.start, self.count, levels, steps, last = {}, {}, [], [], []
        for name, ramp in ramps.items():
            self.start[name], self.count[name] = len(levels), len(ramp)
            levels += [colour.rgba(text)[:3] for text in ramp]
            steps += range(len(ramp))
            last += [len(ramp) - 1] * len(ramp)
        self.levels = np.array(levels, np.uint8)
        self.step_of, self.last_of = np.array(steps, np.int64), np.array(last, np.int64)


class Sheet:
    """A picture of `width` x `height` texels on `ramps`, a `Ramps`, clear
    until it is drawn on: `tone`, each texel's place in its `levels` or
    `CLEAR`, and `alpha`, 255 but where a builder thins it. A paint's `step`
    is a number or one a texel, of its mask's or, for a `shape`, the
    picture's, held to its ramp's ends; what falls outside the picture is
    left out."""

    def __init__(self, width, height, ramps):
        self.ramps = ramps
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
        start, count = self.ramps.start[ramp], self.ramps.count[ramp]
        held = start + np.minimum(np.maximum(np.broadcast_to(step, mask.shape)[here], 0), count - 1)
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
        (x, y), mask = cover(pieces, self.width, self.height)
        if np.ndim(step):
            step = np.broadcast_to(step, self.tone.shape)[y:y + mask.shape[0], x:x + mask.shape[1]]
        return self.put(mask, ramp, step, (x, y))

    def shift(self, mask, by, at=(0, 0)):
        """Moves each texel of `mask` `by` steps along the ramp it is on."""
        there, here = self._window(mask.shape, at)
        tone = self.tone[there]
        step, last = self.ramps.step_of[tone], self.ramps.last_of[tone]
        moved = tone - step + np.minimum(np.maximum(step + np.broadcast_to(by, mask.shape)[here], 0), last)
        self.tone[there] = np.where(mask[here] & (tone != CLEAR), moved, tone)
        return self

    def on(self, *ramps):
        """Which texels hold a step of one of `ramps`."""
        held = np.zeros(self.tone.shape, bool)
        for ramp in ramps:
            first = self.ramps.start[ramp]
            held |= (self.tone >= first) & (self.tone < first + self.ramps.count[ramp])
        return held

    def image(self):
        """The picture as RGBA levels, every clear texel zero."""
        drawn = self.tone != CLEAR
        image = np.zeros((self.height, self.width, 4), np.uint8)
        image[..., :3] = np.where(drawn[..., None], self.ramps.levels[np.maximum(self.tone, 0)], 0)
        image[..., 3] = np.where(drawn, self.alpha, 0)
        image[image[..., 3] == 0] = 0
        return image


# ---- shapes ----
#
# A shape is a list of pieces, ((x0, y0, x1, y1), inside): the box it lies in
# and a test of samples in it, so two shapes added are both.


def cover(pieces, width, height):
    """((x, y), mask): the texels, of a picture `width` x `height`, at least
    half of whose 4 x 4 samples fall inside a piece, as an array of the
    shape's own box and where its top left lies; a shape of no pieces has
    none."""
    if not pieces:
        return (0, 0), np.zeros((0, 0), bool)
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
    """The line of an ellipse about (x, y), `width` texels wide inside it: all
    of it once that leaves no hole."""
    if width >= min(rx, ry):
        return ellipse(x, y, rx, ry)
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
        bounds = min(a[0], b[0]) - half, min(a[1], b[1]) - half, max(a[0], b[0]) + half, max(a[1], b[1]) + half
        return bounds, inside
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
    return fbm(_points(x, y, 1.0 / cell), 1.0, seed, octaves)


def grain(x, y, seed):
    """A number of its own from 0 to 1 for each texel, or each whole (x, y)."""
    return value_noise(_points(np.floor(x), np.floor(y), 1.0), 1.0, seed)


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
    """`step`, one darker on every third row, as a lens's glass shows."""
    return np.where(np.floor(y).astype(np.int64) % 3 == 2, np.maximum(step - 1, 0), step)
