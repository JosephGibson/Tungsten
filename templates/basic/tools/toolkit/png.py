"""8-bit RGBA PNG: writing, every row unfiltered and deflated at level 9, and
reading through any of the five row filters.

Use it for every image a script writes. `encode` takes rows of bytes and
`encode_pixels` a row-major list of (r, g, b, a); both write the same bytes
for the same image. Deflate's bytes may differ between zlib builds, so
compare images by `decode`'s pixels, as `tungsten asset build --check` does.
"""
import struct
import zlib

SIGNATURE = b'\x89PNG\r\n\x1a\n'


def encode(width, height, rows):
    """8-bit RGBA PNG bytes, every row unfiltered."""
    def chunk(kind, data):
        return (struct.pack('>I', len(data)) + kind + data
                + struct.pack('>I', zlib.crc32(kind + data)))
    header = struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0)
    raw = b''.join(b'\x00' + row for row in rows)
    return (SIGNATURE + chunk(b'IHDR', header) + chunk(b'IDAT', zlib.compress(raw, 9))
            + chunk(b'IEND', b''))


def encode_pixels(width, height, pixels):
    """`encode` of `pixels`, a row-major list of (r, g, b, a)."""
    if len(pixels) != width * height:
        raise ValueError(f'{len(pixels)} pixels for {width} x {height}')
    rows = [b''.join(bytes(pixel) for pixel in pixels[y * width:(y + 1) * width])
            for y in range(height)]
    if any(len(row) != width * 4 for row in rows):
        raise ValueError('a pixel without four channels')
    return encode(width, height, rows)


def decode(data):
    """An 8-bit RGBA, non-interlaced PNG's (width, height, rows), through any
    of the five row filters."""
    if data[:8] != SIGNATURE:
        raise ValueError('not a PNG')
    at, idat, header = 8, b'', None
    while at < len(data):
        length, kind = struct.unpack('>I4s', data[at:at + 8])
        body = data[at + 8:at + 8 + length]
        at += 12 + length
        if kind == b'IHDR':
            header = struct.unpack('>IIBBBBB', body)
        elif kind == b'IDAT':
            idat += body
    width, height, depth, color, _, _, interlace = header
    if (depth, color, interlace) != (8, 6, 0):
        raise ValueError('not 8-bit RGBA without interlace')
    raw, stride = zlib.decompress(idat), width * 4
    rows, above = [], bytes(stride)
    for y in range(height):
        start = y * (stride + 1)
        kind, line = raw[start], bytearray(raw[start + 1:start + 1 + stride])
        for i in range(stride):
            a = line[i - 4] if i >= 4 else 0
            b = above[i]
            c = above[i - 4] if i >= 4 else 0
            p = a + b - c
            paeth = min((abs(p - a), 0, a), (abs(p - b), 1, b), (abs(p - c), 2, c))[2]
            line[i] = (line[i] + (0, a, b, (a + b) // 2, paeth)[kind]) & 255
        rows.append(bytes(line))
        above = line
    return width, height, rows
