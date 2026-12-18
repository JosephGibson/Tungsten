# Sexton's home and walking skeleton (`sexton` step 1) — in progress

- **status:** in progress
- **goal:** Give Sexton its home and a walking skeleton (the roadmap's Step 1): `examples/04_sexton` copied from the template by `tungsten new` and made a workspace member the repository's lists know; the game's own rules in its `AGENTS.md`; the sample replaced by one isometric town spawned as the game's own room under a fixed floors table, the Sexton as a `sim`, `stats` and `body` holder under `action_input` with no mind, WASD and click-to-move, 15 placeholder people, one site room through the areas driver and back; and the roadmap's four probes, kept as five tests (the carry probe split: under the view, and home from the site).
- **non-goals:**
  - Any engine, kit, template or tool change: no file under `crates/`, `templates/`, `tools/` or `api/` moves. A probe that finds a gap records it for the step its row names (§2.6); it is not fixed here.
  - Needs, schedules, fuels, the HUD, corruption, the law, the notebook, skills, a generated site, art past placeholders, the pad and aim (Steps 2–10's).
  - Shipping the game (roadmap Q8: not shipped until Step 22).
  - A dev-profile line, lints or a `[lib]`/`[[bin]]` name of its own for 04 (Q5).
  - Teaching `just checks`, smoke or check-repo about 04: they find examples by folder already (A4).
- **files to touch:**
  - Step 1: `examples/04_sexton/**` (new), `Cargo.toml`, `Cargo.lock`, `scripts/release.py`, `.github/workflows/release.yml`, `docs/plans/sexton/roadmap.md` (status), this plan.
  - Step 2: `examples/04_sexton/AGENTS.md`, `examples/04_sexton/CLAUDE.md`, this plan.
  - Step 3: `docs/LLM_INDEX.md`, `README.md`, `docs/validation.md`, `justfile`, `scripts/preflight.py`, `scripts/test-preflight.py`, `scripts/test-release.py`, `.claude/skills/tungsten-next/prompts.md`, this plan.
  - Step 4: `examples/04_sexton/**`, `docs/plans/sexton/roadmap.md` (the forced-change log's `Trip` row), this plan.
  - Step 5: `examples/04_sexton/**`, `docs/plans/sexton/roadmap.md` (the forced-change log, only for a probe that fails), this plan.
  - Step 6: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md` (the Now line, and Later for the driver's reset), `docs/known-issues.md` (only for a follow-up).
- **ordered steps:** (1) the copy; (2) the game's rules; (3) the repository's lists; (4) the skeleton; (5) the probes; (6) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the tests pass and `scripts/walk.json` walks the Sexton to the site and back, with the town's render linked; the roadmap's evidence row and any forced-change rows written; this plan deleted with its citations and `ROADMAP.md`'s Now line on Step 2's plan.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 1 of [its roadmap](roadmap.md), from [the concept](README.md) and `D-352`. Written 2026-12-17 at `b0dc3e6f`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- `D-352` builds Sexton, an isometric action RPG with a simulated town, in `examples/04_sexton` as the engine's proof before Phase 9. Its roadmap runs a step at a time; this is the first, and every later step builds on what it lands: the folder, the seam, the town as the game's own room, the trip, and four probes on premises the roadmap could not check on paper.
- The roadmap's §2.1 keeps the town loaded: it is the game's own room and sites are driver rooms at an origin, so townsfolk stay plain saved entities while the Sexton is out. The pattern is example 01's (`D-343`): its own map at the origin, `AreasPlugin::new(..).origin(..)` for rooms, `areas::leave` back (A10). Here the game's own space is a room from `World::spawn_room`, as the `house` fixture spawns one.
- One World holds one floors table, set by the last floored room spawned; the town's sets it and no other room gives one (A12).
- The probes (the roadmap's §1, "Unverified"): minds choosing in the kept town while a driver room is live (SX21); `travel` into a generated room (SX45); `carry` under the view (SX13); an NPC choosing a `meet` advert the Sexton carries (SX28). Each has a fallback in its row or stops for the owner (roadmap §6).
- The copy follows `docs/getting-started.md`'s "make the game yours" (`D-181`): the sample, its tests and assets go, and the seam (`src/game.rs`, `src/save.rs`) points at the game. `src/shell/` stays the template's bytes (`just repo-check`, A4).
- No engine change, no decision: the step is game code, data and the repository's lists.

## 1. Audit

Read at `b0dc3e6f` by three fresh-context audits (the repository's lists, the template's copy, the engine and kit parts), each span checked in the tree. The roadmap's A-rows are cited as "the roadmap's A3".

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | `tungsten new` refuses a name that does not start with a lowercase letter and names the package after the folder; it replaces `tungsten-template-basic`, `tungsten_template_basic` and `Tungsten template` in every text file, pins the engine by `git`/`tag = "v0.123.0"`, appends the workspace's `[profile.*]` tables and writes a `Cargo.lock` | `tools/cli/src/new.rs:98-102`, `:138-139`, `:171-173`, `:185-190`, `:197-206` |
| A2 | `tungsten check`'s engine gate compares versions only: a workspace path engine at the CLI's version passes | `tools/cli/src/cargo.rs:38-61` |
| A3 | The copy brings what no example keeps: `Cargo.lock`, `rust-toolchain.toml` (the root's bytes), `CLAUDE.md`, `AGENTS.md`, `.gitignore`, `build.rs`, `windows/`, `tools/toolkit/`, `tools/icon.py`, `tests/game/visual.rs` and `tests/fixtures/title.png`, and literal `version`, `edition`, `rust-version` and dependency versions; 01 takes them from the workspace, its dev-dependency `tungsten = { workspace = true, features = ["testing"] }` | `examples/01_platformer/Cargo.toml:2-22`, `templates/basic/Cargo.toml` |
| A4 | Root `members` is an explicit list; check-repo finds examples by folder (asset coverage, every `examples/*/src/shell` byte-equal to the template's with `assets/ui/screens/` and the masked shell theme, `--select-checks` mapping `examples/NN_name/` to `example-NN-name`); smoke runs every `^example-` package, from its folder when it holds a `tungsten.json`; `just repo-check`'s `manifests::` loads each such folder's manifest as its own root | `Cargo.toml:9-21`, `scripts/check-repo.py:76-81`, `:214-225`, `:575-578`, `scripts/smoke-examples.sh:26-36`, `:114-116`, `crates/tungsten-core/tests/integration/manifests.rs:41-56` |
| A5 | A member ships unless `NOT_SHIPPED` names it; `TITLES` must equal the shipped set; the workflow's `--exclude` list is untested, though the roadmap's A3 says `test-release.py` holds it | `scripts/release.py:135`, `scripts/test-release.py:879-880`, `.github/workflows/release.yml:142` |
| A6 | `docs/LLM_INDEX.md` is 12,281 of its 12,288 B; the path check skips a token with braces, so `a/{b,c}.rs` merges cost nothing in it | `scripts/check-agent-context.py:28`, `:88` |
| A7 | Preflight names its games explicitly: `GAMES`, `QUALIFIER`, the qualifier word map, `FEEDS`, the "01's names" group, and `c_quoted_in_01`'s two 01 globs | `scripts/preflight.py:50-58`, `:81`, `:240-247`, `:903`, `:1450-1462` |
| A8 | 01's checks are a recipe (`level-check`); `script-test` runs the template's `asset build --check`; tungsten-next's `step` row reads `docs/plans/<phase>.md` and a redo row | `justfile:96`, `:116-119`, `.claude/skills/tungsten-next/prompts.md:10` |
| A9 | The sample is `src/sample/` (`mod.rs`, `hud.rs`, `script.rs`), `tests/game/sample.rs` and `script.rs`, and the assets `docs/getting-started.md` lists; `main.rs`, `saves.rs`, `settings.rs`, `shell.rs` and `keys.rs` of the tests import it; `SaveGame::SCHEMA` is 5; `input.json` binds `shoot` to the left mouse button; the shell pushes the title and registers `start_run` | `docs/getting-started.md:36-43`, `templates/basic/src/lib.rs:1-9`, `src/game.rs:42-47`, `src/save.rs:17-38`, `tests/game/main.rs:27`, `src/shell/mod.rs:234-236`, `:262-266` |
| A10 | 01's level is a tilemap at the origin, not a room; its rooms enter through `AreasPlugin::new(scene).origin(ROOMS_AT)` and leave by `areas::leave`; a save continues in its room by `areas::start` after the restore | `examples/01_platformer/src/features/level/mod.rs:220-226`, `src/game.rs:101-102`, `features/level/rooms.rs:20`, `:58-61`, `src/save.rs:1409-1418` |
| A11 | A traveller must be global or unsaved; `start` enters at once and moves no one; `leave` lands on floor 0; the driver touches only its current room, and a change stops the game clock; `Areas.current` is unsaved; without an `AiDetail` resource every AI member is near | `crates/tungsten-kit/src/story/travel.rs:99-110`, `crates/tungsten/src/areas.rs:316-323`, `:365`, `:418-460`, `crates/tungsten-kit/src/ai/detail.rs:37-42` |
| A12 | The last floored room spawned sets the World's table; `insert_floors` refuses a different base; levels × base layers fit the 32 physics layers | `crates/tungsten-core/src/assets/room/spawn.rs:563-575`, `:648-659`, `crates/tungsten-core/src/floors.rs:60-64`, `:456-477`, `examples/03_fixtures/assets/rooms/house.json:5-14` |
| A13 | `action_input` writes the screen's axes as ground directions under the isometric view; `navigate` replaces a navigator's goal; `Navigator::set_on` switches it; the grid builds from the room's collision layers | `crates/tungsten-kit/src/intent/action_input.rs:35-38`, `crates/tungsten-kit/src/nav/navigator.rs:757-764`, `crates/tungsten-kit/src/nav/grid.rs:1-12`, `examples/03_fixtures/src/crypt.rs:205-214`, `:256-268` |
| A14 | A sim holder without a mind under `action_input`: the `scavenger` prefab; a game adds `SimPlugins::set()` itself | `crates/tungsten/tests/fixtures/kit/top_down/prefabs/scavenger.json`, `crates/tungsten/src/tests/kit_recipes/mod.rs:137-151` |
| A15 | `generate_rooms` registers `<prefix>_<local>` rooms from registered templates and spawns none; the driver spawns any registered room at its origin; no test travels into one | `crates/tungsten-core/src/assets/room/generate.rs:378-384`, `:554`, `crates/tungsten/src/areas.rs:563-566`, `crates/tungsten/src/tests/rooms.rs:573-601` |
| A16 | A character may carry a `meet` advert an NPC's mind takes; a host without a mind agrees | `crates/tungsten/src/tests/kit_recipes/top_down.rs:5376`, `crates/tungsten-kit/src/ai/meetings.rs:1-11`, `:40-62` |
| A17 | `carry` holds a body as a sensor at the carrier's point plus an offset that `Hold::faced` mirrors by the facing's ground x; no test carries under the view or across a room change, and `travel` moves one entity | `crates/tungsten-kit/src/motion/carry.rs:131-136`, `:275` |
| A18 | A continue spawns the rooms it shows, then `restore_world`; an area not loaded is kept for its entry | `crates/tungsten-core/src/save/world.rs:1225-1264`, `:1823-1830`, `examples/01_platformer/tests/game/rooms.rs:239` |
| A20 | The driver's `Areas` is the plugin's resource and outlives a run: only `leave` clears `current`, `start` sets it, and no call resets it, so a run ended in a room leaves the next run's `current` naming it; a gameplay state that owns `SaveState` drops the run's kept records at its exit, released before the next state enters; a replaced state's entities despawn at the frame's flush, after the next has entered, so the sample's exit strips every `Saved`; `despawn_room` takes only the room's own; Retry and Load reset the stack from gameplay | `crates/tungsten/src/areas.rs:181-187`, `:316-323`, `:365-376`, `:676-680`, `crates/tungsten/src/state.rs:859-878`, `templates/basic/src/sample/mod.rs:250-262`, `templates/basic/src/shell/mod.rs:306-325`, `templates/basic/src/shell/game_over.rs:88-93`, `crates/tungsten-core/src/assets/room/spawn.rs:800-806` |
| A19 | A run script moves the cursor to a ground point (`{"world": [x, y]}`), presses and releases actions, calls actions, reads probes and asserts; `render --at` holds the camera on a ground point, after `--after start_run`; exit 0 done, 1 a finding | `docs/getting-started.md:136`, `:153`, `tools/cli/src/args.rs:182-203`, `:289` |

## 2. Design

### 2.1 The copy

`tungsten new` makes `examples/sexton` (A1), renamed to `examples/04_sexton`, and the copy becomes a member as 01 is: package `example-04-sexton`, its `version`, `edition`, `rust-version` and dependencies from the workspace, the dev-dependency keeping `features = ["testing"]` (A3), `publish = false` kept, the appended profiles, `Cargo.lock` and `rust-toolchain.toml` gone. The crate's `sexton::` uses become `example_04_sexton::`. `tungsten.json` keeps `game.id` `sexton` (the user folder's name) and titles the window `Sexton`. `tests/game/visual.rs` and its `title.png` go at once: the title they pin no longer holds, and 01 keeps neither. `build.rs`, `windows/`, `tools/` and `.gitignore` stay, as the game's own repository will need them after 1.0. Until Step 4 the copy is the template's game under a new name, its tests passing as they are.

### 2.2 The game's rules

`examples/04_sexton/AGENTS.md` is rewritten to the game's own rules, short: what the game is (`D-352`) and that its concept and roadmap are in `docs/plans/sexton/` (the folder, so no file cites a plan by name); the concept's two fixed content lines; its original-IP list, every item; the roadmap's §2.2 (what goes where: a kit gap is a kit step with recipes in two genres, game systems stay here); §2.1's clocks (combat by the game second, sim stats by the world hour, a sim-owned stat changed only through the sim's delta); `src/shell/` the template's bytes, changed only through the template; tests and checks (`cargo test -p example-04-sexton`, `just sexton-check`). `CLAUDE.md` stays `@AGENTS.md`, so Claude loads the rules under the folder as it does the render crate's (Q1).

### 2.3 The repository's lists

- `Cargo.toml`'s `members` gains the folder after 03; `Cargo.lock` gains `example-04-sexton` and nothing else.
- Not shipped (Q8): `NOT_SHIPPED` and the workflow's `--exclude` name it; `scripts/test-release.py` gains `test_the_workflow_excludes_every_unshipped_member`, which reads the workflow's `--exclude` names and holds `NOT_SHIPPED` inside them (A5), its check also run on a text without the exclude, where it fails.
- `docs/LLM_INDEX.md` gains `| Sexton, the second game (`D-352`), from its folder | `examples/04_sexton/AGENTS.md`, `examples/04_sexton/src/{game,save}.rs` (the seam), `examples/04_sexton/tests/game/` |` and makes room by merging paths into braces in six rows (the release row's four `scripts/*.py` and its two preflight scripts, 03's three paths, 02's three, smoke's two, 01's `src/features/` and `src/shell/`), measured at 12,264 B; no row loses a path.
- `README.md` gains 04's run line under 01's; `docs/validation.md` a row: 04's source, data or families → `cargo test -p example-04-sexton --locked`, `just sexton-check`.
- `justfile`: `sexton-check` runs 04's `asset build --check` and `check`, as `level-check` does 01's; `script-test` gains 04's `asset build --check` beside the template's, since 04's families use the template's standard-library toolkit (Q4).
- Preflight learns 04 as it knows 01: `GAMES` (`04`, `04 shell`), `QUALIFIER` and the word map (`04's`, `04's shell`), `FEEDS`, an "04's names" group, and `c_quoted_in_01`'s globs over 04's `src/` and `assets/data/`, so a kit rename shows the game's data (A7); `test-preflight.py` gains one test that `04's` resolves under `examples/04_sexton/` and groups there.
- tungsten-next's `step` row reads `<the step's sources>`, filled from the phase plan: a redo row (`docs/plans/<phase>.md`'s Step `<k>`, `docs/plans/roadmap-redo.md`'s `<N>` row and the sections it cites), or Sexton's (`docs/plans/sexton/roadmap.md`'s Step `<N>`, the §1 rows it names and §2, and `docs/plans/sexton/README.md`), the roadmap's §2.7 prompt word for word (the roadmap's A9).

### 2.4 The skeleton

The sample goes as `docs/getting-started.md` lists it (A9): `src/sample/`, `tests/game/sample.rs`, `script.rs`, the sample's prefabs, data, animations, particles, sounds and sprites with their manifest and family entries, and `shoot`. Of the shell's tests, those that import the sample (`shell.rs`, `saves.rs`, `settings.rs`, `keys.rs`) go with it, as 01 keeps none: the shell is the template's bytes and the template's own suite tests it (Q7); `main.rs`'s helpers move to the Sexton, and `boot.rs`, `fit.rs` and `screens.rs` stay. `SaveGame::SCHEMA` counts on to 6.

- **Layout.** `src/features/`: `town/` (the gameplay state, the town's spawn, the floors check), `sexton/` (the Sexton's spawn, click-to-move, the `sexton` probe), `trip/` (the gate and the exit). `src/game.rs` registers `KitPlugins::set()`, `SimPlugins::set()` (A14), the shell, `AreasPlugin::new((SceneEntity { state_id: GAMEPLAY },)).origin(SITES_AT)` and the features; `gameplay(start)` is the town's state.
- **Rooms** (cells, as room JSON is; objects' `at` and places' `point` in cells). `town`: isometric, 48 × 48 cells of 32 px at the origin (Q3), a ground fill and a solid border, places `start` (a point), `gate` (a rect on one edge) and `gate_return` (a point beside it, outside the rect), and a `floors` table: base `["world"]`, levels −1, 1, 2 and 3 on `world_b1`, `world_1`, `world_2`, `world_3`, `above: "cut"`, the layers in the manifest's `physics_layers` as `house`'s are (A12). `site`: isometric, 24 × 24 cells, no `floors`, places `entry` (a point) and `exit` (a rect). Every room is isometric and only the town gives `floors`, which a test holds.
- **The town** is the game's own room: the gameplay state's entry despawns a live `town`, then `world.spawn_room("town", Vec2::ZERO, &(SceneEntity { state_id: GAMEPLAY },))`, keeping the gate's rect and the return point in a resource. Its 15 `person` objects are room-owned and saved with it. `SITES_AT` is `(4096, 0)`, clear of the town's ground (Q3).
- **The Sexton** is a global prefab, spawned at `town.start` on a new run and brought back by the restore on a continue: `team.player`, a circle body, `top_down_mover`, `action_input` on the four moves, a navigator off, `facing` snapping eight ways, `depth_sort`, `view_focus`, `camera_rig` following, `health` (the difficulty note reads its max, as the sample's does), `sim`, `stats` and `body` on a `humanoid` plan, and no mind (SX15; `scavenger` and the arpg `delver` are the shapes).
- **Movement** (SX1). WASD is data. Click-to-move is `crypt`'s: on `move_to`'s press (`input.json`'s left mouse, labelled "Walk to"), `cursor_to_world`, then `navigate(world, sexton, NavGoal::point(at))` and the navigator on; a WASD movement in `Intent`, the arrival, and `AreaChanged` turn it off, since an on navigator's steering outruns `Intent`.
- **The trip** (SX21, SX44). Where the Sexton is comes from the game's own `Trip { room: Option<String> }`, never `Areas::current()`, which outlives a run (A20): the gameplay state inserts it empty and owns it with `SaveState`, so both leave with the run; `AreaChanged`'s `to` sets it, and so does a continue's `start`. A `trip` system after the movers: in town (`Trip` none, `areas::changing` false) with the Sexton inside `gate`, `areas::travel(world, sexton, "site.entry")`; in `site` inside `exit`, `areas::leave(world, sexton, gate_return)`. The site's `exit` reads from the live room in world pixels. The gameplay state's exit despawns each room the run left live, the town and the site, as 01's `rooms::despawn` does, so the next run spawns them again, then removes `Saved` from every entity, as the template's `on_exit` does: a replaced run's entities, the global Sexton among them, live until the frame's flush, after the next run has entered and restored (A20). The driver keeping a stale `current` is a gap the game works around (`Trip`, about 30 lines): Step 4 adds its forced-change row, `worked around`, and the close a Later line for the umbrella's reset.
- **Saves** (SX44). `SaveGame { meta, world, room }`: `room` is `Trip`'s at the capture. A continue spawns the town, restores (A18), then `areas::start(world, room)` and sets `Trip` when `room` is set (A10).
- **Script.** The shell's `start_run` and the game's probe `sexton`: `{position: [x, y], room: Trip's room or null, floor}`. `scripts/walk.json` starts a run, clicks the gate's ground point, asserts the room is `site` once the change has run, clicks the exit, asserts no room and the Sexton within 8 px of `gate_return`; its frames are timed from a probe run.
- **Placeholders.** A family `tools/families/skeleton.json` with no builder lists the Sexton's, a person's, the site's and the tiles' sprites with their `expect` sizes, and `asset build` writes their placeholders (A9's `docs/getting-started.md`); `boot` and the shell's sounds stay as the template builds them.

### 2.5 The probes

Kept as `tests/game/probes.rs`, on the game's own data; the data they need lands with them in Step 5: a `townsfolk` mind whose considerations score a bench's `sit` advert and the Sexton's `greet` advert by distance (the `colonist` and `herald` shapes, A16), behaviours `sit` and `greet`, two `bench` objects in the town, the mind on the 15 people, a `greet` advert with `meet` on the Sexton, and a `remains` prefab placed as an object of the `site` room, so the site owns it as it will own the dead a fight leaves.

1. **`a_mind_chooses_in_the_kept_town_while_the_site_is_live`** (SX21): the Sexton travels to the site; a town-owned person then chooses a bench's `sit` and walks toward it while `Trip` names `site`; after the leave it is still the town's entity.
2. **`travel_enters_a_generated_room_and_leaves_it`** (SX45): the test's app registers a generator that copies the `site` template into one room (A15; `rooms.rs`'s `Pair`), generates it, travels the Sexton into its `entry`, and leaves to `gate_return`; the generator stays in the test.
3. **`the_sexton_carries_the_dead_under_the_view`** (SX13): in the site, the Sexton carries the site's `remains`; at each of the eight moves the held body sits at his point plus the hold's offset as `Hold::faced` gives it, still `carried_by` him.
4. **`the_dead_he_carries_from_the_site_reach_town`** (SX13, the roadmap's Step 4 "a dead body carried home"): the `remains` is saved and owned by `site` before the carry (its `Saved` area); carried through the exit's `leave`, it is live in town after the change, held beside him.
5. **`a_townsperson_chooses_the_sextons_meet_advert`** (SX28): beside a person, with no bench nearer, the person's mind takes the Sexton's `greet`; `meeting_of` gives the Sexton as host and the person as user, and the Sexton has no `Mind`.

### 2.6 A probe that fails

A probe fails only on the engine's behaviour, read in its source; a test's own mistake is fixed. A failed probe stays in `probes.rs` as `#[ignore = "probe: <what failed>; <the fallback>, Step <N>"]` with its assertion as written, and the roadmap's forced-change log gains its row (the finding, the row that forced it, the crate, `worked around` or `open`, the commit):

| Probe | Fallback | Takes it |
| --- | --- | --- |
| 1 (SX21) | The areas driver with residents, the town a driver room whose residents catch up (§2.1) | Step 2 gains the retired-resident gap |
| 2 (SX45) | None in the row | Stop (roadmap §6) |
| 3 (SX13) | Game Rust (~60 lines) holding the body by the view's facing | Step 4 |
| 4 (SX13) | Game Rust (~60 lines) taking the carried body out of the site before the leave and placing it in town held | Step 4 |
| 5 (SX28) | None in the row | Stop (roadmap §6) |

## 3. Steps

Every code step's done-when also holds `cargo fmt --all -- --check` → exit 0, `just check` → exit 0 and `just repo-check` → exit 0; none changes a public item. `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`; a `run --script` or `render` check needs a GPU and a display and runs locally. `LIST <names>` is `python3 -B -c "import subprocess as s,sys; o=s.run(['cargo','test','--locked','-q','-p','example-04-sexton','--test','game','--','--list'],capture_output=True,text=True).stdout; sys.exit(0 if all(n+': test' in o for n in sys.argv[1:]) else 1)" <names>`, exit 0 when each named test exists. Before each step, `just preflight docs/plans/sexton/home.md --step N` lists candidate files; a forced pin joins its step with its reason in the evidence row. A new file is undone with `python3 -c "import shutil; shutil.rmtree('<dir>')"` or `os.remove`.

### Step 1: The copy

- **Files:** `examples/04_sexton/**` (new), `Cargo.toml`, `Cargo.lock`, `scripts/release.py`, `.github/workflows/release.yml`, `docs/plans/sexton/roadmap.md`, this plan.
- **Change:** this plan's and the roadmap's `status: in progress`; `cargo run -q --locked -p tungsten-cli -- new examples/sexton` from the root, renamed `examples/04_sexton`; §2.1's `Cargo.toml`, deletions and renames; `tungsten.json`'s title; the root's `members`, then `cargo metadata --format-version 1 > /dev/null` (no `--locked`) to write the lock; `NOT_SHIPPED` and `--exclude example-04-sexton`; `cargo fmt --all`.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0; `CLI check` → exit 0; `rg -q 'git = |\[profile' examples/04_sexton/Cargo.toml; test $? -eq 1` → exit 0; `test ! -e examples/04_sexton/Cargo.lock -a ! -e examples/04_sexton/rust-toolchain.toml -a ! -e examples/04_sexton/tests/game/visual.rs` → exit 0; `python3 -B -c "import subprocess as s; b=lambda t:{x.strip() for x in t.split('[[package]]')[1:]}; a=b(s.run(['git','show','HEAD:Cargo.lock'],capture_output=True,text=True).stdout); n=b(open('Cargo.lock').read()); d=n-a; raise SystemExit(0 if a<=n and len(d)==1 and 'name = \"example-04-sexton\"' in d.pop() else 1)"` → exit 0, every package record of the last commit's lock unchanged and the game's the one added; `python3 -B scripts/test-release.py` → exit 0.
- **Commit:** `feat(sexton): copy the template as example 04`
- **Moves:** `Cargo.lock` (one package); the release's unshipped set.

### Step 2: The game's rules

- **Files:** `examples/04_sexton/AGENTS.md`, `examples/04_sexton/CLAUDE.md`, this plan.
- **Change:** §2.2's `AGENTS.md`; `CLAUDE.md` checked to be `@AGENTS.md` alone. Docs only.
- **Done-when:** `rg -q 'sexual violence' examples/04_sexton/AGENTS.md && rg -q 'never harmed, rendered or corrupted' examples/04_sexton/AGENTS.md && rg -q 'Warhammer' examples/04_sexton/AGENTS.md && rg -q 'D-352' examples/04_sexton/AGENTS.md` → exit 0; `rg -q 'src/sample|sample\.rs' examples/04_sexton/AGENTS.md; test $? -eq 1` → exit 0; `rg -q 'docs/plans/sexton/[a-z-]+\.md' examples/04_sexton; test $? -eq 1` → exit 0; `printf '@AGENTS.md\n' | cmp - examples/04_sexton/CLAUDE.md` → exit 0; `just repo-check` → exit 0.
- **Commit:** `docs(sexton): the game's own rules`
- **Moves:** none.

### Step 3: The repository's lists

- **Files:** `docs/LLM_INDEX.md`, `README.md`, `docs/validation.md`, `justfile`, `scripts/preflight.py`, `scripts/test-preflight.py`, `scripts/test-release.py`, `.claude/skills/tungsten-next/prompts.md`, this plan.
- **Change:** §2.3, after Step 1's `members` and release lists.
- **Done-when:** `just ctx` → exit 0; `rg -q 'examples/04_sexton/AGENTS.md' docs/LLM_INDEX.md` → exit 0; `just sexton-check` → exit 0; `python3 -B scripts/test-release.py -k unshipped` → exit 0, the new test `ok`; `python3 -B scripts/test-preflight.py` → exit 0; `just script-test` → exit 0; `rg -q 'docs/plans/sexton/roadmap.md.s Step' .claude/skills/tungsten-next/prompts.md` → exit 0; `rg -q '04_sexton' README.md docs/validation.md` → exit 0.
- **Commit:** `chore(repo): wire example 04 into the repository's lists`
- **Moves:** the LLM index's bytes (12,281 → about 12,264).

### Step 4: The skeleton

- **Files:** `examples/04_sexton/**`, `docs/plans/sexton/roadmap.md` (the forced-change log), this plan.
- **Change:** §2.4, in order: the sample and its tests out; the seam, rooms, prefabs, input and family; the town's state, the Sexton and movement; the trip and saves; the probe and `scripts/walk.json`; `README.md`'s sample lines rewritten to the skeleton; `asset build` for the placeholders. Tests in `tests/game/`: `skeleton.rs` (`the_manifest_loads_every_data_file`, `every_room_is_isometric_and_only_the_town_gives_floors`, `wasd_walks_the_sexton_along_the_ground_diagonal`, `a_click_walks_the_sexton_there_and_wasd_takes_over`, `fifteen_people_stand_in_the_town`) and `trip.rs` (`the_sexton_walks_through_the_gate_to_the_site_and_back`, `a_save_in_the_site_continues_there_and_one_after_the_trip_in_town`, and, straight from gameplay with no title frame between, after a run left in the site, `a_retry_after_a_run_left_in_the_site_starts_in_town` (`shell::start_run` with no save: the new run's `Trip` is empty, one Sexton holds a save identity, the gate travels) and `a_town_load_after_a_run_left_in_the_site_saves_no_room` (`shell::start_run` with a town save: the Sexton restored in town, a capture's `room` none)); the roadmap's forced-change log gains the `Trip` row (A20).
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0; `LIST skeleton::the_manifest_loads_every_data_file skeleton::every_room_is_isometric_and_only_the_town_gives_floors skeleton::wasd_walks_the_sexton_along_the_ground_diagonal skeleton::a_click_walks_the_sexton_there_and_wasd_takes_over skeleton::fifteen_people_stand_in_the_town trip::the_sexton_walks_through_the_gate_to_the_site_and_back trip::a_save_in_the_site_continues_there_and_one_after_the_trip_in_town trip::a_retry_after_a_run_left_in_the_site_starts_in_town trip::a_town_load_after_a_run_left_in_the_site_saves_no_room` → exit 0; `rg -q 'Trip' docs/plans/sexton/roadmap.md` → exit 0; `test ! -e examples/04_sexton/src/sample -a ! -e examples/04_sexton/tests/game/sample.rs` → exit 0; `rg -q 'sample::|mod sample' examples/04_sexton/src examples/04_sexton/tests; test $? -eq 1` → exit 0; `CLI check` → exit 0; `CLI asset build --check` → exit 0; `CLI run --script scripts/walk.json` → exit 0.
- **Commit:** `feat(sexton): a walking skeleton in an isometric town`
- **Moves:** the roadmap's forced-change log (the `Trip` row).

### Step 5: The probes

- **Files:** `examples/04_sexton/**`, `docs/plans/sexton/roadmap.md` (a failed probe's row only), this plan.
- **Change:** §2.5's data, then `tests/game/probes.rs`; a failed probe as §2.6 says.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, its summary's `ignored` count quoted (0, or one per forced-change row); `LIST probes::a_mind_chooses_in_the_kept_town_while_the_site_is_live probes::travel_enters_a_generated_room_and_leaves_it probes::the_sexton_carries_the_dead_under_the_view probes::the_dead_he_carries_from_the_site_reach_town probes::a_townsperson_chooses_the_sextons_meet_advert` → exit 0; `CLI check` → exit 0; `CLI run --script scripts/walk.json` → exit 0, with the people's minds on.
- **Commit:** `test(sexton): probe minds, generated travel, carry and meet`
- **Moves:** the roadmap's forced-change log, if a probe fails.

### Step 6: Close

- **Files:** this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `docs/known-issues.md` (a follow-up only).
- **Change:** the checks and the demo; the roadmap's evidence row for Step 1 (the probes' verdicts, the render's path) and its Step 1 `Plan:` line naming `home` as landed, so nothing cites this file; the driver's missing reset (A20) as one `ROADMAP.md` Later line naming the umbrella's smallest change; other follow-ups to known issues or Later; this plan deleted; `ROADMAP.md`'s Now line ending on Step 2's plan (kit: causes, the player's use, tiles that persist) as next.
- **Done-when:** after `mkdir -p target/sexton/home`: `cargo fmt --all -- --check`, `just check`, `just repo-check`, `just ctx`, `just script-test` and `just sexton-check` → exit 0; `just smoke > target/sexton/home/smoke.log 2>&1` → exit 0 and `rg -q 'example-04-sexton' target/sexton/home/smoke.log` → exit 0; `CLI run --script scripts/walk.json` → exit 0; `CLI render --after start_run --at 768,768 --frame 120 -o ../../target/sexton/home/town.png` → exit 0, the PNG linked in the evidence row; `git diff --quiet b0dc3e6f -- crates templates tools api examples/01_platformer examples/02_bench examples/03_fixtures` → exit 0; `test ! -e docs/plans/sexton/home.md` → exit 0; `rg -q 'sexton/home\.md' docs ROADMAP.md README.md AGENTS.md examples scripts .claude; test $? -eq 1` → exit 0.
- **Commit:** `docs: close home, sexton step 1 landed`
- **Ends with:** the commits, the evidence, what the owner should try (`cd examples/04_sexton && cargo run`: WASD and a click to walk the town, the gate to the site and back, a save there and a continue), the next prompt (the roadmap's §2.7 for Step 2).

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | The copy's `CLAUDE.md`, which the roadmap's item 1 removes | Kept as `@AGENTS.md`, so Claude reads the game's rules (its two fixed content lines among them) in the folder, as the render crate's pair does; no budget or check reads it |
| Q2 | Whether the skeleton's site is generated | No: an authored `site`; the generated room lives in probe 2 alone, and the roadmap's Step 4 makes the site generated |
| Q3 | Sizes | The town 48 × 48 cells of 32 px at the origin, the site 24 × 24, the driver's origin `(4096, 0)`; the render's `--at 768,768` is the town's centre |
| Q4 | Whether CI checks 04's families | Yes: `script-test` runs 04's `asset build --check` beside the template's; `tungsten check` stays in `sexton-check`, which builds the game |
| Q5 | A dev-profile line, lints or target names for 04 | None: `PROFILES` embeds the root's tables in every `tungsten new` copy, and 01 runs without lints for its copied shell |
| Q6 | The people's minds in Step 4 | None: they stand; the `townsfolk` mind lands with the probes that need it (Step 5) |
| Q7 | The template's shell tests | Those that import the sample go with it; `boot`, `fit` and `screens` stay |

## 5. Invariants

- **May move:** `Cargo.lock` (one package, Step 1); `NOT_SHIPPED` and the workflow's `--exclude` (Step 1); the LLM index's bytes (Step 3); the roadmap's status, evidence row and forced-change log (Steps 1, 4, 5, 6); `ROADMAP.md`'s Now line and one Later line (Step 6). Each new value goes in its step's evidence row.
- **Must not move:** any file under `crates/`, `templates/`, `tools/`, `api/`, `examples/01_platformer/`, `examples/02_bench/` or `examples/03_fixtures/`; 04's `src/shell/`, `assets/ui/screens/` and the shell theme's structure against the template's; every other package in `Cargo.lock`; the concept's two fixed content lines.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and continue with the steps that don't depend on it.
- The copy needs a template or CLI change to build, test or check: stop the step; it is the template's, not this plan's.
- A probe fails with no fallback in its row (§2.6): commit Step 5 with the probe ignored and its log row, stop before the close, and put the choice to the owner (roadmap §6).
- Any step needs a file under `crates/`, `templates/`, `tools/` or `api/`: stop the step and record the gap for the step its row names.

## 7. Critique

**Round 1.** gpt-6-astra through Codex at xhigh, `--repo`, 2026-12-17, read at `b0dc3e6f` with the working tree; a frugal round at a 68 % window (output cap 2000, a focus file capping 14 commands and naming the copy, the trip's mechanics, the probes and the done-when checks). Three findings, all right, all applied. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 193.1 s, tokens in 574186 (cached 516359), out 7369 (reasoning 4592), commands 14, output 169.2 KB (largest 34.3 KB), usage 5h 68% → 82%, week 11% → 13%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. `Areas::current()` outlives a run: only `leave` clears it, so after a run ended in the site a New Game or a town load keeps `current == "site"`, the gate's `current == None` test never holds and saves record the wrong room | `crates/tungsten/src/areas.rs:181-187`, `:316-323` (a restore clears only the announcements and a waiting leave), `:365-376`, `:676-680`; `templates/basic/src/sample/mod.rs:250-254` (`SaveState` leaves with the state, `Areas` does not) | Right | A20; §2.4's trip reads the game's own `Trip`, owned by the gameplay state, set by `AreaChanged` and a continue's `start`; the state's exit despawns the run's live rooms; Step 4 gains two same-app tests (a New Game and a town load after a run left in the site) and the forced-change log's `Trip` row; the close a Later line for the umbrella's reset |
| 1.2 | Medium. The carry probe's body was "spawned there" with no ownership: a global body survives the leave and passes, hiding that a site-owned corpse unloads with the site | `crates/tungsten-kit/src/motion/carry.rs:275-290` (no change of owner); `crates/tungsten/src/areas.rs:666-671` (the leave unloads the room) | Right | The `remains` is an object of the `site` room; the probe splits in two, `the_sexton_carries_the_dead_under_the_view` and `the_dead_he_carries_from_the_site_reach_town`, the second checking the body's `Saved` area is `site` before the carry; §2.6 gives each its fallback |
| 1.3 | Medium. Step 1's lock check compared package names, so a changed version, source or dependency of an existing package passed | The check's text; §5's "every other package in `Cargo.lock`" | Right | The check compares whole `[[package]]` records: the last commit's all present unchanged, one added, the game's; run on the tree (413 records, none differing) |

**Round 2**, the last. The same critic at xhigh, `--repo`, frugal (output cap 2000, a focus file capping 10 commands and naming round 1's three changes, none rejected), 2026-12-17, on this plan without §7 and the logs. It found the carry probes and the lock check sound and one defect in round 1's teardown, right, applied; no third round. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 137.4 s, tokens in 487680 (cached 440655), out 3920 (reasoning 1798), commands 8, output 125.9 KB (largest 63 KB), usage 5h 82% → 98%, week 13% → 15%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | Medium. Round 1's exit teardown despawns rooms and drops owned resources but keeps the global Sexton's `Saved` until the flush, so a Retry or a Load straight from gameplay restores beside the old run's save identities | `templates/basic/src/sample/mod.rs:256-262` (the exit strips every `Saved`), `crates/tungsten-core/src/save/world.rs:1140-1148` (identities by every live `Saved`), `crates/tungsten/src/state.rs:859-878` (a replace enters before the flush), `templates/basic/src/shell/game_over.rs:88-93` (Retry resets from game over) | Right | §2.4's exit strips every `Saved` after the room teardown, as the template's does; A20 gains the spans; Step 4's two same-app tests run straight from gameplay, a Retry and a Load by `shell::start_run`, the Retry also checking one Sexton holds a save identity |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-17 | done | `cargo test --locked -p example-04-sexton` → exit 0 (188 passed, 4 suites); `CLI check` → exit 0 (`tungsten check: no errors`); `rg -q 'git = \|\[profile' …; test $? -eq 1` → exit 0; `test ! -e …Cargo.lock -a ! -e …rust-toolchain.toml -a ! -e …visual.rs` → exit 0; the lock check → exit 0 (one record added, `example-04-sexton` 0.123.0 on `anyhow`, `log`, `serde`, `tungsten`); `python3 -B scripts/test-release.py` → exit 0 (55 OK); `cargo fmt --all -- --check` → exit 0; `just check` → exit 0 (nextest 7,446 run, 7,446 passed, 75 skipped); `just repo-check` → exit 0 (0 errors, 34 notes). Preflight: no pin or rule fired. `/code-review medium`: four nits; fixed the copied `AGENTS.md`'s `visual` line and the tests' temp prefix (`tungsten-sexton-`, as 01's `tungsten-platformer-`); stand: the template's `README.md` (Step 4 rewrites it) and the workspace `version` (§2.1, as 01's). Moves: `Cargo.lock` +1 package; `NOT_SHIPPED` and the workflow's `--exclude` gain `example-04-sexton` | `examples/04_sexton/`, `Cargo.toml`, `Cargo.lock`, `scripts/release.py`, `.github/workflows/release.yml` |
| 2 | 2026-12-17 | done | the four content `rg -q` → exit 0 (`sexual violence`, `never harmed, rendered or corrupted`, `Warhammer`, `D-352`); `rg -q 'src/sample\|sample\.rs' …AGENTS.md; test $? -eq 1` → exit 0; `rg -q 'docs/plans/sexton/[a-z-]+\.md' examples/04_sexton; test $? -eq 1` → exit 0; `printf '@AGENTS.md\n' \| cmp - examples/04_sexton/CLAUDE.md` → exit 0; `just repo-check` → exit 0 (0 errors, 34 notes); `just ctx` → exit 0. `AGENTS.md` 3,344 B, rules over the root's; docs only, no review | `examples/04_sexton/AGENTS.md` |
| 3 | 2026-12-17 | done | `just ctx` → exit 0; `rg -q 'examples/04_sexton/AGENTS.md' docs/LLM_INDEX.md` → exit 0; `just sexton-check` → exit 0 (`no drift: 3 families, 23 files and 23 entries hold`, `tungsten check: no errors`, 39 toolkit tests OK); `python3 -B scripts/test-release.py -k unshipped` → exit 0, `test_the_workflow_excludes_every_unshipped_member … ok`; `python3 -B scripts/test-preflight.py` → exit 0 (17 OK); `just script-test` → exit 0; `rg -q 'docs/plans/sexton/roadmap.md.s Step' …prompts.md` → exit 0, the Sexton fill equal to the roadmap's §2.7 prompt; `rg -q '04_sexton' README.md docs/validation.md` → exit 0; `cargo fmt --all -- --check` → exit 0; `just check` → exit 0 (7,446 run, 7,446 passed, 75 skipped); `just repo-check` → exit 0. Both new tests fail without their change (preflight's on a copy without `GAMES`' `04`; release's on each exclude dropped). Preflight: R15 fired on `` `members` gains``, 0 files. `/code-review medium`: two important, six nits. Fixed: 01's index note ("its shell copied from the template"), the release test read from the `--bins` build alone, `sexton-check` runs 04's toolkit tests as `level-check` does 01's. Stand: the brace merges skip the index's path check (the plan's A6; all 52 expanded paths exist; a follow-up), `just checks` leaving 04's `tools/` unclassified (`scripts/check-repo.py`, outside the list; a follow-up), the validation row's `scripts/` (Step 4 adds it), `FEEDS`' unused `04` (§2.3, for a later pin), README's `cd` lines (01's form). Moves: the LLM index 12,281 → 12,274 B | `docs/LLM_INDEX.md`, `README.md`, `docs/validation.md`, `justfile`, `scripts/{preflight,test-preflight,test-release}.py`, `.claude/skills/tungsten-next/prompts.md` |

## Follow-ups

- The LLM index's path check skips a token with braces (`scripts/check-agent-context.py:88`), so a path merged into braces, as Step 3's six merges did, is no longer checked to exist: `check_index_paths` expanding braces and checking each result (Step 3's review).
- `just checks` gives `UNCLASSIFIED` for 04's `tools/` (its families), where 01's route to `level-check`: `select_checks` in `scripts/check-repo.py` routing them to `just sexton-check` (Step 3's review; validation's row names the check meanwhile).
