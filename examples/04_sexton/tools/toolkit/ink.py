"""Treatment D over a traced frame (`sdf.trace`): each texel one step of its
part's ramp, flat, with ink round the shape and between its parts; or, for
a tile, a light dither and darker joints and no ink. The image's colours
are its ramps' and the ink's alone, so a family's `palette` check holds
each, and a normal map comes with it.

A texel's lit level (`lit`) is the baked light on its normal, wrapped and
over an ambient share, under its shadow and occlusion. Its material
(`Material`) turns the level into a place on its ramp between its `lo` and
`hi` steps, varied by its grain, and the texel takes the nearest step. A
figure or a prop (`ink`) is shaded in flat steps: a lone texel, whose step
none of its three or more neighbours on the same ramp shares, takes their
commonest. Ink, the `outline` colour, lies outside the shape, one texel
where the shape faces the light and two where it faces away; inside it,
ink where a nearer part stands in front of another, and the material's
`crease` step, one under its darkest, where a part folds against itself.
A tile (`tile=True`) takes a 4 × 4 ordered dither between two steps,
its `joints` a step darker, and no ink. A `glow` material keeps its steps:
no ink falls on it and no neighbour moves it, so an emissive mask that
names its colours finds them.

`noise` and `fbm` are value noise on model points from an integer hash,
for a material's grain and a builder's own marks, and `tiled` and `lattice`
are `noise`'s tiling ones on arrays. `places` gives each texel's place on
its ramp, for a `paint` that wants its own; `overlaps` and `beside` find
where parts meet, for a line a builder draws itself. `cut` draws a layer
of a figure alone, a coat or an arm, as it shows over the body it lies on,
for a picture of its own. `shade` lays a shadow
on the clear texels under a shape and `lay` sparks or smoke over it. `write`
writes an image with its normal map beside it, and `clear_border` checks a
frame's clear margin. It needs numpy and keeps `sdf`'s rule, so a frame
repeats bit for bit.
"""
import functools
import math
import pathlib
import zlib

import numpy as np

from . import colour, noise as hashed, png
from .sdf import clamp

FLAT = (128, 128, 255, 255)
# The 4 × 4 ordered dither's thresholds, from -0.47 to 0.47.
THRESHOLDS = (np.array(colour.BAYER, np.float64) + 0.5) / 16.0 - 0.5


def _whole(x):
    return int(math.floor(x + 0.5))


class Material:
    """A part's look: `ramp`, its colours as `#rrggbb` from dark to light, and
    the places on it its lit level spans, `lo` to `hi`, in steps and their
    fractions. A texel takes a whole step of `held`, (first, last), the
    steps nearest the two by default. `bias` lifts or presses the level and
    `grain` varies it by noise `scale` times per model unit; `gloss` adds a
    glint toward the light; a `glow` material's level is its own, 0.6, or
    with `gloss` brightest where it faces the viewer; `crease`, the step
    along a fold, is one under the first by default."""

    def __init__(self, ramp, lo, hi, grain=0.0, scale=1.0, bias=0.0, gloss=0.0, glow=False,
                 crease=None, held=None):
        self.ramp = tuple(colour.text(value) for value in ramp)
        if any(colour.rgba(value)[3] != 255 for value in self.ramp):
            raise ValueError('a ramp is opaque: #rrggbb')
        self.lo, self.hi = lo, hi
        self.held = (_whole(lo), _whole(hi)) if held is None else (int(held[0]), int(held[1]))
        if not (lo <= hi and 0 <= self.held[0] <= self.held[1] < len(self.ramp)):
            raise ValueError(f'steps {lo} to {hi} are not within a ramp of {len(self.ramp)}')
        self.crease = max(self.held[0] - 1, 0) if crease is None else int(crease)
        if not 0 <= self.crease < len(self.ramp):
            raise ValueError(f'crease {crease} is not within a ramp of {len(self.ramp)}')
        self.grain, self.scale, self.bias = float(grain), float(scale), float(bias)
        self.gloss, self.glow = float(gloss), bool(glow)


def _hash(ix, iy, iz, seed):
    """A uint32 hash of whole lattice coordinates and a seed."""
    h = ix.astype(np.uint32) * np.uint32(0x9E3779B1)
    h = h ^ (iy.astype(np.uint32) * np.uint32(0x85EBCA77))
    h = h ^ (iz.astype(np.uint32) * np.uint32(0xC2B2AE3D))
    h = h ^ np.uint32(seed & 0xFFFFFFFF)
    h = h ^ (h >> np.uint32(15))
    h = h * np.uint32(0x2C1B3C6D)
    h = h ^ (h >> np.uint32(12))
    h = h * np.uint32(0x297A2D39)
    return h ^ (h >> np.uint32(15))


def noise(p, scale, seed=0):
    """Value noise from 0 to 1 at model points `p` (..., 3), its lattice
    `scale` cells a model unit."""
    q = p * scale
    corner = np.floor(q)
    f = q - corner
    f = f * f * (3.0 - 2.0 * f)
    cell = corner.astype(np.int64)
    out = np.zeros(p.shape[:-1])
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                weight = ((f[..., 0] if a else 1.0 - f[..., 0]) * (f[..., 1] if b else 1.0 - f[..., 1])
                          * (f[..., 2] if c else 1.0 - f[..., 2]))
                h = _hash(cell[..., 0] + a, cell[..., 1] + b, cell[..., 2] + c, seed)
                out = out + weight * ((h >> np.uint32(8)).astype(np.float64) * (1.0 / 16777216.0))
    return out


def fbm(p, scale, seed=0, octaves=3):
    """`octaves` of `noise`, each twice the last's scale at half its weight,
    from 0 to 1."""
    out, weight, total = 0.0, 1.0, 0.0
    for octave in range(octaves):
        out = out + weight * noise(p, scale * (1 << octave), seed + octave)
        total += weight
        weight *= 0.5
    return out / total


def wrapped(x, period):
    """`x` brought into [0, `period`)."""
    return x - period * np.floor(x / period)


@functools.lru_cache(maxsize=None)
def _corners(seed, across, down):
    return np.array([[hashed.rand(i, j, seed) for i in range(across)] for j in range(down)])


def lattice(x, y, seed, across, down):
    """`noise.noise` on arrays, with its values: value noise from 0 to 1 at
    lattice points (x, y), repeating every `across` cells across and `down`
    down."""
    table = _corners(seed, across, down)
    left, top = np.floor(x), np.floor(y)
    fx, fy = x - left, y - top
    fx, fy = fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy)
    x0, x1 = wrapped(left, across).astype(np.int64), wrapped(left + 1.0, across).astype(np.int64)
    y0, y1 = wrapped(top, down).astype(np.int64), wrapped(top + 1.0, down).astype(np.int64)
    a, b, c, d = table[y0, x0], table[y0, x1], table[y1, x0], table[y1, x1]
    return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy


def tiled(u, v, seed, size, across, down=None):
    """`noise.tiled_fbm` on arrays, with its values: two octaves from 0 to 1,
    features about `size` across, repeating every `across` units along u and
    `down`, `across` by default, along v, each a whole number of `size`s, so
    a tile meets its neighbours unbroken."""
    down = across if down is None else down
    cu, cv = round(across / size), round(down / size)
    if min(cu, cv) < 1 or max(abs(cu * size - across), abs(cv * size - down)) > 1e-6 * size:
        raise ValueError(f'a tile {across} x {down} holds no whole number of cells {size} wide')
    return (0.65 * lattice(u / size, v / size, seed, cu, cv)
            + 0.35 * lattice(2.0 * u / size, 2.0 * v / size, seed + 7, 2 * cu, 2 * cv))


def lit(frame, ambient=0.34, wrap=0.25):
    """Each texel's lit level from 0 to 1: the frame's light on its normal,
    wrapped by `wrap` and under its shadow, over an `ambient` share, times
    its occlusion."""
    view = frame.view_normal()
    light = frame.light
    facing = view[..., 0] * light[0] + view[..., 1] * light[1] + view[..., 2] * light[2]
    diffuse = clamp((facing + wrap) / (1.0 + wrap)) * (0.35 + 0.65 * frame.shadow)
    return clamp((ambient + (1.0 - ambient) * diffuse) * (0.55 + 0.45 * frame.occlusion))


def places(frame, names, materials, ambient=0.34, wrap=0.25):
    """Each texel's place on its ramp, `names` its material's, as its lit
    level, grain and gloss give it: what `ink` takes the nearest step of. A
    `paint` that wants a place of its own returns that less this."""
    level, view, light = lit(frame, ambient, wrap), frame.view_normal(), frame.light
    out = np.zeros(names.shape)
    for name in sorted(set(names[frame.hit].tolist())):
        m = materials[name]
        on = frame.hit & (names == name)
        grain = 0.0
        if m.grain:
            grain = (fbm(frame.rest[on], 0.9 * m.scale, zlib.crc32(name.encode('utf-8'))) - 0.5) * (m.grain * 2.0)
        seen = view[on]
        if m.glow:
            base = 0.2 + 0.8 * seen[:, 2] if m.gloss else 0.6
            value = clamp(base + grain * 2.0)
        else:
            value = clamp(level[on] + m.bias + grain)
        if m.gloss:
            # A tight glint where the light's reflection meets the viewer.
            facing = seen[:, 0] * light[0] + seen[:, 1] * light[1] + seen[:, 2] * light[2]
            r = clamp(2.0 * facing * seen[:, 2] - light[2])
            r2 = r * r
            r8 = r2 * r2 * r2 * r2
            value = clamp(value + m.gloss * (r8 * r8 * r8) * frame.shadow[on], 0.0, 1.15)
        out[on] = m.lo + value * (m.hi - m.lo)
    return out


def beside(a, dy, dx, fill):
    """`a` read at each texel's neighbour (dy, dx) away, `fill` past the edge."""
    height, width = a.shape[:2]
    out = np.full_like(a, fill)
    out[max(0, -dy):min(height, height - dy), max(0, -dx):min(width, width - dx)] = \
        a[max(0, dy):min(height, height + dy), max(0, dx):min(width, width + dx)]
    return out


def overlaps(frame, by, parts=None):
    """The texels a nearer part stands in front of by more than `by` units,
    any part or one of `parts`, by index: where a line parts the two."""
    out = np.zeros(frame.hit.shape, bool)
    for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        other = beside(frame.part, dy, dx, -1)
        front = other >= 0 if parts is None else np.isin(other, list(parts))
        out |= frame.hit & front & (other != frame.part) & (beside(frame.depth, dy, dx, np.inf) < frame.depth - by)
    return out


def _flatten(step, hit, ramp_of, keep, top):
    """`step` with each lone texel at its same-ramp neighbours' commonest
    step, the lowest of a tie, until none is left, at most four passes."""
    for _ in range(4):
        same = np.zeros(step.shape, np.int64)
        match = np.zeros(step.shape, np.int64)
        counts = [np.zeros(step.shape, np.int64) for _ in range(top)]
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                near = beside(hit, dy, dx, False) & (beside(ramp_of, dy, dx, -1) == ramp_of)
                other = beside(step, dy, dx, -1)
                same += near
                match += near & (other == step)
                for value in range(top):
                    counts[value] += near & (other == value)
        lone = hit & ~keep & (match == 0) & (same >= 3)
        if not lone.any():
            break
        best = np.full(step.shape, -1, np.int64)
        common = step
        for value in range(top):
            take = counts[value] > best
            best = np.where(take, counts[value], best)
            common = np.where(take, value, common)
        step = np.where(lone, common, step)
    return step


def _ring(hit, view, light):
    """The ink outside the shape: a texel beside it, and a second where the
    texel beside it faces away from the light."""
    size = math.sqrt(light[0] * light[0] + light[1] * light[1])
    facing = (view[..., 0] * light[0] + view[..., 1] * light[1]) / size if size > 0 else 0.0 * view[..., 0]
    away = hit & (facing <= 0.15)
    ring = np.zeros(hit.shape, bool)
    for dy in range(-2, 3):
        for dx in range(-2, 3):
            reach = math.sqrt(dx * dx + dy * dy)
            if 0 < reach < 2.1:
                ring |= beside(hit if reach < 1.05 else away, dy, dx, False)
    return ring & ~hit


def ink(frame, materials, outline, tile=False, joints=None, dither=0.2, paint=None,
        ambient=0.34, wrap=0.25, jump=1.2, fold=1.6, normals=None):
    """`frame` in treatment D: (image, normal map, glow), the first two RGBA
    uint8 arrays of the frame's texels, rows top first, and the last whether
    a `glow` material drew each texel. `materials` maps each part's material
    name to its `Material`; `outline` is the ink, `#rrggbb`. `paint(frame,
    names)`, given each texel's material name ('' off the shape), returns
    (a shift of each texel's place on its ramp, and None or each texel's
    material name in place of its own, '' to keep it): a builder's marks.
    `normals(frame, names)`, given each texel's own material's name, returns
    its normal for the map, in the map's terms, in place of `view_normal`.
    A tile takes `joints`, a bool array of the texels a step darker, and
    `dither`, how far in steps the dither reaches, under 0.5 a light one.
    A neighbour nearer by more than `jump` units on another part inks a
    texel, and by more than `fold` on its own part takes its `crease`."""
    hit, height, width = frame.hit, frame.height, frame.width
    names = np.array(list(frame.materials) + [''], dtype=object)[
        np.where(frame.part >= 0, frame.part, len(frame.materials))]
    own, shift = names, 0.0
    if paint is not None:
        shift, painted = paint(frame, names)
        if painted is not None:
            names = np.where(hit & (painted != ''), painted, names)
    used = sorted(set(names[hit].tolist()))
    missing = [name for name in used if name not in materials]
    if missing:
        raise KeyError(f'no material {missing[0]!r}')
    lo = np.zeros((height, width), np.int64)
    hi = np.zeros((height, width), np.int64)
    crease = np.zeros((height, width), np.int64)
    glow = np.zeros((height, width), bool)
    ramp_of = np.full((height, width), -1, np.int64)
    ramps = []
    for name in used:
        m = materials[name]
        on = hit & (names == name)
        if m.ramp not in ramps:
            ramps.append(m.ramp)
        ramp_of[on] = ramps.index(m.ramp)
        (lo[on], hi[on]), crease[on], glow[on] = m.held, m.crease, m.glow
    place = np.minimum(np.maximum(places(frame, names, materials, ambient, wrap) + shift, lo), hi)
    if tile:
        thresholds = np.tile(THRESHOLDS, (height // 4 + 1, width // 4 + 1))[:height, :width]
        step = np.floor(place + 0.5 + dither * thresholds).astype(np.int64)
        step = np.minimum(np.maximum(step, lo), hi)
        if joints is not None:
            step = np.where(joints & hit, np.maximum(step - 1, 0), step)
    else:
        step = np.minimum(np.maximum(np.floor(place + 0.5).astype(np.int64), lo), hi)
        step = _flatten(step, hit, ramp_of, glow, max([len(ramp) for ramp in ramps], default=0))
    image = np.zeros((height, width, 4), np.uint8)
    tables = [np.array([colour.rgba(value) for value in ramp], np.uint8) for ramp in ramps]
    for index, table in enumerate(tables):
        on = hit & (ramp_of == index)
        image[on] = table[step[on]]
    view = frame.view_normal()
    if not tile:
        jumps = overlaps(frame, jump) & ~glow
        folds = np.zeros((height, width), bool)
        for dy, dx in ((0, 1), (1, 0), (0, -1), (-1, 0)):
            folds |= (hit & (beside(frame.part, dy, dx, -1) == frame.part)
                      & (beside(frame.depth, dy, dx, np.inf) < frame.depth - fold))
        folds &= ~glow & ~jumps
        for index, table in enumerate(tables):
            on = folds & (ramp_of == index)
            image[on] = table[crease[on]]
        mark = np.array(colour.rgba(outline), np.uint8)
        image[jumps] = mark
        image[_ring(hit, view, frame.light)] = mark
    normal = np.zeros((height, width, 4), np.uint8)
    normal[...] = FLAT
    mapped = view if normals is None else normals(frame, own)
    levels = np.minimum(np.maximum(np.floor((mapped + 1.0) * 127.5 + 0.5), 0.0), 255.0)
    normal[hit, :3] = levels[hit].astype(np.uint8)
    return image, normal, glow & hit


def cut(frame, alone, materials, outline, jump=1.2, **how):
    """A layer's own picture, cut by the body it lies on: (image, normal map,
    glow, share). `frame` is the two traced at once, for which the layer's
    `sdf.window` is room enough, and `alone` the layer by itself in the same
    view, its parts by the same names. Kept of what `ink` draws of the two
    are the texels where the layer is foremost, the ink it throws on what
    lies behind it, and its ring where neither is, so laid over the body's
    own picture it reads as if drawn with it. `share` is how much of its
    silhouette is left in sight, 1 for all of it: how many of the rays that
    meet it in `alone` do in `frame`. So `alone` may be traced at a third or
    a fifth of the frame's texels, each ray one of the frame's; a layer too
    thin for any of them is 1 when it shows at all. `jump` and `how` are
    `ink`'s."""
    image, normal, glow = ink(frame, materials, outline, jump=jump, **how)
    parts = [frame.names.index(name) for name in alone.names]
    own = np.isin(frame.part, parts)
    kept = own | (overlaps(frame, jump, parts) & ~glow)
    kept |= _ring(own, frame.view_normal(), frame.light) & ~frame.hit
    image[~kept], normal[~kept] = 0, FLAT
    step = own.shape[0] // alone.hit.shape[0]
    if step % 2 == 0 or tuple(side * step for side in alone.hit.shape) != own.shape:
        raise ValueError(f'alone: {alone.hit.shape} texels, not {own.shape} as the frame or an odd part of them')
    seen = own[step // 2::step, step // 2::step] & alone.hit
    met = np.count_nonzero(alone.hit)
    share = np.count_nonzero(seen) / met if met else float(own.any())
    return image, normal, glow & own, share


def shade(image, tone, inside):
    """`image` with `tone`, `#rrggbbaa`, on its clear texels of `inside`: the
    shade on the ground under a figure or a prop, by `Frame.ground`."""
    out = image.copy()
    out[inside & (image[..., 3] == 0)] = colour.rgba(tone)
    return out


def lay(image, normal, texels):
    """Paints `texels`, {(column, row): `#rrggbb`}, over an inked `image` with
    its `normal` map flat there, in place: smoke or sparks, which take no
    ink. Returns the texels it reached, as a bool array."""
    on = np.zeros(image.shape[:2], bool)
    for (column, row), tone in texels.items():
        if 0 <= row < image.shape[0] and 0 <= column < image.shape[1]:
            image[row, column], normal[row, column], on[row, column] = colour.rgba(tone), FLAT, True
    return on


def _encode(pixels):
    pixels = np.ascontiguousarray(pixels, np.uint8)
    height, width = pixels.shape[:2]
    return png.encode(width, height, [pixels[y].tobytes() for y in range(height)])


def write(path, image, normal=None):
    """Writes `image` to the PNG `path`, and `normal`, when given, beside it
    as `<stem>_n.png`; returns the paths written."""
    path = pathlib.Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(_encode(image))
    written = [path]
    if normal is not None:
        beside = path.with_name(f'{path.stem}_n{path.suffix}')
        beside.write_bytes(_encode(normal))
        written.append(beside)
    return written


def clear_border(image, margin=2):
    """Whether `image`'s outer `margin` texels are all clear, as a figure's or
    a prop's frame keeps two."""
    alpha = image[..., 3]
    edges = (alpha[:margin], alpha[-margin:], alpha[:, :margin], alpha[:, -margin:])
    return not any(edge.any() for edge in edges)
