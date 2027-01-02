"""The people's painter's tests: its names, the keys its pictures and sheets are
kept by, how a sheet is laid and written, twelve pictures drawn again, what the
game is told to wear, what covers what, and that the families between them have
every piece. Those that put people together need the library drawn (`store.py`),
and say so where it is not.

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
import cases  # noqa: E402
import crowd  # noqa: E402
import dress  # noqa: E402
import keys  # noqa: E402
import library  # noqa: E402
import names  # noqa: E402
import places  # noqa: E402
import png  # noqa: E402
import scene  # noqa: E402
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

        # nor does a body's own of one piece start as another's that all share: the kit asks for a body's own first
        shared = {names.sprite(piece, 'any'): piece for piece in {row[0].split()[0] for rows in said.values() for row in rows} if piece != 'trunk'}
        for sprite, piece in shared.items():
            for body in bodies.BODIES:
                self.assertIn(shared.get(f'{sprite}_{body}', piece), (piece,), f'{piece} on {body}')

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
        at = sheets.anchor(d, ('cape', 'level', 0, 's'), 'any')
        self.assertEqual(at, [round(3.0 * 3 - 5 + sheets.HAIR, 4), round(4.5 * 3 - 7 + sheets.HAIR, 4)])
        ground = sheets.anchor(d, ('coat', 'walk', 0, 's'), 'giant')
        self.assertEqual(ground, [round(32 * 4.125 - 5 + sheets.HAIR, 4), round(66 * 4.125 - 7 + sheets.HAIR, 4)])
        self.assertEqual(sheets.anchor(d, ('st_lantern', 'level', 0, 's'), 'any'), at)
        self.assertEqual(sheets.anchor(d, ('st_lantern', 'down', 0, 's'), 'any'), [round(v * 3 - c + sheets.HAIR, 4) for v, c in zip((32, 66), (5, 7))], 'what is put down stands on the ground')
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


class People(unittest.TestCase):
    """Somebody by a seed."""
    def test_a_seed_is_one_person_in_any_process(self):
        code = f'import sys; sys.path.insert(0, {str(PEOPLE)!r}); import crowd; print(crowd.cases(), [crowd.someone(b, n) for b in crowd.bodies.BODIES for n in range(20)])'
        said = {subprocess.run([sys.executable, '-B', '-c', code], env={**os.environ, 'PYTHONHASHSEED': n}, capture_output=True, text=True, check=True).stdout for n in ('1', '2')}
        self.assertEqual(len(said), 1)

    def test_the_cases_are_two_hundred(self):
        its = crowd.cases()
        self.assertEqual({b: sum(c[0] == b for c in its) for b in bodies.BODIES}, {b: 40 if b == 'man_lean' else 32 for b in bodies.BODIES})
        self.assertTrue(all(w['move'] == 'stand' and w['state'] == 'held' for _, _, _, w in its[:16]), 'the sheet\'s sixteen stand')
        self.assertEqual(len({str(c) for c in its}), 200)


class Search(unittest.TestCase):
    """`places.py`'s search, over people made up for it."""
    KINDS = (('smock', '', 's', 1, 0), ('rig', '', 's', 1, 0), ('hood', '', 's', 1, 0))

    def learned(self, *folk):
        """What is found for some people, each (how many of them, the pictures they show, {a pair, the lower first: its texels})."""
        pics = places.Pictures.__new__(places.Pictures)
        pics.sort({kind: [('man_lean', (kind[0], *turn, 's')) for turn in turns] for kind, turns in zip(self.KINDS, ((('walk', 0), ('walk', 1)), (('level', 0), ('bent', 0)), (('up', 0), ('bowed', 0))))})
        self.assertEqual([(len(pics.classes), len(pics.turns), len(pics))], [(3, 6, 6)])
        many, its, pair_, low, high, much = ([] for _ in range(6))
        for count, shown, pairs in folk:
            for _ in range(count):
                low += [len(its) + shown.index(a) for a, _ in pairs]
                high += [len(its) + shown.index(b) for _, b in pairs]
                much += pairs.values()
                many.append(len(shown)), pair_.append(len(pairs))
                its += shown
        was, places.PICS = places.PICS, pics
        try:
            s = places.learn(places.People([tuple(np.array(v, np.int32) for v in (many, its, pair_, low, high, much))]), lambda *_, **__: None)
            self.assertFalse(s.wrong().any())
            return s.place[:3].tolist(), {x: [(s.place[n], names) for n, names in rows] for x, rows in s.rows.items()}
        finally:
            places.PICS = was

    def test_what_is_always_under_has_the_lower_place_and_no_row(self):
        place, rows = self.learned((50, [0, 2], {(2, 0): 40}), (50, [1, 3, 4], {(3, 1): 40, (1, 4): 12}))
        self.assertEqual((rows, place[1] < place[0] < place[2]), ({}, True))

    def test_what_changes_sides_has_a_row_by_what_shows_then(self):
        place, rows = self.learned((300, [0, 2], {(0, 2): 40}), (200, [0, 2, 4], {(2, 0): 40, (0, 4): 30, (2, 4): 30}))
        self.assertEqual(sum(map(len, rows.values())), 1)
        (x, [(at, names)]), = rows.items()
        self.assertIn(x, (0, 1))
        self.assertIn(names, ([2], [3 + 4], [9 + 4]), 'the class, or the one turn or picture of it that is ever shown')
        self.assertTrue(place[0] < place[1])
        self.assertTrue(at < place[0] if x == 1 else at > place[1])

    def test_a_few_texels_wrong_are_not_worth_a_row(self):
        with self.assertRaises(AssertionError):                                  # somebody is left with a pair the wrong way about
            self.learned((300, [0, 2], {(0, 2): 40}), (1, [0, 2, 4], {(2, 0): 4}))


class Written(unittest.TestCase):
    """`places.json`, and the cases the game's tests read."""
    def test_both_are_what_their_sources_make(self):
        store.current()
        self.assertEqual(places.written().key, places.key(), 'run tools/people/places.py')
        self.assertEqual(json.loads(cases.OUT.read_text())['key'], cases.key(), 'run tools/people/cases.py')

    def test_at_most_two_cases_have_a_pair_the_wrong_way_about(self):
        its = json.loads(cases.OUT.read_text())['people']
        self.assertEqual(len(its), 200)
        self.assertLessEqual(sum('other_way' in p for p in its), places.MAY_MISS)
        for p in its:
            self.assertEqual(len(p['list']), len(p['over']))
            self.assertTrue(all(a in p['over'][b] for a, b in p.get('other_way', ())))


class Families(unittest.TestCase):
    """`library.py`, the family files and what the game is told, each held to the others."""
    @classmethod
    def setUpClass(cls):
        store.current()
        cls.files = {p.stem: json.loads(p.read_text()) for p in sorted((TOOLS / 'families').glob('people_*.json'))}

    def test_every_piece_is_in_one_family(self):
        self.assertEqual(sorted(hp for f in library.FAMILIES for hp in library.pieces(f, tuple(bodies.BODIES))), sorted(store.pieces_of()))

    def test_a_file_has_what_its_family_is_drawn_from(self):
        self.assertEqual(set(self.files), {f for f in library.FAMILIES if library.pieces(f) or f == library.ORDERS})
        for name, its in self.files.items():
            models = sorted({f'tools/people/models/{p.name}' for _, q in library.pieces(name) for p in store.files_of(q) if p.parent.name == 'models'}) or ['tools/people/models/*.py']
            self.assertEqual(its['inputs'], ['tools/people/*.py', 'tools/people/*.json', *models, 'tools/house.py', 'tools/toolkit/*.py'], name)
            self.assertEqual((its['builder'], its['texels']), (['python3', '-B', 'tools/people/build.py', '--out', '{out}'], 3), name)
            self.assertEqual(its.get('uses', []), [f for f in library.FAMILIES if library.pieces(f)] if name == library.ORDERS else [], name)

    def test_every_row_is_some_entrys(self):
        self.assertEqual(set(dress.rows()) - set(dress.entries()), set())

    def test_the_tags_are_the_games(self):
        said = json.loads((TOOLS.parent / 'assets' / 'data' / 'tags.json').read_text())
        self.assertEqual([t for t in said if t.startswith('arms.')], list(dress.TAGS))


class Library(unittest.TestCase):
    """What needs every picture drawn."""
    @classmethod
    def setUpClass(cls):
        said = store.current()
        if any(v.split()[1] != '0' for v in said.values()):
            raise unittest.SkipTest('the library is not drawn here: ' + ', '.join(v.strip() for v in said.values()))

    def rolled(self, many):
        """The cases, and others."""
        yield from crowd.cases()
        for body in bodies.BODIES:
            for n in range(many):
                look, facing, w = crowd.someone(body, 5 * crowd.NOBODYS + n)
                yield body, look, facing, {k: v for k, v in w.items() if k != 'beat'}

    def test_the_game_dresses_people_as_the_painter_does(self):
        game, of = None, None
        for body, look, facing, w in self.rolled(60):
            if of != body:
                game, of = dress.Game((body,)), body
            self.assertEqual(dress.differs(look, facing, game, **w), [], (body, look, facing, w))

    def test_a_familys_scene_shows_all_it_has(self):
        """On somebody, in pictures of the size their people ask for."""
        game = dress.Game(library.BUILT)
        for family in filter(library.pieces, library.FAMILIES):
            shown, shots = set(), {its['name']: its['render'] for its in json.loads((TOOLS / 'families' / f'{family}.json').read_text())['scenes']}
            self.assertEqual([*shots], [p.stem for p in scene.scenes(family)], family)
            for file in scene.scenes(family):
                them, shot = [e['components'] for e in json.loads(file.read_text())['entities']], shots[file.stem]
                self.assertEqual((shot[shot.index('--scene') + 1], shot[shot.index('--size') + 1]), (f'tools/families/{family}/{file.name}', '%dx%d' % scene.size(len(them))))
                for its in them:
                    body = its['pieces']['build']
                    clip, facing = its['animation']['id'].removeprefix(f'p_{body}_').rsplit('_', 1)
                    seen, missing = dress.kit(dict(body=body, clip=clip, facing=facing, frame=0, wear=its['pieces']['wear'], tags=its['tags']), game)
                    self.assertEqual(missing, [], family)
                    shown |= {(game.of[n][0], game.of[n][1][0]) for n in seen if game.drawn(n)['img'][..., 3].any()}
            self.assertEqual({p for home, p in {*library.pieces(family)} - shown if scene.seen(home, p) and (family in library.WHOLE or '_woman' not in p)}, set(), f'{family}: run tools/people/scene.py')

    def test_the_rows_say_by_name_what_they_say_by_class(self):
        number, pairs = places.at_once()
        told = places.written().rows()
        for body, look, facing, w in self.rolled(60):
            places.see_of(body)
            its, _ = places.stand(body, look, facing, w)
            self.assertEqual(len(set(places.PICS.kind[its].tolist())), len(its), 'two that share a place')
            named = [places.PICS.names[i] for i in its]
            turns = np.array([number[places.turn_of(job)] for _, job in named])
            self.assertTrue(np.isin(turns[:, None] * len(number) + turns, pairs).all(), (body, look, facing, w))
            at = [next((place for place, others in told.get(n, ()) if not {*others}.isdisjoint(named)), places.written().place(*n)) for n in named]
            self.assertEqual(sorted(range(len(its)), key=at.__getitem__), places.in_places(its), (body, look, facing, w))


if __name__ == '__main__':
    unittest.main()
