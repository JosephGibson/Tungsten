# Kit perf pass (8.11)

- **status:** in progress
- **goal:** Redo 8.11 (§5.8, `D-318`): a capped performance pass over the kit's Phase 8 systems on the benchmark rows, as 7.14 was over core. State oracles on the rows first; a row and a counter guard for each Phase 8 system that has none; a gate that retakes every reading at 8.10's close on a quiet machine; then a finite list of eleven items (§2.4), each with a target share of its row's time, shared costs before each system's; `D-311`'s map where a reading earns it; a close sitting. Only digest-equal changes land (§2.2).
- **non-goals:** Budgets (9.1's). Core, render and umbrella levers: the save's `Value` intermediate, sprite extract, the ECS's `get`, the borrowing fork `D-311` left undecided. Any change of behaviour: spreading a budget, fewer influence sources, a staler read. Live `think` on the workers. The `gpu` row's `gpu.scene` reading (the next GPU work's). The two sim restore findings in [known issues](../known-issues.md) (behaviour fixes, not digest-equal). 01's and the template's own code. A new counter in the kit. What §2.7 lists stays unfixed and joins 9.2's levers.
- **files to touch:** by step, nothing outside these lists but a forced pin of §5 with its reason:
  - Step 1: this plan, `examples/02_bench/src/{main,counters}.rs`, `examples/02_bench/src/tests/guards.rs`, `examples/02_bench/src/tests/guards/digests.txt` (new), `docs/validation.md`, `docs/perf/benchmarks.md`
  - Step 2: `examples/02_bench/src/sim.rs`, `examples/02_bench/src/tests/{guards,knobs}.rs`, `examples/02_bench/src/tests/guards/sim-work.json` (new), `examples/02_bench/src/tests/guards/digests.txt`, `scripts/perf-rows.json`, `scripts/smoke-examples.sh`, `scripts/test-smoke-examples.sh`, `docs/perf/benchmarks.md`
  - Step 3: `examples/02_bench/src/fray.rs` (new), `examples/02_bench/src/main.rs`, `examples/02_bench/src/tests/{guards,knobs}.rs`, `examples/02_bench/src/tests/guards/fray.json` (new), `examples/02_bench/src/tests/guards/digests.txt`, `scripts/perf-rows.json`, `scripts/smoke-examples.sh`, `scripts/test-smoke-examples.sh`, `docs/perf/benchmarks.md`, `docs/known-issues.md`
  - Step 4: this plan, `scripts/perf-rows.json`, `docs/perf/benchmarks.md`
  - Step 5 (KP1): `crates/tungsten-core/src/assets/data.rs`, `crates/tungsten-core/src/tests/assets/data.rs`, `crates/tungsten-kit/src/sim/pass.rs`, `crates/tungsten-kit/src/tests/sim_pass.rs`, `api/tungsten-core.txt`, `api/tungsten.txt`
  - Step 6 (KP2): `crates/tungsten-kit/src/ai/smart.rs`, `crates/tungsten-kit/src/tests/smart.rs`
  - Step 7 (KP3): `crates/tungsten-kit/src/foundation/stats.rs`, `crates/tungsten-kit/src/tests/stats.rs`
  - Step 8 (KP4): `crates/tungsten-kit/src/foundation/saved.rs`, `crates/tungsten-kit/src/ai/{mind,behaviour,perception}.rs`, `crates/tungsten-kit/src/nav/{navigator,walker}.rs`, `crates/tungsten-kit/src/damage/effects.rs`, `crates/tungsten-kit/src/overlap/projectile.rs`, `crates/tungsten-kit/src/tests/saved.rs`
  - Step 9 (KP5): `crates/tungsten-kit/src/sim/spaces.rs`, `crates/tungsten-kit/src/tests/sim_spaces.rs`
  - Step 10 (KP6): `crates/tungsten-kit/src/sim/pass.rs`, `crates/tungsten-kit/src/tests/sim_pass.rs`
  - Step 11 (KP7): `crates/tungsten-kit/src/intent/ability.rs`, `crates/tungsten-kit/src/tests/ability.rs`
  - Step 12 (KP8): `crates/tungsten-kit/src/build/itemgen.rs`, `crates/tungsten-kit/src/tests/build_itemgen.rs`
  - Step 13 (KP9): `crates/tungsten-kit/src/overlap/{projectile,grid}.rs`, `crates/tungsten-kit/src/tests/{projectile,grid}.rs`
  - Step 14 (KP10): `crates/tungsten-kit/src/damage/effects.rs`, `crates/tungsten-kit/src/tests/effects.rs`
  - Step 15 (KP11): `crates/tungsten-kit/src/ai/perception.rs`, `crates/tungsten-kit/src/tests/perception.rs`
  - Step 16 (the map): `crates/tungsten-kit/src/nav/{navigator,search}.rs`, `crates/tungsten-kit/src/tests/navigator.rs`
  - Steps 5 to 16, each: this plan, and the guard pins under `examples/02_bench/src/tests/guards/` and `examples/01_platformer/tests/game/guards/` the step's fall rewrites (§2.5)
  - Step 17: this plan (deleted), `ROADMAP.md`, `docs/perf/benchmarks.md`, `docs/known-issues.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, the files that cite this plan
- **ordered steps:** (1) start and state oracles on the rows; (2) the `sim-work` row and owned metrics; (3) the `fray` row; (4) the gate; (5) KP1 `settle`'s table check; (6) KP2 the reservation list; (7) KP3 `stats_apply`'s lookups; (8) KP4 step-order keys; (9) KP5 `space_membership`'s occupants; (10) KP6 `sim_pass`'s events; (11) KP7 `ability_tick`'s clone; (12) KP8 `roll_affixes`' pool; (13) KP9 `projectile_tick`'s lookups; (14) KP10 quiet sim holders; (15) KP11 a look's candidates; (16) `D-311`'s map; (17) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; each of KP1 to KP11 reads `done`, `dropped`, `stopped` or `open` (§2.4) and every one not `done` has its line among 9.2's levers; the close sitting reads no row `regressed`; the tests pass and `just smoke` runs every bench; the plan deleted with its citations and the item out of Now.

Item `phase-8` in [ROADMAP.md](../../ROADMAP.md), from [the roadmap redo](roadmap-redo.md)'s 8.11 row and §5.8. Written 2026-12-09 at `4988676d`. Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md), the [tungsten-perf skill](../../.claude/skills/tungsten-perf/SKILL.md) and the [operating rules](../operating-rules.md); this plan records only where it differs.

## Context digest

8.10 closed at `4988676d` and left 8.11 its oracle (`D-341`): `tungsten_core::save::{state_lines, state_digest}`, 855 recipe pins over 385 tests in `crates/tungsten/tests/fixtures/kit/digests.txt` (checked when `TUNGSTEN_KIT_DIGESTS` is unset, the same pins under a forced pool with `TUNGSTEN_KIT_RECIPE_WORKERS=<n>`), and 30 differential tests under `sim::differential` (21 run, 9 ignored as known issues). `D-318` has each pass plan take one critique round and state its share of the weekly meter and a stop line. 7.14 is the mould: a gate with a floor of 5 % of a row's `stage.total`, a target per item, step sittings against `HEAD` with the change uncommitted, "exact means checked".

The readings this list stands on are 0.122's release sitting (`perf-runs/20261208T232545Z-sitting/`, candidate `f9034a65`, before 8.10's fixes) and profiles and count sweeps taken while writing, with the remote desktop's encoder running, so diagnostic only (`perf-runs/20261209-kit-perf-plan/`, binary at `d23c121f`). Step 4 retakes all of them. They say the Phase 8 rows' time is not where the redo's row guessed: condition reads are under 2 % anywhere, cover 0.003 ms, and stat folds 2.6 % of `sim`. It is in a stat table fingerprinted again on every settle (49 % of `sim-fast`), a reservation list scanned per candidate (about half of `sim-catchup` and of `minds`' `think`), order keys read from the World inside sort comparisons, and per-system clones and rebuilds. Sweeps put `think` at an exponent of 2.58 on `minds` and `perceive` at 2.18 on `perception`; most other systems are near linear.

8.4, 8.5 and 8.6 build 01 on these systems next; 9.1 sets budgets from the rows this pass leaves; 9.2 takes the levers.

## 1. Audit

Read at `4988676d`. Line numbers are that commit's. (s) is the release sitting's B side, mean unless said; (d) is diagnostic.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | A sitting judges a row's owned metrics only. `sim` and `sim-fast` own `stage.update` and `system.sim_pass`, yet `effect_tick` is 36.8 % and 58.3 % of them (s), `behave` 15.0 % and 16.1 %. `sim-front` owns `system.sim_pass` alone | `scripts/perf_stats.py:448`, `scripts/perf-rows.json` |
| A2 | No row runs these Phase 8 systems with work: `hauling`, `hauling_lay`, `construction`, `storyteller`; `waves`, `walker`, `threat`, `hit_stop_tick/_hold/_release/_present`, `handlers`, `point_follow`, `passives_apply`. The umbrella's `dialogue_open`, `cutscene_cancel` and `shop_open` run on a press only. These run with work under no owned metric: `ground_item_tick` (`items`), `ai_queue` (`crowd`, `encounters`, `sim`), `cutscene_move` (`cutscene`), `smart_objects` (`minds`, `squads`, `encounters`, `sim`), `space_membership` (the sim rows), `residents_tick` (`areas`) | `crates/tungsten-kit/src/sim/{hauling.rs:766,797,construction.rs:479,storyteller.rs:722}`, `lifecycle/{waves.rs:571,hit_stop.rs:345}`, `nav/walker.rs:649`, `ai/threat.rs:413`, `build/{handlers.rs:468,passives.rs:656}`, `present/at_point.rs:155` |
| A3 | Nothing checks a row's state. A capture's digest hashes each frame's `physics:` and `bench:` lines; a guard pins eight counters at `min`; the recipe pins run at recipe scale. A fix that changed state at a row's counts and left its counters alone would pass all three | `examples/02_bench/src/counters.rs`, `examples/02_bench/src/tests/guards.rs:197-233` |
| A4 | **KP1.** `settle` calls `ensure_table`, whose `fingerprint` formats every stat declaration (`{name}={decl:?};`) into an FNV fold on every call. `tick_entity` settles once per `Effects` holder per step, since a sim status has an intensity. Class (d): 63.2 ms of `sim-fast` (49.3 %), 9.0 ms of `sim` (20.4 %), 23.1 % of `sim-catchup`, 16.5 % of `sim-skip`. `DataRegistry` has no revision; entries change in `take_entry` and `put_entry` alone | `sim/pass.rs:196-203,315,1854`, `damage/effects.rs:5660`, `crates/tungsten-core/src/assets/data.rs:91,304,314` |
| A5 | **KP2.** `Reservations.held` is a `Vec<Held>` that `of`, `count`, `cover_taken`, `free_place`, `drop_holder` and `hold` each scan. `think` asks per candidate, `behave`'s `lost` per behaver per step (60 % of `behave`'s leaf: 0.093 ms at 600 minds, 3.95 ms at 5,000 (d)), the skip per choice. Class (d): 52.2 % of `sim-catchup`, 48.0 % of `sim-skip`, 54.5 % of `think` on `minds`. `Reservations` is not saved | `ai/smart.rs:1022-1091,1160,1233,1241`, `ai/mind.rs:1356-1378,1432-1451,1541-1637`, `ai/behaviour.rs:653,680-683` |
| A6 | **KP3.** `stats_apply`'s `write_each` runs an 8-column query over every `Stats` holder and calls `stats.get` (a binary search by name) for four stats, every step. It resolves no modifier: values are kept current where they change. 2.99 ms on `sim` (6.4 %), 7.53 ms on `sim-fast` (s); exponent 1.28 to 1.64 (d). It runs in every kit row, 01 and the template | `foundation/stats.rs:104-110,1124,1299,1762,3765-3808` |
| A7 | **KP4.** Seven systems order their holders with `sort_by_key(\|&entity\| order.key(entity))`. While the World saves, the key is a `world.get::<Saved>` read, twice a comparison: about 0.82 ms a sort on `sim`, 0.2 ms of it in the sort itself (d). Share on `sim` (d): `think` 1.9 %, `navigate` 1.9 %, `behave` 1.8 %, the effect ticker 0.7 % | `foundation/saved.rs:106-111`, `ai/mind.rs:2037`, `ai/behaviour.rs:468`, `nav/navigator.rs:1290`, `nav/walker.rs:657`, `ai/perception.rs:1299`, `damage/effects.rs:5502`, `overlap/projectile.rs:1004` |
| A8 | **KP5.** `membership` finds a moved holder's space by a linear search of `occupants`, then `list.contains(&entity)`; `gone` is a scan. 2.43 ms on `sim` (5.2 %), p95 5.09 ms (s); exponent 1.50 (d) | `sim/spaces.rs:672-680,1001-1112` |
| A9 | **KP6.** An event of `sim_pass` allocates about 22 times: `derive` clones the span table and the stat names and reads `world_tags` before finding the holder has no derived stat; `sim_instances` clones each effect's ID string unused; a `serials` list; a fresh `Solve`. Each step sorts the whole due backlog and scans a round twice. 8.67 ms on `sim` (18.5 %), p50 10.90 (s), with 4,088 holders still due at a frame's end | `sim/pass.rs:499,590,765-772,887,974,1102,1172-1229,2234-2263` |
| A10 | **KP7.** `tick_entity` clones the holder's whole `Abilities` each step and writes it back. `horde`: `ability_tick` 0.139 ms (28.0 %) (s) and 100,010 allocations a 60-frame window at `min` | `intent/ability.rs:4554-4562,4715` |
| A11 | **KP8.** `roll_affixes` rebuilds the whole affix pool for each affix it draws, and `pick` collects it again through a filter. `loot`: `loot_roll` 0.419 ms (71.8 %) (s), 25.97 MB in 15,275 allocations a window | `build/itemgen.rs:292-305,405-470` |
| A12 | **KP9.** A projectile round does 17 archetype lookups (`Projectile` four times, two of them mutable), three more per grid candidate, a stable sort of all rounds and a sort and dedup of each grid query. `bullets`: `projectile_tick` 0.320 ms (55.6 %) (s) | `overlap/projectile.rs:980-1212`, `overlap/grid.rs:118,214-242` |
| A13 | **KP10.** The effect ticker visits every `Effects` holder each step; for a holder of sim statuses alone it settles, takes the list, reads each definition and returns `Keep`. What KP1 leaves is about 0.57 µs a holder-step (d): 1.18 ms on `sim`, 8.64 ms on `sim-fast`. A note at `:5380` records a p95 regression on `spread` from this code's inlining | `damage/effects.rs:5380,5460-5523,5658,5857-5865` |
| A14 | **KP11.** A look runs no spatial query: it walks every candidate its filter gathered, so a pass costs looks × candidates. `encounters`: `perceive` 0.205 ms (17.6 %) (s), 46 % of it the loop itself (d). `perception`: 82 % of the perceiver is `View::clear`'s ray and status reads, not the loop | `ai/perception.rs:1435-1470,1709-1732`, `chemistry/tiles.rs:241` |
| A15 | **The map.** Three kit systems fork today: `sim_pass`'s solve, the activity scores, `steer`. No other system is ready with a small split. Nearest: `navigate`'s served searches (at most 8 a step, `astar(&self, &mut Scratch, …)` is pure) and `space_membership`'s lookups (blocked: the index holds its grid in a `RefCell`) | `sim/pass.rs:2122`, `sim/activity.rs:409`, `ai/pattern.rs:1912`, `nav/navigator.rs:1867`, `nav/search.rs:281,389`, `sim/spaces.rs:590` |
| A16 | The kit's open perf records: the `sim` rows past their prices; `crowd`'s `influence` p95; `spread`'s `effect_tick` p50 against `v0.120.0`; five Later lines naming 8.11 (`horde`'s allocations, `loot`'s, the batch merge, `iso`'s, sprite extract's hiding test) | `docs/known-issues.md`, `ROADMAP.md`'s Later |
| A17 | A new bench costs a module, its `BENCHES` entry, a registry row, the knobs test's count (41), a guard test with its pin and `harness` arm, two smoke rows in each smoke script (total 62) and a section in the benchmarks doc ("thirty-one benchmarks", twice). `docs/LLM_INDEX.md` is 7 bytes under its cap | `examples/02_bench/src/tests/knobs.rs:84`, `examples/02_bench/src/tests/guards.rs:98-131`, `scripts/smoke-examples.sh:518`, `scripts/test-smoke-examples.sh:108,272`, `docs/perf/benchmarks.md:9,17` |
| A18 | 01 has two counter guards (`pit`, `play`); the template has none. KP3, KP4, KP7, KP9 and KP10 change code both run | `examples/01_platformer/tests/game/guards/` |

## 2. Design

### 2.1 Shape

The redo's stages map to the steps: rows and guards first (Steps 1 to 3); the sitting base, profiles and sweeps (Step 4, whose commit is BASE); shared costs (KP1 to KP4), then each system's (KP5 to KP11); the map (Step 16); the close re-sitting (Step 17). An item's guard or pin is its exactness test plus the counter pins its fall rewrites.

### 2.2 Digest-equal

A change is digest-equal when all five hold, and only then does it land:

1. **Recipe pins.** `cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok.` with Step 1's count, and `git diff --quiet -- crates/tungsten/tests/fixtures/kit/digests.txt` → exit 0. The same command under `TUNGSTEN_KIT_RECIPE_WORKERS=4` → the same line.
2. **Differential tests.** `cargo test -p tungsten-kit --locked --lib sim::differential` → `test result: ok. 21 passed; 0 failed; 9 ignored`.
3. **Guard state.** Step 1 pins `state_digest` of each guard's World after its window, in `examples/02_bench/src/tests/guards/digests.txt` (`<row> <hex>` a line). `git diff --quiet` on that file → exit 0 after the guards ran.
4. **Row state.** Step 1 has the bench log `bench-state: <digest>` after its last frame under `TUNGSTEN_BENCH_STATE=1`. `state_pair.py` (§2.8) runs the base binary twice and the tree's once at the row's registered counts → `equal`. A row Step 4 reads `unstable` has no row state; items 1 to 3 and 5 carry it, and the evidence row says so.
5. **Capture digests.** The step sitting's judged pairs read "digests match" (`judged.py`).

**What it does not show.** `state_lines` reads registered state alone: a mind's run, tokens and slots, tile layers and unsaved resources (`Reservations`, the sim's stat table) are outside every digest, and a row's `bench:` lines carry counts, not identities. The five show such state only through what it later does to saved state over a run. So a change to unsaved state is held exact by §2.5's reference, asserted on every call across the kit's unit suite, and the digests are its second line, not its proof. KP1, KP2, KP4 and KP11 are such changes.

No pin of items 1 or 3 is rewritten by a fix step. `TUNGSTEN_GUARDS_WRITE=1` rewrites counter pins and never `digests.txt`: that file is written only under `TUNGSTEN_KIT_DIGESTS=write`, the variable the recipe pins already use, and skipped under `off`, which CI sets.

### 2.3 Rows and guards

- **Owned metrics (Step 2).** Entries are added, none removed, `workload_version` unchanged: `sim`, `sim-fast` and `sim-front` gain `system.effect_tick`, `system.behave`, `system.think`, `system.stats_apply`, `system.navigate` and `system.space_membership` at p50 and p95; `minds` gains `system.smart_objects`; `items` `system.ground_item_tick`; `crowd` `system.ai_queue`; `cutscene` `system.cutscene_move`; `areas` `system.residents_tick`. An entry whose A/A reads `noisy` in Step 4's sitting is taken back out in Step 4's commit, with its reading.
- **`sim-work` (Step 2).** A preset `work` of the `sim` bench: the default world plus stockpiles, haul jobs, build sites and a storyteller, so `hauling`, `hauling_lay`, `construction` and `storyteller` each do work every measured frame. Its guard asserts each did (a count that moved in the window).
- **`fray` (Step 3).** One new bench: waves spawning walkers that take hits with hit stop, a threat table, a unique's handler, a thing following a body point, a passive applied at each spawn. It hosts `waves`, `walker`, `threat`, the four `hit_stop_*` systems, `handlers`, `point_follow` and `passives_apply`. A system it cannot host without a kit change is left out and recorded in known issues with its reason; so are the three press-driven umbrella systems, which cost nothing in a frame without a press.
- Each new row follows the benchmarks doc's "adding a row" list: registry entry at `workload_version` 1, guard and pin written twice, smoke rows, a valid `just perf run <row> --repeat 3`, a doc section.

### 2.4 The list

An item's **share** is its cost over its target row's `stage.total` mean. Its **target** is the share of that row's time it must remove, and its **cut** is `target × the row's total` in ms: the least fall of the judged metric's mean in each judged pair of the step's sitting (`cut.py`, §2.8). Share, target and cut are all means, so a cut met is that share of the row's time gone; a median that fell under a tail that grew does not meet it. KP4's three metrics are summed a run before the mean, and a sum of means is the mean of the sums. The plan-time columns come from §1's readings. Step 4 retakes each share and rescales the target in proportion (`target × gate share ÷ plan-time share`), then fixes the cut from the gate's total; neither moves as earlier items land.

| Item | Cost | Target row | Judged metric, mean | Share | Target | Cut | Gate: share, target, cut | State |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| KP1 | `settle` fingerprints the stat table on every call | `sim-fast` | `system.effect_tick` | 49 % (d) | 40 % | 47.5 ms | 50.7 % (d), 41.4 %, 51.3 ms, kept | open |
| KP2 | Scans of the reservation list | `sim-catchup` | `system.sim_catchup` | 52 % (d) | 26 % | 205 ms | 51.7 % (d), 25.8 %, 207.6 ms, kept | open |
| KP3 | `stats_apply`'s four searches by name | `sim` | `system.stats_apply` | 6.4 % | 3.2 % | 1.50 ms | 6.1 %, 3.07 %, 1.48 ms, kept | open |
| KP4 | Order keys read inside each comparison | `sim` | `system.think+system.behave+system.navigate` | 5.6 % (d) | 3.2 % | 1.50 ms | 5.6 % (d), 3.21 %, 1.55 ms, kept | open |
| KP5 | `space_membership`'s occupant searches | `sim` | `system.space_membership` | 5.2 % | 1.6 % | 0.75 ms | 4.95 %, under the floor, dropped | dropped |
| KP6 | `sim_pass`'s per-event clones and sorts | `sim` | `system.sim_pass` | 18.5 % | 2.5 % | 1.17 ms | 18.0 %, 2.44 %, 1.18 ms, kept | open |
| KP7 | `ability_tick`'s clone of `Abilities` | `horde` | `system.ability_tick` | 28 % | 14 % | 0.070 ms | 28.3 %, 14.1 %, 0.0706 ms, kept | open |
| KP8 | `roll_affixes` rebuilds its pool per affix | `loot` | `system.loot_roll` | 72 % | 25 % | 0.146 ms | 72.1 %, 25.0 %, 0.148 ms, kept | open |
| KP9 | `projectile_tick`'s repeated lookups | `bullets` | `system.projectile_tick` | 56 % | 5 % | 0.029 ms | 54.7 %, 4.89 %, 0.0276 ms, kept | open |
| KP10 | The effect ticker's visits to quiet sim holders | `sim-fast` | `system.effect_tick`, after KP1 | 7.3 % (d) | 3.5 % | 4.2 ms | read from KP1's sitting | open |
| KP11 | A look walks every candidate of its filter | `encounters` | `system.perceive` | 8 % (d) | 4 % | 0.047 ms | 8.0 % (d), 4.0 %, 0.047 ms, kept | open |

Rules:

- **Floor.** An item whose share reads under 5 % at the gate is `dropped` there, never started. KP10's share is read from KP1's sitting, since it is what KP1 leaves.
- **States.** `done`: landed, digest-equal, no row `regressed`, the cut met in both judged pairs. `dropped`: under the floor, or the cut missed, in which case the change is restored uncommitted, as the redo's "landed at its target or reverted" asks. `stopped`: a check failed or the change was not digest-equal; restored. `open`: not started at a budget line.
- **One re-sitting**, of the rows concerned, when a judged pair of the target row reads `noisy` or the sitting reads a row `unresolved`. A second `noisy` is a missed cut; a second `unresolved` is a failed check.
- **Order.** Shared costs first (KP1 to KP4 each run under several systems or rows), then each system's by plan-time gain. The budget's lines cut from the end.
- Every item not `done` joins 9.2's levers at the close with its reading and what stopped it.

### 2.5 A fix step

Steps 5 to 16 share this protocol; each step below adds its own files, rows and test.

1. `just preflight docs/plans/kit-perf-pass.md --step N` → exit 0. §2.9's lines read. `pgrep -x nxcodec.bin` → exit 1, or wait as §6 says.
2. **Exact means checked.** The old path stays beside the new under `#[cfg(test)]` as a reference. Where it is a pure read (an index's scan, KP4's sort, KP6's selection, KP8's roll on a copied generator), the new path asserts against it there on every call, so the kit's whole unit suite compares the two, the differential tests included; where it allocates nothing (KP1, KP3) the assertion runs under `debug_assertions` instead, which the recipes and the guards also build with. Where it has effects (KP6's event, KP7, KP9, KP10), the step's tests run old and new on two Worlds built from one seed and compare their state lines and events each step. Tests whose names contain the step's fragment drive both through every writer; one is a negative control that fails when the new path goes stale, by perturbing something the reference guarantees. `cargo test -p tungsten-kit --locked --lib <fragment>` → `test result: ok.` with at least 2 passed, the count quoted.
3. §2.2's items 1 and 2.
4. **Counter pins.** `cargo test -p example-02-bench --locked guards_` and `cargo test -p example-01-platformer --locked --test game guards::`. A pin that fails is read first: only `allocations` and `allocated_bytes` may differ, and neither may rise, but where the step says its new index may. Then `TUNGSTEN_GUARDS_WRITE=1 cargo test -p example-02-bench --locked -- --exact tests::guards::guards_<row>` per moved row (01's with the variable on its command above), both commands again twice → `test result: ok.` each, and `python3 -B perf-runs/20261209-kit-perf-plan/tools/pins_fell.py HEAD <moved pins>` → exit 0 (`--bytes-may-rise` only where the step allows it). §2.2's item 3.
5. **The step sitting**, the change uncommitted: `WGPU_BACKEND=vulkan just perf sitting --base HEAD --rows <rows> --cpu-only --wait-quiet 600` → exit 0, the base rebuilt (its log line quoted), no row `regressed`; never `--allow-background`. `python3 -B perf-runs/20261209-kit-perf-plan/tools/judged.py <sitting dir> perf-runs/kit-perf-pass/step-N <rows>` → every row "digests match". `python3 -B perf-runs/20261209-kit-perf-plan/tools/cut.py <sitting dir> <target row> <metric> mean <cut>` → exit 0.
6. §2.2's item 4 on the target row and each `sim` row the step names: `python3 -B perf-runs/20261209-kit-perf-plan/tools/state_pair.py target/perf/base-aligned/release/example-02-bench target/perf/tree-aligned/release/example-02-bench <bench> <preset> <warm-up + frames>` → `equal`.
7. `cargo fmt --all -- --check` → exit 0; `just lint` → exit 0; `/code-review medium` on the diff; `just check` → exit 0, nextest's summary quoted.
8. The item's state and numbers into §2.4's table and the evidence row; commit; push.

Row sets, pasted into `--rows`: **SIM** `sim,sim-fast,sim-front,sim-sweep,sim-catchup,sim-save,sim-work`; **GAMES** `e01-pit,e01-stress,e01-shock,e01-play,template`. `sim-skip` (about 50 minutes a sitting) is sat at the gate, in KP2's step and at the close.

A step whose change touches code 01 runs (A18) sits GAMES and may lower 01's two pins in `allocations` and `allocated_bytes` alone.

### 2.6 The map

Step 16 runs only when a reading earns it. After the fixes, a gated profile of `sim` and `navigation` reads the pure part of each candidate: `navigate`'s served searches, then `space_membership`'s lookups. A candidate whose pure part is 5 % or more of a row's `stage.total` is taken with `tungsten_core::workers::map` (`D-311`): `f` a function pointer over an owned shared value, the results applied serially in the step's order, a pool-against-serial test as `tests/pattern.rs:1151-1173` and the recipes under four workers. `space_membership` is taken only if its index can be read through `&self` without a core change; otherwise it joins the levers. A candidate under the floor gets its reading in the evidence row and its line among the levers, and the step commits the plan alone.

### 2.7 What the list leaves

Read and not taken, each with its reading (d) and the reason. The close writes them into the benchmarks doc's levers for 9.2.

| Lever | Reading | Why not here |
| --- | --- | --- |
| `sim_save`: `WorldSave`'s `Value` intermediate | 576 ms: capture 283, `to_vec` 143, drop 150 | Core, 9.1's save work; a direct writer changes bytes |
| `sim_save`: borrowing `Serialize` for `Population` and `Stats`; `SpawnTable::sort_rows`' clones | about 59 ms and 50 ms | Two serializers must agree; core |
| The skip's `choose_at` gather over every smart object; per-chooser `Stats` and `Tags` clones | 15.7 % of `sim-skip` | Order-sensitive; an index of static smart objects is `D-325`'s Later line |
| `sim_pass`: a per-round memo of world tags, the next world event and world-stat names | about 1 ms of 10.8 | The largest design of KP6's six; KP6 takes the other five |
| `perceive`: `status_on`'s registry and hash lookup per cell | 22 % of the perceiver on `perception`, 2 % of the row | Under the floor |
| `think`: per-candidate `bounds_of` and `declaration` hoists | 10 % of `think` on `minds`, about 0 on `sim` | Under the floor after KP2 |
| `navigate`: `grid_at`'s `Grid::update` per mover | 0.1 of 0.59 ms on `navigation` | Needs a proof no tile was written |
| `steer`'s `Layer::value`; `crowd`'s influence refresh | under 10 % of worker time; mean 1.8 % of `crowd` | Under the floor; fewer sources is a behaviour change |
| `quest_tick`'s clone of a whole `Quest` | 0.04 ms | Under the floor |
| The `iso` row's extract allocations and hiding test | 26.8 MB a window, 4.6 % of the frame | Umbrella code |
| The ECS's `Any::type_id` per `get` | 11 % of `sim`, 22 % of `navigation` | Core; removing the downcast needs `unsafe` |
| Stat folds, condition reads, cover | 2.6 % of `sim`; under 2 %; 0.003 ms | Under the floor: the redo row's guesses, read and cleared |
| The borrowing fork for `stats_apply`, `neighbours`, `effect_tick`; live `think` on the workers | none taken | `D-311` left the fork undecided; `D-330` |
| `fray`'s walkers: `platformer_controller`, `walker`, `physics_step` | 13.2 %, 10.0 % and 6.2 % of `fray` at the gate (s); physics queries hold 24.9 % of its profile's samples (d) | Read at the gate (Step 4's rule for `fray`): the list is finite |
| `hauling` on `sim-work` | 0.44 ms at ×1 and 1.98 ms at ×2, exponent 2.02 (d); 0.7 % of the row at `default` (s) | Under the floor at `default`; its growth is the lever |

### 2.8 Tools

Machine-local, under `perf-runs/20261209-kit-perf-plan/tools/` (not tracked, as 7.14's were). Step 1 checks they are there; a missing one is rewritten from its line here before Step 4.

- `shares.py <sitting dir> <row>… [--top N] [--side B]`: each system's mean, p50, p95 and share of `stage.total`.
- `gated_profile.py`, `fold_sys.py`, `classes.py`: a `perf record` of the measured frames of one run, folded per system and per cost class (`ensure_table`, reservations, sorts, ECS access).
- `sweep.py <binary> <bench> <preset> <warm-up> <frames> <scale>…`: a system's mean per scale and its growth exponent. It runs the binary by hand, since `just perf` clears `TUNGSTEN_BENCH*`.
- `judged.py <sitting dir> <out dir> [row…]`: the judged pairs' verdicts and whether their digests match.
- `cut.py <sitting dir> <row> <metric>[+<metric>…] <stat> <cut ms>`: exit 0 when each judged pair fell by the cut.
- `pins_fell.py <ref> [--bytes-may-rise] <pin.json>…`: exit 0 when only the two allocation counters moved, downward.
- `state_pair.py <base binary> <tree binary> <bench> <preset> <frames>`: `equal`, `differs` or `unstable` (exit 0, 1, 2).

### 2.9 Budget

`D-318` has the plan state its share and a stop line. The share is 90M weighted units, about 12 % of a week at 7.6M a percent (`D-334`'s per-plan share), this session included; `python3 -B scripts/asset-session.py --plan kit-perf-pass` sums it and every evidence row quotes the total. It read 10.6M when this plan was written.

| Part | Units |
| --- | --- |
| Writing: this session, its audits and profiles, the critique's fixes | 13M |
| Steps 1 to 3 | 14M |
| Step 4 | 5M |
| Steps 5 to 15: eleven items, 4M each | 44M |
| Step 16 | 5M |
| Step 17 | 7M |

The lines, read before each of Steps 5 to 16:

- At 68M: Step 16 is skipped and its two candidates join the levers with Step 4's readings.
- At 80M: straight to Step 17; each item not started reads `open`.

Sittings cost wall time, not units: about 75 minutes at the gate, 15 to 50 a fix step, 100 at the close, eleven to twelve hours in all, with the remote desktop disconnected throughout.

## 3. Steps

Every code step's commit follows `/code-review medium` on its diff. A test filter's result is its `test result:` line with the passed count, never the exit code alone. Paths under `crates/tungsten-kit/src/` are written from that folder in Steps 5 to 16.

### Step 1: Start and state oracles on the rows

- **Files:** this plan, `examples/02_bench/src/{main,counters}.rs`, `examples/02_bench/src/tests/guards.rs`, `examples/02_bench/src/tests/guards/digests.txt` (new), `docs/validation.md`, `docs/perf/benchmarks.md`
- **Change:** `status: in progress`. With no source change, `just check` and the recipes' count as the base. Then: (a) `guard()` and each guard test that measures by hand take `state_digest` of the harness's World after the window and check it against the row's line in `digests.txt`: Linux only, as the counter pins are; written under `TUNGSTEN_KIT_DIGESTS=write`, skipped under `off`, never touched by `TUNGSTEN_GUARDS_WRITE`; a missing line fails naming the command. (b) Under `TUNGSTEN_BENCH_STATE=1` the bench registers one more system, last, that logs `bench-state: <digest>` on the `bench` target once, after the run's last frame; unset, nothing is registered. (c) One line in validation's recipe-pins row and one in the benchmarks doc's guards section.
- **Done-when:** `just check` before the change → exit 0, the summary quoted; `cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok.`, the count quoted as the base; `TUNGSTEN_KIT_DIGESTS=write cargo test -p example-02-bench --locked guards_` then the plain command twice → `test result: ok.` each, the count quoted, and `git diff --quiet -- examples/02_bench/src/tests/guards/digests.txt` → exit 0 after the second; `cargo test -p example-02-bench --locked state_pin` → `test result: ok.` with at least 2 passed, one of them a World changed by one stat reading another digest; `git diff --quiet -- 'examples/02_bench/src/tests/guards/*.json'` → exit 0; `TUNGSTEN_BENCH=sim TUNGSTEN_BENCH_PRESET=min TUNGSTEN_SMOKE_FRAMES=30 TUNGSTEN_BENCH_STATE=1 RUST_LOG=bench=info cargo run --release -p example-02-bench`, twice → one `bench-state:` line each, equal, and none with `TUNGSTEN_BENCH_STATE` unset; `ls perf-runs/20261209-kit-perf-plan/tools/` → the nine scripts §2.8 names; `just check` → exit 0; `python3 -B scripts/asset-session.py --plan kit-perf-pass` → the total quoted.
- **Commit:** `test(bench): state digests on the guards and at a bench run's end`
- **Moves:** none; `digests.txt` is new

### Step 2: The `sim-work` row and owned metrics

- **Files:** `examples/02_bench/src/sim.rs`, `examples/02_bench/src/tests/{guards,knobs}.rs`, `examples/02_bench/src/tests/guards/sim-work.json` (new), `examples/02_bench/src/tests/guards/digests.txt`, `scripts/perf-rows.json`, `scripts/smoke-examples.sh`, `scripts/test-smoke-examples.sh`, `docs/perf/benchmarks.md`
- **Change:** §2.3's `work` preset and its row, owning `system.hauling`, `system.construction`, `system.storyteller` and `stage.update`; its guard and its state line; the smoke row `sim:work`; §2.3's owned entries; the doc's `sim` section and the sections of the rows that gained an entry. No other preset's world changes.
- **Done-when:** `cargo test -p example-02-bench --locked guards_sim` → `test result: ok.`, one more passed than Step 1's `guards_sim` count, run twice; `git diff --quiet -- examples/02_bench/src/tests/guards/sim.json examples/02_bench/src/tests/guards/sim-fast.json` → exit 0, and Step 1's lines of `digests.txt` unchanged (`git diff` shows additions only); `WGPU_BACKEND=vulkan just perf run sim-work --repeat 3` → a valid capture with each owned system's p50 above 0; `just smoke` → exit 0 with `Benchmarks passed: 63/63`; `just perf-test` → exit 0; `just repo-check` → exit 0; `just check` → exit 0.
- **Commit:** `test(bench): a sim-work row and owned metrics for the sim rows`
- **Moves:** the smoke total 62 → 63; the knobs test's registry count 41 → 42; `scripts/perf-rows.json`

### Step 3: The `fray` row

- **Files:** `examples/02_bench/src/fray.rs` (new), `examples/02_bench/src/main.rs`, `examples/02_bench/src/tests/{guards,knobs}.rs`, `examples/02_bench/src/tests/guards/fray.json` (new), `examples/02_bench/src/tests/guards/digests.txt`, `scripts/perf-rows.json`, `scripts/smoke-examples.sh`, `scripts/test-smoke-examples.sh`, `docs/perf/benchmarks.md`, `docs/known-issues.md`
- **Change:** §2.3's `fray` bench with `min` and `default` presets and scalable counts; its row, owning each hosted system that reads above 0.02 ms p50 and `stage.update`; its guard, which asserts each hosted system did work in the window; the doc section and "thirty-two benchmarks"; a known-issues row naming each system of A2 no row hosts, with its reason.
- **Done-when:** `cargo test -p example-02-bench --locked guards_fray` → `test result: ok. 1 passed`, twice; `WGPU_BACKEND=vulkan just perf run fray --repeat 3` → a valid capture; `just smoke` → exit 0 with `Benchmarks passed: 65/65` (64/64 if Step 2 was skipped); `just perf-test` → exit 0; `just repo-check` → exit 0; `just check` → exit 0.
- **Commit:** `test(bench): a fray row for waves, threat, hit stop and handlers`
- **Moves:** the smoke total by 2 and the knobs count by 1, from Step 2's or the base's (62 and 41); "thirty-one" → "thirty-two"; `scripts/perf-rows.json`
- **Skipped** (§6) when the bench passes 6M units unfinished: its files are removed, every system of A2's second list goes to the known-issues row, and the totals above stay at Step 2's.

### Step 4: The gate

- **Files:** this plan, `scripts/perf-rows.json`, `docs/perf/benchmarks.md`
- **Change:** no source change. (a) The gate sitting against the last release, every CPU row, so 8.10's fixes are read too. (b) `shares.py` over its B side for every Phase 8 row. (c) Gated profiles of `sim`, `sim-fast`, `sim-catchup`, `minds`, `encounters`, `bullets`, `horde`, `loot`, `sim-work` and `fray`, folded by `classes.py` and `fold_sys.py`. (d) Sweeps of `sim`, `sim-fast`, `minds`, `encounters`, `perception`, `sim-work` and `fray` at four scales. (e) `state_pair.py` with the tree's binary on both sides for each target row and each row of SIM: `equal` or `unstable`. (f) §2.4's table gains a gate column per item: share, rescaled target, cut, and `kept` or `dropped`. A system of `sim-work` or `fray` reading 5 % or more of its row joins the levers with its profile, not the list: the list is finite. (g) An owned entry Step 2 added whose A/A read `noisy` is removed from `scripts/perf-rows.json` and its row's doc section in this commit.
- **Done-when:** `pgrep -x nxcodec.bin` → exit 1; `WGPU_BACKEND=vulkan just perf sitting --base v0.122.0 --cpu-only --wait-quiet 900` → exit 0 with every row `ok` or `new`, or exit 1 with each row that is not `ok` or `new` quoted: one `regressed` against the release is a finding for the evidence row and known issues, not a stop, and one `unresolved` is sat again alone once (`--rows <row>`) and recorded as it then reads. A target row still `unresolved` fixes no share or cut here: each of its items sits the row against itself before its step (`--base HEAD --rows <row>` on a clean tree) and takes its share and cut from that sitting if it reads `ok`, else reads `dropped` as not repeatable; exit 2 or 3 (a refusal, an `invalid` row) is §6's stop after one retry; `sim-work` and `fray` read `new`; the eleven gate rows filled; the passed counts of Step 6's and Step 10's suite commands at this commit quoted, each above 0, as their bases; `just repo-check` → exit 0.
- **Commit:** `docs(plans): the kit perf pass's gate`
- **Moves:** none, or `scripts/perf-rows.json` by (g). This commit is BASE.

### Step 5: KP1, `settle`'s table check

- **Files:** `crates/tungsten-core/src/assets/data.rs`, `crates/tungsten-core/src/tests/assets/data.rs`, `sim/pass.rs`, `tests/sim_pass.rs`, `api/tungsten-core.txt`, `api/tungsten.txt`
- **Change:** `DataRegistry` carries a stamp that every mutation replaces with a fresh one and a clone shares; equality is identity, and a holder keeps its stamp alive so no address is reused under it. One additive public accessor returns it; it is not saved, compared or printed with the registry. `SimTable` keeps the stamp it was built under; `ensure_table` returns at once when the table is built and the stamp is the registry's, else runs today's code unchanged. Under `debug_assertions` the early return also asserts the kept fingerprint equals a fresh one, so every debug test, recipe and guard checks it; the guards' counter pins then hold in a test build, and the fall shows in the sitting's release build alone.
- **Done-when:** §2.5 with fragment `registry_stamp`: in core (`cargo test -p tungsten-core --locked --lib registry_stamp`) a stamp differs after `put_entry`, after `take_entry`, and between two registries, and is equal across a clone and across reads; in the kit, a declaration added after a step rebuilds the table, the same content put back rebuilds to the same fingerprint, a replaced registry rebuilds, and the default table's first build stays as `tests/sim_pass.rs:584` pins it. Sitting rows: SIM, `spread,horde,items`, GAMES. `cut.py … sim-fast system.effect_tick mean <cut>` → exit 0. `state_pair.py` on `sim:fast`, `sim:default`, `sim:catchup` → `equal`. `just api` then `just api-check` → exit 0, the diff additions only.
- **Commit:** `perf(kit): check the sim's stat table by the registry's stamp`
- **Moves:** `api/tungsten-core.txt` and `api/tungsten.txt`, additions only; no counter pin is expected to move

### Step 6: KP2, the reservation list

- **Files:** `ai/smart.rs`, `tests/smart.rs`
- **Change:** `held` stays, since its order feeds `drop_stale`'s keep flags (`:1790-1816`). Two private maps beside it: holder → its `Held`, and (object, advert) → its (place, holder) pairs. The five writers keep them in step: `hold`, `drop_holder`, the clear at `:1343`, the retains at `:1741` and `:1812`. `of`, `count`, `cover_taken`, `free_place` and `reserved` read the maps; no result is ever taken from a map's iteration order. The old scans stay under `#[cfg(test)]` as the reference, as `ScanPartners` does at `ai/mind.rs:1984`.
- **Done-when:** §2.5 with fragment `reservation_index`: after each writer, and over a seeded run of holds, drops and stale passes, every read equals its scan; the control drops a holder from the list alone and the comparison fails. `cargo test -p tungsten-kit --locked --lib -- ai::smart::tests ai::mind::tests ai::behaviour::tests sim::skip::tests` → `test result: ok.`, the passed count no lower than Step 4's for this command plus the step's new tests. Pins: `events_sent` and `archetype_moves` of `minds`, `squads`, `encounters` and every `sim*` unmoved; `allocated_bytes` may rise by the maps' own growth, quoted (`--bytes-may-rise`). Sitting rows: SIM, `sim-skip`, `minds,squads,encounters`. `cut.py … sim-catchup system.sim_catchup mean <cut>` → exit 0; `minds`' `system.think` p95, `sim`'s `system.behave` p50 and `sim-skip`'s `system.sim_skip` p50 quoted. `state_pair.py` on `sim:catchup`, `sim:skip`, `sim:default`, `minds:default` → `equal`.
- **Commit:** `perf(kit): index the reservation list by holder and by advert`
- **Moves:** counter pins of `minds`, `squads`, `encounters`, `sim*` in the two allocation counters

### Step 7: KP3, `stats_apply`'s lookups

- **Files:** `foundation/stats.rs`, `tests/stats.rs`
- **Change:** `write_each` finds its four stats in one pass over the holder's stats, matching each `stat.id` against the four `StatId` constants and confirming the name on a hit; a mismatch or a miss falls back to today's `get` by name. Nothing is skipped: a dirty flag would not be exact.
- **Done-when:** §2.5 with fragment `well_known_scan`: for holders with all four, some, none, and a stat whose ID collides under another name, the pass returns what four `get` calls return; the control gives a holder a stat with a well-known ID and a wrong name. Sitting rows: SIM, `items,horde,spread,bullets,minds`, GAMES. `cut.py … sim system.stats_apply mean <cut>` → exit 0. `state_pair.py` on `sim:default`, `sim:fast` → `equal`.
- **Commit:** `perf(kit): find stats_apply's four stats in one pass`
- **Moves:** none expected

### Step 8: KP4, step-order keys

- **Files:** `foundation/saved.rs`, `ai/{mind,behaviour,perception}.rs`, `nav/{navigator,walker}.rs`, `damage/effects.rs`, `overlap/projectile.rs`, `tests/saved.rs`
- **Change:** one helper beside the order in `foundation/saved.rs` sorts a list of entities by collecting `(key, entity)` pairs into a caller's scratch and stable-sorting by key: each key read once, the same order as today's `sort_by_key`. The seven sorts of A7 call it. A kept ordered list across steps is not provably exact and is not tried.
- **Done-when:** §2.5 with fragment `keyed_order`: on Worlds that save and that do not, with despawned and unsaved entities among the list, the helper's order equals `sort_by_key`'s; a test of its own shows two live entities never share a key; the control sorts by entity in place of key on a World whose save order is not its entity order, and fails. Pins: `allocated_bytes` may rise by the scratch's first fill where a guard's window sees it, quoted. Sitting rows: SIM, `minds,navigation,perception,encounters,crowd,floors,bullets,volleys,spread,horde,fray`, GAMES. `cut.py … sim system.think+system.behave+system.navigate mean <cut>` → exit 0. `state_pair.py` on `sim:default`, `minds:default`, `bullets:default` → `equal`.
- **Commit:** `perf(kit): read each step-order key once a sort`
- **Moves:** counter pins in the two allocation counters

### Step 9: KP5, `space_membership`'s occupants

- **Files:** `sim/spaces.rs`, `tests/sim_spaces.rs`
- **Change:** a (space, holder) set beside `occupants` and a space → position map, kept by the six writers (`:137`, `:1046-1048`, `:1069`, `:1108`, `:1238`, `:1260`). The lists stay and keep their order, which `sim/pass.rs:623` reads. `refresh_index` and `shapes_now` are left alone.
- **Done-when:** §2.5 with fragment `occupant_lookup`: after each writer and over a seeded run of moves, joins, leaves and a restore, the set and the map agree with the lists; the control removes from a list alone. Sitting rows: SIM. `cut.py … sim system.space_membership mean <cut>` → exit 0. `state_pair.py` on `sim:default`, `sim:front`, `sim:sweep` → `equal`.
- **Commit:** `perf(kit): look a space's occupants up by set`
- **Moves:** the sim rows' counter pins in the two allocation counters (`--bytes-may-rise`, quoted)

### Step 10: KP6, `sim_pass`'s events

- **Files:** `sim/pass.rs`, `tests/sim_pass.rs`
- **Change:** five changes, smallest first, each kept only if the step's tests still pass with it: (1) `sim_instances` returns serials and clones no ID; (2) `derive` reads `out` then `state.spans` in place of the clone, clones a name only when it is missing, and returns before `world_tags` when the holder has no derived stat; (3) the event's `Solve` and `serials` come from a kept scratch; (4) one scan a round in place of two; (5) the whole backlog's sort gives way to a partition: today's chosen set is the first `budget` holders by `(due, key)` and every holder due before `overdue` (`:2235-2240`), which is the first `n = min(max(budget, overdue count), backlog length)` of that order, so count the overdue in one pass; when `n` is the backlog's length take it all with no partition, since `select_nth_unstable_by_key` panics at an index of the length or more; otherwise partition at `n` and take the part before it; then sort the chosen by key as today. §2.7's round memo is not taken.
- **Done-when:** §2.5 with fragment `event_scratch`: a seeded pass with derived and plain holders reads the same events, in the same order, with the same state lines as the reference, over five backlogs: smaller than the budget, equal to it, larger with none overdue, with more overdue holders than the budget, and all overdue; a test of its own shows no two due holders share a `(due, key)`; the control partitions at the budget alone and fails on the fourth backlog. `cargo test -p tungsten-kit --locked --lib -- sim::pass::tests sim::weather::tests` → `test result: ok.`, the passed count no lower than Step 4's for this command plus the step's new tests. Pins: every `sim*` guard's two allocation counters fall. Sitting rows: SIM. `cut.py … sim system.sim_pass mean <cut>` → exit 0. `state_pair.py` on `sim:default`, `sim:fast`, `sim:front`, `sim:catchup` → `equal`.
- **Commit:** `perf(kit): drop sim_pass's per-event clones and whole-backlog sort`
- **Moves:** the sim rows' counter pins, downward

### Step 11: KP7, `ability_tick`'s clone

- **Files:** `intent/ability.rs`, `tests/ability.rs`
- **Change:** `tick_entity` takes the holder's `Abilities` (`std::mem::take`) in place of the clone and writes it back where it does today. First the step reads `:4562-4715` for any return, `?` or read of the holder's `Abilities` through the World between the two; one found is a stop, since a taken value would be seen empty.
- **Done-when:** §2.5 with fragment `abilities_taken`: a tick over casting, cooling and charged abilities, and one that despawns its holder mid-tick, leaves what the cloning tick left; the control reads `Abilities` through the World mid-tick. Pins: `horde`'s `allocations` falls from 100,010; `bullets`, `volleys` and 01's may fall. Sitting rows: `horde,bullets,volleys,fray`, GAMES. `cut.py … horde system.ability_tick mean <cut>` → exit 0. `state_pair.py` on `horde:default`, `bullets:default` → `equal`.
- **Commit:** `perf(kit): take a holder's abilities for its tick`
- **Moves:** counter pins of `horde`, `bullets`, `volleys`, `fray`, `pit`, `play`, downward

### Step 12: KP8, `roll_affixes`' pool

- **Files:** `build/itemgen.rs`, `tests/build_itemgen.rs`
- **Change:** the pool is built once; after each take, `pool.retain(|e| taken.admits(e.affix))`; a `pick_slice` filters, sums and walks in today's order without collecting, drawing its one random number under the same condition. The old function stays under `#[cfg(test)]`.
- **Done-when:** §2.5 with fragment `kept_pool`: over 1,000 seeds, item levels and both callers (the monster roll's unbounded `Taken` too), the same affixes and the same RNG state after; the control reorders the pool. Pins: `loot`'s two allocation counters fall. Sitting rows: `loot,horde`. `cut.py … loot system.loot_roll mean <cut>` → exit 0. `state_pair.py` on `loot:default` → `equal`.
- **Commit:** `perf(kit): build an item roll's affix pool once`
- **Moves:** `loot.json`, downward

### Step 13: KP9, `projectile_tick`'s lookups

- **Files:** `overlap/{projectile,grid}.rs`, `tests/{projectile,grid}.rs`
- **Change:** a round copies `Projectile`'s fields in the mutable read it already makes; the hitter's `Emitter` and `Source` are read once a round; `first_contact` is tested before `spares` and `Tags`; the rounds sort through Step 8's helper, if it landed; a grid query over one cell skips its sort and dedup. Reads after `bounce`, `turn_to` and `finish` stay, since those write.
- **Done-when:** §2.5 with fragment `round_copy`: seeded volleys with pierce, chain, fork and bounce read the same hits in the same order and the same state lines as the reference; the control drops a re-read after `bounce`. Sitting rows: `bullets,volleys,horde,fray`, GAMES. `cut.py … bullets system.projectile_tick mean <cut>` → exit 0. `state_pair.py` on `bullets:default`, `volleys:default` → `equal`.
- **Commit:** `perf(kit): read a projectile round's components once`
- **Moves:** counter pins of `bullets`, `volleys`, downward

### Step 14: KP10, quiet sim holders

- **Files:** `damage/effects.rs`, `tests/effects.rs`
- **Change:** read `sim-fast`'s `system.effect_tick` in Step 5's sitting first: under the floor, the item is `dropped` and the step commits the plan alone. Otherwise the ticker classes a holder as quiet when nothing is pending, every instance is a sim status with no suppressor and no look, and its `SimState` is absent or not yet due; a quiet holder's visit does only what today's visit would have done to state, which is nothing, and `ensure_table` still runs once a step when any holder would have run it. `count_down` leaves a quiet instance's time alone, as today. The `#[inline(never)]` at `:5380` stays.
- **Done-when:** §2.5 with fragment `quiet_holders`: a World of quiet, due, pending, suppressed and looked-at holders ticks to the same state lines and the same events as the reference over 600 steps; the control makes a quiet holder due mid-run. Sitting rows: SIM, `spread,horde,items`, GAMES; `spread`'s `system.effect_tick` p95 quoted. `cut.py … sim-fast system.effect_tick mean <cut>` → exit 0. `state_pair.py` on `sim:fast`, `sim:default`, `spread:default` → `equal`.
- **Commit:** `perf(kit): pass over effect holders with nothing due`
- **Moves:** none expected

### Step 15: KP11, a look's candidates

- **Files:** `ai/perception.rs`, `tests/perception.rs`
- **Change:** first prove from `View::reaches` that it rejects every point farther than the sight's reach; if it can accept one, the item is `stopped`. Then each filter's candidate list gains cell buckets holding candidate indices, built with the list; a look gathers the buckets its reach covers, sorts the indices ascending and runs today's loop body over them, so the candidates it tests keep the World's order.
- **Done-when:** §2.5 with fragment `look_buckets`: over seeded crowds with looks at a cell's edge, a reach of zero, floors and a candidate on the look's own cell, each look sees what the full walk sees, in order; the control shrinks the covered cells by one. Pins: `allocated_bytes` may rise by the buckets, quoted. Sitting rows: `perception,encounters,squads,minds,floors,sim`. `cut.py … encounters system.perceive mean <cut>` → exit 0. `state_pair.py` on `encounters:default`, `perception:default` → `equal`.
- **Commit:** `perf(kit): bucket a look's candidates by cell`
- **Moves:** counter pins of `perception`, `encounters`, `squads`, `sim*` in the two allocation counters

### Step 16: `D-311`'s map

- **Files:** `nav/{navigator,search}.rs`, `tests/navigator.rs`
- **Change:** §2.6. A candidate under the floor: its reading in the evidence row, no source change, the plan alone committed.
- **Done-when:** the gated profiles' readings quoted; when taken, §2.5 with fragment `mapped_searches`: the pool at 1, 2, 4 and 8 workers against serial reads the same paths, the same order of results and the same state lines, with the control applying results out of order; `TUNGSTEN_KIT_RECIPE_WORKERS=8 cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok.`; sitting rows SIM, `navigation,crowd,floors,encounters` → no row `regressed`, and `cut.py … <the row read> system.navigate mean <2.5 % of that row's gate total>` → exit 0, else the change is restored.
- **Commit:** `perf(kit): fork navigate's served searches` or `docs(plans): the kit perf pass's map reads under its floor`
- **Moves:** none expected

### Step 17: Close

- **Files:** this plan (deleted), `ROADMAP.md`, `docs/perf/benchmarks.md`, `docs/known-issues.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, the files that cite this plan
- **Change:** (a) The close sitting against BASE over every row, GPU rows included. (b) The checks. (c) The benchmarks doc: a reference-machine line for each row an item moved, and 9.2's levers gain §2.7's rows and every item not `done`. (d) Known issues: the `sim` rows' prices row and `spread`'s `effect_tick` row rewritten to the close's readings or removed; `crowd`'s `influence` row and the `gpu` row's re-homed to 9.2 and the next GPU work; the two sim restore rows re-homed from "8.11's save work" to 9.1's. (e) `ROADMAP.md`'s five Later lines naming 8.11: one a `done` item answered is deleted, the others name 9.2. (f) One decision at the next free ID, by the tungsten-decision skill, with its index row: what the pass landed, §2.2's rule as the standard for later perf work on the kit, and the levers it left. (g) The plan and its citations deleted; `phase-8`'s line names 8.11 landed and 8.4 next to plan.
- **Done-when:** `pgrep -x nxcodec.bin` → exit 1; `WGPU_BACKEND=vulkan just perf sitting --base <BASE> --wait-quiet 900` → exit 0, no row `regressed`, each of 01's, the template's and the GPU rows' verdicts quoted; `cut.py` on each `done` item's target against BASE, quoted, not a gate; `just check` → exit 0; `just smoke` → exit 0, `Benchmarks passed: N/N` with N = 62, plus 1 if Step 2 landed, plus 2 if Step 3 did; `just perf-test` → exit 0; `just perf counters` → exit 0; `just api-check` → exit 0; §2.2's items 1 to 3; `rg -q 'kit-perf-pass' docs crates examples scripts .claude AGENTS.md; test $? -eq 1`; `just repo-check` → exit 0.
- **Ends with:** the commits, each item's state and numbers, the close sitting's folder, what the owner should try (`TUNGSTEN_BENCH=sim TUNGSTEN_BENCH_PRESET=fast cargo run --release -p example-02-bench`, against its frame time before), the next prompt

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | KP1 through a stamp in core (one additive accessor) or in the kit alone (`ensure_table` once a loop, a crate-private settle without it) | Core: it is exact by construction. The kit-only form is exact only while nothing in a loop changes the registry, which no test can show for every caller |
| Q2 | The pass's share of the week | 90M weighted units, `D-334`'s per-plan 12 %. The owner changes it by editing §2.9 before the run; the lines scale with it |
| Q3 | A missed cut restores a change that is digest-equal and lowers a counter pin | Yes, as the redo row says; the item's lever line keeps its diff's summary and measured fall for 9.2 |
| Q4 | `fray` as one bench or as presets on `bullets`, `encounters` and `horde` | One bench: a preset on an existing bench puts a new workload under a row's name. Step 3 skips whole if it runs long |
| Q5 | Row state at a run's end only, or per frame on the `bench:` line | The end only: a per-frame digest of `sim`'s World would be the row's largest cost and change its capture digest |
| Q6 | The cuts of KP7, KP9 and KP11 are small in ms (0.070, 0.029, 0.047), near the sitting's absolute thresholds | Kept: each is above `τ_abs` for a system (0.02 ms). A cut the gate rescales under 0.02 ms drops its item |
| Q7 | `docs/LLM_INDEX.md` has 7 bytes free, so `fray.rs` gets no row | None: its row in the benchmarks doc is the map to it |

## 5. Invariants

- **May move, each with its step and new value in the evidence row:** counter pins under `examples/02_bench/src/tests/guards/` and 01's `pit.json` and `play.json`, in `allocations` and `allocated_bytes` alone, downward but where a step says its index may raise bytes; `api/tungsten-core.txt` and `api/tungsten.txt` by Step 5, additions only; `scripts/perf-rows.json` by Steps 2 to 4 (owned entries and two rows, no `workload_version`); the smoke total 62 → up to 65 and the knobs count 41 → up to 43, by Steps 2 and 3 as each lands; "thirty-one benchmarks"; new lines of `examples/02_bench/src/tests/guards/digests.txt` by Steps 1 to 3.
- **Must not move:** every line of `crates/tungsten/tests/fixtures/kit/digests.txt`; `KIT_RECIPES_HASH` and `SIM_RECIPES_HASH`; a written line of the guards' `digests.txt`; each guard's `archetype_moves`, `spawned`, `despawned`, `events_sent`, `max_sprite_batches` and `max_sprite_instances`; the schedule snapshots (`KIT_FIXED_UPDATE`, the template's `SCHEDULE`); core's physics hashes; every reference image; a saved form; an existing row's workload, `workload_version` and capture digests; a public signature (additions only); the nine ignored differential tests' state; any decision's text.

## 6. Stop conditions

- Step 1's first `just check` fails, or its oracles cannot be made stable: the plan stops and reports. Without them nothing later can be called digest-equal.
- Step 4's sitting cannot run valid: the plan stops and reports; no item starts on plan-time readings.
- Step 2 or 3 fails a check: restore its files, mark it skipped with the gap in known issues, carry on. Later steps drop `sim-work` or `fray` from their row lists.
- A done-when check fails in Steps 5 to 16: restore the step's files (`git show HEAD:<path> > <path>`), set the item's state, commit the plan alone, and run the next. KP10 reads KP1's sitting; KP9's sort uses KP4's helper only if it landed; Step 16 follows whatever landed. No other step depends on another.
- Any of §2.2's five differs: the change is not digest-equal and is restored. No recipe pin, state line or ignored test is rewritten to make it pass.
- A counter other than the two allocation counters moves, or one of them rises unexplained: restored.
- §2.9's lines.
- `pgrep -x nxcodec.bin` finds the encoder before a sitting: wait in the background (`until ! pgrep -x nxcodec.bin >/dev/null; do sleep 15; done`), up to 30 minutes, then end the session with the resume point in the evidence log. No sitting runs with `--allow-background`, and nothing writes to the tree while one runs.
- `df -h .` shows under 15 GB free before a build: `just clean-target --apply` first.
- `just status` shows another session writing in the tree: nothing that writes until it ends.

## 7. Critique

gpt-6-astra through `critique --repo` at xhigh (the default model is refused here), 2026-12-09, reading this plan uncommitted on `4988676d`, round 1. The windows read 0 % of the 5 hours and 94 % of the week before it, so the round ran with a 2,000-token output cap and a focus note asking for at most 14 commands. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 296.6 s, tokens in 648703 (cached 594432), out 7901 (reasoning 3790), commands 10, output 179.5 KB (largest 79.1 KB), usage 5h 0% → 24%, week 94% → 97%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | High: KP6's partition at the budget drops the overdue holders today's selection keeps | `crates/tungsten-kit/src/sim/pass.rs:2234-2240`: `i < budget \|\| due < overdue` over the `(due, key)` order | Confirmed | Step 10's change 5 partitions at `max(budget, overdue count)`; its test gains a backlog with more overdue holders than the budget, and the control fails on it |
| 2 | Steps 6 and 10 filter tests by file name, but the suites mount by module | The `#[path]` mounts: `sim/pass.rs:2293`, `sim/weather.rs:602`, `ai/mind.rs:2692`, `ai/smart.rs:2037`, `ai/behaviour.rs:1084`, `sim/skip.rs:374` | Confirmed | Module-path filters in both steps; Step 4 records each command's passed count as its base |
| 3 | The five digest checks do not read unsaved state: a mind's run, tokens, slots, `Reservations` | `crates/tungsten-core/src/save/state.rs:49-52`; `Reservations` is an unsaved resource | Confirmed | §2.2 says what the five do not show; §2.5's reference is asserted on every call where it is a pure read, and run on a second World where it has effects |
| 4 | A share of the mean, a cut on p50; KP4 summed medians | §2.4 as written; `cut.py` reads any statistic and sums a run's metrics before the mean | Confirmed | Share, target and cut are means. KP6's target 3.5 % → 2.5 %: its five changes were estimated at 18.5 % of the system |
| 5 | KP4's and KP6's controls assumed an unstable sort reorders equal keys, and a tie-break the reference lacks | `sim/pass.rs:2234` sorts unstably by `(due, key)` and nothing more | Confirmed | Both controls perturb an order the reference guarantees; each step gains a test that its keys are unique |
| 6 | With Step 2 skipped, Step 3's 65/65 and the close's totals cannot be met | `scripts/smoke-examples.sh:518`: 62 | Confirmed | Steps 3 and 17 and §5 give the total for each combination |
| 7 | The gate asks exit 0 yet allows a regression, on which the runner exits 1 | `docs/perf/profiling-workflow.md:164`: exit 0, 1 on `regressed` or `unresolved`, 3 on `invalid` | Confirmed | Step 4 accepts exit 1 with each row quoted; an `unresolved` row is sat again once; exit 2 or 3 is the stop |
| 2.1 | KP6's partition index can equal or pass the backlog's length, where `select_nth_unstable_by_key` panics | `crates/tungsten-kit/src/sim/pass.rs:2234-2240`; the standard library's contract for the index | Confirmed | `n` is clamped to the length and a whole backlog is taken without a partition; the test covers a backlog equal to the budget and one all overdue |
| 2.2 | A target row still `unresolved` after its second sitting would fix its items' cuts from readings that did not repeat | `scripts/perf.py:752-762`: `unresolved` is a rerun whose own A/A failed | Confirmed | Such a row fixes nothing at the gate: its items sit it against itself before their step and take share and cut there, or read `dropped` |

Round 2, the same day and model, read the plan without this section and the log, with a focus note of round 1's seven changes and a cap of six commands; its rows are 2.1 and 2.2. The round was due since round 1 changed done-when checks. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 165.2 s, tokens in 242755 (cached 198272), out 4039 (reasoning 2662), commands 5, output 47.2 KB (largest 18.6 KB), usage 5h 24% → 32%, week 97% → 99%`. No third round.

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-09 | Landed | Before the change: `just check` → exit 0, `Summary [  72.693s] 7084 tests run: 7084 passed, 75 skipped`; `cargo test -p tungsten --locked --lib kit_recipes` → `test result: ok. 385 passed; 0 failed; 0 ignored; 0 measured; 1102 filtered out` (the base count). `TUNGSTEN_KIT_DIGESTS=write cargo test -p example-02-bench --locked guards_` → `test result: ok. 41 passed`, 41 lines written; the plain command three times (twice, then once after the review's fixes) → `test result: ok. 41 passed` each; `git diff --quiet` on `digests.txt` → exit 0, staged first so it compares the written pins (untracked, the check is empty). Nine rows register no value and pin the empty digest `cbf29ce484222325` (`physics`, `physics-sparse`, `ecs`, `churn`, `terrain`, `friction`, `slopes`, `blast`, `boot`), now said in the benchmarks doc. `cargo test -p example-02-bench --locked state_pin` → `test result: ok. 2 passed` (`state_pins_name_the_guarded_rows`; `state_pin_moves_with_one_stat`: one holder's `food` an ulp up reads another digest, put back the first). Control: `sim`'s line one bit off → `guards_sim` fails `state pin moved: sim db87909686f15f7b -> db87909686f15f7a`; the line restored. `TUNGSTEN_KIT_DIGESTS=bogus` fails naming the three values. `git diff --quiet -- 'examples/02_bench/src/tests/guards/*.json'` → exit 0. `TUNGSTEN_BENCH=sim TUNGSTEN_BENCH_PRESET=min TUNGSTEN_SMOKE_FRAMES=30 TUNGSTEN_BENCH_STATE=1 RUST_LOG=bench=info cargo run --release -p example-02-bench` twice → one line each, `bench-state: 10af8b70a96c5f48` both; unset → none. `ls perf-runs/20261209-kit-perf-plan/tools/` → the nine scripts of §2.8 (and `fold.py`, `profile_rows.sh`). `/code-review medium`: six findings; mode checked before the Linux return (fixed); stale and missing rows named by the test (fixed); the empty-digest rows, the digest's place before the last frame's command flush and a window run's log on close alone written into the docs; the state before the counters stands (a moved state stops a counter rewrite), said in `pin`'s doc. After: `just check` → exit 0, `Summary [  72.356s] 7086 tests run: 7086 passed, 75 skipped`. `asset-session.py --plan kit-perf-pass` → 13.81M | `examples/02_bench/src/tests/guards/digests.txt` |
| 2 | 2026-12-09 | Landed, one deviation | `cargo test -p example-02-bench --locked guards_sim` → `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 49 filtered out`, run twice before the review's fixes and twice after (Step 1: 7); `guards_sim_work` at `min`: stored 7, cleared 7, framed 14, laid 3, one storyteller check and one story over the window. `git diff --quiet -- examples/02_bench/src/tests/guards/sim.json examples/02_bench/src/tests/guards/sim-fast.json` → exit 0; `digests.txt`'s diff is the one addition `+sim-work d90c047c360d5e31`. `WGPU_BACKEND=vulkan just perf run sim-work --repeat 3` → exit 0, `sim-work: valid; digest ac3f02e23bef6773` (`perf-runs/20261209T204858Z-sim-work/`, after the review's fixes; `…T203910Z-sim-work/` before them, the same digest), each run p50/p95 `system.hauling` 0.35/0.45, `system.construction` 0.02/0.06 and `stage.update` 51.59–51.94/54.44–54.74 ms, 18.3 s a run (a third of the default deadline, as `sim`), the three guards ok. Deviation from §2.3: the row hosts `storyteller` and `hauling_lay` but does not own them, so it owns `system.hauling`, `system.construction` and `stage.update`. The storyteller checks at most every 0.01 world hours (36 frames at speed 1), and a check and a lay each cost under the capture's 10 µs, so both read 0.00 ms at p50 in both captures (`hauling_lay` p95 0.01). The guard asserts their work instead, and the doc's `sim` section says so. Owned entries added: `items` `system.ground_item_tick`, `areas` `system.residents_tick`, `cutscene` `system.cutscene_move`, `minds` `system.smart_objects`, `crowd` `system.ai_queue`, and on `sim`, `sim-fast` and `sim-front` `effect_tick`, `behave`, `think`, `stats_apply`, `navigate` and `space_membership`, each p50/p95. `just smoke` → exit 0, `Benchmarks passed: 63/63`, run before the review's fixes, which leave the state and counter pins unchanged. `just perf-test` → exit 0. `just repo-check` → exit 0, before and after the fixes. `cargo fmt --all -- --check` → exit 0. `just lint` → exit 0. `just check` → exit 0, `Summary [  68.574s] 7087 tests run: 7087 passed, 75 skipped`. `/code-review medium` raised 6 findings. (1) A frame with no fixed step counted and moved a stored stone again: fixed, since a stone not yet swept now waits. A first version of the fix, `extend`, moved `sim-work`'s counter pin by 7 allocations (224 bytes); `append` kept the pin. (2) `faint` overwrote a carrier's own `Health`: fixed, a carrier holding one is passed over. (3) `laid` would count a cargo lost to a missing ground prefab: stands, because `pick_up` refuses a cargo with none (`hauling.rs:545`). (4) The unowned pair: this row's deviation. (5) A missing comma in the presets line and (6) the stated item distances: both fixed. `asset-session.py --plan kit-perf-pass` → 27.50M. | `examples/02_bench/src/{sim.rs,tests/guards.rs,tests/knobs.rs}`, `…/tests/guards/{sim-work.json,digests.txt}`, `scripts/{perf-rows.json,smoke-examples.sh,test-smoke-examples.sh}`, `docs/perf/benchmarks.md` |
| 3 | 2026-12-09 | Landed | `cargo test -p example-02-bench --locked guards_fray` → `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out`, twice after the pins were written and twice after the review's fix (the pins unchanged). At `min` over the 60-frame window: at most 40 walkers, 41 bolts, 40 walking, 14 under a hit stop, 19 holding threat, 40 holding passive lines and 40 lamps following; waves 16 → 17; marks 167 → 225. `digests.txt`'s diff is the one addition `+fray 1c1def56eedb3cd1`, and `guards/fray.json` is new. `WGPU_BACKEND=vulkan just perf run fray --repeat 3` → exit 0, `fray: valid; digest 1967ac447f8b9e49` (`perf-runs/20261209T210938Z-fray/`, after the review's fix; `…T210315Z-fray/` and `…T210336Z-fray/` before it, digest `44a8b9ec30243f69`, the `bench:` line one counter shorter). Each run: p50/p95 `system.walker` 0.04/0.14 ms and `stage.update` 0.27/0.56–0.57 ms; 0.51 s a run; the two guards ok; `bench.bolts` p50 102. Owned: `system.walker` and `stage.update`, since the other hosted systems read 0.01 ms or less at p50 at `default` (`waves` 0.00, `threat` 0.00, the hit stop's four 0.00, `handlers` 0.00, `point_follow` 0.01, `passives_apply` 0.00). The row's largest systems are `platformer_controller` 0.06, `projectile_tick` 0.05 and `walker` 0.04 ms. `just smoke` → exit 0, `Benchmarks passed: 65/65`, before the review's fix, which changes only the `bench:` line. `just perf-test` → exit 0. `just repo-check` → exit 0 (`Repository QA: 0 error(s), 33 note(s)`). `cargo fmt --all -- --check` → exit 0. `just lint` → exit 0 after `f32::midpoint` replaced a hand-written midpoint (both give 960). `just check` → exit 0, `Summary [  68.632s] 7088 tests run: 7088 passed, 75 skipped`. The knobs test reads 43 rows. Known issues gain the kit perf pass's group, with one row: the three press-driven systems no row hosts, and the hosted systems no metric times. `/code-review medium` raised 2 findings: (1) the `bench:` line left out `bolts`, which the doc lists: fixed, and the capture taken again; (2) the doc's counter order: it matches once `bolts` is written. `asset-session.py --plan kit-perf-pass` → 29.87M, 2.4M for the step. | `examples/02_bench/src/{fray.rs,main.rs,tests/guards.rs,tests/knobs.rs}`, `…/tests/guards/{fray.json,digests.txt}`, `scripts/{perf-rows.json,smoke-examples.sh,test-smoke-examples.sh}`, `docs/perf/benchmarks.md`, `docs/known-issues.md` |
| 4 | 2026-12-10 | Landed, one deviation | `pgrep -x nxcodec.bin` → exit 1. `WGPU_BACKEND=vulkan just perf sitting --base v0.122.0 --cpu-only --wait-quiet 900` → exit 3, `perf-runs/20261209T212452Z-sitting/`, 9,916 s; the base compiled from the `v0.122.0` export (`Compiling tungsten-kit v0.122.0 (…/target/perf/base-tree/crates/tungsten-kit)`, 5m 22s). Every row reads `ok` but these: `items invalid`; `sim regressed system.effect_tick p50, system.effect_tick p95`; `sim-fast regressed stage.update p50, system.effect_tick p50, system.effect_tick p95`; `sim-front regressed system.effect_tick p50, system.effect_tick p95`; `sim-work new`; `fray new`. **`items`:** its tree side failed `bench.labels constant` in 201 of 299 frames (`labels=398` at measured frame 2). `b6d2918e` (8.10) draws no label for a ground item taken in the frame, so on the tree `labels` equals `ground` (mean 398.52 both), where the release labelled 400 every frame. The guard is now `bench.labels == bench.ground` (`counter_eq`). The one retry, `--base HEAD --rows items`: a first attempt's base build finished in 0.13 s and ran the release's binary, since `git archive` gives the export the commit's time (21:10), older than the gate's base build. It read `new` with the A side invalid, and is not counted. With `target/perf/base-aligned` removed, the retry (`perf-runs/20261210T000853Z-sitting/`) rebuilt the base (`Compiling tungsten-kit … base-tree`, 6m 00s) and read `items ok`: A/A all `unchanged`, the guard ok in all four captures, digest `e43e5bffdac3e45e`. Deviation: the plan makes exit 3 §6's stop after one retry; the retry sat against HEAD because the release fails the corrected guard through the bug 8.10 fixed. **Regressed** (a finding, in known issues with the stale base build): `effect_tick` means 17.25 → 18.69 ms (`sim`), 69.09 → 74.87 ms (`sim-fast`), 16.65 → 17.92 ms (`sim-front`), about +8 %; `stage.total` +4.4 to 5.2 %. **(b)** `shares.py` over the tree side of every Phase 8 row → `perf-runs/kit-perf-pass/gate/shares.txt`, 25 rows. **(c)** Gated profiles at 5,000 Hz (`perf-runs/kit-perf-pass/gate/{profile,fold}/`) of `sim`, `sim-fast`, `sim-catchup`, `minds`, `encounters`, `bullets`, `horde`, `loot`, `sim-work` and `fray`. Classes: `sim ensure_table` 50.7 % of `sim-fast` (KP1); smart objects 51.7 % of `sim-catchup` (KP2); sorts in `think`, `navigate` (`Runner::run`) and `behave` 1.9 % each of `sim`, 5.6 % together (KP4). KP11's 46 % loop fraction cannot be read again: `encounters` holds 3,234 samples at this rate and its perception runner shares `Runner::run` with navigate's, so it carries the plan's fraction onto the gate's 17.4 %. **(d)** Sweep exponents: `sim` `sim_pass` 1.12, `space_membership` 1.54, `think` 1.32, `stats_apply` 1.37, `effect_tick` 0.40; `sim-fast` `sim_pass` 3.57 (72.7 ms at ×2), `space_membership` 2.15, `behave` 1.72; `minds` `think` 2.59; `encounters` `perceive` 1.03, `think` 1.53; `perception` `perceive` 2.20; `sim-work` `hauling` 2.02; `fray` `walker` 0.98, `platformer_controller` 0.98 (`perf-runs/kit-perf-pass/gate/sweep/`). **(e)** `state_pair.py` with the tree's binary on both sides → `equal` for `sim:default`, `sim:fast`, `sim:front`, `sim:sweep`, `sim:catchup`, `sim:save`, `sim:work`, `horde:default`, `loot:default`, `bullets:default` and `encounters:default`. **(f)** §2.4's gate column filled. KP5 is dropped at 4.95 % (2.39 of 48.32 ms); KP10's share comes from KP1's sitting. `sim-work`'s systems at 5 % or more are the town's, each already an item's. `fray`'s `platformer_controller` (13.2 %), `walker` (10.0 %) and `physics_step` (6.2 %) join §2.7, as does `hauling`'s growth; its `projectile_tick` (9.0 %) is KP9's. **(g)** Owned stats whose A/A read `noisy`, removed from the registry and the doc: `sim` `behave`, `navigate` and `space_membership` (both stats), `think` p50 and `stats_apply` p50; `sim-fast` `behave` p50, `think` p50, `stats_apply` p50 and `navigate` p95; `sim-front` `effect_tick` (both), `behave` p50, `navigate` p95 and `space_membership` p95. Bases: `cargo test -p tungsten-kit --locked --lib -- ai::smart::tests ai::mind::tests ai::behaviour::tests sim::skip::tests` → 73 passed, 5 ignored; `… -- sim::pass::tests sim::weather::tests` → 39 passed, 1 ignored. `just perf-test` → exit 0. `just repo-check` → exit 0 (`Repository QA: 0 error(s), 33 note(s)`). `docs/known-issues.md` joins the step: its done-when sends a regression there. No source change, so no review. `asset-session.py --plan kit-perf-pass` → 33.19M. | this plan, `scripts/perf-rows.json`, `docs/perf/benchmarks.md`, `docs/known-issues.md` |

## Follow-ups
