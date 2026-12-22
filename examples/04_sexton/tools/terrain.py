"""The `terrain` family's builder: the parish's paved ground and its wall,
one terrain, drawn at three texels a px in treatment D to
`tools/direction.md` and the family's notes.

Two tiles, each with its normal map baked as a file beside it,
`<name>_n.png`:

- `town_ground`, 192 x 96 texels, one cell's diamond of worn flags that
  repeats alone across the town: two courses a cell along the diamond's x
  axis, three flags whose head joints stagger, every joint along one of the
  diamond's axes and crossing its edges at the same points on all four
  sides, so each edge joins its neighbour's. Each flag is its own quiet tone
  of soot's first five steps and one carries a short crack, which keeps out
  of the band six texels inside the edges. Its normal map is flat but for
  its joints, so no cell's edge shows as a lit line.
- `town_wall`, 192 x 288 texels, a storey of coursed ashlar on its cell's
  diamond, 64 px of rise: four courses with staggered head joints, a narrow
  rail of tarnished brass riveted every 8 px under the coping's lip with
  verdigris at its joints, the coping one stone band over its drip line,
  soot run down both faces from under the rail, each run its own length,
  and damp at the foot; its top the lightest face, its left face the
  middle and its right face the darkest.

Each is a signed-distance model (`toolkit.sdf`) traced along the iso view
one ray at each texel's centre, at three texels a px, and shaded by
`toolkit.ink`'s tile pass: each texel a step of its material's ramp, the
wall's by its baked light and the ground's by its flag's tone and its worn
edges' light, a light 4 x 4 ordered dither between two steps, the joints two
steps darker and the crack one, no ink. The ground is a paving whose surface
falls into its joints, the wall a block whose faces its joints carve. Both
repeat every cell along the runs they lie in, the ground both ways, the wall's
left face and top along x and its right face and top along y, so a tile
meets its neighbours unbroken; each is traced past its cell and cut to its
exact outline on the frame, the ground's diamond and the wall's prism. The
band six texels inside each upright edge of the wall's faces is plain, as
the coping's profile is, so the wall joins itself in a run.

Every number is elementwise float64 arithmetic, and every random choice the
toolkit's `noise.rand` of whole numbers on a lattice that wraps at the
cell, so a build draws the same bits on any machine and numpy from 1.26.

Before it writes, it checks that the ground's rows are the 2, 6, 10 ... 190
texels that meet their neighbours' with no gap and no overlap and that the
band six texels inside its edges is plain, that the wall fills its prism
and nothing past it and that the bands inside its faces' upright edges are
plain, and that every texel is clear or an opaque colour of the family's
palette; it writes nothing when one fails.

    python3 -B tools/terrain.py            # write assets/sprites/
    python3 -B tools/terrain.py --out DIR  # write DIR instead

It is the builder of `tools/families/terrain.json`, which `tungsten asset
build` runs, and needs numpy, as `sdf` and `ink` do.
"""
import argparse
import functools
import math
import pathlib
import sys

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import numpy as np  # noqa: E402

import house  # noqa: E402
from toolkit import colour, ink, noise, sdf  # noqa: E402

SPRITES = TOOLS.parent / 'assets' / 'sprites'
TEXELS = 3
CELL = 32.0  # a cell's side, px of ground
RISE = 64.0  # a storey, px
G = sdf.GROUND  # model units a px of ground
SOOT = house.ramp('soot')
BRASS = house.ramp('brass')
VERDIGRIS = house.ramp('verdigris')
OUTLINE = SOOT[0]  # `ink`'s ink, which a tile never takes
PALETTE = house.palette('soot', 'brass', 'verdigris', 'bone', 'rust')
BAND = 6  # texels inside an edge that stay plain
# A texel's distance from a diamond's edge on the screen, a px of ground
# across it being 2/sqrt(5) px of the screen.
ACROSS = TEXELS * 2.0 / math.sqrt(5.0)


def wrap(x, period):
    """`x` brought into [0, period)."""
    return x - period * np.floor(x / period)


def apart(x, at, period=CELL):
    """How far `x` lies from the nearest of `at` and its repeats."""
    d = wrap(x - at, period)
    return np.minimum(d, period - d)


@functools.lru_cache(maxsize=None)
def corners(seed, across, down):
    """A lattice's values, `noise.rand(i, j, seed)` at row j and column i."""
    return np.array([[noise.rand(i, j, seed) for i in range(across)] for j in range(down)])


def lattice(x, y, seed, across, down):
    """Value noise from 0 to 1 at lattice coordinates (x, y), repeating every
    `across` cells across and `down` down: the toolkit's `noise.noise` on
    arrays, with its values."""
    table = corners(seed, across, down)
    left, top = np.floor(x), np.floor(y)
    fx, fy = x - left, y - top
    fx, fy = fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy)
    x0, x1 = wrap(left, across).astype(np.int64), wrap(left + 1.0, across).astype(np.int64)
    y0, y1 = wrap(top, down).astype(np.int64), wrap(top + 1.0, down).astype(np.int64)
    a, b, c, d = table[y0, x0], table[y0, x1], table[y1, x0], table[y1, x1]
    return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy


def tiled(u, v, seed, size, across=CELL, down=CELL):
    """Two octaves of `lattice` over px, features about `size` across, as
    the toolkit's `noise.tiled_fbm`: from 0 to 1, repeating every `across`
    px along u and `down` along v, each a whole number of `size`s."""
    cu, cv = int(across // size), int(down // size)
    return (0.65 * lattice(u / size, v / size, seed, cu, cv)
            + 0.35 * lattice(2.0 * u / size, 2.0 * v / size, seed + 7, 2 * cu, 2 * cv))


def facing(frame):
    """How squarely each texel's normal faces the baked light."""
    view, light = frame.view_normal(), frame.light
    return view[..., 0] * light[0] + view[..., 1] * light[1] + view[..., 2] * light[2]


def cut_to(frame, inside):
    """`frame` with only the texels of `inside` drawn."""
    fields = dict(frame.__dict__)
    fields['hit'] = frame.hit & inside
    fields['part'] = np.where(inside, frame.part, -1)
    return sdf.Frame(**fields)


def screen(size):
    """Each texel's centre in px of a frame of `size` px: (x, y)."""
    rows, columns = np.mgrid[0:int(size[1]) * TEXELS, 0:int(size[0]) * TEXELS]
    return (columns + 0.5) / TEXELS, (rows + 0.5) / TEXELS


def worn(inward, sunk, edge):
    """How far a surface lies under its face, `inward` px in from the edge
    of its joint: `sunk` in the joint, rounding up to the face over `edge`."""
    t = sdf.clamp(1.0 - inward / edge)
    return sunk * t * t


def to_line(x, y, points):
    """Each point's distance from the line through `points`."""
    best = np.full(np.shape(x), np.inf)
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        dx, dy = bx - ax, by - ay
        t = sdf.clamp(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy))
        ex, ey = x - ax - t * dx, y - ay - t * dy
        best = np.minimum(best, np.sqrt(ex * ex + ey * ey))
    return best


# ---- the ground ----
#
# The paving in px of ground (gx, gy) from the cell's back corner, repeating
# every 32 both ways. Two courses a cell run along x, the first over gy 4.5
# to 20.5 and the second on round to 36.5, its flag a cell long; their head
# joints stagger, and no joint runs along a cell's edge. A joint wanders a
# little from its line, wraps with the cell and is a groove; a flag's edge
# rounds down into it and its corners are worn round where joints meet.
GROUND_SIZE = (64, 32)  # px, 192 x 96 texels
GROUND_AT = (32.0, 0.0)  # the cell's back corner on the frame, px
GROUND_SEED = 4101
BEDS = (4.5, 20.5)  # the bed joints' lines along y
HEADS = ((7.0, 22.5), (14.5,))  # each course's head joints along x
FLAG = 2.95  # a flag's place on soot's ramp, before its tone
TONES = (0.0, 0.3, -0.3)  # each flag's tone, in ramp steps: the first course's two, the second's
JOINT = 0.42  # half a joint's width
EDGE = 1.0  # how far in from its joint a flag's edge rounds down
CORNER = 1.4  # how far round a flag's corner is worn
SUNK = 0.6  # a joint's depth, px
WANDER = 0.3  # how far a joint strays from its line
# The crack, on the first course's first flag, well inside the band.
CRACK = ((11.2, 9.0), (12.9, 10.8), (13.6, 12.6), (15.5, 13.9))
CRACK_WIDTH = 0.22  # half its width
LIFT = 2.4  # ramp steps a unit of the light's facing turns a flag's worn edge by
LIT = 0.5  # how far in from its joint the worn edge takes the light, px: under 2 texels across


def paving(gx, gy):
    """The paving at ground points: each point's flag (0 and 1 the first
    course's, 2 the second's) and how far in from its flag's edge it lies,
    0 or less in a joint."""
    u = gx + WANDER * 2.0 * (tiled(gx, gy, GROUND_SEED + 1, 8.0) - 0.5)
    v = gy + WANDER * 2.0 * (tiled(gx, gy, GROUND_SEED + 2, 8.0) - 0.5)
    first = wrap(v - BEDS[0], CELL) < BEDS[1] - BEDS[0]
    bed = np.minimum(apart(v, BEDS[0]), apart(v, BEDS[1]))
    head = np.where(first, np.minimum(apart(u, HEADS[0][0]), apart(u, HEADS[0][1])), apart(u, HEADS[1][0]))
    flag = np.where(first, np.where(wrap(u - HEADS[0][0], CELL) < HEADS[0][1] - HEADS[0][0], 0, 1), 2)
    across, along = bed - JOINT, head - JOINT
    ca, cb = np.maximum(CORNER - across, 0.0), np.maximum(CORNER - along, 0.0)
    inward = np.where((ca > 0.0) & (cb > 0.0), CORNER - np.sqrt(ca * ca + cb * cb),
                      np.minimum(across, along))
    return flag, inward


def paving_distance(p):
    """The paving's surface, z falling into its joints, as a distance: the
    height over it, at most its slope's share past the true distance."""
    _, inward = paving(p[..., 0] / G, p[..., 1] / G)
    return (p[..., 2] + worn(inward, SUNK, EDGE)) * 0.65


def ground_paint(frame, names):
    """Each flag's place on soot's ramp, its own tone, a fine grain and its
    worn edges' light, in place of the place the traced light gives it,
    whose occlusion would lift each flag's middle; the joints' material."""
    gx, gy = frame.point[..., 0] / G, frame.point[..., 1] / G
    flag, inward = paving(gx, gy)
    # A fine grain, under half a step either way.
    grain = ((tiled(gx, gy, GROUND_SEED + 5, 2.0) - 0.5) * 0.6
             + (tiled(gx, gy, GROUND_SEED + 6, 1.0) - 0.5) * 0.4)
    edge = np.where((inward > 0.0) & (inward < LIT), LIFT * (facing(frame) - FLAT_FACING), 0.0)
    stone = GROUND_MATERIALS['stone']
    traced = stone.lo + sdf.clamp(ink.lit(frame) + stone.bias) * (stone.hi - stone.lo)
    shift = FLAG + np.array(TONES)[flag] + grain + edge - traced
    return np.where(frame.hit, shift, 0.0), np.where(frame.hit & (inward <= 0.0), 'joint', '')


def cracked(frame):
    """The crack's texels: on its flag, out of the flag's worn edge."""
    gx, gy = frame.point[..., 0] / G, frame.point[..., 1] / G
    _, inward = paving(gx, gy)
    return frame.hit & (to_line(wrap(gx, CELL), wrap(gy, CELL), CRACK) < CRACK_WIDTH) & (inward > EDGE)


# The flat paving's facing to the light, from which a worn edge turns.
FLAT_FACING = sdf.DOWN[2] * sdf.unit(sdf.LIGHT)[1] + sdf.TOWARD[2] * sdf.unit(sdf.LIGHT)[2]
GROUND_MATERIALS = {
    'stone': ink.Material(SOOT, 1, 4),
    'joint': ink.Material(SOOT, 2, 2),
}
# A ground normal's directions on the flat normal map: +x and +y of the
# ground on the screen, and up toward the viewer.
FLOOR_X = (2.0 / math.sqrt(5.0), 1.0 / math.sqrt(5.0))
FLOOR_Y = (-2.0 / math.sqrt(5.0), 1.0 / math.sqrt(5.0))


def diamond():
    """The texels whose centres lie on the cell's diamond."""
    x, y = screen(GROUND_SIZE)
    sx, sy = x - GROUND_AT[0], y - GROUND_AT[1]
    gx, gy = sy + sx / 2.0, sy - sx / 2.0
    return (gx > 0.0) & (gx < CELL) & (gy > 0.0) & (gy < CELL), (gx, gy)


def ground_map(frame):
    """The ground's normal map: the paving's normals with the ground as the
    sprite's plane, flat on a flag's face and leaning toward its joints."""
    n = frame.normal
    x = n[..., 0] * FLOOR_X[0] + n[..., 1] * FLOOR_Y[0]
    y = n[..., 0] * FLOOR_X[1] + n[..., 1] * FLOOR_Y[1]
    z = n[..., 2]
    size = np.maximum(np.sqrt(x * x + y * y + z * z), 1e-9)
    levels = [np.floor((c / size + 1.0) * 127.5 + 0.5) for c in (x, y, z)]
    normal = np.zeros(frame.hit.shape + (4,), np.uint8)
    normal[...] = ink.FLAT
    for k, level in enumerate(levels):
        normal[..., k] = np.where(frame.hit, np.minimum(np.maximum(level, 0.0), 255.0), normal[..., k])
    return normal


def draw_ground():
    """The ground's image, its normal map and what its checks read."""
    model = sdf.Model().add('paving', paving_distance, 'stone')
    inside, (gx, gy) = diamond()
    frame = cut_to(sdf.trace(model, GROUND_SIZE, GROUND_AT, TEXELS), inside)
    crack = cracked(frame)
    _, inward = paving(frame.point[..., 0] / G, frame.point[..., 1] / G)
    joints = frame.hit & ((inward <= 0.0) | crack)
    image, _, _ = ink.ink(frame, GROUND_MATERIALS, OUTLINE, tile=True, joints=joints,
                          paint=ground_paint)
    edge = np.minimum(np.minimum(gx, gy), np.minimum(CELL - gx, CELL - gy)) * ACROSS
    return {'image': image, 'normal': ground_map(frame), 'inside': inside,
            'band': inside & (edge < BAND), 'marks': crack}


# ---- the wall ----
#
# A block on its cell's diamond, 64 px of rise, in px of ground (gx, gy)
# from the cell's back corner and z up. Its left face looks along +y and
# runs along x, its right face looks along +x and runs along y, and a point
# of a face is `a` along it and `z` up it. Four courses of stones rise to
# the joint under the rail; the rail runs to the joint at the coping's lip,
# its drip line; the coping is one plain band up to the top, which is plain
# stone. A joint is a groove its stones' edges round down into; the rail is
# a bar between two of them, its rivets domes on it every 8 px and its
# joints hairlines. Each face's pattern repeats every 32 px along it and no
# head joint, rivet, rail joint or mark comes within the band inside its
# upright edges, so walls in a run meet unbroken.
WALL_SIZE = (64, 96)  # px, 192 x 288 texels
WALL_AT = (32.0, 64.0)  # the cell's back corner on the ground, on the frame, px
WALL_SEED = 5303
LINES = (13.5, 27.5, 41.5, 54.8, 58.0)  # the joints across a face: three beds, under the rail, the drip line
HEADS_ON = {
    'left': ((9.0, 25.0), (4.5, 17.5), (11.0, 27.0), (6.0, 20.0)),
    'right': ((5.0, 20.5), (12.0, 26.5), (7.5, 22.0), (13.5, 28.0)),
}
STONE_JOINT = 0.38  # half a joint's width between stones
RAIL_JOINT = 0.16  # and between the rail's lengths
RAIL_JOINTS = (8.0, 24.0)  # along a face
RIVET_Z = 56.4  # the rivets' line
RIVET = 0.62  # a rivet's radius
RIVET_PROUD = 0.28  # how far it stands off the rail
STONE_EDGE = 0.75  # how far in from a joint a stone's edge rounds down
STONE_SUNK = 0.5  # a joint's depth
BACK = 4.0  # how far past the cell's back the block is traced, then cut away
FOOT = 2.0  # and how far under the ground, so its joints' grooves meet the foot
# Soot run down a face from under the rail: (a, its length, its width), px.
STREAKS = {
    'left': ((8.4, 27.0, 1.8), (15.8, 10.5, 1.4), (23.6, 34.0, 2.0)),
    'right': ((6.8, 16.0, 1.5), (14.6, 31.0, 2.0), (24.4, 12.0, 1.4)),
}
DAMP = 7.0  # how high damp reaches up the foot, px
# Each face's place on the stone's ramp, and each stone's tone: (course,
# stone) to ramp steps.
FACE_SHIFT = {'top': 0.15, 'left': 0.0, 'right': 0.0}
STONE_TONES = ((0.15, -0.2), (-0.1, 0.25), (0.2, -0.15), (-0.2, 0.1))


def joints_on(a, z, heads):
    """A face's joints at (a along it, z up it): each point's course, 0 to 3
    the stones', 4 the rail's and 5 the coping's, its stone along its course,
    how far in from its stone's or the rail's edge it lies, 0 or less in a
    joint, and how far from the edge of a joint along it, a head joint or
    the rail's."""
    course = np.zeros(np.shape(z), np.int64)
    across = np.full(np.shape(z), np.inf)
    for line in LINES:
        course = course + (z >= line)
        across = np.minimum(across, np.abs(z - line))
    along = np.full(np.shape(z), np.inf)
    stone = np.zeros(np.shape(z), np.int64)
    for c, (first, second) in enumerate(heads):
        here = course == c
        along = np.where(here, np.minimum(apart(a, first), apart(a, second)) - STONE_JOINT, along)
        stone = np.where(here & (wrap(a - first, CELL) >= second - first), 1, stone)
    rail = course == 4
    along = np.where(rail, np.minimum(apart(a, RAIL_JOINTS[0]), apart(a, RAIL_JOINTS[1])) - RAIL_JOINT, along)
    across = across - STONE_JOINT
    ca, cb = np.maximum(STONE_EDGE - across, 0.0), np.maximum(STONE_EDGE - along, 0.0)
    inward = np.where((ca > 0.0) & (cb > 0.0), STONE_EDGE - np.sqrt(ca * ca + cb * cb),
                      np.minimum(across, along))
    return course, stone, inward, along


def rivets(a, z):
    """How far the rail's rivets stand off it at (a, z)."""
    da, dz = apart(a, 4.0, 8.0), z - RIVET_Z
    r = sdf.clamp(1.0 - (da * da + dz * dz) / (RIVET * RIVET))
    return RIVET_PROUD * r * r


def carved(a, z, heads):
    """How far a face lies under its plane at (a, z): its joints' grooves,
    less its rivets."""
    _, _, inward, _ = joints_on(a, z, heads)
    return worn(inward, STONE_SUNK, STONE_EDGE) - rivets(a, z)


def wall_distance(p):
    """The block, its faces carved, as a distance: the farthest of its six
    planes, at most its carving's slope's share past the true distance. Its
    back stands `BACK` past the cell and its foot `FOOT` under the ground, so
    its faces run on past their ends and its grooves down past its foot."""
    gx, gy, z = p[..., 0] / G, p[..., 1] / G, p[..., 2]
    left = (gy - CELL + carved(gx, z, HEADS_ON['left'])) * G
    right = (gx - CELL + carved(gy, z, HEADS_ON['right'])) * G
    back = -(np.minimum(gx, gy) + BACK) * G
    return np.maximum(np.maximum(np.maximum(left, right), np.maximum(z - RISE, -z - FOOT)), back) * 0.5


def faces(frame):
    """Each texel's face, whether the top and whether the left, the corner
    at the frame's middle parting the two faces, with its (a, z) and its
    ground point (gx, gy)."""
    gx, gy, z = frame.point[..., 0] / G, frame.point[..., 1] / G, frame.point[..., 2]
    x = np.broadcast_to((np.arange(frame.hit.shape[1]) + 0.5) / TEXELS, frame.hit.shape)
    top = (z > RISE - 0.5) & (frame.normal[..., 2] > 0.7)
    left = ~top & (x < WALL_AT[0])
    return top, left, np.where(left, gx, gy), z, (gx, gy)


def streaked(a, z, streaks, seed):
    """How far soot darkens a face at (a, z), in ramp steps, and where:
    each run hangs from under the rail, thinning, and breaks up toward its
    end."""
    dark = np.zeros(np.shape(a))
    top = LINES[3] - STONE_JOINT
    for k, (at, length, width) in enumerate(streaks):
        t = (top - z) / length
        bend = 0.35 * (lattice(z / 6.0 + 16.0, at, seed + k, 32, 32) - 0.5)
        half = width * (1.0 - 0.45 * sdf.clamp(t)) / 2.0
        on = (np.abs(a - at - bend) < half) & (t >= 0.0) & (t <= 1.0)
        kept = lattice(z / 1.5 + 64.0, at * 3.0, seed + 40 + k, 128, 128) > (t - 0.65) / 0.35
        dark = np.where(on & kept, np.minimum(dark, -1.0 + 0.4 * t), dark)
    return dark


def wall_paint(frame, names):
    """The faces' places, each stone's tone, grain, soot, damp and the
    rail's brass, verdigris and glints."""
    top, left, a, z, (gx, gy) = faces(frame)
    hit = frame.hit
    shift = np.zeros(hit.shape)
    painted = np.full(hit.shape, '', dtype=object)
    for side, on in (('left', left & ~top), ('right', ~left & ~top)):
        course, stone, inward, _ = joints_on(a, z, HEADS_ON[side])
        tone = np.zeros(hit.shape)
        for c, tones in enumerate(STONE_TONES):
            tone = np.where((course == c) & (stone == 0), tones[0], np.where((course == c) & (stone == 1), tones[1], tone))
        tone = np.where(course == 5, 0.2, tone)
        grain = ((tiled(a, z + 16.0, WALL_SEED + (3 if side == 'left' else 4), 4.0, CELL, 128.0) - 0.5) * 0.6
                 + (tiled(a, z + 16.0, WALL_SEED + (5 if side == 'left' else 6), 2.0, CELL, 128.0) - 0.5) * 0.3)
        soot = streaked(a, z, STREAKS[side], WALL_SEED + (10 if side == 'left' else 20))
        rise = DAMP + 2.5 * (tiled(a, z, WALL_SEED + (30 if side == 'left' else 31), 4.0, CELL, 128.0) - 0.5)
        damp = -1.1 * sdf.clamp((rise - z) / DAMP)
        rail = course == 4
        glint = np.where(rail, 1.6 * rivets(a, z) / RIVET_PROUD, 0.0)
        here = FACE_SHIFT[side] + np.where(rail, glint, tone + grain + soot + damp)
        shift = np.where(on, here, shift)
        green = rail & ((apart(a, RAIL_JOINTS[0]) < 0.6) | (apart(a, RAIL_JOINTS[1]) < 0.6))
        name = np.where(green, 'verdigris', np.where(rail, 'brass', np.where(inward <= 0.0, 'joint', '')))
        painted = np.where(on & hit, name, painted)
    grain = ((tiled(gx, gy, WALL_SEED + 50, 4.0) - 0.5) * 0.6 + (tiled(gx, gy, WALL_SEED + 51, 2.0) - 0.5) * 0.3)
    shift = np.where(top, FACE_SHIFT['top'] + grain, shift)
    return np.where(hit, shift, 0.0), painted


WALL_MATERIALS = {
    'stone': ink.Material(SOOT, 1, 5, bias=0.15),
    'joint': ink.Material(SOOT, 2, 4, bias=-0.1),
    'brass': ink.Material(BRASS, 1, 3, bias=-0.15),
    'verdigris': ink.Material(VERDIGRIS, 1, 2),
}


def prism():
    """The texels whose centres lie on the wall's prism, seen from the view:
    its top's diamond and its two faces."""
    x, y = screen(WALL_SIZE)
    middle = WALL_AT[0]
    over = np.where(x < middle, 16.0 - x / 2.0, (x - middle) / 2.0)
    under = np.where(x < middle, 80.0 + x / 2.0, 96.0 - (x - middle) / 2.0)
    return (y > over) & (y < under), x


def draw_wall():
    """The wall's image, its normal map and what its checks read."""
    model = sdf.Model().add('block', wall_distance, 'stone')
    inside, x = prism()
    frame = cut_to(sdf.trace(model, WALL_SIZE, WALL_AT, TEXELS), inside)
    top, left, a, z, _ = faces(frame)
    joints = np.zeros(frame.hit.shape, bool)
    marks = np.zeros(frame.hit.shape, bool)
    for side, on in (('left', left & ~top), ('right', ~left & ~top)):
        course, _, inward, along = joints_on(a, z, HEADS_ON[side])
        joints |= on & (inward <= 0.0) & (course != 4)
        soot = streaked(a, z, STREAKS[side], WALL_SEED + (10 if side == 'left' else 20)) < 0.0
        head = (course < 4) & (inward <= 0.0) & (along < STONE_EDGE)
        rail = course == 4
        studs = rail & (rivets(a, z) > 0.0)
        green = rail & ((apart(a, RAIL_JOINTS[0]) < 0.6) | (apart(a, RAIL_JOINTS[1]) < 0.6))
        marks |= on & frame.hit & (soot | head | studs | green | (rail & (along <= 0.0)))
    image, normal, _ = ink.ink(frame, WALL_MATERIALS, OUTLINE, tile=True, joints=joints & frame.hit,
                               paint=wall_paint)
    # The bands inside each face's two upright edges: its back end at the
    # frame's side, its front end at the corner, x 32.
    upright = np.minimum(np.minimum(x, WALL_SIZE[0] - x), np.abs(x - WALL_AT[0])) * TEXELS
    face = inside & ~(top & frame.hit)
    return {'image': image, 'normal': normal, 'inside': inside,
            'band': face & (upright < BAND), 'marks': marks}


DRAW = {'town_ground': draw_ground, 'town_wall': draw_wall}
SIZES = {'town_ground': GROUND_SIZE, 'town_wall': WALL_SIZE}


def draw(name):
    """One tile drawn, as `draw_all` asks for it."""
    return DRAW[name]()


def problems(drawn):
    """What is wrong with the drawn tiles, empty when nothing is."""
    allowed = {colour.rgba(c) for c in PALETTE}
    wrong = []
    for name, tile in drawn.items():
        image, inside = tile['image'], tile['inside']
        width, height = SIZES[name][0] * TEXELS, SIZES[name][1] * TEXELS
        if image.shape != (height, width, 4) or tile['normal'].shape != (height, width, 4):
            wrong.append(f'{name}: {image.shape[1]} x {image.shape[0]}, not {width} x {height}')
            continue
        alpha = image[..., 3]
        half = (alpha > 0) & (alpha < 255)
        if half.any():
            wrong.append(f'{name}: {int(np.count_nonzero(half))} texels neither clear nor opaque')
        drawn_texels = alpha == 255
        off = [tuple(int(v) for v in pixel) for pixel in image[drawn_texels].tolist()
               if tuple(pixel) not in allowed]
        if off:
            wrong.append(f'{name}: {len(off)} texels of no colour of the palette, the first {off[0]}')
        if (drawn_texels != inside).any():
            missed = int(np.count_nonzero(drawn_texels != inside))
            wrong.append(f'{name}: {missed} texels differ from its outline')
        if tile['marks'][tile['band']].any():
            wrong.append(f'{name}: {int(np.count_nonzero(tile["marks"] & tile["band"]))} marked texels '
                         f'in the band {BAND} texels inside its edges')
    ground = drawn['town_ground']['image'][..., 3] == 255
    for y in range(ground.shape[0]):
        run = 4 * min(y, ground.shape[0] - 1 - y) + 2
        left = (ground.shape[1] - run) // 2
        want = np.zeros(ground.shape[1], bool)
        want[left:left + run] = True
        if (ground[y] != want).any():
            wrong.append(f"town_ground: row {y} is not the diamond's {run} texels")
            break
    return wrong


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=SPRITES,
                        help='the folder to write, assets/sprites/ by default')
    args = parser.parse_args()
    names = list(DRAW)
    drawn = dict(zip(names, sdf.draw_all(draw, names)))
    wrong = problems(drawn)
    if wrong:
        for line in wrong:
            print(f'terrain: {line}', file=sys.stderr)
        return 1
    written = []
    for name, tile in drawn.items():
        written += ink.write(args.out / f'{name}.png', tile['image'], tile['normal'])
    print(f'wrote {len(written)} images to {args.out}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
