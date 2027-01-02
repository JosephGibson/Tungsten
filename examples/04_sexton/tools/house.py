"""The house style's shared pieces: what every art family's builder draws from.

`direction.md` is the game's direction; this file holds the parts of it a
builder needs as values, so the families share one copy:

- the eleven ramps of its Palette line and the thirteen of its screens'
  palette by name, darkest first (`relief` alone goes three steps to a
  tone), as `#rrggbb` text (`RAMPS`), those of its people's palette
  (`PEOPLE`), and either as (r, g, b) levels (`rgb`) and as a family file's
  `palette` (`palette`), in the direction's order;
- the shade, the one translucent colour, the shadow a figure or a prop lays
  on the ground under it (`SHADE`);
- what glows (`GLOW`), the upper three steps of amber, gaze and cyan, for
  an entry's `emissive_mask`;
- the Choir's sign (`choir_sign`), three upright bars, the middle one
  tallest, under a half ring: the one function that draws it.

`test_house.py` keeps the ramps equal to the direction's three palettes and
holds every family file's `palette` to them, so a colour changes in
`direction.md` and here together, with the art that follows from it. It
also reads this file's source, and every script's here that draws on numpy,
for what the determinism rule refuses: no numpy transcendental, reduction,
product or single-precision array, so a texel repeats on CI's numpy. A
builder imports it as it imports the toolkit, bytecode off first, and its
family lists `tools/house.py` among its inputs, so a change here rebuilds it.
A helper two families use (soot streaks, tallow drips) belongs here; one a
single family uses stays in that family's builder.
"""
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit import colour  # noqa: E402

# The direction's ramps, darkest first, in the order of its Palette line and
# of its screens' palette after it.
RAMPS = {
    'soot': ('#0d0d0f', '#19181c', '#28272c', '#3a383e', '#4f4c52', '#68646a', '#858083', '#a39e9f'),
    'brass': ('#1f1a0e', '#3d3116', '#665021', '#8f7230', '#b89848', '#d9c070'),
    'verdigris': ('#16302b', '#2a5247', '#4a7d6b', '#7fae98'),
    'bone': ('#2b241c', '#54483a', '#857560', '#b3a188', '#d6c8ac', '#efe6cf'),
    'flesh': ('#3a211f', '#6b3f38', '#9b6a59', '#c2937c', '#dbb9a0'),
    'rust': ('#2a0f0c', '#52201a', '#80372a', '#a8563a'),
    'amber': ('#5a2406', '#a04a0c', '#e0861a', '#ffb84a', '#ffe2a0'),
    'gaze': ('#16263a', '#2e4e70', '#5f8fb8', '#a4cde6', '#e4f4ff'),
    'oxblood': ('#1c0709', '#3a0d10', '#5c1418', '#801c1e', '#a02a26'),
    'gunmetal': ('#0d1013', '#161b20', '#20272e', '#2c353e', '#3a4550', '#4c5864', '#617080', '#7d8c9a'),
    'cyan': ('#03222a', '#06485a', '#0c86a0', '#2ccbe6', '#a8f6ff'),
    # The screens', whose steps in `relief` go three to a tone.
    'cabinet': ('#050607', '#07090a', '#0a0c0e', '#0d1012', '#12161a', '#191e23', '#232a31', '#333d47'),
    'candlelit': ('#070504', '#0d0704', '#150c06', '#221308', '#331b0b', '#4a280f', '#643513'),
    'glasslit': ('#050705', '#070b08', '#0a110c', '#0e1811', '#142219', '#1d3123', '#28432f'),
    'glass': ('#040604', '#060906', '#08100b', '#0b1610', '#101f16', '#172c1f', '#203c2a', '#2c5139', '#386648'),
    'paper': ('#3c3324', '#574c38', '#6b5f48', '#7a6d54', '#887a5f', '#94866a', '#a09275'),
    'foxed': ('#090704', '#130f0a', '#1a150e', '#211b12', '#282117', '#30281c', '#393023'),
    'picked': ('#0c1710', '#12241a', '#193324', '#21442f', '#2b573c', '#376c4a', '#4a8560'),
    'print': ('#0a110b', '#122015', '#1b2f20', '#2a4a34', '#3f6e4a', '#5c9463', '#86bb82', '#b4dda6', '#dcf6cf'),
    'worn': ('#1a0d04', '#2c1505', '#4a2208', '#7a3a0a', '#a8560e', '#d07a16', '#f0a030', '#ffc460', '#ffe2a0'),
    'red': ('#1c0808', '#330e0c', '#501712', '#6c2218', '#b0452a', '#d8522c', '#f29a72', '#ffc9b0'),
    'tallow': ('#1a130c', '#2f2518', '#4d3f2b', '#77664a', '#a8946e', '#d3c094', '#f0e2bd'),
    'flame': ('#7a2f08', '#b85a10', '#c86a1c', '#ee9222', '#ffc458', '#fff0c0'),
    'relief': ('#657664', '#dcf2d2', '#edf9e5', '#2f4f35', '#639b69', '#b7d2b5', '#755c27', '#ffb84a', '#fddfa8',
               '#75665a', '#ffd0bc', '#fdeadb', '#25402c', '#4d7a55', '#adc3ac', '#75402a', '#ff7a50', '#fdc3aa',
               '#754733', '#ff8a66', '#fdcab4', '#15281d', '#2a4634', '#9dac9e', '#0a0603', '#1f160b', '#5b4c33'),
}
# The people's, a list of their own: a picture of the people is known by every
# ramp of `RAMPS` that its model speaks of (`people/store.py`), so a name more
# there would draw thousands of them again. Some share a colour or a few.
PEOPLE = {
    'leather': ('#120c08', '#23170f', '#382618', '#523824', '#6e4d33', '#8d6748'),
    'linen': ('#1f1b17', '#3a342d', '#5b5347', '#7d7363', '#a09480', '#c4b8a0'),
    'undyed': ('#26262b', '#45454b', '#68676b', '#8e8b8b', '#b5b0aa', '#dbd5ca'),
    'metal': ('#1b1b1e', '#38373b', '#5e5c60', '#8b8888', '#bab5af', '#e8e2d8'),
    'ceramic': ('#0a0a0b', '#141416', '#212123', '#323235', '#4a4a4d', '#6d6c6e', '#a09e9c'),
    'law': ('#240806', '#4a100c', '#7e1e14', '#aa3120', '#d05338', '#ee8a66'),
    'drab': ('#13140f', '#24261b', '#3a3d2b', '#55593f', '#747858', '#979a78'),
    'pale': ('#2d1b1a', '#573633', '#85594f', '#ae8274', '#cda999', '#e2c9b6'),
    'tin': ('#1c1b1c', '#3a3838', '#5d5955', '#87817a', '#b3aca1'),
    'wax': ('#220506', '#4d0c0e', '#80181a', '#b03328'),
    'arc': ('#03222a', '#06485a', '#008db4', '#00d2f2', '#74efff', '#eafdff'),
    'relic': ('#060b2a', '#10206e', '#1b3fd0', '#2f6bff', '#63a0ff', '#a9ccff', '#eef5ff'),
    'lawlight': ('#3a0604', '#8c140a', '#e8301a', '#ff7a4a', '#ffd0a8'),
    'skin': ('#332224', '#624547', '#96716f', '#c4a5a3', '#e7d6d6', '#ffffff'),
    'hair': ('#26262a', '#4c4b50', '#7a7879', '#aba7a4', '#dcd8d2'),
    'gun': ('#0c0d0f', '#191b1e', '#292c30', '#3d4145', '#565b60', '#757b7f', '#9ca1a4', '#c8cbcc'),
    'forged': ('#0f0f12', '#1d1d21', '#313137', '#494950', '#65656b', '#858481', '#aaa69e', '#cbc6ba'),
    'levy': ('#100f0f', '#1b1b19', '#292a27', '#3a3b36', '#4d4e47', '#65665b', '#848375', '#a7a492'),
    'horsehair': ('#240806', '#430e0a', '#741a11', '#a32a1b', '#cb4029', '#e8694a'),
    'habit': ('#1c0809', '#320f10', '#4c1617', '#681e1d', '#842624', '#a02e2b'),
    'lung': ('#150506', '#2b0a09', '#481210', '#6b1b16', '#8c281d', '#a93a29', '#bd4f38', '#f0d4b6'),
    'scale': ('#1d0f0a', '#381d14', '#573021', '#784731', '#986244'),
    'blood': ('#120707', '#260c0a', '#3f130f', '#5a1c15'),
    'hessian': ('#291e14', '#41301f', '#5b452d', '#775d3f', '#947853', '#b0946c'),
    'rubber': ('#0f0f11', '#19191c', '#26262b', '#36363c', '#4a4a51', '#63636a', '#7e7d82'),
    'heat': ('#3a0604', '#7a130b', '#b3200f', '#d42a17', '#f0502c'),
    'ember': ('#571810', '#a03a1c', '#e0752f', '#ffc98a'),
    'charge': ('#7a2414', '#d8582a', '#ffb070', '#fff4e2'),
    # Each from here on is one thing's own.
    'gilt': ('#1f1a0e', '#3d3116', '#665021', '#8f7230', '#b89848', '#d9c070', '#f0e2bd'),
    'page': ('#2e2617', '#4a3f2a', '#6d6045', '#94866a', '#b9ac8d', '#d8ccae', '#ede4cb'),
    'wood': ('#17100a', '#2a1e13', '#43311f', '#5f472e', '#7d6141', '#9b7e58'),
    'oak': ('#140d08', '#26190f', '#3c2817', '#553a22', '#6f4f30', '#8c6a45', '#a88660'),
    'green': ('#0a110b', '#122015', '#2a4a34', '#3f6e4a', '#5c9463', '#86bb82', '#b4dda6', '#dcf6cf'),
    'sack': ('#241c12', '#40331f', '#64512f', '#8a7346', '#ad9563'),
    'hide': ('#2b1f16', '#4b3626', '#745641', '#9c7a5d', '#c3a07f', '#dfc2a2'),
    'rawhide': ('#271f19', '#46382d', '#6b5747', '#917a67', '#b7a08b', '#d6c5b2'),
    'rag': ('#3a2f22', '#6d5d45', '#a89572', '#d9c8a2', '#fbeecb'),
    'pall': ('#0d0d0f', '#161518', '#212024', '#2e2c31', '#3d3a40', '#4e4a50', '#645e62', '#80797a'),
    'webbing': ('#15110c', '#241d14', '#382e20', '#51442f', '#6d5e42', '#8b7a57'),
    'drill': ('#15130d', '#29251a', '#423c2b', '#5e573f', '#7b7355', '#98906c'),
    'mud': ('#16100b', '#261b12', '#3b2b1d', '#54402c', '#6e573d', '#897053'),
    'harness': ('#12100e', '#1d1a17', '#2a2621', '#38332c', '#474138', '#575045'),
    'canister': ('#151412', '#25231f', '#38352f', '#4f4a41', '#696256', '#827a6b', '#9b917d'),
    'stencil': ('#2a1808', '#4f3110', '#7a5019', '#9c6c24'),
    'enamel': ('#2b1405', '#5b2c08', '#94500d', '#c77a17', '#e6a531', '#f6cf6a'),
    'maul': ('#0d0d0f', '#19181c', '#28272c', '#3a383e', '#4f4c52', '#68646a', '#858083', '#a39e9f', '#c2bdb8'),
    'coil': ('#140807', '#2b0d0a', '#48140e', '#651a12', '#80241a'),
    'blade': ('#0f0f12', '#1d1d21', '#303036', '#47474e', '#62626a', '#83828a', '#a9a7aa', '#cfccc8'),
    'hose': ('#170807', '#2e110d', '#4a1c15', '#6a2c20', '#8a4230'),
    'gore': ('#1a0706', '#2f0b0a', '#48100f', '#611816'),
    'rod': ('#3a383e', '#68646a', '#9b9698', '#cdc8c4', '#f0ebe2'),
    'filament': ('#3a0f0a', '#7a2418', '#a8452e'),
    'offcut': ('#4f3d12', '#8a6d25', '#c9a548', '#f2d57e', '#fff0b8'),
    'wire': ('#260e0c', '#431916', '#642620', '#83392d'),
    'rime': ('#5d6d76', '#8fa3ad', '#c5d6dc', '#ffffff'),
    'lantern': ('#5a2406', '#a04a0c', '#e0861a', '#ffb84a', '#ffe2a0', '#fff6d8'),
    'bellows': ('#0b0c0d', '#16181a', '#272a2d', '#3d4145', '#5a5f63', '#7d8386', '#a3a8aa'),
    'offal': ('#140605', '#260c09', '#3f140f', '#591f17', '#732b20', '#8a3a2a', '#a04c39'),
    'membrane': ('#7a1a14', '#8c4031', '#9a4f3c', '#a75e48', '#b36f55', '#bd8063', '#c69071', '#d9ab8c'),
    'stubble': ('#2f2526', '#5a494b', '#8c7775', '#bba9a8', '#e2d9d9', '#ffffff'),
    'flush': ('#331e20', '#623c3e', '#966460', '#c4928d', '#e7bdba', '#ffe1dd'),
    'eye': ('#1d1311', '#1b1518', '#2a1614', '#38191a', '#5e302c', '#6f3b38', '#8b7f72', '#a39684'),
    'scar': ('#241715', '#74453d', '#7a443b', '#96635a', '#936459', '#bb8a7d', '#e0c6bc', '#d6cdc8'),
    'inked': ('#969696', '#a4a4a4', '#b0b0b0', '#d0d0d0', '#d6d6d6', '#f0f0f0'),
    'tome': ('#1f0607', '#390d0f', '#4c1213', '#4a1a18', '#641c1a', '#73322a', '#64452f', '#7a6a55', '#8a6b4c',
             '#ddd0b4'),
    'patch': ('#3d3424', '#574229', '#474c4e', '#5e5238', '#7d6241', '#6b7171', '#837354', '#9c7f57', '#8a8f8c',
              '#a5946f'),
    'smoke': ('#77737a', '#aaa5a3'),
    'seam': ('#4a2013', '#7a3a22', '#a8583a', '#c97b55'),
    'stain': ('#482a1a', '#74452b', '#9c6641', '#bb8a60'),
    'caked': ('#2e1a12', '#4a2a1a', '#6b3f24', '#8a5832'),
    'scorched': ('#21130e', '#3d2118', '#5a3122', '#75432e'),
    'leaked': ('#2a1710', '#46281a', '#643a24', '#80502f'),
    'field': ('#26160e', '#472818', '#6b3f24', '#8f5930'),
    'crust': ('#1f150f', '#3f2a1c', '#61432d', '#856043'),
    'banded': ('#1a1311', '#291d18', '#3b2a22', '#5b3a2a'),
    'touch': ('#573015', '#8a2a24', '#b81f10', '#6d413b', '#7d4a20'),
}
# The one translucent colour: the shadow under a figure or a prop.
SHADE = '#0d0d0f59'
# What glows: the upper three steps of amber, of gaze and of cyan, the
# Sexton's lenses alone, for an entry's `emissive_mask`, which matches a
# drawn colour exactly.
GLOW = {name: RAMPS[name][-3:] for name in ('amber', 'gaze', 'cyan')}

# The sign's two sizes, a stroke a cell: `o` the half ring, `|` a bar.
SIGNS = {
    5: ('.ooo.',
        'o...o',
        '..|..',
        '|.|.|',
        '|.|.|'),
    7: ('..ooo..',
        '.o...o.',
        'o..|..o',
        '...|...',
        '.|.|.|.',
        '.|.|.|.',
        '.|.|.|.',
        '.|.|.|.'),
}


def ramp(name):
    """The named ramp as `#rrggbb` text, darkest first."""
    every = RAMPS | PEOPLE
    if name not in every:
        raise ValueError(f'{name!r} is not a ramp of the direction: {", ".join(every)}')
    return every[name]


def rgb(name):
    """The named ramp as (r, g, b) levels, darkest first, as the toolkit's
    `colour.from_ramp` and the trace's materials take one."""
    return [colour.rgba(step)[:3] for step in ramp(name)]


def shade():
    """The shade as (r, g, b, a) levels."""
    return colour.rgba(SHADE)


def palette(*names):
    """A family file's `palette`: the named ramps' colours in the
    direction's order, whatever order they are asked in, each once, with the
    shade last when `'shade'` is among them."""
    asked, every = set(names), RAMPS | PEOPLE
    unknown = sorted(asked - set(every) - {'shade'})
    if unknown:
        raise ValueError(f'not ramps of the direction: {", ".join(unknown)}')
    colours = dict.fromkeys(step for name in every if name in asked for step in every[name])
    return [*colours] + ([SHADE] if 'shade' in asked else [])


def choir_sign(width=7, unit=1):
    """The Choir's sign as `{(x, y): 'ring' | 'bar'}` from its top left:
    three upright bars, the middle one tallest, under a half ring.

    `width` is 7 for the full sign, 7 × 8 cells, or 5 for the small one,
    5 × 5, where a full one does not fit; `unit` is a cell's side in pixels,
    a whole number. The caller colours it, in brass or bone by the
    direction, and places it."""
    if width not in SIGNS:
        raise ValueError(f'the sign is {" or ".join(map(str, SIGNS))} cells wide, not {width}')
    if type(unit) is not int or unit < 1:
        raise ValueError(f'a cell is a whole number of pixels, not {unit!r}')
    part = {'o': 'ring', '|': 'bar'}
    return {(x * unit + i, y * unit + j): part[cell]
            for y, row in enumerate(SIGNS[width]) for x, cell in enumerate(row) if cell in part
            for j in range(unit) for i in range(unit)}
