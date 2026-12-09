# Kit debug pass (8.10)

- **status:** in progress
- **goal:** Redo 8.10 (`D-318`): a targeted correctness audit of the kit's Phase 8 systems and the older kit code they call. Each of §2.5's slices is read once under §2.6's eight lenses by a fresh-context reader; each finding is checked by a fresh-context verifier that writes its failing test; each confirmed finding is fixed test-first or parked; and four differential tests stay in the tree as 8.11's oracle: a skip against its ticks, a save's round trip against a straight run, the worker pool against serial, every recipe's fixed run against its pinned digest.
- **non-goals:** Performance and the bench rows (8.11's; a state digest on a row's `bench:` line is its base's call). New kit features, the recorded limits in [known issues](../known-issues.md) among them: unsaved minds, weapon state, patterns and slots stay dropped at a load. 01, the template and the editor beyond a forced pin, since 01 runs none of Phase 8's systems before 8.4. Core, render and the umbrella outside what a Phase 8 kit system calls and Step 2's function. Saved-form migrations, public signature changes and decision text: a finding that needs one is parked for the owner. cargo-mutants, cargo-insta and a capturing test logger (Q3).
- **files to touch:** by step, nothing outside these lists but a forced pin of §5 with its reason:
  - Step 1: this plan
  - Step 2: `crates/tungsten-core/src/save/state.rs` (new), `crates/tungsten-core/src/save.rs`, `crates/tungsten-core/src/tests/save/state_lines.rs` (new), `crates/tungsten-core/src/tests/save.rs`, `api/tungsten-core.txt`, `api/tungsten.txt`
  - Step 3: `crates/tungsten/src/tests/kit_recipes/digests.rs` (new), `crates/tungsten/src/tests/kit_recipes/{mod,arpg,coverage,determinism,platformer,rpg,shooter,sim,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt` (new), `crates/tungsten/src/tests/saves.rs`, `docs/validation.md`
  - Step 4: `crates/tungsten-kit/src/tests/sim_differential.rs` (new), `crates/tungsten-kit/src/sim/mod.rs`
  - Step 5: `crates/tungsten-kit/src/tests/sim_differential.rs`
  - Step 6: this plan; on Q4's fallback `.github/workflows/ci.yml` and `docs/known-issues.md`
  - Steps 7 to 13: the group's files of §2.5 and their test files under `crates/tungsten-kit/src/tests/`, `crates/tungsten/src/tests/` and `examples/03_fixtures/tests/integration/`, `docs/known-issues.md`, `ROADMAP.md`
  - The close: `DECISIONS.md`, `docs/DECISION_INDEX.md`, `ROADMAP.md`, `docs/known-issues.md`, this plan (deleted)
  - Each step: this plan's evidence row
- **ordered steps:** (1) base and scale probe; (2) state lines and a digest in core; (3) recipe digests and the pool switch; (4) a skip against its ticks; (5) a round trip against a straight run; (6) every slice read once; (7) to (13) verify and fix, a group a step; (14) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; every slice of §2.5 is read once and every finding carries a verdict, fixed or parked; each of the four differential families has an active passing test; `just check` and `just smoke` pass; the spend is within §2.9's 100M weighted units; the plan is deleted with its citations and 8.10's line in Now says it landed.

Item `phase-8` in [ROADMAP.md](../../ROADMAP.md), from the [roadmap redo](roadmap-redo.md)'s 8.10 row and `D-318`. Written 2026-12-08 at `2a263ff5`. Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../operating-rules.md); this plan records only where it differs.

## Context digest

8.4 is the first game to run Phase 8's systems together, so a bug left in them meets 01 there as friction, and 8.11's perf pass lands only digest-equal changes, so it needs an oracle first (`D-318`). 8.3 and 8.16 are closed; `D-321` and `D-334` put 8.12's, 8.13's and 8.14's kit systems in scope.

The pass stands on the 14 kit plans landed since Phase 7 closed (`D-315`, `D-317`, `D-319`, `D-320`, `D-322`, `D-325`, `D-327` to `D-333`, `D-335`): their decision texts are the contracts, their 378 recipe tests, 19 fixtures scenes and 02 rows the workloads. It runs under 8.15's rules (`D-326`): heavy reads in subagents, `/code-review medium` on each code step's diff.

It differs from a feature plan in three ways. Its fix steps cannot name their files before the readers report, so each names its slices' files and a fix that leaves them is parked. Readers and verifiers are fresh subagents and verifiers write tests, where the operating rules keep edits in the main thread. And its budget has an order: reading every slice once comes before any fix.

Later items expect: 8.11 reads "digest-equal" off §2.3's pins and §2.4's tests and takes its sitting base at this plan's close; 8.4 meets what the pass parks as known-issues rows with ignored tests.

## 1. Audit

Read at `2a263ff5` by three read-only survey agents (git history, tests, seams) and spot-checked by `rg` in the writing session. Paths are short, as the LLM index writes them: `kit/` is `crates/tungsten-kit/src/`, `tungsten/` `crates/tungsten/src/`, `core/` `crates/tungsten-core/src/`, `fixtures/` `examples/03_fixtures/`; `KI` is `docs/known-issues.md`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | Since Phase 7's close the kit gained 77 source files of 61,337 lines (`ai` 19,702, `sim` 13,375, `story` 6,403, `items` 6,039, `nav` 5,380, `build` 4,567) and 12,280 lines on 68 of its 97 older files, most on `foundation/stats.rs` (2,733), `react/cues.rs` (2,296), `damage/effects.rs` (1,606), `intent/ability.rs` (1,215) and `intent/sheet.rs` (825) | `git diff --numstat 48febc23 2a263ff5 -- crates/tungsten-kit/src` |
| A2 | Two kit fixes landed since, each found late by another plan: a resident's promotion reading a schedule, and a space change settling a holder before its spaces, which passed every test at `min` and tripped `mark`'s debug assert at 5,000 holders; a budget of 1 reproduces that class in a small test | `19dbf252`, `77bdb401`; `kit/sim/pass.rs:1819-1838`; `SimPlugin::with_budget`, `kit/sim/mod.rs:193` |
| A3 | A skip against lived ticks is tested for unminded holders over one night (one holder, one shack), for one space's occupant and for the storyteller's log; not for weather across periods, sited statuses, food stages or several spaces. Minded holders differ by design: abstract mode reads distance as 1 | `kit/tests/sim_examples.rs:926`, `kit/tests/sim_skip.rs:246`, `kit/tests/sim_storyteller.rs:355`; `KI:134` |
| A4 | A mid-run save against a straight run is tested for the pass (by hand-written serde, not `capture_world`), the storyteller, a climb and a monster's rolls; demotion and promotion against staying is tested with no save between. Nothing runs a capture into a fresh World through rows, a catch-up and a promotion | `kit/tests/sim_pass.rs:517`, `kit/tests/sim_storyteller.rs:321`, `tungsten/tests/kit_recipes/sim.rs:1107`, `tungsten/tests/saves.rs:667`, `kit/tests/sim_population.rs:302` |
| A5 | Three kit systems call `workers::map` and each has a pool-against-serial test; no recipe runs on a forced pool, and two scenes do | `kit/sim/pass.rs:1982`, `kit/sim/activity.rs:402`, `kit/ai/pattern.rs:1912`; `kit/tests/sim_examples.rs:1165`, `:1342`, `kit/tests/sim_activity.rs:743`, `kit/tests/sim_skip.rs:344`, `kit/tests/pattern.rs:1152`, `kit/tests/tokens.rs:844`; `fixtures/tests/integration/herd.rs:126`, `market.rs:247` |
| A6 | No recipe pins a digest. `KIT_RECIPES_HASH` runs five genres' scripts, which spawn no Phase 8 prefab; `SIM_RECIPES_HASH` runs one colony day. `hash_world` reads positions, health, tags, counters, flags, stat bits, rotation, depth, clip, shield, resistances, effects, levels and abilities: no sim state, mind, navigator, inventory or sim resource | `tungsten/tests/kit_recipes/determinism.rs:44`, `:48`, `:86` |
| A7 | A recipe spawns unsaved (`prepare_prefab(..).spawn`), and `capture_world` writes saved entities alone ("a World with no save state captures its resources alone"), so a capture's bytes are blind to a recipe's World. The registry's `to_value` writes any registered component's saved form but is `pub(crate)` | `tungsten/tests/kit_recipes/mod.rs:230-236`, `core/save/world.rs:528-551`, `core/save/registry.rs:265-268` |
| A8 | `recipe()` returns a `Harness` to 362 calls in eight files; 15 helpers return one by value. Three calls sit outside the folder: `arpg_run` returns one by value, two tests hold one as a local. A test's thread is named by the test's path under `cargo test` (also with `--test-threads=1` and `--exact`) and under nextest 0.9.133, on 1.98.1 | `tungsten/tests/kit_recipes/mod.rs:132`; `tungsten/tests/saves.rs:489-502`, `tungsten/tests/kit.rs:1909`, `:4234`; a scratch crate under `target/scratch/tn`, 2026-12-08 |
| A9 | CI runs the workspace tests on `ubuntu-24.04` (`just check`) and `windows-2025` (`cargo test --workspace`), and `just release` waits for it (`D-232`); a later push cancels a run in progress. At least nine non-test kit files call `sin`, `cos`, `exp`, `powf` or `atan2`, whose last bit may differ by platform; the two pinned hashes hold there today | `.github/workflows/ci.yml:8-20`, `:39`, `:99`, `:130`, `:148`; `rg -c` over `kit/` |
| A10 | `just smoke` runs all 62 bench rows, every Phase 8 row at `default` among them, at dev opt-level 0, so debug asserts run at scale there and nowhere in `just check`, whose guards run at `min` | `scripts/smoke-examples.sh:492-519` |
| A11 | The resolved-order snapshot covers `KitPlugins::set()` alone; nothing pins `SimPlugins`' or `BuildPlugins`' order past one partial test | `tungsten/tests/kit.rs:50`, `templates/basic/tests/game/sample.rs:125`, `kit/tests/sim_clock.rs:145` |
| A12 | Reservations, works, hauls and meetings are freed lazily by `leaving` (not alive, `Despawning`, ending or dead); only residents hook an area's unload. Death, despawn and restore each have tests; an unload and a demotion have none, and no test kills an attack's target mid-attack | `kit/ai/smart.rs:1108`, `:1742`, `kit/sim/residents.rs:998-999`; `kit/tests/smart.rs:144`, `:164`, `kit/tests/tokens.rs:626` |
| A13 | Seeded draws: `KitRng` is a saved resource only where `CooldownPlugin`, `LevelPlugin` or `CuesPlugin` registers it, and a volley's spread and a hit site insert an unregistered default when it is absent. A mind's tie draw keys on `Run.choices`, which its saved form leaves out. A pattern's wander draw keys on a period of game time | `kit/lifecycle/cooldown.rs:334`, `kit/react/level.rs:906`, `kit/react/cues.rs:5085`, `kit/intent/volley.rs:871`, `kit/sim/body.rs:469`; `kit/ai/mind.rs:547`, `:680-684`, `:1976`; `kit/ai/pattern.rs:1189`, `:1208` |
| A14 | The survey noticed, unverified: the skip's module doc says nothing chooses where `D-330` has minded holders choose (N1); `smart_objects` declares only "after `interact`" where `D-325` says after `walker` (N2); the worn items', passives' and rarities' restore hooks apply effects, which settle, before the sim clock's hook may have given its calendar back, a case `smart.rs` re-attaches by hand (N3); `D-319` has the four writers settle, and they only mark, the settles at the entry points (N4); a resident's `demote` takes its entity with no settle where a member's settles first (N5); a cutscene's `clock` step calls the kit's `skip` past the umbrella's not-idle refusal (N6) | `kit/sim/skip.rs:1-4`; `kit/ai/smart.rs:1331`, `:1369-1373`; `kit/items/inventory.rs:869`, `:1119`, `kit/build/passives.rs:675`, `kit/build/monsters.rs:789`, `kit/sim/mod.rs:293`; `kit/damage/effects.rs:4546-4635`; `kit/sim/residents.rs:637`, `kit/sim/population.rs:811-822`; `kit/story/cutscene.rs:1210`, `tungsten/sim.rs:18` |
| A15 | Known issues already hold three defects in these files with their next work named: `lay` spawns a drop unsaved (P2), a collected ground item keeps its label a frame (P3), and chemistry's tile statuses on an unloaded room are dropped, "for 8.10". Its rows 128 to 134 and 178 to 218 record each plan's limits | `KI:96`, `KI:16`, `KI:128` |
| A16 | `docs/LLM_INDEX.md` is at 12,281 of its 12,288 bytes; its saves row names `core/save{.rs,/}`, which covers a new file in that folder | `rtk proxy wc -c docs/LLM_INDEX.md` |
| A17 | `scripts/asset-session.py --plan TOPIC` sums the weighted units of every session that names a plan, subagents included; the last measured rate was 7.6M units a percent of the week (2026-12-07) | `scripts/asset-session.py:2-27` |
| A18 | Two Later lines name 8.10: gaps a cargo-mutants or cargo-insta trial finds, and a capturing test logger. Neither tool is installed and the 8.10 row names neither | `ROADMAP.md:180`, `:182` |

## 2. Design

### 2.1 Shape

The oracle lands first, then the reading, then the fixes.

- Steps 2 to 5 land the differential tests before any reader runs: a digest that covers every registered value, a pin for every recipe, and the two sim comparisons. A differential test that fails on base is a finding with its repro already written: it lands ignored under its finding's ID and its fix removes the ignore.
- Step 6 reads every slice before any fix, so the budget's order holds (§2.9), the same defect seen from two slices is one finding, and the seam readers get the system readers' notes.
- Steps 7 to 13 verify and fix a group at a time, in the order of the groups' worst rank after Step 6, ties in number order; the evidence row of Step 6 names that order. Every fix runs the recipe pins, so its reach is a list of moved keys.

### 2.2 State lines and a digest (core)

`tungsten_core::save` gains two functions and a type, in a new `save/state.rs`:

- `state_lines(&World) -> Result<Vec<StateLine>, CaptureError>`: every live entity's registered components in their saved forms, saved or not, then every registered resource. A `StateLine` holds the entity (`None` for a resource), its save ID when it carries `Saved`, the registered name and the form as compact JSON text. Entities come in index order, an entity's lines in name order, resources last in name order.
- `state_digest(&World) -> Result<u64, CaptureError>`: FNV-1a 64 over each line's entity index and generation, name and text.
- A form is what a capture writes for the value whole (`capture_as` honoured), never a change over a fresh spawn and never a table row. A value with a reference codec writes each target under the codec's keys by save ID where the target is saved, as a capture does, and by entity index where it is not. Floats print as `serde_json` prints them, shortest round-trip, so one ulp moves the digest.
- Not covered, and said in the rustdoc: unregistered runtime state (a mind's run, tokens, slots), tile layers and kept area records. The lines read the World as it stands and refuse nothing a capture refuses.

It is public because the umbrella's tests and the kit's cannot reach the registry (A7), and a game's own determinism test wants the same call.

### 2.3 Recipe digests and the pool switch

- `recipe()` returns a `Recipe`: a wrapper that derefs to `Harness`, knows its key and checks its World's `state_digest` when it drops, unless the thread is panicking. The 15 helpers that return a `Harness` return a `Recipe`, and so does `saves.rs`'s `arpg_run` outside the folder (A8); calls that borrow keep compiling by deref, `kit.rs`'s two among them.
- The key is the test's path after `kit_recipes::` and the ordinal of the `recipe()` call on that thread, `rpg::the_night_warden_talks#0`. The ordinal is a `thread_local` counter in the test module. A thread with no `kit_recipes::` name checks nothing.
- `crates/tungsten/tests/fixtures/kit/digests.txt` holds a line a key, `<key> <16 hex>`, sorted. Every recipe is pinned, the older ones too: one mechanism, and 8.11's shared costs run under them (Q5).
- `TUNGSTEN_KIT_DIGESTS`: unset checks; `write` rewrites the key's line under `File::lock` on the pin file, so nextest's processes and `cargo test`'s threads both write whole lines; `off` skips. A mismatch panics with `recipe digest moved: <key> <pinned> -> <now>` and the rewrite command; a key with no line panics with `recipe digest missing: <key>`.
- `the_pins_name_recipes_that_exist` reads the six genre files', `coverage.rs`'s and `determinism.rs`'s text and fails on a pin whose test is gone, so a renamed recipe leaves no stale line.
- A value that is not a function of the run (a wall-clock reading, an order a `HashMap` gave) cannot be pinned. Step 3 writes the pins three times; a key that differs between writes is a finding (rank R2 when a save holds the value), and until its fix the component or resource is left out of that key's digest by name in `digests.rs`, each exemption with its finding.
- `TUNGSTEN_KIT_RECIPE_WORKERS=<n>` makes `recipe()` insert `SystemWorkers::forced(n, 1)`, as the herd scene's test does. The suite then passes on the same pins, which is the pool against serial for every recipe. A recipe that asserts the pool's own counts builds its harness with the pool it names; Step 3 lists each.
- `docs/validation.md` gains a paragraph under its matrix: the three variables, the rewrite command, and the rule that a commit which moves a pin lists the moved keys.

### 2.4 The kit's differential tests

A new `kit/tests/sim_differential.rs`, the module `sim::differential`. Each test compares two Worlds' `state_lines` for named components and resources as text, so a failure prints the first differing line. Each sim scenario runs at the default budget and at `with_budget(1)` (A2). Three rules keep a comparison fair:

- **Identity.** A line is compared under its entity's save ID (`D-222`'s stable identity), never its handle: a restore gives other entities and a recycled slot another generation (`core/save/world.rs:541`, `core/ecs/entity.rs:78`). Every compared entity is saved, and a named component on an unsaved one fails the test. Each round trip restores into a rig that first spawned and despawned eight entities, so its handles differ from the kept World's.
- **Settled.** Both Worlds are settled (`settle_all`, `kit/sim/pass.rs:1770`) at the same clock before their lines are read: at a budget of 1 the live pass leaves due holders waiting by design (`kit/sim/pass.rs:2047`), and `kit/tests/sim_pass.rs:494` settles before its own comparison. A capture is taken unsettled, so RTa at a budget of 1 is the test that a save keeps a waiting holder's state.
- **Sensitive.** A third World with one input nudged by an ulp must differ.

**The hamlet** (both steps): each holder and space named (`save::name`), so each has an authored save ID; no minds; at least four holders in two spaces, one with occupant statuses and one bare; a contributor whose `while` follows `time.night`; a dynamic of each kind (`rate`, `toward`, `approach`) with a band chain; a sited sim status whose `at` is drawn; weather of three states across a season's boundary; a bag of food with stages. Its calendar's ratio makes three world days at most 20,000 fixed steps.

- **SK, a skip against its ticks:** three days lived against one `skip` from the same start, equal on `sim`, `stats`, `effects`, `inventory`, the clock and the weather history. Minded holders stay out: abstract mode differs from live by design (A3), and their skip is held by `kit/tests/sim_activity.rs`'s tables and `kit/tests/sim_skip.rs:344`.
- **RTa, a capture into a fresh World:** the hamlet. At a step inside a span and at a step on an event's millisecond, `capture_world`, to text, parsed, `restore_world` into a fresh rig; both Worlds run on a day; equal on the same lines.
- **RTb, through rows:** an area with a population group and a resident, each with a sim status mid-band, in two variants, unminded and minded. Kept run: demoted at its unload, a day away, promoted and caught up at its load. Round trip: the same with a capture into a fresh World while the members are rows, and again a step after promotion. Equal on the members' lines and the population's and residents' resources. A13's unsaved tie counter is what the minded variant tests.
- **RTc, draws after a load:** after a capture into a fresh World, the next hit-site draw, the next spread draw and the next loot roll equal the kept World's, in a rig with `CuesPlugin` and in one with none of A13's three registering plugins.

A test that fails on base lands with `#[ignore = "kit-debug-pass <ID>"]` and a Findings row; Steps 4 and 5 fix nothing.

### 2.5 Slices

Read whole means every line; lines are at `2a263ff5`. In an older file a reader takes the hunks `git diff 48febc23 HEAD -- <file>` shows for its systems, with the function round each. `kit/ai/mod.rs` and `kit/story/mod.rs` ride with J and A.

| ID | Slice | Read whole | Lines | Older files' hunks | Contract | Group |
| --- | --- | --- | --- | --- | --- | --- |
| A | Story | `kit/story/{condition,dialogue,quests,runner,say}.rs`, `kit/overlap/interact.rs`, `tungsten/story.rs` | 5,536 | `kit/react/cues.rs` (story actions) | `D-315` | 1 |
| B | Items and shops | `kit/items/*.rs`, `tungsten/items.rs` | 6,881 | `kit/damage/effects.rs` (worn statuses), `kit/overlap/pickup.rs`, `kit/react/cues.rs` (item actions) | `D-317`; `D-330`'s stocks and spoiling; `D-332`'s saved items | 1 |
| C | Stats and lines | `kit/foundation/{stats,lines}.rs` | 4,777 | `kit/damage/pipeline.rs`, `kit/foundation/explain.rs` | `D-173`, `D-238`; `D-319`'s stat IDs; `D-331`'s `per` lines | 2 |
| D | Sim time | `kit/sim/{pass,clock,skip,weather,outputs,explain,mod}.rs`, `kit/foundation/spans.rs`, `tungsten/sim.rs` | 6,302 | `kit/damage/effects.rs` (sim statuses), `kit/chemistry/{outputs,queue}.rs` | `D-319` | 3 |
| E | Sim people | `kit/sim/{spaces,body,residents,population,tiers}.rs` | 4,637 | none | `D-319` (spaces, sites), `D-320` and `D-322` (residents), `D-330` (population, tiers) | 3 |
| F | Cutscenes, travel and areas | `kit/story/{cutscene,travel}.rs`, `tungsten/areas.rs` | 2,972 | `core/save/world.rs`, `core/save/area.rs`, `core/assets/room/spawn.rs` (unload, slices, taken entities), `kit/chemistry/tiles.rs` | `D-320` | 1 |
| G | Living world | `kit/sim/{activity,hauling,construction,storyteller}.rs` | 3,352 | the abstract-mode paths of `kit/ai/{smart,mind,behaviour}.rs` | `D-330` | 3 |
| H | Navigation | `kit/nav/*.rs` | 5,380 | `kit/motion/{platformer,top_down}.rs` | `D-322`; `D-335`'s links | 4 |
| I | Perception and the index | `kit/ai/{perception,noise,neighbours,detail,influence,threat}.rs` | 4,310 | none | `D-322`, `D-328`, `D-329` | 4 |
| J | Minds and squads | `kit/ai/{mind,behaviour,choice,smart,cover,squad}.rs` | 7,272 | none | `D-325` | 5 |
| K | Patterns, slots and tokens | `kit/ai/{pattern,context,slots,tokens}.rs` | 5,250 | `kit/motion/target.rs` | `D-328`; `D-329`'s tokens | 5 |
| L | Relations and encounters | `kit/ai/{relations,meetings,acts,agent}.rs` | 2,833 | `kit/story/condition.rs` (stance conditions), `kit/react/cues.rs` (its actions), `kit/intent/aim.rs` | `D-329` | 5 |
| M | Weapons and payloads | `kit/intent/{volley,weapon}.rs`, `kit/overlap/family.rs`, `kit/lifecycle/{waves,hit_stop}.rs` | 3,559 | `kit/intent/ability.rs`, `kit/overlap/projectile.rs`, `kit/intent/action_input.rs` | `D-327` | 6 |
| N | Skills and passives | `kit/build/{passives,supports,explain,mod}.rs`, `kit/intent/sheet.rs` | 4,772 | `kit/intent/ability.rs` (links, use time) | `D-331` | 2 |
| O | Rolled items and monsters | `kit/build/{itemgen,rarities,uniques,monsters,handlers}.rs` | 2,624 | `kit/items/{item,base,affix}.rs` (rolls, saved form), `kit/react/level.rs`, `kit/react/cues.rs` (`roll_item`) | `D-332` | 2 |
| P | The view, floors and art points | `core/floors.rs`, `kit/present/at_point.rs`, `kit/transform/points.rs` | 1,127 | the kit hunks of `374232d0^..f5566bef` and `3da9ff8d^..3b19a924` and of `1ee891a3`, `92256587`, `c3cc7e23` | `D-333`, `D-335`, `D-337` (Q2) | 6 |
| Q | Seams, two readers | by excerpt: Q1 reads S1 and S2's entry points, Q2 S3 and S4's (§2.6) | about 3,000 each | none | the decisions §2.6 names | 7 |

Out of every slice: the umbrella's `screens/popup.rs` and `view_overlay.rs` and core's `ui/field.rs` and `ui/reveal.rs` (UI and the editor's view, not kit systems), and the kit's older files' lines that no Phase 8 plan touched.

### 2.6 Lenses and seams

| # | Lens or seam | The question | Where it starts |
| --- | --- | --- | --- |
| L1 | Seeded rolls through a save | Does every draw after a load equal the kept run's? Where does each stream's state live? | A13; `kit/foundation/rng.rs:75`; `kit/build/itemgen.rs:157-182`, `kit/build/monsters.rs:573-619`, `kit/sim/pass.rs:1651`, `kit/sim/weather.rs:320-347`, `kit/sim/storyteller.rs:632-678` |
| L2 | A round trip against a straight run, across demotion, catch-up and promotion | Is anything the kept run keeps lost, doubled or re-keyed by a capture into a fresh World at each stage? | `kit/sim/population.rs:811`, `:889`, `:953`, `:1051`; `kit/sim/residents.rs:637`, `:674`, `:750`; `kit/sim/activity.rs:579-651`; `kit/sim/tiers.rs:136-243`; `kit/ai/detail.rs:151-521`; each module's restore hook |
| L3 | A skip against the ticks it skips | For each value a skip advances, is it the value the lived steps give, in the pass's order? What does a skip not run, and does anything read stale for it after? | `kit/sim/skip.rs:99-297`; `kit/sim/activity.rs:166-480`; `kit/sim/clock.rs:926-933`; `kit/sim/construction.rs:477-503` |
| L4 | Order within a phase | Does each system's declared edge match the order its decision states, or does registration order hold it by accident? | A11, N2; `kit/foundation/phases.rs:90-161`; each plugin's `before`/`after` lines |
| L5 | Bounds and caps | At each named cap, one under, at and one over: a refusal with its message, or a silent truncation, an overflow, an index past the end? | the `MOST_*`, `MAX_*` and budget constants at each file's head; `kit/sim/mod.rs:165-172` |
| L6 | The documented resolution order against the code | Read the documented order as a list, then the function: same steps, same order, same rounding? | `kit/foundation/stats.rs:200-206`, `kit/foundation/lines.rs:9-20`; `kit/damage/pipeline.rs:135-185`; `kit/intent/sheet.rs:1258-1264`, `:1964-2079`; `kit/build/itemgen.rs:130-155`; `kit/ai/mind.rs:1238-1270`, `:1934-1983`; `kit/ai/perception.rs:186-210`; `kit/ai/relations.rs:604-614`; `kit/ai/tokens.rs:767-774` |
| L7 | `explain` against what resolved | Does each record print the value the resolver used, by the same path, or a second computation that can drift? | `kit/build/explain.rs:110`, `:244`, `:415`; `kit/sim/explain.rs:85`, `:306`; `kit/ai/choice.rs:229`; `kit/ai/pattern.rs:2105`; `kit/foundation/explain.rs:218-249` |
| L8 | References a death or an unload leaves | For each stored `Entity`: who clears it, when, and what reads it in between? | A12; `kit/ai/perception.rs:84`, `:235`; `kit/ai/squad.rs:198-231`; `kit/ai/acts.rs:125-155`; `kit/sim/hauling.rs:272-291`; `kit/build/handlers.rs:64-66`, `:210`; `kit/story/cutscene.rs:841-868` |
| S1 | Worn items under modifiers | An equip, an unequip and a slot-to-slot move on a holder with sim state between events: settled before, marked after, lines under the right source, the same after a restore? | `kit/items/inventory.rs:579-716`, `:803`, `:852`, `:869`; `kit/damage/effects.rs:2677`, `:4546-4694`; `kit/build/passives.rs:575-651`; `kit/build/monsters.rs:702`; N3 |
| S2 | The world clock under the sim clock and schedules | One world time for every reader: a schedule block, a phase, a behaviour's hours wait, a cutscene's clock step, an item's `made`, at a speed and across a skip | `kit/sim/clock.rs:636-933`; `kit/sim/residents.rs:242-569`, `:881`; `kit/ai/mind.rs:963-975`, `:1602-1606`; `kit/ai/behaviour.rs:845-865`; `kit/story/cutscene.rs:1186-1210`; `kit/items/item.rs:633-705`; N6 |
| S3 | Reservations at a death, a despawn or an unload | For places, `using` statuses, work lines, hauls, deliveries and meetings: the release at each of the three exits, and the step between the exit and the release | A12; `kit/ai/smart.rs:1022-1773`; `kit/sim/hauling.rs:530-811`; `kit/sim/construction.rs:495-525`; `kit/ai/meetings.rs:342-533`; `kit/lifecycle/ended.rs:43-130`; `core/assets/room/spawn.rs:745` |
| S4 | Attack tokens and surround slots at a death or a despawn | A holder's and a target's exit mid-attack and mid-ring: who gets the token or the slot, and when | `kit/ai/tokens.rs:434-853`; `kit/ai/slots.rs:378-694`; `kit/ai/behaviour.rs:553-583`, `:651-675`; `kit/ai/pattern.rs:1887-2018` |

Every system reader takes L4 to L6 and L8; D, E and G lead with L1 to L3; B, O and M with L1; C, N and O with L6 and L7; J, K and L add L7. The seeds go to their slices: N1 and N4 to D; N2 to J; N3 to Q1; N5 to E; N6 to F; A13 to J, K and M; A12 to Q2; A15's three rows to B, B and F, straight to verification (Q6).

### 2.7 The reader's brief

One fresh general-purpose subagent a slice, on the session's model and effort, four at a time (read-only, so they share the tree), Q's two last with every seam note. The brief, filled from §2.5 and §2.6 and nothing else:

```text
You are one reader of Tungsten's kit debug pass, slice <ID> of docs/plans/kit-debug-pass.md.
Read-only: no edits, no cargo, no git writes. Read that plan's sections 2.5 and 2.6 first.

Find behaviour defects: code that does what its contract forbids, or fails to do what it promises.
The contract, in order: the decisions <IDs> (rg -n '^## D-NNN' DECISIONS.md, then that entry only),
a module's //! and item docs, then the tests' names.

Read whole, in at most three reads a file: <files>.
In <older files>: the hunks `git diff 48febc23 HEAD -- <file>` shows for your systems, and the
function round each. Follow a call into other code only when a finding depends on it.
Lenses, in this order: <lenses>. Questions the survey left you: <seeds>.
Recorded already, a finding only where the code contradicts the row: docs/known-issues.md <lines>.
Not findings: style, naming, speed, a missing feature, a recorded limit, a missing test with no
wrong behaviour behind it.

Return three lists and nothing else.
1. Findings, at most 12, worst first. Each: place (file:line); lens; rank (R1 wrong in ordinary
   play, R2 wrong through a save, a load, an unload, a skip or at a cap, R3 a doc or an explain
   output that contradicts right code); the claim in one sentence; the contract (a decision's ID
   and its words, or a doc's file:line); the trigger (the smallest setup, the action, what the
   contract expects, what the code does); the test file a repro belongs in; your confidence and
   what you did not check.
2. Seam notes, at most 3: a suspicion that crosses into another slice's files, both places named.
3. Read list: each file and the line ranges you read.
```

A report whose read list misses a whole-read file, or with more than 12 findings, goes back once. The main session merges the reports into Findings: one row a defect, the slices that saw it named, IDs `<slice><n>`, the differential tests' as `SK-<n>` and `RT-<n>`.

### 2.8 Verify and fix

**Verify.** One fresh subagent a slice with findings, one at a time, since each builds in the one tree. It gets the Findings rows as written, not the reader's report:

```text
You verify findings of Tungsten's kit debug pass; you did not write them. For each row below,
read the place and the contract it cites, then give one verdict:
- confirmed: one test that fails for the claimed reason, named for what should hold, appended to
  the test file the row names; run `cargo test -p <package> --locked <test name>` and quote its
  FAILED line and assertion message.
- refuted: the code or contract line that makes the claim wrong, quoted.
- unreproduced: what you tried; leave no test behind.
Edit test files only (crates/*/src/tests/, examples/03_fixtures/tests/). Never a source file, a
pin or a doc. Fix nothing. Return per row: the verdict, the test's name and file, the quoted
output, and whether the trigger was as the row said.
```

The main session then reads each new test against the contract its row cites. A test that asserts something the contract does not say is rewritten or its finding becomes unreproduced. Each confirmed test is then ignored under its ID, `#[ignore = "kit-debug-pass <ID>"]`, as §2.4's are, so every commit of the step is green; a fix's commit removes its own ignore.

**Fix**, a confirmed finding at a time, worst rank first:

1. The smallest source change that passes the verifier's test.
2. `cargo test -p <package> --locked <the module's filter>` and `cargo test -p tungsten --locked --lib kit_recipes`. Each moved pin is listed with the reason the fix moves it, then rewritten (`TUNGSTEN_KIT_DIGESTS=write`). A moved key the fix does not explain undoes the fix.
3. `cargo fmt --all -- --check`, `cargo clippy -p <package> --all-targets --locked -- -D warnings`, then `/code-review medium` on the diff, each of its findings fixed or answered in the Findings row.
4. One commit, `fix(kit): <what now holds>` (`fix(core)` for a core hunk file, `docs(kit)` for an R3), pushed.

**Park** a confirmed finding, its test kept with `#[ignore = "known issue: <the row's first words>"]` and a row in known issues' open findings, when its fix: needs a migration step or changes what a saved field means (a new field that old saves load by `#[serde(default)]` is a fix); changes or removes a public signature (an added item is a fix, with `just api`); moves a must-not-move of §5; contradicts a decision's text, or shows the decision wrong (both readings go in the row); passes 150 changed source lines or leaves its group's files; or fails twice. A parked `SK-` or `RT-` finding splits its test: the lines or cases its defect moves go to the ignored test its known-issues row names, and the rest stays an active comparison, so each family keeps a passing test for 8.11.

**Unreproduced** findings go to ROADMAP's Later, one line a slice naming each with its place. **Refuted** ones keep their Findings row and nothing else.

### 2.9 Budget

`D-318` has the plan state its share and a stop line. The share is 100M weighted units, about 13 % of a week at A17's rate, this session included; `python3 -B scripts/asset-session.py --plan kit-debug-pass` sums it and every evidence row quotes the total.

| Part | Units |
| --- | --- |
| Writing: this session, its three surveys, the critique's fixes | 6M |
| Steps 1 to 5 | 22M |
| Step 6: 18 readers, 2.2M each on average | 40M |
| Steps 7 to 13: verifiers 8M, fixes 18M | 26M |
| Step 14 | 6M |

The lines, read before each of Steps 7 to 13:

- A reader over 4M: the briefs not yet sent drop to "at most 8 findings" and "two reads a file". No slice is skipped.
- At 80M: a group not yet started is verified and its confirmed findings parked, none fixed.
- At 92M: straight to Step 14; findings not yet verified go to Later as read and unverified, by slice.

## 3. Steps

Every code step's commit follows `/code-review medium` on its diff and `cargo fmt --all -- --check` → exit 0. A test filter's result is its `test result:` line with the passed count, never the exit code alone.

### Step 1: Base and scale probe

- **Files:** this plan
- **Change:** `status: in progress`. With no source change, run `just check`, then `just smoke`. A smoke row that fails or panics is a finding (`S-<n>`, with its row and log line) for the group that owns the system, not fixed here.
- **Done-when:** `just check` → exit 0, nextest's summary line quoted; `cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok`, the passed count quoted as the base; `just smoke` → exit 0 with `Benchmarks passed: 62/62` quoted, or each failing row in Findings; `python3 -B scripts/asset-session.py --plan kit-debug-pass` → exit 0, the total quoted.
- **Commit:** `docs(plans): start the kit debug pass on its base`
- **Moves:** none

### Step 2: State lines and a digest in core

- **Files:** `crates/tungsten-core/src/save/state.rs` (new), `crates/tungsten-core/src/save.rs`, `crates/tungsten-core/src/tests/save/state_lines.rs` (new), `crates/tungsten-core/src/tests/save.rs`, `api/tungsten-core.txt`, `api/tungsten.txt`
- **Change:** §2.2, with five tests in a module named `state_lines`: an unsaved spawn's and a saved spawn's registered components both give lines, the saved one's with its save ID, where `capture_world` writes the unsaved one nothing; entities by index, names sorted, resources last; two Worlds built alike digest alike and one `f32` an ulp apart does not; a reference is written by its target's save ID when the target is saved and by its index when not; a `capture_as` form is the one written. Then `just api`.
- **Done-when:** `cargo test -p tungsten-core --locked state_lines::` → `5 passed; 0 failed`; `rg -c 'pub fn tungsten_core::save::state_(lines|digest)' api/tungsten-core.txt` → 2; `just api-check` → exit 0; `just check` → exit 0.
- **Commit:** `feat(core): state lines and a digest of a world's registered values`
- **Moves:** `api/tungsten-core.txt`, and `api/tungsten.txt` if the umbrella's surface lists them

### Step 3: Recipe digests and the pool switch

- **Files:** `crates/tungsten/src/tests/kit_recipes/digests.rs` (new), `crates/tungsten/src/tests/kit_recipes/{mod,arpg,coverage,determinism,platformer,rpg,shooter,sim,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt` (new), `crates/tungsten/src/tests/saves.rs`, `docs/validation.md`
- **Change:** §2.3; in `saves.rs` only `arpg_run`'s return type and its import. Write the pins three times under `cargo test` and once under nextest, keeping each copy under `target/kit-debug-pass/pins/`; a key that differs between copies becomes a finding and an exemption.
- **Done-when:**
  - `cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok`, Step 1's count plus one.
  - `cmp` of each of the four written copies against the first → exit 0, or each differing key in Findings with its exemption.
  - With one pin's last digit changed by hand, its test alone → `FAILED` with `recipe digest moved: <that key>`; with its line removed → `recipe digest missing: <that key>`; restored → `ok`.
  - `TUNGSTEN_KIT_RECIPE_WORKERS=4 cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok` with the same count; each recipe that names its own pool listed.
  - `rtk proxy wc -l crates/tungsten/tests/fixtures/kit/digests.txt` → at least 378, the count quoted.
  - `just check` → exit 0; `just repo-check` → exit 0.
- **Commit:** `test(kit): pin every recipe's digest and run the suite on the pool`
- **Moves:** none; `KIT_RECIPES_HASH` and `SIM_RECIPES_HASH` hold

### Step 4: A skip against its ticks

- **Files:** `crates/tungsten-kit/src/tests/sim_differential.rs` (new), `crates/tungsten-kit/src/sim/mod.rs`
- **Change:** §2.4's hamlet and SK, as two tests, one a budget, each with its sensitivity check.
- **Done-when:** `cargo test -p tungsten-kit --locked sim::differential` → `test result: ok`, 2 passed or ignored, each ignored one in Findings with the first differing line; the lived run's step count quoted, at most 20,000; the two tests' wall time quoted, and past 30 s together in a debug build the calendar's ratio is coarsened before the commit; `just check` → exit 0.
- **Commit:** `test(kit): three days skipped against three days lived`
- **Moves:** none

### Step 5: A round trip against a straight run

- **Files:** `crates/tungsten-kit/src/tests/sim_differential.rs`
- **Change:** §2.4's RTa at both budgets, RTb's two variants at both budgets and RTc's two rigs, each with its sensitivity check.
- **Done-when:** `cargo test -p tungsten-kit --locked sim::differential` → `test result: ok`; the row maps each of the eight cases (RTa at two budgets, RTb's two variants at two budgets, RTc's two rigs) to its test and result, each ignored one in Findings with the first differing line; `just check` → exit 0. The push of this commit starts the CI run Step 6 reads.
- **Commit:** `test(kit): a save's round trip against a straight run, through rows`
- **Moves:** none

### Step 6: Every slice read once

- **Files:** this plan; on Q4's fallback `.github/workflows/ci.yml` and `docs/known-issues.md`
- **Change:** §2.7: waves A to D, E to H, I to L, M to P, then Q1 and Q2 with the seam notes. After the first wave, the spend. Merge into Findings; rank; set Steps 7 to 13's order. Nothing is pushed while the readers run, so CI's run on Step 5's commit ends: read it.
- **Done-when:**
  - 18 reports in, each read list covering its whole-read files; a slice with no finding says so in the evidence row, with each slice's finding count.
  - CI ran the recipes on both platforms: `gh run list --branch 0.123 --workflow CI --limit 1 --json databaseId,headSha,status,conclusion` → the run on Step 5's commit, `completed`; `gh run view <id> --json jobs --jq '.jobs[].steps[] | select(.name == "Format, strict clippy, tests (incl. doctests)" or .name == "Tests (dev profile)") | .name + ": " + .conclusion'` → two lines, quoted.
    - Both `success`: the pins hold on both platforms.
    - A `failure`: its log saved to `target/kit-debug-pass/ci.log` (`gh run view <id> --log-failed`); `rg -c 'kit_recipes::' target/kit-debug-pass/ci.log` → at least 1, so the recipes ran; `rg -n 'recipe digest' target/kit-debug-pass/ci.log` quoted. On a hit Q4's fallback lands as its own `ci:` commit and the row names the job and the keys; any other failing test is named in the row and left.
    - Any other conclusion, a missing line, or a failed log with no `kit_recipes::` line: the recipes did not run there. `gh run rerun <id> --failed` once and the read repeated before this step's push, which would cancel it; still not run, the row says the pins are unread on that platform and Follow-ups names the release's CI wait (`D-232`) as their first read there.
  - `just repo-check` → exit 0; the spend quoted.
- **Commit:** `docs(plans): the kit debug pass's findings from its readers`
- **Moves:** none

### Step 7: Verify and fix group 1 (A, B, F)

- **Files:** group 1's files of §2.5 and their tests; `docs/known-issues.md`, `ROADMAP.md`
- **Change:** §2.8 for the group's findings, A15's three rows among them.
- **Done-when:** every finding of the group has a verdict and an outcome in Findings: fixed with its commit and the verifier's quoted `FAILED` line, parked with its known-issues row and ignored test, unreproduced with its Later line, or refuted with the quoted line; `rg -n 'kit-debug-pass' crates examples` → only ignores whose IDs belong to groups not yet run, quoted; `just check` → exit 0; the spend quoted.
- **Commit:** a `fix` or `docs` commit a finding, then `docs(plans): the kit debug pass's group 1`
- **Moves:** §5's may-move pins, each with its reason in the row

### Step 8: Verify and fix group 2 (C, N, O)

As Step 7, for group 2; its last commit `docs(plans): the kit debug pass's group 2`.

### Step 9: Verify and fix group 3 (D, E, G)

As Step 7, for group 3 and the `SK-` and `RT-` findings; its last commit `docs(plans): the kit debug pass's group 3`.

### Step 10: Verify and fix group 4 (H, I)

As Step 7, for group 4; its last commit `docs(plans): the kit debug pass's group 4`.

### Step 11: Verify and fix group 5 (J, K, L)

As Step 7, for group 5; its last commit `docs(plans): the kit debug pass's group 5`.

### Step 12: Verify and fix group 6 (M, P)

As Step 7, for group 6; its last commit `docs(plans): the kit debug pass's group 6`.

### Step 13: Verify and fix group 7 (Q)

As Step 7, for the seams' findings, whose files are the entry points §2.6 lists for S1 to S4; its last commit `docs(plans): the kit debug pass's group 7`.

### Step 14: Close

- **Files:** `DECISIONS.md`, `docs/DECISION_INDEX.md`, `ROADMAP.md`, `docs/known-issues.md`, this plan (deleted)
- **Change:** One decision, at the next free ID, by the tungsten-decision skill: `save::state_lines` and `state_digest`; the recipe pins, their three variables and the rule that a commit lists the keys it moves; the kit's differential tests; the counts fixed, parked, unreproduced and refuted; and what 8.11 cannot read digest-equal from, each ignored differential test and each digest exemption by name. A differential test still ignored under its ID is first split as §2.8's park splits one. Known issues: `KI:128`'s "for 8.10" clause and `KI:96` and `KI:16` rewritten to their outcomes. ROADMAP: the Now line's tail to "`kit-debug-pass`, 8.10's plan, landed (the decision's ID), closing 8.10; 8.11, the kit perf pass, is next to plan", with "at its stop line, <n> findings unverified in Later" in the brackets when §2.9's 92M line ended the pass; Q3's two Later lines reworded without "for 8.10". The plan deleted with its ROADMAP link; Now keeps its bare name, as it keeps every landed plan's.
- **Done-when:** `just check` → exit 0, the summary line quoted with the `kit_recipes` and `sim::differential` counts; `just smoke` → exit 0, `Benchmarks passed: 62/62` and each Phase 8 scene's section quoted, which with `sanctum`'s, `barrow`'s and `house`'s headless demo scripts inside `just check` is the demo; the oracle's four families active: `cargo test -p tungsten-kit --locked sim::differential` → `test result: ok`, the row naming a passed test for each of SK, RTa, RTb and RTc, and `TUNGSTEN_KIT_RECIPE_WORKERS=4 cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok` with Step 3's count; `just api-check` → exit 0; `just repo-check` → exit 0; `rg -q 'kit-debug-pass' crates examples; test $? -eq 1` → exit 0, an ignore left under its ID reworded to its known-issues row first; `rg -q 'plans/kit-debug-pass' docs ROADMAP.md; test $? -eq 1` → exit 0; `git diff --check` → exit 0; the spend → at most 100M, quoted.
- **Ends with:** the commits, the evidence, the fixed and parked lists, what the owner should try (`just smoke`'s scenes; a moved-pin failure by hand), and 8.11's plan prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | The pass's share of the week | 100M weighted units, about 13 % at 7.6M a percent, one point over `D-334`'s per-plan 12 %: 18 readers are 40M of it. The owner lowers it by editing §2.9 before the run; the lines scale with it |
| Q2 | 8.3's kit additions (`at_point`, body points, hit areas from the art, 870 lines) are Phase 8 kit code the 8.10 row does not list | In, as part of slice P: 8.4 uses them first, and they add one reader's hunks, not a reader |
| Q3 | The two Later lines that name 8.10 (A18) | Out: neither is in the row. The mutants trial stays in Later; nextest already hides the logs a capturing logger would. The close rewords both lines |
| Q4 | A pin that differs on a CI platform (A9) | Pins are checked everywhere, as the two hashes are. On a mismatch the differing job sets `TUNGSTEN_KIT_DIGESTS=off` in `ci.yml`, with a known-issues row naming the platform and the keys; local runs and the other job keep the check |
| Q5 | Pins for every recipe or Phase 8's 178 alone | Every recipe: one mechanism with no list to keep, and 8.11's shared costs (condition reads, modifier resolution) run under the older recipes too |
| Q6 | A15's three recorded defects | Taken as findings, straight to verification: each names its next work, and the `lay` fix (a saved spawn) is additive |
| Q7 | A finding whose fix a decision's text forbids, or that shows the decision's text wrong | Parked with both readings; no decision is amended by this pass |
| Q8 | Steps 7 to 13 run out of number order | Yes, by the groups' worst rank after Step 6, so the budget's lines cut the least severe work |

## 5. Invariants

- **May move, each with the fix and reason in its evidence row:** lines of `crates/tungsten/tests/fixtures/kit/digests.txt`; `KIT_RECIPES_HASH` and `SIM_RECIPES_HASH`; 02's guard pins under `examples/02_bench/src/tests/guards/`; `KIT_FIXED_UPDATE` in `crates/tungsten/src/tests/kit.rs` and `SCHEDULE` in `templates/basic/tests/game/sample.rs`, together, by an order fix; `api/tungsten-core.txt` and `api/tungsten.txt` by Step 2; `api/tungsten-kit.txt` and `api/tungsten-kit-components.txt` by a fix's added item, with the template's `AGENTS.md` if `just repo-check` then asks.
- **Must not move:** 01's tests and its `pit.json` and `play.json` guards; the template's tests but `SCHEDULE`; core's physics hashes and its save and ECS oracles; every reference image; an existing saved field's name, meaning or version; a public signature; any decision's text. A fix that would move one is parked (§2.8).

## 6. Stop conditions

- A done-when check fails in Steps 2 to 6: Steps 2 to 5 are the oracle `D-318` keeps for 8.11 and Step 6 is the audit itself, so none is skipped. The check is worked in the step; failing a second time, the plan stops and reports.
- A done-when check fails in Steps 7 to 13: the step's uncommitted files are restored from the last commit, the step is marked skipped with its reason and the next runs, each independent of the others. Its confirmed findings are parked and the rest go to Later as read and unverified, by slice.
- A group's closing `just check` fails on a fix already committed: the commit its failing test names is reverted (`git revert`, a commit of its own) and its finding parked. That is not a step stop.
- Step 1's `just check` fails: the plan stops and reports; the base is not the pass's to fix.
- §2.9's lines, read before each of Steps 7 to 13.
- A fix moves a pin it does not explain, moves a must-not-move, or fails twice: the fix is undone (`git show HEAD:<path> > <path>`) and its finding parked. That is not a step stop.
- A verifier edits a file that is not a test: its edits are restored and the slice verified again once; a second time, the slice's findings are verified in the main session.
- A reader's report still misses a whole-read file after its one return: the main session sends a new reader for the missing files alone.
- `df -h .` shows under 15 GB free before a build: `just clean-target --apply` first.
- `just status` shows another session writing in the tree: nothing that writes until it ends.

## 7. Critique

Round 1: gpt-6-astra through the critique skill, 2026-12-08, reading the working tree at `2a263ff5` with the plan uncommitted. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 4000), 360.1 s, tokens in 909336 (cached 854656), out 6893 (reasoning 2853), commands 13, output 147 KB (largest 26.2 KB), usage 5h 0% → 77%, week 78% → 90%`. Six findings, all medium, all accepted at least in part.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | The fallbacks can close 8.10 without its oracle: §6 let Steps 7 to 13 run with Steps 3 to 5 skipped, and a parked differential test stays ignored for good | `DECISIONS.md:5054-5055`: the differential tests "stay" and 8.11's changes are "checked by 8.10's differential tests" | Holds | §6: Steps 2 to 6 are never skipped, a second failure stops the plan. §2.8: a parked `SK-` or `RT-` finding splits its test so each family keeps an active one. Step 14 and the header's done-when check the four families; the decision names what 8.11 cannot read; Now's text marks a close at the stop line |
| 2 | `recipe()` returning `Recipe` breaks `arpg_run`, outside Step 3's files | `crates/tungsten/src/tests/saves.rs:489-502` returns `(Harness, Entity, Entity)`; `crates/tungsten/src/tests/kit.rs:1909`, `:4234` hold a local and borrow | Holds for `saves.rs`; `kit.rs` compiles by deref | A8, §2.3 and Step 3's files gain `saves.rs`, its change `arpg_run`'s return type and import |
| 3 | Lines compared by entity handle fail a correct round trip: a restore gives other entities | `crates/tungsten-core/src/save/world.rs:541`, `crates/tungsten-core/src/ecs/entity.rs:78-85`, `crates/tungsten-kit/src/sim/population.rs:975`; `Saved::id`, `crates/tungsten-core/src/save/id.rs:81` | Holds | §2.2: a line carries its entity's save ID and a reference to a saved target is written by it; Step 2's tests say so. §2.4's identity rule: compared by save ID, every compared entity saved, the restore's rig with other handles on purpose |
| 4 | At a budget of 1 the lived run leaves due holders waiting, which a comparison would read as a defect | `crates/tungsten-kit/src/sim/pass.rs:2047-2049`, `:2098`; `crates/tungsten-kit/src/tests/sim_pass.rs:494` settles before comparing | Holds | §2.4's settled rule: both Worlds `settle_all` at one clock before the lines are read; captures stay unsettled, so RTa at a budget of 1 tests a waiting holder through a save |
| 5 | Step 6's CI check passes when a job never reached its tests | `.github/workflows/ci.yml:56`, `:98-99`, `:146-148`; `justfile:36` runs the format check and lint before the tests | Holds | Step 6 reads each job's test step by name: `success`, or a `failure` whose log shows `kit_recipes::` lines; anything else is rerun once, then recorded as unread on that platform with a follow-up |
| 6 | Step 14's Now text holds the plan's name and its check forbade the name in `ROADMAP.md` | Step 14 as written; `ROADMAP.md:7` keeps each landed plan's bare name | Holds; the writing session's last edit made it | The check is split: no `kit-debug-pass` under `crates` and `examples`, no `plans/kit-debug-pass` link in `docs` and `ROADMAP.md` |

Checking these also showed a group's closing `just check` could fail on a fix already committed, with no rule: §6 gained the revert.

Round 2, due because round 1 changed done-when checks and a stop condition: not run. Started at 77 % of the 5-hour window as the owner's rule has it, it died after 11 commands with no finding: `critique: codex exec failed (exit 1, usage limit reached)`, usage 5h 77% → 100%, week 90% → 93%. The window resets 2026-12-09 04:20 AST. Round 1's changes are read by no critic: the run's first failed check there is the place to look.

## Findings

Ranks are §2.7's. Verdict: confirmed, refuted, unreproduced. Outcome: fixed (commit), parked (known-issues row), Later (line).

| ID | Slices | Lens | Rank | Place | Claim and contract | Trigger | Verdict | Outcome |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| SK-1 | D (met building Step 4's hamlet) | L3 | R1 | `kit/sim/pass.rs:567`, `:1088` (an event's re-read of its inputs) | A `toward` whose target is a `from` stat of a moving source arrives again every world millisecond once it reaches the target. `D-319`: a span is "`toward` linear then held", a `from` is "held between events", and "a holder whose input reads a moving coupled value takes a 15-world-minute grid at its phase" | A space whose `temperature` approaches a target; a holder with `felt` `from` the space's temperature, `warmth_target` `from` `felt` by a curve and `warmth` `toward` it. Step until `warmth` arrives. Expected: its next event on the 15-minute grid. Seen: `due == now + 1` after every step, 60,000 events a holder a step at a world minute a step, a debug step of 300 to 800 ms with three such holders. With the space's `approach` removed, or the target a plain stat, none. Repro belongs in `kit/tests/sim_pass.rs` | | |
| RT-1 | E (Step 5's RTa) | L2 | R2 | `kit/sim/spaces.rs:47-49`, `:594-623` | A contributor's lines stay on its space after a load: their source is `contrib:<entity index>`, a restore gives the contributor another index, and `contribute` reads and removes only the lines under the new one, so the saved line never comes off and a second goes on when the `while` passes again. `kit/sim/spaces.rs:237-241`, `:591-593`: "the lines whose `while` passes go on the space under its source, the rest come off" | The hamlet captured at 27 h with the hearth's lamp lit, restored into a hamlet in other handles (eight spawned and despawned first), both run on. Expected: the cottage's `temperature_target` loses its +14 when the lamp goes out. Seen 6 h on: kept `"temperature":{"base":12.541508674621582…}` with no modifier, loaded `"temperature":{"base":25.75168228149414…}` with `[["contrib:3",{"add":14.0}]]`; a day on, the lamp lit again: kept `[["contrib:3",{"add":14.0}]]`, loaded `[["contrib:3",{"add":14.0}],["contrib:4",{"add":14.0}]]`, the cottage at 22.27 against 8.27, and the first differing line Ada's `sim`: `"stat":"felt","t0":183600000,"x0":"8.26689426977428"` against `"x0":"22.26679679750815"`. With the capture at 30 h, the lamp out, the only differing line a day on is the cottage's `stats`, `contrib:3` against `contrib:4`. Tests: the four `a_capture_*_equals_the_run_it_left*` of `kit/tests/sim_differential.rs` | | |
| RT-2 | E (Step 5's RTb) | L2 | R2 | `kit/sim/population.rs:1051-1065`, `:1067-1090`; `core/save/world.rs:1224-1231`, `:2106-2110` | A save taken with an area's population members live, restored into a new run that has loaded the area, leaves that run's own members beside the save's: six live members for a group of three, two under each key. `restore_world` asks for "a World the game has spawned as a new run, its entities named and its areas loaded" and despawns only the named entities gone; the area's load hook generates and promotes the new run's rows, and the restore hook reads "a key both live and a row keeps the live one", nothing for two live. The kit's own test marks the area generated through the private field first (`kit/tests/sim_population.rs:531-534`: "Its own first load makes none") | The village with a group of three, entered, left for a day, entered again, a step, captured; a new run enters the village, then `restore_world`. Expected: three members, the save's. Seen: `member ids [("village.0.0", 0), ("village.0.0", 4), ("village.0.1", 1), ("village.0.1", 5), ("village.0.2", 2), ("village.0.2", 6)]`; the comparison stops at `two lines at (Some("member village.0.0"), "member"): two holders under one name`, the test's own panic and no differing line, since it cannot name one holder. Minded or not, both budgets. Tests: the four `a_second_save_into_a_run_in_the_village_equals_the_kept_run_*` | | |
| RT-3 | G, E (Step 5's RTb) | L2 | R2 | `kit/sim/activity.rs:605-615`; `kit/sim/population.rs:922-925` | An area entered after a restore runs its restored holders through a catch-up from the area's last departure, which the table keeps past the entry that ended it, though they were caught up before the save: a minded member is run again in abstract mode from a day before its state. `kit/sim/residents.rs:743-749`: the catch-up runs each holder "from its departure to now" and "a holder that never left is the live pass's"; `core/save/world.rs:1232-1234` keeps an area the World has not loaded "for `enter_area`" | RT-2's save (the area loaded at the capture, `population` still `"left":{"village":43800001}`), restored into a new run that has not loaded the village, which then enters it. Expected: the members as saved, then the kept run's lines six hours on. Seen, minded: `sim: Entity { index: 0, generation: 1 } changed before it settled (next 149190007, pending Some(130260001), now 44100000)` at `kit/sim/pass.rs:1832`, a `debug_assert!` with the catch-up's clock at 12:15 of the day before; no differing line, since the run panics first, and a release build was not tried. Unminded: equal to the kept run at both budgets (`a_second_save_entered_after_its_load_equals_the_kept_run_unminded*` pass). Tests: the two `a_second_save_entered_after_its_load_equals_the_kept_run_minded*` | | |
| RT-4 | M, E, O (Step 5's RTc; A13) | L1 | R2 | `kit/intent/volley.rs:871-872`, `kit/sim/body.rs:469-471`, `kit/build/itemgen.rs:157`, `kit/build/monsters.rs:620`, `kit/damage/pipeline.rs:339`, `:2028` (each inserts a default when none is there); `kit/lifecycle/cooldown.rs:334`, `kit/react/level.rs:906`, `kit/react/cues.rs:5085` (the only three that register it) | In a World with none of `CooldownPlugin`, `LevelPlugin` and `CuesPlugin`, a hit site's draw, a volley's spread and an item's roll insert a default `KitRng` that no save holds, so a load starts the stream over. `kit/foundation/rng.rs:45-47`: a save holds the generator's own state words, "so a load continues the stream where it stopped" | The kit's set without the three, the build's set and `BodyPlugin`; three site draws and a roll (five draws), a capture, a restore into a fresh World; then six site draws, a five-round spread volley and a roll in each. Expected: equal. Seen: kept `([4, 2, 4, 4, 3, 3], [998945781, 1015203042, 1022443412, 1023746333, 3169405251], "…\"rarity\":\"magic\",\"seed\":\"0xc093ae445223cd42\"…")`, loaded `([3, 2, 4, 3, 4, 3], [1013048023, 1024476191, 1025978609, 3137756903, 3167545271], "…\"rarity\":\"normal\",\"seed\":\"0xb09e504edba20c4e\"…")`. With the three plugins: equal (`…_with_the_stream_registered` passes). Test: `the_next_draws_equal_the_kept_runs_after_a_load_with_no_plugin_registering_the_stream` | | |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-09 | pass | Base `8316fdf0`, no source change. `just check` → exit 0, `Summary [  74.500s] 7005 tests run: 7005 passed, 25 skipped`. `cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok. 384 passed; 0 failed; 0 ignored; 0 measured; 1096 filtered out`: the base count is 384. `just smoke` → exit 0, `Benchmarks passed: 62/62`, every Phase 8 scene's section `1/1`; no `S-` finding. Spend `total: 9.27M weighted units over 3 sessions`, of 100M | `target/kit-debug-pass/logs/step1-{check,recipes,smoke}.log` |
| 2 | 2026-12-09 | pass | `cargo test -p tungsten-core --locked state_lines::` → `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1967 filtered out`. `rg -c 'pub fn tungsten_core::save::state_(lines\|digest)' api/tungsten-core.txt` → 2; `api/tungsten.txt` did not move. `just api-check` → exit 0. `just check` → exit 0, `Summary [  74.590s] 7010 tests run: 7010 passed, 25 skipped`. With the index sort removed, the order test → `FAILED`, then restored. A reference's text follows its form as ` refs {"key":[…]}`, a target `{"id":N}`, `{"entity":N}` or `{"gone":N}`. `/code-review medium`, three findings: a dead target read as the entity that took its slot (fixed: `{"gone":N}`, with its assert); NaN and the infinities all print `null` (stands: a capture writes the same, said in the rustdoc); a form that walks a `HashSet` differs between processes (stands: §2.3's three writes find one, said in the rustdoc; `serde_json` has no `preserve_order` here, so objects print sorted). Spend `total: 11.39M` | `target/kit-debug-pass/logs/step2-{check,apicheck,clippy}.log` |
| 3 | 2026-12-09 | pass | `cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok. 385 passed; 0 failed; 0 ignored; 0 measured; 1096 filtered out` (384 plus one); nextest → `Summary [   4.407s] 385 tests run: 385 passed, 1096 skipped`. Four written copies (three `cargo test`, one nextest): `cmp` against the first → exit 0 each, so no key differs and no exemption exists. One pin's last digit changed, its test alone → `FAILED`, `recipe digest moved: rpg::a_cellar_door_takes_the_walker_down_and_back#0 3902fa866e310cff -> 3902fa866e310cfb`; its line removed → `recipe digest missing: rpg::a_cellar_door_takes_the_walker_down_and_back#0`; restored → `ok`. `TUNGSTEN_KIT_RECIPE_WORKERS=4 cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok. 385 passed`; no recipe names a pool of its own (`rg SystemWorkers` over the folder, `kit.rs` and `saves.rs` → none). `rtk proxy wc -l crates/tungsten/tests/fixtures/kit/digests.txt` → 855 (a key a `recipe()` call, most tests at both frame lengths). `just check` → exit 0, `Summary [  74.448s] 7011 tests run: 7011 passed, 25 skipped`; `just repo-check` → exit 0. `KIT_RECIPES_HASH` and `SIM_RECIPES_HASH` hold. Beyond the plan's text: `saves.rs` also changes `rolled_run`'s return type, which hands `arpg_run`'s recipe on; 19 helpers return a `Recipe`, not 15; `--test-threads=1` → 385 passed; a dump of all 855 Worlds' lines (68 registered names) holds no path and no wall-clock value. `/code-review medium`, eight findings: Windows may differ by an ulp (stands: Step 6 reads CI, Q4); a test built with fewer recipes left its higher ordinals pinned (fixed: a rewrite drops them, checked with a planted `#7`); a recipe built outside the folder checks nothing (stands by §2.3, now said in the module doc and validation); only a test's first moved key prints (the message and validation name the pin file's diff); a worker count of 0 or 1 passed serially (fixed: 2 to 16 or a panic, checked at 1); the file list was a second copy (fixed: read from the folder); a rewrite cut short could empty the file (narrowed: bytes then length, the message names the git copy); a stale pin passed on any function of its name (fixed: each module of the path too). Spend `total: 13.46M` | `target/kit-debug-pass/pins/{cargo1,cargo2,cargo3,nextest}.txt`, `target/kit-debug-pass/logs/step3-{check,repocheck,clippy}.log` |
| 4 | 2026-12-09 | pass | `cargo test -p tungsten-kit --locked sim::differential` → `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 2099 filtered out; finished in 0.26s`: `three_days_skipped_equal_three_days_lived` and `…_at_a_budget_of_one`, none ignored, so SK holds on base at both budgets. The lived run takes 4,319 steps after the start's two (asserted; a world minute a step, at most 20,000); both tests' wall time is the 0.26 s above. `just check` → exit 0, `Summary [  84.835s] 7013 tests run: 7013 passed, 25 skipped` (7011 plus two). Each test asserts its scenario before it compares: three weather states, `season.frost`, the hearth's `lamp.lit`, Dara `hunger.hungry` and `cold.numb`, Ada's drawn `status.fever`, `in.enclosed` in the cottage alone, a `contrib:` line in the cottage's stats, Cole's bread used at its last stage (`counters` `{"bad":1}`), and at a budget of 1 holders left waiting after the last lived step. Sensitive: Ada's `food_rate` an ulp apart differs from the lived World, and on her food's span, not only on the stat nudged. Mutation check: both `settle_all` calls removed → the budget-1 test `FAILED`, the default one `ok`; restored. Deviations from §2.4's hamlet, both forced: `warmth_target` is a plain stat, since a `toward` on a `from` target of a moving source never finishes a step on base (finding `SK-1`, met building the hamlet: the first draft ran past ten minutes inside `Pass::run → run_event_into → refresh_spans`, each holder due at `now + 1`); and the night contributor's `while` reads `lamp.lit`, a band on a stat `from` the world's `light`, since a world tag such as `time.night` never enters an entity's `Tags`. `/code-review medium`, seven nits, all applied: the bag is now used so `inventory` and `counters` are compared at a stage, sensitivity is asserted against the lived World and on the span, `lines` fails on a name with no line and on two lines at one place, the tag asserts follow the settle, `season.frost` and the budget-1 wait are asserted, the module doc promises only what the file holds. The disk filled during a build (0 bytes free; a tracked file emptied by a `cp`, restored from the scratch copy, `git status` and the plan checked): `python3 -B scripts/clean-target.py --apply` freed 187.3 GiB, 179 GB free now. Spend: `total: 15.69M weighted units`. | `crates/tungsten-kit/src/tests/sim_differential.rs`, `crates/tungsten-kit/src/sim/mod.rs` |
| 5 | 2026-12-09 | pass | `cargo test -p tungsten-kit --locked sim::differential` → `test result: ok. 13 passed; 0 failed; 11 ignored; 0 measured; 2099 filtered out; finished in 0.27s`. The eight cases, each test named without its `_at_a_budget_of_one` twin: (1, 2) RTa at the default budget and at 1: `a_capture_inside_a_span_holds_what_the_world_held` and `a_capture_on_an_events_millisecond_holds_what_the_world_held` (at 1: `a_capture_with_holders_waiting_holds_what_the_world_held`) → ok, the capture through text into other handles equal line for line and a waiting holder still waiting; their day-on halves `a_capture_*_equals_the_run_it_left*` → ignored, `RT-1`. (3, 4) RTb unminded at both budgets: `a_day_as_rows_equals_through_a_save_unminded` (a capture while rows) and `a_second_save_entered_after_its_load_equals_the_kept_run_unminded` (and again a step after promotion, the area entered after the restore) → ok; `a_second_save_into_a_run_in_the_village_equals_the_kept_run_unminded` (the area loaded before the restore, as `restore_world` asks) → ignored, `RT-2`. (5, 6) RTb minded at both budgets: `a_day_as_rows_equals_through_a_save_minded` → ok; `a_second_save_into_a_run_in_the_village_equals_the_kept_run_minded` → ignored, `RT-2`; `a_second_save_entered_after_its_load_equals_the_kept_run_minded` → ignored, `RT-3`. (7) RTc with the kit's whole set, `CuesPlugin` in it: `the_next_draws_equal_the_kept_runs_after_a_load_with_the_stream_registered` → ok. (8) RTc with none of the three: `…_with_no_plugin_registering_the_stream` → ignored, `RT-4`. `cargo test … sim::differential -- --ignored` → `test result: FAILED. 0 passed; 11 failed`, each at its last assertion (its sensitivity check ahead of it and passing where the run reaches it), the lines in Findings `RT-1` to `RT-4`. Sensitive: RTa by Ada's `food_rate` an ulp apart after the load (differs at the load, and a day on on her food's span); RTb by the first member's fatigue an ulp apart through the same saves (differs on its fatigue's span); RTc by a World one draw further on (sites, spread and roll each differ). The minded kept run's minds chose 12 to 13 times each, so A13's tie counter is past 0 at the second capture; no base run gets a minded second capture to a comparison (`RT-2`, `RT-3`), so the counter stays unread until they are fixed. `just check` → exit 0, `Summary [  71.153s] 7024 tests run: 7024 passed, 36 skipped` (7013 plus eleven, eleven more skipped). Beyond the plan's text: each RTa case is two tests, so the family keeps an active comparison while `RT-1` stands; the capture is at 27 h, the lamp lit, since at 30 h no contributor's line is in the save; RTb's second capture runs both ways a game may load (the area loaded first, or entered after); the village's outdoors is spawned and named in the rig, since the membership pass's own is unsaved and a holder's space would compare as a handle; RTb's nudge is an `add_delta`, since a `set_base` on a simulated stat is overwritten by its span. `/code-review medium`, seven findings, all applied: the rows rigs now churn before their first spawn and assert other handles; RTa split as above; the two-save comparisons carry the sensitivity check through the same saves; `next_draws`' doc says its headings are sorted; `RT-2` and `RT-3` fail by a panic, which their rows say; the rows land in this commit; `food_span` and the village's time constants are shared. Spend: `total: 17.71M weighted units`. | `crates/tungsten-kit/src/tests/sim_differential.rs` |

## Follow-ups

- 8.11's base decides whether a Phase 8 row's `bench:` line carries `state_digest`: the lines hash into the row's digest, and computing one allocates inside the guards' windows.
