# 01 refreshed on Phase 8's systems (8.4) — in progress

- **status:** in progress
- **goal:** Redo 8.4. This refreshes example 01 on Phase 8's systems without rewriting it.
  - Its enemies see by the kit's perception and walk by the kit's walker.
  - The iron mine's goblins fight as a pack, with minds, cover and a flank.
  - A struck enemy takes hit-stop, and the tomes use the kit's interact.
  - A few additions show Phase 8 as data: a satchel with drag and drop; a lamplighter with a few lines, one choice and a fetch quest into a cellar room that the areas driver streams in; a short intro cutscene; two hand-made Aseprite sprites.
  - Each art need goes through §6 in an asset session at max. That session retakes §5.14's transcript baseline (`D-334`, `D-340`).
  - 01's gameplay Rust ends below 19,094 lines.
- **non-goals:**
  - A platform path graph or jump links (Later, `D-322`).
  - Streaming by position, rooms side by side, or the main map cut into rooms (Later).
  - A navigator for flyers. Minds on any kind but the goblin.
  - A new kit component, kind or cue-event name: the template's AGENTS.md has 3 B free and must name each one.
  - New goblin clips, sounds or music. A journal action. The 1,186 drawn maps (Later).
  - 8.5's known-issue fixes (the cutscene skip's Escape) and 8.6's tasks.
  - A perf sitting or any speed claim. Any change to the template.
- **files to touch:** by step, nothing outside these lists except a forced pin, which joins its step with its reason (§6). Paths starting `e01/` are under `examples/01_platformer/`. "Built outputs" means the files and manifest entries that `asset build` writes for the families named.
  - Step 1: this plan, `crates/tungsten-kit/src/nav/walker.rs`, `crates/tungsten-kit/src/tests/walker.rs`, `crates/tungsten/src/tests/kit_recipes/platformer.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `api/{tungsten-kit,tungsten-kit-components,tungsten}.txt`
  - Step 2: `crates/tungsten-kit/src/ai/{mind,behaviour,cover}.rs`, `crates/tungsten-kit/src/tests/{minds,behaviours,cover}.rs`, `crates/tungsten/src/tests/kit_recipes/platformer.rs`, `crates/tungsten/tests/fixtures/kit/platformer/` (manifest, and the pack's prefabs and data, new), `crates/tungsten/tests/fixtures/kit/digests.txt`, `docs/known-issues.md`, `api/{tungsten-kit,tungsten-kit-components,tungsten}.txt`
  - Step 3: `crates/tungsten/src/areas.rs`, `crates/tungsten/src/tests/areas.rs`, `crates/tungsten/src/tests/kit_recipes/top_down.rs`, `examples/02_bench/src/areas.rs`, `api/tungsten.txt`
  - Step 4: `e01/src/features/enemies/{mod,systems,components,bat,beetle,crawler,goblin,troll,wisp}.rs`, `e01/src/features/audio/systems.rs`, `e01/src/features/run/pit.rs`, `e01/src/save.rs`, `e01/tools/content/prefabs/{bat,beetle,crawler,goblin,troll,troll_armoured,wisp,crate,iron_block}.json`, built outputs (content), `e01/tests/game/{saves,enemies,data,audio,ball_pit}.rs`, `e01/tests/game/guards/{pit,play}.json`, `e01/README.md`
  - Step 5: `e01/src/features/enemies/{hop.rs (deleted),mod,systems,components,beetle,crawler,goblin,troll,snowball}.rs`, `e01/src/save.rs`, `e01/tools/content/prefabs/{beetle,crawler,goblin,troll,troll_armoured,keg,goblin_bomb}.json`, `e01/tools/content/data/tags/` (the keg's and bomb's tags), built outputs (content), `e01/tests/game/{enemies,saves,data,level,playthrough}.rs`, the guard pins, `e01/README.md`
  - Step 6: `e01/tools/content/data/{minds,behaviours}/` (new), `e01/tools/content/prefabs/{goblin,crate,iron_block}.json` and the pack goblin's prefab (new, if §2.5 needs one), `e01/tools/level.json`, built outputs (content, level), `e01/src/features/enemies/{goblin,mod}.rs`, `e01/tests/game/{enemies,level,areas,playthrough,saves}.rs`, the guard pins, `e01/README.md`
  - Step 7: `e01/tools/content/data/cue_rules/impacts.json`, built outputs (content), `e01/tests/game/combat.rs`, the guard pins, `e01/README.md`
  - Step 8: `e01/src/features/tomes/{mod,systems,components}.rs`, `e01/src/features/spells/hud.rs`, `e01/tools/content/prefabs/{player,tome_arcane,tome_bounding,tome_pact}.json`, built outputs (content), `e01/tests/game/{tomes,hud}.rs`, the guard pins, `e01/README.md`
  - Step 9: `e01/tools/families/items.json` (new), built outputs (items), `e01/tools/test_generate.py`, `scripts/asset-session.py`, `scripts/test-asset-session.py`, `e01/tools/README.md`
  - Step 10: `e01/tools/generate.py`, `e01/tools/test_generate.py`, `e01/tools/content/ui/` (new), `e01/tools/content/data/item_bases/` (new), `e01/tools/content/prefabs/player.json`, built outputs (every family; see §2.13), `e01/input.json`, `e01/src/game.rs`, `e01/src/features/player/`, `e01/tests/game/{items.rs (new),main,saves}.rs`, the guard pins, `e01/README.md`, `e01/tools/README.md`
  - Step 11: `e01/tools/generate.py`, `e01/tools/test_generate.py`, `e01/tools/content/{rooms,tilesets}/` (new), `e01/tools/content/prefabs/` (the cellar's door, exit and keepsake, new), `e01/tools/content/data/cue_rules/story.json` (new), `e01/tools/level.json`, built outputs (every family), `e01/src/game.rs`, `e01/src/save.rs`, `e01/src/features/run/{mod,banner}.rs`, `e01/src/features/level/` (the camera's bounds), `e01/tests/game/{rooms.rs (new),saves,camera,areas}.rs`, the guard pins, `e01/README.md`
  - Step 12: `e01/tools/content/data/{speakers,dialogue,quests}/` (new), `e01/tools/content/data/cue_rules/story.json`, `e01/tools/content/prefabs/lamplighter.json` (new), `e01/tools/content/ui/` (the dialogue screen), `e01/tools/level.json`, built outputs (content, level), `e01/src/game.rs`, `e01/tests/game/{story.rs (new),saves}.rs`, the guard pins, `e01/README.md`
  - Step 13: `e01/tools/content/data/cutscenes/` (new), `e01/tools/content/data/cue_rules/story.json`, built outputs (content), `e01/src/shared.rs`, `e01/tests/game/story.rs`, `e01/README.md`, `docs/known-issues.md`
  - Step 14 (its own session): `e01/tools/families/*.json`, `e01/tools/generate.py`, `e01/tools/test_generate.py`, built outputs (items), `e01/assets/sprites/hand/{villager,keepsake}.aseprite` (new), `e01/assets/manifest.json`, the derive recipes of the two (S-69's form), `e01/tools/locks.json`, `tools/cli/src/tests/lock.rs`, `ROADMAP.md` (Later), this plan
  - Step 15: `e01/tools/content/prefabs/{lamplighter,keepsake}.json`, `e01/tools/content/data/item_bases/`, built outputs (content), `e01/tests/game/{story,items}.rs`, `e01/README.md`; from Step 14's art, which places by its feet: `e01/tools/level.json` (the map place `prefab.lamplighter`), built outputs (level), `e01/tools/content/rooms/cellar.json` (the keepsake's `at`) and `e01/tools/content/data/cutscenes/lamplighter_intro.json` (its pan to the lamplighter's centre)
  - Step 16: this plan (deleted), the files that cite it, `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/plans/roadmap-redo.md` (§5.14), `docs/getting-started.md`, `docs/assets.md`, `docs/known-issues.md`, `e01/README.md`, `e01/tools/README.md`
- **ordered steps:** (1) the walker's goal and settings; (2) minds on walkers, cover from bodies; (3) rooms at an origin, leaving a room; (4) perception; (5) the walker in 01; (6) the goblin pack; (7) hit-stop; (8) tomes on interact; (9) the items brief and the session counter; (10) the satchel; (11) the cellar; (12) the lamplighter's quest; (13) the intro cutscene; (14) the asset session, in its own session; (15) the art in the game; (16) close.
- **done-when:**
  - Every step's done-when passes, quoted in the evidence log.
  - 01's feature Rust reads below 19,094 (§2.1), with each addition's Rust counted.
  - 01's tests and `just check` pass, and the demo (Step 16) runs.
  - The retake's numbers are written in §5.14.
  - The owner's playthrough is asked for in the close's report.
  - The plan is deleted with its citations, and the item is out of Now.

Item `phase-8` in [ROADMAP.md](../../ROADMAP.md), from [the roadmap redo](roadmap-redo.md)'s 8.4 row, §6 and §5.14. Written 2026-12-10 at `3a87a85f`. Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../operating-rules.md); this plan records only where it differs. The next decision is written `D-34[3]` here, so that repo-check passes until the decision exists.

## Context digest

8.11 closed at `3a87a85f` (`D-342`). §8 puts 8.4 to 8.6 on Phase 8's settled systems, and 8.4 is next.

7.13 already moved 01 onto Phase 7. Its six enemy kinds run 01's own nine-state `EnemyState` on the kit's `StateMachine`. They see by 01's `Sight` and walk by 01's `hop.rs`.

8.2 then landed the kit pieces that replace these:
- perception, navigation and the walker (`D-322`, S-6). The walker reproduces 01's judgement.
- minds, behaviours, smart objects, cover and squads (`D-325`).
- AiDetail and patterns (`D-328`).

8.1 landed story, items and areas (`D-315`, `D-317`, `D-320`).

The gaps between 01 and these systems are small and named in §1:
- A mind refuses a platformer controller, and its `go` needs a navigator.
- Cover reads a grid.
- The walker has no runtime control.
- Rooms spawn at `(0, 0)`, and nothing leaves a room for a game's own map.

§5.3 admits the kit work these need, through 8.4's goblins.

The art follows §6:
- This plan writes the briefs and the stand-ins.
- An Opus 5.5 asset session at max draws the art. The owner reviews it in rounds, and the session locks it.
- `D-340` hands that session three things: 01's family `checks`; lit sprites on derive recipes for hand-made art (S-69's rest); and Q11's verdict on the parallel trial.
- §5.14 and `D-334` have that session's transcript retake the baseline taken from `2cf2daf6`.

8.5 tunes what this lands; the cutscene skip is a known issue it owns. 8.6 runs tasks on 8.4's additions in 01.

## 1. Audit

Read at `3a87a85f`. Line numbers are that commit's. `E/` is `e01/src/features/enemies/`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | The measure is 01's gameplay Rust: tokei's code lines in `src/features/`, 19,094. For comparison, `src/` holds 22,956, `tests/` 26,734 and `assets/data` JSON 4,650. By folder: audio 582, combat 898, dummy 183, elements 2,710, enemies 3,769, gun 795, level 2,288, lightning 508, player 680, props 1,003, run 630, spells 1,602, tomes 232, toys 3,200, `mod.rs` 14. | `docs/plans/roadmap-redo.md:44`; tokei |
| A2 | Six enemy kinds, in lines of code: wisp 97, bat 120, beetle 167, crawler 298 plus snowball 104, troll 459, goblin 449. Shared files: `systems.rs` 748, `mod.rs` 461, `components.rs` 289, `hop.rs` 212, `drops.rs` 173, `draw.rs` 162, `armour.rs` 30. Each kind runs 01's nine-state `EnemyState` on the kit's `StateMachine`, dispatched by `match kind`. The map holds 35 enemies: 8 bats, 4 beetles, 8 crawlers, 8 goblins, 1 armoured troll and 6 wisps. | `E/`; `E/systems.rs:39-40` |
| A3 | 01's `Sight` looks every 0.2 s and alerts within 320 px. Its ray stops at 8 bodies. It is saved as `sight`, and audio reads it. Enemies go dormant past 1,200 px. The alert's "!" is already the kit's effect (`ALERT_MARK`), entered with the state. | `E/systems.rs:250-271`, `:476`; `e01/src/features/audio/systems.rs:203` |
| A4 | 01's `hop.rs` judges what lies ahead in the walker's order, but refuses to hop a `Keg` or a `Bomb`. The kit's walker hops any dynamic body ahead. | `E/hop.rs:105-118`; `crates/tungsten-kit/src/nav/walker.rs:792-815` |
| A5 | The walker saves `heading`, `pace`, `hop`, `drop`, `leap`, `ends`, `toward` and `on`; `ahead` and `still` are not saved. Its only runtime control is `set_on`. With `toward`, it turns to its target's side once the target is more than 8 px off (`TURN_PAST`), and a chaser waits at an end. It writes its `Intent`'s movement every step, so a game's own pace write is overwritten. Two walkers can wedge against each other. | `walker.rs:150-163`, `:294-305`, `:697-750` |
| A6 | A mind refuses a platformer controller: "beside a platformer_controller, which a walker drives; it chooses nothing". | `crates/tungsten-kit/src/ai/mind.rs:867-877` |
| A7 | The `go` acts fail with "no navigator" when there is none. With one, they `navigate`, finish on `Navigator::arrived`, and fail when the goal is unreachable; a meeting's place re-aims them. `stand` and `start_hold` turn the navigator off and halt the top-down mover. `D-325`'s Q14 rules out a walker `go`. | `crates/tungsten-kit/src/ai/behaviour.rs:419`, `:755-800`, `:979` |
| A8 | `Input::Cover` reads a nav grid's squares and is 0 without a grid. `Input::Flank` is `angle_at(threat, line, spot)`, with the line from the squad's centre, else the holder's; this already holds in a side view. | `mind.rs:1061-1075` |
| A9 | A `machine` behaviour hands the step to a game's state machine. The game reads `Mind::behaviour` and calls `behaviour_done` at the end. | `behaviour.rs:194-230`, `:428-443` |
| A10 | Of the kit's AI, only `navigator`, `walker` and `relations` are saved. Perception, minds, squads and AiDetail are not. AiDetail can only be inserted from Rust. | `crates/tungsten-kit/src/foundation/saved.rs` |
| A11 | `AreasPlugin` holds one room at a time, at `(0, 0)`, loaded behind a fade with 4 ms of objects spawned per frame. It sends `AreaChanged { from: Option<String>, to: String }`. `start` enters a room at once; `travel` goes to `<room>.<place>`. Nothing leaves a room for a game's own map. | `crates/tungsten/src/areas.rs:1-17`, `:46-51`, `:89`, `:319-339` |
| A12 | `AreaChanged` is read by 02's areas, the umbrella's area tests and the top-down recipe. | `examples/02_bench/src/areas.rs`; `crates/tungsten/src/tests/areas.rs`; `crates/tungsten/src/tests/kit_recipes/top_down.rs` |
| A13 | 01's map is one `level.tmj`: 430×72 tiles of 64 px and 895 objects. Its six banner areas start at x 0 (the Lantern clearing), 5,952 (aqueduct), 10,368 (ravine), 13,504 (hollow), 17,984 (iron mine) and 22,464 (troll bridge). Saves key on object names. A big cave mouth, a decoration, stands at cols 203–210, rows 57–62, the ravine's end. | `e01/tools/level.json` (its `decorations` 453–500); `e01/src/features/run/banner.rs` |
| A14 | Goblins at (col, row): 103,27 in the aqueduct; 328.9,36, 328.5,49 and 289,55 in the iron mine; 33,35 in the clearing; 379,35 and 412,35 on the troll bridge; 265,56 in the hollow. Crates stand at cols 12, 12, 13, 91, 92, 327, 331, 425 and 426; iron at cols 282–288. | `e01/tools/level.json` (`enemies`, `crates`, `iron`) |
| A15 | The tomes have 01's own reach, press and hint: `TAKE_PROMPT = "{action:interact} Take"`. Their panel shows a tome's name, gifts and costs. 01 builds `ScreensPlugin` and binds `interact` to E and the pad's East button. | `e01/src/features/spells/hud.rs:275`; `e01/src/features/tomes/`; `e01/tests/game/tomes.rs:104-140`; `e01/input.json` |
| A16 | A cutscene has the steps `camera`, `say`, `talk`, `fade` and `wait`, plus `lock` and `skip`. The lock neutralises `action_input` alone, and 01 reads its other actions outside it. Skip on `ui_cancel` collides with `state_pause` (Escape), which is 8.5's known issue. A cutscene is not saved, and the player can't be its puppet. | `crates/tungsten-kit/src/story/cutscene.rs:92`, `:410-420`, `:1871-1879`; `e01/src/shared.rs:358`, `:373` |
| A17 | `ItemsUiPlugin` expects the screens `inventory`, `item_tooltip` and `cell_menu`; `StoryUiPlugin` expects `dialogue` and `journal`. 03 holds all five. | `crates/tungsten/src/items.rs:21`, `:65`; `crates/tungsten/src/story.rs:20`, `:29`, `:71`; `examples/03_fixtures/assets/{items,story}/` |
| A18 | 01's screens are the template's (`game_over`, `pause`, `settings`, `title`), byte for byte: repo-check holds the folder, and test_generate holds the `ui_screens` section equal to the template's. The content builder raises on content outside `prefabs/` and `data/<kind>/`. | `scripts/check-repo.py:180-226`; `e01/tools/test_generate.py:361-372`; `e01/tools/generate.py:880-901` |
| A19 | The bindable actions are input.json's, with labels; the seam test reads that file. | `e01/tests/game/seam.rs:60-85` |
| A20 | Tests and the scripted rows start runs through New Game's path: `start_at` and the `start_run` script action both call the shell's `start_run`. A new run sets down props. | `e01/tests/game/main.rs:173-186`; `e01/src/shell/mod.rs:302`; `e01/src/features/run/script.rs:70`; `e01/src/features/run/mod.rs:126-130` |
| A21 | The save schema is 41, with its migrations. The census covers `registered!` and its assert, the enemies' lists, `kind()`, the kinds, the loaded twin, recorded spawns and saved layers. Older saves follow one test pattern. The 2 MiB test last read 1.65 MiB, at schema 29. The census already lists `Inventory`, `Quests` and `GroundItem`. | `e01/src/save.rs:102-195`; `e01/tests/game/saves.rs:434-456`, `:462-844`, `:885-893`, `:953-973`, `:1178`, `:2967-3010`, `:3695-3727`, `:4360-4392`, `:5511-5648` |
| A22 | Pins over the map and data: the area crossings; a playthrough of six areas with 41 waits; the routes; `calm()`; the kind data. | `e01/tests/game/areas.rs:27-38`; `playthrough.rs:24-82`; `level.rs:112`, `:192`; `main.rs:199-210`; `data.rs:171-227` |
| A23 | Two guards. `pit`: 2,000 balls, wake six, 6 alive and at least 5 awake, where "awake" is read from 01's state machine. `play`: the `e01-play` script for 1,200 frames. Pins, pit then play: allocations 35,827 and 753,217; bytes 4,566,529 and 99,742,859; archetype moves 296 and 11,987; spawned 295 and 11,747; despawned 245 and 11,504; events 16 and 2,022. | `e01/tests/game/guards.rs`; `e01/tests/game/guards/{pit,play}.json`; `e01/src/features/run/pit.rs:155-175` |
| A24 | The rows: `e01-pit`, `-stress`, `-shock`, `-play` and six `e01-area-*`, all at `workload_version` 1. The clearing's GPU counters are pinned at 63 draws and 21 batches. A change to a row's work bumps its version; engine changes never do. | `scripts/perf-rows.json:2605-4574`, `:4262`; `scripts/test-perf.py:539`; `docs/perf/benchmarks.md:24`, `:751` |
| A25 | `tools/families/` holds 22 families and `checks`. 20 are locked; `content` and `level` are not. None holds `checks`, `palette`, `notes` or `scenes`. Each builder is `python3 -B tools/generate.py --family <name>`, and every family's inputs include `tools/*.py`. The pins: a lock pin of 20 families and 5,003 files, and the family set. | `e01/tools/families/`; `e01/tools/locks.json`; `tools/cli/src/tests/lock.rs:51-60`; `e01/tools/test_generate.py:316-330` |
| A26 | `generate.py` imports Pillow at its top, so every family build needs it. The system Python has none. | `e01/tools/generate.py:11` |
| A27 | A family without a `builder` is a brief, and its files are placeholders. Only sprites, sheets, sounds and animations can be placeholders: an `aseprite` or data entry without a file is refused. Rounds land in `target/tungsten/review/<family>/round-N/`, with `--look`, `--notes` and `--serve`. A brief's families can be drawn at once, one subagent each. | `docs/assets.md:80-86`, `:109`; `docs/getting-started.md:81`, `:110`, `:114` |
| A28 | The tree's only `.aseprite` file is 03's walker, written by a 150-line standard-library script. A hand-made file is unowned and can't be locked; `expect` and `tungsten check` hold it. 01's IDs take the `ex10_` prefix. | `examples/03_fixtures/assets/sprites/hand/walker.aseprite`; `examples/03_fixtures/tools/aseprite.py` |
| A29 | There is no NPC, satchel or portrait art. There are 24 `ex10_icon_*` icons at 36×36. The goblin's clips are idle, walk, hop, dash, stab, throw, windup, windup_bomb and panic, each with a `_left` twin; none is a cover clip. | `e01/tools/direction.md`; `docs/art-rubric.md` |
| A30 | `asset-session.py` counts only the main thread's calls and writes, and counts a script as a review script only under a `review` or `*-review` folder. Re-measured from `2cf2daf6`: 1.28 active hours, 176 calls, 316,546 output tokens, tools 8.5 min (the model's share 88.9 %). It wrote 70,039 characters, 13.7 % in review scripts and 5.5 % in other review files, with 5 hand-written review scripts. The first review page came at 47.7 active minutes, after 128 calls and 271,448 output tokens. Accepted in round 1. No doc has a place for the retake's numbers. | `scripts/asset-session.py`; `docs/plans/roadmap-redo.md:575-577` |
| A31 | `D-340` hands 8.4's first asset session three things: 01's family `checks`; lit sprites on derive recipes (S-69's rest); and Q11, the parallel trial, whose verdict amends `D-340` and `docs/getting-started.md:114`. | `DECISIONS.md:5503-5518`; `ROADMAP.md:226` |
| A32 | ROADMAP's Later lines this plan touches: the tomes on the kit's interact (:143), cover from bodies (:160), 01's family checks (:226) and `expect` fields as 8.4 needs them (:221). Rooms side by side and streaming (:148) and a platform path graph (:156) stay in Later. | `ROADMAP.md` |
| A33 | Budgets: `docs/LLM_INDEX.md` is at 12,281 of 12,288 B. `templates/basic/AGENTS.md` is at 13,309 of 13,312 B and must name every kit component, kind and cue event. | `just ctx` |

## 2. Design

### 2.1 The measure and the checks each step runs

**The count.** 01's gameplay Rust is

```
tokei examples/01_platformer/src/features -t Rust -o json | python3 -c 'import json,sys; print(json.load(sys.stdin)["Rust"]["code"])'
```

- It starts at 19,094 (A1). Each step's evidence row records it.
- A step that adds a feature (10 to 13) also records its own Rust delta and the JSON lines its data adds.
- The estimate is about −300, landing near 18,800:
  - perception −120, the walker −260 and the pack −60;
  - the tomes −20 and hit-stop 0;
  - the satchel +15, the cellar +90 and the cutscene +25.

**01's checks.** Every 01 step runs these:
1. `cargo test -p example-01-platformer --locked` → exit 0.
2. From `examples/01_platformer`, `cargo run -q --locked -p tungsten-cli -- check` → exit 0.
3. `cargo clippy -p example-01-platformer --all-targets --locked -- -D warnings` → exit 0.
4. The count, recorded.

**The kit's checks.** Steps 1 to 3 run these:
1. `cargo test -p tungsten --locked --lib kit_recipes` → exit 0.
2. `git diff -U0 crates/tungsten/tests/fixtures/kit/digests.txt | rg '^-[^-]'` → exit 1, so no line was removed or changed.
3. `cargo test -p example-02-bench --locked guards_` → exit 0.
4. `cargo clippy --workspace --all-targets --locked -- -D warnings` → exit 0.
5. `just api`, then `git diff --stat api/` → the step's additions alone.

### 2.2 The walker goes where it's told (Step 1)

- **`set_goal(Option<Vec2>)` and `goal()`:** a point the walker walks to.
  - While a goal is set, the walker heads to the goal's side once it is more than 8 px off, as a chase does, and the goal overrides `toward`.
  - It waits at an end toward the goal and doesn't turn back.
  - Grounded and within 12 px across (`ARRIVE`), it stands and writes its stop; `arrived()` is then true.
  - `blocked()` is true while its last grounded judgement toward the goal was `End`.
  - The goal is not saved: minds are unsaved and set it again (A10).
- **`set_toward(Option<Target>)`, `set_heading(f32)` and `set_pace(f32)`:** the runtime settings 01's states change, in place of writing the walker's `Intent` themselves (A5). `set_heading` panics as `new` does, and `set_pace` checks as data's `pace` does.
- **`hop.none`:** tags whose dynamic body ahead is an end, not a hop. 01 uses it for the keg and the bomb (A4).
  - It is saved with the settings and defaults to empty, so a save without it still loads.
  - Its form is the kit's tag-list form: `"hop": { "rise": 840, "clear": 64, "none": ["keg", "bomb"] }`.
- With none of these set, a walker behaves as today, and every existing digest holds.

### 2.3 Minds on walkers; cover from bodies (Step 2)

- **`refused`:** a platformer controller refuses a mind only when no `Walker` is beside it.
- **The `go` acts** on a holder that has a walker and no navigator:
  - The walker turns on and its goal becomes the act's point.
  - The act is done on `arrived` and fails as `"blocked"` on `blocked`.
  - A meeting's place re-aims it by `REAIM`, as now.
  - The goal clears when the act ends.
  - `stand` and `start_hold` clear the goal and turn the walker off.
- **`Input::Cover`** when there is no grid: 1 when the segment from the spot to the threat's point meets a tile, or the collider of the advert's own object; else 0.
  - So a crate's adverts give cover from the side the crate shields, and smart objects need no new field.
  - A grid keeps today's reading.
- **`attack`** still needs a navigator. 01's attacks stay in its state machine, run as a `machine` behaviour (A9).
- **A platformer pack recipe:** a hero, two crates and three walkers with minds in one squad. Its pins:
  - one walker in cover behind a crate;
  - one on the hero's far side, by the flank input;
  - a broken squad flees.
- The module docs of `mind.rs`, `behaviour.rs` and `cover.rs` name the side view. Known issues gain the walker's mind limits: no path graph, and a goal past an end fails.

### 2.4 Rooms at an origin; leaving a room (Step 3)

- **`AreasPlugin::origin(Vec2)`:** rooms spawn at this point, through `begin_room`'s origin and in `start` too. The default is `(0, 0)`, so 02 and the recipes hold.
- **`areas::leave(world, who, at)`:** the change back to a game's own map. In order:
  - the travel's wait, clock stop and fade;
  - the room unloaded into its kept record;
  - `who` teleported to `at` and the camera cut;
  - `AreaChanged { from: Some(room), to: None }` sent, and the driver left in no room.
  - Its errors are `travel`'s, plus one for being in no room.
- **`AreaChanged.to` becomes `Option<String>`**, and its readers (A12) are updated. The module doc (`areas.rs:1-17`) says so.

### 2.5 01's enemies (Steps 4 to 7)

**Perception (Step 4).**
- Each kind's prefab takes the kit's `perception` with 01's numbers:
  - sight 320 px, every 0.2 s, seeing `team.player`;
  - hidden by tiles and by the bodies 01's ray stopped at, through a `cover` tag on the crate and iron prefabs that Step 6 reuses;
  - memory as long as 01's alert holds.
- 01's `Sight`, its system and its saved `sight` go.
- The states enter `Alert` from perception's sight, the "!" as today, and audio reads perception.
- 01's 1,200 px dormancy stays its own (Q5).

**The walker (Step 5).**
- The beetle, crawler, goblin, troll and armoured troll take the kit's `walker` from their prefabs, with today's numbers (hop, drop, leap, ends, pace) and `hop.none: ["keg", "bomb"]`. The keg's and bomb's prefabs are tagged to match.
- `hop.rs` and 01's stride and pace writes go. The states drive the walker by `set_on`, `set_toward`, `set_heading` and `set_pace`.
- The bat keeps the kit's steering, and the wisp its own drift (Q4).
- When 01 stops saving a field, the schema steps once.

**The pack (Step 6).** The iron mine's three goblins form one squad: `mine`, hostile to `team.player`, its morale breaking when one is left. Each has a mind that holds while 01's state machine tags it engaged; outside that, 01's patrol runs as today. Its behaviours:
- `skirmish` (`machine`): 01's goblin states run one attack, then `behaviour_done`.
- `take_cover`: go to a cover spot whose cover input reads 1, then hold.
- `flank`: go to the cover spot with the highest flank input; capacity 1.
- `flee`: under the morale effect, go to the farthest spot.

Each crate and iron block carries two cover adverts, one spot either side, and the `cover` tag. The other five goblins stay solo on 01's states. `level.json` puts the three on one floor, with at least two cover objects either side of the player's way in. The run picks the floor; the route pins hold or move with their cause. The pack goblin is a prefab of its own unless 01's spawn reads extra components from the level object without a new kind.

**Hit-stop (Step 7).** A cue rule in `impacts.json` stops a struck enemy for 0.06 s when the player's hit lands, in the form `{ "hit_stop": { "seconds": 0.06, "target": … } }` naming the struck. `HitStopPlugin` is already in `KitPlugins::set()`. No Rust changes.

### 2.6 The tomes on the kit's interact (Step 8)

- The player prefab takes `interactor`. Each tome takes an `interactable` with verb "Take" and today's reach as its radius.
- The kit's prompt replaces `TAKE_PROMPT` and 01's reach and press code.
- The panel's name, gifts and costs follow the interactor's focus.
- Later :143 goes at the close.

### 2.7 The additions (Steps 10 to 13)

**New content.** All of it is data under `tools/content/`, which the content builder copies. The builder takes three new folders:
- `ui/<name>.json`, written as `ui_screens` entries at `assets/ui/game/<name>.json`. `assets/ui/screens/` stays the template's (A18).
- `rooms/<name>.json`.
- `tilesets/<name>.json`.

test_generate's screen test holds the template's entries byte for byte and accepts 01's own beside them.

**The satchel (Step 10).**
- `ItemsUiPlugin`, opened by an `inventory` action labelled "Satchel" through `open_inventory`. The run picks a free key and pad button.
- The screens `inventory` (titled "Satchel"), `item_tooltip` and `cell_menu` come from 03's, in 01's theme.
- `item_bases`:
  - `keepsake`: the quest's, with no use;
  - `health_draught` and `mana_draught`: their use is 01's orb heal and mana.
- The player's `inventory` starts with one health draught.
- The icons are the `items` brief's placeholders and the keepsake's stand-in.

**The cellar (Step 11).**
- A `rooms` entry `cellar`: about 20×10 cells of 64 px, its tileset naming 01's own tile sprites, an `entry` place and an exit.
- The driver is set to `origin(Vec2::new(29_568.0, 0.0))`: 2,048 px past the map's right edge, within its rows, so the kill row holds.
- The door is an `interactable` with no sprite of its own (verb "Enter") at the ravine's cave mouth (A13), with a cue rule to `travel: "cellar.entry"`.
- The exit is an `interactable` whose interaction 01 reads, calling `areas::leave(world, player, <the door's spot>)`. No cue action leaves a room, and adding one would add a name.
- 01's own Rust:
  - the camera's bounds switch on `AreaChanged`, to the room's rect and back to the map's;
  - the banner names no area while a room is loaded;
  - a save taken in a room continues there, its restore starting that room (`areas::start`) first.
- The keepsake is a `ground_item` in the room, kept in the room's record once taken.

**The lamplighter (Step 12).**
- An NPC by the cave mouth, on a stand-in sprite, with no body.
- `speakers/lamplighter`.
- `dialogue/lamplighter`:
  - a greeting;
  - one choice, accept or decline;
  - a reminder;
  - the return, which takes the keepsake and gives two health draughts.
- `quests/lost_lantern`: asked, then found, then returned.
- An `interactable` with verb "Talk".
- `StoryUiPlugin`, with 03's `dialogue` screen themed; its `journal` screen joins only if the plugin refuses to start without it (Q13).

**The intro cutscene (Step 13).**
- `cutscenes/lamplighter_intro` plays on the first talk.
- Its steps: the camera to the lamplighter over 1 s, a `say` line, a wait, the camera back, then `talk`.
- `lock` and `skip` are on; skip's Escape collision is 8.5's known issue (A16).
- 01's own action reads honour the lock (`shared.rs:358`, `:373`).
- A cutscene is not saved, and the talk sets the quest's first stage, so a save taken during the cutscene plays it again on load.

### 2.8 The art (Steps 9, 14 and 15)

§6's loop:
1. **Step 9 writes the brief:** `tools/families/items.json` with no builder. It holds `ex10_icon_health_draught` and `ex10_icon_mana_draught` at 36×36, a palette from `tools/direction.md` and notes, and its build draws placeholders. The two hand-made sprites can't be briefs (A27). Their brief is Step 14's prompt, and their stand-ins are existing sprites, named by Steps 11 and 12.
2. **Step 14 is an Opus 5.5 session at max, its own.**
   - It draws `items` with a builder in `generate.py`.
   - It draws `villager.aseprite` (64 px frames: idle 4, talk 2) and `keepsake.aseprite` (a 36×36 icon frame and a world frame). A script in its round folder under `target/` writes them; not in `tools/*.py`, which every family stamps.
   - It enters both with `asset add --id ex10_villager` and `--id ex10_keepsake`, held by `expect`, and lit by derive recipes (S-69's rest).
   - Three subagents draw the three pieces at once: the parallel trial (A27, A31).
   - Then: checks, a fresh look (`--look`), the owner's rounds (`--notes`), `asset lock items`, 01's `checks`, and the retake.
3. **Step 15** repoints the stand-ins and renders a sheet.

### 2.9 The baseline's retake (Steps 9, 14 and 16)

- Step 9 teaches `asset-session.py` to count each subagent's calls and writes beside the main thread's, and to find review scripts in them, since the trial writes through subagents.
- Step 14 reads its own transcript once the owner's first-round notes are in: `python3 -B scripts/asset-session.py --session <its id> --review <its round folder> --plan docs/plans/e01-refresh.md`. If the notes come in a later session, that session reads it.
- It measures what §5.14's "Today" measures, beside A30's numbers:
  - active hours (gaps over 15 minutes cut), calls and output tokens;
  - the tools' share;
  - characters written, the review scripts' share and how many were hand-written;
  - time, calls and tokens to the first review page;
  - rounds, and the first round's notes.
- The trial's keep or drop is the owner's call on those numbers and notes; the session proposes one.
- The close writes a **Measured** line in §5.14, in the form of the H3 row's at `roadmap-redo.md:335`, and `D-34[3]` records the verdict.

### 2.10 Saves

- Schema 41 goes to 42 at Step 4, dropping `sight`.
- Step 5 steps it once more only if it drops a saved 01 field.
- Each schema step has its migration and an older-save test in the `saves.rs:5511-5648` pattern.
- The kit's `walker`, `inventory`, `quests` and `ground_item`, and a room's kept record, are already registered (A21).
- The 2 MiB test holds.

### 2.11 Perf

- No sitting runs (`D-226`):
  - no speed is claimed;
  - no 7.14, 7.15 or 9.2 item is measured;
  - no row's script, preset or frame count changes.
- 01's changes are the code the rows measure, as engine changes are, so no `workload_version` moves (A24).
- **The guards are the checks.** When a step moves a pin:
  1. `TUNGSTEN_GUARDS_WRITE=1 cargo test -p example-01-platformer --locked --test game guards::` runs once.
  2. Then two clean runs without the variable → exit 0.
  3. The evidence row names each moved key's cause.
  4. The pit's floors hold: 6 alive, at least 5 awake.
- 02's guards hold throughout.
- Nothing new draws in the clearing's view, so its GPU counters hold: `just perf counters` at the close.

### 2.12 Docs, decision and budgets

- No new kit names, so the template's AGENTS.md is not touched, and `docs/LLM_INDEX.md` doesn't grow.
- Docs kept current:
  - 01's README: areas, enemies, the kit table, the schema;
  - `tools/README.md`: guards, families, locks;
  - `docs/assets.md:40`;
  - known issues, including the stale cite at :55;
  - ROADMAP's Later.
- One decision at the close, `D-34[3]`, through the tungsten-decision skill. It records:
  - minds on walkers and cover from bodies, amending `D-325`;
  - the walker's runtime goal, amending `D-322`;
  - rooms at an origin and leaving a room, amending `D-320`;
  - the trial's verdict, amending `D-340`'s Q11.

### 2.13 The venv and stamps

- Pillow 12.3.0 lives in `target/e01-venv`, which git ignores:
  ```
  python3 -m venv target/e01-venv && target/e01-venv/bin/pip install Pillow==12.3.0
  ```
- Step 4 makes it, as the first step that builds a family.
- Every family build and `just level-check` runs with `PATH="$(git rev-parse --show-toplevel)/target/e01-venv/bin:$PATH"` in front; §3 writes that prefix as `VENV`.
- A change to `tools/*.py` (Steps 10, 11 and 14) changes every family's inputs. Those steps run a whole `asset build`, and the locked families' files stay byte-equal, which the lock enforces (A25).
- The close deletes the venv: `python3 -c "import shutil; shutil.rmtree('target/e01-venv')"`.

## 3. Steps

### Step 1: The walker's goal and runtime settings

- **Files:** Step 1's list.
- **Change:** §2.2, with `status: in progress`. Tests:
  - a goal reached: arrived within 12 px, standing;
  - a goal past an end: blocked and waiting, not turning;
  - a goal over `toward`;
  - a cleared goal returning to the heading;
  - each setter;
  - `hop.none` stopping at a tagged body and hopping an untagged one;
  - a walker save without `none` loading.
  - A recipe: a walker sent to a goal over a crate hop and a drop.
- **Done-when:**
  - `cargo test -p tungsten-kit --locked walker` → exit 0.
  - The kit's checks (§2.1) → as written.
  - `cargo test -p example-01-platformer --locked` → exit 0.
- **Commit:** `feat(kit): a walker's goal and runtime settings`
- **Moves:** digest lines added; API snapshots.

### Step 2: Minds on walkers; cover from bodies

- **Files:** Step 2's list.
- **Change:** §2.3.
- **Done-when:**
  - `cargo test -p tungsten-kit --locked -- minds behaviours cover` → exit 0, with new tests:
    - a mind beside a walker and a controller chooses;
    - a mind beside a controller without a walker is still refused;
    - `go` on a walker is done on arrival and fails when blocked;
    - `stand` turns the walker off;
    - cover with no grid reads 1 behind a crate's collider, and 0 in the open and above it.
  - The kit's checks → as written, the pack recipe's lines added.
- **Commit:** `feat(kit): minds on walkers and cover from bodies`
- **Moves:** digest lines added; API snapshots.

### Step 3: Rooms at an origin; leaving a room

- **Files:** Step 3's list.
- **Change:** §2.4.
- **Done-when:**
  - `cargo test -p tungsten --locked --lib areas` → exit 0, with new tests:
    - a room at an origin, its places and objects offset by it;
    - `leave`: the fade, the unload into the kept record, `who` at its point, `AreaChanged` to none, and a re-entry restoring the record;
    - `leave` with no room loaded is an error.
  - The kit's checks → as written, and `git diff --exit-code crates/tungsten/tests/fixtures/kit/digests.txt` → exit 0.
  - `cargo test -p example-02-bench --locked` → exit 0.
- **Commit:** `feat(areas): rooms at an origin and leaving a room`
- **Moves:** `api/tungsten.txt`.

### Step 4: Enemies see by the kit's perception

- **Files:** Step 4's list.
- **Change:**
  - The venv (§2.13), first.
  - Then §2.5's perception, and schema 42 with its migration and an older-save test (§2.10).
  - The census and kind-data pins move with it.
- **Done-when:**
  - `rg -n 'struct Sight\b' examples/01_platformer/src` → exit 1.
  - From `examples/01_platformer`, `VENV cargo run -q --locked -p tungsten-cli -- asset build content` → exit 0.
  - 01's checks → as written.
  - The guard routine, if a pin moved → as written.
- **Commit:** `refactor(e01): enemies see by the kit's perception`
- **Moves:** the schema to 42; the census; the guards, with causes.

### Step 5: 01's enemies walk by the kit's walker

- **Files:** Step 5's list.
- **Change:** §2.5's walker.
- **Done-when:**
  - `test -e examples/01_platformer/src/features/enemies/hop.rs` → exit 1.
  - The content build as in Step 4 → exit 0.
  - 01's checks → as written. The enemies' walking tests hold or move with their cause:
    - a beetle turns at a ledge;
    - a goblin hops a crate and stops at a keg;
    - a troll chases and waits at an end.
  - The guard routine → as written.
- **Commit:** `refactor(e01): enemies walk by the kit's walker`
- **Moves:** the guards; the schema, if a saved field drops; the route pins, only with their cause.

### Step 6: The iron mine's goblin pack

- **Files:** Step 6's list.
- **Change:** §2.5's pack.
- **Done-when:**
  - `cargo test -p example-01-platformer --locked --test game enemies::` → exit 0, with new tests:
    - engaged, a goblin stands at a cover spot within 4 s, and its segment to the player meets a crate;
    - one goblin ends on the player's far side;
    - with two killed, the third flees: its distance from the player grows over 3 s;
    - a skirmish ends by `behaviour_done`, and the mind chooses again.
  - From `examples/01_platformer`, `VENV cargo run -q --locked -p tungsten-cli -- asset build content level` → exit 0.
  - 01's checks → as written.
  - The guard routine → as written.
- **Commit:** `feat(e01): the iron mine's goblins fight as a pack`
- **Moves:** the guards; the route and crossing pins, only with their cause.

### Step 7: Hit-stop

- **Files:** Step 7's list.
- **Change:** §2.5's hit-stop.
- **Done-when:**
  - A new `combat` test: a spell striking a goblin holds it still for 0.06 s, give or take a fixed step, while the player moves on → exit 0.
  - The count unchanged.
  - 01's checks → as written.
  - The guard routine → as written.
- **Commit:** `feat(e01): struck enemies take hit-stop`
- **Moves:** the guards.

### Step 8: The tomes on the kit's interact

- **Files:** Step 8's list.
- **Change:** §2.6.
- **Done-when:**
  - `rg -n 'TAKE_PROMPT' examples/01_platformer/src` → exit 1.
  - The `tomes` tests → exit 0, the panel's text driven by the focus.
  - 01's checks → as written.
  - The guard routine → as written.
- **Commit:** `refactor(e01): tomes on the kit's interact`
- **Moves:** the guards; the tomes' pins.

### Step 9: The items brief and the session counter

- **Files:** Step 9's list.
- **Change:**
  - §2.8's brief.
  - test_generate's family pin accepts a brief, with no builder and its lock false.
  - §2.9's counter, with a test on a fixture transcript that holds a subagent.
- **Done-when:**
  - From `examples/01_platformer`, `VENV cargo run -q --locked -p tungsten-cli -- asset build items` → exit 0, two 36×36 placeholders.
  - `VENV just level-check` → exit 0.
  - `python3 -B scripts/test-asset-session.py` → exit 0.
  - `python3 -B scripts/asset-session.py --session 2cf2daf6` → A30's numbers unchanged, or not run if the transcript is gone.
  - `just repo-check` → exit 0.
- **Commit:** `feat(e01): the items brief and subagent counts`
- **Moves:** none.

### Step 10: The satchel

- **Files:** Step 10's list.
- **Change:** the content builder's `ui/` (§2.7), then §2.7's satchel.
- **Done-when:**
  - `VENV just level-check` → exit 0.
  - `just repo-check` → exit 0: the screens folder is still the template's.
  - A new `items` test module → exit 0:
    - the satchel opens on its action and closes;
    - a draught dragged between cells;
    - a draught used, healing;
    - the satchel saved and loaded.
  - 01's checks → as written, with the step's Rust recorded.
  - The guard routine → as written.
- **Commit:** `feat(e01): a satchel with drag and drop`
- **Moves:** every family's stamp, with locked files byte-equal; the guards.

### Step 11: The cellar

- **Files:** Step 11's list.
- **Change:** the content builder's `rooms/` and `tilesets/`, then §2.7's cellar.
- **Done-when:**
  - `VENV just level-check` → exit 0.
  - A new `rooms` test module → exit 0:
    - the door travels to the cellar: the fade, the room at the origin, the player at `entry`, the camera's bounds the room's, no banner;
    - the exit leaves to the door;
    - a taken keepsake stays taken after leaving and coming back;
    - a save in the cellar continues there, and one outside continues outside.
  - 01's checks → as written, with the step's Rust recorded.
  - The guard routine → as written.
- **Commit:** `feat(e01): a cellar room through the ravine's cave mouth`
- **Moves:** every family's stamp; the guards; the crossings' pin, only with its cause.

### Step 12: The lamplighter's quest

- **Files:** Step 12's list.
- **Change:** §2.7's lamplighter.
- **Done-when:**
  - A new `story` test module → exit 0:
    - talking shows the greeting;
    - declining starts no quest;
    - accepting starts `lost_lantern`;
    - taking the keepsake in the cellar reads `found`;
    - the return takes it and gives two draughts, reading `returned`;
    - the quest saved and loaded.
  - `VENV just level-check` → exit 0.
  - 01's checks → as written, with the step's Rust recorded.
  - The guard routine → as written.
- **Commit:** `feat(e01): a lamplighter's fetch quest`
- **Moves:** the guards.

### Step 13: The intro cutscene

- **Files:** Step 13's list.
- **Change:** §2.7's cutscene.
- **Done-when:**
  - The `story` tests → exit 0, with new ones:
    - the first talk plays the cutscene (the camera on the lamplighter, the line said), then the talk;
    - the second talk plays none;
    - a cast pressed during it casts nothing;
    - skip ends it at the talk.
  - 01's checks → as written, with the step's Rust recorded.
- **Commit:** `feat(e01): the lamplighter's intro cutscene`
- **Moves:** none.

### Step 14: The asset session (its own session)

The run stops before this step and ends with its prompt. A later run takes Steps 15 and 16.

- **Files:** Step 14's list.
- **Change:**
  1. §2.8's draws, three subagents at once.
  2. The checks, `asset review` and the fresh look before the owner's first round, then the owner's rounds.
  3. `asset lock items` once accepted, with test_generate and the lock pin following.
  4. `D-340`'s hand-offs:
     - 01's family `checks`, where the accepted art passes them; the misses go to Later :226;
     - the derive recipes of the two hand-made sprites.
  5. The retake (§2.9), recorded in the evidence log.
  - A new `expect` field the two files need is a follow-up on Later :221, not this plan's (Q16).
- **Done-when:**
  - `asset review items` → exit 0, the look recorded.
  - The owner's acceptance, quoted per round.
  - `asset lock items` → exit 0.
  - `VENV just level-check` → exit 0.
  - `cargo test -p tungsten-cli --locked lock` → exit 0.
  - The retake's numbers in the evidence row.
- **Commits:** `feat(e01): draught icons, the lamplighter and the keepsake drawn`, then `feat(e01): 01's family checks`.
- **Moves:** the lock pin (21 families); every family's stamp.
- **Its prompt:**

**New session** (repo root) · Opus 5.5 · max · asset · 8.4's first asset session (§6, `D-340`)

```text
Use the tungsten-plan skill. Read docs/plans/e01-refresh.md and run its Step 14 alone, 8.4's first asset session, as §2.8, §2.9 and the step say: draw the items family and the two hand-made Aseprite sprites, three subagents at once; run the checks, the review and a fresh look before the owner's first round; take the owner's notes round by round and lock items once accepted; then 01's family checks and the derive recipes; record the retake in the evidence log; commit and push each part and end with the next prompt.
```

### Step 15: The art in the game

- **Files:** Step 15's list.
- **Change:** the lamplighter, the keepsake and the draughts point at the accepted art. Each stand-in's ID leaves `tools/content/`.
- **Done-when:**
  - `rg -n '<each stand-in ID>' examples/01_platformer/tools/content` → exit 1.
  - 01's checks → as written.
  - From `examples/01_platformer`, `cargo run -q --locked -p tungsten-cli -- render --sheet …` → a sheet with the lamplighter, the keepsake and the satchel, linked in the evidence row.
- **Commit:** `feat(e01): the lamplighter, keepsake and draughts in the game`
- **Moves:** none.

### Step 16: Close

- **Files:** Step 16's list.
- **Change:**
  - The checks and the demo.
  - The decision (§2.12).
  - §5.14's Measured line (§2.9) and `getting-started.md:114`, with the trial's verdict.
  - The docs (§2.12). Later loses :143 and :160, and :226 keeps only the misses.
  - The venv deleted.
  - The plan and its citations deleted.
  - The Now line: 8.4 landed, with the owner's playthrough open.
- **Done-when:**
  - `just check` → exit 0.
  - `VENV just level-check` → exit 0.
  - `just smoke` → exit 0.
  - `just perf counters` → exit 0.
  - The demo, from `examples/01_platformer`: `cargo run -q --locked -p tungsten-cli -- run --script target/e01-refresh/demo.json --report target/e01-refresh/report.json` → exit 0. The script walks to the lamplighter, takes the quest, travels into the cellar, takes the keepsake, leaves, returns it and opens the satchel. The report's probes read the quest `returned` and three draughts.
  - The count below 19,094, with `src/` and `tests/` quoted.
  - `just repo-check` → exit 0.
  - `just ctx` → exit 0.
- **Ends with:**
  - the commits and the evidence;
  - what the owner should try: the cave mouth's lamplighter and cutscene, the cellar, the satchel, the iron mine's pack and the hit-stop;
  - the owner's playthrough, asked for;
  - the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Does 8.4 add kit work? | Yes: §5.3 admits it through 8.4's goblins. Kept to §2.2 to §2.4, with no new component, kind or cue-event names (A33). |
| Q2 | How do goblins path around terrain? | By the walker's hops, drops and leaps toward a goal. A goal past an end fails the act, and the mind chooses again. A platform path graph stays in Later (:156). |
| Q3 | Minds on which enemies? | The iron mine's three goblins. Every other enemy keeps 01's states, on the kit's perception and walker. |
| Q4 | Flyers on a navigator? | No. The bat's steering is already the kit's, and the wisp keeps its drift. A navigator would need a grid over the 430×72 map for what a seek already does. |
| Q5 | AiDetail for 01's dormancy? | No: 01's 1,200 px dormancy stays. |
| Q6 | What does "areas streamed in" mean here? | The cellar room, which the driver spawns in 4 ms slices behind its fade. Streaming by position and the map as rooms stay in Later (:148). |
| Q7 | Where do the lamplighter and the door stand? | At the ravine's cave mouth (A13): out of the clearing, whose GPU counters are pinned, and where the `e01-play` script presses no interact. The run checks the script for that. |
| Q8 | When does the intro cutscene play? | On the first talk with the lamplighter, not at New Game. Tests and the scripted rows start through New Game's path (A20), and a cutscene there would lock each of them. |
| Q9 | Whose hit-stop? | The struck enemy's, 0.06 s. No world freeze, which would stall the pit and every guard. |
| Q10 | Where do 01's own screens live? | `assets/ui/game/`, from `tools/content/ui/`. `assets/ui/screens/` stays the template's. |
| Q11 | Who draws the hand-made sprites? | The asset session, scripting `.aseprite` files from its round folder, with 03's writer as its model. A hand-made file stays unowned, so the owner may redraw either in Aseprite. |
| Q12 | A cover clip or new sounds? | None: cover uses the idle clip. |
| Q13 | A journal? | No action. The screen joins only if `StoryUiPlugin` refuses to start without it. |
| Q14 | A perf sitting? | None (§2.11). |
| Q15 | What if walkers wedge in the pack (A5)? | The pack's spots are apart and hold one walker each. A wedge seen in Step 6 stops the step (§6) and becomes a kit follow-up. |
| Q16 | What if the hand-made files need an `expect` field that doesn't exist? | The session uses the fields that exist; a missing one is a follow-up on Later :221. |

## 5. Invariants

- **May move:**
  - the kit's recipe digests: lines added at Steps 1 and 2, none changed;
  - the API snapshots, at Steps 1 to 3;
  - 01's guards, at Steps 4 to 8 and 10 to 12, each moved key's cause in the evidence row;
  - 01's schema: 42 at Step 4, plus once at Step 5 only if a saved field drops;
  - 01's census, kind-data, route and crossing pins, with the steps that move them;
  - the outputs of the `content`, `level` and `items` families;
  - every family's stamp, at Steps 10, 11 and 14;
  - the lock pin, at Step 14.
- **Must not move:**
  - the kit's existing digest lines;
  - 02's guards and digests;
  - the twenty locked families' files;
  - 01's shell and screens, byte for byte;
  - `scripts/perf-rows.json`;
  - the clearing's GPU counters;
  - the template;
  - the size of `docs/LLM_INDEX.md`;
  - the pit's floors;
  - the 2 MiB save ceiling.

## 6. Stop conditions

- **A done-when check fails:** restore the step's files from the last commit, mark the step skipped, and continue with the steps that don't depend on it. The dependencies:
  - Step 2 needs 1; Step 5 needs 1; Step 6 needs 1, 2, 4 and 5;
  - Step 11 needs 3 and 10; Step 12 needs 8, 10 and 11; Step 13 needs 12;
  - Step 14 needs 9; Step 15 needs 14 and 10 to 12.
- **A file outside a step's list:** stop, unless it is a pin the step's change forces; that joins the step with its reason in the evidence row.
- **The venv install fails:** stop Step 4 and every later step that builds a family (4 to 15). Steps 1 to 3 stand.
- **An existing kit digest line or 02's guard moves:** stop the step.
- **A guard moves without a cause the step explains, or the pit's floors fail:** stop the step.
- **An addition (Steps 10 to 13) needs more than 120 lines of 01 Rust:** stop it, and name the kit gap as a follow-up.
- **A save passes 2 MiB, or `just perf counters` moves:** stop the step that moved it.
- **The owner's rounds don't converge:** Step 14 ends with that piece unlocked. Step 15 keeps its stand-in, and the piece becomes a follow-up.
- **At the close, the count isn't below 19,094:** the close stops and names why.

## 7. Critique

Not run: `critique: codex exec failed (exit 1, usage limit reached)`, "You've hit your usage limit … try again at Dec 11th, 2026 3:43 PM", which is the week's reset at 2026-12-11 19:43Z.

Round 1 was a frugal round on `gpt-6-astra`: `CRITIQUE_TOOL_OUTPUT_TOKENS=2000`, with a focus file capping it at 14 commands. It started at 2026-12-11 00:40Z with the week at 99 %, ran 7 read commands and stopped before writing anything. Its footer: `commands 7, output 112.5 KB (largest 33.8 KB), usage 5h 0% → 9%, week 99% → 100%`. The plan is committed without a round; one can run after the reset.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-10 | done | `cargo test -p tungsten-kit --locked walker` → exit 0, "22 passed; 0 failed"; the whole kit "2199 passed; 0 failed; 48 ignored", doctests 279. Kit's checks: `kit_recipes` → exit 0, "386 passed; 0 failed"; the digest diff's `rg '^-[^-]'` → exit 1, 2 lines added (`platformer::a_walker_sent_to_a_goal_steps_down_hops_a_crate_and_stands_there#0`, `#1`); `guards_` → exit 0, "43 passed" (the first cut moved `fray`'s `allocated_bytes` 1,312,697 → 1,312,777, the walker grown 128 → 168 bytes: its rare steering state is boxed, the walker is 128 bytes again and `a_walker_keeps_its_size` pins it); workspace clippy → exit 0; `just api` → additions alone, `tungsten-kit.txt` +16 (8 names, prelude and root), `tungsten-kit-components.txt` +1 (`walker_hop.none`). `cargo test -p example-01-platformer --locked` → exit 0, "512 passed"; count 19,094. Review (medium, 6): fixed a non-finite goal (refused), a stale `ahead` while arrived (cleared), `arrived`/`blocked` kept past `set_on(false)` (reset), `hop.none`'s error naming a sorted index (field `hop.none`); stands: arrival reads across only (§2.2, a goal is its point's column), `not_hopping` with no hop saves no tags (a walker that never hops has nothing to refuse). | `nav/walker.rs`, `tests/walker.rs`, `kit_recipes/platformer.rs`, `digests.txt`, `api/tungsten-kit*.txt`, this plan |
| 2 | 2026-12-10 | done | `cargo test -p tungsten-kit --locked -- minds behaviours cover` → exit 0, "22 passed": its filters match test names, not the `ai::mind::tests` and `ai::behaviour::tests` modules, so the run adds `-- ai::mind::tests ai::behaviour::tests ai::cover::tests` → exit 0, "68 passed; 0 failed; 6 ignored", the new tests among them: `a_mind_beside_a_controller_chooses_only_with_a_walker_beside_it`, `go_walks_a_walker_to_the_spot_and_stands_it_on_arrival`, `go_on_a_walker_fails_blocked_at_an_end_before_the_spot`, `stand_turns_a_walker_off_and_clears_its_goal`, `with_no_grid_cover_reads_the_line_through_the_adverts_object` (1 behind the crate, 0 in the open and above it) and the review's `a_hold_stands_a_walker_and_its_end_walks_it_on_to_the_spot`; the whole kit "2205 passed; 0 failed; 48 ignored". Kit's checks: `kit_recipes` → exit 0, "387 passed; 0 failed"; the digest diff's `rg '^-[^-]'` → exit 1, 2 lines added (`platformer::a_walker_pack_takes_cover_flanks_and_flees_once_broken#0`, `#1`); `guards_` → exit 0, "43 passed; 0 failed"; workspace clippy → exit 0; `just api` → `tungsten-kit-components.txt` alone: four `genres:` lines take `platformer` and `go`'s description its walker sentence. Forced pins: `.genre(PLATFORMER)` in `perception.rs`, `smart.rs` and `squad.rs` (`mind.rs`'s is in the list), since `every_component_claims_the_genres_whose_fixtures_name_it` fails on the pack's fixtures without them. The pack recipe: its flee post first stood at x -600, past the minds' 400 px default `search`, and the survivor chose nothing; at x -400 it flees. A `go` to a place stays the navigator's (a place's route is the rooms' graph); known issues say so. Review (medium, 7): fixed `end()` standing any walker with a goal (now only a side-on holder's begun `go`), a hold leaving a side-on walker off (its on-state kept and restored as a navigator's, tested), the `Mind` doc and known issues' two stale sentences, `go`'s description, and `shielded` documented for a spot inside its object; stand: a top-down holder with no grid reads cover by the segment too (§2.3 reads "when there is no grid"; no digest moved), a mind's no-choice `stand` stops a game-driven walker as it stops a navigator (`D-325`'s holder is the mind's), and a side-on mind with a `cover` rule gets no warning (known issues name it). Count 19,094. | `ai/{mind,behaviour,cover,perception,smart,squad}.rs`, `tests/{minds,behaviours,cover}.rs`, `kit_recipes/platformer.rs`, the platformer fixtures, `digests.txt`, `known-issues.md`, `api/tungsten-kit-components.txt`, this plan |
| 3 | 2026-12-10 | done | `cargo test -p tungsten --locked --lib areas` → exit 0, "18 passed; 0 failed", the new tests: `a_room_at_the_drivers_origin_moves_its_places_and_objects_by_it`; `leave_unloads_the_room_into_its_record_and_lands_its_traveller_on_the_map` (its frames: the leave begins, the fade at 0.5, covered with the yard unloaded and the walker at its point, lifting, done; `AreaChanged { from: Some("yard"), to: None }`; the camera cut to the point; a travel back finds the moved barrel); `leave_in_no_room_or_beside_a_waiting_change_is_refused` (`NoRoom` with no driver and once out; `Waiting` beside a waiting travel, a change in flight and a waiting leave); and the review's `a_start_drops_a_waiting_leave`. Kit's checks: `kit_recipes` → exit 0, "387 passed"; `git diff --exit-code crates/tungsten/tests/fixtures/kit/digests.txt` → exit 0; `cargo test -p example-02-bench --locked` → exit 0, "57 passed; 0 failed; 1 ignored", its visual tests' pixel comparisons not run "" (the first cut moved `guards_areas` by 8 allocations and 32 bytes: its load cloned the place's name, `door`, each loading frame; it borrows it now and the pins hold); workspace clippy → exit 0; `just api` → `api/tungsten.txt` +25 −1: `AreasPlugin::origin`, `leave`, `LeaveError` and its impls, and `AreaChanged.to` an `Option<String>`. 02's `areas.rs` counts `AreaChanged` events and reads no field, so it is unchanged. Count 19,094. Review (medium, 6): fixed a leave accepted while a change runs (now `Waiting`), a waiting leave outliving `start` and a restore (dropped), and `LeaveError::source`; the API finding read the tree before `just api` ran; stand: a travel asked for while a leave waits runs after it, from no room (`leave`'s doc says so), and `docs/levels.md:72`, outside the step's list, names neither `origin` nor `leave` (a follow-up). | `areas.rs`, `tests/areas.rs`, `kit_recipes/top_down.rs`, `api/tungsten.txt`, this plan |
| 4 | 2026-12-10 | done | The venv: `python3 -m venv target/e01-venv && target/e01-venv/bin/pip install -q Pillow==12.3.0` → exit 0, Pillow 12.3.0. `rg -n 'struct Sight\b' examples/01_platformer/src` → exit 1. The content build → exit 0, its last run "content: wrote 0 of 264 files; changed 0 of 268 entries", "tungsten check: no errors". 01's checks: `cargo test -p example-01-platformer --locked` → exit 0, "513 passed; 0 failed", the new `saves::an_older_saves_foes_lose_their_sight_and_see_by_perception` and `saves::pit_full_saves_within_two_mib` among them; `tungsten check` → exit 0, "tungsten check: no errors"; clippy → exit 0; count 19,044 (−50; the estimate's −120 less the onset's 01 code: `Brain.seeing`, `FirstLooks`, the spotting system). The guard routine: the write → exit 0, "2 passed", then two clean runs → exit 0, so the pit's floors hold (6 alive, at least 5 awake). Moved: the pit's `allocated_bytes` 4,566,529 → 4,658,500, `allocations` 35,827 → 36,343, `archetype_moves` 296 → 299, `spawned` 295 → 298 and `events_sent` 16 → 24; the tour's `allocated_bytes` 99,742,859 → 101,239,803, `allocations` 753,217 → 760,720, `archetype_moves` 11,987 → 11,986, `despawned` 11,504 → 11,505 and `events_sent` 2,022 → 2,025. Cause: the kit staggers each perceiver's first look across its 0.2 s, so two of the pit's six foes spot the player inside the window, not in the frame before it, and their alerts, "!" marks, stings and a wisp's flare spawn there (an A/B probe of the window: 0 `Spotted` and 8 sounds at HEAD, 3 and 11 now; the far foes' 205 looks allocate nothing, as stripping their perception lowers no count); the tour moves by the same, not measured frame by frame. Deviations from §2.5: each kind's reach stays its kind data's (bat 440, beetle and goblin 520, crawler 400, wisp 480, troll and armoured troll 640 px), the plan's 320 px being 01's alert reach, which stays 01's; `data.rs` pins each prefab's range to its kind's number and its `every` to `enemies::LOOK_EVERY`; each kind's eye is 01's eye point less the body's centre; memory forgets in 3 s (01's search) with one slot; `hidden_by` is `cover` alone, the frozen effects granting `cover` beside `status.frozen`, so a frozen foe hides and a frozen ball does not (Q47); the kit takes every static body for a wall, so the crossing test's far floor blocked the crawler's eye, which the test lifts 40 px over the step; whether a foe sees stays 01's, in its saved `Brain.seeing`, and spotting is its onset as `Sight.sees` turning on was, `FirstLooks` keeping a loaded sight for 0.2 s until the first looks land; a crawler afraid of the light backs out during its alert's pause (the staggered first look put an alert between two retreats, a second hiss). Schema 42: `to_42` drops each record's `sight`, keeps `sees` as `brain.seeing`, and tags the hiders' records and the map's named dummy `cover` (`to_34`'s tagger generalised to `tag_records`); the metal test expects `["conductive", "cover"]`. The census: `Sight` out of `registered()`, `Perception` into the foes' rebuilt parts. Forced pins, source and built: the six `enemy_kinds/*.json` (`KindInfo` drops `sight`, and kind data denies unknown fields), `data/tags/game.json` (a prefab's `cover` must be declared), `prefabs/{keg,iron_scrap,dummy}.json` (bodies 01's ray stopped at, Q47) and `data/effects/{frozen,troll_frozen}.json` (the frozen foe's cover). 02's guards not run: no kit or engine file changed. Review (medium, 6): fixed a bat alerting after every dive (spotting is the onset: a probe's 5 dives, 1 alert, 1 sting), a load mid-chase dropping chasers to search before their first look (`Brain.seeing` saved, `FirstLooks`), a chasing foe's re-sighting alerting no one (the onset sends, as 01's did), and a migrated save's named dummy losing `cover` (`s41_dummy`); stand: the lava's static skins block sight (the kit's wall is every static body, the skins stay static for the crust, and the README says so), and a foe frozen in a schema 41 save hides from its next freeze, not this one (a tag the migration added would outlive the thaw its effect never granted; at most 7.5 s). | `enemies/{mod,systems,components}.rs`, `audio/systems.rs`, `save.rs`, the foe, crate and iron prefabs, the forced pins, built outputs, `tests/game/{enemies,saves,data}.rs`, `guards/{pit,play}.json`, 01's README, this plan |
| 5 | 2026-12-11 | done | `test -e examples/01_platformer/src/features/enemies/hop.rs` → exit 1. The content build → exit 0, its last run "content: wrote 1 of 264 files; changed 0 of 268 entries", "tungsten check: no errors". 01's checks: `cargo test -p example-01-platformer --locked` → exit 0, "515 passed; 0 failed"; `tungsten check` → exit 0, "tungsten check: no errors"; clippy → exit 0; `cargo fmt -p example-01-platformer --check` → exit 0; count 18,998 (−46). The walking tests: no test held the done-when's three, so the step adds them, and all pass: the crawler's ledge test walks a beetle too (`enemies::the_crawler_and_the_beetle_walk_their_ledge_and_turn_at_the_ends`, the player moved to x 60, past the beetle's 520 px sight, which otherwise caught it at the left end, where it waited chasing); `enemies::a_goblin_stops_at_a_keg_in_its_way` beside `a_goblin_hops_a_crate_in_its_way`, which holds; `enemies::a_chasing_troll_waits_at_the_end_of_its_ledge`. Moved with cause: `a_walker_steps_over_balls_on_its_way` → `a_walker_walks_on_into_balls_in_its_way`, its rise dropped: a strider's hop walks it on into the balls, which its controller shoves, the hop's launch ungrounding it so its controller's step up never lifts it over them. The guard routine: the write → exit 0, "2 passed", then two clean runs → exit 0, so the pit's floors hold (6 alive, at least 5 awake); the review's fixes moved no pin (a clean run before the second write). Moved: the pit's `allocations` 36,343 → 36,635 and `allocated_bytes` 4,658,500 → 4,730,659; the tour's `allocations` 760,720 → 765,823 and `allocated_bytes` 101,239,803 → 102,253,727; no count of spawns, moves or events moved. Cause, by an A/B probe of the pit's window against HEAD (an export of 5e5cc5dd under `target/`, machine-local), whose six foes end where this tree's do, no ball moving in either: a steady +2 allocations and +448 B a frame, the slice lists of two new queries a step, the kit walker's `(Entity, &Walker)` and the crawlers' chitter's (a probe's backtrace of each allocation); and +137 at frame 48 and +29 at 49, where the pit crawler's snowball flick makes the snowball's archetypes, as at HEAD, and this tree's archetype store, its walker foes carrying two more components, grows once more (`find_or_create`), so about 130 systems' cached query matches rebuild one allocation larger. The tour moves by the same: 2 × 1,200 frames of queries, the rest its spawns' rebuilds and the crawlers' legs (4 allocations a state entry), not measured frame by frame. Deviations from §2.5: the beetle's, the troll's and a crawler's patrol legs carry a strider's hop (`STRIDE_HOP`, 1 px/s, clearing 0), which walks them on into a body as 01's walk did, where a walker without a hop ends at any dynamic body (the beetle and the troll turned at balls, a returning troll stuck at kicked scrap); every walker's `hop.none` refuses `keg` and `bomb`, tags the keg's and the goblin's bomb's prefabs now carry, declared in `data/tags/game.json`; the prefabs' walkers start `on: false` and the states give the orders: a patrol's pace and heading (`wander`), a chase's point (`chase_to`, which waits at an end), a search's, a way home's and a goblin's distance as goals (`walk_to`: on, there or stuck, from `arrived` and `blocked`), off at a rest; 01's `turn` steers the walker's heading too; the crawler's two legs, its prefab's for its patrol and hopping ones built on entering its chase, search and way home (`crawler::legs`), both stopping at their ends, where its patrol turns it, never into the light; its retreat stays 01's own move (a launch and a step's input lock, the walker off), so it backs out facing the player, its input held locked in the air; the goblin's back-off goal sits 12 px further (`STANDS_WITHIN`), since a walker stands within 12 px of its goal and it stood inside its bomb's reach; `wisp_fire` runs before the kit's walker and `crawler_chitters`, only on the hopping legs, after it. Schema 43, not a dropped field: `to_43` tags an older save's kegs and bombs (`tag_records`), and a load gives an older save's walker record its prefab's walker (`walker_as_prefab`, as the flyers' steering), heads each walker as it faces and stands a crawler on its state's legs; the metal test expects a keg's `keg` and checks a migrated keg's; the census puts `Intent` in the foes' rebuilt parts. 02's guards not run: no kit or engine file changed. Review (medium, 6, all fixed): a patrolling crawler chittered at each strider's hop into a ball (only the hopping legs chitter, `crawler::hopping`); `legs` switched an off walker on (it keeps `is_on`); the walker's own turn at an end skipped the crawler's light (its legs stop and its patrol turns it, light-checked, as 01's walk did); an older save's walker record lost its walker and every walker took its prefab's heading (`walker_as_prefab`); a retreating crawler lost its run in the air (its input stays locked); the goblin's fidget read its heading from its facing (now its walker's). | `enemies/{mod,systems,beetle,crawler,goblin,troll}.rs`, `hop.rs` deleted, `save.rs`, the foes', keg's and bomb's prefabs and `data/tags/game.json`, built outputs, `tests/game/{enemies,saves}.rs`, `guards/{pit,play}.json`, 01's README, this plan |
| 6 | 2026-12-11 | skipped | Stopped on Q15, a wedge in the pack. The pack as built, kept machine-local in `target/e01-step6-pack.patch` and `target/e01-step6-pack-new.tar.gz`: the mine's three goblins as `goblin_pack` (`extends` `goblin`: a `mind`, the squad `mine`, morale 0.4 a loss under 0.3, an inline effect granting `pack.routed` for 20 s), renamed `mine goblin a` to `c`, on `cut_floor_1` at columns 295.5, 298.5 and 302, with four crates there at 286.5, 289.5, 300.5 and 303.5; six adverts on the crate and the iron block (cover and flank either side, a two-place `flee`, a three-place `skirmish`); the mind `goblin_pack` (`search` 768, `hold` every state but the chase); and `goblin.rs` handing the chase to a behaviour of steps, ending a skirmish at its first visit back from its recovery, and vaulting the player in a `go`'s way. Its checks before the stop: the content build → exit 0, "content: wrote 9 of 270 files; changed 6 of 274 entries", "tungsten check: no errors". The four done-when tests → pass: `an_engaged_pack_goblin_takes_cover_behind_a_crate_within_four_seconds`, `a_pack_goblin_flanks_to_the_players_far_side`, `a_pack_broken_by_two_deaths_sends_the_third_away`, `a_pack_goblins_skirmish_ends_with_its_attack_and_its_mind_chooses_again`. 01's whole suite → "515 passed; 4 failed": the two guards, the routine not yet run, and the census, which took `SmartObject`, `Mind` and `Squad` as rebuilt, after which `saves::` → "65 passed". The playthrough, the routes and the crossings held with the four crates. `tungsten check`, clippy and fmt → exit 0. Count 19,065 (+67, against §2.1's −60). The guard routine: not run. Review (medium, 6): fixed a goblin at its spot never stabbing (it stabs a player within reach); and, found checking the first finding, a pack that never attacked: each re-sighting's chase rethought its skirmish into cover. Now a skirmish runs on to its attack, and its advert needs `state.chase`, so the mind's first choice, made before the hold, can't take it. Stood: a hidden pack searching (the threat curves hand it to its skirmish about 2.1 s after the last shared sighting, a probe showed); the hurt flight (cover is the pack's); a skirmish kept through a search (it attacks at the next chase); `elapsed == 0.0` (hit-stop skips a stopped machine's visits); the old goblins' records (a load drops them with a line). The stop: a probe with the player still at column 292 for 25 s. After the pack's first attack and search, goblin b, walking west to its search point, met goblin c at its cover spot; c then turned east for its home. They stood at columns 301.77 and 301.48, each walker on with its goal, reading the way `Clear`, at 0 px/s for the probe's last 15 s. The kit's walker takes a kinematic body for neither wall nor body and walks into it, and its controller stops it there without `blocked` (A5). The flanker had met the same at the player's body, which the vault got past. Nothing depends on Step 6; the follow-up names the kit fix. | this plan |
| 7 | 2026-12-11 | skipped | Stopped on a failed check, 01's suite. The rule as built: `impacts.json`'s `damaged` rule over `team.enemy`, `periodic: false`, `{ "hit_stop": { "seconds": 0.06, "target": "self" } }`; the content build → exit 0, "content: wrote 1 of 264 files; changed 0 of 268 entries", "tungsten check: no errors". The new `combat` test `a_spell_striking_a_goblin_holds_it_still_while_the_player_moves_on` → "1 passed". 01's suite → "513 passed; 3 failed": the tour's guard, the routine not yet run, and two the rule broke. `the_trolls_healing_stops_while_it_burns` → "6 a second: 4.5": the untyped 200 it takes stops its healing. `lava_throws_a_beetle_as_high_as_a_goblin_and_out_over_a_low_bank` → its foe gone (`centre` `None`) within the second after its bite, which HEAD throws out. Both, the rule restored → "2 passed". `tungsten check`, clippy and fmt → exit 0. Count 18,998, unchanged. The cause: §2.5 takes the player's hit, and no rule in data can. A cue rule filters its subject's tags, the struck's for `damaged`, never its other's; a `damaged` occurrence carries no ability; the lava's bite is `damage.fire` as the missile's blast is; and `hit` comes from a hitbox's `Struck`, which the missile, with none, never sends. The guard routine and the review: not run. Nothing depends on Step 7; the follow-up names the kit gap. | this plan |
| 8 | 2026-12-11 | done | `rg -n 'TAKE_PROMPT' examples/01_platformer/src` → exit 1. The content build → exit 0, "content: wrote 4 of 264 files; changed 0 of 268 entries", "tungsten check: no errors": the player's `interactor` (reach 0, the `sans` font) and its `interact` slot, each tome's `interactable` ("Take", radius 64, the old reach). The `tomes` tests → exit 0, "15 passed", among them the new `the_panel_names_the_book_the_interactor_focuses_under_the_kits_prompt`: the pact focused and named under one "E Take" label, then at x 380 the focus and the panel's name move to arcane. The take reads the kit's `Interacted` in the next step's tick, before `stats_apply`, since the tick phase runs before the intent phase; so `a_hit_in_the_takes_own_step_meets_the_halved_health_behind_the_shield` queues its 75 after the press's step, "taken a step on". The tomes tests register the manifest's sprites: without its art the kit's `centre_of` reads a bodiless book at its top-left, and a load registers the art. The census, a forced pin: the player's `Interactor` joins its rebuilt list in `saves.rs` → `saves::` "65 passed". 01's suite → exit 0, "516 passed; 0 failed"; `tungsten check`, clippy and fmt → exit 0. Count 19,009 (+11; §2.1 had −20): the cursor's take and the dead player's interactor outweigh the reach and press code gone. The guard routine: the write → exit 0, "2 passed", then two clean runs → exit 0, so the pit's floors hold (6 alive, at least 5 awake); the review's fix moved no pin (the final suite's guards pass). Moved: the pit's `allocations` 36,635 → 36,820 and `allocated_bytes` 4,730,659 → 4,736,315; the tour's `allocations` 765,823 → 769,480 and `allocated_bytes` 102,253,727 → 102,367,303; no other key. The cause: with an interactor in the World the kit's interact systems run, three queries a frame (the focus scan's two, the prompt's one), each allocating once when it has rows: 60 × 3 in the pit's window and 1,200 × 3 on the tour, with their first frames' lists. A probe with the slot and no interactor read 36,632 and 765,771: the slot adds none. 02's guards not run: no kit or engine file changed. Review (medium, 5): fixed the kit's prompt over a book with no panel after the player's death (a probe drew "E Take" 2 s past the kill; the dead player's interactor now goes, and the probe drew none). Stood: a press lost to a pause in its own frame (a paused frame's flush drops the press before the next step's take; the book stays under its prompt and the next press takes it); the prompt drawn under the pause (the world draws there, frozen under the menu, its labels with it; the panel, a HUD root, hides as before); a headless book's centre at its top-left without its art (the game registers it at load, and the tests do); the panel clamped at the view's top covering the prompt (the clamp keeps the panel whole, as before); `PANEL_LIFT` holding the kit's offset and size (the kit exposes neither; the constant's doc names both). | this plan |
| 9 | 2026-12-11 | done | From `examples/01_platformer`, `VENV cargo run -q --locked -p tungsten-cli -- asset build items` → exit 0, "items: wrote 2 of 2 files, 2 placeholders; changed 2 of 2 entries", "tungsten check: no errors": `icon_health_draught.png` and `icon_mana_draught.png`, 36×36 checkers, with their manifest entries (`expect` `size` [36, 36]). The brief, `tools/families/items.json`: no builder, `"lock": false`, the two sprites, `palette.json`'s 218 colours past the transparent one, and notes. `VENV just level-check` → exit 0, "no drift: 24 families, 5472 files and 3103 entries hold", "tungsten check: no errors", "Ran 44 tests in 72.674s", "OK"; test_generate's pin takes a brief with no builder and its lock false, outside `checks`, its files the inventory's placeholders. `python3 -B scripts/test-asset-session.py` → exit 0, "Ran 8 tests", the new `test_subagents_calls_writes_and_review_scripts` on a fixture whose subagent writes, among others, one review script under two names. `python3 -B scripts/asset-session.py --session 2cf2daf6` → A30's numbers unchanged: 1.28 h, 176 calls, 316,546 output tokens, tools 8.5 min (88.9 %), 70,039 characters (13.7 % review scripts, 5.5 % other review files), 5 review scripts by hand, the first page at 47.7 min after 128 calls and 271,448 output tokens; new beside them, "subagent agent-a9bed952f7af4a372.jsonl: 45 calls, 30,128 output tokens; 0 characters written; review scripts written by hand: 0" and "with its subagents: model calls 221; output tokens 346,674". `just repo-check` → exit 0, "Repository QA: 0 error(s), 33 note(s)", the release check consistent ("workspace 0.122.0 = CHANGELOG.md [0.122.0]"), "8 passed; 0 failed". Count 19,009, unchanged. Review (medium, 6): fixed the session's count of review scripts merged by raw path (now by the path from the review folder down, so a script written under two names counts once), the merge replacing a script's figures (now a set of keys), a tool use with no ID overwriting another (both threads), a subagent's writes ordered by timestamp text (now parsed), and the brief pin leaving `checks` and the placeholders unheld (it holds them now). Stood: the first review page read from the main thread alone (the page is the one the owner is shown, and a subagent's report reaches the owner through the main thread, §5.14's measure). | this plan |
| 10 | 2026-12-11 | done | The content builder's `ui/`: `content/ui/<id>.json` copied verbatim as the `ui_screens` entry `<id>` at `ui/game/<id>.json`, a template screen's name refused; test_generate's screen test holds the template's entries and files byte for byte and 01's own beside them. From `examples/01_platformer`, `VENV cargo run -q --locked -p tungsten-cli -- asset build` → exit 0, "content: wrote 7 of 270 files; changed 6 of 274 entries", every other family "wrote 0", "23 families in 4 waves: wrote 7 files, removed 0, changed 6 entries", "tungsten check: no errors". The satchel: `ItemsUiPlugin` after the shell; the `inventory` action, labelled "Satchel", on I and the pad's Select, which nothing else binds (`rg` over `crates`, `examples` and `templates`), opening a live player's satchel through `open_inventory` in `player_actions`; the screens `inventory` ("Satchel", eight cells, no coins, worn slots or ground), `item_tooltip` and `cell_menu` (Use alone) from 03's, on 01's size and spacing tokens with no rarity styles; `item_bases` `health_draught` and `mana_draught` (stacks of 5, their `use` the orbs' `orb_heal` and `orb_mana`) and `keepsake` (no use; its icon the stand-in `ex10_icon_wisp`, which `tools/content` names nowhere else); the player's `inventory`, 8 cells, one health draught. `e01-play` presses no `inventory` (its presses: cast, jump, move_left, move_right, shoot). `VENV just level-check` → exit 0, "no drift: 24 families, 5478 files and 3109 entries hold", "tungsten check: no errors", "Ran 44 tests in 74.515s", "OK". `just repo-check` → exit 0, "Repository QA: 0 error(s), 33 note(s)", so `assets/ui/screens/` is still the template's, the release check consistent, "8 passed; 0 failed". `cargo test -p example-01-platformer --locked --test game items::` → exit 0, "4 passed; 0 failed": `the_satchel_opens_on_its_action_over_one_health_draught_and_closes_on_cancel`, `a_draught_drags_between_cells`, `a_used_draught_heals_as_a_health_orb_does`, `the_satchel_keeps_its_cells_through_a_save`. 01's checks: test → exit 0, "520 passed; 0 failed"; check → "tungsten check: no errors"; clippy and fmt → exit 0, both again after the review's fixes with the items tests ("4 passed"). Count 19,018 (+9); the step's Rust 11 lines (9 in `features/player/`, 2 in `game.rs`); its data 87 new JSON lines (three bases, three screens) and two changed (`player.json`, `input.json`). The guard routine: the write run → exit 0, `play` 769,480 → 769,570 allocations and 102,367,303 → 102,379,057 bytes, `pit` unmoved; the cause the player's `inventory`: the tour without it read 769,480 and 102,367,303, the old pins; two clean runs → exit 0; the pit's floors held (its test passes). Review (medium, 2 nits): fixed the README naming the keepsake the lamplighter's before there is one (now: the mana draught and the keepsake given by nothing yet), and the heal test's exact compare with foes about (it calms the map first). | this plan |
| 11 | 2026-12-11 | done | The content builder's `rooms/` and `tilesets/`: `content/rooms/<id>.json` and `content/tilesets/<id>.json` copied as the `rooms` and `tilesets` entries `<id>`, any other folder refused by name. The cellar: room `cellar`, 20×10 cells of 64 px (1,280×640), its tileset `cellar` naming 01's `ex10_basalt_0`, `ex10_basalt_top_0` and `ex10_wet_back_5_1`; a back wall, a ceiling, two walls and a floor, the solid ones on its collision layer `solid`; its objects `exit` (`cellar_exit`, an `interactable` "Leave") and `keepsake` (a `ground_item` of `keepsake` on the floor); its place `entry`. `AreasPlugin` at `origin(Vec2::new(29_568.0, 0.0))` (`rooms::ROOMS_AT`), each room owned by gameplay. The door, `cellar_door`: an `interactable` "Enter" (radius 64) with no sprite, its own `cues` `interacted` a `travel` to `cellar.entry`, at the map place `prefab.cellar_door` (206.5, 63), the cave mouth's floor. The exit's press, read in React (`level_exits`), calls `areas::leave` to the door's feet. The first asset build → exit 0, "content: wrote 5 of 275 files; changed 5 of 279 entries", "level: wrote 1 of 203 files; changed 0 of 194 entries", every other family "wrote 0", "tungsten check: no errors"; the rebuild after the review renamed the place → exit 0, "level: wrote 1 of 203 files; changed 0 of 194 entries", "23 families in 4 waves: wrote 1 files, removed 0, changed 0 entries", "tungsten check: no errors". Deviations, each with its reason: (1) the travel is the door's own `cues`, so no `cue_rules/story.json`: a rule matches its subject's tags, and a door's tag needs `data/tags/`, outside the list; (2) the door spawns from 01's Rust at a map place, since `tools/level.py`, which places prefab objects, is outside the list, made general as `level::spawn_placed`: each classless place named `prefab.<id>` spawns prefab `id`, so Step 12's lamplighter stands at a place with data alone; (3) the camera's bounds follow the player in `level_zoom`, the room's box when one holds the player and the map's otherwise, rather than switching on `AreaChanged`: the event goes out in the first frame the clock runs, after the land's camera cut, which would clamp to the map; (4) `WorldBounds` reach out to the rooms' boxes, since the player's fall rule (`features/player/`, outside the list) kills past the box's sides; (5) a restore starts its room after `restore_world`, not before: the restore keeps an unloaded room's record and the start's `enter_area` takes it, which the save test checks with the keepsake taken; (6) the banner needs no code: no zone reaches x ≥ 29,568, so the cellar raises no `ZoneEntered`; (7) `tests/game/main.rs` joins as a forced pin, for `mod rooms;` and its doc line. `cargo test -p example-01-platformer --locked --test game rooms::` → exit 0, "4 passed; 0 failed": `the_door_travels_to_the_cellar_behind_a_fade_with_no_banner` (the fade's progress reaching 1, `Areas::current` `cellar`, the player at `entry` + the origin, `CameraRig.bounds` the room's 29,568..30,848 × 0..640, the exit at the origin + (2.5, 8.5) cells, no banner shown and `Run.area` unchanged), `the_exit_leaves_for_the_door` (no room, the player's centre over the door's feet, the bounds the map's), `a_taken_keepsake_stays_taken_after_leaving_and_coming_back`, `a_save_in_the_cellar_continues_there_and_one_outside_outside` (the keepsake taken before the save inside and still taken after its load). 01's checks, after the review's fix: test → exit 0, "524 passed; 0 failed"; check → "tungsten check: no errors"; clippy and fmt → exit 0. `VENV just level-check` → exit 0, "no drift: 24 families, 5483 files and 3114 entries hold", "tungsten check: no errors", "Ran 44 tests in 73.366s", "OK". `just repo-check` → exit 0, "Repository QA: 0 error(s), 33 note(s)", "8 passed; 0 failed". Count 19,116 (+98); the step's Rust 109 lines (98 in `features/level/`, 11 in `game.rs` and `save.rs`), under the 120; its data 56 JSON lines, 51 new (the room, the tileset, three prefabs) and 5 in `level.json`. The guard routine: before the write, `pit` 4,736,315 → 4,738,715 and `play` 102,379,057 → 102,433,649 allocated bytes, both allocation counts unmoved; the cause the door: with its place hidden in the built map, both guards read the old pins; the write run → exit 0; two clean runs → exit 0, and two more after the review's fix; the pit's floors held (its test passes); the crossings' pin (`areas.rs`) unmoved, its tests passing. Review (medium, 7 findings): (1) fixed: the first `spawn_placed` took every classless place named after a prefab, so the map's `crate`, `keg` and stone markers would have spawned bare twins; now only `prefab.<id>` names; (2) stands: with `WorldBounds` out to the rooms, a body past the east wall's top falls to the kill row rather than ending at the side, a later death and a later cull; follow-up: a fall rule over the map's and the rooms' boxes; (3) stands, a follow-up: lightning cast in a room strikes its ceiling, `bolt_end` casting down from `WorldBounds`' top (`features/lightning/`, outside the list); the cellar holds no foe; (4) stands: `Areas::current` stays `cellar` after a run ends inside it, until the next travel, since the driver has no reset; a probe (a New Game after quitting inside) traveled to the cellar as usual, its keepsake back, and nothing in 01 reads `current` or `AreaChanged.from`; engine follow-up: forget `current` at a run's end; (5) stands: a change in flight at gameplay's exit goes on; a probe (a New Game started mid-change) saw no panic, one exit, the clock's loading lifted and the new run's player landed in the cellar; the pause's quit asks first, which outlasts the change's half second; engine follow-up: cancel a change at a run's end; (6) stands: a room that fails to start leaves the player in the gap, only after a later build's content change or a bad record, a migration out of this step; (7) stands (nit): the new place renumbers the later places' Tiled IDs; places are the map's last layer, read by name. | this plan |
| 12 | 2026-12-11 | done | The lamplighter: the prefab `lamplighter`, an `interactable` "Talk" (radius 64) with no body, its sprite a stand-in (`ex10_player_idle_1_left` tinted `[200, 140, 90]`, z 9), at the map place `prefab.lamplighter` (210.25, 61.546875), its feet on the cleft's floor east of the door, spawned by Step 11's `spawn_placed` with no new Rust. `speakers/lamplighter` ("Lamplighter", pace 40). `dialogue/lamplighter`: its start a `branch` on the listener's quest, done to `thanks`, at `found` to `return`, under way to `reminder`, a lantern already held to `spotted`, else `greet`; `greet`'s two lines and one choice, "I'll bring it up." (a `quest` `start` on the listener, to `accepted`) or "Not tonight." (`back`, to `declined`); `return` takes the keepsake, gives two health draughts and advances the quest twice, finishing it at `returned`; `spotted` starts and advances it, then goes on to `return`. `quests/lost_lantern`: `asked` (its objective the satchel holding `keepsake`, next `found`), `found` (next `returned`), `returned`; held by the player, the kit adding its `Quests` on the start, so `player.json` stays. `ui/dialogue.json`: 03's box on 01's `wide_width` and spacing tokens. `StoryUiPlugin` after `ItemsUiPlugin`; no `journal` screen, since the plugin starts without one (Q13's default). The talk's trigger, a deviation with its reason: the lamplighter's own `interacted` cue raises the game flag `lamplighter.called`, and a rule in `cue_rules/story.json` clears it and starts the talk; a rule picks out its subject only by a declared tag (`data/tags/`, in no step's list), so the flag marks the lamplighter's press, and Step 13, whose list holds neither the prefab nor the dialogue, can put the intro before the talk with rules alone. The builds → exit 0: the first "content: wrote 5 of 280 files; changed 5 of 284 entries", "level: wrote 1 of 203 files; changed 0 of 194 entries"; the last, after the review's fixes, "content: wrote 1 of 281 files; changed 0 of 285 entries"; each "tungsten check: no errors". `cargo test -p example-01-platformer --locked --test game story::` → exit 0, "7 passed; 0 failed": `talking_shows_the_greeting` (the `dialogue` screen on top, node `greet` and its first line, the call flag cleared), `declining_starts_no_quest`, `accepting_starts_the_lost_lantern_and_a_talk_reminds`, `taking_the_lantern_in_the_cellar_reads_found`, `the_return_takes_the_lantern_for_two_draughts_and_reads_returned` (out of the cellar through `areas::leave` first, then the lantern gone, two draughts more, the quest done at `returned`, and the next talk's `thanks`), `a_lantern_taken_first_goes_back_at_the_first_talk`, `the_quest_keeps_through_a_save` (at `asked` after the load, and the talk's reminder); each runs with the manifest's sprites registered, as `tomes.rs` does, since headless the kit reads a bodiless sprite's centre at its top-left. `tests/game/main.rs` joins as a forced pin, for `mod story;` and its doc line; `tests/game/saves.rs` needed no change, the census already holding `Quests`. 01's checks, after the reviews' fixes: `cargo test -p example-01-platformer --locked` → exit 0, "531 passed; 0 failed"; `tungsten check` → "tungsten check: no errors"; clippy (`-D warnings`) and `cargo fmt --check` → exit 0; the guards twice → exit 0, "2 passed; 0 failed" each; `VENV just level-check` → exit 0, "no drift: 24 families, 5489 files and 3120 entries hold", "Ran 44 tests", "OK"; `just repo-check` → exit 0, "Repository QA: 0 error(s), 33 note(s)", "8 passed; 0 failed". Count 19,116 (+0); the step's Rust 2 lines (`game.rs`: the plugin's `use` and its registration); its data 135 new JSON lines (the speaker, the dialogue, the quest, the rule, the prefab and the screen) and 5 in `level.json`. Row 11's count corrected to the committed 19,116 (+98) and 109 lines: it was taken before that review's last edit. The guard routine: before the write, `pit` 36,820 → 36,660 allocations and 4,738,715 → 4,706,755 bytes, `play` 769,570 → 769,568 allocations and 102,433,649 → 102,608,903 bytes; the cause the lamplighter: with its place hidden in the built map both read the old pins (one entity more at the run's start moves the pit's storage growth out of its window); the write run → exit 0; two clean runs → exit 0, and again after each of the reviews' fixes; the pit's floors held. Reviews (medium, two rounds, 7 nits): fixed: the quest never finished (now two advances end it at `returned`, and the thanks reads `is: done`); a lantern taken before the first talk drew the greeting and needed a second talk (now `spotted` returns it at once); the return test never left the cellar (now `areas::leave` first); `main.rs`'s doc wrap. Stands: the flag and the rule for the talk, for the reason above; the forced pin and `saves.rs`, recorded here. | this plan |
| 13 | 2026-12-11 | done | The intro: `cutscenes/lamplighter_intro` (lock and skip on, their defaults): the camera's scripted pan over 1 s to `[13504, 3987]`, the lamplighter's centre, which the cutscene restates and `story`'s test holds; `wait: "all"`; the lamplighter's bark "Hoy! Over here, by the rock!" (2 s); a 2 s wait; the camera back to the courier on a follow rig blended over 1 s; a 1 s wait; a `cue` step setting the game flag `lamplighter.met`; then `talk` `lamplighter`. Neither camera step names a view height, so both keep the courier's zoom. `cue_rules/story.json`'s one rule becomes two on the lamplighter's `lamplighter.called`: with no `lamplighter.met`, clear the call and play the intro; with it, clear the call and talk. Filters are matched before any action runs, so one rule fires a press. Deviations, with their reasons: skip ends the intro without its talk, since the kit drops a skipped cutscene's talk steps and no rule hears a cutscene's end (no such cue event), but runs its `cue` step, so `met` is set and the next call talks at once (kit follow-up: a skip that keeps a closing talk, or a `cutscene_ended` occurrence); the pan out is a fixed point and the way back a fresh follow rig, since a camera blend runs only on a winner change and a follow step that re-targets the cutscene's follow rig cuts (kit follow-up: a follow pan, or a blended re-target); `met` comes from the intro's own step, not the rule, so a refused start or a save taken mid-intro plays it again, as §2.7 says. `shared.rs`: `pressed` and `just_pressed` read false while the running cutscene `locks()` (`locked`, read through `cutscene::running` and the `cutscenes` entry), so 01's casts, shots, reload, spell and summon picks, lantern, satchel and zoom wait out the lock as the kit's action input does. `features/run/mod.rs` joins as a forced pin, 2 lines, for the second review's two findings: the step brings 01's first game flag that outlives a press and its first cutscene, and no file in the list runs at a run's start or end. The run's start inserts empty `Flags`, beside its fresh `Cascades` and `Summon`: a New Game had kept `met`, where a load takes its save's. The run's end skips a running cutscene: a quit or a game over mid-intro had carried its rigs, its lock and its flag into the next run. Only the lamplighter's flags and the damage numbers' flag are game flags, and the damage numbers' is set again each step. The builds → exit 0: the first "23 families in 4 waves: wrote 2 files, removed 0, changed 1 entries", the last "wrote 1 files, removed 0, changed 0 entries", each "tungsten check: no errors". `cargo test -p example-01-platformer --locked --test game story::` → exit 0, "12 passed; 0 failed". The 7 earlier tests now wait out the intro at the first talk (`talk`, a bounded loop). The new ones: `the_first_talk_plays_the_intro_then_the_talk` (at a zoom of 1.25: the intro running and no talk, the bark, the view on the lamplighter's centre within 1 px at the courier's height, then `greet` as the intro's last step with `met` set, the view back within 1 px, and no jump once it ends with the talk); `the_second_talk_plays_no_intro` (no cutscene, `greet` at once); `a_cast_pressed_during_the_intro_casts_nothing` (no mana spent under the lock, then force push's 12.5 once a skip ends it); `a_skip_ends_the_intro_and_the_next_call_talks` (no cutscene, no talk, `met` set, the view back, then `greet` at once); `a_new_run_during_the_intro_ends_it_and_plays_it_afresh`. Probes, each with the file put back and `cmp` clean: with `HEAD`'s `shared.rs` the cast test fails, "left: 12.5 right: 0.0"; with `HEAD`'s `run/mod.rs` the new-run test fails, "ended with its run", left `Some("lamplighter_intro")`. 01's checks, after the reviews' fixes: `cargo test -p example-01-platformer --locked` → exit 0, "536 passed; 0 failed"; `tungsten check` → "tungsten check: no errors"; clippy (`-D warnings`) and `cargo fmt --check` → exit 0; the guards twice → exit 0, "2 passed; 0 failed" each; `VENV just level-check` → exit 0, "no drift: 24 families, 5490 files and 3121 entries hold", "Ran 44 tests", "OK"; `just repo-check` → exit 0, "Repository QA: 0 error(s), 33 note(s)", "8 passed; 0 failed". Count 19,118 (+2, `run/mod.rs`); the step's Rust 8 lines (`shared.rs` 228 → 234, `run/mod.rs` 140 → 142), under the 120; its data 20 JSON lines (the cutscene's 12 and the rules' 8 more). The guards: read-only → exit 0, "2 passed", with no write, before and after the forced pin; the pit's floors held. `docs/known-issues.md` gains A16's collision as 01 meets it: Esc during the intro skips it and opens the pause, the shell being the template's bytes; on a pad the skip is East and the pause Start. Reviews (medium, two rounds, 13 findings, 4 of them repeats). Fixed: the return's fixed view height of 1,152 against the player's `Zoom` (round 1; now neither camera step names one, and the first test runs at 1.25); a New Game keeping `met` and a running intro outliving its run (round 2, the forced pin); the cast test's exact zero (now "no more than 0", against regeneration). Stand: the Esc collision (both rounds), 8.5's, the shell being the template's bytes; the restated pan point (both rounds), which the first test holds within 1 px, so a moved place or resized art fails it by name; `locked` reading the `cutscenes` entry rather than the running copy (both rounds), which differ only under a hot reload mid-intro, the kit keeping its lock private (kit follow-up: a public read of the running cutscene's lock); saves from before the step replaying the intro (both rounds), since no release holds Step 12's quest, both steps being 0.123's; a first call lost while `play` refuses (a travel waiting, a room loading), which costs the press alone, the next playing it, the door being 240 px from the lamplighter. | this plan |
| 14 | 2026-12-11 | done | **The draws**, three subagents at once from 07:33 (items to 07:45, the keepsake to 07:49, the lamplighter to 08:03, and its fix 08:25–08:27). `items`: a builder, `generate.items_family`, drawing `draught(tonic)` (`DRAUGHT_TONICS`): a corked round flask, its tonic two thirds full in the HUD liquids' ramps, red and blue, rimmed right, outlined in `o`, no glow; `VENV … asset build items` → exit 0, "wrote 2 files", "tungsten check: no errors". The hand-made two, each written by a script under `target/e01-refresh/hand/` and entered by `asset add`: `sprites/hand/ex10_villager.aseprite` (4.9 KB; 64 px frames facing left, `idle` 4 at 260/200/260/200 ms and `talk` 2 at 200/180, an `anchor` slice at (31, 61), feet row 60) and `sprites/hand/ex10_keepsake.aseprite` (1,004 B; `icon` and `world`, 36×36, its anchor at (18, 36)), each `asset add` → exit 0 and `tungsten check` "no errors"; their manifest entries `expect` (`size`, `count`, `clips`, `feet`, `anchor`) and the derive recipes `normal_map: {"derive": "bevel"}`, the lamplighter's `emissive_mask: {"colors": ["#f67c28", "#ffc050"]}`, its wick's ember. **Before the owner:** `asset review items` rounds 1 and 2 → exit 0, "checks: 4 passed, 0 missed"; the look on round 2, `--look` → exit 0, "items: look: 2 read, 0 missed". The hand-made pieces are no family's items, so their look was read and not recorded: the keepsake no miss; the lamplighter's idle frame 3 a 2-pixel hole under the beard, filled (3 pixels, `asset add --replace` → exit 0; its script now refuses a frame with a hole), and its inner `o` lines a false alarm against `direction.md`'s "outlined once in o" (Follow-ups). Round 3 → exit 0, "scenes: 2 shot", "checks: 4 passed, 0 missed": the owner's first round. **The owner's rounds:** round 1 (review round 3), "looks good": accepted, the ember kept; `asset review items --notes` → exit 0, round 4. **The lock:** `items.json` loses `"lock": false`, `checks.json`'s `uses` gains `items`, and test_generate's brief branch goes, no brief left; the whole build → exit 0 in 61 s, "24 families in 4 waves: wrote 0 files, removed 0, changed 0 entries; 'assets/manifest.json' unchanged, 'tools/outputs.json' unchanged", "tungsten check: no errors"; `asset lock items` → exit 0, "items: locked 2 files (2026-12-11)"; the lock pin 20 → 21 families, 5,003 → 5,005 files: `cargo test -p tungsten-cli --locked lock` → exit 0, "14 passed"; `VENV just level-check` → exit 0, "no drift: 24 families, 5490 files and 3121 entries hold", "tungsten check: no errors", "Ran 44 tests in 76.140s" "OK". `/code-review medium`, 2 nits: the mana draught's left edge and underside share its darkest step: stands, the owner accepted the draughts as drawn and items is locked (the health draught's underside is its darkest step too); `items`' scenes show the hand-made two, which its checks don't hold: stands, a Later line (the scene hash). **01's family checks** (settings written, one `asset review … --no-scenes`, restored; `target/e01-refresh/checks/`): `tiles` on backdrops' 40 back-tile sets (`join` x) and its 7 strips' `wrap` → "103 passed, 0 missed"; `stand` on scenery's 62 standing and 13 hung pieces → "128 passed, 0 missed"; terrain's 46 side-seam sets → "103 passed, 105 missed", every miss a normal map's band, 35 sets, so terrain takes no `tiles`; the crates' and kegs' `stand` → 7 missed, 3 px over: both Later :226, as 8.16 found. `lit` under `AMBIENT` (0.62, 0.62, 0.57) and the player's light ((1, 0.43, 0.14) at 1.2 over 175 px, `at` the frame's middle), at 8.16's shares (clip 0.05, dark 0.5) → 8.16's misses (backdrops 232, balls 12, effects 9, player 120, props 12, scenery 171, stones 3, terrain 16, tomes 8). Skipped, the four kinds `D-340` names: the cave backs (`cave_*`), flames (`fire_*`), lava (`lava*`) and glows (embers, fire crystals, the fissure, geyser vents, lanterns). Each share set to what the family's remaining art holds to, rounded up to the next 0.05 over its floor: clip — balls 0.35 (the balls 0.33), player 0.1 (its warm pixels under its own light, 0.08), props 0.65 (the planks 0.61), scenery 0.35 (bones 0.32), tomes 0.25, else 0.05; dark — effects 0.7 (the scorch 0.66), scenery 0.95 (obsidian 0.90, the dark river 0.87), stones 0.7, terrain 0.6, else 0.5. `overlay` on effects' five veils with no opaque pixel (the halo, the hurt edge, the push dust's and the snowball burst's last frames) over `#000000`, `most` 95 (8.16 measured the burst's last frame at 93, the most of the five). The nine files (backdrops, balls, effects, player, props, scenery, stones, terrain, tomes) → `asset review` of all 24 families `--no-scenes` → exit 0, every family "0 missed", 1,357 passed; `VENV just level-check` again → exit 0, "no drift: 24 families, 5490 files and 3121 entries hold", "tungsten check: no errors", "Ran 44 tests in 72.708s" "OK"; `just repo-check` → exit 0, "Repository QA: 0 error(s), 33 note(s)"; `git diff --check` → exit 0. Later :226 keeps the misses; two Later lines added (a scene's hash over hand-made files, `render --screen` after a screen change). **The retake** (§2.9; `python3 -B scripts/asset-session.py --session dbdaee89`, once the owner's note was in): the main thread 1.68 active h (wall 6.39 h, the owner's note 5.1 h after the page), 191 calls, 158,795 output tokens, tools 3.2 min (the model's share 96.8 %), 11,760 characters written; with its subagents 575 calls, 683,210 output tokens, 116,987 characters, review scripts 0.0 % and other review files 0.0 %, 0 written by hand (the satchel's run script aside, a JSON under `target/`). First review page at 56.5 active min (60.1 from the start) after 98 main-thread calls and 82,541 output tokens; with the drawers and the look before it, 463 calls and 598,737 tokens (the drawers 387,722: items 79,747, the keepsake 103,634, the lamplighter 204,341; the look 128,474). Rounds: 1, its note "looks good". Against A30's (main thread only, one family, no look): 47.7 min, 128 calls and 271,448 tokens to its page, 5 hand-written review scripts, accepted in round 1. **Proposed: keep the trial** for a session of independent pieces: three pieces, two of them hand-made Aseprite files, drawn in 30 min of wall time at once (59 min of drawing end to end) and accepted in round 1 with no redraw, about 157k output tokens a piece before the look against A30's 271k for one family; its cost is each drawer's own reading of the direction and the tools. The owner's verdict (2026-12-11): keep, for Step 16 to record. Deviations: the files are `ex10_villager.aseprite` and `ex10_keepsake.aseprite`, since `asset add` names a copy by its ID; items' `assets` block gave way to `expect` keys once it had a builder; its scenes show the hand-made two beside the draughts, the review's one page for the three; no new `expect` field was needed (Later :221 unchanged); `tools/README.md:83-90` and `:98` still call items a brief, Step 16's docs. `just smoke` → exit 0, "example-01-platformer ... OK", "Benchmarks passed: 65/65" (the draughts' PNGs and the manifest's `aseprite` entries load; the art enters play at Step 15). Not run: `just check` (the close's). | `e01/tools/{generate.py,test_generate.py,outputs.json,locks.json}`, `e01/tools/families/{items,checks,backdrops,balls,effects,player,props,scenery,stones,terrain,tomes}.json`, `e01/assets/{manifest.json,sprites/icon_health_draught.png,sprites/icon_mana_draught.png}`, `e01/assets/sprites/hand/{ex10_villager,ex10_keepsake}.aseprite`, `tools/cli/src/tests/lock.rs`, `ROADMAP.md`, this plan |
| 15 | 2026-12-11 | done | The art in: `lamplighter.json`'s sprite `ex10_villager_0`, untinted, with `animation` `ex10_villager_idle` (its `talk` clip plays nowhere: Follow-ups); the keepsake prefab's sprite `ex10_keepsake_1` (`world`), its pickup's circle at [0, −18] from its foot (the circle [18, 18] put at the stand-in's corner) and its label at [0, −6] (was [18, −6]: the review's nit, centred over the narrow lantern); `item_bases/keepsake.json`'s icon `ex10_keepsake_0` (`icon`); the draughts already named the brief's IDs, drawn at Step 14. Placed by the feet (an anchor slice sits on the entity's point): the map place `prefab.lamplighter` (210.25, 61.546875) → (210, 63), the anchor (31, 61) on the cleft's floor (y 4,032), a cell west of the stand-in's column, where the map's large stone (`stones[0]`, x 211, z 12) stood in front of his legs (the stand-in stood behind it too); the cellar's keepsake (16, 8.4375) → (16.28125, 9), the anchor (18, 36) on the room's floor; the intro's pan [13504, 3987] → [13441, 4003], the lamplighter's drawn centre (his point less the anchor plus half the 64 px frame), which `story`'s test holds. From `examples/01_platformer`, `VENV … asset build content level` → exit 0, "content: wrote 5 of 282 files; changed 0 of 286 entries", "level: wrote 1 of 203 files; changed 0 of 194 entries", "tungsten check: no errors"; after the move west and the review, "wrote 1" each, "tungsten check: no errors". `rg -n 'ex10_player_idle_1_left' examples/01_platformer/tools/content` → exit 1; `rg -n 'ex10_icon_wisp' examples/01_platformer/tools/content` → exit 1. 01's checks: `cargo test -p example-01-platformer --locked` → exit 0, "536 passed; 0 failed"; `tungsten check` → exit 0, "tungsten check: no errors"; clippy (`-D warnings`) and `cargo fmt --check` → exit 0; `VENV just level-check` → exit 0, "no drift: 24 families, 5490 files and 3121 entries hold", "tungsten check: no errors", "Ran 44 tests in 72.812s", "OK". Count 19,118 (+0): no Rust in `src/`, `tests/` 27,645 (+15). The sheet: `cargo run -q --locked -p tungsten-cli -- render --sheet sprite:ex10_icon_health_draught,sprite:ex10_icon_mana_draught,sprite:ex10_keepsake_0,keepsake,lamplighter -o …` → exit 0, "tungsten run: 60 frames, 1 capture, 0 asserts: passed": `target/e01-refresh/step15/sheet.png` (the two draughts, the keepsake's icon, the keepsake with its label, the lamplighter; an anchored frame draws up from its caption, the sheet placing a sprite's corner), with `cave_mouth.png` (`render --after start_run --at 13440,3960 --view 288 --frame 120 --no-ui`: the lamplighter whole on the floor beside the stone) and `cellar_zoom.png` (`run --script step15/cellar_zoom.json` through the door: the lantern on the cellar's floor). Forced pins, each with its cause: `tests/game/guards/{pit,play}.json`, the guard routine: before the write `pit` 4,706,755 → 4,709,155 allocated bytes, `play` 769,568 → 769,569 allocations and 102,608,903 → 102,659,785 bytes; the cause the lamplighter's prefab alone, by variants with every other change in: the stand-in's sprite with no clip holds both pins; the drawn frame with no clip holds `pit` and reads `play` +2 allocations, +250 bytes; the idle clip brings the rest, about 42 bytes a frame over the tour's 1,200 (one more animated entity from the run's start); the write → exit 0, two clean runs → exit 0, the pit's floors held (`ball_pit::`, 6 passed); `tests/game/rooms.rs`, whose `take_keepsake` read the keepsake's point as its corner (the review's first finding). Review (medium, 4): fixed: `rooms.rs`'s `take_keepsake` and `story.rs`'s `take_lantern` stood the courier's centre on the floor's top once the keepsake's point became its foot (now its feet on the floor at the foot); `story.rs`'s `leave` landed the courier 93 px under the floor once the place became the lamplighter's feet (now a landing from the feet, as 01's exit makes one in `features/level/rooms.rs`); the label (above). Stands: the intro's point restated from the art's anchor and frame, Step 13's design, which `story`'s test holds and the README names. | `e01/tools/content/prefabs/{lamplighter,keepsake}.json`, `e01/tools/content/data/item_bases/keepsake.json`, `e01/tools/level.json`, `e01/tools/content/rooms/cellar.json`, `e01/tools/content/data/cutscenes/lamplighter_intro.json`, built outputs (content, level), `e01/tests/game/{story,rooms}.rs`, `e01/tests/game/guards/{pit,play}.json`, `e01/README.md`, this plan |
| 16 | 2026-12-11 | done | **The count, missed by 24:** `tokei examples/01_platformer/src/features -t Rust` → 19,118 code lines, not below 19,094 (+24); `src/` 23,077, `tests/` 27,645. Why, against §2.1's estimate of about −300 (its parts sum to −330): the cuts landed −85 where §2.1 counted −400, perception −50 (Step 4, est. −120), the walker −46 (Step 5, est. −260) and the tomes +11 (Step 8, est. −20); the pack (est. −60) was skipped on Q15's wedge, its trial reading +67, and hit-stop (0) on a cue rule's filter; the additions came to +109 against +130: the satchel +9, the cellar +98, the lamplighter 0 and the cutscene +2. No step left in the plan earns it back: Step 6 adds Rust and Step 7 none. The owner's call (2026-12-11): the close runs with this done-when recorded as missed by 24, the miss the perception's and the walker's estimates, −96 of −380. **The checks:** `just check` → exit 100 (271 s), "7159 tests run: 7158 passed, 1 failed": `tungsten-cli` `schema::tests::the_repositorys_screen_files_are_canonical`, "ui screen 'inventory' (…/assets/ui/game/inventory.json) is not canonical". The test holds every screen in 01's manifest to `ScreenFile::to_canonical`, and 01's own four (Step 10's `inventory`, `item_tooltip` and `cell_menu`, Step 12's `dialogue`) were copied verbatim from `tools/content/ui/` in hand-written form; the steps ran 01's suite, not the CLI's. Fixed in its own commit, files outside Step 16's list: the four sources rewritten in the canonical form (keys sorted, two-space indents, an array a line; each the same JSON value, compared by `json.loads`), `VENV … asset build content` → exit 0, "content: wrote 4 of 282 files; changed 0 of 286 entries", "'assets/manifest.json' unchanged, 'tools/outputs.json' unchanged", "tungsten check: no errors"; the test → "1 passed"; review skipped, a reformat with equal values. Then `just check` → exit 0 (110 s), "7159 tests run: 7159 passed, 75 skipped", its doctests with it. `VENV just level-check` → exit 0 (132 s) before the fix, "no drift: 24 families, 5490 files and 3121 entries hold", "tungsten check: no errors", "Ran 44 tests in 72.904s", "OK"; after it → exit 0 (131 s), "no drift: 24 families, 5490 files and 3121 entries hold", "Ran 44 tests in 74.127s", "OK". `just smoke` → exit 0 (49 s): 01, 02, 03 and the template "OK", "Benchmarks passed: 65/65", "Frame cap passed: 1/1". `just perf counters` → exit 0 (539 s): `gpu`, `gpu-throughput`, `template` and `e01-area-clearing` "ok" (`perf-runs/20261211T165147Z-counters/`, machine-local). **The demo**, from `examples/01_platformer`: `cargo run -q --locked -p tungsten-cli -- run --script target/e01-refresh/demo.json --report target/e01-refresh/report.json --user-dir target/e01-refresh/user` → exit 0, "tungsten run: 2215 frames, 11 captures, 2 asserts: passed" (run again after the fix and the check, the same probes and autosave). The script places the courier by the lamplighter and presses `interact` (the intro, then the greeting: `states` `["gameplay", "dialogue"]`), reads on with `ui_accept` and takes "I'll bring it up.", is placed at the door and presses `interact` (the cellar's `entry`, [29872, 483]), lands on the keepsake, leaves by the exit (back at the door, [13129, 3939]), talks again (`return`), pauses (its autosave) and opens the satchel (`states` `["gameplay", "inventory"]`, asserted); `log` 0 errors (asserted), 3 warnings, the courier's hurt frames on a lit sprite. Deviation: no probe reads a quest or a satchel (01's are `player`, `pit`, `pit_fire`, `pit_shock` and `area`, the engine's none), and a probe is new Rust outside the step's list, so the script adds `--user-dir` and the pause's autosave is read instead: `autosave_3.json`, schema 43, the player's `quests.lost_lantern` `{"stage": "returned", "status": "done"}` and the satchel `health_draught` ×3, no keepsake; the satchel's shot shows 3. The positions are a body's corner, so the drafts that stood the courier inside the floor or a rock's width east of the lamplighter took no talk. Found by the demo, in known issues: the hollow's bat bites the courier through the locked intro (100 → 30 over the quest; a draft that stood at the lamplighter without talking died); "E Talk" draws over the open talk (:55 updated); the greeting's second line runs past the box's edge. **The records:** `D-343` through the tungsten-decision skill, with `Amended by D-343` markers and index notes on `D-320`, `D-322`, `D-325` and `D-340`; §5.14's **Measured** line (`roadmap-redo.md`); `getting-started.md:114`, the trial kept; `docs/assets.md:40` (the hand-made two); 01's README (the cave mouth, the saved satchel, quests, flags and cellar); `tools/README.md` (`items` among the families, its brief paragraph and :98 replaced, the hand-made two, `content/`'s rooms, tilesets and canonical screens); known issues :55, :83 (schema 43, `to_44`), :137's cite and seven rows from the follow-ups and the demo; Later −2 (:143, :160; :226 already held only the misses) and +5 from the follow-ups (the cue filters, a speaker's clip, the cutscene skip's talk and blends, the driver's reset, the walker at a kinematic body with the pack's saved work); the Now line. Deviation: `docs/levels.md:72` (Step 3's follow-up, which named the close's docs; outside the step's list): the driver's origin and `areas::leave`. Citations repointed to `D-343`: `generate.py:968`, `tests/walker.rs:349`, `kit_recipes/platformer.rs:2872`, `:2916`. The venv deleted: `python3 -c "import shutil; shutil.rmtree('target/e01-venv')"` → exit 0. `just repo-check` → exit 0, "Repository QA: 0 error(s), 33 note(s)", "8 passed; 0 failed", the plan still in the tree; `just ctx` → exit 0, "Agent context checks: OK", "self-test: OK"; `git diff --check` → exit 0. | `e01/tools/content/ui/*.json`, `e01/assets/ui/game/*.json` (the fix), `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/plans/roadmap-redo.md`, `docs/getting-started.md`, `docs/assets.md`, `docs/known-issues.md`, `docs/levels.md`, `e01/README.md`, `e01/tools/README.md`, `e01/tools/generate.py`, `crates/tungsten-kit/src/tests/walker.rs`, `crates/tungsten/src/tests/kit_recipes/platformer.rs`, `ROADMAP.md`, this plan (deleted) |

## Follow-ups

- `docs/levels.md:72` places the areas driver's rooms at `(0, 0)` and names neither `AreasPlugin::origin` nor `areas::leave` (Step 3's review): the close's docs take it.
- `docs/known-issues.md:83` reads the map's loose props in a schema 41 save and names a `to_42` that would drop them; schema 42 is the sight's now (Step 4) and 43 the walkers' refused tags (Step 5): the close's docs take it.
- `DESIGN.md:5` names "walkers that step over balls"; since Step 5 a strider's hop walks them on into balls, which they shove: the release's DESIGN refresh takes it.
- The kit's walker walks into a kinematic body it reads as clear, another walker or the player, and its controller stops it there with `blocked` never set (A5). Step 6, skipped on Q15, wedged two pack goblins on one floor. The kit fix is a walker that hops or waits at a kinematic body in its way, or ends its goal `blocked` there. Then a later run can take Step 6 from its saved work (`target/e01-step6-pack.*`, this machine).
- A cue rule filters its subject's tags only, so `damaged` can't take the player's hits alone (Step 7, skipped). Over every struck enemy, hit-stop lost lava's bitten foes in the basin, not thrown out, and stopped the troll's healing. The kit fix is a rule's filter over the event's other entity, such as `other: { "all": ["team.player"] }`; a spell's hit names its caster as its source. Then a later run can take Step 7 as written, the rule naming the player.
- Step 11's review: with `WorldBounds` out to the rooms, a body past the map's east wall falls to the kill row rather than ending at the side (a fall rule over the map's and the rooms' boxes); lightning cast in a room strikes its ceiling, `bolt_end` casting down from `WorldBounds`' top (`features/lightning/`); the areas driver keeps `Areas::current` and a change in flight past a run's end (engine: forget `current` and cancel a change at a run's end).
- Step 12: a cue rule names its subject only by a declared tag, so the lamplighter's press reaches the rules through its own cue's game flag `lamplighter.called`. The kit fix is a rule's filter by the subject's prefab, beside Step 7's over the other entity.
- Step 13: the kit drops a skipped cutscene's talk steps and no rule hears a cutscene end, so a skipped intro ends with no talk (a skip that keeps a closing talk, or a `cutscene_ended` occurrence); a camera blend runs only on a winner change, so the intro pans out to a fixed point, the lamplighter's centre restated, and back on a fresh follow rig (a follow pan, or a blended re-target); 01 reads a cutscene's lock from its `cutscenes` entry and ends a run's cutscene by its skip (a public read of the running cutscene's lock, and an end without its steps). The Esc collision is in known issues, 8.5's.
- Step 14: `tools/direction.md`'s "the whole outlined once in o" reads as an outer line alone, while the accepted figures hold inner `o` lines (the wizard 188 of his 480 `o` pixels inside the figure, the goblin 115 of 300, the troll 248 of 740), so the look read the lamplighter's as a miss; a wording fix in 01's direction file, outside this plan's lists. The satchel's cell draws its icon low and its tooltip covers half of it (Step 10's screen, `tools/content/ui/`), seen on the draught's still (`target/e01-refresh/review/satchel.png`).
- Step 15: the lamplighter's `talk` clip plays nowhere, since the kit marks no speaker while a talk runs and no cue hears a talk start (a speaker's tag or clip while it talks). In the cellar the game's view (1,152 px tall at the render's 1280×720, zoom 0.625) outgrows the room (1,280×640), so the night sky shows beside it (`target/e01-refresh/step15/cellar.png`; 8.5's tuning: a room's zoom, or a room the view's size).
