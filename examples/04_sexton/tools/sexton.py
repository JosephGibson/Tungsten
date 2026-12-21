"""The Sexton's body, the `sexton` family's builder: one traced model in the
eight facings and three clips, a sheet a clip and facing with its baked
normal map beside it, and each clip's file.

The model is the toolkit's trace under `View.iso()`, posed on `rig.human` at
six heads and 42 px from sole to crown (a model unit is a px of height, a
ground px √1.5 of them, and ground (x, y) draws at (x - y, (x + y) / 2)),
and turned to each of `trace.FACINGS`, so nothing is mirrored, the saw stays
in his right hand and the light stays at the screen's top left. He wears an
ash-wool habit to the shin, split at the front, its hood up with a short
point behind; a leather apron from chest to knee, its hem stained in rust; a
brass-thread stole down the front ending in the Choir's sign, its yoke across
the shoulders behind; a satchel at his left hip; and, blade down in his right
hand, a bone-handled frame saw, its cheeks and stretcher old bone, its blade
soot-dark with a toothed pale edge. Every drawn pixel is a colour of the
family's palette (`house.palette('soot', 'brass', 'bone', 'flesh', 'rust',
'shade')`): the trace's ramps are steps of the direction's ramps, the rim
soot's first step and the shade under him `house.SHADE`.

The clips (`tools/families/sexton.json` is the contract): `idle`, 4 frames of
64 x 64 at 240 ms, looping; `walk`, 6 frames of 64 x 64 at 64 ms, looping,
drawn for 168 px a second: the planted foot lands 8 px of ground ahead of
his ground point, stands 2.8 behind it a frame later and leaves the ground
13.6 behind it on the third, 10.8 px of ground a frame, then the other foot;
`strike`, 5 frames of 112 x 80 at 60, 50, 50, 80 and 110 ms, once: the saw
drawn back across the body, a flat cut through 100 degrees at the waist's
height whose outer edge lies 34 px of ground from his ground point, a pale
arc on the two fastest frames, the follow-through and the return. A figure
frame's ground point is (32, 50), the strike's (56, 68). The saw is one
drawing a facing at rest and in the walk: it keeps its hang, his saw hand
draws at one phase within its pixel (`GRIP_PHASE`), so the saw moves only by
whole pixels, two at most through the walk, and in `idle` that hand and its
arm stay still as he breathes.

Before it writes anything it checks every frame of every clip and facing:
no pixel drawn on a frame's border, every drawn pixel a palette colour; the
walk's planted boot, as traced, on the ground where the stride's numbers put
its print within a pixel and still on it between its frames, each leg
reaching its foot at its length; the head level through the walk within a
pixel; the strike's arc drawn out to the cut's 34 px of ground within a
pixel; and the Choir's sign, where it is drawn, whole on the apron but where
the saw hides it, centred under the stole's end within a pixel, its top row
the next under the stole's last, and in a looping clip drawn in every frame
of a facing or in none; the saw, traced alone, one drawing in place through
a facing's idle and moved only by whole pixels, two at most, through its
walk, each frame
drawing it as traced but where a nearer part of him hides or lines it, the
strike's return drawing the idle's saw, and in every frame whose saw is
broadside its soot at least 2 px across and its toothed edge 1. It fails
writing nothing when one does not hold.

    python3 -B tools/sexton.py            # write the game's assets/
    python3 -B tools/sexton.py --out DIR  # write DIR/assets/ instead
"""
import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
from toolkit import noise, png, rig, sheet, trace  # noqa: E402
import house  # noqa: E402

GAME = TOOLS.parent
VIEW = trace.View.iso()
G = VIEW.ground  # model units in a ground px, √1.5
ACROSS = 2 / 3 ** 0.5  # screen px in a model unit across the view
FACINGS = tuple(trace.FACINGS)


class Clip:
    def __init__(self, size, anchor, ms, looping, count):
        self.size, self.anchor, self.ms, self.looping, self.count = size, anchor, ms, looping, count


CLIPS = {
    'idle': Clip((64, 64), (32, 50), 240, True, 4),
    'walk': Clip((64, 64), (32, 50), 64, True, 6),
    'strike': Clip((112, 80), (56, 68), [60, 50, 50, 80, 110], False, 5),
}

# ---- colours ----

PALETTE = house.palette('soot', 'brass', 'bone', 'flesh', 'rust', 'shade')
SOOT, BRASS, BONE, FLESH, RUST = (house.rgb(name) for name in ('soot', 'brass', 'bone', 'flesh', 'rust'))
RIM = SOOT[0] + (255,)
SHADE = house.shade()
CLEAR = (0, 0, 0, 0)
# Each material's steps, darkest first: the habit in soot's upper five, his
# accents brass, bone and flesh; no face near the ground over a level of 180.
RAMPS = {
    'habit': SOOT[3:8],
    'cuff': SOOT[4:8],
    'habit_in': SOOT[2:5],
    'hood_in': SOOT[1:3],
    'apron': SOOT[1:5],
    'stain': RUST[1:4],
    'stole': BRASS[1:5],
    'yoke': BRASS[1:5],
    'belt': SOOT[1:4],
    'face': FLESH[2:5],
    'shadow': FLESH[0:2],
    'mouth': FLESH[0:2],
    'skin': FLESH[1:4],
    'leg': SOOT[2:6],
    'boot': SOOT[1:5],
    'boot_r': SOOT[1:5],
    'boot_l': SOOT[1:5],
    'satchel': SOOT[1:5],
    'flap': SOOT[2:6],
    'buckle': BRASS[2:5],
    'tool': BONE[1:4],
    'frame': BONE[1:4],
    'blade': SOOT[1:4],
    'edge': SOOT[7:8],
    'bone': BONE[2:5],
    'arc': BONE[2:5],
}
UNLINED = ('stole', 'yoke', 'stain', 'edge', 'belt', 'buckle', 'mouth', 'shadow', 'face', 'arc')
SIGN_LIT, SIGN_DARK = BRASS[4] + (255,), BRASS[3] + (255,)
ARC_STEPS = [BONE[4] + (255,), BONE[3] + (255,), BONE[2] + (255,)]  # leading to trailing

# ---- vectors ----


def add(a, b, k=1.0):
    return tuple(x + k * y for x, y in zip(a, b))


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def mul(a, k):
    return tuple(x * k for x in a)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def size(a):
    return math.sqrt(dot(a, a))


def unit(a):
    return mul(a, 1.0 / size(a))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def turn(p, a):
    """`p` (right, forward, up) turned by `a` about the vertical, its right
    toward its forward: a turn to his left."""
    c, s = math.cos(a), math.sin(a)
    return (p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2])


def tip(p, a):
    """`p` leaned forward by `a` about his right-left axis."""
    c, s = math.cos(a), math.sin(a)
    return (p[0], p[1] * c + p[2] * s, -p[1] * s + p[2] * c)


# ---- the skeleton: rig.human at six heads, 42 px sole to crown ----

TALL, HEAD, HEADS = 42.0, 7.0, 6


def _joints():
    """`rig.human`'s joints in model terms (right, forward, up), his right
    +: its px across the view are model units times ACROSS."""
    joints = {}
    for name, (x, y) in rig.human(HEAD, HEADS).items():
        joints[name] = (-x / ACROSS, 0.0, TALL - y)
    return joints


J = _joints()
HIP_Z = J['hip_r'][2]
HIP_HALF = J['hip_r'][0]
THIGH = size(sub(J['hip_r'], J['knee_r']))
SHIN = size(sub(J['knee_r'], J['ankle_r']))
UPPER = size(sub(J['shoulder_r'], J['elbow_r']))
FORE = size(sub(J['elbow_r'], J['wrist_r']))
PELVIS = (0.0, 0.0, HIP_Z)

# A boot, along its foot from its print's middle: the capsule's two ends and
# the ankle, (along, up); the print runs 3 either way.
BOOT = 1.05
HEEL_C, TOE_C, ANKLE = (-1.95, BOOT), (1.95, BOOT), (-1.25, 1.75)
HALF_FOOT = 3.0

# The saw, along its blade from his grip and across it toward its back
# (model units): a frame saw whose bone cheeks stand at `NEAR` and 0.4 short
# of `SAW`, from `HORN` under the blade's edge to `POST` over its back, and
# whose bone stretcher, `STRETCHER_R` thick, lies along the blade's back,
# `BACK` over his grip, so the frame holds the blade with no gap in it; the
# blade `BLADE` deep and soot-dark, its edge a band `EDGE` deep of pale teeth
# every `TEETH[0]`, `TEETH[1]` of each pale; the bone handle on his grip's
# line. Seen broadside, its face within 60 degrees of the view, the soot
# draws at least 2 px across and the edge 1 (`saw_widths`).
SAW = 19.5
NEAR, BACK, BLADE, HORN, POST, STRETCHER_R = 1.6, 0.8, 4.9, 0.6, 1.2, 0.55
EDGE, TEETH = 1.35, (2.8, 0.6)
# The saw's pixels' materials: its handle and pommel, frame, blade and edge.
SAW_PARTS = ('bone', 'frame', 'blade', 'edge')
# The pixel phase his saw hand draws at: the hand that holds the saw moves
# under half a pixel across the view to it, so the saw, hung at one turn,
# draws the same pixels wherever the hand carries it, moved by whole pixels.
GRIP_PHASE = (0.5, 0.5)

# The hood's point behind, from the head's middle (right, forward, up): a
# chain of capsules, each its first end's radius.
HOOD_POINT = [((0.0, -4.3, 1.4), 1.2), ((0.0, -6.0, -1.2), 0.9), ((0.0, -6.5, -3.9), None)]
# The yoke: a band of the hood's drape over its hem, behind his shoulders.
YOKE_BAND, YOKE_FROM = 1.3, 1.75  # its height, and its reach from his front (radians)

# ---- shapes the toolkit lacks ----


class Panel(trace.Shape):
    """A cone's front sector: the apron. An elliptic cone about a sheared
    axis (as `trace.Cloak`), from `top` down to `bottom`, kept where its
    forward side is out and |across| is within a width running from
    `w_top` to `w_bottom`; `paint(across, forward, z, material)` picks a
    point's material."""

    def __init__(self, material, frame, top, bottom, a_top, a_bottom, depth, swing, w_top, w_bottom, paint=None):
        self.frame, self.top, self.bottom = frame, top, bottom
        self.a_top, self.a_bottom, self.k, self.swing = a_top, a_bottom, depth, swing
        self.w_top, self.w_bottom, self.paint = w_top, w_bottom, paint
        origin = frame[2]
        # its bound: the widest section, off the axis by the whole swing
        reach = max(a_top, a_bottom) * max(1.0, depth) + math.hypot(*swing)
        super().__init__(material, (origin[0], origin[1], (top + bottom) / 2),
                         math.hypot(reach, (top - bottom) / 2) + 0.5)

    def front(self, z, across=0.0):
        """The model point on its front at height `z`, `across` from its
        middle line, as `paint` names them."""
        right, forward, origin = self.frame
        span, drop = self.top - self.bottom, self.top - z
        a = self.a_top + (self.a_bottom - self.a_top) / span * drop
        x = across + self.swing[0] / span * drop
        y = self.k * math.sqrt(max(0.0, a * a - across * across)) + self.swing[1] / span * drop
        return (origin[0] + right[0] * x + forward[0] * y, origin[1] + right[1] * x + forward[1] * y, z)

    def hit(self, o, d):
        right, forward, origin = self.frame
        rel = (o[0] - origin[0], o[1] - origin[1], 0.0)
        lo = (dot(rel, right), dot(rel, forward), o[2])
        ld = (dot((d[0], d[1], 0.0), right), dot((d[0], d[1], 0.0), forward), d[2])
        span = self.top - self.bottom
        g = (self.a_bottom - self.a_top) / span
        sr, sf = self.swing[0] / span, self.swing[1] / span
        x0, x1 = lo[0] - sr * (self.top - lo[2]), ld[0] + sr * ld[2]
        y0, y1 = (lo[1] - sf * (self.top - lo[2])) / self.k, (ld[1] + sf * ld[2]) / self.k
        a0, a1 = self.a_top + g * (self.top - lo[2]), -g * ld[2]
        for s in trace.quadratic(x1 * x1 + y1 * y1 - a1 * a1, x0 * x1 + y0 * y1 - a0 * a1, x0 * x0 + y0 * y0 - a0 * a0):
            if s <= 0:
                continue
            z = lo[2] + ld[2] * s
            if not self.bottom <= z <= self.top:
                continue
            xr, yf, a = x0 + x1 * s, y0 + y1 * s, a0 + a1 * s
            w = self.w_top + (self.w_bottom - self.w_top) * (self.top - z) / span
            if a <= 0 or yf <= 0 or abs(xr) > w:
                continue
            gz = xr * sr + yf * sf / self.k + a * g
            n = unit(tuple(xr * right[i] + yf / self.k * forward[i] for i in range(2)) + (gz,))
            if dot(n, d) > 0:
                continue
            material = self.paint(xr, yf * self.k, z, self.material) if self.paint else self.material
            return s, n, material
        return None


class Slab(trace.Shape):
    """A box along any three orthonormal axes: `centre`, its `axes` and
    half-sizes `half`; `paint(local, material)` picks a point's material."""

    def __init__(self, material, centre, axes, half, paint=None):
        super().__init__(material, centre, size(half))
        self.axes, self.half, self.paint = axes, half, paint

    def hit(self, o, d):
        rel = sub(o, self.centre)
        lo = [dot(rel, e) for e in self.axes]
        ld = [dot(d, e) for e in self.axes]
        near, far, axis, sign = -1e9, 1e9, 0, 1.0
        for i in range(3):
            if abs(ld[i]) < 1e-12:
                if abs(lo[i]) > self.half[i]:
                    return None
                continue
            t1, t2 = (-self.half[i] - lo[i]) / ld[i], (self.half[i] - lo[i]) / ld[i]
            enter = -1.0 if t1 < t2 else 1.0
            if t1 > t2:
                t1, t2 = t2, t1
            if t1 > near:
                near, axis, sign = t1, i, enter
            far = min(far, t2)
        if near > far or near <= 0:
            return None
        normal = mul(self.axes[axis], sign)
        local = [lo[i] + ld[i] * near for i in range(3)]
        material = self.paint(local, self.material) if self.paint else self.material
        return near, normal, material


def hung(cloak):
    """`cloak` with a bounding radius that counts its swing and its hem's
    dip and ripple under `hem`, which `trace.Cloak`'s own leaves out, so
    no ray to its hem is turned away."""
    span = cloak.top - cloak.hem
    low = cloak.hem - abs(cloak.dip) - 1.15  # under both ripples at their lowest
    drop = cloak.top - low
    widest = max(cloak.a_top, cloak.a_top + (cloak.a_hem - cloak.a_top) / span * drop)
    reach = widest * max(1.0, cloak.k) + math.hypot(*cloak.swing) / span * drop
    middle = (cloak.top + cloak.hem) / 2
    cloak.radius = max(cloak.radius, math.hypot(reach, max(middle - low, cloak.top - middle)) + 0.5)
    return cloak


class Draped(trace.Shape):
    """`shape` under `cloth` hung over it: a ray that meets `cloth`'s front
    beyond it meets the cloth, so a limb that swings out through the cloth
    stays under it."""

    def __init__(self, shape, cloth):
        super().__init__(shape.material, shape.centre, shape.radius)
        self.shape, self.cloth = shape, cloth

    def hit(self, o, d):
        got = self.shape.hit(o, d)
        if got is not None:
            over = self.cloth.hit(o, d)
            if over is not None and over[0] > got[0]:
                return None
        return got


class PaintedCloak(trace.Cloak):
    """`trace.Cloak` with `paint(theta, over_hem, material)`, which picks an
    outer point's material from its angle round the axis (0 at his front)
    and its height over the hem there: the hem as `trace.Cloak` draws it."""

    def __init__(self, *args, paint=None, **kw):
        super().__init__(*args, **kw)
        self.paint = paint
        hung(self)

    def hit(self, o, d):
        got = super().hit(o, d)
        if got is None or self.paint is None or got[2] == self.inner:
            return got
        s, normal, material = got
        right, forward, origin = self.frame
        p = trace.at_ray(o, d, s)
        rel = (p[0] - origin[0], p[1] - origin[1], 0.0)
        span, drop = self.top - self.hem, self.top - p[2]
        x = dot(rel, right) - self.swing[0] / span * drop
        y = (dot(rel, forward) - self.swing[1] / span * drop) / self.k
        theta = math.atan2(x, y)
        hem = (self.hem + self.dip * math.cos(theta) + 0.7 * math.sin(3 * theta + self.ripple)
               + 0.45 * math.sin(8 * theta + 1.3 * self.ripple))
        return s, normal, self.paint(theta, p[2] - hem, material)


# ---- the figure ----


class Figure:
    """The shapes of one pose turned to one facing, in model terms, and
    what the checks read of them."""

    def __init__(self, pose, facing):
        self.pose, self.facing = pose, facing
        self.right, self.forward = trace.facing_axes(facing)
        self.shapes = []
        self.notes = {}
        self.build()

    # local (right, forward, up) to model, and back
    def m(self, p):
        r, f, z = p
        return (r * self.right[0] + f * self.forward[0], r * self.right[1] + f * self.forward[1], z)

    def local(self, p):
        xy = (p[0], p[1], 0.0)
        return (dot(xy, self.right), dot(xy, self.forward), p[2])

    def add(self, shape):
        self.shapes.append(shape)

    def on_phase(self, p):
        """Local point `p` moved under half a pixel across the view, to where
        it draws at `GRIP_PHASE` within its pixel."""
        moved = []
        for got, phase in zip(VIEW.project(self.m(p)), GRIP_PHASE):
            moved.append(round(got - phase) + phase - got)
        # a screen px across the view, along its right and its down, in model terms
        step = 1.0 / math.hypot(*VIEW.project(VIEW.right))
        t = add(mul(VIEW.right, moved[0] * step), mul(VIEW.down, moved[1] * step))
        return add(p, self.local(t))

    def torso(self, p):
        """A point of the upper body at rest, posed: turned and leaned
        about the pelvis, lifted by the breath over the waist."""
        pose = self.pose
        q = sub(p, PELVIS)
        q = (q[0], q[1], q[2] + pose['breath'] * max(0.0, min(1.0, (q[2] - 1.0) / 8.0)))
        q = tip(turn(q, pose['yaw']), pose['lean'])
        return add(pose['pelvis'], q)

    def torso_dir(self, v):
        pose = self.pose
        return tip(turn(v, pose['yaw']), pose['lean'])

    def ellipsoid(self, material, centre, radii, axes=None, **kw):
        axes = axes or ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
        model_axes = tuple(unit(self.m(a)) for a in axes)
        self.add(trace.Ellipsoid(material, self.m(centre), model_axes, radii, **kw))

    def capsule(self, material, a, b, r, paint=None):
        self.add(trace.Capsule(material, self.m(a), self.m(b), r, paint=paint))

    def build(self):
        self.legs()
        self.body()
        self.arms()
        self.head()
        self.saw()
        self.satchel()

    # -- legs and boots --
    def foot(self, side, spec):
        """A boot's heel and toe centres and its ankle, (right, forward,
        up), from its print's middle along the ground, its lift, its pitch
        (heel up about the toe when above 0, toe up about the heel when
        below) and its toes' turn out."""
        mid, lift, pitch, out = spec['mid'], spec['lift'], spec['pitch'], spec['out']
        lateral = spec['side']
        sign = 1.0 if side == 'r' else -1.0
        along = (sign * math.sin(out), math.cos(out))
        pivot = TOE_C if pitch > 0 else HEEL_C

        def place(point):
            u, z = point[0] - pivot[0], point[1] - pivot[1]
            c, s = math.cos(pitch), math.sin(pitch)
            u, z = u * c + z * s, -u * s + z * c
            u, z = u + pivot[0], z + pivot[1] + lift
            return (lateral + along[0] * u, mid + along[1] * u, z)

        return place(HEEL_C), place(TOE_C), place(ANKLE)

    def legs(self):
        pose = self.pose
        stretch = {}
        for side, sign in (('r', 1.0), ('l', -1.0)):
            spec = pose['feet'][side]
            heel, toe, ankle = self.foot(side, spec)
            hip = add(pose['pelvis'], turn((sign * HIP_HALF, 0.0, 0.0), pose['pelvis_yaw']))
            reach = size(sub(ankle, hip))
            stretch[side] = max(0.0, reach - THIGH - SHIN)
            thigh = THIGH + stretch[side]
            out = unit((sign * 0.15, 1.0, 0.0))
            knee = rig.knee(self.m(hip), self.m(ankle), self.m(out), (thigh, SHIN))
            knee_l = self.local(knee)
            top = ankle[2] + 2.9

            def shin_paint(p, k, m, top=top):
                return 'boot' if p[2] < top else m

            self.capsule('leg', hip, knee_l, 1.9)
            self.capsule('leg', knee_l, ankle, 1.25, paint=shin_paint)
            self.capsule('boot_' + side, heel, toe, BOOT)
            self.notes['foot_' + side] = (heel, toe, ankle, spec)
        self.notes['stretch'] = stretch

    # -- the habit, the apron, the stole --
    def body(self):
        pose = self.pose
        lag = pose['lag']
        # belly and chest, the habit over them; the belt at the waist
        def belly_paint(q, m):
            return 'belt' if abs(q[2] * 3.7 + 0.6) < 0.45 else m

        self.ellipsoid('habit', self.torso((0.0, 0.0, HIP_Z + 0.8)), (4.3, 3.0, 3.7),
                       axes=self.torso_axes(), paint=belly_paint)

        def chest_paint(q, m):
            if q[1] > 0.3 and abs(q[0] * 4.8) < 0.75:
                return 'stole'
            return m

        self.ellipsoid('habit', self.torso((0.0, 0.0, 26.4)), (4.8, 3.1, 4.6), axes=self.torso_axes(),
                       paint=chest_paint)

        # the mantle: sloped shoulders, the stole in front
        def mantle_paint(q, m):
            if q[1] > 0.2 and abs(q[0] * 5.9) < 0.75:
                return 'stole'
            return m

        self.ellipsoid('habit', self.torso((0.0, -0.3, 29.4)), (5.9, 3.8, 2.7), axes=self.torso_axes(),
                       paint=mantle_paint)

        # the skirt, to the shin, split at the front
        hem = pose['hem']
        frame_r = turn((1.0, 0.0, 0.0), pose['pelvis_yaw'] + hem['split'])
        frame_f = turn((0.0, 1.0, 0.0), pose['pelvis_yaw'] + hem['split'])
        origin = self.m((pose['pelvis'][0], pose['pelvis'][1], 0.0))
        skirt_top = HIP_Z + 2.2
        self.add(hung(trace.Cloak('habit', 'habit_in', (self.m(frame_r), self.m(frame_f), origin), skirt_top, 5.0,
                                  4.3, 6.9, 0.78, hem['swing'], hem['ripple'], opening=(-0.55, 0.95),
                                  dip=hem['dip'], folds=0.3)))
        # the apron over it, chest to knee, its hem stained in rust; the stole
        # down its middle to its end, which settles a frame late, where the
        # Choir's sign hangs
        stole_end = 19.0 + lag * 0.7

        def apron_paint(across, fwd, z, m):
            stain = 10.0 + 1.3 + 0.9 * noise.rand(int(round(across * 2)) + 40, 7)
            if z < stain:
                return 'stain'
            if abs(across) < 0.75 and z > stole_end:
                return 'stole'
            return m

        apron_top = self.torso((0.0, 0.0, 29.4))
        lean_shift = apron_top[1] - pose['pelvis'][1]
        aorigin = self.m((apron_top[0], apron_top[1], 0.0))
        afr = turn((1.0, 0.0, 0.0), pose['yaw'] * 0.6 + pose['pelvis_yaw'] * 0.4)
        aff = turn((0.0, 1.0, 0.0), pose['yaw'] * 0.6 + pose['pelvis_yaw'] * 0.4)
        swing = (hem['swing'][0] * 0.5, -lean_shift * 0.8 + hem['swing'][1] * 0.25)
        apron = Panel('apron', (self.m(afr), self.m(aff), aorigin), apron_top[2] - 1.0, 10.0,
                      4.0, 6.9, 0.8, swing, 3.0, 4.4, paint=apron_paint)
        self.add(apron)
        # the leading thigh swings out through its sides: it hangs over them
        self.shapes = [Draped(s, apron) if s.material == 'leg' else s for s in self.shapes]
        self.notes['apron'], self.notes['stole_end'] = apron, apron.front(stole_end)
        self.notes['apron_forward'] = self.m(aff)

    def torso_axes(self):
        return (self.torso_dir((1.0, 0.0, 0.0)), self.torso_dir((0.0, 1.0, 0.0)), self.torso_dir((0.0, 0.0, 1.0)))

    # -- arms: sleeves rolled to the elbow, bare forearms --
    def arms(self):
        pose = self.pose
        for side, sign in (('r', 1.0), ('l', -1.0)):
            joint = add(J['shoulder_' + side], (-sign * 0.6, 0.0, -0.6))
            # the breath lifts his shoulders, not the arm that holds the saw
            hang = Figure.torso_point(dict(pose, breath=0.0), joint) if side == 'r' else self.torso(joint)
            wrist = pose['hands'][side]
            out = unit((sign * 0.25, -1.0, 0.0))
            elbow = self.local(rig.knee(self.m(hang), self.m(wrist), self.m(out), (UPPER, FORE)))
            if size(sub(wrist, hang)) > UPPER + FORE:
                wrist = add(hang, mul(unit(sub(wrist, hang)), UPPER + FORE - 0.01))
                elbow = add(hang, mul(unit(sub(wrist, hang)), UPPER))
            fore = unit(sub(wrist, elbow))
            hand = add(wrist, fore, 0.9)
            if side == 'r':
                hand = self.on_phase(hand)
            self.capsule('habit', hang, elbow, 1.65)
            self.capsule('cuff', add(elbow, mul(unit(sub(elbow, hang)), -0.9)), add(elbow, fore, 0.5), 1.85)
            self.capsule('skin', elbow, wrist, 1.0)
            self.add(trace.sphere('skin', self.m(hand), 1.15))
            self.notes['hand_' + side] = hand

    # -- the head in its hood --
    def head(self):
        pose = self.pose
        centre = self.torso((0.0, 0.35, 38.5))
        axes = (self.torso_dir((1.0, 0.0, 0.0)), self.torso_dir((0.0, 1.0, 0.0)), self.torso_dir((0.0, 0.0, 1.0)))
        # the head straightened against the lean, a little bowed: he looks ahead
        axes = tuple(tip(a, -pose['lean'] * 0.7 + 0.12) for a in axes)

        def at(a, b, c):
            return add(add(add(centre, axes[0], a), axes[1], b), axes[2], c)

        def face_paint(q, m):
            z = q[2] * 3.5
            if z > -0.9:
                return 'shadow'
            if -1.95 < z < -1.4 and abs(q[0]) < 0.42:
                return 'mouth'
            return m

        self.ellipsoid('face', at(0.0, 0.2, 0.0), (2.3, 2.9, 3.5), axes=axes, paint=face_paint)
        hood_c = at(0.0, -0.55, 0.6)
        self.ellipsoid('habit', hood_c, (3.7, 4.3, 5.1), axes=axes,
                       cut=lambda q: q[1] > -0.1 and (q[0] / 0.62) ** 2 + ((q[2] + 0.2) / 0.64) ** 2 < 1,
                       inner='hood_in')
        # its drape onto the shoulders, a bell under the hood
        drape = self.torso((0.0, -0.6, 34.6))
        dr, df = self.m(turn((1.0, 0.0, 0.0), pose['yaw'])), self.m(turn((0.0, 1.0, 0.0), pose['yaw']))
        top = drape[2]
        def drape_paint(theta, over, m):
            return 'yoke' if abs(theta) > YOKE_FROM and over < YOKE_BAND else m

        self.add(PaintedCloak('habit', 'hood_in', (dr, df, self.m(drape)), top, top - 4.0, 3.4, 5.5, 0.82,
                              (0.0, -0.3), 0.0, dip=0.9, folds=0.25, paint=drape_paint))
        # the short point behind
        for (a, r), (b, _) in zip(HOOD_POINT, HOOD_POINT[1:]):
            self.capsule('habit', at(*a), at(*b), r)
        self.notes['crown'] = self.m(at(0.0, -0.55, 5.75))

    # -- the frame saw in his right hand --
    def saw(self):
        pose = self.pose
        grip = self.notes['hand_r']
        u, v = pose['saw']
        w = cross(u, v)

        def at(a, b, c=0.0):
            return add(add(add(grip, u, a), v, b), w, c)

        far = SAW - 0.4
        self.capsule('bone', at(-2.6, 0.0), at(NEAR - 0.4, 0.0), 0.85)
        self.add(trace.sphere('bone', self.m(at(-2.8, 0.0)), 1.0))
        half = ((far - NEAR) / 2, BLADE / 2, 0.3)
        period, pale = TEETH

        def blade_paint(local, m):
            # the edge's band, pale but for the gaps between its teeth
            if local[1] + half[1] < EDGE and (local[0] + half[0]) % period < pale * period:
                return 'edge'
            return m

        axes = (unit(self.m(u)), unit(self.m(v)), unit(self.m(w)))
        self.add(Slab('blade', self.m(at(NEAR + half[0], BACK - half[1])), axes, half, paint=blade_paint))
        low, top = BACK - BLADE - HORN, BACK + POST
        self.capsule('frame', at(NEAR, low), at(NEAR, top), 0.63)
        self.capsule('frame', at(far, low), at(far, top), 0.55)
        self.capsule('frame', at(NEAR, BACK), at(far, BACK), STRETCHER_R)

    # -- the satchel at his left hip --
    def satchel(self):
        pose = self.pose
        lag = pose['lag']
        base = add(pose['pelvis'], turn((-6.4, -1.1, -4.2 + lag * 0.6), pose['pelvis_yaw']))

        def bag_paint(q, m):
            if q[2] > 0.3:
                return 'buckle' if abs(q[1]) < 0.18 and q[0] < -0.6 and q[2] < 0.55 else 'flap'
            return m

        self.ellipsoid('satchel', base, (2.1, 3.3, 3.0), axes=(turn((1.0, 0.0, 0.0), pose['pelvis_yaw']),
                                                              turn((0.0, 1.0, 0.0), pose['pelvis_yaw']),
                                                              (0.0, 0.0, 1.0)), paint=bag_paint)
        self.capsule('tool', add(base, (-0.2, 0.9, 2.4)), add(base, (-0.5, 1.5, 5.0)), 0.55)
        self.capsule('tool', add(base, (-0.3, -1.1, 2.4)), add(base, (-0.7, -1.9, 4.6)), 0.5)


# ---- poses ----


def saw_axes(out, back, roll):
    """The saw's (along, toward its bow) for a hang `out` and `back` of
    the vertical, its plane turned `roll` from his front toward his side."""
    u = unit((math.tan(out), -math.tan(back), -1.0))
    v0 = (math.cos(roll), -math.sin(roll), 0.0)
    v = unit(sub(v0, mul(u, dot(v0, u))))
    return u, v


# The saw's hang at rest, blade down: out from his side, back (forward when
# below 0) and its plane's turn from his front toward his side.
SAW_HANG = (0.45, -0.2, 0.35)


def base_pose():
    return {
        'pelvis': (0.0, 0.0, HIP_Z - 0.25), 'pelvis_yaw': 0.0, 'yaw': 0.0, 'lean': 0.03,
        'breath': 0.0, 'lag': 0.0,
        'feet': {'r': {'mid': -0.9, 'side': 2.8, 'lift': 0.0, 'pitch': 0.0, 'out': 0.2},
                 'l': {'mid': 1.1, 'side': -2.8, 'lift': 0.0, 'pitch': 0.0, 'out': 0.2}},
        'hands': {'r': (6.3, 2.6, 20.6), 'l': (-6.5, 0.4, 18.6)},
        'saw': saw_axes(*SAW_HANG),
        'hem': {'swing': (0.0, -0.3), 'ripple': 0.0, 'split': 0.0, 'dip': 0.6},
        'arc': None,
    }


IDLE_BREATH = (0.0, 0.6, 1.0, 0.4)


def idle_pose(k):
    pose = base_pose()
    pose['breath'] = IDLE_BREATH[k]
    pose['lag'] = IDLE_BREATH[k - 1]
    pose['hands']['l'] = (-6.5, 0.4, 18.6 + IDLE_BREATH[k] * 0.5)
    return pose


# The stride, a foot's print a frame, in ground px from his ground point and
# its lift and pitch: planted on 0 to 2, swinging through on 3 to 5; the
# other foot three frames on.
STRIDE = [
    (8.0, 0.0, -0.45),
    (-2.8, 0.0, 0.0),
    (-13.6, 0.0, 1.45),
    (-11.0, 3.2, 1.15),
    (-2.5, 3.6, 0.3),
    (5.2, 1.6, -0.3),
]
PLANTED = (8.0, -2.8, -13.6)
STEP = 10.8  # ground px a frame: 168 px a second at 64 ms a frame is 10.75
# His hips in the walk: lowered, carried a little behind his point and turned
# with the stride, his heel struck and his toe high as it leaves, so a leg of
# rig.human's length reaches the landing heel 8 px ahead and the leaving toe
# 13.6 behind without stretching; a little higher at midstance.
WALK_HIP, WALK_RISE, WALK_BACK, WALK_TWIST = 18.0, 0.8, 1.4, 0.2


def walk_pose(k):
    pose = base_pose()
    a = 2 * math.pi * (k + 0.5) / 6  # cos a: how far forward his right foot is
    sway = 0.35 * math.cos(2 * math.pi * (k - 1) / 6)
    pose['pelvis'] = (sway, -WALK_BACK, WALK_HIP + (WALK_RISE if k % 3 == 1 else 0.0))
    pose['pelvis_yaw'] = WALK_TWIST * math.cos(a)
    pose['yaw'] = -0.14 * math.cos(a)
    pose['lean'] = 0.14
    for side, shift in (('r', 0), ('l', 3)):
        mid, lift, pitch = STRIDE[(k + shift) % 6]
        pose['feet'][side] = {'mid': mid * G, 'side': 2.2 if side == 'r' else -2.2, 'lift': lift,
                              'pitch': pitch, 'out': 0.08}
    pose['hands']['l'] = (-6.6, 1.5 + 4.0 * math.cos(a), 19.6)
    # the saw keeps its hang at rest: his laden hand swings it little, by
    # whole pixels and two at most
    pose['hands']['r'] = (6.4, 3.4 - 1.0 * math.cos(a), 20.2)
    prev = 2 * math.pi * (k - 0.5) / 6
    # the split turned over the leading knee: toward his right while his right
    # foot leads (against the pelvis's own turn)
    pose['hem'] = {'swing': (0.0, -2.0), 'ripple': k * 1.05, 'split': -0.5 * math.cos(a), 'dip': 0.9}
    pose['lag'] = 0.4 * math.cos(prev)
    return pose


# The strike: the saw drawn back across the body, the cut from +50 to -50
# degrees (his left to his right), the follow-through and the return.
CUT_Z = 22.0
REACH = 34.0 * G  # the arc's outer edge, model units from his ground point
ARC = [None, (50.0, 2.0), (2.0, -50.0), None, None]


def strike_pose(k):
    pose = base_pose()
    pose['arc'] = ARC[k]
    if k == 4:
        return pose
    yaw, lean, fwd, drop = [(0.55, 0.12, 0.6, 0.5), (0.95, 0.42, 2.6, 1.6), (0.55, 0.42, 3.0, 1.8),
                            (-0.45, 0.2, 2.0, 1.0)][k]
    pose['yaw'], pose['lean'] = yaw, lean
    pose['pelvis_yaw'] = yaw * 0.35
    pose['pelvis'] = (-0.2 * fwd, fwd, HIP_Z - drop)  # his weight forward onto his leading, left foot
    pose['hem']['swing'] = (0.0, 0.6)
    if k == 0:
        pose['hands']['r'] = (-3.4, 2.8, 21.2)
        u = unit((-0.6, -0.8, 0.05))
        pose['saw'] = (u, unit(sub((0.0, 0.0, 1.0), mul(u, u[2]))))
        pose['hands']['l'] = (-6.0, -1.5, 22.0)
    elif k == 3:
        pose['hands']['r'] = (8.6, -0.6, 17.0)
        u = unit((0.85, -0.25, -0.45))
        pose['saw'] = (u, unit(sub((0.0, 0.0, 1.0), mul(u, u[2]))))
        pose['hands']['l'] = (-5.0, 3.5, 21.0)
    else:
        phi = math.radians({1: 2.0, 2: -50.0}[k])
        direction = (-math.sin(phi), math.cos(phi), 0.0)
        tip_z = CUT_Z
        tip_at = (direction[0] * REACH, direction[1] * REACH, tip_z)
        shoulder = Figure.torso_point(pose, add(J['shoulder_r'], (-0.6, 0.0, -0.6)))
        to = sub(tip_at, shoulder)
        hand = add(tip_at, mul(unit(to), -SAW))
        pose['hands']['r'] = hand
        u = unit(sub(tip_at, hand))
        pose['saw'] = (u, unit(sub((0.0, 0.0, 1.0), mul(u, u[2]))))
        pose['hands']['l'] = (-5.5, 3.0, 22.0)
    return pose


def _torso_point(pose, p):
    q = sub(p, PELVIS)
    q = (q[0], q[1], q[2] + pose['breath'] * max(0.0, min(1.0, (q[2] - 1.0) / 8.0)))
    q = tip(turn(q, pose['yaw']), pose['lean'])
    return add(pose['pelvis'], q)


Figure.torso_point = staticmethod(_torso_point)

POSES = {'idle': idle_pose, 'walk': walk_pose, 'strike': strike_pose}

# ---- tracing a frame ----

SHADE_R = (9.0, 4.5)


def arc_hits(hits, clip, figure):
    """The cut's pale arc as hits: the outer band of the swept blade, a
    flat sector at the waist's height between its frame's two angles, its
    outer edge on the reach, widest at its leading end."""
    arc = figure.pose['arc']
    if not arc:
        return {}
    width, height = clip.size
    start, end = (math.radians(a) for a in arc)
    where = {}
    for y in range(height):
        for x in range(width):
            o, d = VIEW.ray(x, y, clip.anchor)
            if abs(d[2]) < 1e-9:
                continue
            s = (CUT_Z - o[2]) / d[2]
            p = trace.at_ray(o, d, s)
            lr, lf, _ = figure.local(p)
            r = math.hypot(lr, lf)
            phi = math.atan2(-lr, lf)
            t = (phi - start) / (end - start)  # 0 at its trailing end, 1 at its leading
            if not 0.0 <= t <= 1.0:
                continue
            band = 1.2 + 3.4 * t ** 1.5
            if REACH - band <= r <= REACH:
                i = y * width + x
                if hits[i] is None or hits[i][0] > s:
                    hits[i] = (s, (0.0, 0.0, 1.0), 'arc', False)
                    where[i] = t
    return where


def render(clip_name, k, facing):
    """Frame `k` of `clip_name` facing `facing`: (colours, normals, figure)."""
    clip = CLIPS[clip_name]
    pose = POSES[clip_name](k)
    figure = Figure(pose, facing)
    width, height = clip.size
    hits = trace.trace(width, height, clip.anchor, figure.shapes, VIEW)
    arc = arc_hits(hits, clip, figure)
    ax, ay = clip.anchor
    under = [SHADE if ((x + 0.5 - ax) / SHADE_R[0]) ** 2 + ((y + 0.5 - ay) / SHADE_R[1]) ** 2 <= 1 else CLEAR
             for y in range(height) for x in range(width)]
    colours, normals = trace.shade_frame(hits, width, height, VIEW, RAMPS, RIM, under, unlined=UNLINED)
    for i, t in arc.items():
        if colours[i] != RAMPS['arc'][0] + (255,):
            colours[i] = ARC_STEPS[0] if t > 0.66 else ARC_STEPS[1] if t > 0.3 else ARC_STEPS[2]
    figure.hits = hits
    figure.notes['sign_at'] = sign(colours, clip, figure)
    return colours, normals, figure


def stole_last_row(hits, width):
    """The stole's last row as traced and the middle of that row's pixels,
    or None."""
    rows = {}
    for i, hit in enumerate(hits):
        if hit is not None and hit[2] == 'stole':
            rows.setdefault(i // width, []).append(i % width + 0.5)
    if not rows:
        return None
    last = max(rows)
    return last, sum(rows[last]) / len(rows[last])


def sign_cells(figure, clip, left, top):
    """The sign's cells from its top left as (x, y, its colour, whether the
    apron lies under it, whether the apron is the nearest hit there)."""
    width, height = clip.size
    cells = []
    for cx, cy in house.choir_sign(5):
        x, y = left + cx, top + cy
        inside = 0 <= x < width and 0 <= y < height
        under = inside and figure.notes['apron'].hit(*VIEW.ray(x, y, clip.anchor))
        hit = figure.hits[y * width + x] if inside else None
        cells.append((x, y, SIGN_LIT if (cy < 2 or cx < 2) else SIGN_DARK, bool(under) and under[2] == 'apron',
                      hit is not None and hit[2] == 'apron'))
    return cells


def sign(colours, clip, figure):
    """The Choir's sign hung from the stole's end, where the apron's front,
    as it turns, faces the viewer: its top row the row under the stole's
    last, its middle column under that row's middle, in brass. It is drawn
    whole or not at all: only where the stole's end shows within a pixel of
    where the model puts it and every cell lies on the apron, the stole and
    the stain clear; a cell is left out only where something nearer, the
    saw as it swings, hides the apron. Its top left cell, or None."""
    forward = figure.notes['apron_forward']
    facing_out = dot(unit((forward[0], forward[1], 0.0)), unit((VIEW.toward[0], VIEW.toward[1], 0.0)))
    if facing_out < 0.5:
        return None
    width = clip.size[0]
    ex, ey = VIEW.project(figure.notes['stole_end'])
    px, py = clip.anchor[0] + ex, clip.anchor[1] + ey
    end = stole_last_row(figure.hits, width)
    if end is None or abs(end[0] + 1 - math.floor(py + 0.5)) > 1 or abs(end[1] - px) > 1.0:
        return None
    last, middle = end
    # two columns' middle falls between two of the sign's: the one nearer the model's
    left = min((math.floor(middle - 2.5), math.ceil(middle - 2.5)),
               key=lambda x: (abs(x + 2.5 - middle), abs(x + 2.5 - px)))
    cells = sign_cells(figure, clip, left, last + 1)
    if not all(under for _, _, _, under, _ in cells):
        return None
    for x, y, colour, _, shown in cells:
        if shown:
            colours[y * width + x] = colour
    return left, last + 1


# ---- checks ----


def border(colours, size_):
    width, height = size_
    for y in range(height):
        for x in (range(width) if y in (0, height - 1) else (0, width - 1)):
            if colours[y * width + x][3] > 0:
                return (x, y)
    return None


def off_palette(colours):
    allowed = {tuple(int(c[i:i + 2], 16) for i in (1, 3, 5)) + ((int(c[7:9], 16),) if len(c) == 9 else (255,))
               for c in PALETTE}
    return sorted({c for c in colours if c[3] > 0 and c not in allowed})


def boot_print(figure, side):
    """A boot as traced: its print's middle in ground px along his forward
    from his ground point, from the sphere it stands on (its heel, its toe,
    or both when it lies flat) put back where that lies in a flat print;
    and its sole's height over the ground."""
    shape = next(s for s in figure.shapes if s.material == 'boot_' + side)
    heel, toe = figure.local(shape.a), figure.local(shape.b)
    along = unit((toe[0] - heel[0], toe[1] - heel[1], 0.0))
    low = min(heel[2], toe[2])
    ends = [c[1] - along[1] * x for c, x in ((heel, HEEL_C[0]), (toe, TOE_C[0])) if c[2] - low < 0.05]
    return sum(ends) / len(ends) / G, low - shape.r


def stride_problems(made):
    """A walk's planted foot, frame by frame: on the ground where the
    stride's numbers put it within a pixel, still on the ground between its
    frames as he moves 10.8 px a frame, and each leg reaching its foot."""
    problems = []
    for k, (_, _, figure) in enumerate(made):
        side = 'r' if k < 3 else 'l'
        got, over = boot_print(figure, side)
        want = PLANTED[k % 3]
        if abs(got - want) > 1.0:
            problems.append(f'frame {k}: its planted foot stands {got:.1f} px of ground from his point, not {want}')
        if abs(over) > 0.05:
            problems.append(f'frame {k}: its planted foot is {over:.2f} off the ground')
        for leg, short in figure.notes['stretch'].items():
            if short > 0.0:
                problems.append(f'frame {k}: his {leg} leg falls {short:.2f} short of its foot')
    for first in (0, 3):
        world = [boot_print(made[first + j][2], 'r' if first == 0 else 'l')[0] + STEP * j for j in range(3)]
        if max(world) - min(world) > 1.0:
            slide = max(world) - min(world)
            problems.append(f'frames {first}-{first + 2}: the planted foot slides {slide:.1f} px of ground')
    return problems


def arc_reach(figure, clip):
    """The drawn arc's farthest pixel from his ground point, in ground px,
    from its hits; None with no arc drawn."""
    width = clip.size[0]
    far = None
    for i, hit in enumerate(figure.hits):
        if hit and hit[2] == 'arc':
            o, d = VIEW.ray(i % width, i // width, clip.anchor)
            p = trace.at_ray(o, d, hit[0])
            far = max(far or 0.0, math.hypot(p[0], p[1]) / G)
    return far


def saw_seen(colours, figure, clip):
    """The saw's pixels as a frame draws them, {(x, y): colour}."""
    width = clip.size[0]
    return {(i % width, i // width): colours[i] for i, hit in enumerate(figure.hits)
            if hit is not None and hit[2] in SAW_PARTS}


def saw_alone(figure, clip):
    """The saw traced alone in a frame's pose, {(x, y): colour}, and the pixel
    its grip draws in."""
    width, height = clip.size
    hits = trace.trace(width, height, clip.anchor, [s for s in figure.shapes if s.material in SAW_PARTS], VIEW)
    colours, _ = trace.shade_frame(hits, width, height, VIEW, RAMPS, RIM, unlined=UNLINED)
    gx, gy = VIEW.project(figure.m(figure.notes['hand_r']))
    grip = (math.floor(clip.anchor[0] + gx), math.floor(clip.anchor[1] + gy))
    return {(i % width, i // width): colours[i] for i, hit in enumerate(hits) if hit is not None}, grip


def lined(hits, x, y, size_):
    """Whether a nearer part of him than the saw, beside pixel (x, y), lines
    it there."""
    width, height = size_
    s = hits[y * width + x][0]
    for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
        if 0 <= nx < width and 0 <= ny < height:
            other = hits[ny * width + nx]
            if other is not None and other[2] not in SAW_PARTS and other[0] < s - 3.0:
                return True
    return False


def saw_held(made, clip, still, where):
    """A clip's saw, frame by frame: traced alone, frame 0's drawing, in its
    place when `still` and else moved by whole pixels, two at most across
    the clip, and drawn as traced wherever no nearer part of him hides or
    lines it."""
    problems = []
    first, at = saw_alone(made[0][2], clip)
    grips = []
    for k, (colours, _, figure) in enumerate(made):
        alone, grip = saw_alone(figure, clip)
        grips.append(grip)
        dx, dy = grip[0] - at[0], grip[1] - at[1]
        if still and (dx, dy) != (0, 0):
            problems.append(f'{where} frame {k}: its saw moved ({dx}, {dy}) px from frame 0\'s')
        if {(x - dx, y - dy): c for (x, y), c in alone.items()} != first:
            problems.append(f'{where} frame {k}: its saw is not frame 0\'s drawing moved by whole pixels')
        wrong = [p for p, c in saw_seen(colours, figure, clip).items()
                 if alone.get(p) != c and not lined(figure.hits, *p, clip.size)]
        if wrong:
            problems.append(f'{where} frame {k}: its saw drawn otherwise than traced at {len(wrong)} pixels, '
                            f'{wrong[:3]}')
    swing = max(max(g[i] for g in grips) - min(g[i] for g in grips) for i in (0, 1))
    if swing > 2:
        problems.append(f'{where}: its saw swings {swing} px, past 2')
    return problems


def saw_widths(figure):
    """Whether the saw's face is within 60 degrees of the view, and how many
    px across its soot and its toothed edge draw: the soot from the edge to
    the stretcher's middle, less the stretcher's half over it."""
    u, v = figure.pose['saw']
    face, along, across = (figure.m(a) for a in (cross(u, v), u, v))
    pu, pv = VIEW.project(along), VIEW.project(across)
    wide = abs(pu[0] * pv[1] - pu[1] * pv[0]) / math.hypot(*pu)  # px a unit across the blade
    over = STRETCHER_R * math.hypot(*VIEW.project(VIEW.right))
    return abs(dot(face, VIEW.toward)) >= 0.5, (BLADE - EDGE) * wide - over, EDGE * wide


def sign_problems(colours, figure, clip):
    """A drawn sign's problems: every cell on the apron and drawn but where
    something nearer hides the apron, its middle within a pixel of the
    stole's end's middle and its top row the row under the stole's last."""
    if figure.notes['sign_at'] is None:
        return []
    left, top = figure.notes['sign_at']
    width = clip.size[0]
    cells = sign_cells(figure, clip, left, top)
    problems = []
    off = sum(1 for *_, under, _ in cells if not under)
    if off:
        problems.append(f'{off} of its sign\'s cells off the apron')
    missed = sum(1 for x, y, colour, _, shown in cells if shown and colours[y * width + x] != colour)
    if missed:
        problems.append(f'{missed} of its sign\'s cells not drawn')
    end = stole_last_row(figure.hits, width)
    if end is None:
        return problems + ['its sign hangs from no stole']
    last, middle = end
    if abs(left + 2.5 - middle) > 1.0 or top != last + 1:
        problems.append(f'its sign\'s top middle at ({left + 2.5}, {top}), not under the stole\'s end at '
                        f'({middle}, {last})')
    return problems


def check(frames):
    """Every frame's problems, as lines naming the frame."""
    problems = []
    for (clip_name, facing), made in frames.items():
        clip = CLIPS[clip_name]
        tops = []
        for k, (colours, _, figure) in enumerate(made):
            where = f'{clip_name}_{facing} frame {k}'
            at = border(colours, clip.size)
            if at:
                problems.append(f'{where}: a pixel drawn on its border at {at}')
            wrong = off_palette(colours)
            if wrong:
                problems.append(f'{where}: {len(wrong)} colours off the palette, {wrong[:3]}')
            if clip_name == 'walk':
                width = clip.size[0]
                tops.append(min(i // width for i, c in enumerate(colours) if c[3] >= 128))
            problems.extend(f'{where}: {line}' for line in sign_problems(colours, figure, clip))
            broadside, soot, edge = saw_widths(figure)
            if broadside and (soot < 2.0 or edge < 1.0):
                problems.append(f'{where}: its saw, broadside, draws its soot {soot:.1f} px across and its edge '
                                f'{edge:.1f}, not 2 and 1')
            if figure.pose['arc']:
                far = arc_reach(figure, clip)
                if far is None or abs(far - REACH / G) > 1.0:
                    reach = 'no' if far is None else f'{far:.1f}'
                    problems.append(f'{where}: its arc reaches {reach} px of ground, not {REACH / G:.0f}')
        signed = [k for k, (_, _, figure) in enumerate(made) if figure.notes['sign_at'] is not None]
        if clip.looping and signed and len(signed) < len(made):
            problems.append(f'{clip_name}_{facing}: its sign shows in frames {signed} of {len(made)}, not all')
        if clip_name in ('idle', 'walk'):
            problems.extend(saw_held(made, clip, clip_name == 'idle', f'{clip_name}_{facing}'))
        if clip_name == 'walk':
            problems.extend(f'walk_{facing} {line}' for line in stride_problems(made))
            if max(tops) - min(tops) > 1:
                problems.append(f'walk_{facing}: the head rises and falls {max(tops) - min(tops)} px, past 1')
    # the strike's last frame stands as the idle stands: the idle's saw
    idle, strike = CLIPS['idle'], CLIPS['strike']
    dx, dy = strike.anchor[0] - idle.anchor[0], strike.anchor[1] - idle.anchor[1]
    for facing in FACINGS:
        if ('idle', facing) in frames and ('strike', facing) in frames:
            colours, _, figure = frames['idle', facing][0]
            rest = {(x + dx, y + dy): c for (x, y), c in saw_seen(colours, figure, idle).items()}
            colours, _, figure = frames['strike', facing][-1]
            if saw_seen(colours, figure, strike) != rest:
                problems.append(f'strike_{facing} frame {strike.count - 1}: its saw is not the idle\'s')
    return problems


# ---- writing ----


def build():
    frames = {}
    for clip_name, clip in CLIPS.items():
        for facing in FACINGS:
            frames[clip_name, facing] = [render(clip_name, k, facing) for k in range(clip.count)]
    return frames


def write(frames, out):
    sprites = out / 'assets' / 'sprites' / 'sexton'
    clips = out / 'assets' / 'animations' / 'sexton'
    sprites.mkdir(parents=True, exist_ok=True)
    clips.mkdir(parents=True, exist_ok=True)
    for (clip_name, facing), made in frames.items():
        clip = CLIPS[clip_name]
        name = f'{clip_name}_{facing}'
        colours = sheet.sheet([frame[0] for frame in made], clip.size)
        normals = sheet.sheet([frame[1] for frame in made], clip.size)
        (sprites / f'{name}.png').write_bytes(png.encode_pixels(*colours))
        (sprites / f'{name}_n.png').write_bytes(png.encode_pixels(*normals))
        (clips / f'{name}.json').write_bytes(sheet.clip(f'sexton_{name}', clip.count, clip.ms, clip.looping))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    frames = build()
    problems = check(frames)
    if problems:
        for line in problems:
            print(f'sexton: {line}', file=sys.stderr)
        return 1
    write(frames, args.out)
    print(f'wrote {len(frames)} sheets, their normal maps and clips to {args.out / "assets"}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
