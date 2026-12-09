"""Palette pixel toolkit shared by the actor, terrain, scenery and backdrop art.

Art is assembled as `{(x, y): symbol}` dictionaries: parts are drawn as masks,
shaded from their own silhouettes, layered with dark rims where they overlap and
finally converted into RGBA images through the palette. The canvas operations,
the dither and ramp and the noise are the template's generation toolkit's
(`templates/basic/tools/toolkit/`: `canvas`, `colour` and `noise`), re-exported
here for the art scripts; `Part` (masks drawn with Pillow), `packed_stones`,
`wave` and `to_image` (a Pillow image of `canvas.to_rgba`) are 01's own.
"""
import math
import pathlib
import sys

from PIL import Image, ImageDraw

from art import PALETTE

# The template's tools after this folder, once, for its toolkit; bytecode
# off first, so none lands in the template, whose files the CLI embeds.
sys.dont_write_bytecode = True
TOOLKIT = str(pathlib.Path(__file__).resolve().parents[3] / 'templates' / 'basic' / 'tools')
if TOOLKIT not in sys.path:
    sys.path.insert(1, TOOLKIT)
from toolkit.canvas import (  # noqa: E402,F401
    NEIGHBOURS, add, compose, despeckle, grade, outline, point, shade, smoothstep, to_rgba)
from toolkit.colour import BAYER, dither, ramp  # noqa: E402,F401
from toolkit.noise import fbm, unit  # noqa: E402,F401


class Part:
    """A mask drawn with PIL, later shaded into palette symbols."""

    def __init__(self, size=(64, 64)):
        self.size = size
        self.mask = Image.new('L', size, 0)
        self.draw = ImageDraw.Draw(self.mask)

    def polygon(self, points):
        self.draw.polygon([point(p) for p in points], fill=255)

    def ellipse(self, center, rx, ry):
        x, y = center
        self.draw.ellipse((round(x - rx), round(y - ry), round(x + rx), round(y + ry)), fill=255)

    def rectangle(self, box):
        self.draw.rectangle(tuple(round(v) for v in box), fill=255)

    def limb(self, points, width):
        pts = [point(p) for p in points]
        self.draw.line(pts, fill=255, width=width, joint='curve')
        radius = (width - 1) / 2
        for x, y in pts:
            self.draw.ellipse((x - radius, y - radius, x + radius, y + radius), fill=255)

    def pixels(self):
        data = self.mask.load()
        width, height = self.size
        return {(x, y) for y in range(height) for x in range(width) if data[x, y]}


def packed_stones(inside, symbols, size=5, seed='stones', mortar=None):
    """`inside` packed with small stones about `size` px across (e01hollow):
    each pixel joins the nearest of a jittered grid of centres, each stone
    is lit toward the moon at its upper right and falls to shadow at its
    lower left, through `symbols` dark to light, with `mortar` (else the
    darkest symbol) in the joints between stones. A rubble core, gravel or
    scree."""
    def centre(gx, gy):
        return (gx + 0.2 + 0.6 * unit(seed, gx, gy, 'x')) * size, (gy + 0.2 + 0.6 * unit(seed, gx, gy, 'y')) * size

    colors = {}
    for x, y in inside:
        gx, gy = x // size, y // size
        near = sorted((math.hypot(x - cx, y - cy), cx, cy, i, j)
                      for i in (gx - 1, gx, gx + 1) for j in (gy - 1, gy, gy + 1) for cx, cy in (centre(i, j),))
        (d1, cx, cy, i, j), (d2, *_) = near[0], near[1]
        if d2 - d1 < 1.0:
            colors[(x, y)] = mortar or symbols[0]
            continue
        lean = ((x - cx) - (y - cy)) / size + (unit(seed, i, j, 'tone') - 0.5) * 0.6
        colors[(x, y)] = ramp(0.5 + lean * 0.7, symbols[1:] if mortar is None else symbols, x, y, 0.3)
    return colors


def to_image(canvas, size=(64, 64)):
    """`canvas` through the palette, `toolkit.canvas.to_rgba`'s pixels, as a
    Pillow RGBA image."""
    _, _, rows = to_rgba(canvas, PALETTE, size)
    return Image.frombytes('RGBA', tuple(size), b''.join(rows))


def wave(x, period, *harmonics):
    """Sum of sines that repeats exactly every `period` pixels."""
    return sum(amp * math.sin(math.tau * (k * x / period) + phase) for k, amp, phase in harmonics)
