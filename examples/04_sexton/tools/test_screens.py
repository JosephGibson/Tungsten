"""`screens.py`'s test: a model seen through its `View` against the toolkit's
own iso trace, which the prints of the Sexton and the signs cut from his
model stand on. Skipped where numpy is missing, as `sdf`'s are.

    python3 -B -m unittest discover -s tools -p 'test_*.py'
"""
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from test_toolkit import lamp, np  # noqa: E402

if np is not None:
    import screens  # noqa: E402
    from toolkit import sdf  # noqa: E402


@unittest.skipIf(np is None, 'screens needs numpy')
class Views(unittest.TestCase):
    def test_a_view_by_the_iso_axes_traces_as_the_model_alone(self):
        model = lamp()
        view = screens.View(model, (0.0, 0.0, 0.0), sdf.RIGHT, sdf.DOWN, sdf.TOWARD, 1.0)
        plain, seen = (sdf.trace(m, (24, 32), (12, 24)) for m in (model, view))
        self.assertTrue(plain.hit.any())
        self.assertTrue((seen.hit == plain.hit).all() and (seen.part == plain.part).all())
        self.assertLess(float(np.abs(seen.point - plain.point).max()), 1e-6)


if __name__ == '__main__':
    unittest.main()
