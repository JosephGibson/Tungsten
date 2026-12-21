"""The `lamp` family's builder: a prayer-lamp, one sprite, drawn to
`tools/direction.md` and the family's notes.

`lamp.png` is 32 x 72, its ground point, the middle of its foot, at
(16, 66), and its normal map is baked as a file beside it, `lamp_n.png`.
From the ground up: a stepped stone foot of two steps; an iron post, a
collar at its foot and another over its stouter lowest length, and on it a
reliquary knuckle, a bone the size of a fist in a brass band; a capital
under an iron drip pan, a drip of pale tallow run down the post from it;
at the head a brass cage, four ribs rooted in the pan's rim and bent at a
knuckle to a point, like fingers closed round a globe, holding a lens of
thick glass in gaze's steps, sooted over its crown; and a brass finial 60
px over the ground. Verdigris sits under the cage's joints.

The solids are traced along `View.iso()`, as example 03's brazier and the
engine's plinth are: each pixel takes what lies under its centre, a step of
its material's ramp by its normal against the direction's light from the
screen's top left, so a top is the lightest face, a left face the middle and
a right face the darkest, one step down where a part overhangs another. The
cage's ribs are lines a pixel wide drawn on the screen along their curves,
which turn a little about the post as they rise, as fingers do, before or
behind the glass by their depth, so each reads at 1x. The lens does not
glow and holds no amber: its face is gaze's fourth step and its third, its
shaded edge the second and a glint of the fifth, painted for one lamp's
light and for two, and its normal map leans toward the viewer, so the
lamp's light from its foot and a neighbour's keep its drawing. The stone
foot and the post's lowest 10 px keep to soot's first four steps, since
they stand where the light is strongest. A rim one pixel wide in soot's
first step runs unbroken outside the lamp, a line of a part's darkest step
lies where a nearer part stands before it, and the shade lies on the
ground under it.

Every drawn pixel is a colour of the family's palette, read from `house.py`
(`house.palette('soot', 'brass', 'verdigris', 'bone', 'gaze', 'shade')`).
Every random choice is the toolkit's `rand` of whole numbers, so each run
writes the same pixels.

Before it writes, it draws the lamp twice and checks that the two agree
pixel for pixel; that each image is 32 x 72; that every pixel is clear or a
colour of the palette and none is amber; that no pixel is drawn on the
frame's border; that the rim is unbroken; that the finial's top stands 60
px over the ground point's row within a pixel and the foot's middle is the
ground point; that the lens's pixels are gaze's steps and soot over them
alone, its face its third and fourth, its fifth a glint of at most a few
pixels, two wide at most; that brass's top step is glints alone and
verdigris at most a tenth of the brass; and that the foot and the post's
lowest 10 px keep to soot's first four steps. It writes nothing when one
fails.

    python3 -B tools/lamp.py            # write the game's assets/
    python3 -B tools/lamp.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/lamp.json`, which `tungsten asset
build` runs.
"""
import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import house  # noqa: E402
from toolkit import png  # noqa: E402
from toolkit.colour import rgba  # noqa: E402
from toolkit.noise import rand  # noqa: E402
from toolkit.trace import FLAT, Box, Ellipsoid, Lathe, View, at_ray, dot, normal_bytes, sphere, trace, unit  # noqa: E402

GAME = TOOLS.parent
WIDTH, HEIGHT = 32, 72
ANCHOR = (16, 66)  # the ground point, the middle of the foot
TALL = 60  # from the ground to the finial's top, px
VIEW = View.iso()
G = VIEW.ground  # model units in a ground unit
LIGHT = VIEW.light
CLEAR = (0, 0, 0, 0)
SEED = 9133

SOOT = house.rgb('soot')
BRASS = house.rgb('brass')
VERDIGRIS = house.rgb('verdigris')
BONE = house.rgb('bone')
GAZE = house.rgb('gaze')
SHADE = house.shade()
PALETTE = house.palette('soot', 'brass', 'verdigris', 'bone', 'gaze', 'shade')
BLACK = SOOT[0] + (255,)
UP = (0.0, 0.0, 1.0)


def colour(ramp, level, low=0, high=None):
    """The step of `ramp` nearest `level`, held to [low, high], opaque."""
    high = len(ramp) - 1 if high is None else high
    return ramp[max(low, min(high, math.floor(level + 0.5)))] + (255,)


def bake(normal):
    """The baked light on a model normal, not held at 0, so a turn away from
    the light still darkens."""
    return dot(VIEW.to_view(unit(normal)), LIGHT)


def ramp_level(b, anchors):
    """A ramp level by the baked light `b`, piecewise linear through
    `anchors`, each (bake, level), in order of bake, held at the ends."""
    if b <= anchors[0][0]:
        return anchors[0][1]
    for (b0, l0), (b1, l1) in zip(anchors, anchors[1:]):
        if b <= b1:
            return l0 + (l1 - l0) * (b - b0) / (b1 - b0)
    return anchors[-1][1]


BAKE = {'top': bake(UP), 'left': bake((0.0, 1.0, 0.0)), 'front': bake((1.0, 1.0, 0.0)),
        'right': bake((1.0, 0.0, 0.0))}


def faces(right, front, left, top):
    """A material's levels on the four faces a block shows, by their bake."""
    return ((BAKE['right'], right), (BAKE['front'], front), (BAKE['left'], left), (BAKE['top'], top))


def model(u, v, h):
    return (u * G, v * G, h)


def turned(segments):
    """A turned solid's frusta from (h0, h1, r0, r1) with r in ground units."""
    return [(h0, h1, r0 * G, r1 * G) for h0, h1, r0, r1 in segments]


# ---- the solids ----
#
# Ground units (u, v) and height h in px: u runs toward the screen's lower
# right and v toward its lower left, so a face whose normal is +v is a left
# face and +u a right face. A model point is (u G, v G, h); a radius in
# ground units is r G in the model, and draws r √2 px to each side of the
# post on the frame. The post stands on the ground point's vertical, x 16
# on the frame, so it and every part turned about it are an even number of
# pixels wide.

FOOT = ((4.5, 0.0, 3.2), (3.0, 3.2, 6.0))  # each step's half side, foot and top
FOOT_TOP = FOOT[-1][2]
FOOT_ARRIS = (0.8, 0.9)  # the arris under each step's top: its lift in steps, its height in px
LOW = FOOT_TOP + 10.0  # the post's lowest 10 px end here
# The post: a collar on the foot, a stouter length, a collar, the shaft and a
# capital flaring under the pan, each (h0, h1, r0, r1).
POST = ((6.0, 7.4, 1.6, 1.6), (7.4, 13.8, 1.3, 1.15), (13.8, 15.2, 1.85, 1.85),
        (15.2, 36.4, 0.72, 0.72), (36.4, 38.4, 0.72, 1.3), (38.4, 39.4, 1.3, 1.3))
# The reliquary knuckle: a bone the size of a fist on the post, its two knobs
# either side of a brass band round its waist.
KNUCKLE_H = 25.0
KNOBS = ((KNUCKLE_H + 2.2, 1.75, 2.0), (KNUCKLE_H - 2.3, 2.0, 2.4))  # (h, radius, half height)
BAND = (KNUCKLE_H - 0.7, KNUCKLE_H + 0.7, 1.75)  # its foot, its top, its radius, round the waist
# The drip pan: a shallow iron dish under the cage, wider than the globe.
PAN = ((39.4, 41.4, 1.2, 3.6), (41.4, 44.2, 3.6, 4.8), (44.2, 45.2, 5.0, 5.0))
PAN_TOP = PAN[-1][1]
PAN_RIM = 3.4  # the dish's inside within this radius, the rim's top outside it
# The lens: a globe of thick glass sitting in the pan, its middle 50 px up.
LENS_H = 50.0
LENS_R = 5.4  # model units
# The cage: four ribs rooted in the pan's rim, rising onto the globe's curve
# RIB_OFF off its surface to their knuckle, bent there in to the apex, where
# the finial's collar joins them; each turns RIB_TWIST about the post from
# root to apex, as closing fingers do.
RIB_OFF = 0.5
RIB_ANGLES = (0.0, 90.0, 180.0, 270.0)  # +u, +v, -u, -v at their roots
RIB_TWIST = 45.0
RIB_ROOT = (4.6, PAN_TOP + 0.2)  # (radius in ground units, h) on the pan's rim
RIB_LOW = 105.0  # where a rib meets the globe's curve, degrees from its top
RIB_BEND = 38.0  # its knuckle
APEX = 58.0
FINIAL = ((57.4, 58.4, 1.2, 1.2), (58.4, 59.2, 0.8, 0.8), (59.2, TALL, 0.8, 0.45))


def shapes():
    """The lamp's solids, the ribs aside."""
    out = [Box('foot', model(-half, -half, z0), model(half, half, z1)) for half, z0, z1 in FOOT]
    out.append(Lathe('post', (0.0, 0.0), turned(POST)))
    for h, r, half in KNOBS:
        out.append(Ellipsoid('bone', (0.0, 0.0, h), ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)),
                             (r * G, r * G, half)))
    h0, h1, r = BAND
    out.append(Lathe('band', (0.0, 0.0), turned([(h0, h1, r, r)])))
    out.append(Lathe('pan', (0.0, 0.0), turned(PAN)))
    out.append(sphere('lens', (0.0, 0.0, LENS_H), LENS_R))
    out.append(Lathe('finial', (0.0, 0.0), turned(FINIAL)))
    return out


# ---- a drawing ----

class Drawing:
    """A frame being drawn: per pixel its colour, its normal in the normal
    map's terms (x right, y down, z toward the viewer), the part it shows,
    and for a solid's or a rib's pixel its nearness, larger nearer."""

    def __init__(self):
        n = WIDTH * HEIGHT
        self.colour = [CLEAR] * n
        self.normal = [(0.0, 0.0, 1.0)] * n
        self.part = [None] * n
        self.near = [None] * n

    def put(self, x, y, c, normal=None, part=None):
        i = y * WIDTH + x
        self.colour[i] = c
        if normal is not None:
            self.normal[i] = normal
        if part is not None:
            self.part[i] = part

    def at(self, x, y):
        return self.part[y * WIDTH + x] if 0 <= x < WIDTH and 0 <= y < HEIGHT else None


LEVELS = {
    'foot': faces(1.0, 1.5, 2.0, 3.0),
    'post': ((-0.6, 1.0), (0.17, 2.0), (0.55, 3.0), (0.8, 3.5)),
    'pan': ((-0.6, 1.0), (0.17, 1.8), (0.55, 2.8), (0.8, 3.6)),
    'bone': ((-0.6, 0.8), (0.17, 1.4), (0.55, 2.0), (0.8, 2.7)),
    'band': ((-0.6, 1.0), (0.17, 1.8), (0.55, 2.8), (0.8, 3.2)),
    'finial': ((-0.6, 1.5), (0.17, 2.3), (0.55, 3.2), (0.8, 3.8)),
    'rib': ((-0.6, 1.6), (0.0, 2.2), (0.5, 3.0), (0.85, 3.8)),
}
# Each part's ramp and the steps it keeps to.
STEPS = {'foot': (SOOT, 0, 3), 'post': (SOOT, 1, 4), 'low': (SOOT, 0, 3), 'pan': (SOOT, 1, 4),
         'bone': (BONE, 1, 3), 'band': (BRASS, 1, 3), 'finial': (BRASS, 1, 4),
         'rib': (BRASS, 2, 4), 'lens': (GAZE, 1, 4)}


def surface(material, normal, u, v, h, x, y, shadowed):
    """A traced pixel's colour and part."""
    b = bake(normal)
    grain = rand(SEED, x, y, 1)
    if material == 'foot':
        level = ramp_level(b, LEVELS['foot'])
        top = FOOT[0][2] if h < FOOT[0][2] else FOOT[1][2]
        if normal[2] < 0.5 and h > top - FOOT_ARRIS[1]:
            level += FOOT_ARRIS[0]  # the arris under a step's top catches the light
        elif normal[1] > 0.5 and h < FOOT[0][2] and abs(u - 0.6) < 0.5:
            level -= 1.0  # the joint between the lower step's two stones
        part = 'foot'
    elif material == 'post':
        level = ramp_level(b, LEVELS['post']) + (0.5 if grain < 0.05 else -0.6 if grain > 0.95 else 0.0)
        part = 'low' if h < LOW else 'post'
    elif material == 'pan':
        if normal[2] > 0.9 and math.hypot(u, v) < PAN_RIM:
            level = 1.0  # the dish's inside, round the globe's foot, in its shadow
            part = 'pan'
        else:
            level = ramp_level(b, LEVELS['pan'])
            if normal[2] > 0.9 and u + v > 0:
                level += 0.6  # the rim's front, toward the light and the viewer
            part = 'pan'
    elif material == 'lens':
        return GAZE[3] + (255,), 'lens'  # painted after, by `lens_paint`
    else:
        level = ramp_level(b, LEVELS[material])
        if material == 'bone':
            level += (0.5 if grain < 0.1 else -0.5 if grain > 0.9 else 0.0)
        part = material
    if shadowed and b > 0.05:
        level -= 1.0  # a part overhanging it hides it from the light
    ramp, lo, hi = STEPS[part]
    return colour(ramp, level, lo, hi), part


def traced():
    """The solids traced and shaded, a line of a part's darkest step where a
    nearer part stands before it."""
    hits = trace(WIDTH, HEIGHT, ANCHOR, shapes(), VIEW, shadows=True)
    d = Drawing()
    for i, hit in enumerate(hits):
        if hit is None:
            continue
        s, normal, material, shadowed = hit
        x, y = i % WIDTH, i // WIDTH
        o, ray = VIEW.ray(x, y, ANCHOR)
        p = at_ray(o, ray, s)
        c, part = surface(material, normal, p[0] / G, p[1] / G, p[2], x, y, shadowed)
        d.colour[i], d.normal[i], d.part[i] = c, VIEW.to_view(normal), part
        d.near[i] = dot(p, VIEW.toward)
    lined(d)
    return d


def lined(d, gap=2.0):
    """A line of a part's darkest step on its pixels beside another part
    that stands nearer by more than `gap`; the glass takes none."""
    lines = []
    for i, near in enumerate(d.near):
        part = d.part[i]
        if near is None or part == 'lens':
            continue
        x, y = i % WIDTH, i // WIDTH
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < WIDTH and 0 <= ny < HEIGHT:
                j = ny * WIDTH + nx
                if d.near[j] is not None and d.part[j] != part and d.near[j] > near + gap:
                    lines.append(i)
                    break
    for i in lines:
        ramp, lo, _ = STEPS[d.part[i]]
        d.colour[i] = ramp[lo] + (255,)


# ---- the lens ----
#
# Thick glass in gaze's steps, painted for the light baked from the screen's
# top left: its face the fourth step where it turns to the light and the
# third where it turns away, a crescent of the fourth inside its far edge,
# where light through thick glass gathers; its shaded edge, low on its
# right, the second; a glint of the fifth high on its left; and soot over
# its crown, ragged, under the cage's apex.

LENS_CENTRE = (ANCHOR[0], ANCHOR[1] - LENS_H)
LENS_SCREEN_R = LENS_R * 2 / 3 ** 0.5
LENS_EDGE = 0.2  # the shaded edge's bake, under which the rim's last px is the second step
LENS_FACE = 0.22  # the face's turn from the fourth step to the third
LENS_LEAN = 0.2  # how much of the globe's curve the mapped normals keep
LENS_DOWN = 0.3  # and how far they lean down the frame, toward the lamp's foot, where its light lies
SOOT_DEPTH = 2.2  # rows of soot down the middle column, before the rag
SOOT_RAG = 0.9
SOOT_STREAK = 0.3  # the share of columns streaked further down


def lens_paint(d):
    cx, cy = LENS_CENTRE
    lens = [i for i, part in enumerate(d.part) if part == 'lens']
    for i in lens:
        x, y = i % WIDTH, i // WIDTH
        dx, dy = (x + 0.5 - cx) / LENS_SCREEN_R, (y + 0.5 - cy) / LENS_SCREEN_R
        r = math.hypot(dx, dy)
        n = d.normal[i]
        b = dot(n, LIGHT)
        away = abs(math.degrees(math.atan2(dy, dx)) - 45.0)  # from the lower right
        if r > 0.78 and b < LENS_EDGE:
            c = GAZE[1]
        elif 0.5 < r <= 0.72 and away < 30.0:
            c = GAZE[3]  # the gathered light inside the far edge
        elif b < LENS_FACE:
            c = GAZE[2]
        else:
            c = GAZE[3]
        d.colour[i] = c + (255,)
        # the mapped normal leans toward the viewer and a little down, so the
        # lamp's light from its foot and a neighbour's keep the drawing
        k = LENS_LEAN
        d.normal[i] = unit((n[0] * k, n[1] * k + LENS_DOWN * (1 - k), n[2] * k + (1 - k)))
    # soot over the crown, down each column from the glass's top in it,
    # deepest under the apex and thinning to the sides, ragged, a few
    # columns streaked a pixel or two further down
    columns = {}
    for i in lens:
        columns.setdefault(i % WIDTH, []).append(i // WIDTH)
    sooted = set()
    for x, ys in columns.items():
        c = abs(x + 0.5 - cx) / LENS_SCREEN_R
        depth = math.floor(SOOT_DEPTH * (1 - c * c) + SOOT_RAG * rand(SEED, x, 21))
        if rand(SEED, x, 22) < SOOT_STREAK:
            depth += 1 + math.floor(2 * rand(SEED, x, 23))
        first = min(ys)
        for y in ys:
            if y - first < depth:
                i = y * WIDTH + x
                d.colour[i] = (SOOT[1] if y - first < min(depth - 1, 2) else SOOT[2]) + (255,)
                sooted.add(i)
    # the glint: the clear glass that faces the light most, under the soot
    inner = [i for i in lens if i not in sooted
             and math.hypot(i % WIDTH + 0.5 - cx, i // WIDTH + 0.5 - cy) < 0.72 * LENS_SCREEN_R]
    best = max(inner, key=lambda i: (dot(d.normal[i], LIGHT), -i))
    d.colour[best] = GAZE[4] + (255,)


# ---- the ribs ----

def rib_profile(steps=240):
    """A rib's curve in its plane as (radius in model units, h, how far
    along it from 0 to 1, its place: 'root', 'knuckle', 'apex' or None),
    from its root in the pan's rim up onto the globe's curve, round it to
    the knuckle and bent there straight in to the apex."""
    rr = LENS_R + RIB_OFF
    root = (RIB_ROOT[0] * G, RIB_ROOT[1])
    arc = [(rr * math.sin(math.radians(a)), LENS_H + rr * math.cos(math.radians(a)))
           for a in (RIB_LOW + (RIB_BEND - RIB_LOW) * k / (steps // 2) for k in range(steps // 2 + 1))]
    rise = [(root[0] + (arc[0][0] - root[0]) * k / (steps // 6), root[1] + (arc[0][1] - root[1]) * k / (steps // 6))
            for k in range(steps // 6)]
    bend = arc[-1]
    tip = [(bend[0] * (1 - k / (steps // 3)), bend[1] + (APEX - bend[1]) * k / (steps // 3))
           for k in range(1, steps // 3 + 1)]
    points = rise + arc + tip
    knuckle = len(rise) + len(arc) - 1
    out = []
    for i, (r, h) in enumerate(points):
        place = 'root' if i == 0 else 'knuckle' if i == knuckle else 'apex' if i == len(points) - 1 else None
        out.append((r, h, i / (len(points) - 1), place))
    return out


def rib_line(theta):
    """Rib `theta`'s pixels in order from root to apex, a line a pixel wide
    with no corner doubled: [((x, y), nearness, model normal, place)]."""
    line = []
    for r, h, t, place in rib_profile():
        a = math.radians(theta + RIB_TWIST * t)
        c, s = math.cos(a), math.sin(a)
        p = (r * c, r * s, h)
        sx, sy = VIEW.project(p)
        px = (math.floor(ANCHOR[0] + sx), math.floor(ANCHOR[1] + sy))
        # the rib's face toward the viewer: out from the globe's middle,
        # leaned toward the viewer
        out = unit((p[0], p[1], p[2] - LENS_H)) if h > PAN_TOP + 1.0 else unit((c, s, 0.4))
        n = unit(tuple(out[k] * 0.75 + VIEW.toward[k] * 0.45 for k in range(3)))
        near = dot(p, VIEW.toward)
        if line and line[-1][0] == px:
            if near > line[-1][1] or place:
                line[-1] = (px, max(near, line[-1][1]), n, place or line[-1][3])
            continue
        line.append((px, near, n, place))
    kept = []
    for item in line:
        while len(kept) >= 2:
            a, b, c2 = kept[-2][0], kept[-1][0], item[0]
            if abs(a[0] - c2[0]) == 1 and abs(a[1] - c2[1]) == 1 and (b[0] == a[0] or b[1] == a[1]):
                place = kept[-1][3]
                kept.pop()
                if place:
                    item = (item[0], item[1], item[2], item[3] or place)
                continue
            break
        kept.append(item)
    return kept


def ribs(d):
    """The cage's four ribs on the frame where they stand before the solids,
    the nearer rib where two cross, brass by their turn to the light.
    Returns the joints drawn, [(x, y, place)]."""
    drawn, joints = {}, []
    for theta in RIB_ANGLES:
        for (x, y), near, n, place in rib_line(theta):
            if not (0 <= x < WIDTH and 0 <= y < HEIGHT):
                continue
            i = y * WIDTH + x
            if d.near[i] is not None and d.near[i] > near and d.part[i] != 'finial':
                continue  # behind the glass or the pan
            if (x, y) in drawn and drawn[(x, y)][0] >= near:
                continue
            drawn[(x, y)] = (near, n, place)
    for (x, y), (near, n, place) in drawn.items():
        level = ramp_level(bake(n), LEVELS['rib'])
        ramp, lo, hi = STEPS['rib']
        d.put(x, y, colour(ramp, level, lo, hi), VIEW.to_view(n), 'rib')
        d.near[y * WIDTH + x] = near
        if place in ('root', 'knuckle'):
            joints.append((x, y, place))
    return joints


def verdigris(d, joints):
    """The joints lit and verdigris run under them: the nearest knuckle a
    step lighter, kept clean, since it lies over the glass; each root that
    shows lit and verdigris on the pan's rim under it; and verdigris on a
    rib under the apex's collar."""
    knuckles = sorted((j for j in joints if j[2] == 'knuckle'), key=lambda j: -d.near[j[1] * WIDTH + j[0]])
    for x, y, _ in knuckles[:1]:
        d.put(x, y, BRASS[4] + (255,))
    for x, y, place in joints:
        if place == 'root':
            d.put(x, y, BRASS[3] + (255,))
            if d.at(x, y + 1) == 'pan':
                d.put(x, y + 1, VERDIGRIS[1] + (255,), part='verdigris')
    collar = [i for i, p in enumerate(d.part) if p == 'finial']
    low = max(i // WIDTH for i in collar)
    under = [(x, low + 1) for x in range(WIDTH) if d.at(x, low + 1) == 'rib']
    for x, y in under[:1]:
        d.put(x, y, VERDIGRIS[2] + (255,), part='verdigris')


def glints(d):
    """Brass's top step as glints: a pixel on the finial's lit side and one
    where a front rib turns most to the light."""
    ribs_ = [i for i, p in enumerate(d.part) if p == 'rib']
    if ribs_:
        best = max(ribs_, key=lambda i: (dot(d.normal[i], LIGHT), -i))
        d.colour[best] = BRASS[5] + (255,)
    fin = [i for i, p in enumerate(d.part) if p == 'finial']
    best = max(fin, key=lambda i: (dot(d.normal[i], LIGHT), -i))
    d.colour[best] = BRASS[4] + (255,)


# ---- the tallow drip ----

DRIP_N = (-0.6, -0.35, 0.75)  # its normal: the post's lit side, a little up


def drip(d):
    """The tallow run down from the pan's foot along the post's lit side, a
    bead swelling at its end, standing out of the post by a pixel."""
    x = ANCHOR[0] - 1
    column = [y for y in range(HEIGHT) if d.at(x, y) == 'post']
    start = min(column)
    length = 6
    for j in range(length):
        d.put(x, start + j, BONE[3 if j == 0 else 2] + (255,), DRIP_N, 'drip')
    d.put(x, start + length, BONE[3] + (255,), (DRIP_N[0], DRIP_N[1] - 0.1, DRIP_N[2]), 'drip')
    d.put(x - 1, start + length, BONE[2] + (255,), (-0.9, -0.1, 0.6), 'drip')
    d.put(x, start + length + 1, BONE[1] + (255,), (-0.2, 0.8, 1.0), 'drip')


# ---- the rim and the shade ----

SHADE_R = (11.5, 5.2)


def in_shade(x, y):
    """Whether pixel (x, y) lies in the shade on the ground under it."""
    ax, ay = ANCHOR
    return (((x + 0.5 - ax) / SHADE_R[0]) ** 2 + ((y + 0.5 - ay) / SHADE_R[1]) ** 2 <= 1
            and 0 < x < WIDTH - 1 and 0 < y < HEIGHT - 1)


def rimmed(d):
    """The rim one pixel wide in soot's first step outside the lamp, its
    normal leaning out, and the shade on the ground under it."""
    inside = [c[3] == 255 for c in d.colour]
    for y in range(HEIGHT):
        for x in range(WIDTH):
            i = y * WIDTH + x
            if inside[i]:
                continue
            out = [(dx, dy) for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1))
                   if 0 <= x + dx < WIDTH and 0 <= y + dy < HEIGHT and inside[(y + dy) * WIDTH + x + dx]]
            if out:
                d.put(x, y, BLACK, (-sum(dx for dx, _ in out), -sum(dy for _, dy in out), 1.2), 'rim')
            elif in_shade(x, y):
                d.put(x, y, SHADE, (0.0, 0.0, 1.0), 'shade')


def draw():
    """The lamp, drawn whole."""
    d = traced()
    lens_paint(d)
    joints = ribs(d)
    verdigris(d, joints)
    glints(d)
    drip(d)
    rimmed(d)
    return d


def encoded(d):
    """The image's pixels and its normal map's."""
    return list(d.colour), [normal_bytes(*n) if d.colour[i][3] else FLAT for i, n in enumerate(d.normal)]


# ---- the checks ----

def where(places):
    places = sorted(places, key=lambda p: (p[1], p[0]))
    return f'at {places[0]}' + (f' and {len(places) - 1} more' if len(places) > 1 else '')


def problems(d, files):
    """Each way the lamp breaks the family's rules, as a message."""
    out = []
    for name, (w, h, px) in files.items():
        if (w, h) != (WIDTH, HEIGHT) or len(px) != w * h:
            out.append(f'{name}.png is {w} x {h} with {len(px)} pixels, not {WIDTH} x {HEIGHT}')
    every = [(x, y) for y in range(HEIGHT) for x in range(WIDTH)]
    colours = files['lamp'][2]
    at = {p: colours[p[1] * WIDTH + p[0]] for p in every}
    off = {c for c in at.values() if c[3]} - {rgba(c) for c in PALETTE}
    if off:
        out.append(f'lamp draws {len(off)} colours off the palette, {sorted(off)[0]} first')
    ambers = {rgba(c) for c in house.RAMPS['amber']}
    amber = [p for p in every if at[p] in ambers]
    if amber:
        out.append(f'lamp holds amber {where(amber)}')
    edge = [(x, y) for x, y in every if (x in (0, WIDTH - 1) or y in (0, HEIGHT - 1)) and at[(x, y)][3]]
    if edge:
        out.append(f'lamp draws on its border {where(edge)}')
    solid = {p for p in every if at[p][3] == 255 and d.at(*p) != 'rim'}
    gaps = {(x + dx, y + dy) for x, y in solid for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
            if (x + dx, y + dy) not in solid and d.at(x + dx, y + dy) != 'rim'}
    if gaps:
        out.append(f"lamp's rim is broken {where(gaps)}")
    rim = [p for p in every if d.at(*p) == 'rim' and at[p] != BLACK]
    if rim:
        out.append(f"lamp's rim is not soot's first step {where(rim)}")
    if solid:
        top = min(y for _, y in solid)
        if abs(top - (ANCHOR[1] - TALL)) > 1:
            out.append(f"the finial's top is row {top}, {ANCHOR[1] - top} px over the ground point, not {TALL}")
    foot = [p for p in every if d.at(*p) == 'foot']
    xs = [x for x, _ in foot]
    if not foot or min(xs) + max(xs) + 1 != 2 * ANCHOR[0] or max(y for _, y in foot) <= ANCHOR[1]:
        out.append(f'the foot is not about the ground point {ANCHOR}')
    lens = [p for p in every if d.at(*p) == 'lens']
    allowed = {c + (255,) for c in GAZE} | {c + (255,) for c in SOOT}
    stray = [p for p in lens if at[p] not in allowed]
    if stray:
        out.append(f"the lens holds colours not gaze's or soot's {where(stray)}")
    face = [p for p in lens if at[p] in (GAZE[2] + (255,), GAZE[3] + (255,))]
    if len(face) * 2 < len(lens):
        out.append(f"the lens's face is {len(face)} px of gaze's third and fourth steps in {len(lens)}, not most")
    glint = [p for p in lens if at[p] == GAZE[4] + (255,)]
    if not 1 <= len(glint) <= 3:
        out.append(f"the lens's glint of gaze's fifth step is {len(glint)} px, not 1 to 3")
    if any(sum(1 for q in glint if q[1] == y) > 2 for _, y in glint):
        out.append("the lens's glint is more than two pixels wide")
    brass = [p for p in every if at[p][3] and at[p][:3] in BRASS]
    tops = {p for p in brass if at[p][:3] == BRASS[-1]}
    wide = [(x, y) for x, y in tops if (x - 1, y) in tops and ((x + 1, y) in tops or (x, y + 1) in tops)]
    if wide or len(tops) > 3:
        out.append(f"brass's top step is a face, not a glint: {len(tops)} px")
    green = [p for p in every if at[p][3] and at[p][:3] in VERDIGRIS]
    if len(green) * 10 > len(brass):
        out.append(f'verdigris covers {len(green)} px against {len(brass)} of brass, past a tenth')
    low_row = ANCHOR[1] - math.floor(LOW)
    soot4 = {c + (255,) for c in SOOT[:4]}
    low = [(x, y) for x, y in every if at[(x, y)][3] == 255 and at[(x, y)] not in soot4
           and (y >= low_row or d.at(x, y) in ('foot', 'low'))]
    if low:
        out.append(f"the foot and the post's lowest 10 px leave soot's first four steps {where(low)}")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=GAME,
                        help="the folder whose assets/ to write, the game's by default")
    args = parser.parse_args()
    d = draw()
    colours, normals = encoded(d)
    files = {'lamp': (WIDTH, HEIGHT, colours), 'lamp_n': (WIDTH, HEIGHT, normals)}
    errors = problems(d, files)
    if encoded(draw()) != (colours, normals):
        errors.append('two draws of the lamp differ')
    if errors:
        for message in errors:
            print(f'lamp: {message}', file=sys.stderr)
        return 1
    sprites = args.out / 'assets' / 'sprites'
    sprites.mkdir(parents=True, exist_ok=True)
    for name, (w, h, px) in files.items():
        (sprites / f'{name}.png').write_bytes(png.encode_pixels(w, h, px))
    print(f'wrote lamp.png and lamp_n.png to {sprites}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
