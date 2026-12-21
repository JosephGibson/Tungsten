"""The prayer-lamp, the `lamp` family's builder: one signed-distance model
traced by the toolkit's `sdf` at three texels a px under the iso view and
shaded and inked by `ink` in treatment D, one sprite, `lamp.png`, 32 x 72 px,
96 x 216 texels, with its ground point, the middle of its foot, at (16, 66)
px, (48, 198) texels, and its normal map baked beside it as `lamp_n.png`.

The model is the mockup's lamp ported: lengths in model units, a unit a px
of rise and √1.5 of them a px of ground, its ground point at the origin.
From the ground up: a stepped foot of two squared stones; a slender iron
post, flared at its root, 2.1 units thick, so it stands eight texels wide;
on it a reliquary knuckle, a bone the size of a fist with a knob, in two
brass bands; under the head an iron drip pan with a rolled rim, and a run of
tallow down the post from it ending in a bead; at the head a globe of thick
glass held by four brass fingers that rise from the pan's rim, swell round
the glass and close over it like a hand, a knuckle in each; and a brass
finial 60 px over the ground. Soot films the glass's crown, the brass
tarnishes in patches, verdigris sits under the fingers' roots and the lower
band, and the shade lies on the ground round the foot.

The globe does not glow: the sprite has no emissive mask, and its glass is
gaze's steps, its face the third and the fourth, its shaded edge round its
right and lower side the second with the light gathered inside that edge
the fourth, a glint of the fifth a few texels wide and the soot over its
crown the first. Its normals
lean toward the viewer and down the frame in the map (`LEAN`, `DOWN`), so
the lamp's own light from its foot and a neighbour's light its painted face
evenly and the drawing keeps under one lamp and two. The stone foot and the
post's lowest 10 px keep to soot's first four steps, since they stand where
the lamp's light is strongest.

Every number is elementwise float64 arithmetic on arrays and Python
scalars, the fingers' points `math`'s sines and cosines of Python floats,
so a build draws the same bits on any machine and numpy from 1.26. Before
it writes it checks that each image is 96 x 216; that no texel is drawn
within two of its border; that every drawn texel is an opaque colour of the
family's palette or the shade; that the globe is gaze's steps alone, but
for ink where a finger stands before it, and gaze is drawn nowhere else;
that most of the globe's clear glass is its face, its shaded edge is drawn
and its glint is 2 to 12 texels, at most four across and four down; that
brass's top step lies in glints of at most six texels and verdigris covers
at most a tenth of the brass; that the foot and the post's lowest 10 px
keep to soot's first four steps; that the finial's top stands 60 px over
the ground point within a px and the foot is centred on the ground point's
column; and that the post stands at least six texels wide from its flare to
the pan. It writes nothing when one fails.

    python3 -B tools/lamp.py            # write the game's assets/
    python3 -B tools/lamp.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/lamp.json`, which `tungsten asset
build` runs, and needs numpy, as `sdf` and `ink` do.
"""
import argparse
import math
import pathlib
import sys
import zlib

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import numpy as np  # noqa: E402

import house  # noqa: E402
from toolkit import colour, ink, sdf  # noqa: E402

GAME = TOOLS.parent
TEXELS = 3
SIZE = (32, 72)  # px
ANCHOR = (16, 66)  # px: the ground point, the middle of the foot
TALL = 60.0  # px from the ground to the finial's top
G = sdf.GROUND  # model units a px of ground

# ---- colours ----

SOOT, BRASS, VERDIGRIS, BONE, GAZE = (house.ramp(name) for name in ('soot', 'brass', 'verdigris', 'bone', 'gaze'))
PALETTE = house.palette('soot', 'brass', 'verdigris', 'bone', 'gaze', 'shade')
OUTLINE = SOOT[0]
SHADE = colour.rgba(house.SHADE)

# Each material: its ramp; the place on it of its darkest and its lightest
# lit level, in steps and their fractions; the steps it is held between;
# its grain, the grain's scale and its gloss. `ink` maps a level onto the
# held steps, so `places` moves each texel to its place on the look's.
LOOKS = {
    'stone': (SOOT, 0.6, 3.4, (1, 3), 0.1, 1.2, 0.0),
    'iron': (SOOT, 0.6, 4.4, (1, 4), 0.04, 1.0, 0.4),
    'brass': (BRASS, 1.2, 4.3, (1, 5), 0.05, 1.0, 0.9),
    'bone': (BONE, 0.8, 3.2, (1, 3), 0.06, 1.6, 0.0),
    'glass': (GAZE, 1.0, 4.0, (1, 3), 0.03, 0.8, 0.0),
    'tallow': (BONE, 2.0, 3.8, (2, 4), 0.04, 1.0, 0.0),
}
# The builder's marks: one step each, painted over a material.
MARKS = {'verdigris': (VERDIGRIS, 1), 'film': (GAZE, 0), 'glint': (GAZE, 4)}
LOW_TOP = 3  # the foot's and the low post's highest step: soot's fourth

MATERIALS ={name: ink.Material(ramp, held[0], held[1], grain=grain, scale=scale, gloss=gloss)
             for name, (ramp, lo, hi, held, grain, scale, gloss) in LOOKS.items()}
MATERIALS.update({name: ink.Material(ramp, step, step) for name, (ramp, step) in MARKS.items()})

# ---- the model ----


def at(z, x=0.0, y=0.0):
    """The model point over ground px (x, y) at z px of rise."""
    return sdf.ground(x, y, z)


FOOT = ((1.2, 4.4, 1.2, 0.35), (3.3, 3.2, 1.0, 0.3))  # each stone: its middle's height, half side (ground px), half height, rounding
FOOT_TOP = 4.3
LOW = FOOT_TOP + 10.0  # the post's lowest 10 px end here
POST_R = 1.05
POST_TOP = 42.7
KNUCKLE = 21.0
BANDS = ((18.6, 1.45), (23.6, 1.3))  # each brass band's height and ring
PAN = (42.1, 43.1, 3.3)  # the drip pan's foot, its top and its radius
GLOBE = (49.9, 4.05)  # the glass's middle's height and its radius
FINGER = (43.3, 14.4, 0.36)  # a finger's root's height, its rise and its thickness
FINIAL = (57.1, 59.9, 0.8, 0.12)  # its foot, its tip, their radii


def finger_points(k):
    """Finger `k`'s eight points from its root on the pan's rim up round
    the glass to the apex: it swells out to clear the globe's girth and
    closes over its crown."""
    a = math.pi / 4 + k * math.pi / 2
    points = []
    for i in range(8):
        s = i / 7
        z = FINGER[0] + s * FINGER[1]
        r = (4.15 + math.sin(math.pi * min(s * 1.08, 1.0)) - 3.9 * max(s - 0.72, 0.0) / 0.28
             - 0.75 * max(0.25 - s, 0.0) / 0.25)
        r = max(r, 0.15)
        points.append((math.cos(a) * r, math.sin(a) * r, z))
    return points


def lamp():
    """The lamp's model."""
    m = sdf.Model()
    for i, (z, half, tall, round_) in enumerate(FOOT):
        m.add(f'stone{i}', sdf.box(at(z), (half * G, half * G, tall), round_), 'stone')
    m.add('flare', sdf.cone(at(FOOT_TOP), at(9.5), 1.9, 1.15), 'iron', group='post', blend=0.4)
    m.add('post', sdf.cylinder(at(FOOT_TOP), at(POST_TOP), POST_R), 'iron', group='post', blend=0.4)
    m.add('knuckle', sdf.ellipsoid(at(KNUCKLE), (1.95, 1.85, 2.4)), 'bone', group='knuckle', blend=0.5)
    m.add('knob', sdf.sphere(at(KNUCKLE + 1.3, 0.6, 0.5), 1.3), 'bone', group='knuckle', blend=0.5)
    for i, (z, ring) in enumerate(BANDS):
        m.add(f'band{i}', sdf.torus(at(z), (0.0, 0.0, 1.0), ring, 0.4), 'brass')
    m.add('pan', sdf.cylinder(at(PAN[0]), at(PAN[1]), PAN[2], 0.3), 'iron')
    m.add('rim', sdf.torus(at(PAN[1]), (0.0, 0.0, 1.0), PAN[2] - 0.1, 0.32), 'iron')
    m.add('drip', sdf.capsule(at(PAN[0] - 0.2, 0.92, 0.4), at(PAN[0] - 7.1, 0.96, 0.44), 0.3), 'tallow')
    m.add('bead', sdf.sphere(at(PAN[0] - 7.3, 0.96, 0.44), 0.45), 'tallow')
    m.add('globe', sdf.sphere(at(GLOBE[0]), GLOBE[1]), 'glass')
    for k in range(4):
        points = finger_points(k)
        for i, (p0, p1) in enumerate(zip(points, points[1:])):
            m.add(f'finger{k}_{i}', sdf.capsule(p0, p1, FINGER[2]), 'brass', group='cage')
        m.add(f'joint{k}', sdf.sphere(points[3], 0.5), 'brass', group='cage', blend=0.25)
    m.add('finial', sdf.cone(at(FINIAL[0]), at(FINIAL[1]), FINIAL[2], FINIAL[3]), 'brass')
    return m


# ---- drawing ----


def places(frame, names):
    """Each texel's place on its ramp as its look gives it, and the place
    `ink` gives it by its material's whole steps, the same way: their
    difference is the shift `ink` takes."""
    want = np.zeros((frame.height, frame.width))
    base = np.zeros((frame.height, frame.width))
    level = ink.lit(frame)
    view = frame.view_normal()
    light = frame.light
    for name in sorted(set(names[frame.hit].tolist())):
        if name not in LOOKS:
            continue
        ramp, lo, hi, (floor, top), grain, scale, gloss = LOOKS[name]
        on = frame.hit & (names == name)
        g = 0.0
        if grain:
            g = (ink.fbm(frame.point[on], 0.9 * scale, zlib.crc32(name.encode('utf-8'))) - 0.5) * (grain * 2.0)
        value = sdf.clamp(level[on] + g)
        if gloss:
            seen = view[on]
            facing = seen[:, 0] * light[0] + seen[:, 1] * light[1] + seen[:, 2] * light[2]
            r = sdf.clamp(2.0 * facing * seen[:, 2] - light[2])
            r2 = r * r
            r8 = r2 * r2 * r2 * r2
            value = sdf.clamp(value + gloss * (r8 * r8 * r8) * frame.shadow[on], 0.0, 1.15)
        want[on] = lo + value * (hi - lo)
        base[on] = floor + value * (top - floor)
    return want, base


RIM =0.86  # the globe's shaded edge from here out, a share of its radius on the screen
GATHER = (0.28, 0.9)  # where the light gathers inside it: outside a circle this far toward the light, this large
GLINT = 0.965  # the glint where the light's reflection meets the viewer this nearly
FILM = 0.88  # the soot film over the crown from this rise, a share of the radius
TARNISH = 0.8  # how far the brass's tarnish darkens it in patches, steps


def paint(frame, names):
    """The builder's marks over `ink`'s levels: the foot and the post's
    lowest 10 px held to soot's first four steps; on the globe its shaded
    edge round its right and lower side, the light through thick glass
    gathered inside that edge, its glint and the soot film over its crown,
    ragged; the brass's tarnish in patches and verdigris under the fingers'
    roots and the lower band."""
    hit = frame.hit
    q = frame.point
    z = q[..., 2]
    want, base = places(frame, names)
    painted = np.full(names.shape, '', dtype=object)
    low = hit & (((names == 'iron') & (z < LOW)) | (names == 'stone'))
    want[low] = np.minimum(want[low], LOW_TOP + 0.45)
    glass = hit & (names == 'glass')
    if glass.any():
        g = q[glass]
        v = frame.view_normal()[glass]
        light = frame.light
        rho = np.sqrt(v[:, 0] * v[:, 0] + v[:, 1] * v[:, 1])
        away = (v[:, 0] + v[:, 1]) / (math.sqrt(2.0) * np.maximum(rho, 1e-9))
        place = want[glass]
        ox, oy = v[:, 0] + GATHER[0], v[:, 1] + GATHER[0]
        gather = (ox * ox + oy * oy > GATHER[1] * GATHER[1]) & (away > 0.0)
        place = np.where(gather, 3.0, place)
        place = np.where((rho > RIM) & (away > -0.3), 1.0, place)
        want[glass] = place
        facing = v[:, 0] * light[0] + v[:, 1] * light[1] + v[:, 2] * light[2]
        reflect = 2.0 * facing * v[:, 2] - light[2]
        rise = (g[:, 2] - GLOBE[0]) / GLOBE[1]
        rag = 0.08 * (ink.fbm(g, 1.1, 71) - 0.5) * 2.0
        marks = np.full(len(g), '', dtype=object)
        film = rise > FILM + rag
        marks[film] = 'film'
        marks[~film & (reflect > GLINT) & (frame.shadow[glass] > 0.5)] = 'glint'
        painted[glass] = marks
    brass = hit & (names == 'brass')
    if brass.any():
        b = q[brass]
        bz = b[:, 2]
        want[brass] -= TARNISH * sdf.clamp((ink.fbm(b, 0.6, 19) - 0.4) * 3.0)
        near = (np.abs(bz - (FINGER[0] + 0.4)) < 1.3) | (np.abs(bz - BANDS[0][0]) < 0.6)
        green = np.full(len(b), '', dtype=object)
        green[near & (ink.fbm(b, 1.5, 11) > 0.6)] = 'verdigris'
        painted[brass] = green
    return want - base, painted


# The glass's normals in the map: `LEAN` of the globe's curve kept, the rest
# toward the viewer and `DOWN` down the frame, toward the foot.
LEAN = 0.35
DOWN = 0.3


def lean(frame, normal):
    """`normal` with the glass's normals leaned toward the viewer and down,
    so the light from the lamp's foot and a neighbour's falls evenly on its
    painted face."""
    names = np.array(list(frame.materials) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.materials))]
    glass = frame.hit & (names == 'glass')
    v = frame.view_normal()[glass]
    x = v[:, 0] * LEAN
    y = v[:, 1] * LEAN + DOWN * (1.0 - LEAN)
    z = v[:, 2] * LEAN + (1.0 - LEAN)
    size = np.sqrt(x * x + y * y + z * z)
    leaned = np.stack([x / size, y / size, z / size], -1)
    out = normal.copy()
    out[glass, :3] = np.minimum(np.maximum(np.floor((leaned + 1.0) * 127.5 + 0.5), 0.0), 255.0).astype(np.uint8)
    return out


SHADE_REACH = 5.0  # ground px each way from the ground point: the foot's 4.4 and a little round it


def shade_under(image):
    """The shade on the ground under it, where nothing of it is drawn: the
    foot's footprint and a little round it."""
    height, width = image.shape[:2]
    rows, columns = np.mgrid[0:height, 0:width]
    sx = (columns + 0.5) / TEXELS - ANCHOR[0]
    sy = (rows + 0.5) / TEXELS - ANCHOR[1]
    gx, gy = sy + sx / 2.0, sy - sx / 2.0
    under = (np.abs(gx) < SHADE_REACH) & (np.abs(gy) < SHADE_REACH) & (image[..., 3] == 0)
    out = image.copy()
    out[under] = SHADE
    return out


def draw():
    """The lamp traced and drawn: (image, normal map, frame, material names)."""
    frame = sdf.trace(lamp(), SIZE, ANCHOR, texels=TEXELS)
    image, normal, _ = ink.ink(frame, MATERIALS, OUTLINE, paint=paint)
    names = np.array(list(frame.materials) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.materials))]
    return shade_under(image), lean(frame, normal), frame, names


# ---- checks ----


def shifted(a, dy, dx, fill):
    """`a` read at each texel's neighbour (dy, dx) away, `fill` past the edge."""
    height, width = a.shape[:2]
    out = np.full_like(a, fill)
    out[max(0, -dy):min(height, height - dy), max(0, -dx):min(width, width - dx)] = \
        a[max(0, dy):min(height, height + dy), max(0, dx):min(width, width + dx)]
    return out


def holds(image, colours):
    """Where `image` is one of `colours`, opaque."""
    on = np.zeros(image.shape[:2], bool)
    for c in colours:
        r, g, b, a = colour.rgba(c)
        on |= (image[..., 0] == r) & (image[..., 1] == g) & (image[..., 2] == b) & (image[..., 3] == a)
    return on


def clusters(mask):
    """The 8-connected groups of `mask`'s texels, each a list of (row, column)."""
    seen = np.zeros(mask.shape, bool)
    out = []
    for start in zip(*np.nonzero(mask)):
        if seen[start]:
            continue
        group, todo = [], [start]
        seen[start] = True
        while todo:
            y, x = todo.pop()
            group.append((int(y), int(x)))
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    ny, nx = y + dy, x + dx
                    if 0 <= ny < mask.shape[0] and 0 <= nx < mask.shape[1] and mask[ny, nx] and not seen[ny, nx]:
                        seen[ny, nx] = True
                        todo.append((ny, nx))
        out.append(group)
    return out


def problems(image, normal, frame, names):
    """What is wrong with the drawn lamp, empty when nothing is."""
    width, height = SIZE[0] * TEXELS, SIZE[1] * TEXELS
    if image.shape != (height, width, 4) or normal.shape != (height, width, 4):
        return [f'{image.shape[1]} x {image.shape[0]}, not {width} x {height}']
    wrong = []
    alpha = image[..., 3]
    if not ink.clear_border(image, 2):
        wrong.append('a texel drawn within two of its border')
    drawn = alpha > 0
    allowed = holds(image, PALETTE)
    if (drawn & ~allowed).any():
        first = image[drawn & ~allowed][0].tolist()
        wrong.append(f'{int(np.count_nonzero(drawn & ~allowed))} texels off the palette or half clear, {first} first')
    hit = frame.hit
    glass = hit & (names == 'glass')
    gaze = holds(image, GAZE)
    inked = holds(image, [OUTLINE])
    nearer = np.zeros(hit.shape, bool)
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        other = shifted(frame.part, dy, dx, -1)
        near = shifted(frame.depth, dy, dx, np.inf)
        nearer |= hit & (other >= 0) & (other != frame.part) & (near < frame.depth - 1.2)
    stray = glass & ~gaze & ~(inked & nearer)
    if stray.any():
        wrong.append(f"{int(np.count_nonzero(stray))} of the globe's texels neither gaze's steps nor ink at an overlap")
    if (gaze & ~glass).any():
        wrong.append(f"gaze drawn off the globe on {int(np.count_nonzero(gaze & ~glass))} texels")
    clear = glass & gaze
    steps = [glass & holds(image, [step]) for step in GAZE]
    face = int(np.count_nonzero(steps[2] | steps[3]))
    if face * 2 <= int(np.count_nonzero(clear)):
        wrong.append(f"the globe's face is {face} of its {int(np.count_nonzero(clear))} glass texels, not most")
    if not steps[1].any():
        wrong.append("the globe's shaded edge, gaze's second step, is not drawn")
    glint = steps[4]
    count = int(np.count_nonzero(glint))
    if not 2 <= count <= 12:
        wrong.append(f"the globe's glint is {count} texels, not 2 to 12")
    elif any(int(axis.max()) - int(axis.min()) >= 4 for axis in np.nonzero(glint)):
        wrong.append("the globe's glint is more than four texels across or down")
    brass = holds(image, BRASS)
    for group in clusters(holds(image, [BRASS[-1]])):
        if len(group) > 6:
            wrong.append(f"brass's top step is a face of {len(group)} texels at {group[0]}, not a glint")
            break
    green = int(np.count_nonzero(holds(image, VERDIGRIS)))
    if green * 10 > int(np.count_nonzero(brass)):
        wrong.append(f'verdigris covers {green} texels against {int(np.count_nonzero(brass))} of brass, past a tenth')
    z = frame.point[..., 2]
    low = hit & (((names == 'iron') & (z < LOW)) | (names == 'stone'))
    if (low & ~holds(image, SOOT[:4])).any():
        wrong.append(f"the foot and the post's lowest 10 px leave soot's first four steps on "
                     f"{int(np.count_nonzero(low & ~holds(image, SOOT[:4])))} texels")
    rows = np.nonzero(hit.any(1))[0]
    top = (ANCHOR[1] * TEXELS - (rows[0] + 0.5)) / TEXELS
    if abs(top - TALL) > 1.0:
        wrong.append(f"the finial's top stands {top:.2f} px over the ground point, not {TALL:.0f}")
    foot = np.nonzero((hit & (names == 'stone')).any(0))[0]
    if foot.size == 0 or foot[0] + foot[-1] + 1 != 2 * ANCHOR[0] * TEXELS:
        wrong.append(f"the foot is not centred on the ground point's column, {ANCHOR[0] * TEXELS} texels in")
    narrow = []
    for row in range(int(math.ceil((ANCHOR[1] - PAN[0]) * TEXELS)), int((ANCHOR[1] - 9.5) * TEXELS)):
        left = right = ANCHOR[0] * TEXELS - 1
        while left > 0 and hit[row, left - 1]:
            left -= 1
        while right < width - 1 and hit[row, right + 1]:
            right += 1
        if not hit[row, ANCHOR[0] * TEXELS - 1] or right - left + 1 < 6:
            narrow.append(row)
    if narrow:
        wrong.append(f'the post is under six texels wide on rows {narrow[:3]}')
    return wrong


# ---- writing ----


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    image, normal, frame, names = draw()
    wrong = problems(image, normal, frame, names)
    if wrong:
        for line in wrong:
            print(f'lamp: {line}', file=sys.stderr)
        return 1
    written = ink.write(args.out / 'assets' / 'sprites' / 'lamp.png', image, normal)
    print(f'wrote {", ".join(path.name for path in written)} to {written[0].parent}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
