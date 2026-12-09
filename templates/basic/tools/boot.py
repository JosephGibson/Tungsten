"""The boot splash's sprite: a white disc, written as an RGBA PNG.

`src/shell/boot.rs` draws everything on the boot screen but its text from
this one texture, the boot group's logo: a glow or an electron from the
whole disc, scaled and tinted, and a dot, a tail, the tile's card or the
load's hairline from its solid middle. The disc is 32 × 32 px, opaque to a
radius of 12 px and clear past 16, its alpha falling evenly between, so the
linear filter keeps its edge smooth drawn at a quarter of its size and soft
drawn larger; every pixel is white, so the filter blends no black into the
edge. `toolkit/png.py` writes it. It is the `boot` family's builder
(`tools/families/boot.json`), which `tungsten asset build` runs.

    python3 -B tools/boot.py            # write assets/sprites/boot_dot.png
    python3 -B tools/boot.py --out DIR  # write DIR instead
"""

import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit import png  # noqa: E402

SPRITES = pathlib.Path(__file__).resolve().parent.parent / 'assets' / 'sprites'
NAME = 'boot_dot.png'
SIZE = 32
# Opaque to SOLID px from the middle and clear from CLEAR; `boot.rs`'s
# `DISC` is the half size over the radius between them, 16 / 14.
SOLID, CLEAR = 12.0, 16.0


def disc():
    """The disc's rows: white, each pixel's alpha by its middle's distance."""
    rows = []
    for y in range(SIZE):
        row = bytearray()
        for x in range(SIZE):
            distance = math.hypot(x + 0.5 - SIZE / 2, y + 0.5 - SIZE / 2)
            alpha = min(1.0, max(0.0, (CLEAR - distance) / (CLEAR - SOLID)))
            row += bytes((255, 255, 255, round(alpha * 255)))
        rows.append(bytes(row))
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=SPRITES,
                        help='the folder to write, assets/sprites/ by default')
    args = parser.parse_args()
    image = (SIZE, SIZE, disc())
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / NAME).write_bytes(png.encode(*image))
    print(f'wrote {NAME} to {args.out}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
