"""The iron the game's screens stand in and the candles that light it, the
`ui_iron` family's builder: four pages of 1280 x 720 px and the column that
stands beside the world, a texel a px, with a candle's flame in six frames
and the light it throws on the air.

Black iron shows only where a light meets it. A page's plate is a hammered
field whose step is the light's strength there and whose ramp is the ramp of
the stronger light, tallow's or the glass's (`Sheet.light`); on the column,
whose candles are stubs right before it, it takes the flame's own, as a
hearth's back does. What is wrought on the plate, its shafts, seams, arches
and bands, keeps its steps and takes the same ramp, but its lit edges stay the
day's until the tallow is strong. Over its last 32 px at each side and at its
foot all of the iron falls to cabinet's second step, broken by noise, which is
the tone the window has past a page, so no edge shows where a larger window
goes on.

The files that lay a page out draw over it, and it leaves them their places:
the brass lines, at y 61 and 685, and the notebook's seam and lip, at y 107 to
112, run on across the window and find plain iron there; each candle's flame
and halo stand on its wick, at (x - 9, foot - height - 34) and (x - 75, foot -
height - 89); and he stands on the title's plinth and the body's.

Each run checks, beyond what `screens.save` holds of every picture, that a
page's outermost two texels at its sides and its foot and the fringe's ground
are the window's iron, that the files' places are plain, and that the
column's shadow ends in nothing at its head, its foot and its far side; and
it writes nothing when one is not.

    python3 -B tools/ui_iron.py            # write the game's assets/
    python3 -B tools/ui_iron.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/ui_iron.json`, which `tungsten asset
build` runs, and needs numpy, as `screens.py` does.
"""
import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import numpy as np  # noqa: E402

import house  # noqa: E402
import screens  # noqa: E402
from screens import IRON, RAMPS, Sheet  # noqa: E402
from toolkit.flat import (arch, cover, dimples, disc, ellipse, fall, glow, noise, pointed, polygon, ring,  # noqa: E402
                          rows, steps, stroke, texels)
from toolkit.noise import rand  # noqa: E402

WIDTH, HEIGHT = 1280, 720
RIM = 32  # how far in a page falls to the window's iron
PLAIN = 1  # that iron's step, cabinet's second
COLUMN, SHADOW = 504, 22  # the column's width, and its shadow's past it

# The candles, as (x, foot, height, width): the files put a flame and a halo
# on each, so a candle moves only together with them.
CANDLES = {
    'title': ((772, 676, 96, 18), (796, 680, 58, 15), (750, 681, 40, 14), (722, 677, 134, 17), (697, 681, 62, 14),
              (1088, 676, 78, 18), (1064, 681, 42, 15), (1112, 680, 112, 15), (1138, 677, 58, 17), (1163, 681, 92, 14)),
    'menus': ((66, 677, 118, 17), (90, 681, 70, 15), (43, 681, 48, 14), (116, 680, 40, 15),
              (1214, 677, 104, 17), (1190, 681, 60, 15), (1237, 681, 74, 14), (1164, 680, 38, 15)),
    'notebook': (),
    'body': ((425, 676, 96, 18), (448, 680, 60, 15), (404, 681, 40, 14),
             (731, 676, 74, 18), (710, 681, 42, 15), (752, 680, 108, 15)),
    'column': ((196, 679, 24, 16), (221, 681, 13, 14), (243, 677, 33, 15), (268, 681, 18, 14), (292, 679, 10, 16)),
}


class Page:
    """A page as it is drawn: its sheet, the lights on it and its rim. `warm`
    is the tallow's light at each texel, `green` the light of what glass it
    has, a plinth's, as `glow` takes one, or a pane's, and `held` how much of
    itself the iron keeps: 1, but toward the edges it falls at. `hearth` is
    the brightness over which its plate takes the flame's ramp, and that over
    it which the first three steps of it span."""

    def __init__(self, name, seed, plinth=(), pane=None, width=WIDTH, right=True, reach=74.0, strength=0.34, hearth=None):
        self.name, self.seed, self.width, self.right, self.hearth = name, seed, width, right, hearth
        self.sheet = Sheet(width, HEIGHT)
        self.x, self.y = x, y = texels(width, HEIGHT)
        far = np.minimum(x, HEIGHT - y)
        if right:
            far = np.minimum(far, width - x)
        fade = np.minimum(np.maximum((far - 2.0) / (RIM - 2.0), 0.0), 1.0)
        rough = noise(x, y, 11.0, seed + 40, 2) - 0.5
        self.held = np.minimum(np.maximum(fade + rough * 6.0 * fade * (1.0 - fade), 0.0), 1.0)
        self.warm = glow(x, y, [(at, foot - tall - 14.0, reach, strength) for at, foot, tall, _ in CANDLES[name]])
        self.green = glow(x, y, plinth)
        if pane:
            x0, y0, x1, y1 = pane
            across = np.maximum(np.maximum(x0 - x, x - x1), 0.0)
            down = np.maximum(np.maximum(y0 - y, y - y1), 0.0)
            self.green = self.green + 0.14 * fall((across * across + down * down) / 462.0)

    def plate(self, x0, y0, x1, y1, base, seed, warm=1.0):
        """Hammered iron over a rectangle, its step by the light on it."""
        part = (slice(y0, y1), slice(x0, x1))
        x, y = self.x[part], self.y[part]
        tallow, glass = self.warm[part] * warm, self.green[part]
        light = np.minimum(tallow + glass, 0.8)
        fine = noise(x, y, 4.0, seed + 5, 2) - 0.5
        value = (base + 1.8 * tallow / (1.0 + 0.8 * tallow) + 0.72 * glass
                 + dimples(x, y, 17.0, seed) * (0.045 + 0.30 * light)
                 + fine * (0.05 + 0.16 * light) + (noise(x, y, 170.0, seed + 9, 2) - 0.5) * 0.10)
        self.sheet.put(np.ones(x.shape, bool), IRON, steps(value, 7), (x0, y0))
        if self.hearth:
            hot = value * self.held[part] - self.hearth[0]
            self.sheet.put(hot > 0.0, 'flame', steps(hot / self.hearth[1], 3), (x0, y0))
        return self

    def finish(self):
        """Falls the iron to the window's step as `held` does, then gives it
        the ramp of its light."""
        sheet, iron = self.sheet, self.sheet.on(IRON)
        step = np.where(iron, sheet.tone - RAMPS.start[IRON], 0)
        sheet.put(iron, IRON, np.floor(PLAIN + (step - PLAIN) * self.held + 0.5).astype(np.int64))
        sheet.light(self.warm * self.held, self.green * self.held, self.seed + 60)
        return self


# ---- what is wrought on the plate ----


def cresting(page, x0, bays, wide=36):
    """The fringe along a page's top: pointed bays with a finial of brass
    between each two and at both ends, on a lit arris."""
    sheet = page.sheet
    sheet.rect(0, 0, page.width, 17, IRON, PLAIN)
    x, y = page.x[:17], page.y[:17]
    within = (x > x0) & (x < x0 + bays * wide)
    drop = 4.5 + pointed(np.abs((x - x0) % wide - wide / 2.0) / (wide / 2.0)) * 15.0
    sheet.put(within & (y > drop), IRON, 2)
    sheet.put(within & (np.abs(y - drop - 4.2) < 0.62), IRON, 5)
    sheet.put(within & (np.abs(y - drop) < 0.86), IRON, 6)
    for n in range(bays + 1):
        at = x0 + n * wide
        sheet.rect(at - 1, 6, at + 1, 17, IRON, 5)
        if n < bays:
            sheet.shape(disc(at + wide / 2.0, 3.6, 1.6), 'brass', 2)
        sheet.shape(polygon((at, 0.0), (at + 3.0, 4.0), (at, 8.6), (at - 3.0, 4.0)), 'brass', 3)
        sheet.rect(at - 1, 4, at, 5, 'brass', 4).rect(at, 3, at + 1, 4, 'brass', 4).rect(at - 1, 3, at, 4, 'brass', 5)
    sheet.rect(0, 17, page.width, 18, IRON, 7).rect(0, 18, page.width, 20, IRON, 0)


def rail(page):
    """The band under the fringe, which a page's name and its hour lie on: an
    interlaced arcade is cut in it, a cut a step under its ground and a lip
    over it."""
    sheet, wide, y1 = page.sheet, 34.0, 60
    page.plate(0, 18, page.width, 66, 0.30, page.seed + 1, warm=0.6)
    x, y = page.x[24:y1], page.y[24:y1]
    lip, cut = np.zeros(x.shape, bool), np.zeros(x.shape, bool)
    for offset in (0.0, wide / 2.0):
        across, down = np.abs((x + offset + 2.5) % wide - wide / 2.0), np.maximum(y1 - 3.0 - y, 0.0)
        far = np.sqrt(across * across + down * down * 0.96) - wide * 0.47
        lip |= np.abs(far) < 0.75
        cut |= np.abs(far + 1.4) < 0.6
    sheet.put(cut & (y < y1 - 2), IRON, 0, (0, 24)).put(lip & (y < y1 - 2), IRON, 5, (0, 24))
    sheet.rect(0, 18, page.width, 19, IRON, 0).rect(0, 61, page.width, 62, IRON, PLAIN)
    sheet.rect(0, 62, page.width, 67, IRON, 0)
    underline(page, 62)


def foot(page):
    """The band along a page's foot and the groove over it."""
    page.plate(0, 685, page.width, HEIGHT, 0.29, page.seed + 2, warm=0.45)
    page.sheet.rect(0, 681, page.width, 685, IRON, 0).rect(0, 685, page.width, 686, IRON, PLAIN)
    underline(page, 686)


def underline(page, y):
    """The shade under the brass line the files draw on the row over `y`, as
    far as the page's own iron goes."""
    page.sheet.put(page.held[y:y + 1] > 0.55, 'brass', 1, (0, y))


def seams(page, x0, x1, ys):
    """Where two plates meet: a dark joint and the lower one's lit lip."""
    for y in ys:
        page.sheet.rect(x0, y, x1, y + 2, IRON, 0).rect(x0, y + 2, x1, y + 3, IRON, 4)


def shaft(page, x, y0, y1=681):
    """A clustered shaft, black but for its arrises, collared in brass at its
    head, its middle and its foot."""
    sheet = page.sheet
    sheet.rect(x - 8, y0, x + 8, y1, IRON, 0)
    for left, right, face, arris in ((-6, -2, 4, 7), (-1, 2, 3, 6), (3, 6, 2, 5)):
        sheet.rect(x + left, y0, x + right, y1, IRON, face).rect(x + left, y0, x + left + 1, y1, IRON, arris)
    for y in (y0 + 1, (y0 + y1) // 2 - 6, y1 - 13):
        sheet.rect(x - 9, y, x + 9, y + 12, IRON, 0).rect(x - 8, y + 1, x + 8, y + 11, 'brass', 1)
        sheet.rect(x - 8, y + 5, x + 8, y + 6, 'brass', 3).rect(x - 8, y + 9, x + 8, y + 10, 'brass', 2)
        sheet.rect(x - 6, y + 2, x - 5, y + 10, 'brass', 3).rect(x - 8, y + 1, x + 8, y + 2, 'brass', 4)


def order(sheet, x, y, half, rise, *lines):
    """One order of a pointed arch down to the page's foot, line by line,
    each (inset, ramp, step, width)."""
    for inset, ramp, step, width in lines:
        sheet.shape(arch(x, y, half, rise, 681, width, inset), ramp, step)


def sign(sheet, x, top, wide, high):
    """The parish's sign beaten into the plate by the house's own cells, each
    `wide` x `high`, their half ring drawn round: a step up where it meets the
    light, a dark edge behind it."""
    reach = 3.5 * wide
    for by, step in ((2, 0), (0, 4)):
        left, y = int(x - reach) + by, top + by
        for (column, row), part in house.choir_sign().items():
            if part == 'bar':
                sheet.rect(left + column * wide, y + row * high, left + (column + 1) * wide, y + (row + 1) * high, IRON, step)
        ((x0, y0, x1, _), inside), = ring(x + by, y + reach, reach, reach, 0.9 * wide)
        sheet.shape([((x0, y0, x1, y + reach), inside)], IRON, step)


def blind(page, x, half, y0, rise):
    """A blind arch beaten into the plate: its field a step down, an arris lit
    round it."""
    t = np.abs(page.x - x) / half
    page.sheet.shift((t < 1.0) & (page.y > y0 + pointed(t) * rise) & (page.y < 681.0), -1)
    order(page.sheet, x, y0, half, rise, (0.0, IRON, 0, 5.0), (-2.4, IRON, 5, 1.3), (2.6, IRON, 3, 1.2))


def etched(sheet, box, cx, cy, r):
    """A rose cut in a pane's glass, too faint to read through a word."""
    x0, y0, x1, y1 = box
    x, y = texels(x1 - x0, y1 - y0, x0, y0)
    dx, dy = x - cx, y - cy
    q = np.sqrt(dx * dx + dy * dy)
    line = ((np.abs(rose(x, y, cx, cy, r, 12)) < 0.9) & (q < r)) | (np.abs(q - r - 3.0) < 0.8) | (np.abs(q - r - 9.0) < 0.6)
    dull = sheet.on('glass')[y0:y1, x0:x1] & (sheet.tone[y0:y1, x0:x1] < RAMPS.start['glass'] + 4)
    sheet.put(line & dull & (np.floor(y).astype(np.int64) % 3 != 2), 'glass', 5, (x0, y0))


# ---- the recess he stands in ----


def rose(x, y, cx, cy, r, petals):
    """A rose window about (cx, cy), as how far inside its glass a texel is,
    under 0 on its lead: a hub, petals, each on an axis of its own, and an eye
    between each two."""
    dx, dy = x - cx, y - cy
    out = 0.22 * r - np.sqrt(dx * dx + dy * dy)
    shoulder, half = 0.60 * r, 0.54 * r * math.sin(math.pi / petals)
    for n in range(petals):
        turn = 2.0 * math.pi * n / petals
        ux, uy = math.cos(turn), math.sin(turn)
        along, across = dx * ux + dy * uy, np.abs(dy * ux - dx * uy)
        past = along - shoulder
        taper = np.minimum(np.maximum((along - 0.30 * r) / (0.30 * r), 0.0), 1.0)
        petal = np.where(past > 0.0, half - np.sqrt(past * past + across * across),
                         np.minimum(half * taper - across, along - 0.31 * r))
        eye_x = dx - 0.855 * r * math.cos(turn + math.pi / petals)
        eye_y = dy - 0.855 * r * math.sin(turn + math.pi / petals)
        out = np.maximum(np.maximum(out, petal), 0.075 * r - np.sqrt(eye_x * eye_x + eye_y * eye_y))
    return out


# The title's nave and the body's recess: the great arch's point, half width
# and rise, whether a second order stands inside it, the row he stands on, the
# rose as (x, y, radius, petals), its lancets as (out, half, top), and how the
# plinth's light spreads, near it as (up, wide, spread) and past it as (up,
# wide).
NAVE = {'at': (930, 36), 'half': 283, 'rise': 232, 'inner': True, 'stand': 540, 'rose': (930.5, 250.0, 166.0, 12),
        'lancets': ((196, 25, 330), (250, 21, 392)), 'near': (105.0, 0.78, 470.0), 'past': (330.0, 215.0)}
NICHE = {'at': (577, 79), 'half': 176, 'rise': 150, 'inner': False, 'stand': 520, 'rose': (578.0, 213.0, 112.0, 10),
         'lancets': ((118, 26, 335),), 'near': (95.0, 0.70, 520.0), 'past': (300.0, 150.0)}
PLINTH, FLAT = 124.0, 0.30  # its glass's radius, and how flat its round lies


def recess(page, at):
    """A stone wall in green haze under one great arch, a rose window behind
    his head and lancets by his sides, all by the plinth's light."""
    sheet, (cx, top), half, stand = page.sheet, at['at'], at['half'], at['stand']
    x0, y0 = cx - half - 9, top - 12
    part = (slice(y0, 681), slice(x0, cx + half + 9))
    x, y, warm = page.x[part], page.y[part], page.warm[part]
    t = np.abs(x - cx) / half
    inside = (t < 1.0) & (y > top + pointed(t) * at['rise'])
    up = np.maximum(stand - y, 0.0)

    def paint(mask, ramp, step):
        sheet.put(inside & mask, ramp, step, (x0, y0))
    # The wall, coursed, in the plinth's haze and the tallow's light.
    near = np.abs(x - cx) / (PLINTH * (at['near'][1] + up / at['near'][2]))
    past = np.abs(x - cx) / at['past'][1]
    haze = 0.74 * fall(up / at['near'][0]) * fall(near * near) + 0.15 * fall(up / at['past'][0]) * fall(past * past)
    rough, fine = noise(x, y, 3.0, 7) - 0.5, noise(x, y, 4.0, 77, 2) - 0.5
    course = np.floor((y - y0) / 21.0)
    jog = np.floor(x - x0 + (course % 2) * 27.0 + (course * 3.0 % 5) * 3.0) % 54.0
    joint = 0.10 * (((y - y0) % 21.0 < 1.0) | (jog < 1.0))
    stone = 0.10 + haze + (noise(x, y, 46.0, 3, 3) - 0.5) * 0.09 + rough * 0.05 - joint
    paint(True, 'glass', steps(np.where(y > stand + 10.0, 0.05, stone), 8))
    paint(warm + fine * 0.10 > 0.26 + haze * 0.55, 'candlelit', steps(1.8 * warm / (1.0 + 0.8 * warm) + fine * 0.24 - joint, 7))
    # The windows, by one light: what the night gives them and the plinth's.
    rx, ry, r, petals = at['rose']
    dx, dy = x - rx, y - ry
    q = np.sqrt(dx * dx + dy * dy)
    lit = (0.30 + 0.36 * fall(q / (r * 1.15)) + 0.28 * fall(up / 170.0) + (noise(x, y, 30.0, 21, 2) - 0.5) * 0.34
           + rough * 0.06)
    glazed = rose(x, y, rx, ry, r, petals)
    paint(q < r + 5.0, 'glass', 0)
    paint((glazed > 0.0) & (q < r), 'glass', rows(2 + steps(lit - 0.10 * (glazed < 2.2), 7), y))
    paint(np.abs(q - r - 3.0) < 1.1, 'glass', 7)
    paint(np.abs(q - r - 8.0) < 0.8, 'glass', 5)
    for out, wide, head in at['lancets']:
        for lx in (cx - out, cx + out):
            off = np.abs(x - lx) / wide
            frame = off / 1.16
            paint((frame < 1.0) & (y > head - 6.0 + pointed(frame) * wide * 1.86) & (y < stand - 8.0), 'glass', 0)
            lead = (np.abs(x - lx) < 1.0) | ((y - head) % 46.0 < 2.0)
            paint((off < 1.0) & (y > head + pointed(off) * wide * 1.70) & (y < stand - 14.0) & ~lead,
                  'glass', rows(2 + steps(lit * 0.92 + haze * 0.25, 7), y))
    # The great arch round it, and the plinth in it.
    if at['inner']:
        order(sheet, cx, top, half, at['rise'], (13.0, IRON, 0, 9.0), (13.0, IRON, 3, 6.0), (10.4, IRON, 6, 1.2),
              (17.4, 'brass', 2, 1.3))
    order(sheet, cx, top, half, at['rise'], (0.0, IRON, 0, 12.0), (0.0, IRON, 4, 9.0), (-3.2, IRON, 7, 1.3),
          (1.2, IRON, 5, 1.2), (4.6, 'brass', 3, 1.5), (6.2, IRON, 0, 1.5))
    for r, step in ((9.0, 1), (7.0, 4)):
        sheet.shape(polygon((cx, top - r), (cx + r * 0.66, top), (cx, top + r), (cx - r * 0.66, top)), 'brass', step)
    plinth(sheet, cx, stand)


def plinth(sheet, x, y):
    """What he stands on: a drum of iron pierced with small lit lancets, under
    a round of green glass in a rim of brass."""
    def oval(r, ramp, step, down=0.0):
        sheet.shape(ellipse(x, y + down, r, r * FLAT), ramp, step)
    r, tall = PLINTH, 44
    drum = r + 14.0
    for more, step, down in ((26.0, 0, 8), (24.0, 4, 4), (23.0, 5, 1), (21.0, 2, 2)):
        oval(r + more, IRON, step, tall + down)
    sheet.shape(polygon((x - drum, y), (x + drum, y), (x + drum, y + tall), (x - drum, y + tall)), IRON, 2)
    oval(drum, IRON, 2, tall)
    for n in range(-5, 6):
        turn = n * 0.235
        at, down, half = x + drum * math.sin(turn), y + drum * FLAT * math.cos(turn), 13.0 * math.cos(turn)
        near = min(2, int((1.0 - abs(n) / 8.0) * 3.0))

        def light(share, top, low):
            head = [(at + half * share * k / 6.0, down + 7.0 + top + 12.0 * float(pointed(abs(k) / 6.0))) for k in range(-6, 7)]
            return polygon((at - half * share, down + low), *head, (at + half * share, down + low))
        sheet.shape(light(1.0, 0.0, 38.0), IRON, 0).shape(light(0.80, 2.5, 37.0), 'print', 2 + near)
        sheet.shape(light(0.46, 7.0, 36.0), 'print', 4 + near).shape(stroke([(at, down + 13.0), (at, down + 36.0)], 1.2), IRON, 0)
    for more, ramp, step in ((15.5, IRON, 0), (14.0, 'brass', 2), (12.6, 'brass', 4), (11.0, IRON, 2), (4.0, 'brass', 1)):
        oval(r + more, ramp, step)
    # The glass, lit from under its middle, in leading of two rings and spokes.
    for share, step in ((1.0, 2), (0.88, 3), (0.74, 4), (0.58, 5), (0.24, 6)):
        oval(r * share, 'print', step)
    for share in (0.66, 0.33):
        sheet.shape(ring(x, y, r * share, r * FLAT * share, 1.0), 'print', 2)
    for n in range(1, 8):
        ux, uy = r * math.cos(math.pi * n / 8.0), r * FLAT * math.sin(math.pi * n / 8.0)
        sheet.shape(stroke([(x + 0.33 * ux, y + 0.33 * uy), (x + ux, y + uy)], 1.1), 'print', 2)
    for n in range(28):
        turn = 2.0 * math.pi * n / 28.0
        at, down = x + (r + 7.6) * math.cos(turn), y + (r + 7.6) * FLAT * math.sin(turn)
        glint_x, glint_y = int(math.floor(at - 0.4)), int(math.floor(down - 0.5))
        sheet.shape(disc(at, down, 1.5), 'brass', 4).rect(glint_x, glint_y, glint_x + 1, glint_y + 1, 'brass', 5)
    # His own shade on it.
    at, shade = cover(ellipse(x, y + 1.0, 60.0, 17.0), sheet.width, sheet.height)
    sheet.shift(shade, -1, at)


# ---- tallow ----


def candles(page):
    """A page's candles without their light: the flames and the halos are
    pictures of their own, which the files lay over them. Those that stand
    together stand in one pool."""
    standing = sorted(CANDLES[page.name])
    while standing:
        group = [standing.pop(0)]
        while standing and standing[0][0] - group[-1][0] < 40:
            group.append(standing.pop(0))
        pool(page.sheet, group)
        for candle in sorted(group, key=lambda candle: candle[1]):
            stick(page.sheet, *candle)


def pool(sheet, group):
    """The tallow a group of candles has run down to: one low sheet of an
    uneven depth, heaped round each foot, darker down its front."""
    left, right, low = group[0][0] - 22, group[-1][0] + 22, 684
    x, y = texels(right - left, 24, left, low - 24)
    rough = noise(x, np.zeros(y.shape), 6.0, left + 22, 2)
    deep = np.minimum(1.6 + 3.4 * rough, 0.5 * np.minimum(x - left, right - x) - 1.0)
    for at, foot, _, wide in group:
        past = np.maximum(np.abs(x - at) - wide / 2.0, 0.0)
        deep = np.maximum(deep, (low - foot + 3.2) * fall(past / 3.4))
    down, up = y - low + deep, low - y
    step = np.where(up < 1.0, 1, np.where(up < 1.4 + 2.6 * rough, 2, np.where(down < 1.0, 4, 3)))
    sheet.put(down > 0.0, 'tallow', step, (left, low - 24))


def stick(sheet, x, y, tall, wide):
    """One candle: lit through at its head, darker down its side as the light
    sinks in the wax, run with drips that end in beads, its foot sunk in the
    pool."""
    half, top = wide / 2.0, y - tall
    left = int(x - half)
    u, v = texels(int(x + half) - left, tall)
    bend = np.abs(u - wide * 0.42) / half
    sunk = (v + bend * bend * 5.0) / tall
    lit = 6 - (sunk > 0.10) - (sunk > 0.26) - (sunk > 0.50)
    side = np.where(u < 1.0, 2, np.where(u < 2.0, 1, np.where(u < wide * 0.34, 0, np.where(u < wide * 0.62, 1, 2))))
    sheet.put(np.ones(u.shape, bool), 'tallow', np.maximum(lit - side, 1), (left, top))
    for n in range(6):
        off = -half + 1.0 + rand(x, y, n, 1) * (wide - 3.0)
        end = top + min(9 + int(rand(x, y, n, 2) * max(3.0, tall * 0.72 - 9.0)), tall - 3)
        step, at = 4 if off < 0 else 3, int(math.floor(x + off))
        sheet.rect(at, top, at + 3, end, 'tallow', step).rect(at, top, at + 1, end, 'tallow', step + 1)
        sheet.shape(disc(x + off + 1.5, end, 2.5), 'tallow', step)
        sheet.shape(disc(x + off + 1.0, end - 0.6, 1.2), 'tallow', step + 2)
    sheet.shape(polygon((x - half - 1, top + 2), (x - half + 1, top - 2), (x - 1, top + 2), (x + half - 2, top - 1),
                        (x + half + 1, top + 3)), 'tallow', 6)
    sheet.rect(x - 1, top - 5, x + 1, top + 2, 'candlelit', 1)
    across = (u + left - x) / half
    under = v - tall + 0.5 + 3.0 * across * across
    sheet.put(under > 0.0, 'tallow', np.where(under < 1.0, 2, 3), (left, top))


def flame(frame):
    """A tallow flame, one of six frames of a slow lean and a flick, its foot
    at (9, 32)."""
    sheet, turn = Sheet(18, 34), 2.0 * math.pi * frame / 6.0
    lean = 1.7 * math.sin(turn) + 0.6 * math.sin(2.0 * turn)
    tall = 27.0 + 2.4 * math.cos(turn) + 1.2 * math.sin(2.0 * turn)
    for wide, high, lift, step in ((7.2, 1.0, 0.0, 0), (6.2, 0.90, 0.6, 1), (5.2, 0.76, 1.2, 3), (3.9, 0.58, 1.6, 4),
                                   (2.4, 0.38, 2.0, 5)):
        left, right = [], []
        for n in range(16):
            z = n / 15.0
            half = wide * math.sin(math.pi * math.pow(z, 0.62)) * math.pow(1.0 - z, 0.42)
            at, y = 9.0 + lean * math.pow(z, 1.6) * tall * high / 27.0, 32.0 - lift - z * tall * high
            left.append((at - half, y))
            right.append((at + half, y))
        sheet.shape(polygon(*left, *reversed(right)), 'flame', step)
    return sheet.rect(8, 28, 10, 33, 'candlelit', 4)


def halo(size=150):
    """The light in the air round a flame: four flat rings, broken at their
    rims, faint, since the engine blends in linear light."""
    sheet = Sheet(size, size)
    x, y = texels(size, size)
    dx, dy = x - size / 2.0, y - size / 2.0
    q = (np.sqrt(dx * dx + dy * dy) + (noise(x, y, 5.0, 9, 2) - 0.5) * 7.0) / size
    sheet.put(q < 0.49, 'flame', 2)
    for reach, alpha in ((0.49, 2), (0.35, 4), (0.23, 8), (0.13, 17)):
        sheet.alpha[q < reach] = alpha
    return sheet


# ---- the pages ----


def title():
    """The title's: at the left the bare plate its name and its slips lie on,
    at the right the nave he stands in, between two shafts."""
    page = Page('title', 21, plinth=[(930, 540, 130.0, 0.16)])
    page.plate(0, 0, WIDTH, HEIGHT, 0.17, 21)
    cresting(page, 10, 35)
    seams(page, 0, 600, (242, 462))
    recess(page, NAVE)
    foot(page)
    for x in (616, 1244):
        shaft(page, x, 20)
    return page


def menus():
    """The menus': one wide pane with a rose etched in it, between two blind
    arches with the parish's sign in them."""
    glass = (260, 86, 1020, 664)
    page = Page('menus', 45, pane=glass)
    page.plate(0, 0, WIDTH, HEIGHT, 0.17, 45)
    rail(page)
    cresting(page, 10, 35)
    seams(page, 0, 226, (272, 478))
    seams(page, 1054, WIDTH, (272, 478))
    for x in (113, 1167):
        blind(page, x, 78, 96, 118)
        sign(page.sheet, x, 272, 10, 13)
    foot(page)
    screens.pane(page.sheet, *glass, 1338)
    etched(page.sheet, glass, 640, 404, 214)
    for x in (236, 1044):
        shaft(page, x, 67)
    return page


def notebook():
    """The notebook's: a plate for its list, the sign where the list ends, and
    a pane."""
    glass = (640, 86, 1252, 664)
    page = Page('notebook', 33, pane=glass)
    page.plate(0, 0, WIDTH, HEIGHT, 0.17, 33)
    rail(page)
    cresting(page, 10, 35)
    seams(page, 0, 610, (272, 478))
    page.sheet.rect(0, 107, 608, 112, IRON, PLAIN)
    sign(page.sheet, 304, 504, 13, 17)
    foot(page)
    screens.pane(page.sheet, *glass, 1190)
    shaft(page, 618, 67)
    return page


def body():
    """The body's: a plate for six slips, the recess he stands in, and a
    pane."""
    glass = (792, 86, 1252, 664)
    page = Page('body', 21, plinth=[(577, 520, 120.0, 0.16)], pane=glass)
    page.plate(0, 0, WIDTH, HEIGHT, 0.17, 21)
    rail(page)
    cresting(page, 10, 35)
    seams(page, 0, 376, (272, 478))
    recess(page, NICHE)
    foot(page)
    screens.pane(page.sheet, *glass, 1038)
    for x in (384, 770):
        shaft(page, x, 67)
    return page


def column():
    """The iron beside the world: a plate, and a shaft down its right edge."""
    page = Page('column', 21, width=COLUMN, right=False, reach=86.0, strength=0.38, hearth=(0.84, 0.60))
    page.plate(0, 0, COLUMN, HEIGHT, 0.17, 21)
    cresting(page, 10, 14, 35)
    seams(page, 0, COLUMN - 18, (176, 612))
    foot(page)
    shaft(page, COLUMN - 10, 20)
    page.sheet.rect(COLUMN - 1, 0, COLUMN, HEIGHT, IRON, 0)
    return page


def beside(iron):
    """The column's picture: its iron and, past it, the dark it throws on the
    world, from 190 of 255 to the eye, more in the linear light the engine
    blends in, to nothing over its 22 px, and over 32 at its head and its
    foot, where the world goes on past both."""
    sheet = Sheet(COLUMN + SHADOW, HEIGHT)
    sheet.tone[:, :COLUMN] = iron.tone
    sheet.rect(COLUMN, 0, COLUMN + SHADOW, HEIGHT, 'cabinet', 0)
    for y in range(HEIGHT):
        thin = min(1.0, min(y, HEIGHT - 1 - y) / RIM)
        for n in range(SHADOW):
            seen = thin * 190.0 / 255.0 * math.pow(1.0 - n / SHADOW, 1.6)
            sheet.alpha[y, COLUMN + n] = int(255.0 * (1.0 - math.pow(1.0 - seen, 2.2)) + 0.5)
    return sheet


PAGES = {'ui_page_title': title, 'ui_page_menus': menus, 'ui_page_notebook': notebook, 'ui_page_body': body,
         'ui_column': column}


def faults(name, page):
    """What of a finished page's edges, of its fringe's ground and of the
    places the files draw in is not the iron it should be."""
    iron, plain = page.sheet.tone, RAMPS.start['cabinet'] + PLAIN
    edges = {'left edge': iron[:, :2] == plain, 'foot': iron[-2:] == plain,
             "fringe's ground": (iron[:2] == plain) | page.sheet.on('brass')[:2]}
    width = page.width
    if page.right:
        edges['right edge'] = iron[:, -2:] == plain
    else:
        width -= 1  # the column ends in a dark line of its own
        edges["fringe's ground"] = edges["fringe's ground"][:, :width]
    wrong = [f"{name}: its {edge} is not the window's iron" for edge, held in edges.items() if not held.all()]
    lines = [(685, width)]
    if name not in ('ui_page_title', 'ui_column'):
        lines.append((61, width))
    if name == 'ui_page_notebook':
        lines += [(y, 608) for y in range(107, 112)]
    bare = np.isin(iron, [RAMPS.start[ramp] + PLAIN for ramp in ('cabinet', 'candlelit', 'glasslit')])
    return wrong + [f'{name}: row {y} is not plain, where a line of the files lies'
                    for y, wide in lines if not bare[y, :wide].all()]


def draw():
    """The family's pictures by name, and what is wrong with them."""
    pictures, wrong = {}, []
    for name, make in PAGES.items():
        page = make().finish()
        wrong += faults(name, page)
        candles(page)
        pictures[name] = page.sheet
    pictures['ui_column'] = beside(pictures['ui_column'])
    shade = pictures['ui_column'].alpha[:, COLUMN:]
    if shade[0].any() or shade[-1].any() or (shade[:, -1] > 4).any():
        wrong.append('ui_column: its shadow does not end in nothing')
    pictures |= {f'ui_flame_{n}': flame(n) for n in range(6)}
    pictures['ui_halo'] = halo()
    return pictures, wrong


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=screens.GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    pictures, wrong = draw()
    thin = {'ui_halo': np.ones((150, 150), bool), 'ui_column': texels(COLUMN + SHADOW, HEIGHT)[0] > COLUMN}
    return screens.save('ui_iron', pictures, args.out, thin=thin, wrong=wrong)


if __name__ == '__main__':
    sys.exit(main())
