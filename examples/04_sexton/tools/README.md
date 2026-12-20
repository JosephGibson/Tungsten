# Tools

The game's sounds and sprites are seven asset families, each a file in `families/` naming the manifest entries it owns, each with its `expect` block, and for a built family the script that builds it and the files its stamp hashes: `sounds` (`sounds.py`), `boot` (`boot.py`), `terrain` (`terrain.py`) and `sexton` (`sexton.py`), the town's ground and wall and the Sexton's body, the game's first art, and `skeleton`, `town` and `outside` (`placeholders.py`), whose sprites, a townsperson's, the site's ground and wall and the town's blighted ground in the first, the town's lamp, cot, refectory board and engine in the second and the site's gaunt, raider, slug, salvage and remains in the third, are stand-ins until the game's art steps draw them: flat shapes that tell each kind apart, each lit by a normal map the engine derives from its outline (`"normal_map": { "derive": "bevel" }`), so the hour's ambient and the lamps reach it. A family with no builder is a brief, whose entries `asset build` writes as placeholders, each a magenta-and-black checker of its `expect` size. `tungsten asset build`, run in the game's folder, runs the script of each built family whose family file or inputs changed or whose files are missing, each the first time, since its stamps live in `target/`, writes the placeholders and the files and entries that differ, and records what each family owns in `outputs.json`. Its `--check` builds every family fresh and writes nothing: it compares a PNG by its pixels, since deflate's bytes differ between zlib builds, a WAV by its bytes and each entry by its value.

```sh
tungsten asset build            # build the families whose inputs changed
tungsten asset build sounds     # build one family
tungsten asset build --check    # compare the game's files with a fresh build
```

`sounds.py` makes every sound in `assets/sounds/`, the shell's: the menu's `ui_move`, `ui_select` and `ui_back`, game over's `game_over` sting, and the three music loops, `music_title` (four bars at 112 BPM), `music_pause` (a two-bar breakbeat at 105 BPM) and `music_over` (a two-bar dirge at 72 BPM). It uses Python's standard library alone and writes 16-bit mono WAV at 22,050 Hz.

```sh
python3 -B tools/sounds.py            # write assets/sounds/
python3 -B tools/sounds.py --out DIR  # write DIR instead
```

Each run checks that each loop is exactly its bars long and that its seam, from the last sample back to the first, jumps no further than the loop does inside, and fails writing nothing when one does not.

`toolkit/` is the generation toolkit every script here draws on, on Python's standard library alone (3.10 and later); each module's docstring says what it holds and when to use it:

- `png`: RGBA PNG writing, by rows (`encode`) or by pixels (`encode_pixels`), and reading (`decode`).
- `synth`: the primitives `sounds.py` builds from: the xorshift `Noise`, the one-pole `LowPass`, `glide`, `note`, `place` and `mix`, `melody`, which turns a line of note names into a voice's events, `render_loop` and its `seam_problem`, and `encode` with `finish`'s fades. Each parameter a script may change, the rate, the fades, a bar's beats and a loop's tail, defaults to the template's.
- `shapes`: discs, rounded boxes and polygons, painted in order and sampled 4 × 4 times per pixel by `render`, on the sRGB levels by default or in linear light with `linear=True`, which new art should use.
- `colour`: `#rrggbb` and `#rrggbbaa` text (`rgba`, `text`), a family file's `palette`, sRGB levels to linear light and back, `over`, compositing in linear light as the engine blends, `from_ramp`, a step of a ramp, and `ramp` and `dither`, the 4 × 4 ordered dither through a few colours.
- `noise`: `hash32` and `rand`, every random choice from whole numbers, so each run writes the same bytes; value `noise`, `tiled_fbm`, texture that meets itself across a tile, and `crack`; `unit`, a number from names and whole numbers, and `fbm`, value noise keyed by them.
- `trace`: the 3-D trace example 03's crypt and walker are drawn with: ellipsoids, capsules, boxes, turned solids and cloaks in model terms, traced along a `View` (`View.iso()`, the 2:1 isometric view) into a frame, turned to each of the eight `FACINGS`, and shaded from a material's ramp by `shade_frame`, its normals baked into a normal map.
- `rig`: limbs posed from their bones' lengths (`two_bone` on the screen, `knee` in 3D, `strand` a limb's width along it) and `human`, a standing figure's joints from its head's size on the 7.5-head canon, posed by moving its wrists and ankles.
- `canvas`: pixel art kept to a palette, as example 01's is: parts as `{(x, y): symbol}`, shaded by their edges (`shade`) or as a lit dome (`grade`), composed back to front with rims (`compose`), outlined, despeckled and turned into pixels (`to_rgba`).
- `sheet`: frames laid out as a sheet, the clip that plays them, a builder's manifest `fragment` (the entries it makes beyond its family file's) and `derived`, an entry whose normal map and emissive mask the engine derives from flat art.

A game's own script imports it as `sounds.py` does, turning `sys.dont_write_bytecode` on first, so no `__pycache__` lands in `tools/`, and its family lists `tools/toolkit/*.py` among its inputs, so a change there rebuilds it. `test_toolkit.py` tests it:

```sh
python3 -B -m unittest discover -s tools -p 'test_*.py'
```

`direction.md` is the game's direction, its house style: the eight ramps and the shade every family draws from, the light, the outline, the proportions, the scale, the materials, the parish's sign and what is never drawn. Every art family keeps to it. `tungsten asset review` copies it into each round's folder as `direction.md`, where a look with no other context judges the round against it, and a line of it changes only together with the art that follows from it.

`house.py` holds what the art families' builders share of the direction: the ramps by name, darkest first (`RAMPS`, `ramp`, and `rgb` for the toolkit's levels), a family file's `palette` made of them (`palette`), the shade (`SHADE`), the steps that glow (`GLOW`) and the Choir's sign (`choir_sign`), the one function that draws it, as cells the caller colours and places. A builder imports it as it imports the toolkit and its family lists `tools/house.py` among its inputs. `test_house.py`, which the command above runs beside the toolkit's tests, keeps the ramps equal to the `#rrggbb` runs of the direction's Palette line, in order, and holds each family file's `palette` to whole ramps in that order, so a colour changes in `direction.md` and `house.py` together.

`contract.py` holds an art family's file to what code and data stand on, which the review's checks do not: its entries and no other, each sprite's size, each sheet's `frame`, `count` and `anchor` by its numbers, `nearest` filtering, each clip's timing and the sprites its built file plays, in order, a `palette` of exactly its ramps of the direction's, a normal map on every sprite and sheet, the review's scenes by name, and the `expect`, `palette`, `loops` and `lit` checks left on. It knows the four families of the game's first art step, `terrain`, `sexton`, `engine` and `lamp`, and runs from the repository's root on Python's standard library alone, failing with the entries that differ:

```sh
python3 -I examples/04_sexton/tools/contract.py terrain
```

`sprites.py` keeps the template's `gem()`, the gem's shapes, which `icon.py` draws the icon from; the template's other sprites went with its sample, and the file builds no family.

`icon.py` makes the game's Windows icon in `windows/`: the gem's diamond on the theme's background, drawn with the toolkit's sampler at 16, 32, 48 and 256 px and PNG-encoded, as `icon.ico` and as `icon.res`, one icon group named 1 over four icons named 1 to 4, language neutral. `build.rs` links `icon.res` into the executables of a Windows MSVC build, whose `link.exe` takes it as an input; other targets link nothing. A game changes its icon by changing the drawing in `icon.py` and running it again; it imports the gem's shapes from `sprites.py`, so a game that drops the gem there draws its icon in `icon.py`. Its `--out` works as `sounds.py`'s does, and its own `--check` compares decoded pixels with a fresh render and holds every compressed size, offset and byte count to the image it describes.

```sh
python3 -B tools/icon.py            # write windows/
python3 -B tools/icon.py --check    # compare windows/ with a fresh render
```

`boot.py` draws the boot splash's one sprite, `boot_dot.png`, the boot group's logo: a white disc 32 × 32 px, opaque to a radius of 12 px and clear past 16, its alpha falling evenly between, so the linear filter keeps its edge smooth drawn at a quarter of its size, and every pixel white, so the filter blends no black into the edge. The boot view, `src/shell/boot.rs`, draws all but its text from it: each electron and glow from the whole disc, tinted, and the orbits' dots, the tails, the tile's card and the load's hairline from its solid middle. Its `--out` works as `sounds.py`'s does.

```sh
python3 -B tools/boot.py            # write assets/sprites/boot_dot.png
```

`terrain.py` draws the `terrain` family, the town's ground and wall, to `direction.md` and the family's notes, each tile with its normal map baked beside it as `<name>_n.png`. `town_ground` and its variants `_b`, `_c` and `_d` are a cell's 64 × 32 diamond of worn flagstones in soot's first five steps, three slabs a cell whose joints cross its edges at points every ground shares, plain in the band 2 px inside its edges, and inside it a cracked slab with a chipped corner, soot and a tallow drip pooled in a joint, and a brass drain grille; a ground's normal map is flat but for its joints and its story, so no cell's edge shows as a lit line. `town_wall` and its variants `_b` and `_c` are a storey of coursed ashlar 64 × 96 on its cell's diamond, traced as boxes along `View.iso()` under a coping capped in tarnished brass, soot streaked down both faces, its top the lightest face and its right face the darkest; `_b` adds a buttress to each face and `_c` an ossuary niche, three skulls stacked behind a brass grille and an unlit tallow stub on its sill. Each run checks that a ground's rows are the 2, 6, 10 … 62 px that meet their neighbours' with no gap and no overlap, that the band every ground shares and the band every wall shares equal the first tile's, so any two join, that each tile is its size and that every pixel is clear or a colour of the family's palette, and fails writing nothing when one does not. Its `--out` works as `sounds.py`'s does.

```sh
python3 -B tools/terrain.py            # write assets/sprites/
```

`sexton.py` draws the `sexton` family, the Sexton's body, to `direction.md` and the family's notes: one model traced under `View.iso()` on `rig.human`'s skeleton at six heads and 42 px from sole to crown and turned to each of the eight facings, so nothing is mirrored and the saw stays in his right hand, a sheet a clip and facing in `assets/sprites/sexton/` with its normal map baked beside it as `<clip>_<facing>_n.png` and its clip in `assets/animations/sexton/`. He wears an ash-wool habit to the shin, its hood up with a short point behind, a leather apron with its hem stained in rust, a brass-thread stole ending in the Choir's sign with its yoke across his shoulders behind, a satchel at his left hip and in his right hand a bone-handled frame saw, its cheeks and stretcher old bone, its blade soot-dark with a toothed pale edge. `idle` is 4 frames of 64 × 64 whose breath lifts his shoulders a pixel; `walk` 6 frames of 64 × 64 drawn for 120 px a second, each foot landing 8 px of ground ahead of his ground point, standing 2.8 behind it a frame later and leaving the ground 13.6 behind it on the third; `strike` 5 frames of 112 × 80, the saw drawn back, a flat cut through 100 degrees whose pale arc reaches 34 px of ground, the follow-through and the return. Each run checks that no frame draws a pixel on its border, that every pixel is clear or a colour of the family's palette, that the walk's planted boot, as traced, stands where the stride puts its print within a pixel and stays there between its frames with each leg reaching its foot at its length, that his head keeps level through the walk within a pixel, that the strike's arc reaches its 34 px within a pixel and that the Choir's sign, wherever it is drawn, lies whole on the apron but where the saw hides it, centred under the stole's end within a pixel and in every frame of a looping clip's facing or in none, and fails writing nothing when one does not. Its `--out` works as `sounds.py`'s does. `families/sexton/stride.json` is the stride's script: it walks him toward the viewer and then across the screen, capturing every second frame of each under `target/tungsten/stride/`.

```sh
python3 -B tools/sexton.py             # write assets/sprites/sexton/ and assets/animations/sexton/
```

`placeholders.py` draws the `skeleton`, `town` and `outside` families' sprites, the grey box's stand-ins: the site's ground a plain olive diamond of its cell with a faint rim on its two near edges, the town's blighted ground the same in a dark violet, and the site's wall a block of three flat faces; a townsperson a russet tunic over legs; a lantern on a post, a cot with a pillow and a red blanket, a table with three plates, and the engine, an iron block with a copper boiler, a lit mouth and a stack; and the outside's, a gaunt, bone-pale and stooped with red claws, a raider in a rust coat with a long grey gun, a pale round a prefab tints, a teal crate of salvage and a body lying in its shroud. They are not art: no direction holds them, and an art step replaces each whole. Every pixel is clear or opaque and nothing is finer than a face, so the screen holds still as the camera moves; the checker they replaced, 4 px squares on every sprite, changed two pixels in three on every frame of a walk. Each run checks that a ground diamond's rows are the 2, 6, 10 … 62 px that meet their neighbours' with no gap and no overlap, that no pixel is half clear and that a standing sprite's lowest row is drawn, and fails writing nothing when one does not. Its `--out` works as `sounds.py`'s does, and a family's name after it draws that family alone.

```sh
python3 -B tools/placeholders.py            # write assets/sprites/
python3 -B tools/placeholders.py town       # one family
```

Provenance: every file in `assets/sounds/` is synthesized by `sounds.py`, on the toolkit's `synth` primitives, from noise, filters, oscillators and envelopes, and each music pattern is written in it note by note; none is sampled, transcribed or taken from elsewhere, the engine repository's own `assets/sounds/` included. The boot splash's disc is drawn by `boot.py` from the shapes written in it, the icon by `icon.py` from `sprites.py`'s gem, the `terrain` family's tiles by `terrain.py`, traced and painted from what is written in it on the toolkit's `trace` and `noise`, the `sexton` family's sheets by `sexton.py`, traced from the model and poses written in it on the toolkit's `trace`, `rig` and `noise`, and the `skeleton`, `town` and `outside` families' sprites by `placeholders.py` from the shapes written in it. The terrain, the Sexton and the stand-ins are original to this game and the rest to the template it started from, and all ship under its license. Change a sound or a sprite by changing its script and running `tungsten asset build`, and the icon by changing `icon.py` and running it again, so the files and the scripts never disagree.
