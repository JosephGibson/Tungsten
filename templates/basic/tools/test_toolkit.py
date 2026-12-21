"""The toolkit's tests, on the standard library alone but for `sdf`'s and
`ink`'s, which need numpy and skip without it; images compare by their
pixels and sounds by their samples, never by compressed bytes, since
deflate's differ between zlib builds.

    python3 -B -m unittest discover -s tools -p 'test_*.py'
"""
import hashlib
import json
import math
import pathlib
import re
import sys
import tempfile
import unittest
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit import canvas, colour, noise, png, rig, shapes, sheet, synth, trace  # noqa: E402

try:
    import numpy as np
except ImportError:
    np = None
if np is not None:
    from toolkit import ink, sdf  # noqa: E402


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

    def test_dither_wins_at_its_bayer_thresholds(self):
        self.assertEqual(sorted(v for row in colour.BAYER for v in row), list(range(16)))
        # At k sixteenths, k of the 16 cells win.
        for k in range(17):
            with self.subTest(k=k):
                self.assertEqual(sum(colour.dither(x, y, k / 16) for x in range(4) for y in range(4)), k)
        for y in range(4):
            for x in range(4):
                threshold = (colour.BAYER[y][x] + 0.5) / 16
                self.assertFalse(colour.dither(x, y, threshold))
                self.assertTrue(colour.dither(x + 4, y + 8, threshold + 1e-9))

    def test_a_ramp_through_symbols(self):
        self.assertEqual([colour.ramp(v, 'abc') for v in (-0.5, 0.0, 0.34, 0.99, 1.0, 1.5)], list('aabccc'))
        # Halfway, spread a whole step, half the cells take the light symbol.
        self.assertEqual(sum(colour.ramp(0.5, 'ab', x, y, 1.0) == 'b' for x in range(4) for y in range(4)), 8)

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

    def test_unit_and_fbm_are_the_same_every_run(self):
        # Pinned from another run: a SHA-256 of the keys, never Python's
        # salted `hash`.
        self.assertEqual(noise.unit('lattice', 7, 0, 3, 4), 0.6891245042771489)
        self.assertNotEqual(noise.unit('e01', 3), noise.unit('e01', 4))
        self.assertEqual(noise.fbm(1.5, 2.25, 7), 0.5045382231680484)
        self.assertTrue(all(0 <= noise.fbm(x / 7, y / 5, 3) < 1 for x in range(20) for y in range(20)))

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


    def test_two_bones_keep_their_lengths(self):
        joint, end = rig.two_bone((0.0, 0.0), (3.0, 4.0), 4.0, 3.0, 1.0)
        self.assertAlmostEqual(math.dist((0.0, 0.0), joint), 4.0, places=9)
        self.assertAlmostEqual(math.dist(joint, end), 3.0, places=9)
        self.assertAlmostEqual(math.dist(end, (3.0, 4.0)), 0.0, places=9)
        # Out of reach, the limb straightens toward its target; too near its
        # root, the end stops where the bones fold.
        joint, end = rig.two_bone((0.0, 0.0), (0.0, 20.0), 4.0, 3.0, 1.0)
        self.assertAlmostEqual(end[1], 7.0, places=2)
        joint, end = rig.two_bone((0.0, 0.0), (0.0, 0.5), 4.0, 3.0, 1.0)
        self.assertAlmostEqual(math.dist((0.0, 0.0), joint), 4.0, places=9)
        self.assertAlmostEqual(math.dist(joint, end), 3.0, places=9)
        self.assertAlmostEqual(end[1], 1.0, places=2)

    def test_a_strand_is_as_wide_as_its_widths(self):
        self.assertEqual(rig.strand([(0.0, 0.0), (0.0, 10.0)], [4.0, 2.0]),
                         [(-2.0, 0.0), (-1.0, 10.0), (1.0, 10.0), (2.0, 0.0)])

    def test_a_figure_stands_on_the_statues_canon(self):
        # Example 01's statue (`scenery.py`): a head 15 px, her crown at
        # (61, 13); a joint is within a pixel of hers on each axis.
        def near(joint, landmark):
            return max(abs(joint[0] - landmark[0]), abs(joint[1] - landmark[1])) <= 1.0

        rest = rig.human(15, at=(61, 13))
        for name, landmark in (('shoulder_r', (48, 41)), ('shoulder_l', (74, 39)), ('elbow_r', (43, 60))):
            with self.subTest(name=name):
                self.assertTrue(near(rest[name], landmark), rest[name])
        self.assertEqual(rest['sole_l'][1], 13 + 7.5 * 15)
        # Her free leg slants out to its foot: at rest only its knee's
        # height is hers; posed with its ankle over that foot, all of it,
        # the leg's bones keeping their lengths and the other leg still.
        self.assertLessEqual(abs(rest['knee_l'][1] - 98), 1.0)
        posed = rig.human(15, at=(61, 13), pose={'ankle_l': (77, 122)})
        self.assertTrue(near(posed['knee_l'], (73, 98)), posed['knee_l'])
        self.assertAlmostEqual(math.dist(posed['hip_l'], posed['knee_l']),
                               math.dist(rest['hip_l'], rest['knee_l']), places=9)
        self.assertEqual(posed['knee_r'], rest['knee_r'])
        self.assertAlmostEqual(math.dist(posed['sole_l'], posed['ankle_l']),
                               math.dist(rest['sole_l'], rest['ankle_l']), places=9)
        with self.assertRaises(ValueError):
            rig.human(15, pose={'hand_l': (0, 0)})


class Canvas(unittest.TestCase):
    def test_a_part_shades_by_its_edges(self):
        square = {(x, y) for x in range(3) for y in range(3)}
        shaded = canvas.shade(square, 'b', light='l', shadow='s', back='k', rim='r')
        self.assertEqual([''.join(shaded[(x, y)] for x in range(3)) for y in range(3)], ['lll', 'kbr', 'ksr'])

    def test_a_dome_is_lit_top_left(self):
        disc = {(x, y) for x in range(13) for y in range(13) if (x - 6) ** 2 + (y - 6) ** 2 <= 36}
        graded = canvas.grade(disc, '0123')
        self.assertEqual(set(graded), disc)
        self.assertEqual((graded[(3, 3)], graded[(9, 9)]), ('3', '0'))
        self.assertEqual(canvas.grade(set(), '0123'), {})

    def test_parts_compose_back_to_front_with_rims(self):
        back = {(x, 0): 'a' for x in range(4)}
        front = {(1, 1): 'b', (2, 1): 'b'}
        self.assertEqual(canvas.compose([(back, None), (front, 'o')]),
                         {(0, 0): 'a', (1, 0): 'o', (2, 0): 'o', (3, 0): 'a', (1, 1): 'b', (2, 1): 'b'})

    def test_no_lone_pixels_and_an_outline_inside_the_size(self):
        drawn = canvas.despeckle({(1, 0): 'a', (2, 0): 'a', (5, 5): 'b'})
        self.assertEqual(drawn, {(1, 0): 'a', (2, 0): 'a'})
        canvas.outline(drawn, 'o', size=(4, 2))
        self.assertEqual(drawn, {(1, 0): 'a', (2, 0): 'a', (0, 0): 'o', (3, 0): 'o', (1, 1): 'o', (2, 1): 'o'})

    def test_symbols_turn_into_pixels(self):
        palette = {'a': (1, 2, 3, 255), 'b': (4, 5, 6, 128)}
        width, height, rows = canvas.to_rgba({(0, 0): 'a', (1, 1): 'b', (5, 5): 'a'}, palette, size=(2, 2))
        self.assertEqual((width, height), (2, 2))
        self.assertEqual(rows, [bytes((1, 2, 3, 255, 0, 0, 0, 0)), bytes((0, 0, 0, 0, 4, 5, 6, 128))])
        palette['.'] = (9, 9, 9, 255)
        self.assertEqual(canvas.to_rgba({}, palette, size=(1, 1))[2], [bytes((9, 9, 9, 255))])
        with self.assertRaises(ValueError):
            canvas.to_rgba({(0, 0): 'c'}, {'c': (1, 2, 3)}, size=(1, 1))

    def test_points_and_steps(self):
        self.assertEqual(canvas.add((1, 2), (3, 4), 0.5), (2.5, 4.0))
        self.assertEqual(canvas.point((2.6, 3.4)), (3, 3))
        self.assertEqual([canvas.smoothstep(u) for u in (-1, 0.5, 2)], [0.0, 0.5, 1.0])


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


SOOT = ('#0d0d0f', '#19181c', '#28272c', '#3a383e', '#4f4c52', '#68646a', '#858083', '#a39e9f')
BRASS = ('#1f1a0e', '#3d3116', '#665021', '#8f7230', '#b89848', '#d9c070')
GAZE = ('#16263a', '#2e4e70', '#5f8fb8', '#a4cde6', '#e4f4ff')
INK = '#0d0d0f'
# What the determinism rule keeps off arrays in `sdf` and `ink`: numpy's
# transcendentals, reductions, matrix products and float32, `@` and `**`.
UNRULY = re.compile(
    r'\bnp\.(?:sin|cos|tan|arcsin|arccos|arctan2?|sinh|cosh|tanh|exp2?|expm1|log(?:2|10|1p)?|power'
    r'|float_power|hypot|sum|nansum|cumsum|prod|mean|average|std|var|dot|vdot|inner|outer|matmul'
    r'|einsum|tensordot|linalg)\b|\.(?:sum|cumsum|prod|mean|std|var|dot)\(|float32|\s@\s|[\w)\]]\s*\*\*')


def block(z=8.0, half=6.0):
    """A block of `half` ground px each way and `z` px tall, standing on the
    ground's origin."""
    g = sdf.GROUND
    return sdf.box(sdf.ground(0, 0, z / 2), (half * g, half * g, z / 2))


def lamp():
    """A small lamp on a plinth: five parts, two blended, three materials."""
    g = sdf.GROUND
    return (sdf.Model()
            .add('plinth', sdf.box(sdf.ground(0, 0, 3), (3 * g, 3 * g, 3), round_=0.5), 'stone')
            .add('post', sdf.capsule(sdf.ground(0, 0, 4), sdf.ground(0, 0, 12), 1.5), 'brass', group='lamp', blend=1.0)
            .add('collar', sdf.torus(sdf.ground(0, 0, 11), (0, 0, 1), 2.0, 0.6), 'brass', group='lamp', blend=1.0)
            .add('glass', sdf.ellipsoid(sdf.ground(0, 0, 14), (2.2, 2.2, 3.0)), 'glass')
            .add('cap', sdf.cut(sdf.cone(sdf.ground(0, 0, 16), sdf.ground(0, 0, 19), 2.6, 0.6), (0, 0, -1), -16.5),
                 'brass'))


def lone_texels(image, hit):
    """The hit texels whose colour none of their three or more hit
    neighbours shares."""
    found = 0
    height, width = hit.shape
    for y in range(height):
        for x in range(width):
            if not hit[y, x]:
                continue
            near = [(y + dy, x + dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1)
                    if (dy or dx) and 0 <= y + dy < height and 0 <= x + dx < width and hit[y + dy, x + dx]]
            if len(near) >= 3 and not any((image[at] == image[y, x]).all() for at in near):
                found += 1
    return found


class Determinism(unittest.TestCase):
    def test_the_tracer_and_ink_keep_to_the_rule(self):
        for name in ('sdf.py', 'ink.py'):
            source = (pathlib.Path(__file__).resolve().parent / 'toolkit' / name).read_text(encoding='utf-8')
            self.assertEqual(UNRULY.findall(source), [], name)
        self.assertTrue(UNRULY.search('np.sum(a)') and UNRULY.search('a.mean()') and UNRULY.search('x ** 2'))
        self.assertFalse(UNRULY.search('def f(**fields): np.sqrt(np.minimum(a, b))'))


@unittest.skipIf(np is None, 'sdf and ink need numpy')
class Sdf(unittest.TestCase):
    def test_its_view_is_the_iso_views(self):
        view = trace.View.iso()
        self.assertEqual((sdf.RIGHT, sdf.DOWN, sdf.TOWARD, sdf.GROUND), (view.right, view.down, view.toward, view.ground))
        self.assertEqual(sdf.unit(sdf.LIGHT), view.light)

    def test_a_spheres_centre_texel_faces_the_viewer_at_its_depth(self):
        # Its centre under texel (24, 24)'s centre, 4 px over the ground.
        model = sdf.Model().add('ball', sdf.sphere((0.0, 0.0, 4.0), 3.0), 'stone')
        frame = sdf.trace(model, (16, 16), (24.5 / 3, 24.5 / 3 + 4.0), 3)
        self.assertEqual((frame.width, frame.height, frame.part[24, 24], frame.part[0, 0]), (48, 48, 0, -1))
        # 300 back along the ray, which meets the ground 8 units past the
        # centre, less the radius, short by under the march's 0.02.
        self.assertLess(abs(frame.depth[24, 24] - (300.0 - 8.0 - 3.0)), 0.02)
        seen = frame.view_normal()[24, 24]
        for got, want in zip(seen, (0.0, 0.0, 1.0)):
            self.assertAlmostEqual(float(got), want, places=4)

    def test_draw_all_keeps_its_jobs_order(self):
        jobs = [-3, 1, -4, 1, -5]
        self.assertEqual(sdf.draw_all(abs, jobs, workers=8), [3, 1, 4, 1, 5])
        self.assertEqual(sdf.draw_all(abs, jobs, workers=1), [3, 1, 4, 1, 5])

    def test_a_blended_groups_texel_takes_the_part_nearest_it(self):
        # At the origin a and b are 0.5 away and c 0.4: a and b's blend,
        # 0.25, is under all three, so measured against it c would lose.
        model = sdf.Model()
        for name, centre in (('a', (-1.5, 0.0, 0.0)), ('b', (1.5, 0.0, 0.0)), ('c', (0.0, 1.4, 0.0))):
            model.add(name, sdf.sphere(centre, 1.0), 'stone', group='one', blend=1.0)
        best, which = model.distance(np.zeros((1, 3)), nearest=True)
        self.assertAlmostEqual(float(best[0]), 0.069375, places=9)
        self.assertEqual(int(which[0]), 2)

    def test_ends_that_meet_make_a_sphere_or_a_refusal(self):
        p = np.array([[0.0, 0.0, 0.0], [3.0, 0.0, 4.0]])
        for distance in (sdf.capsule((0, 0, 0), (0, 0, 0), 2.0), sdf.cone((0, 0, 0), (0, 0, 0), 1.0, 2.0)):
            self.assertEqual(distance(p).tolist(), [-2.0, 3.0])
        with self.assertRaisesRegex(ValueError, 'two ends are one point'):
            sdf.cylinder((1, 2, 3), (1, 2, 3), 1.0)

    def test_axes_along_up_still_make_a_frame(self):
        for forward, up in (((0, 0, 1), (0, 0, 1)), ((0, 0, -2), (0, 0, 1)), ((1, 0, 0), (1, 0, 0))):
            rows = sdf.axes(forward, up)
            self.assertEqual(rows[0], sdf.unit(forward))
            for i in range(3):
                for j in range(3):
                    dot = sum(rows[i][k] * rows[j][k] for k in range(3))
                    self.assertAlmostEqual(dot, 1.0 if i == j else 0.0, places=12)
        self.assertEqual(sdf.axes((0, 0, 1))[2], (1.0, 0.0, 0.0))


@unittest.skipIf(np is None, 'sdf and ink need numpy')
class Ink(unittest.TestCase):
    def test_a_blocks_ink_is_a_texel_on_its_lit_side_and_two_on_its_shadow_side(self):
        frame = sdf.trace(sdf.Model().add('block', block(16.0), 'stone'), (32, 40), (16, 30), 3)
        image, _, _ = ink.ink(frame, {'stone': ink.Material(SOOT, 2, 6)}, INK)
        self.assertTrue(ink.clear_border(image))
        # Row 66 crosses the block's left face, lit, and its right, in shade.
        row = frame.hit[66]
        first, last = row.argmax(), len(row) - 1 - row[::-1].argmax()
        inked = [tuple(image[66, x]) == colour.rgba(INK) for x in range(len(row))]
        self.assertEqual(inked[first - 2:first], [False, True])
        self.assertEqual(inked[last + 1:last + 4], [True, True, False])

    def test_ink_where_a_part_stands_in_front_and_the_crease_along_a_fold(self):
        g = sdf.GROUND
        two = (sdf.Model().add('block', block(16.0), 'stone')
               .add('ball', sdf.sphere(sdf.ground(5, 5, 6), 4.0), 'brass'))
        frame = sdf.trace(two, (32, 40), (16, 30), 3)
        materials = {'stone': ink.Material(SOOT, 2, 6), 'brass': ink.Material(BRASS, 1, 5)}
        image, _, _ = ink.ink(frame, materials, INK)
        inked = frame.hit & (image == np.array(colour.rgba(INK), np.uint8)).all(-1)
        # The block, behind the ball, takes the ink at their edge.
        self.assertGreater(int(np.count_nonzero(inked)), 0)
        self.assertEqual(set(frame.part[inked].tolist()), {0})
        # One part folding in front of itself: a block with a taller one at
        # its front corner takes its crease, a step under its darkest, behind.
        step = (lambda p: np.minimum(block(8.0, 8.0)(p),
                                     sdf.box(sdf.ground(4, 4, 10), (4 * g, 4 * g, 10))(p)))
        frame = sdf.trace(sdf.Model().add('step', step, 'stone'), (40, 48), (20, 36), 3)
        image, _, _ = ink.ink(frame, {'stone': ink.Material(SOOT, 3, 6)}, INK)
        creased = frame.hit & (image == np.array(colour.rgba(SOOT[2]), np.uint8)).all(-1)
        self.assertGreater(int(np.count_nonzero(creased)), 0)

    def test_no_lone_texel_is_left(self):
        frame = sdf.trace(sdf.Model().add('block', block(16.0, 8.0), 'stone'), (40, 44), (20, 34), 3)
        grainy = {'stone': ink.Material(SOOT, 1, 7, grain=0.4, scale=2.0)}
        image, _, _ = ink.ink(frame, grainy, INK)
        self.assertEqual(lone_texels(image, frame.hit), 0)
        # The grain leaves lone texels the rule takes.
        flatten, ink._flatten = ink._flatten, lambda step, *_: step
        try:
            speckled, _, _ = ink.ink(frame, grainy, INK)
        finally:
            ink._flatten = flatten
        self.assertGreater(lone_texels(speckled, frame.hit), 0)

    def test_a_tile_dithers_between_two_steps_its_joints_a_step_darker_and_takes_no_ink(self):
        g = sdf.GROUND
        slab = sdf.Model().add('slab', sdf.box(sdf.ground(0, 0, -2), (16 * g, 16 * g, 2)), 'stone')
        frame = sdf.trace(slab, (64, 40), (32, 20), 3)
        top = frame.hit & (frame.view_normal()[..., 1] < -0.8)
        level = float(ink.lit(frame)[top][0])
        # Its top, evenly lit, half way between steps 1 and 2.
        stone = {'stone': ink.Material(SOOT, 0, 4, bias=0.375 - level)}
        joints = np.zeros(frame.hit.shape, bool)
        joints[:, ::12] = True
        rows, columns = np.nonzero(top)
        want = np.where(ink.THRESHOLDS[rows % 4, columns % 4] < 0, 1, 2)
        levels = [colour.rgba(c) for c in SOOT]
        for marked in (None, joints):
            image, _, _ = ink.ink(frame, stone, INK, tile=True, joints=marked)
            got = [levels.index(tuple(pixel)) for pixel in image[rows, columns].tolist()]
            darker = 0 if marked is None else marked[rows, columns]
            self.assertEqual(got, (want - darker).tolist())
            self.assertFalse(((image[..., 3] > 0) & ~frame.hit).any())

    def test_a_glow_keeps_its_colours_and_the_map_comes_beside_the_image(self):
        frame = sdf.trace(lamp(), (16, 27), (8, 22), 3)
        materials = {'stone': ink.Material(SOOT, 1, 6), 'brass': ink.Material(BRASS, 1, 5),
                     'glass': ink.Material(GAZE, 2, 4, glow=True)}
        image, normal, glow = ink.ink(frame, materials, INK)
        glass = frame.part == frame.names.index('glass')
        self.assertTrue(glow.any() and (glow == glass).all())
        held = {colour.rgba(c) for c in GAZE[2:5]}
        self.assertTrue({tuple(pixel) for pixel in image[glow].tolist()} <= held)
        self.assertEqual(tuple(normal[0, 0]), trace.FLAT)
        with tempfile.TemporaryDirectory() as folder:
            paths = ink.write(pathlib.Path(folder) / 'lamp.png', image, normal)
            self.assertEqual([path.name for path in paths], ['lamp.png', 'lamp_n.png'])
            self.assertEqual(png.decode(paths[1].read_bytes()),
                             (48, 81, [bytes(normal[y]) for y in range(81)]))
            self.assertEqual(png.decode(paths[0].read_bytes())[2][40], bytes(image[40]))
        with self.assertRaises(ValueError):
            ink.Material(SOOT, 3, 8)

    def test_a_small_lamp_draws_the_same_bits_everywhere(self):
        # A numpy or a machine that draws another bit fails here first.
        frame = sdf.trace(lamp(), (16, 27), (8, 22), 3)
        image, normal, _ = ink.ink(frame, {
            'stone': ink.Material(SOOT, 1, 6, grain=0.2, scale=1.5),
            'brass': ink.Material(BRASS, 1, 5, gloss=0.6, grain=0.1),
            'glass': ink.Material(GAZE, 2, 4, glow=True),
        }, INK)
        self.assertTrue(ink.clear_border(image))
        self.assertEqual(hashlib.sha256(image.tobytes() + normal.tobytes()).hexdigest(), DIGEST)


DIGEST = '99cc4c9c3c71bc5cccd5508b43b2dddf7f15ed2e5cf6fbbcafae480fa8935351'


if __name__ == '__main__':
    unittest.main()
