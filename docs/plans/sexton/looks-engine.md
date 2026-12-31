# Engine and kit: people in layers (`sexton` step 12d) — in progress

- **status:** in progress
- **goal:** Give the engine, the kit and the toolkit what Step 13's people stand on: a person of five to eighteen pictures that sort, step, flash and tint as one body, in the order their data gives; frames packed by what is drawn in them, so the library fits the art's limit; a hung piece at its holder's depth; an item that shows while it is worn; a layer cut by the body it lies on; and a test that holds the limit.
- **non-goals:**
  - Any art, and the game's `assets/**`, Rust and families. Step 13 draws the library and turns the packing on, Step 15 dresses the town.
  - A second tracer in the toolkit: today's is as fast once it is given a layer's window (A15). The roadmap and `people.md` ask for one on a measure taken without it.
  - Aseprite files packed by their drawn box; a stack of layers drawn in the UI (Step 13c's page draws the list, a picture at a time).
  - A clip's speed by how fast someone walks, which `people.md` leaves to the game.
  - What a load holds at its peak, about three times the art. The roadmap has that change land before the first art past 1 GiB, and today's art with Step 13's library is about 450 MiB once packed.
  - A new dependency, a new perf row, a sitting (`D-226`): no row's workload changes, and the counter guards and `just visual` are the checks.
- **files to touch:** by step. Each step: this plan and `docs/plans/sexton/roadmap.md` (its forced-change row).
  - Step 1: `crates/tungsten-render/src/{sprite,renderer}.rs`; `crates/tungsten/src/asset_loader/{mod,atlas}.rs`, `crates/tungsten/src/tests/asset_loader.rs`; `examples/02_bench/src/{gen.rs,tests/guards.rs}`; `DESIGN.md`; `api/tungsten-render.txt`.
  - Step 2: `crates/tungsten-core/src/assets/{atlas,manifest,registry}.rs`, `crates/tungsten-core/src/ui/paint.rs`, `crates/tungsten-core/src/tests/{assets/{atlas,manifest,registry}.rs,ui/paint.rs}`; `crates/tungsten/src/{sprite_extract,tilemap_extract}.rs`, `crates/tungsten/src/asset_loader/{mod,atlas,check,reload}.rs`, `crates/tungsten/src/tests/{asset_loader,sprite_extract,tilemap_extract}.rs`; `examples/03_fixtures/{src/seams.rs,tests/integration/seams_regression.rs,tools/generate.py,assets/manifest.json}` and new pictures in `examples/03_fixtures/assets/seams/`; `docs/assets.md`, `DESIGN.md`; `api/tungsten{,-core}.txt`.
  - Step 3: `crates/tungsten/src/{testing.rs,asset_loader/{mod,atlas}.rs}`; `examples/04_sexton/tests/game/{main,art_limit}.rs`; `api/tungsten.txt`.
  - Step 4: `crates/tungsten-core/src/{components.rs,lib.rs,assets/{manifest,registry}.rs}`, `crates/tungsten-core/src/tests/{components.rs,assets/{manifest,registry}.rs}`; `crates/tungsten/src/sprite_extract.rs`, `crates/tungsten/src/asset_loader/{atlas,check,reload}.rs`, `crates/tungsten/src/tests/{asset_loader,sprite_extract}.rs`; `crates/tungsten-kit/src/present/at_point.rs`, `crates/tungsten-kit/src/tests/at_point.rs`; `tools/cli/src/{asset,generate,placeholder,review}.rs`, `tools/cli/src/tests/{asset,generate,placeholder,review}.rs`; `examples/03_fixtures/{src/seams.rs,tests/integration/seams_regression.rs,tools/generate.py,assets/manifest.json}` and new pictures in `examples/03_fixtures/assets/seams/`; `docs/assets.md`, `DESIGN.md`; `api/tungsten{,-core,-kit-components}.txt`.
  - Step 5: `crates/tungsten-kit/src/{lib.rs,present/{mod,pieces}.rs,foundation/{phases,plugins,saved}.rs}`, `crates/tungsten-kit/src/tests/{pieces,describe,inspect}.rs`; `crates/tungsten/src/tests/kit.rs`, `crates/tungsten/src/tests/kit_recipes/{arpg,rpg,coverage}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{arpg,rpg}/{manifest.json,prefabs/**,data/pieces/**}`; `templates/basic/{AGENTS.md,tests/game/sample.rs}`; `docs/getting-started.md`, `DESIGN.md`; `api/tungsten{,-kit,-kit-components}.txt`.
  - Step 6: `crates/tungsten-kit/src/{lib.rs,present/{character,pieces}.rs}`, `crates/tungsten-kit/src/tests/{character,pieces,describe}.rs`; `crates/tungsten/src/tests/kit_recipes/{arpg,rpg,coverage}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{arpg,rpg}/{manifest.json,prefabs/**,data/{pieces,piece_orders}/**}`; `templates/basic/AGENTS.md`; `docs/getting-started.md`; `api/tungsten{,-kit,-kit-components}.txt`.
  - Step 7: `crates/tungsten-kit/src/present/{at_point,depth}.rs`, `crates/tungsten-kit/src/tests/{at_point,depth}.rs`; `crates/tungsten/src/tests/kit_recipes/{arpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{arpg,top_down}/{manifest.json,prefabs/**}`; `docs/{getting-started,known-issues}.md`; `api/tungsten-kit{,-components}.txt`.
  - Step 8: `crates/tungsten-kit/src/{items/{base,mod}.rs,present/pieces.rs}`, `crates/tungsten-kit/src/tests/{item,pieces,describe}.rs`; `crates/tungsten/src/tests/kit_recipes/{arpg,rpg}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{arpg,rpg}/{manifest.json,prefabs/**,data/{item_bases,pieces}/**}`; `docs/getting-started.md`; `api/tungsten-kit{,-components}.txt`.
  - Step 9: `templates/basic/tools/{README.md,test_toolkit.py,toolkit/{__init__,sdf,ink}.py}` and the same five in `examples/04_sexton/tools/`; `examples/04_sexton/tools/people.md`; `docs/getting-started.md`.
  - Step 10: `DECISIONS.md`, `docs/DECISION_INDEX.md`, `ROADMAP.md`; this plan deleted.
- **ordered steps:** (1) a lit page's picture uploaded once; (2) frames packed by their drawn box; (3) the limit's test; (4) a stack of layers in the extract; (5) the kit's pieces; (6) hands: poses and what crosses what; (7) a follower's depth; (8) a worn item's piece; (9) the toolkit's cut layer; (10) the decision and the close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the roadmap's Step 12d done-when holds at the close; no game, template or bench draws a pixel or a batch otherwise than today, since none asks for any of it yet; this plan is deleted with its citations and `ROADMAP.md`'s Now line is on Step 13's plan (`people-art`).

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 12d of [its roadmap](roadmap.md), from its row SX58 and what [people.md](../../../examples/04_sexton/tools/people.md) asks. Written 2026-12-30 at `6dac2648`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

Step 12c settled with the owner how people are built: one skeleton in two builds, 19 clips, about 18,300 pictures: a body, clothes over it, arms, heads, hats, and 26 things to hold. Drawn as the Sexton is, thirty people would hold 4.5 GB. In pieces they fit, if the engine can draw a person as a stack. Today it cannot: sprites sort one by one, so two people a step apart would show through each other; a frame is packed with its clear margin; a lit page's picture is uploaded twice; no item says what it looks like worn.

`people.md`'s trial is the measure: 9,962 pictures and a compositor whose order the owner accepted. The order rule, the packing, the cut quads and the tracer were tried on them for this plan (§2.1). No step was built.

**The layers are larger than the roadmap's row says** (A17). Its rule is that such a step stops at its plan with the finding, so this is the owner's to say: Q1.

Step 13 (the library), 13c (the Sexton in pieces) and 15 (the town dressed) stand on this step. Decisions: `D-048` (texture handles), `D-061` (lit sprites), `D-086` (the extract), `D-172` (two genres), `D-297` (depth), `D-337` (points), `D-352` (the game), `D-357` (the toolkit). One new decision at the close (§2.10).

## 1. Audit

Read at `6dac2648`. `core/` is `crates/tungsten-core/src/`, `umb/` `crates/tungsten/src/`, `kit/` `crates/tungsten-kit/src/`, `render/` `crates/tungsten-render/src/`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | A lit page's picture goes to the GPU twice, same bytes, size and format, under one handle: once for the plain pipeline, once in the lit one's bundle. No decision says why; `D-061` explains the second pool, not the second copy | `umb/asset_loader/atlas.rs:537-558`; `render/sprite.rs:170`, `:178`, `:901` |
| A2 | A plain upload on a live handle leaves that handle's lit bundle as it was. With one shared texture the bundle would keep the old one | `render/sprite.rs:745`, `:436`, `:439` |
| A3 | Whether a page carries maps is settled for a whole filter class. The game's 225 plain pictures, the screens', carry normal and glow maps because 21 single lit sprites share their class | `umb/asset_loader/atlas.rs:614-622`; `examples/04_sexton/assets/manifest.json` |
| A4 | Only the packer rounds a page to powers of two; no upload, shader or format needs it. A page's side is at most 8192 | `core/assets/atlas.rs:139-146`; `render/renderer.rs:988` |
| A5 | The box of a frame's drawn texels is measured at each decode and kept, and the part of its quad it covers is worked out already. What draws a sprite by its UVs: five places in the sprite extract, the tiles' cache, the UI's plain images. Example 01's own three read sprites that will not choose the packing | `core/assets/registry.rs:71`, `:151`; `umb/sprite_extract.rs:489`, `:697`, `:780`, `:964`, `:1330`; `umb/tilemap_extract.rs:126`; `core/ui/paint.rs:768` |
| A6 | Lit and plain sprites blend by their picture's own alpha, so a clear texel draws nothing even where its glow map is lit: a cut by the picture's alpha loses nothing. A material that draws outside the figure, the stock outline, would lose its room | `render/lit_sprite.rs:296`; `assets/shaders/lit_sprite.wgsl:329` |
| A7 | A sprite sorts by its `z_order`, then its entity, and joins the first batch of its kind in that `z_order`. Two stacks two px apart would come out batch by batch, not person by person | `umb/sprite_extract.rs:128`, `:1452-1566` |
| A8 | No stock pipeline reads an instance's own depth: a batch's place in the list is its depth under either sort. So the pictures of a stack can share one place | `render/sprite.rs:15-18`; `D-297` |
| A9 | A hit's flash sets both a material and a uniform block on its holder. A lit sprite reads the block and drops the material, with a warning once a sprite; a plain one draws through the material. Both flash. A status's tint is written on the holder's `Sprite` after the depth sort | `kit/damage/health.rs:819-846`; `umb/sprite_extract.rs:1222-1226`; `umb/tests/kit.rs:43` |
| A10 | A child on a point plays its own clip, sorts from its own point, and is found on the holder's frame alone. No prefab in the repository puts `depth_sort` on one, so its rule can change without moving anything | `kit/present/at_point.rs:155-202`; `kit/present/depth.rs:219`; `docs/known-issues.md:278` |
| A11 | Facing clips by prefix show the east ones turned over for a west that has none. A shield-bearer needs other pictures there, turned over too, which no form says | `kit/present/character.rs:213` |
| A12 | An item base names an icon and what lies on the ground, nothing worn. A wearer's slots are public | `kit/items/base.rs:1395`; `kit/items/inventory.rs:292` |
| A13 | A sheet's points are one for all frames or one a frame from the first: a frame in the middle cannot go without. Frames are numbered, not named | `core/assets/manifest.rs:560`, `:639`, `:751` |
| A14 | The template's `AGENTS.md` must name every kit component and kind, and has 5 bytes left of 13,312 | `scripts/check-repo.py:166`; `scripts/check-agent-context.py:31` |
| A15 | The mockup's tracer is not ten times as fast as the toolkit's. On 84 of the trial's pictures, drawn whole, today's takes 0.37 s a picture and the mockup's 0.38, once both are told where the layer is. `people.md`'s 3 to 5 s, and its five hours, were today's without that. The library is about 28 minutes on four workers with either | `examples/04_sexton/tools/people.md:314`; §2.1 |
| A16 | The toolkit already takes such a window (`trace`'s `inside`) and finds the ink one part throws on another (`ink.overlaps`). Its two copies are byte for byte equal today, by no check | `templates/basic/tools/toolkit/{sdf,ink}.py` |
| A17 | A size is the lines of code without tests: S under 200, M 200 to 800, and the M's landed took 404 to 662. By that measure: the upload under 50; the packing about 560; the follower's depth 70; the worn piece 110; the cut layer 120. **The layers are about 1,500**: 500 in core, the extract and the command line, 670 for the kit's pieces, 330 for hands. Their row says M and names no fallback; it was sized before `people.md` asked for poses, loops and the table of pairs | roadmap §1.2, §6, SX58; `git show --numstat 259bb442 2462ed01 6d070219` |
| A18 | **A nearest class never repacks once a game has started.** `engine_white` is registered nearest and has no file; the rebuild decodes every sprite of the class, fails on it, keeps the old atlas and returns `Ok`. Seen on the GPU by a scratch test: a picture edited from 8 to 16 px stayed at 8 on the nearest page, with that error, and took its size on the linear one. In either class a repack that failed is not tried again when the file that broke it is mended, nor for a new sprite, which has no cell yet | `umb/asset_loader/mod.rs:130-149`, `:1424`; `umb/asset_loader/atlas.rs:830-861`, `:955-959`, `:1065-1098`, `:1126-1147` |
| A19 | Three places in the command line count a sheet's frames as `<id>_0`, `<id>_1`, …: whose frame a sprite is, what a review shows and checks, what a placeholder clip plays. A placeholder sheet draws four when nothing says how many | `tools/cli/src/asset.rs:845-854`, `:913`, `:1053-1069`; `tools/cli/src/review.rs:1471-1478`; `tools/cli/src/generate.rs:1025-1028`; `tools/cli/src/placeholder.rs:177-182` |
| A20 | Baselines: 81 kit components, 36 kinds, 237 shapes, 442 numeric fields; the last forced-change row is 73 | `kit/tests/describe.rs:173`, `:177`, `:582`; `umb/tests/kit_recipes/coverage.rs:91-92` |

## 2. Design

### 2.1 What was tried

Each on the trial's own pictures or today's art, by scripts outside the repository. No step's code was written.

| Question | Result |
| --- | --- |
| One number a picture for its place, and nothing else | 570 of the 2,169 pairs of things in two hands come out wrong by over a px |
| **One number a picture, and a table for pairs** | hands empty or one thing: 14,240 people composed, all exact. Two things: 8,676 composed, 8,675 exact, the other wrong within a px. 1,500 one-handed states the mockup never drew are not covered |
| Today's art by how it is packed, with one upload | whole, as today, 384 MiB (512 with the second copy); its sheets cut 253; the 21 lit single sprites too 125; everything 92 |
| The trial's 9,962 pictures packed by the real packer | 14 % over what is drawn, where `people.md` counted padding alone, 5 %. The library is then about 325 MiB, not 300; what that leaves is under Follow-ups |
| A cut frame against the whole one, on the pixels it covers | none differs at one texel a pixel, nor on a page whose sides are powers of two. On a page of any height 0.07 % do, each a tie between two texels |
| Two layers that meet edge to edge, under a nearest filter | each on its own UVs: a line of ground shows between 8 % of them. Both on the holder's texel grid: between 9 % still, all at zooms where a pixel's centre falls on a texel's edge, since each rounds its own way. **That grid at the sprite's own scale from the snapped corner, leaned a 64th of a texel**: none of 26,000 joins, and no two of 4.3 million pixels read apart, at ten zooms, the game's four among them, for frames of any width, either way round. Stretched over the snapped quad instead, one in 800 |
| Today's tracer, the whole frame against the layer's window | 96 pictures, no texel differs, normals and glow included |
| A cut layer against the body and the layer traced at once | the layer's own texels: 0 of 20,389 differ. Its ink: 3 %. The body beside it: 1 % in colour, 3 % in normals, its own ink lines |

### 2.2 One upload (Step 1)

The lit bundle holds the plain page's texture, a clone of the handle, and no copy. `upload_lit_texture` and `write_subtexture_lit` lose their picture argument, in the renderer, `LoadTarget` and the bench alike; the plain page always goes first, as it does today. `upload_texture` on a live handle drops that handle's lit bundle (A2). A lit page then costs 12 bytes a texel, not 16. Bind groups, shaders and the draw stay.

### 2.3 Frames packed by their drawn box (Step 2)

`"pack": "drawn"` on a `sheets` or a `sprites` entry; without it nothing changes. It is refused beside `nine_slice`.

- **At the decode** the maps are derived and the alpha measured on the whole frame, as today; then the frame is cut to its drawn box, a texel wider each way under a linear filter. A clear frame keeps one texel.
- **At the pack** a filter class makes three packs: the rest, exactly as today; the chosen lit; the chosen plain, whose pages carry no maps. Chosen pages are a power of two wide and as high as what they hold.
- **In the registry** a sprite keeps its whole `width` and `height`, its anchor, points and boxes, so nothing that measures one changes. `uv` still maps the whole quad, and runs past the cell for a cut frame. A new field holds the kept box, and one helper gives the part of a quad it covers, `None` for a whole frame. The box is written with the cell and the `uv` it belongs to, once a pack has finished, and while a sprite holds one its `nine_slice` is not read: an edit from `drawn` to `nine_slice` whose repack fails draws the old part, never the cells beside it.
- **What draws it** is every reader A5 names: each draws that part of its quad alone, worked out after the whole quad is snapped to the screen, so a cut frame lands where the whole one did. Two draw a part of the picture already: a backdrop's foot, its last row stretched down, and a beam's cut ends. They draw what that part and the kept box share, and nothing where they share nothing.
- **A reload** writes in place when the new box fits its cell, else repacks its class; a changed choice repacks it too. What a changed map does stays as it is: a changed recipe repacks, and a map's file added, dropped or put in a recipe's place waits for the next load. Cells are tight, so an edit that grows a picture repacks, which reads the class's files again: a developer's cost.
- **First, a commit of its own:** a repack finishes, or is owed (A18). A sprite without a file is left out of it. A class whose repack failed holds the sprite that stopped it, until one ends; meanwhile a reload of that sprite's files, or of the manifest, tries again. (Of any of its files, this read until Step 2's review: an export of fifty would have read the class fifty times for one broken picture.) The reload and the rebuild run on `LoadTarget`, which gains the writes in place and `drop_texture`, so a test finishes one without a device; the public calls keep their form.
- **Said in `docs/assets.md`:** a cut frame has no margin for a material that draws outside its figure.

### 2.4 The limit (Step 3)

`tungsten::testing` gains a call that packs a manifest's art without a GPU, draws no page, and returns what each would be: width, height, filter, maps or none, bytes. It takes the page's largest side and whether to treat every sprite as having chosen the packing. The game's `art_limit` test asks for both at a side of 8192 and prints the two sums. It holds the manifest's own under Q18's 2 GiB, and under 1 GiB until a load holds less at its peak (the roadmap's follow-up of 2026-12-30): past that it fails with what has to land first.

### 2.5 A stack (Step 4)

**Core.** `SpriteLayers` on an entity with a `Sprite`: a list from the back to the front, each a sprite, where its top-left stands from the top-left of the holder's frame, in whole texels, and a tint. While it holds any, they draw in place of the entity's own sprite; empty, the sprite draws as today. It is no scene component and is not saved: what fills it does so each frame. One new call, `frame_point`, finds a named point in the holder's pixels: on its frame, else on the first layer that has it, so a muzzle is found on the gun. `sprite_point` and the kit's `at_point`, which reads the frame itself today, both ask it.

**The extract.** A stack has one key, its holder's, so it sorts as one body.

- Its place, lift, floor, anchor, flip and snap are the holder's quad's, as today's. From that quad's snapped corner the stack is laid out in the holder's texels at the sprite's own scale, not stretched over the snapped quad, and leaned a 64th of a texel up and left. Each layer covers its own texels of that grid, its UVs at texel edges. So no pixel's centre falls on a texel's edge, at any scale tried, and two layers read the one texel at each pixel (§2.1). Flipped, each mirrors inside the holder's width; turned, its centre turns about the holder's.
- **That two layers meet without a line is promised** for a nearest filter, one sample a pixel, a camera that snaps and a stack not turned: how the game draws. Under a linear filter, MSAA, a free camera or a turn, what is behind may show where they meet. `docs/assets.md` says so.
- Its colour is its tint times the holder's. The holder's material and uniform block go to every layer, which draws lit by its own maps and plain under `Unlit`. A layer that drops the material warns nothing: a flash would warn once a picture.
- When batches are made, each layer joins the last batch if it draws alike, else opens one, and never goes back to an earlier one. A batch of solid tiles it joins is solid no more, as when a sprite does. After a stack the batches of that `z_order` are closed, so a plain sprite of the same `z_order` draws before all of it or after all of it.
- `D-114` holds: a layer that draws through a material is never culled, any other by its own quad. A culled layer writes nothing, and a stack out of view still closes its `z_order`'s batches, so what is in view draws in one order wherever the camera is.
- A frame with a stack takes neither fast path (the keyless pass, the single batch). A frame without one runs today's code but for one flag an archetype.

**The manifest**, for data the kit reads of a picture:

- `place` on a sprite, or on a sheet for all frames or a list: a whole number, where the picture stands in a stack.
- `names` on a sheet, one a frame: they register as `<sheet>_<name>` in place of `<sheet>_<n>`. Without a `count` they give it; one that differs is refused. One call in core names a sheet's frame from its entry, for the load and for the command line's readers (A19), which hold the entry or are called where it is; the loaded manifest keeps nothing new, so no boot allocates more.
- `null` in a sheet's list of points: that frame has no such point.

### 2.6 The kit's pieces (Step 5)

A kind `pieces`, a component `pieces`, and one system in the present phase, after the clip is chosen, before the hit stop's counts are cleared and the points are followed. It fills `SpriteLayers`. Without a holder it runs no query. It looks a holder's pictures up again only when its frame, clip, loop, tags, dyes, worn things, the data or the sprites have changed.

Three entries of the kind, then the component of one who wears two of them:

```json
"smock":  { "sprite": "smock", "place": 6300, "parts": ["clothes"], "dye": "cloth" }
"hat":    { "sprite": "hat", "at": "head", "place": 11300, "parts": ["hat"], "when": { "none": ["bareheaded"] } }
"sparks": { "sprite": "sparks", "at": "hand", "place": 14000, "loop": { "frames": 3, "seconds": 0.085 } }

"pieces": { "frames": "person", "build": "lean", "wear": ["smock", "hat"], "dyes": { "cloth": [120, 60, 50, 255] } }
```

- **The body** is the holder's own sprite, the first piece, its part `body`. Its clips' frames are sprites named `<frames>_<clip>_<facing>_<n>`, and its clips `<frames>_<clip>_<facing>`.
- **Which picture.** `<sprite>_<build>_<tail>`, else `<sprite>_<tail>`. The tail: without `at`, the body's own name past `frames`, so clothes keep the body's frame. With `at`, the frame's point whose name starts with it, less that start: a frame with the point `head_se_bowed` asks for `hat_se_bowed`. A point named `at` alone gives the facing. A loop's pictures end `_0`, `_1`, …, on the holder's own time: the game's clock less what a hit stop holds of it, as its clip runs. No such point, no piece. No such picture: one warning a name, and nothing drawn.
- **Where.** The picture's anchor on the body's anchor or on the point, to the nearest texel.
- **Which show.** Those whose `when`, a tag filter, holds. A piece stands in for its `parts`: an earlier piece with one of them is not drawn, so a helm takes the head's place and a plate the body's, the trunk's and the clothes'.
- **The order** is the picture's own `place`, else its piece's, else 0; a tie goes by the list.
- **A dye** is a colour by name on the holder, written as a sprite's `color`; a piece names one. Nothing that glows names any, and glow maps are never tinted.
- **Not saved** by the kit, since it is rebuilt from the prefab; a game that dresses people as it runs registers it as saved (Step 15).

### 2.7 Hands (Step 6)

- **A limb.** A piece may name a `limb`: `{ "sprite": "arm_flesh", "limb": "right", "at": "shoulder_right" }`. Its tail is then `<pose>_<facing>`, the facing its body's, and the pose is the limb's, for the arm and for what it holds.
- **A pose** comes from `poses` on any piece worn. For each limb, the first row in a piece that fits and names it, of the last such piece in the list: `{ "clip": "strike", "when": {…}, "show": { "right": ["up", "up", "across", "down"] } }`, one pose or one a frame of the body's clip. So a blow moves the body, both arms and what each holds on the same frame, and the thing in the hand says how it is held. A limb without a pose is not drawn.
- **An arm's own clip.** A row with `seconds`, one number or one a pose, runs on the holder's own time (§2.6) whatever the body's clip does; one without `clip` fits every clip: `{ "when": { "all": ["waving"] }, "seconds": [0.1, 0.1, 0.4], "show": { "right": ["low", "mid", "up"] } }`. It holds its last pose, or goes round with `"loop": true`, as long as it is the limb's row. So an arm goes on with what it began when its bearer stops walking. It starts from nought each time it is chosen: at first, after another row, after a while when none fitted, and after a load, since its time is not saved. A new pose looks the pictures up again.
- **Two hands.** A kind `piece_orders`, one entry: `{ "from": 11900, "under": { "saw_across_se": { "lamp_low_se": 8000 } } }`. When both pictures show, those of the first one's limb that stand at `from` or over it go down to that place, in their own order. This is the table `people.md` made of 2,169 pairs, and the rule §2.1 tried.
- **The west of a shield-bearer.** The facing prefix takes `"west": "<prefix>"`: its `se`, `e` and `ne` clips show turned over for `sw`, `w` and `nw`. They carry the shield in the other hand's pictures, so it stays on his left arm.

### 2.8 A follower's depth and a worn piece (Steps 7 and 8)

- A piece hung by §2.6 needs nothing here: its picture is picked by its holder's frame, and its place puts it before or behind the body. Any other child on a point that has `depth_sort` takes its holder's `z_order` and one step in front of it. On a frame that has `<point>_behind` in the point's place it hangs there, one step behind. Its own `base` counts away from its holder, more steps in front or behind, and under nought as none, so it never changes sides. A child of a child asks its holder first. Without a holder's sprite, today's rule.
- An item base gains `pieces`: piece IDs, or `{ "piece": "saw_put_away", "slot": "belt" }` for one slot. They show while the item is worn, on any wearer with the `pieces` component, after its own `wear`, by slot name, so the last wins a part. A weapon names two, in the hand and put away, and their `when` tells them apart. A name that is no piece fails the load.

### 2.9 The toolkit's cut layer (Step 9)

Two functions, each in the module whose work it is, so no new module amends `D-357`:

- `sdf.window(model, parts, …)`: the texels those parts can reach, from their bounds, for `trace`'s `inside`; all of them when a part has no bound.
- `ink.cut(…)`: of a frame of a layer and the body it lies on, the layer's picture, normals and glow: its foremost texels as the whole's, the ink it throws on what is behind, and its outer ring; and the share of its silhouette left in sight. Which body, which pose and what share is too little stay the game's scripts'.

`trace` is not touched, so no locked family can change. `people.md` line 314, its item 8 and SX58's third point get the measured times.

### 2.10 What each commit also lands

The text of the changed calls and fields in `docs/assets.md`, `docs/getting-started.md` and `DESIGN.md` with the step that changes them; the template's `AGENTS.md` in Steps 5 and 6, its room made by cutting ``, as the sample's `SampleRun` does`` from its line on what a run spawned; a forced-change row a gap from 74 on, `landed:`. The decision at the close: a stack is one key; the order is data, a number a picture and a table of pairs; the packing is a choice and `uv` keeps meaning the whole quad; one upload, which completes `D-061`; a follower's depth. `docs/LLM_INDEX.md` has 14 bytes left and gets nothing.

## 3. Steps

**Every step 1 to 9** passes, each → exit 0: `cargo fmt --all -- --check`; `just capped just check`, with every recipe's digest and every guard; `just repo-check`; `just ctx`; `just api`, then `just api-check`. Steps 1, 2 and 4 also pass `just smoke` and `just visual`, no golden retaken; Steps 2 and 4 `PATH="$PWD/target/py/bin:$PATH" just capped just script-test`, which checks the fixtures' generator: about six minutes, exit 0 at `6dac2648`. The path is for Sexton's families in it, which need numpy, and the system's `python3` has none. `just preflight docs/plans/sexton/looks-engine.md --step N` runs before a step, `/code-review medium` before its commit. Each new test is seen to fail with the lines it guards undone, the failure quoted. A pin only the step forces joins it, with its reason. Heavy commands go through `just capped`.

- `CORE`, `UMB` and `KIT` are `cargo test --locked -p <crate> --lib --` for `tungsten-core`, `tungsten` and `tungsten-kit`; `CLI` is `cargo test --locked -p tungsten-cli --bin tungsten --`. After each, the names; the count printed is the count of names given, since a name that matches nothing still exits 0.
- **MOVED** → exit 0, printing the lines the step names and no other: each recipe with a digest line `new`, `gone` or `moved` against the last commit, and each guard's count the same, by how much:

```sh
python3 -B -c "
import collections,json,subprocess as s
old=lambda p: s.check_output(['git','show','HEAD:'+p],text=True)
rows=lambda t: dict(l.rsplit(' ',1) for l in t.splitlines() if l and l[0]!='#')
for p in s.check_output(['git','ls-files'],text=True).split():
    lines=p.endswith('/digests.txt')
    if not lines and not ('/guards/' in p and p.endswith('.json')): continue
    a,b=[(rows if lines else json.loads)(t) for t in (old(p),open(p).read())]
    for word,keys in ('new',b.keys()-a.keys()),('gone',a.keys()-b.keys()),('moved',[k for k in a if k in b and a[k]!=b[k]]):
        if not lines: [print(p.split('/')[-1],word,k,b.get(k,0)-a.get(k,0)) for k in sorted(keys)]
        elif keys: print(word,*(f'{k} x{n}' for k,n in sorted(collections.Counter(k.split('#')[0] for k in keys).items())))"
```

A digest line is written by `TUNGSTEN_KIT_DIGESTS=write` on the recipes the step names alone, a guard's count by `TUNGSTEN_GUARDS_WRITE=1`, with `RUST_LOG` unset. Test names are the plan's; one may be reworded in its step if the evidence row says so.

### Step 1: A lit page's picture uploaded once

- **Files:** Step 1's list in the header, as each step's below.
- **Change:** §2.2. Sets this plan's `status: in progress`.
- **Done-when:**
  - `UMB a_lit_page_takes_twelve_bytes_a_texel` → `1 passed`.
  - `rg -q 'albedo_rgba' crates/tungsten-render/src/sprite.rs; test $? -eq 1` → exit 0: no call takes the picture twice.
  - `just visual` → exit 0, `a_flipped_lit_sprite_keeps_its_lit_side` and `an_unlit_sprite_ignores_the_light` among its `ok`. That an upload drops the old bundle is read in the review: it needs a device, and no test reloads one.
  - MOVED → nothing.
- **Commit:** `perf(render): a lit page's picture is uploaded once`
- **Moves:** `api/`.

### Step 2: Frames packed by their drawn box

- **Change:** §2.3. The `seams` scene gains one plain picture with a wide margin, under two entries, one packed whole and one `drawn`, side by side at one texel a pixel. Plain, since the scene's light would shade two places differently.
- **Done-when:**
  - `CORE a_held_page_is_as_high_as_what_it_holds pack_is_drawn_or_refused a_cut_frame_says_what_part_of_its_quad_it_draws a_cut_image_paints_its_part` → `4 passed`.
  - In the first commit: `UMB a_nearest_class_repacks_after_a_start a_failed_repack_is_owed_until_it_finishes` → `2 passed`. The first is a whole load, then a picture that grew: its new size and cell in the registry, its page's handle kept, `engine_white` as it was. The second breaks one picture, lets another grow and adds a third to the manifest, then mends the first alone: all three are in.
  - `UMB a_manifest_that_chooses_nothing_packs_as_it_did chosen_frames_share_no_page_with_the_rest a_lit_frames_maps_are_cut_with_its_picture a_cut_frame_reloads_in_its_cell_or_repacks a_changed_choice_repacks_its_class a_failed_repack_keeps_the_cell_and_its_part_and_the_next_mends_it a_cut_sprite_draws_its_part_flipped_turned_and_snapped a_cut_tile_a_backdrop_and_a_beam_draw_their_part` → `8 passed`. The sixth turns a `drawn` sprite into a `nine_slice` one on a broken file, then mends the file. The eighth has a foot whose row is kept and one whose row is cut away, and beams whose ends fall inside, across and outside the kept box. `a_cut_image_paints_its_part` above holds whatever the insets say.
  - `just visual` → exit 0, `a_cut_frame_draws_as_the_whole_one` among its `ok`.
  - MOVED → nothing.
- **Commits:** `fix(assets): nearest repacks finish, and a failed one is tried again`, then `feat(core): a sheet may pack each frame by its drawn box`, each after the checks every step passes. A stop after the first keeps it.
- **Moves:** `api/`.

### Step 3: The limit

- **Change:** §2.4.
- **Done-when:** `cargo test --locked -p example-04-sexton --test game -- art_limit --nocapture` → exit 0, `1 passed`, printing today's art as its manifest packs it, about 384 MiB, and with every sprite that may choose the packing choosing it, about 92; both quoted. MOVED → nothing.
- **Commit:** `test(sexton): hold the art to its memory limit`
- **Moves:** `api/`.

### Step 4: A stack of layers

- **Change:** §2.5. The `seams` scene gains a stack of three pictures that meet and overlap, beside one flat picture of the same three, at one texel a pixel; the same at twice the size, beside a flat picture drawn twice as large, since a single sprite's own UVs shift it by half a texel there; and two halves that meet, at one and a half times the size, where pixels' centres fall on texels' edges.
- **Done-when:**
  - `CORE a_sheets_frames_take_their_names a_place_and_a_missing_point_are_a_frames_own a_point_is_found_on_a_layers_picture` → `3 passed`.
  - `UMB a_stack_draws_back_to_front_in_its_holders_place two_stacks_two_px_apart_never_interleave a_sprite_of_a_stacks_z_draws_before_or_after_all_of_it a_stack_turns_mirrors_lifts_and_snaps_as_one two_layers_that_meet_leave_no_pixel_between_at_any_zoom a_stack_takes_its_holders_tint_and_flash a_stack_moves_no_order_in_or_out_of_view a_layer_that_joins_solid_tiles_makes_them_solid_no_more` → `8 passed`. The second and third run in the plain and the isometric view. The fifth works out the texel each pixel reads, as the GPU does, at the game's four scales, a third, two thirds, one and four thirds px a texel, and from a half to five by halves, for whole and odd widths (21 texels at one and a half among them), for cut layers and both ways round. The seventh moves a stack of lit and plain layers across the view's edge, between sprites of its own `z_order`, with a material on its holder and without: a layer the material draws is always kept, and what is in view draws in the order it does without culling.
  - `KIT a_follower_finds_its_point_on_a_layer` → `1 passed`: through a layer's move and a flip.
  - `CLI a_replaced_named_sheet_keeps_its_ids a_named_sheets_placeholder_draws_a_frame_a_name a_placeholder_clip_plays_a_named_sheets_frames a_review_shows_a_named_sheets_frames` → `4 passed`, each on a sheet of three frames named out of order and with no `count`, by the frame IDs and how many.
  - `just visual` → exit 0, `a_stack_draws_as_its_flat_picture` and `two_halves_of_a_stack_show_no_ground_between` among its `ok`, with `the_depth_sort_draws_the_painters_sheet`, which draws the same scene under the other sort.
  - `UMB sprite_extract` → exit 0, `0 failed`, no assert of the 66 tests there today changed: they hold a frame without a stack to the old extract, byte for byte.
  - MOVED → nothing.
- **Commit:** `feat(core): layers draw with their holder as one body`
- **Moves:** `api/`.

### Step 5: The kit's pieces

- **Change:** §2.6. Two new prefabs, `arpg`'s hireling and `rpg`'s porter, whose pictures the recipes register without pixels, as the strider's are.
- **Done-when:**
  - `KIT clothes_keep_the_bodys_frame_and_a_hat_takes_its_points_picture a_later_piece_stands_in_for_the_parts_it_names a_piece_shows_while_its_tags_hold a_dye_tints_the_pieces_that_name_it_alone a_loop_runs_while_its_holder_stands_still a_builds_own_picture_goes_first pieces_go_by_their_pictures_place a_missing_picture_is_said_once a_holder_that_stands_still_looks_nothing_up` → `9 passed`. The loop's holder also stands in a hit stop, which holds the loop.
  - `UMB arpg::two_hirelings_two_px_apart_never_interleave arpg::a_blow_flashes_every_piece_of_a_hireling rpg::a_porters_coat_keeps_his_frame_through_a_clips_change_and_a_load rpg::a_porters_hat_bows_with_his_head` → `4 passed`. The third loads into a fresh world, at both frame lengths, so nothing the first world held can hide a loss.
  - MOVED → one line, `new`, the four recipes, `x2` each, the porter's coat `x4`.
- **Commit:** `feat(kit): a body wears pieces on its frame and its points`
- **Moves:** what MOVED prints; the census, 81 components to 82 and 36 kinds to 37, its shapes and fields by what the tests print; the two pinned schedules, by one system; the template's `AGENTS.md`; `api/`.

### Step 6: Hands

- **Change:** §2.7.
- **Done-when:**
  - `KIT a_limbs_pose_is_the_last_worn_pieces_that_names_it a_blow_moves_every_limb_on_the_bodys_frame an_arms_own_clip_runs_on_when_the_bodys_changes an_arms_own_clip_starts_over_each_time_it_is_chosen a_limb_without_a_pose_is_not_drawn a_row_puts_the_first_hand_under_the_second a_west_prefix_shows_its_east_clips_turned_over` → `7 passed`. The fourth goes through another row, none, a hit stop, which holds it, and a load.
  - `UMB arpg::a_hirelings_hands_cross_by_their_table_and_his_shield_stays_left rpg::a_porters_hands_cross_by_their_table_and_his_shield_stays_left arpg::a_hireling_raises_his_lamp_as_he_walks_and_on_as_he_stops rpg::a_porter_waves_as_he_walks_and_on_as_he_stops` → `4 passed`. Each genre's data holds a table of its own, since a kind lands in two. The last two begin in the middle of a walk, stop it, and read each pose at its own time.
  - MOVED → one line, `new`, the four recipes, `x2` each.
- **Commit:** `feat(kit): hands hold by pose, and a table says which is over`
- **Moves:** what MOVED prints; the census, 37 kinds to 38; the template's `AGENTS.md`; `api/`.

### Step 7: A follower's depth

- **Change:** §2.8's first point; the known issue out.
- **Done-when:**
  - `KIT a_follower_sorts_one_step_before_its_holder a_point_named_behind_puts_its_follower_behind a_followers_own_follower_asks_its_holder_first` → `3 passed`. The first two hold with the follower spawned before its holder and after, and with a `base` over nought, under it and at both ends of its range; the second on frames with the `_behind` point alone.
  - `UMB arpg::a_hung_lamp_draws_over_its_bearer_and_behind_him_from_the_back top_down::a_flag_on_a_pole_keeps_its_poles_depth` → `2 passed`.
  - `rg -q "A point follower's depth" docs/known-issues.md; test $? -eq 1` → exit 0.
  - MOVED → one line, `new`, the two recipes, `x2` each.
- **Commit:** `feat(kit): what hangs on a point sorts at its holder's depth`
- **Moves:** what MOVED prints; `api/`.

### Step 8: A worn item's piece

- **Change:** §2.8's second point.
- **Done-when:**
  - `KIT a_worn_bases_piece_shows_until_the_take_off a_later_slots_piece_wins_its_part a_base_that_names_no_such_piece_fails_the_load` → `3 passed`.
  - `UMB rpg::an_oilskin_hood_shows_while_it_is_worn arpg::a_brass_arm_shows_in_place_of_the_arm_it_took arpg::a_wand_is_in_the_hand_or_put_away` → `3 passed`.
  - MOVED → one line, `new`, the three recipes, `x2` each.
- **Commit:** `feat(kit): an item shows on whoever wears it`
- **Moves:** what MOVED prints; `api/`.

### Step 9: The toolkit's cut layer

- **Change:** §2.9, in the template's toolkit and its tests, then the same bytes in the game's; each `README.md`'s lines on `sdf` and `ink`; `people.md` corrected.
- **Done-when:**
  - `target/py/bin/python3 -B -m unittest discover -s templates/basic/tools -p 'test_*.py'` → exit 0 and no test skipped, `test_a_window_leaves_no_texel_of_its_parts_out`, `test_a_cut_layers_own_texels_are_the_wholes` and `test_a_cut_layer_says_how_much_of_it_shows` among them. (The system's `python3` has no numpy and would skip all three.)
  - `(cd templates/basic/tools && for f in toolkit/*.py test_toolkit.py; do cmp "$f" "../../../examples/04_sexton/tools/$f" || exit 1; done)` → exit 0: the two copies are the same bytes, as today.
  - `PATH="$PWD/target/py/bin:$PATH" just capped just sexton-check` → exit 0, every locked family unchanged; `PATH="$PWD/target/py/bin:$PATH" just capped just level-check` → exit 0; `PATH="$PWD/target/py/bin:$PATH" just capped just script-test` → exit 0, which runs the other users of the toolkit: the fixtures' generator, the template's families and its icon.
- **Commit:** `feat(template): the toolkit cuts a layer by the body it lies on`
- **Moves:** no picture. Every family that lists the toolkit is drawn once more to be checked.

### Step 10: Close

- **Change:**
  1. The decision (§2.10) under the tungsten-decision skill, with its index row and the markers on what it amends.
  2. The roadmap's evidence row, at most 1,500 characters; the follow-ups below to their homes; its Step 12d's third change and SX58 as measured.
  3. `ROADMAP.md`'s Now line on Step 13 (`people-art`). This plan and its citations deleted.
- **Done-when:** the roadmap's list, each → exit 0:
  - `cargo test --locked -p tungsten-kit`; `cargo test --locked -p tungsten --lib kit_recipes`; every test and recipe Steps 5 to 8 name printed `ok`.
  - `just visual`, no golden retaken; `bash scripts/template-check.sh`; `just sexton-check` as Step 9 runs it.
  - `cargo test --locked -p example-04-sexton --test game art_limit`; `rg -q "A point follower's depth" docs/known-issues.md; test $? -eq 1`.
  - `just capped just check`; `just repo-check`.
  - The game as the demo: `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli -- run --script scripts/day.json` → exit 0, the game playing as before.
- **Commit:** `docs: close looks-engine, sexton step 12d landed`
- **Ends with:** the commits, the evidence, what the owner should try, the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | The layers are about 1,500 lines of code where the row's M ends at 800 (A17). The roadmap says such a step stops at its plan with the finding. Go on? | **The owner's.** Running the prompt is the yes. Nothing smaller gives what `people.md` asks: with Step 4 alone, an M, the game would write Steps 5, 6 and 8 itself in Step 15, about 1,100 lines, for this game alone |
| Q2 | May a single sprite choose the packing, where the roadmap says a sheet? | Yes: today's 21 lit single sprites put maps under 225 plain ones, 128 of the 253 MiB left once the sheets are cut |
| Q3 | Where does a picture's place live? | In the manifest, beside its points, since the script that draws it knows it |
| Q4 | Does the kit save `pieces`? | No, as the kit's other looks; a game that changes one in play registers it |
| Q5 | A cut frame can differ from the whole one by a tie between two texels, on 0.07 % of the pixels it covers, on a page whose height is no power of two | Accept: a page as high as it needs saves up to half its memory, and a game that does not choose the packing is not touched |
| Q6 | Is a follower one step of `z_order` from its holder enough? | Yes: what it needs is its side of its holder, and that it has, unless its holder's own depth is at an end of the `i32` range. Another body less than two px away can come between the two, since depth is rounded to a px and a tie goes by the entity. People are stacks and do not use it |

## 5. Invariants

- **May move:** `api/` (every step but 9); recipe digests, new lines alone (5 to 8); the kit's census, the template's `AGENTS.md` and the two pinned schedules (5, 6); bytes uploaded for a lit page, down by a quarter (1).
- **Must not move:** a golden; a batch, instance or page of a game that asks for none of this; 01's, 02's and the template's guards; a digest line that exists; a locked family's bytes; `trace` in the toolkit; the render crate's shaders, bind groups and `SpriteInstance`; the game's `assets/**` and Rust.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped with its reason, and go on with the steps that do not depend on it. 3 needs 1 and 2; 5 needs 4; 6 and 8 need 5; 7 and 9 stand alone.
- The roadmap's rule on a gap larger than its row is met now, for the layers, and put to the owner as Q1. It holds as written for the rest: the packing past 800 lines of code, or the layers past 1,800 in Steps 4 to 6 together, stops the step with the count.
- A stack needs a change to a shader, a bind group, `SpriteInstance` or the core/render seam: stop with the finding.
- A frame without a stack, or a manifest that chooses nothing, draws one byte otherwise: stop; the fast paths are not worth less than they are today.
- Step 9 changes a locked family's picture: restore both toolkits and mark it skipped. No `asset unlock` belongs to this step.

## 7. Critique

Round 1, 2026-12-30, on the draft at `6dac2648`: ten findings, all right, each checked where it points and changed as below. `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 4000), 338.2 s, tokens in 3262075 (cached 3133718), out 13119 (reasoning 3938), commands 30, output 350.6 KB (largest 22.9 KB)`

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | High: a repack of the nearest class fails on `engine_white`, which has no file | the rebuild and the registration; a scratch test on the GPU | Right, and so today (A18) | Mended first, in a commit of its own, and tested to its end (§2.3, Step 2) |
| 2 | High: an arm has no clip that outlives its body's | roadmap Step 12d's first change; `people.md:321-322`. In the trial each arm changes with its body | Right by the contract | A row of poses may keep its own time (§2.7); tests and two recipes in Step 6; the layers at 1,500 lines (A17) |
| 3 | High: named frames break the review and placeholder clips | both places; a third found, `asset.rs:913` | Right | A19, §2.5; three tests in Step 4 |
| 4 | High: an edit from `drawn` to `nine_slice` whose repack fails shows the cells beside it | `reload.rs:890-898`; `atlas.rs:1126-1147`; `core/ui/paint.rs:767` | Right | Insets are not read while a sprite holds a kept box, and the next reload tries again (§2.3, Step 2). Not the insets held back till a pack, as it suggests: a plain edit of them needs none |
| 5 | Medium: culling every layer, and a stack out of view that opens nothing, break `D-114` | `D-114`; the extract's cull | Right | A material's layer is kept, and a stack out of view still closes its batches (§2.5); a mixed stack crosses the view's edge in Step 4. A culled layer opens nothing: no order hangs on it |
| 6 | Medium: a stack that joins solid tiles draws as solid | `umb/sprite_extract.rs:1524-1528` | Right | It clears the mark (§2.5). A unit test of the mark, which alone picks the shader; no pixel test |
| 7 | Medium: texel-edge UVs do not join under a linear filter, and §2.1 kept a seam | `render/sprite.rs:622-625`; the join worked out in f32 at seven zooms | Right, and the nearest filter had it too, on 9 % of joins at some zooms | The stack leans a 64th of a texel (2.2 went on with this); the promise is the nearest filter's alone; Step 4 tests three sizes on the GPU |
| 8 | Medium: the kit's follower never sees a layer's point | `kit/present/at_point.rs:193-199` | Right | One `frame_point` for both; the kit's file and a test in Step 4; `_behind` alone on a frame in Step 7 |
| 9 | Medium: a body up to two px away comes between a follower and its holder, not one | `kit/present/depth.rs:219-225` | Right | Q6 corrected, both spawn orders tested. One step stays: a follower needs its side, not the next place |
| 10 | Medium: the 67 MiB left mixes two packings | `places.md:230-252` | Right | 76 or 43 of the 1,024 the limit then was, by what chooses the packing (Follow-ups), and Step 13 has every sprite choose it that may |

Round 2, 2026-12-30, on the plan as round 1 left it, without this section and the log: ten findings, all right, changed as below. There is no third round, so no critic has read these changes. `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 4000), 479.1 s, tokens in 5863014 (cached 5688442), out 17947 (reasoning 5827), commands 45, output 514.2 KB (largest 71.3 KB)`

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High: a failed repack stays failed: mending the file that broke it visits that file's sprites alone, and a new sprite has no cell | `atlas.rs:830-861`, `:955-959`; `reload.rs:859-889` | Right, and so today (A18) | The class owes the repack, and any of its files tries again (§2.3); a test in Step 2's first commit |
| 2.2 | High: the lean leaves ties once a quad is snapped: 21 texels at 1.5 draw over 32 px, an edge at exactly 1.5 px | the case worked out; the tie is there | Right: §2.5 promised more than was measured | The stack is laid out at the sprite's own scale: no join of 26,000 shows a line (§2.1, §2.5). Step 4's test takes that case, the game's scales, odd widths, cuts and flips. A turned stack is promised nothing |
| 2.3 | Medium: under MSAA a pixel's centre can lie past a layer's edge, so ground shows at a join | `core/config.rs:557`, `:574`; `lit_sprite.wgsl:86-90`. The default is one sample, and the game's | Right | The promise is for one sample a pixel, and the docs say so (§2.5) |
| 2.4 | Medium: a map gained or lost repacks today only by a recipe | `reload.rs:830-853`, `:935-982`; `umb/tests/asset_loader.rs:2939-2943` | Right | §2.3 says what stays as it is |
| 2.5 | Medium: a follower's `base` can turn its side | `kit/present/depth.rs:158-167`, `:223-225` | Right | It counts away from the holder, and under nought as none (§2.8, Step 7) |
| 2.6 | Medium: a timed row has no rule for no row, the same row again, a hit stop or a load | `kit/present/animation.rs:190-217`; `kit/lifecycle/hit_stop.rs:143`, `:419-432` | Right | It starts over each time it is chosen, on the holder's own time, which a hit stop holds (§2.6, §2.7); a test in Step 6 |
| 2.7 | Medium: a load into a fresh world makes four digest lines | `kit_recipes/digests.rs:132-145`; `digests.txt:343-346` | Right | `x4` for that recipe, its world fresh at both frame lengths |
| 2.8 | Medium: named sheets could pass while `--replace` and a placeholder's count are wrong | `asset.rs:845-854`, `:1053-1069`; `placeholder.rs:177-182` | Right | `names` give the count (§2.5, A19); four tests on a sheet of three, out of order and without a `count` |
| 2.9 | Medium: a backdrop's foot and a beam's ends draw a part of the picture that the kept box may lack | `umb/sprite_extract.rs:582-595`, `:790-805` | Right | They draw what the two share (§2.3); both in Step 2's test |
| 2.10 | Medium: Step 9 leaves the fixtures' generator and the template's families unchecked | `scripts/check-repo.py:673-682`; `justfile:80-100` | Right | `just script-test` in Steps 2, 4 and 9 |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-30 | landed | `UMB a_lit_page_takes_twelve_bytes_a_texel` → `1 passed`; with the second upload put back in a scratch copy it fails: `left: 16 right: 12`. `rg -q 'albedo_rgba' …; test $? -eq 1` → exit 0. `just visual` → exit 0, `a_flipped_lit_sprite_keeps_its_lit_side ... ok`, `an_unlit_sprite_ignores_the_light ... ok`, no golden retaken; `just smoke` → exit 0, `Benchmarks passed: 65/65`. MOVED → nothing. fmt, `just check` (434 s), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved `api/tungsten-render.txt` alone. `/code-review medium`: no finding. An upload on a live handle dropping its maps was read in that review, not run: it needs a device | `render/sprite.rs`, `renderer.rs`; `umb/asset_loader/{mod,atlas}.rs`; 02's `gen.rs` and `guards.rs` |
| 2a | 2026-12-30 | landed | `UMB a_nearest_class_repacks_after_a_start a_failed_repack_is_owed_until_it_finishes` → `2 passed`, and the two tests the reviews asked for, `one_class_repacks_though_the_other_is_stopped` and `a_mended_file_repacks_though_its_maps_are_no_longer_its_cells`. Eleven mechanisms switched off one at a time in a scratch copy each fail their test: `engine_white` left in the repack, `left: ([8, 8], Some(100)) right: ([16, 12], Some(200))`; a failed repack owed no more, `left: ([8, 8], Some(100)) right: ([16, 16], Some(200))`; a mended file's other class left out, `left: ([8, 8], Some(100)) right: ([8, 8], Some(200))`. fmt, `just check` (552 s), `just smoke` (`Benchmarks passed: 65/65`), `just visual` (six runs, no golden retaken), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved nothing. `just script-test` → exit 0 (534 s) before the second review's change to `atlas.rs`, which no script reads. MOVED → nothing. `/code-review medium`, twice, five findings, each right: a class asked again by every file rather than the one that stopped it, a class left alone when the other was stopped, a mended file whose maps had changed, and that file's sprites in the other class, all fixed; the fifth is older than this step, under Follow-ups | `umb/asset_loader/{mod,atlas,reload}.rs`, `umb/tests/asset_loader.rs`; `DESIGN.md` |
| 2b | 2026-12-30 | landed | `CORE a_held_page_is_as_high_as_what_it_holds pack_is_drawn_or_refused a_cut_frame_says_what_part_of_its_quad_it_draws a_cut_image_paints_its_part` → `4 passed`; `UMB a_manifest_that_chooses_nothing_packs_as_it_did …`, the eight → `8 passed`. Thirty-seven mechanisms switched off one at a time in a scratch copy each fail their test, among them: a page not held to a power of two wide, `left: [(128, 64)] right: [(128, 42)]`; lit and plain on one page, `left: ([16, 11], true) right: ([8, 11], true)`; a reload that keeps the margin, `left: (true, [5, 6]) right: (false, [6, 6])`; a changed choice that asks for no repack, `left: (None, None) right: (Some([4, 4, 6, 6]), None)`. fmt, `just check` (1,212 s with the machine shared, 7,929 passed), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just smoke` → exit 0, `Benchmarks passed: 65/65`; `just visual` → exit 0, `a_cut_frame_draws_as_the_whole_one ... ok`, no golden retaken; `just api` moved `api/tungsten-core.txt` alone. `just script-test` → exit 0 (484 s) before a lint fix to `atlas.rs`, which no script reads. MOVED → nothing. `/code-review medium`, three findings: a cut picture in the UI faded at its cut, since `ui.wgsl` fades a box's edge over the pixel it crosses, fixed with a test the plan did not name, `a_cut_image_paints_each_pixel_as_the_whole_does`; a material's `local` is the drawn part's own on a cut quad, said in `docs/assets.md`, as a stop condition bars the shader change; the third was `just api` caught halfway through its writing. Size: 531 lines in the crates without tests, 377 of them code; with 2a's 318 and 265 that is 849 and 642, against a stop at 800, which the plan counts on the packing alone | `core/assets/{atlas,manifest,registry}.rs`, `core/ui/paint.rs`; `umb/{sprite_extract,tilemap_extract}.rs`, `umb/asset_loader/{atlas,reload}.rs`; their tests; 03's `seams`; `docs/assets.md`, `DESIGN.md` |
| 3 | 2026-12-30 | landed | `cargo test --locked -p example-04-sexton --test game -- art_limit --nocapture` → exit 0, `2 passed`, the second the review's: today's art as its manifest packs it 384.0 MiB (8192 × 4096 with maps, 64 × 64 without), with every sprite that may choosing the packing 103.9 MiB (8192 × 512, 8192 × 653 with maps, 8192 × 853, 64 × 34), where the plan guessed about 92: a nine-sliced sprite may not choose and stays on a page 512 high. With a flat 8000 × 8000 picture and a derived normal map in a scratch copy's manifest the first fails: `1153 MiB of art: first a load has to hold less at its peak, each page uploaded and let go before the next`; with its check undone the second fails: ``called `Result::unwrap_err()` on an `Ok` value: [ArtPage { width: 8, height: 8, filter: Nearest, maps: false }]``. fmt, `just check` (883 s, 7,931 passed), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved `api/tungsten.txt` alone. MOVED → nothing. `/code-review medium`, one finding, right: a normal map that fails to load or is another size only logs, so its page counted 4 bytes a texel in place of 12; the sum now fails and names the map | `umb/testing.rs`, `umb/asset_loader/{mod,atlas}.rs`; the game's `tests/game/{main,art_limit}.rs` |
| 4 | 2026-12-30 | landed | `CORE a_sheets_frames_take_their_names a_place_and_a_missing_point_are_a_frames_own a_point_is_found_on_a_layers_picture` → `3 passed`; `UMB a_stack_draws_back_to_front_in_its_holders_place …`, the eight → `8 passed`, and a ninth, `a_stack_on_a_hidden_floor_draws_none_of_it`; `KIT a_follower_finds_its_point_on_a_layer` → `1 passed`; `CLI a_replaced_named_sheet_keeps_its_ids …`, the four → `4 passed`; `UMB sprite_extract` → `0 failed`, no assert of the older tests changed. Sixty mechanisms switched off one at a time in a scratch copy each fail their test; five did not at first, and their tests were sharpened: a stack put on after a frame of one batch, `left: [] right: [(1, 3)]`; a tint rounded down, `left: [[117, 100, 0, 128], …] right: [[118, 100, 0, 128], …]`; a hidden floor's stack, `left: [0, 1, 2] right: [0]`; two stacks at one place in the depth order; a clip over a sheet with a cell to spare. On the GPU, without the lean `two_halves_of_a_stack_show_no_ground_between` fails, `(1, 2) of the pair at [720, 600] left: [30, 220, 200, 255] right: [40, 220, 200, 255]`, since its halves were given a colour a texel; with the UVs at the centres, or the order turned about, `a_stack_draws_as_its_flat_picture` fails, `pixels that differ at 1 px a texel left: 32 right: 0` and `left: 733`. `just visual` → exit 0, both `... ok` with `the_depth_sort_draws_the_painters_sheet`, no golden retaken; `just smoke` → exit 0, `Benchmarks passed: 65/65`; `just script-test` → exit 0. MOVED → nothing. fmt, `just check` (1,824 s with the machine shared, 7,951 passed), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved `api/tungsten-core.txt` alone. The halves' colours came after those: fmt, clippy and the 113 tests of `example-03-fixtures`, its 18 pixel tests and its generator's `--check` ran again, exit 0 each. `/code-review medium`, one finding, right: under a colour that is not opaque the body shows through the coat, since each picture blends over the last; nothing in the kit or the game fades a body so, drawing the stack apart first needs a pass of its own, which stops the step, and `SpriteLayers`' doc and `docs/assets.md` say it. 336 lines of code without tests in the crates | `core/components.rs`, `core/assets/{manifest,registry}.rs`; `umb/sprite_extract.rs`, `umb/asset_loader/{atlas,check,reload}.rs`; `kit/present/at_point.rs`; `tools/cli`; the `seams` scene with four pictures |
| 5 | 2026-12-30 | landed | `KIT clothes_keep_the_bodys_frame_and_a_hat_takes_its_points_picture …`, the nine → `9 passed`; the four recipes → `4 passed`. MOVED → `new arpg::a_blow_flashes_every_piece_of_a_hireling x2 arpg::two_hirelings_two_px_apart_never_interleave x2 rpg::a_porters_coat_keeps_his_frame_through_a_clips_change_and_a_load x4 rpg::a_porters_hat_bows_with_his_head x2`. Forty mechanisms switched off one at a time in a scratch copy each fail their test. fmt, `just check` (636 s once the heavy crates were built, 7,966 passed), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved the kit's and its components'. Two files off the list, both pins the step alone forces: the fixtures' `animations/**`, since a prefab's clip is checked at its load, and `damage/health.rs`, where `hit_flash` claims `arpg`, whose fixtures now name it. `/code-review medium`, one finding, right: on a frame with two points that start alike, `hand_off_se` beside `hand_se`, a piece at `hand` took the first by name, so a lamp hung in the wrong hand. It takes the one that goes on with the body's facing, else the shorter, and a tenth test holds both: `of_two_points_that_start_alike_the_one_with_the_facing_is_taken`, which fails without the first, `left: ("lamp_off_se", [2, 2], …) right: ("lamp_se_low", [9, 9], …)`, and without the second, `right: ("lamp_w", [9, 9], …)`. 480 lines of code without tests | `kit/present/pieces.rs` and its tests; `kit/{lib,present/mod,foundation/{phases,plugins,saved},damage/health}.rs`; the recipes' `arpg`, `rpg` and `coverage`, their fixtures and digests; the template's `AGENTS.md` and sample test; `docs/getting-started.md`, `DESIGN.md` |
| 6 | 2026-12-31 | landed | `KIT a_limbs_pose_is_the_last_worn_pieces_that_names_it …`, the seven → `7 passed`; the four recipes → `4 passed`. MOVED → `new arpg::a_hireling_raises_his_lamp_as_he_walks_and_on_as_he_stops x2 arpg::a_hirelings_hands_cross_by_their_table_and_his_shield_stays_left x2 rpg::a_porter_waves_as_he_walks_and_on_as_he_stops x2 rpg::a_porters_hands_cross_by_their_table_and_his_shield_stays_left x2`. Thirty-one mechanisms switched off one at a time in a scratch copy each fail their test, one of them, `from`, once its test was sharpened: a cuff at 80 now stays under a hand sent to 60 (`left: "cuff_across_se arm_across_se …"`, `right: "arm_across_se saw_across_se cuff_across_se …"`). fmt, `just check` (1,473 s, 7,978 passed; from here on without debug info and in a build folder of its own, since the kit's test build takes over 6 GB with it), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved `tungsten-kit.txt` (two lines, `Clips::with_west`) and `tungsten-kit-components.txt` (14 lines, and the seven of a facing's clips reworded). Off the list, a pin the step alone forces: the fixtures' `animations/**`, since a west prefix's clips are checked at the load. `/code-review medium`: five findings, each read against §2.7. Three were mended, each with its test: an arm's own clip went on behind a sprite that is not the body's and came back over (its row now ends there); a clip whose name has no facing lost letters that looked like one (`rise` on `se`); of two rows for one hand the one worn last won (the lowest place now). Two stand, and the docs now say so: a row with `seconds` does not begin again when the body's clip does, and a piece another replaces still poses its limb, as an arm of brass is held like the arm it took. 345 lines of code without tests, 1,161 over Steps 4 to 6 against a stop at 1,800 | `kit/present/{pieces,character}.rs` and their tests; the recipes' `arpg`, `rpg` and `coverage`, their fixtures and digests; the template's `AGENTS.md`; `docs/getting-started.md` |
| 7 | 2026-12-31 | landed | `KIT a_follower_sorts_one_step_before_its_holder a_point_named_behind_puts_its_follower_behind a_followers_own_follower_asks_its_holder_first` → `3 passed`; `UMB arpg::a_hung_lamp_draws_over_its_bearer_and_behind_him_from_the_back top_down::a_flag_on_a_pole_keeps_its_poles_depth` → `2 passed`; `rg -q "A point follower's depth" docs/known-issues.md; test $? -eq 1` → exit 0. MOVED → `new arpg::a_hung_lamp_draws_over_its_bearer_and_behind_him_from_the_back x2 top_down::a_flag_on_a_pole_keeps_its_poles_depth x2`. Fourteen mechanisms switched off one at a time in a scratch copy each fail their test. Off the list, two pins the step alone forces: `kit/present/pieces.rs` and its tests, since a point's `_behind` is no part of the name a piece's picture is found by; and `kit/lifecycle/children.rs`' genres, since the two recipes hang a child by `spawn_children`. fmt, `just check` (893 s, 7,985 passed), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved `tungsten-kit-components.txt` alone, six lines reworded. That was the second full check. The first ended with exit 100, 3 of 7,985 failed. Two were this step's: 02's `guards_floors` (`allocated_bytes: 38458482 -> 38464242`) and `guards_iso` (`26838720 -> 26841600`), since the sort's one query had grown from three columns to six, 48 bytes more in its one allocation a frame. The three columns are back, and the followers have a query of their own, run only where a World holds both kinds; no pin was rewritten, and the fourteen were switched off again on the new code. The third, `debug_views_keep_their_size_under_a_page`, reads the clock and nothing of this step: 60 of 60 pass alone, 148 of 360 fail with sixty at once (Follow-ups). `/code-review medium`: four findings, on the step before that. Two were mended, each with its test: a glove that names the hand too went before the `hand_behind` of its bearer's own frame, so the lamp drew over his back (his own frame is asked first now, by either name: `a_holders_own_frame_says_where_his_hand_is_before_what_he_wears`), and a piece at `hand` on such a frame asked for a picture named `glove_behind` and was not drawn (`a_point_named_behind_is_a_pieces_point_too`). The other two are the landing's own parts, the digest lines and `api/`, both in this commit. 70 lines of code without tests | `kit/present/{at_point,depth,pieces}.rs` and their tests, `kit/lifecycle/children.rs`; the recipes' `arpg` and `top_down`, their fixtures and digests; `docs/{getting-started,known-issues}.md` |
| 8 | 2026-12-31 | landed | `KIT a_worn_bases_piece_shows_until_the_take_off a_later_slots_piece_wins_its_part a_base_that_names_no_such_piece_fails_the_load` → `3 passed`; `UMB rpg::an_oilskin_hood_shows_while_it_is_worn arpg::a_brass_arm_shows_in_place_of_the_arm_it_took arpg::a_wand_is_in_the_hand_or_put_away` → `3 passed`. MOVED → `new arpg::a_brass_arm_shows_in_place_of_the_arm_it_took x2 arpg::a_wand_is_in_the_hand_or_put_away x2 rpg::an_oilskin_hood_shows_while_it_is_worn x2`. Eight mechanisms switched off one at a time in a scratch copy each fail their test. fmt, `just check` (452 s, and 860 to build the libraries' tests before it; 7,992 passed), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved `tungsten-kit-components.txt` alone, a line in and three reworded. A first full check ended with exit 101 before any test ran: three compilers side by side passed its cap of 8 GB. The libraries' tests are built one at a time ahead of it now. 02's guards ran first this time, `48 passed`. `/code-review medium`: two findings. One was mended, with its test: a piece that two items show, or an item and its wearer's own list, was drawn twice, one on the other (`a_piece_that_two_items_show_is_drawn_once`). One stands, as §2.8 has it, and the docs now say so: the slots' names also decide which of two items says how a limb is held; an arm of brass needs no rows, since it is held as the arm it took. 89 lines of code without tests | `kit/items/{base,mod}.rs`, `kit/present/pieces.rs` and their tests; the recipes' `arpg` and `rpg`, their fixtures and digests; `docs/getting-started.md` |
| 9 | 2026-12-31 | landed | `target/py/bin/python3 -B -m unittest discover -s templates/basic/tools -p 'test_*.py'` → exit 0, `Ran 81 tests`, none skipped, the three named among them; the two toolkits by `cmp` → exit 0; `just capped just sexton-check` → exit 0, `no drift: 15 families, 367 files and 330 entries hold`; `just capped just level-check` → exit 0; `just capped just script-test` → exit 0, each with `target/py/bin` first on the path. Twenty-four lines undone one at a time in a scratch copy each fail one of the three. The time, the best of three runs a picture on a machine shared with others, over 215 of the trial's 9,594 pictures: 0.52 s each, 0.37 of it the frame's rays and 0.09 the silhouette's, so 40 minutes for 18,300 on four workers. A15 had the trial's tracer as slow as today's in a window; over 99 pictures it now took 0.37 s where today's took 0.43, a seventh less, with 30 of 109,088 texels hit by one of the two alone, and `people.md` says that. Today's stays. fmt, `just check` (500 s, 7,992 passed), `just repo-check`, `just ctx`, `just api-check` → exit 0 each; `just api` moved nothing. `/code-review medium`: two findings. One was mended, with its test: how much of a layer is in sight came of two areas counted at two densities, so a thin strap in full view could read 0.74, or 7.11; it now counts the coarser silhouette's own rays, each one of the frame's. The other was the times in `people.md`, filled in since | the template's `tools/{README.md,test_toolkit.py}` and `toolkit/{__init__,sdf,ink}.py`, and the same five of the game's; `people.md`; `docs/getting-started.md` |

## Follow-ups

- **What is left of the limit** (Step 13's brief, the roadmap's follow-up from Step 12b), in MiB of 2,048, the owner's limit since 2026-12-30: the places 531 at 12 bytes, the people and the fight 325, and today's art 92 when every sprite that may choose the packing does, or 125 when its sheets and lit sprites alone do. That leaves 1,100, or 1,067, for the demons, the other effects, the machines and the icons, and 76, or 43, of it before the 1,024 a load's peak holds the art to for now, where `people.md` says 92. `places.md` counts no shelves: at the people's 8 % they would take 44 more. The light in the windows and each material's pieces are in no count.
- **Step 13** turns the packing on for its own art and for every sprite of today's that may choose it, the screens' pictures too, and crops each sheet to the box its frames share: 18,300 frames of 192 × 240 are 843 million texels to read at a load.
- **Step 13c**'s page draws him from the list of his layers; no UI node draws a stack.
- **Step 15** registers `pieces` as saved for whoever is dressed in play.
- **A reload that outgrows its cell** reads its whole class again: seconds, at the library's size. Room in the cells would mend it if it hurts.
- **A sprite whose file is gone**, dropped from the manifest or moved to another `path`, which the registry does not take, stops every repack of its filter class until a restart, as it did before Step 2. Smallest: it packs clear, as a dropped sheet frame does.
- **A HUD measured twice.** `debug_views_keep_their_size_under_a_page` and `…_under_a_reference_height` (`crates/tungsten/src/tests/debug_views.rs`) compare the HUD's size in two or three runs, and its first row shows the CPU time as measured, so on a loaded machine one run can need a digit more, 7.5 px. It failed once in Step 7's checks; alone it passed 60 of 60, and with sixty at once 148 of 360 failed. Older than this plan. Smallest: every run reads the same `FrameTimings`.
