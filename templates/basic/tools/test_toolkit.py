"""The toolkit's tests, on the standard library alone; images compare by
their pixels and sounds by their samples, never by compressed bytes, since
deflate's differ between zlib builds.

    python3 -B -m unittest discover -s tools -p 'test_*.py'
"""
import hashlib
import json
import pathlib
import sys
import tempfile
import unittest
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit import colour, png, shapes, synth  # noqa: E402


def picture(width=12, height=10):
    """A fixed picture: a rounded box under a translucent disc and a fainter
    triangle."""
    return width, height, [
        (shapes.box(0.5, 0.5, 11.5, 9.5, 2.5), (40, 90, 160, 255)),
        (shapes.circle(6, 5, 3.6), (250, 200, 60, 140)),
        (shapes.polygon((2, 8), (6, 1.5), (10, 8)), (220, 40, 40, 90)),
    ]


def filtered(width, rows, kind):
    """`rows` as a PNG's raw data, every row through filter `kind`."""
    raw, above, stride = bytearray(), bytes(width * 4), width * 4
    for row in rows:
        line = bytearray()
        for i in range(stride):
            a = row[i - 4] if i >= 4 else 0
            b = above[i]
            c = above[i - 4] if i >= 4 else 0
            p = a + b - c
            paeth = min((abs(p - a), 0, a), (abs(p - b), 1, b), (abs(p - c), 2, c))[2]
            line.append((row[i] - (0, a, b, (a + b) // 2, paeth)[kind]) & 255)
        raw += bytes([kind]) + line
        above = row
    return bytes(raw)


class Png(unittest.TestCase):
    def test_round_trip(self):
        width, height, layers = picture()
        rows = shapes.render(width, height, layers)
        self.assertEqual(png.decode(png.encode(width, height, rows)), (width, height, rows))

    def test_every_filter_decodes(self):
        width, height, layers = picture()
        rows = shapes.render(width, height, layers)
        plain = png.encode(width, height, rows)
        for kind in range(5):
            with self.subTest(kind=kind):
                # Swap the IDAT chunk for one filtered by `kind`.
                data = zlib.compress(filtered(width, rows, kind), 9)
                at = plain.index(b'IDAT') - 4
                length = int.from_bytes(plain[at:at + 4], 'big')
                chunk = (len(data).to_bytes(4, 'big') + b'IDAT' + data
                         + zlib.crc32(b'IDAT' + data).to_bytes(4, 'big'))
                swapped = plain[:at] + chunk + plain[at + 12 + length:]
                self.assertEqual(png.decode(swapped), (width, height, rows))

    def test_pixels_agree_with_rows(self):
        width, height, layers = picture()
        rows = shapes.render(width, height, layers)
        pixels = [tuple(row[x * 4:x * 4 + 4]) for row in rows for x in range(width)]
        self.assertEqual(png.encode_pixels(width, height, pixels), png.encode(width, height, rows))
        with self.assertRaises(ValueError):
            png.encode_pixels(width, height, pixels[1:])
        with self.assertRaises(ValueError):
            png.encode_pixels(width, height, [pixel[:3] for pixel in pixels])

    def test_not_a_png(self):
        with self.assertRaises(ValueError):
            png.decode(b'GIF89a')


class Colour(unittest.TestCase):
    def test_every_level_round_trips(self):
        for level in range(256):
            self.assertEqual(colour.to_srgb(colour.to_linear(level)), level)

    def test_half_white_over_black_in_linear_light(self):
        self.assertEqual(colour.over((255, 255, 255, 128), (0, 0, 0, 255)), (188, 188, 188, 255))
        self.assertEqual(colour.over((255, 255, 255, 128), (0, 0, 0, 255), linear=False),
                         (128, 128, 128, 255))
        self.assertEqual(colour.over((0, 0, 0, 0), (0, 0, 0, 0)), (0, 0, 0, 0))

    def test_text(self):
        self.assertEqual(colour.rgba('#2b2118'), (0x2b, 0x21, 0x18, 255))
        self.assertEqual(colour.rgba('#2b211880'), (0x2b, 0x21, 0x18, 0x80))
        for text in ('2b2118', '#2b211', '#2b21zz', '#2b2118801', 0x2b2118):
            with self.subTest(text=text), self.assertRaises(ValueError):
                colour.rgba(text)

    def test_a_family_files_palette(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / 'crate.json'
            path.write_text(json.dumps({'palette': ['#2b2118', '#c9b48a80']}))
            self.assertEqual(colour.palette(path), [(0x2b, 0x21, 0x18, 255), (0xc9, 0xb4, 0x8a, 0x80)])
            path.write_text(json.dumps({'assets': {}}))
            self.assertEqual(colour.palette(path), [])


class Shapes(unittest.TestCase):
    def test_the_default_render_is_the_one_before_the_toolkit(self):
        # The SHA-256 of the fixed picture's rows from `sprites.py`'s
        # `render` before it moved here.
        width, height, layers = picture()
        rows = shapes.render(width, height, layers)
        self.assertEqual(hashlib.sha256(b''.join(rows)).hexdigest(),
                         '31682c7ead87608c5ada83f026ac2829940b20aebc650ab40f40dc5570630d9f')

    def test_linear_edges_mix_in_linear_light(self):
        # A white box over half of each pixel's samples: alpha 128 either
        # way, and the colour white either way.
        half = [(shapes.box(0, 0, 0.5, 1), (255, 255, 255, 255))]
        self.assertEqual(shapes.render(1, 1, half), [bytes((255, 255, 255, 128))])
        self.assertEqual(shapes.render(1, 1, half, linear=True), [bytes((255, 255, 255, 128))])
        # Red over half of a green pixel: the sRGB mean against linear
        # light's brighter mix.
        mixed = [(shapes.box(0, 0, 1, 1), (0, 255, 0, 255)), (shapes.box(0, 0, 0.5, 1), (255, 0, 0, 255))]
        self.assertEqual(shapes.render(1, 1, mixed), [bytes((128, 128, 0, 255))])
        self.assertEqual(shapes.render(1, 1, mixed, linear=True), [bytes((188, 188, 0, 255))])

    def test_centred(self):
        width, height, layers = shapes.centred(*picture())
        self.assertEqual((width, height), (32, 32))
        rows = shapes.render(width, height, layers)
        alone = shapes.render(*picture())
        # The 12 × 10 picture sits 10 px in and 11 px down.
        self.assertEqual([row[40:88] for row in rows[11:21]], alone)


class Synth(unittest.TestCase):
    def test_silence_encodes_as_silence(self):
        self.assertEqual(synth.samples_of(synth.encode([0.0] * 64)), [0] * 64)
        with self.assertRaises(ValueError):
            synth.encode([])

    def test_a_tone_peaks_at_the_peak(self):
        samples = synth.samples_of(synth.encode([0.0, 0.5, -1.0, 0.25]))
        self.assertEqual(samples, [0, round(0.5 * synth.PEAK * 32767), -round(synth.PEAK * 32767),
                                   round(0.25 * synth.PEAK * 32767)])

    def test_a_seam_past_the_largest_inner_step_is_refused(self):
        data = synth.encode([0.0, 0.1, 0.2, 0.3, 0.4, 1.0])
        self.assertIn('seam jump', synth.seam_problem('loop', data, {'loop': 6}))
        smooth = synth.encode([0.0, 0.5, 1.0, 0.5])
        self.assertIsNone(synth.seam_problem('loop', smooth, {'loop': 4}))


if __name__ == '__main__':
    unittest.main()
