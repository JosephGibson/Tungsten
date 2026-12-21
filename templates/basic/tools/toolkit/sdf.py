"""Signed distances traced on numpy: a model of named parts, each a distance
function and a material, traced along the isometric view one ray at each
texel's centre.

Use it for a piece drawn at several texels a px, where `trace`'s ray tests
run too slowly: build it from the primitives here (`sphere`, `ellipsoid`,
`capsule`, `cone`, `box`, `cylinder`, `torus`, `cut` for a plane's cut and
`blend` for a smooth union), name each part with its material
(`Model.add`), `trace` a frame and shade it with `ink`. Model space is
`trace.View.iso()`'s, its vectors and default light here: x and y along the
ground at √1.5 model units a ground px (`ground`), z up at one unit a px of
rise. A frame's size and anchor are px and its arrays `texels` times as many
texels a side, so `texels` sets the density alone. The trace gives each
texel its part, its depth along the ray, its normal and model point, its
occlusion and its shadow from the light. `draw_all` draws a builder's frames
in a pool of at most four workers, each frame alone.

It and `ink` alone need numpy. A texel's every number comes from
elementwise float64 arithmetic (+, -, *, /, sqrt, abs, minimum, maximum,
floor, where and comparisons) on Python scalars: no transcendental,
reduction or matrix product runs on an array, so a frame repeats bit for bit
on any machine and numpy from 1.26.
"""
import math
import multiprocessing
import os

import numpy as np

# `View.iso()`'s vectors, from math.sqrt, which rounds exactly everywhere.
GROUND = math.sqrt(1.5)
RIGHT = (math.sqrt(0.5), -math.sqrt(0.5), 0.0)
DOWN = (math.sqrt(0.125), math.sqrt(0.125), -math.sqrt(0.75))
TOWARD = (GROUND / 2, GROUND / 2, 0.5)
# The baked light in the view's terms: the screen's top left, toward the viewer.
LIGHT = (-0.6, -0.6, 0.55)
AXES = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))


def unit(v):
    """A Python 3-vector at length 1."""
    size = math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
    return (v[0] / size, v[1] / size, v[2] / size)


def ground(x, y, z=0.0):
    """The model point of ground px (x, y) at z px of rise."""
    return (x * GROUND, y * GROUND, z)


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


def _point(c):
    return np.array([float(c[0]), float(c[1]), float(c[2])])


def _less(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


# Each primitive returns a distance function: points (N, 3) to distances (N,).

def sphere(centre, radius):
    c = _point(centre)
    return lambda p: length(p - c) - radius


def ellipsoid(centre, radii, rows=AXES):
    """An ellipsoid of `radii` along `rows`' axes (Quilez's bound)."""
    c = _point(centre)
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
    start, ab = _point(a), _less(b, a)
    reach, toward = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2], _point(ab)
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
    start, ab = _point(a), _less(b, a)
    toward = _point(ab)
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
    c = _point(centre)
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
    start, ab = _point(a), _less(b, a)
    toward = _point(ab)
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
    c, n = _point(centre), unit(axis)
    normal = _point(n)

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


def smooth(a, b, k):
    """The smooth minimum of distances `a` and `b` over a blend of `k`."""
    h = clamp(0.5 + 0.5 * (b - a) / k)
    return b * (1.0 - h) + a * h - k * h * (1.0 - h)


def blend(first, second, k):
    """The smooth union of two distance functions over `k` model units."""
    return lambda p: smooth(first(p), second(p), k)


class Part:
    """One solid of a model: its name, distance, material, the group it
    blends into over `blend` units and a bound, (centre, radius)."""

    def __init__(self, name, distance, material, group, blend, bound):
        self.name, self.distance, self.material = name, distance, material
        self.group, self.blend, self.bound = group, blend, bound


class Model:
    """Named parts, each a distance function and its material's name. Parts
    of one `group` blend into one surface; a texel there takes the part
    nearest it by the parts' own distances, the first of a tie. A part with a `bound`, (centre, radius) holding it, is
    measured only within 3 units of it, where the bound's own distance
    stands in, which never overshoots the march."""

    def __init__(self):
        self.parts = []

    def add(self, name, distance, material, group=None, blend=0.0, bound=None):
        if any(part.name == name for part in self.parts):
            raise ValueError(f'part {name!r} is named twice')
        if bound is not None:
            bound = (_point(bound[0]), float(bound[1]))
        self.parts.append(Part(name, distance, material, group, float(blend), bound))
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


class Frame:
    """A traced frame, `texels` times its px size a side, rows top first:
    `hit`, whether a texel's ray met the model; `part`, its part's index in
    `names` and `materials`, -1 for none; `depth`, how far its ray ran,
    infinite for none; `normal` and `point` in model terms; `occlusion` and
    `shadow`, 1 for open and lit; `light` in the view's terms."""

    def __init__(self, **fields):
        self.__dict__.update(fields)

    def view_normal(self):
        """Each texel's normal in a normal map's terms: x right, y down, z
        toward the viewer; zero where nothing was hit."""
        n = self.normal
        return np.stack([along(n, RIGHT), along(n, DOWN), along(n, TOWARD)], -1)


def trace(model, size, anchor, texels=3, light=LIGHT, steps=160, back=300.0, reach=360.0):
    """`model` traced into a frame of `size` px, its ground origin at
    `anchor` px from its top-left, `texels` texels a px: one ray at each
    texel's centre, marched from `back` units toward the viewer."""
    width, height = int(size[0]) * texels, int(size[1]) * texels
    rows, columns = np.mgrid[0:height, 0:width]
    sx = ((columns.astype(np.float64) + 0.5) / texels - anchor[0]).reshape(-1)
    sy = ((rows.astype(np.float64) + 0.5) / texels - anchor[1]).reshape(-1)
    origin = np.stack([GROUND * (sy + sx / 2) + back * TOWARD[0],
                       GROUND * (sy - sx / 2) + back * TOWARD[1],
                       np.zeros_like(sx) + back * TOWARD[2]], -1)
    direction = _point((-TOWARD[0], -TOWARD[1], -TOWARD[2]))
    count = width * height
    t = np.zeros(count)
    hit = np.zeros(count, bool)
    alive = np.ones(count, bool)
    for _ in range(steps):
        live = np.nonzero(alive)[0]
        if len(live) == 0:
            break
        dist = model.distance(origin[live] + t[live, None] * direction)
        done = dist < 0.02
        hit[live[done]] = True
        alive[live[done]] = False
        t[live[~done]] += np.maximum(dist[~done] * 0.9, 0.01)
        alive[live[t[live] > reach]] = False
    found = np.nonzero(hit)[0]
    p = origin[found] + t[found, None] * direction
    _, which = model.distance(p, nearest=True)
    # The normal by central differences.
    gradient = []
    for axis in range(3):
        step = np.zeros(3)
        step[axis] = 0.03
        gradient.append(model.distance(p + step) - model.distance(p - step))
    size_of = np.maximum(np.sqrt(gradient[0] * gradient[0] + gradient[1] * gradient[1]
                                 + gradient[2] * gradient[2]), 1e-9)
    normal = np.stack([g / size_of for g in gradient], -1)
    # Occlusion along the normal.
    closed = np.zeros(len(found))
    for h, weight in ((0.25, 1.0), (0.6, 0.5), (1.2, 0.25), (2.2, 0.125), (3.5, 0.0625)):
        closed = closed + (h - model.distance(p + normal * h)) * weight
    occlusion = clamp(1.0 - 0.55 * closed)
    # A soft shadow toward the light, in model terms.
    view_light = unit(light)
    key = unit(tuple(view_light[0] * r + view_light[1] * d + view_light[2] * v
                     for r, d, v in zip(RIGHT, DOWN, TOWARD)))
    toward_key = _point(key)
    shadow = np.ones(len(found))
    gone = np.full(len(found), 0.25)
    for _ in range(40):
        dd = model.distance(p + normal * 0.05 + gone[:, None] * toward_key)
        shadow = np.minimum(shadow, clamp(6.0 * dd / gone))
        gone = gone + clamp(dd, 0.1, 2.5)
        if (gone > 40.0).all():
            break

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
        point=grid(p, 0.0, shape=(3,)), occlusion=grid(occlusion, 1.0), shadow=grid(shadow, 1.0))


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
