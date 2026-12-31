"""The toolkit's tests, on the standard library alone but for `vec`'s,
`sdf`'s, `ink`'s and `flat`'s, which need numpy and skip without it; images
compare by their pixels and sounds by their samples, never by compressed
bytes, since deflate's differ between zlib builds.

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
    from toolkit import flat, ink, sdf, vec  # noqa: E402
NUMPY = 'vec, sdf, ink and flat need numpy'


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

    def test_a_clip_of_sprites_by_name(self):
        self.assertEqual(json.loads(sheet.clip_of(['lamp', 'lamp_hurt_1'], [80, 120], looping=False)), {
            'looping': False,
            'frames': [{'sprite': 'lamp', 'duration_ms': 80}, {'sprite': 'lamp_hurt_1', 'duration_ms': 120}]})
        self.assertEqual(sheet.clip_of(['walk_0', 'walk_1'], 90), sheet.clip('walk', 2, 90))
        with self.assertRaises(ValueError):
            sheet.clip_of(['lamp'], [80, 120])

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
# What the determinism rule keeps off arrays in `vec`, `sdf`, `ink` and
# `flat`: numpy's transcendentals, matrix products and float32, `@` and `**`,
# and its reductions but `min`, `max`, `any` and `all`, which round nothing.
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
    def test_the_numpy_modules_keep_to_the_rule(self):
        for name in ('vec.py', 'sdf.py', 'ink.py', 'flat.py'):
            source = (pathlib.Path(__file__).resolve().parent / 'toolkit' / name).read_text(encoding='utf-8')
            self.assertEqual(UNRULY.findall(source), [], name)
        self.assertTrue(UNRULY.search('np.sum(a)') and UNRULY.search('a.mean()') and UNRULY.search('x ** 2'))
        self.assertFalse(UNRULY.search('def f(**fields): np.sqrt(np.minimum(a, b))'))
        self.assertFalse(UNRULY.search('a.min(), a.max(), np.any(a), a.all()'))


@unittest.skipIf(np is None, NUMPY)
class Vec(unittest.TestCase):
    def test_sums_of_vectors(self):
        a, b = (1.0, 2.0, 3.0), (4.0, -6.0, 8.0)
        self.assertEqual((vec.plus(a, b), vec.minus(a, b)), ((5.0, -4.0, 11.0), (-3.0, 8.0, -5.0)))
        self.assertEqual((vec.times(a, -2.0), vec.mix(a, b, 0.25)), ((-2.0, -4.0, -6.0), (1.75, 0.0, 4.25)))
        self.assertEqual((vec.inner(a, b), vec.cross(a, b)), (16.0, (34.0, 4.0, -14.0)))
        self.assertEqual((vec.size((2.0, 3.0, 6.0)), vec.unit((0.0, -3.0, 4.0))), (7.0, (0.0, -0.6, 0.8)))
        # A part may be an array, a number a texel.
        x = np.array([1.0, 2.0])
        self.assertEqual(vec.inner((x, 0.0, 1.0), (2.0, 5.0, 3.0)).tolist(), [5.0, 7.0])
        halfway = vec.mix((x, x, x), (3.0, 3.0, 3.0), 0.5)
        self.assertEqual([part.tolist() for part in halfway], [[2.0, 2.5]] * 3)

    def test_angles_and_powers_are_maths_within_their_bounds(self):
        x = np.arange(-500, 501) / 25.0  # past three turns each way
        self.assertLess(max(abs(got - math.sin(at)) for got, at in zip(vec.wave(x).tolist(), x.tolist())), 1e-9)
        ahead, across = (side.astype(np.float64) for side in np.mgrid[-12:13, -12:13])
        angle = vec.bearing(across, ahead)
        c, s, reach = vec.heading(across, ahead)
        for at in np.ndindex(angle.shape):
            right, on = float(across[at]), float(ahead[at])
            if right == on == 0.0:
                continue
            want = math.atan2(right, on)
            self.assertLess(abs(float(angle[at]) - want), 1e-7, (right, on))
            for got, exact in ((c, math.cos(want)), (s, math.sin(want))):
                self.assertAlmostEqual(float(got[at]), exact, places=12)
            self.assertAlmostEqual(float(reach[at]), math.sqrt(right * right + on * on), places=12)
            for n in (0, 1, 2, 5):
                for got, exact in zip(vec.turns(c[at], s[at], n), (math.cos(n * want), math.sin(n * want))):
                    self.assertAlmostEqual(float(got), exact, places=12)
        t = np.array([0.0, 0.25, 1.0, 2.5])
        for sixteenths in (1, 7, 16, 24, 40):
            for got, at in zip(vec.power(t, sixteenths).tolist(), t.tolist()):
                self.assertAlmostEqual(got, at ** (sixteenths / 16), places=12)


@unittest.skipIf(np is None, NUMPY)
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

    def test_the_upright_solids_distances_by_hand(self):
        reach = math.sqrt(8.0)  # a face on the slant lies 4 from the axis
        solids = {
            # A foot 3 up at (1, 2): a face 4 from the axis, its top 13 up.
            'octagon': (sdf.octagon((1, 2, 3), 13, 4.0),
                        {(1, 2, 8): -4.0, (5, 2, 8): 0.0, (1 + reach, 2 + reach, 8): 0.0, (1, 2, 13): 0.0,
                         (8, 2, 17): 5.0}),
            # From 5 at the foot to 2 at the top, 4 higher: 3, 4, 5's slope.
            'frustum': (sdf.frustum((1, 2, 3), 7, 5.0, 2.0),
                        {(1, 2, 5): -2.0, (6, 2, 3): 0.0, (1, 4, 7): 0.0, (7, 2, 5): 2.0, (1, 2, 9): 2.0}),
            # A foot 3 each way and an apex 4 over it: the same slope.
            'spire': (sdf.spire((1, 2, 3), 7, 3.0),
                      {(1, 2, 4): -1.0, (4, 2, 3): 0.0, (1, 2, 7): 0.0, (1, 3.5, 5): 0.0, (9, 2, 3): 4.0,
                       (1, 2, 1): 2.0}),
            # 2 each way from its sill 2 up, straight to 6 and pointed at 9:
            # arcs of 3.25 about 1.25 past its middle.
            'lancet': (sdf.lancet((0, 0, 2), (1, 0, 0), 6, 9, 2.0),
                       {(0, 5, 4): -2.0, (0, -3, 2): 0.0, (2, 1, 5): 0.0, (0, 7, 9): 0.0, (1.75, 0, 7.25): 0.0,
                        (-1.75, 0, 7.25): 0.0, (4, 0, 4): 2.0}),
        }
        for name, (distance, places) in solids.items():
            got = distance(np.array(list(places), np.float64)).tolist()
            for at, one, want in zip(places, got, places.values()):
                self.assertAlmostEqual(one, want, places=12, msg=f'{name} at {at}')

    def test_a_hole_leaves_its_solid_round_it(self):
        window = sdf.lancet((0, 0, 2), (1, 0, 0), 6, 9, 2.0)
        wall = sdf.without(sdf.box((0, 0, 5), (5, 1, 5)), window)
        # In the window, in the wall beside it, and off both.
        self.assertEqual(wall(np.array([[0.0, 0.0, 4.0], [3.5, 0.0, 4.0], [0.0, 3.0, 9.5]])).tolist(), [2.0, -1.0, 2.0])

    def test_a_window_of_any_size_keeps_to_its_arcs(self):
        # `across` is a direction, whatever its length.
        at = np.array([[1.9, 0.0, 4.0], [0.0, 0.0, 8.0], [3.0, 1.0, 7.0]])
        straight, longer = (sdf.lancet((0, 0, 2), across, 6, 9, 2.0)(at).tolist() for across in ((1, 0, 0), (7, 0, 0)))
        self.assertEqual(straight, longer)
        # A small one, its arch half a circle of 0.4: no wider than its arcs
        # over the springing, and closed at its point.
        small = sdf.lancet((0, 0, 0), (1, 0, 0), 2, 2.4, 0.4)(np.array(
            [[0.39, 0.0, 1.9], [0.39, 0.0, 2.2], [0.0, 0.0, 2.39], [0.0, 0.0, 2.41]])) < 0.0
        self.assertEqual(small.tolist(), [True, False, True, False])
        with self.assertRaisesRegex(ValueError, 'closes 2.0 or more above its springing'):
            sdf.lancet((0, 0, 0), (1, 0, 0), 6, 7, 2.0)

    def test_studs_are_one_solid_in_a_bound_that_holds_them(self):
        places = [(0.0, 0.0, 6.0), (10.0, 0.0, 6.0), (5.0, 6.0, 6.0)]
        distance, (middle, reach) = sdf.studs(places, 1.0)
        points = np.array([[0.0, 0.0, 6.0], [10.0, 1.0, 6.0], [5.0, 0.0, 6.0]])
        self.assertEqual(distance(points).tolist(), [-1.0, 0.0, 4.0])
        self.assertEqual(middle, (5.0, 2.0, 6.0))
        for place in places:
            self.assertGreaterEqual(reach, vec.size(vec.minus(place, middle)) + 1.0)
        held, free = (sdf.trace(sdf.Model().add('studs', distance, 'brass', bound=bound), (32, 24), (16, 12), 3)
                      for bound in ((middle, reach), None))
        self.assertTrue(free.hit.any() and (held.hit == free.hit).all())
        # Added one by one: Python's own sum of these is 1.0 from 3.12.
        self.assertEqual(sdf.studs([(0.1, 0.0, 0.0)] * 10, 1.0)[1][0], (0.9999999999999999 / 10, 0.0, 0.0))

    def test_a_texel_and_the_ground_under_it_answer_each_other(self):
        size, anchor = (20, 18), (9.0, 12.5)
        x, y = sdf.ground_at(size, anchor, 3)
        self.assertEqual(x.shape, (54, 60))
        for at in ((0, 0), (7, 19), (53, 59)):
            column, row = sdf.texel(sdf.ground(float(x[at]), float(y[at])), anchor, 3)
            self.assertAlmostEqual(column, at[1] + 0.5, places=9)
            self.assertAlmostEqual(row, at[0] + 0.5, places=9)
        # A unit of rise is a px up; each traced point lies on its texel.
        self.assertEqual(sdf.texel((0.0, 0.0, 2.0), anchor, 3), (27.0, 31.5))
        frame = sdf.trace(sdf.Model().add('block', block(6.0, 3.0), 'stone'), size, anchor, 3)
        self.assertTrue(frame.hit.any() and all((g == want).all() for g, want in zip(frame.ground(), (x, y))))
        rows, columns = np.nonzero(frame.hit)
        for row, column, point in zip(rows.tolist(), columns.tolist(), frame.point[frame.hit].tolist()):
            got = sdf.texel(point, anchor, 3)
            self.assertLess(max(abs(got[0] - column - 0.5), abs(got[1] - row - 0.5)), 1e-6)

    def test_a_posed_parts_rest_is_where_it_was_made(self):
        # The ball 2 ground px along x: 2 px right and 1 down, 6 texels and 3.
        # The peg stands away from the light, so it shades neither ball.
        ball, by = sdf.sphere(sdf.ground(0, 0, 4), 3.0), sdf.point(sdf.ground(2, 0))
        peg = sdf.capsule(sdf.ground(6, -8, 1), sdf.ground(6, -8, 6), 1.0)
        still, moved = (sdf.trace(model, (32, 24), (14, 14), 3) for model in (
            sdf.Model().add('ball', ball, 'stone').add('peg', peg, 'brass'),
            sdf.Model().add('ball', lambda p: ball(p - by), 'stone', rest=lambda p: p - by).add('peg', peg, 'brass')))
        self.assertIs(still.rest, still.point)
        on, there = still.part == 0, moved.part == 0
        self.assertTrue(on.any() and (ink.beside(there, 3, 6, False) == on).all())
        rested, point = (ink.beside(a, 3, 6, 0.0)[on] for a in (moved.rest, moved.point))
        self.assertLess(float(np.abs(rested - still.point[on]).max()), 1e-9)
        self.assertGreater(float(np.abs(point - still.point[on]).max()), 2.0)
        # A part with no way back keeps its point, and the ball its grain.
        self.assertTrue((moved.rest[moved.part == 1] == moved.point[moved.part == 1]).all())
        materials = {'stone': ink.Material(SOOT, 1, 6, grain=0.5, scale=2.0), 'brass': ink.Material(BRASS, 1, 5)}
        was, now = (ink.places(frame, np.where(frame.part == 1, 'brass', 'stone'), materials)
                    for frame in (still, moved))
        self.assertLess(float(np.abs(ink.beside(now, 3, 6, 0.0)[on] - was[on]).max()), 1e-6)

    def test_an_outline_keeps_a_tile_to_its_texels(self):
        g = sdf.GROUND
        slab = sdf.Model().add('slab', sdf.box(sdf.ground(0, 0, -2), (16 * g, 16 * g, 2)), 'stone')
        x, y = sdf.ground_at((64, 40), (32, 20), 3)
        inside = (np.abs(x) < 8.0) & (np.abs(y) < 8.0)
        plain, tile = (sdf.trace(slab, (64, 40), (32, 20), 3, inside=outline) for outline in (None, inside))
        self.assertTrue((tile.hit == inside).all() and (plain.hit & ~inside).any())
        # Its top is the ground's plane: up there, and leaning in the view.
        up = tile.ground_normal()[inside] - np.array([0.0, 0.0, 1.0])
        self.assertLess(float(np.abs(up).max()), 1e-6)
        self.assertGreater(float(np.abs(tile.view_normal()[inside][:, 1]).min()), 0.8)
        # The ground's +x and +y run right and left, both down the picture.
        leaning = sdf.Frame(normal=np.array([[[0, 0, 1], [1, 0, 0], [0, 1, 0], [0, 0, 0]]], np.float64))
        long, short = 2.0 / math.sqrt(5.0), 1.0 / math.sqrt(5.0)
        for got, want in zip(leaning.ground_normal()[0].tolist(),
                             ((0, 0, 1), (long, short, 0), (-long, short, 0), (0, 0, 0))):
            for a, b in zip(got, want):
                self.assertAlmostEqual(a, b, places=12)

    def test_a_window_leaves_no_texel_of_its_parts_out(self):
        # A blended pair, a bare ball and a rod; the pair's blend swells past
        # both their bounds.
        model = sdf.Model()
        left, right = sdf.ground(-3, 1, 6), sdf.ground(1, -3, 6)
        for name, at in (('left', left), ('right', right)):
            model.add(name, sdf.sphere(at, 3.0), 'stone', group='pair', blend=4.0, bound=(at, 3.0))
        ball = sdf.ground(9, 2, 3)
        model.add('ball', sdf.sphere(ball, 2.5), 'brass', bound=(ball, 2.5))
        model.add('rod', sdf.capsule(sdf.ground(-9, -9, 1), sdf.ground(8, 8, 1), 0.8), 'brass')
        size, anchor = (40, 34), (19, 20)
        for side in (None, sdf.Side((1, 0, 0), (0, -1, 0.4), (0.0, 0.0, 4.0), 1.4)):
            whole = sdf.trace(model, size, anchor, 3, side=side)
            for names in (('left',), ('left', 'right'), ('ball',)):
                seen = sdf.window(model, names, size, anchor, 3, side)
                self.assertLess(np.count_nonzero(seen), seen.size / 2)
                on = np.isin(whole.part, [whole.names.index(name) for name in names])
                self.assertTrue(on.any())
                # Nor any of the four round them, along or across.
                for dy, dx in ((0, 0), (4, 0), (-4, 0), (0, 4), (0, -4)):
                    self.assertFalse((ink.beside(on, dy, dx, False) & ~seen).any(), (names, dy, dx))
                part = sdf.trace(model, size, anchor, 3, side=side, inside=seen)
                for name in ('hit', 'part', 'depth', 'normal', 'occlusion', 'shadow'):
                    self.assertTrue((getattr(part, name)[seen] == getattr(whole, name)[seen]).all(), name)
        # A part without a bound may be anywhere.
        self.assertTrue(sdf.window(model, ('ball', 'rod'), size, anchor, 3).all())
        with self.assertRaisesRegex(KeyError, 'no part .hat'):
            sdf.window(model, ('ball', 'hat'), size, anchor, 3)

    def test_a_side_by_the_iso_axes_traces_as_the_plain_view(self):
        side = sdf.Side(sdf.RIGHT, sdf.TOWARD)
        plain, seen = (sdf.trace(lamp(), (24, 32), (12, 24), side=one) for one in (None, side))
        self.assertTrue(plain.hit.any() and (seen.hit == plain.hit).all() and (seen.part == plain.part).all())
        for name in ('depth', 'point', 'normal'):
            apart = np.abs(getattr(seen, name)[plain.hit] - getattr(plain, name)[plain.hit])
            self.assertLess(float(apart.max()), 1e-6, name)

    def test_a_look_from_above_is_to_scale_about_its_centre(self):
        # A box of 8 x 4 units and 2 tall, 3 texels a unit: 24 x 12 texels.
        model = sdf.Model().add('box', sdf.box((5, 6, 7), (4, 2, 1)), 'stone')
        frame = sdf.look(model, 40, 30, 3.0, (5, 6, 7), (1, 0, 0), (0, 0, 1))
        want = np.zeros((30, 40), bool)
        want[9:21, 8:32] = True
        self.assertEqual((frame.width, frame.height), (40, 30))
        self.assertTrue((frame.hit == want).all())
        # Its first texel's middle: x to the right, y down and its top, 8 up.
        for got, exact in zip(frame.point[9, 8].tolist(), (1.0 + 1 / 6, 4.0 + 1 / 6, 8.0)):
            self.assertLess(abs(got - exact), 0.03)
        for got, exact in zip(frame.view_normal()[15, 20].tolist(), (0.0, 0.0, 1.0)):
            self.assertAlmostEqual(got, exact, places=6)

    def test_a_tall_look_draws_its_model_whole(self):
        # A post 160 tall in 200 texels, a texel a unit, and a low slab 90
        # behind it: neither is cut off at the picture's foot.
        model = sdf.Model().add('post', sdf.box((0, 0, 80), (6, 6, 80)), 'stone')
        model.add('slab', sdf.box((12, -90, 20), (4, 2, 20)), 'stone')
        frame = sdf.look(model, 40, 200, 1.0, (0, 0, 80), (1, 0, 0), (0, 1, 0))
        drawn = np.zeros((200, 40), bool)
        drawn[20:180, 14:26] = drawn[140:180, 28:36] = True
        self.assertTrue((frame.hit == drawn).all())

    def test_a_crop_keeps_each_texel_and_its_ground(self):
        whole = sdf.trace(lamp(), (16, 27), (8, 22), 3)
        part = whole.crop(5, 40, 30, 20)
        again = part.crop(3, 2, 10, 9)
        for cut, (top, left) in ((part, (40, 5)), (again, (42, 8))):
            here = (slice(top, top + cut.height), slice(left, left + cut.width))
            for name in ('hit', 'part', 'depth', 'normal', 'point', 'rest', 'occlusion', 'shadow'):
                self.assertTrue((getattr(cut, name) == getattr(whole, name)[here]).all(), name)
            for got, want in zip(cut.ground(), whole.ground()):
                self.assertEqual(got.tolist(), want[here].tolist())
        self.assertEqual((again.width, again.height, again.materials), (10, 9, whole.materials))


@unittest.skipIf(np is None, NUMPY)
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

    def test_a_span_of_fractions_lands_on_the_nearest_step_it_holds(self):
        g = sdf.GROUND
        slab = sdf.Model().add('slab', sdf.box(sdf.ground(0, 0, -2), (16 * g, 16 * g, 2)), 'stone')
        frame = sdf.trace(slab, (64, 40), (32, 20), 3)
        top = frame.hit & (frame.view_normal()[..., 1] < -0.8)
        level = float(ink.lit(frame)[top][0])

        def step(value, **held):
            # The step the slab's evenly lit top takes at a level of `value`,
            # its place 1.25 + 3.5 of it.
            stone = {'stone': ink.Material(SOOT, 1.25, 4.75, bias=value - level, **held)}
            image, _, _ = ink.ink(frame, stone, INK, tile=True, dither=0.0)
            tone, = {tuple(pixel) for pixel in image[top].tolist()}
            return [colour.rgba(c) for c in SOOT].index(tone)
        self.assertEqual([step(value) for value in (0.0, 0.06, 0.08, 0.5, 0.9, 1.0)], [1, 1, 2, 3, 4, 5])
        self.assertEqual([step(value, held=(2, 4)) for value in (0.0, 0.5, 1.0)], [2, 3, 4])
        # A fold's step is one under the first it holds.
        self.assertEqual([ink.Material(SOOT, 1.25, 4.75, held=held).crease for held in (None, (3, 5))], [0, 2])
        for span, held in (((3, 7.6), None), ((4, 3), None), ((1, 4), (5, 2)), ((1, 4), (1, 8))):
            with self.subTest(span=span, held=held), self.assertRaises(ValueError):
                ink.Material(SOOT, *span, held=held)

    def test_a_paint_may_set_a_texels_place_itself(self):
        frame = sdf.trace(lamp(), (16, 27), (8, 22), 3)
        materials = {'stone': ink.Material(SOOT, 1, 6, grain=0.3), 'brass': ink.Material(BRASS, 1, 5, gloss=0.6),
                     'glass': ink.Material(GAZE, 1, 4, glow=True)}
        image, _, _ = ink.ink(frame, materials, INK, tile=True, dither=0.0,
                              paint=lambda fr, names: (3.0 - ink.places(fr, names, materials), None))
        drawn = {tuple(pixel) for pixel in image[frame.hit].tolist()}
        self.assertEqual(drawn, {colour.rgba(ramp[3]) for ramp in (SOOT, BRASS, GAZE)})

    def test_what_a_nearer_part_overlaps_lies_behind_it(self):
        two = (sdf.Model().add('block', block(16.0), 'stone')
               .add('ball', sdf.sphere(sdf.ground(5, 5, 6), 4.0), 'brass'))
        frame = sdf.trace(two, (32, 40), (16, 30), 3)
        behind = ink.overlaps(frame, 1.2)
        self.assertEqual(set(frame.part[behind].tolist()), {0})
        for parts in ([1], {1}, range(1, 2)):
            self.assertTrue((ink.overlaps(frame, 1.2, parts=parts) == behind).all(), parts)
        self.assertFalse(ink.overlaps(frame, 1.2, parts=[0]).any() or ink.overlaps(frame, 100.0).any())
        a = np.array([[1, 2, 3], [4, 5, 6]])
        self.assertEqual(ink.beside(a, 0, 1, 0).tolist(), [[2, 3, 0], [5, 6, 0]])
        self.assertEqual(ink.beside(a, 1, -1, 9).tolist(), [[9, 4, 5], [9, 9, 9]])

    def test_a_map_takes_the_normals_it_is_given(self):
        frame = sdf.trace(sdf.Model().add('block', block(16.0), 'stone'), (32, 40), (16, 30), 3)
        materials, told = {'stone': ink.Material(SOOT, 2, 6), 'moss': ink.Material(BRASS, 1, 5)}, []

        def ground(fr, names):
            told.append(set(names[fr.hit].tolist()))
            return fr.ground_normal()
        painted = {'paint': lambda fr, names: (0.0, np.where(fr.hit, 'moss', ''))}
        image, plain, _ = ink.ink(frame, materials, INK, **painted)
        same, mapped, _ = ink.ink(frame, materials, INK, normals=ground, **painted)
        self.assertTrue((same == image).all() and (mapped[~frame.hit] == ink.FLAT).all())
        # Each texel's own material, not the paint's; its top flat on the ground.
        self.assertEqual(told, [{'stone'}])
        top = frame.hit & (frame.normal[..., 2] > 0.999)
        self.assertEqual({tuple(pixel) for pixel in mapped[top].tolist()}, {ink.FLAT})
        self.assertNotIn(ink.FLAT, {tuple(pixel) for pixel in plain[top].tolist()})

    def test_shade_lies_under_a_shape_and_sparks_over_it(self):
        image, normal = np.zeros((4, 5, 4), np.uint8), np.full((4, 5, 4), 7, np.uint8)
        image[1, 2] = (9, 9, 9, 255)
        inside = np.zeros((4, 5), bool)
        inside[1:3, 1:4] = True
        shaded = ink.shade(image, '#10203080', inside)
        want = [[(9, 9, 9, 255) if (y, x) == (1, 2) else (16, 32, 48, 128) if inside[y, x] else (0, 0, 0, 0)
                 for x in range(5)] for y in range(4)]
        self.assertEqual([[tuple(pixel) for pixel in row] for row in shaded.tolist()], want)
        self.assertEqual(int(np.count_nonzero(image[..., 3])), 1)
        sparks = {(2, 1): '#ff8800', (4, 3): '#102030', (5, 0): '#ffffff', (-1, 0): '#ffffff', (0, 4): '#ffffff'}
        reached = ink.lay(image, normal, sparks)
        self.assertEqual(np.argwhere(reached).tolist(), [[1, 2], [3, 4]])
        self.assertEqual([tuple(pixel) for pixel in image[reached].tolist()], [(255, 136, 0, 255), (16, 32, 48, 255)])
        self.assertEqual({tuple(pixel) for pixel in normal[reached].tolist()}, {ink.FLAT})
        self.assertTrue((normal[~reached] == 7).all())

    def test_noise_on_arrays_is_noises_own_to_the_bit(self):
        v, u = (side / 7.0 for side in np.mgrid[-40:60, -35:50])
        pairs = [list(zip(a, b)) for a, b in zip(u.tolist(), v.tolist())]
        self.assertEqual(ink.tiled(u, v, 5, 4.0, 32).tolist(),
                         [[noise.tiled_fbm(a, b, 5, 4, 32) for a, b in row] for row in pairs])
        self.assertEqual(ink.lattice(u, v, 5, 8, 3).tolist(),
                         [[noise.noise(a, b, 5, 8, 3) for a, b in row] for row in pairs])
        # Its own period down: 32 across and 16 down.
        self.assertEqual(ink.tiled(u, v, 5, 4.0, 32, 16).tolist(), [
            [0.65 * noise.noise(a / 4, b / 4, 5, 8, 4) + 0.35 * noise.noise(2 * a / 4, 2 * b / 4, 12, 16, 8)
             for a, b in row] for row in pairs])
        self.assertEqual(ink.wrapped(np.array([-0.5, 0.0, 3.5, 4.0, 9.0]), 4.0).tolist(), [3.5, 0.0, 3.5, 0.0, 1.0])
        # Ten cells of a tenth, though 1.0 // 0.1 is 9; a tile that would show
        # a seam is refused.
        apart = ink.tiled(u, v, 5, 0.1, 1.0) - ink.tiled(u + 1.0, v - 2.0, 5, 0.1, 1.0)
        self.assertLess(float(np.abs(apart).max()), 1e-9)
        with self.assertRaisesRegex(ValueError, 'no whole number of cells 3.0 wide'):
            ink.tiled(u, v, 5, 3.0, 32)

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

    def test_a_cut_layers_own_texels_are_the_wholes(self):
        # An arm that starts behind a trunk, comes round it and points at the
        # viewer, in a cuff that glows as the pane on the trunk does.
        chest = [('trunk', sdf.capsule(sdf.ground(0, 0, 5), sdf.ground(0, 0, 16), 4.5), 'coat', None),
                 ('pane', sdf.sphere(sdf.ground(-1, 5, 12), 1.8), 'fire', None)]
        elbow, hand = sdf.ground(8, -2, 11), sdf.ground(7, 7, 9)
        arm = [('upper', sdf.capsule(sdf.ground(-1, -5, 14), elbow, 1.8), 'coat', (sdf.ground(3.5, -3.5, 12.5), 9.0)),
               ('fore', sdf.capsule(elbow, hand, 1.5), 'skin', (sdf.ground(7.5, 2.5, 10), 8.0)),
               ('cuff', sdf.sphere(hand, 2.0), 'fire', (hand, 2.0))]
        body, layer, both = sdf.Model(), sdf.Model(), sdf.Model()
        for models, parts in (((body, both), chest), ((layer, both), arm)):
            for model in models:
                for name, distance, material, bound in parts:
                    model.add(name, distance, material, bound=bound)
        size, anchor, outline = (32, 34), (13, 25), '#0b0b0e'
        materials = {'coat': ink.Material(SOOT, 1, 6, grain=0.2), 'skin': ink.Material(BRASS, 1, 5),
                     'fire': ink.Material(BRASS, 3, 5, glow=True)}
        how = {'jump': 0.8, 'fold': 1.0, 'ambient': 0.4}
        seen = sdf.window(both, [name for name, *_ in arm], size, anchor)
        alone = sdf.trace(layer, size, anchor, inside=seen)
        image, normal, glow, share = ink.cut(sdf.trace(both, size, anchor, inside=seen), alone, materials, outline, **how)
        whole = sdf.trace(both, size, anchor)
        want, bumps, lights = ink.ink(whole, materials, outline, **how)
        own = whole.part > 1
        self.assertTrue(own.any() and 0.5 < share < 1.0)
        # Its own texels are the whole's, and so is the rest it draws, all
        # ink: some on the trunk, some off both.
        drawn = image[..., 3] > 0
        self.assertTrue((drawn | ~own).all() and (image[drawn] == want[drawn]).all())
        self.assertTrue((normal[drawn] == bumps[drawn]).all() and (normal[~drawn] == ink.FLAT).all())
        inked = (want == colour.rgba(outline)).all(-1)
        line = drawn & ~own
        self.assertTrue(inked[line].all() and (line & whole.hit).any() and (line & ~whole.hit).any())
        # None of it is the body's: not the ink round the pane, nor its glow.
        near = np.any([ink.beside(own, dy, dx, False) for dy in range(-2, 3) for dx in range(-2, 3)], axis=0)
        self.assertTrue((inked & whole.hit & ~near).any())
        self.assertFalse((drawn & ~near).any())
        self.assertTrue((glow == (lights & own)).all() and glow.any() and (lights & ~own).any())
        # Over the body's own picture it leaves no hole, and all but its
        # edge's shade is as the whole draws it.
        under, _, _ = ink.ink(sdf.trace(body, size, anchor), materials, outline, **how)
        laid = np.where(drawn[..., None], image, under)
        self.assertFalse(((want[..., 3] > 0) & (laid[..., 3] == 0)).any())
        apart = np.count_nonzero((laid != want).any(-1)) / np.count_nonzero(want[..., 3])
        self.assertLess(apart, 0.05)

    def test_a_cut_layer_says_how_much_of_it_shows(self):
        # From above, a slab of 8 x 4 px under a post of 4 x 4, over it, off
        # it, and under one that covers it; its silhouette as fine as the
        # frame, and at a third of that.
        materials = {'coat': ink.Material(SOOT, 1, 6), 'skin': ink.Material(BRASS, 1, 5)}
        slab = ('slab', sdf.box((0, 0, 2), (4, 2, 1)), 'skin')
        for post, want in ((((0, 0, 6), (2, 2, 1)), 1 / 2), (((0, 0, 0), (2, 2, 1)), 1.0),
                           (((9, 0, 6), (2, 2, 1)), 1.0), (((0, 0, 6), (5, 3, 1)), 0.0)):
            both = sdf.Model().add('post', sdf.box(*post), 'coat').add(*slab)
            above = (0, 0, 2), (1, 0, 0), (0, 0, 1)
            frame = sdf.look(both, 90, 42, 3.0, *above)
            for fine in (3, 1):
                alone = sdf.look(sdf.Model().add(*slab), 30 * fine, 14 * fine, float(fine), *above)
                self.assertEqual(np.count_nonzero(alone.hit), 8 * fine * 4 * fine)
                image, _, glow, share = ink.cut(frame, alone, materials, '#0b0b0e')
                self.assertAlmostEqual(share, want, places=12, msg=f'{post} {fine}')
                self.assertEqual(bool(image.any()), want > 0.0)
                self.assertFalse(glow.any())
        # All of a strap in sight is 1 however thin, one between two rays of
        # the coarser silhouette too; and no other part of the frame's
        # texels has rays of its own.
        for half in (1.0, 0.6, 0.3):
            strap = ('slab', sdf.box((0, 0, 6), (4, half, 1)), 'skin')
            frame = sdf.look(sdf.Model().add('post', sdf.box((0, 0, 2), (5, 3, 1)), 'coat').add(*strap), 90, 42, 3.0, *above)
            for fine in (3, 1):
                alone = sdf.look(sdf.Model().add(*strap), 30 * fine, 14 * fine, float(fine), *above)
                self.assertEqual(bool(alone.hit.any()), fine == 3 or half > 0.5)
                self.assertEqual(ink.cut(frame, alone, materials, '#0b0b0e')[3], 1.0, (half, fine))
        # A ray that grazes it may meet it in the frame and not alone.
        alone = sdf.look(sdf.Model().add(*strap), 90, 42, 3.0, *above)
        alone.hit[np.unravel_index(np.argmax(alone.hit), alone.hit.shape)] = False
        self.assertEqual(ink.cut(frame, alone, materials, '#0b0b0e')[3], 1.0)
        with self.assertRaisesRegex(ValueError, 'alone: .28, 60. texels, not .42, 90.'):
            ink.cut(frame, sdf.look(sdf.Model().add(*strap), 60, 28, 2.0, *above), materials, '#0b0b0e')
        # One out of the picture shows nothing of itself.
        nowhere = sdf.look(sdf.Model().add('slab', sdf.box((99, 0, 2), (4, 2, 1)), 'skin'), 90, 42, 3.0, *above)
        self.assertEqual(ink.cut(nowhere, nowhere, materials, '#0b0b0e')[3], 0.0)


DIGEST = '99cc4c9c3c71bc5cccd5508b43b2dddf7f15ed2e5cf6fbbcafae480fa8935351'


@unittest.skipIf(np is None, NUMPY)
class Flat(unittest.TestCase):
    @staticmethod
    def ramps():
        return flat.Ramps({'iron': SOOT[:4], 'gold': BRASS})

    def pixels(self, drawn):
        return [[tuple(pixel) for pixel in row] for row in drawn.image().tolist()]

    def test_a_sheet_holds_steps_of_its_ramps_and_no_other_colour(self):
        ramps = self.ramps()
        self.assertEqual((ramps.start, ramps.count), ({'iron': 0, 'gold': 4}, {'iron': 4, 'gold': 6}))
        self.assertEqual((ramps.step_of.tolist(), ramps.last_of.tolist()),
                         ([0, 1, 2, 3, 0, 1, 2, 3, 4, 5], [3] * 4 + [5] * 6))
        # A step past a ramp's end is its end, and what falls off the picture
        # is left out.
        drawn = flat.Sheet(6, 4, ramps).rect(-2, -1, 3, 2, 'iron', 9).rect(4, 1, 9, 9, 'gold', -3)
        iron, gold = colour.rgba(SOOT[3]), colour.rgba(BRASS[0])
        self.assertEqual(self.pixels(drawn), [
            [iron if x < 3 and y < 2 else gold if x > 3 and y > 0 else (0, 0, 0, 0) for x in range(6)]
            for y in range(4)])
        self.assertEqual([int(np.count_nonzero(drawn.on(*names))) for names in (('iron',), ('iron', 'gold'))], [6, 12])
        # Moved along the ramps they are on, held to their ends; none clear.
        drawn.shift(np.ones((2, 6), bool), np.array([[-1], [2]]), (0, 0))
        self.assertEqual([self.pixels(drawn)[y][x] for y, x in ((0, 0), (1, 0), (1, 4), (2, 4), (0, 4))],
                         [colour.rgba(c) for c in (SOOT[2], SOOT[3], BRASS[2], BRASS[0])] + [(0, 0, 0, 0)])
        # A builder thins a texel, or takes it away, its colour with it.
        drawn.alpha[0, 0], drawn.alpha[0, 1] = 100, 0
        self.assertEqual(self.pixels(drawn)[0][:2], [colour.rgba(SOOT[2])[:3] + (100,), (0, 0, 0, 0)])
        # A step a texel, and a line round a rectangle, 2 wide inside it.
        across = flat.Sheet(6, 1, ramps).put(np.ones((1, 6), bool), 'gold', np.arange(6))
        self.assertEqual(self.pixels(across), [[colour.rgba(c) for c in BRASS]])
        lined = flat.Sheet(9, 8, ramps).frame(1, 1, 8, 7, 'gold', 2, width=2).on('gold')
        self.assertEqual(lined.tolist(), [[1 <= x < 8 and 1 <= y < 7 and not (3 <= x < 6 and 3 <= y < 5)
                                           for x in range(9)] for y in range(8)])

    def test_a_shape_keeps_a_texel_at_half_its_samples(self):
        for width, kept in ((2.5, [True, True, True]), (2.3, [True, True, False])):
            at, mask = flat.cover(flat.polygon((0, 0), (width, 0), (width, 1), (0, 1)), 8, 8)
            self.assertEqual((at, mask.tolist()), ((0, 0), [kept]))
        # In its own box, cut to the picture; two shapes are both; none, none.
        square = flat.polygon((-3, 2), (2, 2), (2, 9), (-3, 9))
        self.assertEqual([(at, mask.shape, bool(mask.all())) for at, mask in (flat.cover(square, 6, 5),)],
                         [((0, 2), (3, 2), True)])
        beam = flat.polygon((5, 0), (7, 0), (7, 1), (5, 1))
        both = flat.Sheet(8, 5, self.ramps()).shape(square + beam, 'gold', 1)
        self.assertEqual(np.argwhere(both.on('gold')).tolist(),
                         [[0, 5], [0, 6]] + [[y, x] for y in (2, 3, 4) for x in (0, 1)])
        self.assertFalse(flat.Sheet(4, 4, self.ramps()).shape([], 'gold', 1).on('gold').any())
        # A step for each of the picture's texels, whatever box it lies in.
        corner = flat.polygon((3, 1), (9, 1), (9, 3), (3, 3))
        for step in (np.arange(6), np.tile(np.arange(6), (4, 1))):
            stepped = flat.Sheet(6, 4, self.ramps()).shape(corner, 'gold', step)
            self.assertEqual(self.pixels(stepped), [
                [colour.rgba(BRASS[x]) if x > 2 and y in (1, 2) else (0, 0, 0, 0) for x in range(6)]
                for y in range(4)])

    def test_round_shapes_lines_and_arches(self):
        def drawn(pieces, width=32, height=32):
            return flat.Sheet(width, height, self.ramps()).shape(pieces, 'gold', 1).on('gold')
        disc = drawn(flat.disc(8, 8, 5), 16, 16)
        self.assertTrue((disc == disc[::-1]).all() and (disc == disc.T).all())
        self.assertLess(abs(int(np.count_nonzero(disc)) - math.pi * 25), 4)
        self.assertEqual(np.nonzero(disc[7])[0].tolist(), list(range(3, 13)))
        # An ellipse 12 by 8, and its line, 2 wide inside it.
        whole, line = drawn(flat.ellipse(16, 16, 12, 8)), drawn(flat.ring(16, 16, 12, 8, 2))
        for held, across, down in ((whole, range(4, 28), range(8, 24)), (line, (4, 5, 26, 27), (8, 9, 22, 23))):
            self.assertEqual((np.nonzero(held[16])[0].tolist(), np.nonzero(held[:, 16])[0].tolist()),
                             (list(across), list(down)))
        # A line wider than the ellipse is all of it, with no hole.
        for rx, ry, width in ((4, 4, 6), (4, 4, 4), (12, 2, 3)):
            self.assertTrue((drawn(flat.ring(16, 16, rx, ry, width)) == drawn(flat.ellipse(16, 16, rx, ry))).all())
        # A line 2 wide along the edge of two rows, its ends round.
        leg = drawn(flat.stroke([(3, 4), (12, 4)], 2), 16, 8)
        self.assertEqual([np.nonzero(row)[0].tolist() for row in leg],
                         [[], [], [], list(range(2, 13)), list(range(2, 13)), [], [], []])
        # An arch, its point 2 down, 10 to each side, its jambs to row 30.
        arch = drawn(flat.arch(16, 2, 10, 8, 30, 2))
        self.assertTrue((arch == arch[:, ::-1]).all())
        self.assertEqual([np.nonzero(arch[y])[0].tolist() for y in (0, 1, 20, 29, 30)],
                         [[], [14, 15, 16, 17], [5, 6, 25, 26], [5, 6, 25, 26], []])
        self.assertEqual([float(flat.pointed(t)) for t in (0.0, 1.0, 3.0)], [0.0, 1.0, 1.0])
        self.assertGreater(float(flat.pointed(0.5, 2.0)), float(flat.pointed(0.5)))

    def test_fields_by_hand(self):
        x, y = flat.texels(3, 2, 10, 20)
        self.assertEqual((x.tolist(), y.tolist()), ([[10.5, 11.5, 12.5]] * 2, [[20.5] * 3, [21.5] * 3]))
        self.assertEqual(flat.fall(np.array([-2.0, 0.0, 1.0])).tolist(), [1.0, 1.0, 0.375])
        # A light's strength at its own place, and two lights added.
        lit = flat.glow(np.array([4.0, 9.0]), np.array([3.0, 3.0]), [(4.0, 3.0, 5.0, 0.8), (9.0, 3.0, 5.0, 0.4)])
        off = 1.0 / (4.4 * math.sqrt(4.4))
        for got, want in zip(lit.tolist(), (0.8 + 0.4 * off, 0.4 + 0.8 * off)):
            self.assertAlmostEqual(got, want, places=12)
        field = np.array([[1.0, 2.0, 4.0], [4.0, 5.0, 7.0]])
        self.assertEqual([flat.shifted(field, *by).tolist() for by in ((0, 1), (-1, 0))],
                         [[[2.0, 4.0, 4.0], [5.0, 7.0, 7.0]], [[1.0, 2.0, 4.0]] * 2])
        # A relief rising to the right and down turns from the light at the
        # top left.
        for got, want in zip(flat.slope(field)[:, 1].tolist(), (0.62 * 3 + 0.78 * 3,) * 2):
            self.assertAlmostEqual(got, want, places=12)
        self.assertEqual(flat.steps(np.array([-1.0, 0.0, 0.24, 0.25, 0.999, 1.0, 2.0]), 4).tolist(),
                         [0, 0, 0, 1, 3, 3, 3])
        self.assertEqual([flat.rows(step, np.arange(6) + 0.5).tolist() for step in (3, 0)],
                         [[3, 3, 2, 3, 3, 2], [0] * 6])

    def test_noise_grain_and_dimples(self):
        x, y = flat.texels(20, 16, -4, 7)
        points = np.stack([x * 0.125, y * 0.125, np.zeros(x.shape)], -1)
        self.assertTrue((flat.noise(x, y, 8, 3) == ink.noise(points, 1.0, 3)).all())
        self.assertTrue((flat.noise(x, y, 8, 3, octaves=2) == ink.fbm(points, 1.0, 3, 2)).all())
        # A number a texel, wherever in it, and none like its neighbours'.
        grain = flat.grain(x, y, 5)
        self.assertTrue((grain == flat.grain(x + 0.4, y - 0.4, 5)).all() and grain.min() >= 0.0 and grain.max() < 1.0)
        self.assertEqual(len(set(grain.reshape(-1).tolist())), 320)
        # The nearest dimple's, found by hand over the cells about a texel.
        got = flat.dimples(x, y, 6.0, 9)
        for at in ((0, 0), (5, 11), (15, 19)):
            u, v = float(x[at]), float(y[at])
            near = []
            for row in range(int(v // 6) - 1, int(v // 6) + 2):
                for column in range(int(u // 6) - 1, int(u // 6) + 2):
                    cell = np.array([float(column)]), np.array([float(row)])
                    dx = u - (column + float(flat.grain(*cell, 9)[0])) * 6
                    dy = v - (row + float(flat.grain(*cell, 10)[0])) * 6
                    near.append((dx * dx + dy * dy, (0.75 * dx + dy) / 4.8))
            self.assertAlmostEqual(float(got[at]), min(max(min(near)[1], -1.0), 1.0), places=12)

    def test_a_small_plate_draws_the_same_bits_everywhere(self):
        plate = flat.Sheet(40, 32, self.ramps())
        x, y = flat.texels(40, 32)
        light = (0.3 + flat.glow(x, y, [(9, 7, 12, 0.6)]) + 0.2 * flat.dimples(x, y, 6, 3)
                 + 0.2 * flat.noise(x, y, 9, 4, 2))
        relief = flat.slope(flat.fall(np.abs(y - 16.0) / 4.0), 2)
        plate.put(np.ones((32, 40), bool), 'iron', flat.rows(flat.steps(light - 0.4 * relief, 4), y))
        plate.shape(flat.arch(20, 4, 11, 9, 29, 2, inset=1) + flat.ring(20, 20, 6, 5, 1.5), 'gold', 3)
        plate.shift(flat.grain(x, y, 2) > 0.8, 1)
        self.assertEqual(hashlib.sha256(plate.image().tobytes()).hexdigest(), PLATE)


PLATE = 'db84585ae91a24fd0614a8649f73ffb084bc329fe3223ed9d6c1596c5b2f9958'


if __name__ == '__main__':
    unittest.main()
