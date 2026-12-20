"""The house style's tests: `house.py`'s ramps against `direction.md`, and
each family file's `palette` against the ramps.

    python3 -B -m unittest discover -s tools -p 'test_*.py'
"""
import json
import pathlib
import re
import sys
import unittest

sys.dont_write_bytecode = True
TOOLS = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import house  # noqa: E402

# A ramp's line under the direction's Palette line: its name in bold, then
# its colours in backticks, darkest first.
RAMP_LINE = re.compile(r'^  - \*\*(\w+)\*\* ((?:`#[0-9a-f]+` ?)+):', re.M)


def direction_ramps():
    """The direction's ramps as `{name: [colour, ...]}`, in its order."""
    text = (TOOLS / 'direction.md').read_text(encoding='utf-8')
    return {m[1].lower(): re.findall(r'#[0-9a-f]+', m[2]) for m in RAMP_LINE.finditer(text)}


class House(unittest.TestCase):
    def test_the_ramps_are_the_directions_palette_line(self):
        written = direction_ramps()
        shade = written.pop('shade', None)
        self.assertEqual(list(written), list(house.RAMPS), 'the ramps and their order')
        for name, colours in written.items():
            self.assertEqual(colours, list(house.RAMPS[name]), name)
            self.assertTrue(all(re.fullmatch(r'#[0-9a-f]{6}', c) for c in colours), name)
        self.assertEqual(shade, [house.SHADE])
        self.assertEqual(house.palette(*house.RAMPS, 'shade'),
                         [c for colours in written.values() for c in colours] + shade)

    def test_each_family_palette_is_whole_ramps_in_the_directions_order(self):
        for path in sorted((TOOLS / 'families').glob('*.json')):
            family = json.loads(path.read_text(encoding='utf-8'))
            if 'palette' not in family:
                continue
            listed = family['palette']
            names = [name for name in house.RAMPS if house.RAMPS[name][0] in listed]
            if house.SHADE in listed:
                names.append('shade')
            with self.subTest(family=path.stem):
                self.assertTrue(names, 'a palette holds a ramp of the direction')
                self.assertEqual(listed, house.palette(*names))


if __name__ == '__main__':
    unittest.main()
