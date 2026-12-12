# Deep perf pass: sim, physics, render (off-roadmap, part of 9.2)

- **status:** in progress
- **goal:** Cut the high-stress rows toward 60 fps (16.7 ms at p50) and lower p50, p95 and p99 on every stress row, by an ordered, finite list of exact items chosen from the gate's leaf profiles and priced by three area leads and their verifiers, each landed against one base at its floor or restored (`D-344`).
- **non-goals:** 9.1's budgets; a lever that changes pixels (a proposal with its sheet, never landed); a structural lever that changes results (none fits the day, §2.3); `unsafe`; a new dependency or thread; a row's workload (no `workload_version` moves); 8.5's plan and its files. Items not started by 2026-12-12T21:59Z join the benchmarks doc's levers for 9.2 with their patches.
- **files to touch:** per step in §3; the close: `docs/perf/benchmarks.md`, `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, this plan (deleted).
- **ordered steps:** (1) KP10 and KP6; (2) S5 and S2; (3) S4, SPEED-BITSET and BURN-LIST; (4) S3 and COMPACT; (5) KP5 and EFFECT-MASK; (6) ROUND-MEMO and CONSUME-1; (7) NAV-SLOWED; (8) close.
- **done-when:** every step's done-when passes or its item is restored and marked skipped, quoted in the evidence log; the close's full sitting against `cda30f04` reads no owned metric `regressed` in both pairs and every judged pair's digests equal; `just check` passes; the plan deleted with its citations and its item out of Now.

Off-roadmap item `deep-perf` in [ROADMAP.md](../../ROADMAP.md)'s Now, from the owner's prompt of 2026-12-11 and its answers (`D-344`). Written 2026-12-12 at `cda30f04`. Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md), the [tungsten-perf skill](../../.claude/skills/tungsten-perf/SKILL.md) and the [operating rules](../operating-rules.md); this plan records only where it differs.

## Context digest

The owner asked for one session that plans and runs a deep pass on the simulation (8.9's living-world rows and the ECS, query and kit paths under them), physics and rendering, pulling part of 9.2 forward without 9.1's budgets (`D-344`). It repeats the engine perf pass's method: one base for every sitting, `cda30f04`, read by the gate sitting `perf-runs/20261212T001143Z-sitting/`; a big lever's probe timed alone before this plan names it; a step's own move read as a difference of sittings. It stands on `D-226` (sittings), `D-298` and `D-300` (the physics pool and its spin), `D-311` (the systems' map), `D-341` (state digests, the differential tests) and `D-342` (kit perf work on five digest checks, a test-only reference for state no digest reads). Evidence, named apart from this plan, is `perf-runs/20261211-sim-physics-render/` (machine-local): the `README.md` log, `gate-read.txt`, `profile/`, `sweep/`, the leads' and verifiers' reports in `agents/`, the prototypes' patches and notes in `proto/`, `timed/` and `tools/`. The profiles' reports took nine hours (inline resolution), so the day holds exact items only. 8.5's `template-final-pass` runs after this pass.

## 1. Audit

Read at `cda30f04` through the gate sitting (20 runs a row, means of the runs' p50 / p95 / p99) and the frame-gated profiles of every stress row (`profile/`, shares of all samples in the measured frames).

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | Gaps to 16.7 ms at p50 (`stage.total`): `sim-fast` 28.08 (11.4), `sim-work` 26.06 (9.4), `sim-front` 24.40 (7.7), `e01-stress` 24.29 (7.6), `sim` 24.00 (7.3), `sim-sweep` 23.88 (7.2), `e01-shock` 19.68 (3.0; p95 47.89, p99 57.52). Tails: `e01-pit` 15.29 / 22.76 / 25.61, `blast` 12.96 / 18.99 / 21.75. `gpu-throughput` 12.95 (`extract` 11.02). A skip 7.8 s, a catch-up load 323 ms, a save 571 ms. | `gate-read.txt` |
| A2 | The sim rows run 98.5 % of their samples on the main thread; the map workers idle. Serial on `sim-fast`: `behave` 6.04, `think` 4.74, `effect_tick` 4.46, `navigate` 4.31, `stats_apply` 2.22 ms. | `profile/sim.threads.txt`, `gate-read.txt` |
| A3 | `sim-fast`'s leaves: libc `memcmp` 8.3 % (string keys missing in `DataRegistry::get`'s B-tree walk), `stats::write_each` 7.9 % (`Applied::of` 56 %, `has_curves` 42 %: two heap derefs a holder), `effects::Ticker::run` 6.9 %, `Order::sort` triples 5.3 %, `Reservations::of` 4.6 % (a hashbrown probe that misses cache), `Runner::resolve`/`run` 8.0 %. | `profile/sim-fast.leaf.txt`, `agents/sim.md` |
| A4 | `sim`, `sim-front`, `sim-work`: `spaces::membership` 4–5 % (a linear `contains` over the outdoors occupants, `crates/tungsten-kit/src/sim/spaces.rs:1047`: exponent about 2 in the sweeps, 0.14 → 8.44 ms at 0.25–2×), `pass::derive` 4.3 %, `mark_at` 3–4 %, `gather_into` and `run_event_into` about 2 % each, the backlog sorts about 2 %. | `profile/sim.leaf.txt`, `sweep/sim.table.txt` |
| A5 | `sim-catchup`: SipHash 21 %, `Reservations::free_place` 25.9 % inclusive (a `(0..capacity).find` probe of `by_place`); its load grows with exponent 1.5–1.7 in `area_rows`. | `profile/sim-catchup.leaf.txt`, `sweep/sim-catchup.table.txt` |
| A6 | Physics rows: `narrow_slot` 20–30 %, `substep_rest` 12–18 %, `build_work` 12–14 %, `solve_contacts` 7–12 %, `pool::work` 5–11 % (24.8 % on `e01-shock`: the arrival search inlined, not spin). `e01-stress`: 58.6 % main thread, 35.1 % the physics stepper; 01's `exposure_of` 5.5 %, `ball_look` 2.8 % (65 % of it `DataRef::id`). | `profile/e01-stress.leaf.txt`, `agents/physics.md` |
| A7 | `gpu-throughput`: `extract_into` 84.6 % plus memmove; the row scrolls its camera at 600 px/s under factor-0 parallax layers, so all 400,000 instances change every frame and a kept-instance lever saves nothing there. | `profile/gpu-throughput.leaf.txt`, `agents/render.md` |

## 2. Design

### 2.1 Items

Every item is **exact**: every row's state digest equal to the gate's, `D-342`'s five checks for kit work, 01's stills byte-equal for physics and 01 items. None needs a decision beyond `D-344`. Expected savings are the leads' and verifiers' (measured where marked m); each item is judged on its own metric, so two items whose judged systems are disjoint share a step's sitting (§4 Q2), each with its own commit. The floor is the item's own move (§2.2) as a share of its metric's reading before the step.

| # | Item | Patch | Judged on (its own metric) | Floor | Expected |
| --- | --- | --- | --- | --- | --- |
| I1 | KP10: the effect ticker skips holders whose instances are all quiet sim statuses (`crates/tungsten-kit/src/damage/effects.rs`) | kit pass `step-14/kp10-dropped.patch` | `sim-fast` `system.effect_tick` p50 | −35 % | −51 % m (4.51 → 2.21 ms); `sim-fast` update −2.3 m |
| I2 | KP6: `sim_pass` without per-event clones, an early `derive`, kept solve scratch, one scan a round, a partial backlog selection (`crates/tungsten-kit/src/sim/pass.rs`) | kit pass `step-10/kp6-dropped.patch` | `sim-work` `system.sim_pass` mean | −8 % | update −1.8 m on `sim-work`, −1.5 on `sim`; `sim_catchup` −20 m |
| I3 | S5: `Stats` keeps its four known values, their mask and a curve flag inline (`crates/tungsten-kit/src/foundation/stats.rs`) | `proto/stats-inline.patch` | `sim-fast` `system.stats_apply` p50 | −35 % | −1.6 ms (`write_each` 2.19 ms, 85 % of it the two derefs) |
| I4 | S2: the `PlaceIndex` by entity slot, a held-place bitset for `free_place`, a hand-rolled FxHash (`crates/tungsten-kit/src/ai/smart.rs`, `foundation/fast_hash.rs`) | `proto/place-index.patch` | `sim-catchup` `system.sim_catchup` p50; `sim-fast` `system.think` p50 | −12 %; −10 % | catch-up 323 → about 230 ms; `sim-fast` −1.45 |
| I5 | S4: `Order::sort` keeps the last order when the input repeats and its keys still ascend strictly (`crates/tungsten-kit/src/foundation/saved.rs`) | wave 2 `proto/order-reuse.patch` | `sim-fast` `stage.update` p50 | −2 % | −1.1 ms |
| I6 | SPEED-BITSET: 01's `FastBodies` filled by a `PreviousVelocity` column scan (`examples/01_platformer/src/features/elements/systems.rs`) | wave 2 `proto/speed-bitset.patch` | `e01-stress`: the impact readers' system means, summed | −0.25 ms | −0.45 to −0.55 ms |
| I7 | BURN-LIST: one burning list a step for 01's four fire readers (`elements/systems.rs`, `audio/systems.rs`) | wave 2 `proto/burn-list.patch` | `e01-stress`: `fire_spread`, `fire_exposure`, `audio_crackle` and the douse, summed | −0.25 ms | −0.5 ms |
| I8 | S3: `DataRegistry` finds an ID by a hash map beside its sorted map (`crates/tungsten-core/src/assets/data.rs`) | wave 2 `proto/registry-hash.patch` | `sim-fast` `stage.update` p50 | −1.7 % | −0.95 ms (`memcmp` 8.3 %) |
| I9 | COMPACT: narrow slots record contact pairs only, the impulses zeroed by one fill (`crates/tungsten-core/src/physics/step/`) | wave 2 `proto/narrow-slots.patch` | `e01-stress` and `blast` `system.physics_step` p50 | −1.7 % each | −0.47 / −0.51 ms; `e01-shock`'s top frames −1.5 |
| I10 | KP5: the occupants' `contains` by a set beside the lists, a slot index for `occupants_mut` (`crates/tungsten-kit/src/sim/spaces.rs`) | wave 2 `proto/membership-set.patch` | `sim-work` `system.space_membership` mean | −20 % | −1.04 ms on `sim-work` (2.79), −0.85 on `sim` |
| I11 | EFFECT-MASK: `Effects` keeps a mask of its instances' ID hashes, unsaved (`effects.rs`) | wave 2 `proto/effect-mask.patch` | `e01-stress` `system.ball_look` p50 | −25 % | −0.5 to −0.65 ms |
| I12 | ROUND-MEMO: a sim round's world tags and world stats read once a round time (`pass.rs`, `weather.rs`) | wave 2 `proto/round-memo.patch` | `sim` `system.sim_pass` mean | −6 % | −0.9 ms on `sim`, `sim-front`, `sim-work` |
| I13 | CONSUME-1: the narrow slot carries the consume loop's pure reads (`crates/tungsten-core/src/physics/step/`) | wave 2 `proto/narrow-slots-consume.patch` | `e01-stress` `system.physics_step` p50 | −2 % | −0.58 m (its probe, 2026-11-24) |
| I14 | NAV-SLOWED: `slowed()` reads its resources once a pass and bands from a dense table (`crates/tungsten-kit/src/nav/navigator.rs`, `ai/neighbours.rs`) | wave 2 `proto/nav-slowed.patch` | `sim-fast` `system.navigate` p50 | −4 % | −0.3 to −0.4 ms |

### 2.2 Reading a step

- One base, `cda30f04`, for every sitting: `WGPU_BACKEND=vulkan just perf sitting --base cda30f04 --rows <rows> --wait-quiet 900 --keep`, on the step's uncommitted tree. Before each, `tools/tree_build.sh <packages>` builds the candidate as the sitting's B side does (the aligned flags into `target/perf/tree-aligned`, one cargo call a package; its log prints `Compiling` for the changed crates), so the state, digest and stills checks read the candidate and the sitting reuses that build; after each, `sha256sum target/perf/base-aligned/release/example-02-bench` equals the kept `target/deep-perf/base-bin/` copy's (`acdcfd24…`).
- An item's own move is Δ(this sitting) − Δ(the last sitting that read the metric), Δ being the mean over the two judged pairs of candidate − base (`tools/step_delta.py`; the gate is Δ = 0). The floor is that move as a share of the metric's reading in the last sitting's candidate (the gate's base for a first reading).
- Rows: **SIM** = `sim-fast`, `sim-work`, `sim`, `crowd`, `horde`, `fray`, `minds`, `navigation`, `encounters`; **E01** = `e01-stress`, `e01-pit`, `e01-play`. `sim-front`, `sim-sweep`, `sim-save`, `gpu-*` and `template` are read at the close; `sim-skip` at the gate and the close only.
- Kept: the floor met, no owned metric `regressed` in both pairs, every judged pair's digests equal (`tools/judged.py --digests <sitting> <out> <row> <row>…`). Otherwise the item is restored (§6).

### 2.3 Left for 9.2, with their numbers

- **The coloured contact solve (P1)**, timed alone (`timed/solve-color/`): `e01-stress` `physics_step` p50 13.79 → 14.62 (+0.82), p95 +1.41; `blast` p95 18.03 → 15.40, p99 20.62 → 17.41. Deterministic at 1, 2 and 6 workers; it regresses `e01-stress` and would supersede `D-067`'s remaining clause.
- **The pair list kept across frames:** keepable on 15 % of `e01-stress`'s frames (despawns and reorders break the layout), 85 % of `e01-pit`'s, 61 % of `blast`'s (`proto/keep-pairs.md`).
- **A serial solve order that breaks the dependency chain** (K interleaved streams, deterministic-changed, amending `D-063`'s order): the physics verifier's estimate −1.0 to −1.5 ms on `e01-stress` and `blast`, unprobed.
- **Structural sim levers:** `sim_pass`'s serial half by tier on the workers (−2 to −3.5 ms on `sim`, `sim-front`, `sim-work`; about 16 h); think's scoring and navigate's plan on the workers through a column lease (−0.6 to −1.4 on `sim-fast`; 10–14 h); a direct save writer (`sim-save`'s `serde_json::Value` tree, about a third of a save; a format bump).
- **Render:** a camera-free instance form for screen-locked layers (the only route to `gpu-throughput`'s extract; a pixel-proposal risk); the extract writing straight into the staging view (R3: `render_encode` −1.58 on `gpu-throughput`, about 10 h); a render thread (about 25 h); GPU particles (about 30 h, pixels).

## 3. Steps

Each item: apply its patch (`patch -p1 --forward --no-backup-if-mismatch`; `git apply` is refused), run its checks, `/code-review medium` on its diff, then the step's sitting; commit each kept item alone (`perf(<scope>): …`), with this plan's evidence row, and push. The checks per kind:

- **Kit:** `cargo test -p tungsten-kit --locked --lib` (the item's reference and negative control, `sim::differential`); `cargo test -p tungsten --locked --lib kit_recipes`, then again under `TUNGSTEN_KIT_RECIPE_WORKERS=4`; `cargo test -p example-02-bench --locked guards`; `cargo clippy -p tungsten-kit --locked --all-targets -- -D warnings` → all exit 0. On the prebuilt candidate (§2.2): `tools/timed.py states target/perf/tree-aligned/release/example-02-bench . <bench rows>` → every row's end state (`TUNGSTEN_BENCH_STATE=1`'s `bench-state:`, core's `save::state_digest`) equal to the base binary's (exit 0; exit 2 is a failed capture, rerun, never a difference); `tools/timed.py digests` on the step's rows → every capture digest (the `physics:` and `bench:` counters) equal to the gate's.
- **Core:** the kit's checks plus `cargo test -p tungsten-core --locked` (with the physics lockstep tests `*at_every_count*`) and, for physics, `just physics-release`; `nm -S` of the physics functions against `base-nm/` (a function grown, shrunk or gone is named in the evidence row).
- **01:** `cargo test -p example-01-platformer --locked`; on the prebuilt candidate, `tools/stills.py` (its default binary is `target/perf/tree-aligned`'s) → `9 of 9 equal`.
- A guard's allocation pin that moves is rewritten with `TUNGSTEN_GUARDS_WRITE=1` on that test, run twice, and named with its cause in the evidence row; its state digests must not move.

### Step 1: KP10 and KP6

- **Files:** `crates/tungsten-kit/src/damage/effects.rs`, `crates/tungsten-kit/src/tests/effects.rs` (I1); `crates/tungsten-kit/src/sim/pass.rs`, `crates/tungsten-kit/src/tests/sim_pass.rs`, the eight `examples/02_bench/src/tests/guards/sim*.json` pins (I2); this plan.
- **Change:** I1, then I2, from the kit pass's dropped patches; the plan's `status` to `in progress`.
- **Done-when:** the kit checks → exit 0; `tools/timed.py digests` on SIM, `sim-catchup`, `e01-stress`, `e01-play` → all equal; the sitting (SIM, `sim-catchup`, `e01-stress`, `e01-play`) → each item at its floor (§2.1), no owned metric `regressed` in both pairs, digests equal; KP10's old `behave` p95 reading (`regressed` in its kit-pass sitting) rechecked.
- **Commit:** `perf(kit): skip quiet sim holders in the effect ticker`, `perf(kit): sim_pass without per-event clones and full sorts`
- **Moves:** the sim guards' allocation pins (fewer allocations; I2).

### Step 2: S5 and S2

- **Files:** `crates/tungsten-kit/src/foundation/stats.rs`, `crates/tungsten-kit/src/tests/stats.rs` (I3); `crates/tungsten-kit/src/ai/smart.rs`, `crates/tungsten-kit/src/ai/mind.rs`, `crates/tungsten-kit/src/chemistry/queue.rs`, `crates/tungsten-kit/src/foundation/mod.rs`, `crates/tungsten-kit/src/foundation/fast_hash.rs`, `crates/tungsten-kit/src/tests/smart.rs` (I4); the guards' JSON; this plan.
- **Change:** I3, then I4.
- **Done-when:** the kit checks → exit 0; digests on SIM, `sim-catchup`, `e01-stress`, `e01-play` → equal; the sitting (SIM, `sim-catchup`, `e01-play`) → I3 and I4 at their floors, nothing `regressed`, digests equal. Run as two sittings, 2a (I3, with `sim-save` for the save's wider `Stats`) and 2b (I4 read against 2a): `think` reads and clones `Stats`, so I3 reaches I4's judged metrics (§4 Q2).
- **Commit:** `perf(kit): keep a stat block's known values inline`, `perf(kit): reservations by entity slot and a held-place bitset`
- **Moves:** the guards' allocated bytes where a `Stats` column grows (40 → 64 B a holder; I3).

### Step 3: S4, SPEED-BITSET and BURN-LIST

- **Files:** `crates/tungsten-kit/src/foundation/saved.rs` and the seven runners' files (I5); `examples/01_platformer/src/features/elements/systems.rs` (I6, I7), `examples/01_platformer/src/features/audio/systems.rs` (I7) and their tests; this plan.
- **Change:** I5, I6, I7.
- **Done-when:** the kit checks and 01's checks → exit 0; digests on SIM and E01 plus `e01-shock` → equal; the sitting (SIM, E01, `e01-shock`) → each item at its floor, nothing `regressed`, digests equal.
- **Commit:** `perf(kit): reuse a repeated order in Order::sort`, `perf(e01): fill fast bodies by a velocity scan`, `perf(e01): one burning list a step`
- **Moves:** none.

### Step 4: S3 and COMPACT

- **Files:** `crates/tungsten-core/src/assets/data.rs` and its tests (I8); `crates/tungsten-core/src/physics/step/{solver,mod,pool}.rs` and their tests (I9); this plan.
- **Change:** I8, then I9.
- **Done-when:** the core checks → exit 0; `just physics-release` → exit 0; digests on SIM, E01, `e01-shock`, `blast`, `physics` → equal; stills → `9 of 9 equal`; the sitting (SIM, E01, `e01-shock`, `blast`, `physics`, `template`) → each at its floor, nothing `regressed`, digests equal.
- **Commit:** `perf(core): data registry lookups by hash`, `perf(physics): narrow slots for contact pairs only`
- **Moves:** none.

### Step 5: KP5 and EFFECT-MASK

- **Files:** `crates/tungsten-kit/src/sim/spaces.rs` and its tests (I10); `crates/tungsten-kit/src/damage/effects.rs`, `crates/tungsten-kit/src/tests/effects.rs`, `examples/01_platformer/src/features/toys/systems.rs` (I11); this plan.
- **Change:** I10, then I11.
- **Done-when:** the kit and 01 checks → exit 0; digests on SIM, `sim-catchup`, E01, `e01-shock` → equal; stills → `9 of 9 equal`; the sitting (SIM, `sim-catchup`, E01, `e01-shock`) → each at its floor, nothing `regressed`, digests equal.
- **Commit:** `perf(kit): occupants by a set beside the space lists`, `perf(kit): an effect-ID mask on effects`
- **Moves:** none.

### Step 6: ROUND-MEMO and CONSUME-1

- **Files:** `crates/tungsten-kit/src/sim/{pass,weather}.rs` and their tests (I12); `crates/tungsten-core/src/physics/step/` and its tests (I13); this plan.
- **Change:** I12, then I13.
- **Done-when:** the kit and core checks → exit 0; `just physics-release` → exit 0; digests on SIM, `sim-catchup`, E01, `blast` → equal; stills → `9 of 9 equal`; the sitting (SIM, `sim-catchup`, E01, `blast`) → each at its floor, nothing `regressed`, digests equal.
- **Commit:** `perf(kit): a sim round's world reads once`, `perf(physics): carry the consume loop's pure reads`
- **Moves:** none.

### Step 7: NAV-SLOWED

- **Files:** `crates/tungsten-kit/src/nav/navigator.rs`, `crates/tungsten-kit/src/ai/neighbours.rs` and their tests (I14); this plan.
- **Change:** I14.
- **Done-when:** the kit checks → exit 0; digests on SIM → equal; the sitting (SIM) → at its floor, nothing `regressed`, digests equal.
- **Commit:** `perf(kit): slowed navigators read bands from a table`
- **Moves:** none.

### Step 8: Close

- **Files:** this plan (deleted), the files that cite it, `ROADMAP.md`, `docs/perf/benchmarks.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`.
- **Change:** the close's full sitting against `cda30f04`, `sim-skip` included; p50 / p95 / p99 of `stage.total` and `stage.update` per stress row from its captures (`tools/rows_read.py`); the benchmarks doc's reference lines for the rows that moved and its levers (§2.3, the items skipped or not started); a decision recording what landed; the plan and its citations deleted; `deep-perf` out of Now.
- **Done-when:** the sitting → every row `ok`, no owned metric `regressed` in both pairs, digests equal; `just check` → exit 0; `just repo-check` → exit 0; `tools/stills.py` → `9 of 9 equal`; `just smoke` → exit 0.
- **Ends with:** the commits, a before/after p50 / p95 / p99 table for every stress row, the proposals waiting on the owner, what to feel in 01, the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | An item misses its floor narrowly. | Restored however near, as `D-342` did; its patch and reading join the levers. |
| Q2 | Two items share a sitting. | Only when their judged metrics are disjoint; a row both reach reads their sum. After a partial restore (one item kept, one taken out), the kept tree is sat again before the next step on every row of the step's sitting that a later item is judged on (KP6 restored: `sim-work` and `sim-catchup`), so each later move reads against a sitting of exactly the kept items. |
| Q3 | An owned metric reads `regressed` in both pairs. | Retake that row alone once; `regressed` twice is real: fix within the step or restore the item that reaches it. |
| Q4 | A wave-2 patch fails its checks or is missing. | Implement it from its brief within the step if it fits an hour; otherwise skip it, named in the evidence log. |
| Q5 | Time or the meter. | No item starts past 2026-12-12T21:59Z or 70 % of the week (`tools/spend.py cd718e3e` at each step's start); the close runs regardless. |

## 5. Invariants

- **May move:** the guards' allocation and byte pins (each named with its cause in the evidence row); function sizes (`nm -S`, named for physics); every perf reading.
- **Must not move:** every row's state digest (the gate's, `tools/timed.py`'s `BASE_DIGESTS`); the kit recipe pins (`crates/tungsten/tests/fixtures/kit/digests.txt`); the guards' state digests (`examples/02_bench/src/tests/guards/digests.txt`); 01's stills; the save format.

## 6. Stop conditions

- A done-when check fails or a floor is missed: take the item out by reversing its own patch (`patch -R -p1 --no-backup-if-mismatch < <its patch>`; each item's applied patch is kept in the evidence folder, so a step's other items in the same files stay), or by `git show HEAD:<path> > <path>` when it is its step's only item, and delete its new files; rerun the step's surviving items' checks on the restored tree; mark it skipped with its reading in the evidence log, and continue with the items that don't depend on it.
- `nxcodec.bin` or a foreign build appears: wait (`--wait-quiet 900`); captures resume when it is gone.
- A digest differs on any row: the item is not exact; restore it.

## 7. Critique

Codex (`gpt-6-astra`, xhigh, `--repo`), 2026-12-12, on the uncommitted plan over `cda30f04`, round 1: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 3000), 213.6 s, tokens in 732551 (cached 672640), out 5996 (reasoning 2154), commands 16, output 191.5 KB (largest 31.2 KB), usage 5h 0% → 26%, week 0% → 4%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | [HIGH] `tools/timed.py digests` compares the capture digest, which hashes only the `physics:` and `bench:` lines, so a changed end state passes | `scripts/perf_stats.py:182` (`digest`), `examples/02_bench/src/counters.rs:61` (`bench-state:`), `scripts/perf.py:41` (`CLEARED_PREFIXES` drops an inherited `TUNGSTEN_BENCH_STATE`, so the prototypes' runs never printed it) | Confirmed | `tools/timed.py states` added (the flag goes through the runner's own `side_env`; the base binary's states cached in `states-base.json`); the kit checks name it beside the counters' digests. |
| 1.2 | [MEDIUM] A partial restore leaves the next step without a sitting of the kept items | `tools/step_delta.py` subtracts whichever previous delta it is given | Confirmed | Q2: the kept tree is sat again on the restored item's judged rows before the next step. |
| 1.3 | [MEDIUM] Restoring a whole file can take out another item of the same step (I6 and I7 share `elements/systems.rs`) | Step 3's files | Confirmed | §6: an item comes out by reversing its own patch, the step's survivors rechecked; a whole-file restore only for a step's sole item. |
| 1.4 | [MEDIUM] The stills run before the candidate binary is rebuilt | `tools/stills.py` (`TREE_BIN`, no build), `scripts/perf.py:872` (the sitting builds B) | Confirmed | §2.2: `tools/tree_build.sh` prebuilds the candidate as the sitting's B side does; the states, digests and stills read it, and the sitting reuses it. |

Round 2 (`--from` without §7 and the log, a focus file on round 1's changes): `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 3000), 175.3 s, tokens in 517805 (cached 461184), out 4934 (reasoning 1917), commands 10, output 142.4 KB (largest 26 KB), usage 5h 26% → 45%, week 4% → 7%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | [MEDIUM] Q2's re-sitting covers only the restored item's judged rows, while a later item is judged on another row it moved (KP6 and S2 on `sim-catchup`) | §2.1's I2 and I4; `tools/step_delta.py` | Confirmed | Q2: re-sit every row of the step's sitting that a later item is judged on. |
| 2.2 | [MEDIUM] `timed.py states` caches a failed base read (`None`) and then rejects every candidate | `tools/timed.py` `states()` | Confirmed | Only a read state is cached; base and candidate reads retry once; a failed read prints `UNREAD` and exits 2, apart from a difference (exit 1). |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| Plan | 2026-12-12 | written | gate sitting at `cda30f04`, every row `ok`; leads, verifiers and prototypes: 20 agents | `perf-runs/20261212T001143Z-sitting/`, `perf-runs/20261211-sim-physics-render/` |
| 1 | 2026-12-12 | kept: I1, I2 | kit checks exit 0 (kit lib 2210 passed, 0 failed, 48 ignored; `kit_recipes` 387 passed serial and at 4 workers, rerun after the review fix; guards 48 passed, 1 ignored; clippy 0); `timed.py digests` 12 of 12 equal, `states` 10 of 10 equal; the sitting: every row `ok`, nothing `regressed`, 24 of 24 judged pairs' digests equal, the base binary's sha256 unchanged; I1: `sim-fast` `effect_tick` p50 −2.378 ms (−52.9 % of the gate's 4.493; floor −35 %); I2: `sim-work` `sim_pass` mean −1.040 ms (−9.5 % of 10.927; floor −8 %); `stage.update` p50/p95/p99: `sim-fast` −3.12/−4.10/−4.31 ms, `sim-work` −1.55/−1.40/−1.37; `sim` p50 −1.80; `sim_catchup` p50 −18.3 ms (−5.7 %); `e01-stress`, `e01-play` unchanged; KP10's `behave` p95 `noisy` in both pairs (−0.22 ms); the sim guards' allocation pins re-pinned for I2's dropped clones (allocations: `sim` 26,395 → 6,790, `sim-work` 51,211 → 13,889, `sim-skip` 33.9 M → 19.3 M), state digests unmoved; peak RSS, not owned on these rows, +2.2–5.6 MiB in both pairs on the small kit rows and `sim-catchup`, but the base binary read 2.5 MiB under its own gate reading while the candidate matched HEAD's, and a run of each binary from each tree (3 runs) read the candidate 3–8 MiB under the base: THP's 2 MiB steps, not the change; review: `ran` taken before the worker map (fixed); four nits stand (`Counting`'s 64-ID cap only costs speed; no kit tick writes the registry; saved IDs are unique; a re-entrant refresh only allocates) | `perf-runs/20261212T141216Z-sitting/`, `perf-runs/20261211-sim-physics-render/steps/1/` |
| 2a | 2026-12-12 | kept: I3 | after the review fixes, the kit checks exit 0 (kit lib 2215 passed, 0 failed, 48 ignored; `kit_recipes` 387 passed serial and at 4 workers; clippy 0); guards 48 passed twice after re-pinning `allocated_bytes` alone: `fray`, `sim`, `sim-front`, `sim-sweep`, `sim-work` +48 to +768 B, `sim-catchup` +186 KB, `sim-skip` +726 KB, `sim-save` +3.0 MB (+0.4 %), from `Stats` at 64 B (was 40), allocation counts and state digests unmoved; `states` 11 of 11 equal (SIM, `sim-catchup`, `sim-save`), `digests` 13 of 13 (with `e01-stress`, `e01-play`); the sitting (SIM, `sim-catchup`, `sim-save`, `e01-play`): every row `ok`, nothing `regressed`, 24 of 24 judged pairs' digests equal, the base binaries' sha256 unchanged; I3: `sim-fast` `stats_apply` p50 −2.036 ms (−92 % of Step 1's 2.213; floor −35 %); own moves: `sim-fast` update p50/p95/p99 −4.13/−3.40/−3.60 ms (28.0 → 20.7 at p50 against the base with Step 1), `think` p50 −0.44, `behave` p95 −0.92, `navigate` p50 −0.30; `sim-work` update p50 −1.01, `sim` −0.96; costs under τ: `sim_catchup` p50 +3.5 ms (+1.1 %, still −14.8 against the base), `sim_save` p50 +5.5 ms (+1.0 %, `unchanged` in both pairs); peak RSS as in Step 1, +2.3–3.3 MiB in both pairs on the small kit rows and +8 MiB on `sim-catchup` (not owned; the base binary read 86 MiB here, 74 at Step 1, 77 at the gate); review: a test makes every public and crate `Stats` mutator meet `known_follows_every_change` (negative control: a case taken out fails it); the 64-byte pin on 64-bit targets only; two doc notes (`refresh_known_after` reads the curve flag from before the change; `remove_where`'s full recompute); the load's extra refreshes stand (one pass over the stats per per-line or curve, at load only) | `perf-runs/20261212T150837Z-sitting/`, `perf-runs/20261211-sim-physics-render/steps/2a/` |
| 2b | 2026-12-12 | kept: I4 | the kit checks exit 0 (kit lib 2217 passed, 0 failed, 48 ignored; `kit_recipes` 387 passed serial and at 4 workers; guards 48 passed, no pin moved; clippy 0); `states` 11 of 11 equal, `digests` 13 of 13; the sitting (SIM, `sim-catchup`, `e01-play`): every row `ok`, nothing `regressed`, 22 of 22 judged pairs' digests equal, the base binary's sha256 unchanged; I4: `sim_catchup` p50 −118.6 ms (−39.0 % of 2a's 303.9; floor −12 %), `sim-fast` `think` p50 −0.747 ms (−15.5 % of 4.818; floor −10 %); own moves: `behave` p50 −1.24 ms, `sim-fast` update p50/p95/p99 −2.38/−2.86/−2.84 (28.2 → 18.6 at p50 against the base, with Steps 1 to 2a), `sim-work` p50 −0.75, `sim` −0.75; 01's suite 536 passed twice (`--no-fail-fast`) once `play.json`'s `allocated_bytes` was re-pinned, +1,152 at an unchanged allocation count: 48 × 24 B, 2a's wider `Stats`, which 2a's kit checks did not reach (its own commit); review: the slot table grows to the highest holder slot at about 44 B a slot, under 1 MB at the bench's 12k-entity worlds (stands; a 4-byte slot index joins the levers); a `by_place` collision overwrites its earlier taker (pre-existing, kept for exactness, a debug assertion reports it) | `perf-runs/20261212T155017Z-sitting/`, `perf-runs/20261211-sim-physics-render/steps/2b/` |
| 3 | 2026-12-12 | kept: I5; restored: I6, I7 | the kit checks exit 0 (kit lib 2221 passed, 0 failed, 48 ignored; `kit_recipes` 387 passed serial and at 4 workers; guards 48 passed, no pin moved; clippy 0); 01 with all three: unit tests 8, game 536, clippy 0 (both 01 patches append a `mod tests`, renamed `fast_bodies_tests` and `burn_list_tests`); `states` 11 of 11, `digests` 15 of 15, stills 9 of 9; the sitting (SIM, E01, `e01-shock`): `e01-stress` `regressed` in both pairs on `fire_spread` p50 (+0.079 ms) and `iron_crush` p95 (+0.135), every other row `ok`, 26 of 26 judged pairs' digests equal; I5: `sim-fast` update p50 −0.571 ms (−3.1 % of 2b's 18.553; floor −2 %); I7: the fire readers summed +0.219 ms (floor −0.25): `audio_crackle` mean 0.240 → 0.494, `fire_spread` +0.057, `fire_exposure` −0.056, `hole_douse` −0.030, restored; the retake without I7 (§4 Q3): `fire_spread` p50 +0.066 and `iron_crush` p95 +0.134 `regressed` in both pairs again, the crackle back at 0.249, so I6 is restored, though its readers summed −0.443 ms (`ball_impacts` −0.321, `body_impacts` −0.121; floor −0.25): its column scan runs just before `iron_crush` and `fire_spread`; the retake with I5 alone: `e01-stress` `ok`, both metrics `unchanged`, digests equal, 01's game suite 536 passed, `digests` on E01 and `e01-shock` 4 of 4; review: `FastBodies`' test reference could panic if one step's contacts named a dead body and its slot's heir (stands: `iter_current` holds one fixed step's physics contacts, one live generation an index; moot with I6 restored); `Order::sort` reads a kept list's keys twice when one moved (stands: keys move only when an entity is named or saved) | `perf-runs/20261212T162829Z-sitting/`, retakes `perf-runs/20261212T170752Z-sitting/` and `perf-runs/20261212T171920Z-sitting/`, `perf-runs/20261211-sim-physics-render/steps/3/` |
| 4 | 2026-12-12 | kept: I9; restored: I8 | the core checks exit 0 (core 1968 passed, 0 failed, 17 ignored, integration 33 and 33; `physics_` in release 16 passed; core clippy 0 once I8's hasher took `as_chunks::<8>()`); kit lib 2221, `kit_recipes` 387 serial and at 4 workers, guards 48 (no pin moved), 01's suite 536; `nm -S`: `physics_step` unchanged, `substep_rest::<true>` 23,926 → 24,252 B, `narrow_slot` 2,451 → 2,448, the slot type's monomorphizations swapped; `states` 13 of 13, `digests` 17 of 17 (with `blast`, `physics`), stills 9 of 9; the sitting (SIM, E01, `e01-shock`, `blast`, `physics`, `template`): every row `ok`, nothing `regressed`, 32 of 32 judged pairs' digests equal, the base binaries' sha256 unchanged; I9: `e01-stress` `physics_step` p50 −1.021 ms (−7.4 % of 13.782; floor −1.7 %), `blast` −1.162 (−9.6 % of 12.156; floor −1.7 %); with it `e01-stress` update p50/p95 −0.96/−1.01 and total p99 −1.38, `e01-pit` `physics_step` −0.60 and total p95 −0.65, `e01-shock` total p95/p99 −2.17/−2.56, `blast` total p50/p95/p99 −1.23/−1.14/−1.50, `physics` update −0.34; I8: `sim-fast` update p50 +0.790 ms (floor −1.7 %), `behave` +0.66, `think` +0.31, `sim` `sim_pass` mean +0.62, `sim` and `sim-work` update +1.06 and +1.08, so it is restored (the patch as tried is in the evidence folder); the sim rows' `physics_step` (0.2 ms) did not move, so the slowdown is I8's; I8 moved `space_membership`, `navigate` and `ball_look` by 0.03 ms at most, so Step 5 reads them against this sitting, and Step 5's sitting gives I12's `sim_pass` reading of exactly the kept items (§4 Q2); core tests (1962) and clippy pass on I9 alone; review: four nits stand (a key allocated each put, on reloads and commits only; the negative control's world is dropped after its caught panic; the reference's second narrow phase runs in tests only, and the worker tests hold; IDs that differ by trailing NULs share a hash, and keys are still compared) | `perf-runs/20261212T175325Z-sitting/`, `perf-runs/20261211-sim-physics-render/steps/4/` |
| 5 | 2026-12-12 | kept: I10, I11 | the kit checks exit 0 (kit lib 2229 passed, 0 failed, 48 ignored, 2226 with I10 alone; `kit_recipes` 387 passed serial and at 4 workers; guards 48 passed twice after each re-pin; kit and 01 clippy 0); 01's suite 536 passed twice once `play.json`'s `allocated_bytes` was re-pinned, +384 = 48 × 8 B, I11's mask; `toys/systems.rs` untouched: `ball_look` reads the mask through `Effects::intensity`; `states` 11 of 11, `digests` 15 of 15, stills 9 of 9; the sitting (SIM, `sim-catchup`, E01, `e01-shock`): every row `ok`, nothing `regressed`, 28 of 28 judged pairs' digests equal, the base binaries' sha256 unchanged; I10: `sim-work` `space_membership` mean −1.044 ms (−36.9 % of Step 4's 2.831; floor −20 %), `sim` −1.018, `sim-fast` −0.534; I11: `e01-stress` `ball_look` p50 −0.475 ms (−33.3 % of 1.428; floor −25 %), `e01-shock` −0.160, `e01-pit` 0; own moves of both: `stage.update` p50/p95/p99 `sim-fast` −1.46/−1.64/−2.66 ms, `sim` −1.87/−3.13/−3.35, `sim-work` −1.88/−2.12/−2.56; `stage.total` `e01-stress` −0.49/−0.60/−0.26, `e01-shock` −0.30/−0.30/−0.33, `e01-pit` and `e01-play` within ±0.14; `sim_catchup` p50 +2.1 ms against 2b's sitting (Steps 3 to 5 summed, +0.7 %, under τ); guard pins, each item's by a run of 02's guards with I10 alone (state digests unmoved): I10's set, slot index and kept order, allocations +67 to +202 and `allocated_bytes` +0.25 to +0.75 MB on `sim`, `sim-fast`, `sim-front`, `sim-sweep`, `sim-work`, `sim-save` and `sim-skip`; I11's 8 B an `Effects`, +128 to +256 B on four rows, +7,680 on `sim-catchup`, +1.0 MB on `sim-save`; review (medium), three nits: `at as u32` stands (entity indices are `u32`), a key tie would fail the kept order's reuse every pass, stands (live holders' save-order keys are unique), `kept_order`'s doc comment fixed; peak RSS, not owned, +2.3–3.5 MiB on the small kit rows and +9.2 on `sim-catchup` in both pairs, the gap every sitting since Step 1 read (`sim-catchup` +7.8 at 2b, so about +1.3 own) | `perf-runs/20261212T185557Z-sitting/`, `perf-runs/20261211-sim-physics-render/steps/5/` |

## Follow-ups
