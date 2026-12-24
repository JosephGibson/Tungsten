"""The Sexton as his screens show him, the `ui_him` family's builder: himself
on his plinth in four frames, and the prints his lenses read of his six parts,
all from the `sexton` family's own model (`sexton.py`), traced by the
toolkit's `sdf`, a texel a px.

- `ui_him_0` to `ui_him_3` are his idle frames at `sw`, eight texels a px of
  the world's iso view, inked in the `sexton` family's own materials and marks.
  Then each texel is lit again by its normal for where he stands (`lit`): the
  day's light taken down, the glass's green from under him, dying up his
  cloak, the candles' amber from both sides, and a green rim along his boots
  and hem. A light comes in five flat steps, so he takes a colour of his own
  under one of a few lights and nothing between two. From `HANGS` down, under
  his iron hand, no breath moves him, so all four are the first frame there
  and no lone texel of still cloth flickers.
- `ui_print_<part>` is a part of him alone, seen by a view of its own
  (`VIEWS`, `screens.seen`): steps of Print by the light and the rim, flesh and
  cloth dimmer than what is made, a dark seam where parts overlap, a bright
  edge round iron, his lenses the last step, every third row a step darker.
  `_worn` is the same print with the place that wears in Worn, a step up. The
  picture's left edge cuts the sleeve and the thigh square (`CUT`).
- `ui_print` lies under each: four corners and a scale.

Each run checks, beyond what `screens.save` holds of every picture, that his
frames lie on the `sexton` family's palette before they are lit again and leave
their outer texels clear, and that each print is centred on `MIDDLE` inside
the four corners, is cut by no edge but those two by theirs, and has a worn
place; it writes nothing when one fails.

    python3 -B tools/ui_him.py            # write the game's assets/
    python3 -B tools/ui_him.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/ui_him.json`, which `tungsten asset
build` runs, and needs numpy, as `screens.py` does. The frames and the parts
are traced side by side in a pool of four.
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
import sexton  # noqa: E402
from screens import Sheet, fall, noise, shifted, texels  # noqa: E402
from sexton import minus, plus, times  # noqa: E402
from toolkit import colour, ink, sdf  # noqa: E402

HIM, STANDS, TEXELS = (200, 416), (118, 388), 8  # his picture, his ground point in it and its texels a px of the world
PRINT, MIDDLE, CORNERS = (420, 160), (210, 78), (6, 2, 414, 154)  # a print, its middle, and the box its corners stand at
FRAMES, HANGS = 4, 312  # his frames, and the row from which none of them moves

# What he is lit by: a light's flat steps, the day's few, and each colour.
STEPS, DAYS = 5, 3
DAY, GREEN, AMBER = (0.80, 0.82, 0.86), (0.165, 0.5225, 0.264), (0.40, 0.21, 0.06)
GREEN_HAZE, AMBER_HAZE = (0.010, 0.070, 0.030), (0.045, 0.020, 0.004)
RIM = tuple(v / 255.0 for v in house.rgb('print')[5])

MADE = ('gunmetal', 'iron', 'steel', 'faceplate', 'rivet', 'lens')
BIAS = {'iron': -0.10, 'steel': 0.16, 'rivet': 0.16, 'faceplate': 0.02}
KEY = sdf.unit((-0.55, -0.62, 0.56))  # the light on a print, from the top left

# Each part's view, in his own frame at rest: texels a unit, the point in the
# picture's middle, the picture's right and the way to the eye; then how much
# brighter it is drawn, and the labels of what wears.
VIEWS = {
    'head': (17.0, (-0.2, 0.6, 38.3), (-0.90, -0.44, 0.0), (-0.44, 0.90, 0.02), 1.0, ('jaw', 'small lens')),
    'torso': (11.6, (6.0, -0.3, 38.6), (0.80, 0.60, 0.0), (0.60, -0.80, 0.10), 1.0, ('back hinge', 'back cap')),
    'arm_left': (19.0, (-7.1, 1.35, 22.9), (0.0, -0.16, 1.0), (-1.0, 0.34, 0.0), 1.0, ('elbow hinge', 'elbow cap')),
    'arm_right': (20.5, (5.6, 1.2, 23.6), (0.0, 0.10, -1.0), (1.0, 0.34, 0.0), 1.12, ('cut',)),
    'leg_left': (20.5, (-2.2, 1.35, 6.6), (0.0, 0.0, 1.0), (-1.0, 0.30, 0.0), 1.0,
                 ('ankle hinge', 'ankle cap', 'boot piston', 'boot rod')),
    'leg_right': (20.5, (2.2, 1.35, 6.6), (0.0, 0.0, -1.0), (1.0, 0.30, 0.0), 1.12, ('shin guard',)),
}
KEYS = {'torso': ('back', 'back_arm'), 'arm_left': ('iron_up', 'iron_fore'), 'arm_right': ('arm_up', 'arm_fore'),
        'leg_left': ('shin-1', 'foot-1'), 'leg_right': ('shin1', 'foot1', 'thigh1')}
CUT = ('arm_right', 'leg_right')  # the prints whose near end, a sleeve's and a thigh's, runs out of the picture at its left


# ---- himself ----


def level(strength, count=STEPS):
    """A light from 0 to 1 as one of its flat steps."""
    return np.floor(np.minimum(np.maximum(strength, 0.0), 1.0) * count + 0.5).astype(np.int64)


def facing(frame, light):
    """How far each texel faces `light`, x right, y down and z toward the
    viewer, less where it is shut in."""
    view, (x, y, z) = frame.view_normal(), sdf.unit(light)
    met = view[..., 0] * x + view[..., 1] * y + view[..., 2] * z
    return np.maximum(met, 0.0) * (0.4 + 0.6 * frame.occlusion)


def lights():
    """Every colour of his under every light he can stand in, by [colour of
    `sexton.PALETTE`, the day's step, green's, amber's, the rim's]; his ink
    is Cabinet's first step in all of them."""
    own = np.array([colour.rgba(text)[:3] for text in sexton.PALETTE], np.float64) / 255.0
    day, green, amber, rim = (np.arange(n) / (n - 1.0) for n in (DAYS, STEPS + 1, STEPS + 1, STEPS + 1))
    day, green = day[:, None, None, None, None], green[:, None, None, None]
    amber, rim = amber[:, None, None], 0.8 * rim[:, None]
    held = own[:, None, None, None, None] * (np.array(DAY) * (0.86 + 0.14 * day) + green * np.array(GREEN)
                                             + amber * np.array(AMBER))
    held = held + green * np.array(GREEN_HAZE) + amber * np.array(AMBER_HAZE)
    held = np.floor(np.minimum(held * (1.0 - 0.6 * rim) + np.array(RIM) * 0.8 * rim, 1.0) * 255.0 + 0.5).astype(np.uint8)
    held[sexton.PALETTE.index(sexton.OUTLINE)] = house.rgb('cabinet')[0]
    return held


def himself(k):
    """One frame of his breathing: (the picture, how many of its texels were
    off his palette before he was lit again)."""
    fig = sexton.Figure('sw', *sexton.POSES['idle'][k])
    frame = sdf.trace(fig.model, tuple(n // TEXELS for n in HIM), tuple(n / TEXELS for n in STANDS), texels=TEXELS)
    frame.model_point = frame.point
    frame.point = fig.texture(frame)
    image, _, glow = ink.ink(frame, sexton.MATERIALS, sexton.OUTLINE, paint=lambda f, names: sexton.paint(fig, f, names))
    lost = int(np.count_nonzero(screens.off_palette(image, sexton.PALETTE)))
    x, y = texels(*HIM)
    up, hit = np.maximum(STANDS[1] - y, 0.0), frame.hit
    day = level(up / 300.0 + (noise(x, y, 7.0, 3, 2) - 0.5) * 0.3, DAYS - 1)
    green = level(facing(frame, (0.0, 0.97, 0.24)) * (0.10 + 0.95 * fall(up / 95.0)))
    amber = level(np.maximum(facing(frame, (-0.92, 0.28, 0.26)), facing(frame, (0.95, 0.20, 0.22))) * fall(up / 260.0))
    edge = hit & ~(shifted(hit, 0, 2) & shifted(hit, 0, -2) & shifted(hit, 2, 0)) & (up < 190.0)
    rim = np.where(edge, level(fall(up / 120.0)), 0)
    table, was, lit = lights(), image[..., :3].copy(), (image[..., 3] > 0) & ~glow
    for index, text in enumerate(sexton.PALETTE):
        r, g, b, _ = colour.rgba(text)
        on = lit & (was[..., 0] == r) & (was[..., 1] == g) & (was[..., 2] == b)
        image[on, :3] = table[index, day[on], green[on], amber[on], rim[on]]
    return image, lost


# ---- the prints ----


def hand(fig, model):
    """His flesh arm for its print, of which the game's model has a forearm
    and a plain hand under a mantle: the whole sleeve and its cuff, a palm
    with four fingers and a thumb, and three old cuts on the forearm. Returns
    the parts' labels."""
    upper, fore = fig.pose.arm
    swung = sexton.about(sexton.SHOULDER, upper)
    A = fig.body.upper.after(swung)
    F = fig.body.upper.after(sexton.Rigid(fore, minus(swung(sexton.ELBOW), sexton.apply(fore, sexton.ELBOW))))
    elbow, wrist = sexton.ELBOW, sexton.WRIST
    along = sexton.unit(minus(wrist, elbow))
    out = (1.0, 0.0, 0.0)
    across = sexton.unit(sexton.cross(along, out))
    model.parts = [part for part in model.parts if part.material == 'flesh'][:1]
    labels = ['']

    def add(distance, material, group, blend, label=''):
        model.add(f'print{len(labels)}', distance, material, group=group, blend=blend)
        labels.append(label)

    def at(point, a=0.0, w=0.0, x=0.0):
        """`point` moved along the arm, across the hand and out of the palm."""
        return plus(plus(point, times(along, a)), plus(times(across, w), times(out, x)))
    add(sdf.cone(A(sexton.SHOULDER), A(elbow), 1.95, 1.55), 'habit', 'sleeve', 0.3)
    add(sdf.torus(A(elbow), minus(A(elbow), A(sexton.SHOULDER)), 1.5, 0.42), 'habit', 'sleeve', 0.3)
    palm = at(wrist, 1.35)
    add(sdf.box(F(palm), (0.42, 0.98, 1.0), 0.30, [F.turn(row) for row in (out, across, along)]), 'flesh', 'arm', 0.35)
    for n, (w, long_) in enumerate(((-0.80, 1.0), (-0.27, 1.2), (0.27, 1.15), (0.78, 0.9))):
        root = at(palm, 0.95, w)
        bend = at(root, long_, 0.0, -0.18)
        add(sdf.capsule(F(root), F(bend), 0.25), 'flesh', f'finger{n}', 0.12)
        add(sdf.capsule(F(bend), F(at(bend, long_ * 0.8, 0.0, -0.62)), 0.21), 'flesh', f'finger{n}', 0.12)
    root = at(palm, -0.3, 0.8)
    bend = at(root, 0.85, 0.75)
    add(sdf.capsule(F(root), F(bend), 0.30), 'flesh', 'arm', 0.35)
    add(sdf.capsule(F(bend), F(at(bend, 0.75, 0.15)), 0.25), 'flesh', 'arm', 0.35)
    for n in range(3):
        cut = at(elbow, 2.0 + n * 0.75, 0.0, 0.80)
        add(sdf.capsule(F(at(cut, -0.35, -0.55)), F(at(cut, 0.35, 0.62)), 0.13), 'flesh', f'cut{n}', 0.0, 'cut')
    return labels


def alone(fig, name):
    """(model, labels): a part of him by itself and what each of its pieces
    is, '' for one that neither wears nor is told apart."""
    parts, model = fig.model.parts, sdf.Model()
    if name == 'head':
        picked = [n for n, part in enumerate(parts) if part.group == 'face' or part.material in ('faceplate', 'rivet', 'lens')]
    else:
        picked = [n for n, key in enumerate(fig.keys) if key in KEYS[name]]
    model.parts = [parts[n] for n in picked]
    if name == 'arm_right':
        return model, hand(fig, model)
    labels = [fig.labels.get(n, '') for n in picked]
    if name == 'head':
        labels[-1] = 'small lens'
    if name == 'torso':  # of its two hinges, each with two caps, the one at the housing comes first
        for n in [n for n, label in enumerate(labels) if label in ('back hinge', 'back cap')][3:]:
            labels[n] = ''
    return model, labels


def features(fig, frame, names):
    """What the head's print is marked with, `{what: its texels}`, by his own
    frame at rest: the plate's jaw, under its seam, and the lids, the white
    and the pupil of his own eye, its brow and his mouth."""
    at = fig.body.upper.back(frame.point.reshape(-1, 3)).reshape(frame.point.shape)
    u, z = at[..., 0], at[..., 2]
    flesh, across, up = names == 'flesh', (u - 1.2) / 0.78, z - 38.75

    def almond(wide, high):
        return flesh & (across * across / (wide * wide) + up * up / (high * high) < 1.0)
    brow = flesh & (np.abs(across) < 1.1) & (np.abs(up - 0.86 + 0.2 * across * across) < 0.12)
    lips = flesh & (np.abs(z - 35.85) < 0.08) & (np.abs(u) < 0.95)
    return {'jaw': (names == 'faceplate') & (z < 37.25), 'dark': almond(1.0, 0.36) | brow | lips,
            'white': almond(0.8, 0.22) & ~almond(0.3, 0.3)}


def pictured(name):
    """A part's print, the same with its worn place lit amber, and the edges
    of the picture that cut it."""
    fig = sexton.Figure('s', *sexton.POSES['idle'][0])
    *view, bright, wears = VIEWS[name]
    model, labels = alone(fig, name)
    frame = screens.seen(model, fig.face, *PRINT, *view)
    hit, part, depth, normal = frame.hit, frame.part, frame.depth, frame.normal
    names, label = (np.array([*held, ''], dtype=object)[part] for held in (frame.materials, labels))
    if name == 'head':
        for what, mask in features(fig, frame, names).items():
            label = np.where(mask, what, label)
    made = np.isin(names, MADE)
    met = (normal[..., 0] * KEY[0] + normal[..., 1] * KEY[1] + normal[..., 2] * KEY[2] + 0.2) / 1.2
    turned = 1.0 - np.minimum(np.maximum(normal[..., 2], 0.0), 1.0)
    value = (0.13 + 0.56 * np.minimum(np.maximum(met, 0.0), 1.0) + 0.36 * turned * turned) * (0.45 + 0.55 * frame.occlusion)
    for material, by in BIAS.items():
        value = value + by * (names == material)
    value = np.where(made, value, value * 0.62) * bright
    step = np.minimum(np.maximum(np.floor(value * 9.3).astype(np.int64), 1), np.where(made, 7, 4))
    seam, edge = np.zeros(hit.shape, bool), np.zeros(hit.shape, bool)
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        other, far = sexton.neighbour(part, dy, dx, -1), sexton.neighbour(depth, dy, dx, np.inf)
        seam |= hit & (other >= 0) & (far < depth - np.where(other != part, 0.10, 0.50))
        edge |= hit & (other < 0)
    down, across = np.nonzero(hit)
    at = (MIDDLE[0] - int(across.min() + across.max() + 1) // 2, MIDDLE[1] - int(down.min() + down.max() + 1) // 2)
    step = np.where(step > 1, screens.rows(step, texels(*PRINT)[1] + at[1]), step)
    for mask, to in ((label == 'dark', 0), (label == 'white', 4), (names == 'lens', 8), (edge, np.where(made, 7, 5)), (seam, 0)):
        step = np.where(mask, to, step)
    whole, worn = (Sheet(*PRINT).put(hit, 'print', step, at) for _ in range(2))
    edges = {'top': hit[0], 'foot': hit[-1], 'left': hit[:, 0], 'right': hit[:, -1]}
    return whole, worn.put(hit & np.isin(label, wears), 'worn', step + 1, at), [side for side, line in edges.items() if line.any()]


def under():
    """What a print lies over: four corners and a scale of short ticks."""
    sheet, (x0, y0, x1, y1) = Sheet(*PRINT), CORNERS
    for x in (x0, x1 - 14):
        sheet.rect(x, y0, x + 14, y0 + 1, 'print', 6).rect(x, y1 - 1, x + 14, y1, 'print', 6)
    for y in (y0, y1 - 14):
        sheet.rect(x0, y, x0 + 1, y + 14, 'print', 6).rect(x1 - 1, y, x1, y + 14, 'print', 6)
    for x in range(14, 407, 13):
        sheet.rect(x, y1 + 1, x + 1, y1 + 6, 'print', 6)
    return sheet


def one(job):
    """One of the family's traces, as `draw_all` asks for it."""
    return himself(job) if isinstance(job, int) else pictured(job)


def draw():
    """(pictures by name, what is wrong with them)."""
    jobs = [*range(FRAMES), *VIEWS]
    pictures, wrong = {'ui_print': under()}, []
    for job, (first, second, *cut) in zip(jobs, sdf.draw_all(one, jobs)):
        if isinstance(job, int):
            name = f'ui_him_{job}'
            first[HANGS:] = pictures.get('ui_him_0', first)[HANGS:]
            pictures[name] = first
            if second:
                wrong.append(f'{name}: {second} texels off the `sexton` family\'s palette before he is lit again')
            if not ink.clear_border(first, 1):
                wrong.append(f'{name}: it reaches the edge of its picture')
            continue
        name = f'ui_print_{job}'
        pictures |= {name: first, f'{name}_worn': second}
        rows_, columns = np.nonzero(first.tone != screens.CLEAR)
        box = [int(v) for v in (columns.min(), rows_.min(), columns.max() + 1, rows_.max() + 1)]
        off = [abs(box[n] + box[n + 2] - 2 * MIDDLE[n]) for n in (0, 1)]
        if max(off) > 1 or box[0] <= CORNERS[0] or box[1] <= CORNERS[1] or box[2] >= CORNERS[2] or box[3] >= CORNERS[3]:
            wrong.append(f'{name}: it fills {box}, not centred on {MIDDLE} or not inside its corners')
        if cut != [['left'] if job in CUT else []]:
            wrong.append(f'{name}: its picture cuts it at {cut[0]}, not where `CUT` has it')
        if (first.tone == second.tone).all():
            wrong.append(f'{name}: nothing of it is worn')
    return pictures, wrong


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=screens.GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    pictures, wrong = draw()
    own = [*house.GLOW['cyan'], *(colour.text(c) for c in sorted({tuple(c) for c in lights().reshape(-1, 3).tolist()}))]
    return screens.save('ui_him', pictures, args.out, painted={f'ui_him_{k}': own for k in range(FRAMES)}, wrong=wrong)


if __name__ == '__main__':
    sys.exit(main())
