"""The sheets the people's pictures go out on: which lie together, how one is
laid, and what the manifest says of it.

A frame is registered as its sheet's ID, `_` and a name, so a sheet holds
pictures whose names start alike: all of a piece's on one body. Where more than
half of such a sheet would be clear, those with the next word in common (a clip,
a weapon's holds, a facing) get a sheet of their own, and so on down
(`names.sheets`). Each picture lies in the corner of its cell, with its own
anchor: where on it the point is that it hangs from, or the ground.

A sheet has two keys, kept in `keys/<family>.json` (`keys.py`): of what it is
drawn from, and of what was drawn. While both hold, a builder takes the sheet
that is in the tree and draws nothing.
"""
import hashlib
import json
import pathlib

import numpy as np

import bodies
import names as naming
import store
from solid import ANCHOR

HERE = pathlib.Path(__file__).resolve().parent
GAME = HERE.parents[1]

ROOM = 1 << 15                                                             # clear texels that a sheet of its own must save: a file takes about as long to open
CLEAR = (128, 128, 255)                                                    # the normal where nothing is drawn


def _area(boxes):
    return max(w for w, _ in boxes) * max(h for _, h in boxes) * len(boxes)


def split(frames):
    """{sheet: its frames' names, in the order given}, of {name: (the sheets it may lie on, (width, height))}."""
    out = {}

    def room(names):
        return _area([frames[n][1] for n in names])

    def go(depth, names):
        while True:
            whole, drawn = room(names), sum(w * h for w, h in (frames[n][1] for n in names))
            by = {}
            for n in names:
                by.setdefault(frames[n][0][depth + 1] if depth + 1 < len(frames[n][0]) else None, []).append(n)
            if whole <= 2 * drawn or None in by:
                break
            if len(by) == 1:
                return go(depth + 1, names)
            left = {g: room([n for n in names if n not in of]) + room(ns) for g, ns in by.items() for of in [set(ns)]}
            g = min(left, key=lambda g: (left[g], g))
            if whole - left[g] < ROOM:
                break
            go(depth + 1, by[g])
            names = [n for n in names if n not in set(by[g])]
        out[frames[names[0]][0][depth]] = names
    for first in dict.fromkeys(s[0] for s, _ in frames.values()):
        go(0, [n for n, (s, _) in frames.items() if s[0] == first])
    return out


def columns(n, width, height):
    """How many cells stand side by side: as near a square as they come, and of those the one with the fewest cells to spare."""
    return min(range(1, n + 1), key=lambda c: (max(c * width, -(-n // c) * height), -(-n // c) * c, c))


def lay(pictures):
    """(colours, normals, what glows, a cell's size) of some pictures in order, each in the corner of its cell."""
    width, height = (max(d['img'].shape[i] for d in pictures) for i in (1, 0))
    across = columns(len(pictures), width, height)
    down = -(-len(pictures) // across)
    img, nrm, glow = np.zeros((down * height, across * width, 4), np.uint8), np.full((down * height, across * width, 3), CLEAR, np.uint8), np.zeros((down * height, across * width), bool)
    for n, d in enumerate(pictures):
        y, x = n // across * height, n % across * width
        on, at = d['img'][..., 3] > 0, (slice(y, y + d['img'].shape[0]), slice(x, x + d['img'].shape[1]))
        img[at][on], nrm[at][on], glow[at] = d['img'][on], d['nrm'][on][:, :3], d['glow'] & on
    return img, nrm, glow, (width, height)


def glowing(img, glow):
    """What of a sheet no light and no dark reaches, as its manifest entry has it: `(a recipe of colours, None)`; `(None, a mask)` where one of
    those colours is painted there unlit too, or they are more than a recipe takes; and two Nones where nothing glows."""
    def colours(on):
        return {tuple(c) for c in np.unique(img[on], axis=0).tolist()}
    lit = colours(glow)
    if not lit:
        return None, None
    if len(lit) <= 64 and not lit & colours(~glow & (img[..., 3] > 0)):
        return {'colors': [f'#{r:02x}{g:02x}{b:02x}' for r, g, b, _ in sorted(lit)]}, None
    mask = np.zeros_like(img)
    mask[..., 3] = 255
    mask[glow] = img[glow]
    return None, mask


def scale_of(body):
    """Texels to a px of a body's model: the champion is drawn larger, his texels as everyone's."""
    return 3 * bodies.BODIES.get(body, {}).get('scale', 1.0)


def texels(at, body, corner=(0, 0), hair=0.0):
    """A point of a body's frame, px, on what has its corner there, texels. What hangs on another has it a hair further, so that where it goes is never a
    tie, which the game's 32 bits and the painter's 64 could settle differently."""
    k = scale_of(body)
    return [round(round(float(v) * k - int(c), 3) + hair, 4) for v, c in zip(at, corner)]


HAIR = .0005


def anchor(d, job, home):
    """Of a picture as `bake.draw` gives it: its point, or the ground for what goes along with the body or stands beside it."""
    piece, pose = job[:2]
    along = store.bake.kind_of(piece) == 'body' or pose == 'down'
    return texels(ANCHOR if along else d['at'], home, d['box'], 0.0 if piece == 'trunk' else HAIR)


def corner(anchor, body):
    """Where a body's own picture had its corner when it was drawn, texels, from the anchor its entry has."""
    return [round(float(v) * scale_of(body) - a) for v, a in zip(ANCHOR, anchor)]


def entry(sheet, names, folder, cell, anchors, glow):
    """A sheet as the manifest has it, but for its places and its body's points. `glow`: what `glowing` gave."""
    said, file = [n[len(sheet) + 1:] for n in names], f'{folder}/{sheet.removeprefix("p_")}'
    numbered = said == [str(n) for n in range(len(said))]
    recipe, mask = glow
    return {'path': f'{file}.png', 'frame': [int(v) for v in cell], **({'count': len(said)} if numbered else {'names': said}), 'normal_map': f'{file}_normal.png',
            **({'emissive_mask': recipe or f'{file}_glow.png'} if recipe or mask is not None else {}), 'pack': 'drawn',
            'anchor': anchors[0] if all(a == anchors[0] for a in anchors) else anchors}


def names_of(sheet, its):
    """Its frames' names, from its entry."""
    return [f'{sheet}_{n}' for n in its.get('names', range(its.get('count', 0)))]


def files_of(its):
    """The pictures an entry names, from the manifest's folder."""
    return [its[k] for k in ('path', 'normal_map', 'emissive_mask') if isinstance(its.get(k), str)]


def frames(of):
    """{name: (its picture, whose it is, that picture's key)}, of some `(whose, a piece)`."""
    return {n: (job, home, key) for home, piece in of for job, key in store.pictures(home, piece).items() for n in naming.names(job, home)}


def drawn_from(sheet, names, frames):
    """The key of what a sheet is drawn from: its pictures' own keys by name, a body's points in them, and how a sheet is laid and written."""
    its = [frames[n] for n in names]
    points = [store.points(home)['_'.join(map(str, job[1:]))] for job, home, _ in its if job[0] == 'trunk']
    how = store.code_hash([HERE / 'sheets.py', HERE / 'png.py'])
    return hashlib.sha256(json.dumps([sheet, [[n, key] for n, (_, _, key) in zip(names, its)], points, how]).encode()).hexdigest()


def made(its, read):
    """The key of what was drawn: of an entry what the builder takes from it, and each picture's bytes, by `read(path)`."""
    h = hashlib.sha256(json.dumps([[k, its.get(k)] for k in ('path', 'frame', 'count', 'names', 'normal_map', 'emissive_mask', 'anchor')]).encode())
    for f in files_of(its):
        h.update(hashlib.sha256(read(f)).digest())
    return h.hexdigest()
