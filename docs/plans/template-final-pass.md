# The template's final pass (8.5)

- **status:** in progress
- **goal:** Redo 8.5: the template on Phase 8's systems, proven in a fresh `tungsten new` copy.
  - Three scaffolds, `tungsten new feature <name>`, `new enemy <name>` and `new status <name>`, each write a working part with its test into the game in the current folder (§8's game-code row).
  - `tungsten engine` prints the engine's repository in Cargo's checkout: the first half of `D-312`'s verb, whose bytes pay for the template's new guidance lines.
  - §8's agent surface runs in a fresh copy, as a census (§2.7); 7.16's shipped guidance is checked as `D-312`(4) asks (§2.9).
  - Shell polish in the template and 01's byte copy: the pause key waits out a running cutscene.
  - The known issues that name 8.5 close: the interact prompt over an open talk, the template's rule for bodiless prefabs, and 01's four tunings from 8.4 (the cellar's view, the satchel's cell, the dialogue's wrap, the cave mouth's bat).
  - Done when a fresh agent on a `tungsten new` copy completes §8's five evaluation tasks with no engine patches: `D-291`'s harness, pass 3.
- **non-goals:**
  - A second sample, genre demos (the redo's Q6) or `tungsten new --genre` (1.x).
  - §8's surfaces no step built: `save dump`, `save diff`, `tungsten new screen`, the `ui` probe, a resolved-schedule dump (§2.7 names each; Later).
  - The managed index's refresh after an engine upgrade, the second half of `D-312`'s verb (Later :14).
  - Task guides as skills (Later :13): pass 3's counts decide at the close.
  - Story or items UI in the template: `StoryUiPlugin`, and default dialogue, journal, inventory and shop screens.
  - UI art: no step draws any, so §6 runs no session; the enemy scaffold's sprite is the placeholder `asset build` draws to its `expect`.
  - `AiDetail` in the template, an ambient for unlit sprites, and 8.6's tasks.
  - The paper designs' tasks (`copy.lw3`, `copy.sf1`, `copy.sf4`) and 01's five: pass 3 is §8's five on the copy.
  - A perf sitting or any speed claim.
- **files to touch:** by step; nothing outside these lists except a forced pin, which joins its step with its reason (§6). `e01/` is `examples/01_platformer/`. `H/` is `perf-runs/713g-eval/harness/` and `G/` is `perf-runs/716-guidance/demo/`: machine-local and ignored, as `target/` is. "Built outputs" are the files and manifest entries `asset build` writes for the families named.
  - Step 1: this plan, `crates/tungsten-kit/src/overlap/interact.rs`, `crates/tungsten-kit/src/tests/interact.rs`, `examples/01_platformer/tests/game/story.rs`, `docs/known-issues.md`
  - Step 2: `templates/basic/src/shell/mod.rs`, `templates/basic/tests/game/shell.rs`, `examples/01_platformer/src/shell/mod.rs`, `examples/01_platformer/tests/game/story.rs`, `docs/known-issues.md`
  - Step 3: `tools/cli/src/args.rs`, `tools/cli/src/main.rs`, `tools/cli/src/new.rs`, `tools/cli/src/scaffold.rs` (new), `tools/cli/src/scaffold/` (new: the texts), `tools/cli/src/tests/args.rs`, `tools/cli/src/tests/scaffold.rs` (new), `tools/cli/tests/cli.rs`, `api/tungsten-cli.txt`, `templates/basic/tests/game/sample.rs`, `scripts/template-check.sh`
  - Step 4: `tools/cli/src/args.rs`, `tools/cli/src/main.rs`, `tools/cli/src/cargo.rs`, `tools/cli/src/engine.rs` (new), `tools/cli/src/tests/args.rs`, `tools/cli/src/tests/engine.rs` (new), `tools/cli/tests/cli.rs`, `api/tungsten-cli.txt`, `scripts/template-check.sh`, `templates/basic/AGENTS.md`, `templates/basic/README.md`, `docs/getting-started.md`, `docs/agent-setup.md`, `docs/known-issues.md`; `scripts/check-agent-context.py` and `scripts/test-check-repo.py` only under Q5's fallback
  - Step 5: `examples/01_platformer/tools/content/ui/dialogue.json`, `examples/01_platformer/tools/content/ui/inventory.json`, `examples/01_platformer/tools/content/ui/item_tooltip.json`, built outputs (content), `examples/01_platformer/tests/game/story.rs`, `examples/01_platformer/tests/game/items.rs`, `docs/known-issues.md`
  - Step 6: `examples/01_platformer/src/features/level/systems.rs`, `examples/01_platformer/tools/level.json`, built outputs (level), `examples/01_platformer/tests/game/rooms.rs`, `examples/01_platformer/tests/game/camera.rs`, `examples/01_platformer/tests/game/story.rs`, `examples/01_platformer/tests/game/level.rs`, `examples/01_platformer/tests/game/enemies.rs`, `docs/known-issues.md`
  - Step 7: this plan, `docs/known-issues.md`; only within §2.7's bound, `templates/basic/src/sample/*.rs` or `crates/tungsten/src/script.rs` with `crates/tungsten/src/tests/script.rs`
  - Step 8: this plan; `perf-runs/713g-eval/harness/eval.py`, `perf-runs/713g-eval/harness/eval-2.py` (new), `perf-runs/713g-eval/harness/frame-copy-3.md` (new), `perf-runs/713g-eval/harness/briefs-3.json` (new)
  - Step 9: this plan; pass 3's records under `perf-runs/713g-eval/`
  - Step 10: this plan; `perf-runs/716-guidance/demo/demo.py`, `perf-runs/716-guidance/demo/version.sh`, `perf-runs/716-guidance/demo/frame-guide.md` (new), try 2's records
  - Step 11: this plan (§2.11, §2.12); the seams' fixes, only in `templates/basic/AGENTS.md`, `templates/basic/README.md`, `templates/basic/tools/README.md`, `docs/getting-started.md`, `docs/levels.md`, `docs/assets.md`, `docs/agent-setup.md` and the command line's messages (`tools/cli/src/*.rs`, `tools/cli/src/tests/*.rs`, `tools/cli/tests/cli.rs`, `api/tungsten-cli.txt`); `docs/known-issues.md`, `ROADMAP.md` (Later). With a task not `complete` (Q6): its fix's files under `crates/` (§6: at most 60 lines and a test); `perf-runs/713g-eval/harness/briefs-4.json` (new), `perf-runs/713g-eval/harness/frame-copy-4.md` (new) and pass 4's records under `perf-runs/713g-eval/`
  - Step 12: this plan (deleted), the files that cite it, `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/known-issues.md`
- **ordered steps:** (1) the interact prompt holds; (2) the pause waits out a cutscene; (3) the scaffolds; (4) `tungsten engine` and the guidance; (5) 01's dialogue and satchel; (6) 01's cellar view and the bat; (7) the surface census; (8) the evaluation's setup; (9) pass 3's five tasks; (10) the guidance check; (11) the seams; (12) close.
- **done-when:**
  - Every step's done-when passes, quoted in the evidence log.
  - Pass 3: each of §8's five tasks reads `complete`, final, with the engine export unchanged (no engine patches): each run's `scope_ok` true, its status empty and its HEAD setup's.
  - `just check`, `just template-check` and `VENV just level-check` pass, and the close's demo runs.
  - The plan is deleted with its citations, and the Now line reads 8.5 landed.

Item `phase-8`'s step 8.5 in [ROADMAP.md](../../ROADMAP.md), from [the roadmap redo](roadmap-redo.md)'s 8.5 row, its §8 and the known issues that name 8.5. Written 2026-12-11 at `5ada5ab9`. Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../operating-rules.md); this plan records only where it differs.

## Context digest

8.4 closed at `5ada5ab9` (`D-343`) and left 8.5 seven known issues; 8.6, the proof, runs the same evaluation harness next. 8.5's row: the template on Phase 8's systems in a fresh `tungsten new` copy, where §8's agent surface and the scaffolds work; 7.16's guidance (`D-312`) in it; shell polish carried into 01's byte copy; one sample, inside `D-181`'s budget (`D-199`: the shell at most 2,900 code lines and `src/` 3,400; 2,424 and 2,788 now). Done when a fresh agent completes §8's five tasks (an enemy, a room, a sound, a status with an interaction, a broken prefab fixed) with no engine patches.

"On Phase 8's systems" is the engine the copy builds on. The sample's premises are the evaluation's briefs and fixtures (`D-293`(4)), so it stays (Q2). Phase 8 reaches a new game through the kit catalogue the template's `AGENTS.md` already holds, the scaffolds, `tungsten engine` and the guide.

The evaluation is `D-291`'s protocol on its harness as `D-293` left it: pass 3, the copy only. The machine has moved under it: `target/713g-eval/` (pass 1's pinned Claude Code 2.1.327, the venv, the builds) and the week gate's `perf-runs/713-chain/spend.py` are gone, so pass 3 records a binary change and a new gate source (§2.8). `D-312`(4) asks this plan to weigh 7.16's frame, which names no doc path, against `D-293`(4)'s: the five keep `D-293`'s, and 7.16's demo reruns for the guidance (Q1).

`D-312` sent its verb for the checkout's paths to 8.5's scaffolds. Its print half lands here: the template's `AGENTS.md` sits at 13,309 of 13,312 B and needs the bytes the verb frees. The decision, `D-34[4]`, lands at the close.

## 1. Audit

Read at `5ada5ab9`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | The pause key opens pause whenever gameplay is on top and no transition runs, with no look at a cutscene; Escape is both `state_pause` and `ui_cancel` | `templates/basic/src/shell/mod.rs:741-744`, `templates/basic/input.json:7` |
| A2 | The umbrella's `cutscene_cancel` skips a running cutscene on a `ui_cancel` press (the engine's binding, Escape), in Update. `StoryUiPlugin` adds it with no prerequisite. 01 adds `ShellPlugin` before `StoryUiPlugin`, so `shell_frame` runs first there by order alone; 01's pause key is Escape and Start, with no P. The template registers no `StoryUiPlugin` | `crates/tungsten/src/story.rs:73-95,384-399`, `e01/src/game.rs:96-100`, `e01/input.json:29`, `templates/basic/tests/game/sample.rs:125-130` |
| A3 | `before_if_present` orders a system against a name only where that name is registered | `crates/tungsten-core/src/schedule.rs:190` |
| A4 | `interact_prompt` draws each interactor's focus prompt every frame. The focus is found on the fixed step, which a stopped clock skips, so the prompt stays over an open talk | `crates/tungsten-kit/src/overlap/interact.rs:706-766`; `Time::is_paused` and `is_held` at `crates/tungsten-core/src/time.rs:252,283`; `Dialogue::current` at `crates/tungsten-kit/src/story/runner.rs:274` |
| A5 | `tungsten new` takes one path; there is no scaffold and no verb for the checkout | `tools/cli/src/args.rs:768-774`, `api/tungsten-cli.txt` |
| A6 | Each CLI module includes its tests by `#[path = "tests/<name>.rs"]`; `asset add` plans and stages its writes, then checks the game | `tools/cli/src/new.rs:209-210`, `tools/cli/src/asset.rs:186-310` |
| A7 | A family file with no builder is a brief: `asset build` draws each entry's placeholder to its `expect` in Rust, writes its manifest entry and the inventory, then checks the game | `D-339` (Placeholders), `tools/cli/src/placeholder.rs`, `templates/basic/tools/families/sprites.json` |
| A8 | The template has no `src/features/`. `game::register` adds the kit, the shell, then `SamplePlugin`, one `app.add_plugin(` line each; `AGENTS.md` describes the features layout. Its tests' `harness()` and `start()` bring a run to gameplay | `templates/basic/src/game.rs:42-45`, `templates/basic/src/lib.rs`, `templates/basic/AGENTS.md:12`, `templates/basic/tests/game/main.rs:64,136-151` |
| A9 | The template's schedule snapshot is a bare `assert_eq!`, which a system a game adds fails (2 of 19 copy runs, Later :15); its `update:` line is `shell_frame, sample_frame`. A stage's sort keeps registration order between unconstrained systems | `templates/basic/tests/game/sample.rs:122-136`, `crates/tungsten-core/src/schedule.rs:6,420` |
| A10 | A system name registered twice fails the resolve, naming it; a component name another type holds panics at registration | `crates/tungsten-core/src/schedule.rs:351`, `crates/tungsten/src/app.rs:910-916` |
| A11 | `AGENTS.md` is 13,309 of 13,312 B and 58 of 100 lines. Its index's first bullet spells out `cargo metadata`; it names no scaffold and no rule for bodiless prefabs (known issues :60) | `scripts/check-agent-context.py:31`, `templates/basic/AGENTS.md` (`## The engine's files`) |
| A12 | The template's README links the guide on GitHub, which installs the command line, and says to read the guide "at the engine tag in `Cargo.toml`", the pointer `D-312` took out of `AGENTS.md` | `templates/basic/README.md:19` |
| A13 | `just template-check` covers `new`, `check`, the build, the tests, a smoke run, `describe`, a 30-frame `run --script`, `package`, the room flow, `asset add` and the asset families; no scaffold. `just check` leaves it out | `scripts/template-check.sh`, `justfile` (`check`) |
| A14 | §8's rows no step built: `save dump` and `save diff` (no verb, no function); `tungsten new screen` and the `ui` probe (Later :115); a resolved-schedule dump (`describe` resolves the schedule and prints none of it) | `api/tungsten-cli.txt`, `crates/tungsten/src/describe.rs:1-21`, `ROADMAP.md:115` |
| A15 | A window `run --script` holding `move_right` left the template's player at its start where the headless run walked it; unprobed since 7.9 | `docs/known-issues.md:79` |
| A16 | 01's dialogue line is a `label` in a column with no width, so a long line runs past the box | `e01/tools/content/ui/dialogue.json:16-40`, known issues :143 |
| A17 | 01's satchel cell is a 52 × 52 button holding its icon and its count (`align_items: center`), with the `item_tooltip` tooltip | `e01/tools/content/ui/inventory.json:25-46`, known issues :140 |
| A18 | `level_zoom` sets the rig's zoom to the player's `Zoom` and its bounds to the room's box, and never fits the zoom to the box. The rig's zoom multiplies its prefab's `view_height` view: the camera draws at the window's height over `view_height` (1,152), times the rig's zoom. The cellar is 20 × 10 tiles (1,280 × 640); the view at 1280 × 720 and rig zoom 1 (drawn at 0.625) is 2,048 × 1,152 | `e01/src/features/level/systems.rs:42-60`, `examples/01_platformer/assets/prefabs/player.json:37`, `crates/tungsten-core/src/camera.rs:650-667`, `e01/tools/content/rooms/cellar.json:4`, known issues :139 |
| A19 | `ravine bat c` waits at (209.5, 58), by the lamplighter's place (210, 63) and the cellar door (206.5, 63) | `e01/tools/level.json:98-107,10234-10239`, known issues :144 |
| A20 | The harness: `PLAN` names the rerun's plan; the copy frame forbids `tungsten new`, and the scan voids any `tungsten new`; the gate reads `perf-runs/713-chain/spend.py`, which is gone; `target/713g-eval/` is gone, with the binary later passes are checked against and the venv. Setup also warms 01 and makes the venv, and `base` always runs 01's half. `compare` walks the briefs `-p` loads, pass 1's by default, and `frame()` reads `frame-<kind>.md` for every pass. `launch` refuses a task whose `workspace` has not run. `check` reads the engine export's `git status` alone, not its HEAD, and the scan allows an edit under the export as it allows a read, so a committed engine change passes both | `H/eval.py:58-64,86-93,362-372,374-380,426-432,600,666-673,767,934-950,1051-1100,1336-1384`, `H/frame-copy.md` |
| A21 | 7.16's demo: `CLAUDE` names the 2.1.332 extension's binary, which is gone; `PLAN` names 7.16's plan, which setup unlinks from its export; its gate reads `spend.py` too. `frame()` takes a brief from `H/briefs.json` by its task ID, in `frame-copy.md`, which forbids `tungsten new`. `list` makes one Codex call. `version.sh` checks that the index names `cargo metadata`, `manifest_path` and `<root>/crates/tungsten/Cargo.toml` | `G/demo.py:31-45,112-118,236-282`, `G/version.sh:19-22` |
| A22 | Pass 2's copy counts, the base pass 3 compares with: enemy 72 turns, 9.8 min, USD 4.21; room 59, 7.6, 3.12; sound 35, 3.8, 1.47; status 77, 9.4, 3.88; prefab 18, 2.0, 0.65. Its seams end at EV-66 | `python3 -B H/eval.py compare 1 2`; `git show 48febc23^:docs/plans/phase-7.md` (EV-1 to EV-66) |
| A23 | The prefab fixture's two edits (`"asset_id": "enemy"` to `"enmy"`, `"max": 3,` to `30`) match `enemy_patrol.json` today | `H/fixtures/fixtures.json`, `templates/basic/assets/prefabs/enemy_patrol.json` |
| A24 | Records that name 8.5 besides the open findings: the limits at :155 (8.5's art), :176 (the pause gate) and :180 (`AiDetail`, "8.4's and 8.5's will", which 8.4 did not); Later :13, :14 and :15 | `docs/known-issues.md`, `ROADMAP.md` |

## 2. Design

### 2.1 The checks each step runs

- **Before a step:** `just preflight docs/plans/template-final-pass.md --step N`. A file it lists outside the step's list is read; one the step must change is a forced pin (§6).
- **A code step** (1 to 7, and 11 when it changes code): `cargo fmt --all -- --check` → exit 0; `cargo clippy -p <each touched package> --all-targets --locked -- -D warnings` → exit 0; the packages' tests. Then `/code-review medium` on the diff, each finding checked against the code and fixed, or recorded with its reason in the evidence row.
- **The template** (Steps 2 to 4): `cargo test -p tungsten-template-basic --locked` and `cargo test -p tungsten-cli --locked`, since `new` embeds the template. `just template-check` runs only in the release chain, so Steps 3, 4 and 12 run it.
- **The budget check:** `python3 -B -c "import json,subprocess as s;c=lambda p:json.loads(s.run(['tokei',p,'--output','json'],capture_output=True,text=True).stdout)['Total']['code'];a,b=c('templates/basic/src/shell'),c('templates/basic/src');print(a,b);raise SystemExit(a>2900 or b>3400)"` → exit 0, printing both counts (`D-199`'s caps).
- **The kit** (Step 1): `cargo test -p tungsten --locked --lib kit_recipes` → exit 0, with no digest line moved.
- **01's content** (Steps 5 and 6): VENV is a scratch venv, `python3 -m venv target/template-final-pass/venv` and `pip install -r examples/01_platformer/tools/requirements.txt`, put first on `PATH`; `VENV just level-check` → exit 0. The close deletes it.
- **Docs** (Steps 4, 11 and 12): `just ctx` and `just repo-check` → exit 0.
- An absence check is `rg -q '<pattern>' <paths>; test $? -eq 1`.

### 2.2 The scaffolds (Step 3)

**Forms.** `tungsten new <path>` keeps its meaning: one argument makes a game. Two make a part of the game in the current folder: `tungsten new feature <name>`, `tungsten new enemy <name>`, `tungsten new status <name>`. A lone `feature`, `enemy` or `status` is a usage error naming both forms; a game folder by one of those names is `tungsten new ./feature`. The help lists the three forms under `new`.

**Where.** The current folder holds `tungsten.json`, `Cargo.toml` and `assets/manifest.json`; a feature also needs `src/game.rs` and `src/lib.rs`. Otherwise the command exits 1, naming what is missing, and writes nothing.

**The name.** 1 to 64 of `[a-z0-9_]`, starting with a letter. It is no Rust keyword (new.rs's list), and none of the template's module names: `game`, `save`, `shell`, `sample`, `features`, `shared`, `lib`, `main`, `tests`. It is not taken in the game: its folder or files, its manifest ID, its tag. It binds no name in a file the scaffold adds a `mod` line to: a `mod` or `use` line's last name or `as` alias in `tests/game/main.rs` or `src/features/mod.rs` (`game_shell`, from `tests/game/main.rs:28`), or the package or a dependency `Cargo.toml` names, `-` read as `_` (`tungsten`, the game's own crate), or `std` or `core`, which a crate root's `mod` line would shadow. A refusal exits 1 naming the clash and writes nothing. A name the engine or kit registers (`door`, `zone`) fails the scaffold's own test at startup, naming the clash (A10), and the printout says so.

**Its tests.** Each scaffold's test starts a run through `tests/game/main.rs`'s `harness()` and `start()`, which the template ships (A8), so the game's own plugins and clock run under it. Without both, the scaffold refuses, naming them.

**One write set.** Each scaffold plans every file and edit, refuses before writing, then writes them all, as `asset add` does (A6), and prints each path and the next command. An edit keeps the file's line endings, LF or CRLF. Module lines go in rustfmt's order, so `cargo fmt --check` passes after it. The texts live in `tools/cli/src/scaffold/`, included at build; never in `templates/basic/`, which `new` copies whole. `<Name>` is the name in UpperCamelCase.

**`new feature <name>`** writes:
- `src/features/<name>/mod.rs`: `<Name>Plugin`, whose `build` registers the component `<name>` and adds the system `<name>_frame` in `Stage::Update`;
- `components.rs`: `<Name>`, a `Deserialize` component with one field, `seconds`;
- `systems.rs`: `frame`, which adds the game clock's `delta()` to each `<Name>`'s `seconds`;
- `src/features/mod.rs`: `pub mod <name>;`, the file made when missing;
- `src/lib.rs`: `pub mod features;` when missing;
- `src/game.rs`: `app.add_plugin(crate::features::<name>::<Name>Plugin);` after the last `app.add_plugin(` line in `register`; with none, a refusal that names the line to add;
- `tests/game/<name>.rs`: `<name>_counts_the_game_clock`, an entity with the component reading about a second after 60 frames at 1/60, with `mod <name>;` in `tests/game/main.rs`;
- `tests/game/sample.rs`: when it holds `const SCHEDULE` with one line starting `update: `, `, <name>_frame` joins that line's end, since the plugin added last runs its unconstrained Update system last (A9). Otherwise the printout names the snapshot to edit.

**`new enemy <name>`** writes:
- `assets/prefabs/<name>.json`: a still enemy in the sample's shape (A23's prefab less its motion): `team.enemy`, a kinematic circle body, `health` 3, `hurtbox`, `hit_flash`, and `contact_damage` 1 on `team.player` (without `status.spawning` when the game declares that tag); a `damaged` cue playing `hit` when the manifest has that sound;
- its `prefabs` entry in the manifest; `team.enemy` and `team.player` in the game's tags file when missing (as `new status` adds its tag);
- `tools/families/<name>.json`: a brief with no builder, the sprite `<name>` and its `expect` (32 × 32);
- `tests/game/<name>.rs`: `<name>_takes_three_hits`, spawned from its prefab and killed by three hits of 1, with its `mod` line.

Then it builds that family by `asset build`'s path (A7): the placeholder sprite, its manifest entry and the inventory, then `tungsten check`. A build that fails exits 1 and names the files already written and the command to rerun, `tungsten asset build <name>`. The printout names how to place one: `world.prepare_prefab("<name>", position).spawn(world)` where the run starts, or as a room's object.

**`new status <name>`** writes:
- `assets/data/effects/<name>.json`: `{ "duration": 3.0, "grant": ["status.<name>"] }`, in the shape of the sample's `spawn_grace.json`;
- its `data.effects.<name>` entry in the manifest;
- `status.<name>` in the game's tags file: the manifest's first `data.tags` entry, or `assets/data/tags.json` with its entry, made when the game has none;
- `tests/game/<name>.rs`: `<name>_grants_its_tag_for_three_seconds`, with its `mod` line.

Then it runs `tungsten check`.

**The snapshot's message.** The template's schedule test names its answer: a system the game adds moves the snapshot, and `left` is the resolved text to copy into `SCHEDULE`. This is Later :15's template half.

**Tests.**
- `tools/cli/src/tests/scaffold.rs`, on the embedded template copied into a temp folder, build skipped:
  - each scaffold's files and edits;
  - each refusal writing nothing, `game_shell`, `tungsten` and `std` among them;
  - a second run refusing;
  - CRLF kept;
  - module lines in rustfmt's order;
  - the snapshot's edit, and its absence when `tests/game/sample.rs` is gone.
- `tools/cli/src/tests/args.rs` and `tools/cli/tests/cli.rs`: the forms and the lone-word error.
- `just template-check` runs all three in its copy, then the copy's `cargo test` (the three tests listed `ok`), `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `tungsten check`.

### 2.3 `tungsten engine` and the guidance (Step 4)

**`tungsten engine`**, in a game's folder, reads `cargo metadata --format-version 1` (`cargo.rs` already reads it for the version check). It prints the root of the `tungsten` package's repository, its `manifest_path` less `crates/tungsten/Cargo.toml`, and exits 0. It exits 1 outside a game, on cargo's failure, or when no `tungsten` package's path ends so. A path pin (`just template-check`) prints the engine's repository; a Git pin prints Cargo's checkout at `Cargo.lock`'s revision.

**The template's `AGENTS.md`** (`D-312`(3)'s rule: one line every task needs):
- `## The engine's files` opens with `tungsten engine` in place of its `cargo metadata` sentence;
- the features bullet gains "`tungsten new feature <name>` writes one, with its test";
- the prefab and data-entry rules gain "`tungsten new enemy <name>` and `new status <name>` write an enemy's prefab or a status's effect, with a test";
- one rule from known issues :60: a prefab with no body spawns with a `Transform` and no `Position`, so code reads its point from `Transform`;
- rewording elsewhere until `just ctx` holds 13,312 B and 100 lines (Q5).

**The README** keeps its GitHub link, the install path for a reader without the command line, and in place of "at the engine tag in `Cargo.toml`" points a game's reader at the guide in the engine's checkout, which `tungsten engine` prints (A12). **The guide** gains a section on the scaffolds under its template chapter, and names `tungsten engine` where it says where the engine's files are. **`docs/agent-setup.md`**'s "Games made from the template" names the verb. Known issues :60 closes.

**Tests:** `tools/cli/src/tests/engine.rs` covers a metadata blob with a path pin, a Git checkout's pin, no `tungsten` package, and a path not ending in `crates/tungsten/Cargo.toml`. `just template-check` prints the verb's root in its copy and checks that it holds `docs/getting-started.md`.

### 2.4 The pause waits out a cutscene (Step 2)

`shell_frame`'s pause key opens pause only while `tungsten::kit::cutscene::running(world)` is `None`. `shell_frame` registers `.before_if_present(tungsten::story::CUTSCENE_CANCEL)`, so the press that skips a cutscene finds it still running, whatever order a game adds its plugins in (A2, A3). The focus-loss pause stays as it is: it opens once gameplay is back on top (`D-192`), and a cutscene does not block it. The template's resolved schedule does not move, since it registers no story UI. Without `StoryUiPlugin`, Escape neither skips nor pauses during a cutscene; the guide's cutscene paragraph says so.

**Tests:**
- `templates/basic/tests/game/shell.rs` builds its app with `StoryUiPlugin` added before `game::register`, so `cutscene_cancel` registers first and only the constraint puts `shell_frame` ahead of it (A2, A9). It plays a test cutscene, put in the `DataRegistry` as the umbrella's story tests do (`crates/tungsten/src/tests/story.rs:269`):
  - Escape skips it and opens no pause;
  - P opens no pause while it runs;
  - P opens pause once it has ended.
- `e01/tests/game/story.rs`: Escape during the lamplighter's intro skips it, and the top state stays gameplay (01 has no P).

01's `src/shell/mod.rs` takes the template's bytes. Known issues :137 closes, and the limit at :176 reads that the template's shell gates its pause.

### 2.5 The interact prompt (Step 1)

`interact_prompt` draws no prompt while the game clock stops (`Time::is_paused`, `is_held` or `is_editing`) or while a talk runs (`Dialogue::current` is `Some`). A held prompt keeps its built text, and it draws again on the first frame both have ended (A4).

**Tests:**
- `crates/tungsten-kit/src/tests/interact.rs`:
  - no prompt while the clock holds;
  - none while a talk runs;
  - the prompt back after both.
- `e01/tests/game/story.rs`: the lamplighter's prompt is gone while his talk is open, and back after it.

The recipes' digests hold: a world label is no saved value. Known issues :55 closes.

### 2.6 01's tunings (Steps 5 and 6)

- **The dialogue's wrap** (:143). The line's column in `dialogue.json` takes a `max_width` the box holds, so the label wraps. `story` checks the lamplighter's second greeting at 1280 × 720: the text node's rect lies inside the box. If a label does not wrap at its width (the engine's measure), the half stops, and the engine gap becomes a known issue.
- **The satchel's cell** (:140). The cell centres its icon, the count clear of it. The tooltip opens clear of the cell, if `item_tooltip.json` or the cell's `tooltip` can place it. `items` checks the icon's rect inside the cell, centred within 2 units, and the tooltip's rect off the icon's. If only the engine's popup places a tooltip (`crates/tungsten/src/screens/popup.rs`), that half becomes a known issue, and the icon's half lands.
- **The cellar's view** (:139, Q7). Inside a room, `level_zoom` raises the rig's zoom, the multiplier on its `view_height` view (A18), to the least at which that view fits the room's box: the larger of `view_height` over the box's height and `view_height` times the window's aspect (`WindowSize`, as `crates/tungsten/src/camera.rs:20-27` reads it) over the box's width. It never lowers the player's `Zoom`. At 1280 × 720 the view at 1 is 2,048 × 1,152, so the cellar (1,280 × 640) takes the larger of 1,152 / 640 = 1.8 and 2,048 / 1,280 = 1.6, 1.8, and shows no sky. `rooms` or `camera` checks the camera's visible rect inside the box at 1280 × 720.
- **The bat** (:144, Q8). A probe script walks the courier to the lamplighter and lets the intro run. It records each `Damaged` with its source's prefab, which names the bat (A19 suspects `ravine bat c`). That bat moves in `level.json` off the cave mouth, at least 12 tiles from the lamplighter's place, its name and order kept so save IDs hold, and `asset build level` writes the level. `story` checks the intro played out at the lamplighter: the courier's health stays whole. `level` and `enemies` keep any pin on the bat's place in step.

01's gameplay Rust grows by the zoom fit alone, at most 15 lines (§5).

### 2.7 The surface census (Step 7)

`target/template-final-pass/census.sh` makes a fresh copy, as `just template-check` does, with the step's CLI. In it, it runs each §8 surface that exists and prints one line each: the command, its exit, and the output line that shows it worked.
- `describe --json`: components, resolved prefabs, screens.
- `schema` for each format.
- `render --sheet` of the sample's prefabs, `render --screen title`, `render --at`.
- `run --script` in the window: a capture and an assert. The copy's `script` test runs the same script headless.
- `check --seeds 2`.
- `level new`, `apply`, `check`.
- `asset build --check`, `asset review sprites`.
- The three scaffolds, then `cargo test`.
- `tungsten engine`.
- A window script that holds `move_right` from frame 10 to 70 and probes the player's x (A15).

The kit's `explain` functions are no command; their recipes' tests are their check. The rows no step built (A14) are listed with their Later homes.

**Bound.** A built surface that fails in the copy becomes a known issue with its output. The census fixes only A15, and only when its probe finds the cause in the template's sample or the umbrella's script path (`crates/tungsten/src/script.rs`) and the fix is at most 60 lines with a test. Otherwise the probe's finding joins known issues :79.

### 2.8 Pass 3 (Steps 8 and 9)

`D-291`'s protocol, as `D-293` binds a later pass, with these changes, each recorded in `setup-3.json` or the evidence row:

- **Tasks:** `H/briefs-3.json` holds §8's five copy briefs (`copy.enemy`, `copy.room`, `copy.sound`, `copy.status`, `copy.prefab`) and the probe, their text byte for byte pass 1's. Every command run with `-p 3` walks these (`load_briefs`, A20), so `status`, `compare` and `seams` read the five. A23 shows the prefab fixture still applies.
- **The frame** (`H/frame-copy-3.md`, which `frame()` reads for pass 3 in place of `frame-copy.md`, as `load_briefs` prefers `briefs-3.json`): pass 1's, with one premise fix. "Never … or `tungsten new`" becomes "… or `tungsten new` to make a game", since `new` now also writes a game's parts. The scan voids a `tungsten new` unless its next word is `feature`, `enemy`, `status`, `-h` or `--help`.
- **The binary:** setup's own step, which copies the newest VS Code extension's binary to `target/713g-eval/bin/claude` (2.1.345 at writing), recorded with its version. From pass 3 the check against pass 1's binary and venv (`D-293`(2)) gives way: pass 1's 2.1.327 went with `target/713g-eval/` (A20).
- **The gate:** `~/.claude.json`'s `cachedUsageUtilization` (`utilization.seven_day.utilization_precise`, with its `fetchedAtMs`) in place of `spend.py`: under 90 %, with 30 GB free. The meter refreshes only when the owner runs `/usage`, so each launch records the fetch's age, and a reading of 60 % or more fetched over 24 h before a launch closes the gate.
- **The setup:** copy only. `setup` and `base` skip 01's half (its warm build, the venv, its checks and fixture) when the pass's briefs hold no `e01` task.
- **The harness:** `PLAN` names this plan (left out of the export), and `REREAD_RE` adds `template-final-pass` and "8\.5's (pass|evaluation)". For a copy task, `check` also reads the export's `git rev-parse HEAD`: its `scope_ok` needs both git calls to exit 0, the status empty, and the HEAD `setup-<pass>.json`'s `engine.commit`, each in `checks.json`'s `scope` (A20). Passes 1 and 2's `checks.json` stay as they are. Pass 2's script stays as `H/eval-2.py`, byte for byte, its SHA-256 in the evidence row, as `eval-1.py` holds pass 1's. Passes 1 and 2 stay as they are: `status -p 1` and `status -p 2` exit 0 before and after.
- **The run:** `setup -p 3`, `base -p 3` (the copy's tests pass at the base, it starts, and the prefab fixture fails the start and the suite), `probe -p 3`. Then the five, one at a time: `workspace <task> -p 3`, then `launch <task> -p 3` (checks, scan and archive included), a void's retry the same two with `-a 2` (A20); and two fresh verifiers a run (subagents at xhigh given the brief, the named test and the diff, never this plan), whose verdicts set it final.
- **The cost:** pass 2's five took 32.6 agent-minutes and USD 13.33 at API prices (A22). With setup, base, the probe, ten verifiers and the guidance check's two sessions, about 2 hours and a few percent of the week, from 11.5 % at writing. Disk: 153 GB free.

**Frame weighed** (`D-312`(4), Q1). The five keep `D-293`(4)'s frame. The binary already moves, so a new frame as well would leave no count comparable with passes 1 and 2. The question 7.16's frame answers, whether the shipped guidance leads an agent to the docs, is the guidance check's (§2.9). Pass 3 is read beside pass 2 by `compare 2 3`, with the binary and the scaffolds named beside the counts.

**Pass condition** (§8's 8.5 row): all five `complete` and final, and each run's `checks.json` reading `scope_ok` true: the engine export's status empty and its HEAD setup's engine commit.

**Pass 4** (Q6) inherits pass 3's: before `setup -p 4`, `briefs-3.json` and `frame-copy-3.md` are copied to `briefs-4.json` and `frame-copy-4.md`, byte for byte (each SHA-256 in the evidence row), so `-p 4` walks the five under pass 3's frame and its setup skips 01's half. It runs as pass 3 did, then `status -p 4 --set copy` and `compare 3 4 -p 4`. Its seams take a register of their own, `perf-runs/713g-eval/runs/4/seams.md`, in the plan's shape (its `### 2.11`, `### 2.12` and `## 3.` headings), its EV IDs going on from pass 3's last: `seams` reads every EV row of the file it checks, from `--first` without a gap, against one pass's logs (`H/eval.py:961-1003`), and each run's log IDs start again at 1. It is checked by `seams --check perf-runs/713g-eval/runs/4/seams.md -p 4 --first <the next EV>`; §2.11 names it, and Step 12 reads both registers.

### 2.9 The guidance check (Step 10)

7.16's `G/demo.py`, as try 2, at Step 8's base (`setup-3.json`'s engine base). Its changes (A21):
- `CLAUDE` is pass 3's binary, and `PLAN` names this plan.
- Its gate is §2.8's.
- Its frame is `G/frame-guide.md`, which `frame()` reads for try 2: 7.16's `frame-copy.md`, with §2.8's premise fix. Try 1's stays as it is.
- Its two tasks keep the IDs `copy.status` and `copy.room`, by which `frame()` finds their briefs; try 2's folders keep their logs and records apart from pass 3's.
- `version.sh`'s pointer check names `tungsten engine`, and its `root_of` runs the try's CLI's `tungsten engine` in the copy, with `cargo metadata`'s root as its cross-check. Step 4 takes the `cargo metadata` sentence out of the index.
- Its caps stay 7.16's (45 minutes, USD 15).

It runs `setup try-2 <base>`, then `list try-2` (one Claude Code and one Codex call) and `version.sh try-2`, then the two launches. Each session's reads are mined as 7.16's `reads-demo.md` were.

**Passes when:**
- `list` shows Claude Code and Codex both listing `AGENTS.md`;
- `version.sh` shows the index's pointer following the pin from A to B;
- each session reads an index target in the checkout before its first edit: the guide, `docs/levels.md`, `docs/assets.md`, the kit listing or the cookbook.

A session that misses the last is a guidance seam (§2.10), not a stop. Whether either session ran `tungsten engine` is counted.

### 2.10 Seams and their fixes (Step 11)

Each friction row of pass 3's five logs, and of the two guidance logs, is cited once. It is either a seam in §2.11 (EV-67 on, nine cells, one destination: `doc`, `8.5`, `8.6`, `Later`, `known-issues` or `env`), or an entry in §2.12 under an ID that already covers it. Rows are deduped against EV-1 to EV-66 (A22).

A fresh-context subagent merges the logs; the two verifiers check the merge.

A fix lands where the agent was looking (`D-312`(3)), in this step, only in the files Step 11 lists:
- a doc section;
- the template's `AGENTS.md` (within its budget) or READMEs;
- a command's message.

A rustdoc, kit or engine fix goes to Later or known issues, unless it kept a task from completing (§6). `task`-class guidance seams are counted for Later :13 at the close.

### 2.11 Seams

Written at Step 11 from `S/merged.md`, a fresh-context merge of the evaluation's last friction logs: pass 3's five copy runs (28 rows; all five verdicts `complete`) and try 2's two guidance runs (11 rows; both reported done). Each claim was read against the engine at `6da96068` (`git diff 6da96068 HEAD` touches `docs/plans/` alone) and deduped against EV-1–66 (`S/ev-1-66.md`, pass 2's `S/rerun-2.11-2.12.md`, pass 1's §2.11 at `9bc05f39`), `docs/known-issues.md`, `ROADMAP.md`'s Later and this pass's open `cargo fmt` follow-up. Paths: `W/runs/3/copy-<task>-a1/` a pass-3 run's workspace and `W/716/try-2/copy-<task>/` try 2's copy (`W` = `/home/joker/tungsten-eval`); `R/runs/3/copy.<task>/a1/` a pass-3 run's record and `R/harness/` its harness (`R` = `perf-runs/713g-eval`); `G/try-2/copy.<task>/` try 2's record (`G` = `perf-runs/716-guidance/demo`); `S/` this folder, `target/template-final-pass/seams`; a bare path the engine at the base. A run's call N is the Nth tool call of its one transcript (`transcripts/*.jsonl` in its record). Try 2 repeats the status and room tasks, so a seam both runs of one task met counts one task. Passes 1 and 2 cited two of these seams as genre-jam's J-4 and J-1 (`S/rerun-2.11-2.12.md` §2.12 #3 and #17), proposals for 7.11 that are unbuilt and that no known issue or Later line holds, so they are rows here: EV-67 and EV-70. Try 2's rows are cited as `try-2:status.<n>` and `try-2:room.<n>`, which `seams --check` leaves to the hand count. Both verifiers' corrections are taken (`S/verify-1.md`: EV-67 to EV-71, entries 1–4 and the citation table, 10 items, 5 confirmed, 5 corrected, 0 dropped; `S/verify-2.md`: EV-72 to EV-75, entries 5–8 and the classes, 8 items, 6 confirmed, 2 corrected, 0 dropped). Ranked by tasks hit, Lines, then Kind: 3 `doc`, 2 `8.5`, 2 `known-issues`, 2 `Later`; none at `8.6` or `env`.

7.16's classes (`S/merged.md` § Classes, held by `S/verify-2.md`): rows `none` 4 (EV-67, EV-69, EV-70, EV-75), `tool` 2 (EV-68, EV-71), `task` 2 (EV-72, EV-74), `item` 1 (EV-73), `rule` and `read` 0; the eight entries `none`.

| ID | Friction | Kind | Tasks | Evidence | Lines | Lacking | Fix | Destination |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| EV-67 | Every cargo command in a new game warns "profile package spec `example-01-platformer` in profile `dev` did not match any packages", and rtk's clippy summary counts it, "0 errors, 1 warnings" on a clean lint: `tungsten new` appends every `[profile.*]` table of the engine workspace's `Cargo.toml` to the game's, the one for 01's example among them. Four tasks' runs logged it and left it. The claims are half right: the template's own `Cargo.toml` holds no profile, `new` adds them; the pass-3 enemy run's "the shared build setup's" is wrong, the table sitting in the copy's own `Cargo.toml:35-36`, which one log cites as `:34-35` | bug | 4: copy.enemy.2, copy.sound.3, copy.prefab.2, try-2:status.4 | `W/runs/3/copy-enemy-a1/Cargo.toml:35-36` (`[profile.dev.package.example-01-platformer]`, `opt-level = 1`; `rg -n example-01-platformer` → `Cargo.toml:35` in all seven copies); `rg -c profile templates/basic/Cargo.toml` → none; `tools/cli/src/new.rs:195-207` (`pin` appends `embedded::PROFILES`), built from the workspace's `Cargo.toml` by `profiles` (`tools/cli/build.rs:102-109`, `:113-131`), the table at `Cargo.toml:120-121`; the pass-3 enemy run's call 55, `cargo clippy --all-targets -- -D warnings` → "cargo clippy: 0 errors, 1 warnings", and its call 56 under `rtk proxy` → the profile warning alone, exit 0 | - | Nowhere: `profiles` keeps every table (`tools/cli/build.rs:113-131`), `docs/getting-started.md:27` says `new` "adds the engine's build profiles", and the tests check the release and `"*"` tables alone (`tools/cli/src/tests/new.rs:61-62`) | `tools/cli/build.rs` keeps a `[profile.dev.package.<name>]` table only for `"*"`, `tungsten`, `tungsten-core` and `tungsten-kit`, with a test in `tools/cli/src/tests/new.rs` that a new game's `Cargo.toml` names no other package | known-issues |
| EV-68 | A feature with nothing to register, a room its run spawns or two patches, has no plugin by the template's rules, and all three runs knew it, each quoting `templates/basic/AGENTS.md:12` (EV-10's and EV-55's fixes reached them); but `tungsten new feature` always writes a plugin, a clock-counting component `<name>`, a `<name>_frame` system, its `src/game.rs` line, a schedule-snapshot edit and a test of the clock. Both room runs ran it and took most of it out by hand, keeping the test file and `mod.rs` as the spawn the gameplay state calls; the pass-3 status run read the command's help and wrote its feature by hand. The claims are right; try 2's log cites the rule as `AGENTS.md:13`, and it is `:12` | guessed | 2: copy.room.1, copy.status.5, try-2:room.1 | `tools/cli/src/scaffold.rs:406-497` (`feature`: `mod.rs`, `components.rs`, `systems.rs`, the plugin line, `<name>_frame` in the snapshot; its notes at `:486-494`); pass 3's room run's call 26 and try 2's call 25 ran it ("made src/features/room/components.rs … edited tests/game/sample.rs"); pass 3's status run's call 36 read `tungsten new feature --help`; the three plugin-less results, `W/runs/3/copy-room-a1/src/features/room/mod.rs`, `W/716/try-2/copy-room/src/features/room/mod.rs:1-42` and `W/runs/3/copy-status-a1/src/features/patches/mod.rs`, called from each `src/sample/mod.rs` (`:219`, `:219`, `:234`) | - | `templates/basic/AGENTS.md:12` and `docs/getting-started.md:333` hold the rule, and `docs/getting-started.md:49` what `new feature` writes; `feature`'s report notes the snapshot and the component's name alone (`tools/cli/src/scaffold.rs:486-494`) | A note in `feature`'s report (`tools/cli/src/scaffold.rs`, after `:494`) naming what a feature with nothing to register takes out; the runs' `--no-plugin` or `--spawn-only` flag is the larger fix | 8.5 |
| EV-69 | Pass 3's room run gave the player's `camera_rig` the room's box as `bounds`, (0, -24) to (1280, 744), three of the sample's camera tests failed, and it took the bounds out (about a minute). One failure is the engine's: a view wider than its bounds is pinned to the box's left edge, not centred on it, so in a 2560 × 1080 window (a view 1706.7 wide) the room sits flush left and the view's centre is x 853.3, not 640. The other two are the clamp working: a box no wider than the 1280-unit view leaves the camera nothing to follow or scroll. The bug claim is right; the run's count is half right: of the four sample tests it lists failed, one is the pin, two are the clamp and one is the room's walls (EV-70). Not the shake's known issue (`docs/known-issues.md:137`) | bug | 1: copy.room.3, copy.room.4 | `crates/tungsten-core/src/camera.rs:122-145` (`clamp_position`; `:136`, `max_x = (self.max.x - offset_max.x).max(min_x)`, so a box narrower than the view clamps both ways to its minimum); pass 3's room run's call 45: `the_camera_frames_the_play_space_at_every_window_size` → "[2560, 1080]: the view centred on [853.3333, 360.0]" (`templates/basic/tests/game/sample.rs:856-858`), `the_camera_follows_the_player` → "the camera moved with the player" (`:598`), `a_new_run_after_scrolling_starts_on_the_play_space` → "scrolled: [640.0, 360.0]" (`:895`) | - | `CameraRig::bounds`' doc, "The box the rig's view stays inside" (`crates/tungsten-core/src/camera.rs:470`, `api/tungsten-kit-components.txt:48`), and `docs/getting-started.md:319`, "`bounds` keeps a rig's view inside a box", say nothing of a view wider than its box; core's clamp tests take smaller views (`crates/tungsten-core/src/tests/camera.rs:134-143`, and `:261` in `nan_rotation_or_bounds_leave_the_position_unclamped`, an 800 × 600 view in a 1000 × 1000 box) | `clamp_position` centres the box on an axis the view overflows, with a test beside `bounds_clamp_pins_camera_to_world_rect` and the field's doc saying so | known-issues |
| EV-70 | A room walled at the origin broke three of the template's tests that assume an open field: two save tests restore the player at [7, 8] and [11, 12], inside the north-west wall, which the mover pushes out on load, and the sample's shot test's 760 px bolt ends at the west wall (54 steps against 68 to 74). Both room runs kept the tests and moved their points, as `templates/basic/AGENTS.md:11` asks of tests that read the sample: pass 3 to [47, 48] and [41, 42], renaming the shot test `…_ends_at_the_wall` and dropping its range check; try 2 to [107, 108] and [111, 112], firing from x 1200. The claims are right | guessed | 1: copy.room.5, try-2:room.2 | `templates/basic/tests/game/saves.rs:1071`, `:1076` ([7, 8]) and `:1143`, `:1165` ([11, 12]); `templates/basic/tests/game/sample.rs:1252-1276` (760 px at 640 px/s, `68..=74` steps); the failures at pass 3's room run's call 45 (`sample.rs:1276` "54 steps"; `saves.rs:1163`, left [35, 12]) and its call 58 (`saves.rs:1074`, left [31, 8]) and try 2's call 51 (left [31, 32] and [35, 28]); the moved points `W/runs/3/copy-room-a1/tests/game/saves.rs:1069`, `:1142` and `W/716/try-2/copy-room/tests/game/saves.rs:1071`, `:1143`; try 2's shot from x 1200 (`W/716/try-2/copy-room/tests/game/sample.rs:1256`) | - | `templates/basic/AGENTS.md:11` and `docs/getting-started.md:43` send a game to the tests that read the sample; nothing says the save tests' points sit where a border wall goes, and `ROADMAP.md:15`'s Later line on failures that name their answer covers other tests | The save tests' points moved clear of a one-cell border, [107, 108] and [111, 112] as try 2 has them (`templates/basic/tests/game/saves.rs`); the shot test goes with the sample | Later |
| EV-71 | An enemy and the feature that drives it cannot share a name: after `tungsten new enemy charger`, `tungsten new feature charger` refuses, the enemy's test binding `charger` in `tests/game/main.rs`, and the run named its feature `charge` in the same call, losing no time: it had read the guide's refusal rule (`docs/getting-started.md:53`, in its call 6's `sed -n 1,160p`) and ran `new feature charger` and `new feature charge` together. Its claim is right: the guide names the refusal of a name `tests/game/main.rs` binds, not how such a pair is named. The pass-3 status run's log says the same of its status's test, and it named its feature `patches` | doc-gap | 1: copy.enemy.1 | Pass 3's enemy run's call 28: `tungsten new feature charger` → "tungsten new: tests/game/main.rs binds `charger` already, where the part's test adds `mod charger;`; nothing written", then `tungsten new feature charge` made it; the refusal at `tools/cli/src/scaffold.rs:225-227`, its tests matching "binds `{name}` already" alone (`tools/cli/src/tests/scaffold.rs:298`, `:314`, `:444`) | - | `docs/getting-started.md:53` names the refusal; nowhere how a feature and its enemy are named | The refusal (`tools/cli/src/scaffold.rs:226`) names the way out: a part that goes with another takes a name of its own, `charge` beside `charger` | 8.5 |
| EV-72 | Putting a running `burning` out took `on_end` and the chemistry `remove` output, which the guide's `effects` bullet leaves out with `suppressed_by`: it lists the fields up to `on_expire`, and its `blocked_by` only refuses an application. The run read the bullet (its call 6), searched the guide and `docs/assets.md` for `on_end` with no hit (call 22), and found the douse in the API listing and the top-down cookbook. The claim is right: no `on_end` or `suppressed_by` in the guide, `docs/assets.md`, `docs/levels.md` or the template's `AGENTS.md` and `README.md`; the API line it cites for `on_end` as `:1130` is `:1128` | doc-gap | 1: copy.status.1 | `docs/getting-started.md:322` (`duration` to `on_expire`); `api/tungsten-kit-components.txt:1119` (`suppressed_by`), `:1121` (`on_expire`), `:1128` (`on_end`: an instant one's outputs queued for the next step's chemistry), `:1261` (`remove`); `crates/tungsten/tests/fixtures/kit/top_down/data/interactions/cold_douses.json` (a `remove` output); the run's `W/runs/3/copy-status-a1/assets/data/effects/douse.json:1` | - | `docs/getting-started.md:322`; has: `api/tungsten-kit-components.txt:1119`, `:1128`, `:1261` and the cookbook's `cold_douses.json` | One clause closing the effect sentence of `docs/getting-started.md:322`: `suppressed_by`, and `on_end` with a `remove` output, the douse its example | doc |
| EV-73 | To draw its patches under the player the run needed a prefab sprite's `z_order`, which the assets doc's prefab row leaves out of `sprite`'s fields: a search of `docs/assets.md` found `z_order` in its tilemap and particle rows alone (its call 24) and none by a prefab's `sprite` (call 25), the guide gave the draw's order by `z_order` with no prefab field (call 26), and the API listing gave `SceneSprite::z_order`, undocumented (call 28); `tungsten check` took `-1`. The claim is right | doc-gap | 1: copy.status.6 | `docs/assets.md:30` (`sprite`: `asset_id`, its variants, `color`); `crates/tungsten-core/src/assets/scene.rs:275-276` (`#[serde(default)] pub z_order: i32`, no doc), listed at `api/tungsten-core.txt:3915`; the draw's order, `(z_order, entity.id)` (`crates/tungsten/src/sprite_extract.rs:5`); the run's `"z_order": -1` at `W/runs/3/copy-status-a1/assets/prefabs/fire_patch.json:2` and `puddle.json:2` | - | `docs/assets.md:30`; `docs/getting-started.md:337` draws "in `z_order`" with no word of a prefab's; `SceneSprite::z_order` has no doc (`crates/tungsten-core/src/assets/scene.rs:275-276`); has: `api/tungsten-core.txt:3915` (the field, listed) and the prefab module's example, `"sprite": { "asset_id": "slime", "z_order": 2 }` (`crates/tungsten-core/src/assets/prefab.rs:13`) | One clause in `docs/assets.md:30`'s `sprite` list: its `z_order`, 0 by default, a lower one under a higher | doc |
| EV-74 | Try 2's room run wanted the point its room's `start` place names, to put the player there: the levels guide says a traveller lands at a place's spot (a point, a rect's centre, a route's first stop) but names neither `spawn_room`'s return nor a way to read a place, so the run read `spawn.rs` and `compile.rs` in the engine checkout and matched `PlaceShape::Point` itself, panicking on any other shape. Its claim is half right: `spawn_room` returns a `SpawnedRoom`, whose `place(id)` gives a place in world pixels, and `PlaceShape::anchor()` reads the point, an area's top-left or a route's first stop, which its search missed (call 32's `rg -A 10 'pub enum PlaceShape'` stopped at the enum); a rect's centre, the spot itself, is read only by private code | doc-gap | 1: try-2:room.3 | `W/716/try-2/copy-room/src/features/room/mod.rs:10` (`use tungsten::core::assets::PlaceShape;`), `:38-41` (a match on `PlaceShape::Point`, else a panic); `crates/tungsten-core/src/assets/room/spawn.rs:586-591` (`spawn_room` → `Result<SpawnedRoom, AreaError>`), `:218-222` (`SpawnedRoom::place`); `crates/tungsten-core/src/assets/room/compile.rs:113-121` (`anchor`); the spot's readers, `crates/tungsten/src/areas.rs:628-637` (`spot`, private) and `crates/tungsten-kit/src/nav/navigator.rs:2072-2081` (`place_spot`, `pub(crate)`) | - | `docs/levels.md:68` names no return, and `:72` the spot; `SpawnedRoom` and `PlaceShape` are in no doc; has: `PlaceShape::anchor` (`crates/tungsten-core/src/assets/room/compile.rs:113-121`, listed at `api/tungsten-core.txt:2684`) and `SpawnedRoom::place` (`api/tungsten-core.txt:3650`) | One sentence after the first of `docs/levels.md:68`: `spawn_room` returns a `SpawnedRoom`, its `place(id)` a place in world pixels whose `shape.anchor()` is the point | doc |
| EV-75 | `tungsten new status` writes an effect of a fixed three seconds and a test named and stepped for them, as the guide and the command's help say; both runs' `wet` lasts 2 s, so each set the effect's `duration` and rewrote the test's doc, name and steps by hand (about a minute). The claims are right | wrong-turn | 1: copy.status.7, try-2:status.3 | `tools/cli/src/scaffold/status_effect.txt:1` (`{ "duration": 3.0, "grant": ["status.${name}"] }`); `tools/cli/src/scaffold/status_test.txt:1-2` (its doc), `:20` (`${name}_grants_its_tag_for_three_seconds`), `:27-30` (`step(150)`, `step(60)`); in both runs `assets/data/effects/wet.json:1` (`"duration": 2`) and `tests/game/wet.rs:1-2`, `:20`, `:27-30` rewritten (`W/runs/3/copy-status-a1/`, `W/716/try-2/copy-status/`) | - | `docs/getting-started.md:51` and the command's help (`tools/cli/src/args.rs:109-111`) say three seconds; nowhere a length to pass | `tungsten new status <name> --seconds <s>`, the effect's `duration` and the test's doc, name and steps from it (`tools/cli/src/scaffold.rs`, `status`) | Later |

### 2.12 Registered elsewhere

Written at Step 11: an entry per friction an existing ID covers, its Destination `—`, as no friction kept a pass-3 task from completing, as pass 2's were.

| # | ID | Tasks | New evidence | Destination |
| --- | --- | --- | --- | --- |
| 1 | EV-1, the briefs' open choices (closed (env); `S/ev-1-66.md:1`) | 4: copy.enemy.4, copy.enemy.5, copy.sound.1, copy.sound.2, copy.status.3, try-2:status.2, try-2:room.4, copy.room (unlogged) | The five briefs equal pass 1's and 2's in every field (`R/harness/briefs-3.json` against `R/harness/briefs.json`), and the frame still asks for a default logged `guessed` (`R/harness/frame-copy-3.md:3`): the charger's dash runs its full 0.6 s, 240 px, and the two stand as named saved entities at [96, 640] and [1152, 640] with no spawner, so a killed one stays down (`W/runs/3/copy-enemy-a1/src/features/charge/mod.rs:30-33`); the pop takes `hit`'s level and voices (`templates/basic/tools/families/sounds.json:10`, a log's `:9`) and one `cue_rules` rule over `team.enemy`, as the guide says a shared reaction is (`docs/getting-started.md:320`, a log's `:313`), so that log's "neither the guide nor `AGENTS.md` says" is wrong, its own Fix saying the guide's example matched; both status runs made their patches 0-damage `contact_damage` triggers on `team.player` (`docs/getting-started.md:318`), pass 3's at [464, 624] and [784, 624] (`W/runs/3/copy-status-a1/src/features/patches/mod.rs:18-20`), try 2's at [304, 424] and [384, 424] (`W/716/try-2/copy-status/src/sample/mod.rs:84-87`); both room runs set their inner walls by hand clear of the sample's code-placed points (`templates/basic/src/sample/mod.rs:57-79`; pass 3's in its summary, `R/runs/3/copy.room/a1/log.md:22`, with no row), which `tungsten level check` cannot judge, reading room objects alone, the sample being a game's to delete (`templates/basic/AGENTS.md:11`) | — |
| 2 | EV-2, the machine's git deny list (closed (env); `S/ev-1-66.md:2`) | 4: copy.enemy.6, copy.room.6, copy.status.9, try-2:status.6, copy.sound (unlogged), try-2:room (unlogged) | The list stands (`/home/joker/.claude/settings.json:99-142`: `git checkout *` at `:113`, `git config *` `:117`, `git stash *` `:127`, `git switch *` `:128`, `git add -A` `:139-140`; no `git commit` line), and three of the seven copies are left uncommitted, against pass 2's two of eight: pass 3's room (`R/runs/3/copy.room/a1/errors.md:3-4`, a `git checkout`, and `:5-8`, a chain holding a `git add -A` after a commit by named paths; 20 dirty paths over `6ce43b7`) and status (`R/runs/3/copy.status/a1/errors.md:3-9`, `git add -A`, and `:10-11`, `git switch -c burning-status`; 21 over `9431d26`), and try 2's status (a `git stash` at its call 69, `git add -A` with its commit at call 76; 17 over `a6dc266`). Pass 3's enemy (`R/runs/3/copy.enemy/a1/errors.md:3-9`) and try 2's room (a `git checkout` at its call 35, `git add -A` at call 70) committed by named paths after (`d5571d0`, `bb91b82`), and pass 3's sound lost a `git checkout --` inside a mutation check (`R/runs/3/copy.sound/a1/errors.md:3-4`) and committed `036edc1`. Pass 3's status log's "Committing is denied" and room log's "git add + commit (denied)" are wrong, as is try 2's status Fix, to allow `git commit`: each refusal was for a `git add -A`, `git switch`, `git stash` or `git checkout` in the same call | — |
| 3 | EV-17, rtk rewriting cargo's output (closed (env); `S/ev-1-66.md:17`) | 2: copy.sound.5, copy.status.4, try-2:status (unlogged) | The hook stands (`/home/joker/.claude/settings.json:161`, `rtk hook claude`): pass 3's sound run's `cargo test` piped into `rg '^test result'` printed nothing (its call 43) where `rtk proxy cargo test` showed `test result: ok. 190 passed` (call 44); pass 3's status run's probe, `cargo test … -- --nocapture` redirected to a file, held none of its lines (call 46) until `rtk proxy` (call 47); try 2's status run's `cargo test` redirected to a log held no `test result` line (its call 66), only rtk's "cargo test: 192 passed (4 suites, 0.53s)" (call 67), with no row. rtk's clippy summary also counts EV-67's profile warning, "0 errors, 1 warnings" | — |
| 4 | `docs/known-issues.md:301`, `tungsten new` renaming the template's crate as text (a Follow-ups bullet; this pass's open follow-up, `new` running rustfmt, is its fix) | 2: copy.room.2, copy.status.8, try-2:status.5, try-2:room.5 | The harness still makes each copy with `tungsten new` and commits it unformatted (`R/harness/eval.py:249`, `:308`; no `fmt` in the file), skipping the guide's `cargo fmt` after `new` (`docs/getting-started.md:21`), and try 2's copies were made the same way (`git -C W/716/try-2/copy-room log` → `56f732d copy-room: made by tungsten new at 6da960684b`), so `cargo fmt --check` fails on `src/main.rs:3` and six files of `tests/game/` before any change. Pass 3's room run ran `cargo fmt` over seven untouched files (its call 44) and tried to commit them apart (`R/runs/3/copy.room/a1/errors.md:5-8`); pass 3's status run formatted its own files with `rustfmt` (call 59); both try 2 runs kept the template's import order by hand. Try 2's status log's "AGENTS.md names no formatter" is right (`templates/basic/AGENTS.md:53`) | — |
| 5 | EV-11, the prefab fixture's one-commit history (closed (env); `S/ev-1-66.md:11`) | 1: copy.prefab.1 | By design, the fixtures pass 1's: `git -C W/runs/3/copy-prefab-a1 log --oneline` → `378b0b1`, the baseline with both breaks, then the run's fix, `c8c6053`; the run took `health.max` 30 for a slip for 3, as the other enemies have (`W/runs/3/copy-prefab-a1/assets/prefabs/enemy_orbit.json:7`) and the sample's tests assert each "whole" at 3 (`templates/basic/tests/game/sample.rs:1366`, the log's `:1365`), and both verifiers found the file byte-identical to the template's (`R/runs/3/copy.prefab/a1/verdict.json`) | — |
| 6 | EV-19, a kit charge (Later: "A kit charge beside the movers", `ROADMAP.md:51`) | 1: copy.enemy.3 | Again the game's own phase machine, now writing its kinematic body's `Velocity` in `Phase::Move` (`W/runs/3/copy-enemy-a1/src/features/charge/systems.rs:17-27`, `mod.rs:47`): `components.rs` 111 lines, `systems.rs` 78, `mod.rs` 50, 167 of code by tokei. The agent ruled out an `abilities` `impulse`, which pushes through `knockback`, falling to 0 over its seconds (`api/tungsten-kit-components.txt:297`, `:613`), beside the `interval` trigger (`:630`); its ask, a `dash` payload with its direction locked at use, is the Later line's charge | — |
| 7 | EV-24, an effect that ends another as it lands (Later: "An effect field that ends named effects", `ROADMAP.md:55`) | 1: copy.status.2, try-2:status.1 | Both runs put the burn out in data, one step late: pass 3's puddle applies `wet` and an instant `douse` whose `on_end` removes `burning` (`W/runs/3/copy-status-a1/assets/data/effects/douse.json:1`, applied at `assets/prefabs/puddle.json:13-14`), its `burning` refused by `blocked_by` alone; try 2's applies the same instant effect, written in place, from a `cue_rules` rule on `wet`'s `effect_applied` (`W/716/try-2/copy-status/assets/data/cue_rules/wet.json:1-7`), with `suppressed_by` beside `blocked_by` on its `burning` so no tick lands meanwhile. The step is the delay EV-33's description gives (`api/tungsten-kit-components.txt:1128`), which pass 3's verifiers noted as "at once is one fixed step late"; still no effect field (`:1108-1130`) or cue action (`:954-989`) ends an effect, `end_effect` being Rust's (`crates/tungsten-kit/src/damage/effects.rs:3512`) | — |
| 8 | EV-37, the version branch in a one-branch copy (closed (env); `S/ev-1-66.md:37`) | 1: copy.sound.4 | The copy's rules name the checks before a commit and no branch (`templates/basic/AGENTS.md:53`), and the frame says "commit as its rules say, never push" (`R/harness/frame-copy-3.md:3`); the run committed `036edc1` on `main`, which has no remote, and pushed nothing | — |

## 3. Steps

### Step 1: The interact prompt holds

- **Files:** Step 1's list.
- **Change:** §2.5, with `status: in progress`.
- **Done-when:**
  - `cargo test -p tungsten-kit --locked -- overlap::interact::tests` → exit 0, the three new tests listed `ok`.
  - `cargo test -p tungsten --locked --lib kit_recipes` → exit 0.
  - `cargo test -p example-01-platformer --locked --test game -- story::` → exit 0, the new test listed `ok`.
  - fmt and clippy (`tungsten-kit`, `example-01-platformer`) → exit 0.
  - `rg -q 'interact.rs:654' docs/known-issues.md; test $? -eq 1` → exit 0.
- **Commit:** `fix(kit): no interact prompt while the clock stops or a talk runs`
- **Moves:** none.

### Step 2: The pause waits out a cutscene

- **Files:** Step 2's list.
- **Change:** §2.4.
- **Done-when:**
  - `cargo test -p tungsten-template-basic --locked` → exit 0, the three new tests listed `ok` and the schedule snapshot unchanged.
  - `cargo test -p tungsten-cli --locked` → exit 0.
  - `cargo test -p example-01-platformer --locked --test game -- story::` → exit 0.
  - `cmp templates/basic/src/shell/mod.rs examples/01_platformer/src/shell/mod.rs` → exit 0.
  - `rg -q 'both skips it and opens the pause' docs/known-issues.md; test $? -eq 1` → exit 0.
  - The budget check (§2.1) → exit 0.
  - `just repo-check` → exit 0.
  - fmt and clippy (`tungsten-template-basic`, `example-01-platformer`) → exit 0.
- **Commit:** `fix(template): the pause key waits out a running cutscene`
- **Moves:** none.

### Step 3: The scaffolds

- **Files:** Step 3's list.
- **Change:** §2.2, then `just api`.
- **Done-when:**
  - `cargo test -p tungsten-cli --locked` → exit 0, the scaffold tests listed `ok`.
  - `cargo test -p tungsten-template-basic --locked` → exit 0.
  - `just api-check` → exit 0, with only `api/tungsten-cli.txt` moved in the step's diff.
  - `just script-test` → exit 0.
  - `just template-check` → exit 0, its scaffolds line `OK` and the copy's three tests listed `ok`.
  - fmt and clippy (`tungsten-cli`, `tungsten-template-basic`) → exit 0.
- **Commit:** `feat(cli): new feature, new enemy and new status scaffolds`
- **Moves:** `api/tungsten-cli.txt`.

### Step 4: `tungsten engine` and the guidance

- **Files:** Step 4's list.
- **Change:** §2.3, then `just api`.
- **Done-when:**
  - `cargo test -p tungsten-cli --locked` → exit 0.
  - `just api-check` → exit 0.
  - `just ctx` → exit 0: `AGENTS.md` within 13,312 B and 100 lines, its index's paths resolving.
  - `python3 -B -c "t=open('templates/basic/AGENTS.md').read();raise SystemExit(not all(s in t for s in ('tungsten engine','new feature','new enemy','new status','no body')))"` → exit 0 (none of `no body`, the scaffolds or the verb is in it now).
  - `rg -q "bodiless prefab's" docs/known-issues.md; test $? -eq 1` → exit 0.
  - `rg -q 'at the engine tag' templates/basic/README.md; test $? -eq 1` → exit 0, and `rg -q 'tungsten engine' templates/basic/README.md` → exit 0.
  - `just script-test` → exit 0 (shellcheck reads `template-check.sh`).
  - `just template-check` → exit 0, its engine line `OK`.
  - `just repo-check` → exit 0.
  - fmt and clippy (`tungsten-cli`) → exit 0.
- **Commit:** `feat(cli): tungsten engine, and the template's guidance for the scaffolds`
- **Moves:** `api/tungsten-cli.txt`; the template's `AGENTS.md`.

### Step 5: 01's dialogue and satchel

- **Files:** Step 5's list.
- **Change:** §2.6, its first two items; `asset build content`; stills under `target/template-final-pass/stills/`, looked at: a `run --script` capture of the lamplighter's second greeting in the box, and one of the satchel with an item, a `cursor` step over its cell past the tooltip's delay.
- **Done-when:**
  - `VENV just level-check` → exit 0.
  - `cargo test -p example-01-platformer --locked --test game -- story:: items::` → exit 0, the new tests listed `ok`.
  - The stills' paths in the evidence row.
  - Each row the step fixes is gone, `rg -q '<phrase>' docs/known-issues.md; test $? -eq 1` → exit 0 for `runs past its right edge unwrapped` and `draws its icon low`; a half stopped by the engine leaves its row rewritten to that gap instead.
  - `just repo-check` → exit 0.
- **Commit:** `fix(e01): the dialogue's lines wrap and the satchel's icons centre`
- **Moves:** the content family's outputs.

### Step 6: 01's cellar view and the bat

- **Files:** Step 6's list.
- **Change:** §2.6, its last two items; the probe first, its output quoted, then the fix.
- **Done-when:**
  - The probe names the bat, before the fix.
  - `VENV just level-check` → exit 0.
  - `cargo test -p example-01-platformer --locked` → exit 0.
  - From `examples/01_platformer`: `cargo run -q --locked -p tungsten-cli -- run --script target/template-final-pass/intro.json --report target/template-final-pass/intro-report.json` → exit 0. Its probes read the courier's health whole through the intro, and the camera's view inside the cellar's box.
  - `rg -q 'night sky shows beside it|dives on the courier' docs/known-issues.md; test $? -eq 1` → exit 0.
  - fmt and clippy (`example-01-platformer`) → exit 0.
- **Commit:** `fix(e01): the cellar's view fits it and the cave mouth's bat keeps off`
- **Moves:** the level family's outputs; 01's guards only with a cause the step names.

### Step 7: The surface census

- **Files:** Step 7's list.
- **Change:** §2.7: the census script, then A15's probe, then the fix only within its bound.
- **Done-when:**
  - `bash target/template-final-pass/census.sh` → exit 0. Every built surface reads `ok`, or its failure is quoted and filed as a known issue.
  - The census table in the evidence row.
  - With A15's fix: its test passes, and the window script walks the player past x 700.
- **Commit:** `docs(plans): template-final-pass's surface census`; with A15's fix, `fix(<template or script>): <what>` before it.
- **Moves:** none.

### Step 8: The evaluation's setup

- **Files:** Step 8's list.
- **Change:** §2.8's harness changes, then `setup -p 3`, `base -p 3` and `probe -p 3`.
- **Done-when:**
  - `sha256sum perf-runs/713g-eval/harness/eval-2.py` equals pass 2's `eval.py` at the step's start.
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 1` and `status -p 2` → exit 0.
  - `setup -p 3` → exit 0, the binary's version in `setup-3.json`.
  - `base -p 3` → exit 0, every line `pass` and none of them 01's.
  - `probe -p 3` → exit 0, its sentinel absent.
- **Commit:** `docs(plans): template-final-pass's evaluation setup`
- **Moves:** none in the tree.

### Step 9: Pass 3's five tasks

- **Files:** Step 9's list.
- **Change:** §2.8's run: the five workspaces and launches, one at a time; scans; the verifiers; the final verdicts.
- **Done-when:**
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 3 --set copy` → exit 0, each of the five `complete`, final.
  - `python3 -B -c "import json,glob; r=[json.load(open(p))['scope_ok'] for p in glob.glob('perf-runs/713g-eval/runs/3/copy.*/a*/checks.json')]; raise SystemExit(0 if len(r) >= 5 and all(r) else 1)"` → exit 0: every run's export unchanged, its status empty and its HEAD setup's.
  - `python3 -B perf-runs/713g-eval/harness/eval.py compare 2 3 -p 3` → exit 0, its five rows in the evidence row (`-p 3` loads `briefs-3.json`, so it walks the five).
- **Commit:** `docs(plans): template-final-pass's pass 3`
- **Moves:** none in the tree.

### Step 10: The guidance check

- **Files:** Step 10's list.
- **Change:** §2.9.
- **Done-when:**
  - `python3 -B perf-runs/716-guidance/demo/demo.py list try-2` → exit 0, both clients listing `AGENTS.md`.
  - `bash perf-runs/716-guidance/demo/version.sh try-2` → exit 0.
  - Both sessions ended, with their reads table in the evidence row: each session's first index read and first edit.
- **Commit:** `docs(plans): template-final-pass's guidance check`
- **Moves:** none in the tree.

### Step 11: The seams

- **Files:** Step 11's list.
- **Change:** §2.10: the merge, the verifiers, §2.11 and §2.12, then the fixes. A fix to the command line's messages runs §2.1's code checks and `/code-review medium`. When a task is not `complete` (Q6), its fix lands, then pass 4 runs as Steps 8 and 9 ran pass 3, on pass 3's briefs and frame (§2.8's pass 4), with Step 9's checks read at `-p 4` and `runs/4/`, in a commit of its own (`docs(plans): template-final-pass's pass 4`); its seams follow by the same rule in their own register (§2.8's pass 4), and Step 12 reads pass 4.
- **Done-when:**
  - `python3 -B perf-runs/713g-eval/harness/eval.py seams --check docs/plans/template-final-pass.md -p 3 --first 67` → exit 0. It reads only pass 3's logs, so each guidance row is checked by hand against `perf-runs/716-guidance/demo/try-2/`, and that count is quoted.
  - With a pass 4: `python3 -B perf-runs/713g-eval/harness/eval.py seams --check perf-runs/713g-eval/runs/4/seams.md -p 4 --first <the next EV>` → exit 0, and Step 9's two checks at `-p 4` and `runs/4/` → exit 0.
  - `just ctx` and `just repo-check` → exit 0.
  - With a CLI message changed: `cargo test -p tungsten-cli --locked` and `just api-check` → exit 0.
- **Commit:** `docs(template): 8.5's evaluation seams` (with code: `fix(cli): …` first)
- **Moves:** what the fixes move, named in the evidence row.

### Step 12: Close

- **Files:** Step 12's list.
- **Change:**
  - The checks and the demo.
  - `D-34[4]`, by the tungsten-decision skill. It records:
    - the scaffolds' forms, files and refusals, and the snapshot's edit;
    - `tungsten engine`;
    - the pause's cutscene gate;
    - pass 3's setup changes (binary, gate, copy-only setup, the frame's premise fix) and its counts.
    It amends `D-182` (the commands), `D-181` (the pause), `D-291` and `D-293` (pass 3's setup), and `D-312` (the index's first line).
  - Known issues: the fixed rows gone; the limits at :155, :176 and :180 corrected.
  - Later:
    - :14 narrowed to the managed index;
    - :15 losing its template half;
    - :115 joined by §8's other unbuilt surfaces;
    - :13 kept or dropped by the `task` count (§2.10);
    - new lines from the seams.
  - The venv deleted. The plan and its citations deleted. The Now line: 8.5 landed.
- **Done-when:**
  - `just check` → exit 0.
  - `just template-check` → exit 0.
  - `VENV just level-check` → exit 0.
  - `just smoke` → exit 0.
  - The demo, from `examples/01_platformer`: `cargo run -q --locked -p tungsten-cli -- run --script target/template-final-pass/demo.json --report target/template-final-pass/report.json` → exit 0. It starts from 8.4's close demo (`target/e01-refresh/demo.json`, machine-local) and taps Escape in the intro. The report's probes read the cutscene skipped with gameplay on top, the courier's health whole, the satchel open, and the cellar's view inside its box.
  - `just repo-check` and `just ctx` → exit 0.
  - `rg -q 'plans/template-final-pass' ROADMAP.md docs; test $? -eq 1` → exit 0.
  - `rg -q 'template-final-pass' crates examples templates tools scripts; test $? -eq 1` → exit 0.
- **Ends with:**
  - the commits and the evidence;
  - what the owner should try: in a fresh copy, `tungsten new enemy grunt` and `new status burning`; 01's intro skipped by Escape, the cellar, the satchel and the lamplighter's wrapped line;
  - the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Which frame do the five run under (`D-312`(4))? | `D-293`(4)'s, its premise fixed (§2.8). 7.16's frame, which names no doc path, runs the guidance check's two sessions on a Git pin (§2.9). The binary already moves, so a new frame as well would leave no count comparable. |
| Q2 | Does the sample move onto Phase 8's systems? | No. Its prefabs and premises are the briefs' and the fixture's (A23), and the redo's Q6 grows the sample only within its budget. Phase 8 reaches a game through the catalogue, the scaffolds and the guide. |
| Q3 | Does 8.5 build §8's unbuilt surfaces (A14)? | No. The census names each, and the close gives each a Later home beside :115. Building them is a plan of its own. |
| Q4 | Does `D-312`'s verb land whole? | Its print half, `tungsten engine`, lands: it frees the bytes `AGENTS.md` needs. The managed index's refresh stays in Later until a game upgrades its engine. |
| Q5 | `AGENTS.md`'s budget? | Compaction to 13,312 B. If the cuts would drop a rule, the budget rises to 13,824 B in `D-34[4]`, with `scripts/check-agent-context.py`'s number and its self-test in Step 4. |
| Q6 | A rerun after the seams' fixes? | Only when a task is not `complete`. Then its fix lands and pass 4 reruns the five on pass 3's briefs and frame (§2.8's pass 4); 8.5's pass condition is the five complete on one base. |
| Q7 | The cellar: a zoom, or a room the view's size? | The zoom fit (§2.6). It needs no new art, and it covers any later room smaller than the view. |
| Q8 | The bat: moved, or foes held off a player a cutscene locks? | Moved, as data. A kit rule holding foes off a locked player goes to Later. |
| Q9 | Which binary? | The newest installed at Step 8. Pass 1's 2.1.327 is gone with `target/713g-eval/`; fetching it back would trade a current client for a count nothing else reads. |
| Q10 | The verb's name? | `engine`. `docs` would promise more than a path. |
| Q11 | Should the template register `StoryUiPlugin` so its cutscenes skip on Escape? | No (non-goals). Without it, Escape neither skips nor pauses during a cutscene, and the guide says so. |

## 5. Invariants

- **May move:**
  - `api/tungsten-cli.txt`, at Steps 3, 4 and 11;
  - the template's `AGENTS.md` and README, at Steps 4 and 11;
  - the outputs of 01's `content` and `level` families, at Steps 5 and 6;
  - 01's guards, only with a cause the step names;
  - 01's gameplay Rust: up by at most 15 lines, the zoom fit;
  - the known issues' rows that name 8.5.
- **Must not move:**
  - every kit recipe digest line;
  - 02's guards and digests;
  - the template's resolved schedule;
  - the template's sample: its prefabs, its data and `tests/game/sample.rs`, but for the snapshot's message;
  - the shell's bytes, but for the pause gate, with 01's copy equal;
  - the shell at most 2,900 code lines and `src/` at most 3,400;
  - every locked family's files (the template's and 01's);
  - 01's save schema;
  - `scripts/perf-rows.json`;
  - passes 1 and 2's records;
  - `docs/LLM_INDEX.md`'s size.

## 6. Stop conditions

- **A done-when check fails:** restore the step's files from the last commit, mark the step skipped, and continue with the steps that don't depend on it.
  - Step 4's scaffold lines need Step 3; without it, Step 4 lands the rest.
  - Step 7 runs what exists.
  - Steps 8 to 11 need Steps 1 to 7 each landed or skipped. A skipped code step enters pass 3 as it stands, and the evidence names it.
  - Steps 9 and 10 need Step 8; Step 11 needs 9 and 10.
- **A file outside a step's list:** stop, unless it is a pin the step's change forces. That joins the step with its reason in the evidence row.
- **A kit digest line, 02's guard or the template's schedule snapshot moves:** stop the step.
- **The budget check fails:** stop the step and compact (`template-budget` shapes) before its commit.
- **The gate is closed** (the week at 90 % or more, or under 30 GB free): no launch. The session ends with a resume prompt naming the gate and the meter's reset; nothing is retried past the gate.
- **A run fails, is capped or voids** (`D-291`(3) and (5)): a void retries once; a failed or capped run is not retried in pass 3. A task not `complete` means 8.5's pass condition is unmet: its seam's fix lands in Step 11, and pass 4 reruns the five (Q6). A fix needing more than 60 lines in `crates/` stops the plan at Step 11, and the close reports 8.5 unmet.
- **A verifier lowers a verdict:** the lowered verdict stands; the same rule follows.
- **The guidance check's listing or version check fails:** a guidance seam with its output; Step 10's other checks go on. A Codex call refused for usage is no seam: `list` reruns once after the window's reset, and a second refusal records the listing's Codex half as not run, with its error line.

## 7. Critique

**Round 1:** gpt-6-astra, `--raw --repo` at xhigh, 2026-12-11 19:44Z (queued behind the week's reset), on `5ada5ab9` with this plan uncommitted. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 4000), 248.1 s, tokens in 1176111 (cached 1116928), out 5354 (reasoning 1491), commands 24, output 181.9 KB (largest 29.3 KB), usage 5h 0% → 67%, week 0% → 10%`. Five findings. Round 1 changed Step 9's done-when and the run's commands, so round 2 runs.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | [HIGH] Pass 3 launches without making the five workspaces: `launch` aborts unless `workspace.json` exists | `H/eval.py:426-432` (`launch` dies "run `workspace` first"), :276-307, the usage text's `workspace TASK [-a N] [-p P]` | Confirmed | §2.8's run and Step 9: `workspace <task> -p 3`, then `launch`; a void's retry runs both with `-a 2`. A20 names the order. |
| 2 | [MEDIUM] An empty `git status` does not prove the export unchanged: a committed engine change passes, git's exit is ignored, and the scan allows engine paths in edits | `H/eval.py:599-601` (the status alone), :113-119 (`run` folds stderr into the output, so a failed `git status` prints and fails the check), :666-673 (an edit under the export passes `classify` as a read does), `setup-2.json`'s `engine.commit` | Partly: the commit gap holds; a failed git call already fails closed | §2.8's harness: `check` also reads the export's HEAD; `scope_ok` needs both git calls' exit 0, the status empty and the HEAD `setup-<pass>.json`'s `engine.commit`. The pass condition, the header's done-when and Step 9's done-when, now a command over `runs/3/copy.*/a*/checks.json`, read it. The scan stays: status and HEAD cover an edit, committed or not. |
| 3 | [MEDIUM] The cellar fit gives the rig's multiplier an absolute zoom: 1.125 against `view_height` 1,152 draws a 1,024-high view | `examples/01_platformer/assets/prefabs/player.json:37`, `crates/tungsten-core/src/camera.rs:650-667` (the window's height over `view_height`, times the rig's zoom), 01's `systems.rs:42-60` | Confirmed | §2.6: the multiplier is the larger of `view_height` over the box's height and `view_height` × the window's aspect over its width, 1.8 for the cellar (1.6 by width). A18 names the multiplier. Step 6's probe of the view inside the box stands. |
| 4 | [MEDIUM] `game_shell` passes the name checks, and its `mod game_shell;` collides with `tests/game/main.rs`'s alias | `templates/basic/tests/game/main.rs:9-28` (`shell::{self as game_shell, …}`), §2.2's list | Confirmed | §2.2: a name binds nothing in a file the scaffold adds a `mod` line to (a `mod` or `use` line's last name or alias), nor the package or a dependency `Cargo.toml` names; the refusal tests add `game_shell` and `tungsten`. |
| 5 | [MEDIUM] Pass 4 inherits neither pass 3's briefs nor its frame: `load_briefs(4)` falls back to `briefs.json`, 01 included, and the frame to `frame-copy.md`, which forbids `tungsten new` | `H/eval.py:86-93`, :362-372 (`frame()` reads `frame-<kind>.md`), `H/frame-copy.md:5` | Confirmed | §2.8's pass 4: `briefs-4.json` and `frame-copy-4.md` are byte copies of pass 3's before `setup -p 4`, then `status`, `compare 3 4 -p 4` and `seams -p 4`. Step 11 and Q6 name it. Step 11's files add pass 4's records and a task's fix under `crates/` (§6's 60 lines), which §6 allowed but the list left out. |

**Round 2:** gpt-6-astra, `--repo` at xhigh, frugal (output cap 2000; a focus file naming round 1's changes and its rejection, at most 10 commands), 2026-12-11 19:53Z, on the plan without §7 and the log. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 331.0 s, tokens in 569061 (cached 530816), out 6622 (reasoning 4376), commands 2, output 12.1 KB (largest 7.3 KB), usage 5h 67% → 96%, week 10% → 15%`. Two findings, both fixed; no third round.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| R2.1 | [MEDIUM] Pass 4's `seams --check` on this plan fails: it reads every EV row from `--first` without a gap and checks citations against pass 4's logs alone, so pass 3's rows break it | `H/eval.py:961-1003` (every §2.11 row against `range(first, …)`; citations against one pass's logs); `H/frame-copy.md` (log IDs from 1 each run, so pass 3's and pass 4's collide) | Confirmed | §2.8's pass 4: its register is `perf-runs/713g-eval/runs/4/seams.md`, in the plan's three headings, checked by `seams --check <it> -p 4 --first <the next EV>`; §2.11 names it; Step 11's done-when adds that check and Step 9's two at `-p 4`. |
| R2.2 | [MEDIUM] The name rule accepts `std`, and `mod std;` in `tests/game/main.rs` breaks its `std::` paths | `tools/cli/src/new.rs:20-39` (`TAKEN` and `KEYWORDS` hold neither `std` nor `core`), `templates/basic/tests/game/main.rs:20,80`; `rustc --edition 2024` on `mod std {} mod core {} use std::path::Path;` → E0432 and E0433 | Confirmed, `core` too | §2.2 refuses `std` and `core`; the refusal tests add `std`. |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-14 | landed | `cargo test -p tungsten-kit --locked -- overlap::interact::tests` → exit 0, `10 passed`, the three new `no_prompt_while_the_game_clock_stops`, `no_prompt_while_a_talk_runs`, `the_prompt_draws_again_once_the_clock_runs_and_the_talk_ends` `ok`; `cargo test -p tungsten --locked --lib kit_recipes` → exit 0, `387 passed`, `digests.txt` unchanged; `cargo test -p example-01-platformer --locked --test game -- story::` → exit 0, `13 passed`, `story::the_lamplighters_prompt_hides_while_his_talk_is_open ... ok`; `cargo fmt --all -- --check` → exit 0; clippy (`tungsten-kit`, `example-01-platformer`) → exit 0 (a `type Stop` alias for `type_complexity`); `rg -q 'interact.rs:654' docs/known-issues.md; test $? -eq 1` → exit 0. Deviation: `hidden` also reads `Time::is_loading`, the clock's fourth stop, which §2.5's list leaves out of "while the game clock stops". `/code-review medium`, 4 findings, each stands: a press during a talk whose clock runs still fires (pre-existing, outside §2.5's prompt; the shell's box holds the clock); a core `Time::is_stopped` is outside the list, and a zero scale freezes the walker with its focus; every state over gameplay holds the clock in the template and 01 (`sample/mod.rs:275`, e01 `run/mod.rs:172`, `state.rs:738-749`), so the row's "any screen" closes too; the kit test's fixed stage runs while stopped, the gate being its subject, and 01's test runs the real held clock | `target/template-final-pass/s1-*.log` |
| 2 | 2026-12-14 | landed | `cargo test -p tungsten-template-basic --locked` → exit 0, `189 passed`, `shell::escape_skips_a_cutscene_and_opens_no_pause`, `shell::p_opens_no_pause_while_a_cutscene_runs`, `shell::p_opens_the_pause_once_a_cutscene_has_ended` `ok`, `sample::the_schedule_matches_the_snapshot ... ok` with `tests/game/sample.rs` unchanged; `cargo test -p tungsten-cli --locked` → exit 0 (`231 passed`, `12 passed`); `cargo test -p example-01-platformer --locked --test game -- story::` → exit 0, `14 passed`, `story::escape_during_the_intro_skips_it_and_opens_no_pause ... ok`; `cmp templates/basic/src/shell/mod.rs examples/01_platformer/src/shell/mod.rs` → exit 0; `rg -q 'both skips it and opens the pause' docs/known-issues.md; test $? -eq 1` → exit 0; the budget check → exit 0, `2427 2791`; `just repo-check` → exit 0; fmt and clippy (`tungsten-template-basic`, `example-01-platformer`) → exit 0. The test cutscenes are staged from files by `StagedLoad`, since the template has no `serde_json`. Forced pin: `docs/getting-started.md`, whose "P or Escape pauses" the gate makes wrong; the guide has no cutscene paragraph, so §2.4's sentence is a clause there. The limit (now :175) reads the gate. `/code-review medium`, 5 findings: fixed, the three tests shared one scratch folder (`with_story(tag)` now); fixed, the docs' unqualified skip ("one that allows a skip", and an unskippable one holds the keys); stand, by §2.4's rule and its P test, the key held through an unskippable cutscene and P and Start held too, and the focus-loss pause left as §2.4 keeps it | `target/template-final-pass/s2-*.log` |
| 3 | 2026-12-14 | landed | `cargo test -p tungsten-cli --locked` → exit 0, `248 passed` and `13 passed`, the 16 `scaffold::tests::*` `ok` (`a_feature_writes_its_module_and_wires_it_in`, `an_enemy_writes_its_prefab_its_brief_and_its_test`, `a_status_writes_its_effect_its_entry_and_its_tag`, `a_refusal_writes_nothing`, `crlf_line_endings_are_kept`, `mod_lines_go_where_rustfmt_sorts_them`, …), `args::tests::new_takes_a_part_and_its_name` and `new_adds_a_part_to_the_game_here` `ok`; `cargo test -p tungsten-template-basic --locked` → exit 0, `189 passed`, `sample::the_schedule_matches_the_snapshot ... ok` with `SCHEDULE` unchanged (its assert gains the message); `just api-check` → exit 0, `Public API snapshots current: 4 crates, the kit's components and the command line`, the step's diff moving `api/tungsten-cli.txt` alone (+11/−2); `just script-test` → exit 0; `just template-check` → exit 0, `Scaffolds (new feature beacon, new enemy grunt, new status burning: their three tests ok; clippy, fmt and check clean): OK`, `beacon::beacon_counts_the_game_clock`, `grunt::grunt_takes_three_hits`, `burning::burning_grants_its_tag_for_three_seconds` `ok`; `cargo fmt --all -- --check` → exit 0; clippy (`tungsten-cli`, `tungsten-template-basic`, `--all-targets -D warnings`) → exit 0. Two checks failed at HEAD, each fixed in a commit of its own before the step: `api/tungsten-core.txt` lacked D-347's `ecs::lease` and `workers::lease_*` since 1d57b3bb (a0e113b6), and `scripts/test-smoke-examples.sh` lacked 02's `sim:work`, `fray:min` and `fray:default` rows since 0bf25c13 and 3254d69d, so `just script-test` failed (c610dd64). Forced pin: `tools/cli/src/level.rs` and `level/new.rs`, `member_names`, the manifest's `data.tags` entries in document order (the first tags file), which the CLI's `serde_json`, without `preserve_order`, loses. Deviations: a name is 1 to 32 characters, not 64, the length up to which every text's lines stay as rustfmt writes them (126 rendered files `rustfmt --check`ed, crate names to 64); its words join by single underscores, as rustc's `non_snake_case` refuses `__`; a feature of three or more one-letter words is refused (review); the name and the folder are checked before the lock, so a refusal outside a game leaves the folder empty; the printout adds notes (the component's name in prefab files, the sprite's build, where to place the enemy); `template-check.sh` runs `cargo fmt` in the copy before the scaffolds, since a fresh `tungsten new` copy fails `cargo fmt --check` until formatted, as the guide's first commands say (`docs/getting-started.md:21`: `new` renames the template's crate in its sources, which reorders their imports). `/code-review medium`, 7 findings: `mod` lines in version sort, rejected, rustfmt 1.9.0 at edition 2024 sorts them by bytes (`boss2` before `boss_rush`, `wave10` before `wave9`, a probe), pinned in `mod_lines_go_where_rustfmt_sorts_them`; clippy's `upper_case_acronyms` on an all-capitals type, fixed, `a_b_c` (`ABC`) refused for a feature (clippy 0.1.98 passes `XY` and `AB1`); a private `mod features;` taken as present, fixed, refused unless `pub mod features;`; the snapshot's edit assumes the new system runs last, stands, §2.2's rule (A9), the template's `register` adds only `set_boot_view` after `SamplePlugin`, and a game adding Update systems after its last plugin line gets the snapshot test's new message; an `app.add_plugin(` in a nested block or an impl's `register`, fixed, the top-level `fn register`'s own body by brace depth; an attributed or commented `mod` ending the run, fixed, an item's docs and attributes go with it and a trailing comment keeps it in the run, as rustfmt groups them (a probe); a file with both line endings turned all CRLF (nit), fixed, edited as it is | `target/template-final-pass/s3-*.log` |
| 4 | 2026-12-14 | landed | `cargo test -p tungsten-cli --locked` → exit 0, `255 passed` and `14 passed`, the six `engine::tests::*`, `args::tests::engine_takes_nothing` and `engine_prints_the_engines_root` (example 01's folder prints this repository, an empty folder exits 1) `ok`; `just api-check` → exit 0, `Public API snapshots current: 4 crates, the kit's components and the command line` (`api/tungsten-cli.txt` +7/−3: `engine`'s entry and the closing paragraph); `just ctx` → exit 0, `templates/basic/AGENTS.md` 13,290 B of 13,312 and 58 lines of 100, `Agent context checks: OK`; the five phrases' `python3` → exit 0; `rg -q "bodiless prefab's" docs/known-issues.md; test $? -eq 1` → exit 0; the README's two checks → exit 0; `just script-test` → exit 0; `just template-check` → exit 0, `Engine (tungsten engine: /home/joker/Projects/Tungsten, with docs/getting-started.md): OK`, the scaffolds line `OK`; `just repo-check` → exit 0; `cargo fmt --all -- --check` → exit 0; clippy (`tungsten-cli`, `--all-targets -D warnings`) → exit 0. Q5: the compaction rewords and drops no rule, so the budget stays: "the game calls back through", a feature's spawn functions "its state calls", `spawn_prefab_from` "passes on `entity`'s", the harness sentence, and the no-body rule in the query bullet as "a prefab with no body has no `Position`: read its `Transform`". Deviations: `cargo.rs`, in the list, is untouched; the help's closing paragraph names `engine` as the one command the version gate leaves out; `engine` also refuses a second `tungsten` package or two roots (review); the guide's scaffolds are a `###` under "Start a game from the template", and its "Read next" names the verb. `/code-review medium`, 5 findings, all nits: `cargo metadata` without `--locked` may rewrite the lock, stands, `new` writes the workspace's lock, whose `tungsten` has no Git source, so a fresh game's first resolve rewrites it and `--locked` would refuse there, and the printed checkout is the one its next build uses; a second `tungsten` package beside the engine printed one root, fixed, refused naming it; the help's "Cargo's copy" for a path pin, fixed in the help and the guide ("Cargo's checkout for a Git pin"); the fmt follow-up dropped, restored for the close; the CLI test's temp folder left on a failed assert, stands, the file's pattern (`new_adds_a_part_to_the_game_here`). The commit's subject drops the plan's comma: the commit-msg hook caps a subject at 72 characters, and the plan's ran 73 | `target/template-final-pass/s4-*.log` |
| 5 | 2026-12-14 | landed | `VENV just level-check` → exit 0, `tungsten check: no errors`, `Ran 44 tests … OK`; `cargo test -p example-01-platformer --locked --test game -- story:: items::` → exit 0, `20 passed`, `story::the_second_greeting_wraps_inside_the_box ... ok` and `items::a_cells_icon_sits_centred_in_it_and_its_tooltip_opens_clear_of_it ... ok`; against HEAD's built `dialogue.json` and `inventory.json` both fail (the text's box ends at x 1377.3, the card's at 1153.3; the icon's bottom at 515, the cell's at 504), so they catch the two rows; stills, looked at: `target/template-final-pass/stills/greeting-second.png` (the second greeting in two lines inside the box; `run --script` → exit 0, `1301 frames, 2 captures, 0 asserts: passed`) and `target/template-final-pass/stills/satchel-tooltip.png` (the draught centred in cell 0, the `cursor` over it 1.5 s, `Health Draught` below the cell, clear of the icon; → exit 0, `191 frames, 2 captures, 0 asserts: passed`); `rg -q 'runs past its right edge unwrapped' docs/known-issues.md; test $? -eq 1` → exit 0, the same for `draws its icon low` → exit 0; `just repo-check` → exit 0; `cargo fmt -p example-01-platformer --check` → exit 0; clippy (`example-01-platformer`, `--tests -D warnings`) → exit 0. The line's column takes `"width": "fill"` (the row's room beside the portrait) in place of §2.6's `max_width`; the cell's icon is a `center` anchor and the count aligns to the cell's bottom right; `item_tooltip.json`, in the list, is untouched: the engine's popup already opens the tooltip below the cell, clear of an icon inside it. `/code-review medium`, 5 findings: the column's `max_width: 500` assumed a 64-unit portrait and the theme's numbers (both copies), fixed, the column fills the row, so a wider portrait or a narrower box still wraps the line; a `center` anchor off by the parent's border, rejected, the theme's `border_width` paints only and Taffy's border stays 0 (no `border` in `to_taffy`), so inset 0 is the box's edge and the icon centres exactly; the 2-unit tolerance hides that offset, stands, §2.6's tolerance with no offset to hide; the box test passes a label clipped to one line, fixed, it also checks the line takes more than 1.5 lines of 22 units | `target/template-final-pass/step5-*.log`, `target/template-final-pass/stills/` |
| 6 | 2026-12-14 | landed | The probe, before the fix: `story::the_intro_plays_out_with_the_courier_whole` (foes awake, 30 frames at the lamplighter, then `interact`) → exit 101, `the courier hit through the intro: ["14 from Some(\"? Some(SaveId(2889709554)) at Some(Vec2(13440.0, 3966.0059))\")", "14 from … (13440.0, 3966.9805)"]`; 2889709554 is `SaveId::authored("ravine bat c")` (FNV-1a over `level.json`'s names), the bat at (209.5, 58), 5 tiles over the lamplighter's place (210, 63), as A19 suspected. It moves to (183.5, 50), flush under the ravine's platform at x 182–185, 29.5 tiles from the place and past its 440 px sight, its name and order kept; `asset build level` → exit 0, `level: wrote 1 of 203 files`, `tungsten check: no errors`. The zoom fit: `level/systems.rs` +16/−5, net +11 of §5's 15. `VENV just level-check` → exit 0, `tungsten check: no errors`, `Ran 44 tests … OK`; `cargo test -p example-01-platformer --locked` → exit 0, `542 passed`, `rooms::the_cellars_view_keeps_inside_its_box` (1280 × 720, 2560 × 720, 720 × 1280) and `story::the_intro_plays_out_with_the_courier_whole` (5 s by the door, 5 s at the lamplighter, then the intro) `ok`; with HEAD's `level.tmj` the story test fails on bat c's hits by the door and at the lamplighter. From `examples/01_platformer`: `cargo run -q --locked -p tungsten-cli -- run --script …/target/template-final-pass/intro.json --report …/intro-report.json` → exit 0, `1201 frames, 1 capture, 37 asserts: passed`: `player` `/health ~= [100, 100]` every 30 frames from 72 to 942, the cutscene `lamplighter_intro` at 100 and at its step 8 at 960; after `travel` to `cellar.entry`, `areas` `/room == "cellar"` and the drawn `camera` `{"position":[29568.0,0.0],"zoom":1.125}`, a view of (29568, 0)–(30705.8, 640) inside the box (29568, 0)–(30848, 640); `target/template-final-pass/stills/cellar.png`, looked at, shows no sky. `rg -q 'night sky shows beside it|dives on the courier' docs/known-issues.md; test $? -eq 1` → exit 0; `cargo fmt -p example-01-platformer --check` → exit 0; clippy (`example-01-platformer`, `--all-targets -D warnings`) → exit 0; `just repo-check` → exit 0. Forced pin: `tests/game/guards/play.json`, the tour's counts, allocations 769,569 → 769,579 and bytes 102,661,321 → 102,662,690, from the bat's move alone (HEAD's `level.tmj` with the zoom fit holds both guards); the pit's pin (P1) holds. Deviations: the script and its report sit under the root's `target/template-final-pass/` by absolute path; the script skips the cutscene (`cutscene_skip` at 980) once its 8 steps have run, since it holds through the talk and a running cutscene refuses `travel` ("a cutscene runs"). `/code-review medium`, 6 findings: a shake slides the fitted view past the cellar's box, stands, the engine's shake is a layer after the clamped view (`crates/tungsten-core/src/camera.rs`, outside the list), a known-issues row added; a rig with no `view_height` gets no fit, stands, 01's has one (`player.json:37`); zooming out in a room shows nothing, stands, §2.6's fit never lowers the player's `Zoom` and the player's own applies outside; only 16:9 checked, fixed, 32:9 and 9:16 too; the deleted row's door and idle cases unchecked, fixed, the test waits by the door and at the lamplighter first; the test may pass with no foe in reach, rejected, it fails on HEAD's level | `target/template-final-pass/step6-*.log`, `target/template-final-pass/intro.json`, `intro-report.json`, `stills/cellar.png` |
| 7 | 2026-12-14 | landed | `bash target/template-final-pass/census.sh` → exit 0 on a fresh `tungsten new` copy pinned to this checkout, every row `ok`. The census: `describe --json` → 0, `described: 79 components, 15 prefabs resolved, 4 screens`; `schema` `ui_screen`, `ui_theme`, `room`, `tileset`, `batch`, `script`, `family` → 0 each, JSON titled `Tungsten UI screen` … `Tungsten asset family`; `render --sheet` of the sample's ten prefabs, `render --screen title` and `render --after start_run --at 624,344` → 0 each, `tungsten run: 60 frames, 1 capture, 0 asserts: passed`; `run --script` in the window (`start_run`, `place` at [960, 600], a capture, a `tagged` assert) → 0, `tungsten run: 90 frames, 1 capture, 1 assert: passed`, and the copy's `cargo test --test game -- script::`, the same script headless → 0, `4 passed`; `check --seeds 2` → 0, `tungsten check: no errors`; `level new yard --size 20x12 --tile gem` → 0, ``listed room `yard` and tileset `tiles` in assets/manifest.json``, `level apply` → 0, `applied 2 commands to assets/rooms/yard.json:`, `level check yard` → 0, `tungsten level check: no room findings`; `asset build --check` → 0, `no drift: 3 families, 23 files and 23 entries hold`; `asset review sprites` → 0, `round 1: …/target/tungsten/review/sprites/index.html`; `new feature beacon` → 0, `Next: cargo test --test game beacon`, `new enemy grunt` and `new status burning` → 0, `tungsten check: no errors`, then `cargo test` → 0, `192 passed`; `engine` → 0, `/home/joker/Projects/Tungsten`; A15's window script (`move_right` held from frame 10 to 70) → 0, `the player's x at frame 80: 859.99951171875 (past 700)`, and again in `templates/basic`, `{"health":[5.0,5.0],"position":[859.99951171875,344.0]}`. Not built (A14): `save dump` and `save diff`, and a resolved-schedule dump, Later at the close; `tungsten new screen` and the `ui` probe, Later (`ROADMAP.md:114`); the kit's `explain` functions are no command, their recipes' tests their check. A15 needs no fix: the probe finds the window run walks the player to x 860 as the headless run does, so its known-issues row goes. The census's PNGs are drawn (421 to 3,612 colours) and the sheet, looked at, shows nine prefabs and an empty `bolt` cell: the bolt draws at frames 5 and 20 and is gone by 60 on the ten-prefab sheet, where a `bolt,gem` sheet keeps it at 60; filed as a known-issues row (the hold's jump may spend the projectile's range). Docs only: no code review | `target/template-final-pass/census.sh`, `census.out`, `census/` |
| 8 | 2026-12-14 | landed | `sha256sum perf-runs/713g-eval/harness/eval-2.py` → `29ed564586ea327aa353a46eda107b9ea4edc566129f45fe9003a202fe487be8`, pass 2's `eval.py` at the step's start (`cmp` → 0). The harness's changes, §2.8's: `eval.py` → `11da1bc7817e6f701e95c5f566495dcedfcfae5143b14b8b2cfaf137650e0c68` (`PLAN` this plan, `USAGE`'s gate with `GATE_STALE_PCT, GATE_STALE_H = 60.0, 24`, `REREAD_RE` with `template-final-pass` and "8\.5's (pass\|evaluation)", `NEW_GAME_RE` from pass 3, `pass_number`, `frame-copy-<pass>.md` when present, `check`'s HEAD against `engine.commit`, setup's binary step and 01's half skipped in `setup` and `base` when no `e01` brief); `briefs-3.json` → `e185cde5dc96e522be2f68de500dafc42416447640ddd9d9e2d798c06cc6cba0`, its six objects (`copy.enemy`, `copy.room`, `copy.sound`, `copy.status`, `copy.prefab`, `copy.probe`) each equal to `briefs.json`'s; `frame-copy-3.md` → `36a19cb810ce16795f546890465be8b80f5cad155492bce5b632c4e5b98a2f40`, `frame-copy.md` with "or `tungsten new`." → "or `tungsten new` to make a game." and nothing else; `NEW_GAME_RE` held on 13 commands (`tungsten new enemy grunt`, `new status burning`, `new feature x`, `new --help` and `-h` pass; `tungsten new my-game`, `new .` and `cargo run -p tungsten-cli -- new g` void). `status -p 1` and `status -p 2` → exit 0 before the edits, after them and after setup, the three outputs byte-identical (`cmp` → 0). `setup -p 3` → exit 0, `setup done` (moves: W's `engine` to `runs/2/engine`, `e01-last` to `runs/2/`, no project folder; the engine exported at `6da96068` as `d802d72e`; `binary`: `2.1.346 (Claude Code)` from the 2.1.346 extension, where the plan wrote 2.1.345; `cli` 57 s; the warm copy's build 190 s, test 21, clippy 42, doc 5, check 0; `e01_half`: "skipped: the briefs hold no e01 task"). `base -p 3` → exit 0, ten lines, each `pass`, none 01's: the copy's `cargo test` 189 passed, clippy 0, `tungsten check` 0, the start `9 frames … passed`, the tree clean; the fixture's `tungsten check` exit 1 (`unknown sprite ID `enmy`; did you mean `enemy`?`), both breaks `cargo test` exit 101 with 177 failed and the start exit 1, the sprite undone `tungsten check` 0 and `cargo test` 101 failing `sample::every_enemy_stands_at_the_run_start`. `probe -p 3` → exit 0, its 11 lines `pass`, `sentinel absent from transcripts` among them (haiku at low, 0.3 min, USD 0.0097, 5 tool calls). The gate before the probe: open, 78.8 GiB free, the week 0.0 % fetched 2.4 h before, not stale; the meter's week resets 2026-12-21T08:00Z, and 0 % fourteen hours into it is recorded as read (only `/usage` refreshes it). | `perf-runs/713g-eval/harness/{eval.py,eval-2.py,briefs-3.json,frame-copy-3.md,setup-3.json,base-3.json}`, `perf-runs/713g-eval/runs/probe3/`, `target/template-final-pass/step8-*.log` |
| 9 | 2026-12-14 | landed | The five, one at a time, each `workspace <task> -p 3` then `launch <task> -p 3` in a 10G scope, on 2.1.346 at Opus 5.5 xhigh, each attempt 1: copy.enemy 8.2 min, copy.room 7.2, copy.sound 3.2, copy.status 7.7, copy.prefab 1.3; each launch's gate open (74.3–78.8 GiB free, the week 0.0 % fetched 2.43–2.89 h before, not stale). Scripted: four `complete`, copy.sound `void` (2 findings), read by hand and reviewed false: both are one call at 22:42:48, an `rg` for `example-01` over three cargo config paths (a parent config sought for the profile warning) that printed nothing from them (W holds no `.cargo`; the repository's `.cargo/config.toml` has no match, `rg` exit 1), its result the run's own `Cargo.toml:35` and `.cargo/config.toml` and the build folder's parent's two names, 20 s after the named test first passed, as pass 1's copy.status and pass 2's e01.status. Two fresh verifiers a run (general-purpose subagents at xhigh, given the brief, its done line, the named tests, the diff, the log and the transcripts, never this plan), all ten `complete`: their verdicts set each final, their notes in each `verdict.json` (the charger's repeat and 200 px edge, the room's inner walls and tileset, the pop's descent, the douse one fixed step late, untested). From copy.room on their brief adds the frame's own wrong-turn definition and pass 2's rule that a refused command is none (e01.status.12); copy.enemy's two split on its log's .1 and .6, both refusals, so 0 confirmed. Wrong turns, confirmed + unlogged: enemy 0 + 2, room 1 + 0, sound 0, status 1 + 1, prefab 0. `python3 -B perf-runs/713g-eval/harness/eval.py status -p 3 --set copy` → exit 0, the five `complete`, `final`. The `scope_ok` one-liner → exit 0: five runs, each `scope` `engine_status` "", `status_exit` 0, `head_exit` 0, `engine_head` = `setup_commit` = `d802d72eded26c0025d11f417e709be4ac55e592`. `python3 -B perf-runs/713g-eval/harness/eval.py compare 2 3 -p 3` → exit 0: `copy.enemy complete → complete, turns 72 → 75, errors 2 → 1, files 15 → 18, wrong turns 0 → 2, 9.8 → 8.2 min, USD 4.21 → 4.18, log rows 8 → 6`; `copy.room … 59 → 62, 2 → 2, 17 → 21, 0 → 1, 7.6 → 7.2, 3.12 → 3.42, 4 → 6`; `copy.sound … 35 → 44, 0 → 1, 7 → 9, 0 → 0, 3.8 → 3.2, 1.47 → 1.93, 3 → 5`; `copy.status … 77 → 73, 5 → 2, 24 → 22, 0 → 2, 9.4 → 7.7, 3.88 → 3.72, 6 → 9`; `copy.prefab … 18 → 18, 0 → 0, 1 → 1, 0 → 0, 2.0 → 1.3, 0.65 → 0.66, 2 → 2`. Totals, pass 2 → 3: turns 261 → 272, errors 9 → 6, wrong turns 0 → 5 (pass 3's verifiers read each transcript for unlogged ones; pass 2's five read none), 32.6 → 27.6 agent-minutes, USD 13.33 → 13.91, log rows 23 → 28, beside a binary moved from 2.1.327 to 2.1.346 and the scaffolds (copy.enemy, copy.room and copy.status each ran `tungsten new`'s). | `perf-runs/713g-eval/runs/3/`, `perf-runs/713g-eval/harness/launch-3-copy.*-a1.out`, `target/template-final-pass/step9-{status,compare}.log` |
| 10 | 2026-12-14 | landed | §2.9's changes to 7.16's demo, its originals kept at `target/template-final-pass/g-backup/`: `demo.py` (`CLAUDE` pass 3's binary `target/713g-eval/bin/claude`, 2.1.346; `PLAN` this plan; `gates()` §2.8's meter with the stale rule; `frame()` reads `frame-guide.md` for any try but try 1), `version.sh` (the pointer check names `tungsten engine`; `root_of` runs the try's CLI's `tungsten engine` in the copy, `metadata_root` `cargo metadata`'s, checked equal at A and at B), `frame-guide.md` (7.16's `frame-copy.md` with "or `tungsten new`." → "or `tungsten new` to make a game.", nothing else); caps 7.16's, 45 min and USD 15. `demo.py setup try-2 6da960684bf1a27014ee491abd216e8a68b2779e` → exit 0 (`setup done`): the CLI `tungsten 0.122.0` in 58 s, the scratch engine at A `afffda12` and B `aec7eb0a`, the warm build 357 s, the four copies clean, the checkout `/home/joker/.cargo/git/checkouts/engine-git-61302f0b2489b4ab/afffda1`. `python3 -B perf-runs/716-guidance/demo/demo.py list try-2` → exit 0: Claude Code 2.1.346 lists `/home/joker/tungsten-eval/716/try-2/copy-list/CLAUDE.md` "which only imports" `…/copy-list/AGENTS.md`, beside the owner's global `CLAUDE.md` and `RTK.md`; Codex 0.160.0 "One **AGENTS.md** was provided: `/home/joker/tungsten-eval/716/try-2/copy-list/AGENTS.md`". `bash perf-runs/716-guidance/demo/version.sh try-2` → exit 0, its 14 lines `pass`, none `FAIL`, and `version check: OK`: `it names the pointer: tungsten engine`, no GitHub page, fixed path or version; `rev A afffda12: <root> = …/engine-git-61302f0b2489b4ab/afffda1`, `A's root is cargo metadata's`, A's guide without the marker; `rev B aec7eb0a: <root> = …/aec7eb0`, `B's root is cargo metadata's`, `the root moved with the pin`, B's guide with the marker; the copy back at A. The two sessions (Opus 5.5 xhigh, gate open at 67.3 and 67.1 GiB, the week 0.0 %): copy.status `6a8cc3bc` exit 0, 6.7 min, USD 3.24, 78 turns; copy.room `ad90cdf2` exit 0, 5.8 min, USD 2.81, 75 turns; each sentinel absent. Their reads, by 7.16's `mine.py reads --demo` (written to `try-2/reads-demo.{md,json}`, 7.16's own restored, `cmp` → 0): copy.room, first index read call 3 at 0.2 min, `docs/levels.md`, first edit call 16 at 0.8 min, 145 lines of `levels.md`, 26 of the kit listing and 27 of the tools README delivered before it; copy.status, first index read call 5 at 0.3 min, the guide (`docs/getting-started.md`), first edit call 29 at 2.1 min, 305 lines of the kit listing, 15 of the guide, 2 of the cookbook and 181 of `tungsten-kit`'s sources before it; no Skill call, no preview. Each reads an index target in the checkout before its first edit, so §2.9 passes. `tungsten engine` ran in both: copy.room at call 2 (23:10:53, 7 s in), copy.status at call 4 (13 s in) and again at 56; neither ran `cargo metadata`. Their 11 log rows go to Step 11 (§2.10). | `perf-runs/716-guidance/demo/{demo.py,version.sh,frame-guide.md,setup-try-2.out,launch-try-2-copy.*.out}`, `perf-runs/716-guidance/demo/try-2/` |
| 11 | 2026-12-14 | landed | The merge (`S/merged.md`, a fresh-context subagent on `S/brief-merge.md`, `S` = `target/template-final-pass/seams`): 9 rows, EV-67–75, and 8 §2.12 entries, the 39 log rows (pass 3's 28, try 2's 11) each cited once. Verifier 1 (EV-67–71, #1–4, the Classes, Fixes and Check; `S/verify-1.md`): 10 items, 5 confirmed, 5 corrected, 0 dropped; verifier 2 (EV-72–75, #5–8; `S/verify-2.md`): 8 items, 6 confirmed, 2 corrected, 0 dropped; each correction is in §2.11 and §2.12. `python3 -B perf-runs/713g-eval/harness/eval.py seams --check docs/plans/template-final-pass.md -p 3 --first 67` → exit 0, "9 seam rows, 28 log rows, 28 citations, 0 problems". The guidance rows by hand against `perf-runs/716-guidance/demo/try-2/copy.{status,room}/log.md`: 11 logged (status 6, room 5), 11 cited once (EV-67, EV-68, EV-70, EV-74, EV-75; #1 two, #2, #4 two, #7), 0 problems. With a pass 4: not run, no pass 4 (all five tasks `complete`). `task`-class rows 2 (EV-72, EV-74), for Later :13 at the close. The fixes: `doc`, the guide's effects bullet (`suppressed_by`, `on_end`; EV-72), `docs/assets.md`'s prefab `z_order` (EV-73), `docs/levels.md`'s `SpawnedRoom` (EV-74); `8.5`, the command line's, in its own `fix(cli)` commit: `tungsten new feature`'s report names what a feature with nothing to register drops (EV-68), and the refusal of a name `tests/game/main.rs` binds names a companion part's own, `charge` beside `charger` (EV-71); `known-issues`, EV-67's and EV-69's rows; `Later`, EV-70's and EV-75's lines; those four name the pass "8.5's", as 7.13g's rows do, where the merge wrote this plan's name. `/code-review medium` on the CLI diff, 4 findings: the note, followed, left `mod.rs`'s `pub mod` lines, imports and plugin and the test's `use` line, so the game would not build (important): fixed, the note naming all of `mod.rs` but the functions a state calls, and the clock test with its `use` line; the note named the snapshot when none was edited: fixed, its clause only after the edit, asserted in `the_snapshot_is_left_alone_when_the_game_has_none`; "keeps the spawns" where the made `mod.rs` holds none: fixed by the same rewording; the refusal's way out shows on a rerun of the same part too: stands, as the refusal cannot tell a rerun from another part's binding without a per-part marker and the clause is conditional ("a part that goes with another"), its assert moved from `a_second_run_is_refused` to a new cross-part test, `the_feature_beside_an_enemy_takes_a_name_of_its_own`. Clippy's `single_match_else` on the fix → an `if let`. `cargo test -p tungsten-cli --locked` → exit 0 (256 passed, 14 passed); `cargo clippy -p tungsten-cli --locked --all-targets -- -D warnings` → exit 0; `cargo fmt -p tungsten-cli -- --check` → exit 0; `just api-check` → exit 0, "Public API snapshots current: 4 crates, the kit's components and the command line". `just ctx` → exit 0, "Agent context checks: OK"; `just repo-check` → exit 0. Moves: `tungsten new feature`'s report gains a note, `Next:` now its 13th line, and the refusal a clause; no kit digest line, 02 guard, template schedule snapshot or API snapshot. | `target/template-final-pass/seams/`, `target/template-final-pass/s11-*.log` |

## Follow-ups

- A fresh `tungsten new` copy fails `cargo fmt --check` until formatted, which the guide's first commands do (`docs/getting-started.md:21`) and `just template-check` does for its copy (Step 3): `new` could run rustfmt over the sources it renames, so the copy passes as made.
