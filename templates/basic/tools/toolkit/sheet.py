"""Sheets, clips and the manifest entries a builder makes.

Use it to lay a figure's frames out as one image (`sheet`), write the clip
that plays them (`clip`), and hand `tungsten asset build` the entries a
builder makes beyond its family file's (`fragment`). Flat art gets its lit
maps from the engine (`derived`, 8.3's recipes); traced art bakes its own
(`trace.shade_frame`) and lists them as files.
"""
import json
import pathlib

from . import colour

CLEAR = (0, 0, 0, 0)
RECIPES = ('bevel', 'relief')


def sheet(frames, size, columns=None):
    """`frames`, each a row-major list of (r, g, b, a) at `size` (width,
    height), laid left to right in rows of `columns`, all in one row by
    default, as (width, height, pixels); a cell past the last frame is
    clear."""
    if not frames:
        raise ValueError('a sheet of no frames')
    width, height = size
    for at, frame in enumerate(frames):
        if len(frame) != width * height:
            raise ValueError(f'frame {at} has {len(frame)} pixels, not {width} x {height}')
    columns = columns or len(frames)
    rows = -(-len(frames) // columns)
    out = []
    for row in range(rows):
        cells = frames[row * columns:(row + 1) * columns]
        for y in range(height):
            for frame in cells:
                out.extend(frame[y * width:(y + 1) * width])
            out.extend([CLEAR] * (width * (columns - len(cells))))
    return width * columns, height * rows, out


def clip(name, count, ms, looping=True):
    """A clip file's bytes playing sheet `name`'s first `count` frames,
    `<name>_0` on, each `ms` long (a number, or one a frame)."""
    return clip_of([f'{name}_{n}' for n in range(count)], ms, looping)


def clip_of(sprites, ms, looping=True):
    """The same playing `sprites` by their IDs, in order: a still held as a
    clip, or frames of several sheets."""
    times = list(ms) if isinstance(ms, (list, tuple)) else [ms] * len(sprites)
    if len(times) != len(sprites):
        raise ValueError(f'{len(times)} durations for {len(sprites)} frames')
    frames = ",\n".join(
        f'    {{ "sprite": {json.dumps(sprite)}, "duration_ms": {time} }}' for sprite, time in zip(sprites, times)
    )
    return f'{{\n  "looping": {json.dumps(looping)},\n  "frames": [\n{frames}\n  ]\n}}\n'.encode()


def fragment(out, sections, manifest='assets/manifest.json'):
    """Write `sections`, a builder's manifest entries by section (`{"sprites":
    {"<id>": {...}}}`), as its fragment, `out/<manifest>`, which `tungsten
    asset build` merges into the game's manifest; returns its path."""
    path = pathlib.Path(out) / manifest
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(sections, indent=2) + '\n', encoding='utf-8')
    return path


def derived(entry, normal=None, emissive=None):
    """A copy of manifest `entry` whose lit maps the engine derives from its
    image (`docs/assets.md`'s derived maps): `normal`, a normal map, `bevel`
    (from the silhouette), `relief` (from the shading) or a recipe with its
    fields (`{"derive": "bevel", "edge": 0.8}`); `emissive`, an emissive
    mask of the 1 to 64 colours that glow, `#rrggbb[aa]` text or (r, g, b,
    a)."""
    made = dict(entry)
    if normal is not None:
        recipe = {'derive': normal} if isinstance(normal, str) else dict(normal)
        if recipe.get('derive') not in RECIPES:
            raise ValueError(f'normal map recipe {recipe!r}: derive is bevel or relief')
        made['normal_map'] = recipe
    if emissive is not None:
        if isinstance(emissive, str) or (emissive and isinstance(emissive[0], int)):
            emissive = [emissive]  # one colour
        colors = [colour.text(c) for c in emissive]
        if not 1 <= len(colors) <= 64:
            raise ValueError(f'an emissive mask of {len(colors)} colours, not 1 to 64')
        made['emissive_mask'] = {'colors': colors}
    return made
