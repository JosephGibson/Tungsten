"""Signed distances traced on numpy: a model of named parts, each a distance
function and a material, traced along the isometric view one ray at each
texel's centre.

Use it for a piece drawn at several texels a px, where `trace`'s ray tests
run too slowly: build it from the primitives here (`sphere`, `ellipsoid`,
`capsule`, `cone`, `box`, `cylinder`, `torus`, `octagon`, `frustum`,
`spire`, `studs`, a row of rivets, `cut` for a plane's cut, `without` for a
hole, a pointed window's `lancet` among them, and `blend` for a smooth
union), name each part with its material (`Model.add`), `trace` a frame and
shade it with `ink`. Model space is `trace.View.iso()`'s, its vectors and
default light here: x and y along the ground at √1.5 model units a ground px
(`ground`), z up at one unit a px of rise. A frame's size and anchor are px
and its arrays `texels` times as many texels a side, so `texels` sets the
density alone. The trace gives each texel its part, its depth along the ray,
its normal and model point, its occlusion and its shadow from the light.
`Side` and `look` see a model from another side than the iso view's, as a
portrait or a print of it does. `window` finds the texels some of a model's
parts can reach, so a layer of a figure traces in its own corner of the
frame. `draw_all` draws a builder's frames in a
pool of at most four workers, each frame alone.

It needs numpy, as `vec`, `ink` and `flat` do, and the four keep one rule. A
texel's every number comes from elementwise float64 arithmetic (+, -, *, /,
sqrt, abs, minimum, maximum, floor, where and comparisons) on Python
scalars: no transcendental, matrix product or reduction runs on an array but
`min`, `max`, `any` and `all`, which round nothing, so a frame repeats bit
for bit on any machine and numpy from 1.26.
"""
import math
import multiprocessing
import os

import numpy as np

from .vec import cross, inner, minus, plus, times, unit

# `View.iso()`'s vectors, from math.sqrt, which rounds exactly everywhere.
GROUND = math.sqrt(1.5)
RIGHT = (math.sqrt(0.5), -math.sqrt(0.5), 0.0)
DOWN = (math.sqrt(0.125), math.sqrt(0.125), -math.sqrt(0.75))
TOWARD = (GROUND / 2, GROUND / 2, 0.5)
# The baked light in the view's terms: the screen's top left, toward the viewer.
LIGHT = (-0.6, -0.6, 0.55)
AXES = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
# The ground's +x and +y on the picture, right and down, at length 1.
FLOOR_X = (2.0 / math.sqrt(5.0), 1.0 / math.sqrt(5.0))
FLOOR_Y = (-2.0 / math.sqrt(5.0), 1.0 / math.sqrt(5.0))


def ground(x, y, z=0.0):
    """The model point of ground px (x, y) at z px of rise."""
    return (x * GROUND, y * GROUND, z)


def texel(at, anchor, texels=3):
    """The (column, row) of a frame's texels that the model point `at` lies
    on, as fractions, its ground origin at `anchor` px."""
    x, y = at[0] / GROUND, at[1] / GROUND
    return (anchor[0] + x - y) * texels, (anchor[1] + (x + y) / 2.0 - at[2]) * texels


def axes(forward, up=(0.0, 0.0, 1.0)):
    """A local frame's rows in model terms: x along `forward`, z toward
    `up`, for `ellipsoid`'s and `box`'s `rows`; a `forward` along `up` turns
    z toward model x instead, or y where `forward` is along x too."""
    x = unit(forward)
    for toward in (up, (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)):
        y = (toward[1] * x[2] - toward[2] * x[1], toward[2] * x[0] - toward[0] * x[2],
             toward[0] * x[1] - toward[1] * x[0])
        if y[0] * y[0] + y[1] * y[1] + y[2] * y[2] > 1e-18:
            break
    y = unit(y)
    z = (x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0])
    return (x, y, z)


def along(v, c):
    """Each row of `v` (..., 3) against the Python 3-vector `c`."""
    return v[..., 0] * c[0] + v[..., 1] * c[1] + v[..., 2] * c[2]


def length(v):
    """Each row's length."""
    return np.sqrt(v[..., 0] * v[..., 0] + v[..., 1] * v[..., 1] + v[..., 2] * v[..., 2])


def clamp(a, lo=0.0, hi=1.0):
    return np.minimum(np.maximum(a, lo), hi)


def point(c):
    """The 3-vector `c` as an array, to take from rows of points."""
    return np.array([float(c[0]), float(c[1]), float(c[2])])


# Each primitive returns a distance function: points (N, 3) to distances (N,).

def sphere(centre, radius):
    c = point(centre)
    return lambda p: length(p - c) - radius


def ellipsoid(centre, radii, rows=AXES):
    """An ellipsoid of `radii` along `rows`' axes (Quilez's bound)."""
    c = point(centre)
    r = [float(v) for v in radii]

    def distance(p):
        d = p - c
        q = [along(d, row) for row in rows]
        a = [q[k] / r[k] for k in range(3)]
        b = [q[k] / (r[k] * r[k]) for k in range(3)]
        k0 = np.sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
        k1 = np.sqrt(b[0] * b[0] + b[1] * b[1] + b[2] * b[2])
        return k0 * (k0 - 1.0) / np.maximum(k1, 1e-9)
    return distance


def capsule(a, b, radius):
    """A capsule from `a` to `b`, a sphere where they meet."""
    start, ab = point(a), minus(b, a)
    reach, toward = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2], point(ab)
    if reach == 0.0:
        return sphere(a, radius)

    def distance(p):
        pa = p - start
        h = clamp(along(pa, ab) / reach)
        return length(pa - h[..., None] * toward) - radius
    return distance


def cone(a, b, ra, rb):
    """A round cone: a sphere of `ra` at `a` and one of `rb` at `b`, hulled;
    the larger sphere where they meet."""
    start, ab = point(a), minus(b, a)
    toward = point(ab)
    l2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2]
    if l2 == 0.0:
        return sphere(a, max(ra, rb))
    rr = ra - rb
    a2 = l2 - rr * rr
    il2 = 1.0 / l2
    sign = 1.0 if rr > 0 else -1.0 if rr < 0 else 0.0

    def distance(p):
        pa = p - start
        y = along(pa, ab)
        z = y - l2
        xv = pa * l2 - y[..., None] * toward
        x2 = xv[..., 0] * xv[..., 0] + xv[..., 1] * xv[..., 1] + xv[..., 2] * xv[..., 2]
        y2 = y * y * l2
        z2 = z * z * l2
        k = sign * rr * rr * x2
        sz = np.where(z > 0.0, 1.0, np.where(z < 0.0, -1.0, 0.0))
        sy = np.where(y > 0.0, 1.0, np.where(y < 0.0, -1.0, 0.0))
        top = np.sqrt(x2 + z2) * il2 - rb
        bottom = np.sqrt(x2 + y2) * il2 - ra
        side = (np.sqrt(np.maximum(x2 * a2 * il2, 0.0)) + y * rr) * il2 - ra
        return np.where(sz * a2 * z2 > k, top, np.where(sy * a2 * y2 < k, bottom, side))
    return distance


def box(centre, half, round_=0.0, rows=AXES):
    """A box of half extents `half` along `rows`' axes, rounded by `round_`."""
    c = point(centre)
    h = [float(v) - round_ for v in half]

    def distance(p):
        d = p - c
        q = [np.abs(along(d, rows[k])) - h[k] for k in range(3)]
        o = [np.maximum(v, 0.0) for v in q]
        outside = np.sqrt(o[0] * o[0] + o[1] * o[1] + o[2] * o[2])
        inside = np.minimum(np.maximum(q[0], np.maximum(q[1], q[2])), 0.0)
        return outside + inside - round_
    return distance


def cylinder(a, b, radius, round_=0.0):
    """A capped cylinder from `a` to `b`, its rims rounded by `round_`."""
    start, ab = point(a), minus(b, a)
    toward = point(ab)
    size = math.sqrt(ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2])
    if size == 0.0:
        raise ValueError('cylinder: its two ends are one point')

    def distance(p):
        pa = p - start
        h = along(pa, ab) / size
        dx = length(pa - (h / size)[..., None] * toward) - (radius - round_)
        dy = np.abs(h - size / 2) - (size / 2 - round_)
        ox, oy = np.maximum(dx, 0.0), np.maximum(dy, 0.0)
        return np.minimum(np.maximum(dx, dy), 0.0) + np.sqrt(ox * ox + oy * oy) - round_
    return distance


def torus(centre, axis, ring, radius):
    """A ring of `ring` about `axis` through `centre`, `radius` thick."""
    c, n = point(centre), unit(axis)
    normal = point(n)

    def distance(p):
        q = p - c
        h = along(q, n)
        e = length(q - h[..., None] * normal) - ring
        return np.sqrt(e * e + h * h) - radius
    return distance


def cut(distance, normal, offset):
    """`distance` with the half-space past the plane taken away: the points
    whose position along `normal` passes `offset`."""
    n = unit(normal)
    return lambda p: np.maximum(distance(p), along(p, n) - offset)


def octagon(foot, top, apothem):
    """An upright octagonal prism from its foot's middle to the height `top`,
    `apothem` from its axis to a face, a face toward the viewer."""
    x0, y0, z0 = foot
    diagonal = math.sqrt(0.5)

    def distance(p):
        x, y, z = np.abs(p[..., 0] - x0), np.abs(p[..., 1] - y0), p[..., 2]
        side = np.maximum(np.maximum(x, y), (x + y) * diagonal) - apothem
        cap = np.maximum(z0 - z, z - top)
        out_side, out_cap = np.maximum(side, 0.0), np.maximum(cap, 0.0)
        return np.sqrt(out_side * out_side + out_cap * out_cap) + np.minimum(np.maximum(side, cap), 0.0)
    return distance


def frustum(foot, top, r0, r1):
    """An upright round frustum from `r0` at its foot's middle to `r1` at the
    height `top`."""
    x0, y0, z0 = foot
    slope = (r1 - r0) / (top - z0)
    norm = math.sqrt(1.0 + slope * slope)

    def distance(p):
        x, y, z = p[..., 0] - x0, p[..., 1] - y0, p[..., 2]
        side = (np.sqrt(x * x + y * y) - (r0 + slope * (z - z0))) / norm
        return np.maximum(side, np.maximum(z0 - z, z - top))
    return distance


def spire(foot, top, half):
    """A four-sided spire from its foot's middle to its apex at the height
    `top`, its foot a square `half` each way along the ground's axes."""
    x0, y0, z0 = foot
    rise = top - z0
    norm = math.sqrt(rise * rise + half * half)

    def distance(p):
        x, y, z = np.abs(p[..., 0] - x0), np.abs(p[..., 1] - y0), p[..., 2]
        return np.maximum(z0 - z, (rise * np.maximum(x, y) + half * (z - z0) - half * rise) / norm)
    return distance


def lancet(foot, across, spring, apex, half):
    """The hole of a pointed window, for `without`: `half` each way along
    `across` from its sill's middle `foot`, upright to the height `spring`
    and closing in two arcs at the height `apex`, `half` or more above it; it
    has no end the other way, so it cuts whatever it meets."""
    middle, sill = point(foot), foot[2] - spring
    across = unit(across)
    rise = apex - spring
    if rise < half * (1.0 - 1e-9):
        raise ValueError(f'a lancet {half} each way closes {half} or more above its springing, not {rise}')
    e = (rise * rise - half * half) / (2.0 * half)
    radius = half + e
    lap = min(0.5, rise / 8.0)  # how far the upright part runs into the arch, inside its arcs to the eye

    def distance(p):
        u, v = along(p - middle, across), p[..., 2] - spring
        sides = np.maximum(np.abs(u) - half, np.maximum(v - lap, sill - v))
        left, right = u - e, u + e
        arch = np.maximum(np.maximum(np.sqrt(left * left + v * v), np.sqrt(right * right + v * v)) - radius, -v)
        return np.minimum(sides, arch)
    return distance


def studs(places, radius):
    """(distance, bound): spheres of `radius` at `places` as one solid, and
    the bound that holds them, for `Model.add`."""
    centres = [point(c) for c in places]
    middle = (0.0, 0.0, 0.0)
    for c in places:  # not `sum`, which rounds floats another way from Python 3.12
        middle = plus(middle, c)
    middle = tuple(part / len(places) for part in middle)
    far = max(math.sqrt(inner(d, d)) for d in (minus(c, middle) for c in places))

    def distance(p):
        best = length(p - centres[0])
        for c in centres[1:]:
            best = np.minimum(best, length(p - c))
        return best - radius
    return distance, (middle, far + radius + 0.1)


def without(distance, hole):
    """`distance` with the solid `hole` taken away."""
    return lambda p: np.maximum(distance(p), -hole(p))


def smooth(a, b, k):
    """The smooth minimum of distances `a` and `b` over a blend of `k`."""
    h = clamp(0.5 + 0.5 * (b - a) / k)
    return b * (1.0 - h) + a * h - k * h * (1.0 - h)


def blend(first, second, k):
    """The smooth union of two distance functions over `k` model units."""
    return lambda p: smooth(first(p), second(p), k)


class Part:
    """One solid of a model: its name, distance, material, the group it
    blends into over `blend` units, a bound, (centre, radius), and the way
    back to where it rests."""

    def __init__(self, name, distance, material, group, blend, bound, rest):
        self.name, self.distance, self.material = name, distance, material
        self.group, self.blend, self.bound, self.rest = group, blend, bound, rest


class Model:
    """Named parts, each a distance function and its material's name. Parts
    of one `group` blend into one surface; a texel there takes the part
    nearest it by the parts' own distances, the first of a tie. A part with a
    `bound`, (centre, radius) holding it, is measured only within 3 units of
    it, where the bound's own distance stands in, which never overshoots the
    march. A posed part's `rest` takes points (N, 3) back to where the part
    was made, so its grain and marks (`Frame.rest`) move with it."""

    def __init__(self):
        self.parts = []

    def add(self, name, distance, material, group=None, blend=0.0, bound=None, rest=None):
        if any(part.name == name for part in self.parts):
            raise ValueError(f'part {name!r} is named twice')
        if bound is not None:
            bound = (point(bound[0]), float(bound[1]))
        self.parts.append(Part(name, distance, material, group, float(blend), bound, rest))
        return self

    def distance(self, p, nearest=False):
        """Each point's distance to the model, and with `nearest` the index of
        the part nearest it."""
        best = np.full(len(p), 1e9)
        which = np.zeros(len(p), np.int64)
        groups = {}
        for index, part in enumerate(self.parts):
            if part.bound is None:
                d = part.distance(p)
            else:
                centre, radius = part.bound
                d = length(p - centre) - radius
                near = d < 3.0
                if near.any():
                    d[near] = part.distance(p[near])
            if part.group is None:
                take = d < best
                best = np.where(take, d, best)
                which = np.where(take, index, which)
            elif part.group in groups:
                joined, raw, who = groups[part.group]
                who = np.where(d < raw, index, who)
                raw = np.minimum(raw, d)
                joined = smooth(joined, d, part.blend) if part.blend > 0 else np.minimum(joined, d)
                groups[part.group] = (joined, raw, who)
            else:
                groups[part.group] = (d, d, np.full(len(p), index, np.int64))
        for joined, _, who in groups.values():
            take = joined < best
            best = np.where(take, joined, best)
            which = np.where(take, who, which)
        return (best, which) if nearest else best


def ground_at(size, anchor, texels=3):
    """The ground px (x, y) of each texel's centre in a frame of `size` px,
    from its ground origin at `anchor` px."""
    rows, columns = np.mgrid[0:int(size[1]) * texels, 0:int(size[0]) * texels]
    sx = (columns.astype(np.float64) + 0.5) / texels - anchor[0]
    sy = (rows.astype(np.float64) + 0.5) / texels - anchor[1]
    return sy + sx / 2, sy - sx / 2


class Side:
    """A side of its own for `trace` to see a model from, in place of the iso
    view: `right` to the picture's right and the viewer about `toward`, in
    the model's terms, its point `centre` at the frame's anchor and `scale`
    of its units to one of the iso view's."""

    def __init__(self, right, toward, centre=(0.0, 0.0, 0.0), scale=1.0):
        right = unit(right)
        toward = unit(minus(toward, times(right, inner(toward, right))))
        down = cross(toward, right)
        self.centre, self.scale = centre, scale
        self.rows = [tuple(scale * (right[i] * r + down[i] * d + toward[i] * t)
                           for r, d, t in zip(RIGHT, DOWN, TOWARD)) for i in range(3)]

    def place(self, p):
        """The model's points that the iso view's points `p` stand for."""
        return np.stack([along(p, row) + c for row, c in zip(self.rows, self.centre)], -1)


class Frame:
    """A traced frame, `texels` times its px size a side, rows top first:
    `hit`, whether a texel's ray met the model; `part`, its part's index in
    `names` and `materials`, -1 for none; `depth`, how far its ray ran,
    infinite for none; `point` and `normal` in model terms, the normal under
    a `Side` in the iso view's, as `view_normal` reads it; `occlusion` and
    `shadow`, 1 for open and lit; `light` in the view's terms."""

    rested = None
    corner = (0, 0)  # its first texel's column and row in the frame traced

    def __init__(self, **fields):
        self.__dict__.update(fields)

    @property
    def rest(self):
        """`point`, a posed part's taken back to where the part was made."""
        return self.point if self.rested is None else self.rested

    def view_normal(self):
        """Each texel's normal in a normal map's terms: x right, y down, z
        toward the viewer; zero where nothing was hit."""
        n = self.normal
        return np.stack([along(n, RIGHT), along(n, DOWN), along(n, TOWARD)], -1)

    def ground_normal(self):
        """The same for a ground tile's map, whose plane is the ground's: x
        and y along the picture, z up; zero where nothing was hit."""
        n = self.normal
        x = n[..., 0] * FLOOR_X[0] + n[..., 1] * FLOOR_Y[0]
        y = n[..., 0] * FLOOR_X[1] + n[..., 1] * FLOOR_Y[1]
        z = n[..., 2]
        size = np.maximum(np.sqrt(x * x + y * y + z * z), 1e-9)
        return np.stack([x / size, y / size, z / size], -1)

    def ground(self):
        """The ground px (x, y) of each texel's centre from the anchor."""
        (left, top), whole = self.corner, ground_at(self.size, self.anchor, self.texels)
        return tuple(g[top:top + self.height, left:left + self.width] for g in whole)

    def crop(self, left, top, width, height):
        """The frame's texels from column `left` and row `top` on."""
        fields = {name: value[top:top + height, left:left + width]
                  if isinstance(value, np.ndarray) and value.shape[:2] == (self.height, self.width) else value
                  for name, value in self.__dict__.items()}
        corner = (self.corner[0] + left, self.corner[1] + top)
        return Frame(**dict(fields, width=width, height=height, corner=corner))


def trace(model, size, anchor, texels=3, light=LIGHT, steps=160, back=300.0, reach=360.0, side=None, inside=None):
    """`model` traced into a frame of `size` px, its ground origin at
    `anchor` px from its top-left, `texels` texels a px: one ray at each
    texel's centre, marched `reach` units at most from `back` units toward
    the viewer of the ground's plane. `side`, a
    `Side`, sees it from another side; `inside`, a bool a texel, is a tile's
    outline, outside which nothing is drawn."""
    width, height = int(size[0]) * texels, int(size[1]) * texels
    gx, gy = (g.reshape(-1) for g in ground_at(size, anchor, texels))
    origin = np.stack([GROUND * gx + back * TOWARD[0],
                       GROUND * gy + back * TOWARD[1],
                       np.zeros_like(gx) + back * TOWARD[2]], -1)

    def distance(p, nearest=False):
        if side is None:
            return model.distance(p, nearest)
        got = model.distance(side.place(p), nearest)
        return (got[0] / side.scale, got[1]) if nearest else got / side.scale
    direction = point((-TOWARD[0], -TOWARD[1], -TOWARD[2]))
    count = width * height
    t = np.zeros(count)
    hit = np.zeros(count, bool)
    alive = np.ones(count, bool) if inside is None else inside.reshape(-1).copy()
    for _ in range(steps):
        live = np.nonzero(alive)[0]
        if len(live) == 0:
            break
        dist = distance(origin[live] + t[live, None] * direction)
        done = dist < 0.02
        hit[live[done]] = True
        alive[live[done]] = False
        t[live[~done]] += np.maximum(dist[~done] * 0.9, 0.01)
        alive[live[t[live] > reach]] = False
    found = np.nonzero(hit)[0]
    p = origin[found] + t[found, None] * direction
    _, which = distance(p, nearest=True)
    # The normal by central differences.
    gradient = []
    for axis in range(3):
        step = np.zeros(3)
        step[axis] = 0.03
        gradient.append(distance(p + step) - distance(p - step))
    size_of = np.maximum(np.sqrt(gradient[0] * gradient[0] + gradient[1] * gradient[1]
                                 + gradient[2] * gradient[2]), 1e-9)
    normal = np.stack([g / size_of for g in gradient], -1)
    # Occlusion along the normal.
    closed = np.zeros(len(found))
    for h, weight in ((0.25, 1.0), (0.6, 0.5), (1.2, 0.25), (2.2, 0.125), (3.5, 0.0625)):
        closed = closed + (h - distance(p + normal * h)) * weight
    occlusion = clamp(1.0 - 0.55 * closed)
    # A soft shadow toward the light, in model terms.
    view_light = unit(light)
    key = unit(tuple(view_light[0] * r + view_light[1] * d + view_light[2] * v
                     for r, d, v in zip(RIGHT, DOWN, TOWARD)))
    toward_key = point(key)
    shadow = np.ones(len(found))
    gone = np.full(len(found), 0.25)
    for _ in range(40):
        dd = distance(p + normal * 0.05 + gone[:, None] * toward_key)
        shadow = np.minimum(shadow, clamp(6.0 * dd / gone))
        gone = gone + clamp(dd, 0.1, 2.5)
        if (gone > 40.0).all():
            break

    made, rested = p if side is None else side.place(p), None
    if any(part.rest is not None for part in model.parts):
        rested = made.copy()
        for index, part in enumerate(model.parts):
            on = which == index
            if part.rest is not None and on.any():
                rested[on] = part.rest(made[on])

    def grid(values, fill, kind=np.float64, shape=()):
        out = np.full((count,) + shape, fill, kind)
        out[found] = values
        return out.reshape((height, width) + shape)
    return Frame(
        size=(int(size[0]), int(size[1])), anchor=(anchor[0], anchor[1]), texels=texels,
        width=width, height=height, light=view_light, key=key,
        names=[part.name for part in model.parts], materials=[part.material for part in model.parts],
        hit=hit.reshape(height, width), part=grid(which, -1, np.int64),
        depth=grid(t[found], np.inf), normal=grid(normal, 0.0, shape=(3,)),
        point=grid(made, 0.0, shape=(3,)), rested=None if rested is None else grid(rested, 0.0, shape=(3,)),
        occlusion=grid(occlusion, 1.0), shadow=grid(shadow, 1.0))


def window(model, parts, size, anchor, texels=3, side=None):
    """The texels that `parts`, some of `model`'s by name, can reach, and the
    four round them that their ink looks at: a bool a texel, `trace`'s
    `inside` for the same `size`, `anchor`, `texels` and `side`, within which
    the frame is the whole one's. It goes by the parts' bounds and is every
    texel when one has none."""
    asked = [part for part in model.parts if part.name in parts]
    if len(asked) < len(set(parts)):
        raise KeyError(f'no part {min(set(parts) - {part.name for part in asked})!r}')
    gx, gy = ground_at(size, anchor, texels)
    if any(part.bound is None for part in asked):
        return np.ones(gx.shape, bool)
    p, ahead, scale = np.stack([GROUND * gx, GROUND * gy, np.zeros_like(gx)], -1), TOWARD, 1.0
    if side is not None:
        p, ahead, scale = side.place(p), unit(tuple(inner(row, TOWARD) for row in side.rows)), side.scale
    # What a trace takes for a hit, and four texels at GROUND / √2 units a px.
    round_ = (0.02 + 4.0 * GROUND / math.sqrt(2.0) / texels) * scale
    seen = np.zeros(gx.shape, bool)
    for part in asked:
        # A blend swells by a quarter of its reach at most, each part's own.
        blends = [other.blend for other in model.parts if part.group is not None and other.group == part.group]
        reach = part.bound[1] + round_ + math.fsum(blends) / 4.0
        off = p - part.bound[0]
        seen |= length(off - along(off, ahead)[..., None] * point(ahead)) <= reach
    return seen


def look(model, width, height, size, centre, right, toward):
    """`model` from a side of its own in `width` x `height` texels, `size` of
    them to one of its units: `centre` in the middle, `right` to the right
    and the viewer about `toward`, and what lies before and behind `centre`
    by the picture's longer side, or 60 of the iso view's units, in it."""
    rise = GROUND / math.sqrt(2.0)  # model units a px of the iso view
    texels = max(round(size * rise), 1)
    wide, high = math.ceil(width / texels), math.ceil(height / texels)
    side = Side(right, toward, centre, texels / (size * rise))
    # A ray starts from the ground's plane, which leans to the view: at the
    # picture's foot the plane through `centre` lies `lean` farther along it.
    deep, lean = max(60.0, rise * max(wide, high)), 1.5 * high / 2
    back = max(300.0, deep + lean)
    frame = trace(model, (wide, high), (wide / 2, high / 2), texels, back=back, reach=back + lean + deep, side=side)
    return frame.crop((frame.width - width) // 2, (frame.height - height) // 2, width, height)


def draw_all(draw, jobs, workers=4):
    """`[draw(job) for job in jobs]`, in order, drawn in a pool of at most four
    workers, each job alone, so the results do not depend on the pool.
    `draw` is a module-level function, and a builder that calls this runs
    its work under `if __name__ == '__main__':`. The workers write no
    bytecode."""
    jobs = list(jobs)
    count = min(max(int(workers), 1), 4, len(jobs))
    if count < 2:
        return [draw(job) for job in jobs]
    os.environ['PYTHONDONTWRITEBYTECODE'] = '1'
    with multiprocessing.Pool(count) as pool:
        return pool.map(draw, jobs, chunksize=1)
