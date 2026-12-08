"""The 3-D trace: shapes in model terms (x and y along the ground, z up)
traced along a view, so one model gives every facing of a figure, its
normals baked into a normal map and its light into its colours.

Use it for round or posed pieces a flat drawing would get wrong from some
side: build the piece from ellipsoids, capsules, boxes, turned solids and
cloaks, pose it per frame (the rig module's limbs), turn it to each of
`FACINGS` (`facing_axes`), `trace` a frame, and `shade_frame` it from a
material's ramp; `View.iso()` is the 2:1 isometric view 03's crypt and
walker are drawn in. A pixel's ray passes through its centre, (x + 0.5,
y + 0.5); a frame's `anchor` is the pixel point of its ground origin.
Every number is arithmetic on the inputs, so a trace repeats byte for byte.
"""
import math

CLEAR = (0, 0, 0, 0)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def unit(a):
    length = dot(a, a) ** 0.5
    return (a[0] / length, a[1] / length, a[2] / length)


def lean(n, d, k):
    """`n` leaned toward `d` by `k`: unit(n + k d)."""
    return unit((n[0] + k * d[0], n[1] + k * d[1], n[2] + k * d[2]))


def normal_bytes(x, y, z):
    """A normal map's bytes for the direction (x, y, z): x right, y down, z
    toward the viewer, a component's -1, 0 and 1 at 0, 128 and 255."""
    length = (x * x + y * y + z * z) ** 0.5
    return tuple(round((v / length + 1) * 127.5) for v in (x, y, z)) + (255,)


FLAT = normal_bytes(0, 0, 1)  # (128, 128, 255)


class View:
    """An orthographic view of the 2:1 ground: the screen's right, the
    screen's down and the way toward the viewer in model terms, `ground`
    model units in a ground unit, and the light baked into a trace's
    colours, in the view's terms (`light`) and the model's
    (`light_model`). `ray`, `project` and `trace`'s reach are the 2:1
    ground's formulas, so the vectors must be its own: make one with
    `View.iso()`, which takes another light."""

    def __init__(self, right, down, toward, ground, light):
        self.right, self.down, self.toward, self.ground, self.light = right, down, toward, ground, light
        self.light_model = unit(tuple(light[0] * r + light[1] * d + light[2] * v
                                      for r, d, v in zip(right, down, toward)))

    @classmethod
    def iso(cls, light=(-0.6, -0.6, 0.55)):
        """The isometric view: the ground drawn at 2:1, √1.5 model units in a
        ground unit, its light baked from `light` in the view's terms, by
        default from the screen's top left toward the viewer."""
        ground = 1.5 ** 0.5
        return cls(right=(0.5 ** 0.5, -(0.5 ** 0.5), 0.0),
                   down=(0.125 ** 0.5, 0.125 ** 0.5, -(0.75 ** 0.5)),
                   toward=(ground / 2, ground / 2, 0.5),
                   ground=ground,
                   light=unit(light))

    def to_view(self, n):
        """A model direction in a normal map's terms."""
        return (dot(n, self.right), dot(n, self.down), dot(n, self.toward))

    def bake(self, normal):
        """The baked light on a model normal, 0 to 1."""
        return max(0.0, dot(self.to_view(normal), self.light))

    def ray(self, x, y, anchor, back=400):
        """Pixel (x, y)'s ray as (origin, direction): it crosses the ground
        at the model point under the pixel's centre, from `back` units
        toward the viewer."""
        sx, sy = x + 0.5 - anchor[0], y + 0.5 - anchor[1]
        g, v = self.ground, self.toward
        base = (g * (sy + sx / 2), g * (sy - sx / 2), 0.0)
        origin = (base[0] + back * v[0], base[1] + back * v[1], base[2] + back * v[2])
        return origin, (-v[0], -v[1], -v[2])

    def project(self, p):
        """A model point's screen offset from its anchor."""
        g = self.ground
        return (p[0] - p[1]) / g, (p[0] + p[1]) / (2 * g) - p[2]


def quadratic(a, b, c):
    """The roots of a s² + 2 b s + c, smallest first, or ()."""
    if abs(a) < 1e-12:
        return () if abs(b) < 1e-12 else (-c / (2 * b),)
    h = b * b - a * c
    if h < 0:
        return ()
    h = h ** 0.5
    s1, s2 = (-b - h) / a, (-b + h) / a
    return (s1, s2) if s1 <= s2 else (s2, s1)


def at_ray(o, d, s):
    return (o[0] + d[0] * s, o[1] + d[1] * s, o[2] + d[2] * s)


class Shape:
    """A traced shape: its material, a bounding sphere, and `hit(o, d)`, the
    nearest point along the ray past 0 as (s, model normal, material)."""

    def __init__(self, material, centre, radius):
        self.material, self.centre, self.radius = material, centre, radius

    def near(self, o, d):
        oc = (o[0] - self.centre[0], o[1] - self.centre[1], o[2] - self.centre[2])
        b = dot(oc, d)
        return b * b - (dot(oc, oc) - self.radius * self.radius) >= 0


class Ellipsoid(Shape):
    """An ellipsoid of `radii` along the orthonormal `axes`; `cut(q)`, on
    the unit sphere's point q in those axes, opens a hole, through which
    its inside shows as `inner`."""

    def __init__(self, material, centre, axes, radii, cut=None, inner=None, paint=None):
        super().__init__(material, centre, max(radii))
        self.axes, self.radii, self.cut, self.inner, self.paint = axes, radii, cut, inner, paint

    def hit(self, o, d):
        oc = (o[0] - self.centre[0], o[1] - self.centre[1], o[2] - self.centre[2])
        lo = [dot(oc, e) / r for e, r in zip(self.axes, self.radii)]
        ld = [dot(d, e) / r for e, r in zip(self.axes, self.radii)]
        for n, s in enumerate(quadratic(dot(ld, ld), dot(lo, ld), dot(lo, lo) - 1)):
            if s <= 0:
                continue
            q = (lo[0] + ld[0] * s, lo[1] + ld[1] * s, lo[2] + ld[2] * s)
            if self.cut and self.cut(q):
                continue
            g = [sum(q[i] / self.radii[i] * self.axes[i][k] for i in range(3)) for k in range(3)]
            normal = unit(g)
            material = self.material
            if n == 1 or dot(normal, d) > 0:
                if self.inner is None:
                    continue
                normal, material = (-normal[0], -normal[1], -normal[2]), self.inner
            if self.paint:
                material = self.paint(q, material)
            return s, normal, material
        return None


def sphere(material, centre, radius, paint=None):
    return Ellipsoid(material, centre, ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)), (radius,) * 3, paint=paint)


class Capsule(Shape):
    def __init__(self, material, a, b, radius, paint=None):
        mid = tuple((p + q) / 2 for p, q in zip(a, b))
        half = dot(tuple(q - p for p, q in zip(a, b)), tuple(q - p for p, q in zip(a, b))) ** 0.5 / 2
        super().__init__(material, mid, half + radius)
        self.a, self.b, self.r, self.paint = a, b, radius, paint

    def hit(self, o, d):
        a, b, r = self.a, self.b, self.r
        ba = (b[0] - a[0], b[1] - a[1], b[2] - a[2])
        oa = (o[0] - a[0], o[1] - a[1], o[2] - a[2])
        baba, bard, baoa = dot(ba, ba), dot(ba, d), dot(ba, oa)
        rdoa, oaoa = dot(d, oa), dot(oa, oa)
        qa = baba - bard * bard
        s = None
        if qa > 1e-9:
            qb = baba * rdoa - baoa * bard
            qc = baba * oaoa - baoa * baoa - r * r * baba
            h = qb * qb - qa * qc
            if h >= 0:
                t = (-qb - h ** 0.5) / qa
                y = baoa + t * bard
                if 0 < y < baba and t > 0:
                    s = t
                else:
                    oc = oa if y <= 0 else (o[0] - b[0], o[1] - b[1], o[2] - b[2])
                    cb = dot(d, oc)
                    cc = dot(oc, oc) - r * r
                    hh = cb * cb - cc
                    if hh > 0:
                        t = -cb - hh ** 0.5
                        if t > 0:
                            s = t
        else:
            for end in (a, b):
                oc = (o[0] - end[0], o[1] - end[1], o[2] - end[2])
                cb = dot(d, oc)
                hh = cb * cb - (dot(oc, oc) - r * r)
                if hh > 0:
                    t = -cb - hh ** 0.5
                    if t > 0 and (s is None or t < s):
                        s = t
        if s is None:
            return None
        p = at_ray(o, d, s)
        pa = (p[0] - a[0], p[1] - a[1], p[2] - a[2])
        k = max(0.0, min(1.0, dot(pa, ba) / baba))
        normal = unit((pa[0] - ba[0] * k, pa[1] - ba[1] * k, pa[2] - ba[2] * k))
        material = self.paint(p, k, self.material) if self.paint else self.material
        return s, normal, material


class Box(Shape):
    """A box along the model's axes, from `lo` to `hi`."""

    def __init__(self, material, lo, hi, paint=None):
        centre = tuple((p + q) / 2 for p, q in zip(lo, hi))
        super().__init__(material, centre, dot(tuple(q - p for p, q in zip(lo, hi)), tuple(q - p for p, q in zip(lo, hi))) ** 0.5 / 2)
        self.lo, self.hi, self.paint = lo, hi, paint

    def hit(self, o, d):
        near, far, axis = -1e9, 1e9, 0
        for i in range(3):
            if abs(d[i]) < 1e-12:
                if not self.lo[i] <= o[i] <= self.hi[i]:
                    return None
                continue
            t1, t2 = (self.lo[i] - o[i]) / d[i], (self.hi[i] - o[i]) / d[i]
            if t1 > t2:
                t1, t2 = t2, t1
            if t1 > near:
                near, axis = t1, i
            far = min(far, t2)
        if near > far or near <= 0:
            return None
        normal = [0.0, 0.0, 0.0]
        normal[axis] = -1.0 if d[axis] > 0 else 1.0
        p = at_ray(o, d, near)
        material = self.paint(p, tuple(normal), self.material) if self.paint else self.material
        return near, tuple(normal), material


class Lathe(Shape):
    """A turned solid about the vertical through `axis`: frusta (z0, z1,
    r0, r1) stacked, each with flat caps."""

    def __init__(self, material, axis, segments, paint=None):
        top = max(s[1] for s in segments)
        bottom = min(s[0] for s in segments)
        reach = max(max(s[2], s[3]) for s in segments)
        super().__init__(material, (axis[0], axis[1], (top + bottom) / 2),
                         (reach * reach + ((top - bottom) / 2) ** 2) ** 0.5)
        self.axis, self.segments, self.paint = axis, segments, paint

    def hit(self, o, d):
        ox, oy = o[0] - self.axis[0], o[1] - self.axis[1]
        best = None
        for z0, z1, r0, r1 in self.segments:
            m = (r1 - r0) / (z1 - z0)
            k0, k1 = r0 + m * (o[2] - z0), m * d[2]
            for s in quadratic(d[0] * d[0] + d[1] * d[1] - k1 * k1, ox * d[0] + oy * d[1] - k0 * k1,
                               ox * ox + oy * oy - k0 * k0):
                z = o[2] + d[2] * s
                if s > 0 and z0 <= z <= z1 and k0 + k1 * s >= 0 and (best is None or s < best[0]):
                    x, y = ox + d[0] * s, oy + d[1] * s
                    rho = max(1e-9, (x * x + y * y) ** 0.5)
                    best = (s, unit((x / rho, y / rho, -m)))
                    break
            for z, r, up in ((z1, r1, 1.0), (z0, r0, -1.0)):
                if abs(d[2]) < 1e-12:
                    continue
                s = (z - o[2]) / d[2]
                x, y = ox + d[0] * s, oy + d[1] * s
                if s > 0 and x * x + y * y <= r * r and (best is None or s < best[0]):
                    best = (s, (0.0, 0.0, up))
        if best is None:
            return None
        p = at_ray(o, d, best[0])
        material = self.paint(p, best[1], self.material) if self.paint else self.material
        return best[0], best[1], material


class Cloak(Shape):
    """The cloak: an open elliptic cone hung from the shoulders, its axis
    sheared as the hem swings, its front open below the clasp, its hem
    rippling, and its lining showing through the opening and under the hem."""

    def __init__(self, material, inner, frame, top, hem, a_top, a_hem, depth, swing, ripple, opening=None,
                 dip=1.6, folds=0.0):
        self.frame = frame  # (right, forward, origin): the local axes and the axis's foot
        self.top, self.hem, self.a_top, self.a_hem, self.k = top, hem, a_top, a_hem, depth
        self.swing, self.ripple, self.inner, self.opening = swing, ripple, inner, opening
        self.dip, self.folds = dip, folds  # the hem's rise in front, and the folds' depth
        right, forward, origin = frame
        centre = (origin[0], origin[1], (top + hem) / 2)
        super().__init__(material, centre, max(a_hem, (top - hem) / 2) + 4.0)

    def hit(self, o, d):
        right, forward, origin = self.frame
        lo = (dot((o[0] - origin[0], o[1] - origin[1], 0.0), right), dot((o[0] - origin[0], o[1] - origin[1], 0.0), forward), o[2])
        ld = (dot((d[0], d[1], 0.0), right), dot((d[0], d[1], 0.0), forward), d[2])
        span = self.top - self.hem
        g = (self.a_hem - self.a_top) / span
        sr, sf = self.swing[0] / span, self.swing[1] / span
        # the axis at height z: (sr, sf) × (top − z); the half-width a(z)
        x0 = lo[0] - sr * (self.top - lo[2])
        x1 = ld[0] + sr * ld[2]
        y0 = (lo[1] - sf * (self.top - lo[2])) / self.k
        y1 = (ld[1] + sf * ld[2]) / self.k
        a0 = self.a_top + g * (self.top - lo[2])
        a1 = -g * ld[2]
        for n, s in enumerate(quadratic(x1 * x1 + y1 * y1 - a1 * a1, x0 * x1 + y0 * y1 - a0 * a1,
                                        x0 * x0 + y0 * y0 - a0 * a0)):
            if s <= 0:
                continue
            z = lo[2] + ld[2] * s
            if z > self.top:
                continue
            xr, yf, a = x0 + x1 * s, y0 + y1 * s, a0 + a1 * s
            if a <= 0:
                continue
            theta = math.atan2(xr, yf)
            w = (self.top - z) / span
            hem = (self.hem + self.dip * math.cos(theta) + 0.7 * math.sin(3 * theta + self.ripple)
                   + 0.45 * math.sin(8 * theta + 1.3 * self.ripple))
            if z < hem:
                continue
            if self.opening and abs(theta) < self.opening[0] + self.opening[1] * w:
                continue
            gz = xr * sr + yf * sf / self.k + a * g
            nr, nf = xr, yf / self.k
            if self.folds:
                turn = self.folds * math.sin(7 * theta + 0.8 + 0.5 * self.ripple) * (0.35 + 0.65 * w)
                c, s_ = math.cos(turn), math.sin(turn)
                nr, nf = nr * c - nf * s_, nr * s_ + nf * c
            local_n = (nr, nf, gz)
            normal = unit(tuple(local_n[0] * right[i] + local_n[1] * forward[i] for i in range(2)) + (local_n[2],))
            if n == 1 or dot(normal, d) > 0:
                return s, (-normal[0], -normal[1], -normal[2]), self.inner
            return s, normal, self.material
        return None


def trace(width, height, anchor, shapes, view, shadows=False):
    """Each pixel's nearest hit as (s, model normal, material, shadowed),
    or None: a frame of `view`'s rays through `shapes`, each tried where its
    bounding sphere reaches the pixel, a tie kept by the earlier shape; with
    `shadows`, a hit another shape hides from the baked light is shadowed."""
    out = [None] * (width * height)
    for shape in shapes:
        cx, cy = view.project(shape.centre)
        reach = shape.radius * 1.1547 + 1.5
        x0 = max(0, math.floor(anchor[0] + cx - reach))
        x1 = min(width - 1, math.ceil(anchor[0] + cx + reach))
        y0 = max(0, math.floor(anchor[1] + cy - reach))
        y1 = min(height - 1, math.ceil(anchor[1] + cy + reach))
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                o, d = view.ray(x, y, anchor)
                if not shape.near(o, d):
                    continue
                found = shape.hit(o, d)
                if found and (out[y * width + x] is None or found[0] < out[y * width + x][0]):
                    out[y * width + x] = found + (False,)
    if shadows:
        light = view.light_model
        for i, hit in enumerate(out):
            if hit is None:
                continue
            x, y = i % width, i // width
            o, d = view.ray(x, y, anchor)
            p = at_ray(o, d, hit[0])
            start = (p[0] + hit[1][0] * 0.05, p[1] + hit[1][1] * 0.05, p[2] + hit[1][2] * 0.05)
            for shape in shapes:
                if shape.near(start, light) and shape.hit(start, light):
                    out[i] = hit[:3] + (True,)
                    break
    return out


# The screen directions a figure faces, y down: `s` toward the viewer, each
# 45° on from the one before.
FACINGS = {
    "e": (1, 0), "se": (1, 1), "s": (0, 1), "sw": (-1, 1),
    "w": (-1, 0), "nw": (-1, -1), "n": (0, -1), "ne": (1, -1),
}


def facing_axes(facing):
    """The model's (right, forward) ground axes for a figure facing
    `facing`, one of `FACINGS`, on the 2:1 ground: its forward projects
    along the facing's screen direction."""
    sx, sy = FACINGS[facing]
    fx, fy = sy + sx / 2, sy - sx / 2
    length = (fx * fx + fy * fy) ** 0.5
    fx, fy = fx / length, fy / length
    return (-fy, fx, 0.0), (fx, fy, 0.0)


def shade_frame(hits, width, height, view, ramps, outline, colours=None, unlined=()):
    """A traced frame's colours and normal-map pixels, row-major. A hit takes
    the step `min(len - 1, int(clamp(0.22 + 0.85 * light) * len))` of its
    material's ramp in `ramps`, `light` its normal's in the view against
    `view.light`, or the darkest where a neighbour is nearer by more than 3
    (a line between parts; a material in `unlined` takes none), and its
    normal. A pixel beside a hit and outside the figure takes `outline`, its
    normal leaning out, (-Σdx, -Σdy, 1.2). `colours` are the pixels under
    the frame, clear by default, each hit and outline drawn over them."""
    colours = [CLEAR] * (width * height) if colours is None else list(colours)
    normals = [FLAT] * (width * height)
    inside = [hit is not None for hit in hits]
    for i, hit in enumerate(hits):
        if hit is None:
            continue
        s, normal, material, _ = hit
        seen = view.to_view(normal)
        ramp = ramps[material]
        light = max(0.0, min(1.0, 0.22 + 0.85 * dot(seen, view.light)))
        level = min(len(ramp) - 1, int(light * len(ramp)))
        # a part behind a nearer one, at its edge, takes a line
        x, y = i % width, i // width
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < width and 0 <= ny < height:
                other = hits[ny * width + nx]
                if other is not None and other[0] < s - 3.0:
                    level = 0 if material not in unlined else level
                    break
        colours[i] = ramp[level] + (255,)
        normals[i] = normal_bytes(*seen)
    for y in range(height):
        for x in range(width):
            i = y * width + x
            if inside[i]:
                continue
            out = [(dx, dy) for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1))
                   if 0 <= x + dx < width and 0 <= y + dy < height and inside[(y + dy) * width + x + dx]]
            if out:
                colours[i] = outline
                ox = -sum(dx for dx, _ in out)
                oy = -sum(dy for _, dy in out)
                normals[i] = normal_bytes(ox, oy, 1.2)
    return colours, normals
