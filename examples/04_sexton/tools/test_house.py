"""The house style's tests: `house.py`'s ramps against `direction.md`, each
family file's `palette` against the ramps, and the source of `house.py` and
of every other script here that draws on numpy against the plan's
determinism rule.

    python3 -B -m unittest discover -s tools -p 'test_*.py'
"""
import ast
import json
import pathlib
import re
import sys
import unittest

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import house  # noqa: E402
from test_toolkit import UNRULY  # noqa: E402

# A ramp's line under one of the direction's three palettes: its name in bold,
# then its colours in backticks, darkest first.
RAMP_LINE = re.compile(r'^  - \*\*(\w+)\*\* ((?:`#[0-9a-f]+` ?)+):', re.M)


def direction_ramps():
    """The direction's ramps as `{name: [colour, ...]}`, in its order."""
    text = (TOOLS / 'direction.md').read_text(encoding='utf-8')
    return {m[1].lower(): re.findall(r'#[0-9a-f]+', m[2]) for m in RAMP_LINE.finditer(text)}


# The toolkit's modules on numpy.
NUMPY = [['toolkit', name] for name in ('vec', 'sdf', 'ink', 'flat')]


def on_numpy(source):
    """Whether a script imports numpy, or one of the toolkit's modules that
    do, in any form of import."""
    for node in ast.walk(ast.parse(source)):
        if isinstance(node, ast.Import):
            names = [alias.name for alias in node.names]
        elif isinstance(node, ast.ImportFrom) and node.module:
            names = [node.module] + [f'{node.module}.{alias.name}' for alias in node.names]
        else:
            continue
        if any(name.split('.')[0] == 'numpy' or name.split('.')[:2] in NUMPY for name in names):
            return True
    return False


class House(unittest.TestCase):
    def test_the_ramps_are_the_directions_palettes(self):
        written = direction_ramps()
        shade = written.pop('shade', None)
        self.assertEqual(list(written), [*house.RAMPS, *house.PEOPLE], 'the ramps and their order')
        for name, colours in written.items():
            self.assertEqual(colours, list(house.ramp(name)), name)
            self.assertTrue(all(re.fullmatch(r'#[0-9a-f]{6}', c) for c in colours), name)
        self.assertEqual(shade, [house.SHADE])
        self.assertEqual(house.palette(*written, 'shade'),
                         list(dict.fromkeys(c for colours in written.values() for c in colours)) + shade)

    def test_the_ramps_and_what_glows(self):
        self.assertEqual(list(house.RAMPS), ['soot', 'brass', 'verdigris', 'bone', 'flesh', 'rust', 'amber',
                                             'gaze', 'oxblood', 'gunmetal', 'cyan', 'cabinet', 'candlelit',
                                             'glasslit', 'glass', 'paper', 'foxed', 'picked', 'print', 'worn',
                                             'red', 'tallow', 'flame', 'relief'])
        self.assertEqual(house.GLOW, {'amber': ('#e0861a', '#ffb84a', '#ffe2a0'),
                                      'gaze': ('#5f8fb8', '#a4cde6', '#e4f4ff'),
                                      'cyan': ('#0c86a0', '#2ccbe6', '#a8f6ff')})

    def test_the_house_and_the_scripts_on_numpy_keep_to_the_rule(self):
        # The tests hold the rule's own examples; a 1x builder, pure Python,
        # joins once its family's step draws it on `sdf` and `ink`.
        # The people's painter shares its arrays from file to file, so all of it
        # is read, whatever a file imports.
        scanned = [path for path in sorted(TOOLS.glob('*.py')) if not path.name.startswith('test_')
                   and (path.name == 'house.py' or on_numpy(path.read_text(encoding='utf-8')))]
        scanned += sorted((TOOLS / 'people').rglob('*.py'))
        self.assertIn(TOOLS / 'house.py', scanned)
        self.assertIn(TOOLS / 'people' / 'exact.py', scanned)
        for path in scanned:
            self.assertEqual(UNRULY.findall(path.read_text(encoding='utf-8')), [], path.name)
        for source in ('import numpy as np', 'from numpy import sqrt', 'from toolkit import (\n    png,\n    sdf)',
                       'from toolkit.ink import Material', 'import toolkit.sdf', 'from toolkit import flat',
                       'from toolkit.vec import unit'):
            self.assertTrue(on_numpy(source), source)
        for source in ('from toolkit import colour, trace', 'import house', 'from toolkit.trace import View'):
            self.assertFalse(on_numpy(source), source)

    def test_each_family_palette_is_whole_ramps_in_the_directions_order(self):
        for path in sorted((TOOLS / 'families').glob('*.json')):
            family = json.loads(path.read_text(encoding='utf-8'))
            if 'palette' not in family:
                continue
            listed = family['palette']
            names = [name for name, colours in (house.RAMPS | house.PEOPLE).items() if set(colours) <= set(listed)]
            if house.SHADE in listed:
                names.append('shade')
            with self.subTest(family=path.stem):
                self.assertTrue(names, 'a palette holds a ramp of the direction')
                self.assertEqual(listed, house.palette(*names))


if __name__ == '__main__':
    unittest.main()
