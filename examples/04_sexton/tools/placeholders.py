"""The grey box's stand-in sprites: flat shapes that tell each kind apart.

The `skeleton`, `town` and `outside` families build their sprites here
until the art steps draw them, so a tester can read the screen: the site's
ground and the town's blighted ground are plain diamonds of a cell with a
faint rim, the site's wall a block of three flat faces, a townsperson a
russet tunic over legs, and the town's cot and refectory board each a few
boxes in their own colours; outside, a starveling is bone-pale with long
red-clawed arms, a raider a rust coat behind a long gun, a slug a pale
round, a salvage cache a teal crate and the remains a shrouded body, and
beside them lie what his skills send: a nail, a pellet, a flare, the
hallowed ground, a pit and a body up in its shroud. The `ui_skills` family
is the signs of the skills Step 18 draws, two letters each. They are not
art: no direction holds them and an art step replaces each one whole.

Every pixel is clear or opaque and no pattern is finer than a face, so
nothing shimmers as the camera moves, which a checker of 4 px squares did
on every pixel of the screen. The cells' stand-ins, the two grounds and the
wall, are drawn at three texels a px, as the tileset shows its tiles, so
each stands where it stood at one: a ground diamond is sampled at its
texels' middles, which gives rows 2, 6, 10 ... 190 texels wide, and
neighbours meet with no gap and no overlap. Each run checks that, that
every texel is clear or opaque and that a standing sprite's lowest row is
drawn, and writes nothing when one fails.

    python3 -B tools/placeholders.py                 # write assets/sprites/
    python3 -B tools/placeholders.py --out DIR town  # one family, to DIR

It is the builder of the four families (`tools/families/skeleton.json`,
`town.json`, `outside.json`, `ui_skills.json`), which `tungsten asset build` runs with the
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
TEXELS = 3  # a cell's stand-in's texels a px, the tileset's


def both(first, second):
    """Where both shapes are."""
    return lambda x, y: first(x, y) and second(x, y)


def rgb(text):
    """`#rrggbb` as an opaque colour."""
    return tuple(int(text[i:i + 2], 16) for i in (1, 3, 5)) + (255,)


def at_texels(width, height, layers):
    """A drawing of `width` x `height` px at `TEXELS` texels a px, each
    shape read at its texels' middles."""
    return width * TEXELS, height * TEXELS, [
        (lambda x, y, shape=shape: shape(x / TEXELS, y / TEXELS), colour) for shape, colour in layers]


def diamond(top=0):
    """A cell's 64 x 32 px diamond, its top corner at row `top`."""
    return polygon((32, top), (64, top + 16), (32, top + 32), (0, top + 16))


def ground(fill, rim):
    """A cell's diamond in `fill`, its two near edges a px of `rim`."""
    return at_texels(64, 32, [
        (diamond(), rgb(rim)),
        (both(diamond(), diamond(-1)), rgb(fill)),
    ])


def wall(top, left, right, rim):
    """A block one cell high on a cell's diamond: its top and two faces."""
    return at_texels(64, 64, [
        (polygon((0, 16), (32, 32), (32, 64), (0, 48)), rgb(left)),
        (polygon((32, 32), (64, 16), (64, 48), (32, 64)), rgb(right)),
        (diamond(), rgb(rim)),
        (both(diamond(), diamond(-1)), rgb(top)),
    ])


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


def starveling():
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


def gleaner():
    """A small thing bent double under a sack, its fingers to the ground, its
    feet at row 31."""
    line, hide, sack = rgb('#1c1a16'), rgb('#a8966e'), rgb('#4e4230')
    return 32, 32, [
        (circle(19, 13, 9.5), line),
        (circle(19, 13, 8.5), sack),
        (box(17, 4, 20, 9), rgb('#2f7d78')),
        (box(10, 20, 22, 32), line),
        (box(11, 21, 15, 31), hide),
        (box(17, 21, 21, 31), hide),
        (box(3, 17, 8, 32), line),
        (box(4, 18, 7, 31), hide),
        (circle(9, 14, 5.5), line),
        (circle(9, 14, 4.5), hide),
    ]


def hush():
    """A tall one in a bell of rags with no arms and a slit for a face, its
    hem at row 47."""
    line, rag = rgb('#16161a'), rgb('#6a6672')
    return 32, 48, [
        (polygon((12, 2), (20, 2), (29, 48), (3, 48)), line),
        (polygon((13, 3), (19, 3), (28, 47), (4, 47)), rag),
        (polygon((15, 14), (17, 14), (21, 47), (11, 47)), rgb('#4c4954')),
        (box(12, 6, 20, 10), line),
    ]


def gloam():
    """A low dark thing on four legs, broad and flat, its feet at row 23."""
    line, hide = rgb('#0c0a10'), rgb('#2c2734')
    return 48, 24, [
        (box(6, 12, 12, 24), line), (box(36, 12, 42, 24), line),
        (box(17, 14, 22, 24), line), (box(27, 14, 32, 24), line),
        (box(3, 4, 45, 18, 7), line),
        (box(4, 5, 44, 17, 6), hide),
        (box(10, 7, 38, 10, 2), rgb('#3c3546')),
    ]


def eyes(width, *lit):
    """What of a foe shows in the dark: `lit` boxes, each its corners and its
    colour, on a clear cell `width` across and 8 high."""
    return width, 8, [(box(*corners), rgb(ink)) for *corners, ink in lit]


def ring(width, height, ink, thick):
    """A ring lying on the ground, `thick` pixels wide across."""
    def disc(inset):
        return lambda x, y: ((x - width / 2) / (width / 2 - inset)) ** 2 + (
            (y - height / 2) / (height / 2 - inset / 2)) ** 2 < 1
    whole, hole = disc(0), disc(thick)
    return width, height, [(lambda x, y: whole(x, y) and not hole(x, y), rgb(ink))]


def raider():
    """A rust coat over dark legs, a black mask and a long grey gun held
    across the body, a lantern at his hip, the feet at row 47."""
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
        (box(22, 31, 28, 39), line),
        (box(23, 33, 27, 38), rgb('#fff4cc')),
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


def nail():
    """A dark spike with a bright point."""
    return 8, 4, [
        (box(0, 1, 8, 3), rgb('#3a3226')),
        (box(5, 1, 8, 3), rgb('#f4ecc8')),
    ]


def pellet():
    """A pale grain of shot."""
    return 4, 4, [(circle(2, 2, 1.8), rgb('#f4ecc8'))]


def flare():
    """A burning stub: a pale heart in an amber flame."""
    return 12, 12, [
        (circle(6, 6, 5.6), rgb('#c8742a')),
        (circle(6, 6, 3.6), rgb('#ffc868')),
        (circle(6, 6, 1.8), rgb('#fff4cc')),
    ]


def flat(width, height, rim, fill, heart):
    """A disc lying on the ground, `width` x `height`: a rim, its fill and a
    heart half as wide."""
    def disc(share):
        return lambda x, y: ((x - width / 2) / (width / 2 * share)) ** 2 + (
            (y - height / 2) / (height / 2 * share)) ** 2 < 1
    return width, height, [(disc(1), rgb(rim)), (disc(0.94), rgb(fill)), (disc(0.5), rgb(heart))]


def thrall():
    """A body up in its shroud, its arms hanging, its feet at row 47."""
    line, shroud = rgb('#2a2620'), rgb('#b9b4a4')
    return 32, 48, [
        (polygon((8, 13), (24, 13), (26, 48), (6, 48)), line),
        (polygon((9, 14), (23, 14), (25, 47), (7, 47)), shroud),
        (box(8, 28, 24, 31), rgb('#6e6a5e')),
        (circle(16, 9.5, 6.5), line),
        (circle(16, 9.5, 5.5), rgb('#dcd6c4')),
        (box(12, 8, 15, 10), line),
        (box(17, 8, 20, 10), line),
    ]


# What stands for a skill's sign until Step 18 draws it: letters of three by
# five cells, two a sign, in the light of the glass and, dim, in what is left
# of it.
LETTERS = {
    'a': '010101111101101', 'c': '011100100100011', 'e': '111100110100111', 'f': '111100110100100',
    'g': '011100101101011', 'h': '101101111101101', 'i': '111010010010111', 'l': '100100100100111',
    'm': '101111111101101', 'n': '110101101101101', 'o': '010101101101010', 'p': '110101110100100',
    'r': '110101110101101', 's': '011100010001110', 't': '111010010010010', 'v': '101101101101010',
}
SIGNS = {
    'nails': 'na', 'scatter': 'sc', 'flare': 'fl', 'scythe': 'sy', 'spade': 'sp', 'mallet': 'ma',
    'hallow': 'ha', 'toll': 'to', 'vigil': 'vi', 'maw': 'mw', 'rising': 'ri', 'veil': 've',
}
LETTERS |= {'y': '101101010010010', 'w': '101101111111101'}


def sign(letters, ink):
    """A skill's two letters, 42 x 42, each cell five texels."""
    layers = []
    for n, letter in enumerate(letters):
        for at, on in enumerate(LETTERS[letter]):
            if on == '1':
                x, y = 4 + n * 18 + at % 3 * 5, 8 + at // 3 * 5
                layers.append((box(x, y, x + 5, y + 5), rgb(ink)))
    return 42, 42, layers


def hot():
    """The frame of a slot whose part is locked, in the screens' amber, the
    shape of the glass's own three."""
    rim, deep = rgb('#ffb84a'), rgb('#140b04')
    return 62, 74, [
        (box(0, 0, 62, 74, 26), rim), (box(0, 40, 62, 74), rim),
        (box(2, 2, 60, 72, 24), deep), (box(2, 40, 60, 72), deep),
    ]


# Each family's sprites: its name, its drawing and whether it stands on its
# lowest row.
FAMILIES = {
    'skeleton': {
        'person': (person, True),
        'town_blight': (lambda: ground('#4b3653', '#3a2941'), False),
        'site_ground': (lambda: ground('#6f6b4e', '#5b573f'), False),
        'site_wall': (lambda: wall('#8f8862', '#5e5a43', '#4a4735', '#7c7655'), False),
    },
    'town': {
        'cot': (cot, False),
        'board': (board, False),
    },
    'outside': {
        'starveling': (starveling, True),
        'gleaner': (gleaner, True),
        'hush': (hush, True),
        'gloam': (gloam, True),
        'starveling_eyes': (lambda: eyes(12, (2, 3, 5, 6, '#ff5a3c'), (7, 3, 10, 6, '#ff5a3c')), False),
        'gleaner_eyes': (lambda: eyes(12, (0, 3, 2, 5, '#ffb84a'), (4, 3, 6, 5, '#ffb84a')), False),
        'hush_eyes': (lambda: eyes(12, (2, 3, 10, 5, '#f4ecc8')), False),
        'gloam_eyes': (lambda: eyes(32, (2, 2, 5, 5, '#e8e070'), (9, 4, 12, 7, '#e8e070'),
                                    (20, 4, 23, 7, '#e8e070'), (27, 2, 30, 5, '#e8e070')), False),
        'rank_old': (lambda: eyes(12, (2, 2, 4, 6, '#cfc9b4'), (4, 4, 8, 8, '#cfc9b4'), (8, 2, 10, 6, '#cfc9b4')), False),
        'rank_dire': (lambda: eyes(20, (0, 0, 3, 5, '#cfc9b4'), (3, 3, 7, 8, '#cfc9b4'), (8, 0, 12, 8, '#cfc9b4'),
                                   (13, 3, 17, 8, '#cfc9b4'), (17, 0, 20, 5, '#cfc9b4')), False),
        'raider_glint': (lambda: eyes(8, (3, 0, 5, 8, '#fff4cc'), (0, 3, 8, 5, '#fff4cc')), False),
        'hush_ring': (lambda: ring(224, 112, '#f4ecc8', 4), False),
        'raider': (raider, True),
        'slug': (slug, False),
        'salvage': (salvage, False),
        'remains': (remains, False),
        'nail': (nail, False),
        'pellet': (pellet, False),
        'flare': (flare, False),
        'hallow': (lambda: flat(192, 96, '#9ccb95', '#28402c', '#386648'), False),
        'maw': (lambda: flat(160, 80, '#5a2440', '#1a0a14', '#050305'), False),
        'thrall': (thrall, True),
    },
    'ui_skills': {
        f'ui_sign_{skill}{dim}': (lambda letters=letters, ink=ink: sign(letters, ink), False)
        for skill, letters in SIGNS.items()
        for dim, ink in (('', '#dcf2d2'), ('_dim', '#4d7a55'))
    } | {'ui_skill_hot': (hot, False)},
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
    if name.endswith(('_ground', '_blight')):
        for y, row in enumerate(rows):
            drawn = opaque(row)
            run = 4 * min(y, len(rows) - 1 - y) + 2
            left = (width - run) // 2
            if drawn != [left <= x < left + run for x in range(width)]:
                return f'{name}: row {y} is not the diamond\'s {run} texels'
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
