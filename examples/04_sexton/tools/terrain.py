"""The `terrain` family's builder: the parish's paved ground and its wall,
one terrain, drawn to `tools/direction.md` and the family's notes.

Seven tiles, each with its normal map baked as a file beside it,
`<name>_n.png`:

- `town_ground` and its variants `_b`, `_c` and `_d`, a cell's 64 x 32
  diamond of worn flagstones in soot's first five steps. The slabs lie in two
  courses along the ground's u axis, their head joints staggered, so the
  joints cross a cell's edges at points every ground shares and a slab runs
  on into the next cell. The band 2 px inside all four edges is the same in
  every ground and plain. Inside it, `town_ground` is plain flag, `_b` a
  cracked slab with a chipped corner, `_c` soot and a pale tallow drip
  pooled in a joint and `_d` a brass drain grille with verdigris under its
  rim. A ground's normal map is flat but for its joints and its story, so
  no cell's edge shows as a lit line.
- `town_wall` and its variants `_b` and `_c`, a storey of coursed ashlar
  64 x 96 on its cell's diamond, traced as boxes along `View.iso()`: four
  courses with staggered head joints under a coping capped in tarnished
  brass, soot streaked down both faces from it, its top the lightest face,
  its left face the middle and its right face the darkest. The band 2 px
  inside each face's two upright edges and the coping's profile are the
  same in every wall and plain, and so is the cap, a riveted brass plate
  weathered only at its rims and seams, so any two join in a run. `_b` adds
  a shallow buttress to each face, up to the coping; `_c` sets an ossuary
  niche in each face, three skulls stacked behind a brass grille and an
  unlit tallow stub on its sill.

A tile is drawn in ground terms, as example 03's crypt is: a pixel of a
ground or of a wall's top is a ground point (u, v) of its cell, 0 to 32
each way, u toward the diamond's right corner and v toward its left; a
pixel of a wall's face is a point `a` along the face from its back end and
`h` px up it. A pixel takes what lies under its centre, so a ground is
opaque exactly on its diamond. The light baked into the colours is the
direction's, from the screen's top left (`View.iso()`'s): each surface's
step is turned from its face's by its normal against that light, and the
normal maps carry the same normals, so a lamp plays over the same joints.
Nothing in the family glows, and every drawn pixel is a step of the
family's ramps, read from `house.py`. Every random choice is the toolkit's
`rand` of whole numbers or its `tiled_fbm`, so each run writes the same
pixels.

Before it writes, it checks that each ground's rows are the 2, 6, 10 ... 62
px that meet their neighbours with no gap and no overlap, that each shared
band equals the first tile's in colour and normal, that each tile is its
size, and that every pixel is clear or an opaque colour of the palette; it
writes nothing when one fails.

    python3 -B tools/terrain.py            # write assets/sprites/
    python3 -B tools/terrain.py --out DIR  # write DIR instead

It is the builder of `tools/families/terrain.json`, which `tungsten asset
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
from toolkit.noise import rand, tiled_fbm  # noqa: E402
from toolkit.trace import FLAT, Box, View, at_ray, dot, normal_bytes, trace, unit  # noqa: E402

SPRITES = TOOLS.parent / 'assets' / 'sprites'
CLEAR = (0, 0, 0, 0)
CELL = 32  # a cell's side, in ground units
WIDTH = 64  # every tile's width, its cell's diamond's
GROUND_H = 32
WALL_H = 96
RISE = 64  # a storey, px
VIEW = View.iso()
G = VIEW.ground  # model units in a ground unit
LIGHT = VIEW.light  # the baked light, in the view's terms
GAIN = 2.6  # ramp steps per unit of baked light a surface turns by

SOOT = house.rgb('soot')
BRASS = house.rgb('brass')
VERDIGRIS = house.rgb('verdigris')
BONE = house.rgb('bone')
PALETTE = house.palette('soot', 'brass', 'verdigris', 'bone', 'rust')

GROUNDS = ('town_ground', 'town_ground_b', 'town_ground_c', 'town_ground_d')
WALLS = ('town_wall', 'town_wall_b', 'town_wall_c')


def colour(ramp, level, low=0, high=None):
    """The step of `ramp` nearest `level`, held to [low, high], opaque."""
    high = len(ramp) - 1 if high is None else high
    return ramp[max(low, min(high, math.floor(level + 0.5)))] + (255,)


def bake(normal):
    """The baked light on a view-terms normal, as `View.bake` gives it but
    not held at 0, so a turn away from the light still darkens."""
    return dot(unit(normal), LIGHT)


# ---- the grounds ----
#
# Two courses of slabs along u: the first from v 4 to 19 with head joints at
# u 6 and 21, the second from v 19 round to 36 (4 in the next cell) with
# one at u 13, so three slabs a cell and every joint that reaches an edge
# reaches it at a point all four grounds share. A joint is a groove a unit
# wide, two pixels a row along a 2:1 line, its slabs' corners worn round
# where joints meet. The unit beside a joint is the slab's worn edge, leaned
# toward the joint, so the baked light and a lamp catch the edge that faces
# them: the edge facing the screen's top left takes a pixel's light, the
# others a step of shade. The surface is flat, its normal the view's flat
# one, the ground's own term in the lit shader.
COURSES = ((4.0, 19.0, (6.0, 21.0)), (19.0, 36.0, (13.0,)))
BAND = 2.5  # the shared band's depth inside a ground's edges, in ground units (2.2 px)
GROUND_BASE = 2.55  # the stone's soot step, between #28272c and #3a383e
CORNER = 1.6  # the radius a slab's corner is worn to
# The view's directions of +u and +v on the ground, as the flat normal map reads them.
FLOOR_U, FLOOR_V = (0.8944, 0.4472, 0.0), (-0.8944, 0.4472, 0.0)
FLAT_UP = (0.0, 0.0, 1.0)
GROUND_SEED = 4101


def ground_of(x, y):
    """The ground point (u, v) under pixel (x, y)'s centre on a 64 x 32
    diamond whose top corner is (32, 0)."""
    sx, sy = x + 0.5 - 32, y + 0.5
    return sy + sx / 2, sy - sx / 2


def slab_at(u, v):
    """The slab under (u, v): its (course, index) and its distances to its
    -u, +u, -v and +v edges, each taken past the cell where it wraps."""
    if COURSES[0][0] <= v < COURSES[0][1]:
        k, (v0, v1, heads) = 0, COURSES[0]
    else:
        k, (v0, v1, heads) = 1, COURSES[1]
        v = v if v >= v0 else v + CELL
    before = [h for h in heads if h <= u]
    if before:
        i = heads.index(before[-1])
        start, end = before[-1], heads[i + 1] if i + 1 < len(heads) else heads[0] + CELL
    else:
        i, start, end = len(heads) - 1, heads[-1] - CELL, heads[0]
    return (k, i), u - start, end - u, v - v0, v1 - v


def toward(du, dv):
    """The screen direction, in the flat normal map's terms, of a step (du,
    dv) on the ground."""
    return (du * FLOOR_U[0] + dv * FLOOR_V[0], du * FLOOR_U[1] + dv * FLOOR_V[1], 0.0)


def lean_floor(*turns):
    """The flat normal leaned toward each (screen direction, amount)."""
    n = [0.0, 0.0, 1.0]
    for (dx, dy, _), k in turns:
        n[0] += dx * k
        n[1] += dy * k
    return unit(tuple(n))


def turned(normal):
    """How many steps a ground normal's baked light turns it from flat."""
    return GAIN * (bake(normal) - bake(FLAT_UP))


def stone(u, v, x, y):
    """The flagstone at (u, v): its soot level, its normal and whether it
    lies in a joint. Joints are a unit wide; a slab's corner is worn round,
    widening the joint where joints meet; the unit inside a slab's edge
    leans toward the joint."""
    slab, du, eu, dv, ev = slab_at(u, v)
    level = GROUND_BASE + (rand(GROUND_SEED, slab[0], slab[1], 3) - 0.5) * 0.4
    level += (tiled_fbm(u, v, GROUND_SEED, 8, cell=CELL) - 0.5) * 1.1
    level += (tiled_fbm(u, v, GROUND_SEED + 5, 4, cell=CELL) - 0.5) * 0.5
    grain = rand(GROUND_SEED, x, y, 7)
    level += 0.55 if grain < 0.04 else -0.7 if grain > 0.94 else 0.0
    # worn smooth toward its middle, where feet pass
    level += 0.3 * min(1.0, max(0.0, (min(du, eu, dv, ev) - 1.0) / 5.0))
    # the joint, and the corners worn round where joints meet
    edges = sorted((du, eu, dv, ev))
    corner = edges[1] < CORNER and math.hypot(CORNER - edges[0], CORNER - edges[1]) > CORNER - 0.5
    if edges[0] < 0.5 or corner:
        deep = edges[1] < 0.5 or corner and edges[0] < 0.5
        return (0.0 if deep else 0.85), FLAT_UP, True
    turns = []
    for d, direction in ((du, toward(-1.0, 0.0)), (eu, toward(1.0, 0.0)),
                         (dv, toward(0.0, -1.0)), (ev, toward(0.0, 1.0))):
        if d < 1.5:
            turns.append((direction, 0.6))
    if not turns:
        return level, FLAT_UP, False
    normal = lean_floor(*turns)
    level += turned(normal)
    return level, normal, False


# Each ground's story, inside the band, on the first course's inner slab
# (u 6 to 21, v 4 to 19), each drawn a pixel at a time on the screen so it
# reads at 1x. `_b`: a crack a pixel wide across the slab from joint to
# joint with a short branch, and its left corner broken away in a ragged
# bite, the bedding dark in the notch and the broken edge, which faces the
# light, a step paler. `_c`: soot where a candle stood, darkest where its
# foot was, and the tallow run off the slab into the joints' meeting at its
# front corner and pooled there, pale in the groove. `_d`: a brass drain
# grille, 8 units square on the slab's middle, its rim rolled and a cross
# over the dark sump, verdigris on the stone under its front rim.
CRACK = ((29, 8), (30, 9), (31, 9), (32, 10), (33, 11), (34, 11), (35, 12), (36, 13),
         (37, 14), (38, 14), (39, 15), (40, 16))
CRACK_BRANCH = ((32, 12), (31, 13))
CHIP = 4.4  # how far the break runs into the slab from its left corner, in ground units
SOOT_AT = (32.5, 15.5)  # where the candle stood, on the screen
# The tallow, on the screen: its run off the slab, its pool in the joints.
TALLOW = {(33, 16): 2, (33, 17): 2, (33, 18): 3, (33, 19): 4, (32, 19): 3, (34, 19): 3,
          (34, 20): 3, (35, 19): 2, (35, 20): 2}
DRAIN = (9.5, 7.5, 8.0)  # its back corner (u, v) and its side
DRAIN_VERDIGRIS = ((33, 16), (34, 16), (36, 15))  # under its front rim, a tenth of its brass


def ground_point(name, u, v, x, y):
    """A ground pixel's colour and its normal map's direction."""
    level, normal, joint = stone(u, v, x, y)
    story = None
    if name == 'town_ground_b':
        story = cracked(x, y, joint)
    elif name == 'town_ground_c':
        story = tallow(x, y)
        if story is None:
            level += soot_stain(x, y)
    elif name == 'town_ground_d':
        story = drain(u, v, x, y)
    if story:
        return story
    return colour(SOOT, level, 0, 4), normal


def cracked(x, y, joint):
    """The cracked slab's crack and its broken corner, or None off them."""
    if (x, y) in CRACK:
        return colour(SOOT, 0), FLAT_UP
    if (x, y) in CRACK_BRANCH:
        return colour(SOOT, 1), FLAT_UP
    if joint:
        return None
    bite = chipped(x, y)
    if bite is not None:
        # the notch: the bedding in its depth, the broken stone round it
        return colour(SOOT, 1 if bite < CHIP - 2.0 else 2), FLAT_UP
    if chipped(x - 1, y) is not None:
        # the broken edge, a pixel wide, facing the light across the notch
        return colour(SOOT, 4), lean_floor((toward(-1.0, 1.0), 0.8))
    return None


def chipped(x, y):
    """How far pixel (x, y) lies into the cracked slab's broken corner, or
    None where the slab is whole or the pixel is not the slab's: the bite is
    ragged, a pixel's distance from the corner jittered."""
    u, v = ground_of(x, y)
    slab, du, eu, dv, ev = slab_at(u, v)
    if slab != (0, 0) or min(du, eu, dv, ev) < 0.5:
        return None
    bite = math.hypot(du, ev) + (rand(GROUND_SEED, x, y, 13) - 0.5) * 0.9
    return bite if bite < CHIP else None


def soot_stain(x, y):
    """How far soot darkens the stone under pixel (x, y), in steps: a
    smudge where a candle stood, darkest at its foot, ragged at its edge."""
    r = math.hypot((x + 0.5 - SOOT_AT[0]) / 2.0, y + 0.5 - SOOT_AT[1])
    r += (rand(GROUND_SEED, x, y, 21) - 0.5) * 0.8
    if r < 1.6:
        return -2.0
    return -1.2 if r < 3.2 else 0.0


def tallow(x, y):
    """The tallow's colour and normal at pixel (x, y), or None off it: its
    pool's back edge catching the light, its far end a step down."""
    step = TALLOW.get((x, y))
    if step is None:
        return None
    return colour(BONE, step), FLAT_UP


def drain(u, v, x, y):
    """The drain grille: a rolled brass rim, lit on the sides facing the
    light, and a cross over the dark sump; verdigris on the stone under its
    front rim; or None off it."""
    u0, v0, side = DRAIN
    du, dv = u - u0, v - v0
    if not (0.0 <= du < side and 0.0 <= dv < side):
        if (x, y) in DRAIN_VERDIGRIS:
            return colour(VERDIGRIS, 1), FLAT_UP
        return None
    eu, ev = side - du, side - dv
    if min(du, eu, dv, ev) < 1.0:
        turns = [(direction, 0.7) for d, direction in (
            (du, toward(-1.0, 0.0)), (eu, toward(1.0, 0.0)),
            (dv, toward(0.0, -1.0)), (ev, toward(0.0, 1.0))) if d < 1.0]
        n = lean_floor(*turns)
        return colour(BRASS, 2.4 + turned(n), 1, 3), n
    if abs(du - side / 2) < 0.5 or abs(dv - side / 2) < 0.5:
        return colour(BRASS, 2), FLAT_UP
    return colour(SOOT, 0), FLAT_UP


def ground_pixels(name):
    """A ground's colours and normal-map pixels, row-major."""
    colours, normals = [], []
    for y in range(GROUND_H):
        for x in range(WIDTH):
            u, v = ground_of(x, y)
            if not (0 < u < CELL and 0 < v < CELL):
                colours.append(CLEAR)
                normals.append(FLAT)
                continue
            c, n = ground_point(name, u, v, x, y)
            colours.append(c)
            normals.append(normal_bytes(*n))
    return colours, normals


def ground_band(x, y):
    """Whether pixel (x, y) of a ground lies in the band all four share."""
    u, v = ground_of(x, y)
    return 0 < u < CELL and 0 < v < CELL and min(u, v, CELL - u, CELL - v) < BAND


# ---- the walls ----
#
# A wall is a block on its cell's diamond, 64 px of rise, traced as boxes
# along the view from the tile's ground origin at (32, 64): a ray through a
# pixel's centre meets the nearest face, whose model normal is +u (the
# right face), +v (the left face) or up (the top). A face's point is `a`
# along it from its back end, u on the left face and v on the right, and
# `h` up it. Four courses rise to h 55; over them stands the coping, its
# drip's shadow from 55 to 57, its stone face from 57 to 61, the shadow of
# the brass cap's lip and the lip itself, turned down from the cap.
BEDS = (14.0, 28.0, 42.0)  # the bed joints between the four courses
HEADS = ((9.0, 25.0), (4.0, 17.0), (11.0, 26.0), (5.0, 19.0))  # each course's head joints, `a`
COPING = 55.0  # the coping's drip shadow starts here
DRIP = 57.0  # the coping stone's foot
LIP = 62.0  # the brass cap turned down the coping's face
FACE_BAND = 2.0  # the shared band inside each face's upright edges, px
FACE_BASE = {'left': 4.0, 'right': 3.0}  # each face's soot step
WALL_SEED = 5303
BUTTRESS = (11.0, 21.0, 4.0)  # a buttress's span along its face and its depth
UP = (0.0, 0.0, 1.0)


def model_bake(normal):
    """The baked light on a model normal."""
    return bake(VIEW.to_view(unit(normal)))


def face_frame(side):
    """A face's model normal and its +a direction."""
    return ((0.0, 1.0, 0.0), (1.0, 0.0, 0.0)) if side == 'left' else ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0))


def leaned(normal, *turns):
    """A model normal turned toward each (direction, amount)."""
    n = list(normal)
    for direction, k in turns:
        for i in range(3):
            n[i] += direction[i] * k
    return unit(tuple(n))


def course_of(h):
    c = 0
    while c < len(BEDS) and h >= BEDS[c]:
        c += 1
    return c


STREAK_SEEDS = {'town_wall': 0, 'town_wall_b': 101, 'town_wall_c': 211}


def soot(side, a, h, variant):
    """How far the coping's soot darkens a face at (a, h), in steps: a grime
    under the drip, ragged at its foot, and streaks a pixel wide hanging
    from it, each its own length, thinning to a broken tail. None reaches
    the band inside the face's edges."""
    if not 3.0 <= a < CELL - 3.0 or h >= COPING:
        return 0.0
    col = math.floor(a)
    seed = WALL_SEED + (17 if side == 'right' else 0) + STREAK_SEEDS[variant]
    below = COPING - h
    dark = 0.0
    grime = 2.0 + 3.0 * tiled_fbm(a, 0.0, seed + 3, 4, wrap_v=False, cell=CELL)
    if below < grime:
        dark = -0.75
    if rand(seed, col, 1) < 0.32:
        length = 5.0 + 30.0 * rand(seed, col, 2) ** 1.6
        if below < length:
            fade = below / length
            if fade < 0.7 or rand(seed, col, round(h), 5) > (fade - 0.7) / 0.3:
                dark = min(dark, -1.25 + 0.6 * fade)
    return dark


def face_point(side, a, h, x, y, variant, shadowed=False, heads=None):
    """A face pixel's colour and model normal, at `a` along the face and `h`
    up it; `heads` the head joints along it, each course's own when None and
    none when empty, one stone a course."""
    normal, along = face_frame(side)
    base = FACE_BASE[side]
    a = a % CELL
    face_bake = model_bake(normal)
    if h >= LIP:
        # the cap's lip, turned down over the coping's arris and tarnished as
        # the cap is: its rounded top row worn a step up here and there on the
        # lit face, its lower row grimed
        worn = rand(WALL_SEED, math.floor(a), 43)
        if h >= LIP + 1.0:
            step = (3 if worn < 0.3 else 2) if side == 'left' else (2 if worn < 0.3 else 1)
        else:
            step = 2 if side == 'left' and worn > 0.7 else 1
        return colour(BRASS, step), leaned(normal, (UP, 0.8 if h >= LIP + 1.0 else 0.2))
    if h >= LIP - 1.0:
        return colour(SOOT, base - 1.0, 1, 5), normal  # the lip's shadow on the coping
    if h >= DRIP:
        level = base + 0.35 + (tiled_fbm(a, h, WALL_SEED + 3, 8, wrap_v=False, cell=CELL) - 0.5) * 0.5
        n = normal
        if h < DRIP + 1.0:
            n = leaned(normal, (UP, -0.6))
            level = base + GAIN * (model_bake(n) - face_bake)
        return colour(SOOT, level, 1, 5), n
    if h >= COPING:
        return colour(SOOT, base - 1.2, 1, 5), leaned(normal, (UP, -0.4))  # the drip's shadow
    course = course_of(h)
    lo = 0.0 if course == 0 else BEDS[course - 1]
    hi = BEDS[course] if course < len(BEDS) else COPING
    heads = HEADS[course] if heads is None else heads
    if heads:
        left = min((a - j) % CELL for j in heads)  # to the joint at its -a end
        right = min((j - a) % CELL for j in heads)  # to the joint at its +a end
        stone_id = min(range(len(heads)), key=lambda i: (a - heads[i]) % CELL)
    else:
        left, right, stone_id = CELL, CELL, 7
    level = base + (rand(WALL_SEED, course, stone_id, 1 if side == 'left' else 2) - 0.5) * 0.5
    level += (tiled_fbm(a, h, WALL_SEED + 1, 8, wrap_v=False, cell=CELL) - 0.5) * 0.7
    grain = rand(WALL_SEED, x, y, 7)
    level += 0.5 if grain < 0.04 else -0.6 if grain > 0.95 else 0.0
    bed = (course > 0 and h - lo < 0.5) or (course < len(BEDS) and hi - h < 0.5)
    if bed or left < 0.5 or right < 0.5:
        return colour(SOOT, base - 2.0, 1, 5), normal
    turns = []
    if course < len(BEDS) and hi - h < 1.5:
        turns.append((UP, 0.7))
    elif course > 0 and h - lo < 1.5:
        turns.append((UP, -0.7))
    if left < 1.5:
        turns.append((tuple(-c for c in along), 0.7))
    elif right < 1.5:
        turns.append((along, 0.7))
    n = leaned(normal, *turns) if turns else normal
    level += GAIN * (model_bake(n) - face_bake)
    if h < 1.0:
        level -= 1.0  # the foot, seated on the ground
    level += soot(side, a, h, variant)
    if shadowed:
        level -= 1.0
    return colour(SOOT, level, 1, 5), n


# The cap: a brass plate over each wall's coping, old and tarnished, the
# same on every wall, so a run of walls is a run of plates, each groove
# meeting its neighbour's half at the join and the rivet rows keeping their
# spacing across it. A plate's rims are turned up: those facing the light
# (its -u and +v sides) are polished where weather rubs them, worn patches a
# step up reaching in past them; those facing away hold grime in brass's
# first step, and soot washed against them stains the plate in tongues. The
# field is brass's second step, dull and pitted; verdigris sits in stretches
# of the grooves and at three rivets, under a tenth of the brass; two rivet
# heads glint a step up. Nothing in the field is a shape of its own, since
# the cap repeats along every wall.
CAP_SEED = WALL_SEED + 31


def cap_rivets():
    """The cap's rivets on the screen: each pixel and what it shows, a head
    (`head`, `glint`) or the shadow it casts (`shadow`, `green`). Two sit by
    each edge, a hand in from it, every 16 units along a run."""
    marks = {}
    near, far = 2.75, CELL - 2.75
    spots = []
    for t_near, t_far in ((8.25, 7.75), (24.25, 23.75)):
        spots += [(near, t_near), (far, t_far), (t_near, near), (t_far, far)]
    for k, (u, v) in enumerate(spots):
        x, y = int(31.5 + u - v), int((u + v - 1) / 2)
        marks[(x, y)] = 'glint' if k in (0, 5) else 'head'
        marks.setdefault((x + 1, y), 'green' if k in (2, 3, 7) else 'shadow')
    return marks


CAP_RIVETS = cap_rivets()


def cap_point(u, v, x, y):
    """The cap's pixel at ground point (u, v): its colour and model normal."""
    mark = CAP_RIVETS.get((x, y))
    if mark in ('head', 'glint'):
        return colour(BRASS, 4 if mark == 'glint' else 3), leaned(UP, ((-1.0, 1.0, 0.0), 0.6))
    if mark == 'shadow':
        return colour(BRASS, 1), UP
    if mark == 'green':
        return colour(VERDIGRIS, 1), UP
    lit = min(u, CELL - v)     # how far in from the rims facing the light
    away = min(CELL - u, v)    # and from those facing away
    grime = tiled_fbm(u, v, CAP_SEED + 6, 4, cell=CELL)
    wear = tiled_fbm(u, v, CAP_SEED + 16, 4, cell=CELL)
    stain = tiled_fbm(u, v, CAP_SEED + 12, 8, cell=CELL)
    grain = rand(CAP_SEED, x, y, 3)
    if min(lit, away) < 0.5:
        # the groove at the plate's edge: grime, verdigris along stretches
        if grime > 0.64:
            return colour(VERDIGRIS, 1), UP
        return (colour(SOOT, 1) if grain < 0.35 else colour(BRASS, 1)), UP
    if lit < 1.5 and lit <= away:
        n = leaned(UP, ((-1.0, 0.0, 0.0) if u < 1.5 else (0.0, 1.0, 0.0), 0.5))
        return colour(BRASS, 3 if wear > 0.26 else 2), n
    if away < 1.5:
        n = leaned(UP, ((1.0, 0.0, 0.0) if CELL - u < 1.5 else (0.0, -1.0, 0.0), 0.5))
        if stain > 0.6:
            return colour(SOOT, 2), n
        return colour(BRASS, 1 if grime > 0.3 else 2), n
    if lit < away and lit - 1.5 < 6.0 * (wear - 0.34):
        return colour(BRASS, 3), UP  # worn bright past the rim
    if away < lit:
        if away - 1.5 < 6.5 * (stain - 0.42):
            return (colour(SOOT, 3) if grain < 0.6 else colour(BRASS, 1)), UP
        if away - 1.5 < 2.2 * (grime - 0.35):
            return colour(BRASS, 1), UP
    if grain < 0.04:
        return colour(BRASS, 1), UP  # a pit
    return colour(BRASS, 2), UP


def wall_shapes(variant):
    """The traced boxes of a wall: the block and, for `_b`, a buttress on
    each face up to the coping."""
    shapes = [Box('block', (0.0, 0.0, 0.0), (CELL * G, CELL * G, RISE))]
    if variant == 'town_wall_b':
        a0, a1, depth = BUTTRESS
        shapes.append(Box('buttress', (a0 * G, CELL * G, 0.0), (a1 * G, (CELL + depth) * G, COPING)))
        shapes.append(Box('buttress', (CELL * G, a0 * G, 0.0), ((CELL + depth) * G, a1 * G, COPING)))
    return shapes


def wall_pixels(variant):
    """A wall's colours and normal-map pixels, row-major."""
    anchor = (32, 64)
    hits = trace(WIDTH, WALL_H, anchor, wall_shapes(variant), VIEW, shadows=True)
    colours, normals = [], []
    for i, hit in enumerate(hits):
        x, y = i % WIDTH, i // WIDTH
        if hit is None:
            colours.append(CLEAR)
            normals.append(FLAT)
            continue
        s, normal, material, shadowed = hit
        o, d = VIEW.ray(x, y, anchor)
        p = at_ray(o, d, s)
        c, n = wall_point(variant, normal, material, p[0] / G, p[1] / G, p[2], x, y, shadowed)
        colours.append(c)
        normals.append(normal_bytes(*VIEW.to_view(n)))
    return colours, normals


def wall_point(variant, normal, material, u, v, h, x, y, shadowed):
    """A wall pixel's colour and model normal, by the face it lies on."""
    if normal[2] > 0.5:
        if material == 'buttress':
            # the buttress's weathered top, sloping back under the drip
            if v > CELL:
                n = leaned(UP, ((0.0, 1.0, 0.0), 1.0))
                return colour(SOOT, 5.0, 1, 5), n
            n = leaned(UP, ((1.0, 0.0, 0.0), 1.0))
            return colour(SOOT, 3.4, 1, 5), n
        return cap_point(u, v, x, y)
    side = 'left' if normal[1] > 0.5 else 'right'
    if material == 'buttress':
        a0, a1, depth = BUTTRESS
        if side == 'right' and u < CELL - 0.01:
            # the left face's buttress, its side toward +u: a right face,
            # the arris nearest the light a step up
            return face_point('right', a0 + (v - CELL), h, x, y, variant, heads=())
        if side == 'left' and v < CELL - 0.01:
            # the right face's buttress, its side toward +v: a left face
            return face_point('left', a0 + (u - CELL), h, x, y, variant, heads=())
        a = u if side == 'left' else v
        c, n = face_point(side, a, h, x, y, variant, heads=())
        if side == 'left' and a - a0 < 1.0 and h < COPING:
            n = leaned(n, ((-1.0, 0.0, 0.0), 0.8))  # its arris toward the light
            c = colour(SOOT, FACE_BASE['left'] + 1.0, 1, 5)
        return c, n
    a = u if side == 'left' else v
    if variant == 'town_wall_c':
        found = niche(side, a, h)
        if found:
            return found
    return face_point(side, a, h, x, y, variant, shadowed and side == 'left')


# ---- the ossuary niche ----
#
# A round-headed recess in each face, 13 units wide and 2 deep, its arch
# dressed and its sill a step proud of the face. A ray into the opening
# runs down and toward the face's back end as deep as the recess, so it
# meets the recess's floor, its side or the arch's soffit, or its back, and
# each takes its own light: the floor a step under the face, the back two,
# the side and the soffit three. On the screen, not sheared with the face,
# so each reads at 1x: three skulls stacked in a column on the recess's
# floor, each 7 px wide, a rounded cranium wider than its jaw, two sockets
# with bone between, a nasal gap and the teeth one pale line, parted from
# the skull under it by its jaw's shadow; the brass grille in the opening,
# a bar each side of the column, clear of the skulls by a pixel, and a ring
# under the arch, verdigris at the foot of the bar the stub leaves clear;
# an unlit tallow stub on the sill before the other bar, run down its
# front. The right face's niche is the left's in the mirror, a step
# darker, since the right face stands in shadow.
NICHE_A = 16.5  # its middle along the face
NICHE_HALF = 6.5  # half its width
NICHE_SILL = 15.0  # its floor's height
NICHE_SPRING = 35.5  # where its round head springs
NICHE_DEEP = 2.0  # its depth
# A skull, its top left first: `h` the light catching its crown, `c` bone,
# `s` its shaded side, `o` a socket, `n` the nasal gap, `t` the teeth, `j`
# the jaw's shadow, which parts it from the skull under it.
SKULL = (
    '.hhccc.',
    'hhccccs',
    'hcccccs',
    'hoocoos',
    'coocoos',
    'sccnccs',
    '..ttt..',
    '..jjj..',
)
SKULL_STEPS = {'h': 4, 'c': 3, 's': 2, 'o': 0, 'n': 0, 't': 4, 'j': 0}
# The tallow stub, its top left first: `k` its wick, `h` its rim catching
# the light, `c` tallow, `s` its shaded side, `d` the run down the sill.
STUB = (
    '.k',
    'hc',
    'cs',
    'cs',
    'd.',
    'd.',
)
STUB_STEPS = {'h': 4, 'c': 3, 's': 2, 'd': 3}
# The left face's screen columns: the skulls' middle, the grille's bars,
# the stub's left column; the right face's are these in the mirror.
COLUMN_X = 16
BARS_X = (11, 21)
STUB_X = 21


def in_opening(da, h):
    """Whether (da, h), `da` from the niche's middle, lies in its opening."""
    head = h - NICHE_SPRING
    return abs(da) < NICHE_HALF and h >= NICHE_SILL and (head < 0 or da * da + head * head < NICHE_HALF ** 2)


def niche(side, a, h):
    """The niche's pixel at (a, h) on a face: its colour and model normal,
    or None outside it."""
    normal, along = face_frame(side)
    base = FACE_BASE[side]
    da = a - NICHE_A
    head = h - NICHE_SPRING
    if in_opening(da, h):
        t = 0.0
        while t < NICHE_DEEP:
            t += 0.05
            if h - t < NICHE_SILL:
                return colour(SOOT, base - 1.0, 1, 5), UP  # the floor
            if not in_opening(da - t, h - t):
                return colour(SOOT, base - 3.0, 1, 5), along  # the side or the soffit
        return colour(SOOT, base - 2.0, 1, 5), normal  # the back
    if abs(da) < NICHE_HALF + 1.0 and h >= NICHE_SILL and (
            head < 0 or da * da + head * head < (NICHE_HALF + 1.0) ** 2):
        # the opening's dressed splay, turned toward its middle: its colour
        # by its normal against the light, a half step paler for the tooling
        if head > 0 and da * da + head * head > NICHE_HALF ** 2 and abs(da) < head * 1.5:
            n = leaned(normal, (UP, -0.7))
        else:
            n = leaned(normal, (along, 0.7 if da < 0 else -0.7))
        level = base + 0.5 + GAIN * (model_bake(n) - model_bake(normal))
        return colour(SOOT, level, 1, 5), n
    if NICHE_SILL - 3.0 <= h < NICHE_SILL and abs(da) < NICHE_HALF + 1.0:
        # the sill: its top lit, its front, and its shadow on the face under it
        if h >= NICHE_SILL - 1.0:
            n = leaned(normal, (UP, 1.2))
            return colour(SOOT, base + GAIN * (model_bake(n) - model_bake(normal)), 1, 5), n
        if h >= NICHE_SILL - 2.0:
            return colour(SOOT, base, 1, 5), normal
        return colour(SOOT, base - 1.0, 1, 5), normal
    return None


def ossuary(colours, normals, side):
    """The skulls, the grille and the stub, drawn over a face's niche on
    the screen."""
    normal, along = face_frame(side)
    flat_face = normal_bytes(*VIEW.to_view(normal))
    dim = 0 if side == 'left' else 1  # the right face's, a step darker

    def column(x):
        return x if side == 'left' else WIDTH - 1 - x

    def row_at(x, h, depth=0.0):
        """The row of the left face's point at screen column x, `h` up and
        `depth` behind the face."""
        return math.floor(80 + (x + 0.5 - depth) / 2 - depth / 2 - h)

    def put(x, y, c, n=flat_face):
        x = column(x)
        colours[y * WIDTH + x] = c
        normals[y * WIDTH + x] = n

    def round_normal(across, down):
        """A rounded piece's normal by its pixel's place in the piece as
        the left face draws it: the right face's columns are mirrored, so
        its lean across the screen is too."""
        return normal_bytes(across if side == 'left' else -across, down, 1.0)

    # the skulls, a unit behind the opening, stacked on its floor, each
    # parted from the one under it by its jaw's shadow
    floor_y = row_at(COLUMN_X, NICHE_SILL, 1.0)
    tall, wide = len(SKULL), len(SKULL[0])
    mid_i, mid_j = (wide - 1) / 2, (tall - 1) / 2
    for k in range(3):
        top = floor_y - tall * (k + 1) + 1
        for j, row in enumerate(SKULL):
            for i, ch in enumerate(row):
                if ch == '.':
                    continue
                n = flat_face
                if ch in 'hcs':
                    n = round_normal((i - mid_i) / mid_i * 0.9, (j - mid_j) / mid_j * 0.9 - 0.2)
                put(COLUMN_X - wide // 2 + i, top + j, colour(BONE, SKULL_STEPS[ch] - dim), n)
    # the grille, in the opening's plane: a bar each side of the column up
    # to the arch's spring, and a ring under the arch joining them
    for x in range(WIDTH // 2):
        for y in range(WALL_H):
            a, h = x + 0.5, 80 + (x + 0.5) / 2 - (y + 0.5)
            da, head = a - NICHE_A, h - NICHE_SPRING
            if not in_opening(da, h):
                continue
            bar = x in BARS_X and head < 0.0
            ring = head >= 0.0 and abs(math.hypot(da, head) - abs(BARS_X[0] + 0.5 - NICHE_A)) < 0.5
            if bar or ring:
                put(x, y, colour(BRASS, 3 - dim), flat_face)
    # verdigris at the foot of the bar the stub leaves clear: the stub
    # stands before the other's
    for x in BARS_X:
        if x != STUB_X:
            put(x, row_at(x, NICHE_SILL - 0.5), colour(VERDIGRIS, 1 - dim))
    # the stub, on the sill in front of the grille
    base_y = row_at(STUB_X, NICHE_SILL) - 3
    for j, row in enumerate(STUB):
        for i, ch in enumerate(row):
            if ch == '.':
                continue
            if ch == 'k':
                put(STUB_X + i, base_y + j, colour(SOOT, 0))
                continue
            n = round_normal((i - 0.5) * 0.8, -0.2)
            put(STUB_X + i, base_y + j, colour(BONE, STUB_STEPS[ch] - dim), n)


def draw(name):
    """A tile's (width, height, colours, normals)."""
    if name in GROUNDS:
        colours, normals = ground_pixels(name)
        return WIDTH, GROUND_H, colours, normals
    colours, normals = wall_pixels(name)
    if name == 'town_wall_c':
        for side in ('left', 'right'):
            ossuary(colours, normals, side)
    return WIDTH, WALL_H, colours, normals


def wall_band(x, y):
    """Whether pixel (x, y) of a wall lies in what all three share: the cap,
    the coping's profile and the band inside each face's upright edges."""
    px, py = x + 0.5, y + 0.5
    if abs(px - 32) / 32 + abs(py - 16) / 16 < 1:
        return True
    if px < 32:
        a, h = px, 80 + px / 2 - py
    else:
        a, h = 64 - px, 80 + 32 - px / 2 - py
    return 0 < h < RISE and (h >= COPING or a < FACE_BAND or a > CELL - FACE_BAND)


def problems(images):
    """What is wrong with the drawn tiles, empty when nothing is."""
    allowed = {tuple(int(c[i:i + 2], 16) for i in (1, 3, 5)) + (255,) for c in PALETTE}
    wrong = []
    for name, (width, height, colours, normals) in images.items():
        want = (WIDTH, GROUND_H) if name in GROUNDS else (WIDTH, WALL_H)
        if (width, height) != want or len(colours) != width * height or len(normals) != width * height:
            wrong.append(f'{name}: {width} x {height}, not {want[0]} x {want[1]}')
            continue
        off = [i for i, c in enumerate(colours) if c != CLEAR and tuple(c) not in allowed]
        if off:
            i = off[0]
            wrong.append(f'{name}: pixel ({i % width}, {i // width}) is {colours[i]}, '
                         f'no colour of the palette, and {len(off) - 1} more')
        if name in GROUNDS:
            for y in range(height):
                drawn = [colours[y * width + x][3] == 255 for x in range(width)]
                run = 4 * min(y, 31 - y) + 2
                left = (width - run) // 2
                if drawn != [left <= x < left + run for x in range(width)]:
                    wrong.append(f"{name}: row {y} is not the diamond's {run} px")
                    break
    for names, band, size in ((GROUNDS, ground_band, (WIDTH, GROUND_H)), (WALLS, wall_band, (WIDTH, WALL_H))):
        first = images[names[0]]
        for name in names[1:]:
            other = images[name]
            for y in range(size[1]):
                differs = [x for x in range(size[0]) if band(x, y) and (
                    first[2][y * size[0] + x] != other[2][y * size[0] + x]
                    or first[3][y * size[0] + x] != other[3][y * size[0] + x])]
                if differs:
                    wrong.append(f"{name}: its shared band differs from {names[0]}'s at ({differs[0]}, {y})")
                    break
    return wrong


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=SPRITES,
                        help='the folder to write, assets/sprites/ by default')
    args = parser.parse_args()
    images = {name: draw(name) for name in GROUNDS + WALLS}
    wrong = problems(images)
    if wrong:
        for line in wrong:
            print(f'terrain: {line}', file=sys.stderr)
        return 1
    args.out.mkdir(parents=True, exist_ok=True)
    for name, (width, height, colours, normals) in images.items():
        (args.out / f'{name}.png').write_bytes(png.encode_pixels(width, height, colours))
        (args.out / f'{name}_n.png').write_bytes(png.encode_pixels(width, height, normals))
    print(f'wrote {2 * len(images)} images to {args.out}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
