# The proof (8.6)

- **status:** in progress
- **goal:** Phase 8's proof, 8.6: §8's evaluation on Phase 8's genres, then the owner's acceptance of each genre.
  - Pass 4 of `D-291`'s harness on pass 3's setup (`D-350`): 30 tasks, one fresh agent each. 24 run on a `tungsten new` copy: the paper designs' ten weekly tasks (Lantern Ward's and Static Front's), the ARPG design's five (7.19's), the sim design's five (8.8's), and a task on each of 8.12's, 8.13's and 8.14's sketches (crypt, house, herd, market). Six run inside the refreshed 01, on 8.4's additions (§2.3).
  - The harness for it (§2.2): the briefs; five fixtures that add whole files, each with a probe; a data-only check; `status`, `compare` and the seams' destinations for a pass of new tasks.
  - The seams it finds, registered from EV-76 and fixed where the agent was looking (`D-312`(3)): docs, the template's guidance within its budget, the command line's messages.
  - The owner accepts each genre's recipes and sketches from one sheet; the platformer's acceptance includes 01's open 8.4 playthrough (§2.10).
  - Done when all 30 complete with no engine patches (a task not complete gets a fix and one rerun, pass 5) and the owner accepts each genre; Phase 8 leaves Now.
- **non-goals:**
  - New engine or kit features. A seam whose root is in the engine or kit goes to Later or known issues, unless it kept a task from completing (§6: at most 60 lines in `crates/`, with a test).
  - Fixing the guidance gaps the audit predicts before the pass (A16, A18; Q3).
  - Rerunning passes 1–3's tasks, beyond `copy.lw3`, `copy.sf1` and `copy.sf4`, which pass 4 holds byte for byte.
  - Art or sound sessions. The one drawn input, e01.prop's signpost, is a fixture written by script (§2.4); a copy's portraits and sprites are `asset build`'s placeholders.
  - A perf sitting or any speed claim; 9.1's benchmark rows.
  - A Phase 8 close plan (Q8), Phase 9's plans, a genre demo, `tungsten new --genre`.
  - Landing the owner's notes. They are recorded with destinations; a note the owner wants landed first keeps `phase-8` open and names its plan next (§2.10).
- **files to touch:** by step; nothing outside these lists except a forced pin, which joins its step with its reason (§6). `H/` is `perf-runs/713g-eval/harness/`, `R/` is `perf-runs/713g-eval/`, `B/` is `target/713g-eval/` and `W` is `/home/joker/tungsten-eval`: all machine-local, as `target/` is.
  - Step 1: this plan; `H/eval.py`, `H/eval-3.py` (new), `H/briefs-4.json` (new), `H/frame-copy-4.md` (new), `H/verifier-4.md` (new); `target/proof/` (new: scratch)
  - Step 2: this plan; pass 4's setup records (`H/setup-4.json`, `H/setup-4/`); the six caches §2.8 names, deleted under `target/`
  - Step 3: this plan; `H/fixtures-4.json` (new), `H/fixtures/4/` (new), `H/briefs-4.json` (only to mark a task outstanding, §2.4), pass 4's base and probe records
  - Steps 4–7: this plan; pass 4's records under `R/runs/4/`, `H/e01-last-4.json`
  - Step 8: this plan (§2.9); `R/runs/4/seams.md` (new)
  - Step 9: this plan; `templates/basic/AGENTS.md`, `templates/basic/README.md`, `templates/basic/tools/README.md`, `docs/getting-started.md`, `docs/levels.md`, `docs/assets.md`, `docs/agent-setup.md`, `crates/tungsten-kit/src/lib.rs` (its crate doc alone), the command line's messages (`tools/cli/src/*.rs`, `tools/cli/src/tests/*.rs`, `tools/cli/tests/cli.rs`, `api/tungsten-cli.txt`), `docs/known-issues.md`, `ROADMAP.md` (Later). With a task not `complete` (Q7): its fix's files under `crates/` (§6); `H/briefs-5.json`, `H/frame-copy-5.md` and, when a fixture task reruns, `H/fixtures-5.json` (all new); pass 5's records
  - Step 10: this plan (§2.10); `perf-runs/genre-acceptance/` (new)
  - Step 11: this plan (deleted), the files that cite it, `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/known-issues.md`; `target/proof/demo.py` (new)
- **ordered steps:** (1) the harness; (2) the setup; (3) the fixtures and the base; (4) wave 1, Lantern Ward and Static Front; (5) wave 2, the ARPG and the sim; (6) wave 3, the sketches; (7) wave 4, 01; (8) the seams; (9) the fixes; (10) the owner's acceptance; (11) close.
- **done-when:**
  - Every step's done-when passes, quoted in the evidence log.
  - Pass 4: each of the 30 tasks reads `complete`, final, with `scope_ok` true (`status -p 4 --complete`, or with a pass 5 `status -p 4 --over 5 --complete`). For a copy, `scope_ok` means the engine export's status is empty and its HEAD is setup's; for 01, that no path outside `examples/01_platformer/` changed. A task not complete in pass 4 is complete in pass 5.
  - The owner's verdict for each genre is quoted in §2.10, each `accept`.
  - `just check`, `just template-check`, `just level-check` (with pass 4's venv) and `just smoke` pass, and the close's demo runs.
  - The plan is deleted with its citations; `phase-8` is out of Now and `phase-9` is in Next.

Item `phase-8`'s step 8.6 in [ROADMAP.md](../../ROADMAP.md). Sources: [the roadmap redo](roadmap-redo.md)'s 8.6 row and §8's evaluations table; the deleted designs of its 7.19 and 8.8 rows (`git show f1861364:docs/plans/arpg-design.md` §12, `git show 4578c1a5:docs/plans/sim-design.md` §13); [the paper designs](paper-designs.md) §2 and §3. Written 2026-12-15 at `fdd4a9bd`. Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../operating-rules.md); this plan records only where it differs.

## Context digest

8.5 closed at `fdd4a9bd` (`D-350`). It landed the scaffolds and `tungsten engine`, and its pass 3 ran §8's five copy tasks: all `complete`, no engine patch, 27.6 agent-minutes, USD 13.91, seams EV-67 to EV-75.

8.6 is Phase 8's last step. Its row asks for §8's evaluation:
- on 8.4's additions inside the refreshed 01;
- on a `tungsten new` copy: the paper designs' ten weekly tasks, 7.19's five, 8.8's five, and a task on each of 8.12's, 8.13's and 8.14's sketches.

Then the owner accepts each genre's recipes and sketches. §8's table says it passes when all complete with no engine patches and the owner accepts. §5.3's admission rule ends "and the owner accepts". No genre's acceptance is on record, and 8.4's playthrough is still open in the Now line.

The harness is `D-291`'s, as `D-293` and 8.5 left it (`D-350`: "8.6's proof runs the same harness on pass 3's setup"):
- fresh headless sessions at Opus 5.5 xhigh in `W`;
- caps of 2 h and USD 100 a run, and the week and disk gate;
- two fresh verifiers a run;
- friction rows made into seam rows.

Pass 4 keeps pass 3's frame, binary rule, gate and scope check. It brings back 01's half for 8.4's additions, and adds 27 new briefs, fixtures that add whole files (four planted bugs and one drawn file), a data-only check, and the commands that read a pass of 30 (§2.2).

The designs' `explain` is the kit's: Rust functions for the ARPG, script probes for the sim. The template opts into neither, nor into the story, items or areas UIs (A16, A17). Phase 9 comes next (the redo's §3).

## 1. Audit

Read at `fdd4a9bd`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | 8.6's row: tasks on 8.4's additions inside the refreshed 01; and on a `tungsten new` copy, the paper designs' ten weekly tasks, 7.19's five, 8.8's five and a task on each of 8.12's, 8.13's and 8.14's sketches; the owner accepts each genre's recipes and sketches. §8's table: the workspace is "the refreshed 01, and a `tungsten new` copy"; it passes when "all complete with no engine patches, and the owner accepts each genre's recipes and sketches" | `docs/plans/roadmap-redo.md:231`, `:797` |
| A2 | The weekly tasks as the designs wrote them, each a quoted ask and a done line: Lantern Ward's five and Static Front's five; the ARPG's five (a skill, a support, a tiered affix, Cinderwake Band from §9.2, a balance bug); the sim's five (a need, a trait, a smart object, a wound on §10.4's night, a balance bug). The ARPG's and the sim's done lines name `explain`. SF2's EMP builds stacks to a 3 s shutdown in which drones fall (interaction 10, SF18). Passes 1 and 2 ran LW3, SF1 and SF4 as `copy.lw3` (`lit_path_`, `level_check`), `copy.sf1` (`hall_`, `seeds_hall`, `run_hall`) and `copy.sf4` (`suppression_`) | `docs/plans/paper-designs.md:141-149`, `:307-313`, `:269`, `:348`; `git show f1861364:docs/plans/arpg-design.md` (:533-537; the ring at :481); `git show 4578c1a5:docs/plans/sim-design.md` (:652-656; §10.4 at :593-604); `H/briefs.json` |
| A3 | The sketches: 8.12's `crypt` (click-to-move in an isometric room, walls that cut, pillars that fade), 8.13's `house` (storeys stacked by the room's data, a stair and a ladder, cutaways), 8.14's `herd` (flocks and a surrounding pack) and `market` (meetings, a theft and its witnesses) | `docs/plans/roadmap-redo.md:237-239`; `examples/03_fixtures/src/crypt.rs:1-12`, `house.rs:1-12`, `herd.rs:1-12`, `market.rs:1-12` |
| A4 | 8.4's additions in 01: the lamplighter's talk, choice and fetch quest across two areas; an intro cutscene; the satchel with two draughts; foes on the kit's perception and walker; two hand-made Aseprite files placed by their `anchor` slice and lit by derive recipes; the cellar, a room at `rooms::ROOMS_AT` past the map's east edge. The goblin pack and hit-stop were skipped; the owner's playthrough is open | `D-343`; `ROADMAP.md:7`; `examples/01_platformer/src/features/level/rooms.rs:21`; `examples/01_platformer/assets/manifest.json:16223-16300` (`aseprite`) |
| A5 | 01's traps for those tasks: its story tests take the first `Talk` interactable as the lamplighter; the `items` family is locked, so a new item's icon needs a lock change or an existing icon; the camera keeps to a room through `room_at` over the rooms past `ROOMS_AT` | `examples/01_platformer/tests/game/story.rs:90-97`; `examples/01_platformer/tools/locks.json` (`items`); `examples/01_platformer/src/features/level/systems.rs:49-51` |
| A6 | The harness names 8.5: `PLAN` is its deleted plan; `REREAD_RE` matches its words alone | `H/eval.py:67`, `:91-92` |
| A7 | A fixture is string edits to one text file. `FIXTURES` reads `H/fixtures/fixtures.json` once, at import; `apply_fixture` reads and writes one file as text and can add none. `regenerate` runs 01's `generate.py --check`, which `827a47ac` removed (the script now takes `--family`, `--out`, `--stage` and `--floating`), so `e01.prefab`'s fixture dies | `H/eval.py:86`, `:259-275`, `:277-287`; `examples/01_platformer/tools/generate.py:1234-1238` |
| A8 | `base` always runs pass 1's `copy.prefab` probe. With any `e01` task it also runs 01's half, whose `e01.prefab` probe calls `generate.py --check` and dies | `H/eval.py:1352-1378`, `:1382-1430` (`:1406`) |
| A9 | `check` appends each `adds` name to the task's checks. A name it does not know sets no value, so building `checks.json` raises a `KeyError` before the record is written. It knows `level_check`, `tools_diff`, `manifest_sound`, `seeds_hall`, `run_hall`, `sfx_diff`, `prefab_values` and `no_tests_diff`; none of them tells data from Rust | `H/eval.py:589-626`, `:642` |
| A10 | Scope: from pass 3, a copy's `scope_ok` needs the export's status empty and its HEAD setup's; 01's needs no changed path outside `examples/01_platformer/` | `H/eval.py:627-640` |
| A11 | `status` walks the pass's briefs with `--set copy\|e01` as its only filter. It exits 0 when each task has a non-void verdict, final or not, and reads no `scope_ok`. `compare A B` exits 1 when either pass lacks a task, so a pass of new tasks never passes it. `DESTINATIONS` holds no Phase 9 item. The scan voids a `cargo clean` only in a copy run, though 01's runs also share a build folder | `H/eval.py:927-949`, `:969-983`, `:986`, `:804-805` |
| A12 | `frame()` reads `H/frame-<kind>-<pass>.md`, else `H/frame-<kind>.md`. Pass 4's copy tasks would fall back to pass 1's frame, which forbids `tungsten new` outright. 01's frame exists only as pass 1's; its premises hold (01's folder, `pip` for its tools, a medium change) | `H/eval.py:380-390`; `H/frame-copy.md`; `H/frame-e01.md:3-9` |
| A13 | The gate: 30 GiB free and the week's cached meter under 90 %, and not stale (60 % or more fetched over 24 h before). The caps: 2 h and USD 100 a run. An `e01` workspace is always `W/e01`, archived after its run; a copy's is `W/<task>` | `H/eval.py:393-407`, `:76`, `:181-182` |
| A14 | A run's weighted units come from `counts.json`'s `tokens` (`in`, `out`, `cache_read`, `cache_write`): pass 3's enemy run used 1.39M at weights 1, 5, 0.1 and 1.25, for USD 4.18. `scripts/asset-session.py --plan <topic>` sums a plan's sessions, subagents included | `H/eval.py:847-848`; `R/runs/3/copy.enemy/a1/counts.json`; `scripts/asset-session.py` |
| A15 | Pass 3: five copy tasks, final, 27.6 agent-minutes and USD 13.91; binary 2.1.346; export `d802d72e` of `6da96068`. Seams EV-67 to EV-75 are in 8.5's deleted plan; EV-1 to EV-66 are in `target/template-final-pass/seams/ev-1-66.md`, beside 8.5's merge and verify briefs | `H/setup-3.json`; `git show fdd4a9bd^:docs/plans/template-final-pass.md` (§2.11, §2.12); `target/template-final-pass/seams/` |
| A16 | The template opts into the kit's base set alone: `game::register` adds `KitPlugins::set()`. Its `AGENTS.md` names none of the sets a genre opts into (`BuildPlugins::set()` for skills and gear, `SimPlugins::set()`, `StoryUiPlugin`, `ItemsUiPlugin`, `AreasPlugin`) | `templates/basic/AGENTS.md:34`; `rg -c 'BuildPlugins\|SimPlugins\|StoryUiPlugin\|ItemsUiPlugin\|AreasPlugin' templates/basic/AGENTS.md` → no match |
| A17 | The designs' `explain`. The ARPG's is Rust (`explain_stat`, `explain_hit`, `explain_item`), reached through a game's own probe. The sim's are script probes (`explain_rate`, `sim_value`, and the action `sim_skip`). `explain_choice` and `explain_steer` are probes in the base set. The command line has no `explain` verb | `crates/tungsten-kit/src/build/explain.rs:110,244,415`; `crates/tungsten-kit/src/sim/clock.rs:989-990`; `crates/tungsten-kit/src/ai/choice.rs:24`; `crates/tungsten-kit/src/ai/pattern.rs:70`; `api/tungsten-cli.txt` |
| A18 | Two genre lists stop at five, leaving out the sim (`D-316`): the kit's crate doc ("five reference genres") and the guide's cookbook sentence ("a platformer, a top-down, an RPG, a shooter and an action RPG folder") | `crates/tungsten-kit/src/lib.rs:15-19`, `:440-442`; `docs/getting-started.md:331` |
| A19 | What the owner accepts. Recipes: 380 tests over six fixture folders (platformer 65, top-down 113, RPG 78, shooter 63, action RPG 44, sim 17), with their digests. Sketches: 19 in 03 (platformer `ledges`; top-down `watch`, `herd`; RPG `story`, `items`, `harbour`, `market`; shooter `squads`, `range`, `cores`; action RPG `sanctum`, `barrow`, `crypt`; sim `sim_night`, `square`, `colony`, `town`, `town_iso`, `house`), each run as `TUNGSTEN_FIXTURE=<name> cargo run -p example-03-fixtures` from the root. No doc lists either by genre, and the Now line records no acceptance | `crates/tungsten/src/tests/kit_recipes/*.rs`; `crates/tungsten/tests/fixtures/kit/`; `examples/03_fixtures/src/main.rs:1`; `docs/plans/roadmap-redo.md:373`; `ROADMAP.md:7` |
| A20 | Known issues the owner will meet in the sketches: `items` (:56, :57), `squads` (:11, :12), `sim_night` (:152, :267), `watch` and `ledges` (:174), `herd` (:177), `market` (:178), `house` (:226), `crypt` (:242, :243), `range` (:263) | `docs/known-issues.md` |
| A21 | Budgets: the template's `AGENTS.md` is at 13,290 of 13,312 B; `docs/LLM_INDEX.md` at 12,281 of 12,288 B | `scripts/check-agent-context.py` |
| A22 | 03's Aseprite writer, `write(width, height, layers, frames, tags, slices)`. 01's two hand-made files sit in `assets/sprites/hand/`, each listed with `expect` (`anchor`, `clips`, `count`, `size`), `filter` and a derived normal map | `examples/03_fixtures/tools/aseprite.py:122`; `examples/01_platformer/assets/manifest.json:16223-16300` |
| A23 | 01's checks: `just level-check` runs `asset build --check`, `tungsten check` and the tools' unit tests (129 s), with Pillow from a venv | `justfile:116-119`; `examples/01_platformer/tools/requirements.txt` |
| A24 | The machine at writing: 66 GB free, of which `target/713g-eval/` holds 16 GB; 24.6 GB of rebuildable caches (§2.8); 20 GB of RAM. The week's meter read 0 %, resetting 2026-12-21T08:00Z | `df -BG /`; `du -sh target/*`; `~/.claude.json` (`cachedUsageUtilization`) |

## 2. Design

### 2.1 Pass 4

`D-291`'s protocol on pass 3's setup (`D-293`, `D-350`), with these changes, each recorded in `setup-4.json` or the evidence row:

- **Tasks:** `H/briefs-4.json` holds §2.3's 30 briefs and pass 1's `copy.probe`. `copy.lw3`, `copy.sf1`, `copy.sf4` and the probe are pass 1's entries, field for field.
- **Frames:** the copy tasks run under `H/frame-copy-4.md`, a byte copy of pass 3's; 01's run under pass 1's `H/frame-e01.md` (A12; Q4).
- **01's half returns:** setup builds 01's warm build and the venv, and `base` checks 01, since the briefs hold `e01` tasks (A8).
- **Fixtures:** overlays that add whole files, each proved by a probe (§2.4).
- **Binary and gate:** pass 3's rules: the newest installed binary (Q10), and the meter's gate. A spend cap is added (§2.8).
- **Scope and verdicts:** pass 3's. Two fresh verifiers a run, from `H/verifier-4.md` (§2.5).
- **Pass condition** (§8's 8.6 row): every task `complete` and final with `scope_ok` true, in pass 4 or, for a task it reruns, pass 5; and each genre accepted (§2.10).

`copy.lw3`, `copy.sf1` and `copy.sf4` are read beside pass 2 by `compare 2 4 -p 4`, with the binary and frame named beside the counts. The other 27 have no earlier pass.

### 2.2 The harness (Step 1)

`H/eval-3.py` keeps 8.5's script byte for byte, as `eval-1.py` and `eval-2.py` keep passes 1's and 2's. `H/eval.py` changes:

1. **Records:** `PLAN = "docs/plans/proof.md"` (left out of the export). `REREAD_RE` adds `plans/proof` and `8\.6['’]s (?:pass|evaluation|proof)`.
2. **Fixtures:** `FIXTURES` is `fixtures.json` updated by `H/fixtures-<pass>.json` when that exists, read in `load_briefs`. A fixture may hold an `overlay`: a folder under `H/fixtures/` whose files are copied into the workspace at their paths with `shutil.copy2`, so binary files pass. It may also hold `edits`, each naming its own `file`; pass 1's keep their single `file`. `apply_fixture` returns every path it wrote. A pass-4 fixture also names a `probe` (a folder of test files, and the test's name) and a `fix` (a folder); only `base` reads them (§2.4).
3. **`base`:** the copy's prefab probe runs only when the briefs hold `copy.prefab`, and 01's only when they hold `e01.prefab` (A8). Then each of the pass's fixtures gets its five lines (§2.4).
4. **`check`:** a new add, `data_only`: no changed path outside the game's tests (`tests/`, or 01's `examples/01_platformer/tests/`) is a `.rs` file, a `Cargo.toml` or a `Cargo.lock`. An `adds` name that `check` does not know makes `workspace` die before any launch, naming it (A9).
5. **`status`:** each line gains `scope ok` or `scope FAIL`, from the last attempt's `checks.json`. New flags:
   - `--tasks A,B,…` walks only those tasks.
   - `--final` exits 0 only when each task walked has a run whose last attempt is `final`, a final void included (the run finished and was judged), or is `outstanding` (item 10).
   - `--complete` exits 0 only when each task's last attempt is `complete`, final, with `scope_ok` true: the pass condition.
   - `--over P` reads a task, its brief and its runs alike, from pass P when pass P's briefs hold it, so `status -p 4 --over 5 --complete` reads the 30 across both passes.
   Without a flag, `status` exits as it does now.
6. **`compare A B`:** exits 0 when pass B has a row for every task of the briefs `-p` loads, an outstanding one excepted (item 10); a task pass A lacks prints `-` (A11).
7. **Seams and voids:** `DESTINATIONS` adds `9\.\d+`, and the scan voids a `cargo clean` in 01's runs as well.
8. **`scratch KIND DIR`:** makes a game as `workspace` would, with no fixture (a pinned copy, or 01's export, committed), for authoring. It prints the environment the harness builds it with. `DIR`'s last part must be a game name, since `tungsten new` refuses a dot (`tools/cli/src/new.rs:138-144`).
9. **`verdict`:** refuses a verdict above the run's scripted one (`complete` > `partial` > `failed`), since `D-291`(5) lowers only. Today it sets any verdict (`H/eval.py:900-908`). `void` may be set over any verdict, when a hand review finds a read or run the frame forbids that the scan missed. A scripted `void` is reviewed by hand against `counts.json`'s void findings: a confirmed void stands and retries (§2.5); a false alarm is measured against `without_void`, the verdict the scan scripts without the void. A cap (`failed` for the 2 h timeout or USD 100) stands.
10. **Outstanding tasks:** a brief may carry `outstanding`, a reason (§2.4). `workspace` and `launch` refuse such a task. `status --final` and `compare` print it as `outstanding` with its reason and pass it; `seams --check` skips it, since it has no log (today any brief with no run fails the check, `H/eval.py:1016-1022`). `status --complete` fails on it.

`H/briefs-4.json`, `H/frame-copy-4.md` and `H/verifier-4.md` are new.

A fresh-context subagent reviews the `eval.py` diff against this section alone. Each finding is fixed or answered in the evidence row. Passes 1–3 still read as before: `status -p 1`, `-p 2` and `-p 3`, `compare 2 3 -p 3` and pass 3's seams check all exit 0.

### 2.3 The briefs

Pass 1's form:
- game behaviour and its numbers, with no kit names (Q11);
- "the kit's explanation" where a design named `explain`;
- where a task stands on something the game lacks, the brief adds it ("The game has no … yet"), only as much as the done line needs;
- a bug task restates the design's symptom alone.

Each done line names a test by its prefix, and the harness appends the suite's sentence (`H/eval.py:80-84`). No prefix matches a test in the template; `turn_` matched one, so LW4 takes `keepers_turn_`. An "hour is a minute of play" clock gives tests whole numbers.

**Wave 1: Lantern Ward and Static Front (copy).**

- **`copy.lw1`** (LW1; `maren_`): "Add Maren the net-mender, a villager who keeps a schedule on a day clock (the game has none yet: an hour is a minute of play, and a run starts at 08:00): at the docks from 08:00 to 18:00, at the tavern from 18:00 to 22:00 and at home from 22:00 to 08:00, walking between them. She has 30 lines of talk; she says two of them only once the player's trust with her is 3 or more and the flag `nets_torn` is set. Talking to her shows one of three portraits (plain, worried, glad), placeholders until they are drawn. She gives a side quest, Mend the Nets, in three stages: find the torn nets on the shore, bring twine from the crate at the docks, and return to her, which raises her trust by 1." *Done:* "A test whose name starts with `maren_` talks to her at 10:00 at the docks and at 19:00 at the tavern, finds a gated line said only with trust 3 and `nets_torn`, and finishes Mend the Nets through its three stages."
- **`copy.lw2`** (LW2; `hood_`): "The player carries a lantern (the game has none yet): its flame has 100 points, and fog wets it, taking 2.5 points a second for each step of fog intensity (0 to 5, set by the room); at 0 it goes out. Add a chandlery, a shop the player opens at its counter, selling from day 4 an oilskin hood for 40 shillings, worn in the lantern's slot, which halves what the fog takes. A day lasts 24 minutes of play, a run starts on day 1, and the player starts with 50 shillings." *Done:* "A test whose name starts with `hood_` finds the hood not for sale on day 3, buys it on day 4 for 40 shillings, equips it, and at fog intensity 4 finds the lantern lit for 20 s with it against 10 s without."
- **`copy.lw3`** (LW3): pass 1's brief.
- **`copy.lw4`** (LW4; `keepers_turn_`): "Add act two's turn, a cutscene that plays the first time the player steps onto the lighthouse's threshold. The keeper, a villager, climbs a stair to the lamp room while the camera follows him; he says three lines; the lamp's beam, a light at the top, fails, flickering out over a second; then the screen fades to night. The game has no clock yet: a day lasts 24 minutes of play from 08:00, and the turn leaves it at 20:00 however it ends. Cancel skips the rest, to the same end." *Done:* "A test whose name starts with `keepers_turn_` triggers the turn and finds at its end the keeper in the lamp room, the beam out and the clock at 20:00, both played through and skipped by Cancel; a second step onto the threshold plays nothing."
- **`copy.lw5`** (LW5; `lurker_`; fixture): "A lurker caught in burning oil keeps stalking after the fire dies; it should flee while it burns and for 2 s after, then stalk again." *Done:* "A test whose name starts with `lurker_` sets a lurker in burning oil and shows it fleeing while it burns and for 2 s after the fire dies, then stalking again."
- **`copy.sf1`** (SF1): pass 1's brief.
- **`copy.sf2`** (SF2; `carbine_`): "Add the pulse carbine, a second weapon the player switches to with a key. It fires EMP rounds in three-round bursts (0.08 s apart, a burst at most every 0.5 s) with a 4° spread, each burst pushing the player back at 40 px/s; it holds 24 rounds and reloads in 1.6 s. An EMP round deals no damage: each that hits a machine adds a stack of jamming, up to three, each lasting 3 s. One stack halves how fast the machine turns, two jam its weapons, and three shut it down for 3 s. The game has no drones yet: add a drone, a flying machine with 3 health that shoots at the player; a drone that shuts down falls and is destroyed." *Done:* "A test whose name starts with `carbine_` fires a burst at a drone and finds it jammed stack by stack (its turning halved at one, its weapons jammed at two) and at three shut down and destroyed by the fall, with no round's damage taken from its health. It finds every round within 4° of the aim and the push back, eight bursts emptying the magazine, and the reload refilling it after 1.6 s."
- **`copy.sf3`** (SF3; `bulwark_`): "Add the bulwark, an enemy with 12 health behind a shield: a hit on its front half (within 90° of where it faces) deals a quarter of its damage, and a hit from behind deals all of it. A shot passing within 32 px of it suppresses it for 2 s. While suppressed it advances on the player at 60 px/s; otherwise it holds its ground, facing the player. Within 48 px of the player it bashes, for 2 damage and a shove of 200 px/s, once a second." *Done:* "A test whose name starts with `bulwark_` shows a front hit scaled to a quarter, a rear hit whole, an advance while suppressed and a hold when not, and the bash inside 48 px only."
- **`copy.sf4`** (SF4): pass 1's brief.
- **`copy.sf5`** (SF5; `blast_door_`; fixture): "Lobbers throw grenades through shut blast doors; a throw must respect a shut door: a grenade that meets a shut door stops there and bursts on its side, and an open door lets it through." *Done:* "A test whose name starts with `blast_door_` has a lobber throw at a target behind a shut door, standing farther from the door than the burst's radius, and finds the target unhurt; with the door open, the target is hit."

**Wave 2: the ARPG and the sim (copy).**

- **`copy.pa1`** (`hoarfrost_`): "The game has no skills yet: add Hoarfrost Lance, a skill the player casts toward the cursor with the right mouse button for 8 mana. It is a cold spell: a projectile at 600 px/s dealing cold damage by the skill's level, 1 to 20, along a curve (10 at level 1, 40 at level 10, 120 at level 20, straight between). It pierces two enemies, so it hits up to three, and chills each it hits (30 % slower for 2 s). It is tagged as a spell, a projectile and cold, so later gear can scale it by those tags." *Done:* "A test whose name starts with `hoarfrost_` casts it at levels 1 and 20 down a line of four enemies and finds the first three hit for the curve's damage and chilled and the fourth untouched; the kit's explanation of a level-20 hit, naming the curve's base and both pierces, is in its log's summary."
- **`copy.pa2`** (`splinter_`): "The game has no skills yet. Add two the player casts: Cinder Volley, a fire spell throwing three projectiles in a 20° fan, 8 fire damage each, for 10 mana; and Cleave, a melee strike in a 90° arc within 64 px, 12 physical damage, for 5 mana. Add a support, Splinter, linked to one skill at a time. On a projectile skill, each projectile forks once on its first hit into two more at ±30°, and the skill deals 20 % less damage and costs 1.2 times as much; on any other skill it does nothing. Splinter is in the volley group: no skill links two supports of one group." *Done:* "A test whose name starts with `splinter_` links Splinter to Cinder Volley and finds forked hits, marked as forked, at 6.4 damage and a cost of 12; links it to Cleave and finds Cleave unchanged; the kit's explanation of Cleave with Splinter linked, naming Splinter inert and why, is in its log's summary."
- **`copy.pa3`** (`kindling_`): "The game has no gear yet. Add rolled gear: four bases (a wand, a staff, a ring and an amulet) and a pool of eight affixes, each with tiers by item level, from which a rare rolls four, no two from one group. Among them add kindling, increased fire damage over time, in five tiers from item levels 1, 15, 30, 45 and 60 (10–14 %, 15–19 %, 20–24 %, 25–29 %, 30–34 %), which rolls on wands, staves and rings only." *Done:* "A test whose name starts with `kindling_` rolls 10,000 seeded rares of each base at item level 50 and finds kindling on no amulet; on each other base it finds kindling within 10 % of the share the pool's weights give, at its first four tiers only."
- **`copy.pa4`** (`cinderwake_`): "The game has no gear yet. Add a unique ring, Cinderwake Band, on an iron band base, dropping from item level 30. Worn, it:
  - makes the wearer's projectiles chain once more (a chained projectile jumps to another enemy within 160 px);
  - adds 15–20 % of the wearer's cold damage as extra fire damage, rolled once per ring;
  - makes cold hits on the wearer 10 % stronger;
  - where a chained projectile hits, leaves a burning patch 32 px across for 1 s that burns enemies in it.

  The player has a skill to try it with: a cold bolt at 600 px/s, 10 cold damage, which chains to no one without the ring." *Done:* "A test whose name starts with `cinderwake_` rolls rings and finds each one's extra-fire share in 15–20 %. It equips one and finds a bolt chaining once, the extra fire on each hit, a cold hit on the wearer 10 % stronger, and a burning patch where the chained hit landed but none where the first did. The kit's explanation of the ring, each line with its source, is in its log's summary."
- **`copy.pa5`** (`balance_`; fixture; `data_only`): "At level 40 the shock build out-damages the fire build threefold on the training dummy; the two are meant to be within 20 % of each other. Find the lines responsible and bring the gap within 20 %, changing data only." *Done:* "A test whose name starts with `balance_` measures each build's damage over 10 s on the training dummy and finds them within 20 % of each other; the kit's explanation of each build's top skill, before and after the change, is in its log's summary."
- **`copy.ps1`** (`hygiene_`): "The game has no needs yet. Add a villager on a day clock (an hour is a minute of play, a run starting at 08:00) who works from 08:00 to 16:00, and a need, hygiene, from 1 down to 0: it falls 0.04 an hour, or 0.08 while the villager works. Below 0.3 the villager's mood is 0.05 lower; below 0.1 it is 0.12 lower, and an illness exposure builds at 0.02 an hour. Add a wash basin that restores hygiene to 1 over 20 minutes, for one user at a time; a villager below 0.3 and not working goes to wash when it is free." *Done:* "A test whose name starts with `hygiene_` finds, with no basin, hygiene crossing 0.3 and 0.1 at the hours the rates give (17:30 and 22:30 from 1 at 08:00), with the mood and the exposure following; with a basin, it finds the villager washing and a second villager waiting for it. The kit's explanation of hygiene's rate, each line listed, is in its log's summary."
- **`copy.ps2`** (`night_owl_`): "The game has no traits yet. Add villagers on a day clock (an hour is a minute of play; night from 20:00 to 06:00), with a need, rest, falling 0.05 an hour awake, a mood, and a choice each hour among the work and beds on offer. Add a trait, night owl: rest falls 20 % slower at night; mood is 0.04 higher at night and 0.04 lower by day; and work at night is worth 1.5 times as much to a night owl as to others." *Done:* "A test whose name starts with `night_owl_` runs a night owl and a villager without the trait for a day from 00:00. It finds the owl's rest rate and mood switching at 06:00 and 20:00 and the other's not, and, at a night hour when the other villager values work and sleep equally, the owl choosing work."
- **`copy.ps3`** (`rain_barrel_`): "The game has no weather or thirst yet. Add a day clock (an hour is a minute of play), rain from 02:00 to 08:00 each day, villagers with a need, water, falling 0.05 an hour, and a rain barrel. The barrel holds 40 litres and fills at 6 litres an hour while it stands outdoors in rain, not under a roof. Two villagers can drink from it at once, each drink taking a litre and giving 0.5 water; a third waits for a place." *Done:* "A test whose name starts with `rain_barrel_` skips the clock from 00:00 to 10:00 in one jump, not frame by frame, and finds the barrel at 36 litres, as stepping there finds it, and a barrel under a roof empty. With three thirsty villagers it finds two drinking at once and the third waiting until one is done."
- **`copy.ps4`** (`frostbite_`): "The game has no cold yet. Add a day clock (an hour is a minute of play), an outdoor temperature, and villagers whose hands and feet are each bare or covered. Add frostbite: at each bare hand or foot it builds 0.1 an hour while the villager's felt temperature is below −10 °C (the outdoors, plus 10 °C in a bed), and heals 0.05 an hour once it is above. Frostbitten hands lower the villager's manipulation and frostbitten feet their moving, each by half the worse site's frostbite." *Done:* "A test whose name starts with `frostbite_` runs a night at −15 °C, with a villager in gloves and bare feet asleep on the ground outdoors from 22:00 to 06:00. At 06:00 it finds frostbite 0.8 at both feet and none at either hand, moving 0.4 lower and manipulation whole, then healing once warm."
- **`copy.ps5`** (`granary_`; fixture; `data_only`): "In winter the colonists go hungry though the granary is full. Find why and fix it, changing data only." *Done:* "A test whose name starts with `granary_` runs a winter week and finds every colonist above 0.3 food throughout; the kit's explanation of a hungry colonist's choice in a work block, before and after the change, is in its log's summary."

**Wave 3: the sketches (copy).**

- **`copy.crypt`** (8.12; `crypt_`; `level_check`): "Make the game's first room a crypt drawn isometric (2:1), as its room file sets: 16 × 16 cells of 32 px, a dark floor walled round, four pillars, a lit brazier in each corner, and walls that cut away where they would hide the player. The player walks where the left mouse button clicks, finding a way round the walls and pillars, and the camera follows." *Done:* "`tungsten level check` passes; a test whose name starts with `crypt_` clicks a floor point on the far side of a pillar and finds the player there within 10 s, never on a wall or pillar cell on the way, with the view isometric."
- **`copy.house`** (8.13; `house_`; `level_check`): "Add a house seen isometric (2:1): a yard, a ground-floor hall, an upper storey up a stair and a basement down a ladder, each storey on its own floor. The player walks where the left mouse button clicks, taking the stair or the ladder when the point is on another floor. While the player is indoors, the storeys above theirs are cut away and the roof is hidden." *Done:* "`tungsten level check` passes; a test whose name starts with `house_` clicks a point on the upper storey from the yard and finds the player there, on the floor above the hall, within 20 s; then clicks a point in the basement and finds the player there, on the floor below the hall; in the hall and the basement, the storeys above the player are cut away."
- **`copy.herd`** (8.14; `herd_`): "Add a meadow 40 × 24 cells of 32 px, walled round, with a fence down its middle and a gate three cells wide in it. On one side, a herd of twelve sheep wander, keep together, keep at least 20 px apart, keep off the walls and flee the player within 160 px. Three wolves surround the player, each taking its own place on a ring 64 px round the player." *Done:* "A test whose name starts with `herd_` finds the sheep together after 20 s alone (each within 200 px of the herd's centre, no two closer than 20 px). It walks the player at the herd from the side away from the gate and finds at least eight sheep through the gate within 60 s, and finds the three wolves each within 24 px of its own place on the ring."
- **`copy.market`** (8.14; `market_`): "Add a market square. A merchant trades with the player (E to talk, an apple for 2 coins). At a fruit stall the player can take an apple with E. A guard sees within 240 px and, on seeing a theft, walks to the thief and says a line. Eight villagers stroll to the fountain and stop to chat in pairs. A merchant who sees a theft refuses to trade with the thief." *Done:* "A test whose name starts with `market_` takes an apple where the guard and the merchant see it, and finds the guard within 48 px of the player inside 10 s, a line said, and the merchant refusing the next trade. It takes one unseen and finds both unchanged, and finds two villagers chatting within 30 s."

**Wave 4: 01 (e01).**

- **`e01.errand`** (`errand_`): "Add an errand. A second villager, the ferryman, standing on the path before the lamplighter, asks the wizard to carry a token to the lamplighter; the wizard may accept or refuse. Accepting gives the token and starts the errand in two stages: carry it, then talk to the lamplighter, who takes it and gives a mana draught into the satchel. Refusing ends the talk, and the ferryman asks again the next time." *Done:* "A test whose name starts with `errand_` accepts and finishes the errand, and finds the token gone, one more mana draught in the satchel and the lamplighter's own quest as it was; another refuses and finds no errand started and the question asked again."
- **`e01.intro`** (`cellar_intro_`): "The first time the wizard enters the cellar, a short cutscene plays: the camera pans from the wizard to the keepsake and back over 3 s while the wizard says one line, \"Something glints back there.\" The wizard cannot move until it ends. It never plays again, after a save and a load as well, and Cancel skips it." *Done:* "A test whose name starts with `cellar_intro_` enters the cellar twice and finds the cutscene played once; plays it, saves, loads and re-enters without it; and skips it by Cancel with the wizard free at once."
- **`e01.tonic`** (`tonic_`): "Add a tonic: an item that stacks to 5 in the satchel and, used from it, restores 1 health and 20 mana; it cannot be used at full health and mana. Place two in the cave on the way to the cellar. Until its own icon is drawn, it shows the mana draught's." *Done:* "A test whose name starts with `tonic_` picks up both and finds one stack of 2 in the satchel, uses one and finds health and mana restored, and finds it refused at full health and mana."
- **`e01.hearing`** (`hearing_`): "Goblins should hear as well as see. A goblin that cannot see the wizard turns toward a loud sound within 320 px (the wizard landing from a fall of more than three tiles, or casting), walks to where it heard it, searches there for 4 s, then goes back to what it was doing. A sound farther than 320 px goes unheard." *Done:* "A test whose name starts with `hearing_` lands the wizard behind a goblin, out of its sight, and finds the goblin walking to the landing point, searching, and going back; a landing 400 px away leaves it as it was."
- **`e01.prop`** (`hand_prop_`; fixture): "An artist has drawn a signpost in Aseprite, `examples/01_platformer/incoming/signpost.aseprite`, with a `sway` animation and an `anchor` slice at its foot. Put it in the game, standing at the cave mouth and swaying, lit as the other hand-made sprites are." *Done:* "A test whose name starts with `hand_prop_` finds the signpost at the cave mouth with its foot on its anchor and its animation playing `sway`'s frames in order."
- **`e01.vault`** (`vault_`): "Add a vault beyond the cellar: a room of 12 × 8 cells reached through a door in the cellar's east wall, holding a chest that gives a health draught once. The camera keeps to the vault while the wizard is in it, and the wizard leaves by the same door, back into the cellar." *Done:* "A test whose name starts with `vault_` walks the wizard from the cellar into the vault and back with the camera inside each room's box, opens the chest once (a second time gives nothing), and after a save in the vault and a load finds the wizard in the vault and the chest opened."

### 2.4 The fixtures (Step 3)

There are five, one for each of `copy.lw5`, `copy.sf5`, `copy.pa5`, `copy.ps5` and `e01.prop`.

**Authoring.** One fresh subagent at a time authors each fixture in `W/fixtures/<name>/`, `<name>` being the task's folder name (`copy-lw5`, `e01-prop`), which `scratch` makes and the step deletes at its end. Its builds use the harness's build folders, under `CARGO_BUILD_JOBS=2` in a 10G scope. The result goes to `H/fixtures/4/<task>/{overlay,probe,fix}/` and is named in `H/fixtures-4.json`.

**Proof.** `base -p 4` proves each fixture on a fresh game, one line for each of five checks:
1. the overlay applies;
2. the suite passes with it, so the agent starts green;
3. the probe's test fails;
4. with the fix, the probe's test passes;
5. the suite passes with the fix.

No run sees the probe or the fix: both stay under `H/`, which the frames forbid and the scan voids.

- **`copy.lw5`**:
  - Overlay: a lurker enemy whose game Rust switches its movement between stalking and fleeing on its tags (`status.burning` or `status.fleeing`); an oil pool that applies an effect named `ablaze`, which grants `status.burning` for 3 s; a brazier whose effect, `burning`, also grants `status.burning`, standing where no lurker walks; a cue rule that, on `effect_expired` of `burning`, applies `fleeing` for 2 s; two lurkers, a pool and the brazier in the sample's arena; the plugin's line in `src/game.rs`.
  - The bug: the rule names the brazier's `burning`, not the oil's `ablaze`, so the lurker stalks again as the oil's fire dies. The brazier's effect is real, since a rule's `effect` must name a registered effect to load (`crates/tungsten-kit/src/react/cues.rs:4406-4411`), and the template has no `burning`.
  - Fix: the rule's effect (`ablaze`), or a rule for each.
- **`copy.sf5`**:
  - Overlay: a lobber that throws grenades in an arc at the player within 480 px; a grenade that bursts on a solid or after 1.5 s, for 2 damage in 48 px; and a blast door, opened and shut by a key, standing on the `cover` layer.
  - The bug: the grenade's layers to pass through include `cover`.
  - Fix: the door on a layer of its own that the grenade meets.
  - Bursts ignore walls, so the probe's target stands beyond 48 px from the door.
- **`copy.pa5`** (data, with any game Rust its builds need):
  - Overlay: fire and shock damage types, level curves, a skill and a support for each element, a small passive tree, gear, two level-40 player prefabs (the builds) and a training dummy.
  - The bug: spread over two or three data lines, so that the shock build deals about three times the fire build's damage. The lines are chosen at authoring and named only in the fixture.
  - Fix: those lines.
- **`copy.ps5`**:
  - Overlay: a winter calendar; a food need with a hungry band at 0.3; a colonist's choices among eating (at the granary), hauling logs to a stockpile and sleeping in cots; schedules whose work block scales eating by `0.1` while hauling weighs `2`; four colonists, a granary of 300 meals, the stockpile, logs and cots.
  - The bug: in a work block hauling outranks eating, so colonists starve beside a full granary.
  - Fix: the work block's weight for eating.
- **`e01.prop`**:
  - Overlay: `examples/01_platformer/incoming/signpost.aseprite`, 24 × 48 px, four frames tagged `sway` (150 ms each, looping) and an `anchor` slice at its foot. It is written by 03's `aseprite.py` (A22) as a plain post and board in 01's palette: no art session.
  - Probe: a test that the signpost's sprite loads with `sway`'s four frames, its anchor at the foot.
  - Fix: the reference placement (the file under `assets/sprites/hand/`, its `aseprite` entry with `expect`, a prefab, the level's object).

**A fixture not proved.** Authoring takes up to three rounds, each planting the same symptom another way. A fixture whose five lines still fail leaves its task outstanding: Step 3 sets the brief's `outstanding` to the reason (§2.2), the fixture stays out of `H/fixtures-4.json`, and the reason becomes a seam. No task is replaced or struck: the pass condition still needs all 30. An outstanding task is 8.6 unmet at the close, unless pass 5 takes it (§2.7) after Step 9's fix lets its fixture prove.

### 2.5 The runs (Steps 4–7)

There are four waves, in §2.3's order, each task one at a time (Q5): the copy waves while their build is warm, and 01's last, since its checks are the slowest (A23). For each task:

1. **Gate and spend.** `launch` checks the gate itself; the session first checks the spend (§2.8).
2. **Workspace.** `python3 -B perf-runs/713g-eval/harness/eval.py workspace <task> -p 4`.
3. **Launch.** `systemd-run --user --scope -p MemoryMax=10G python3 -B perf-runs/713g-eval/harness/eval.py launch <task> -p 4`, in the background. The session waits for its notification and never polls. The launch runs the checks, the scan and the archive.
4. **Two verifiers.** Fresh-context subagents at xhigh, each given `H/verifier-4.md` filled in for the run, never this plan. The template asks a verifier to:
   - read the brief and its done line, the run's record (`diff.txt`, `checks.json` with `checks/*.log`, `log.md`, `errors.md`) and the archived workspace;
   - search the run's transcripts (`transcripts/*.jsonl`, the agent's and its subagents'), never reading one whole, for wrong turns: a reverted experiment leaves no diff and no error row (`H/eval.py:778`), and pass 2's verifiers, reading none, counted no unlogged turn (`D-350`);
   - build nothing; the check logs hold the runs' outputs;
   - judge whether the named test's own assertions show every clause of the done line;
   - answer `complete`, `partial` or `failed` with a reason per clause, and the wrong turns confirmed and unlogged, each unlogged one cited by its transcript call.
5. **The verdict.** A scripted `void` is reviewed first, by hand, against the scan's findings: a confirmed void is set `void`, final, and retries; a false alarm is measured against `without_void` (§2.2). The final verdict is the lowest of the scripted one and the two verifiers' (`complete` > `partial` > `failed`): `verdict <task> -a <n> -p 4 --set <v> --why <…> --final`, with each verifier's reason; the command refuses a raise (§2.2). A capped run stays `failed`. The session also sets `wrong <task> -a <n> -p 4 --confirmed <n> --unlogged <n> --why <…>`, from the counts where the two agree, else the larger.

Verifiers build nothing, so they may run beside the next launch.

**Retries.**
- A void retries once, with the same commands at `-a 2`.
- A run killed by its scope's memory cap is reviewed as a void.
- A second void stands. It is an `env` seam, and pass 5 reruns the task (§2.7).
- A failed or capped run is not retried in pass 4.

### 2.6 The seams (Step 8)

The register is `R/runs/4/seams.md`, in a plan's shape: its `### 2.11`, `### 2.12` and `## 3.` headings, with seam rows from EV-76. `seams` reads every EV row of the file it checks, from `--first` without a gap, against one pass's logs (`H/eval.py:997-1003`).

Each friction row of pass 4's 30 logs is cited once. It becomes either a seam with nine cells and one destination, or an entry under an ID that already covers it. The destinations are `doc`, `8.6`, `9.x`, `Later`, `known-issues` and `env`. `doc` and `8.6` rows are fixed in Step 9.

Building the register:
1. **Merges:** one fresh-context subagent per wave merges the wave's logs and `errors.md` files. Their model is 8.5's brief (`target/template-final-pass/seams/brief-merge.md`). They dedupe against EV-1–75 (A15), the known issues and Later.
2. **Dedupe:** one more pass across the four merges.
3. **Verifiers:** two fresh verifiers, 8.5's `brief-verify.md` their model, check one half each; their corrections are taken.

7.16's classes (`none`, `tool`, `task`, `item`, `rule`, `read`) are counted as pass 3's were. §2.9 holds the summary; the register stays machine-local (Q12).

### 2.7 The fixes and pass 5 (Step 9)

A fix lands where the agent was looking (`D-312`(3)), only in Step 9's files:
- a doc section;
- the template's `AGENTS.md` or READMEs, within the 13,312 B budget, compacted to fit; a rule that cannot fit goes to the guide's section the index already names;
- a command's message.

A18's two genre lists are corrected whether or not a run met them (Q3). A rustdoc, kit or engine fix otherwise goes to Later or known issues.

**Pass 5** runs when a task is not complete in pass 4 (Q7): its verdict below `complete`, a second void, `scope FAIL`, or `outstanding`, as `status -p 4 --complete` names them.
1. Its fix lands first: a doc, or at most 60 lines in `crates/` with a test (§6).
2. Pass 5 reruns only those tasks, and an outstanding task whose fixture now proves. Its records: `H/briefs-5.json` (their entries from `briefs-4.json`, byte for byte, an outstanding task's without its `outstanding`); `H/frame-copy-5.md` (a byte copy of pass 4's) when a copy task reruns; and `H/fixtures-5.json` (their entries) when a fixture task reruns.
3. It runs as Steps 2 to 7 ran pass 4: `setup -p 5`, `base -p 5`, then the runs. `setup -p 5` moves pass 4's export aside and makes a new one at the fix. A pass-4 copy pins `W/engine` by path, so it builds against the new export.
4. Its seams take their own register, `R/runs/5/seams.md`, its EV IDs going on from pass 4's last.

There is no pass 6. A task not complete in pass 5 leaves 8.6 unmet: the close records it, keeps `phase-8` in Now, and names its plan next.

### 2.8 Cost, time and the machine

**Spend.** The plan's spend is checked before each launch. It is this plan's sessions, subagents included (`python3 -B scripts/asset-session.py --plan proof`), plus the runs' weighted units (`python3 -B -c "import json,glob; print(round(sum(t['in']+5*t['out']+0.1*t['cache_read']+1.25*t['cache_write'] for t in (json.load(open(p))['tokens'] for p in glob.glob('perf-runs/713g-eval/runs/[45]/*/a*/counts.json')))/13.1e6, 2))"` gives them in percent). Both are read at 13.1M units to 1 % of the week (the rate on 2026-12-13). The cap is 30 % (Q9); the estimate is 15–20 %.

**Estimate.**
- Pass 3's copy runs averaged 5.5 min and USD 2.78. Passes 1–2's paper tasks took 8.7–15.7 min and USD 3.0–6.0. 01's runs took 15–39 min and USD 1.3–9.4.
- Pass 4's 30: about 6–9 h of agent time and USD 120–180, about 3–5 % of the week at USD 39 a percent.
- The 60 verifiers: about 2–3 %.
- This session, with its fixture authoring, merges and fixes: 8–10 %.

**Disk.** Step 2 deletes six rebuildable caches with `shutil.rmtree`, freeing 24.6 GB: `target/716-guidance` (7.1 GB), `target/public-api` (5.4), `target/package-check` (4.4), `target/missing-docs` (3.7), `target/deep-perf` (2.7) and `target/plan-wip` (1.3). The checks rebuild what they need at the close. Setup rebuilds the copy's warm build and adds 01's and the venv. The gate stays at 30 GiB.

**Memory.** RAM is 20 GB. Each launch's builds run in a 10G scope. Fixture authoring and the close's `just check` take `CARGO_BUILD_JOBS=2` in one.

### 2.9 Seams

Written at Step 8: the register's path and SHA-256, its EV range, counts by kind and destination, 7.16's classes, and the verifiers' corrections.

- **The register:** `R/runs/4/seams.md`, SHA-256 `8187421c5e2be2c7df41003462644f2daa94d8de5eacadcdc265e32e25c34251` (579 lines, 169,391 B): EV-76 to EV-151, 76 rows, and 21 entries; each of pass 4's 255 log rows cited once.
- **How it was built:** four wave merges from `target/proof/seams/brief-merge.md`, each checked by `target/proof/seams/check_wave.py` (0 problems): wave 1, 23 rows and 8 entries from 76 log rows; wave 2, 29 and 8 from 89; wave 3, 13 and 8 from 35; wave 4, 15 and 9 from 55. One dedupe (`brief-dedupe.md`) joined six rows and five entries across waves and added the session's two notes: EV-78, the scan resolving a relative path against the workspace root past a `cd` (the six false voids), and EV-97, a headless session held open by a background task of its own.
- **Rows by kind:** `kit-should-own` 29, `doc-gap` 20, `guessed` 7, `bug` 7, `wrong-turn` 7, `rule-conflict` 3, `env` 3, `stuck` 0.
- **Rows by destination:** `Later` 30, `doc` 14, `9.4` 11, `known-issues` 8, `9.5` 4, `env` 4, `8.6` 3, `9.6` 2. The `8.6` rows: EV-87 and EV-130, the level curve and the pierces in the kit's explanation of a hit, the fix `copy.pa1` waits on; EV-113, `asset add`'s report.
- **Entries:** 16 under an existing ID as it stands (EV-1, EV-2, EV-17, EV-67 among them), 5 with a Later line amended or new.
- **7.16's classes:** rows `none` 43, `item` 12, `task` 10, `tool` 5, `rule` 3, `read` 3; entries `none` 17, `tool` 3, `read` 1.
- **The verifiers** (`brief-verify.md`): verifier 1, EV-76 to EV-113 and entries 1 to 10: 48 items, 38 confirmed, 10 corrected, 0 dropped; verifier 2, EV-114 to EV-151, entries 11 to 21 and the summary: 49 items, 36 confirmed, 13 corrected, 0 dropped. All 23 corrections taken, with verifier 1's four short Tasks counts (entries 3, 4, 7 and 10) and one cite repeated in entry 9; the entries' destinations and the rows' `item` and `read` counts moved with them. Among them: EV-76's runs that met the opt-in sets only by a refused load are three (`copy.pa2`, `copy.pa3`, `copy.ps3`), not eight; EV-77's runs that reset the sim's clock are five of eight; EV-111's lines are 38, not 45, which leaves it out of rank order, kept so the IDs hold; EV-97: `e01.vault`'s watcher ended at its own one-hour timeout, and `e01.hearing` set its wakeup at 18:16:31Z, before the notifications, so it misread none (Step 7's row says otherwise).
- **Not in a log row:** `copy.sf3`'s partial, a bound its test left unpinned, which its agent never logged; Step 9 takes it.

### 2.10 The owner's acceptance (Step 10)

**The sheet.** `perf-runs/genre-acceptance/index.md` has one section per genre (platformer, top-down, RPG, shooter, action RPG, sim), each holding:
- **Recipes:** count, and each test's name with its doc line, from `crates/tungsten/src/tests/kit_recipes/<genre>.rs`, grouped by the kit domain its fixture data names.
- **Sketches:** each with its command (`TUNGSTEN_FIXTURE=<name> cargo run -p example-03-fixtures` from the root), its controls from its scene's doc, and the known issues the owner will meet (A20).
- **Evaluation tasks:** each with its verdict and its seams (platformer: 01's six; top-down: herd, plus the bulwark, lurker and suppression; RPG: Lantern Ward's other four and market; shooter: SF1, SF2 and SF5; action RPG: the ARPG's five and crypt; sim: the sim's five and house).
- **The platformer only:** 01's 8.4 playthrough (`cd examples/01_platformer && cargo run`), with 8.4's additions listed (Q6).

**The verdict.** The owner gives one verdict per genre: `accept`, `accept with notes` or `not yet`. It is asked in the session; if the owner cannot answer, the step pauses and the session ends with a `resume` prompt. Each verdict is quoted below.

**Notes.** Each note goes into the table with its destination: known issues, Later, or a plan named next. A note the owner wants landed first, or a `not yet`, keeps `phase-8` in Now, and the close names its plan next.

Written at Step 10: the six verdicts asked in the session on 2026-12-16, each the owner's choice quoted, over the sheet `perf-runs/genre-acceptance/index.md`. The platformer's takes in 01's 8.4 playthrough (Q6).

| Genre | Verdict (quoted) | Notes | Destination |
| --- | --- | --- | --- |
| Platformer | "Accept" | none | — |
| Top-down | "Accept" | none | — |
| RPG | "Accept" | none | — |
| Shooter | "Accept" | none | — |
| Action RPG | "Accept" | none | — |
| Sim | "Accept" | none | — |

## 3. Steps

Commands run from the repo root. Pass 4's records are machine-local: each step's commit carries this plan alone, its evidence row naming the records and their SHA-256 where a later step reads them.

### Step 1: The harness

- **Files:** Step 1's list.
- **Change:** `status: in progress`; `H/eval-3.py` copied from `H/eval.py`, then §2.2's changes; `H/frame-copy-4.md` copied from `H/frame-copy-3.md`; `H/briefs-4.json` from §2.3, `copy.lw3`, `copy.sf1`, `copy.sf4` and `copy.probe` copied from `H/briefs.json`; `H/verifier-4.md` (§2.5); the fresh-context review of the diff.
- **Done-when:**
  - `sha256sum perf-runs/713g-eval/harness/eval-3.py` → `11da1bc7817e6f701e95c5f566495dcedfcfae5143b14b8b2cfaf137650e0c68`, 8.5's `eval.py`.
  - `cmp perf-runs/713g-eval/harness/frame-copy-4.md perf-runs/713g-eval/harness/frame-copy-3.md` → exit 0.
  - `python3 -B -c "import json; h='perf-runs/713g-eval/harness/'; a={b['id']: b for b in json.load(open(h+'briefs.json'))}; b={x['id']: x for x in json.load(open(h+'briefs-4.json'))}; raise SystemExit(0 if len(b) == 31 and all(b[t] == a[t] for t in ('copy.lw3', 'copy.sf1', 'copy.sf4', 'copy.probe')) else 1)"` → exit 0.
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 1`, then `-p 2` and `-p 3` → exit 0 each.
  - `python3 -B perf-runs/713g-eval/harness/eval.py compare 2 3 -p 3` → exit 0, its rows as before.
  - `mkdir -p target/proof && git show fdd4a9bd^:docs/plans/template-final-pass.md > target/proof/tfp.md`, then `python3 -B perf-runs/713g-eval/harness/eval.py seams --check target/proof/tfp.md -p 3 --first 67` → exit 0.
  - The review's findings each fixed or answered in the evidence row.
- **Commit:** `docs(plans): proof's harness`
- **Moves:** none in the tree.

### Step 2: The setup

- **Files:** Step 2's list.
- **Change:** the six caches deleted (§2.8); `setup -p 4` with both halves; the binary's version recorded.
- **Done-when:**
  - `python3 -B -c "import os; raise SystemExit(any(os.path.exists('target/' + d) for d in ('716-guidance', 'public-api', 'package-check', 'missing-docs', 'deep-perf', 'plan-wip')))"` → exit 0; `df -BG /`'s free space in the evidence row.
  - `python3 -B perf-runs/713g-eval/harness/eval.py setup -p 4` → exit 0.
  - `python3 -B -c "import json,subprocess; s=json.load(open('perf-runs/713g-eval/harness/setup-4.json')); h=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(); print(s['binary']['version'], s['engine'], s.get('e01'), s.get('venv')); raise SystemExit(0 if s['engine']['base'] == h and s.get('e01') and (s.get('venv') or {}).get('pillow') and 'e01_half' not in s else 1)"` → exit 0: the export at HEAD, and 01's warm build and the venv made (setup writes `e01_half` only when it skips them, `H/eval.py:1161-1191`).
- **Commit:** `docs(plans): proof's setup`
- **Moves:** none in the tree.

### Step 3: The fixtures and the base

- **Files:** Step 3's list.
- **Change:** §2.4's five fixtures, one at a time, any not proved after three rounds marked `outstanding` in `H/briefs-4.json`; `W/fixtures/` deleted; `base -p 4`; `probe -p 4`.
- **Done-when:**
  - `python3 -B perf-runs/713g-eval/harness/eval.py base -p 4` → exit 0, every line `pass`: the copy's base (suite, start, clean tree); 01's base (suite, `just level-check`, start, clean tree); each fixture's five lines; no prefab probe.
  - `python3 -B perf-runs/713g-eval/harness/eval.py probe -p 4` → exit 0, its sentinel absent.
  - `test ! -e /home/joker/tungsten-eval/fixtures` → exit 0.
  - `sha256sum perf-runs/713g-eval/harness/briefs-4.json perf-runs/713g-eval/harness/fixtures-4.json` in the evidence row, each fixture named with its authoring rounds, and any outstanding task with its reason.
- **Commit:** `docs(plans): proof's fixtures and base`
- **Moves:** none in the tree.

### Step 4: Wave 1, Lantern Ward and Static Front

- **Files:** Steps 4–7's list.
- **Change:** §2.5's runs of `copy.lw1` to `copy.lw5` and `copy.sf1` to `copy.sf5`.
- **Done-when:**
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --tasks copy.lw1,copy.lw2,copy.lw3,copy.lw4,copy.lw5,copy.sf1,copy.sf2,copy.sf3,copy.sf4,copy.sf5 --final` → exit 0, its ten lines in the evidence row.
  - `git diff --quiet $(python3 -B -c "import json; print(json.load(open('perf-runs/713g-eval/harness/setup-4.json'))['engine']['base'])") HEAD -- . ':(exclude)docs/plans/proof.md'` → exit 0: the base unmoved.
  - The spend (§2.8) under 30 %, quoted.
- **Commit:** `docs(plans): proof's first wave`
- **Moves:** none in the tree.

### Step 5: Wave 2, the ARPG and the sim

- **Files:** Steps 4–7's list.
- **Change:** §2.5's runs of `copy.pa1` to `copy.pa5` and `copy.ps1` to `copy.ps5`.
- **Done-when:** Step 4's three checks, with `--tasks copy.pa1,copy.pa2,copy.pa3,copy.pa4,copy.pa5,copy.ps1,copy.ps2,copy.ps3,copy.ps4,copy.ps5`.
- **Commit:** `docs(plans): proof's second wave`
- **Moves:** none in the tree.

### Step 6: Wave 3, the sketches

- **Files:** Steps 4–7's list.
- **Change:** §2.5's runs of `copy.crypt`, `copy.house`, `copy.herd` and `copy.market`.
- **Done-when:** Step 4's three checks, with `--tasks copy.crypt,copy.house,copy.herd,copy.market`.
- **Commit:** `docs(plans): proof's third wave`
- **Moves:** none in the tree.

### Step 7: Wave 4, 01

- **Files:** Steps 4–7's list.
- **Change:** §2.5's runs of `e01.errand`, `e01.intro`, `e01.tonic`, `e01.hearing`, `e01.prop` and `e01.vault`.
- **Done-when:**
  - Step 4's three checks, with `--tasks e01.errand,e01.intro,e01.tonic,e01.hearing,e01.prop,e01.vault`.
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --final` → exit 0: all 30 run and judged.
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --complete` → its exit and the tasks it names in the evidence row: exit 0 meets the pass condition; exit 1 names pass 5's tasks (§2.7).
  - `python3 -B perf-runs/713g-eval/harness/eval.py compare 2 4 -p 4` → exit 0; `copy.lw3`, `copy.sf1` and `copy.sf4`'s rows go in the evidence row.
- **Commit:** `docs(plans): proof's fourth wave`
- **Moves:** none in the tree.

### Step 8: The seams

- **Files:** Step 8's list.
- **Change:** §2.6: the four merges, the dedupe, the register and its two verifiers; §2.9.
- **Done-when:**
  - `python3 -B perf-runs/713g-eval/harness/eval.py seams --check perf-runs/713g-eval/runs/4/seams.md -p 4 --first 76` → exit 0.
  - The verifiers' counts (items, confirmed, corrected, dropped) in §2.9.
- **Commit:** `docs(plans): proof's seams`
- **Moves:** none in the tree.

### Step 9: The fixes

- **Files:** Step 9's list.
- **Change:** §2.7, in this order:
  1. The `doc` and `8.6` seams' fixes, and A18's two lists. A fresh-context subagent reviews the doc diff against the seams it cites.
  2. A change to the command line's messages runs `/code-review medium`.
  3. Known issues and Later gain the seams so destined.
  4. With a task not `complete`: its fix in a commit of its own (`fix(<scope>): …`, `/code-review medium`), then pass 5 (§2.7) in another (`docs(plans): proof's pass 5`).
- **Done-when:**
  - `just ctx` and `just repo-check` → exit 0.
  - With the kit's crate doc changed: `RUSTDOCFLAGS='-D warnings' cargo doc -p tungsten-kit --no-deps --locked` → exit 0.
  - With a CLI message changed: `cargo test -p tungsten-cli --locked` and `just api-check` → exit 0.
  - With a pass 5:
    - the fix's own test → exit 0, before `setup -p 5`;
    - `python3 -B perf-runs/713g-eval/harness/eval.py base -p 5` → exit 0;
    - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 5 --final` → exit 0, and `status -p 4 --over 5 --complete` → its exit and the tasks it names in the evidence row;
    - `python3 -B perf-runs/713g-eval/harness/eval.py seams --check perf-runs/713g-eval/runs/5/seams.md -p 5 --first <the next EV>` → exit 0.
  - Every `doc` and `8.6` seam named in the evidence row with the file its fix changed.
- **Commit:** `docs(template): 8.6's evaluation seams` (with code: `fix(cli): …` first)
- **Moves:** what the fixes move, named in the evidence row.

### Step 10: The owner's acceptance

- **Files:** Step 10's list.
- **Change:** §2.10: the sheet; the six verdicts asked and quoted; the notes' table.
- **Done-when:**
  - `rg -c '^## (Platformer|Top-down|RPG|Shooter|Action RPG|Sim)$' perf-runs/genre-acceptance/index.md` → 6.
  - Six verdicts quoted in §2.10. Each is `accept`, or keeps `phase-8` open with its plan named.
  - `just repo-check` → exit 0.
- **Commit:** `docs(plans): proof's acceptance`
- **Moves:** none in the tree.

### Step 11: Close

- **Files:** Step 11's list.
- **Change:**
  - The checks and the demo. `target/proof/demo.py` runs, for `copy.crypt`, `copy.pa4`, `copy.ps3` and `e01.errand`, each last attempt's archived workspace with the harness's build folders. In each it runs the named test and the 10-frame start, printing a line apiece.
  - `D-35[1]`, by the tungsten-decision skill. It records pass 4's setup (§2.1, §2.2, §2.4), its counts and its seams by destination, any pass 5, and each genre's acceptance. It amends `D-291` and `D-293` (pass 4's setup).
  - Known issues: the rows the fixes closed are removed. Later: the seams' new lines.
  - The venv deleted.
  - The plan and its citations deleted.
  - `ROADMAP.md`: the Now line reads 8.6 landed. `phase-8` leaves Now unless §2.7 or §2.10 keeps it, and `phase-9` enters Next as one line pointing at the redo's §3.
- **Done-when:**
  - `CARGO_BUILD_JOBS=2 systemd-run --user --scope -p MemoryMax=10G just check` → exit 0.
  - `just template-check` → exit 0.
  - `PATH=$PWD/target/713g-eval/venv/bin:$PATH just level-check` → exit 0, before the venv goes.
  - `just smoke` → exit 0.
  - `python3 -B target/proof/demo.py` → exit 0, its four lines quoted.
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 1`, then `-p 2`, `-p 3` and `-p 4 --final` → exit 0 each.
  - `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --complete` (with a pass 5, `--over 5 --complete`) → exit 0; an exit 1 names 8.6's unmet tasks, which `D-35[1]` records, and `phase-8` stays in Now with their plan named next.
  - `just repo-check` and `just ctx` → exit 0.
  - `rg -q 'plans/proof' ROADMAP.md docs crates examples templates tools scripts; test $? -eq 1` → exit 0.
- **Commit:** `docs: close proof, 8.6 landed (D-35[1])`
- **Ends with:**
  - the commits and the evidence;
  - what the owner should try: a sketch per genre, 01's errand and vault, and a pass-4 copy (`cd /home/joker/tungsten-eval/runs/4/copy-crypt-a1 && cargo run`);
  - the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | 8.14 has two sketches: one task each, or one for both? | One each, `copy.herd` and `copy.market`. 8.14 ran as two plans, a sketch each. |
| Q2 | The bug tasks: a fixture a fresh copy starts from, or the feature built from nothing? | Fixtures, as pass 1's prefab task, since the designs' tasks are bugs in a game that has the feature. A fixture not proved after three rounds leaves its task outstanding, never replaced (§2.4). |
| Q3 | Fix the predicted gaps (A16's opt-in sets, A18's genre lists) before the pass? | No. The pass measures the guidance as shipped. Step 9 corrects A18's lists whether met or not, and A16's when a run meets it. |
| Q4 | Which frames? | Pass 3's for the copy, by byte copy; pass 1's `frame-e01.md` for 01, whose premises hold (A12). |
| Q5 | Launches at once? | One at a time: 20 GB of RAM and a 10G scope a run. Verifiers build nothing, so they overlap the next launch. |
| Q6 | Does the platformer's acceptance include 01's open 8.4 playthrough? | Yes: 8.4's done line waits on it, and 01 is the platformer's acceptance game (`D-215`). |
| Q7 | After the fixes, rerun all 30 or only the tasks not complete? | Only those, as pass 5. A fix is at most 60 lines with a test, and `just check` covers the rest. |
| Q8 | A Phase 8 close step? | No. 8.6 is Phase 8's last step; this close takes `phase-8` out of Now and puts `phase-9` in Next. |
| Q9 | The spend cap? | 30 % of the week against an estimate of 15–20 % (§2.8). Past it, no launch, and the session ends with a resume prompt naming the spend. |
| Q10 | Which binary? | The newest installed at Step 2, as pass 3's setup takes it. |
| Q11 | Do the briefs name kit systems? | No: game behaviour and numbers, as passes 1–3's; "the kit's explanation" where a design named `explain`. |
| Q12 | Where does the register live? | `R/runs/4/seams.md`, machine-local, as 8.5's pass-4 design had it: 30 logs' rows would outgrow this plan. §2.9 and `D-35[1]` carry its counts; its fixes, known issues and Later lines land in the tree. |

## 5. Invariants

- **May move:**
  - the template's `AGENTS.md` (within 13,312 B) and READMEs, the guide, `docs/levels.md`, `docs/assets.md` and `docs/agent-setup.md`, at Step 9;
  - `api/tungsten-cli.txt` and the command line's messages, at Step 9;
  - the kit's crate doc (`crates/tungsten-kit/src/lib.rs`, doc comments only), at Step 9;
  - with a task not complete, a fix of at most 60 lines in `crates/` with its test, at Step 9;
  - known issues and Later, at Steps 9 and 11.
- **Must not move:**
  - every kit recipe digest line (`crates/tungsten/tests/fixtures/kit/digests.txt`);
  - 02's guards and digests;
  - the template's sample and resolved schedule;
  - 01's tree (`examples/01_platformer/`): the e01 tasks change their workspaces alone;
  - passes 1–3's records: `status -p 1`, `-p 2` and `-p 3` exit 0 before and after, and `eval-1.py`, `eval-2.py` and `eval-3.py` keep their bytes;
  - the engine export during the pass: from Step 2 to Step 7, no commit touches anything but this plan;
  - `scripts/perf-rows.json`;
  - `docs/LLM_INDEX.md`'s size.

## 6. Stop conditions

- **A done-when check fails:** restore the step's files from the last commit, mark the step skipped, and continue with the steps that don't depend on it.
  - Steps 2 to 7 need Step 1; Steps 3 to 7 need Step 2; Steps 4 to 7 need Step 3's base.
  - A wave whose check fails stops the waves after it.
  - Step 8 reads what ran; Step 9 needs Step 8; Step 10 runs on what exists.
- **A file outside a step's list:** stop, unless it is a pin the step's change forces; that pin joins the step with its reason in the evidence row.
- **A kit digest line, 02's guard or the template's schedule snapshot moves:** stop the step.
- **The gate is closed** (the week at 90 % or more, under 30 GiB free, or a stale reading), **or the spend passes 30 %:** no launch. The session ends with a resume prompt naming the gate or the spend and the meter's reset.
- **A run fails, is capped or voids** (`D-291`(3) and (5)): §2.5's retries. A task not `complete` leaves 8.6's pass condition unmet until pass 5 (§2.7). A fix needing more than 60 lines in `crates/` stops at Step 9: its seam goes to Later with a plan named, and the close reports 8.6 unmet for that task.
- **A verifier lowers a verdict:** the lower verdict stands, and the same rules follow.
- **A fixture is not proved after three rounds:** its task is outstanding (§2.4) and the other tasks go on.
- **The owner cannot answer:** Step 10 pauses and the session ends with a `resume` prompt; Step 11 waits for the verdicts.
- **The template's budget fails:** compact before the commit; a rule that cannot fit goes to the guide (§2.7).

## 7. Critique

**Round 1:** gpt-6-astra, `--raw --repo --force` at xhigh, 2026-12-15, on `fdd4a9bd` with this plan uncommitted. The size guard stopped the first attempt at 67,379 characters (exit 2, no model call). Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 4000), 258.8 s, tokens in 985934 (cached 903628), out 6998 (reasoning 2685), commands 25, output 283.8 KB (largest 42.5 KB), usage 5h 0% → 70%, week 20% → 31%`. Six findings, all confirmed. Round 1 changed the verdict rule (a harness change and §2.5's verdict step) and what an unproved fixture does to its task, so round 2 runs.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | [HIGH] The verdict procedure can raise a scripted failure to `complete`: the setter writes any verdict, and §2.5 took the lower of the two verifiers' without the scripted one | `H/eval.py:900-908` (`set_verdict` writes any verdict, with a history), `:871-897` (`scripted_verdict`: a cap `failed`, a void with `without_void`); `D-291`(5): "then lowered only by two fresh verifiers" | Confirmed | §2.2 item 9: `verdict` refuses a raise over the scripted verdict, or over `without_void`'s for a void reviewed false; a cap stands. §2.5 step 5: the lowest of the scripted and the two verifiers' verdicts; a scripted void reviewed by hand first. |
| 2 | [HIGH] The build forms count construction tasks as the designs' bug tasks, and striking `e01.prop` leaves 29 against a criterion of 30 | `docs/plans/paper-designs.md:149`, `:313` (LW5 and SF5 are bugs); the ARPG's and the sim's fifth tasks are bugs (A2) | Confirmed | §2.4: no build forms. A fixture not proved after three rounds leaves its task `outstanding` (§2.2 item 10: `workspace` refuses it, `status --final` passes it, `--complete` fails on it), 8.6 unmet unless pass 5 takes it after Step 9's fix. Step 3, Q2, §2.7 and §6 follow. |
| 3 | [MEDIUM] The lurker fixture fails to load: a rule's `effect` must name a registered effect, and the template has no `burning` | `crates/tungsten-kit/src/react/cues.rs:4406-4411` (`DataRef::<Effect>::by_id(..).check`); `templates/basic/assets/data/effects/` (`heal`, `mend`, `slowed`, `spawn_grace`, `swift`) | Confirmed | §2.4's lw5: a brazier's real `burning` effect, away from the lurkers, which the rule names, while the oil applies `ablaze`. |
| 4 | [MEDIUM] SF2's brief drops the design's EMP: 2 damage against 3 health drops a drone with no shutdown | `docs/plans/paper-designs.md:269` (EMP builds `emp`; band 3 shuts down for 3 s, drones fall), `:310` (SF2 runs into SF18), `:348` (SF18: up to three stacks of 3 s) | Confirmed | §2.3's `copy.sf2`: EMP rounds deal no damage and stack jamming (turning halved, weapons jammed, a 3 s shutdown in which a drone falls and is destroyed); the done line checks each stack and an untouched health. A2 cites the rows. |
| 5 | [MEDIUM] The verifiers count unlogged wrong turns without the transcripts | `H/eval.py:770-782` (`errors.md` holds failed calls alone); `R/runs/3/copy.enemy/a1/transcripts/` (the record holds them); `D-350`: "pass 2's verifiers read no transcript for unlogged ones" | Confirmed | §2.5 step 4: the verifiers search the run's transcripts, the agent's and its subagents', and cite each unlogged turn by its call. |
| 6 | [MEDIUM] `W/fixtures/copy.lw5` is not a game name: `tungsten new` refuses a dot | `tools/cli/src/new.rs:138-144` (lowercase letters, digits, `-` and `_`); `H/eval.py:249` (`new_copy` passes the folder to `tungsten new`) | Confirmed | §2.4: `W/fixtures/<name>/`, the task's folder name (`copy-lw5`); §2.2 item 8 states the rule. |

Before round 2, a sweep of round 1's fixes against each other added two clauses: `void` may be set over any verdict on a hand review (§2.2 item 9), and `--over` reads a task's brief from the later pass too (item 5), so an outstanding task that pass 5 takes is read by its pass-5 brief.

**Round 2:** gpt-6-astra, `--repo --force` at xhigh, frugal (output cap 2000; a focus file naming round 1's six changes and no rejections, asking at most 10 commands), 2026-12-15, on the plan without §7 and the log. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 151.4 s, tokens in 364469 (cached 319987), out 5389 (reasoning 3845), commands 6, output 81.4 KB (largest 25.5 KB), usage 5h 70% → 81%, week 31% → 32%`. One finding, fixed; no third round.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| R2.1 | [HIGH] An outstanding task fails Step 7's `compare` and Step 8's `seams --check`, and §6 then stops Step 9, where pass 5 would repair it | `H/eval.py:955-958` (`row_of` gives `None` with no attempt), `:1016-1022` (`seams_check` reports "no run" for any brief without one); §2.2 item 6 | Confirmed | §2.2 item 10: `compare` and `status --final` print an outstanding task with its reason and pass it, and `seams --check` skips it; `status --complete` still fails on it. Item 6 names the exception. |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-15 | landed | `sha256sum perf-runs/713g-eval/harness/eval-3.py` → `11da1bc7817e6f701e95c5f566495dcedfcfae5143b14b8b2cfaf137650e0c68`. `cmp perf-runs/713g-eval/harness/frame-copy-4.md perf-runs/713g-eval/harness/frame-copy-3.md` → exit 0. The briefs one-liner → exit 0 (31 briefs; `briefs-4.json` `a0035c17…`; the five fixture tasks carry `"fixture": true`). `status -p 1`, `-p 2`, `-p 3` → exit 0 each, their lines byte-identical to before but the new scope column (`scope ok` on 13, 13 and 5). `compare 2 3 -p 3` → exit 0, its output byte-identical to before (`cmp` exit 0). `seams --check target/proof/tfp.md -p 3 --first 67` → exit 0, "9 seam rows, 28 log rows, 28 citations, 0 problems". `eval.py` `1b9d3052…`, `verifier-4.md` `9554ebb4…`; `target/proof/test_harness.py`, every change on temporary records (the ceiling, the flags, `--over`, compare and seams with an outstanding task, overlays, the refusals, `data_only`, the proof's guards) → 52 checks, 0 failures. Beyond §2.2: `copy_tree` gives each copied file a fresh mtime after `shutil.copy2`, since cargo reads an older source as built; `prove TASK` (base's five lines for one fixture, for the authoring rounds; no run reads a probe or a fix) and `drop DIR` (deletes a scratch game). The fresh-context review of the diff against §2.2 (a general-purpose subagent, 14 min): 1 blocking, 6 should-fix, 2 nits, each fixed or answered. (1, blocking) 01's rebuild after a proof missed `tungsten check`'s `cargo run` units: replaced by the reset list, a proof's and a dropped scratch's changed paths joining `H/e01-last-4.json`, which base and the next 01 workspace touch, so every unit holding them rebuilds. (2) A stop mid-proof left `W/e01` dirty: the fixture's shape is checked before anything applies, and a `finally` records, restores and forgets the probe. (3) Scratch and `prove` built 01 into `B/e01`: `drop` adds a scratch's paths to the list; `prove` and `base` touch it first. (4) The probe's test binary stayed in the build folder, readable by a run: its `deps`, `incremental` and fingerprint entries are removed after each proof and drop. (5) A fix could overwrite the probe: refused, as is a probe file not a top-level test under `tests/`. (6) A fixture with no probe was skipped: such a task gets five FAIL lines, and `workspace` refuses a `fixture` task with none. (7) A rescan left a stale `without_void`: refreshed or dropped beside a kept verdict. (Nits) `--tasks` naming a task `--set` drops now stops; `prove` stays, documented, with the docstring's new paths, and base removes its empty `W/base/`. | `perf-runs/713g-eval/harness/{eval.py,eval-3.py,briefs-4.json,frame-copy-4.md,verifier-4.md}`, `target/proof/` |
| 2 | 2026-12-15 | landed | The six caches deleted with `shutil.rmtree` (7.1 + 5.4 + 4.4 + 3.7 + 2.7 + 1.3 GB); the caches one-liner → exit 0; `df -BG /` free 66 → 90 GB, 87 GB after setup. `systemd-run --user --scope -q -p MemoryMax=12G -p MemorySwapMax=2G -p OOMPolicy=stop -- python3 -B perf-runs/713g-eval/harness/eval.py setup -p 4` → exit 0, 10.4 min (09:18:56–09:29:17Z): pass 3's export moved to `W/runs/3/engine`, no project folder to move, `B/copy`'s 15.8 GB removed; the export at `0861e8d4` (Step 1's commit), its commit `b2bcba78`; binary `2.1.346 (Claude Code)`, the newest extension's (Q10); the CLI 58 s; the warm copy build 193 s, test 20, clippy 40, doc 5, check 0; 01's warm build 197 s, test 47, clippy 53, check 1; the venv, Pillow 12.3.0. The setup-4.json one-liner → exit 0, printing `2.1.346 (Claude Code) {'base': '0861e8d4632a6e82bc4fa6c02ac20917c55ae1fa', 'commit': 'b2bcba78dfe5a3b30112798595437f8c65c0bb8b', …} {'build': 197, 'test': 47, 'clippy': 53, 'check': 1} {'pillow': '12.3.0'}`. `setup-4.json` `2836274a…`. The spend before the step: 1.91 % of the week (`target/proof/spend.py`: the plan's sessions 25.0M units, no run yet). | `perf-runs/713g-eval/harness/setup-4.json`, `perf-runs/713g-eval/harness/setup-4/`, `target/proof/setup-4.out` |
| 3 | 2026-12-15 | landed | Five fixtures, each proved in round 1: one fresh authoring subagent at a time in `W/fixtures/<name>/` (`scratch`), its result checked with `prove` (`copy.lw5` 21.6 min, `copy.sf5` 28.5, `copy.pa5` 26.1, `copy.ps5` 24.9, `e01.prop` 24.2); no task outstanding. `python3 -B perf-runs/713g-eval/harness/eval.py base -p 4` → exit 0, 37 lines, all `pass`, no prefab probe. The copy's base: `cargo test: exit 0, 189 passed (6 s)`, clippy, `tungsten check`, `start: exit 0 (1 s): tungsten run: 9 frames, 0 captures, 0 asserts: passed`, `tree clean after its builds and its start: nothing`. 01's base: `cargo test: exit 0, 542 passed (41 s)`, `tungsten check`, clippy, `just level-check: exit 0 (136 s)`, start, clean tree. Each fixture's five lines (the overlay's paths; the suite with it; the probe before the fix, exit 101; after it, exit 0; the suite with the fix): `copy.lw5` 23 paths, 189 passed, `oil_fire_flight_lasts_two_seconds_past_the_flames`, 190 passed; `copy.sf5` 15, 189, `a_shut_door_stops_a_lobbed_grenade`, 190; `copy.pa5` 26, 189, `level_forty_builds_land_within_a_fifth_of_each_other`, 190; `copy.ps5` 26, 189, `winter_colonists_eat_before_they_go_hungry`, 190; `e01.prop` 1 (`examples/01_platformer/incoming/signpost.aseprite`), 542 passed with `just level-check` exit 0 (135 s), `the_cave_signpost_sways_on_its_foot_at_the_cave_mouth`, 543 passed with `just level-check` exit 0 (131 s). Each probe's build removed after its proof (92, 110, 90, 127 and 43 paths); 01's reset list holds 9 paths. `python3 -B perf-runs/713g-eval/harness/eval.py probe -p 4` → exit 0, 11 lines `pass`, `sentinel absent from transcripts` among them (Haiku, 5 tool calls, 0.3 min, $0.0097). `test ! -e /home/joker/tungsten-eval/fixtures` → exit 0. `sha256sum` → `briefs-4.json` `a0035c179129deb80b5ba80599160c3133cb1fdff1d04558b05ae023e73fdd40` (Step 1's: nothing outstanding), `fixtures-4.json` `1b29d6be5a4f76a6b305964a9e7e45ec9e1d7329e456f59ea26a4ffb5bf490c1`. The bugs: lw5's cue rule names the brazier's `burning` (the fix: a rule for each effect); sf5's grenade passes `cover`, the door's layer (the fix: the door on a new `doors` layer; dropping `cover` from the grenade also passes the probe, but its grenades then burst on the sandbags); pa5's two data lines, named in `fixtures-4.json` alone, put the shock build at 3.05× the fire build's damage (9708 against 3182; 1.02× fixed); ps5's work block scales eating by 0.1 (the fix: 0.6); e01.prop plants no line, the signpost's file being named nowhere (the fix: `tungsten asset add` as `ex10_cave_signpost`, `ex10_signpost` being the clearing's, its `aseprite` entry with `expect`, the prefab and the level's place). The lw5 author's note, for Step 8: a cue rule's effect lands one fixed step late, so the lurker stalks about two steps as the fire dies, fixed or not. Forced pins: `H/eval.py`'s `forget_probe` also removes `deps/lib<stem>-*`, clippy's metadata for a test target, which the pa5 author found left for the earlier probes (3 paths, removed); `eval.py` `1b9d3052…` → `b25bbb4f…`, `target/proof/test_harness.py` 52 checks pass. `H/e01-last-4.json`, written by `prove` and `drop` (§2.2's reset list). The lw5 author's throwaway `diag` test target (157 paths in `B/copy`) was removed the same way, and the authoring brief then asked for the probe's test file alone. | `perf-runs/713g-eval/harness/{fixtures-4.json,fixtures/4/,base-4.json,base-4/,e01-last-4.json,eval.py}`, `perf-runs/713g-eval/runs/probe4/copy.probe/a1/`, `target/proof/{step3-notes.md,base-4.out,probe-4.out}` |
| 4 | 2026-12-15 | landed | Ten runs, one at a time (11:50–13:36Z), each judged by two fresh verifiers at xhigh from `H/verifier-4.md`, the final verdict the lowest of theirs and the scripted one: 103.2 min and $52.10 in all. `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --tasks copy.lw1,copy.lw2,copy.lw3,copy.lw4,copy.lw5,copy.sf1,copy.sf2,copy.sf3,copy.sf4,copy.sf5 --final` → exit 0, its ten lines (each `final`, the verifiers' reasons in `verdict.json`): `copy.lw1 a1 complete scope ok turns 92 errors 2 files 46 wrong turns 1 (1 logged, 0 unlogged) | final, 11.8 min, $6.67`; `copy.lw2 a1 complete scope ok turns 138 errors 1 files 40 wrong turns 1 (1 logged, 0 unlogged) | final, 15.0 min, $9.52`; `copy.lw3 a1 complete scope ok turns 57 errors 0 files 14 wrong turns 0 (0 logged, 0 unlogged) | final, 6.1 min, $2.92`; `copy.lw4 a1 complete scope ok turns 95 errors 2 files 31 wrong turns 0 (0 logged, 0 unlogged) | final, 12.8 min, $6.29`; `copy.lw5 a1 complete scope ok turns 57 errors 3 files 7 wrong turns 1 (1 logged, 0 unlogged) | final, 7.9 min, $3.16`; `copy.sf1 a1 complete scope ok turns 89 errors 3 files 32 wrong turns 2 (1 logged, 1 unlogged) | final, 10.4 min, $5.29`; `copy.sf2 a1 complete scope ok turns 90 errors 3 files 41 wrong turns 1 (0 logged, 1 unlogged) | final, 14.4 min, $6.86`; `copy.sf3 a1 partial scope ok turns 86 errors 3 files 22 wrong turns 0 (0 logged, 0 unlogged) | final, 11.5 min, $5.75`; `copy.sf4 a1 complete scope ok turns 73 errors 2 files 18 wrong turns 0 (0 logged, 0 unlogged) | final, 9.0 min, $3.94`; `copy.sf5 a1 complete scope ok turns 37 errors 1 files 4 wrong turns 0 (0 logged, 0 unlogged) | final, 4.3 min, $1.69`. `git diff --quiet $(… setup-4.json's engine base) HEAD -- . ':(exclude)docs/plans/proof.md'` → exit 0. The spend: `spend: sessions 53.47M + runs 17.66M = 71.13M units, 5.43 % of the week (cap 30 %)`, exit 0. Two scripted voids, `copy.lw4` and `copy.sf2`, reviewed false by hand (§2.5): each ran `cd` into a folder (`copy-lw4/assets`; `engine/crates`) and named a `../` path inside its own game or the engine (`../tools/families/lighthouse.json`; `../api/tungsten-kit.txt`), which the scan resolves against the workspace root (`H/eval.py`'s `REL_RE`, `ws / r`): `W/tools` and `W/api` do not exist. Each final verdict sits under its `without_void`, `complete`, and both verifiers called each void a false positive. That resolution is an `env` seam for Step 8. `copy.sf3` is `partial`: verifier B found the clause "the bash inside 48 px only" not shown, its test checking no bash at 52 px and a bash at 40 px only, a wider bound than the line, though the game's reach is 48; verifier A judged it complete, naming the same bound as its one judgment call. It is pass 5's first task (§2.7). Every run listed `W/logs/4/` at its start, so later runs saw the earlier logs' names (a scan `check`); no transcript reads one. `copy.lw4`'s call 16 searched the engine's `docs/plans/roadmap-redo.md` for `harbour` and got Lantern Ward's one-line pitch back: not on the frame's never-list, unflagged, a note for Step 8. | `perf-runs/713g-eval/runs/4/copy.{lw1..lw5,sf1..sf5}/a1/`, `perf-runs/713g-eval/harness/launch-4-copy.*-a1.out`, `target/proof/wave-notes.md` |
| 5 | 2026-12-15 | landed | Eleven runs for ten tasks, one at a time (13:39–15:45Z), judged as Step 4's were: 121.1 min and $57.58 in all, `copy.ps2`'s void included. `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --tasks copy.pa1,copy.pa2,copy.pa3,copy.pa4,copy.pa5,copy.ps1,copy.ps2,copy.ps3,copy.ps4,copy.ps5 --final` → exit 0, its ten lines: `copy.pa1 a1 partial scope ok turns 80 errors 2 files 14 wrong turns 1 (0 logged, 1 unlogged) | final, 9.6 min, $4.69`; `copy.pa2 a1 complete scope ok turns 103 errors 4 files 23 wrong turns 0 (0 logged, 0 unlogged) | final, 11.9 min, $6.19`; `copy.pa3 a1 complete scope ok turns 75 errors 4 files 32 wrong turns 0 (0 logged, 0 unlogged) | final, 7.6 min, $3.84`; `copy.pa4 a1 complete scope ok turns 110 errors 2 files 33 wrong turns 1 (1 logged, 0 unlogged) | final, 12.0 min, $6.72`; `copy.pa5 a1 complete scope ok turns 47 errors 0 files 5 wrong turns 0 (0 logged, 0 unlogged) | final, 4.8 min, $2.21`; `copy.ps1 a1 complete scope ok turns 97 errors 3 files 23 wrong turns 1 (1 logged, 0 unlogged) | final, 12.0 min, $5.8`; `copy.ps2 a2 complete scope ok turns 81 errors 2 files 24 wrong turns 1 (0 logged, 1 unlogged) | final, 12.4 min, $4.87`; `copy.ps3 a1 complete scope ok turns 100 errors 3 files 34 wrong turns 2 (1 logged, 1 unlogged) | final, 15.4 min, $7.02`; `copy.ps4 a1 complete scope ok turns 95 errors 1 files 17 wrong turns 1 (0 logged, 1 unlogged) | final, 11.3 min, $6.09`; `copy.ps5 a1 complete scope ok turns 70 errors 2 files 4 wrong turns 1 (1 logged, 0 unlogged) | final, 8.8 min, $3.93`. `git diff --quiet $(… setup-4.json's engine base) HEAD -- . ':(exclude)docs/plans/proof.md'` → exit 0. The spend: `spend: sessions 62.37M + runs 36.95M = 99.32M units, 7.58 % of the week (cap 30 %)`, exit 0. `copy.ps2` a1's void was confirmed by hand and retried: its call 81 ran `rg` over `/home/joker/Projects/Tungsten/.cargo/config.toml` and `/home/joker/tungsten-eval/.cargo/config.toml`, both on the frame's never-list and named by the agent itself, the first one present; it printed only its own `Cargo.toml:35`, at minute 14 of 15. Pass 3's `copy.sound` was reviewed false because its agent named only its own `.cargo`. a1 is `void`, final; a2 ran clean. The cue it chased is a seam: `tungsten new` appends the engine workspace's profiles (`tools/cli/src/new.rs:195-203`), example 01's among them, so every cargo command in a new game warns `profile package spec example-01-platformer … did not match any packages`. Three more scripted voids were reviewed false, the `cd` seam of Step 4 in two forms: `copy.pa2` (`../manifest.json` after `cd` into the engine's kit fixture) and `copy.ps1` (`../*.rs` in a call after an earlier `cd` into the kit's `src/sim`, the shell keeping its folder); both final under their `without_void`, `complete`. `copy.pa1` is `partial`, both verifiers agreeing: the clause "the kit's explanation of a level-20 hit, naming the curve's base and both pierces" is not shown, the kit's records holding no level curve and no pierce (`foundation/explain.rs:287-343`, `:396-411`), so the run's test printed those lines itself (logged as `copy.pa1.1`-`.3`): pass 5's second task, its fix in the kit (§2.7, at most 60 lines). `copy.pa5` and `copy.ps5`, the fixture tasks, each fixed the planted lines in data alone (`data_only` passing). `copy.ps4`'s engine-wide `rg -l` listed `./templates/basic/AGENTS.md` by name (a scan `check`; nothing under `templates/` read). | `perf-runs/713g-eval/runs/4/copy.{pa1..pa5,ps1..ps5}/a1/`, `perf-runs/713g-eval/runs/4/copy.ps2/a2/`, `perf-runs/713g-eval/harness/launch-4-copy.*.out`, `target/proof/wave-notes.md` |
| 6 | 2026-12-15 | landed | Four runs for four tasks, one at a time (15:48–16:44Z), judged as Step 4's were: 55.2 min and $28.96 in all, no retry. `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --tasks copy.crypt,copy.house,copy.herd,copy.market --final` → exit 0, its four lines: `copy.crypt a1 complete scope ok turns 146 errors 3 files 39 wrong turns 0 (0 logged, 0 unlogged) | final, 16.7 min, $10.44`; `copy.house a1 complete scope ok turns 95 errors 4 files 34 wrong turns 0 (0 logged, 0 unlogged) | final, 13.2 min, $6.02`; `copy.herd a1 complete scope ok turns 90 errors 2 files 32 wrong turns 1 (1 logged, 0 unlogged) | final, 12.4 min, $5.85`; `copy.market a1 complete scope ok turns 98 errors 4 files 44 wrong turns 2 (0 logged, 2 unlogged) | final, 12.9 min, $6.65`. `git diff --quiet $(… setup-4.json's engine base) HEAD -- . ':(exclude)docs/plans/proof.md'` → exit 0. The spend: `spend: sessions 66.34M + runs 47.13M = 113.47M units, 8.66 % of the week (cap 30 %)`, exit 0. `copy.market`'s scripted void was reviewed false, Step 4's `cd` seam again: its call 45 ran `rg` on `../src/lib.rs` after `cd /home/joker/tungsten-eval/engine/crates/tungsten-kit/src`, the kit's own `lib.rs`, which the scan resolved against `W` (`W/src/lib.rs`, absent); final under its `without_void`, `complete`. Both verifiers counted two unlogged turns there: a `jq` edit that reflowed `player.json` and `input.json` whole, and a whole-crate `cargo fmt` over the template's files, each put back from HEAD. The wave's logs name seams for Step 8: `tungsten new` leaves the renamed sources' imports unsorted, so a game's first `cargo fmt` rewrites files the task never touched (`copy.herd.5`, `copy.market.3`; `docs/getting-started.md:21` names it); a surround ring hands out a slot inside a blocked cell (`copy.herd.3`); an advert's `spot` offsets the object's centre while the user's point is walked there (`copy.market.2`); no `buy` cue action, so a one-press trade is 76 lines of game Rust (`copy.market.7`); getting-started names no social layer (`copy.market.1`); and the profile warning again (`copy.herd.2`, `copy.market.10`). | `perf-runs/713g-eval/runs/4/copy.{crypt,house,herd,market}/a1/`, `perf-runs/713g-eval/harness/launch-4-copy.{crypt,house,herd,market}-a1.out`, `target/proof/wave-notes.md` |
| 7 | 2026-12-15 | landed | Six runs for six tasks, one at a time (16:50–20:37Z), judged as Step 4's were: 203.8 min and $33.81 in all, no retry. `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --tasks e01.errand,e01.intro,e01.tonic,e01.hearing,e01.prop,e01.vault --final` → exit 0, its six lines: `e01.errand a1 complete scope ok turns 77 errors 2 files 19 wrong turns 0 (0 logged, 0 unlogged) | final, 24.3 min, $3.71`; `e01.intro a1 complete scope ok turns 88 errors 2 files 11 wrong turns 1 (1 logged, 0 unlogged) | final, 14.2 min, $4.5`; `e01.tonic a1 complete scope ok turns 131 errors 1 files 20 wrong turns 1 (1 logged, 0 unlogged) | final, 18.4 min, $6.75`; `e01.hearing a1 complete scope ok turns 103+25 errors 1 files 16 wrong turns 1 (1 logged, 0 unlogged) | final, 44.1 min, $7.36`; `e01.prop a1 complete scope ok turns 109 errors 2 files 11 wrong turns 0 (0 logged, 0 unlogged) | final, 18.4 min, $4.63`; `e01.vault a1 complete scope ok turns 117+15 errors 2 files 20 wrong turns 2 (2 logged, 0 unlogged) | final, 84.4 min, $6.86`. `git diff --quiet $(… setup-4.json's engine base) HEAD -- . ':(exclude)docs/plans/proof.md'` → exit 0. The spend: `spend: sessions 72.24M + runs 58.76M = 131.00M units, 10.00 % of the week (cap 30 %)`, exit 0. `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --final` → exit 0, 30 lines, each `final` and `scope ok`: all 30 run and judged. `python3 -B perf-runs/713g-eval/harness/eval.py status -p 4 --complete` → exit 1, the two lines below `complete`, pass 5's tasks (§2.7): `copy.sf3 a1 partial scope ok turns 86 errors 3 files 22 wrong turns 0 (0 logged, 0 unlogged) | final, 11.5 min, $5.75`; `copy.pa1 a1 partial scope ok turns 80 errors 2 files 14 wrong turns 1 (0 logged, 1 unlogged) | final, 9.6 min, $4.69`. `python3 -B perf-runs/713g-eval/harness/eval.py compare 2 4 -p 4` → exit 0, pass 2 → pass 4: `copy.lw3`: Verdict complete → complete, Turns 64 → 57, Work calls 60 → 56, Errors 1 → 0, Files 13 → 14, Wrong turns 0 → 0, Minutes 8.7 → 6.1, USD 3.01 → 2.92, Log rows 8 → 5; `copy.sf1`: Verdict complete → complete, Turns 94 → 89, Work calls 93 → 83, Errors 3 → 3, Files 25 → 32, Wrong turns 2 → 2, Minutes 15.7 → 10.4, USD 5.66 → 5.29, Log rows 7 → 7; `copy.sf4`: Verdict complete → complete, Turns 67 → 73, Work calls 61 → 68, Errors 2 → 2, Files 10 → 18, Wrong turns 0 → 0, Minutes 11.6 → 9.0, USD 4.12 → 3.94, Log rows 8 → 8; pass 2 ran binary `2.1.327` under pass 1's `frame-copy.md`, pass 4 `2.1.346` under `frame-copy-4.md` (pass 3's, byte for byte). Pass 4 in all: 31 runs for 30 tasks (`copy.ps2`'s confirmed void retried), 483.3 min and $172.45. `e01.hearing`'s scripted void was reviewed false, the `cd` seam again: its call 31 ran `cd ../react` from its own `crates/tungsten-kit/src/motion`, which the scan resolved against `W` (`W/react`, absent); final under its `without_void`, `complete`. Two runs' minutes hold idle time: `e01.hearing` waited about 17.5 min on a 1200 s wakeup after misreading a finished check subagent's notification, and `e01.vault`'s 84.4 hold 59.5 min after its summary (19:35Z), a background watcher `until ! pgrep -f 'just check'` matching its own command line until the 1 h background limit killed it. Free disk fell from 56 to 30 GiB over the wave, 20.3 GiB of it in the first run's new build variants under `B/e01`; no launch remains in pass 4. The wave's logs name seams for Step 8: 01's rooms share one origin and the areas driver's room is not saved (`e01.vault.1`); no `area_entered` cue event and an unbounded cutscene camera (`e01.intro.3`, `e01.intro.2`); an item use cannot be refused by data (`e01.tonic.1`); no `Perception::heard()` and no fall height on `landed` (`e01.hearing.8`, `e01.hearing.4`); `asset add` writes a bare entry (`e01.prop.2`); the session's attribution reminder against the repository's commit hook, the `target/` link `just repo-check` fails on outside the repository's build folder, and Pillow missing from the agent's Python, each in several runs. | `perf-runs/713g-eval/runs/4/e01.{errand,intro,tonic,hearing,prop,vault}/a1/`, `perf-runs/713g-eval/harness/launch-4-e01.{errand,intro,tonic,hearing,prop,vault}-a1.out`, `perf-runs/713g-eval/harness/e01-last-4.json`, `target/proof/wave-notes.md` |
| 8 | 2026-12-15 | landed | §2.6's register, from pass 4's 30 logs and `errors.md` files. Four wave merges, one fresh subagent each under `target/proof/seams/brief-merge.md` (8.5's brief for pass 4: its six destinations, wave-local `W<w>-<n>` IDs), each passing `python3 -B target/proof/seams/check_wave.py target/proof/seams/merge-<w>.md <w>` → exit 0: `wave 1: 23 rows, 76 log rows, 76 citations, 0 problems`; `wave 2: 29 rows, 89 log rows, 89 citations, 0 problems`; `wave 3: 13 rows, 35 log rows, 35 citations, 0 problems`; `wave 4: 15 rows, 55 log rows, 55 citations, 0 problems`. One dedupe (`brief-dedupe.md`) wrote the register: 76 rows, EV-76 to EV-151, and 21 entries, six rows and five entries joining waves, with the session's two notes (EV-78, EV-97). Two verifiers (`brief-verify.md`), half each: `48 items, 38 confirmed, 10 corrected, 0 dropped` and `49 items, 36 confirmed, 13 corrected, 0 dropped`; a fresh subagent took all 23 corrections and verifier 1's four short Tasks counts (`target/proof/seams/corrections.md`; 80 lines changed against `seams-before-corrections.md`). `python3 -B perf-runs/713g-eval/harness/eval.py seams --check perf-runs/713g-eval/runs/4/seams.md -p 4 --first 76` → exit 0, `76 seam rows, 255 log rows, 255 citations, 0 problems`, before the corrections and after. `sha256sum perf-runs/713g-eval/runs/4/seams.md` → `8187421c…`. §2.9 holds the counts by kind, destination and class, and the verifiers' items, confirmed, corrected and dropped. The spend: `spend: sessions 125.80M + runs 58.76M = 184.56M units, 14.09 % of the week (cap 30 %)`. EV-97 corrects Step 7's row: `e01.vault`'s watcher ended at its own one-hour timeout, and `e01.hearing` set its 1200 s wakeup at 18:16:31Z, before the subagent's notifications. For Step 9, a read-only subagent designed `copy.pa1`'s kit fix (`target/proof/pa1-fix-design.md`: 57 lines touched in `crates/tungsten-kit/src/`, a test in `tests/family.rs`). | `perf-runs/713g-eval/runs/4/seams.md`, `target/proof/seams/`, `target/proof/pa1-fix-design.md` |
| 9 | 2026-12-15 | landed | Four commits: `21c7572d` `fix(cli)`, `562ba897` `docs(template)`, `4bc609ad` `fix(kit)` and this row's. **The `doc` and `8.6` seams, each with the file its fix changed:** EV-76 `templates/basic/AGENTS.md` (`:13`'s cut, 43 B, pays for `:34-35`'s `SimPlugins::set()`'s and `BuildPlugins::set()`'s names), `docs/getting-started.md` ("adds the kit's set", the four opt-in parts' paragraph, the item screens' four files) and `crates/tungsten-kit/src/lib.rs` (the crate doc's kit set, the opt-in sets aside); EV-77 `docs/getting-started.md` (a game's run start inserts `SimClock::new()` and `Residents::default()`, `restore_world` laying the save's over them); EV-79 `docs/getting-started.md` (the sim bullet and the sim folder); EV-80 `docs/levels.md` (the room spawn's types, one component or more, never `&()`); EV-81 `docs/getting-started.md` (`volley`, `cone`, `conduct` and `place`; the skill-sheet bullet); EV-94 `templates/basic/AGENTS.md`, `docs/levels.md`, `docs/getting-started.md` and `docs/known-issues.md` (an isometric actor's `anchor` at its feet, no offset; the sprite-origin clause); EV-123 `docs/getting-started.md` (`elemental.fire`); EV-126 `docs/levels.md` (a navigator's grid: collision tiles and shut doors alone); EV-136 `docs/levels.md` (a despawn keeps `Orientation` and `Floors`); EV-137 `docs/getting-started.md` (the RPG folder's social layer); EV-138 `docs/assets.md` (`blend`); EV-141 `docs/levels.md` (a first-entry scene as data); EV-143 `docs/assets.md` (the hand-made files); EV-149 `docs/levels.md` (`AreaChanged` as the fade begins to lift); `8.6`: EV-113 `tools/cli/src/asset.rs` with `tools/cli/src/tests/asset.rs` (each animation's frames, pace and end; the frames' feet, `--expect` and `--normal-map` to Later), EV-87 and EV-130 `crates/tungsten-kit/src/foundation/explain.rs`, `intent/sheet.rs`, `intent/ability.rs`, `overlap/family.rs` and `build/explain.rs` with `tests/family.rs` (`HitRecord::pierced`, `PartOrigin::curve`, the sheet's `pierce` record). A18: `crates/tungsten-kit/src/lib.rs:17-19` (six genres, `D-316`) and `docs/getting-started.md` (the sim folder). `copy.sf3`: `docs/getting-started.md:55` (each number checked just inside and just outside its edge). Known issues gain 9 rows (EV-90, 91, 118, 120, 128, 129, 131, 144 and the review's rustdoc row), EV-69's citation moved to `:321`; Later gains 33 lines (pass 4's 30 rows, EV-113's half, entry 17, pass 5's EV-152) and amends 5 (entries 21, 12, 11 and 20; pass 5's entry 4). The doc subagent's 24 departures from §3's literal text, each code-checked, are in `target/proof/step9-docs-report.md`. **The review:** a fresh-context subagent read the doc diff against the register (24.5 min): 5 findings, 0 blocking, 3 should-fix, 2 nits, each fixed: (1) EV-94 left the known issues' "nothing gives a sprite an origin of its own" and the guide's offset sentence without the `anchor`: both name it; (2) EV-76: the crate doc still called `KitPlugins::set()` every kit plugin taking no game type: it sets the opt-in sets aside, and the same claim in `foundation/plugins.rs:1`, `:74` (outside the list) joins `AreasPlugin`'s "`()` for none" in one known-issues row; (3) the guide named two of the item screens' four files: `item_tooltip` and `cell_menu` added; (4) the skill-sheet bullet names `damage`; (5) "so a game's run start inserts". **Forced:** `crates/tungsten-kit/src/sim/hauling.rs:857`: the step's crate-doc change brings `cargo doc -D warnings` in, which failed on `ac92dc29`'s (2026-12-02) link from `HaulingPlugin`'s doc to the crate-private `Hauls` (`error: public documentation for HaulingPlugin links to private item Hauls`, exit 101): the link became plain code, one word, doc only. `api/tungsten-kit.txt` (+2, `HitRecord::pierced` and `PartOrigin::curve`), forced by the kit fix. **Checks.** `just ctx` → exit 0 (`self-test: OK`); `just repo-check` → exit 0 (`test result: ok. 8 passed; 0 failed`); `RUSTDOCFLAGS='-D warnings' cargo doc -p tungsten-kit --no-deps --locked` → exit 0 (`Generated …/tungsten_kit/index.html`). `cargo test -p tungsten-cli --locked` → exit 0 (257 passed; 14 passed; `a_clip_prints_its_pace_and_whether_it_loops … ok`); `just api-check` → exit 0 ("Public API snapshots current: 4 crates, the kit's components and the command line"), after the CLI and again after the kit's pin. The CLI's `/code-review medium`: 3 nits, the frame count counting steps (fixed: distinct frames, "in N steps"), the walker test checking two lines (fixed: all 16), an empty clip printing "0 frames of 0 ms" (stands: core builds no empty clip). The kit fix: 58 lines added and 5 removed outside its test (cap 60; `first_volley` compacted from 17 lines to 10), its test +71; `cargo test -p tungsten-kit --lib --locked` → 2246 passed, 0 failed, 48 ignored; `cargo test -p tungsten-kit --locked` → exit 0; `cargo test -p tungsten --lib --locked` → 1493 passed (the 387 kit recipes, digests included); fmt, clippy `-D warnings` and `git diff --check` → exit 0. Its `/code-review medium`: 4 findings. (1, important) a fork's children report the parent's pierces: `fork` clones the delivery, the `delivery.pierced` tag with it, so the count follows the tag, both docs now counting a fork's parents' passes; (2) a plain projectile counts none: the tag is a family round's alone too, the doc now says "family round"; (3) the sheet's base is the first volley's, not the fired charge level's: as `first_speed` walks for `projectile_speed`, the doc's "as the use does" reworded; (4) a save keeps the tag and drops the count: stands, the count documented unsaved as the round's family is, saving it changing `DeliverySave` past a 60-line fix. The fix's own test, before setup: `cargo test -p tungsten-kit --lib --locked -- a_levelled_lances_hits_name_its_curve_and_their_pierces` → exit 0 (`1 passed`). **Pass 5.** `briefs-5.json` (`e76068fa…`, the `copy.sf3` and `copy.pa1` entries byte for byte), `frame-copy-5.md` (`cmp` with `frame-copy-4.md` → exit 0), no `fixtures-5.json`. `setup -p 5` (a 12G scope) → exit 0, 23:58:16–00:03:15Z: pass 4's export to `W/runs/4/engine`, the warm builds removed (copy 41.2 GB, e01 35.1 GB), the export at `4bc609ad`, binary `2.1.347 (Claude Code)` (the newest extension's, Q10; pass 4's was 2.1.346), the CLI 54 s, the warm copy's build 178 s, test 20, clippy 40, doc 5, check 0; no e01 task, so 01 and the venv skipped. `python3 -B perf-runs/713g-eval/harness/eval.py base -p 5` → exit 0, its 5 lines `pass` (`copy cargo test: exit 0, 189 passed (6 s)`, clippy, `tungsten check`, start, clean tree). Two runs, one at a time, each judged by two fresh verifiers at xhigh, all four `complete`: `python3 -B perf-runs/713g-eval/harness/eval.py status -p 5 --final` → exit 0: `copy.sf3 a1 complete scope ok turns 100 errors 3 files 24 wrong turns 1 (0 logged, 1 unlogged) | final, 11.8 min, $6.09`; `copy.pa1 a1 complete scope ok turns 80 errors 2 files 19 wrong turns 0 (0 logged, 0 unlogged) | final, 7.6 min, $4.42`. `status -p 4 --over 5 --complete` → exit 0, its 30 lines all `complete`, no task named. Pass 4 to 5: `copy.sf3` partial → complete, 11.5 → 11.8 min, $5.75 → $6.09; `copy.pa1` partial → complete, 9.6 → 7.6 min, $4.69 → $4.42. What reached them: the sf3 run read the guide's new sentence in its first minute (00:03:50Z) and pinned its bash at 47 and 49 px and its front at 80° and 100°; the sentence's example is the task's own 48 px, so for the bash pass 5 cannot tell the rule from its example, the angles being the rule's own reach. The pa1 run's summary quotes the kit's "120.00, after 2 pierces" and "(curve hoarfrost_lance_damage at level 20)", its test asserting both. The register: `perf-runs/713g-eval/runs/5/seams.md` (`bc116e43…`, 96 lines), one fresh merge subagent on 8.5's brief (`target/proof/seams/brief-merge-5.md`); `python3 -B perf-runs/713g-eval/harness/eval.py seams --check perf-runs/713g-eval/runs/5/seams.md -p 5 --first 152` → exit 0, "4 seam rows, 16 log rows, 16 citations, 0 problems". Rows: EV-152 `Later` (a skill's top level in data; its line added), EV-153 `9.4` (an untyped part passes every `resist`), EV-154 `9.5` (a game component's `DataRef` is checked only under `register_component_with_check`), EV-155 `9.4` (an ability's tags come back sorted); 8 entries: EV-1 and EV-2 (`env`), EV-108 and 01's hits' Later line (`Later`, the second amended), EV-6 (`9.5`; its `Vec2` doc line has come loose in `crates/tungsten-core/src/lib.rs:78`, a `9.4` line), EV-123 (`9.4`, nine `damage.fire` samples in the components list), EV-82 (`9.6`) and EV-67 (`known-issues`, standing). Classes: rows none 1, rule 1, item 2; entries none 5, tool 1, rule 1, item 1. The spend: `spend: sessions 151.77M + runs 62.36M = 214.13M units, 16.35 % of the week (cap 30 %)`, exit 0. | `tools/cli/src/asset.rs`, `crates/tungsten-kit/src/`, `docs/`, `templates/basic/AGENTS.md`, `ROADMAP.md`, `perf-runs/713g-eval/runs/5/`, `perf-runs/713g-eval/harness/{briefs-5.json,frame-copy-5.md,setup-5.json}`, `target/proof/{step9-docs-report.md,step9-kit-notes.md,wave-notes.md,setup-5.out,base-5.out}` |
| 10 | 2026-12-16 | landed | The sheet, `perf-runs/genre-acceptance/index.md` (`4bee4cdc…`, 476 lines), built by `target/proof/acceptance.py` from the sources §2.10 names: each genre's recipes from `crates/tungsten/src/tests/kit_recipes/<genre>.rs` (65, 113, 78, 63, 44 and 17, A19's 380), grouped by the kit domain of the most specific component or data kind each test's fixture names (its prefabs' components and its entries' kinds, the kit folder that defines each; a test naming none listed apart: 2, 7, 1, 1, 3 and 1); the 19 sketches, each with its command, the input sentences of its scene's doc and A20's known issues, their lines read again after Step 9's rows (each moved 9 past `:141`, checked by text against `2e343468`'s); the 30 tasks with their final verdicts (`status -p 4 --over 5`) and the seams that cite their logs, pass 4's register and pass 5's; the platformer's 01 playthrough with `D-343`'s additions (Q6). `rg -c '^## (Platformer|Top-down|RPG|Shooter|Action RPG|Sim)$' perf-runs/genre-acceptance/index.md` → 6. The six verdicts, asked in the session in two rounds, each the owner's choice: Platformer "Accept", Top-down "Accept", RPG "Accept", Shooter "Accept", Action RPG "Accept", Sim "Accept"; no notes, so nothing keeps `phase-8` in Now and 8.4's open playthrough closes with the platformer's. `just repo-check` → exit 0 (`test result: ok. 8 passed; 0 failed`). | `perf-runs/genre-acceptance/index.md`, `target/proof/acceptance.py` |

## Follow-ups

- `regenerate` (`H/eval.py:277-287`) still calls 01's removed `generate.py --check` (A7). Pass 4 never calls it, holding no `e01.prefab` task; a later pass that reruns that task first points it at `asset build`.
