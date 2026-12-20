# The look (`sexton` step 7) — draft

- **status:** draft
- **goal:** The roadmap's Step 7, the first asset step: the game's direction file, written from the concept's look, and its first four art families drawn to it, checked, looked at by a fresh context, taken through the owner's rounds and locked: the town's ground and wall for one terrain (`terrain`), the Sexton's eight-facing body with `idle`, `walk` and `strike` (`sexton`), the chapel's engine with its death mask (`engine`) and a prayer-lamp (`lamp`). The game shows each where a stand-in stood, through data alone. This plan is the brief (§2); its run is an asset session on Opus 5.5 at max.
- **non-goals:**
  - Any Rust, test, script, room, tileset or data kind: `examples/04_sexton/{src,tests,scripts}/**` and `assets/{data,rooms,tilesets,ui}/**` do not move. A wiring that needs one is a follow-up for the code step that owns it.
  - Placing the ground's variants, which the blight's test and effect pin, and the wall's, which need the room and the tileset (A4): Step 15. Playing `strike`, which needs a state the game sets and the saw's aim held (A18): Step 10.
  - People, foes and the law's soldiers (Step 13); the cot, the board, the bench, the site's tiles, `town_blight` and discord's look, cut walls, roofs, the UI (Step 18); sound (Step 21). Their stand-ins stay.
  - The day-and-night grade and the parish's ambient colours (Steps 15, 18); a light on the engine; a lamp's lit and dark frames swapped from Rust.
  - The engine's toolkit under `templates/` and `tools/cli/`: a gap there is a forced-change row and a Later line.
- **files to touch:** under `examples/04_sexton/` unless a path starts elsewhere.
  - Step 1: `tools/direction.md`, `tools/house.py` (new), `tools/test_house.py` (new), `tools/contract.py` (new), `tools/README.md`; this plan.
  - Step 2: `tools/families/terrain.json` (new), `tools/terrain.py` (new), `tools/families/skeleton.json`, `tools/placeholders.py`, `assets/sprites/town_{ground,wall}*.png`.
  - Step 3: `tools/families/sexton.json` (new), `tools/families/sexton/stride.json` (new), `tools/sexton.py` (new), `tools/families/skeleton.json`, `tools/placeholders.py`, `assets/sprites/sexton/**` (new), `assets/animations/sexton/**` (new), `assets/sprites/sexton.png` (deleted), `assets/prefabs/sexton.json`.
  - Step 4: `tools/families/engine.json` (new), `tools/families/engine/silent.json` (new), `tools/engine.py` (new), `tools/families/town.json`, `tools/placeholders.py`, `assets/sprites/engine_{run,silent}*.png` (new), `assets/animations/engine_{run,silent}.json` (new), `assets/sprites/engine.png` (deleted), `assets/prefabs/engine.json`.
  - Step 5: `tools/families/lamp.json` (new), `tools/families/lamp/states.json` (new), `tools/lamp.py` (new), `tools/families/town.json`, `tools/placeholders.py`, `assets/sprites/lamp*.png`, `assets/prefabs/lamp.json`.
  - Steps 2–5, each: `assets/manifest.json` and `tools/outputs.json` (the build's), `tools/families/<family>/round.txt` (new), `tools/house.py`, `tools/test_house.py`, `tools/README.md`, `README.md` (its line 12 names the stand-ins: forced by the maintained-docs rule, outside the roadmap's two folders).
  - Step 6: what a round's notes move among the above; `tools/families/<family>/**` (a scene's files); `tools/locks.json` (new).
  - Step 7: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `docs/known-issues.md`.
- **ordered steps:** (1) the direction and its ramps; (2) the town's ground and wall; (3) the Sexton's body; (4) the chapel's engine; (5) the prayer-lamp; (6) the review, the owner's rounds and the lock; (7) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the four families' review exits 0, its look is recorded and the owner's acceptance is quoted; the families are locked and `asset build --check` exits 0; the game's tests pass and `scripts/day.json` runs on the art; this plan deleted with its citations, the roadmap's Step 7 row written and `ROADMAP.md`'s Now line on Step 8. A skipped family leaves the plan open (Step 7).

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 7 of [its roadmap](roadmap.md), from [the concept](README.md). Written 2026-12-20 at `f9a366aa`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- Step 6 gave a go on 2026-12-20, so art starts. The roadmap's §2.4 makes an asset step's plan the brief and its run an asset session that works on the brief alone; the operating rules give the stages (`D-339`) and the gate before the owner's round: the family's checks pass and a fresh context answers `look.md` (`D-340`).
- The game's sprites are flat stand-ins from `tools/placeholders.py` in three families, and `tools/direction.md` is the template's unfilled form (A1, A2). Nothing is locked.
- The brief is written here in full and lands with its art, a family a step, so no commit holds a checker: the plan session trialled it as placeholders in the tree and restored the tree (A14). It built, `tungsten check` passed, the game's 86 tests passed on the prefabs' wiring, and each scene shot; the scenes and scripts the critique changed ran on the stand-ins after it.
- Three things the audit fixes. The blight's test and effect pin `town_ground` and `town_blight` as the ground layer's only tiles, so the ground's variants are drawn and not placed, and the wall's wait with them (A4). The lamps are lit from Rust and carry no state tag, so the lamp is one sprite that reads lit by its own light's contrast (A6, A16); the engine's silence is a tag, so its two states swap in data. The review's tile and stand checks know no diamond and its `expect` no anchor's point, so the terrain's builder checks its own joins and `tools/contract.py` holds each family file to §2.4 (A12, A17).
- Later asset steps (13, 18, 27) draw on this direction, and code steps on these IDs, sizes, anchors and clips.
- Decisions cited: `D-352` (the game), `D-334`, `D-339`, `D-340` (families, stages, the look), `D-223` (locks).

## 1. Audit

Read at `f9a366aa`. Paths are under `examples/04_sexton/` unless they start elsewhere.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | The stand-in families own every sprite the art replaces: `skeleton` has `sexton`, `town_ground` and `town_wall`, `town` has `lamp` and `engine`, and one script draws them by a table. Two families may not own one entry, so a family that takes an ID takes it out of both | `tools/families/skeleton.json:6-9`, `tools/families/town.json:6-9`, `tools/placeholders.py:234-252`, `docs/assets.md:90` |
| A2 | The direction file is the template's form, five lines to fill in "before the first family is drawn" | `tools/direction.md:3-9` |
| A3 | The tileset and the town's room name `town_ground` and `town_wall`; a tile under the view draws at its sprite's own size on its cell's bottom vertex, so a wall's height is free and its width 64 | `assets/tilesets/skeleton.json:4-5`, `assets/rooms/town.json:24-29`, `docs/levels.md:54` |
| A4 | The ground layer may hold `town_ground` and `town_blight` alone: the blight's test reads every cell's sprite, and its effect writes `town_ground` back, so a ground variant placed fails that test and is lost where blight ends. Of another layer the blight reads only whether a cell holds a tile, which a wall's variant keeps: the room and the tileset this step leaves alone are all that hold the wall's back | `tests/game/blight.rs:36-41`, `tests/game/blight.rs:118-125`, `assets/data/effects/blight.json:3-4`, `src/features/blight/mod.rs:102-118` |
| A5 | The Sexton's, the engine's and the lamp's prefabs each show one still by `asset_id`; no Rust, test or script names a sprite's ID but the two tiles of A4, and the manifest has no `sheets` or `animations` section yet. A prefab that names a sprite no manifest holds fails its load, so a prefab cannot go back to an ID its family gave up | `assets/prefabs/sexton.json:2`, `assets/prefabs/engine.json:2`, `assets/prefabs/lamp.json:2`, `assets/manifest.json`, `crates/tungsten-core/src/assets/prefab.rs:201-203` |
| A6 | A lamp's light is written from Rust by the hour and the engine's state, and the lamp carries no tag for it; the engine's silence is the tag `engine.silent` on its `Tags`, which a `character_animator` rule's `when` reads | `src/features/parish/light.rs:36-58`, `assets/data/stats/engine.json:10`, `tests/game/engine.rs:24-28`, `api/tungsten-kit-components.txt:75`, `api/tungsten-kit-components.txt:848-851` |
| A7 | `character_animator` takes `{ "eight": { e, se, s, sw, w, nw, n, ne } }`, a clip a screen direction, or a prefix whose five clips mirror to the west; a clip over the motion's is a rule on a tag the game sets. The toolkit's trace turns one model to the same eight screen directions | `api/tungsten-kit-components.txt:69-76`, `crates/tungsten/src/tests/kit_recipes/arpg.rs:2869`, `tools/toolkit/trace.py:380-384` |
| A8 | The light the art stands in: day's ambient 1, night's (0.14, 0.16, 0.28), a lamp at 1.6 within 160 px, in amber today. A light of 1.6 lifts a painted face well past its own level, which the review's `lit` check holds by its `clip` share; the direction's level of 180 is a first guess the lit scenes test (Q7) | `assets/data/parish/parish.json:3`, `assets/prefabs/lamp.json:6`, `docs/assets.md:105` |
| A9 | What the body's clips must fit: he moves at 120 px a second, and the saw cuts a cone of 34 px and 50° each side on a 0.35 s cooldown. At that speed six frames of 90 ms are 32 px of ground a step, more than a 20 px leg spans between two planted feet, and a planted foot passes 10.8 px of ground a frame: 8 px ahead of his point is 6 px down the screen for a walk toward the viewer and 14 px behind it 10 px down for one away, where example 03's frame of 48 × 64 anchored at (24, 60) leaves 4 px (A11) | `assets/prefabs/sexton.json:19`, `assets/data/abilities/saw.json` |
| A10 | Where the engine's people stand: stokers 28 px to each side along x, menders at 44 px, the parish's rows from 40 px toward +y, which is the screen's lower left. So its footprint is about 40 × 40 px, its left face is the congregation's and its right the stokers' | `assets/prefabs/engine.json:29`, `assets/prefabs/engine.json:39`, `assets/prefabs/engine.json:47` |
| A11 | Example 03's isometric family is the accepted start: floors 64 × 32, walls 64 × 96, a traced walker of 48 × 64 frames anchored at (24, 60), each with a baked normal map | `examples/03_fixtures/tools/generate.py:245-249`, `examples/03_fixtures/tools/generate.py:844-846`, `examples/03_fixtures/assets/manifest.json` |
| A12 | The review's `tiles` check compares a rectangle's edge bands and `stand` wants a foot at the anchor's row: neither fits a diamond, a prop anchored at its footprint's middle or a walk's frames. `seams` finds rows and columns, not diagonals | `docs/assets.md:102-103`, `docs/assets.md:107` |
| A13 | A render's `--after` actions fire from frame 2, before the run `start_run` asks for is live: one that needs the run waits behind five idle actions. `place`, `spoil`, `sim_speed` and `sim_skip` are the game's and the kit's script actions. `spoil` takes the tallow once and the stokers put it back at their next work, so a dark lamp is shot by skipping to the night before the spoil. A script's `capture` path is under the game's folder | `docs/known-issues.md:209`, `CLI describe --json`, `src/features/spiral/mod.rs:349-358`, `scripts/day.json` (its `sim_skip`) |
| A14 | The trial, in the tree and restored (`git status` clean after it): the four family files of §2.4 with no builder, the stand-in families and script without the five IDs, and §2.5's three prefab edits. `CLI asset build` → `7 families in 1 waves: wrote 60 files, removed 2, changed 61 entries` and `tungsten check: no errors`; `cargo test --locked -p example-04-sexton` → `86 passed; 0 failed`; `CLI asset review terrain sexton engine lamp` shot all 16 scenes. `--no-ui` and the day's frame 130 were added after it and ran once each on the stand-ins. After the critique, on the stand-ins: §2.4's `states.json` → `5 asserts: passed`, its `silent.json` → `1 assert: passed`, its `stride.json` → `60 captures, 2 asserts: passed`; the `lit`, `dark` and `lamplight` scenes as rewritten → exit 0, the first with pools of light round the lamps and the second with none; `tools/contract.py` → exit 0 on the four family files with clips that play their own frames, and exit 1 on a walk's anchor moved a pixel, a silent clip that plays a running frame, a palette left out and a normal map left out. The body's frame was 48 × 64 and the strike's 96 × 80 in the trial; they are 64 × 64 and 112 × 80 since, sizes none of these results rests on | `target/sexton/look-trial/` (machine-local) |
| A15 | The game's README and its tools' README name the stand-ins and count five families; no `tools/locks.json` exists | `README.md:12`, `tools/README.md:3`, `tools/README.md:53` |
| A16 | Under the view a light's reach doubles a fragment's offset down the screen against a radius packed × √2: a point 50 px over a lamp's foot is 100 px of reach in 226, so it takes at most 1.6 × 0.31 of the lamp, about half its painted colour, with the night's ambient of 0.14 to 0.28 beside it, while the ground at the foot takes all of it. The review's `lit` check lights a frame by its plain distance on the screen, so it overstates a lamp on what stands over its foot. A fragment is lit by where it is on the screen, so a lens also takes the light of a lamp whose foot lies near it there: the northern square's lamp stands 64 px across and 64 px down the screen from the chapel's, its lens 70 px of reach from that lamp's foot, which adds up to 0.76 | `assets/shaders/lit_sprite.wgsl:303-307`, `DECISIONS.md:5415`, `tools/cli/src/checks/light.rs:209-210`, `assets/rooms/town.json:70-73` |
| A17 | What the review does not hold. `expect`'s `anchor` is whether an entry has one, not its point, and its clip check reads a clip's count, timing and looping, not the sprites it plays. A family with no `palette` runs no palette check, and `lit` passes over a frame with no normal map. A scene's shot is kept while its family's files and items, its arguments and the files of its family's folder stand, so another family's art in the shot or a prefab's line does not take it again. A contact sheet holds its items in place, so no scene shows a walk over ground; the walk plays at the rate the entity carries, whatever a wounded leg makes of his speed | `crates/tungsten/src/asset_loader/check.rs:653-657`, `tools/cli/src/checks.rs:145-152`, `tools/cli/src/checks/light.rs:144-149`, `tools/cli/src/review.rs:829-833`, `tools/cli/src/review.rs:195-205` (a family it does not know stops a review), `docs/getting-started.md:153`, `crates/tungsten-kit/src/present/character.rs:1684-1686`, `tests/game/harm.rs:109-110` |
| A18 | The saw's cone reaches 34 px of ground from his point, which the view draws up to 48 px across the screen (x − y) and 24 px down it. It is aimed by the cursor, to any angle, while his facing follows his movement and is what an `eight` set reads, to the nearest of eight | `crates/tungsten-kit/src/overlap/cone.rs:28-30`, `crates/tungsten-core/src/camera.rs:1458-1466`, `assets/data/abilities/saw.json:2`, `assets/prefabs/sexton.json:16`, `assets/prefabs/sexton.json:21`, `crates/tungsten-kit/src/present/character.rs:606-618` |

## 2. Design

### 2.1 Where the brief lives

The roadmap's §2.4 has the plan session write the brief's files. This plan holds them instead, the direction in §2.3 and each family file in §2.4, and each lands in the step that draws it. A family file with no builder builds as checkers, and a checker Sexton flickers as he walks (`ROADMAP.md`'s Later line on placeholders), so no commit of the run holds one. The asset session works on §2 alone.

In a family file the contract is what code and data stand on: each entry's section and ID, a sprite's size, a sheet's `frame`, `count` and `anchor`, a clip's frames, durations and looping, `filter: nearest`, the palette's ramps and the scenes' names. The session owns the rest: `builder`, `inputs`, `uses`, each `normal_map` (a baked file in place of the brief's `bevel`), a file's name under its folder, extra scenes, and a check's thresholds within §2.6. `tools/contract.py` (§3) holds a family file to it, and a change to the contract stops the family (§6).

### 2.2 The builders

- A builder a family, `tools/<family>.py`, on `tools/toolkit/` and Python's standard library, taking `--out` as the template's scripts do, deterministic (`asset build --check` compares pixels) and listing `tools/house.py` and `tools/toolkit/*.py` among its family's inputs.
- `tools/house.py` holds what the families share: the ramps of §2.3 by name, the shade, the Choir's sign as one function, and helpers two families use (soot streaks, tallow drips). `tools/test_house.py` holds it to the direction: the ramps equal the `#rrggbb` runs of `direction.md`'s Palette line in order, and each family file that has a `palette` draws it from them (the stand-ins' files have none).
- Round and posed pieces are traced (`trace`, `rig`, `View.iso()`), their normal maps baked as files beside the image (`<name>_n.png`); flat pieces may be drawn on `canvas` or `shapes` in linear light. Every drawn pixel is a ramp colour, so the `palette` check passes and the engine's emissive recipe, which matches a colour exactly, finds the glow.
- A check the review cannot make (A12) is the builder's own, made before it writes, as `placeholders.py` checks its diamonds.
- The toolkit is the game's copy; a primitive it lacks goes in `house.py` or the builder, and the forced-change log gets its row.
- The families are drawn one at a time in step order. Two may be drawn at once only as scripts written to a scratch `--out`, each landing in its own step.

### 2.3 The direction file

`tools/direction.md`, whole:

```markdown
# Direction

This game's house style. Every family's art keeps to it. `asset review` copies this file into each round's folder as `direction.md`, and a look judges the round against it. Change a line only together with the art that follows from it.

Sexton is a dying parish seen from above on a 2:1 ground: soot-black stone and iron, tarnished brass and bone, under two lights, the amber of tallow flame and the blue-white of the prayer-lamps. Its machines are made of people and its dead are never gone. Nothing in it is clean, new or heroic.

- **Palette:** eight ramps and one shade, darkest first. A family file's `palette` lists the share it uses, its `palette` check holds every drawn pixel to it, and `tools/house.py` holds the ramps for the builders, which `tools/test_house.py` keeps equal to this line.
  - **Soot** `#0d0d0f` `#19181c` `#28272c` `#3a383e` `#4f4c52` `#68646a` `#858083` `#a39e9f`: stone, iron, slate, ash, leather and undyed wool. Ground keeps to its first five steps and a wall to its second to sixth; a figure's cloth takes its upper five, so a figure is always lighter than what it stands on.
  - **Brass** `#1f1a0e` `#3d3116` `#665021` `#8f7230` `#b89848` `#d9c070`: what a hand made to last: pipes, cages, clasps, bands, a stole's thread, a mask's collar. It is tarnished: its top step is a glint a pixel or two wide, never a face.
  - **Verdigris** `#16302b` `#2a5247` `#4a7d6b` `#7fae98`: brass and copper gone green, under joints and along drips, at most a tenth of a brass piece.
  - **Bone** `#2b241c` `#54483a` `#857560` `#b3a188` `#d6c8ac` `#efe6cf`: the dead: masks, skulls, relics, teeth, handles; and tallow, their fat.
  - **Flesh** `#3a211f` `#6b3f38` `#9b6a59` `#c2937c` `#dbb9a0`: the skin of the living, pallid.
  - **Rust** `#2a0f0c` `#52201a` `#80372a` `#a8563a`: rust along iron's seams, dried blood, wax, and the red of the law.
  - **Amber** `#5a2406` `#a04a0c` `#e0861a` `#ffb84a` `#ffe2a0`: tallow flame: a candle, a firebox, a lit window. Its upper three steps glow. It is light, never a surface's colour.
  - **Gaze** `#16263a` `#2e4e70` `#5f8fb8` `#a4cde6` `#e4f4ff`: the prayer-lamps' glass and whatever the Choir's hymn lights. Its upper three steps may glow.
  - **Shade** `#0d0d0f59`: the one translucent colour, the shadow a figure or a prop lays on the ground under it.
  - Held back: violet, magenta and saturated teal are discord's, the oil-slick sheen of corruption. No family uses them until the step that draws discord adds its ramp here.
- **Light:** the light baked into the colours comes from the screen's top left, toward the viewer (the trace's `View.iso()`, the canvas's `grade`): a block's top is its lightest face, its left face the middle and its right face the darkest, a ramp step a face. Shadows are soft and short: the shade under a figure or a prop, and one step down where a part overhangs another; nothing casts across the ground, since the game's lights move. Every sprite is lit in play through its normal map, baked by the trace or derived by the engine from flat art, so colours are painted for full daylight and the hour's ambient and the lamps do the rest: night's ambient is (0.14, 0.16, 0.28), and a prayer-lamp's light is blue-white, (0.72, 0.86, 1.0), at up to 1.6 within 160 px. A light lies on the ground at its holder's foot and reaches half as far up the screen as across it, so the ground beside a lamp takes all of it and what stands 50 px over its foot about a third, while a tall thing's head takes the light of any lamp that stands behind it on the screen. Near the ground a face lighter than a level of 180 burns out beside a lamp, so the top steps of soot, bone and brass are edges and glints. What glows is an emissive mask of amber's or gaze's upper three steps and nothing else; a thing whose light can go out shows it by frames of its own or by the game's light on it, never by a glow it keeps when dark.
- **Outline:** a figure or a prop carries a rim one pixel wide in soot's first step, outside its shape and unbroken; inside it, a line of the part's own darkest step where one part stands in front of another. Tiles carry no rim, since their edges must join.
- **Proportions:** an adult stands 42 px from sole to crown and six heads tall, on the toolkit's `rig.human` skeleton at that count: a neck as wide as most of the head into sloped shoulders, elbows at the waist, hands at mid-thigh, tapered limbs. Hoods, loads and tools add to the silhouette and never stand in for the skeleton under them. A graft takes a limb's place on the same joints. A death mask is a cast of one adult face, eyes closed, in bone, mounted: a brass collar, a plate and a cast shadow, never carved from the surface behind it.
- **Scale:** a cell is 32 px of ground, drawn as a diamond 64 × 32, and a storey rises 64 px. A ground tile is 64 × 32; a standing tile is 64 px wide on its cell's diamond, a storey of wall 64 × 96. A figure's frame is 64 × 64 with its ground point at (32, 50), which leaves a stride room on every side, and a clip that reaches as far as the saw cuts takes 112 × 80 with it at (56, 68), since 34 px of ground is up to 48 px across the screen. An adult is 42 px, so a storey is a person and a half; a street lamp stands 60 px; a machine covers more than a cell and stands over a person, the chapel's engine about 40 × 40 px of ground and 100 px tall. A prop's ground point is the middle of its footprint, not its lowest pixel.
- **Materials:** each carries the mark that names it at 1x: soot streaks down from every flue, ledge and lamp; tallow drips pale and pools under every flame; rust runs along iron's seams and rivets; verdigris sits under brass joints. A machine shows what it is made of before what it does: a housing ribbed like a chest, pipes with lips, a mask where its donor's face was. The horror is in the made thing, never in a wound.
- **The parish's sign:** where one is wanted, the Choir's: three upright bars, the middle one tallest, under a half ring. One function in `tools/house.py` draws it.
- **Never:** sexual violence; a child harmed, rendered or corrupted, and by default no child at all. Nothing of Warhammer 40,000, named or renamed: no cog or skull-in-cog marks, no two-headed eagle, no wax seals trailing script, no power armour or great pauldrons, no red-robed priests with metal tendrils or breathing masks, no walking shrines or throned corpse. The Sexton is a gravedigger and renderer in ash wool and leather, with a saw.
```

### 2.4 The four families

Each family file is `tools/families/<name>.json`: its `assets` as the tables give them, every sprite and sheet with `"filter": "nearest"` and, until its builder bakes a map, `"normal_map": { "derive": "bevel" }`; its `palette` the named ramps' colours in §2.3's order; its `notes` the text below, one string; its `scenes` and `checks` as written. In a scene, `IDLE` is five pairs of `"--after", "sim_speed={\"speed\":1}"` (A13), `DAY` is `"--after", "sim_speed={\"speed\":24}", "--no-ui", "--frame", "130"` (about 10:00), `NIGHT` is `"--after", "sim_skip={\"until\":75600000}"` (a skip to 21:00 of the first day, the lamps lit) and `SHOT` is `"--no-ui", "--frame", "60"`. A scene is `{ "name", "render": [ … ] }`. In a check, `LAMP` is `"ambient": [0.14, 0.16, 0.28], "light": { "color": [0.72, 0.86, 1.0], "intensity": 1.6, "radius": 160, "at": [40, 16] }`.

**`terrain`**, sprites:

| ID | `path` | `expect` | Shown by |
| --- | --- | --- | --- |
| `town_ground` | `sprites/town_ground.png` | `{ "size": [64, 32] }` | the tileset, the town's ground, the blight's end |
| `town_ground_b`, `town_ground_c`, `town_ground_d` | `sprites/<id>.png` | `{ "size": [64, 32] }` | the sheet alone, until Step 15 |
| `town_wall` | `sprites/town_wall.png` | `{ "size": [64, 96] }` | the tileset, the town's four walls |
| `town_wall_b`, `town_wall_c` | `sprites/<id>.png` | `{ "size": [64, 96] }` | the sheet alone, until Step 15 |

- Palette: soot, brass, verdigris, bone, rust.
- Scenes: `sheet`: `["--sheet", "sprite:town_ground,sprite:town_ground_b,sprite:town_ground_c,sprite:town_ground_d,sprite:town_wall,sprite:town_wall_b,sprite:town_wall_c"]`; `square`: `["--after", "start_run", IDLE, "--at", "768,768", DAY]`; `north_wall`: `["--after", "start_run", IDLE, "--at", "416,176", DAY]`; `south_wall`: `["--after", "start_run", IDLE, "--after", "place={\"tag\":\"team.player\",\"at\":[768,1480]}", "--at", "768,1440", DAY]`, the Sexton behind the front wall, which fades before him; `night`: `["--after", "start_run", IDLE, NIGHT, "--at", "528,432", SHOT]`.
- Checks: `{ "lit": { LAMP, "clip": 0.02, "dark": 0.75 } }`.
- Notes: "The parish's paved ground and its wall, one terrain. `town_ground` is the cell every other sits beside: worn flagstones of soot-black stone, two or three slabs a cell, their joints along the diamond's two axes and meeting its edges at points all four grounds share. The band 2 px inside all four edges is the same in every ground and plain: no crack, stain or chip crosses it, since what sits there repeats across the square. Inside it each carries one quiet story: `town_ground` none, the plain flag half of any floor is; `_b` a cracked slab with a chipped corner; `_c` soot and a pale tallow drip pooled in a joint; `_d` a brass drain grille a hand wide, verdigris under its rim. The ground is matte, in soot's first five steps, with no highlight wider than a pixel. `town_wall` is a storey of coursed ashlar on its cell's diamond, 64 px of rise: four courses, their head joints staggered, under a coping capped in tarnished brass, soot streaked down both faces from it; its top the lightest face, its left face the middle and its right face the darkest. The band 2 px inside each face's two upright edges, and the coping's profile, are shared by all three walls and plain, so any two join in a run. `_b` adds a shallow buttress to each face, carrying the coping; `_c` sets an ossuary niche in each face: a round-headed recess behind a brass grille, three skulls stacked in bone, an unlit tallow stub on its sill. A skull reads as one at 1x: a cranium, two sockets, a nasal gap, the teeth one pale line. Nothing in this family glows. The builder bakes each normal map as a file, a ground's flat but for its joints so no cell's edge shows as a lit line, and checks before it writes that each ground's rows are the 2, 6, 10 ... 62 px that meet their neighbours with no gap and no overlap and that each shared band equals the first tile's."

**`sexton`**, a sheet and an animation of one ID for each of three clips and the eight facings `e`, `se`, `s`, `sw`, `w`, `nw`, `n`, `ne`: the sheet `sexton_<clip>_<facing>` at `sprites/sexton/<clip>_<facing>.png` and the animation `sexton_<clip>_<facing>` at `animations/sexton/<clip>_<facing>.json`, 24 of each:

| Clip | Sheet's `frame`, `count`, `anchor` | Sheet's `expect` | Animation's `expect` |
| --- | --- | --- | --- |
| `idle` | `[64, 64]`, 4, `[32, 50]` | `{ "size": [64, 64], "count": 4, "anchor": true }` | `{ "frames": 4, "duration": 240, "looping": true }` |
| `walk` | `[64, 64]`, 6, `[32, 50]` | `{ "size": [64, 64], "count": 6, "anchor": true }` | `{ "frames": 6, "duration": 90, "looping": true }` |
| `strike` | `[112, 80]`, 5, `[56, 68]` | `{ "size": [112, 80], "count": 5, "anchor": true }` | `{ "frames": 5, "durations": [60, 50, 50, 80, 110], "looping": false }` |

- Palette: soot, brass, bone, flesh, rust, shade.
- Scenes: `clips`: `["--sheet", "<animation:sexton_<clip>_<facing> for the 24, clip by clip, by commas>", "--loop", "2..62/3"]`; `day`: `["--after", "start_run", IDLE, "--after", "place={\"tag\":\"team.player\",\"at\":[500,470]}", "--at", "500,450", "--zoom", "2", DAY]`, him among the parish by the chapel's lamp; `lamplight`: `["--after", "start_run", IDLE, NIGHT, "--after", "place={\"tag\":\"team.player\",\"at\":[500,470]}", "--at", "500,450", "--zoom", "2", SHOT]`.
- Checks: `{ "stand": { "ids": ["sheets.sexton_idle_e", … the eight idle sheets] }, "lit": { LAMP, "clip": 0.05, "dark": 0.6 } }`.
- Script, `tools/families/sexton/stride.json`, a file of the family's folder and no scene, since a contact sheet holds him in place (A17): `{ "version": 1, "frames": 400, "resolution": [1280, 720], "steps": [{ "frame": 2, "action": "start_run" }, { "frame": 60, "cursor": { "world": [928, 928] } }, { "frame": 61, "press": "move_to" }, { "frame": 62, "release": "move_to" }, { "frame": 80, "until": 138, "every": 2, "capture": "target/tungsten/stride/south" }, { "frame": 210, "assert": { "probe": "sexton", "path": "/position", "op": "~=", "value": [928, 928], "tolerance": 8 } }, { "frame": 210, "cursor": { "world": [1128, 728] } }, { "frame": 211, "press": "move_to" }, { "frame": 212, "release": "move_to" }, { "frame": 230, "until": 288, "every": 2, "capture": "target/tungsten/stride/east" }, { "frame": 395, "assert": { "probe": "sexton", "path": "/position", "op": "~=", "value": [1128, 728], "tolerance": 8 } }] }`: he walks toward the viewer and then across the screen, the two facings with the least room in a frame, under the game's own camera at 1x, a frame in two for a second each, into `target/tungsten/stride/` under the game's folder.
- Notes: "The Sexton: the parish's gravedigger, renderer and keeper of its machines, a person and not a hero. One model for the toolkit's trace under `View.iso()`, posed on `rig.human` at six heads and 42 px from sole to crown and turned to each of the eight `FACINGS`, a sheet a facing with its baked normal map, so nothing is mirrored and the light stays at the top left. He wears an ash-wool habit to the shin, split at the front for walking, its hood up and coming to a short point behind; over it a rendering apron of dark leather from chest to knee, its hem stained in rust; down the front a narrow stole in tarnished brass thread that ends in the Choir's sign, his office, with a yoke of the same across the shoulders behind; a satchel of tools at his left hip; and in his right hand, blade down, a bone-handled frame saw, its blade soot-dark with a pale edge. Under the hood his upper face is in shadow and his chin and mouth are flesh, and his forearms are bare below rolled sleeves, so he reads as a man from the front and by the hood's point and the yoke from behind. He is lighter and warmer than the ground he stands on: the habit in soot's upper five steps, with brass, bone and flesh his accents. The shade lies under him in every frame. `idle`, 4 frames of 240 ms, loops: breath lifts the shoulders a pixel, and the stole's ends and the satchel settle a frame late. `walk`, 6 frames of 90 ms, loops: his hurrying stride, drawn for a whole body's 120 px a second and no other pace, 65 px of ground a cycle and 32 a step, which is more than his 20 px of leg spans between two planted feet, so one foot is on the ground at a time. It lands 8 px of ground ahead of his point, stands 3 px behind it a frame later and leaves the ground 14 px behind it on the third, 10.8 px of ground a frame, while the other swings through; then the other foot the same. Under the view a step toward the viewer puts the landing foot 6 px down the screen from his point and one away from the viewer the leaving foot 10 px down it, and across the screen they stand 11 and 19 px to either side, which is the room the frame leaves round his ground point at (32, 50). The habit's split opens over the leading knee, the arms swing against the legs, the saw hangs still but for a frame's lag, the head keeps level within a pixel. `strike`, 5 frames of 60, 50, 50, 80 and 110 ms, plays once: the saw drawn back across the body, a flat cut through 100 degrees at the waist's height, its outer edge 34 px of ground from the point he stands on, which the view draws up to 48 px across the screen and 24 px down it, so his arc reaches as far as the saw cuts, the blade a pale arc on its two fastest frames, the follow-through, the return to the idle's stance; his feet stay where they are and his weight goes onto the leading foot. The strike's frame is 112 x 80 with his ground point at (56, 68), and the builder refuses a frame of any clip with an opaque pixel on its border, so no edge cuts a foot, the arc or the rim. Nothing on him glows. No mask, no red, no tubes, no cog."

**`engine`**:

| Section | ID | Entry | `expect` |
| --- | --- | --- | --- |
| `sheets` | `engine_run` | `sprites/engine_run.png`, `frame` `[96, 128]`, `count` 4, `anchor` `[48, 104]`, `"emissive_mask": { "colors": ["#e0861a", "#ffb84a", "#ffe2a0"] }` | `{ "size": [96, 128], "count": 4, "anchor": true }` |
| `sprites` | `engine_silent` | `sprites/engine_silent.png`, `anchor` `[48, 104]` | `{ "size": [96, 128] }` |
| `animations` | `engine_run` | `animations/engine_run.json` | `{ "frames": 4, "duration": 160, "looping": true }` |
| `animations` | `engine_silent` | `animations/engine_silent.json`, its one frame `engine_silent` | `{ "frames": 1, "looping": true }` |

- Palette: soot, brass, verdigris, bone, rust, amber, shade.
- Scenes: `sheet`: `["--sheet", "animation:engine_run,sprite:engine_silent", "--loop", "2..41/3"]`; `running`: `["--after", "start_run", "--at", "416,360", "--zoom", "2", "--no-ui", "--frame", "120"]`; `silent`: `["--after", "start_run", IDLE, "--after", "spoil={\"to\":0}", "--at", "416,360", "--zoom", "2", "--no-ui", "--frame", "120"]`, the same dawn with the tallow gone; `night`: `["--after", "start_run", IDLE, NIGHT, "--at", "416,360", "--zoom", "2", SHOT]`.
- Checks: `{ "lit": { LAMP, "clip": 0.05, "dark": 0.6 } }`.
- Script, `tools/families/engine/silent.json`: `{ "version": 1, "frames": 125, "resolution": [1280, 720], "steps": [{ "frame": 2, "action": "start_run" }, { "frame": 8, "action": "spoil", "args": { "to": 0 } }, { "frame": 120, "assert": { "probe": "parish", "path": "/engine/silent", "op": "==", "value": true } }] }`: the `silent` scene's state at the frame it shoots.
- Notes: "The chapel's engine, the machine the parish lives by: it burns tallow rendered from the dead, sings the Choir's hymn and keeps the prayer-lamps lit. It stands on about 40 x 40 px of ground, its ground point the middle of its footprint, and rises 100 px, well over a person. It reads as made of people before it reads as a machine: a plinth of soot-black stone; on it an iron housing ribbed like a chest, its ribs brass bands, with a firebox door low on its right face, where the stokers feed it; over the housing a rank of five brass choir pipes of uneven height, the middle one tallest, each mouth shaped as parted lips; and on its left face, toward the rows where the parish prays, the death mask of its first donor: a bone cast of one adult face, eyes closed and lips parted, in a brass collar on an iron plate, its shadow cast under it and a tallow drip run down from the chin. Soot streaks down from the pipes' mouths, rust along the housing's seams and rivets, verdigris under the pipes' joints. `engine_run`, 4 frames of 160 ms, loops: firelight shows in the firebox's seams and behind the mask, between its lips and round its collar, flickering through amber's upper three steps from frame to frame; the pipes' lips breathe a thin pale vapour that rises and thins, a ragged wisp and never a smudge; the ribs flex a pixel on the beat. `engine_silent`, one still, is the same machine stopped: the same drawing with no amber anywhere, the firebox black, the mask's lips dark, no vapour, a cold pool of spilt tallow at its foot. The two tell apart at 1x by the firelight and the vapour alone, since that swap is all the game shows when the engine stops. Its glow is amber's upper three steps and nothing else, which the sheet's emissive mask names."

**`lamp`**, one sprite: `lamp` at `sprites/lamp.png`, `anchor` `[16, 66]`, `expect` `{ "size": [32, 72] }`.

- Palette: soot, brass, verdigris, bone, gaze, shade.
- Scenes: `sheet`: `["--sheet", "sprite:lamp"]`; `day`: `["--after", "start_run", IDLE, "--at", "528,420", "--zoom", "2", DAY]`; `lit`: `["--after", "start_run", IDLE, NIGHT, "--at", "528,420", "--zoom", "2", SHOT]`; `dark`: `["--after", "start_run", IDLE, NIGHT, "--after", "spoil={\"to\":0}", "--at", "528,420", "--zoom", "2", SHOT]`, the same hour with the tallow gone, the engine silent and no lamp lit.
- Checks: `{ "lit": { "ambient": [0.14, 0.16, 0.28], "light": { "color": [0.72, 0.86, 1.0], "intensity": 1.6, "radius": 160, "at": [0, 30] }, "clip": 0.3, "dark": 0.6 } }`, which overstates the light on the lens (A16): the scenes judge it.
- Script, `tools/families/lamp/states.json`: `{ "version": 1, "frames": 115, "resolution": [1280, 720], "steps": [{ "frame": 2, "action": "start_run" }, { "frame": 8, "action": "sim_skip", "args": { "until": 75600000 } }, { "frame": 60, "assert": { "probe": "sim_time", "path": "/hour", "op": "~=", "value": 21.0, "tolerance": 0.2 } }, { "frame": 60, "assert": { "probe": "parish", "path": "/engine/silent", "op": "==", "value": false } }, { "frame": 60, "assert": { "probe": "parish", "path": "/lamps_lit", "op": ">", "value": 0 } }, { "frame": 61, "action": "spoil", "args": { "to": 0 } }, { "frame": 112, "assert": { "probe": "parish", "path": "/engine/silent", "op": "==", "value": true } }, { "frame": 112, "assert": { "probe": "parish", "path": "/lamps_lit", "op": "==", "value": 0 } }] }`: the `lit` scene's state and the `dark` scene's, read where each shoots.
- Notes: "A prayer-lamp, one of the six that stand in the town: the Choir's gaze held in a lens, which the engine keeps lit and which holds the blight off the ground round it. An iron post on a stepped stone foot, 60 px from the ground to its finial, half as tall again as a person; at its head a brass cage, four ribs bent to a point like fingers closed round a globe, holding a lens of thick glass in gaze's steps; under the cage a drip pan, and on the post a reliquary knuckle, a brass band round a bone the size of a fist. Verdigris under the cage's joints, soot over the lens, a tallow drip down the post. Its ground point is the middle of its foot. The lens does not glow in the art. The game sets the lamp's own blue-white light on the ground at its foot, and under the view a light reaches half as far up the screen as across it: a burning lamp's lens, 50 px up, shows at about half its painted colour, tinted blue-white, where the night round it and a dark lamp's lens show at a seventh to a quarter. So the one sprite reads lit by contrast with the night, dark with the engine silent, and as pale glass by day. A lens that stands in a neighbour's light as well takes more than its painted colour: the `lit` scene shows the chapel's lamp and, down and right of it, the northern square's, which the chapel's lights too. Paint the lens for both, its face in gaze's third and fourth steps, its shaded edge the second and the fifth a glint a pixel or two wide, so it reads lit alone and keeps its drawing under two lamps; keep the stone foot and the post's lowest 10 px in soot's first four steps, since they stand where the light is strongest. Judge both lamps in `lit`, and `dark` and `day`, before the first round."

### 2.5 The game shows the art through data

- **IDs in use keep their names:** `town_ground`, `town_wall` and `lamp` change their pictures, sizes and anchors and nothing that names them. `town_blight` stays the stand-in's violet diamond, which now lies on darker ground (Q6).
- **The Sexton** (`assets/prefabs/sexton.json`, Step 3): `"sprite": { "asset_id": "sexton_idle_s_0" }`, and after its `facing` line a `character_animator` whose `idle` is `{ "eight": { "e": "sexton_idle_e", … "ne": "sexton_idle_ne" } }` and whose `move` is the same over `sexton_walk_<facing>`. His body, hurtbox and reach are the prefab's numbers and stay.
- **The engine** (`assets/prefabs/engine.json`, Step 4): `"sprite": { "asset_id": "engine_run_0" }`, and after `depth_sort` `"character_animator": { "idle": "engine_run", "rules": [{ "when": { "all": ["engine.silent"] }, "clip": "engine_silent" }] }`, so the band that stops the hymn stops the fire (A6).
- **The lamp** (`assets/prefabs/lamp.json`, Step 5): its `light`'s `color` from `[1.0, 0.78, 0.5]` to `[0.72, 0.86, 1.0]` (Q1). It carries no emissive mask (A6).
- **The stand-ins let go** (A1): the step that lands a family takes its IDs' lines out of `skeleton.json` or `town.json` and out of `placeholders.py`'s `FAMILIES`, with the drawing functions nothing calls any more and the notes' and docstring's words for them; the build removes `sexton.png` and `engine.png`.

### 2.6 The review

- **Checks before eyes.** A family's step ends with its own `asset review` exiting 0. A `lit` threshold of §2.4 is a first guess, set before any art: the session may move one once a family, with the page's lit frame linked and its reason in the evidence row, and may not turn `lit`, `palette`, `expect` or `loops` off. Before any round the session opens each in-game still itself: a check reads a frame alone, and the stills are the art under the game's light, beside its neighbours.
- **Every shot from the tree as it stands.** A scene's shot is kept while its own family's files and folder stand (A17), and most of these scenes show all four families and a prefab's line. Each family's folder holds `round.txt`, one line, the number of the page its scenes were last shot for, written at `0` by the family's step. Before each review whose page goes to the look or the owner the session writes the next number into all four, which takes every scene again, and the review's four lines then read `0 kept`. A review for the session's own eyes may keep its shots.
- **The look.** A fresh subagent given only the round's folder answers its `look.md`; `CLI asset review terrain sexton engine lamp --look <answer.json>` records it. The session fixes what it finds and reviews again, or names in the hand-off the miss it leaves and why.
- **The owner's round.** The session ends its turn with links: the page's `index.html`, each family's `sheet` still first, then the stills and the `clips` loop, and what to judge: whether the town reads as soot, brass and bone at a glance; whether the Sexton reads as a man with a saw and is the lightest, warmest thing on the ground; whether the engine reads as made of people before a machine, and running from silent at 1x; the lamp lit, dark and by day, and the blue-white of Q1; the night as pools of light. Notes come back as the owner's words, recorded with `--notes` on the round they were taken on.
- **Acceptance** is the owner's, quoted. A note on a piece is a round. A rejection of the direction itself repeats from §2.3 with the owner's words; a second stops the asset steps (the roadmap's §6).
- **A later session's round**, when this one's context has grown: `Use the tungsten-plan skill. Read docs/plans/sexton/look.md and run its Step 6 from the owner's notes on round <n>: <notes>.`

## 3. Steps

`CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`; a `render` or a review's scenes need a GPU and a display and run locally. `TESTS` is `cargo test --locked -p example-04-sexton` → exit 0, the game suite's line `86 passed; 0 failed`. `TOOLS` is `python3 -B -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → `OK`. `OWNS <family> <n>` is `python3 -I -c "import json,sys;o=json.load(open('examples/04_sexton/tools/outputs.json'))[sys.argv[1]];assert not o['placeholders'] and len(o['entries'])==int(sys.argv[2]),o" <family> <n>` → exit 0: the family owns `n` entries and no placeholder. `CONTRACT <family>` is `python3 -I examples/04_sexton/tools/contract.py <family>` → exit 0: the family file holds §2.4's entries, sizes, frames, counts, anchors, clips and scene names and no entry beside them, its palette is its ramps of the direction's, each sprite and sheet has a normal map, no check §2.6 keeps is off, and each built clip plays its own sheet's frames in order. `LANDED` is `terrain sexton engine lamp`, less a family whose step was skipped. Steps 1–5 are code steps for the skill's `/code-review medium`, on their Python and their prefab's data. Each of Steps 2–5 writes its family's `round.txt` at `0` and the script §2.4 gives its family, and also holds `CONTRACT <family>`, `CLI asset build --check` → exit 0, `just repo-check` → exit 0 and `git diff --quiet f9a366aa -- examples/04_sexton/src examples/04_sexton/tests examples/04_sexton/scripts examples/04_sexton/assets/data examples/04_sexton/assets/rooms examples/04_sexton/assets/tilesets` → exit 0.

`tools/contract.py`, landed by Step 1 as written here:

```python
import json, re, sys
name = sys.argv[1]
game = sys.argv[2] if len(sys.argv) > 2 else 'examples/04_sexton'
family = json.load(open(f'{game}/tools/families/{name}.json'))
assets = family['assets']
got = {f'{section}.{key}': [e.get('frame'), e.get('count'), e.get('anchor'), e.get('filter'), e.get('emissive_mask'), e['expect']]
       for section, items in assets.items() for key, e in items.items()}
def sheet(frame, count, anchor, glow=None):
    return [frame, count, anchor, 'nearest', glow, {'size': frame, 'count': count, 'anchor': True}]
def sprite(size, anchor=None):
    return [None, None, anchor, 'nearest', None, {'size': size}]
def clip(**expect):
    return [None, None, None, None, None, expect]
want, scenes, ramps, plays = {}, set(), [], {}
if name == 'terrain':
    scenes = {'sheet', 'square', 'north_wall', 'south_wall', 'night'}
    ramps = ['Soot', 'Brass', 'Verdigris', 'Bone', 'Rust']
    want = {f'sprites.town_ground{v}': sprite([64, 32]) for v in ['', '_b', '_c', '_d']}
    want.update({f'sprites.town_wall{v}': sprite([64, 96]) for v in ['', '_b', '_c']})
if name == 'sexton':
    scenes = {'clips', 'day', 'lamplight'}
    ramps = ['Soot', 'Brass', 'Bone', 'Flesh', 'Rust', 'Shade']
    for f in ['e', 'se', 's', 'sw', 'w', 'nw', 'n', 'ne']:
        want[f'sheets.sexton_idle_{f}'] = sheet([64, 64], 4, [32, 50])
        want[f'sheets.sexton_walk_{f}'] = sheet([64, 64], 6, [32, 50])
        want[f'sheets.sexton_strike_{f}'] = sheet([112, 80], 5, [56, 68])
        want[f'animations.sexton_idle_{f}'] = clip(frames=4, duration=240, looping=True)
        want[f'animations.sexton_walk_{f}'] = clip(frames=6, duration=90, looping=True)
        want[f'animations.sexton_strike_{f}'] = clip(frames=5, durations=[60, 50, 50, 80, 110], looping=False)
        for c, n in [('idle', 4), ('walk', 6), ('strike', 5)]:
            plays[f'sexton_{c}_{f}'] = [f'sexton_{c}_{f}_{i}' for i in range(n)]
if name == 'engine':
    scenes = {'sheet', 'running', 'silent', 'night'}
    ramps = ['Soot', 'Brass', 'Verdigris', 'Bone', 'Rust', 'Amber', 'Shade']
    want = {'sheets.engine_run': sheet([96, 128], 4, [48, 104], {'colors': ['#e0861a', '#ffb84a', '#ffe2a0']}),
            'sprites.engine_silent': sprite([96, 128], [48, 104]),
            'animations.engine_run': clip(frames=4, duration=160, looping=True),
            'animations.engine_silent': clip(frames=1, looping=True)}
    plays = {'engine_run': [f'engine_run_{i}' for i in range(4)], 'engine_silent': ['engine_silent']}
if name == 'lamp':
    scenes = {'sheet', 'day', 'lit', 'dark'}
    ramps = ['Soot', 'Brass', 'Verdigris', 'Bone', 'Gaze', 'Shade']
    want = {'sprites.lamp': sprite([32, 72], [16, 66])}
wrong = {k: [got.get(k), want.get(k)] for k in sorted(set(got) | set(want)) if got.get(k) != want.get(k)}
missing = scenes - {scene['name'] for scene in family['scenes']}
assert want and not wrong and not missing, [wrong, sorted(missing)]
direction = open(f'{game}/tools/direction.md', encoding='utf-8').read()
ramp = {m[1]: re.findall(r'#[0-9a-f]{6,8}', m[2]) for m in re.finditer(r'^  - \*\*(\w+)\*\* ((?:`#[0-9a-f]+` ?)+):', direction, re.M)}
colours = {colour for r in ramps for colour in ramp.get(r, [])}
assert all(ramp.get(r) for r in ramps) and set(family.get('palette', [])) == colours, 'palette'
unlit = [k for s in ('sprites', 'sheets') for k, e in assets.get(s, {}).items() if not e.get('normal_map')]
checks = family.get('checks', {})
off = [c for c in ('expect', 'palette', 'loops', 'lit') if checks.get(c) is False]
lit = checks.get('lit')
assert not unlit and not off and isinstance(lit, dict) and 'ambient' in lit and 'light' in lit, [unlit, off, lit]
played = {k: [frame['sprite'] for frame in json.load(open(f"{game}/assets/{e['path']}"))['frames']]
          for k, e in assets.get('animations', {}).items()}
assert played == plays, {k: played.get(k) for k in sorted(set(played) | set(plays)) if played.get(k) != plays.get(k)}
```

### Step 1: The direction and its ramps

- **Files:** `tools/direction.md`, `tools/house.py`, `tools/test_house.py`, `tools/contract.py`, `tools/README.md`; this plan (`status: in progress`).
- **Change:** §2.3's file as written. `house.py` with the ramps by name, the shade and the Choir's sign; `test_house.py` with the two tests of §2.2, the second passing over the family files that exist; `contract.py` as §3 gives it. The tools' README gains `house.py`, its test, `contract.py` and the direction's place in a review.
- **Done-when:** `rg -c '^- \*\*(Palette|Light|Outline|Proportions|Scale|Materials|The parish.s sign|Never):\*\*' examples/04_sexton/tools/direction.md` → `8`; `rg -q 'Fill in each line' examples/04_sexton/tools/direction.md; test $? -eq 1`; `TOOLS`, its count above today's 39 and `test_house`'s two among them; `rg -c -F 'sheet([112, 80], 5, [56, 68])' examples/04_sexton/tools/contract.py` → `1`; `just sexton-check` → exit 0; `just repo-check` → exit 0; `just ctx` → exit 0.
- **Commit:** `feat(sexton): the look's direction and its ramps`
- **Moves:** none.

### Step 2: The town's ground and wall

- **Files:** `tools/families/terrain.json`, `tools/terrain.py`, `tools/families/skeleton.json`, `tools/placeholders.py`, `assets/sprites/town_{ground,wall}*.png`, and the shared files of the header.
- **Change:** §2.4's `terrain` with its builder; `town_ground` and `town_wall` out of the stand-ins (§2.5); the seven tiles drawn to the notes, each with its baked normal map; the READMEs' lines.
- **Done-when:** `OWNS terrain 7`; `rg -q "'town_ground':|'town_wall':" examples/04_sexton/tools/placeholders.py; test $? -eq 1`; `CLI asset review terrain` → exit 0, its five scenes shot and its page's path quoted; `TESTS`; `TOOLS`; the session's read of `square`, `north_wall`, `south_wall` and `night` in the evidence row: the ground joins with no lit line at a cell's edge, the wall runs join and the front wall fades before him.
- **Commit:** `feat(sexton): the town's ground and wall drawn`
- **Moves:** the manifest's `town_wall` from 64 × 64 to 64 × 96; `skeleton`'s entries from 7 to 5.

### Step 3: The Sexton's body

- **Files:** `tools/families/sexton.json`, `tools/families/sexton/stride.json`, `tools/sexton.py`, `tools/families/skeleton.json`, `tools/placeholders.py`, `assets/sprites/sexton/**`, `assets/animations/sexton/**`, `assets/sprites/sexton.png` (deleted), `assets/prefabs/sexton.json`, and the shared files.
- **Change:** §2.4's `sexton` with its builder: one traced model, eight facings, three clips, each sheet's normal map baked and each clip's file written; `sexton` out of the stand-ins; §2.5's prefab lines.
- **Done-when:** `OWNS sexton 48`; `rg -q "'sexton':" examples/04_sexton/tools/placeholders.py; test $? -eq 1`; `rg --count-matches '"sexton_(idle|walk)_(e|se|s|sw|w|nw|n|ne)"' examples/04_sexton/assets/prefabs/sexton.json` → `16` (the two `eight` sets, eight names each); `CLI asset review sexton` → exit 0, its three scenes shot and its page's path quoted; `TESTS`; `TOOLS`; `CLI run --script scripts/walk.json` → exit 0; `CLI run --script tools/families/sexton/stride.json` → exit 0 (`60 captures, 2 asserts: passed`), its frames in `examples/04_sexton/target/tungsten/stride/` linked; the session's read of `clips`, `day`, `lamplight` and the stride's two legs in the evidence row: each facing shows the side it names; toward the viewer and across the screen the planted foot comes down at each frame's change within 2 px of where it stood, at a whole body's pace alone (A17), and no frame's edge cuts a foot; and he is lighter than the ground by day and under the lamp.
- **Commit:** `feat(sexton): the sexton's body in eight facings`
- **Moves:** the manifest gains `sheets` and `animations`; `skeleton`'s entries from 5 to 4; the Sexton's sprite from 32 × 48 to 64 × 64 frames.

### Step 4: The chapel's engine

- **Files:** `tools/families/engine.json`, `tools/families/engine/silent.json`, `tools/engine.py`, `tools/families/town.json`, `tools/placeholders.py`, `assets/sprites/engine_{run,silent}*.png`, `assets/animations/engine_{run,silent}.json`, `assets/sprites/engine.png` (deleted), `assets/prefabs/engine.json`, and the shared files.
- **Change:** §2.4's `engine` with its builder: the running loop and the silent still from one drawing; `engine` out of the stand-ins; §2.5's prefab lines.
- **Done-when:** `OWNS engine 4`; `rg -q "'engine':" examples/04_sexton/tools/placeholders.py; test $? -eq 1`; `rg --count-matches 'engine_silent' examples/04_sexton/assets/prefabs/engine.json` → `1`; `CLI asset review engine` → exit 0, its four scenes shot and its page's path quoted; `CLI run --script tools/families/engine/silent.json` → exit 0 (`1 assert: passed`); `TESTS`; `TOOLS`; the session's read of `running` against `silent` in the evidence row: the firelight and the vapour are in the first and gone from the second, which shows `engine_silent`.
- **Commit:** `feat(sexton): the chapel's engine and its death mask`
- **Moves:** `town`'s entries from 4 to 3; the engine's sprite from 48 × 64 to 96 × 128.

### Step 5: The prayer-lamp

- **Files:** `tools/families/lamp.json`, `tools/families/lamp/states.json`, `tools/lamp.py`, `tools/families/town.json`, `tools/placeholders.py`, `assets/sprites/lamp*.png`, `assets/prefabs/lamp.json`, and the shared files.
- **Change:** §2.4's `lamp` with its builder; `lamp` out of the stand-ins; the light's colour (§2.5).
- **Done-when:** `OWNS lamp 1`; `rg -q "'lamp':" examples/04_sexton/tools/placeholders.py; test $? -eq 1`; `rg -c -F '[0.72, 0.86, 1.0]' examples/04_sexton/assets/prefabs/lamp.json` → `1`; `CLI asset review lamp` → exit 0, its four scenes shot and its page's path quoted; `TESTS`; `TOOLS`; `CLI run --script scripts/day.json` → exit 0; `CLI run --script tools/families/lamp/states.json` → exit 0 (`5 asserts: passed`); the session's read of `lit`, `dark` and `day` in the evidence row: in `lit` each of the two lamps' lenses is the lightest part of its lamp, lighter than in `dark`, and keeps its drawing, the northern square's under two lamps; in `dark` no lamp lights the ground; and by `day` the lens is pale glass. A lens that does not read lit by that contrast does not fail the step: Q5.
- **Commit:** `feat(sexton): the prayer-lamp and its blue-white light`
- **Moves:** `town`'s entries from 3 to 2; the lamp's sprite from 16 × 32 to 32 × 72; the lamps' light from amber to blue-white.

### Step 6: The review, the owner's rounds and the lock

- **Files:** what a round's notes move among Steps 1–5's files; `tools/families/<family>/**`; `tools/locks.json`.
- **Change:** §2.6 in order: the landed families' review on one page, the look, the fixes, the owner's rounds until acceptance, then the lock. A round's fixes are a commit of their own, `fix(sexton): the look's round <n>`, each holding Steps 2–5's checks for the families it touched.
- **Done-when:** `CLI asset review LANDED` → exit 0 after §2.6's `round.txt` step, each family's line reading `0 kept`, the round's folder and `index.html` linked; `CLI asset review LANDED --look <answer.json>` → exit 0, its misses fixed or named; the owner's acceptance quoted with its date and round; `CONTRACT` → exit 0 for each of `LANDED`; `CLI asset lock LANDED` → exit 0; `python3 -I -c "import json,sys;l=json.load(open('examples/04_sexton/tools/locks.json'));assert all(f in l for f in sys.argv[1:]),sorted(l)" LANDED` → exit 0; `CLI asset build --check` → exit 0; `TESTS`; `TOOLS`.
- **Commit:** `feat(sexton): lock the first art families`
- **Moves:** the families' files by each round; `tools/locks.json`.

### Step 7: Close

- **Files:** this plan (deleted), `docs/plans/sexton/roadmap.md` (Step 7's line, its evidence row, the forced-change log, the follow-ups), `ROADMAP.md`, `docs/known-issues.md`.
- **Change:** the checks and the demo; the follow-ups below to the roadmap's list; a tool gap the session worked around as a forced-change row and a Later line; the roadmap's Step 7 `Plan:` line to `look`, landed, with its date; the plan deleted; the Now line on Step 8.
- **Done-when:** `just check` → exit 0, run alone; `just repo-check`, `just ctx`, `just script-test` and `just sexton-check` → exit 0; `just smoke` → exit 0 with `example-04-sexton ... OK`; `CLI run --script scripts/day.json` → exit 0 (`12 asserts: passed`) and `scripts/walk.json` → exit 0 (`4 asserts: passed`); `git diff --quiet f9a366aa -- crates templates tools api Cargo.lock examples/01_platformer examples/02_bench examples/03_fixtures examples/04_sexton/src examples/04_sexton/tests examples/04_sexton/scripts` → exit 0; `rg -q 'plans/sexton/look' ROADMAP.md README.md AGENTS.md docs examples scripts .claude; test $? -eq 1`; the review's last round, its contact sheets and its folder linked in the roadmap's row.
- **If a family was skipped:** the plan does not close. Step 7 runs its checks, keeps the plan with `status: draft` and the skipped step and its reason at the head of the evidence log, leaves the roadmap's Step 7 line open, has `ROADMAP.md`'s Now line name the families locked and the step that remains, and ends with this plan's run prompt for that step.
- **Ends with:** the commits, the evidence, what the owner should try (`cd examples/04_sexton && cargo run`: a day, a dusk, a night, the engine starved) and Step 8's plan prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | The prayer-lamps' light: the grey box's amber, or the concept's blue-white for the gaze | Blue-white, (0.72, 0.86, 1.0): amber is tallow flame's alone, so the two lights mean two things. One line of data undoes it at the owner's word |
| Q2 | The Choir's sign, which the concept does not give | Three upright bars, the middle tallest, under a half ring: a working sign, as every name is a working name, one function in `house.py` |
| Q3 | Eight drawn facings, or five mirrored as the build sheet's SX54 starts from | Eight: the trace turns one model, so the saw keeps its hand and the baked light its side; the animator's explicit form takes them (A7) |
| Q4 | Variants the game cannot place yet (A4) | Drawn and shown on the sheet, so the owner judges the ground as a family; placed by Step 15 with the blight's test and effect |
| Q5 | The lamp's lens, if the half of its colour its own light leaves it (A16) does not read as lit | The family lands on its `day` and `dark` reads, the miss is named to the owner in Step 6's round, and a lit still swapped from Rust, or a light the engine raises to the lens, is Step 15's follow-up; never an emissive lens, which would glow on a dark lamp |
| Q6 | `town_blight`, a stand-in's violet on ground that is now darker than it | Left to Step 18; if the owner's round says the blight no longer reads, its two colours in `placeholders.py` move in that round |
| Q7 | The first `lit` thresholds, `stand` on the idle sheets, whose ground point is no lowest row (A12), and the direction's level of 180 for a face under a lamp | §2.6: a threshold moved at most once a family, with its reason; `stand` dropped with its reason if the shade or a toe trips it; the level moved in `direction.md` with the art that follows from it, if the lit scenes show it wrong |
| Q8 | Whether the strike is drawn to the saw's real reach | Yes: its arc's outer edge on the cone's 34 px of ground, which sets the frame at 112 × 80 (A18); Step 10 moves the reach and the art together. Its direction is the nearest of the eight to an aim of any angle, up to 22.5° of the screen's angle off it, which a cut of 100° covers |
| Q9 | The body's frame and the stride's poses, set after the critique's second round and read by no third | 64 × 64 anchored at (32, 50) and §2.4's three planted poses a foot; the builder's border check and the stride's two legs test them, and a frame that cannot hold the stride stops the family for the owner (§6) |

## 5. Invariants

- **May move:** the game's manifest, `tools/outputs.json`, its sprites and its two READMEs, by the steps that name them; `tools/locks.json` (new, Step 6); three prefabs by §2.5's lines alone; the roadmap's logs and `ROADMAP.md`'s Now line (Step 7).
- **Must not move:** `examples/04_sexton/{src,tests,scripts}/**` and `assets/{data,rooms,tilesets,ui}/**`; the tile IDs `town_ground` and `town_blight`; the game suite's 86 tests, each passing; the stand-ins this plan does not name; every crate, the template, the CLI, `api/`, the other examples and their pixels; the two fixed content lines and the original-IP list.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and continue with the families that do not depend on it; Step 6 then reviews and locks the families that landed, and Step 7 leaves the plan open for the rest.
- A prefab's wiring fails `TESTS` or needs a file outside the step's list: the step is skipped whole by the condition above, the stand-in's lines and file restored with the prefab (A5). A family lands with the wiring that shows it or not at all, since every check of its step reads the wired game; the trial passed the 86 tests on this wiring (A14), so a failure is news for the owner.
- A family cannot be drawn inside its contract (§2.1): stop that family with the reason; a changed size, anchor, count or timing is the owner's to allow.
- A piece would cross a fixed content line or the original-IP list: it is not drawn.
- The owner rejects the direction twice: the asset steps stop for a direction conversation (the roadmap's §6); the code steps carry on.
- A fix would need the template's toolkit or the CLI: worked around in the game's `tools/`, logged, and left as a Later line.

## 7. Critique

Two rounds, gpt-6.3-astra through the Codex CLI, 2026-12-20, read at `f9a366aa` with this plan in the tree. Round 1: nine findings, nine accepted. `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 4000), 315.1 s, tokens in 2742472 (cached 2642837), out 10253 (reasoning 1919), commands 25, output 215.1 KB (largest 40.7 KB), usage 5h 0% → 33%, week 0% → 5%`. Round 2, since round 1 changed done-when checks, on the plan less this section and the log with round 1's changes as its focus: seven findings, seven accepted, rows 2.1 to 2.7; no third round, so what it would have read is Q9. `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 4000), 374.1 s, tokens in 2483584 (cached 2384736), out 11093 (reasoning 3414), commands 28, output 239.9 KB (largest 43.8 KB), usage 5h 33% → 51%, week 5% → 8%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | High: the lamp's `dark` scene spoils the tallow at dawn and shoots 15 hours on, by when the stokers have refilled the engine, so its lamp is lit | `src/features/spiral/mod.rs:349-358` (one delta); a scratch script and two renders on the stand-ins (A14) | Accepted | `NIGHT` is a skip to 21:00 and `dark` spoils after it; `lamp/states.json` reads `/engine/silent` and `/lamps_lit` where each scene shoots, in Step 5's done-when; every night scene takes the skip; A13 |
| 2 | High: a prefab restored after a failed wiring names a sprite its family deleted, which the load refuses | `crates/tungsten-core/src/assets/prefab.rs:201-203`; §2.5 | Accepted | §6 fell back to the `sprite` line alone on the art's first still, then to the whole step skipped, which row 2.2 cut to the whole step skipped; A5 |
| 3 | High: the strike's 96 px frame cannot hold a reach of 34 px of ground, 48 px on the screen, and its rim | `crates/tungsten-kit/src/overlap/cone.rs:28-30`, `crates/tungsten-core/src/camera.rs:1458-1466`: 34 × √2 = 48.08 | Accepted | The frame is 112 × 80 anchored at (56, 68) in §2.4's table, the direction's Scale line, the notes and `contract.py`; the builder refuses an opaque border pixel; Q8, A18 |
| 4 | Medium: no evidence named shows a walk without sliding, and the clip's pace fails for a wounded leg | `docs/getting-started.md:153`, `scripts/walk.json`, `tests/game/harm.rs:109-110`, `crates/tungsten-kit/src/present/character.rs:1684-1686`; a scratch run (A14) | Accepted | `sexton/stride.json` in Step 3's done-when and read, the claim held to a whole body's pace; Step 9's follow-up; A17 |
| 5 | Medium: a later round keeps a scene's shot when another family's art in it or a prefab's line changed | `tools/cli/src/review.rs:724-740`, `tools/cli/src/review.rs:829-888` | Accepted | §2.6's `round.txt` in each family's folder, written before each page for the look or the owner; Step 6 reads `0 kept`; A17 |
| 6 | Medium: a lamp's own light cannot whiten a lens 50 px over its foot, and the `lit` check lights by screen distance | `assets/shaders/lit_sprite.wgsl:303-307`, `DECISIONS.md:5415`, `tools/cli/src/checks/light.rs:209-210` | Accepted | The lamp's notes paint the lens light and judge it by contrast; Step 5's read restated, a miss Q5's and no failure of the step; the direction's Light line; A16 |
| 7 | Medium: a tag rule would play the strike by his movement's facing, not the saw's aim | `assets/data/abilities/saw.json:2`, `assets/prefabs/sexton.json:16`, `assets/prefabs/sexton.json:21`, `crates/tungsten-kit/src/present/character.rs:606-618` | Accepted | The follow-up gives Step 10 the aim at the use, held through the clip; the non-goal; A18 |
| 8 | Medium: `expect`'s `anchor: true` holds no anchor's coordinates, which the plan treats as contract | `crates/tungsten/src/asset_loader/check.rs:653-657` | Accepted | `tools/contract.py` (§3), `CONTRACT` in Steps 2–5 and before the lock; A17 |
| 9 | Low: A4 overstates the blight's hold on the wall's variants | `tests/game/blight.rs:36-41`, `src/features/blight/mod.rs:102-118` | Accepted | A4, the non-goal, the digest and Step 15's follow-up pin the ground alone; the wall's wait on the room and the tileset |
| 2.1 | High: the walk's stride does not fit its frame: 120 px a second over six frames of 90 ms is 32 px of ground a step, which puts a leading sole under a 64 px frame anchored at y 60 for a walk toward the viewer, the facing an eastward capture misses | `crates/tungsten-core/src/camera.rs:1458-1466`; A9's sums | Accepted | The body's frame is 64 × 64 anchored at (32, 50) in the direction's Scale line, §2.4's table and `contract.py`; the notes give the stride's three planted poses a foot; the builder's border check covers every clip; `stride.json` walks toward the viewer and across the screen, in Step 3's read; Q9, A9 |
| 2.2 | Medium: the prefab fallbacks of §6 cannot pass their steps' own checks | Steps 3 to 5's done-when against §6 | Accepted | The fallbacks are gone: a wiring that fails skips its step whole |
| 2.3 | Medium: a skipped family makes Step 6's commands fail, and the plan's end assumes all four | `tools/cli/src/review.rs:195-205` | Accepted | `LANDED` in Step 6's commands; Step 7's path for a skipped family keeps the plan open; the header's done-when |
| 2.4 | Medium: the contract passes a clip that plays the wrong sprites | The trial's placeholder clips: `engine_silent` plays `engine_run_0` and `sexton_strike_s` an idle frame | Accepted | `contract.py` reads each built clip's sprites in order; A17 |
| 2.5 | Medium: an aim held through the strike still leaves the arc up to a sector from the cone, the aim being of any angle and the clips eight | `crates/tungsten-kit/src/present/character.rs:606-618` | Accepted | The notes promise the reach alone; Q8 and Step 10's follow-up name the 22.5° |
| 2.6 | Medium: a neighbouring lamp's light can burn out a lens painted in gaze's upper steps | `assets/rooms/town.json:70-73`, `assets/shaders/lit_sprite.wgsl:303-307`: 64 px apart on each of the screen's axes | Accepted | The lamp's notes paint the lens in gaze's third and fourth steps and judge both lamps in `lit`; Step 5's read; the direction's Light line; A16 |
| 2.7 | Medium: a family that leaves out its palette or a normal map loses that check with no miss | `tools/cli/src/checks.rs:145-152`, `tools/cli/src/checks/light.rs:144-149` | Accepted | `contract.py` holds each family's palette to its ramps of the direction's, a normal map on every sprite and sheet, and `expect`, `palette`, `loops` and `lit` on; A17 |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |

## Follow-ups

- Step 10 plays `sexton_strike_<facing>`, the first user of a 112 × 80 frame beside the body's 64 × 64. The saw is aimed by the cursor and his facing follows his movement (A18), so that step takes the strike's facing from the aim at the use and holds it through the clip; a rule on a tag alone would cut the way he walks. The arc is then the nearest of eight to an aim of any angle (Q8): that step accepts the 22.5° or snaps the saw's aim to the eight.
- Step 15 places the ground's and the wall's variants when it lays the town out: the blight's `picture` and its `on_end` learn the ground's first (A4).
- Step 9 has the walk's playback follow his speed: the clip is drawn for 120 px a second, and a wounded leg slows him under it (A17).
- The review's `lit` check lights a frame by plain screen distance, not the view's doubled height (A16), its `expect` holds no anchor's point or clip's sprites and a scene's shot does not read a prefab or another family in it (A17): forced-change rows and one Later line at the close.
- Step 13 draws the people to the direction's 42 px; until then the stand-in person is 48 px of flat colour beside the Sexton. Its own clips for him go in a family of their own that uses `sexton`, since a locked family's files do not change without the owner's unlock.
- Step 18 draws `town_blight` and discord's ramp, the site's tiles, cut walls for the storey-high wall, and the cot, board and bench.
