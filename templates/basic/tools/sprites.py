"""The game's sprites, drawn from filled shapes and written as RGBA PNG.

Each sprite is a list of the toolkit's shapes (`toolkit/shapes.py`) painted
in order, each sampled 4 × 4 times per pixel, so its edges are smooth; only
arithmetic and comparisons decide a pixel, so a render repeats pixel for
pixel, and `toolkit/png.py` writes it. Every sprite fills a 32 × 32
canvas, its art centred, as M36's `player.png` does: the engine draws a
sprite's top-left corner at its entity's point, so each sprite's middle
is 16 px right of and below it, where the prefabs centre their shapes.
The enemy turns through four frames, and the bolt's impact sparks are a
particle sprite at their own small size. `player.png` itself is not drawn
here. It is the `sprites` family's builder (`tools/families/sprites.json`),
which `tungsten asset build` runs.

    python3 -B tools/sprites.py            # write assets/sprites/
    python3 -B tools/sprites.py --out DIR  # write DIR instead
"""
import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit.png import encode  # noqa: E402
from toolkit.shapes import box, centred, circle, polygon, render  # noqa: E402

SPRITES = pathlib.Path(__file__).resolve().parent.parent / 'assets' / 'sprites'


def bolt():
    """The player's shot: a pale core in an amber shell and a soft glow."""
    return 12, 12, [
        (circle(6, 6, 5.6), (255, 170, 60, 90)),
        (circle(6, 6, 4.2), (255, 196, 84, 255)),
        (circle(6, 6, 2.4), (255, 250, 220, 255)),
    ]


def dummy():
    """The target dummy: a ringed target, red on bone white."""
    rings = [(15.5, (58, 40, 34, 255))]
    for at, radius in enumerate((14.2, 11.6, 9.2, 6.8, 4.4, 2.2)):
        rings.append((radius, (206, 58, 58, 255) if at % 2 else (238, 232, 218, 255)))
    return 32, 32, [(circle(16, 16, r), color) for r, color in rings]


def gem():
    """A gold diamond, its crown lit and its right side shaded."""
    return 20, 20, [
        (polygon((10, 0.8), (18.6, 7.2), (10, 19.2), (1.4, 7.2)), (110, 72, 12, 255)),
        (polygon((10, 2.4), (16.8, 7.4), (10, 17.2), (3.2, 7.4)), (255, 196, 56, 255)),
        (polygon((10, 2.4), (16.8, 7.4), (3.2, 7.4)), (255, 226, 120, 255)),
        (polygon((10, 7.4), (16.8, 7.4), (10, 17.2)), (226, 150, 34, 255)),
        (circle(7.4, 5.6, 1.1), (255, 252, 230, 255)),
    ]


def heal_pickup():
    """A green kit with a white cross."""
    white = (250, 255, 250, 255)
    return 20, 20, [
        (box(0.8, 0.8, 19.2, 19.2, 5.0), (28, 92, 48, 255)),
        (box(2.2, 2.2, 17.8, 17.8, 3.8), (84, 200, 108, 255)),
        (box(3.4, 3.2, 16.6, 8.4, 2.6), (122, 222, 142, 255)),
        (box(8.2, 4.6, 11.8, 15.4, 0.8), white),
        (box(4.6, 8.2, 15.4, 11.8, 0.8), white),
    ]


def speed_pickup():
    """A blue badge with a lightning bolt."""
    flash = polygon((12.0, 3.0), (6.0, 11.0), (9.6, 11.0), (8.0, 17.2),
                    (14.4, 8.8), (10.6, 8.8), (12.6, 3.0))
    return 20, 20, [
        (circle(10, 10, 9.6), (24, 52, 128, 255)),
        (circle(10, 10, 8.4), (84, 140, 255, 255)),
        (circle(8.4, 7.6, 4.6), (122, 172, 255, 255)),
        (flash, (255, 248, 200, 255)),
    ]


def enemy(frame):
    """A red spiked blob with angry eyes, at `frame` of four: its spikes turn
    an eighth of their spacing a frame, so the four loop, and its body
    swells and shrinks a little."""
    dark, ink = (120, 18, 26, 255), (70, 8, 14, 255)
    centre = (16.0, 16.5)
    body = (10.8, 11.2, 10.8, 10.4)[frame]

    def spike(turn):
        angle = (turn + frame / 4) * math.tau / 8 + math.tau / 16
        corner = lambda a, r: (centre[0] + r * math.cos(a), centre[1] + r * math.sin(a))
        return polygon(corner(angle - 0.33, 10.0), corner(angle, 15.2), corner(angle + 0.33, 10.0))
    layers = [(spike(turn), dark) for turn in range(8)]
    layers += [
        (circle(*centre, body + 1.2), dark),
        (circle(*centre, body), (222, 52, 52, 255)),
        (circle(12.2, 11.8, 3.2), (246, 120, 110, 255)),
        (circle(12.2, 15.6, 3.0), (255, 246, 240, 255)),
        (circle(19.8, 15.6, 3.0), (255, 246, 240, 255)),
        (circle(12.9, 16.4, 1.5), (30, 10, 14, 255)),
        (circle(19.1, 16.4, 1.5), (30, 10, 14, 255)),
        (polygon((8.6, 11.6), (14.6, 13.4), (14.2, 14.6), (8.2, 12.8)), ink),
        (polygon((23.4, 11.6), (17.4, 13.4), (17.8, 14.6), (23.8, 12.8)), ink),
        (box(13.0, 21.0, 19.0, 22.6, 0.8), ink),
    ]
    return 32, 32, layers


def spark():
    """An impact spark: a pale dot in an amber glow, 8 px across."""
    return 8, 8, [
        (circle(4, 4, 3.8), (255, 190, 90, 120)),
        (circle(4, 4, 2.3), (255, 248, 220, 255)),
    ]


DRAWN = {
    'bolt.png': bolt,
    'dummy.png': dummy,
    'gem.png': gem,
    'heal_pickup.png': heal_pickup,
    'speed_pickup.png': speed_pickup,
    # Frame 0 keeps the name the one-frame enemy had.
    'enemy.png': lambda: enemy(0),
    **{f'enemy_{frame}.png': (lambda frame=frame: enemy(frame)) for frame in range(1, 4)},
}
# Particle sprites keep their own size: a particle is no entity with shapes.
PARTICLES = {'spark.png': spark}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, default=SPRITES,
                        help='the folder to write, assets/sprites/ by default')
    args = parser.parse_args()
    drawn = {}
    for name, draw in DRAWN.items():
        width, height, layers = centred(*draw())
        drawn[name] = (width, height, render(width, height, layers))
    for name, draw in PARTICLES.items():
        width, height, layers = draw()
        drawn[name] = (width, height, render(width, height, layers))
    args.out.mkdir(parents=True, exist_ok=True)
    for name, (width, height, rows) in drawn.items():
        (args.out / name).write_bytes(encode(width, height, rows))
    print(f'wrote {len(drawn)} sprites to {args.out}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
