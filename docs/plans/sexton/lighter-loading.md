# Engine: lighter loading (`sexton` step 13f) — in progress

- **status:** in progress
- **goal:** A load holds little beyond the pages it fills, a lit picture packed by its drawn box takes four bytes a texel in place of twelve, and a start shares its decode with the worker threads the engine already has. With all the art planned for the game, 94,670 pictures, a start then stays under 3 GiB at its peak and 2 GiB once settled; today it takes 8.2 and 4.2.
- **non-goals:**
  - Letting art go by place. Everything stays loaded, the owner's answer (§2.1).
  - Art prepared ahead of a run, compressed textures, and any change to the art or its detail.
  - Turning the packing on for the game's art, which is Step 13's; a smaller texel for a picture packed whole, a plain one or one under a linear filter.
  - A material on a four-byte page and the sharp-bilinear sampler there, which are Step 14's (Follow-ups).
  - The memory the GPU's allocator keeps spare, and the names and paths of the pictures (Follow-ups).
  - A new dependency, thread, config key or manifest field; a perf row or a sitting (`D-226`). The plan claims no speed-up of a row: its times are a probe's, on art no row holds, and the next release's sitting judges `boot`.
- **files to touch:** by step. Each step: this plan, and `docs/plans/sexton/roadmap.md` for its forced-change row.
  - Step 1: `crates/tungsten-render/src/{sprite,renderer}.rs`; `crates/tungsten/src/asset_loader/{mod,atlas,reload}.rs`, `crates/tungsten/src/tests/asset_loader.rs`; `examples/03_fixtures/tests/integration/{seams_regression,post_regression}.rs`; `examples/02_bench/src/tests/guards/boot.json`; `DESIGN.md`; `api/tungsten-render.txt`.
  - Step 2: `crates/tungsten-render/src/{palette,lib,sprite,lit_sprite,ui,renderer}.rs`, `crates/tungsten-render/src/ui.wgsl`, `crates/tungsten-render/src/tests/{palette,sprite,lit_sprite,ui}.rs`, `crates/tungsten-render/AGENTS.md`; `assets/shaders/{sprite,lit_sprite}.wgsl`; `api/tungsten-render.txt`.
  - Step 3: `crates/tungsten/src/{testing.rs,asset_loader/{mod,atlas,reload}.rs}`, `crates/tungsten/src/tests/{asset_loader,testing}.rs`; `examples/03_fixtures/tests/integration/{seams_regression,post_regression}.rs`; `docs/{assets,known-issues}.md`, `DESIGN.md`; `api/tungsten.txt`.
  - Step 4: `crates/tungsten-core/src/assets/manifest.rs`, `crates/tungsten-core/src/tests/assets/manifest.rs`; `crates/tungsten-render/src/palette.rs`, `crates/tungsten-render/src/tests/palette.rs`; `crates/tungsten/src/asset_loader/{mod,atlas,reload}.rs`, `crates/tungsten/src/tests/asset_loader.rs`; `examples/02_bench/src/tests/guards/boot.json`, if it moves; `docs/known-issues.md`, `docs/perf/benchmarks.md`, `DESIGN.md`; `api/tungsten{,-core,-render}.txt`.
  - Step 5: `examples/04_sexton/tests/game/art_limit.rs`.
  - Step 6: `DECISIONS.md`, `docs/DECISION_INDEX.md`, `ROADMAP.md`; this plan deleted.
  - Not in the roadmap's list for the step: the two files in `assets/shaders/`, which the renderer compiles in; `testing.rs`, which counts the art; 03's two pixel-test files; `DESIGN.md` and the render crate's `AGENTS.md`, which describe what changes.
- **ordered steps:** (1) a load draws and uploads a page as it fills; (2) a lit page at four bytes a texel, in the renderer; (3) the loader packs by it; (4) a load decodes on the map's workers; (5) the limit's test holds 2 GiB alone, and the release is measured; (6) the close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the roadmap's Step 13f done-when holds at the close; the release build meets the owner's bar; no game, fixture or template draws a pixel otherwise than today; this plan is deleted with its citations, and `ROADMAP.md`'s Now line is on Step 13 (`people-art`).

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 13f of [its roadmap](roadmap.md), from its row SX64. Written 2027-01-01 at `dbb6cdb4`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

Step 12e counted the library of people at 1,390 MiB, at twelve bytes a texel with its maps. With the places and today's art that is about 2,013 of the 2,048 the owner allows (Q18), before a demon or a machine is drawn. And a load holds far more than the art: every decoded picture, every page's canvas, its staging copy and the texture, all at once, on GPUs that share the system's memory.

The roadmap asked this plan to measure three things and put them to the owner first: the peak, what stays loaded, and a texel's size. That was done on 2027-01-01; §2.1 has the numbers and the answers. The design was tried whole in a scratch copy, for its memory, its time and its pixels, before this was written.

Steps 13, 13b and 13c, whose art passes 1 GiB, wait for this one. Decisions it stands on: `D-007` and `D-018` (the seam), `D-048` (the atlases), `D-061` (lit sprites), `D-231` (the boot's slices), `D-297` (solid batches), `D-311` (a map on workers), `D-361` (the packing). One new decision at the close (§2.6).

## 1. Audit

Read at `dbb6cdb4`. `core/` is `crates/tungsten-core/src/`, `umb/` `crates/tungsten/src/`, `render/` `crates/tungsten-render/src/`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | A load decodes every file first and keeps each picture, with its maps, in the plan until its filter's pack unit. That unit draws all the class's pages, then uploads them all | `umb/asset_loader/mod.rs:1547-1575`; `umb/asset_loader/atlas.rs:571`, `:634`, `:945` |
| A2 | An upload's staging copy is let go at a submit and a poll. None runs between one page and the next, so the copies of all of them stand together | `render/sprite.rs:748`, `:907`; §2.1's probe |
| A3 | A repack holds every file and picture of its class at once too, and packs onto the class's old handles in order | `umb/asset_loader/atlas.rs:1342`; `umb/asset_loader/reload.rs:1031` |
| A4 | A lit page is three textures, twelve bytes a texel. What reads a page: the sprite draw by its plain, its lit and its material pipelines, and the UI's images | `render/sprite.rs:169-184`, `:1204-1360`; `render/ui.rs:782` |
| A5 | The lit shader reads the picture's RGBA, the normal's `xyz` and the glow's `rgb`, no other channel | `assets/shaders/lit_sprite.wgsl:176-196`, `:225`, `:321` |
| A6 | `"pack": "drawn"` puts a lit nearest picture on a page with no other kind. No manifest in the repository asks for it on a lit one yet, so a new form for that page changes no shipped game until Step 13 | `umb/asset_loader/atlas.rs:720`; `D-361` |
| A7 | A game may list its own `sprite` or `lit_sprite` shader, which replaces the engine's. No game here does, but one that does must go on drawing. 03 loads the engine's manifest, which names both files, and a second entry of one name is refused: a test puts its file in the place of the engine's | `render/sprite.rs:700`; `render/lit_sprite.rs:211` |
| A8 | Each sprite unit counts the sprite units before it, which is quadratic in the files | `umb/asset_loader/mod.rs:1548-1552` |
| A9 | Each path in a manifest is tested and canonicalized by itself: 1.5 s before the first boot frame at 151,000 paths | `core/assets/manifest.rs:319-349` |
| A10 | `workers::map` forks a plain function over an owned value, its outputs in index order and the same at every count; without `SystemWorkers` it is one serial call. The app inserts them before its event loop, so the boot's units have them; `App::new`, the harness, the checks and the guards have none. `D-311` names a system's work, not a load's | `core/workers.rs:260-305`; `umb/app.rs:1218` |
| A11 | 02's `boot` guard runs a plan with no device: `run_headless` skips the packs and decodes every sprite file, on a target whose page calls stop the process. A sprite unit that draws pages must not reach it. The guard's pin, 6,407 allocations, counts that decode and the list it fills | `umb/asset_loader/mod.rs:1512-1530`, `:1073`; `examples/02_bench/src/tests/guards.rs:1099` |
| A12 | 03's lit pictures packed by their drawn box draw what they draw whole, 0 pixels apart in ten captures (§2.1). So whole against drawn, held to 0, tests the texel | `examples/03_fixtures/assets/manifest.json` |
| A13 | A script run watches no files, but a smoke run does when its `tungsten.json` names a manifest: a picture changed on disk shows in a capture 1.6 s after the start, the frame of a start with the change | `umb/app.rs:1115-1140`, `:1211`; `target/lighter/tools/reload.py` |
| A14 | `art_pages`, which counts the art for a test, shelves a class whole from its sizes alone and lets each file's texels go. It refuses a normal map that does not load, where a load draws the picture without it, and does not look at a glow. Its pages must be the load's, so it has to follow the new rule | `umb/asset_loader/atlas.rs:770-820`; `examples/04_sexton/tests/game/art_limit.rs` |
| A15 | In lines of code without tests, by the scratch copy and the landed steps: streaming about 300, the texel 800 (500 in the renderer, 300 in the loader), the start 260. SX64 says S, under 200, for the first and M, to 800, for the second; the third is in no row | roadmap §1.2, §6, SX64; Q1 |

## 2. Design

### 2.1 What was measured, and the owner's answers

The reference machine, release build at `dbb6cdb4`, as the follow-up *What a load holds* did: the process's own memory and its GPU memory added up, every 10 ms. In MiB. `now` is today's art with every sprite that may packed by its drawn box. `full` is that and the accepted people of Step 12e three and a quarter times over, 94,670 pictures and 1,980 MiB at twelve bytes: the count planned. The scratch copy has this plan's design, without the link-time optimization a release has.

| | Peak | Settled | Load | Longest boot slice |
| --- | --- | --- | --- | --- |
| Today's game, today's code | 1,552 | 893 | 0.27 s | 120 ms |
| Today's game, scratch | 1,003 | 825 | 0.24 s | 138 ms |
| `now`, today's code | 527 | 365 | 0.19 s | 46 ms |
| `now`, scratch | 366 | 327 | 0.12 s | 35 ms |
| `full`, today's code | 8,347 | 4,272 | 8.0 s | 1,372 ms |
| `full`, pages let go as they fill, at twelve bytes | 3,282 | 2,829 | | |
| `full`, scratch, all of it | 1,575 | 1,394 | 3.4 s | 316 ms |

On `full` the first boot frame comes at 1.0 s in place of 1.6. Today's game gains little in the scratch copy, since its lit art is packed whole and keeps its twelve bytes.

The owner's answers, 2027-01-01:

| Asked | Answer |
| --- | --- |
| A texel's size, twelve bytes or four | Four. They were told that a material cannot draw such a picture until Step 14 gives it a way, and that Step 14's smoother zoom will cost about twice a plain draw there |
| What stays loaded | Everything. At four bytes the planned art is 671 MiB, 1,377 under the limit |
| A faster start | In this step, on the worker threads the engine has |
| The bar | 3 GiB at the peak and 2 settled: a release start with all the art planned, its process and its GPU memory added up |

**The texel loses nothing.** In a GPU probe the palette page and three maps drew 8,153 accepted pictures 0 pixels apart: sRGB and float frames, four zooms, turned, flipped, tinted, solid, under twelve lights. The art there is needs few values: 1,368 pairs of colour and glow at most, and 190,649 normals. New art adds pairs, a few a ramp, and the normals end at 306,608, all that are of unit length in eight bits a channel. At 2560 × 1440 and three layers a draw took 10.2 ms in place of 23.6 at zoom 1, 3.85 for 6.90 at 2 and 2.74 for 2.55 at 4.

**Whole against drawn.** At `dbb6cdb4`, every lit entry of 03's manifest whole and then packed by its drawn box, frame 5 at 1280 × 720, 0 pixels apart in: `seams`; `seams` under `gpu_depth`; under MSAA 4; under both with an `rg11b10` frame; `lamps` with a cap of 64 lights and of 16; `crypt`; `house`; `items`; and the `ui` scene's `labels` page. Two plain pictures are made lit for it by a derived map, since nothing else draws a lit page that way: `labels`' icon, for the UI, and `seams_white`, the one picture whose batches are solid, by the plain pipeline on the backdrop and by the lit one on the strip. With that each entry of the two sprite files, made to draw red, turns 2,560 pixels or more, the solid two under `gpu_depth` alone. Eight pixels differ where the camera is turned (`lamps:turned`, `lamps:few`), a tie between texels that the packing makes and not the texel, so the tests leave those out.

**What was tried and left.** A palette set a page, the scratch copy's first form: as small and as exact, with more code, since a page's set moves and repacks with it. Smaller blocks in the GPU's allocator (Follow-ups).

**The tools**, machine-local in `target/lighter/tools/`, made for this plan and tried at `dbb6cdb4`:

- `probe.py <binary> <game folder> [--peak MiB] [--settled MiB]`: the memory, the `startup:` and the `Packed` lines. Exit 1 past a bar: today's release on `full` reads 8,199 and 4,268 and fails.
- `shots.py <binary> <game folder> <out>`, then `same.py <folder> <folder>`: 42 frames of the fight's script through four zooms, and the pixels apart, exit 1 if any. `target/lighter/before/{game,now}` hold them at `dbb6cdb4`. Two builds of it, debug and release, read 0 apart.
- `stage.py <fixtures binary>`: the ten captures above, exit 1 if a pixel is apart; with `--reach <entry>,<entry>`, the pixels that turn with each entry of each sprite file red, exit 1 where none does. `reload.py`: a picture changed on disk, in place and grown. Both for the tests to be written from. `packed.wgsl`: the probe's shader. `prototype.diff`: the scratch copy's code, for its shape and its numbers; it reads environment variables and has no tests, and is not to be pasted.

They need `PATH="$PWD/target/py/bin:$PATH"`, and `target/lighter/{now,full}`, which `mklib.py`, then `mkgame.py now 0` and `mkgame.py full 3.257`, make again from Step 12e's accepted pictures. All of it goes at the close.

### 2.2 A page as it fills (Step 1)

A filter's pictures divide as they do today by what page they may share: packed whole; drawn and lit; drawn and plain. Each such kind gets a store of what waits for a page: the pixels in one growing buffer a map, so that once past the allocator's threshold it goes back to the system when it is let go, and a row a picture of its name, its cell and its place in the buffer.

- **When a page is drawn.** A picture that comes in adds its cell, `(w + 1)(h + 1)` texels, to its kind's count. Once the count passes a page's area the kind is shelved by today's rule. Every page but the last is drawn, uploaded and let go; the pictures of the last stay in the store. The filter's pack unit does the same and keeps none back. On the accepted people that took 0 to 1.6 % more texels than one pack of them all.
- **Its sprites register at the filter's pack unit**, all at once, as today. A load that fails before that, a plan's or the public call's, drops the pages it has drawn and registers none of them.
- **A manifest whose classes each fit one page a kind changes nothing:** the same shelves, page sizes, cells, UVs and handles in the same order, since every page waits for its pack unit. So no golden moves. Past that a page takes its handle as it is drawn, so a linear page may come before a nearest one; nothing orders by a handle. A page of whole pictures carries maps when one of them is lit; today's rule asks the whole class, which on one page is the same.
- **How a page is drawn.** Its textures are opened empty. Then a map at a time, 512 rows at a time: the rows are drawn into one buffer and written, and the staging copy is let go before the next. The bytes are those of today's page.
- **The renderer's calls.** `open_page(handle, kind, width, height, filter)` with `PageKind::{Plain, Lit}`; the writes are today's `write_subtexture` and `write_subtexture_lit`. `finish_uploads()` submits nothing and waits for the queue, which lets every staging copy go, on Vulkan, Metal and DX12 alike. `move_page(from, to)` puts a page under another handle in place of what is there. `upload_texture` and `upload_lit_texture` stay, for the boot group and example 02.
- **A picture too large for a page** fails as it comes in, with today's message.
- **With no device** (`LoadPlan::run_headless`) a sprite unit decodes its file and lets it go. Nothing is stored for a page and no page is asked for. The list of pictures it filled is gone, so 02's `boot` pin moves by that list's few allocations.
- **A repack** groups its sprites by file, decodes a file, hands its pictures on and lets it go, and fills pages under fresh handles. When all have drawn, each is moved under the class's old handles in order, as today. When one fails, the fresh pages are dropped, the last ones stand and the class owes its repack (`D-361`). For that moment both sets of pages stand: 0.7 GiB more at the size planned, in a development run.
- **Timings.** What a sprite unit spends drawing pages counts as `pack`, not `sprites`.
- `load_sprites`, the public call, goes the same way. So does `art_pages`, by the stores and their rule with a target that draws nothing, since its pages must be the load's. It still refuses a normal map that does not load, and from Step 3 a glow too, since the palettes count its colours. For that, `LoadTarget` gives up its page calls to a trait of their own, which it extends.

### 2.3 The palette page, in the renderer (Step 2)

A page whose texels are numbers into palettes is called a palette page here and in the code, where "packed" already means placed on any page.

**A word.** The page is one `Rgba8Unorm` texture of 32-bit words. Bits 0 to 12 number a pair, a picture's RGBA with its glow's RGB; bits 13 to 31 number a normal's RGB, of 524,288. Pair 0 is kept for the clear texel, which leaves 8,191 for what is drawn. Word 0 is every texel of alpha 0, whatever its other channels hold, since it draws nothing in any of the readers (`D-361`'s cut rests on the same). What the shader reads of no texel is not kept (A5).

**The palettes.** One set for the whole nearest class, in three textures made once at full size when the first palette page opens, 2,162,688 bytes in all: the pairs' colours, 128 × 64 `Rgba8UnormSrgb`; their glows, 128 × 64 `Rgba8Unorm`; the normals, 1024 × 512 `Rgba8Unorm`. While the game runs the set is only added to. So a word on a page never changes its meaning, and a repack that fails leaves the last pages right.

`render/palette.rs` holds `PagePalettes`: it packs a picture, all or nothing, into words, adding what it lacks; a picture that needs more than the room left changes nothing and is refused. It also reads a word back, for tests, and its room is an argument, which tests make small. It knows no `wgpu` type.

**The shaders.** A group of their own, one layout for the three readers: binding 3 the nearest sampler, 4 the page, 5 colours, 6 glows, 7 normals.

```wgsl
let b = vec4<u32>(round(textureSample(t_page, s_lit, uv) * 255.0));
let c = b.x | ((b.y & 31u) << 8u);
let n = (b.y >> 5u) | (b.z << 3u) | (b.w << 11u);
```

Then `textureLoad` of the colour and the glow at `(c & 127, c >> 7)` and of the normal at `(n & 1023, n >> 10)`, and today's `lit(…)`. Entries: `fs_palette` and `fs_palette_solid` in `lit_sprite.wgsl` and `sprite.wgsl`, `fs_palette` in `ui.wgsl`. The entries that exist do not change by a byte.

**The pipelines.** Built when the first palette page opens, or when a game's own file with the entries is taken, so a game with neither builds and holds nothing. A second `LitSpritePipeline` takes the layout and the entries' names as arguments and brings its solid and tiled pipelines and its reload with it. The plain pipeline gets a pair, the UI one. `PipelineKey` gains the palette kinds, and the choice of a batch's key is a function of the batch and its page's kind, tested with no device. Every one sets the same blend, depth, MSAA and frame format as the one it stands beside. A frame walks the lights' tiles only when both lit pipelines can, and `Renderer::light_cap` asks both, since a game's own lit file may lack the tiles.

**The page in the pools.** It sits in the plain pool with a mark and its own bind group. What hands a page's bind group out says which kind it is, so a reader that does not ask cannot bind the wrong one. An upload on its handle, a drop and a move treat it as any page.

- A batch with a material on a palette page is drawn plain, with one warning a page, until Step 14. A lit sprite never ran its material (`D-061`), so this reaches an `Unlit` one alone. In the game only a hit's flash names one, on lit sprites, which take it from their block as today.
- A game's own `sprite` or `lit_sprite` file without the new entries keeps the engine's for palette pages, with a warning that names the entry; a file that has them is used. One that has them and does not build is refused whole, as any shader file is: every pipeline of the file is built before one is put in place, so no frame draws by two revisions. A reload does as a start.

`open_page` takes `PageKind::Palette`, and `write_palettes(&PagePalettes, from)` writes the entries added since `from`.

### 2.4 The loader packs by it (Step 3)

- **Which pictures:** lit, under a nearest filter, and packed by their drawn box. No new field. A lit picture packed whole keeps its three maps at twelve bytes, a plain one its four, a linear one what it has (Q2).
- **No room.** A picture the palettes refuse goes on a page with maps, a kind of its own, and the log says how many did. So no art fails to load, and none takes more than it does today.
- **The log** says how many of a class's pages are palette pages, when any is: `Packed 434 Nearest sprites → 3 atlas pages, 1 of them a palette page`. A picture refused is counted there too. The pixel tests hold that line to a palette page and to none refused, so every lit picture they draw is on one.
- **The palettes** go up after the page whose pictures added to them. The set stays in `AtlasRegistry` for reloads.
- **A reload in place** writes by the kind of the page its cell is on, which `AtlasRegistry` keeps. On a palette page it packs the changed picture against the set, writes what it added, then the cell. With no room left the class repacks, and the picture goes on a page with maps. Entries that no picture uses any more stay until the next start.
- **The counts.** `ArtPage` gains `palette`, and its `bytes` is four a texel for such a page, plus the palettes' 2.1 MiB. Each such page counts them, so a game with several counts a few MiB it does not hold.

### 2.5 The start on the workers (Step 4)

- **A batch.** A sprite unit whose pictures are not ready decodes the next files together on `workers::map`, as many as about 10 MiB of decoded texels a participant holds, and at least one. A file counts for its picture and for each entry's cut of it, with their maps: its header, read in a fork ahead of the batch, and the manifest give the sizes. An Aseprite file goes alone. The units after it find theirs ready. The job takes the manifest, the files' lists and the palette set by value and gives them back, as `map` asks. Where `workers::forks` says no, a unit decodes its own file as today.
- **The palettes.** Each worker packs its pictures against the set as it stood when the batch began, and lists what each picture lacks, numbered past the set's end. The main thread takes the pictures in the files' order, all of one or nothing: it finds or adds what the picture lacks and changes those words alone. When one no longer has room, since ones before it in the batch took it, its file is decoded again there, and all the file's pictures are taken from that one read as the serial load takes them. A picture a worker refuses, the serial load refuses too: what earlier ones add shortens its list by no more than it shortens the room. So the set, the words, the refusals and the pages are the serial load's at every count of workers, byte for byte.
- **Errors.** The first in the files' order is the load's, as in the serial load, and the load fails as §2.2 says.
- **The repack** decodes by the same batches.
- **The counts.** The plan counts the sprite units it has run in a field (A8).
- **The paths.** A load of a manifest reads each folder once, its canonical path and its plain files' names. A path that names one of them, letter for letter, is that folder's path with the name. Every other, a link, a name in another case, one that is not there, one that leaves the folder, goes today's way and fails or resolves as today.
- The waiting thread works too, and the window still answers between slices. No component or resource takes a `Send` or `Sync` bound, and no thread is added: `AGENTS.md`'s line stands.

### 2.6 What each commit also lands

The text of what it changes, in the step's docs, and a forced-change row a step from 84 on, `landed:`. One decision at the close, short, of what landed: a load holds a page and not a class, so a class past a page is shelved a page at a time in the files' order (amends `D-048` and `D-231`); the palette page (amends `D-061` and `D-361`); a load's decode on the map's workers, where `D-311` names a system's work (amends it and `D-231`).

## 3. Steps

**Every step 1 to 5** passes, each → exit 0: `cargo fmt --all -- --check`; `just capped just check`, every recipe digest and guard in it; `just repo-check`; `just ctx`; `just api`, then `just api-check`. Steps 1 to 4 also pass `just smoke`, `just perf counters` and `just visual`, and `git status --porcelain -- '*.png'` prints nothing after it: no golden retaken. `just preflight docs/plans/sexton/lighter-loading.md --step N` runs before a step, `/code-review medium` before its commit. Each new test is seen to fail with the lines it guards undone, the failure quoted. One pin may move, 02's `boot`, in Steps 1 and 4 (A11): its evidence row has the count before and after and the cause, and it is rewritten by `TUNGSTEN_GUARDS_WRITE=1` on `guards_boot` alone and then run twice. Any other that moves stops its step. Heavy commands go through `just capped`; checks that share nothing run side by side.

- `CORE`, `RENDER` and `UMB` are `cargo test --locked -p <crate> --lib --` for `tungsten-core`, `tungsten-render` and `tungsten`. After each, the names; the count printed is the count of names given, since a name that matches nothing still exits 0. A test may be renamed in its step if the evidence row says so.
- `PIXELS` is `TUNGSTEN_VISUAL_REGRESSION=1 cargo test -p example-03-fixtures --test integration --locked --`, on the reference machine. Without the variable those tests pass and compare nothing.
- **FRAMES** → exit 0, with `42 frames, 0 pixels apart` printed twice:

```sh
(export PATH="$PWD/target/py/bin:$PATH"; T=target/lighter; B=target/debug/example-04-sexton
just capped cargo build --locked -p example-04-sexton || exit 1
for g in game now; do
  D=$T/now; if [ $g = game ]; then D=examples/04_sexton; fi
  python3 $T/tools/shots.py $B $D $T/after-$g && python3 $T/tools/same.py $T/before/$g $T/after-$g || exit 1
done)
```

### Step 1: A page as it fills

- **Files:** Step 1's list in the header, as each step's below.
- **Change:** §2.2. Sets this plan's `status: in progress`. First, before the loader changes, 03's test of a picture changed on disk, which passes at `dbb6cdb4` (A13): a stage whose `tungsten.json` names the fixtures' manifest, a smoke run at a cap of 240 frames a second, and the file changed once the log says `Packed`. One case is `lit.png` taking `lit_n.png`'s bytes, in its own cell; the other `margin.png` taking `stack.png`'s, three times as wide, which repacks the class.
- **Done-when:**
  - `UMB a_page_is_let_go_before_the_next_file_is_read a_kinds_last_pictures_wait_for_the_pack a_repack_holds_a_page_at_a_time_and_keeps_its_handles a_failed_repack_drops_its_fresh_pages a_failed_load_drops_its_pages_and_registers_none` → `5 passed`. The first three load more than three pages' worth on a target whose pages are 64 a side, which counts the texels held after every unit; each sprite's cell reads back its own picture and maps. In the second, a nearest class of one page beside a linear one of several keeps the sizes, cells and UVs it has today. The fifth breaks the last file, once in a plan and once in what `load_sprites` calls.
  - `UMB asset_loader` → exit 0. Tests that read the target's list of uploads read the new calls; none of their page sizes, handles, cells or bytes changes, which the evidence row says of each.
  - `PIXELS a_picture_changed_on_disk_shows_as_the_scene_runs` → `1 passed`.
  - FRAMES.
- **Commits:** `test(fixtures): a picture changed on disk shows as the scene runs`, then `perf(assets): a load draws and uploads a page as it fills`.
- **Moves:** `api/tungsten-render.txt`; 02's `boot` pin; page sizes, handles and cells of a class past one page a kind, which no game here has.

### Step 2: A lit page at four bytes, in the renderer

- **Change:** §2.3. Nothing opens such a page yet: Step 3 does, and its tests draw it. If Step 3 is skipped this one is taken back with it.
- **Done-when:**
  - `RENDER a_word_reads_back_its_picture_its_glow_and_its_normal a_picture_past_the_room_changes_nothing the_shaders_read_a_word_as_it_is_written every_palette_entry_binds_its_layout a_material_on_a_palette_page_draws_plain` → `5 passed`. The first takes 100,000 seeded texels, the first and the last of both numbers, and clear texels of any colour, which all read back as word 0. The third holds the three files' lines to the packer's shifts, as `tests/lighting.rs` holds the lit shader's.
  - `cargo test --locked -p tungsten-render` → exit 0, `tests/shader_coverage.rs` in it.
  - `rtk proxy git diff --numstat HEAD -- assets/shaders crates/tungsten-render/src/ui.wgsl` → three files, `0` in the second column of each: lines are added and none is changed.
  - FRAMES.
- **Commit:** `feat(render): a lit page at four bytes a texel`
- **Moves:** `api/tungsten-render.txt`.

### Step 3: The loader packs by it

- **Change:** §2.4.
- **Done-when:**
  - `UMB a_lit_drawn_picture_packs_at_four_bytes_a_texel a_picture_past_the_palettes_keeps_its_maps a_changed_picture_shows_on_its_palette_page a_full_palette_repacks_at_a_reload a_failed_repack_leaves_the_palette_pages_right the_art_counts_a_palette_page_at_four_bytes` → `6 passed`. The first reads every texel that is not clear back to what the same manifest's three maps give it, and every clear one as clear. The last has a picture whose glow does not load, which the count refuses.
  - `PIXELS a_palette_page_draws_what_three_maps_draw a_lit_file_without_the_palette_entries_keeps_the_engines a_picture_changed_on_disk_shows_as_the_scene_runs` → `3 passed`. The first takes §2.1's ten captures, staged as there, each at 0 pixels apart, and reads in each log that there is a palette page and no picture refused. It is seen to fail with `ui.wgsl`'s palette entry red; the next line shows the other four reached. The second has two files, each in the place of the engine's `lit_sprite.wgsl`: one without the entries, and one that reddens the ordinary entry and gives the palette one a binding its layout lacks. Naga accepts that and the pipeline does not, so it must change no pixel on either kind of page, with the pipeline's error in the log. The third gains both its cases on a palette page, which its log shows before the change: its manifest packs every lit picture by its drawn box and lights `margin.png`'s entries by a map derived from the picture, which grows with it. Staged so, at twelve bytes, both hold at `dbb6cdb4`.
  - `PATH="$PWD/target/py/bin:$PATH" python3 target/lighter/tools/stage.py target/debug/example-03-fixtures --reach fs_palette,fs_palette_solid` → exit 0: every entry turns pixels, so no capture passes for want of reading a palette page. It finds an entry by its first line, written as `fs_main`'s is.
  - FRAMES. `now` packs its lit pictures at four bytes here, so this is the real game's art against twelve.
- **Commit:** `feat(assets): a lit picture packed by its box takes four bytes a texel`
- **Moves:** `api/tungsten.txt`; `chosen_frames_share_no_page_with_the_rest` and `a_lit_frames_maps_are_cut_with_its_picture`, which find the lit drawn page's maps in its words.

### Step 4: The start on the workers

- **Change:** §2.5.
- **Done-when:**
  - `CORE a_folder_read_once_resolves_as_each_file_alone` → `1 passed`: a plain name, one in another case, a link, one that is missing, one that leaves the folder, each against today's function.
  - `RENDER palettes_merged_in_order_are_the_serial_ones` → `1 passed`, two pictures after one last place among its cases, once for the pairs and once for the normals.
  - `UMB a_load_on_workers_is_the_serial_one a_batch_refuses_what_the_serial_load_refuses the_first_broken_file_is_the_loads_error a_batch_keeps_to_its_budget` → `4 passed`. The first two compare pages, palettes and registry byte for byte at 1, 2, 3 and 6 participants, forced to fork, the second with room for half of what its pictures bring and files of several pictures among them. The last has a file that 64 entries name whole.
  - `PIXELS a_picture_changed_on_disk_shows_as_the_scene_runs` → `1 passed`.
  - FRAMES.
- **Commit:** `perf(assets): a load decodes on the map's workers`
- **Moves:** `api/`; the `boot` row's figures at its next sitting.

### Step 5: The limit, and the release measured

- **Change:** `art_limit.rs` holds the art to the owner's 2,048 MiB alone: the constant that stopped it at 1,024, its comment and its assertion go, and the pages it prints say which are palette pages. Then the release is built once and measured.
- **Done-when:**
  - `cargo test --locked -p example-04-sexton --test game art_limit -- --nocapture` → exit 0, `2 passed`, its two sums quoted.
  - `rg -q 'UNTIL_A_LOAD_HOLDS_LESS' examples/04_sexton/tests/game/art_limit.rs; test $? -eq 1` → exit 0.
  - `just capped cargo build --release --locked -p example-04-sexton` → exit 0, about six minutes. Then three times `python3 target/lighter/tools/probe.py target/release/example-04-sexton target/lighter/full --peak 3072 --settled 2048` → exit 0, with the worst run quoted beside §2.1's before; once each on `target/lighter/now` and `examples/04_sexton`, quoted.
  - On `full`, `loaded` under 5 s and `slice_max` under 500 ms, the workers' worth, quoted as information: a miss is reported, not a stop.
- **Commit:** `test(sexton): the art is held to its two gibibytes alone`
- **Moves:** nothing else.

### Step 6: Close

- **Change:**
  1. The decision (§2.6) under the tungsten-decision skill, with its index row and the markers on what it amends.
  2. In the roadmap: the evidence row, at most 1,500 characters; SX64 and Q18 as measured; §2.4's *One limit* and §6's line on 1 GiB, both met; Step 14's **Change**, which gains what its materials and its sampler need of a palette page; the three follow-ups on the art's memory, closed or counted again at four bytes.
  3. The follow-ups below to their homes. `ROADMAP.md`'s Now line on Step 13 (`people-art`).
  4. This plan and its citations deleted. `target/lighter`, all of it this plan's, goes after the commit, once every check below has passed: `python3 -c "import shutil; shutil.rmtree('target/lighter')"`.
- **Done-when:** the roadmap's list, each → exit 0 or quoted:
  - The peak and settled memory of the release before and after, against 3,072 and 2,048 (Step 5's). Nothing loads during play, so no frame is measured for it.
  - `just visual`, no golden retaken; `just smoke`; `PIXELS a_picture_changed_on_disk_shows_as_the_scene_runs`.
  - `cargo test --locked -p example-04-sexton --test game art_limit`.
  - `just capped just check`; `just repo-check`.
  - The game as the demo: `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli -- run --script scripts/day.json` → exit 0.
- **Commit:** `docs: close lighter-loading, sexton step 13f landed`
- **Ends with:** the commits, the evidence, what the owner should try, the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Streaming is about 300 lines where SX64 says S, and the faster start, 260, is in no row (A15). The roadmap says a gap larger than its row stops at its plan with the finding. Go on? | **The owner's.** They chose both with their numbers on 2027-01-01, before the lines were counted; this plan's end is that stop, its hand-over names the sizes, and running the prompt is the yes, as Step 12d's Q1 was. Nothing smaller meets the bar: at twelve bytes the planned art peaks at 3,282 |
| Q2 | Should a lit picture packed whole take four bytes too? | No. Its page is what every game's lit art stands on today, and Step 13 has every sprite that may choose the packing do so. The form would take it, if a game ever needs it |
| Q3 | One palette set for the class, or one a page? | One. It holds six times the pairs and nearly three times the normals that the art there is needs, and every normal of unit length |
| Q4 | A page's drawing still holds one boot frame, 0.2 to 0.3 s for a full one | Accept: 1.4 s today. A page could be drawn over several slices if a player's start ever shows it |
| Q5 | A repack during play holds both sets of pages for a moment | Accept: it is a development run's, and a failure then loses nothing |
| Q6 | Should the batch's budget be a setting? | No. It follows the participants, and twice as much adds about 60 MiB to the peak |

## 5. Invariants

- **May move:** `api/` (1 to 4); the bytes, form and number of pages of a class with lit `drawn` pictures (3), or of more than a page a kind (1), which no shipped game has; the log's `Packed` line (3); the `startup:` line's figures and 02's `boot` pin (1, 4).
- **Must not move:** a golden; a pixel of any game, fixture or template; the pages, cells, UVs and handles of a manifest whose classes each fit one page a kind and of whose pictures the palettes refuse none; the bytes of an entry point that exists; `SpriteInstance`, the batches and their order; a guard's pin but `boot`'s; a recipe's digest; a manifest's fields; the seam, core without `wgpu` and never calling render; the engine's threads.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped with its reason, and go on with the steps that do not depend on it. Step 1's first commit, a test that holds without the rest, stays. 3 needs 1 and 2, 4 needs 1 and 3, 5 needs 1 and 3. 2 is of use to 3 alone: if 3 is skipped, a commit takes 2 back.
- The close needs all five: the roadmap asks for 1, 2, 3 and 5, and the owner for 4. With any of them skipped there is no close. The plan and `target/lighter` stay, the log says what is missing, and the report ends with it in place of the next step's prompt.
- The probe is over the owner's bar in Step 5: stop there and report; the roadmap says the owner picks what gives. Nothing is trimmed to pass.
- A pixel differs in FRAMES or in `PIXELS` on a palette page: stop. The texel's whole case is that it loses nothing.
- Streaming, the texel (Steps 2 and 3 together) or the start past one and a half times what Q1 puts to the owner, 450, 1,200 and 390 lines: stop with the count, since that is no longer what they said yes to.
- A step needs a new dependency, a thread, a `wgpu` type in core, a call from core to render, or a change to `SpriteInstance`: stop with the finding.
- A golden would have to be retaken: stop.

## 7. Critique

Round 1, 2027-01-01, on the draft at `dbb6cdb4`: ten findings, eight right and two right in part, `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 120.1 s, tokens in 638089 (cached 593101), out 4868 (reasoning 1445), commands 13, output 110.4 KB (largest 18.4 KB), usage 5h 0% → 6%, week 0% → 1%`. Two of them, 1 and 4, were audit rows carried over from notes; every other row was read again at the code and stands.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | High: a load with no device runs the sprite units, on a target whose page calls stop the process, and 02's `boot` guard counts that run | `run_headless` and `NoDevice`, `umb/asset_loader/mod.rs:1512`, `:1073`; `guards_boot` | Right | A11 rewritten; such a unit decodes and lets go (§2.2); the pin may move, in Steps 1 and 4, and its file is in their lists |
| 2 | High: no rule for a batch whose pictures together pass the palettes' room | §2.5's text; the counts of both limits worked through | Right | A picture is taken whole or refused as the serial load refuses it, in the files' order; a test for it, and the merge's test covers both limits |
| 3 | High: a linear page drawn while files decode takes its handle before the nearest pages do | Every use of a `TextureHandle`: compared and hashed, never ordered | Right | The promise is now of a manifest whose classes each fit one page a kind; a case in Step 1's second test |
| 4 | Medium: `art_pages` keeps no texel, and refuses a map a load forgives | `umb/asset_loader/atlas.rs:770-822` | Right | A14 rewritten: it follows the new rule because its pages must be the load's |
| 5 | Medium: a reload that swaps one of a file's pipelines and keeps another draws a frame by two revisions | `rebuild_with_shader`, `rebuild_shader_pipelines` | Right | All of a file's pipelines are built before one is put in place; 03's test gains the case |
| 6 | Medium: word 0 is both the clear texel and the first pair | §2.3's text | Right | Pair 0 is the clear texel's; the tests compare what draws and read a clear one as clear |
| 7 | Medium: a page count in the log does not show that a picture was drawn from a palette page, nor that a material was left out | `Packed`'s line; the draw's choice, `render/sprite.rs:1240-1262` | Right in part: a lit `drawn` picture is on such a page or counted as refused | The refused count is held to none, each of the three entries is broken in turn, and the choice of pipeline has a test of its own |
| 8 | Medium: FRAMES exits 0 when a run fails | Run with a game that fails, one that draws nothing, and frames that differ | Right | `exit 1` at each link, and `shots.py` gives the game's code; the three now exit 1 |
| 9 | Medium: Step 3 needs Step 2, and the close could follow a skipped step | §6's text | Right | Both said in §6; with a step skipped there is no close |
| 10 | Medium: the sizes past their rows stop the roadmap's run at this plan, and the plan only asks | Roadmap §6; Step 12d's plan, its Q1 | Right in part: the stop is this plan's end | Q1 says so, and §6 stops again at one and a half times what the owner was told |

Round 2, 2027-01-01, on the plan without this section and the log: eight findings, seven right and one right in part, `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 122.2 s, tokens in 573161 (cached 528267), out 4917 (reasoning 2232), commands 14, output 124.4 KB (largest 26.1 KB), usage 5h 6% → 11%, week 1% → 2%`. There is no third round, so no critic has read these changes. Carrying out 2.5 and the first round's 7 at the captures showed one more fault in the same check: none of the ten drew a solid batch from a lit page, so `fs_palette_solid` would have gone untested in both files. The stage lights `seams_white` for it, and `--reach` is a done-when.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High: the public load checks every file before it touches a registry today, and a streamed one could fail with pages up and sprites registered | `load_sprites`, `umb/asset_loader/atlas.rs:914-945` | Right | Sprites register at the pack unit, and a load that fails drops its pages (§2.2); a fifth test in Step 1 |
| 2.2 | High: a picture the palettes refuse leaves a page it would share today, so a manifest of one page a kind can change | §2.4 against §5, whose *May move* had it and whose *Must not move* did not | Right | The promise leaves such a manifest out. None here has one |
| 2.3 | Medium: a file many entries name holds many cuts, and its header counts one | `decode_file_sprites`, `umb/asset_loader/atlas.rs:408-472` | Right | Each entry's cut is counted, from the manifest; the budget's test has 64 entries on one file |
| 2.4 | Medium: a refused picture decoded again can come from another revision of its file than the pictures beside it | The same; a file is one read today | Right | The whole file is taken from the second read |
| 2.5 | Medium: a shader broken where Naga sees it never reaches the swap the test is for; and a case after a good file of the game's own | `reload_shader`, `apply_shader_module`, `render/renderer.rs:1085-1126` | Right in part: what stays is whatever is live, whichever file built it, so one case holds both | The broken file passes Naga and fails its pipeline, and the log must say so |
| 2.6 | Medium: `art_pages` refuses a broken normal map and passes a broken glow | `umb/asset_loader/atlas.rs:791-799` | Right | A14 says so; from Step 3 it refuses both, with a case |
| 2.7 | Medium: the picture that grows is plain, so it never stands on a palette page | 03's manifest; the case staged lit and run at `dbb6cdb4` | Right | Its entries are lit by a derived map, which grows with the picture; whole and drawn, in place and grown, all four pass today |
| 2.8 | Medium: Step 1's first commit survives its rollback unsaid, and the close deletes the tools before its checks | §6, Step 6 | Right | Both said; `target/lighter` goes last |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2027-01-01 | done | **First:** 03's test of a changed picture, `02436696`, which passed on the loader as it was. **Done-when:** the five names → `5 passed; 0 failed`; `UMB asset_loader` → `151 passed; 0 failed`; `PIXELS a_picture_changed_on_disk_shows_as_the_scene_runs` → `1 passed`; FRAMES → `42 frames, 0 pixels apart` twice, exit 0. **Every step:** fmt, `just capped just check` (7,999 passed, 70 skipped), `repo-check`, `ctx`, `api`, `api-check`, `smoke`, `perf counters`, `visual` → exit 0 each; no `.png` changed. Preflight named 90 candidates outside the list; none was forced. **The pin:** 02's `boot`, `allocations: 6407 -> 6210`, and nothing else in it. A decoded picture no longer clones its entry's paths, recipes, points and boxes, and the list it filled is gone. Written on `guards_boot` alone, then `1 passed` twice. **Seen to fail**, the lines undone: pages drawn only at the pack unit, `a_page_is_let_go…` `28: 4169`, `a_repack_holds…` `18274` texels held; the last page drawn with the rest, `a_kinds_last…` `10 pages`; fresh pages not moved, `a_repack_holds…` `left: [TextureHandle(8), …] right: [TextureHandle(0), …]`; surplus pages kept, the same, `left: 7 right: 2`; a failed load's pages kept, `a_failed_load…` `a plan: and dropped`; a failed repack's kept, `a_failed_repack…` `half saved: the last pages stand`. A sixth test, `a_page_goes_up_a_band_of_rows_at_a_time`, holds the staging copies to 512 rows: without the wait, `left: 6291456 right: 4194304`. **Tests that read uploads:** `a_sheets_frames_pack_as_their_own_images_would`, `points_reach_the_registry_on_every_path` and `boxes_reach_the_registry_on_every_path` read the new calls, two more decode by the new name; no page size, handle, cell or byte they expect changed, and a lit page is one entry where it was two. **Review:** one finding, that a repack needs the GPU's memory for both sets of pages; it stands by Q5, and `DESIGN.md` says so. **Size:** 396 lines of code in, 358 out, 452 in with the page lister that only the `testing` feature builds. A first version, 664 in, was past §6's 450 and was written again in place. | `target/lighter/logs/every.log`, `target/lighter/tools/step1.json`, machine-local |
| 2 | 2027-01-01 | done | **Done-when:** the five names → `5 passed; 0 failed`; `cargo test --locked -p tungsten-render` → exit 0, `273 passed` and `11 passed`, `tests/shader_coverage.rs` in it; the shaders' numstat → `46 0`, `32 0` and `30 0`, three files; FRAMES → `42 frames, 0 pixels apart` twice, exit 0. **Every step:** fmt, `just capped just check` (8,005 passed, 70 skipped), `repo-check`, `ctx`, `api`, `api-check`, `smoke`, `perf counters`, `visual` → exit 0 each; no `.png` changed. The first `just check` stopped on a clippy lint in a test's helper; the one quoted is the rerun. Preflight named 81 candidates outside the list; none was forced. **Seen to fail**, the lines undone: the clear texel packed like any other, `a_word_reads_back…` `78:43: the set has them all`; 12 bits for a pair, the same, `left: (8191, 4095) right: (8191, 8190)`; no check of the room, `a_picture_past_the_room…` `right: None`, and a set with no room at all, `[0, 1] left: Some([[1, 0, 0, 0]]) right: None`; a shift changed in `lit_sprite.wgsl` and in `ui.wgsl`, `the_shaders_read_a_word…` ``no longer reads `let n = …` `` and `` `let c = …` ``; the rows to write begun one late, `attempt to subtract with overflow`; a binding moved, `every_palette_entry…` `(6, "texture")` for `(8, "texture")`; a material kept, `a_material_on_a_palette_page…` `left: Material(MaterialAssetId(7)) right: BuiltIn { solid: false, palette: true }`. A sixth test, `a_file_draws_a_palette_page_when_it_has_both_entries`, fails with every file taken, and with the entries looked for in the file's text, where a comment names them. **Review:** three findings, all right and fixed: a set made with room for no pair never refused one; a palette page opened under a linear filter drew nothing, and is now a documented panic; an entry named in a comment alone counted as there, and is now read from the parsed module. The panic has no test. **Speed:** `pack` takes 8.2 ns a texel in a release build and 57 in a development one, measured over 4.0 million texels of the accepted people; the standard hasher takes 17.2, and a development build without `#[inline]` 155, so both stay. **Size:** 677 lines of code in, 102 out, of the 1,200 that §6 gives this step and the next. | `target/lighter/logs/every.log`, `check2.log`, `target/lighter/tools/step2.json`, `step2b.json`, machine-local |
| 3 | 2027-01-01 | done | **Done-when:** the six names → `6 passed; 0 failed`; `PIXELS`, its three names → `3 passed; 0 failed`; `stage.py --reach fs_palette,fs_palette_solid` → exit 0, every entry turning pixels (`sprite`'s 865,141 and 861,045 at the most in a capture without MSAA, `lit_sprite`'s 16,384 and 2,560); FRAMES → `42 frames, 0 pixels apart` twice, exit 0. **Every step:** fmt, `just capped just check` (8,014 passed, 70 skipped), `repo-check`, `ctx`, `api`, `api-check`, `smoke`, `perf counters`, `visual` → exit 0 each; no `.png` changed, and `boot`'s pin stood. Preflight named 148 candidates outside the list; none was forced. **Two scenes changed:** §2.1's ten captures had `crypt` and `house`, which find their manifests by the crate's folder, so a stage never reached them and their two zeros there compared a frame with itself. `town_iso` and `sim_night` stand in their place in the test, and both manifests are staged, the engine's and the fixtures'. `target/lighter/tools/scenes.py` lays the files over the tree's in a mount namespace instead, and so reaches every scene: at four bytes against twelve, both packed by the box, 0 pixels apart in the 22 that repeat themselves, 859,556 pixels of `crypt` and 569,613 of `house` drawn from a palette page; `transition` and `ui`'s first page move by the wall clock and differ from themselves. Packed by the box against whole, `crypt` is 11 apart, `lighting` 5 and `harbour` 2, at twelve bytes as at four: the packing's ties, `D-361`'s known limit, and nothing of the texel's. **Seen to fail**, the lines undone: no palette page, `a_lit_drawn…` `assertion failed: words.palette`, `the_art_counts…` `([8, 11], true, false, 1056)` for `([8, 11], false, true, 2163040)`; a page's palettes not written, `a_lit_drawn…` `no entry found for key`, and a reload's, `a_changed_picture…` the same and in pixels `lit.png: pixels apart from a start with the change`; refusals not counted, `a_picture_past…`; no room taken for a fit, `a_full_palette…` `lamp 90 left: 2 right: 4`; a repack with palettes of its own, the same `left: 3 right: 4`; a reload that writes only what it brings, `a_failed_repack…` `no entry found for key`; a glow that does not load let by, `the_art_counts…` ``called `Result::unwrap_err()` on an `Ok` value``; `ui.wgsl`'s entry red, `a_palette_page_draws…` `3136`; a lit file's pipelines put in place before they build, `a_lit_file_without…` `4096 pixels apart`. **Review, twice:** the first found two bugs, both right: after a second load, a reload of the first's sprite wrote colors over its words, and a plan copied the palettes at its making, so what was added before it ran was numbered over. `AtlasRegistry` now holds one set that loads, repacks and reloads add to, and a seventh test, `a_second_load_goes_on_with_the_palettes`, fails with either back. The second found that an `Unlit` sprite's material draws plain on a palette page, which stands by §2.1 until Step 14, in the docs and the known issues. **Size:** 165 lines of code in, 47 out; with Step 2, 842 in of §6's 1,200. | `target/lighter/logs/every.log`, `step3-*.log`, `target/lighter/tools/step3.json`, `step3p.json`, `scenes.py`, machine-local |
| 4 | 2027-01-01 | done | **Done-when:** `CORE` → `1 passed; 0 failed`; `RENDER` → `1 passed; 0 failed`; `UMB`, its four names → `4 passed; 0 failed`; `PIXELS` → `1 passed; 0 failed`; FRAMES → `42 frames, 0 pixels apart` twice, exit 0. **Every step:** fmt, `just capped just check` (8,021 passed, 70 skipped; a first run beside the counters passed its own 9 GB cap while the kit's tests compiled, no test failing, and was run again alone under 12), `repo-check`, `ctx`, `api`, `api-check`, `smoke`, `perf counters`, `visual` → exit 0 each; no `.png` changed. `boot`'s pin stood at 6,210. Preflight named 30 files outside the list; none was forced. **In a window** (a debug build, MiB at the peak and settled: on `full` 1,452 and 1,302, its 94,670 pictures on five pages, three of them palette pages; on today's game 975 and 810). **Seen to fail**, the lines undone. The folder: a link taken for a plain file (`'sprites/link.png'` left `link.png`, right `walk.png`); a name of another case let by (`'sprites/WALK.png'` left `Ok`, right `references missing file`); a path out of the folder let by (`'outer/outside.png'`, right `outside the game's folder`); a folder read for each file (`sink.plain_file(&game, "hero.png").is_some()`). The palettes: the clear texel's word turned, a value another picture brought counted or added twice, the room not asked, a clear picture refused with no room left, the words left as packed, the pairs turned alone: each `picture N left: … right: …`. The batch: packed against no set, `loaded by 2: the bytes`; against the set of before the batch, the same; a refused file not read again, `[241, 216] by 2`; palettes where the class has none, `atlas.palettes.is_none()`. The errors: any file's first, `left: 0 right: 44`; a broken file passed over, `left: 50 right: 44`; a plan asked again that goes on past it, `p044.png` for `p051.png`; in a repack a lost map let by, or packed ahead. The budget: none, `117440512`; a file counted once for its entries, `83886080`; its maps not counted, `25165824`; an Aseprite file counted as nothing, `[20, 4, 1, 6, 5]` for `[20, 4, 1, 6, 2, 1, 2]`. **A test more than the plan's:** that a repack draws a frame its file has lost clear is redo 8.3's rule, which this step moved and no test held, as a mutation that passed showed; `a_frame_its_file_lost_repacks_clear` holds it, and undone reads `left: Some("walk_0") right: None`. **Review:** two bugs, both right and fixed, each in a test that fails without the fix: a plan asked again after a broken file took the next one's pictures for it, so the plan's own place now names the file; and a repack stopped by a broken glow left that picture's colors in the palettes, which the serial one never adds. **One difference stands:** a lit picture larger than a page, packed ahead, leaves its colors in the palettes of the load it stops, where the serial load refuses it first; no page names them. **Size:** 319 lines of code in, 145 out, of §6's 390. | `target/lighter/logs/every.log`, `off4.log`, `off4b.log`, `off4c.log`, `probe4.log`, `target/lighter/tools/step4.json`, machine-local |
| 5 | 2027-01-01 | done | **Done-when:** `art_limit` → `2 passed; 0 failed`, its sums `the art, as its manifest packs it: 384.0 MiB` and `the art, every sprite that may packed by its drawn box: 65.1 MiB`, the second on a palette page of 8192 × 653 and two plain ones; `rg` finds no `UNTIL_A_LOAD_HOLDS_LESS`, exit 0; the release's build → exit 0 in 338 s, made from Step 4's tree, and again from this one with nothing to build, since the step changes a test alone. **The release**, `probe.py`, MiB at the peak and settled. `full` three times under `--peak 3072 --settled 2048`, exit 0 each: 1,445 and 1,295, 1,449 and 1,307, 1,442 and 1,293; before, 8,347 and 4,272. `now` 324 and 293; before, 527 and 365. Today's game 981 and 812; before, 1,552 and 893. **For information:** on `full` the slowest `loaded` is 2.96 s, under 5, where it took 8.0, and the longest `slice_max` 291 ms, under 500, where it was 1,372. **A count corrected:** §2.1's 671 MiB for all the art planned is a third of its 2,013 at twelve bytes, and today's plain pictures took four before. By `art_pages`, `full`'s five pages hold 736 MiB and today's art 65.1, so with the people at 463 and the places at 177 what is planned is about 705, and 1,343 of Q18's 2,048 are left where the owner was told 1,377. The answer, that everything stays loaded, stands as well on it. **Every step:** fmt, `just capped just check` (8,021 passed, 70 skipped), `repo-check`, `ctx`, `api`, `api-check` → exit 0 each. Preflight: 75 files outside the list by a word they share, none forced. **Seen to fail:** with the limit at 256 MiB, `385 MiB of art, past the owner's limit`. **Review:** no important findings. No forced-change row: the change is the game's own test. | `target/lighter/logs/probe5.log`, `release5.log`, `every5.log`, `step5-fail.log`, machine-local |

## Follow-ups

- **Step 13** turns the packing on, for its art and for every sprite of today's that may choose it. That moves a few pixels by rounding, since a cut quad interpolates over other corners: in 42 frames of the fight, 28 held 309 pixels apart between them, nearly all by 1 of 255. It is the packing's, not the texel's. At four bytes the library is 463 MiB where `people.md` counts 1,390, and all the art planned about 671 of Q18's 2,048.
- **Step 14**: a material reads its texel by sampling, and on a palette page finds a word. Its prelude needs a function that reads the texel whatever the page, and its materials a pipeline for each form; until then an `Unlit` sprite's material is not drawn there. Its sharp-bilinear sampler has to mix four texels read back by hand, which the probe drew at 12.3 ms at zoom 1 and 5.4 at zoom 4 where a plain draw takes 10.2 and 2.7.
- **Letting art go by place**, a line in `ROADMAP.md`'s Later: at four bytes the town needs about 400 of the 671 MiB and a site 180, and a journey would load for one to three seconds. Worth it if the art grows to several times what is planned.
- **The GPU allocator's spare memory**: a small game holds 257 MiB where smaller blocks would hold 77 to 89, at 1.6 to 2.3 ms more in a frame that uploads much. Later, if a player's machine is short.
- **Names and paths** take about 2 KB a picture, 200 MiB at the size planned: the manifest, resolved, stays for reloads. A build without hot reload could let it go.
