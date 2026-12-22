"""The prayer-lamp, the `lamp` family's builder: one signed-distance model
traced by the toolkit's `sdf` at three texels a px under the iso view and
shaded and inked by `ink` in treatment D, one sprite, `lamp.png`, 32 x 72 px,
96 x 216 texels, with its ground point, the middle of its foot, at (16, 66)
px, (48, 198) texels, and its normal map baked beside it as `lamp_n.png`.

The model: lengths in model units, a unit a px of rise and √1.5 of them a
px of ground, its ground point at the origin. From the ground up: a foot of
three squared stones stepped in; an iron socle with four buttress fins; a
heavy octagonal iron post, a face of it toward the viewer, banded in iron
with rivets; on its front, on an iron bracket, a skull carved small in
bone, a memento mori, its sockets, nose and teeth cut dark; higher, a
collar of six iron thorns and over it a brass ring; a corbel widening to a
broad iron drip pan with a rolled rim and a fringe of spikes under it; at
the head a globe of thick glass on a brass ring in a lantern of four
square iron posts, its front and its back each an iron plate with a lancet
cut through it, a pointed window, its front set forward toward the viewer
and its sides, which the view sees edge on, open, so the light from the
top left reaches the glass where its glint is; over them an eave and a
four-sided spire, a corner of it toward the viewer, with crockets on its
left and right edges, a pinnacle at each of the eave's corners and a
knobbed iron spike for its finial, 60 px over the ground. Tallow brims in the pan, hangs from its rim in drips
and runs down the corbel and the post to pool on the thorns' collar,
dripping on below; soot films the glass's crown, streaks down from the pan
over the corbel and the post and darkens the spire toward its apex; rust
runs from the band's rivets and along the band's and the collar's lower
seams; verdigris sits under the brass rings; and the shade lies on the
ground round the foot.

The globe does not glow: the sprite has no emissive mask, and its glass is
gaze's steps, its face the third and the fourth, its shaded edge round its
right and lower side the second with the light gathered inside that edge
the fourth, a glint of the fifth a few texels wide where the light falls
on it and the soot over its crown the first. Its normals lean toward the viewer and down the frame in
the map (`LEAN`, `DOWN`), so the lamp's own light from its foot and a
neighbour's light its painted face evenly and the drawing keeps under one
lamp and two. The stone foot and the post's lowest 10 px keep to soot's
first four steps, since they stand where the lamp's light is strongest.

Every number is elementwise float64 arithmetic on arrays and Python
scalars, each bearing's direction `math`'s cosine and sine of a Python
float, so a build draws the same bits on any machine and numpy from 1.26.
Before it writes it checks that the image is 96 x 216; that no texel is
drawn within two of its border; that every drawn texel is an opaque colour
of the family's palette or the shade; that the globe is gaze's steps alone,
but for ink where the lantern stands before it, and gaze is drawn nowhere
else; that most of the globe's clear glass is its face, its shaded edge is
drawn and its glint is 2 to 12 texels, at most four across and four down;
that the globe's face is lighter than each other material of the lamp, the
medians of their luma compared; that brass's top step lies in glints of at
most six texels and verdigris covers at most a tenth of the brass; that
rust lies on the iron alone, at most a tenth of it; that soot shows on 40
texels or more down the post under the pan and on 20 or more on the spire,
and tallow on 40 or more under the pan and 6 or more pooled on the collar;
that the foot and the post's lowest 10 px keep to soot's first four steps;
that the finial's top stands 60 px over the ground point within a px and
the foot is centred on the ground point's column; and that the post stands
at least ten texels wide from its socle to its corbel. It writes nothing
when one fails.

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

SOOT, BRASS, VERDIGRIS, BONE, RUST, GAZE = (
    house.ramp(name) for name in ('soot', 'brass', 'verdigris', 'bone', 'rust', 'gaze'))
PALETTE = house.palette('soot', 'brass', 'verdigris', 'bone', 'rust', 'gaze', 'shade')
OUTLINE = SOOT[0]
SHADE = colour.rgba(house.SHADE)

# Each material: its ramp; the place on it of its darkest and its lightest
# lit level, in steps and their fractions; the steps it is held between;
# its grain, the grain's scale and its gloss. `ink` maps a level onto the
# held steps, so `places` moves each texel to its place on the look's.
LOOKS = {
    'stone': (SOOT, 1.0, 3.45, (1, 3), 0.1, 1.2, 0.0),
    'iron': (SOOT, 1.2, 4.6, (1, 5), 0.05, 1.0, 0.35),
    'brass': (BRASS, 1.2, 4.3, (1, 5), 0.05, 1.0, 0.9),
    'bone': (BONE, 0.8, 3.3, (1, 4), 0.06, 1.6, 0.0),
    'glass': (GAZE, 1.0, 4.0, (1, 3), 0.03, 0.8, 0.0),
    'tallow': (BONE, 1.2, 3.2, (1, 4), 0.04, 1.0, 0.0),
}
# The builder's marks: one step each, painted over a material.
MARKS = {'verdigris': (VERDIGRIS, 1), 'film': (GAZE, 0), 'glint': (GAZE, 4), 'soot': (SOOT, 1),
         'soot_thin': (SOOT, 2), 'rust': (RUST, 1), 'rust_dark': (RUST, 0), 'hollow': (BONE, 0)}
SOOTS = ('soot', 'soot_thin')
RUSTS = ('rust', 'rust_dark')
LOW_TOP = 3  # the foot's and the low post's highest step: soot's fourth

MATERIALS = {name: ink.Material(ramp, held[0], held[1], grain=grain, scale=scale, gloss=gloss)
             for name, (ramp, lo, hi, held, grain, scale, gloss) in LOOKS.items()}
MATERIALS.update({name: ink.Material(ramp, step, step) for name, (ramp, step) in MARKS.items()})

# ---- the model ----


def at(z, x=0.0, y=0.0):
    """The model point over ground px (x, y) at z px of rise."""
    return sdf.ground(x, y, z)


def plus(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def times(a, k):
    return (a[0] * k, a[1] * k, a[2] * k)


def flat(degrees, length=1.0):
    """The ground direction `degrees` round from model x toward y, `length` long."""
    a = math.radians(degrees)
    return (math.cos(a) * length, math.sin(a) * length, 0.0)


FRONT = flat(45.0)  # toward the viewer
# Each stone of the foot: its middle's height, its half side (ground px), its
# half height and its rounding.
FOOT = ((1.0, 4.4, 1.0, 0.35), (2.8, 3.5, 0.8, 0.3), (4.4, 2.7, 0.8, 0.25))
FOOT_TOP = 5.2
LOW = FOOT_TOP + 10.0  # the post's lowest 10 px end here
SOCLE = (8.8, 2.3)  # the iron socle's top and its half side, model units
FIN = (4.3, 6.0, 0.34)  # a buttress fin's reach at its foot, its height on the post and its half thickness
POST = 1.6  # the post's apothem, model units: an octagon
CORBEL = (31.6, 35.8, 4.6)  # the corbel's foot, its top and its radius there
BAND = 18.8  # the iron band's height, riveted
RIVETS = tuple(45.0 + 90.0 * k for k in range(4))  # its rivets' bearings
RELIC = 22.9  # the bone skull's middle
RING = 31.0  # the brass ring round the post under the corbel
COLLAR = 26.8  # the thorns' collar
THORNS = tuple(15.0 + 60.0 * k for k in range(6))  # each thorn's bearing
PAN = (35.8, 37.2, 5.5)  # the drip pan's foot, its top and its radius
SPIKES = tuple(22.5 + 45.0 * k for k in range(8))  # the spikes under its rim
GLOBE = (41.0, 3.6)  # the glass's middle's height and its radius
LANTERN = (5.1, 49.0, 0.42)  # its posts' distance from the axis, their top and their half side
FORE = 0.9  # how far its front face, its front posts and the eave's front stand forward, toward the viewer
FACES = (0, 2)  # the faces with a plate, front and back: the sides, seen edge on, stand open
PLATE = 0.2  # half a face's plate's thickness
LANCET = (37.7, 43.6, 48.4, 3.05)  # each window's sill, springing and apex, and its half width
EAVE = (49.0, 49.6, 5.9)  # the eave's foot, its top and its corners' distance from the axis
ROOF = (49.6, 57.2, 2.9)  # the spire's foot, its apex and its foot's half side
PINNACLE = (3.0, 0.5)  # each corner's pinnacle: its height and its foot's radius
FINIAL = (56.5, 60.0, 0.4, 0.06)  # the spike: its foot, its tip, their radii
KNOB = (57.1, 0.5)  # the knob at the spike's foot


def octagon(z0, z1, apothem):
    """An upright octagonal prism from `z0` to `z1`, a face toward the
    viewer: the largest of its faces' and caps' distances, which never
    overshoots the march."""
    diagonal = math.sqrt(0.5)

    def distance(p):
        x, y = np.abs(p[..., 0]), np.abs(p[..., 1])
        side = np.maximum(np.maximum(x, y), (x + y) * diagonal) - apothem
        cap = np.maximum(z0 - p[..., 2], p[..., 2] - z1)
        out_side, out_cap = np.maximum(side, 0.0), np.maximum(cap, 0.0)
        return np.sqrt(out_side * out_side + out_cap * out_cap) + np.minimum(np.maximum(side, cap), 0.0)
    return distance


def frustum(z0, z1, r0, r1):
    """An upright round frustum from radius `r0` at `z0` to `r1` at `z1`."""
    slope = (r1 - r0) / (z1 - z0)
    norm = math.sqrt(1.0 + slope * slope)

    def distance(p):
        rr = np.sqrt(p[..., 0] * p[..., 0] + p[..., 1] * p[..., 1])
        side = (rr - (r0 + slope * (p[..., 2] - z0))) / norm
        return np.maximum(side, np.maximum(z0 - p[..., 2], p[..., 2] - z1))
    return distance


def spire(z0, z1, half):
    """A four-sided spire from `z0` to its apex at `z1`, its foot a square
    `half` each way along the model's axes, so a corner of it faces the
    viewer: the largest of its faces' and its foot's distances, which never
    overshoots the march."""
    rise = z1 - z0
    norm = math.sqrt(rise * rise + half * half)
    faces = [flat(90.0 * k) for k in range(4)]

    def distance(p):
        d = z0 - p[..., 2]
        for n in faces:
            d = np.maximum(d, (rise * sdf.along(p, n) + half * (p[..., 2] - z0) - half * rise) / norm)
        return d
    return distance


def fin(bearing):
    """A buttress fin on the socle at `bearing`, from its reach at the foot
    sloping up into the post."""
    reach, tall, half = FIN
    out = flat(bearing)
    plate = sdf.box(plus(at(FOOT_TOP + tall / 2.0), times(out, reach / 2.0)), (reach / 2.0, half, tall / 2.0), 0.08,
                    sdf.axes(out))
    run = reach - POST
    size = math.sqrt(tall * tall + run * run)
    return sdf.cut(plate, (out[0] * tall, out[1] * tall, run), (FOOT_TOP * run + tall * reach) / size)


def window(k):
    """The lantern's face `k`, between its posts `k` and `k + 1`: an iron
    plate in the face's plane, the front's set forward by `FORE`, with a
    lancet cut through it, upright sides from its sill to its springing and
    a pointed arch over them, each half an arc centred past the middle, so
    the glass shows through it in a pointed window."""
    out, across = flat(45.0 + 90.0 * k), flat(135.0 + 90.0 * k)
    inset = LANTERN[0] * math.sqrt(0.5)
    half = LANTERN[0] * math.sqrt(0.5) - LANTERN[2]
    middle = plus(at((PAN[1] + LANTERN[1]) / 2.0), times(out, inset + (FORE if k == 0 else 0.0)))
    plate = sdf.box(middle, (PLATE, half, (LANTERN[1] - PAN[1]) / 2.0), 0.05, (out, across, (0.0, 0.0, 1.0)))
    sill, spring, apex, wide = LANCET
    rise = apex - spring
    e = (rise * rise - wide * wide) / (2.0 * wide)
    radius = wide + e
    centre = point(middle)

    def distance(p):
        d = p - centre
        u = sdf.along(d, across)
        v = p[..., 2] - spring
        sides = np.maximum(np.abs(u) - wide, np.maximum(v - 0.5, sill - spring - v))
        left, right = u - e, u + e
        arch = np.maximum(np.maximum(np.sqrt(left * left + v * v), np.sqrt(right * right + v * v)) - radius, -v)
        return np.maximum(plate(p), -np.minimum(sides, arch))
    return distance


def fore(k):
    """How far the lantern's corner `k` stands forward: its front two by
    `FORE`, toward the viewer."""
    return times(FRONT, FORE) if k in (0, 1) else (0.0, 0.0, 0.0)


def point(c):
    return np.array([float(c[0]), float(c[1]), float(c[2])])


def thorn(bearing, z, root, length, radius):
    """A thorn from the surface `root` out from the axis at `bearing`,
    `length` long, pointing out and a little down."""
    out = flat(bearing)
    return sdf.cone(plus(at(z), times(out, root)), plus(at(z - 0.25 * length), times(out, root + length)),
                    radius, 0.05)


def skull_point(a, b, c):
    """A point on the post's skull: `a` across it, `b` up it, `c` out of it."""
    side = flat(135.0)
    return plus(plus(at(RELIC + b), times(FRONT, POST + 0.9 + c)), times(side, a))


SKULL_ROWS = (flat(135.0), (0.0, 0.0, 1.0), FRONT)


def lamp():
    """The lamp's model."""
    m = sdf.Model()
    for i, (z, half, tall, round_) in enumerate(FOOT):
        m.add(f'stone{i}', sdf.box(at(z), (half * G, half * G, tall), round_), 'stone')
    m.add('socle', sdf.box(at((FOOT_TOP + SOCLE[0]) / 2.0), (SOCLE[1], SOCLE[1], (SOCLE[0] - FOOT_TOP) / 2.0), 0.25),
          'iron', group='post', blend=0.5)
    for k in range(4):
        m.add(f'fin{k}', fin(45.0 + 90.0 * k), 'iron', group='post', blend=0.3)
    m.add('post', octagon(FOOT_TOP + 1.0, CORBEL[0] + 1.0, POST), 'iron', group='post', blend=0.5)
    m.add('corbel', frustum(CORBEL[0], CORBEL[1], POST, CORBEL[2]), 'iron', group='post', blend=0.6)
    m.add('band', sdf.torus(at(BAND), (0.0, 0.0, 1.0), POST * 1.05, 0.42), 'iron')
    for k, bearing in enumerate(RIVETS):
        m.add(f'rivet{k}', sdf.sphere(plus(at(BAND), flat(bearing, POST * 1.05 + 0.4)), 0.3), 'iron')
    m.add('bracket', sdf.box(skull_point(0.0, -2.1, -0.35), (0.65, 0.22, 0.55), 0.08, SKULL_ROWS), 'iron')
    m.add('brass_ring', sdf.torus(at(RING), (0.0, 0.0, 1.0), POST * 1.06, 0.4), 'brass')
    m.add('cranium', sdf.ellipsoid(skull_point(0.0, 0.35, 0.0), (1.6, 1.6, 1.3), SKULL_ROWS), 'bone',
          group='skull', blend=0.3)
    m.add('face', sdf.ellipsoid(skull_point(0.0, -0.85, 0.45), (1.1, 0.85, 0.95), SKULL_ROWS), 'bone',
          group='skull', blend=0.3)
    m.add('jaw', sdf.ellipsoid(skull_point(0.0, -1.6, 0.35), (0.85, 0.42, 0.75), SKULL_ROWS), 'bone',
          group='skull', blend=0.15)
    m.add('collar', sdf.torus(at(COLLAR), (0.0, 0.0, 1.0), POST * 1.05, 0.45), 'iron')
    for k, bearing in enumerate(THORNS):
        m.add(f'thorn{k}', thorn(bearing, COLLAR, POST * 0.95, 2.7, 0.42), 'iron')
    m.add('pan', sdf.cylinder(at(PAN[0]), at(PAN[1]), PAN[2], 0.3), 'iron')
    m.add('rim', sdf.torus(at(PAN[1]), (0.0, 0.0, 1.0), PAN[2] - 0.1, 0.34), 'iron')
    for k, bearing in enumerate(SPIKES):
        out = flat(bearing)
        m.add(f'spike{k}', sdf.cone(plus(at(PAN[0] + 0.2), times(out, PAN[2] - 0.35)),
                                    plus(at(PAN[0] - 2.2), times(out, PAN[2] - 0.2)), 0.34, 0.05), 'iron')
    m.add('brim', sdf.ellipsoid(at(PAN[1] + 0.05), (PAN[2] - 0.45, PAN[2] - 0.45, 0.32)), 'tallow')
    for k, (bearing, below) in enumerate(((10.0, 1.6), (52.0, 2.6), (78.0, 1.3))):
        out = flat(bearing, PAN[2] + 0.05)
        low = PAN[0] - below
        m.add(f'drop{k}', sdf.capsule(plus(at(PAN[1] - 0.2), out), plus(at(low), out), 0.24), 'tallow',
              group=f'drop{k}', blend=0.2)
        m.add(f'drop{k}_bead', sdf.sphere(plus(at(low - 0.1), out), 0.36), 'tallow', group=f'drop{k}', blend=0.2)
    run = flat(80.0)
    m.add('run', sdf.capsule(plus(at(CORBEL[1] - 0.3), times(run, CORBEL[2] + 0.15)),
                             plus(at(CORBEL[0]), times(run, POST + 0.2)), 0.3), 'tallow', group='run', blend=0.2)
    m.add('run_low', sdf.capsule(plus(at(CORBEL[0]), times(run, POST + 0.2)),
                                 plus(at(COLLAR + 0.35), times(run, POST + 0.3)), 0.3), 'tallow', group='run',
          blend=0.2)
    m.add('pool', sdf.ellipsoid(plus(at(COLLAR + 0.42), times(run, POST + 0.45)), (0.9, 0.9, 0.22)), 'tallow',
          group='run', blend=0.25)
    m.add('run_under', sdf.capsule(plus(at(COLLAR - 0.4), times(run, POST + 0.35)),
                                   plus(at(COLLAR - 3.4), times(run, POST + 0.2)), 0.22), 'tallow', group='under',
          blend=0.2)
    m.add('run_bead', sdf.sphere(plus(at(COLLAR - 3.6), times(run, POST + 0.22)), 0.34), 'tallow', group='under',
          blend=0.2)
    m.add('globe', sdf.sphere(at(GLOBE[0]), GLOBE[1]), 'glass')
    for k in range(4):
        out = plus(flat(90.0 * k, LANTERN[0]), fore(k))
        m.add(f'pillar{k}', sdf.box(plus(at((PAN[1] + LANTERN[1]) / 2.0), out),
                                    (LANTERN[2], LANTERN[2], (LANTERN[1] - PAN[1]) / 2.0), 0.1,
                                    sdf.axes(flat(90.0 * k))), 'iron', group='lantern', blend=0.15)
    for k in FACES:
        m.add(f'window{k}', window(k), 'iron', group='lantern', blend=0.15)
    m.add('ring', sdf.torus(at(PAN[1] + 0.35), (0.0, 0.0, 1.0), GLOBE[1] * 0.72, 0.3), 'brass')
    eave = EAVE[2] * math.sqrt(0.5)
    m.add('eave', sdf.box(plus(at((EAVE[0] + EAVE[1]) / 2.0), times(FRONT, FORE / 2.0)),
                          (eave + FORE / 2.0, eave, (EAVE[1] - EAVE[0]) / 2.0), 0.1, sdf.axes(FRONT)), 'iron',
          group='roof', blend=0.2)
    m.add('spire', spire(ROOF[0], ROOF[1], ROOF[2]), 'iron', group='roof', blend=0.2)
    for k in range(4):
        foot = plus(plus(at(EAVE[1]), flat(90.0 * k, EAVE[2] - 0.45)), fore(k))
        m.add(f'pinnacle{k}', sdf.cone(foot, plus(foot, (0.0, 0.0, PINNACLE[0])), PINNACLE[1], 0.05), 'iron')
    for side in (135.0, 315.0):
        corner = flat(side, ROOF[2] * math.sqrt(2.0))
        for t in (0.3, 0.6):
            edge = plus(at(ROOF[0] + (ROOF[1] - ROOF[0]) * t), times(corner, 1.0 - t))
            tip = plus(plus(edge, flat(side, 0.95)), (0.0, 0.0, 0.75))
            m.add(f'crocket{int(side)}_{int(t * 100)}', sdf.cone(edge, tip, 0.3, 0.05), 'iron')
    m.add('knob', sdf.sphere(at(KNOB[0]), KNOB[1]), 'iron')
    m.add('finial', sdf.cone(at(FINIAL[0]), at(FINIAL[1]), FINIAL[2], FINIAL[3]), 'iron')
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


RIM = 0.86  # the globe's shaded edge from here out, a share of its radius on the screen
GATHER = (0.28, 0.9)  # where the light gathers inside it: outside a circle this far toward the light, this large
GLINT = 0.965  # the glint where the light's reflection meets the viewer this nearly
FILM = 0.82  # the soot film over the crown from this rise, a share of the radius
TARNISH = 0.8  # how far the brass's tarnish darkens it in patches, steps
STREAKS = np.array([1.0, 1.0, 0.09])  # noise stretched up and down, for runs
SOOT_SEED = 41
RUST_SEED = 53


def parts_of(frame):
    """Each texel's part's name, '' off the shape."""
    return np.array(list(frame.names) + [''], dtype=object)[np.where(frame.part >= 0, frame.part, len(frame.names))]


def soot_marks(q, under_pan, on_roof):
    """Soot at points `q`, 'soot', 'soot_thin' or '' each: streaks down from
    the pan over the corbel and the post, each its own length, darkest at
    their heads; and on the spire in patches, thickest toward its apex."""
    mark = np.full(len(q), '', dtype=object)
    z = q[:, 2]
    reach = 7.0 + 12.0 * ink.fbm(q * np.array([1.0, 1.0, 0.0]), 0.55, SOOT_SEED)
    column = ink.noise(q * STREAKS, 1.1, SOOT_SEED + 1)
    streak = under_pan & (column > 0.46) & (z > CORBEL[1] - reach)
    mark[streak] = 'soot_thin'
    mark[streak & ((column > 0.64) | (z > CORBEL[1] - 0.45 * reach))] = 'soot'
    down = ink.noise(q * STREAKS, 1.6, SOOT_SEED + 2)
    near = sdf.clamp((z - ROOF[0]) / (ROOF[1] - ROOF[0]))
    roof = on_roof & (down + 0.45 * near > 0.78)
    mark[roof] = 'soot_thin'
    mark[roof & (down + 0.45 * near > 0.98)] = 'soot'
    return mark


def rust_marks(q, parts):
    """Rust at iron points `q`, 'rust', 'rust_dark' or '' each: a run down
    from each of the band's rivets over the band and the post, each its own
    length, darkest at the rivet; and along the lower seams of the band and
    the collar in patches."""
    mark = np.full(len(q), '', dtype=object)
    z = q[:, 2]
    for k, bearing in enumerate(RIVETS):
        out, side = flat(bearing), flat(bearing + 90.0)
        lateral = sdf.along(q, side)
        long = 2.2 + 2.0 * ink.noise(np.array([[k * 1.7 + 0.3, 0.5, 0.5]]), 1.0, RUST_SEED)[0]
        top = BAND - 0.1
        run = (np.abs(lateral) < 0.3) & (sdf.along(q, out) > 0.5) & (z < top) & (z > top - long)
        mark[run] = 'rust'
        mark[run & (z > top - 0.8)] = 'rust_dark'
    patchy = ink.fbm(q, 1.4, RUST_SEED + 1) > 0.47
    for height in (BAND, COLLAR):
        seam = (parts == 'post') & (z < height - 0.3) & (z > height - 0.95) & patchy
        mark[seam] = 'rust'
    return mark


def paint(frame, names, notes=None):
    """The builder's marks over `ink`'s levels: the foot and the post's
    lowest 10 px held to soot's first four steps; on the globe its shaded
    edge round its right and lower side, the light through thick glass
    gathered inside that edge, its glint where the light falls on it and
    the soot film over its crown, ragged; soot down from the pan and over
    the spire; rust from the rivets and along the seams; the brass's
    tarnish in patches and verdigris under its rings; the skull's sockets,
    nose and teeth. `notes`, when given, takes where soot and rust were
    painted."""
    hit = frame.hit
    q = frame.point
    z = q[..., 2]
    parts = parts_of(frame)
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
    iron = hit & (names == 'iron') & (z >= LOW)
    if iron.any():
        qi = q[iron]
        under_pan = np.isin(parts[iron], ['post', 'corbel', 'collar'])
        on_roof = np.isin(parts[iron], ['spire', 'eave'])
        sooted = soot_marks(qi, under_pan, on_roof)
        rusted = rust_marks(qi, parts[iron])
        marks = np.where(rusted != '', rusted, sooted)
        painted[iron] = marks
    brass = hit & (names == 'brass')
    if brass.any():
        b = q[brass]
        bz = b[:, 2]
        want[brass] -= TARNISH * sdf.clamp((ink.fbm(b, 0.6, 19) - 0.4) * 3.0)
        green = np.full(len(b), '', dtype=object)
        under = (((parts[brass] == 'brass_ring') & (bz < RING + 0.1))
                 | ((parts[brass] == 'ring') & (bz < PAN[1] + 0.45)))
        green[under & (ink.fbm(b, 1.5, 11) > 0.56)] = 'verdigris'
        painted[brass] = green
    bone = hit & (names == 'bone')
    if bone.any():
        painted[bone] = skull_marks(q[bone])
    if notes is not None:
        notes['painted'] = painted
    return want - base, painted


SOCKETS = ((-0.55, -0.3), (0.55, -0.3))  # the skull's sockets across and up it


def skull_marks(q):
    """The skull's marks: its sockets, its nose's hollow and the line of its
    teeth, bone's darkest step, from the point's place on its face."""
    side = flat(135.0)
    d = q - np.array(skull_point(0.0, 0.0, 0.0))
    a = sdf.along(d, side)
    b = d[:, 2]
    c = sdf.along(d, FRONT)
    mark = np.full(len(q), '', dtype=object)
    front = c > 0.2
    for a0, b0 in SOCKETS:
        da, db = (a - a0) / 0.48, (b - b0) / 0.42
        mark[front & (da * da + db * db < 1.0)] = 'hollow'
    da, db = a / 0.2, (b + 0.95) / 0.3
    mark[front & (da * da + db * db < 1.0)] = 'hollow'
    mark[front & (np.abs(b + 1.42) < 0.12) & (np.abs(a) < 0.62)] = 'hollow'
    return mark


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
    """The lamp traced and drawn: (image, normal map, frame, material names,
    the marks painted)."""
    frame = sdf.trace(lamp(), SIZE, ANCHOR, texels=TEXELS)
    notes = {}
    image, normal, _ = ink.ink(frame, MATERIALS, OUTLINE, paint=lambda fr, n: paint(fr, n, notes))
    names = np.array(list(frame.materials) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.materials))]
    return shade_under(image), lean(frame, normal), frame, names, notes['painted']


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


def luma(image):
    """Each texel's luma from its sRGB levels, 0 to 255."""
    rgb = image[..., :3].astype(np.float64)
    return 0.2126 * rgb[..., 0] + 0.7152 * rgb[..., 1] + 0.0722 * rgb[..., 2]


def median(values):
    """The middle of `values`, the lower of two."""
    ordered = np.sort(values)
    return float(ordered[(len(ordered) - 1) // 2])


def marked(image, painted, names):
    """Where a mark of `names` was painted and still shows its colour once
    `ink` has drawn."""
    on = np.zeros(image.shape[:2], bool)
    for name in names:
        ramp, step = MARKS[name]
        on |= (painted == name) & holds(image, [ramp[step]])
    return on


def problems(image, normal, frame, names, painted):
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
    parts = parts_of(frame)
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
    face = steps[2] | steps[3]
    if int(np.count_nonzero(face)) * 2 <= int(np.count_nonzero(clear)):
        wrong.append(f"the globe's face is {int(np.count_nonzero(face))} of its {int(np.count_nonzero(clear))} glass "
                     "texels, not most")
    if not steps[1].any():
        wrong.append("the globe's shaded edge, gaze's second step, is not drawn")
    glint = steps[4]
    count = int(np.count_nonzero(glint))
    if not 2 <= count <= 12:
        wrong.append(f"the globe's glint is {count} texels, not 2 to 12")
    elif any(int(axis.max()) - int(axis.min()) >= 4 for axis in np.nonzero(glint)):
        wrong.append("the globe's glint is more than four texels across or down")
    if face.any():
        lightest = median(luma(image)[face])
        for name in sorted(set(names[hit & ~glass].tolist())):
            on = hit & (names == name) & (alpha == 255) & ~inked
            if on.any() and median(luma(image)[on]) >= lightest:
                wrong.append(f"the globe's face, {lightest:.0f} by its median luma, is not lighter than the "
                             f"{name}'s {median(luma(image)[on]):.0f}")
    brass = holds(image, BRASS)
    for group in clusters(holds(image, [BRASS[-1]])):
        if len(group) > 6:
            wrong.append(f"brass's top step is a face of {len(group)} texels at {group[0]}, not a glint")
            break
    green = int(np.count_nonzero(holds(image, VERDIGRIS)))
    if green * 10 > int(np.count_nonzero(brass)):
        wrong.append(f'verdigris covers {green} texels against {int(np.count_nonzero(brass))} of brass, past a tenth')
    rust = holds(image, RUST)
    iron = hit & (names == 'iron')
    if (rust & ~iron).any():
        wrong.append(f'rust drawn off the iron on {int(np.count_nonzero(rust & ~iron))} texels')
    if int(np.count_nonzero(rust)) * 10 > int(np.count_nonzero(iron)):
        wrong.append(f'rust covers {int(np.count_nonzero(rust))} of the iron\'s {int(np.count_nonzero(iron))} texels, '
                     'past a tenth')
    z = frame.point[..., 2]
    sooted = marked(image, painted, SOOTS)
    down = int(np.count_nonzero(sooted & np.isin(parts, ['post', 'corbel', 'collar'])))
    roof = int(np.count_nonzero(sooted & np.isin(parts, ['spire', 'eave'])))
    if down < 40 or roof < 20:
        wrong.append(f'soot draws {down} texels down the post under the pan and {roof} on the spire, '
                     'not 40 and 20')
    tallow = hit & (names == 'tallow') & holds(image, BONE)
    hanging = int(np.count_nonzero(tallow & (z < PAN[0])))
    pooled = int(np.count_nonzero(tallow & (parts == 'pool')))
    if hanging < 40 or pooled < 6:
        wrong.append(f'tallow draws {hanging} texels under the pan and {pooled} pooled on the collar, not 40 and 6')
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
    for row in range(int(math.ceil((ANCHOR[1] - CORBEL[0]) * TEXELS)), int((ANCHOR[1] - SOCLE[0]) * TEXELS)):
        left = right = ANCHOR[0] * TEXELS - 1
        while left > 0 and hit[row, left - 1]:
            left -= 1
        while right < width - 1 and hit[row, right + 1]:
            right += 1
        if not hit[row, ANCHOR[0] * TEXELS - 1] or right - left + 1 < 10:
            narrow.append(row)
    if narrow:
        wrong.append(f'the post is under ten texels wide on rows {narrow[:3]}')
    return wrong


# ---- writing ----


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    image, normal, frame, names, painted = draw()
    wrong = problems(image, normal, frame, names, painted)
    if wrong:
        for line in wrong:
            print(f'lamp: {line}', file=sys.stderr)
        return 1
    written = ink.write(args.out / 'assets' / 'sprites' / 'lamp.png', image, normal)
    print(f'wrote {", ".join(path.name for path in written)} to {written[0].parent}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
