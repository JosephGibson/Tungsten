"""Colours: `#rrggbb` and `#rrggbbaa` text, a family file's palette, sRGB and
linear light, and compositing.

Light adds in linear light, and the engine blends there: a sprite's colours
are sRGB levels, decoded to linear light before they mix. Use `over` to
composite one colour on another, in linear light unless asked otherwise,
and `shapes.render(..., linear=True)` to sample edges and translucent
layers there. A family file's `palette` is the list its art keeps to, which
the review's `palette` check reads; `palette(family_file)` reads the same
list, so a script and the check share it. `from_ramp` picks a step of a
ramp, dark to light, by a shading level; `ramp` picks from any dark-to-light
list by a value from 0 to 1, through the ordered `dither` when `spread` is
set, so a few colours shade smoothly.
"""
import json
import pathlib

HEX = frozenset('0123456789abcdefABCDEF')
# The 4 × 4 ordered dither's thresholds, in sixteenths.
BAYER = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))


def rgba(text):
    """`#rrggbb` (alpha 255) or `#rrggbbaa` as (r, g, b, a)."""
    digits = text[1:] if isinstance(text, str) and text.startswith('#') else ''
    if len(digits) not in (6, 8) or not set(digits) <= HEX:
        raise ValueError(f'{text!r} is not #rrggbb or #rrggbbaa')
    values = tuple(int(digits[at:at + 2], 16) for at in range(0, len(digits), 2))
    return values if len(values) == 4 else values + (255,)


def text(value):
    """A colour as `#rrggbb` (alpha 255) or `#rrggbbaa`, from (r, g, b, a),
    (r, g, b) or text, which it checks."""
    if isinstance(value, str):
        r, g, b, a = rgba(value)
    else:
        levels = tuple(value)
        if len(levels) not in (3, 4) or not all(type(c) is int and 0 <= c <= 255 for c in levels):
            raise ValueError(f'{value!r} is not (r, g, b) or (r, g, b, a) in levels 0 to 255')
        r, g, b, a = (levels + (255,))[:4]
    return f'#{r:02x}{g:02x}{b:02x}' + ('' if a == 255 else f'{a:02x}')


def from_ramp(ramp, level):
    """The ramp's colour at `level`, rounded and held to its ends, opaque:
    `ramp` lists (r, g, b) from dark to light."""
    return ramp[max(0, min(len(ramp) - 1, round(level)))] + (255,)


def palette(family_file):
    """The family file's `palette` as (r, g, b, a), in its order: empty when
    it sets none."""
    family = json.loads(pathlib.Path(family_file).read_text(encoding='utf-8'))
    return [rgba(text) for text in family.get('palette', [])]


def to_linear(level):
    """An sRGB level, 0 to 255, as linear light, 0 to 1."""
    c = level / 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def to_srgb(light):
    """Linear light, clamped to 0 to 1, as the nearest sRGB level."""
    c = min(1.0, max(0.0, light))
    c = c * 12.92 if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055
    return round(c * 255)


def over(top, bottom, linear=True):
    """RGBA `top` composited over RGBA `bottom`, each (r, g, b, a) in levels
    0 to 255: in linear light, as an sRGB target blends, or with
    `linear=False` on the sRGB levels themselves."""
    top_alpha, bottom_alpha = top[3] / 255, bottom[3] / 255
    under = bottom_alpha * (1 - top_alpha)
    alpha = top_alpha + under
    if alpha <= 0:
        return (0, 0, 0, 0)
    if linear:
        rgb = tuple(to_srgb((to_linear(t) * top_alpha + to_linear(b) * under) / alpha)
                    for t, b in zip(top[:3], bottom[:3]))
    else:
        rgb = tuple(min(255, round((t * top_alpha + b * under) / alpha))
                    for t, b in zip(top[:3], bottom[:3]))
    return rgb + (round(alpha * 255),)


def dither(x, y, value, step=1.0):
    """Ordered-dither threshold: True when `value` (0..1) wins at this pixel."""
    return value * step > (BAYER[y % 4][x % 4] + 0.5) / 16


def ramp(value, symbols, x=0, y=0, spread=0.0):
    """Pick from dark-to-light `symbols` by value in [0, 1], optionally dithered."""
    value += (BAYER[y % 4][x % 4] / 16 - 0.5) * spread
    index = min(len(symbols) - 1, max(0, int(value * len(symbols))))
    return symbols[index]
