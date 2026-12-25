"""What the screens' builders share: the toolkit's flat picture on the
direction's ramps, its black iron taking the ramp of the light it stands in;
the pane of glass the words stand on; how an ink reads; and the writing.

The five families of the game's screens (`ui_iron`, `ui_paper`, `ui_glass`,
`ui_him` and `ui_signs`, each built by the script of its name) are drawn to
`ui.md` and to the direction's screens' palette, with the shapes and fields of
the toolkit's `flat`. A texel of theirs is a px of the window and is never
scaled, so every edge is hard.

- `Sheet` is `flat.Sheet` on the direction's ramps (`RAMPS`), so nothing drawn
  on it can leave the palette. Black iron is drawn as steps of `iron`, no ramp
  of the direction's, until `Sheet.light` gives each texel the ramp of the
  light that owns it: `cabinet` by no light, `candlelit` by tallow, `glasslit`
  by the glass. A light picks a ramp and a step and never multiplies a colour.
- `pane` is the glass every screen's words stand on, in its moulding and
  under its fringe; `glass`, `moulding` and `fringe` are its parts.
- `contrast` is how an ink reads on a picture, at the worst place a word of it
  can lie.
- `seen` is a part of the Sexton from a side of its own given in his own
  frame, by the toolkit's `sdf.look`.
- `save` holds a family's pictures to its file, by name, size, colour and
  alpha, and writes them all or, when one fails, none.

It needs numpy, as `flat` and `sdf` do, and keeps to their rule: a texel's
every number is elementwise float64 arithmetic, so a picture repeats bit for
bit on any machine and numpy from 1.26. A builder imports it as it imports
`house.py` and lists it among its family's inputs. A helper two of the
builders use belongs here, and one a single builder uses stays with it.
"""
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import numpy as np  # noqa: E402

import house  # noqa: E402
from toolkit import colour, flat, ink, sdf  # noqa: E402
from toolkit.flat import disc, fall, noise, pointed, rows, texels  # noqa: E402

GAME = TOOLS.parent
IRON = 'iron'  # black iron before a light has picked its ramp
RAMPS = flat.Ramps({IRON: house.ramp('cabinet'), **house.RAMPS})
WHITE = 1_000_000_000  # white's light, a whole number, so sums of lights are exact


# ---- the picture ----


class Sheet(flat.Sheet):
    """A picture on the direction's ramps, and black iron as steps of `iron`,
    no ramp of the direction's, until `light` gives each texel its own."""

    def __init__(self, width, height):
        super().__init__(width, height, RAMPS)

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
        step = np.where(iron, self.tone - RAMPS.start[IRON], 0)
        amber, weak = warm * rough > np.maximum(green, 0.055), warm * rough < 0.26
        glass = ~amber & (green * rough > 0.055)
        amber = amber & ~(weak & (step > 4))
        self.put(iron & ~amber & ~glass, 'cabinet', step)
        self.put(iron & amber, 'candlelit', np.where(weak & (step == 4), 3, step))
        return self.put(iron & glass, 'glasslit', step)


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
    light = np.array([light_of(level) for level in RAMPS.levels.tolist()], np.int64)[sheet.tone[y0:y1, x0:x1]]
    total = np.pad(np.add.accumulate(np.add.accumulate(light, 0), 1), ((1, 0), (1, 0)))
    held = total[high:, wide:] - total[:-high, wide:] - total[high:, :-wide] + total[:-high, :-wide]
    under, own = held / (wide * high * WHITE), light_of(colour.rgba(ink)[:3]) / WHITE
    return float(((np.maximum(under, own) + 0.05) / (np.minimum(under, own) + 0.05)).min())


# ---- any side of a model ----


def seen(model, face, width, height, size, centre, right, toward):
    """`model`, a part of the Sexton turned by `face`, as `sdf.look` sees it
    from a side of its own: `centre`, `right` and `toward` in his own frame."""
    return sdf.look(model, width, height, size, face(centre), face.turn(right), face.turn(toward))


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
