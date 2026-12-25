"""The small things of green glass and brass on the game's screens, the
`ui_glass` family's builder, a texel a px: a question's pane, the tile of the
hour, a mark's tile in four grades, a skill's window in three states and the
two lights that stand in one, a bead of health, the corners round what the
keys stand on, the brass marks, and the pointer.

The pane is a glass of its own in the pages' moulding and under their fringe
(`screens.moulding`, `screens.fringe`). It is stretched down by its words, the
hour's tile both ways and the corners both ways, so between their slices each
is the same along what is stretched. A window's light is drawn whole, and the
game shows as much of it as the fuel is high: so it is even from foot to head,
but for its dark rows, and leaves the bead at the window's point clear.

Each run checks, beyond what `screens.save` holds of every picture, that what
stretches is plain where it does; that a light lies in its window and between
the rows the game cuts it at; that the pointer's tip is at its spot in
`tungsten.json`; and that every ink the theme writes on the hour's tile and
on the pane reads there at 4.5 to 1 or better over the mean light of any
40 x 20 px. It prints the least of each ink and writes nothing when one fails.
The theme is an input of the family's for that alone.

    python3 -B tools/ui_glass.py            # write the game's assets/
    python3 -B tools/ui_glass.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/ui_glass.json`, which `tungsten asset
build` runs, and needs numpy, as `screens.py` does.
"""
import argparse
import json
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import numpy as np  # noqa: E402

import screens  # noqa: E402
from screens import Sheet  # noqa: E402
from toolkit.flat import (CLEAR, disc, ellipse, fall, noise, pointed, polygon, rows, steps, stroke,  # noqa: E402
                          texels)

THEME = screens.GAME / 'assets' / 'ui' / 'themes' / 'sexton.json'
PANE, TILE, WINDOW = (455, 132), 46, (62, 74)
SLICES = {'ui_pane': (40, 46, 40, 34), 'ui_tile': (9, 9, 9, 9), 'ui_focus': (16, 16, 16, 16)}  # left, top, right, foot
LIGHT = (3, 71)  # the rows a window's light lies between, as the game's `windows.rs` cuts it
TIP = (2, 2)  # the pointer's spot in `tungsten.json`


# ---- panes ----


def question():
    """The pane a question is asked on: near black, its light along its lips
    and one step down its sides, under a fringe, in the pages' moulding."""
    wide, high = PANE
    x0, y0, x1, y1 = 10, 10, wide - 10, high - 10
    x, y = texels(x1 - x0, y1 - y0)
    _, top, _, foot = SLICES['ui_pane']
    side, end = np.minimum(x, x1 - x0 - x), np.minimum(y, y1 - y0 - y)
    end = np.where((y > top - y0) & (y < high - foot - y0), 1000.0, end)
    step = np.floor(2.0 + 3.6 * fall(side / 11.0) + 0.8 * fall(side / 40.0) + 2.8 * fall(end / 7.0)).astype(np.int64)
    sheet = Sheet(wide, high).put(np.ones(x.shape, bool), 'glass', step, (x0, y0))
    screens.moulding(sheet, x0, y0, x1, y1)
    screens.fringe(sheet, x0, y0, x1, 17, 29)
    for at, left in ((x0 + 3, x0 + 3), (x1 - 4, x1 - 17)):
        sheet.rect(left, y1 - 4, left + 14, y1 - 3, 'print', 5).rect(at, y1 - 17, at + 1, y1 - 3, 'print', 5)
    return sheet


def edged(sheet):
    """The sheet's picture in a dark line, a texel wide, drawn round it."""
    drawn = np.pad(sheet.tone != CLEAR, 1)
    beside = drawn[:-2, 1:-1] | drawn[2:, 1:-1] | drawn[1:-1, :-2] | drawn[1:-1, 2:]
    return sheet.put(beside & ~drawn[1:-1, 1:-1], 'cabinet', 0)


def tile(ramp, step, line, corner, dark):
    """A tile of glass: `step` of `ramp`, a step lighter along its lip, in a
    hairline with brighter corners; `dark` has every third row a step down,
    as nothing that stretches may."""
    x, y = texels(TILE, TILE)
    held = step + (np.minimum(np.minimum(x, TILE - x), np.minimum(y, TILE - y)) < 7.0)
    sheet = Sheet(TILE, TILE).put(np.ones(x.shape, bool), ramp, rows(held, y) if dark else held)
    sheet.frame(0, 0, TILE, TILE, 'glasslit', 0).frame(1, 1, TILE - 1, TILE - 1, *line)
    for across in (1, TILE - 9):
        for down in (1, TILE - 2):
            sheet.rect(across, down, across + 8, down + 1, *corner).rect(down, across, down + 1, across + 8, *corner)
    return sheet


# ---- a skill's window ----


def lancet(inset, head=24.0):
    """Which texels lie `inset` in from a window's outline: a pointed head on
    a square foot."""
    wide, high = WINDOW
    x, y = texels(wide, high)
    off, half = np.abs(x - wide / 2.0), wide / 2.0 - inset
    return (off < half) & (y > pointed(off / half) * head + inset * 1.25) & (y < high - inset)


def point(r):
    """The bead at a window's point, a stud `r` texels from corner to middle."""
    x, y = texels(*WINDOW)
    return np.abs(x - WINDOW[0] / 2.0) + np.abs(y - 4.5) < r


def window(line, bead, notch):
    """A skill's window in thin leading: dark glass, a bead of brass at its
    point and a notch at each side of its foot."""
    wide, high = WINDOW
    x, y = texels(wide, high)
    top = pointed(np.abs(x - wide / 2.0) / (wide / 2.0)) * 24.0
    near = np.minimum(np.minimum(x, wide - x), np.minimum(y - top, high - y))
    body = rows(1 + steps(0.24 + 0.62 * fall((near - 2.5) / 6.0), 5), y)
    sheet = Sheet(wide, high).put(lancet(0.0), 'glasslit', 0).put(lancet(1.0), *line).put(lancet(2.0), 'glasslit', body)
    for at, left in ((1, 1), (wide - 2, wide - 10)):
        sheet.rect(left, high - 2, left + 9, high - 1, *notch).rect(at, high - 11, at + 1, high - 1, *notch)
    return sheet.put(point(4.6), 'cabinet', 0).put(point(3.6), *bead)


def light(ramp, step):
    """The light that fills a window, whole but for the bead at its point:
    `step` of `ramp`, one up down its middle and one down at its sides, their
    borders uneven, and in dark rows."""
    wide, high = WINDOW
    x, y = texels(wide, high)
    off = np.abs(x - wide / 2.0) + (noise(x, y, 13.0, 5, 2) - 0.5) * 16.0
    held = lancet(2.0) & ~point(5.6) & (y > LIGHT[0]) & (y < LIGHT[1])
    return Sheet(wide, high).put(held, ramp, rows(step + (off < 19.0) - (off > 28.0), y))


# ---- brass ----


def bead(glass, bezel, glint=None):
    """A cabochon in a bezel of brass, 26 x 18: `glass` its tones from its
    rim in, the third a gleam over its brow, or two of an empty socket."""
    sheet = Sheet(26, 18)

    def oval(rx, ry, tone, up=0.0):
        sheet.shape(ellipse(13.0 - up, 9.0 - up, rx, ry), *tone)
    oval(11.2, 7.2, ('brass', bezel[0]))
    oval(10.8, 6.5, ('brass', bezel[1]), 0.4)
    oval(8.9, 5.1, ('cabinet', 0))
    oval(8.2, 4.4, glass[0])
    oval(7.2, 3.5, glass[1], 0.3)
    if glint:
        oval(4.6, 1.5, glass[2], 1.4)
        sheet.rect(9, 6, 11, 7, *glint)
    return edged(sheet)


def corners():
    """What the keys stand in: four brackets of brass, brightest where they
    turn and dying along their arms, and nothing between them."""
    size, reach = 48, 15
    sheet = Sheet(size, size)
    for n in range(reach):
        outer, inner = 4 - (n > 8) - (n > 11), 2 - (n > 8)
        for at in (n, size - 1 - n):
            for edge, lip in ((0, 1), (size - 1, size - 2)):
                sheet.rect(at, edge, at + 1, edge + 1, 'brass', outer).rect(edge, at, edge + 1, at + 1, 'brass', outer)
                if 1 < n < reach - 1:
                    sheet.rect(at, lip, at + 1, lip + 1, 'brass', inner).rect(lip, at, lip + 1, at + 1, 'brass', inner)
    for x in (0, size - 3):
        for y in (0, size - 3):
            sheet.rect(x, y, x + 3, y + 3, 'brass', 5)
    return sheet


def diamond(ramp, tones):
    """A stud cut in four faces, each by how it meets the light: `tones` are
    the top left's, the top right's, the foot's left and its right."""
    x, y = texels(13, 13)
    head, foot = (np.where(x < 7.0, *pair) for pair in (tones[:2], tones[2:]))
    return edged(Sheet(13, 13).put(np.abs(x - 6.5) + np.abs(y - 6.5) < 5.6, ramp, np.where(y < 7.0, head, foot)))


def chevron(turn):
    """A chevron of brass, its point up, left or right, lit along the edge
    that points."""
    x, y = texels(13, 13)
    if turn != 'up':
        x, y = y, x if turn == 'left' else 13.0 - x
    off = np.abs(x - 6.5)
    deep = y - 1.0 - off
    return edged(Sheet(13, 13).put((off < 5.6) & (deep > 0.0) & (deep < 5.0), 'brass', np.where(deep < 3.0, 4, 2)))


def boss(r, green=False):
    """A round head of brass: the joint of the tracery, or the pin that holds
    a cord, which has a green glint when its part is the one chosen."""
    m = 6.5
    sheet = Sheet(13, 13).shape(disc(m, m, r), 'brass', 2)
    sheet.shape(disc(m - 0.4, m - 0.5, r - 0.7), 'brass', 3).shape(disc(m - 0.9, m - 1.0, r - 1.8), 'brass', 4)
    if green:
        sheet.shape(disc(m - 1.0, m - 1.1, 1.6), 'print', 7).rect(5, 4, 6, 5, 'print', 8)
    else:
        sheet.rect(4, 4, 6, 5, 'brass', 5).rect(4, 5, 5, 6, 'brass', 5)
    return edged(sheet)


def pointer():
    """A lancet's blade over a diamond, one leaf bone and one brass, in a dark
    line, its tip at `TIP`."""
    sheet = Sheet(30, 36)
    sheet.shape(polygon((2.0, 2.0), (3.2, 23.5), (8.6, 18.6)), 'tallow', 6)
    sheet.shape(polygon((2.0, 2.0), (8.6, 18.6), (18.6, 17.2)), 'brass', 4)
    sheet.shape(polygon((5.5, 11.5), (8.6, 18.6), (13.4, 18.0)), 'brass', 3)
    sheet.shape(stroke([(9.0, 18.5), (12.6, 26.6)], 3.0), 'brass', 3).shape(stroke([(8.6, 18.5), (12.2, 26.6)], 1.1), 'brass', 5)
    sheet.shape(polygon((12.8, 24.4), (15.8, 28.2), (13.4, 32.0), (10.2, 28.4)), 'brass', 4)
    sheet.shape(polygon((12.8, 24.4), (12.9, 28.2), (10.2, 28.4)), 'brass', 5)
    return edged(sheet.rect(2, 2, 3, 4, 'tallow', 6))


# ---- what is held ----


def inks(*styles):
    """The inks of the theme's text `styles`, each as `#rrggbb`."""
    theme = json.loads(THEME.read_text(encoding='utf-8'))
    named = theme['tokens']['colors']
    return sorted({named.get(ink, ink) for ink in (theme['text_styles'][style]['color'] for style in styles)})


def faults(pictures):
    """What is wrong with the pictures, and each ink's least contrast on the
    glass its words are on as `{(picture, ink): ratio}`."""
    wrong, least = [], {}
    for name, (left, top, right, foot) in SLICES.items():
        sheet = pictures[name]
        across, down = sheet.tone[:, left:sheet.width - right], sheet.tone[top:sheet.height - foot]
        if (down != down[:1]).any() or name != 'ui_pane' and (across != across[:, :1]).any():
            wrong.append(f'{name}: its middle differs along what is stretched')
    for name in ('ui_light_fuel', 'ui_light_corruption'):
        held = pictures[name].tone != CLEAR
        if held[:LIGHT[0]].any() or held[LIGHT[1]:].any() or not held[LIGHT[1] - 1].any():
            wrong.append(f'{name}: not between rows {LIGHT[0]} and {LIGHT[1]}, where the game cuts it')
        if (held & ~pictures['ui_skill'].on('glasslit')).any():
            wrong.append(f'{name}: some of it lies outside its window')
    x, y = TIP
    drawn = pictures['ui_pointer'].on('tallow', 'brass')
    if not drawn[y, x] or drawn[:y].any() or drawn[:, :x].any():
        wrong.append(f'ui_pointer: its tip is not at ({x}, {y})')
    for name, box, styles in (('ui_tile', (9, 9, 37, 37), ('hour_day', 'clock', 'notice', 'tooltip')),
                              ('ui_pane', (30, 36, 425, 112), ('question', 'count', 'deed'))):
        for ink in inks(*styles):
            ratio = least[name, ink] = screens.contrast(pictures[name], ink, *box, wide=min(40, box[2] - box[0]))
            if ratio < 4.5:
                wrong.append(f'{name}: {ink} reads at {ratio:.2f} to 1 somewhere on it, not 4.5')
    return wrong, least


def draw():
    """The family's pictures by name."""
    brass, green, red = ('brass', 4), ('print', 6), ('red', 5)
    pictures = {
        'ui_pane': question(), 'ui_tile': tile('glasslit', 1, ('print', 3), ('print', 5), False),
        'ui_mark_noted': tile('glasslit', 2, ('print', 3), ('print', 5), True),
        'ui_mark_mind': tile('picked', 1, ('picked', 6), ('print', 8), True),
        'ui_mark_failing': tile('worn', 1, ('worn', 4), ('worn', 7), True),
        'ui_mark_once': tile('red', 1, ('red', 4), ('red', 7), True),
        'ui_skill': window(('glass', 8), ('brass', 3), green), 'ui_skill_lit': window(brass, ('brass', 5), brass),
        'ui_skill_no': window(red, ('red', 6), red),
        'ui_light_fuel': light('picked', 4), 'ui_light_corruption': light('print', 6),
        'ui_bead': bead((('picked', 4), ('print', 6), ('print', 7)), (2, 4), ('print', 8)),
        'ui_bead_low': bead((('red', 3), ('red', 5), ('red', 6)), (2, 4), ('red', 7)),
        'ui_bead_off': bead((('glasslit', 0), ('glasslit', 1)), (1, 2)),
        'ui_focus': corners(), 'ui_diamond': diamond('brass', (5, 4, 3, 1)), 'ui_diamond_red': diamond('red', (6, 5, 4, 2)),
        'ui_chevron': chevron('up'), 'ui_chevron_left': chevron('left'), 'ui_chevron_right': chevron('right'),
        'ui_joint': boss(4.4), 'ui_pin': boss(5.2), 'ui_pin_lit': boss(5.2, True),
        'ui_pointer': pointer(), 'ui_pointer_none': Sheet(1, 1),
    }
    return pictures


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=screens.GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    pictures = draw()
    wrong, least = faults(pictures)
    for (name, ink), ratio in sorted(least.items()):
        print(f'{ink} reads at {ratio:.2f} to 1 at the least on {name}')
    return screens.save('ui_glass', pictures, args.out, wrong=wrong)


if __name__ == '__main__':
    sys.exit(main())
