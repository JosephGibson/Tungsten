"""The PNG a sheet goes out as, small enough to keep in the repository, since the
toolkit's writes every texel in four bytes. Up to 256 colours are an index at 1,
2, 4 or 8 bits a texel, what has no alpha is RGB, and the rest is RGBA. `read`
takes back what `write` wrote. Another zlib may write other bytes, never other
pixels.
"""
import struct
import zlib

import numpy as np

SIGNATURE = b'\x89PNG\r\n\x1a\n'
INDEX, RGB, RGBA = 3, 2, 6
SAMPLES = {INDEX: 1, RGB: 3, RGBA: 4}


def _chunk(kind, data):
    return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))


def _filtered(rows, step):
    """The rows, each after its filter's number: as it is, less what is to its left or less what is over it, whichever bytes, read as small
    steps up or down, add up to least. An index is smallest as it is, and the two other filters of a PNG take nothing off a normal."""
    up, left = np.zeros_like(rows), np.zeros_like(rows)
    up[1:], left[:, step:] = rows[:-1], rows[:, :-step]
    each = np.stack([rows, rows - left, rows - up])
    best = np.argmin(np.add.reduce(np.abs(each.view(np.int8).astype(np.int32)), axis=2), axis=0) if step > 1 else np.zeros(len(rows), int)
    return np.concatenate([best[:, None].astype(np.uint8), each[best, np.arange(len(rows))]], axis=1).tobytes()


def _indexed(img):
    """(each texel's index, the colours as RGBA), what is not opaque first; or None of more than 256."""
    flat = img.reshape(-1, 4).astype(np.uint32)
    colours, at = np.unique(flat[:, 0] << 24 | flat[:, 1] << 16 | flat[:, 2] << 8 | flat[:, 3], return_inverse=True)
    if len(colours) > 256:
        return None
    order = np.argsort((colours & 255) == 255, kind='stable')               # so `tRNS` is short
    place = np.empty_like(order)
    place[order] = np.arange(len(order))
    colours = colours[order]
    return place[at.reshape(-1)].reshape(img.shape[:2]).astype(np.uint8), np.stack([colours >> s & 255 for s in (24, 16, 8, 0)], -1).astype(np.uint8)


def _packed(at, depth):
    """Indices at `depth` bits each, a row ending on a whole byte."""
    bits = np.unpackbits(at[..., None], axis=2)[..., 8 - depth:]
    return np.packbits(bits.reshape(len(at), -1), axis=1)


def write(img):
    """The bytes of a picture, (height, width, 4) or, of no alpha, (height, width, 3)."""
    img = np.ascontiguousarray(img, dtype=np.uint8)
    height, width, samples = img.shape
    more, depth, kind, rows = [], 8, RGB if samples == 3 else RGBA, img.reshape(height, -1)
    found = _indexed(img) if samples == 4 else None
    if found is not None:
        at, colours = found
        depth = next(d for d in (1, 2, 4, 8) if len(colours) <= 1 << d)
        kind, rows = INDEX, _packed(at, depth)
        clear = int(np.count_nonzero(colours[:, 3] != 255))
        more = [_chunk(b'PLTE', colours[:, :3].tobytes())] + ([_chunk(b'tRNS', colours[:clear, 3].tobytes())] if clear else [])
    head = struct.pack('>IIBBBBB', width, height, depth, kind, 0, 0, 0)
    data = zlib.compress(_filtered(rows, SAMPLES[kind]), 9)
    return SIGNATURE + _chunk(b'IHDR', head) + b''.join(more) + _chunk(b'IDAT', data) + _chunk(b'IEND', b'')


def read(data):
    """What `write` was given."""
    at, had = 8, {}
    while at < len(data):
        length, name = struct.unpack('>I4s', data[at:at + 8])
        had[name] = data[at + 8:at + 8 + length]
        at += 12 + length
    width, height, depth, kind = struct.unpack('>IIBB', had[b'IHDR'][:10])
    step, stride = SAMPLES[kind], (width * SAMPLES[kind] * depth + 7) // 8
    raw = np.frombuffer(zlib.decompress(had[b'IDAT']), np.uint8).reshape(height, stride + 1)
    rows = np.zeros((height + 1, stride), np.uint8)
    for y, (how, line) in enumerate(zip(raw[:, 0].tolist(), raw[:, 1:]), 1):
        if how > 2:
            raise ValueError('a filter this writer does not use')
        rows[y] = (line, np.add.accumulate(line.reshape(-1, step), 0, dtype=np.uint8).reshape(-1) if how == 1 else line, line + rows[y - 1])[how]
    rows = rows[1:]
    if kind != INDEX:
        return rows.reshape(height, width, step)
    bits = np.unpackbits(rows, axis=1)[:, :width * depth].reshape(height, width, depth)
    at = np.packbits(np.concatenate([np.zeros((height, width, 8 - depth), np.uint8), bits], 2), axis=2)[..., 0]
    colours = np.full((len(had[b'PLTE']) // 3, 4), 255, np.uint8)
    colours[:, :3] = np.frombuffer(had[b'PLTE'], np.uint8).reshape(-1, 3)
    given = np.frombuffer(had.get(b'tRNS', b''), np.uint8)
    colours[:len(given), 3] = given
    return colours[at]
