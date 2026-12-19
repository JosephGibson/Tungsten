"""The grey box's stand-in sprites: flat shapes that tell each kind apart.

The `skeleton`, `town` and `outside` families build their sprites here
until the art steps draw them, so a tester can read the screen: each room's
ground is a plain diamond of its cell with a faint rim, its wall a block of
three flat faces, the Sexton a dark hooded robe with a gold stole, a
townsperson a russet tunic over legs, and the town's lamp, cot, refectory
board and engine each a few boxes in their own colours; outside, a gaunt is
bone-pale with long red-clawed arms, a raider a rust coat behind a long
gun, a slug a pale round, a salvage cache a teal crate and the remains a
shrouded body. They are not art: no direction holds them and an art step
replaces each one whole.

Every pixel is clear or opaque and no pattern is finer than a face, so
nothing shimmers as the camera moves, which a checker of 4 px squares did
on every pixel of the screen. A ground diamond is sampled at its pixels'
middles, which gives rows 2, 6, 10 ... 62 px wide: neighbours meet with no
gap and no overlap. Each run checks that, each sprite's size and that a
standing sprite's lowest row is drawn, and writes nothing when one fails.

    python3 -B tools/placeholders.py                 # write assets/sprites/
    python3 -B tools/placeholders.py --out DIR town  # one family, to DIR

It is the builder of the three families (`tools/families/skeleton.json`,
`town.json`, `outside.json`), which `tungsten asset build` runs with the
family's name.
"""

import argparse
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit import png  # noqa: E402
from toolkit.shapes import box, circle, polygon, render  # noqa: E402

SPRITES = pathlib.Path(__file__).resolve().parent.parent / 'assets' / 'sprites'


def both(first, second):
    """Where both shapes are."""
    return lambda x, y: first(x, y) and second(x, y)


def rgb(text):
    """`#rrggbb` as an opaque colour."""
    return tuple(int(text[i:i + 2], 16) for i in (1, 3, 5)) + (255,)


def diamond(top=0):
    """A cell's 64 x 32 diamond, its top corner at row `top`."""
    return polygon((32, top), (64, top + 16), (32, top + 32), (0, top + 16))


def ground(fill, rim):
    """A cell's diamond in `fill`, its two near edges one row of `rim`."""
    return 64, 32, [
        (diamond(), rgb(rim)),
        (both(diamond(), diamond(-1)), rgb(fill)),
    ]


def wall(top, left, right, rim):
    """A block one cell high on a cell's diamond: its top and two faces."""
    return 64, 64, [
        (polygon((0, 16), (32, 32), (32, 64), (0, 48)), rgb(left)),
        (polygon((32, 32), (64, 16), (64, 48), (32, 64)), rgb(right)),
        (diamond(), rgb(rim)),
        (both(diamond(), diamond(-1)), rgb(top)),
    ]


def sexton():
    """A hooded robe to the ground with a gold stole, his feet at row 47."""
    line, robe, hood = rgb('#14161f'), rgb('#343b5c'), rgb('#232840')
    head = circle(16, 10.5, 5.5)
    cloth = polygon((10, 17), (22, 17), (25.5, 47), (6.5, 47))
    return 32, 48, [
        (polygon((9, 16), (23, 16), (27, 48), (5, 48)), line),
        (cloth, robe),
        (both(cloth, box(8, 29, 24, 31)), rgb('#8a6f2a')),
        (box(15, 17, 17, 44), rgb('#d2a83c')),
        (circle(16, 10.5, 6.5), line),
        (head, rgb('#d8b08c')),
        (both(head, lambda x, y: y < 9 or abs(x - 16) > 3.6), hood),
    ]


def person():
    """A russet tunic over two legs, bare-headed, the feet at row 47."""
    line, legs = rgb('#2a1c12'), rgb('#4a3b2e')
    head = circle(16, 10.5, 5.5)
    return 32, 48, [
        (box(10, 35, 22, 48), line),
        (box(11, 36, 15, 47), legs),
        (box(17, 36, 21, 47), legs),
        (polygon((9, 16), (23, 16), (25, 39), (7, 39)), line),
        (polygon((10, 17), (22, 17), (24, 38), (8, 38)), rgb('#a8683a')),
        (box(9, 28, 23, 30), rgb('#6e4222')),
        (circle(16, 10.5, 6.5), line),
        (head, rgb('#d8b08c')),
        (both(head, lambda x, y: y < 8.5), rgb('#3a2a1e')),
    ]


def lamp():
    """A lantern on a post, its foot at row 31."""
    iron = rgb('#32353c')
    return 16, 32, [
        (box(4, 29, 12, 32), iron),
        (box(7, 10, 9, 30), iron),
        (box(3, 1, 13, 11), iron),
        (box(5, 3, 11, 9), rgb('#e8c15a')),
    ]


def cot():
    """A bed seen from its side: a pillow, linen and a red blanket."""
    return 32, 16, [
        (box(1, 2, 31, 16), rgb('#4a3826')),
        (box(2, 3, 30, 12), rgb('#b9b4a4')),
        (box(11, 3, 30, 12), rgb('#7d2f2f')),
        (box(3, 4, 9, 11), rgb('#e2ded0')),
    ]


def board():
    """A long table seen from its side, three plates on it."""
    plate = rgb('#d9d4c4')
    return 64, 24, [
        (box(4, 18, 8, 24), rgb('#4a341e')),
        (box(56, 18, 60, 24), rgb('#4a341e')),
        (box(1, 3, 63, 20), rgb('#3c2816')),
        (box(2, 16, 62, 19), rgb('#684828')),
        (box(2, 4, 62, 16), rgb('#966c3e')),
        (circle(14, 10, 2.6), plate),
        (circle(32, 10, 2.6), plate),
        (circle(50, 10, 2.6), plate),
    ]


def engine():
    """An iron block on a plinth: a copper boiler, a lit mouth and a stack,
    its foot at row 55, the middle of the plinth."""
    line, iron = rgb('#14161a'), rgb('#3b3f45')
    return 48, 64, [
        (polygon((24, 46), (46, 55), (24, 64), (2, 55)), rgb('#2b2e33')),
        (box(25, 2, 37, 21), line),
        (box(26, 3, 36, 7), rgb('#55595f')),
        (box(27, 7, 35, 21), iron),
        (box(7, 19, 41, 57), line),
        (box(8, 20, 40, 56), iron),
        (box(11, 24, 37, 44, 5), rgb('#b07a34')),
        (box(11, 31, 37, 33), rgb('#8a5c26')),
        (box(11, 37, 37, 39), rgb('#8a5c26')),
        (box(18, 46, 30, 54, 2), rgb('#e8742a')),
        (box(20, 48, 28, 53), rgb('#fabe50')),
    ]


def gaunt():
    """A bone-pale thing, thin and stooped, its long arms ending in red
    claws, two red eyes in its head, its feet at row 47."""
    line, hide, red = rgb('#1c1a16'), rgb('#cfc9b4'), rgb('#b02a2a')
    return 32, 48, [
        (box(11, 30, 21, 48), line),
        (box(12, 31, 15, 47), hide),
        (box(17, 31, 20, 47), hide),
        (polygon((10, 14), (22, 14), (20, 33), (12, 33)), line),
        (polygon((11, 15), (21, 15), (19, 32), (13, 32)), hide),
        (box(4, 15, 10, 43), line),
        (box(22, 15, 28, 43), line),
        (box(5, 16, 9, 37), hide),
        (box(23, 16, 27, 37), hide),
        (box(5, 37, 9, 42), red),
        (box(23, 37, 27, 42), red),
        (circle(16, 9.5, 5.5), line),
        (circle(16, 9.5, 4.5), hide),
        (box(13, 8, 15, 10), red),
        (box(17, 8, 19, 10), red),
    ]


def raider():
    """A rust coat over dark legs, a black mask and a long grey gun held
    across the body, the feet at row 47."""
    line, legs = rgb('#1a1210'), rgb('#2c2622')
    head = circle(16, 10.5, 5.5)
    return 32, 48, [
        (box(10, 35, 22, 48), line),
        (box(11, 36, 15, 47), legs),
        (box(17, 36, 21, 47), legs),
        (polygon((8, 16), (24, 16), (26, 40), (6, 40)), line),
        (polygon((9, 17), (23, 17), (25, 39), (7, 39)), rgb('#8e2f24')),
        (box(2, 24, 30, 29), line),
        (box(3, 25, 29, 28), rgb('#9aa0a6')),
        (circle(16, 10.5, 6.5), line),
        (head, rgb('#d8b08c')),
        (both(head, lambda x, y: y > 10), rgb('#22201e')),
    ]


def slug():
    """A pale round, which a prefab's tint colours."""
    return 8, 8, [
        (circle(4, 4, 3.6), rgb('#3a3226')),
        (circle(4, 4, 2.6), rgb('#f4ecc8')),
    ]


def salvage():
    """A teal crate with a pale strap, seen from its side."""
    return 16, 16, [
        (box(1, 3, 15, 15), rgb('#12302e')),
        (box(2, 4, 14, 14), rgb('#2f7d78')),
        (box(7, 4, 9, 14), rgb('#d9d4c4')),
        (box(2, 7, 14, 8), rgb('#1f5a56')),
    ]


def remains():
    """A body lying in its shroud, bound once across the middle."""
    return 32, 16, [
        (box(1, 4, 31, 14, 5), rgb('#2a2620')),
        (box(2, 5, 30, 13, 4), rgb('#b9b4a4')),
        (circle(7, 9, 3), rgb('#dcd6c4')),
        (box(15, 5, 18, 13), rgb('#6e6a5e')),
    ]


# Each family's sprites: its name, its drawing and whether it stands on its
# lowest row.
FAMILIES = {
    'skeleton': {
        'sexton': (sexton, True),
        'person': (person, True),
        'town_ground': (lambda: ground('#70747a', '#5c6066'), False),
        'town_wall': (lambda: wall('#8c9198', '#5a5e66', '#474a52', '#7a7f86'), False),
        'town_blight': (lambda: ground('#4b3653', '#3a2941'), False),
        'site_ground': (lambda: ground('#6f6b4e', '#5b573f'), False),
        'site_wall': (lambda: wall('#8f8862', '#5e5a43', '#4a4735', '#7c7655'), False),
    },
    'town': {
        'lamp': (lamp, True),
        'cot': (cot, False),
        'board': (board, False),
        'engine': (engine, True),
    },
    'outside': {
        'gaunt': (gaunt, True),
        'raider': (raider, True),
        'slug': (slug, False),
        'salvage': (salvage, False),
        'remains': (remains, False),
    },
}


def opaque(row):
    """Which of a row's pixels are drawn."""
    return [row[i + 3] == 255 for i in range(0, len(row), 4)]


def problem(name, stands, image):
    """What is wrong with a drawn sprite, `None` when nothing is: a pixel
    neither clear nor opaque, a standing sprite with an empty lowest row, a
    ground diamond whose rows would not meet their neighbours'."""
    width, _height, rows = image
    for y, row in enumerate(rows):
        if any(row[i] not in (0, 255) for i in range(3, len(row), 4)):
            return f'{name}: row {y} holds a pixel neither clear nor opaque'
    if stands and not any(opaque(rows[-1])):
        return f'{name}: its lowest row is empty, so it would not stand on it'
    if name.endswith('_ground'):
        for y, row in enumerate(rows):
            drawn = opaque(row)
            run = 4 * min(y, 31 - y) + 2
            left = (width - run) // 2
            if drawn != [left <= x < left + run for x in range(width)]:
                return f'{name}: row {y} is not the diamond\'s {run} px'
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=SPRITES,
                        help='the folder to write, assets/sprites/ by default')
    parser.add_argument('families', nargs='*', metavar='family',
                        help=f'the families to draw, of {", ".join(FAMILIES)}; '
                             'every one by default')
    args = parser.parse_args()
    unknown = [name for name in args.families if name not in FAMILIES]
    if unknown:
        parser.error(f'no family {", ".join(unknown)}')
    images = {}
    for family in args.families or FAMILIES:
        for name, (draw, stands) in FAMILIES[family].items():
            width, height, layers = draw()
            image = (width, height, render(width, height, layers, grid=1))
            wrong = problem(name, stands, image)
            if wrong:
                print(f'placeholders: {wrong}', file=sys.stderr)
                return 1
            images[name] = image
    args.out.mkdir(parents=True, exist_ok=True)
    for name, image in images.items():
        (args.out / f'{name}.png').write_bytes(png.encode(*image))
    print(f'wrote {len(images)} sprites to {args.out}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
