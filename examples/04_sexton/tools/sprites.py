"""The gem's shapes, which `icon.py` draws the game's Windows icon from.

The template's other sprites went with its sample, and this file builds no
family: the game's sprites are the stand-ins `placeholders.py` draws until
its art steps draw them. The gem stays while the icon is the gem's; a game
that draws its icon otherwise draws it in `icon.py` and drops this file.
"""
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit.shapes import circle, polygon  # noqa: E402


def gem():
    """A gold diamond, its crown lit and its right side shaded."""
    return 20, 20, [
        (polygon((10, 0.8), (18.6, 7.2), (10, 19.2), (1.4, 7.2)), (110, 72, 12, 255)),
        (polygon((10, 2.4), (16.8, 7.4), (10, 17.2), (3.2, 7.4)), (255, 196, 56, 255)),
        (polygon((10, 2.4), (16.8, 7.4), (3.2, 7.4)), (255, 226, 120, 255)),
        (polygon((10, 7.4), (16.8, 7.4), (10, 17.2)), (226, 150, 34, 255)),
        (circle(7.4, 5.6, 1.1), (255, 252, 230, 255)),
    ]
