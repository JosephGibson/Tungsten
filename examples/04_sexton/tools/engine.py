"""The chapel's engine with its donor's skull, the `engine` family's builder:
one signed-distance model traced by the toolkit's `sdf` at three texels a px
under the iso view and shaded and inked by `ink` in treatment D, drawn in
two states from one drawing, each frame 96 x 128 px, 288 x 384 texels, with
the machine's ground point, the middle of its footprint, at (48, 104) px,
(144, 312) texels, and its normal map baked beside it as `<name>_n.png`:

- `engine_run`, a sheet of four frames of 160 ms that loops: firelight in
  the gaps between the ribs, in the grate, in the skull's sockets and
  between its teeth, flickering through amber's upper three steps from
  frame to frame; a thin
  pale vapour the pipes' lips breathe, rising from each mouth and thinning,
  a ragged wisp; the ribs flexing on the beat, two texels out on the second
  frame and one on the third, at rest on the first and the last;
- `engine_silent`, one still: the same drawing stopped, the rest frame with
  the gaps, the grate, the sockets and the teeth dark and no vapour, so the
  two tell apart by the firelight and the vapour alone.

Each has its clip in `assets/animations/`: `engine_run` plays the sheet's
four frames and `engine_silent` the still alone, a clip `sheet.clip` cannot
write, since it names a clip's frames `<sheet>_<n>`.

The model is the mockup's engine ported: lengths in model units, a unit a px
of rise and √1.5 of them a px of ground, its ground point at the origin. It
stands on 40 x 40 px of ground and rises 100 px: a plinth of two stepped
courses of chipped soot-black stone; an iron barrel that swells like a chest
under a domed lid, its plates' seams riveted; five brass ribs from a sternum
at its front round both its sides, standing off the iron, a slot cut along
the dark gap between each two of them with the fire behind it; on its left
face, toward the rows, the skull of its first donor, an adult's, bare bone
in a brass collar on an iron plate: the cranium grimed and cracked from its
crown, the brow over deep sockets, the nose's hollow, the cheekbones, the
upper teeth, one of them lost, and the lower jaw's, the fire behind the
sockets and the teeth, the sockets' walls and the hollow in their own
shadow, its shadow under it and a tallow run from its chin; low on its right
face, toward the stokers, the firebox door, a grate of iron bars over the
fire, with its handle and hinges; over the barrel a rank of five brass choir
pipes of uneven height, the middle one tallest, each mouth low on its front
and shaped as parted lips round a dark slot; on the step toward the rows a
cold pool of spilt tallow, and a smaller one on the step below. Soot
streaks down the iron from the lid's rim, and from each pipe's mouth in
soot's own greys, a smudge under its lips and two runs down its front, over
the manifold and the ring and out onto the lid; rust runs along the
barrel's seams and under its rivets, and verdigris sits under the pipes'
joints. The shade lies on the ground under it.

Every number is elementwise float64 arithmetic on arrays and Python scalars,
a sine on an array a polynomial (`wave`) and an angle there another
(`bearing`), so a build draws the same bits on any machine and numpy from
1.26. Before it writes it checks each image's size; that no opaque texel
lies within two of its border; that every drawn texel is a colour of the
family's palette, the shade aside opaque; that amber's upper three steps
stand in each running frame's firelight alone, which they fill, and no
amber at all in the still; that the running frames' firelight holds each
of the three, and that each frame's is not its neighbour's, a fifth of it
or more moved a step; that each of the skull's sockets shows the firelight
on 20 texels or more in every running frame and the gaps of its teeth on 8
or more, that the skull's firelight flickers on its own as the whole does,
and that all of it is soot's first two steps in the still; that each
running frame breathes vapour from every pipe, its pattern climbing a whole
number of texels a frame so the loop runs on; that soot is drawn under
every pipe's mouth, on the pipe and in front of it, in every image; and
that the still is the rest frame's drawing, colour and normal, wherever
neither firelight nor vapour falls. It writes nothing when one fails.

    python3 -B tools/engine.py            # write the game's assets/
    python3 -B tools/engine.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/engine.json`, which `tungsten asset
build` runs, and needs numpy, as `sdf` and `ink` do.
"""
import argparse
import json
import math
import pathlib
import sys
import zlib

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import numpy as np  # noqa: E402

import house  # noqa: E402
from toolkit import colour, ink, noise, sdf, sheet  # noqa: E402

GAME = TOOLS.parent
TEXELS = 3
SIZE = (96, 128)  # px
ANCHOR = (48, 104)  # px: the ground point, the middle of the footprint
FRAMES = 4
FRAME_MS = 160
FLEX = (0.0, 0.6, 0.3, 0.0)  # each running frame's flex, model units: two texels out, one, at rest
G = sdf.GROUND  # model units a px of ground

# ---- colours ----

SOOT, BRASS, VERDIGRIS, BONE, RUST, AMBER = (
    house.ramp(name) for name in ('soot', 'brass', 'verdigris', 'bone', 'rust', 'amber'))
PALETTE = house.palette('soot', 'brass', 'verdigris', 'bone', 'rust', 'amber', 'shade')
OUTLINE = SOOT[0]
FIRE = tuple(house.GLOW['amber'])  # the emissive mask's colours
SHADE = colour.rgba(house.SHADE)

# Each material: its ramp, the place on it of its darkest and its lightest
# lit level, in steps and their fractions, as the mockup drew it; its
# grain, the grain's scale, its gloss and whether it glows. `ink` takes
# whole steps, so `span` moves each texel by the fractions.
LOOKS = {
    'stone': (SOOT, 0.4, 3.6, 0.1, 0.6, 0.0, False),
    'iron': (SOOT, 0.3, 3.6, 0.07, 0.8, 0.3, False),
    'rib': (BRASS, 0.5, 3.0, 0.1, 0.8, 1.1, False),
    'brass': (BRASS, 0.5, 3.1, 0.1, 0.6, 1.1, False),
    'pipe': (BRASS, 0.7, 3.9, 0.05, 1.2, 1.6, False),
    'lips': (BRASS, 1.2, 4.2, 0.05, 1.5, 1.2, False),
    'skull': (BONE, 1.0, 3.9, 0.06, 1.5, 0.0, False),
    'teeth': (BONE, 2.2, 4.2, 0.04, 2.0, 0.0, False),
    'tallow': (BONE, 2.2, 4.0, 0.05, 0.8, 0.0, False),
    'slot': (SOOT, 0.0, 0.6, 0.0, 1.0, 0.0, False),
    'fire': (AMBER, 2.0, 4.0, 0.15, 0.8, 0.0, True),
}
# The fire stopped: the gaps, the grate and the lips dark.
COLD = (SOOT, 0.0, 1.0, 0.0, 1.0, 0.0, False)
# The builder's marks: one step each, painted over a material.
MARKS = {'rust': (RUST, 1), 'verdigris': (VERDIGRIS, 1), 'crack': (BONE, 0), 'lip_shadow': (BRASS, 0),
         'soot': (SOOT, 1), 'soot_thin': (SOOT, 2)}
SOOTS = ('soot', 'soot_thin')
# Each running frame's firelight moved up or down its steps, over a noise
# that moves on each frame, so it flickers through amber's upper three.
FLICKER = (0.0, -0.4, 0.3, -0.15)


def whole(x):
    return int(math.floor(x + 0.5))


def materials(cold=False):
    looks = dict(LOOKS, fire=COLD) if cold else LOOKS
    out = {name: ink.Material(ramp, whole(lo), whole(hi), grain=grain, scale=scale, gloss=gloss, glow=glow)
           for name, (ramp, lo, hi, grain, scale, gloss, glow) in looks.items()}
    out.update({name: ink.Material(ramp, step, step) for name, (ramp, step) in MARKS.items()})
    return out


# ---- numbers on arrays and on Python floats ----

HALF_PI = math.pi / 2


def wave(x):
    """The sine of each of `x`: its turn folded to within a quarter of
    nought and a Taylor series there, within 1e-9 (`sexton.py`'s)."""
    x = x - 2.0 * math.pi * np.floor((x + math.pi) / (2.0 * math.pi))
    x = np.where(x > HALF_PI, math.pi - x, np.where(x < -HALF_PI, -math.pi - x, x))
    s = x * x
    return x * (1.0 + s * (-1.0 / 6 + s * (1.0 / 120 + s * (-1.0 / 5040 + s * (
        1.0 / 362880 + s * (-1.0 / 39916800 + s / 6227020800.0))))))


ATAN = (0.9999993329, -0.3332985605, 0.1994653599, -0.1390853351, 0.0964200441, -0.0559098861, 0.0218612288,
        -0.0040540580)


def bearing(across, ahead):
    """The angle of (across, ahead) from ahead toward across, radians: an
    arctangent of the smaller over the larger, a polynomial within 1e-7
    (`sexton.py`'s)."""
    a, b = np.abs(across), np.abs(ahead)
    t = np.minimum(a, b) / np.maximum(np.maximum(a, b), 1e-12)
    s = t * t
    p = ATAN[-1]
    for c in ATAN[-2::-1]:
        p = p * s + c
    angle = t * p
    angle = np.where(a > b, HALF_PI - angle, angle)
    angle = np.where(ahead < 0, math.pi - angle, angle)
    return np.where(across < 0, -angle, angle)


def rise(t):
    """`t` to the 0.8125, for the mockup's 0.8: square roots alone."""
    r = np.sqrt(t)
    r4 = np.sqrt(r)
    return r * r4 * np.sqrt(np.sqrt(r4))


def plus(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def minus(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def times(a, k):
    return (a[0] * k, a[1] * k, a[2] * k)


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def at(z, x=0.0, y=0.0):
    """The model point over ground px (x, y) at z px of rise."""
    return sdf.ground(x, y, z)


def radial(p):
    return np.sqrt(p[..., 0] * p[..., 0] + p[..., 1] * p[..., 1])


# ---- the model ----

S = 20.0 * G  # half the footprint
BASE, TOP, R = 8.8, 52.0, 17.0  # the barrel's foot, its top and its girth
FRONT = (math.sqrt(0.5), math.sqrt(0.5), 0.0)  # toward the viewer
ALONG = (-math.sqrt(0.5), math.sqrt(0.5), 0.0)  # across the screen, to its left
Z = (0.0, 0.0, 1.0)
RIBS = tuple(12.5 + i * 6.6 for i in range(5))  # each rib's height at the sternum
RIB_RISE = 7.5  # how far a rib climbs from the sternum to its side
VENT = 0.45  # half a slot's height
VENT_DEEP = 0.8  # how far a slot is cut into the iron
VENT_BACK = -0.3  # how far round the sides the slots run, by the cosine from the front


def profile(z):
    """The barrel's girth at height `z`, swelling like a chest."""
    t = sdf.clamp((z - BASE) / (TOP - BASE))
    return R + 2.2 * wave(math.pi * t) - t


def forward(p, rr):
    """The cosine of each point's bearing from the front."""
    return (p[..., 0] * FRONT[0] + p[..., 1] * FRONT[1]) / np.maximum(rr, 1e-6)


def vents(p, rr, z):
    """The slots cut along the gaps between the ribs, negative inside."""
    fwd = forward(p, rr)
    climb = RIB_RISE * rise(1.0 - fwd)
    band = np.full(z.shape, 1e9)
    for low, high in zip(RIBS, RIBS[1:]):
        band = np.minimum(band, np.abs(z - ((low + high) / 2 + climb)) - VENT)
    band = np.maximum(band, VENT_BACK - fwd)
    return np.maximum(band, (profile(z) - 0.9 - VENT_DEEP) - rr)


def barrel(p):
    z = p[..., 2]
    rr = radial(p)
    d = np.maximum(rr - (profile(z) - 0.9), np.maximum(z - TOP, BASE - z))
    return np.maximum(d, -vents(p, rr, z))


def furnace(p):
    """The fire inside the barrel, which shows through the slots alone."""
    z = p[..., 2]
    d = radial(p) - (profile(z) - 0.9 - VENT_DEEP + 0.08)
    return np.maximum(d, np.maximum(z - (TOP - 2.0), (BASE + 2.0) - z))


def rib(z0, flex):
    """A brass band from the sternum round both sides, climbing toward the
    back, standing off the iron; `flex` pushes it out."""
    def distance(p):
        rr = radial(p)
        z = p[..., 2]
        fwd = forward(p, rr)
        a = rr - (profile(z) + 0.45 + flex)
        b = z - (z0 + RIB_RISE * rise(1.0 - fwd))
        band = np.sqrt(a * a + b * b) - 1.25 + 0.3 * (1.0 - fwd)
        return np.maximum(band, -fwd - 0.55)
    return distance


def chipped(distance, seed):
    return lambda p: distance(p) + 0.45 * (ink.noise(p, 0.35, seed) - 0.5)


def puddle(centre, radii, seed, rough):
    shape = sdf.ellipsoid(centre, radii)
    return lambda p: shape(p) + rough * (ink.noise(p, 0.5, seed) - 0.5)


def machine(flex=0.0):
    """The engine's model, its ribs flexed `flex` units out."""
    m = sdf.Model()
    m.add('plinth', chipped(sdf.box(at(2.0), (S, S, 2.0), 0.6), 1), 'stone')
    m.add('step', chipped(sdf.box(at(6.4), (S - 3.2, S - 3.2, 2.4), 0.5), 2), 'stone')
    m.add('barrel', barrel, 'iron', group='chest', blend=1.0)
    m.add('lid', sdf.ellipsoid(at(TOP), (R + 0.2, R + 0.2, 5.5)), 'iron', group='chest', blend=1.0)
    m.add('furnace', furnace, 'fire')
    for i, z0 in enumerate(RIBS):
        m.add(f'rib{i}', rib(z0, flex), 'rib', bound=(at(26.0 + i * 4.0), 26.0))
    s0 = plus(at(14.0), times(FRONT, R + 2.6 + flex))
    s1 = plus(at(50.0), times(FRONT, R + 2.4 + flex))
    m.add('sternum', sdf.cone(s0, s1, 1.3, 1.6), 'brass')
    for name, places in rivet_rows().items():
        m.add(name, studs(places, RIVET), 'iron', bound=bounding(places, RIVET))
    skull(m)
    firebox(m)
    pipes(m)
    m.add('pool', puddle(at(8.82, -6.0, 15.2), (4.2, 2.4, 0.16), 31, 0.5), 'tallow')
    m.add('drop', puddle(at(4.02, -1.0, 18.7), (2.6, 1.2, 0.14), 33, 0.4), 'tallow')
    return m


def toward(phi):
    """The ground direction `phi` degrees round from the front, positive
    toward the rows (+y)."""
    a = math.radians(45.0 + phi)
    return (math.cos(a), math.sin(a), 0.0)


RIVET = 0.42  # a rivet's radius
SEAMS = (-20.0, 20.0)  # the barrel's upright seams, degrees from the front
RIM_RIVETS = tuple(-75.0 + 15.0 * k for k in range(11))  # round the lid's rim


def on_barrel(phi, z, proud=0.0):
    """The point on the iron at `phi` degrees from the front and height `z`."""
    t = min(max((z - BASE) / (TOP - BASE), 0.0), 1.0)
    r = R + 2.2 * math.sin(math.pi * t) - t - 0.9 + proud
    return plus(at(z), times(toward(phi), r))


def gap_middle(i, phi):
    """The middle of the gap over rib `i` at `phi` degrees from the front."""
    fwd = math.cos(math.radians(phi))
    return (RIBS[i] + RIBS[i + 1]) / 2 + RIB_RISE * math.pow(1.0 - fwd, 0.8125)


def rivet_rows():
    """The rivets' centres by row: round the lid's rim, and up each seam,
    over and under each slot."""
    rows = {'rim_rivets': [plus(at(TOP + 0.9), times(toward(phi), 16.6)) for phi in RIM_RIVETS]}
    for s, phi in enumerate(SEAMS):
        rows[f'seam{s}_rivets'] = [on_barrel(phi, gap_middle(i, phi) + dz, 0.1)
                                   for i in range(len(RIBS) - 1) for dz in (-1.45, 1.45)]
    return rows


def point(c):
    return np.array([float(c[0]), float(c[1]), float(c[2])])


def studs(places, radius):
    """Spheres of `radius` at `places`, one distance."""
    centres = [point(c) for c in places]

    def distance(p):
        best = sdf.length(p - centres[0])
        for c in centres[1:]:
            best = np.minimum(best, sdf.length(p - c))
        return best - radius
    return distance


def bounding(places, radius):
    """A sphere round `places`, (centre, radius)."""
    n = len(places)
    middle = (sum(c[0] for c in places) / n, sum(c[1] for c in places) / n, sum(c[2] for c in places) / n)
    far = max(math.sqrt((c[0] - middle[0]) * (c[0] - middle[0]) + (c[1] - middle[1]) * (c[1] - middle[1])
                        + (c[2] - middle[2]) * (c[2] - middle[2])) for c in places)
    return middle, far + radius + 0.1


MASK_PHI = 28.0  # the skull's bearing from the front: on the left face, toward the rows, turned to the viewer
MASK_N = sdf.unit(plus(toward(MASK_PHI), (0.0, 0.0, 0.2)))
MASK_C = plus(at(33.0), times(toward(MASK_PHI), R + 2.8))
MASK_UP = sdf.unit(minus(Z, times(MASK_N, MASK_N[2])))
MASK_SIDE = cross(MASK_UP, MASK_N)
MASK_ROWS = (MASK_SIDE, MASK_UP, MASK_N)
FACE_C = plus(MASK_C, times(MASK_N, 0.2))
SOCKETS = ((-2.2, 0.75), (2.2, 0.75))  # each eye socket's middle, across and up the skull, model units
SOCKET = (1.7, 1.6)  # a socket's half width and half height
NOSE = (0.0, -1.2, 1.05, 1.3)  # the nose's hollow: its middle across and up, its half width and half height
RIMS = (3.0, 3.0, 3.9)  # how far out of the plate each socket's rim and the nose's stand
UPPER_TEETH = (-2.2, -1.1, 0.0, 2.2)  # each upper tooth's middle across the skull, one lost
LOWER_TEETH = (-1.9, -0.95, 0.0, 0.95, 1.9)
TOOTH = (0.33, 0.55, 0.45)  # an upper tooth's half width, half height and half depth
SKULL_LIGHTS = ('socket0', 'socket1', 'mouth')  # the fire's parts that show in the skull
CRACK = ((-0.8, 3.3), (-1.9, 7.3))  # the crack's ends, across and up the skull
SKULL_LEAST = (20, 20, 8)  # the firelight each socket and the teeth's gaps show at least in a running frame


def face(a, b, c):
    """A point on the skull: `a` across it, `b` up it, `c` out of it from
    the plate, model units."""
    return plus(FACE_C, plus(plus(times(MASK_SIDE, a), times(MASK_UP, b)), times(MASK_N, c)))


def on_face(q):
    """Model points `q` (..., 3) in the skull's terms, model units: across,
    up and out of it."""
    d = q - point(FACE_C)
    return sdf.along(d, MASK_SIDE), sdf.along(d, MASK_UP), sdf.along(d, MASK_N)


def oval(a, b, c, ra, rb, rc):
    """An ellipsoid on the skull, its radii across, up and out of it."""
    return sdf.ellipsoid(face(a, b, c), (ra, rb, rc), MASK_ROWS)


def bone():
    """The skull but for its lower jaw, one distance: the cranium, the brow,
    the cheekbones and their arches and the upper jaw blended, with the eye
    sockets, the nose's hollow and the mouth cut deep into it."""
    solids = [(oval(0.0, 2.2, -0.3, 5.6, 5.4, 3.9), 0.0)]
    for s in (-1.0, 1.0):
        solids.append((sdf.capsule(face(s * 4.2, 2.6, 2.3), face(s * 0.4, 2.35, 3.4), 0.85), 0.8))
        solids.append((oval(s * 3.7, -0.75, 2.1, 1.55, 1.05, 1.25), 0.9))
        solids.append((sdf.capsule(face(s * 3.9, -0.6, 1.8), face(s * 5.3, 0.0, 0.2), 0.6), 0.6))
    solids.append((oval(0.0, -2.0, 2.3, 3.0, 2.3, 1.7), 1.0))
    holes = [oval(a, b, 3.4, SOCKET[0], SOCKET[1], 2.6) for a, b in SOCKETS]
    holes += [oval(NOSE[0], NOSE[1], 3.8, NOSE[2], NOSE[3], 2.6), oval(0.0, -0.2, 3.9, 0.55, 0.7, 2.4)]
    holes.append(sdf.box(face(0.0, -3.85, 3.3), (2.4, 1.1, 1.6), 0.3, MASK_ROWS))

    def distance(p):
        d = solids[0][0](p)
        for shape, k in solids[1:]:
            d = sdf.smooth(d, shape(p), k)
        hollow = holes[0](p)
        for shape in holes[1:]:
            hollow = np.minimum(hollow, shape(p))
        return np.maximum(d, -hollow)
    return distance


def jaw():
    """The lower jaw: its body round the chin and its two branches up
    toward the cheekbones."""
    body = oval(0.0, -6.2, 2.0, 3.1, 1.25, 1.6)
    branches = [sdf.capsule(face(s * 2.9, -5.6, 1.2), face(s * 4.4, -2.6, 0.4), 0.65) for s in (-1.0, 1.0)]

    def distance(p):
        return sdf.smooth(sdf.smooth(body(p), branches[0](p), 0.8), branches[1](p), 0.8)
    return distance


def skull(m):
    """An adult's skull in a brass collar on an iron plate: bare bone, its
    sockets and the gaps of its teeth over the fire, its nose's hollow dark,
    and a tallow run from its chin."""
    m.add('plate', sdf.cylinder(minus(MASK_C, times(MASK_N, 1.6)), plus(MASK_C, times(MASK_N, 0.3)), 8.6, 0.5),
          'iron')
    m.add('collar', sdf.torus(plus(MASK_C, times(MASK_N, 0.3)), MASK_N, 7.4, 1.0), 'brass')
    m.add('skull', bone(), 'skull', bound=(face(0.0, 0.5, 1.5), 9.5))
    m.add('jaw', jaw(), 'skull', bound=(face(0.0, -5.0, 1.5), 6.0))
    half_w, half_h, half_d = TOOTH
    for i, a in enumerate(UPPER_TEETH):
        m.add(f'upper_tooth{i}', sdf.box(face(a, -3.4, 3.3 - 0.1 * a * a), (half_w, half_h, half_d), 0.15,
                                        MASK_ROWS), 'teeth')
    for i, a in enumerate(LOWER_TEETH):
        m.add(f'lower_tooth{i}', sdf.box(face(a, -5.0, 3.2 - 0.1 * a * a), (half_w - 0.04, half_h - 0.05, half_d),
                                        0.15, MASK_ROWS), 'teeth')
    for i, (a, b) in enumerate(SOCKETS):
        m.add(f'socket{i}', oval(a, b - 0.05, 1.9, 1.65, 1.55, 0.45), 'fire')
    m.add('mouth', sdf.box(face(0.0, -4.1, 1.6), (2.2, 1.2, 0.3), 0.2, MASK_ROWS), 'fire')
    m.add('nose', oval(NOSE[0], NOSE[1], 2.4, NOSE[2], NOSE[3], 0.5), 'slot')
    m.add('run', sdf.capsule(face(0.4, -6.9, 2.9), face(0.5, -9.6, 0.4), 0.5), 'tallow')
    m.add('run_low', sdf.capsule(face(0.5, -9.6, 0.4), face(0.6, -13.4, -1.4), 0.42), 'tallow')
    m.add('bead', sdf.sphere(face(0.6, -13.6, -1.4), 0.7), 'tallow')


DOOR_N = (1.0, 0.0, 0.0)  # the firebox faces the stokers
DOOR_C = plus(at(19.5), (R + 1.8, 0.0, 0.0))
DOOR_ROWS = sdf.axes(DOOR_N)


def firebox(m):
    def on(out, y=0.0, z=0.0):
        return plus(plus(DOOR_C, times(DOOR_N, out)), (0.0, y, z))
    m.add('door', sdf.box(DOOR_C, (1.1, 5.6, 5.4), 0.6, DOOR_ROWS), 'iron')
    m.add('grate', sdf.box(on(1.0), (0.5, 4.2, 3.6), 0.2, DOOR_ROWS), 'fire')
    for k in range(5):
        y = -2.8 + k * 1.4
        m.add(f'bar{k}', sdf.capsule(on(1.6, y, -3.4), on(1.6, y, 3.4), 0.36), 'iron')
    m.add('handle', sdf.box(on(1.2, 4.7), (0.5, 0.6, 1.6), 0.25, DOOR_ROWS), 'brass')
    for k, zz in enumerate((-3.6, 3.6)):
        m.add(f'hinge{k}', sdf.capsule(on(0.9, -5.9, zz - 0.9), on(0.9, -5.9, zz + 0.9), 0.55), 'brass')


HEIGHTS = (24.0, 31.0, 40.0, 31.0, 24.0)  # the pipes', the middle tallest
MOUTH_HALF = 1.3  # half a mouth's width across its pipe
BORE = 2.6  # how deep a pipe's open top shows before its dark floor


def pipe_foot(k):
    off = (k - 2) * 4.6
    back = -1.2 - 1.2 * math.pow(abs(k - 2), 1.2)
    return plus(plus(at(TOP + 4.6), times(ALONG, off)), times(FRONT, back))


def pipe_radius(k):
    return 2.2 if k == 2 else 1.95


def mouth_height(k):
    return 6.0 + 0.5 * (2 - abs(k - 2))


def mouth_of(k):
    """The middle of pipe `k`'s mouth on its front, between its lips."""
    return plus(plus(pipe_foot(k), (0.0, 0.0, mouth_height(k))), times(FRONT, pipe_radius(k)))


def round_pipe(a, b, radius, bore):
    """A pipe from `a` up to `b`, open `bore` deep at its top."""
    tube = sdf.cylinder(a, b, radius, 0.25)
    hole = sdf.cylinder(minus(b, (0.0, 0.0, bore)), plus(b, (0.0, 0.0, 1.0)), radius - 0.35)
    return lambda p: np.maximum(tube(p), -hole(p))


def lip_shapes(k):
    """Pipe `k`'s two lips, each a distance: full in the middle and thin at
    the corners, which follow the pipe round, the lower lip the fuller."""
    foot, r = pipe_foot(k), pipe_radius(k)
    axis = plus(foot, (0.0, 0.0, mouth_height(k)))
    side = MOUTH_HALF / r
    ahead = math.sqrt(1.0 - side * side)

    def corner(s, dz):
        return plus(plus(axis, times(FRONT, r * ahead)), plus(times(ALONG, s * MOUTH_HALF), (0.0, 0.0, dz)))

    def lip(middle, dz, thick):
        halves = [sdf.cone(corner(s, dz), middle, 0.18, thick) for s in (-1, 1)]
        return lambda p: np.minimum(halves[0](p), halves[1](p))
    upper = plus(plus(axis, times(FRONT, r + 0.25)), (0.0, 0.0, 0.75))
    lower = plus(plus(axis, times(FRONT, r + 0.3)), (0.0, 0.0, -0.85))
    return (upper, lip(upper, 0.1, 0.5)), (lower, lip(lower, -0.1, 0.62))


def lips(m, k):
    """Pipe `k`'s mouth: its two lips parted round a dark slot."""
    foot, r = pipe_foot(k), pipe_radius(k)
    axis = plus(foot, (0.0, 0.0, mouth_height(k)))
    for name, (middle, shape) in zip(('upper', 'lower'), lip_shapes(k)):
        m.add(f'pipe{k}_{name}', shape, 'lips', bound=(middle, MOUTH_HALF + 1.0))
    m.add(f'pipe{k}_slot', sdf.ellipsoid(plus(axis, times(FRONT, r - 0.1)), (0.6, MOUTH_HALF - 0.1, 0.5),
                                         (FRONT, ALONG, Z)), 'slot')


def pipes(m):
    m.add('manifold', sdf.cylinder(at(TOP + 2.4), at(TOP + 5.4), 9.5, 0.8), 'iron')
    m.add('ring', sdf.torus(at(TOP + 5.2), Z, 9.4, 0.55), 'brass')
    for k, h in enumerate(HEIGHTS):
        bc = pipe_foot(k)
        tc = plus(bc, (0.0, 0.0, h))
        r = pipe_radius(k)
        m.add(f'pipe{k}', round_pipe(bc, tc, r, BORE), 'pipe', group=f'pipe{k}', blend=0.3)
        m.add(f'pipe{k}_lip', sdf.torus(tc, Z, r + 0.05, 0.42), 'pipe', group=f'pipe{k}', blend=0.3)
        m.add(f'pipe{k}_foot', sdf.cone(minus(bc, (0.0, 0.0, 1.0)), plus(bc, (0.0, 0.0, 3.5)), r * 0.55, r), 'pipe',
              group=f'pipe{k}', blend=0.3)
        m.add(f'pipe{k}_bore', sdf.cylinder(minus(tc, (0.0, 0.0, BORE + 0.6)), minus(tc, (0.0, 0.0, BORE - 0.1)),
                                            r - 0.3), 'slot')
        lips(m, k)


# ---- drawing ----


def span(frame, names, looks):
    """Each texel's move along its ramp that turns `ink`'s whole steps into
    its material's fractional span: the level `ink` gives it, the same way
    (`sexton.py`'s)."""
    out = np.zeros((frame.height, frame.width))
    level = ink.lit(frame)
    view = frame.view_normal()
    light = frame.light
    for name in sorted(set(names[frame.hit].tolist())):
        if name not in looks:
            continue
        ramp, lo, hi, grain, scale, gloss, glow = looks[name]
        on = frame.hit & (names == name)
        g = 0.0
        if grain:
            g = (ink.fbm(frame.point[on], 0.9 * scale, zlib.crc32(name.encode('utf-8'))) - 0.5) * (grain * 2.0)
        seen = view[on]
        if glow:
            value = sdf.clamp((0.2 + 0.8 * seen[:, 2] if gloss else 0.6) + g * 2.0)
        else:
            value = sdf.clamp(level[on] + g)
        if gloss:
            facing = seen[:, 0] * light[0] + seen[:, 1] * light[1] + seen[:, 2] * light[2]
            r = sdf.clamp(2.0 * facing * seen[:, 2] - light[2])
            r2 = r * r
            r8 = r2 * r2 * r2 * r2
            value = sdf.clamp(value + gloss * (r8 * r8 * r8) * frame.shadow[on], 0.0, 1.15)
        out[on] = (lo - whole(lo)) + value * ((hi - lo) - (whole(hi) - whole(lo)))
    return out


FLAT_Z = np.array([1.0, 1.0, 0.0])  # a point's place on the ground, for a mark that runs down
DOWN_RUN = np.array([1.0, 1.0, 0.15])  # noise stretched up and down, for streaks


def chest_marks(q, rr, ang):
    """The chest's marks, (shift, mark) for its texels at points `q`:
    soot streaked down the barrel from the lid's rim, each streak its own
    length, and sooted on the lid round the pipes' feet; a dark line up
    each seam, rusty in patches; rust run down from the rivets."""
    z = q[:, 2]
    shift = np.zeros(len(q))
    mark = np.full(len(q), '', dtype=object)
    side = z < TOP + 0.5
    reach = 8.0 + 30.0 * ink.fbm(q * FLAT_Z, 0.22, 11)
    streak = (side & (z > TOP - reach) & (wave(ang * 23 + 2.0 * ink.fbm(q, 0.3, 7)) > 0.55)
              & (ink.fbm(q, 0.6, 9) > 0.42))
    shift[streak] -= 0.9
    top = ~side & (ink.fbm(q, 0.5, 13) > 0.35)
    shift[top] -= 0.9 * sdf.clamp((15.0 - rr[top]) / 5.0)
    phi = ang - math.pi / 4
    for s, seam in enumerate(SEAMS):
        off = np.abs(phi - math.radians(seam)) * rr
        line = side & (off < 0.22)
        shift[line] -= 1.4
        mark[side & (off < 0.45) & (ink.fbm(q, 0.7, 41 + s) > 0.56) & (z < TOP - 2.0)] = 'rust'
    for n, (name, places) in enumerate(rivet_rows().items()):
        for i, c in enumerate(places):
            long = 1.2 + 2.4 * noise.rand(VAPOUR_SEED, 90 + n, i)
            cphi = math.atan2(c[1], c[0]) - math.pi / 4
            off = np.abs(phi - cphi) * rr
            run = (off < 0.3 - 0.06 * (c[2] - z)) & (z < c[2] - RIVET * 0.6) & (z > c[2] - RIVET - long)
            mark[run] = 'rust'
    return shift, mark


def skull_marks(q):
    """The skull's marks, (shift, mark): its bone grimed in patches; the
    walls of its sockets and its nose's hollow in their own shadow, two
    steps and more down, so each reads as a hole; and a crack down the
    cranium from its crown, wandering as it runs."""
    a, b, c = on_face(q)
    shift = -0.9 * sdf.clamp((ink.fbm(q, 0.45, 83) - 0.45) * 3.0)
    mark = np.full(len(q), '', dtype=object)
    hollows = [(a0, b0, SOCKET[0], SOCKET[1]) for a0, b0 in SOCKETS] + [NOSE]
    for (a0, b0, ra, rb), rim in zip(hollows, RIMS):
        da, db = (a - a0) / ra, (b - b0) / rb
        inside = (da * da + db * db < 1.0) & (c < rim)
        shift[inside] -= 2.0 + 2.0 * sdf.clamp(rim - c[inside])
    (a0, b0), (a1, b1) = CRACK
    t = (b - b0) / (b1 - b0)
    wander = ink.noise(np.stack([b * 0.0 + 0.5, b * 1.9, b * 0.0 + 0.5], -1), 1.0, 87) - 0.5
    line = a0 + (a1 - a0) * t + 0.7 * wander
    mark[(t >= 0.0) & (t <= 1.0) & (np.abs(a - line) < 0.2) & (c > 1.0)] = 'crack'
    return shift, mark


def pipe_marks(q, k, top):
    """Pipe `k`'s marks, (shift, mark): a light tarnish, darker under its
    mouth, verdigris under its top's joint."""
    foot = pipe_foot(k)
    rel = q - point(foot)
    lateral = sdf.along(rel, ALONG)
    ahead = sdf.along(rel, FRONT)
    height = rel[:, 2]
    shift = -0.45 * sdf.clamp((ink.fbm(q, 0.25, 19) - 0.4) * 3.0)
    mark = np.full(len(q), '', dtype=object)
    below = (height < mouth_height(k) - 1.1) & (ahead > 0.0) & (np.abs(lateral) < MOUTH_HALF * 0.9)
    shift[below & (ink.fbm(q * DOWN_RUN, 1.3, 25 + k) > 0.5)] -= 1.1
    green = (q[:, 2] > top - 1.7) & (q[:, 2] < top - 0.5) & (ink.fbm(q, 1.5, 61 + k) > 0.6)
    mark[green] = 'verdigris'
    (_, upper), (_, lower) = lip_shapes(k)
    near = (ahead > 0.0) & (np.abs(height - mouth_height(k)) < 2.0)
    if near.any():
        rim = np.minimum(upper(q[near]), lower(q[near])) < 0.3
        mark[np.flatnonzero(near)[rim]] = 'lip_shadow'
    return shift, mark


SOOT_SEED = 71
UNDER_PIPES = ('manifold', 'ring', 'lid')  # what lies under the pipes' mouths
MANIFOLD_R = 9.5  # the manifold's radius, where the lid shows past it


def soot_runs(k):
    """Pipe `k`'s runs of soot, each (its middle across the mouth, half its
    width, how far it runs out over the lid past the manifold): a long one
    and a short one, from hashes."""
    return [((hashed(k, 40 + i) - 0.5) * 1.3 * MOUTH_HALF, 0.24 + 0.14 * hashed(k, 50 + i),
             4.0 + 3.5 * hashed(k, 60 + i) if i == 0 else 1.0 + 2.0 * hashed(k, 60 + i)) for i in range(2)]


def soot_streak(q, k, own):
    """Pipe `k`'s soot at points `q`, 'soot', 'soot_thin' or '' each, `own`
    where a point is on the pipe: a smudge under its mouth's lower lip, and
    its runs from there down the pipe's front, over the manifold and the ring
    in front of it and out over the lid, wavering, narrowing and thinning to
    their ends."""
    foot = pipe_foot(k)
    rel = q - point(foot)
    lateral = sdf.along(rel, ALONG)
    ahead = sdf.along(rel, FRONT)
    start = foot[2] + mouth_height(k) - 1.5
    beyond = np.where(own, -1.0, radial(q) - MANIFOLD_R)
    waver = 0.3 * (ink.noise(q * DOWN_RUN, 0.8, SOOT_SEED + k) - 0.5)
    mark = np.full(len(q), '', dtype=object)
    mark[own & (q[:, 2] < start) & (q[:, 2] > start - 1.4) & (ahead > 0.0)
         & (np.abs(lateral) < MOUTH_HALF * 0.8)] = 'soot_thin'
    for middle, half, reach in soot_runs(k):
        t = sdf.clamp(beyond / reach)
        run = ((np.abs(lateral + waver - middle) < half * (1.0 - 0.5 * t)) & (q[:, 2] < start) & (ahead > 0.0)
               & (beyond < reach))
        mark[run] = 'soot'
        mark[run & (t > 0.55)] = 'soot_thin'
    return mark


def paint(frame, names, f, cold, notes=None):
    """The builder's marks over `ink`'s levels: soot down the iron from the
    lid's rim, the seams and rust run down from the rivets; the skull's
    grime, its hollows' dark walls and its crack; the brass's tarnish,
    verdigris under the pipes'
    joints, soot down from their mouths over the pipes, the manifold, the
    ring and the lid; and the fire's flicker on running frame `f`. `notes`,
    when given, takes each texel's pipe its soot is from, -1 for none, as
    'soot', and whether that soot is on the pipe, as 'on_pipe'."""
    looks = dict(LOOKS, fire=COLD) if cold else LOOKS
    hit = frame.hit
    q = frame.point
    d = span(frame, names, looks)
    painted = np.full(names.shape, '', dtype=object)
    parts = np.array(list(frame.names) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.names))]
    chest = hit & ((parts == 'barrel') | (parts == 'lid'))
    if chest.any():
        qc = q[chest]
        rr = radial(qc)
        shift, mark = chest_marks(qc, rr, bearing(qc[:, 1], qc[:, 0]))
        d[chest] += shift
        painted[chest] = mark
    bare = hit & np.isin(names, ['skull', 'teeth'])
    if bare.any():
        shift, mark = skull_marks(q[bare])
        d[bare] += shift
        painted[bare] = mark
    for k, h in enumerate(HEIGHTS):
        on = hit & np.isin(parts, [f'pipe{k}', f'pipe{k}_lip', f'pipe{k}_foot'])
        if on.any():
            shift, mark = pipe_marks(q[on], k, pipe_foot(k)[2] + h)
            d[on] += shift
            painted[on] = mark
    brass = hit & ((names == 'brass') | (names == 'rib') | (names == 'lips'))
    if brass.any():
        d[brass] -= 0.8 * sdf.clamp((ink.fbm(q[brass], 0.35, 19) - 0.35) * 3.0)
    ring = hit & (parts == 'ring')
    if ring.any():
        marks = np.full(int(np.count_nonzero(ring)), '', dtype=object)
        marks[ink.fbm(q[ring], 1.2, 63) > 0.62] = 'verdigris'
        painted[ring] = marks
    from_pipe = np.full(names.shape, -1, np.int64)
    on_pipe = np.zeros(names.shape, bool)
    under = hit & np.isin(parts, UNDER_PIPES)
    for k in range(len(HEIGHTS)):
        own = hit & np.isin(parts, [f'pipe{k}', f'pipe{k}_foot'])
        on = own | under
        mark = soot_streak(q[on], k, own[on])
        sooted = np.zeros(names.shape, bool)
        sooted[on] = mark != ''
        painted[sooted] = mark[mark != '']
        from_pipe[sooted] = k
        on_pipe |= sooted & own
    if notes is not None:
        notes['soot'], notes['on_pipe'] = from_pipe, on_pipe
    fire = hit & (names == 'fire')
    if fire.any() and not cold:
        d[fire] += FLICKER[f] + 1.8 * (ink.noise(q[fire] + f * 3.1, 0.9, 23) - 0.5)
    return d, painted


def project(point):
    """A model point's texel (column, row) on the frame."""
    gx, gy = point[0] / G, point[1] / G
    sx, sy = gx - gy, (gx + gy) / 2.0 - point[2]
    return (ANCHOR[0] + sx) * TEXELS, (ANCHOR[1] + sy) * TEXELS


VAPOUR_LONG = 45  # how far a wisp rises, texels
VAPOUR_PERIOD = 24  # texels: the wisp's pattern climbs a quarter of it a frame
VAPOUR_STEM = 8  # texels of unbroken wisp over the lips
VAPOUR_SEED = 7717


def hashed(*values):
    """A number from 0 to 1 from whole numbers."""
    return noise.rand(VAPOUR_SEED, *values)


def vapour(f, pipes=None):
    """Running frame `f`'s vapour: {(column, row): colour} breathed from
    each pipe's lips, or from `pipes`' alone, rising from its upper lip.
    Each parcel of it is a place on a period of `VAPOUR_PERIOD` texels,
    which climbs a quarter of it a frame, so the loop runs on: it keeps its
    sway, wider as it rises, and its look, and goes once the wisp's
    thinning passes it, so the wisp is whole over the lips, two texels
    wide, then one, greying and breaking up as it thins."""
    out = {}
    climb = VAPOUR_PERIOD // FRAMES
    for k in range(len(HEIGHTS)) if pipes is None else pipes:
        c0, r0 = project(plus(mouth_of(k), (0.0, 0.0, 1.1)))
        phase = hashed(k, 1) * 2.0 * math.pi
        for up in range(VAPOUR_LONG):
            tau = (up - climb * f) % VAPOUR_PERIOD
            thin = max(up - VAPOUR_STEM, 0) / (VAPOUR_LONG - VAPOUR_STEM)
            if hashed(k, tau, 2) < 0.9 * thin:
                continue
            sway = (0.5 + 2.5 * up / VAPOUR_LONG) * float(wave(2.0 * math.pi * tau / VAPOUR_PERIOD + phase))
            col = int(math.floor(c0 + sway + 0.5))
            row = int(math.floor(r0 - up + 0.5))
            tone = SOOT[7] if thin < 0.3 else SOOT[6] if thin < 0.65 else SOOT[5]
            out[(col, row)] = tone
            if up < VAPOUR_STEM + 6 or (thin < 0.5 and hashed(k, tau, 3) < 0.4):
                out.setdefault((col + (1 if sway >= 0 else -1), row), tone)
    return out


def shade_under(image):
    """The shade on the ground under it, where nothing of it is drawn: the
    plinth's footprint and a px round it."""
    height, width = image.shape[:2]
    rows, columns = np.mgrid[0:height, 0:width]
    sx = (columns + 0.5) / TEXELS - ANCHOR[0]
    sy = (rows + 0.5) / TEXELS - ANCHOR[1]
    gx, gy = sy + sx / 2.0, sy - sx / 2.0
    reach = 21.5
    under = (np.abs(gx) < reach) & (np.abs(gy) < reach) & (image[..., 3] == 0)
    out = image.copy()
    out[under] = SHADE
    return out


def draw(job):
    """One pose traced and the frames drawn on it, as `draw_all` asks for
    them: {frame: (image, normal map, glow, fire, soot, the skull's lights)},
    a frame a running frame's number or 'cold', the fire stopped, and the
    skull's lights where the fire shows in each of its sockets and between
    its teeth."""
    flex, wanted = job
    frame = sdf.trace(machine(flex), SIZE, ANCHOR, texels=TEXELS)
    names = np.array(list(frame.materials) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.materials))]
    parts = np.array(list(frame.names) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.names))]
    fire = frame.hit & (names == 'fire')
    lights = tuple(fire & (parts == part) for part in SKULL_LIGHTS)
    if flex:
        # The flexed ribs and sternum keep their grain and marks where they
        # rest, so the flex moves them and not their tarnish.
        ribs = frame.hit & np.isin(parts, [f'rib{i}' for i in range(len(RIBS))])
        q = frame.point[ribs]
        rr = np.maximum(radial(q), 1e-6)
        q[:, 0] -= flex * q[:, 0] / rr
        q[:, 1] -= flex * q[:, 1] / rr
        frame.point[ribs] = q
        frame.point[frame.hit & (parts == 'sternum')] -= point(FRONT) * flex
    out = {}
    for f in wanted:
        cold = f == 'cold'
        notes = {}
        image, normal, glow = ink.ink(frame, materials(cold), OUTLINE,
                                      paint=lambda fr, n: paint(fr, n, 0 if cold else f, cold, notes))
        out[f] = (image, normal, glow, fire, soot_drawn(image, notes), lights)
    return out


def soot_drawn(image, notes):
    """Each pipe's soot as drawn, (on the pipe, under it): its texels that
    still show a soot mark's colour once `ink` has drawn."""
    shown = np.zeros(image.shape[:2], bool)
    for name in SOOTS:
        ramp, step = MARKS[name]
        shown |= np.all(image == np.array(colour.rgba(ramp[step]), np.uint8), -1)
    shown &= notes['soot'] >= 0
    return [(int(np.count_nonzero(shown & (notes['soot'] == k) & notes['on_pipe'])),
             int(np.count_nonzero(shown & (notes['soot'] == k) & ~notes['on_pipe']))) for k in range(len(HEIGHTS))]


def jobs():
    """Each pose and the frames drawn on it: the rest pose draws the still's
    cold fire too."""
    poses = {}
    for f, flex in enumerate(FLEX):
        poses.setdefault(flex, []).append(f)
    poses[0.0].append('cold')
    return [(flex, tuple(frames)) for flex, frames in sorted(poses.items())]


def compose(drawn):
    """The running frames and the still: {name: (image, normal, glow, fire,
    vapour, soot, the skull's lights)}."""
    made = {}
    for f in range(FRAMES):
        image, normal, glow, fire, soot, lights = drawn[f]
        image = shade_under(image)
        normal = normal.copy()
        wisp = np.zeros(fire.shape, bool)
        for (col, row), tone in vapour(f).items():
            if 0 <= row < image.shape[0] and 0 <= col < image.shape[1]:
                image[row, col] = colour.rgba(tone)
                normal[row, col] = ink.FLAT
                wisp[row, col] = True
        made[f'engine_run_{f}'] = (image, normal, glow, fire, wisp, soot, lights)
    rest = FLEX.index(0.0)
    image, normal, glow, fire, soot, lights = drawn[rest]
    cold = drawn['cold'][0]
    still = shade_under(np.where(fire[..., None], cold, image))
    made['engine_silent'] = (still, normal.copy(), np.zeros(fire.shape, bool), fire, np.zeros(fire.shape, bool),
                             soot, lights)
    return made


# ---- checks ----


def problems(made):
    """What is wrong with the drawn frames, empty when nothing is."""
    allowed = {colour.rgba(c) for c in PALETTE}
    fire_colours = [colour.rgba(c) for c in FIRE]
    ambers = [colour.rgba(c) for c in AMBER]
    width, height = SIZE[0] * TEXELS, SIZE[1] * TEXELS
    wrong = []
    for name, (image, normal, glow, fire, wisp, soot, lights) in made.items():
        if image.shape != (height, width, 4) or normal.shape != (height, width, 4):
            wrong.append(f'{name}: {image.shape[1]} x {image.shape[0]}, not {width} x {height}')
            continue
        alpha = image[..., 3]
        if not ink.clear_border(np.where((alpha >= 128)[..., None], image, 0), 2):
            wrong.append(f'{name}: an opaque texel within two of its border')
        drawn_ = alpha > 0
        colours = {tuple(int(c) for c in pixel) for pixel in np.unique(image[drawn_], axis=0).tolist()}
        off = sorted(colours - allowed)
        if off:
            wrong.append(f'{name}: {len(off)} colours off the palette, the first {off[0]}')
        half = drawn_ & (alpha < 255) & ~np.all(image == np.array(SHADE, np.uint8), -1)
        if half.any():
            wrong.append(f'{name}: {int(np.count_nonzero(half))} texels neither clear, opaque nor the shade')

        def holds(colours_):
            on = np.zeros(alpha.shape, bool)
            for c in colours_:
                on |= np.all(image == np.array(c, np.uint8), -1)
            return on
        amber = holds(ambers)
        glowing = holds(fire_colours)
        if name == 'engine_silent':
            if amber.any():
                wrong.append(f'{name}: {int(np.count_nonzero(amber))} texels of amber')
            continue
        if (glowing & ~fire).any():
            wrong.append(f'{name}: {int(np.count_nonzero(glowing & ~fire))} texels of the glow off the firelight')
        if (amber & ~glowing).any():
            wrong.append(f"{name}: {int(np.count_nonzero(amber & ~glowing))} texels of amber's lower steps")
        if (fire & ~glowing & ~wisp).any():
            wrong.append(f'{name}: {int(np.count_nonzero(fire & ~glowing & ~wisp))} texels of firelight unlit')
        which = int(name.rsplit('_', 1)[1])
        for k in range(len(HEIGHTS)):
            if not any(0 <= row < height and 0 <= col < width for col, row in vapour(which, (k,))):
                wrong.append(f'{name}: no vapour from pipe {k}')
    if VAPOUR_PERIOD % FRAMES:
        wrong.append(f'the vapour climbs {VAPOUR_PERIOD / FRAMES} texels a frame, not a whole number, '
                     'so its loop jumps at the wrap')
    wrong += flicker_problems(made, fire_colours) + soot_problems(made) + skull_problems(made, fire_colours)
    still, still_n = made['engine_silent'][0], made['engine_silent'][1]
    rest = FLEX.index(0.0)
    for f in range(FRAMES):
        if FLEX[f] != FLEX[rest]:
            continue
        image, normal, _, fire, wisp, _, _ = made[f'engine_run_{f}']
        free = ~fire & ~wisp
        differ = free & (np.any(image != still, -1) | np.any(normal != still_n, -1))
        if differ.any():
            wrong.append(f'engine_silent: {int(np.count_nonzero(differ))} texels differ from running frame {f} '
                         'where neither firelight nor vapour falls')
    return wrong


def flicker_problems(made, fire_colours):
    """The firelight flickering: each of amber's upper three steps in the
    running frames' firelight, 20 texels or more of it in all, and each
    frame's firelight not its neighbour's, a fifth or more of the texels lit
    in both a step apart, the last frame's against the first's."""
    steps = []
    for f in range(FRAMES):
        image = made[f'engine_run_{f}'][0]
        step = np.full(image.shape[:2], -1, np.int64)
        for i, c in enumerate(fire_colours):
            step[np.all(image == np.array(c, np.uint8), -1)] = i
        steps.append(step)
    wrong = []
    for i, c in enumerate(FIRE):
        count = sum(int(np.count_nonzero(step == i)) for step in steps)
        if count < 20:
            wrong.append(f'the running frames\' firelight holds {count} texels of {c}')
    for f in range(FRAMES):
        a, b = steps[f], steps[(f + 1) % FRAMES]
        both = int(np.count_nonzero((a >= 0) & (b >= 0)))
        moved = int(np.count_nonzero((a >= 0) & (b >= 0) & (a != b)))
        if moved * 5 < both:
            wrong.append(f'engine_run_{(f + 1) % FRAMES}: its firelight is frame {f}\'s in {both - moved} of '
                         f'{both} texels, under a fifth of it moved')
    return wrong


def soot_problems(made):
    """Soot down from every pipe's mouth in the running frames and the
    still: six texels or more of it drawn on the pipe under its mouth and six
    on the manifold, the ring and the lid in front of it."""
    wrong = []
    for name, made_ in made.items():
        for k, (on_pipe, under) in enumerate(made_[5]):
            if on_pipe < 6 or under < 6:
                wrong.append(f'{name}: pipe {k}\'s soot draws {on_pipe} texels on it and {under} under it')
    return wrong


def skull_problems(made, fire_colours):
    """The skull's firelight: in each running frame each of its sockets and
    the gaps of its teeth show amber's upper three steps on `SKULL_LEAST`
    texels or more; its firelight flickers as the rest does, each frame's
    not its neighbour's, a fifth or more of the texels lit in both a step
    apart; and in the still all of it is dark, soot's first two steps."""
    wrong = []
    steps = []
    for f in range(FRAMES):
        image, lights = made[f'engine_run_{f}'][0], made[f'engine_run_{f}'][6]
        step = np.full(image.shape[:2], -1, np.int64)
        for i, c in enumerate(fire_colours):
            step[np.all(image == np.array(c, np.uint8), -1)] = i
        for part, light, least in zip(SKULL_LIGHTS, lights, SKULL_LEAST):
            lit_ = int(np.count_nonzero(light & (step >= 0)))
            if lit_ < least:
                wrong.append(f'engine_run_{f}: the skull\'s {part} shows {lit_} texels of firelight, not {least}')
        skull_light = lights[0] | lights[1] | lights[2]
        steps.append(np.where(skull_light, step, -1))
    for f in range(FRAMES):
        a, b = steps[f], steps[(f + 1) % FRAMES]
        both = int(np.count_nonzero((a >= 0) & (b >= 0)))
        moved = int(np.count_nonzero((a >= 0) & (b >= 0) & (a != b)))
        if moved * 5 < both:
            wrong.append(f'engine_run_{(f + 1) % FRAMES}: the skull\'s firelight is frame {f}\'s in {both - moved} '
                         f'of {both} texels, under a fifth of it moved')
    still, lights = made['engine_silent'][0], made['engine_silent'][6]
    dark = np.zeros(still.shape[:2], bool)
    for c in SOOT[:2]:
        dark |= np.all(still == np.array(colour.rgba(c), np.uint8), -1)
    for part, light in zip(SKULL_LIGHTS, lights):
        if (light & ~dark).any():
            wrong.append(f"engine_silent: the skull's {part} is not dark on {int(np.count_nonzero(light & ~dark))} texels")
    return wrong


# ---- writing ----


def still_clip(name, ms):
    """A clip file's bytes holding sprite `name` alone, in `sheet.clip`'s
    format, which names a clip's frames `<sheet>_<n>` and so cannot name a
    plain sprite."""
    sprite = f'{{ "sprite": {json.dumps(name)}, "duration_ms": {ms} }}'
    return f'{{\n  "looping": true,\n  "frames": [\n    {sprite}\n  ]\n}}\n'.encode()


def write(made, out):
    sprites = out / 'assets' / 'sprites'
    clips = out / 'assets' / 'animations'
    clips.mkdir(parents=True, exist_ok=True)
    running = [made[f'engine_run_{f}'] for f in range(FRAMES)]
    written = ink.write(sprites / 'engine_run.png', np.concatenate([m[0] for m in running], 1),
                        np.concatenate([m[1] for m in running], 1))
    written += ink.write(sprites / 'engine_silent.png', made['engine_silent'][0], made['engine_silent'][1])
    (clips / 'engine_run.json').write_bytes(sheet.clip('engine_run', FRAMES, FRAME_MS, True))
    (clips / 'engine_silent.json').write_bytes(still_clip('engine_silent', FRAME_MS))
    return written


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    work = jobs()
    drawn = {}
    for result in sdf.draw_all(draw, work):
        drawn.update(result)
    made = compose(drawn)
    wrong = problems(made)
    if wrong:
        for line in wrong:
            print(f'engine: {line}', file=sys.stderr)
        return 1
    written = write(made, args.out)
    print(f'wrote {len(written)} images and 2 clips to {args.out / "assets"}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
