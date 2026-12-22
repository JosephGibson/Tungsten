"""The Sexton's body, the `sexton` family's builder: the owner's red design
as one signed-distance model, posed for four clips and turned to each of
the eight facings, traced by the toolkit's `sdf` at three texels a px under
the iso view and shaded and inked by `ink` in treatment D; a sheet a clip
and facing with its baked normal map beside it, and each clip's file.

The model is the mockup's red Sexton (round 4) ported: lengths in model
units, a unit a px of rise and √1.5 of them a px of ground, his ground point
at the origin and his crown 42 px over it. Every part is written in his own
frame, u to his right, v forward and z up, and each facing turns that frame
(`trace.facing_axes`), so nothing is mirrored, the iron arm stays on his
left and the light at the top left. His cloth (the habit, apron, stole,
cincture, mantle and cape) is slimmed front to back to `KY` of its depth.

A pose moves him in three ways. His body moves whole with his hips (a drop,
a shift and a lean), its upper part from the mantle up turns about his axis
and lifts with a breath, which fades down the lower part; his legs, his
arms and the arm on his back move by their joints, the legs by `rig.knee`
from feet planted where the stride puts them; the arm on his back turns on
its base against the strike's twist, so it keeps its facing's bearing.
Each part keeps the map from where it stands back to where it was made,
and `ink`'s grain and this builder's marks read a texel's point there, so a
breath, a turn or a swing carries its grain and marks with it.

He wears a grey habit split at the front, a stained leather apron with
brass studs, a cincture, a brass stole ending in a medallion with the
Choir's sign (`house.choir_sign`, which also lays the sign stitched across
his cape's back), a red hood and a domed oxblood mantle edged in brass over
a cape to his ankles trimmed in two lines of brass, the habit kept under
the mantle above its hem, so the iron shoulder dome alone breaks out of
it; an iron plate over the left half of his face with a cyan lens for its
eye and a small one on the jaw; an iron left arm with a heavy four-fingered
hand; his right arm flesh in a grey sleeve; a gunmetal arm from a housing
between his shoulders, hinged and rising over his right shoulder to a
three-jawed grabber, its conduit over his left shoulder blade to the iron
shoulder; iron boots; six lead seals stamped with a ring and a small bone
skull. His iron limbs are in gunmetal's steps, iron low, the gunmetal
between and steel high, so their bands, pistons, plates, hinges, caps,
knuckles and rivets read at 1x; ink runs along whatever one of their parts
stands in front of by `PROUD` or more, under `ink`'s own reach, though on
no steel and round none of their rivets and studs, too small for it; they
are weathered in their own greys: grime in patches, darker runs, scuffs
worn bright. The shade lies under him.

The clips (`tools/families/sexton.json` is the contract), each frame 64 x 80
px with his ground point at (32, 66), the strike's 112 x 80 at (56, 68):
`idle`, 4 frames of 240 ms, looping: breath lifts his shoulders 0, 1, 2 and
1 texels, the seals and the skull settle a frame late and the grabber's jaws
flex a texel. `walk`, 6 frames of 64 ms, looping, drawn for 168 px a second:
the planted foot's print lands 8 px of ground ahead of his point, stands 2.8
behind it a frame later and leaves 13.6 behind it on the third, rolling from
heel to toe, while the other swings through; the split opens over the
leading knee, the cloth tents over the trailing leg, the flesh arm swings
against the legs and the iron arm less and a frame later, the cape and the
seals lag a frame and the arm on his back rides a frame late. `sprint`, 8
frames of 50 ms, looping, drawn for 252 px a second: four frames a step, the
planted foot landing on its heel 3.6 px of ground ahead of his point and
pushing off on its toe 9 behind it a frame later, 12.6 px of ground a frame,
then two frames in flight with both feet off the ground, the trailing heel
kicked up behind him and the other knee driven through and reaching for the
ground; he leans into it, his hips rise and fall and his upper body takes
half of it back, the flesh arm pumps, bent, its fist driven up and in toward
his chest, the iron arm swings less and a frame later, the cape streams out
behind him, its hem lifted at his back, and with the seals lags a frame, and
the arm on his back rides a frame late. `strike`, 5 frames of 60, 50, 50, 80
and 110 ms, once: the iron arm drawn back across his body, swept flat at the
waist through 100 degrees with his weight onto his leading foot, a pale arc
in gunmetal's top two steps from the hand out to 34 px of ground on the two
fastest frames, the follow-through and the idle's stance.

Every number is elementwise float64 arithmetic on arrays and Python scalars,
an angle's sine on an array a polynomial (`wave`), so a build draws the same
bits on any machine and numpy from 1.26. Before it writes it checks every
frame: no opaque texel within two of its border, every drawn texel a colour
of the family's palette, the lenses' colours on the lenses alone and the
lenses showing in the facings that turn his face's left half to the viewer,
each leg reaching its foot, the walk's prints where the stride puts them,
his head level within three texels through the walk, the sprint's planted
print moving back by its pace a frame, both its feet a px or more off the
ground in its flight and its head within three texels and steadier than his
hips, the strike's arc out to 34 px of ground within a texel, the arm on his
back bent on the frame in every pose and facing (its elbow 20 degrees or
more off straight and off folded, its wrist two px or more off its upper
arm's line), no texel of the habit above the mantle's hem, iron, gunmetal
and steel on steps of their own, ink where his iron limbs' parts stand in
front in every frame, and each working part of the iron arm and the boots
drawn in its own steps in the facings that show it (`iron_problems`); it
writes nothing when one fails.

    python3 -B tools/sexton.py            # write the game's assets/
    python3 -B tools/sexton.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/sexton.json`, which `tungsten asset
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
from toolkit import colour, ink, rig, sdf, sheet, trace  # noqa: E402

GAME = TOOLS.parent
TEXELS = 3
G = sdf.GROUND  # model units a px of ground
FACINGS = ('e', 'se', 's', 'sw', 'w', 'nw', 'n', 'ne')
KY = 0.76  # his cloth's depth against its width
REACH = 34.0 * G  # the strike's cut, 34 px of ground


class Clip:
    def __init__(self, size, anchor, count, ms, looping):
        self.size, self.anchor, self.count, self.ms, self.looping = size, anchor, count, ms, looping


CLIPS = {
    'idle': Clip((64, 80), (32, 66), 4, 240, True),
    'walk': Clip((64, 80), (32, 66), 6, 64, True),
    'sprint': Clip((64, 80), (32, 66), 8, 50, True),
    'strike': Clip((112, 80), (56, 68), 5, [60, 50, 50, 80, 110], False),
}

# ---- colours ----

SOOT, BRASS, BONE, FLESH, RUST, OXBLOOD, GUNMETAL, CYAN = (
    house.ramp(name) for name in ('soot', 'brass', 'bone', 'flesh', 'rust', 'oxblood', 'gunmetal', 'cyan'))
PALETTE = house.palette('soot', 'brass', 'bone', 'flesh', 'rust', 'oxblood', 'gunmetal', 'cyan', 'shade')
OUTLINE = SOOT[0]
LENS = tuple(house.GLOW['cyan'])  # the emissive mask's colours
SHADE = colour.rgba(house.SHADE)
SHADE_R = (8.0, 4.0)  # the shade's radii, px

# Each material: its ramp, the place on it of its darkest and its lightest
# lit level, in steps and their fractions, as the mockup drew him; its
# grain, the grain's scale, its gloss and whether it glows. `ink` takes
# whole steps, so `span` moves each texel by the fractions.
LOOKS = {
    'habit': (SOOT, 2.2, 6.7, 0.06, 1.4, 0.0, False),
    'plate': (SOOT, 0.6, 3.0, 0.03, 1.0, 0.3, False),
    'apron': (SOOT, 1.0, 4.0, 0.07, 1.0, 0.0, False),
    'cord': (BONE, 1.2, 3.6, 0.06, 3.0, 0.0, False),
    'stole': (BRASS, 1.0, 3.6, 0.06, 3.0, 0.35, False),
    'flesh': (FLESH, 0.5, 3.6, 0.04, 2.0, 0.0, False),
    'hose': (SOOT, 1.6, 4.4, 0.04, 1.0, 0.0, False),
    'brass': (BRASS, 1.6, 4.6, 0.04, 1.0, 0.8, False),
    'cloak': (OXBLOOD, 0.2, 3.4, 0.06, 1.4, 0.0, False),
    'trim': (BRASS, 1.4, 4.4, 0.05, 2.0, 0.6, False),
    'faceplate': (GUNMETAL, 2.4, 6.2, 0.03, 2.0, 1.0, False),
    'rivet': (GUNMETAL, 3.2, 7.4, 0.06, 2.5, 1.4, False),
    # The iron limbs' three greys, apart on gunmetal's ramp so each part
    # reads at 1x: iron low, the gunmetal body between, steel high.
    'iron': (GUNMETAL, 0.8, 2.4, 0.04, 1.0, 0.5, False),
    'gunmetal': (GUNMETAL, 2.6, 5.4, 0.07, 1.2, 0.9, False),
    'steel': (GUNMETAL, 5.6, 7.4, 0.06, 2.5, 1.4, False),
    'skull': (BONE, 1.4, 4.8, 0.07, 2.5, 0.0, False),
    'lens': (CYAN, 1.6, 4.0, 0.02, 1.0, 0.6, True),
    'lead': (SOOT, 3.4, 6.4, 0.05, 2.0, 0.5, False),
    'arc': (GUNMETAL, 6.0, 7.0, 0.0, 1.0, 0.0, False),
}
# The builder's marks: one step each, painted over a material.
MARKS = {'stain': (RUST, 1), 'thread': (BRASS, 3), 'socket': (SOOT, 1), 'seam': (SOOT, 0)}
PROUD = 0.3  # how much nearer a limb's part stands than the texel it inks
FLUSH = ('toe rivet', 'housing stud')  # parts too small to ink round: bright dots
# The iron limbs' working parts the checks count, and the facings that turn
# them to the viewer: the arm's outer side or front, the boots' fronts.
ARM_PARTS = ('arm band', 'arm piston', 'arm rod', 'arm plate', 'elbow hinge', 'elbow cap', 'knuckle')
ARM_SHOWN = ('se', 's', 'sw', 'w', 'nw')
BOOT_PARTS = ('shin guard', 'ankle hinge', 'ankle cap', 'toe cap', 'toe rivet', 'boot plate', 'boot piston', 'boot rod',
              'sole')
BOOTS_SHOWN = ('e', 'se', 's', 'sw', 'w')


def whole(x):
    return int(math.floor(x + 0.5))


MATERIALS = {name: ink.Material(ramp, whole(lo), whole(hi), grain=grain, scale=scale, gloss=gloss, glow=glow)
             for name, (ramp, lo, hi, grain, scale, gloss, glow) in LOOKS.items()}
MATERIALS.update({name: ink.Material(ramp, step, step) for name, (ramp, step) in MARKS.items()})

# ---- numbers on arrays and on Python floats ----

HALF_PI = math.pi / 2


def wave(x):
    """The sine of each of `x`: its turn folded to within a quarter of
    nought and a Taylor series there, within 1e-9."""
    x = x - 2.0 * math.pi * np.floor((x + math.pi) / (2.0 * math.pi))
    x = np.where(x > HALF_PI, math.pi - x, np.where(x < -HALF_PI, -math.pi - x, x))
    s = x * x
    return x * (1.0 + s * (-1.0 / 6 + s * (1.0 / 120 + s * (-1.0 / 5040 + s * (
        1.0 / 362880 + s * (-1.0 / 39916800 + s / 6227020800.0))))))


ATAN = (0.9999993329, -0.3332985605, 0.1994653599, -0.1390853351, 0.0964200441, -0.0559098861, 0.0218612288,
        -0.0040540580)


def bearing(across, ahead):
    """The angle of (across, ahead) from ahead toward across, radians: an
    arctangent of the smaller over the larger, a polynomial within 1e-7."""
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


def turns(c, s, n):
    """The cosine and sine of `n` times an angle, from its own."""
    cn, sn = c, s
    for _ in range(n - 1):
        cn, sn = cn * c - sn * s, sn * c + cn * s
    return cn, sn


def heading(u, dv):
    """The cosine and sine of the angle of (u, dv) from ahead, and its reach."""
    rr = np.sqrt(u * u + dv * dv)
    safe = np.maximum(rr, 1e-9)
    return dv / safe, u / safe, rr


def swell(t):  # t to the 1.25, for the mockup's 1.3
    return t * np.sqrt(np.sqrt(t))


def soft(t):  # t to the 0.75, for the mockup's 0.8
    return np.sqrt(t) * np.sqrt(np.sqrt(t))


def flare(t):  # t to the 1.125, for the mockup's 1.1
    return t * np.sqrt(np.sqrt(np.sqrt(t)))


def ell(q, radii):
    """The ellipsoid's cheap measure: |q / radii| per row."""
    a, b, c = q[:, 0] / radii[0], q[:, 1] / radii[1], q[:, 2] / radii[2]
    return np.sqrt(a * a + b * b + c * c)


def lift_at(z):
    """How much of a breath's lift a point of the lower body at `z` takes,
    nought under the knee to whole at the shoulders."""
    t = sdf.clamp((z - 12.0) / 20.0)
    return t * t * (3.0 - 2.0 * t)


def plus(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def minus(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def times(a, k):
    return (a[0] * k, a[1] * k, a[2] * k)


def inner(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def size(a):
    return math.sqrt(inner(a, a))


def unit(a):
    return sdf.unit(a)


def mix(a, b, t):
    return plus(a, times(minus(b, a), t))


IDENT = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
X = (1.0, 0.0, 0.0)
Y = (0.0, 1.0, 0.0)
Z = (0.0, 0.0, 1.0)


def apply(m, v):
    return (inner(m[0], v), inner(m[1], v), inner(m[2], v))


def compose(a, b):
    """The turn `a` after `b`."""
    columns = tuple(zip(*b))
    return tuple(tuple(inner(row, column) for column in columns) for row in a)


def turn_u(angle):
    """A turn about his right, positive taking ahead up."""
    c, s = math.cos(angle), math.sin(angle)
    return ((1.0, 0.0, 0.0), (0.0, c, -s), (0.0, s, c))


def turn_z(angle):
    """A turn about his axis, positive taking ahead to his right."""
    c, s = math.cos(angle), math.sin(angle)
    return ((c, s, 0.0), (-s, c, 0.0), (0.0, 0.0, 1.0))


def between(a, b):
    """The least turn taking direction `a` to direction `b`."""
    a, b = unit(a), unit(b)
    k = cross(a, b)
    s, c = size(k), inner(a, b)
    if s < 1e-12:
        return IDENT
    k = times(k, 1.0 / s)
    m = ((0.0, -k[2], k[1]), (k[2], 0.0, -k[0]), (-k[1], k[0], 0.0))
    mm = compose(m, m)
    return tuple(tuple(IDENT[i][j] + s * m[i][j] + (1.0 - c) * mm[i][j] for j in range(3)) for i in range(3))


def framed(a, x, b, y):
    """The turn taking direction `a` to `b` and the plane of `a` and `x` to
    that of `b` and `y`."""
    def basis(d, w):
        d = unit(d)
        w = unit(minus(w, times(d, inner(w, d))))
        return (d, w, cross(d, w))
    p, q = basis(a, x), basis(b, y)
    return tuple(tuple(q[0][i] * p[0][j] + q[1][i] * p[1][j] + q[2][i] * p[2][j] for j in range(3))
                 for i in range(3))


def lay(axis, side):
    """A box's rows: `side` squared to `axis`, the third, `axis`."""
    ax = unit(axis)
    s = unit(minus(side, times(ax, inner(side, ax))))
    return (s, cross(ax, s), ax)


class Rigid:
    """x to m x + b: a turn `m`, its rows, and a shift `b`."""

    def __init__(self, m=IDENT, b=(0.0, 0.0, 0.0)):
        self.m, self.b = m, b

    def __call__(self, x):
        return plus(apply(self.m, x), self.b)

    def turn(self, v):
        return apply(self.m, v)

    def after(self, inner_):
        """This after `inner_`."""
        return Rigid(compose(self.m, inner_.m), self(inner_.b))

    def back(self, p):
        """Points (N, 3) taken back through it."""
        m, b = self.m, self.b
        d0, d1, d2 = p[:, 0] - b[0], p[:, 1] - b[1], p[:, 2] - b[2]
        return np.stack([m[0][k] * d0 + m[1][k] * d1 + m[2][k] * d2 for k in range(3)], -1)


def about(pivot, m):
    """The turn `m` about `pivot`."""
    return Rigid(m, minus(pivot, apply(m, pivot)))


def shift(v):
    return Rigid(IDENT, v)


# ---- his skeleton at rest, in his frame ----

PIVOT = (0.0, 0.0, 19.0)  # where his body leans
HIP = {s: (2.0 * s, 0.0, 21.0) for s in (1, -1)}
KNEE = {s: (2.0 * s, 0.5, 11.5) for s in (1, -1)}
ANKLE = {s: (2.1 * s, -0.3, 1.9) for s in (1, -1)}
TOE = {s: (2.5 * s, 3.9, 0.9) for s in (1, -1)}
THIGH = size(minus(KNEE[1], HIP[1]))
SHIN = size(minus(ANKLE[1], KNEE[1]))
# The print's middle, its heel and its toe where the sole meets the ground.
PRINT = {s: (2.3 * s, 1.5, 0.18) for s in (1, -1)}
HEEL = {s: (2.3 * s, -1.2, 0.01) for s in (1, -1)}
TIP = {s: (2.3 * s, 4.2, 0.01) for s in (1, -1)}
SHOULDER = (4.7, -0.3, 32.6)  # his flesh arm's
ELBOW = (5.6, -0.2, 26.0)
WRIST = (5.4, 1.5, 20.2)
IRON = (-6.8, -0.2, 31.4)  # the iron arm's shoulder
IRON_TOP = (-7.1, -0.2, 29.8)
IRON_ELBOW = (-7.4, -0.5, 24.2)
IRON_WRIST = (-7.0, 2.0, 18.4)
IRON_HAND = plus(IRON_WRIST, times(unit(minus(IRON_WRIST, IRON_ELBOW)), 1.6))
HOUSING = (1.9, -4.6, 34.0)  # the arm on his back
BACK_SHOULDER = (2.6, -5.0, 35.8)
BACK_ELBOW = (5.0, -2.0, 43.5)
BACK_WRIST = (9.0, 2.5, 41.5)
BACK_DROOP = 1.6  # how far the grabber bends down off the forearm's line
HEAD = (0.0, 0.5, 38.3)
JAW = (0.0, 1.55, 36.0)
HOOD = (0.0, -0.35, 38.9)
SKULL = (3.15, math.sqrt(5.75 * 5.75 - 3.15 * 3.15) * KY + 1.05, 19.25)
CAPE_TOP, CAPE_BOT = 32.0, 7.0
HEM = 29.5  # the mantle's hem, in the upper body's frame
TUCK = 0.4  # how far inside the mantle the habit is kept above its hem
ZC = 20.3  # the medallion's height


def seal_places():
    """Each lead seal's cord top, disc centre, face normal and radius, the
    body's at rest before it is slimmed: four at the belt, two from the
    mantle's clasp."""
    out = []
    for u0, hang in ((-1.9, 1.6), (-2.9, 2.4), (1.9, 2.2), (-3.7, 1.1)):
        vr = math.sqrt(5.75 * 5.75 - u0 * u0)
        out.append(('belt', (u0, vr, 21.8), (u0 * 1.02, vr + 0.3, 21.8 - hang - 0.8), unit((u0, vr, 0.0)), 0.8))
    for u0, hang in ((-0.95, 2.2), (0.95, 2.9)):
        out.append(('clasp', (u0 * 0.5, 6.35, 32.3), (u0, 7.0, 32.2 - hang), unit((0.0, 1.0, 0.25)), 0.6))
    return out


def slim(x):
    return (x[0], x[1] * KY, x[2])


# ---- poses ----


class Cloth:
    """How a pose moves his cloth: the habit's hem, its swing forward and
    its depth there, its split (the leading side, its top and its opening),
    the apron's shift aside, the cape's swing and depth, and the legs the
    habit and the cape tent over, each (hip, knee, ankle) in his body's
    frame at rest; and how far the cape's hem lifts at his back as it
    streams (`cape_rise`)."""

    def __init__(self, **fields):
        self.hem, self.front, self.deep = 5.6, 0.0, 0.0
        self.lead, self.stop, self.open0, self.slope = 0.0, 13.5, 0.25, 0.02
        self.side, self.cape_front, self.cape_deep, self.cape_rise = 0.0, 0.0, 0.0, 0.0
        self.habit_legs, self.cape_legs = (), ()
        self.__dict__.update(fields)


class Pose:
    """One frame's pose: the breath's `lift`, the hips' `drop`, `shift`
    (across, ahead) and `lean`, the upper body's `yaw`; the flesh arm's and
    the iron arm's turns, each (upper arm, forearm) from rest; the legs,
    each side's (hip, knee, ankle, foot) in the ground's frame, None at
    rest; the arm on his back's lag; the jaws' flex; the cloth; the arc,
    None or (from, to, inner reach, height); and the seals' swing."""

    def __init__(self, **fields):
        self.lift = self.drop = self.lean = self.yaw = 0.0
        self.shift = (0.0, 0.0)
        self.arm = (IDENT, IDENT)
        self.iron = (IDENT, IDENT)
        self.legs = None
        self.back = (0.0, 0.0, 0.0)
        self.jaws = 0.0
        self.cloth = Cloth()
        self.arc = None
        self.swing = (0.0, 0.0, 0.0)
        self.__dict__.update(fields)


def body_rigid(pose):
    """The body's move: its lean about `PIVOT`, then its hips' shift and drop."""
    return shift((pose.shift[0], pose.shift[1], pose.drop)).after(about(PIVOT, turn_u(-pose.lean)))


def upper_rigid(pose):
    return body_rigid(pose).after(Rigid(turn_z(pose.yaw), (0.0, 0.0, pose.lift)))


def legs_for(pose, feet):
    """Each side's (hip, knee, ankle, foot) for feet given as (pivot at
    rest, where it stands, turn): the foot a rigid move, the knee by
    `rig.knee`; and how far past its length each leg reaches."""
    body = body_rigid(pose)
    legs, over = {}, {}
    for s in (1, -1):
        pivot, at, m = feet[s]
        foot = Rigid(m, minus(at, apply(m, pivot)))
        hip = body(HIP[s])
        ankle = foot(ANKLE[s])
        reach = size(minus(ankle, hip))
        over[s] = reach - (THIGH + SHIN)
        knee = rig.knee(hip, ankle, (0.12 * s, 1.0, 0.0), (THIGH, SHIN))
        legs[s] = (hip, knee, ankle, foot)
    return legs, over


def rest_feet():
    return {s: (ANKLE[s], ANKLE[s], IDENT) for s in (1, -1)}


def arm_toward(shoulder, elbow0, hand0, target, curl, bend_out):
    """The (upper arm, forearm) turns from rest that put the hand at
    `target`, the elbow bent toward `bend_out`, the fingers curling toward
    `curl`."""
    upper_len = size(minus(elbow0, shoulder))
    lower_len = size(minus(hand0, elbow0))
    elbow = rig.knee(shoulder, target, bend_out, (upper_len, lower_len))
    ru = framed(minus(elbow0, shoulder), X, minus(elbow, shoulder), curl)
    rf = framed(minus(hand0, elbow0), X, minus(target, elbow), curl)
    return ru, rf


def idle_poses():
    lift = (0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0)  # a texel is a third of a px
    jaws = (0.0, 0.15, 0.3, 0.15)
    poses = [Pose(lift=lift[k], jaws=jaws[k]) for k in range(4)]
    return [(poses[k], poses[k - 1]) for k in range(4)]


# The walk, a frame at a time: the planted foot's print, px of ground ahead
# of his point; the swinging foot's, and its lift, px; each foot's pitch,
# radians toe up; the pivot each planted frame rolls on.
STRIDE = (8.0, -2.8, -13.6)
SWING = ((-11.0, 3.2), (-2.5, 3.6), (5.2, 1.6))
PLANT_PITCH = (0.32, 0.0, -1.3)
SWING_PITCH = (-0.8, -0.15, 0.25)
WALK_DROP = (-2.35, -1.55, -2.0)
WALK_SHIFT = -1.3  # his hips carried behind his point
WALK_LEAN = 0.06
ARM_SWING = (-0.32, 0.0, 0.3, 0.32, 0.0, -0.3)  # the flesh arm, forward with the left leg
CAPE_DRAG = (3.4, 2.6, 4.2)  # the cape's hem behind him, its slimmed units, by the frame before's


def foot_at(s, planted, i):
    """Side `s`'s foot: (its pivot at rest, where it stands, its turn)."""
    if planted:
        ahead, pitch = STRIDE[i] * G, PLANT_PITCH[i]
        pivot = (HEEL, PRINT, TIP)[i][s]
        if i == 0:
            ahead -= 2.7
        elif i == 2:
            ahead += 2.7
        return pivot, (pivot[0], ahead, pivot[2]), turn_u(pitch)
    ahead, raised = SWING[i][0] * G, SWING[i][1]
    pivot = PRINT[s]
    return pivot, (pivot[0], ahead, pivot[2] + raised), turn_u(SWING_PITCH[i])


def walk_feet(k):
    right = k < 3
    i = k % 3
    return {1: foot_at(1, right, i), -1: foot_at(-1, not right, i)}


def rest_of(pose, leg):
    """A leg's (hip, knee, ankle) in the body's frame at rest."""
    body = body_rigid(pose)
    m = tuple(zip(*body.m))
    return tuple(apply(m, minus(p, body.b)) for p in leg[:3])


def walk_poses():
    poses = []
    for k in range(6):
        i = k % 3
        lean = WALK_LEAN
        pose = Pose(drop=WALK_DROP[i], shift=(0.25 if k < 3 else -0.25, WALK_SHIFT), lean=lean)
        pose.legs, _ = legs_for(pose, walk_feet(k))
        poses.append(pose)
    for k, pose in enumerate(poses):
        prev = poses[k - 1]
        # the leading side: the leg whose knee stands furthest ahead
        knees = {s: pose.legs[s][1][1] for s in (1, -1)}
        lead = 1 if knees[1] > knees[-1] else -1
        trailing = [s for s in (1, -1) if pose.legs[s][1][1] < -2.0]
        habit = tuple(rest_of(pose, pose.legs[s]) for s in trailing)
        # the cape streams behind him, dragged furthest a frame after a foot leaves the ground
        drag = CAPE_DRAG[(k - 1) % 3]
        pose.cloth = Cloth(hem=6.2, front=1.3, deep=0.3, lead=1.9 * lead, stop=15.0, open0=1.4, slope=0.2,
                           side=-0.35 * lead, cape_front=-drag, cape_deep=0.3, habit_legs=habit, cape_legs=habit)
        a = ARM_SWING[k]
        pose.arm = (turn_u(a), turn_u(a + 0.25 + 0.3 * max(a, 0.0)))
        b = -0.45 * ARM_SWING[k - 1]
        pose.iron = (turn_u(b), turn_u(b + 0.1))
        pose.back = (0.0, 0.0, prev.drop - pose.drop)
    return [(poses[k], poses[k - 1]) for k in range(6)]


# The sprint, four frames a step: the planted foot's print, px of ground
# ahead of his point, landing on its heel and a frame later pushing off on
# its toe, the frame's pace apart; then two frames in flight with both feet
# off the ground. The swinging foot's print, its lift and its pitch, the six
# frames from its push-off to its landing; the hips' drop each frame of the
# step, of which the upper body takes back `RUN_STEADY`; the flesh arm's swing.
SPRINT = 252.0  # px of ground a second
RUN_PLANT = (3.6, -9.0)
RUN_PLANT_PITCH = (0.12, -1.0)
RUN_SWING = ((-10.0, 4.2, -1.25), (-9.0, 7.0, -1.3), (-3.0, 8.0, -1.0), (4.0, 7.0, -0.5), (9.0, 4.2, -0.1),
             (10.0, 2.0, 0.15))
RUN_DROP = (-2.4, -1.6, -0.5, -1.0)
RUN_SHIFT = 0.4
RUN_LEAN = 0.16
RUN_STEADY = 0.5
RUN_ARM = (-0.1, 0.4, 0.55, 0.45, 0.1, -0.4, -0.55, -0.45)  # the flesh arm, forward with the left leg
RUN_DRAG = (5.0, 4.4, 5.8, 6.4)  # the cape's hem behind him, by the frame before's
RUN_RISE = (2.5, 2.0, 3.5, 4.0)  # and its lift at his back, the same


def run_foot(s, k):
    """Side `s`'s foot in the sprint's frame `k`: (its pivot at rest, where
    it stands, its turn); the right foot lands on frame 0, the left on 4."""
    i = (k - (0 if s > 0 else 4)) % 8
    if i < 2:
        pivot = (HEEL, TIP)[i][s]
        ahead = RUN_PLANT[i] * G + (-2.7, 2.7)[i]
        return pivot, (pivot[0], ahead, pivot[2]), turn_u(RUN_PLANT_PITCH[i])
    ahead, raised, pitch = RUN_SWING[i - 2]
    pivot = PRINT[s]
    return pivot, (pivot[0], ahead * G, pivot[2] + raised), turn_u(pitch)


def sprint_poses():
    poses = []
    mean = sum(RUN_DROP) / len(RUN_DROP)
    for k in range(8):
        drop = RUN_DROP[k % 4]
        pose = Pose(drop=drop, lift=-RUN_STEADY * (drop - mean), shift=(0.3 if k < 4 else -0.3, RUN_SHIFT),
                    lean=RUN_LEAN)
        pose.legs, _ = legs_for(pose, {s: run_foot(s, k) for s in (1, -1)})
        poses.append(pose)
    for k, pose in enumerate(poses):
        prev = poses[k - 1]
        knees = {s: pose.legs[s][1][1] for s in (1, -1)}
        lead = 1 if knees[1] > knees[-1] else -1
        trailing = [s for s in (1, -1) if pose.legs[s][1][1] < -2.0]
        habit = tuple(rest_of(pose, pose.legs[s]) for s in trailing)
        drag, rise = RUN_DRAG[(k - 1) % 4], RUN_RISE[(k - 1) % 4]
        pose.cloth = Cloth(hem=6.8, front=2.0, deep=0.4, lead=1.9 * lead, stop=16.5, open0=1.8, slope=0.25,
                           side=-0.35 * lead, cape_front=-drag, cape_deep=0.5, cape_rise=rise, habit_legs=habit,
                           cape_legs=habit)
        a = RUN_ARM[k]
        # pumped: bent at the elbow, the fist driven up and in toward the chest
        pose.arm = (turn_u(a), compose(turn_z(-0.7 * max(a, 0.0)), turn_u(a + 1.0 + 0.6 * max(a, 0.0))))
        b = -0.4 * RUN_ARM[k - 1]
        pose.iron = (turn_u(b), turn_u(b + 0.25))
        pose.back = (0.0, 0.0, prev.drop + prev.lift - pose.drop - pose.lift)
        pose.swing = (0.0, -0.6, 0.4)
    return [(poses[k], poses[k - 1]) for k in range(8)]


# The strike: the upper body's turn, the hips' shift and drop, the lean,
# the iron hand's bearing from ahead (radians toward his right) and its
# height, and the arc's sweep, radians toward his right.
STRIKE = (
    dict(yaw=0.38, shift=(0.35, -0.35), drop=-0.35, lean=0.0),
    dict(yaw=0.08, shift=(-0.25, 0.25), drop=-0.7, lean=0.05),
    dict(yaw=-0.3, shift=(-0.75, 0.55), drop=-1.0, lean=0.09),
    dict(yaw=-0.42, shift=(-0.7, 0.4), drop=-0.8, lean=0.06),
)
SWEEP = math.radians(50.0)


def hand_target(pose, bearing_, height, reach):
    """A point `reach` from his axis at `bearing_` and `height`, in the
    upper body's frame at rest."""
    target = (reach * math.sin(bearing_), reach * math.cos(bearing_), height)
    up = upper_rigid(pose)
    m = tuple(zip(*up.m))
    return apply(m, minus(target, up.b))


def strike_poses():
    rest = Pose()
    poses = []
    straight = size(minus(IRON_ELBOW, IRON)) + size(minus(IRON_HAND, IRON_ELBOW))
    for k, fields in enumerate(STRIKE):
        pose = Pose(**fields)
        pose.legs, _ = legs_for(pose, rest_feet())
        if k == 0:
            # drawn back across his body: the hand at his right hip
            target = hand_target(pose, math.radians(62.0), 21.5, 6.0)
            curl = (0.0, -1.0, 0.0)
            pose.iron = arm_toward(IRON, IRON_ELBOW, IRON_HAND, target, curl, (-1.0, -0.4, 0.0))
            pose.arm = (turn_u(-0.25), turn_u(-0.1))
        else:
            # swept flat at the waist, the arm at its reach, the knuckles leading
            aim = (math.radians(4.0), -SWEEP, math.radians(-82.0))[k - 1]
            height = (21.0, 21.0, 22.5)[k - 1]
            reach = straight - (0.08, 0.08, 1.2)[k - 1]
            shoulder = upper_rigid(pose)(IRON)
            target = best_reach(pose, shoulder, aim, height, reach)
            curl = (math.cos(aim), -math.sin(aim), 0.0)
            m = tuple(zip(*upper_rigid(pose).m))
            pose.iron = arm_toward(IRON, IRON_ELBOW, IRON_HAND, target, apply(m, curl), (0.0, 0.0, 1.0))
            pose.arm = (turn_u(-0.35 - 0.1 * k), turn_u(-0.2))
            if k in (1, 2):
                hand = upper_rigid(pose)(arm_hand(pose))
                inner_reach = math.sqrt(hand[0] * hand[0] + hand[1] * hand[1]) + 1.6
                start = (SWEEP, math.radians(4.0))[k - 1]
                pose.arc = (start, aim, inner_reach, height)
        pose.cloth = Cloth(side=0.0)
        poses.append(pose)
    poses.append(rest)
    lags = [rest] + poses[:-1]
    return list(zip(poses, lags))


def best_reach(pose, shoulder, aim, height, reach):
    """The point at `height` and bearing `aim` from his axis that lies
    `reach` from his iron shoulder, in the upper body's frame at rest."""
    lo, hi = 0.0, 40.0
    for _ in range(60):
        mid = (lo + hi) / 2
        point = (mid * math.sin(aim), mid * math.cos(aim), height)
        if size(minus(point, shoulder)) < reach:
            lo = mid
        else:
            hi = mid
    up = upper_rigid(pose)
    m = tuple(zip(*up.m))
    point = (lo * math.sin(aim), lo * math.cos(aim), height)
    return apply(m, minus(point, up.b))


def arm_hand(pose):
    """The iron hand's centre, in the upper body's frame at rest."""
    ru, rf = pose.iron
    elbow = plus(IRON, apply(ru, minus(IRON_ELBOW, IRON)))
    return plus(elbow, apply(rf, minus(IRON_HAND, IRON_ELBOW)))


POSES = {'idle': idle_poses(), 'walk': walk_poses(), 'sprint': sprint_poses(), 'strike': strike_poses()}


# ---- the figure ----


class Maps:
    """A pose's maps from his frame at rest to the model's: `lower` and
    `upper` the body's, turned to the facing."""

    def __init__(self, face, pose):
        self.pose = pose
        self.face = face
        self.lower = face.after(body_rigid(pose))
        self.upper = face.after(upper_rigid(pose))

    def low_at(self, z):
        """The lower body's map for a part at height `z`, lifted as it."""
        return self.lower.after(shift((0.0, 0.0, self.pose.lift * float(lift_at(z)))))

    def low_back(self, p):
        q = self.lower.back(p)
        lift = self.pose.lift
        if lift:
            z = q[:, 2]
            zr = z - lift * lift_at(z)
            zr = z - lift * lift_at(zr)
            q = np.stack([q[:, 0], q[:, 1], zr], -1)
        return q


def squash(q):
    return np.stack([q[:, 0], q[:, 1] / KY, q[:, 2]], -1)


def facing_rigid(facing):
    """His frame at rest turned to `facing`, in the model's terms."""
    r, f = trace.facing_axes(facing)
    return Rigid(((r[0], f[0], 0.0), (r[1], f[1], 0.0), (0.0, 0.0, 1.0)))


def back_turn(pose):
    """The arm on his back on its base, in the upper body's frame: carried
    as his back is and turned against the strike's twist, so it keeps the
    bearing it has in every other frame of its facing."""
    return shift(pose.back).after(about(BACK_SHOULDER, turn_z(-pose.yaw)))


def on_screen(p):
    """A point in the model's terms on the frame: px right and down of the
    ground origin."""
    return ((p[0] - p[1]) / G, (p[0] + p[1]) / (2.0 * G) - p[2])


class Figure:
    """One frame's model: his parts posed and turned to `facing`, each with
    the name of its map back to where it was made (`backs`)."""

    def __init__(self, facing, pose, lag):
        self.face = facing_rigid(facing)
        self.pose, self.lag = pose, lag
        self.body, self.lagged = Maps(self.face, pose), Maps(self.face, lag)
        self.model = sdf.Model()
        self.keys, self.backs, self.seals, self.labels = [], {}, {}, {}
        self.cape = self.mantle = self.arc = None
        self.seams = 0
        self._p, self._got = None, {}
        self.backs['lower'] = self.body.low_back
        self.backs['upper'] = self.body.upper.back
        self.backs['ground'] = self.face.back
        build(self)

    def local(self, p, which):
        """`p` in his frame at rest, by the lower or the upper body's map,
        slimmed or not; the last points' kept."""
        if p is not self._p:
            self._p, self._got = p, {}
        got = self._got.get(which)
        if got is None:
            if which == 'lower':
                got = self.body.low_back(p)
            elif which == 'upper':
                got = self.body.upper.back(p)
            else:
                got = squash(self.local(p, which[:-5]))
            self._got[which] = got
        return got

    def segment(self, key, rigid):
        self.backs[key] = rigid.back
        return rigid

    def part(self, material, distance, key, bound=None, group=None, blend=0.0, label=None):
        """A part; `label` names a part of his iron limbs, which `paint`
        inks where it stands in front and the checks count."""
        index = len(self.keys)
        self.model.add(f'{material}{index}', distance, material, group=group, blend=blend, bound=bound)
        self.keys.append(key)
        if label is not None:
            self.labels[index] = label
        return index

    # Primitives at points already in the model's terms.
    def sphere(self, material, key, c, r, **kw):
        return self.part(material, sdf.sphere(c, r), key, (c, r), **kw)

    def capsule(self, material, key, a, b, r, **kw):
        return self.part(material, sdf.capsule(a, b, r), key, (mix(a, b, 0.5), size(minus(b, a)) / 2 + r), **kw)

    def cone(self, material, key, a, b, ra, rb, **kw):
        return self.part(material, sdf.cone(a, b, ra, rb), key,
                         (mix(a, b, 0.5), size(minus(b, a)) / 2 + max(ra, rb)), **kw)

    def cylinder(self, material, key, a, b, r, round_=0.0, **kw):
        h = size(minus(b, a)) / 2
        return self.part(material, sdf.cylinder(a, b, r, round_), key, (mix(a, b, 0.5), math.sqrt(h * h + r * r)), **kw)

    def torus(self, material, key, c, axis, ring, r, **kw):
        return self.part(material, sdf.torus(c, axis, ring, r), key, (c, ring + r), **kw)

    def box(self, material, key, c, half, round_, rows, **kw):
        return self.part(material, sdf.box(c, half, round_, rows), key, (c, size(half)), **kw)

    def ellipsoid(self, material, key, c, radii, rows, **kw):
        return self.part(material, sdf.ellipsoid(c, radii, rows), key, (c, max(radii)), **kw)

    def texture(self, frame):
        """Each texel's point in his frame at rest, where its part was made."""
        out = np.zeros_like(frame.point)
        hit = frame.hit
        keys = np.array(self.keys + [''], dtype=object)[np.where(frame.part >= 0, frame.part, len(self.keys))]
        for key in sorted(set(keys[hit].tolist())):
            on = hit & (keys == key)
            out[on] = self.backs[key](frame.point[on])
        return out


def build(fig):
    pose = fig.pose
    body = fig.body
    cloth = pose.cloth
    up = fig.segment('upper', body.upper)
    turned = [up.turn(axis) for axis in (X, Y, Z)]

    def lower_shape(material, fn, slimmed=True, **kw):
        which = 'lower_slim' if slimmed else 'lower'
        return fig.part(material, lambda p: fn(fig.local(p, which), fig.local(p, 'lower')), 'lower', **kw)

    def upper_shape(material, fn, bound, slimmed=False, **kw):
        def distance(p):
            q = up.back(p)
            return fn(squash(q) if slimmed else q)
        return fig.part(material, distance, 'upper', bound=(up(bound[0]), bound[1]), **kw)

    # -- legs and boots --
    if pose.legs is None:
        legs = {s: (HIP[s], KNEE[s], ANKLE[s], Rigid()) for s in (1, -1)}
    else:
        legs = pose.legs
    for s in (1, -1):
        hip, knee, ankle, foot = legs[s]
        th = Rigid(between(minus(KNEE[s], HIP[s]), minus(knee, hip)), (0.0, 0.0, 0.0))
        th = fig.segment(f'thigh{s}', fig.face.after(Rigid(th.m, minus(hip, apply(th.m, HIP[s])))))
        sn = Rigid(between(minus(ANKLE[s], KNEE[s]), minus(ankle, knee)))
        sn = fig.segment(f'shin{s}', fig.face.after(Rigid(sn.m, minus(knee, apply(sn.m, KNEE[s])))))
        ft = fig.segment(f'foot{s}', fig.face.after(foot))
        fig.cone('hose', f'thigh{s}', th(HIP[s]), th(KNEE[s]), 1.9, 1.35)
        fig.cone('hose', f'shin{s}', sn(KNEE[s]), sn(ANKLE[s]), 1.3, 0.9)
        a, t, k = ANKLE[s], TOE[s], KNEE[s]
        f0 = plus(a, (0.0, -0.6, -0.9))
        fa = unit(minus(t, f0))
        fig.cone('gunmetal', f'shin{s}', sn(plus(a, (0.0, 0.0, 2.6))), sn(a), 1.2, 1.05, group=f'boot{s}', blend=0.6,
                 label='boot')
        fig.cone('gunmetal', f'foot{s}', ft(f0), ft(t), 1.05, 0.75, group=f'boot{s}', blend=0.6, label='boot')
        fig.torus('gunmetal', f'shin{s}', sn(plus(a, (0.0, 0.0, 3.0))), sn.turn(Z), 1.25, 0.32, label='boot cuff')
        fig.box('gunmetal', f'shin{s}', sn(plus(a, (0.0, 1.0, 2.5))), (0.92, 0.24, 1.35), 0.18,
                [sn.turn(row) for row in lay(minus(k, a), Y)], label='shin guard')
        fig.cylinder('iron', f'foot{s}', ft(minus(a, times(X, 1.25))), ft(plus(a, times(X, 1.25))), 0.7, 0.15,
                     label='ankle hinge')
        for side in (-1, 1):
            fig.cylinder('steel', f'foot{s}', ft(plus(a, times(X, side * 1.2))), ft(plus(a, times(X, side * 1.38))),
                         0.45, 0.06, label='ankle cap')
        rows = [ft.turn(row) for row in lay(fa, Z)]
        fig.box('gunmetal', f'foot{s}', ft(plus(minus(t, times(fa, 0.5)), (0.0, 0.0, 0.28))), (0.5, 1.02, 0.9), 0.3,
                rows, label='toe cap')
        fig.box('gunmetal', f'foot{s}', ft(plus(minus(t, times(fa, 2.0)), (0.0, 0.0, 0.42))), (0.55, 1.06, 0.62),
                0.28, rows, label='boot plate')
        fig.box('iron', f'foot{s}', ft(PRINT[s]), (0.17, 1.12, 2.7), 0.08, rows, label='sole')
        for top, foot_end in (((0.0, -1.3, 3.5), (0.0, -1.2, 0.5)), ((s * 1.35, 0.35, 4.9), (s * 1.3, 0.9, 0.9))):
            h0, h1 = sn(plus(a, top)), ft(plus(a, foot_end))
            fig.capsule('iron', f'foot{s}', h1, mix(h1, h0, 0.5), 0.33, label='boot piston')
            fig.capsule('steel', f'shin{s}', h0, h1, 0.22, label='boot rod')
        for side in (-0.62, 0.0, 0.62):
            fig.sphere('steel', f'foot{s}', ft(plus(plus(minus(t, times(fa, 0.55)), (0.0, 0.0, 0.82)),
                                                     times(X, side))), 0.22, label='toe rivet')

    # -- the habit: the skirt, the torso and the flesh arm's sleeve --
    sheath_h = sheath(cloth.habit_legs, (2.35, 2.05))

    def habit(qs, q):
        d = skirt(qs, cloth)
        if sheath_h is not None:
            d = sdf.smooth(d, sheath_h(q), 1.4)
            d = np.maximum(d, (cloth.hem - q[:, 2]) * KY)
        return d
    lower_shape('habit', habit, group='habit', blend=1.2)
    torso = sdf.cone((0.0, -0.2, 23.0), (0.0, -0.3, 31.0), 4.6, 4.9)
    chest = sdf.cone((0.0, -0.3, 31.0), (0.0, -0.4, 33.6), 4.9, 3.6)

    def tucked(p):
        # Above the mantle's hem the habit is kept inside the mantle, so no
        # grey breaks out of the oxblood there: the iron dome alone does.
        q = fig.local(p, 'upper')
        return np.minimum(mantle(squash(q)) * KY + TUCK, q[:, 2] - HEM)
    lower_shape('habit', lambda qs, q: torso(qs) * KY, group='habit', blend=1.2)
    fig.part('habit', lambda p: np.maximum(chest(fig.local(p, 'lower_slim')) * KY, tucked(p)), 'lower',
             group='habit', blend=1.2)
    ru, rf = pose.arm
    swung = about(SHOULDER, ru)
    arm_up = fig.segment('arm_up', up.after(swung))
    arm_fore = fig.segment('arm_fore', up.after(Rigid(rf, minus(swung(ELBOW), apply(rf, ELBOW)))))
    a, b = arm_up(SHOULDER), arm_up(ELBOW)
    sleeve = sdf.cone(a, b, 1.95, 1.55)
    fig.part('habit', lambda p: np.maximum(sleeve(p), tucked(p)), 'arm_up',
             bound=(mix(a, b, 0.5), size(minus(b, a)) / 2 + 1.95), group='habit', blend=0.9)
    fig.torus('habit', 'arm_up', arm_up(ELBOW), minus(arm_up(ELBOW), arm_up(SHOULDER)), 1.45, 0.55)
    fig.cone('flesh', 'arm_fore', arm_fore(ELBOW), arm_fore(WRIST), 0.98, 0.7, group='arm', blend=0.4)
    hand = plus(WRIST, times(unit(minus(WRIST, ELBOW)), 1.2))
    fig.ellipsoid('flesh', 'arm_fore', arm_fore(hand), (0.95, 0.75, 1.15), [arm_fore.turn(a) for a in (X, Y, Z)],
                  group='arm', blend=0.4)

    # -- the cincture, the apron, the stole and its medallion, the yoke --
    belt = sdf.torus((0.0, 0.1, 22.6), Z, 4.85, 0.42)
    lower_shape('cord', lambda qs, q: belt(qs) * KY)
    lagged_low = fig.lagged.low_at(18.0)
    fig.segment('cord_end', lagged_low)
    end_top = body.low_at(22.4)(slim((1.2, 4.6 + cloth.front * 0.02, 22.4)))
    end = slim((1.6 + pose.swing[0], 5.4 + cloth.front * 0.45, 15.2))
    fig.capsule('cord', 'cord_end', end_top, lagged_low(end), 0.36)
    fig.sphere('cord', 'cord_end', lagged_low(plus(end, (0.0, 0.0, -0.4))), 0.55)
    lower_shape('apron', lambda qs, q: apron(qs, cloth))
    strap = sdf.torus((0.0, 0.6, 32.4), (0.0, -0.35, 1.0), 2.9, 0.28)
    lower_shape('apron', lambda qs, q: strap(qs) * KY)
    lower_shape('stole', lambda qs, q: stole(qs, cloth))
    medallion(fig, body, cloth)
    yoke = fig.segment('yoke', body.low_at(31.6))
    fig.capsule('stole', 'yoke', yoke(slim((-4.0, -3.7, 31.6))), yoke(slim((4.0, -3.7, 31.6))), 0.38)

    # -- the head, the hood and the mantle --
    fig.ellipsoid('flesh', 'upper', up(HEAD), (2.75, 3.0, 3.45), turned, group='face', blend=0.5)
    fig.ellipsoid('flesh', 'upper', up(JAW), (2.0, 1.9, 1.6), turned, group='face', blend=0.7)
    fig.cone('flesh', 'upper', up((0.0, 3.05, 38.0)), up((0.0, 3.55, 37.0)), 0.45, 0.42, group='face', blend=0.3)
    upper_shape('cloak', hood, (HOOD, 8.5), group='hood', blend=0.8)
    fig.mantle = upper_shape('cloak', lambda qs: mantle(qs) * KY, ((0.0, -0.3, 32.0), 9.0), slimmed=True,
                             group='hood', blend=0.8)
    upper_shape('trim', lambda qs: np.maximum(mantle(qs, 0.12), qs[:, 2] - 30.25) * KY, ((0.0, -0.3, 31.0), 8.6),
                slimmed=True)
    upper_shape('trim', hood_trim, (HOOD, 6.0))

    # -- the face plate, its rivets and its lenses --
    upper_shape('faceplate', graft, (HEAD, 5.0))
    for u0, z0 in ((-0.35, 40.7), (-1.9, 40.6), (-2.55, 38.4), (-2.2, 36.9), (-0.4, 36.7)):
        fig.sphere('rivet', 'upper', up((u0, on_plate(u0, z0), z0)), 0.24)
    eye = (-1.15, on_plate(-1.15, 38.75) + 0.05, 38.75)
    fig.torus('rivet', 'upper', up(eye), up.turn(Y), 0.8, 0.22)
    fig.sphere('lens', 'upper', up(eye), 0.64)
    fig.sphere('lens', 'upper', up((-1.45, 3.15, 36.3)), 0.26)

    # -- the cape and its trim --
    sheath_c = sheath(cloth.cape_legs, (2.6, 2.3))
    fig.cape = lower_shape('cloak', lambda qs, q: cape(qs, q, cloth, sheath_c, 0.32))
    lower_shape('trim', lambda qs, q: cape(qs, q, cloth, sheath_c, 0.45, trim=True))

    # -- the iron arm --
    iron_arm(fig, up)

    # -- the arm on his back --
    back_arm(fig, up)

    # -- the seals, the clasp, the studs and the skull --
    clasp_m = up
    for place, top, c, n, r in seal_places():
        if place == 'belt':
            now, then = body.low_at(top[2]), fig.lagged.low_at(c[2])
        else:
            now, then = up, fig.lagged.upper
        key = f'seal{len(fig.keys)}'
        then = fig.segment(key, then.after(shift(pose.swing)))
        top_m = now(slim(top))
        disc = then(slim(c))
        normal = then.turn(unit((n[0], n[1] / KY, n[2])))
        fig.capsule('cord', key, top_m, then(slim(plus(c, (0.0, 0.0, r - 0.05)))), 0.12)
        index = fig.cylinder('lead', key, minus(disc, times(normal, 0.12)), plus(disc, times(normal, 0.12)), r, 0.06)
        fig.seals[index] = (disc, r)
    ca = (0.0, 0.84, 0.54)
    cc = (0.0, 6.15, 32.8)
    fig.cylinder('brass', 'upper', clasp_m(slim(minus(cc, times(ca, 0.3)))), clasp_m(slim(plus(cc, times(ca, 0.22)))),
                 1.05, 0.14)
    z0 = 12.0
    while z0 < 29.0:
        reach = (4.75 + 0.1 * (z0 - 22.0) if z0 > 22.0
                 else 4.5 + 1.9 * float(swell(min(max((22.0 - z0) / 16.4, 0.0), 1.0)))) + 0.9
        width = 3.1 + 0.07 * (30.5 - z0) - 0.25
        if reach * reach - width * width > 0:
            ahead = math.sqrt(reach * reach - width * width) + cloth.front * min(max((22.0 - z0) / (22.0 - cloth.hem), 0.0), 1.0)
            for s in (-1, 1):
                c = (s * width - cloth.side, ahead, z0)
                stud = body.low_at(z0)
                fig.sphere('brass', 'lower', stud(slim(c)), 0.24)
        z0 += 2.2
    then = fig.segment('skull', fig.lagged.low_at(SKULL[2]).after(shift(pose.swing)))
    s_top = (2.95, math.sqrt(5.75 * 5.75 - 2.95 * 2.95) * KY, 21.8)
    fig.capsule('cord', 'skull', body.low_at(21.8)(s_top), then(plus(SKULL, (0.0, -0.1, 0.75))), 0.12)
    fig.part('skull', lambda p: skull(minus_rows(then.back(p), SKULL)), 'skull', bound=(then(SKULL), 1.6))

    # -- the arc of the blow --
    if pose.arc is not None:
        start, end_, inner_reach, height = pose.arc
        fig.arc = fig.part('arc', lambda p: arc(fig.face.back(p), start, end_, inner_reach, height), 'ground',
                           bound=((0.0, 0.0, height), REACH + 1.0))


def minus_rows(q, c):
    return np.stack([q[:, 0] - c[0], q[:, 1] - c[1], q[:, 2] - c[2]], -1)


def medallion(fig, body, cloth):
    """The stole's medallion: an iron disc, its rim and the Choir's sign
    raised on it in brass, the bars laid by `house.choir_sign`."""
    us = -cloth.side
    tz = min(max((22.0 - ZC) / (22.0 - cloth.hem), 0.0), 1.0)
    vs = 4.5 + 1.9 * float(swell(tz)) + 1.25 + cloth.front * tz
    at = fig.segment('medallion', body.low_at(ZC))
    ahead = at.turn(Y)
    fig.cylinder('plate', 'medallion', at(slim((us, vs - 0.35, ZC))), at(slim((us, vs + 0.05, ZC))), 1.6, 0.15)
    fig.torus('stole', 'medallion', at(slim((us, vs - 0.15, ZC))), ahead, 1.62, 0.2)
    sign = house.choir_sign(5)
    for column in range(5):
        rows = [y for (x, y), what in sign.items() if x == column and what == 'bar']
        if not rows:
            continue
        du = (column - 2) * 0.31
        top = 21.8 - 0.4 * min(rows)
        fig.capsule('stole', 'medallion', at(slim((us + du, vs + 0.12, ZC - 0.95))),
                    at(slim((us + du, vs + 0.12, top))), 0.2)
    ring = at(slim((us, vs + 0.12, ZC + 0.45)))
    torus = sdf.torus(ring, ahead, 0.95, 0.17)
    fig.part('stole', lambda p: np.maximum(torus(p), -(p[:, 2] - ring[2]) + 0.1), 'medallion', bound=(ring, 1.2))


def iron_arm(fig, up):
    """His left arm, iron: a shoulder dome, bands, two pistons, plates, an
    elbow hinge with steel caps and a heavy four-fingered hand."""
    ru, rf = fig.pose.iron
    ua_seg = fig.segment('iron_up', up.after(about(IRON, ru)))
    elbow = plus(IRON, apply(ru, minus(IRON_ELBOW, IRON)))
    fa_seg = fig.segment('iron_fore', up.after(Rigid(rf, minus(elbow, apply(rf, IRON_ELBOW)))))
    shl, up0, elb, wri = IRON, IRON_TOP, IRON_ELBOW, IRON_WRIST
    U, F = ua_seg, fa_seg
    ua = unit(minus(elb, up0))
    nx = times(X, -1.0)
    fig.sphere('gunmetal', 'iron_up', U(shl), 1.95, label='shoulder dome')
    fig.torus('iron', 'iron_up', U(up0), U.turn(ua), 1.32, 0.26, label='arm band')
    fig.cone('gunmetal', 'iron_up', U(up0), U(elb), 1.25, 1.1, label='upper arm')
    fig.box('gunmetal', 'iron_up', U(minus(mix(up0, elb, 0.5), times(X, 1.05))), (0.26, 0.95, 2.2), 0.2,
            [U.turn(row) for row in lay(ua, nx)], label='arm plate')
    for dv in (1.55, -1.55):
        a = plus(up0, (-0.3, dv, -0.4))
        b = plus(elb, (-0.3, dv * 0.9, 1.0))
        fig.capsule('iron', 'iron_up', U(a), U(mix(a, b, 0.55)), 0.34, label='arm piston')
        fig.capsule('steel', 'iron_up', U(a), U(b), 0.23, label='arm rod')
    fig.cylinder('gunmetal', 'iron_up', U(minus(elb, times(X, 1.35))), U(plus(elb, times(X, 1.35))), 1.3, 0.2,
                 label='elbow hinge')
    for s in (-1, 1):
        fig.cylinder('steel', 'iron_up', U(plus(elb, times(X, s * 1.3))), U(plus(elb, times(X, s * 1.5))), 0.65, 0.08,
                     label='elbow cap')
    fa = unit(minus(wri, elb))
    fig.cone('gunmetal', 'iron_fore', F(elb), F(wri), 1.12, 0.92, label='forearm')
    fig.box('gunmetal', 'iron_fore', F(minus(mix(elb, wri, 0.5), times(X, 0.95))), (0.24, 0.8, 1.9), 0.2,
            [F.turn(row) for row in lay(fa, nx)], label='arm plate')
    for s in (0.3, 0.92):
        fig.torus('iron', 'iron_fore', F(mix(elb, wri, s)), F.turn(fa), 1.1 - 0.15 * s, 0.2, label='arm band')
    fig.sphere('iron', 'iron_fore', F(wri), 0.95, label='wrist')
    w_ = unit(cross(fa, X))
    hand = plus(wri, times(fa, 1.6))
    fig.box('gunmetal', 'iron_fore', F(hand), (0.55, 1.25, 1.05), 0.32, [F.turn(row) for row in (X, w_, fa)],
            label='hand')
    for s in (-0.95, -0.32, 0.32, 0.95):
        k0 = plus(plus(hand, times(fa, 1.05)), times(w_, s))
        k1 = plus(plus(plus(k0, times(fa, 1.35)), times(X, 0.2)), times(w_, s * 0.25))
        k2 = plus(plus(k1, times(fa, 0.8)), times(X, 0.85))
        fig.sphere('steel', 'iron_fore', F(k0), 0.5, label='knuckle')
        fig.capsule('gunmetal', 'iron_fore', F(k0), F(k1), 0.36, label='hand')
        fig.sphere('steel', 'iron_fore', F(k1), 0.45, label='knuckle')
        fig.capsule('gunmetal', 'iron_fore', F(k1), F(k2), 0.31, label='hand')
    t0 = plus(minus(hand, times(w_, 1.2)), times(fa, 0.25))
    t1 = plus(plus(minus(t0, times(w_, 0.6)), times(fa, 1.1)), times(X, 0.45))
    fig.capsule('gunmetal', 'iron_fore', F(t0), F(t1), 0.36, label='hand')


def back_arm(fig, up):
    """The gunmetal arm from a housing between his shoulders: hinges with
    steel caps, two pistons, plates, a turning wrist and a three-jawed
    grabber; its conduit over his left shoulder blade to the iron shoulder."""
    pose = fig.pose
    H = fig.segment('back', up.after(shift(pose.back)))
    B = fig.segment('back_arm', up.after(back_turn(pose)))
    hs, sh, el, wr = HOUSING, BACK_SHOULDER, BACK_ELBOW, BACK_WRIST
    fig.box('gunmetal', 'back', H(hs), (1.5, 0.9, 1.4), 0.4, [H.turn(a) for a in (X, Y, Z)], label='housing')
    for du, dz in ((-0.95, 0.85), (0.95, 0.85), (-0.95, -0.85), (0.95, -0.85)):
        fig.sphere('steel', 'back', H(plus(hs, (du, -0.92, dz))), 0.2, label='housing stud')
    hinge = unit(cross(minus(el, sh), minus(wr, el)))
    ub, fb = unit(minus(el, sh)), unit(minus(wr, el))
    for j, r in ((sh, 1.3), (el, 1.25)):
        fig.cylinder('gunmetal', 'back_arm', B(minus(j, hinge)), B(plus(j, hinge)), r, 0.18, label='back hinge')
        for s in (-1, 1):
            fig.cylinder('steel', 'back_arm', B(plus(j, times(hinge, s * 0.95))), B(plus(j, times(hinge, s * 1.18))),
                         0.62, 0.06, label='back cap')
    points = [H(plus(hs, (-1.5, -0.3, 0.2))), H((-2.6, -4.9, 33.6)), H((-4.9, -4.0, 32.6)),
              up(plus(IRON, (0.6, -1.5, 0.3)))]
    for a, b in zip(points[:-1], points[1:]):
        fig.capsule('gunmetal', 'back', a, b, 0.42, group='conduit', blend=0.2, label='conduit')
    for c in points[1:-1]:
        fig.sphere('iron', 'back', c, 0.55, label='conduit clamp')
    fig.cone('gunmetal', 'back_arm', B(sh), B(el), 1.08, 0.9, label='back arm')
    fig.box('gunmetal', 'back_arm', B(plus(mix(sh, el, 0.5), times(X, 0.95))), (0.24, 0.95, 3.0), 0.2,
            [B.turn(row) for row in lay(ub, X)], label='back plate')
    side = unit(cross(ub, hinge))
    for s in (1, -1):
        a = plus(plus(plus(sh, times(hinge, s * 1.05)), times(side, 0.5)), times(ub, 0.9))
        b = minus(plus(plus(el, times(hinge, s * 1.05)), times(side, 0.5)), times(ub, 1.2))
        fig.capsule('iron', 'back_arm', B(a), B(mix(a, b, 0.55)), 0.27, label='back piston')
        fig.capsule('steel', 'back_arm', B(a), B(b), 0.15, label='back rod')
    fig.cone('gunmetal', 'back_arm', B(el), B(wr), 0.9, 0.74, label='back arm')
    fig.box('gunmetal', 'back_arm', B(plus(mix(el, wr, 0.5), (0.0, 0.0, 0.6))), (0.7, 0.2, 2.2), 0.18,
            [B.turn(row) for row in lay(fb, hinge)], label='back plate')
    fig.torus('iron', 'back_arm', B(mix(el, wr, 0.3)), B.turn(fb), 0.78, 0.18, label='back band')
    gax = unit(plus(fb, (0.0, 0.0, -BACK_DROOP)))
    fig.cylinder('iron', 'back_arm', B(minus(wr, times(fb, 0.5))), B(plus(wr, times(gax, 0.9))), 0.9, 0.15,
                 label='back wrist')
    hub = plus(wr, times(gax, 1.35))
    fig.cylinder('gunmetal', 'back_arm', B(plus(wr, times(gax, 0.85))), B(plus(hub, times(gax, 0.25))), 1.3, 0.2,
                 label='grabber hub')
    e1 = unit(cross(gax, hinge))
    e2 = cross(gax, e1)
    for th in (0.35, 0.35 + 2.094, 0.35 + 4.189):
        rd = plus(times(e1, math.cos(th)), times(e2, math.sin(th)))
        b0 = plus(plus(hub, times(gax, 0.25)), times(rd, 0.9))
        k1 = plus(plus(b0, times(gax, 1.7)), times(rd, 0.8))
        t1 = minus(plus(k1, times(gax, 1.4)), times(rd, 1.1 + pose.jaws))
        fig.cone('gunmetal', 'back_arm', B(b0), B(k1), 0.47, 0.39, group='jaws', blend=0.1, label='jaw')
        fig.cone('steel', 'back_arm', B(k1), B(t1), 0.39, 0.16, group='jaws', blend=0.1, label='jaw tip')
        fig.sphere('iron', 'back_arm', B(k1), 0.46, label='jaw knuckle')


# ---- his cloth and his head, in his frame at rest ----

C13, S13 = math.cos(1.3), math.sin(1.3)
C06, S06 = math.cos(0.6), math.sin(0.6)
C04, S04 = math.cos(0.4), math.sin(0.4)


def sheath(legs, radii):
    """The cloth's tent over each leg in `legs`: a smooth union of
    capsules round the thigh and the shin, or None."""
    if not legs:
        return None
    shapes = []
    for hip, knee, ankle in legs:
        shapes.append(sdf.capsule(hip, knee, radii[0]))
        shapes.append(sdf.capsule(knee, ankle, radii[1]))

    def distance(q):
        d = shapes[0](q)
        for shape in shapes[1:]:
            d = sdf.smooth(d, shape(q), 0.6)
        return d
    return distance


def skirt(qs, cloth):
    """The habit's skirt, solid, its folds and its split (the mockup's)."""
    u, v, z = qs[:, 0], qs[:, 1], qs[:, 2]
    top, bot = 22.0, cloth.hem
    t = sdf.clamp((top - z) / (top - bot))
    rad = 4.5 + 1.9 * swell(t)
    sv = 1.0 + cloth.deep * t
    c, s, rr = heading(u, (v - cloth.front * t) / sv)
    c4, s4 = turns(c, s, 4)
    c9, s9 = turns(c, s, 9)
    sa, ca = s9 * C13 + c9 * S13, c9 * C13 - s9 * S13
    b = 0.8 * s4
    fold = sa * wave(b + HALF_PI) + ca * wave(b)
    folds = (0.3 + 0.38 * t) * fold * soft(t)
    d = (rr - rad - folds) / np.sqrt(sv)
    d = np.maximum(d, np.maximum(z - top - 2.0, bot - z))
    gap = cloth.open0 + (cloth.stop - z) * cloth.slope
    slot = np.maximum(np.abs(u - cloth.lead * 0.55) - gap, -(v - 1.5))
    d = np.maximum(d, -np.where(z < cloth.stop, slot, 9.0))
    return d * KY


def apron(qs, cloth):
    u, v, z = qs[:, 0], qs[:, 1], qs[:, 2]
    t = sdf.clamp((22.0 - z) / (22.0 - cloth.hem))
    rad = np.where(z > 22.0, 4.75 + 0.1 * (z - 22.0), 4.5 + 1.9 * swell(t)) + 0.55
    dv = v - cloth.front * t
    rr = np.sqrt(u * u + dv * dv)
    d = np.maximum(np.abs(rr - rad) - 0.32, np.abs(u + cloth.side) - (3.1 + 0.07 * (30.5 - z)))
    d = np.maximum(d, np.maximum(z - 30.5, 10.5 - z))
    return np.maximum(d, -(v - 1.0)) * KY


def stole(qs, cloth):
    u, v, z = qs[:, 0], qs[:, 1], qs[:, 2]
    t = sdf.clamp((22.0 - z) / (22.0 - cloth.hem))
    rad = np.where(z > 22.0, 4.75 + 0.1 * (z - 22.0), 4.5 + 1.9 * swell(t)) + 0.95
    dv = v - cloth.front * t
    rr = np.sqrt(u * u + dv * dv)
    d = np.maximum(np.abs(rr - rad) - 0.2, np.abs(u + cloth.side) - 0.62)
    d = np.maximum(d, np.maximum(z - 33.0, 21.6 - z))
    return np.maximum(d, -(v - 1.0)) * KY


def cape_half(z):
    """The cape's opening each side of ahead, radians: wide where the arms
    hang, narrowing below them to the hem."""
    s = sdf.clamp((17.0 - z) / (17.0 - CAPE_BOT))
    return np.where(z > 17.0, 1.80 - 0.37 * sdf.clamp((31.0 - z) / 14.0), 1.43 - 0.5 * s)


def cape_hem(u, dv, cloth):
    """The cape's hem's height under (u, dv), the bell's units: `CAPE_BOT`,
    lifted toward his back by `cape_rise` when it streams."""
    if not cloth.cape_rise:
        return CAPE_BOT
    c, _, _ = heading(u, dv)
    return CAPE_BOT + cloth.cape_rise * sdf.clamp(-c)


def cape_fields(qs, cloth):
    """The cape's height, its bell's reach and surface there, how far a
    point stands inside its opening (positive inside) and its hem's height
    there, the bell's units."""
    u, v, z = qs[:, 0], qs[:, 1], qs[:, 2]
    t = sdf.clamp((31.0 - z) / (31.0 - CAPE_BOT))
    rad = 5.1 + 2.1 * flare(t)
    sv = 1.0 + cloth.cape_deep * t
    dv = (v - cloth.cape_front * t) / sv
    c, s, rr = heading(u, dv)
    c7, s7 = turns(c, s, 7)
    folds = (0.22 + 0.35 * t) * (s7 * C06 + c7 * S06) * soft(t)
    half = cape_half(z)
    inside = wave(half) * dv - wave(half + HALF_PI) * np.abs(u)
    return z, rr, rad + folds, inside, cape_hem(u, dv, cloth)


def cape(qs, q, cloth, tent, thick, trim=False):
    z, rr, surface, inside, hem = cape_fields(qs, cloth)
    solid = (rr - surface) * KY
    if tent is not None:
        solid = sdf.smooth(solid, tent(q), 1.2)
    d = np.abs(solid) - thick * KY
    d = np.maximum(d, np.maximum(z - CAPE_TOP, hem - z) * KY)
    d = np.maximum(d, inside * KY)
    if trim:
        edge = -inside
        band = np.minimum(np.abs(edge - 0.32) - 0.32, np.abs(z - hem - 0.42) - 0.42)
        d = np.maximum(d, band * KY)
    return d


def mantle(qs, grow=0.0):
    """The domed mantle over his shoulders, in its slimmed units."""
    u, v, z = qs[:, 0], qs[:, 1], qs[:, 2]
    dv = v + 0.3
    c, s, _ = heading(u, dv)
    c9, s9 = turns(c, s, 9)
    low = sdf.clamp((33.0 - z) / 3.5)
    rx = 7.0 + grow + 0.16 * (s9 * C04 + c9 * S04) * low
    a, b, h = u / rx, dv / rx, (z - HEM) / (6.8 + grow)
    return np.maximum((np.sqrt(a * a + b * b + h * h) - 1.0) * 6.8, HEM - z)


def hood_shell(q, outer_radii):
    h = minus_rows(q, HOOD)
    outer = (ell(h, outer_radii) - 1.0) * outer_radii[0]
    inner_ = (ell(h, (3.05, 3.4, 3.35)) - 1.0) * 3.05
    shell = np.maximum(outer, -inner_)
    zt = np.minimum(np.maximum(h[:, 2] / 2.2, -1.0), 1.0)
    halfw = np.where(h[:, 2] > 0, 2.35 * np.sqrt(np.maximum(1.0 - zt * zt, 0.0)), 2.35)
    gap = np.maximum(-(h[:, 1] - 0.9), np.abs(h[:, 0]) - halfw)
    gap = np.maximum(gap, -h[:, 2] - 4.4)
    return np.maximum(shell, -gap), h, gap


HOOD_TIP = sdf.cone(plus(HOOD, (0.0, -2.4, 0.9)), plus(HOOD, (0.0, -6.3, -0.9)), 1.9, 0.3)


def hood(q):
    shell, _, _ = hood_shell(q, (3.75, 4.05, 3.95))
    return sdf.smooth(shell, HOOD_TIP(q), 0.9)


def hood_trim(q):
    shell, h, gap = hood_shell(q, (3.9, 4.2, 4.1))
    return np.maximum(shell, np.maximum(np.abs(gap - 0.25) - 0.25, h[:, 2] - 2.4))


def on_plate(u, z):
    zz = (z - HEAD[2]) / 3.7
    return HEAD[1] + 3.25 * math.sqrt(max(1.0 - (u / 3.0) * (u / 3.0) - zz * zz, 0.0))


def graft(q):
    """The iron plate over the left half of his face and jaw."""
    h = minus_rows(q, HEAD)
    d = np.maximum((ell(h, (3.0, 3.25, 3.7)) - 1.0) * 3.0, np.abs(h[:, 2] - 0.1) - 2.55)
    d = np.maximum(d, -(h[:, 1] - 0.6))
    j = minus_rows(q, JAW)
    jaw = np.maximum((ell(j, (2.25, 2.15, 1.85)) - 1.0) * 2.0, j[:, 2] - 1.0)
    return np.maximum(np.minimum(d, jaw), h[:, 0] + 0.15)


def skull(q):
    """A small skull, `q` from its centre in his frame."""
    d = (ell(q, (0.8, 0.95, 0.82)) - 1.0) * 0.8
    face = (ell(minus_rows(q, (0.0, 0.45, -0.45)), (0.62, 0.55, 0.5)) - 1.0) * 0.5
    d = sdf.smooth(d, face, 0.25)
    qb = minus_rows(q, (0.0, 0.42, -1.0))
    ox, oy, oz = np.abs(qb[:, 0]) - 0.42, np.abs(qb[:, 1]) - 0.32, np.abs(qb[:, 2]) - 0.22
    a, b, c = np.maximum(ox, 0.0), np.maximum(oy, 0.0), np.maximum(oz, 0.0)
    jaw = np.sqrt(a * a + b * b + c * c) + np.minimum(np.maximum(ox, np.maximum(oy, oz)), 0.0) - 0.1
    d = sdf.smooth(d, jaw, 0.15)
    for s in (-1, 1):
        d = np.maximum(d, -(sdf.length(minus_rows(q, (0.3 * s, 0.85, -0.15))) - 0.25))
    return np.maximum(d, -(sdf.length(minus_rows(q, (0.0, 0.98, -0.52))) - 0.13))


def arc(q, start, end, inner_reach, height):
    """The blow's pale arc: a thin flat crescent at `height` from bearing
    `start` to `end` (radians toward his right), out to 34 px of ground,
    from the hand's reach at `end` narrowing to a sliver at `start`."""
    u, v, z = q[:, 0], q[:, 1], q[:, 2]
    middle, half = (start + end) / 2, abs(start - end) / 2
    cm, sm = math.cos(middle), math.sin(middle)
    across, ahead = u * cm - v * sm, u * sm + v * cm
    sector = np.abs(across) * math.cos(half) - ahead * math.sin(half)
    rr = np.sqrt(u * u + v * v)
    turned = bearing(u, v)
    t = sdf.clamp((turned - end) / (start - end))
    reach_in = inner_reach + (REACH - 1.4 - inner_reach) * t
    ring = np.maximum(reach_in - rr, rr - REACH)
    flat = np.abs(z - height) - 0.3
    return np.maximum(np.maximum(sector, ring) * 0.45, flat)


# ---- drawing ----


def span(frame, names):
    """Each texel's move along its ramp that turns `ink`'s whole steps into
    its material's fractional span: the level `ink` gives it, the same way."""
    out = np.zeros((frame.height, frame.width))
    level = ink.lit(frame)
    view = frame.view_normal()
    light = frame.light
    for name in sorted(set(names[frame.hit].tolist())):
        if name not in LOOKS:
            continue
        ramp, lo, hi, grain, scale, gloss, glow = LOOKS[name]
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


def sign_cells():
    """The Choir's sign across the cape's back: `house.choir_sign`'s cells,
    each 0.52 units across and 0.6 high, its foot at 24.4 units."""
    cells = np.zeros((8, 7), bool)
    for (x, y) in house.choir_sign(7):
        cells[y, x] = True
    return cells


SIGN = sign_cells()


def paint(fig, frame, names):
    """The builder's marks over `ink`'s levels: the face's eyes, brow,
    mouth, stubble and seam; the apron's stain; the sign and the brass
    thread on the cape; the iron's grime, runs and scuffs; the plate's
    seam; each seal's stamp; the skull's sockets, nose and teeth; old stains
    low on the cape; the arc's leading half lighter."""
    hit = frame.hit
    q = frame.point
    u, v, z = q[..., 0], q[..., 1], q[..., 2]
    d = span(frame, names)
    painted = np.full(names.shape, '', dtype=object)
    part = frame.part
    pose = fig.pose
    fl = hit & (names == 'flesh') & (z > 33.5)
    if fl.any():
        d[fl & (z > 38.0) & (z < 39.6) & (np.abs(np.abs(u) - 1.15) < 0.75)] -= 1.4
        d[fl & (z >= 39.6)] -= 0.7
        d[fl & (np.abs(z - 35.85) < 0.16) & (np.abs(u) < 0.95)] -= 1.6
        d[fl & (z < 36.6) & (ink.fbm(q, 4.0, 41) > 0.55)] -= 0.45
        d[fl & (z > 36.0) & (z < 41.0) & (np.abs(u + 0.2) < 0.32)] -= 1.2
    ap = hit & (names == 'apron')
    if ap.any():
        stain = ap & (z < 12.6 + 1.2 * ink.fbm(q, 0.8, 3)) & (ink.fbm(q, 1.9, 5) > 0.56)
        painted[stain] = 'stain'
    cape = hit & (part == fig.cape)
    if cape.any():
        back = cape & (v < -2.4)
        x = np.floor((u + 3.5 * 0.52) / 0.52).astype(np.int64)
        y = np.floor((24.4 + 8 * 0.6 - z) / 0.6).astype(np.int64)
        inside = (x >= 0) & (x < 7) & (y >= 0) & (y < 8)
        sign = np.zeros(names.shape, bool)
        sign[inside] = SIGN[y[inside], x[inside]]
        painted[back & sign] = 'thread'
        cloth = pose.cloth
        t = sdf.clamp((31.0 - z) / (31.0 - CAPE_BOT))
        dv = (v / KY - cloth.cape_front * t) / (1.0 + cloth.cape_deep * t)
        half = cape_half(z)
        edge = -(wave(half) * dv - wave(half + HALF_PI) * np.abs(u))
        hem = cape_hem(u, dv, cloth) + 1.2
        line = cape & (z < 29.3) & (((edge > 1.0) & (edge < 1.28)) | ((z > hem) & (z < hem + 0.28)))
        painted[line] = 'thread'
        d[cape & (z < 13.0) & (ink.fbm(q, 1.2, 53) > 0.6)] -= 0.7
    if fig.mantle is not None:
        painted[hit & (part == fig.mantle) & (z > 30.55) & (z < 30.8)] = 'thread'
    metal = hit & np.isin(names, ('gunmetal', 'steel', 'iron', 'faceplate', 'rivet'))
    if metal.any():
        grime = ink.fbm(q, 0.55, 81)
        d[metal & (grime > 0.57)] -= 0.65
        d[metal & (grime > 0.67)] -= 0.5
        runs = ink.fbm(q * np.array([1.0, 1.0, 0.18]), 0.8, 83)
        d[metal & (runs > 0.62)] -= 0.6
        d[metal & (ink.fbm(q, 1.1, 87) > 0.66) & (grime < 0.6)] += 0.9
    fp = hit & (names == 'faceplate')
    if fp.any():
        d[fp & (ink.fbm(q, 2.5, 51) > 0.62)] -= 0.8
        d[fp & (np.abs(z - 37.25) < 0.11)] -= 1.3
    for index, (centre, r) in fig.seals.items():
        on = hit & (part == index)
        if on.any():
            p = frame.model_point
            dx, dy, dz = p[..., 0] - centre[0], p[..., 1] - centre[1], p[..., 2] - centre[2]
            reach = np.sqrt(dx * dx + dy * dy + dz * dz)
            d[on & (np.abs(reach - r * 0.52) < 0.13)] -= 1.6
    sk = hit & (names == 'skull')
    if sk.any():
        qs = q - np.array(SKULL)
        for s in (-1, 1):
            a, b, c = qs[..., 0] - 0.3 * s, qs[..., 1] - 0.85, qs[..., 2] + 0.15
            painted[sk & (a * a + b * b + c * c < 0.36 * 0.36)] = 'socket'
        a, b, c = qs[..., 0], qs[..., 1] - 0.98, qs[..., 2] + 0.52
        painted[sk & (a * a + b * b + c * c < 0.22 * 0.22)] = 'socket'
        d[sk & (np.abs(qs[..., 2] + 0.86) < 0.07) & (qs[..., 1] > 0.5)] -= 1.6
    if fig.arc is not None:
        on = hit & (part == fig.arc)
        start, end, _, _ = pose.arc
        t = sdf.clamp((bearing(u, v) - end) / (start - end))
        d[on & (t > 0.45)] -= 0.7
        d[on & (t <= 0.45)] += 0.3
    seam = proud_edges(fig, frame) & ~np.isin(names, ('lens', 'steel'))
    painted[seam] = 'seam'
    fig.seams = int(np.count_nonzero(seam))
    return d, painted


def neighbour(a, dy, dx, fill):
    """`a` read at each texel's neighbour (dy, dx) away, `fill` past the edge."""
    height, width = a.shape[:2]
    out = np.full_like(a, fill)
    out[max(0, -dy):min(height, height - dy), max(0, -dx):min(width, width - dx)] = \
        a[max(0, dy):min(height, height + dy), max(0, dx):min(width, width + dx)]
    return out


def proud_edges(fig, frame):
    """The texels a part of his iron limbs stands in front of, by `PROUD`
    units or more, on another part: `ink`'s line where one part stands in
    front of another, for the limbs' bands, pistons, plates, caps and
    knuckles, which stand too little proud for `ink`'s own."""
    limb = np.isin(frame.part, sorted(i for i, label in fig.labels.items() if label not in FLUSH))
    edges = np.zeros(frame.hit.shape, bool)
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        nearer = neighbour(frame.depth, dy, dx, np.inf) < frame.depth - PROUD
        other = neighbour(frame.part, dy, dx, -1)
        edges |= frame.hit & neighbour(limb, dy, dx, False) & (other != frame.part) & nearer
    return edges


def draw(job):
    """One frame, as `draw_all` asks for it: (image, normal map, glow, notes)."""
    clip_name, k, facing = job
    clip = CLIPS[clip_name]
    pose, lag = POSES[clip_name][k]
    fig = Figure(facing, pose, lag)
    frame = sdf.trace(fig.model, clip.size, clip.anchor, texels=TEXELS)
    frame.model_point = frame.point
    frame.point = fig.texture(frame)
    image, normal, glow = ink.ink(frame, MATERIALS, OUTLINE, paint=lambda f, n: paint(fig, f, n))
    notes = {'arc': None, 'habit': habit_over_hem(fig, frame), 'parts': part_texels(fig, frame, image),
             'seams': fig.seams}
    if fig.arc is not None:
        on = frame.hit & (frame.part == fig.arc)
        if on.any():
            p = frame.model_point[on]
            notes['arc'] = float(np.sqrt(p[:, 0] * p[:, 0] + p[:, 1] * p[:, 1]).max())
    return shade_under(image, clip), normal, glow, notes


def part_texels(fig, frame, image):
    """How many texels each labelled part of his iron limbs draws in its own
    material's steps: its ink, creases and any other part's steps left out."""
    code = (image[..., 0].astype(np.int64) * 65536 + image[..., 1].astype(np.int64) * 256
            + image[..., 2].astype(np.int64))
    own = {}
    counts = {}
    for index, label in sorted(fig.labels.items()):
        name = frame.materials[index]
        if name not in own:
            m = MATERIALS[name]
            steps = [colour.rgba(c) for c in m.ramp[m.lo:m.hi + 1]]
            own[name] = np.isin(code, [r * 65536 + g * 256 + b for r, g, b, _ in steps])
        on = frame.hit & (frame.part == index) & own[name]
        counts[label] = counts.get(label, 0) + int(np.count_nonzero(on))
    return counts


def habit_over_hem(fig, frame):
    """How many texels of the grey habit, its sleeve's included, show above
    the mantle's hem in his upper body's frame: there the oxblood mantle
    covers it, so each is grey breaking out of the mantle."""
    names = np.array(list(frame.materials) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.materials))]
    habit = frame.hit & (names == 'habit')
    if not habit.any():
        return 0
    q = fig.body.upper.back(frame.model_point[habit])
    return int(np.count_nonzero(q[:, 2] > HEM + 0.05))


def shade_under(image, clip):
    """The shade on the ground under him, where nothing of him is drawn."""
    height, width = image.shape[:2]
    rows, columns = np.mgrid[0:height, 0:width]
    ax, ay = clip.anchor[0] * TEXELS, clip.anchor[1] * TEXELS
    rx, ry = SHADE_R[0] * TEXELS, SHADE_R[1] * TEXELS
    dx, dy = (columns + 0.5 - ax) / rx, (rows + 0.5 - ay) / ry
    under = (dx * dx + dy * dy <= 1.0) & (image[..., 3] == 0)
    out = image.copy()
    out[under] = SHADE
    return out


# ---- checks ----


def jobs():
    return [(clip_name, k, facing) for clip_name, clip in CLIPS.items() for facing in FACINGS
            for k in range(clip.count)]


def pose_problems():
    """What the poses get wrong before anything is drawn: a leg that cannot
    reach its foot, a print off the stride's numbers, a head that rises and
    falls more than three texels through the walk; and in the sprint a
    planted print that does not move back by its pace in a frame, a foot on
    the ground in its flight or within a px of it, a head that rises and
    falls more than three texels or as much as his hips."""
    wrong = []
    for clip_name in ('walk', 'sprint', 'strike'):
        for k, (pose, _) in enumerate(POSES[clip_name]):
            if pose.legs is None:
                continue
            for s in (1, -1):
                hip, knee, ankle, _ = pose.legs[s]
                past = size(minus(ankle, hip)) - (THIGH + SHIN)
                if past > 1e-6:
                    wrong.append(f'{clip_name} frame {k}: the {"right" if s > 0 else "left"} leg falls '
                                 f'{past:.2f} units short of its foot')
    heads = []
    for k, (pose, _) in enumerate(POSES['walk']):
        right = k < 3
        for s in (1, -1):
            planted = right if s > 0 else not right
            if planted:
                foot = pose.legs[s][3]
                at = foot(PRINT[s])
                want = STRIDE[k % 3] * G
                if abs(at[1] - want) > 1e-6 and k % 3 == 1:
                    wrong.append(f'walk frame {k}: the planted print stands at {at[1] / G:.2f} px, '
                                 f'not {STRIDE[k % 3]}')
                ends = foot(HEEL[s]) if k % 3 == 0 else foot(TIP[s]) if k % 3 == 2 else foot(PRINT[s])
                lo = (want - 2.7) if k % 3 == 0 else (want + 2.7) if k % 3 == 2 else want
                if abs(ends[1] - lo) > 1e-6:
                    wrong.append(f'walk frame {k}: the planted foot rolls on {ends[1] / G:.2f} px, '
                                 f'not {lo / G:.2f}')
        heads.append(upper_rigid(pose)(HEAD)[2])
    if max(heads) - min(heads) > 1.0 + 1e-9:
        wrong.append(f'walk: the head rises and falls {max(heads) - min(heads):.2f} px, past three texels')
    return wrong + sprint_problems() + back_arm_problems()


def sprint_problems():
    """The sprint's stride before it is drawn: the planted print, which
    rolls from the heel to the toe, moves back by the sprint's pace in a
    frame, so it holds on the ground at 252 px a second; both feet a px or
    more off the ground in each frame of the flight; the head rising and
    falling within three texels and less than his hips."""
    wrong = []
    pace = SPRINT * CLIPS['sprint'].ms / 1000.0
    if abs(RUN_PLANT[0] - RUN_PLANT[1] - pace) > 1e-9:
        wrong.append(f'sprint: the planted print moves {RUN_PLANT[0] - RUN_PLANT[1]:.2f} px of ground a frame, '
                     f'not the pace\'s {pace:.2f}')
    heads, hips = [], []
    for k, (pose, _) in enumerate(POSES['sprint']):
        for s in (1, -1):
            foot = pose.legs[s][3]
            i = (k - (0 if s > 0 else 4)) % 8
            if i < 2:
                pivot = (HEEL, TIP)[i][s]
                at, want = foot(pivot), RUN_PLANT[i] * G + (-2.7, 2.7)[i]
                if abs(at[1] - want) > 1e-6 or abs(at[2] - pivot[2]) > 1e-6:
                    wrong.append(f'sprint frame {k}: the planted foot rolls on {at[1] / G:.2f} px, '
                                 f'not {want / G:.2f}')
            elif k % 4 > 1:
                low = min(foot(HEEL[s])[2], foot(TIP[s])[2]) - HEEL[s][2]
                if low < 1.0:
                    wrong.append(f'sprint frame {k}: the {"right" if s > 0 else "left"} foot flies '
                                 f'{low:.2f} px off the ground')
        heads.append(upper_rigid(pose)(HEAD)[2])
        hips.append(body_rigid(pose)(HIP[1])[2])
    bob, rise = max(heads) - min(heads), max(hips) - min(hips)
    if bob > 1.0 + 1e-9 or bob >= rise:
        wrong.append(f'sprint: the head rises and falls {bob:.2f} px and his hips {rise:.2f}')
    return wrong


def back_arm_problems():
    """The arm on his back read on the frame in every pose and facing: its
    elbow bent at least 20 degrees off straight and off folded flat, its
    wrist two px or more off the upper arm's line, so it never folds end-on
    into one straight bar."""
    wrong = []
    for clip_name, poses in POSES.items():
        for k, (pose, _) in enumerate(poses):
            for facing in FACINGS:
                arm = Maps(facing_rigid(facing), pose).upper.after(back_turn(pose))
                (sx, sy), (ex, ey), (wx, wy) = (on_screen(arm(p)) for p in (BACK_SHOULDER, BACK_ELBOW, BACK_WRIST))
                ax, ay, bx, by = ex - sx, ey - sy, wx - ex, wy - ey
                la, lb = math.hypot(ax, ay), math.hypot(bx, by)
                bend = math.degrees(math.acos(max(-1.0, min(1.0, -(ax * bx + ay * by) / (la * lb)))))
                t = max(0.0, min(1.0, ((wx - sx) * ax + (wy - sy) * ay) / (la * la)))
                off = math.hypot(wx - sx - ax * t, wy - sy - ay * t)
                if not 20.0 <= bend <= 160.0 or off < 2.0:
                    wrong.append(f'{clip_name}_{facing} frame {k}: the arm on his back bends {bend:.0f} degrees '
                                 f'on the frame, its wrist {off:.1f} px off its upper arm\'s line')
    return wrong


def problems(drawn):
    """What is wrong with the drawn frames, empty when nothing is."""
    allowed = {colour.rgba(c) for c in PALETTE}
    lens = {colour.rgba(c) for c in LENS}
    wrong = []
    showing = {}
    for (clip_name, k, facing), (image, normal, glow, notes) in drawn.items():
        where = f'{clip_name}_{facing} frame {k}'
        clip = CLIPS[clip_name]
        width, height = clip.size[0] * TEXELS, clip.size[1] * TEXELS
        if image.shape != (height, width, 4):
            wrong.append(f'{where}: {image.shape[1]} x {image.shape[0]}, not {width} x {height}')
            continue
        opaque = image[..., 3] >= 128
        if not ink.clear_border(np.where(opaque[..., None], image, 0), 2):
            wrong.append(f'{where}: an opaque texel within two of its border')
        drawn_ = image[..., 3] > 0
        colours = {tuple(int(c) for c in pixel) for pixel in np.unique(image[drawn_], axis=0).tolist()}
        off = sorted(colours - allowed)
        if off:
            wrong.append(f'{where}: {len(off)} colours off the palette, the first {off[0]}')
        cyan = np.zeros(drawn_.shape, bool)
        for c in lens:
            cyan |= (image[..., 0] == c[0]) & (image[..., 1] == c[1]) & (image[..., 2] == c[2]) & drawn_
        if (cyan & ~glow).any():
            wrong.append(f'{where}: {int(np.count_nonzero(cyan & ~glow))} texels off the lenses in their colours')
        if (glow & ~cyan).any():
            wrong.append(f'{where}: a lens texel out of the mask\'s colours')
        showing.setdefault((clip_name, facing), []).append(bool(cyan.any()))
        if notes['arc'] is not None and abs(notes['arc'] - REACH) > G / TEXELS:
            wrong.append(f'{where}: its arc reaches {notes["arc"] / G:.2f} px of ground, not 34')
        if clip_name == 'strike' and k in (1, 2) and notes['arc'] is None:
            wrong.append(f'{where}: no arc drawn')
        if notes['habit']:
            wrong.append(f'{where}: {notes["habit"]} texels of the habit show above the mantle\'s hem')
    for (clip_name, facing), shown in showing.items():
        if facing in ('s', 'sw', 'w') and not all(shown):
            wrong.append(f'{clip_name}_{facing}: the lenses do not show in frames '
                         f'{[k for k, on in enumerate(shown) if not on]}')
    return wrong + iron_problems(drawn)


def iron_problems(drawn):
    """His iron limbs at 1x: iron, gunmetal and steel on steps of their own,
    low to high; ink in every frame where their parts stand in front; and each
    working part drawn in its own steps, two texels or more: the arm's in
    every idle frame and in a frame of the walk and of the strike, in each
    facing that shows its outer side or front, the boots' in a frame of some
    clip in each facing that shows their fronts."""
    wrong = []
    iron, body, steel = (MATERIALS[name] for name in ('iron', 'gunmetal', 'steel'))
    if not (iron.hi < body.lo and body.hi < steel.lo):
        wrong.append(f'iron {iron.lo}-{iron.hi}, gunmetal {body.lo}-{body.hi} and steel {steel.lo}-{steel.hi} '
                     f'share steps of the ramp')
    parts = {}
    for (clip_name, k, facing), (_, _, _, notes) in drawn.items():
        parts.setdefault((clip_name, facing), []).append(notes['parts'])
        if not notes['seams']:
            wrong.append(f'{clip_name}_{facing} frame {k}: no ink where his iron limbs\' parts stand in front')
    for facing in ARM_SHOWN:
        for clip_name in CLIPS:
            frames = parts.get((clip_name, facing), [])
            for label in ARM_PARTS:
                counts = [f.get(label, 0) for f in frames]
                shown, where = (min(counts), 'in a frame') if clip_name == 'idle' else (max(counts), 'at most')
                if frames and shown < 2:
                    wrong.append(f'{clip_name}_{facing}: the iron arm\'s {label} draws {shown} texels in its own '
                                 f'steps {where}')
    for facing in BOOTS_SHOWN:
        frames = [f for clip_name in CLIPS for f in parts.get((clip_name, facing), [])]
        for label in BOOT_PARTS:
            shown = max(f.get(label, 0) for f in frames) if frames else 2
            if shown < 2:
                wrong.append(f'{facing}: the boots\' {label} draws {shown} texels in its own steps at most')
    return wrong


# ---- writing ----


def write(drawn, out):
    sprites = out / 'assets' / 'sprites' / 'sexton'
    clips = out / 'assets' / 'animations' / 'sexton'
    clips.mkdir(parents=True, exist_ok=True)
    for clip_name, clip in CLIPS.items():
        for facing in FACINGS:
            made = [drawn[clip_name, k, facing] for k in range(clip.count)]
            image = np.concatenate([m[0] for m in made], 1)
            normal = np.concatenate([m[1] for m in made], 1)
            name = f'{clip_name}_{facing}'
            ink.write(sprites / f'{name}.png', image, normal)
            (clips / f'{name}.json').write_bytes(sheet.clip(f'sexton_{name}', clip.count, clip.ms, clip.looping))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    wrong = pose_problems()
    if not wrong:
        work = jobs()
        drawn = dict(zip(work, sdf.draw_all(draw, work)))
        wrong = problems(drawn)
    if wrong:
        for line in wrong:
            print(f'sexton: {line}', file=sys.stderr)
        return 1
    write(drawn, args.out)
    print(f'wrote {len(FACINGS) * len(CLIPS)} sheets, their normal maps and clips to {args.out / "assets"}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
