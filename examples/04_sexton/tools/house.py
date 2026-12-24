"""The house style's shared pieces: what every art family's builder draws from.

`direction.md` is the game's direction; this file holds the parts of it a
builder needs as values, so the families share one copy:

- the eleven ramps of its Palette line and the thirteen of its screens'
  palette by name, darkest first (`relief` alone goes three steps to a
  tone), as `#rrggbb` text (`RAMPS`), as (r, g, b) levels (`rgb`) and as a
  family file's `palette` (`palette`), in the direction's order;
- the shade, the one translucent colour, the shadow a figure or a prop lays
  on the ground under it (`SHADE`);
- what glows (`GLOW`), the upper three steps of amber, gaze and cyan, for
  an entry's `emissive_mask`;
- the Choir's sign (`choir_sign`), three upright bars, the middle one
  tallest, under a half ring: the one function that draws it.

`test_house.py` keeps the ramps equal to the direction's two palettes and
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
    if name not in RAMPS:
        raise ValueError(f'{name!r} is not a ramp of the direction: {", ".join(RAMPS)}')
    return RAMPS[name]


def rgb(name):
    """The named ramp as (r, g, b) levels, darkest first, as the toolkit's
    `colour.from_ramp` and the trace's materials take one."""
    return [colour.rgba(step)[:3] for step in ramp(name)]


def shade():
    """The shade as (r, g, b, a) levels."""
    return colour.rgba(SHADE)


def palette(*names):
    """A family file's `palette`: the named ramps' colours in the
    direction's order, whatever order they are asked in, with the shade
    last when `'shade'` is among them."""
    asked = set(names)
    unknown = sorted(asked - set(RAMPS) - {'shade'})
    if unknown:
        raise ValueError(f'not ramps of the direction: {", ".join(unknown)}')
    colours = [step for name in RAMPS if name in asked for step in RAMPS[name]]
    return colours + ([SHADE] if 'shade' in asked else [])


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
