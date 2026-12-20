"""The `engine` family's builder: the chapel's engine with its death mask,
drawn to `tools/direction.md` and the family's notes.

One drawing in two states, each frame 96 x 128 with the machine's ground
point, the middle of its footprint, at (48, 104), and each with its normal
map baked as a file beside it, `<name>_n.png`:

- `engine_run`, a sheet of four frames of 160 ms that loops: firelight in
  the firebox's seams, between the mask's lips and round its collar,
  flickering through amber's upper three steps; a thin pale vapour that the
  pipes' lips breathe out at their outer corners, rising from beside each
  mouth into the air, swaying and breaking up as it thins; the ribs flexing
  a pixel on the first frame, the beat;
- `engine_silent`, one still: the same drawing stopped, the firebox black,
  the mask's lips dark, no vapour, and a cold pool of spilt tallow at its
  foot, under the door and clear of where the stokers and menders stand,
  along the plinth's ledges and pooled on the ground.

Each has its clip in `assets/animations/`: `engine_run` plays the sheet's
four frames and `engine_silent` the still alone, a clip `sheet.clip` cannot
write, since it names a clip's frames `<sheet>_<n>`.

The machine stands on about 40 x 40 px of ground and rises 100 px: a
plinth of two stone steps; an iron housing, an octagon in plan drawn in at
its foot and rounded into shoulders, its top sooted round the pipes' feet,
ribbed like a chest with six brass bands that fall toward a riveted brass
sternum at its front corner; the firebox low on its right face, the
stokers' side, its door's leaf in a frame with a grate's three slots; on
its left face, the congregation's, an iron plate holding the death mask of
its first donor, a bone cast of one adult face, eyes closed and lips
parted, in a brass collar, its shadow under it and a tallow drip run from
its chin to a bead; and over the housing a rank of five brass choir pipes
of uneven height, the middle one tallest, each capped, its mouth under the
cap shaped as parted lips, soot streaked down from them and verdigris under
their joints. Rust runs along the housing's seams and rivets. The plate and
the firebox stand proud of the ribs even flexed, so the flex never crosses
the mask or the door.

The solids are traced along `View.iso()`, as example 03's crypt and the
terrain's walls are: each pixel takes what lies under its centre, a step of
its material's ramp by its normal against the direction's light from the
screen's top left, so a top is the lightest face, a left face the middle
and a right face the darkest, and the normal map carries the same normals.
The trace has boxes and turned solids but no face at an angle, so the
housing, its ribs and its sternum are `Hull`s, convex solids of planes. The
pieces that must read at 1x, the mask, the lips, the door's leaf, the
rivets and the weathering, are drawn on the screen over the trace. A rim
one pixel wide in soot's first step runs unbroken outside the machine, a
line of a part's darkest step lies where a nearer part stands before it,
and the shade lies on the ground under it.

Every drawn pixel is a colour of the family's palette, read from `house.py`.
The glow is amber's upper three steps alone, the sheet's emissive mask, and
those colours stand only in the firebox's seams and the mask's lips and
collar. Every random choice is the toolkit's `rand` or `noise` of whole
numbers, so each run writes the same pixels.

Before it writes, it checks each image's size; that every pixel is clear or
a colour of the palette; that no frame draws on its border; that the still
holds no amber, has its tallow on the plinth and the ground alone and is
the machine at rest but for it; that the flex moves only the housing round
the ribs, within 4 px of a rib, never the mask, its collar and ring, the
door or the pipes; that each running frame holds amber's upper three steps
alone, only in the seams, the lips and the collar's ring, which it fills,
and its vapour on the air but for a pixel at each pipe's lips; that each is
the still, colour and normal, but for its firelight, its vapour, the flex on
the beat and the still's pool; and that the loop's change from its last
frame to its first is at most 1.5 times its largest inside, as the review's
`loops` judges it. It writes nothing when one fails.

    python3 -B tools/engine.py            # write the game's assets/
    python3 -B tools/engine.py --out DIR  # write DIR/assets/ instead

It is the builder of `tools/families/engine.json`, which `tungsten asset
build` runs.
"""
import argparse
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import house  # noqa: E402
from toolkit import png, sheet  # noqa: E402
from toolkit.colour import rgba  # noqa: E402
from toolkit.noise import noise, rand  # noqa: E402
from toolkit.trace import Box, Lathe, Shape, View, at_ray, dot, normal_bytes, trace, unit  # noqa: E402

GAME = TOOLS.parent
WIDTH, HEIGHT = 96, 128
ANCHOR = (48, 104)  # the ground point, the middle of the footprint
FRAMES = 4
FRAME_MS = 160
BEATS = (0,)  # the running frames on which the ribs flex
VIEW = View.iso()
G = VIEW.ground  # model units in a ground unit
LIGHT = VIEW.light
CLEAR = (0, 0, 0, 0)
SEED = 7717

SOOT = house.rgb('soot')
BRASS = house.rgb('brass')
VERDIGRIS = house.rgb('verdigris')
BONE = house.rgb('bone')
RUST = house.rgb('rust')
AMBER = house.rgb('amber')
SHADE = house.shade()
PALETTE = house.palette('soot', 'brass', 'verdigris', 'bone', 'rust', 'amber', 'shade')
GLOW = tuple(rgba(c) for c in house.GLOW['amber'])
AMBERS = tuple(c + (255,) for c in AMBER)
BLACK = SOOT[0] + (255,)
UP = (0.0, 0.0, 1.0)


def colour(ramp, level, low=0, high=None):
    """The step of `ramp` nearest `level`, held to [low, high], opaque."""
    high = len(ramp) - 1 if high is None else high
    return ramp[max(low, min(high, math.floor(level + 0.5)))] + (255,)


RAMPS = (SOOT, BRASS, VERDIGRIS, BONE, RUST, AMBER)


def darker(c, k=1):
    """Opaque colour `c` of a ramp, `k` steps down it, held at its first."""
    for ramp in RAMPS:
        if c[:3] in ramp:
            return ramp[max(0, ramp.index(c[:3]) - k)] + (255,)
    raise ValueError(f'{c} is no step of a ramp')


def bake(normal):
    """The baked light on a model normal, not held at 0, so a turn away from
    the light still darkens."""
    return dot(VIEW.to_view(unit(normal)), LIGHT)


def screen(u, v, h):
    """Ground point (u, v), `h` px up, on the frame."""
    return ANCHOR[0] + u - v, ANCHOR[1] + (u + v) / 2 - h


BAKE = {'top': bake(UP), 'left': bake((0.0, 1.0, 0.0)), 'front': bake((1.0, 1.0, 0.0)),
        'right': bake((1.0, 0.0, 0.0))}


def ramp_level(b, anchors):
    """A ramp level by the baked light `b`, piecewise linear through
    `anchors`, each (bake, level), in order of bake, held at the ends."""
    if b <= anchors[0][0]:
        return anchors[0][1]
    for (b0, l0), (b1, l1) in zip(anchors, anchors[1:]):
        if b <= b1:
            return l0 + (l1 - l0) * (b - b0) / (b1 - b0)
    return anchors[-1][1]


def faces(right, front, left, top):
    """A material's levels on the four faces a block shows, by their bake."""
    return ((BAKE['right'], right), (BAKE['front'], front), (BAKE['left'], left), (BAKE['top'], top))


# ---- the solids ----
#
# Ground units (u, v) and height h in px: u runs toward the screen's lower
# right and v toward its lower left, so the face whose normal is +v is the
# left face, the congregation's, and +u the right face, the stokers'. A model
# point is (u G, v G, h).

class Hull(Shape):
    """A convex solid: the points inside every plane (n, k), n . p <= k with
    n a unit outward model normal; `bounds` (lo, hi) hold it. The toolkit's
    trace has boxes and turned solids but no faces at an angle."""

    def __init__(self, material, planes, bounds):
        lo, hi = bounds
        centre = tuple((a + b) / 2 for a, b in zip(lo, hi))
        radius = sum((b - a) ** 2 for a, b in zip(lo, hi)) ** 0.5 / 2
        super().__init__(material, centre, radius)
        self.planes = planes

    def hit(self, o, d):
        near, far, best = -1e18, 1e18, None
        for n, k in self.planes:
            dn = n[0] * d[0] + n[1] * d[1] + n[2] * d[2]
            on = n[0] * o[0] + n[1] * o[1] + n[2] * o[2] - k
            if abs(dn) < 1e-12:
                if on > 0:
                    return None
                continue
            t = -on / dn
            if dn < 0:
                if t > near:
                    near, best = t, n
            elif t < far:
                far = t
            if near > far:
                return None
        if best is None or near <= 0:
            return None
        return near, best, self.material


def plane(c, s, t, r):
    """The half-space c u + s v + t h <= r, in ground units and px, as a
    model plane: (unit normal, offset)."""
    n = (c, s, t * G)
    length = (n[0] ** 2 + n[1] ** 2 + n[2] ** 2) ** 0.5
    return (n[0] / length, n[1] / length, n[2] / length), r * G / length


DIRS = tuple((math.cos(k * math.pi / 4), math.sin(k * math.pi / 4)) for k in range(8))


def octagon(axis, diagonal, lo, hi, bevel=None, shoulder=None, cuts=()):
    """An octagonal prism's planes: its four faces `axis` from the middle,
    its four corners cut `diagonal` from it, from `lo` to `hi` px up;
    `bevel` (h, k) draws its sides in by k a px under h and `shoulder`
    (h, k) by k a px over h; `cuts` are more planes."""
    planes = []
    for k, (c, s) in enumerate(DIRS):
        r = axis if k % 2 == 0 else diagonal
        planes.append(plane(c, s, 0.0, r))
        if bevel:
            planes.append(plane(c, s, -bevel[1], r - bevel[1] * bevel[0]))
        if shoulder:
            planes.append(plane(c, s, shoulder[1], r + shoulder[1] * shoulder[0]))
    planes.append(plane(0.0, 0.0, 1.0, hi))
    planes.append(plane(0.0, 0.0, -1.0, -lo))
    return planes + list(cuts)


def gbox(material, lo, hi):
    """A box in ground units and px."""
    return Box(material, (lo[0] * G, lo[1] * G, lo[2]), (hi[0] * G, hi[1] * G, hi[2]))


PLINTH = ((19.0, 0.0, 5.0), (17.5, 5.0, 10.0))  # each step's half side, foot and top
AXIS = 15.5  # the housing's faces from its middle
DIAGONAL = 27.0 / 2 ** 0.5  # its corners', so the sternum is 8 px across
BASE, TOP = 10.0, 57.0
WAIST = (28.0, 0.15)  # under its chest the housing draws in, k ground units a px
SHOULDER = (50.0, 0.8)
FACE_END = 27.0 - AXIS  # where a face meets the front corner, along it
# The ribs: six brass bands round the chest, each level round the back
# corner and falling toward the sternum, faster as it nears it; a few
# straight lengths a face trace each one's curve.
RIBS = (18.0, 23.0, 28.0, 33.0, 38.0, 43.0)
RIB_H = 2.2
RIB_OUT = 1.0  # how far a rib stands out at rest, ground units
RIB_FLEX = 1.8  # and on the beat
RIB_DROP = 6.0  # how far it falls from the back corner to the sternum, px
STERNUM = 12.5  # where it meets the sternum, along its face
RIB_KNOTS = (-30.0, -FACE_END, -3.0, 4.0, 9.0, STERNUM)
# The sternum: a brass strip down the front corner, 5 px across.
BREAST = (2.5, 1.0, 13.0, 47.0)  # its half width across the screen, how far it stands out, foot, top
# The plate on the left face and the firebox's front on the right face, low,
# on the stokers' side, each standing proud of the ribs even flexed.
PLATE = ((-10.5, AXIS, 26.0), (8.5, AXIS + 2.6, 50.0))
FIREBOX = ((12.5, -6.5, 12.0), (AXIS + 1.0, 3.5, 21.5))
# The pipes: a rank across the screen, each (t, its height over the top),
# standing at (t, -t); the middle one tallest. Each is capped, its lips
# under its cap.
PIPES = ((-6.8, 18.0), (-3.4, 26.0), (0.0, 38.0), (3.4, 29.0), (6.8, 14.0))
PIPE_R = 2.1
SOCKET_R = 2.8
FOOT = (2.0, 6.0)  # the socket's top and the foot's, over the housing's top
JOINT = 0.45  # a pipe's band, this far up its body
LIP_DOWN = 4.5  # the lips' gap under a pipe's top, px


def rib_line(z, along):
    """Rib `z`'s middle height at `along` a face, px."""
    q = min(1.0, max(0.0, (along + FACE_END) / (STERNUM + FACE_END)))
    return z + RIB_H / 2 - RIB_DROP * q ** 1.7


def rib_shapes(z, out_by):
    """Rib `z` as convex lengths standing `out_by` off the housing: the left
    face's along u, standing on +v, and the right face's along v."""
    shapes = []
    a, d = AXIS + out_by, DIAGONAL + out_by
    for along, across in (((1.0, 0.0), (0.0, 1.0)), ((0.0, 1.0), (1.0, 0.0))):
        for lo, hi in zip(RIB_KNOTS, RIB_KNOTS[1:]):
            c0, c1 = rib_line(z, lo), rib_line(z, hi)
            s = (c1 - c0) / (hi - lo)
            mid = c0 - s * lo  # the line: h = mid + s * along
            cuts = (plane(along[0], along[1], 0.0, hi), plane(-along[0], -along[1], 0.0, -lo),
                    plane(across[0], across[1], 0.0, AXIS + 3.0), plane(-across[0], -across[1], 0.0, -8.0),
                    plane(-s * along[0], -s * along[1], 1.0, mid + RIB_H / 2),
                    plane(s * along[0], s * along[1], -1.0, -(mid - RIB_H / 2)))
            h0, h1 = min(c0, c1) - RIB_H, max(c0, c1) + RIB_H
            lo_g = (lo * along[0] + 8.0 * across[0], lo * along[1] + 8.0 * across[1])
            hi_g = (hi * along[0] + (AXIS + 3.0) * across[0], hi * along[1] + (AXIS + 3.0) * across[1])
            shapes.append(Hull('rib', octagon(a, d, h0, h1, WAIST, cuts=cuts),
                               ((lo_g[0] * G, lo_g[1] * G, h0), (hi_g[0] * G, hi_g[1] * G, h1))))
    return shapes


def breast_shape():
    """The sternum's brass strip on the front corner."""
    half, out_by, foot, top = BREAST
    r = DIAGONAL + out_by
    c = 0.5 ** 0.5
    planes = [plane(c, c, 0.0, r), plane(c, c, -WAIST[1], r - WAIST[1] * WAIST[0]),
              plane(-c, -c, 0.0, -(DIAGONAL - 4.0)),
              plane(1.0, -1.0, 0.0, half), plane(-1.0, 1.0, 0.0, half),
              plane(0.0, 0.0, 1.0, top), plane(0.0, 0.0, -1.0, -foot)]
    lo = (DIAGONAL - 4.0) * c - half
    hi = r * c + half
    return Hull('sternum', planes, ((lo * G, lo * G, foot), (hi * G, hi * G, top)))


def pipe_top(tall):
    return TOP + tall


def pipe_band(tall):
    return TOP + FOOT[1] + JOINT * (tall - FOOT[1] - LIP_DOWN - 3.0)


def shapes_of(flex):
    """The machine's solids, the ribs at rest or flexed on the beat."""
    out = []
    for half, z0, z1 in PLINTH:
        out.append(gbox('stone', (-half, -half, z0), (half, half, z1)))
    reach = (DIAGONAL + 2.0) * G
    out.append(Hull('iron', octagon(AXIS, DIAGONAL, BASE, TOP, WAIST, SHOULDER),
                    ((-reach, -reach, BASE), (reach, reach, TOP))))
    for z in RIBS:
        out.extend(rib_shapes(z, RIB_FLEX if flex else RIB_OUT))
    out.append(breast_shape())
    out.append(gbox('plate', *PLATE))
    out.append(gbox('firebox', *FIREBOX))
    for t, tall in PIPES:
        top = pipe_top(tall)
        band = pipe_band(tall)
        segments = [(TOP, TOP + FOOT[0], SOCKET_R * G, SOCKET_R * G),
                    (TOP + FOOT[0], TOP + FOOT[1], 1.5 * G, PIPE_R * G),
                    (TOP + FOOT[1], band, PIPE_R * G, PIPE_R * G),
                    (band, band + 1.5, (PIPE_R + 0.3) * G, (PIPE_R + 0.3) * G),
                    (band + 1.5, top - 2.0, PIPE_R * G, PIPE_R * G),
                    (top - 2.0, top - 1.0, (PIPE_R + 0.35) * G, (PIPE_R + 0.35) * G),
                    (top - 1.0, top, (PIPE_R + 0.2) * G, 0.9 * G)]
        out.append(Lathe('pipe', (t * G, -t * G), segments))
    return out


# ---- the surfaces ----

LEVELS = {
    'stone': faces(2.0, 2.6, 3.3, 4.1),
    'iron': faces(1.4, 2.4, 3.1, 4.0),
    'plate': faces(1.0, 1.8, 2.4, 4.0),
    'firebox': faces(2.0, 2.4, 3.0, 3.4),
    'rib': faces(1.3, 2.0, 2.7, 3.7),
    'sternum': faces(1.6, 2.6, 3.0, 3.8),
    'pipe': ((-0.62, 0.9), (0.17, 2.2), (0.62, 3.4)),
}
RAMP_OF = {'stone': SOOT, 'iron': SOOT, 'plate': SOOT, 'firebox': SOOT, 'rib': BRASS, 'pipe': BRASS,
           'sternum': BRASS,
           'mask': BONE, 'collar': BRASS, 'lips': BRASS, 'drip': BONE}
SHOULDER_SEAM = SHOULDER[0]


def stone(normal, u, v, h, x, y):
    """The plinth's stone: blocks with their joints, a grain, the step's top
    edge worn pale."""
    level = ramp_level(bake(normal), LEVELS['stone'])
    level += (noise(x / 3.0, y / 3.0, SEED + 1, 1 << 20) - 0.5) * 0.6
    grain = rand(SEED, x, y, 3)
    level += 0.6 if grain < 0.05 else -0.7 if grain > 0.95 else 0.0
    if normal[2] < 0.5:
        along = u if abs(normal[1]) > 0.5 else v
        lower = h < PLINTH[0][2]
        joints = (-9.5, 0.5, 10.5) if lower else (-5.0, 5.5)
        if any(abs(along - j) < 0.5 for j in joints):
            return colour(SOOT, level - 1.6, 1, 4), normal
        if h > (PLINTH[0][2] if lower else PLINTH[1][2]) - 1.0:
            level += 0.5  # the arris under a step's top
    return colour(SOOT, level, 1, 4), normal


def iron(normal, u, v, h, x, y):
    """The housing's iron: mottled plates, its seams rusted, its top sooted
    round the pipes' feet."""
    level = ramp_level(bake(normal), LEVELS['iron'])
    level += (noise(u / 5.0 + v / 5.0, h / 5.0, SEED + 2, 1 << 20) - 0.5) * 0.5
    if normal[2] > 0.5:
        near = min(math.hypot(u - t, v + t) for t, _ in PIPES) - SOCKET_R
        stain = max(0.0, 1.0 - near / 6.0) * (0.5 + noise(u / 2.0, v / 2.0, SEED + 5, 1 << 20))
        level -= 1.0 * stain
    if normal[2] < 0.3:
        # the seam where the faces meet the shoulders
        if abs(h - SHOULDER_SEAM) < 0.6:
            r = rand(SEED, x, y, 5)
            if r < 0.35:
                return colour(RUST, 1 if r < 0.2 else 2), normal
            return colour(SOOT, level - 1.2, 0, 5), normal
    return colour(SOOT, level, 0, 5), normal


def brass(material, normal, x, y):
    """Tarnished brass: dull patches, darker where grime sits."""
    level = ramp_level(bake(normal), LEVELS[material])
    level += (noise(x / 2.5, y / 4.0, SEED + 3, 1 << 20) - 0.5) * 0.7
    return colour(BRASS, level, 0, 4), normal


def pipe(normal, u, v, h, x, y, t, tall):
    """A pipe's turned brass, the tops of its socket, band and cap catching
    the light."""
    if normal[2] > 0.9:
        return colour(BRASS, 3.0), normal
    return brass('pipe', normal, x, y)


def pipe_at(u, v):
    """The pipe whose axis lies nearest (u, v)."""
    return min(PIPES, key=lambda p: math.hypot(u - p[0], v + p[0]))


def surface(material, normal, u, v, h, x, y, shadowed):
    """A traced pixel's colour and model normal."""
    if material == 'stone':
        c, n = stone(normal, u, v, h, x, y)
    elif material == 'iron':
        c, n = iron(normal, u, v, h, x, y)
    elif material == 'pipe':
        t, tall = pipe_at(u, v)
        c, n = pipe(normal, u, v, h, x, y, t, tall)
    elif material in ('rib', 'sternum'):
        c, n = brass(material, normal, x, y)
    else:
        level = ramp_level(bake(normal), LEVELS[material])
        level += (noise(x / 4.0, y / 4.0, SEED + 4, 1 << 20) - 0.5) * 0.4
        c, n = colour(SOOT, level, 0, 5), normal
    if shadowed:
        c = darker(c)
    return c, n


# ---- a drawing ----

class Drawing:
    """A frame being drawn: per pixel its colour, its normal in the normal
    map's terms (x right, y down, z toward the viewer), the part it shows
    and, for a traced pixel, its depth and ground point."""

    def __init__(self):
        n = WIDTH * HEIGHT
        self.colour = [CLEAR] * n
        self.normal = [(0.0, 0.0, 1.0)] * n
        self.part = [None] * n
        self.depth = [None] * n
        self.point = [None] * n

    def copy(self):
        other = Drawing()
        other.colour, other.normal, other.part = list(self.colour), list(self.normal), list(self.part)
        other.depth, other.point = list(self.depth), list(self.point)
        return other

    def put(self, x, y, c, normal=None, part=None):
        i = y * WIDTH + x
        self.colour[i] = c
        if normal is not None:
            self.normal[i] = normal
        if part is not None:
            self.part[i] = part

    def at(self, x, y):
        return self.part[y * WIDTH + x] if 0 <= x < WIDTH and 0 <= y < HEIGHT else None


def traced(flex):
    """The machine's solids traced and shaded, a line of a part's darkest
    step where a nearer part stands before it."""
    hits = trace(WIDTH, HEIGHT, ANCHOR, shapes_of(flex), VIEW, shadows=True)
    d = Drawing()
    for i, hit in enumerate(hits):
        if hit is None:
            continue
        s, normal, material, shadowed = hit
        x, y = i % WIDTH, i // WIDTH
        o, ray = VIEW.ray(x, y, ANCHOR)
        p = at_ray(o, ray, s)
        u, v, h = p[0] / G, p[1] / G, p[2]
        c, n = surface(material, normal, u, v, h, x, y, shadowed)
        d.colour[i], d.normal[i], d.part[i] = c, VIEW.to_view(n), material
        d.depth[i], d.point[i] = s, (u, v, h)
    lines = []
    for i, s in enumerate(d.depth):
        if s is None:
            continue
        x, y = i % WIDTH, i // WIDTH
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < WIDTH and 0 <= ny < HEIGHT:
                other = d.depth[ny * WIDTH + nx]
                if other is not None and other < s - 3.0:
                    lines.append(i)
                    break
    for i in lines:
        d.colour[i] = RAMP_OF[d.part[i]][0] + (255,)
    return d


# ---- the death mask ----
#
# A bone cast of one adult face, eyes closed and lips parted, drawn on the
# screen so it reads at 1x, a little turned toward the rows where the
# parish prays: each digit a step of bone, `L` the gap between its lips,
# where the firelight behind it shows. A brass collar rings it, lit at its
# top left; a ring of firelight shows round the collar where it sits in the
# plate; its shadow falls on the plate under it; a tallow drip runs from its
# chin.
MASK = (
    '.....4443....',
    '...34444433..',
    '..3444444332.',
    '.344444443332',
    '.344444433332',
    '3444443333322',
    '3442214322122',
    '3410024310012',
    '3443343433322',
    '3444334433322',
    '.34433443322.',
    '.3433344122..',
    '..33332222...',
    '..32LLLL22...',
    '...334422....',
    '....3332.....',
)
MASK_AT = (-1.0, 38.5)  # its middle on the plate: along u, and h
# The drip from under the chin: (dx, dy, bone step), a thread over the collar
# and down the plate swelling to a bead, lit on its left.
DRIP = ((0, 0, 4), (0, 1, 3), (0, 2, 3), (0, 3, 3), (0, 4, 4), (1, 4, 2), (0, 5, 3), (1, 5, 2), (0, 6, 2))


def mask_origin():
    x, y = screen(MASK_AT[0], PLATE[1][1], MASK_AT[1])
    return round(x - len(MASK[0]) / 2), round(y - len(MASK) / 2)


def mask(d):
    """The mask, its collar, the ring round the collar, its shadow and the
    drip from its chin, on the plate. Returns the firelight's places in it:
    the lips' gap and the collar's ring."""
    x0, y0 = mask_origin()
    face = {(x0 + x, y0 + y): ch for y, row in enumerate(MASK) for x, ch in enumerate(row) if ch != '.'}
    cx = sum(x for x, _ in face) / len(face)
    cy = sum(y for _, y in face) / len(face)
    ring8 = ((-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1))
    collar = {(x + dx, y + dy) for x, y in face for dx, dy in ring8} - set(face)
    ring = {(x + dx, y + dy) for x, y in collar for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))} - set(face) - collar
    shadow = {(x + dx, y + dy) for x, y in ring for dx, dy in ((1, 1), (0, 1), (1, 2))} - set(face) - collar - ring
    for x, y in shadow:
        if d.at(x, y) == 'plate':
            d.put(x, y, colour(SOOT, 1), part='plate')
    for x, y in ring:
        d.put(x, y, BLACK, (0.0, 0.0, 1.0), 'ring')
    for x, y in collar:
        a = -(x - cx) * 0.6 - (y - cy) * 0.8
        step = 4 if a > 5.5 else 3 if a > 1.5 else 2 if a > -3.0 else 1
        nx, ny = x - cx, y - cy
        d.put(x, y, BRASS[step] + (255,), (nx * 0.35, ny * 0.35, 1.0), 'collar')
    lips = set()
    for (x, y), ch in face.items():
        nx, ny = (x - cx) * 0.18, (y - cy) * 0.15
        if ch == 'L':
            d.put(x, y, BLACK, (0.0, 0.0, 1.0), 'lips')
            lips.add((x, y))
        else:
            d.put(x, y, BONE[int(ch)] + (255,), (nx, ny, 1.0), 'mask')
    # the tallow drip from the chin, down over the collar and the plate
    chin = max(face, key=lambda p: (p[1], -p[0]))
    for dx, dy, step in DRIP:
        x, y = chin[0] + dx, chin[1] + 1 + dy
        d.put(x, y, BONE[step] + (255,), (-0.3, 0.0, 1.0), 'drip')
        ring.discard((x, y))
        if d.at(x + 1, y) == 'plate':
            d.put(x + 1, y, colour(SOOT, 1), part='plate')
    return lips, ring


# ---- the choir pipes' lips ----
#
# Each pipe's mouth, under its cap, faces the viewer shaped as parted lips:
# `u` the upper lip, `o` its lit middle, `g` the dark gap, `l` the lower
# lip, `s` the shade under it, in brass.
LIPS = (
    '.uou.',
    'ugggu',
    '.lll.',
    '..s..',
)
LIP_STEPS = {'u': 3, 'o': 4, 'g': 0, 'l': 3, 's': 1}


def mouths():
    """Each pipe's mouth: (its gap's middle on the frame, the pipe)."""
    out = []
    for t, tall in PIPES:
        x, y = screen(t + PIPE_R / 2 ** 0.5, -t + PIPE_R / 2 ** 0.5, pipe_top(tall) - LIP_DOWN)
        out.append(((math.floor(x), math.floor(y)), (t, tall)))
    return out


def pipe_lips(d):
    """The lips on each pipe, the soot streaked down from them and the
    verdigris under each pipe's joints."""
    for k, ((mx, my), (t, tall)) in enumerate(mouths()):
        for j, row in enumerate(LIPS):
            for i, ch in enumerate(row):
                if ch == '.':
                    continue
                x, y = mx - 2 + i, my - 1 + j
                if d.at(x, y) == 'pipe':
                    lean = {'u': -0.5, 'o': -0.6, 'g': 0.0, 'l': 0.5, 's': 0.3}[ch]
                    d.put(x, y, BRASS[LIP_STEPS[ch]] + (255,), (0.0, lean, 1.0), 'lips_pipe')
        # soot down from the mouth: two streaks down the pipe, each its own
        # length, broken toward its foot
        for j, dx in enumerate((-1, 1)):
            length = 4 + int(rand(SEED, round(t * 10), j, 11) * 7)
            for dy in range(length):
                x, y = mx + dx, my + 3 + dy
                part = d.at(x, y)
                if part in ('pipe', 'iron') and rand(SEED, x, y, 12) < 0.85 - dy * 0.06:
                    i = y * WIDTH + x
                    d.put(x, y, SOOT[1 if dy < length - 2 else 2] + (255,) if part == 'pipe'
                          else darker(d.colour[i], 2))
        # verdigris under the joints: a speck or two under the band, run a
        # pixel down on some pipes, and on some a speck under the socket's rim
        bx, by = screen(t + PIPE_R / 2 ** 0.5, -t + PIPE_R / 2 ** 0.5, pipe_band(tall) - 0.5)
        x, y = math.floor(bx) - 1, math.floor(by)
        specks = [((x, y), VERDIGRIS[2]), ((x + 1, y), VERDIGRIS[1])]
        if rand(SEED, k, 13) < 0.6:
            specks.append(((x, y + 1), VERDIGRIS[1]))
        if rand(SEED, k, 14) < 0.6:
            sx, sy = screen(t + SOCKET_R / 2 ** 0.5, -t + SOCKET_R / 2 ** 0.5, TOP + FOOT[0] - 0.5)
            specks.append(((math.floor(sx) + (1 if k % 2 else -1), math.floor(sy)), VERDIGRIS[1]))
        for (x, y), c in specks:
            if d.at(x, y) == 'pipe':
                d.put(x, y, c + (255,))


# ---- the firebox ----
#
# Its front stands proud of the right face: an iron frame round the door's
# leaf, the seam between them a pixel wide all round, a grate's three slots,
# the vents, in the leaf, two hinges on its near edge and a latch on its far
# one. The seam and the vents are where the firelight shows.
LEAF = ((-5.4, 13.4), (2.3, 20.2))  # (v, h) corners of the door's leaf
SLOTS = ((-3.6, -1.6, 0.4), (14.4, 17.4))  # the grate's slots across the leaf: each v, and h from, to


def firebox(d):
    """The door on the firebox's front; returns the seam and the vents."""
    (v0, h0), (v1, h1) = LEAF
    front = [i for i, p in enumerate(d.part) if p == 'firebox' and d.normal[i][0] > 0.5
             and abs(d.point[i][0] - FIREBOX[1][0]) < 0.01]
    leaf = set()
    for i in front:
        _, v, h = d.point[i]
        if v0 <= v <= v1 and h0 <= h <= h1:
            leaf.add((i % WIDTH, i // WIDTH))
    seam = set()
    for i in front:
        p = (i % WIDTH, i // WIDTH)
        if p in leaf:
            continue
        if any((p[0] + dx, p[1] + dy) in leaf for dx in (-1, 0, 1) for dy in (-1, 0, 1)):
            seam.add(p)
    vents = set()
    for x, y in leaf:
        _, v, h = d.point[y * WIDTH + x]
        level = 2.2 + (rand(SEED, x, y, 21) - 0.5) * 0.6
        n = None
        if SLOTS[1][0] <= h <= SLOTS[1][1] and any(abs(v - s) < 0.5 for s in SLOTS[0]):
            vents.add((x, y))
        d.put(x, y, colour(SOOT, level, 1, 4), n, 'leaf')
    for x, y in seam | vents:
        d.put(x, y, BLACK, None, 'seam')
    # the frame round the seam: its top and near edges catch the light
    for x, y in seam:
        for dx, dy, lift in ((0, -1, 1.2), (1, 0, 0.6), (-1, 0, -0.4), (0, 1, -0.6)):
            q = (x + dx, y + dy)
            i = q[1] * WIDTH + q[0]
            if d.part[i] == 'firebox' and q not in seam:
                d.colour[i] = colour(SOOT, ramp_level(bake((1.0, 0.0, 0.0)), LEVELS['firebox']) + lift, 1, 4)
    # hinges on the leaf's near edge, the latch on its far one
    for h in (14.6, 19.0):
        x, y = screen(FIREBOX[1][0], v1, h)
        x, y = math.floor(x), math.floor(y)
        for q in ((x, y), (x, y + 1)):
            if d.at(*q) == 'leaf':
                d.put(q[0], q[1], BRASS[2 if q[1] == y else 1] + (255,))
    x, y = screen(FIREBOX[1][0], v0 + 0.8, 17.2)
    x, y = math.floor(x), math.floor(y)
    for q, step in (((x, y), 3), ((x - 1, y), 2), ((x, y + 1), 1)):
        if d.at(*q) == 'leaf':
            d.put(q[0], q[1], BRASS[step] + (255,))
    return seam | vents


# ---- rivets and rust ----

def rivet_spots():
    """The rivets: on the sternum, a column; along the shoulders' seam on
    both faces; at the plate's corners; at the firebox's corners."""
    spots = []
    c = (DIAGONAL + BREAST[1]) / 2 ** 0.5
    for h in (16.0, 21.0, 26.0, 31.0, 36.0, 41.0, 45.5):
        spots.append((c, c, h - WAIST[1] * max(0.0, WAIST[0] - h) * 0.5, 'sternum', 0.0))
    for a in (-8.0, -2.0, 4.0):
        spots.append((a, AXIS, SHOULDER_SEAM - 1.2, 'iron', 0.0))
        spots.append((AXIS, a, SHOULDER_SEAM - 1.2, 'iron', 0.0))
    (u0, _, h0), (u1, v1, h1) = PLATE
    for u in (u0 + 1.2, u1 - 1.2):
        for h in (h0 + 1.5, h1 - 1.5):
            spots.append((u, v1, h, 'plate', 0.0))
    (_, w0, f0), (u2, w1, f1) = FIREBOX
    for v in (w0 + 0.9, w1 - 0.9):
        for h in (f0 + 0.9, f1 - 0.9):
            spots.append((u2, v, h, 'firebox', 0.0))
    return spots


def rivets(d):
    """Each rivet a pale head and its shadow, some running rust down."""
    for k, (u, v, h, part, _) in enumerate(rivet_spots()):
        x, y = screen(u, v, h)
        x, y = math.floor(x), math.floor(y)
        if d.at(x, y) != part:
            continue
        i = y * WIDTH + x
        if part == 'sternum':
            d.put(x, y, BRASS[4] + (255,), (-0.4, -0.4, 1.0))
            if d.at(x + 1, y + 1) == part:
                d.put(x + 1, y + 1, BRASS[1] + (255,))
            continue
        base = d.colour[i] if d.colour[i][:3] in SOOT else colour(SOOT, 2)
        ramp_step = SOOT.index(base[:3])
        d.put(x, y, SOOT[min(6, ramp_step + 2)] + (255,), (-0.4, -0.4, 1.0))
        if d.at(x + 1, y + 1) == part:
            d.put(x + 1, y + 1, SOOT[max(0, ramp_step - 1)] + (255,))
        if rand(SEED, k, 31) < 0.55 and part in ('iron', 'firebox'):
            run = 2 + int(rand(SEED, k, 32) * 4)
            for dy in range(1, run + 1):
                if d.at(x, y + dy) == part:
                    d.put(x, y + dy, RUST[2 if dy == 1 else 1] + (255,))


def sternum_rust(d):
    """Rust where the iron meets the sternum's brass, run down a pixel or
    two here and there."""
    for i, part in enumerate(d.part):
        if part != 'iron':
            continue
        x, y = i % WIDTH, i // WIDTH
        if d.at(x - 1, y) == 'sternum' or d.at(x + 1, y) == 'sternum':
            r = rand(SEED, x, y, 33)
            if r < 0.45:
                d.put(x, y, RUST[1 if r < 0.3 else 2] + (255,))


# ---- the states ----

def flicker(zone, f):
    """Frame `f`'s firelight on each of `zone`'s places, {(x, y): heat 0 to
    1}: hotter low in the firebox and under the mask, the whole rising and
    falling from frame to frame, each place jittered."""
    swell = (0.62, 1.0, 0.74, 0.9)[f]
    return {p: max(0.0, min(1.0, heat * swell + (rand(SEED, f, p[0], p[1], 41) - 0.5) * 0.45))
            for p, heat in zone.items()}


def fire_steps(heat):
    return GLOW[2] if heat > 0.74 else GLOW[1] if heat > 0.46 else GLOW[0]


VAPOUR_RISE = 2  # px a frame
VAPOUR_PERIOD = 8  # px: the wisp's pattern repeats each four frames
VAPOUR_LONG = 16  # how far a wisp rises from beside its mouth, px, less where the frame's top stops it


def vapour(d, f):
    """Frame `f`'s vapour breathed from each pipe's lips, on drawing `d`:
    {(x, y): colour}, a pixel over the lips' outer corner, then a wisp from
    the air beside the mouth, pale and two pixels wide where it starts and
    then one, rising, swaying away from its pipe until clear of the lips and
    then either way, greying and breaking up as it thins. The pattern climbs
    `VAPOUR_RISE` px a frame and repeats each loop, so the last frame runs
    on into the first."""
    out = {}
    for k, side, corner, (x0, y0) in breaths(d):
        out[corner] = SOOT[6] + (255,)
        phase = rand(SEED, k, 51) * 2 * math.pi
        for rise in range(min(VAPOUR_LONG, y0)):
            tau = (rise - VAPOUR_RISE * f) % VAPOUR_PERIOD
            thin = (rise + 1) / (VAPOUR_LONG + 1)
            if rise > 1 and rand(SEED, k, tau, 52) > 1.0 - 0.8 * thin ** 1.2:
                continue
            sway = (0.2 + 1.3 * thin) * math.sin(2 * math.pi * tau / VAPOUR_PERIOD + phase)
            if rise < 4:
                sway = side * abs(sway)  # away from its pipe until clear of the lips
            x, y = x0 + round(sway), y0 - rise
            lean = 1 if sway >= 0 else -1
            out[(x, y)] = SOOT[7 if thin < 0.4 else 6 if thin < 0.75 else 5] + (255,)
            if rise < 2 or (0.15 < thin < 0.55 and rand(SEED, k, tau, 53) < 0.35):
                out.setdefault((x + lean, y), SOOT[7 if rise < 2 else 6] + (255,))
    return out


def breaths(d):
    """Where each pipe breathes, on drawing `d`: (the pipe, its side, the
    brass pixel at its lips' outer corner the breath leaves by, the pixel of
    air beside its mouth where the wisp starts). Each breathes toward the
    side where its neighbour stands lower, or the rank ends, so its wisp
    rises in the air; the rim between stays whole."""
    out = []
    for k, ((mx, my), (t, _)) in enumerate(mouths()):
        side = -1 if t <= 0 else 1
        x = mx + side
        while d.at(x + side, my) in ('lips_pipe', 'pipe'):
            x += side
        start = x + side
        while d.at(start, my - 2) is not None:
            start += side  # past the rim into the air
        out.append((k, side, (x, my - 1), (start, my - 2)))
    return out


POOL = (22.2, -7.0, 3.6, 7.0)  # its middle (u, v) on the ground and its half reaches along u and v
SPILL = (-6.0, -0.5)  # the v between which the tallow spilt over the plinth from the door's sill


def pool_pixels(d):
    """The cold pool of spilt tallow at the machine's foot, under the door,
    on drawing `d`: {(x, y): (colour, normal)}. The tallow lies along the
    plinth's two ledges under the sill and pools on the ground at the foot,
    its edge lobed and a step darker, a fleck of soot gone cold in it here
    and there. The steps' faces take none: drips down them, a pale stroke a
    column, read as letters. Only a stone or the ground takes it, never the
    rim."""
    out = {}
    lo, hi = SPILL
    for i, part in enumerate(d.part):
        if part != 'stone':
            continue
        u, v, h = d.point[i]
        if not lo <= v <= hi or u < FIREBOX[1][0]:
            continue
        x, y = i % WIDTH, i // WIDTH
        if abs(h - PLINTH[1][2]) < 0.01 or abs(h - PLINTH[0][2]) < 0.01:
            out[(x, y)] = (BONE[3 if rand(SEED, x, y, 64) < 0.75 else 2] + (255,), d.normal[i])
    cu, cv, ru, rv = POOL
    for y in range(HEIGHT):
        for x in range(WIDTH):
            if d.at(x, y) not in (None, 'shade'):
                continue
            u = (y + 0.5 - ANCHOR[1]) + (x + 0.5 - ANCHOR[0]) / 2
            v = (y + 0.5 - ANCHOR[1]) - (x + 0.5 - ANCHOR[0]) / 2
            a, b = (u - cu) / ru, (v - cv) / rv
            angle = math.atan2(b, a)
            edge = 1.0 + 0.16 * math.sin(3 * angle + 0.8) + 0.1 * math.sin(5 * angle + 2.3)
            r = math.hypot(a, b) / edge + (rand(SEED, x, y, 61) - 0.5) * 0.12
            if r >= 1.0:
                continue
            if rand(SEED, x, y, 62) < 0.05:
                c = SOOT[3]
            elif r > 0.74:
                c = BONE[2]
            elif 0.4 < r < 0.7 and u < cu and v < cv and rand(SEED, x, y, 63) < 0.3:
                c = BONE[4]  # a glint where its back edge swells
            else:
                c = BONE[3]
            out[(x, y)] = (c + (255,), (0.0, 0.0, 1.0))
    return out


def in_shade(x, y):
    """Whether pixel (x, y) lies in the shade on the ground under it."""
    u = (y + 0.5 - ANCHOR[1]) + (x + 0.5 - ANCHOR[0]) / 2
    v = (y + 0.5 - ANCHOR[1]) - (x + 0.5 - ANCHOR[0]) / 2
    return abs(u) < 21.5 and abs(v) < 21.5 and abs(u) + abs(v) < 41.0


def rimmed(d):
    """The rim one pixel wide in soot's first step outside the machine, its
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


def pose(flex):
    """The machine drawn whole, at rest or flexed, its firelight's places
    dark: (drawing, {zone: places})."""
    d = traced(flex)
    lips, ring = mask(d)
    pipe_lips(d)
    seam = firebox(d)
    rivets(d)
    sternum_rust(d)
    rimmed(d)
    return d, {'seam': seam, 'lips': lips, 'ring': ring}


def heat_of(zones):
    """Each firelight place's heat: the firebox's hotter low, the lips hot,
    the collar's ring hotter toward its foot."""
    heat = {}
    seam_ys = [y for _, y in zones['seam']]
    lo, hi = min(seam_ys), max(seam_ys)
    for x, y in zones['seam']:
        heat[(x, y)] = 0.55 + 0.45 * (y - lo) / max(1, hi - lo)
    for p in zones['lips']:
        heat[p] = 0.95
    ring_ys = [y for _, y in zones['ring']]
    lo, hi = min(ring_ys), max(ring_ys)
    for x, y in zones['ring']:
        heat[(x, y)] = 0.42 + 0.45 * (y - lo) / max(1, hi - lo)
    return heat


def images():
    """The still and the running frames, {name: (drawing, extra)}, `extra`
    what a frame drew over its pose, and the two poses, {'rest' | 'flexed':
    (drawing, zones)}, for the checks."""
    poses = {'rest': pose(False), 'flexed': pose(True)}
    rest, zones = poses['rest']
    heat = heat_of(zones)
    out = {}
    still = rest.copy()
    for (x, y), (c, n) in pool_pixels(rest).items():
        if still.part[y * WIDTH + x] != 'rim':
            still.put(x, y, c, n, 'pool')
    out['engine_silent'] = (still, {'pool': {(i % WIDTH, i // WIDTH) for i, p in enumerate(still.part) if p == 'pool'}})
    for f in range(FRAMES):
        flexed = f in BEATS
        d, z = poses['flexed' if flexed else 'rest']
        d = d.copy()
        lit = flicker({p: heat.get(p, 0.5) for name in z for p in z[name]}, f)
        for (x, y), h in lit.items():
            d.put(x, y, fire_steps(h))
        wisp = set()
        corners = {corner for _, _, corner, _ in breaths(d)}
        for (x, y), c in vapour(d, f).items():
            if 0 < x < WIDTH - 1 and 0 < y < HEIGHT - 1 and (d.at(x, y) is None or (x, y) in corners):
                d.put(x, y, c, (0.0, 0.0, 1.0), 'vapour')
                wisp.add((x, y))
        out[f'engine_run_{f}'] = (d, {'vapour': wisp, 'flexed': flexed})
    return out, poses


def encoded(d):
    return list(d.colour), [normal_bytes(*n) for n in d.normal]


def compose(made):
    """The four images to write, {name: (width, height, pixels)}: the sheet
    of running frames left to right and the still, each with its normal
    map."""
    frames = [encoded(made[f'engine_run_{f}'][0]) for f in range(FRAMES)]
    still = encoded(made['engine_silent'][0])
    return {'engine_run': sheet.sheet([c for c, _ in frames], (WIDTH, HEIGHT)),
            'engine_run_n': sheet.sheet([n for _, n in frames], (WIDTH, HEIGHT)),
            'engine_silent': (WIDTH, HEIGHT, still[0]),
            'engine_silent_n': (WIDTH, HEIGHT, still[1])}


def still_clip(name, ms):
    """A clip file's bytes holding sprite `name` alone, in `sheet.clip`'s
    format, which names a clip's frames `<sheet>_<n>` and so cannot name a
    plain sprite."""
    sprite = f'{{ "sprite": {json.dumps(name)}, "duration_ms": {ms} }}'
    return f'{{\n  "looping": true,\n  "frames": [\n    {sprite}\n  ]\n}}\n'.encode()


# What the ribs' flex may move: the housing round them, their lines and
# shadows, the rim and the shade, within FLEX_REACH px of a rib in either
# pose; never the mask, its collar and ring, the door or the pipes.
FLEX_PARTS = {None, 'rib', 'iron', 'sternum', 'plate', 'stone', 'firebox', 'rim', 'shade'}
FLEX_REACH = 4


def changed(a, b):
    """How many pixels differ between two frames' colours."""
    return sum(1 for p, q in zip(a, b) if p != q)


def where(places, more=''):
    """A message's account of a set of pixels: the first and how many more."""
    places = sorted(places, key=lambda p: (p[1], p[0]))
    return f'at {places[0]}' + (f' and {len(places) - 1} more{more}' if len(places) > 1 else more)


def problems(made, poses, files):
    """Each way the images break the family's rules, as a message; none when
    they all hold."""
    out = []
    sizes = {'engine_run': (WIDTH * FRAMES, HEIGHT), 'engine_run_n': (WIDTH * FRAMES, HEIGHT),
             'engine_silent': (WIDTH, HEIGHT), 'engine_silent_n': (WIDTH, HEIGHT)}
    for name, (w, h, px) in files.items():
        if (w, h) != sizes[name] or len(px) != w * h:
            out.append(f'{name}.png is {w} x {h} with {len(px)} pixels, not {sizes[name][0]} x {sizes[name][1]}')
    palette = {rgba(c) for c in PALETTE}
    glow, ambers = set(GLOW), set(AMBERS)
    every = [(x, y) for y in range(HEIGHT) for x in range(WIDTH)]
    for name, (d, _) in made.items():
        off = {d.colour[y * WIDTH + x] for x, y in every if d.colour[y * WIDTH + x][3]} - palette
        if off:
            out.append(f'{name} draws {len(off)} colours off the palette, {sorted(off)[0]} first')
        edge = [(x, y) for x, y in every
                if (x in (0, WIDTH - 1) or y in (0, HEIGHT - 1)) and d.colour[y * WIDTH + x][3]]
        if edge:
            out.append(f'{name} draws on its border {where(edge)}')
    still, extra = made['engine_silent']
    rest = poses['rest'][0]
    pool = extra['pool']
    amber = [(x, y) for x, y in every if still.colour[y * WIDTH + x] in ambers]
    if amber:
        out.append(f'engine_silent holds amber {where(amber)}')
    if not pool:
        out.append('engine_silent has no pool of tallow')
    off = [p for p in pool if rest.at(*p) not in (None, 'shade', 'stone')]
    if off:
        out.append(f"engine_silent's tallow lies off the plinth and the ground {where(off)}")
    differ = [(x, y) for x, y in every if (still.colour[y * WIDTH + x], still.normal[y * WIDTH + x])
              != (rest.colour[y * WIDTH + x], rest.normal[y * WIDTH + x]) and (x, y) not in pool]
    if differ:
        out.append(f'engine_silent is not the machine at rest but for its pool, {where(differ)}')
    # the flex: what moves between the poses lies on the housing round the ribs
    flexed = poses['flexed'][0]
    ribs = {(x, y) for x, y in every if 'rib' in (rest.at(x, y), flexed.at(x, y))}
    reach = {(x + dx, y + dy) for x, y in ribs
             for dx in range(-FLEX_REACH, FLEX_REACH + 1) for dy in range(-FLEX_REACH, FLEX_REACH + 1)}
    flex = {(x, y) for x, y in every if (rest.colour[y * WIDTH + x], rest.normal[y * WIDTH + x])
            != (flexed.colour[y * WIDTH + x], flexed.normal[y * WIDTH + x])}
    stray = [p for p in flex if p not in reach or rest.at(*p) not in FLEX_PARTS or flexed.at(*p) not in FLEX_PARTS]
    if stray:
        out.append(f"the ribs' flex moves more than the ribs, {where(stray)}")
    if not flex:
        out.append('the ribs do not flex')
    corners = {corner for _, _, corner, _ in breaths(still)}
    for f in range(FRAMES):
        name = f'engine_run_{f}'
        d, ex = made[name]
        places = set().union(*poses['flexed' if ex['flexed'] else 'rest'][1].values())
        low = [(x, y) for x, y in every if d.colour[y * WIDTH + x] in ambers - glow]
        if low:
            out.append(f"{name} holds amber below its upper three steps {where(low)}")
        lit = {(x, y) for x, y in every if d.colour[y * WIDTH + x] in glow}
        if lit - places:
            out.append(f"{name}'s glow strays from the seams, the lips and the collar's ring {where(lit - places)}")
        if places - lit:
            out.append(f"{name}'s firelight leaves its places dark {where(places - lit)}")
        if not ex['vapour']:
            out.append(f'{name} breathes no vapour')
        air = [p for p in ex['vapour'] if still.colour[p[1] * WIDTH + p[0]] != CLEAR and p not in corners]
        if air:
            out.append(f"{name}'s vapour lies off the air and its pipes' lips {where(air)}")
        allowed = places | ex['vapour'] | pool | (flex if ex['flexed'] else set())
        differ = [(x, y) for x, y in every if (d.colour[y * WIDTH + x], d.normal[y * WIDTH + x])
                  != (still.colour[y * WIDTH + x], still.normal[y * WIDTH + x]) and (x, y) not in allowed]
        if differ:
            out.append(f'{name} is not the still but for firelight, vapour, flex and pool, {where(differ)}')
    runs = [made[f'engine_run_{f}'][0].colour for f in range(FRAMES)]
    inside = [changed(runs[f], runs[f + 1]) for f in range(FRAMES - 1)]
    wrap = changed(runs[-1], runs[0])
    if wrap > 1.5 * max(inside):
        out.append(f'engine_run loops with {wrap} pixels changed from its last frame to its first, '
                   f'more than 1.5 times its largest inside, {max(inside)}')
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=GAME,
                        help="the folder to write under, the game's by default")
    args = parser.parse_args()
    made, poses = images()
    files = compose(made)
    errors = problems(made, poses, files)
    if errors:
        for message in errors:
            print(f'engine: {message}', file=sys.stderr)
        return 1
    sprites = args.out / 'assets' / 'sprites'
    clips = args.out / 'assets' / 'animations'
    sprites.mkdir(parents=True, exist_ok=True)
    clips.mkdir(parents=True, exist_ok=True)
    for name, (w, h, px) in files.items():
        (sprites / f'{name}.png').write_bytes(png.encode_pixels(w, h, px))
    (clips / 'engine_run.json').write_bytes(sheet.clip('engine_run', FRAMES, FRAME_MS, True))
    (clips / 'engine_silent.json').write_bytes(still_clip('engine_silent', FRAME_MS))
    print(f'wrote {len(files)} images and 2 clips to {args.out / "assets"}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
