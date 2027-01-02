"""The people's painter's tests: its names, the keys its pictures and sheets are
kept by, how a sheet is laid and written, and twelve pictures drawn again.

    python3 -B -m unittest discover -s tools -p 'test_*.py'
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
PEOPLE = TOOLS / 'people'
sys.path[:0] = [str(PEOPLE), str(TOOLS)]
import numpy as np  # noqa: E402

import bodies  # noqa: E402
import keys  # noqa: E402
import png  # noqa: E402
import sheets  # noqa: E402
import store  # noqa: E402
import twelve  # noqa: E402

NAME = re.compile(r'p_[a-z][a-z0-9_]*')


def each_body(code, people=PEOPLE, which=tuple(bodies.BODIES)):
    """What a few lines print in each body's own process, side by side, as JSON."""
    runs = {b: subprocess.Popen([sys.executable, '-B', '-c', f'import sys; sys.path.insert(0, {str(people)!r})\n{code}'], env={**os.environ, 'BODY': b},
                                stdout=subprocess.PIPE, text=True) for b in which}
    said = {b: r.communicate()[0] for b, r in runs.items()}
    return {b: json.loads(s) for b, s in said.items()}


class Names(unittest.TestCase):
    def test_every_picture_has_a_name_of_its_own_that_starts_with_its_sheets(self):
        said = each_body('''
import json, bake, names, store
print(json.dumps([[' '.join(map(str, j)), names.names(j, h), names.sheets(j, h)] for j in store.own_jobs() for h in [bake.home(j[0], bake.BODY, j[1])]]))
''')
        whose = {}
        for body, rows in said.items():
            for job, named, lain in rows:
                for n in named:
                    self.assertTrue(NAME.fullmatch(n), n)
                    self.assertNotIn(n, whose, f'{body} {job}')
                    whose[n] = f'{body} {job}'
                    for s in lain:
                        self.assertTrue(n.startswith(s + '_'), f'{n} on {s}')
                self.assertEqual(lain, sorted(lain, key=len), job)
        self.assertGreater(len(whose), 50000)
        # a sheet's ID is no other piece's: two pieces never lie on one
        owner = {}
        for body, rows in said.items():
            for job, _, lain in rows:
                for s in lain:
                    self.assertEqual(owner.setdefault(s, job.split()[0]), job.split()[0], s)

    def test_a_name_is_the_same_whichever_body_asks(self):
        code = '''
import json, bake, names
jobs = [('coat', 'walk', 2, 'se'), ('coat', 'fight', 3, 'e'), ('mail_l', 'L.low', 0, 'se'), ('claw', 'C.guard', 2, 'n'), ('lung', 'level', 3, 's'), ('st_xl_maul', 'down', 0, 'ne'), ('pad_r', 'garde+', 0, 'e')]
print(json.dumps([names.names(j, h) + names.sheets(j, h) for j in jobs for h in ('any', 'giant')]))
'''
        said = each_body(code)
        self.assertEqual(len({json.dumps(v) for v in said.values()}), 1)


class Holds(unittest.TestCase):
    def test_every_hold_the_composer_asks_for_is_drawn(self):
        said = each_body('''
import json
import bake
from compose import *
S, asked, lacks = set(bake.jobs()), 0, set()
mine = [t for t in KIND if (BODY == 'giant' or not t.startswith(XL)) and not (BODY == 'giant' and t in MADE_FOR)]
moves = [dict(move=m, state=s, k=k) for m in ['stand', *(c for c in (*CLIPS, *DOES) if c not in ('idle', 'fight'))] for s in ('held', 'ready', 'away') for k in range(len(shows('idle' if m == 'stand' else m)))]
blows = [dict(act=a, step=i) for a in ('light', 'heavy', 'shot', 'strike') for i in range(8)]
for tool in [None] + [t for t in mine if KIND[t] != 'Q']:
    steps = {a: min(len(v) for n, v in [(n, ACTS[n].get(a, ())) for n in ACTS if tool and n[0] in (KIND[tool], AS_BROAD.get(KIND[tool]))]) for a in ('light', 'heavy', 'shot', 'strike')} if tool else {}
    for off in [None] + [t for t in mine if KIND[t] in OFF]:
        for w in moves + [w for w in blows if w['step'] < steps.get(w['act'], 0)]:
            for wear in ('plate',) if BODY == 'giant' else ('smock', 'plate'):
                if wear == 'plate' and (w.get('move') in NO_WARDENS or KIND.get(tool, '') in tuple('BTVY')):
                    continue                                                # a Warden does not work and carries no load
                for west in (False, True):
                    _, R, L, hands, _, _ = hands_of(dict(body=BODY, wear=(wear,)), tool=tool, off=off, west=west, **w)
                    arm = 'mail_' if wear == 'plate' else 'hand_flesh_'
                    for piece, pose in [(arm + 'r', R), (arm + 'l', L), *hands]:
                        asked += 1
                        if not all((piece, pose, 0, f) in S for f in (MIRRORED if '~' in pose else FACINGS)):
                            lacks.add(f'{piece} {pose}: {tool}, {off}, {w}, {wear}')
print(json.dumps([asked, sorted(lacks)]))
''')
        for body, (asked, lacks) in said.items():
            self.assertGreater(asked, 10000, body)
            self.assertEqual(lacks, [], body)


class Pictures(unittest.TestCase):
    def test_the_twelve_are_themselves_by_one_worker_and_by_four(self):
        self.assertEqual(sum(len(v) for v in json.loads(twelve.LISTED.read_text()).values()), 12)
        self.assertEqual(twelve.check(), [])


class Keys(unittest.TestCase):
    JOBS = (('coat', 'walk', 2, 'se'), ('coat', 'walk', 3, 'se'), ('smock', 'walk', 2, 'se'), ('hair_long', 'up', 0, 's'), ('halberd', 'X.guard', 0, 'e'), ('st_halberd', 'level', 0, 'e'),
            ('leg_boot_r', 'sit', 0, 's'), ('face_man', 'up', 0, 's'))

    def keys(self, at, edits=()):
        """Each picture's key by a copy of the painter in which some files have been edited, by its piece and frame."""
        tools = pathlib.Path(at)
        shutil.copytree(PEOPLE, tools / 'people', ignore=shutil.ignore_patterns('*.json.*', '__pycache__'))
        shutil.copytree(TOOLS / 'toolkit', tools / 'toolkit', ignore=shutil.ignore_patterns('__pycache__'))
        shutil.copy(TOOLS / 'house.py', tools / 'house.py')
        for name, edit in edits:
            path = tools / name
            was = path.read_text(encoding='utf-8')
            path.write_text(edit(was), encoding='utf-8')
            self.assertNotEqual(path.read_text(encoding='utf-8'), was, name)
        said = each_body(f'import json, store; print(json.dumps([store.key(j) for j in {self.JOBS!r}]))', tools / 'people', ('man_lean',))
        return dict(zip((f'{j[0]} {j[1]} {j[2]}' for j in self.JOBS), said['man_lean']))

    def changed(self, *edits):
        """Which pictures an edit gives another key."""
        with tempfile.TemporaryDirectory() as at:
            now = self.keys(at, edits)
        return {n for n, k in self.was.items() if now[n] != k}

    @classmethod
    def setUpClass(cls):
        with tempfile.TemporaryDirectory() as at:
            cls.was = cls.keys(cls(), at)

    def test_each_picture_has_its_own(self):
        self.assertEqual(len(set(self.was.values())), len(self.JOBS))
        self.assertTrue(all(re.fullmatch('[0-9a-f]{12}', k) for k in self.was.values()))

    def test_a_note_changes_none(self):
        def noted(text):
            return f'# a note of no weight\n{text}\n\n# and another\n'
        self.assertEqual(self.changed(*((f'people/{n}.py', noted) for n in ('bake', 'exact', 'models/coat', 'fight', 'listing')), ('toolkit/sdf.py', noted),
                                      ('people/models/coat.py', lambda t: t.replace('"""', '"""Otherwise said. ', 1))), set())

    def test_code_changes_what_runs_it(self):
        more = lambda text: text + '\nMORE_ = 1\n'
        every = set(self.was)
        self.assertEqual(self.changed(('people/models/coat.py', more)), {'coat walk 2', 'coat walk 3'})
        self.assertEqual(self.changed(('people/models/halberd.py', more)), {'halberd X.guard 0', 'st_halberd level 0'})
        self.assertEqual(self.changed(('people/bake.py', more)), every)
        self.assertEqual(self.changed(('toolkit/sdf.py', more)), every)

    def test_what_is_known_by_value_changes_what_it_says_something_of(self):
        self.assertEqual(self.changed(('people/fight.py', lambda t: t + "\nHOLDS['X.guard'].at = (1.0, 2.0, 30.0)\n")), {'halberd X.guard 0'})
        self.assertEqual(self.changed(('people/clips.py', lambda t: t + "\nCLIPS['walk'].poses[2].nod += .1\n")), {'coat walk 2', 'smock walk 2'})
        self.assertEqual(self.changed(('people/bodies.py', lambda t: t + "\nBODIES['gaunt'] = {**BODIES['gaunt'], 'hem': 2.0}\n")), set())
        self.assertEqual(self.changed(('people/look.py', lambda t: t + "\nBONE = BONE[::-1]\n")), {'halberd X.guard 0', 'st_halberd level 0'})


class Sheets(unittest.TestCase):
    def setUp(self):
        self.rng = np.random.default_rng(20270101)

    def picture(self, w, h, lit=False):
        """One as the painter gives it: a few colours and a normal where there is anything."""
        ramp = np.array([(10, 10, 12, 255), (90, 60, 30, 255), (200, 180, 140, 255), (255, 200, 90, 255)], np.uint8)
        at = self.rng.integers(0, 3 + lit, (h, w))
        img = ramp[at]
        off = self.rng.random((h, w)) < .3
        nrm = np.concatenate([self.rng.integers(90, 160, (h, w, 2), np.uint8), np.full((h, w, 2), 250, np.uint8)], 2)
        img[off], nrm[off] = 0, 0
        return dict(img=img, nrm=nrm, glow=(at == 3) & ~off, box=np.array((5, 7, 5 + w, 7 + h)), at=np.array((3.0, 4.5)))

    def test_a_png_gives_back_what_it_was_given(self):
        for n in (1, 2, 3, 16, 17, 256, 300):
            for w, h in ((1, 1), (7, 5), (33, 20)):
                colours = self.rng.integers(0, 256, (n, 4), np.uint8)
                colours[:, 3] = np.where(self.rng.random(n) < .7, 255, colours[:, 3])
                img = colours[self.rng.integers(0, n, (h, w))]
                np.testing.assert_array_equal(png.read(png.write(img)), img)
                np.testing.assert_array_equal(png.read(png.write(img[..., :3])), img[..., :3])

    def test_a_few_colours_take_a_few_bits_each(self):
        img = np.zeros((64, 64, 4), np.uint8)
        for n, bits in ((1, 1), (3, 2), (15, 4), (16, 8)):
            img[0, :n] = [(i, 2 * i, 3 * i, 255) for i in range(1, n + 1)]      # and what is clear
            self.assertEqual(tuple(png.write(img)[24:26]), (bits, 3), n)

    def test_each_picture_lies_in_the_corner_of_its_cell(self):
        all_ = [self.picture(*s) for s in ((9, 14), (12, 4), (1, 1), (10, 10), (12, 14))]
        img, nrm, glow, (w, h) = sheets.lay(all_)
        self.assertEqual((w, h), (12, 14))
        across = img.shape[1] // w
        for n, d in enumerate(all_):
            y, x = n // across * h, n % across * w
            cell = np.zeros((h, w, 4), np.uint8)
            cell[:d['img'].shape[0], :d['img'].shape[1]] = d['img']
            np.testing.assert_array_equal(img[y:y + h, x:x + w], cell)
            on = cell[..., 3] > 0
            np.testing.assert_array_equal(nrm[y:y + h, x:x + w][on], d['nrm'][d['img'][..., 3] > 0][:, :3])
            self.assertTrue((nrm[y:y + h, x:x + w][~on] == sheets.CLEAR).all())
        self.assertFalse(glow.any())

    def test_what_glows_is_a_recipe_or_a_mask(self):
        img, _, glow, _ = sheets.lay([self.picture(20, 20, True)])
        recipe, mask = sheets.glowing(img, glow)
        self.assertEqual((recipe, mask), ({'colors': ['#ffc85a']}, None))
        y, x = np.argwhere((img[..., 3] > 0) & ~glow)[0]
        img[y, x] = (255, 200, 90, 255)                                      # the same colour where it does not glow
        recipe, mask = sheets.glowing(img, glow)
        self.assertIsNone(recipe)
        np.testing.assert_array_equal(mask[glow], img[glow])
        self.assertTrue((mask[~glow] == (0, 0, 0, 255)).all())
        self.assertEqual(sheets.glowing(img, np.zeros_like(glow)), (None, None))

    def test_a_sheet_half_clear_gives_up_the_words_that_fill_it_least(self):
        small, tall = {f'p_x_walk_se_{n}': (['p_x', 'p_x_walk', 'p_x_walk_se'], (40, 40)) for n in range(30)}, {f'p_x_lie_{f}_0': (['p_x', 'p_x_lie', f'p_x_lie_{f}'], (150, 150)) for f in ('s', 'e')}
        self.assertEqual(sheets.split(small | tall), {'p_x': list(small), 'p_x_lie': list(tall)})
        alike = small | {n: (s, (44, 38)) for n, (s, _) in tall.items()}
        self.assertEqual(sheets.split(alike), {'p_x': list(alike)})

    def test_an_entry_says_where_each_picture_hangs(self):
        d = self.picture(12, 20)
        at = sheets.anchor(d, 'cape', 'any')
        self.assertEqual(at, [round(3.0 * 3 - 5 + sheets.HAIR, 4), round(4.5 * 3 - 7 + sheets.HAIR, 4)])
        ground = sheets.anchor(d, 'coat', 'giant')
        self.assertEqual(ground, [round(32 * 4.125 - 5 + sheets.HAIR, 4), round(66 * 4.125 - 7 + sheets.HAIR, 4)])
        its = sheets.entry('p_cape', ['p_cape_s_level', 'p_cape_s_bent'], 'sprites/people', (12, 20), [at, ground], (None, None))
        self.assertEqual(its, {'path': 'sprites/people/cape.png', 'frame': [12, 20], 'names': ['s_level', 's_bent'], 'normal_map': 'sprites/people/cape_normal.png', 'pack': 'drawn', 'anchor': [at, ground]})
        its = sheets.entry('p_coat_giant_lie_s', ['p_coat_giant_lie_s_0', 'p_coat_giant_lie_s_1'], 'sprites/people', (12, 20), [at, at], ({'colors': ['#ffffff']}, None))
        self.assertEqual((its.get('names'), its['count'], its['anchor'], its['emissive_mask']), (None, 2, at, {'colors': ['#ffffff']}))
        self.assertEqual(sheets.names_of('p_coat_giant_lie_s', its), ['p_coat_giant_lie_s_0', 'p_coat_giant_lie_s_1'])

    def test_a_sheets_keys_change_with_what_it_is(self):
        files = {'a.png': b'colours', 'a_normal.png': b'normals'}
        its = {'path': 'a.png', 'frame': [4, 4], 'names': ['s', 'e'], 'normal_map': 'a_normal.png', 'pack': 'drawn', 'anchor': [[1.0, 2.0], [3.0, 4.0]], 'place': [7, 8]}
        was = sheets.made(its, files.get)
        self.assertEqual(was, sheets.made({**its, 'place': [1, 2]}, files.get), 'its places are not drawn')
        for other in ({**its, 'anchor': [[1.0, 2.0], [3.0, 4.5]]}, {**its, 'names': ['e', 's']}, {**its, 'frame': [5, 4]}):
            self.assertNotEqual(was, sheets.made(other, files.get), other)
        for name in files:
            self.assertNotEqual(was, sheets.made(its, {**files, name: files[name] + b'.'}.get), name)
        frames = {'p_a_s': (('a', 'level', 0, 's'), 'any', '1'), 'p_a_e': (('a', 'level', 0, 'e'), 'any', '2')}
        of = sheets.drawn_from('p_a', ['p_a_s', 'p_a_e'], frames)
        for other in (('p_a', ['p_a_s', 'p_a_e'], {**frames, 'p_a_e': (('a', 'level', 0, 'e'), 'any', '3')}), ('p_a', ['p_a_e', 'p_a_s'], frames), ('p_a', ['p_a_s'], frames)):
            self.assertNotEqual(of, sheets.drawn_from(*other), other)

    def test_every_key_in_the_tree_is_current(self):
        self.assertEqual(keys.stale(), [])


if __name__ == '__main__':
    unittest.main()
