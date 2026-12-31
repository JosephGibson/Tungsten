# Tools

The game's sounds and sprites are three asset families, each a file in `families/` naming the script that builds it, the files its stamp hashes and the manifest entries it owns, each with its `expect` block: `sounds` (`sounds.py`), `sprites` (`sprites.py`) and `boot` (`boot.py`). `tungsten asset build`, run in the game's folder, runs the script of each family whose family file or inputs changed or whose files are missing, all three the first time, since its stamps live in `target/`, writes the files and entries that differ and records what each family owns in `outputs.json`. Its `--check` builds every family fresh and writes nothing: it compares a PNG by its pixels, since deflate's bytes differ between zlib builds, a WAV by its bytes and each entry by its value.

```sh
tungsten asset build            # build the families whose inputs changed
tungsten asset build sounds     # build one family
tungsten asset build --check    # compare the game's files with a fresh build
```

`sounds.py` makes every sound in `assets/sounds/`: the menu's `ui_move`, `ui_select` and `ui_back`, the sample's `shoot`, `hit`, `pickup` and `hurt`, game over's `game_over` sting, and the four music loops, `music_title` (four bars at 112 BPM), `music_run` (four bars at 140 BPM), `music_pause` (a two-bar breakbeat at 105 BPM) and `music_over` (a two-bar dirge at 72 BPM). It uses Python's standard library alone and writes 16-bit mono WAV at 22,050 Hz.

```sh
python3 -B tools/sounds.py            # write assets/sounds/
python3 -B tools/sounds.py --out DIR  # write DIR instead
```

Each run checks that each loop is exactly its bars long and that its seam, from the last sample back to the first, jumps no further than the loop does inside, and fails writing nothing when one does not.

`toolkit/` is the generation toolkit every script here draws on, on Python's standard library alone (3.10 and later) but for `vec`, `sdf`, `ink` and `flat`, which need numpy (1.26 and later), so a script that imports none of them runs without it; each module's docstring says what it holds and when to use it:

- `png`: RGBA PNG writing, by rows (`encode`) or by pixels (`encode_pixels`), and reading (`decode`).
- `synth`: the primitives `sounds.py` builds from: the xorshift `Noise`, the one-pole `LowPass`, `glide`, `note`, `place` and `mix`, `melody`, which turns a line of note names into a voice's events, `render_loop` and its `seam_problem`, and `encode` with `finish`'s fades. Each parameter a script may change, the rate, the fades, a bar's beats and a loop's tail, defaults to the template's.
- `shapes`: discs, rounded boxes and polygons, painted in order and sampled 4 × 4 times per pixel by `render`, on the sRGB levels by default or in linear light with `linear=True`, which new art should use.
- `colour`: `#rrggbb` and `#rrggbbaa` text (`rgba`, `text`), a family file's `palette`, sRGB levels to linear light and back, `over`, compositing in linear light as the engine blends, `from_ramp`, a step of a ramp, and `ramp` and `dither`, the 4 × 4 ordered dither through a few colours.
- `noise`: `hash32` and `rand`, every random choice from whole numbers, so each run writes the same bytes; value `noise`, `tiled_fbm`, texture that meets itself across a tile, and `crack`; `unit`, a number from names and whole numbers, and `fbm`, value noise keyed by them.
- `trace`: the 3-D trace example 03's crypt and walker are drawn with: ellipsoids, capsules, boxes, turned solids and cloaks in model terms, traced along a `View` (`View.iso()`, the 2:1 isometric view) into a frame, turned to each of the eight `FACINGS`, and shaded from a material's ramp by `shade_frame`, its normals baked into a normal map.
- `vec`: 3-vectors as tuples of numbers or arrays (`plus`, `minus`, `times`, `inner`, `cross`, `size`, `unit`, `mix`), and a sine (`wave`), an angle from its sides (`bearing`, `heading`, `turns`) and a `power` that round the same on every machine, for what `sdf` traces.
- `sdf`: signed distances on numpy, for art drawn at several texels a px. Its solids are `sphere`, `ellipsoid`, `capsule`, `cone`, `box`, `cylinder`, `torus`, `octagon`, `frustum`, `spire` and `studs`, many spheres as one; `cut` takes away a plane's far side, `without` a hole, such as a pointed window's `lancet`, and `blend` joins two smoothly. A `Model` holds named parts, each with its material and, once posed, its way back to where it was made (`rest`), so its grain moves with it. `trace` sends one ray through each texel's centre along `View.iso()`'s view, or from another `Side`, and gives each texel its part, depth, normal, model point, occlusion and shadow, and its place on the ground (`Frame.ground`); `inside` keeps it to a tile's outline, or to the `window` that some of a model's parts can reach, so a layer of a figure takes no longer than its own corner of the frame. `look` sees a model from its side in a picture of a given size, and `draw_all` draws a builder's frames in a pool of at most four workers, each alone. Its every number is elementwise float64 arithmetic, so a frame repeats bit for bit on any machine and numpy from 1.26.
- `ink`: a traced frame in flat ramp steps: each texel a step of its part's `Material` by its lit level, a lone texel at its neighbours' commonest step, ink outside the shape, a texel where it faces the light and two where it faces away, ink where a part stands in front of another and a step under the darkest along a fold; or, for a tile, a 4 × 4 ordered dither between two steps, its joints a step darker, and no ink. `cut` gives a layer of a figure, a coat or an arm, a picture of its own, as it shows over the body it was traced with: its foremost texels, the ink it throws on what is behind it and its outer ring, with how much of it is left in sight. For marks of a builder's own, `places` gives each texel's place on its ramp and `overlaps` where a nearer part stands in front of another, `shade` lays a shadow on the clear texels under a shape and `lay` paints smoke or sparks over it. `noise` and `fbm` are value noise from an integer hash, `tiled` is the `noise` module's tiling noise on arrays, `write` writes the image with its normal map beside it and `clear_border` checks a frame's clear margin.
- `flat`: a picture on numpy whose every texel is clear or a step of a ramp by its name (`Ramps`, `Sheet`), for a screen, a paper or a sign: shapes that keep a texel when half of it is inside (`disc`, `ellipse`, `ring`, `polygon`, `stroke`, `arch`), and fields that choose the steps, among them `noise`, `grain`, the `glow` of points, a hammered plate's `dimples` and a relief's `slope` to the light.
- `rig`: limbs posed from their bones' lengths (`two_bone` on the screen, `knee` in 3D, `strand` a limb's width along it) and `human`, a standing figure's joints from its head's size on the 7.5-head canon, posed by moving its wrists and ankles.
- `canvas`: pixel art kept to a palette, as example 01's is: parts as `{(x, y): symbol}`, shaded by their edges (`shade`) or as a lit dome (`grade`), composed back to front with rims (`compose`), outlined, despeckled and turned into pixels (`to_rgba`).
- `sheet`: frames laid out as a sheet, the clip that plays them (`clip`) or any sprites by their IDs (`clip_of`), a builder's manifest `fragment` (the entries it makes beyond its family file's) and `derived`, an entry whose normal map and emissive mask the engine derives from flat art.

A game's own script imports it as `sounds.py` does, turning `sys.dont_write_bytecode` on first, so no `__pycache__` lands in `tools/`, and its family lists `tools/toolkit/*.py` among its inputs, so a change there rebuilds it. `test_toolkit.py` tests it, the tests of its four modules on numpy skipped where numpy is missing:

```sh
python3 -B -m unittest discover -s tools -p 'test_*.py'
```

`sprites.py` draws every sprite in `assets/sprites/` but M36's `player.png` and `boot.py`'s disc: the `bolt`, the target `dummy`, the `gem`, the `heal_pickup` and `speed_pickup`, the red enemy's four frames, `enemy` and `enemy_1` to `enemy_3`, and `spark`, the bolt's impact particle, which keeps its own 8-px size. Each is a list of the toolkit's discs, rounded boxes and polygons painted in order and sampled 4 × 4 times per pixel on a 32 × 32 canvas, its art centred as `player.png`'s is, written as RGBA PNG, with the same `--out`.

`icon.py` makes the game's Windows icon in `windows/`: the gem's diamond on the theme's background, drawn with the toolkit's sampler at 16, 32, 48 and 256 px and PNG-encoded, as `icon.ico` and as `icon.res`, one icon group named 1 over four icons named 1 to 4, language neutral. `build.rs` links `icon.res` into the executables of a Windows MSVC build, whose `link.exe` takes it as an input; other targets link nothing. A game changes its icon by changing the drawing in `icon.py` and running it again; it imports the gem's shapes from `sprites.py`, so a game that drops the gem there draws its icon in `icon.py`. Its `--out` works as `sprites.py`'s does, and its own `--check` compares decoded pixels with a fresh render and holds every compressed size, offset and byte count to the image it describes.

```sh
python3 -B tools/icon.py            # write windows/
python3 -B tools/icon.py --check    # compare windows/ with a fresh render
```

`boot.py` draws the boot splash's one sprite, `boot_dot.png`, the boot group's logo: a white disc 32 × 32 px, opaque to a radius of 12 px and clear past 16, its alpha falling evenly between, so the linear filter keeps its edge smooth drawn at a quarter of its size, and every pixel white, so the filter blends no black into the edge. The boot view, `src/shell/boot.rs`, draws all but its text from it: each electron and glow from the whole disc, tinted, and the orbits' dots, the tails, the tile's card and the load's hairline from its solid middle. Its `--out` works as `sprites.py`'s does.

```sh
python3 -B tools/boot.py            # write assets/sprites/boot_dot.png
```

Provenance: every file in `assets/sounds/` is synthesized by `sounds.py`, on the toolkit's `synth` primitives, from noise, filters, oscillators and envelopes, and each music pattern is written in it note by note; none is sampled, transcribed or taken from elsewhere, the engine repository's own `assets/sounds/` included. Every sprite but `player.png` is drawn by `sprites.py` or `boot.py` from the shapes written in it, and the icon by `icon.py` from the gem's. They are original to the template this game started from and ship under its license. Change a sound or a sprite by changing its script and running `tungsten asset build`, and the icon by changing `icon.py` and running it again, so the files and the scripts never disagree.
