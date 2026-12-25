"""The paper of the game's screens, the `ui_paper` family's builder: what the
player can pick, a texel a px. Menu slips and slips of his body in three
papers each, the notebook's entry in one, the rail's strip, the name chosen
on it, and the eyelet that lies over a slip.

A sheet is one field, how far up its ramp each texel lies (`Slip`): the laid
lines and the chain lines of an old ledger, a few fibres, an uneven tone, a
worn fold and an old stain, darker at its lips; and one outline, clipped at
the corners of the end that is eyeleted and torn at the other. A state is the
same field a step up or down on `paper`, or lower on `foxed`, so nothing on
the sheet moves when the pointer comes to it. What is picked is glass
(`pane`), cut clean at every edge.

Each run checks, beyond what `screens.save` holds of every picture, that what
stretches on the rail is the same in every column, and that every ink the
theme writes on a picture of these reads there: at 4.5 to 1 or better over the
mean light of any 40 x 20 px the words can lie on, and at 3.7 in red ink or on
what he cannot do. It prints the least of each ink, and writes nothing when
one fails. Left out are a pressed slip, which lasts as long as the press, and
the faded name of a page that is not his yet. The theme is an input of the
family's for this alone: no picture takes a texel from it.

    python3 -B tools/ui_paper.py            # write the game's assets/
    python3 -B tools/ui_paper.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/ui_paper.json`, which `tungsten asset
build` runs, and needs numpy, as `screens.py` does.
"""
import argparse
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import numpy as np  # noqa: E402

import screens  # noqa: E402
from screens import Sheet  # noqa: E402
from toolkit.flat import disc, fall, grain, noise, rows, steps, texels  # noqa: E402
from toolkit.noise import rand  # noqa: E402

THEME = screens.GAME / 'assets' / 'ui' / 'themes' / 'sexton.json'
CLIP = 11  # how much of an eyeleted end's corners is cut off

# Each slip: its size, whether its left end is the torn one, the box its words
# can lie in, how uneven its tone is, in steps, and its papers, each as (seed,
# the fold's column, the stain as (x, y, radius)). An entry's one paper has
# neither, since it lies under itself all down the list, and red ink lies on
# it and on a slip of his body, whose tone is held the closer for it.
KINDS = {
    'ui_menu': ((424, 60), False, (34, 7, 398, 53), 1.7,
                ((401, 232, (262, 60, 34)), (408, 156, (344, 2, 38)), (415, 303, (118, 62, 32)))),
    'ui_slip': ((346, 74), True, (14, 6, 312, 68), 1.4,
                ((101, 152, (236, 1, 42)), (108, 214, (112, 0, 36)), (115, 121, (190, 76, 40)))),
    'ui_entry': ((572, 58), False, (32, 4, 550, 55), 1.3, ((205, None, None),)),
}
STRIP = (660, 38)  # the rail's
RIVETS = (19, 640)


# ---- a sheet of paper ----


def tear(y, seed):
    """How deep a tear bites at each row: 1 to 11 texels, in long bites with
    a fray of two rows or three on them."""
    return 0.5 + 6.8 * noise(y, 0.5, 9.0, seed, 2) + 3.4 * noise(y, 0.5, 2.6, seed + 1)


def clipped(x, y, high):
    """Which texels an end keeps whose corners are cut, `x` counted from it."""
    return np.floor(x) + np.minimum(np.floor(y), high - 1.0 - np.floor(y)) >= CLIP


class Slip:
    """One sheet: `level`, how far up a ramp of seven steps each texel lies,
    `held`, the texels its outline keeps, and of those `rim`, the dark line
    round it, and `brow`, the part of that along its top."""

    def __init__(self, wide, high, seed, torn, uneven, fold=None, stain=None):
        self.wide, self.high = wide, high
        x, y = texels(wide, high)
        near = np.minimum(np.minimum(x, wide - x), np.minimum(y, high - y)) - 0.5
        level = (5.10 + (noise(x, y, 90.0, seed + 1, 2) - 0.5) * uneven - 2.4 * fall(near / 3.2) + 0.35 * (1.0 - y / high)
                 - 0.25 * (np.floor(y) % 5 == 0) - 0.42 * ((np.floor(x) + seed * 13) % 58 == 0))
        for n in range(wide * high // 420):
            self.fibre(level, seed, n)
        if stain:
            cx, cy, r = stain
            dx, dy = x - cx, (y - cy) * 1.1
            q = np.sqrt(dx * dx + dy * dy) + (noise(x, y, 7.0, seed + 2, 2) - 0.5) * 7.0
            level = level - 0.36 * (q < r) - 0.60 * (np.abs(q - r) < 1.6)
        if fold is not None:
            level[:, fold] -= 0.91
            level[:, fold + 1] += 0.70
        self.level = level + (grain(x, y, seed) - 0.5) * 0.5
        held = np.ones(x.shape, bool)
        for off, bites, key in ((x, torn[0], 11), (wide - x, torn[1], 13)):
            held &= off > tear(y, seed + key) if bites else clipped(off, y, high)
        worn = noise(x, 0.5, 31.0, seed + 8, 2)
        held &= ~((y < 1.0) & (worn > 0.50)) & ~((y < 2.0) & (worn > 0.70)) & ~((y > high - 1.0) & (worn < 0.46))
        self.held = held
        inside = np.pad(held, 1)
        whole = inside[:-2, 1:-1] & inside[2:, 1:-1] & inside[1:-1, :-2] & inside[1:-1, 2:]
        self.rim, self.brow = held & ~whole, held & ~inside[:-2, 1:-1]

    @staticmethod
    def fibre(level, seed, n):
        """One of the paper's fibres: a line of 5 to 14 texels, near level,
        a little over its ground or under it."""
        high, wide = level.shape
        at, row = int(rand(seed, n, 1) * wide), rand(seed, n, 2) * high
        lean = (rand(seed, n, 3) + rand(seed, n, 4) + rand(seed, n, 5) - 1.5) * 0.7
        by = 0.70 if rand(seed, n, 6) < 0.45 else -0.62
        for i in range(5 + int(rand(seed, n, 7) * 10.0)):
            down = int(math.floor(row + i * lean))
            if at + i < wide and 0 <= down < high:
                level[down, at + i] += by

    def draw(self, ramp, by, rim, brow):
        """The sheet on `ramp`, its field `by` steps up, its outline at the
        step `rim` and along its top at `brow`."""
        sheet = Sheet(self.wide, self.high).put(self.held, ramp, np.floor(self.level + by).astype(np.int64))
        return sheet.put(self.rim, ramp, rim).put(self.brow, ramp, brow)


# Each state of the paper, as (ramp, how far up, the outline's step, its top's).
STATES = {'': ('paper', 0.0, 0, 2), '_lit': ('paper', 1.0, 1, 3), '_low': ('paper', -1.0, 0, 1),
          '_dark': ('foxed', -1.3, 0, 2), '_dark_lit': ('foxed', -0.5, 3, 6)}


def pane(wide, high, right):
    """What is picked: the slip gone to glass, light along its lip, a long
    reflection across it, dark rows and bright corners, two of them clipped
    at the end that is eyeleted, the `right` one or the left."""
    x, y = texels(wide, high)
    near = np.minimum(np.minimum(x, wide - x), np.minimum(y, high - y)) - 0.5
    value = 1.48 + 2.94 * fall(near / 7.0) + 0.70 * (1.0 - y / high) + 0.42 * ((x * 0.9 + y) % 260.0 < 74.0)
    held = clipped(wide - x if right else x, y, high)
    inside = np.pad(held, 1)
    whole = inside[:-2, 1:-1] & inside[2:, 1:-1] & inside[1:-1, :-2] & inside[1:-1, 2:]
    sheet = Sheet(wide, high).put(held, 'picked', rows(np.floor(value).astype(np.int64), y)).put(held & ~whole, 'print', 5)
    x0, x1 = (0, wide - CLIP) if right else (CLIP, wide)
    for row in (0, high - 1):
        sheet.rect(x0, row, x0 + 16, row + 1, 'print', 8).rect(x1 - 16, row, x1, row + 1, 'print', 8)
    at = 0 if right else wide - 1
    return sheet.rect(at, 0, at + 1, 12, 'print', 8).rect(at, high - 12, at + 1, high, 'print', 8)


# ---- the rail ----


def strip():
    """The rail's strip: one sheet, torn at both ends and riveted there."""
    wide, high = STRIP
    sheet = Slip(wide, high, 305, (True, True), 1.3).draw(*STATES[''])
    for x in RIVETS:
        sheet.shape(disc(x, high / 2.0, 4.6), 'paper', 0).shape(disc(x - 0.2, high / 2.0 - 0.2, 3.9), 'brass', 2)
        sheet.shape(disc(x - 0.5, high / 2.0 - 0.6, 3.0), 'brass', 4).shape(disc(x - 1.1, high / 2.0 - 1.3, 1.2), 'brass', 5)
    return sheet


def chosen(wide=46, high=32):
    """The name he is on: a pane let into the strip, the same all along, since
    it is stretched to its name."""
    y = texels(wide, high)[1]
    near = np.minimum(y, high - y) - 2.5
    sheet = Sheet(wide, high).put(np.ones(y.shape, bool), 'picked', steps(0.32 + 0.22 * fall(near / 3.0), 7))
    return sheet.frame(1, 1, wide - 1, high - 1, 'picked', 0).frame(0, 0, wide, high, 'print', 5)


def eyelet(size=13):
    """A ring of brass round a hole: a picture of its own, so it stays round
    when the paper under it stretches with its words."""
    at = size / 2.0
    sheet = Sheet(size, size).shape(disc(at, at, 6.3), 'brass', 0).shape(disc(at, at, 5.5), 'brass', 2)
    sheet.shape(disc(at - 0.3, at - 0.4, 4.8), 'brass', 3).shape(disc(at - 0.8, at - 0.9, 3.8), 'brass', 4)
    return sheet.rect(3, 3, 5, 4, 'brass', 5).rect(3, 4, 4, 5, 'brass', 5).shape(disc(at, at, 2.7), 'cabinet', 0)


# ---- what is read on them ----


def written():
    """The inks the theme writes on each picture, as `{picture: {ink: least
    contrast}}`: 4.5, or 3.7 in red ink and on what he cannot do. The rail's
    are its tabs', which are clear."""
    looks = json.loads(THEME.read_text(encoding='utf-8'))['looks']
    red, on = '#4d0d07', {}
    for name, look in looks.items():
        for state in ('', 'focused', 'hovered', 'pressed', 'disabled'):
            held = look if not state else look.get(state)
            if held is None or (name == 'tab' and state in ('focused', 'disabled')):
                continue
            picture = 'ui_tabs' if name == 'tab' else held.get('picture', look.get('picture', ''))
            for ink in held.get('inks', look.get('inks', {})).values():
                least = 3.7 if ink == red or state == 'disabled' else 4.5
                there = on.setdefault(picture, {})
                there[ink] = max(there.get(ink, 0.0), least)
    return on


def reads(pictures):
    """Each ink's least contrast over the papers as `{ink: (ratio, picture)}`,
    and a fault for each that reads worse than it must."""
    inks, least, wrong = written(), {}, []
    boxes = {'ui_tabs': (30, 3, 630, 35), 'ui_tab_on': (2, 3, 44, 29)}
    for name, sheet in pictures.items():
        first = name.replace('_b', '').replace('_c', '')
        for kind, (_, _, box, _, _) in KINDS.items():
            if name.startswith(kind):
                boxes[name] = box
        if name.endswith('_low') or name not in boxes:
            continue
        for ink, held in inks.get(first, {}).items():
            ratio = screens.contrast(sheet, ink, *boxes[name])
            least[ink] = min(least.get(ink, (99.0, '')), (ratio, name))
            if ratio < held:
                wrong.append(f'{name}: {ink} reads at {ratio:.2f} to 1 somewhere on it, not {held}')
    return least, wrong


def draw():
    """The family's pictures by name."""
    pictures = {}
    for kind, ((wide, high), right, _, uneven, papers) in KINDS.items():
        glass = pane(wide, high, right)
        for letter, (seed, fold, stain) in zip(('', '_b', '_c'), papers):
            slip = Slip(wide, high, seed, (right, not right), uneven, fold, stain)
            for state, how in STATES.items():
                if state != '_dark_lit' or kind == 'ui_entry':
                    pictures[f'{kind}{letter}{state}'] = slip.draw(*how)
            pictures[f'{kind}{letter}_on'] = glass
    pictures |= {'ui_tabs': strip(), 'ui_tab_on': chosen(), 'ui_eyelet': eyelet()}
    return pictures


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=screens.GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    pictures = draw()
    least, wrong = reads(pictures)
    middle = pictures['ui_tab_on'].tone[:, 2:-2]
    if (middle != middle[:, :1]).any():
        wrong.append('ui_tab_on: its middle differs along its width, where it is stretched')
    for ink, (ratio, name) in sorted(least.items()):
        print(f'{ink} reads at {ratio:.2f} to 1 at the least, on {name}')
    return screens.save('ui_paper', pictures, args.out, wrong=wrong)


if __name__ == '__main__':
    sys.exit(main())
