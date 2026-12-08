"""The toolkit's tests, on the standard library alone; images compare by
their pixels and sounds by their samples, never by compressed bytes, since
deflate's differ between zlib builds.

    python3 -B -m unittest discover -s tools -p 'test_*.py'
"""
import hashlib
import json
import math
import pathlib
import sys
import tempfile
import unittest
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit import colour, noise, png, rig, shapes, sheet, synth, trace  # noqa: E402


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

    def test_colours_as_text(self):
        self.assertEqual(colour.text((255, 136, 0)), '#ff8800')
        self.assertEqual(colour.text((255, 136, 0, 128)), '#ff880080')
        self.assertEqual(colour.text('#FF8800FF'), '#ff8800')
        for value in ((256, 0, 0), (1, 2), (True, 0, 0), '#ff88'):
            with self.subTest(value=value), self.assertRaises(ValueError):
                colour.text(value)

    def test_a_ramp_step(self):
        ramp = [(10, 10, 10), (20, 20, 20), (30, 30, 30)]
        self.assertEqual([colour.from_ramp(ramp, level) for level in (-1, 0.4, 1.4, 9)],
                         [(10, 10, 10, 255), (10, 10, 10, 255), (20, 20, 20, 255), (30, 30, 30, 255)])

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


class Noise(unittest.TestCase):
    def test_tiled_fbm_wraps_at_its_period(self):
        for u, v in ((0.0, 0.0), (3.3, 17.9), (31.5, 8.25)):
            with self.subTest(u=u, v=v):
                here = noise.tiled_fbm(u, v, 5, 8, 32)
                self.assertAlmostEqual(here, noise.tiled_fbm(u + 32, v, 5, 8, 32), places=12)
                self.assertAlmostEqual(here, noise.tiled_fbm(u, v + 32, 5, 8, 32), places=12)
                self.assertAlmostEqual(noise.tiled_fbm(u, v, 5, 8, 32, wrap_v=False),
                                       noise.tiled_fbm(u + 32, v, 5, 8, 32, wrap_v=False), places=12)
        self.assertNotAlmostEqual(noise.tiled_fbm(3.3, 17.9, 5, 8, 32, wrap_v=False),
                                  noise.tiled_fbm(3.3, 49.9, 5, 8, 32, wrap_v=False))

    def test_rand_is_the_same_every_run(self):
        self.assertEqual(noise.hash32(1, 2, 3), noise.hash32(1, 2, 3))
        self.assertNotEqual(noise.hash32(1, 2, 3), noise.hash32(1, 2, 4))
        self.assertTrue(0 <= noise.rand(7, 9) < 1)

    def test_a_crack_stays_in_its_bounds(self):
        points = noise.crack(11, (16.0, 16.0), 0.5, 12, 4.0, (2, 2, 30, 30))
        self.assertEqual(len(points), 13)
        self.assertTrue(all(2 <= u <= 30 and 2 <= v <= 30 for u, v in points))
        self.assertEqual(noise.polyline_distance((6.0, 2.0), [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]), 2.0)


class Trace(unittest.TestCase):
    def test_the_iso_view_is_the_fixtures(self):
        view = trace.View.iso()
        ground = 1.5 ** 0.5
        self.assertEqual(view.right, (0.5 ** 0.5, -(0.5 ** 0.5), 0.0))
        self.assertEqual(view.down, (0.125 ** 0.5, 0.125 ** 0.5, -(0.75 ** 0.5)))
        self.assertEqual(view.toward, (ground / 2, ground / 2, 0.5))
        self.assertEqual(view.ground, ground)
        self.assertEqual(view.light, trace.unit((-0.6, -0.6, 0.55)))
        self.assertEqual(view.light_model, trace.unit(tuple(
            view.light[0] * r + view.light[1] * d + view.light[2] * t
            for r, d, t in zip(view.right, view.down, view.toward))))
        # A ray crosses the ground under its pixel's centre, from 400 back.
        origin, direction = view.ray(10, 4, (10.5, 4.5))
        self.assertEqual(origin, tuple(400 * c for c in view.toward))
        self.assertEqual(direction, tuple(-c for c in view.toward))
        self.assertEqual(view.project((0.0, 0.0, 5.0)), (0.0, -5.0))
        self.assertEqual(trace.View.iso((0.0, 0.0, 2.0)).light, (0.0, 0.0, 1.0))

    def test_a_spheres_centre_bakes_to_flat(self):
        view = trace.View.iso()
        hits = trace.trace(17, 17, (8.5, 8.5), [trace.sphere('stone', (0.0, 0.0, 0.0), 4.0)], view)
        s, normal, material, shadowed = hits[8 * 17 + 8]
        self.assertEqual((material, shadowed), ('stone', False))
        # Toward the viewer, to rounding (its y is about -2e-15, which
        # `normal_bytes` alone would take to 127).
        seen = view.to_view(normal)
        self.assertEqual(trace.normal_bytes(*(round(c, 9) for c in seen)), trace.FLAT)
        self.assertIsNone(hits[0])

    def test_facings_turn_by_45_degrees(self):
        view = trace.View.iso()
        self.assertEqual(list(trace.FACINGS), ['e', 'se', 's', 'sw', 'w', 'nw', 'n', 'ne'])
        turns = []
        for facing in trace.FACINGS:
            right, forward = trace.facing_axes(facing)
            x, y = view.project(forward)
            turns.append(math.degrees(math.atan2(y, x)))
            self.assertAlmostEqual(trace.dot(right, forward), 0.0, places=12)
        steps = [(b - a) % 360 for a, b in zip(turns, turns[1:] + turns[:1])]
        for step in steps:
            self.assertAlmostEqual(step, 45.0, places=9)

    def test_a_frame_shades_from_its_ramp_and_outlines(self):
        view = trace.View.iso()
        hits = trace.trace(17, 17, (8.5, 8.5), [trace.sphere('stone', (0.0, 0.0, 0.0), 4.0)], view)
        ramp = [(10, 10, 10), (20, 20, 20), (30, 30, 30), (40, 40, 40)]
        colours, normals = trace.shade_frame(hits, 17, 17, view, {'stone': ramp}, (1, 2, 3, 255))
        middle = colours[8 * 17 + 8]
        light = max(0.0, min(1.0, 0.22 + 0.85 * trace.dot(view.to_view(hits[8 * 17 + 8][1]), view.light)))
        self.assertEqual(middle, ramp[min(3, int(light * 4))] + (255,))
        inside = {i for i, hit in enumerate(hits) if hit is not None}
        ring = {i for i, colour in enumerate(colours) if colour == (1, 2, 3, 255)}
        self.assertTrue(ring and not ring & inside)
        self.assertEqual(colours[0], trace.CLEAR)
        self.assertEqual(normals[0], trace.FLAT)


class Rig(unittest.TestCase):
    def test_a_knee_keeps_its_bones_lengths(self):
        hip, ankle = (0.0, 0.0, 20.0), (0.0, 3.0, 2.0)
        knee = rig.knee(hip, ankle, (0.0, 1.0, 0.0), (10.3, 9.6))
        self.assertAlmostEqual(math.dist(hip, knee), 10.3, places=9)
        self.assertAlmostEqual(math.dist(knee, ankle), 9.6, places=9)
        self.assertGreater(knee[1], 0.0)


class Sheet(unittest.TestCase):
    def test_frames_side_by_side(self):
        red, blue = [(255, 0, 0, 255)] * 4, [(0, 0, 255, 255)] * 4
        self.assertEqual(sheet.sheet([red, blue], (2, 2)), (4, 2, red[:2] + blue[:2] + red[2:] + blue[2:]))
        width, height, pixels = sheet.sheet([red, blue, red], (2, 2), columns=2)
        self.assertEqual((width, height), (4, 4))
        self.assertEqual(pixels[8:], red[:2] + [sheet.CLEAR] * 2 + red[2:] + [sheet.CLEAR] * 2)
        with self.assertRaises(ValueError):
            sheet.sheet([red, blue[:3]], (2, 2))

    def test_a_clip_file(self):
        self.assertEqual(json.loads(sheet.clip('iso_walker', 2, 400)), {
            'looping': True,
            'frames': [{'sprite': 'iso_walker_0', 'duration_ms': 400}, {'sprite': 'iso_walker_1', 'duration_ms': 400}]})
        self.assertEqual(json.loads(sheet.clip('door', 2, [80, 120], looping=False))['frames'][1],
                         {'sprite': 'door_1', 'duration_ms': 120})
        with self.assertRaises(ValueError):
            sheet.clip('door', 3, [80, 120])

    def test_a_fragment_of_derived_entries(self):
        entry = sheet.derived({'path': 'sprites/crate.png', 'filter': 'nearest'}, normal='bevel',
                              emissive=[(255, 136, 0), '#ffcc0080'])
        self.assertEqual(entry, {'path': 'sprites/crate.png', 'filter': 'nearest',
                                 'normal_map': {'derive': 'bevel'},
                                 'emissive_mask': {'colors': ['#ff8800', '#ffcc0080']}})
        self.assertEqual(sheet.derived({}, normal={'derive': 'relief', 'scale': 1.4})['normal_map'],
                         {'derive': 'relief', 'scale': 1.4})
        for one in ('#ff8800', (255, 136, 0)):
            self.assertEqual(sheet.derived({}, emissive=one)['emissive_mask'], {'colors': ['#ff8800']})
        for normal, emissive in (('emboss', None), (None, []), (None, ['#ff']), ({'edge': 1}, None)):
            with self.subTest(normal=normal, emissive=emissive), self.assertRaises(ValueError):
                sheet.derived({}, normal=normal, emissive=emissive)
        with tempfile.TemporaryDirectory() as folder:
            path = sheet.fragment(folder, {'sprites': {'crate': entry}})
            self.assertEqual(path, pathlib.Path(folder) / 'assets' / 'manifest.json')
            self.assertEqual(json.loads(path.read_text()), {'sprites': {'crate': entry}})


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
