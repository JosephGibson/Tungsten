"""A standard-library writer of Aseprite files (`.aseprite`), to the format's
spec (Aseprite's `docs/ase-file-specs.md`), for the fixtures' generator
(redo 8.3): RGBA only, image layers, compressed and linked cels, tags and
slices with pivots. The engine reads what it writes as it is (`D-336`).

    data = write(48, 64, [Layer("body")], frames, tags, slices)

Every value is little-endian. A frame's cels are `Cel`s, or `Link`s to the
same layer's cel on an earlier frame. Frame 0 also carries the layer, tag
and slice chunks. The file's header marks layer opacity valid, as Aseprite
writes it.
"""
import struct
import zlib
from dataclasses import dataclass, field


@dataclass
class Layer:
    """An image layer at child level 0, Normal at full opacity; layers
    are listed from the bottom up."""

    name: str
    visible: bool = True


@dataclass
class Cel:
    """`width` × `height` RGBA pixels, row by row, on layer `layer`, their
    top-left at (`x`, `y`) on the canvas."""

    layer: int
    x: int
    y: int
    width: int
    height: int
    pixels: bytes


@dataclass
class Link:
    """Layer `layer`'s cel on frame `frame`, drawn again."""

    layer: int
    x: int
    y: int
    frame: int


@dataclass
class Tag:
    """A forward tag over frames `start` to `end`, looping (repeat 0)."""

    name: str
    start: int
    end: int


@dataclass
class Slice:
    """A slice of one key from frame 0: its bounds and, optionally, its
    pivot relative to their origin."""

    name: str
    bounds: tuple
    pivot: tuple = None


@dataclass
class Frame:
    """A frame of `duration` ms and its cels and links."""

    duration: int
    cels: list = field(default_factory=list)


def _string(text):
    data = text.encode()
    return struct.pack("<H", len(data)) + data


def _layer_chunk(layer):
    flags = (1 if layer.visible else 0) | 2  # visible, editable
    # flags, type (image), child level, default width and height (ignored),
    # blend (Normal), opacity, three reserved bytes, the name
    return struct.pack("<HHHHHHB3x", flags, 0, 0, 0, 0, 0, 255) + _string(layer.name)


def _cel_chunk(cel):
    if isinstance(cel, Link):
        # layer, x, y, opacity, type 1 (linked), z-index, five reserved bytes
        return struct.pack("<HhhBHh5xH", cel.layer, cel.x, cel.y, 255, 1, 0, cel.frame)
    if len(cel.pixels) != cel.width * cel.height * 4:
        raise ValueError(f"a {cel.width} × {cel.height} cel of {len(cel.pixels)} bytes")
    head = struct.pack("<HhhBHh5xHH", cel.layer, cel.x, cel.y, 255, 2, 0, cel.width, cel.height)
    return head + zlib.compress(cel.pixels, 9)


def _tags_chunk(tags):
    out = struct.pack("<H8x", len(tags))
    for tag in tags:
        # from, to, direction (forward), repeat (0: loops), six reserved
        # bytes, the deprecated colour and its extra byte, the name
        out += struct.pack("<HHBH6x4x", tag.start, tag.end, 0, 0) + _string(tag.name)
    return out


def _slice_chunk(piece):
    flags = 2 if piece.pivot is not None else 0
    x, y, width, height = piece.bounds
    out = struct.pack("<III", 1, flags, 0) + _string(piece.name)
    out += struct.pack("<IiiII", 0, x, y, width, height)
    if piece.pivot is not None:
        out += struct.pack("<ii", *piece.pivot)
    return out


def _chunk(kind, body):
    return struct.pack("<IH", 6 + len(body), kind) + body


def write(width, height, layers, frames, tags=(), slices=()):
    """The file's bytes: a `width` × `height` RGBA canvas, `layers` from the
    bottom up, `frames` in order, `tags` and `slices` on frame 0."""
    out = bytearray()
    for n, frame in enumerate(frames):
        chunks = []
        if n == 0:
            chunks += [_chunk(0x2004, _layer_chunk(layer)) for layer in layers]
            if tags:
                chunks.append(_chunk(0x2018, _tags_chunk(tags)))
        for cel in frame.cels:
            if isinstance(cel, Link) and cel.frame >= n:
                raise ValueError(f"frame {n} links frame {cel.frame}, not an earlier one")
            chunks.append(_chunk(0x2005, _cel_chunk(cel)))
        if n == 0:
            chunks += [_chunk(0x2022, _slice_chunk(piece)) for piece in slices]
        body = b"".join(chunks)
        # size, magic, old chunk count, duration, two reserved bytes, chunk count
        out += struct.pack("<IHHH2xI", 16 + len(body), 0xF1FA, min(len(chunks), 0xFFFF),
                           frame.duration, len(chunks))
        out += body
    # size, magic, frames, width, height, depth, flags (layer opacity valid),
    # speed (deprecated), two zero words, the transparent index, three
    # reserved bytes, the colour count, the pixel ratio 1:1, the grid at
    # (0, 0) 16 × 16, then zeros to 128 bytes
    header = struct.pack("<IHHHHHIHIIB3xHBBhhHH", 128 + len(out), 0xA5E0, len(frames), width,
                         height, 32, 1, 100, 0, 0, 0, 0, 1, 1, 0, 0, 16, 16)
    header += bytes(128 - len(header))
    return bytes(header) + bytes(out)
