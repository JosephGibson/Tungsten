# Workers and physics pass: systems on the workers, 01's worst physics frames (off-roadmap, part of 9.2)

- **status:** in progress
- **goal:** Bring the sim rows toward 60 fps (16.7 ms at p50) and lower p50, p95 and p99 on every stress row, 01's tails first. Two tracks: a fork that lends a system's World columns to `D-311`'s map workers, with the systems it can take; and the physics of 01's worst frames. Each item is priced by a probe timed alone, landed against one base at its floor or restored, and judged on its neighbours' owned metrics too (`D-346`).
- **non-goals:**
  - 9.1's budgets.
  - Rendering, the saves (9.1's writer) and the ECS's per-get downcast (it needs `unsafe`).
  - `unsafe` itself; a new dependency.
  - A pool of the fork's own: no probe showed one winning.
  - 8.5's plan and its files.
  - Items not started by 2026-12-14T07:50Z join the benchmarks doc's levers for 9.2 with their patches.
- **files to touch:** per step in §3. The close: `docs/perf/benchmarks.md`, `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, this plan (deleted).
- **ordered steps:** (1) FORK; (2) SIM-PASS; (3) PHYS-STACK; (4) close.
- **done-when:**
  - Every step's done-when passes, or its item is restored and marked skipped, quoted in the evidence log.
  - The close's full sitting against `68ea5a2a` reads no owned metric `regressed` in both pairs, and every judged pair's digests are equal or are the re-pinned digests of a deterministic-changed item.
  - `just check` passes.
  - The plan is deleted with its citations and its item is out of Now.

Off-roadmap item `workers-physics` in [ROADMAP.md](../../ROADMAP.md)'s Now, from the owner's prompt of 2026-12-13 and its answers (`D-346`). Written 2026-12-14 at `68ea5a2a`, after the timing windows `timed/w1-*` and `timed/w2-*`. Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md), the [tungsten-perf skill](../../.claude/skills/tungsten-perf/SKILL.md) and the [operating rules](../operating-rules.md); this plan records only where it differs.

## Context digest

The deep perf pass (`D-344`, `D-345`) landed ten exact items and left every stress row above 16.7 ms at p50. Its two largest unbuilt levers became this pass's two tracks:
- **Systems on the workers.** The sim rows run 97.6 to 99.8 % of their samples on the main thread while `D-311`'s map workers idle. `map` takes an owned `shared` and a range, so a system that writes columns could not ride it.
- **Physics in 01's worst frames.** 11.8 of `e01-stress`'s 12.7 ms of `physics_step` at p50 run serially, and the arrival pass is 12.1 ms of `e01-shock`'s p95 frame.

The method is the deep pass's:
- one base for every sitting, `68ea5a2a` (the gate sitting `perf-runs/20261213T110956Z-sitting/`, every row `ok`, digests equal);
- a big lever's probe timed alone before this plan names it;
- a step's own move read as a difference of sittings;
- each item judged on its neighbours' owned metrics too (the deep pass's S3 read slower than its profile promised, and two restored items slowed their neighbours).

It stands on `D-226` (sittings), `D-298`, `D-300` and `D-304` (the physics pool), `D-311` (the systems' map), `D-131` (`Send`/`Sync` as bounds of a call), `D-341` (state digests, the differential tests) and `D-342`'s five checks.

Evidence, named apart from this plan, is `perf-runs/20261213-systems-solver/` (machine-local):
- `README.md`, the log;
- `gate-read.txt`, `profile/` and `sweep/`;
- the leads', designers', judges', engineers' and verifiers' reports in `agents/`;
- the prototypes' patches and notes in `proto/`;
- `timed/` and `tools/`.

8.5's `template-final-pass` runs after this pass.

## 1. Audit

Read at `68ea5a2a` through the gate sitting (20 runs a row, means of the runs' p50 / p95 / p99 of `stage.total`) and the frame-gated profiles of every stress row (`profile/`).

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | Gaps to 16.7 ms at p50: `sim-work` 20.60 (3.9), `sim-front` 18.79 (2.1), `sim-sweep` 18.60 (1.9), `sim` 18.53 (1.8), `sim-fast` 16.77 (0.1; p99 30.88), `e01-stress` 22.75 (6.1). Tails: `e01-shock` 18.70 / 45.19 / 54.18, `e01-pit` 14.49 / 21.61 / 24.40, `blast` 11.58 / 17.53 / 20.15. A skip takes 2,363 ms and a catch-up load 182 ms. | `gate-read.txt` |
| A2 | The sim rows run 97.6 % (`sim`) to 99.75 % (`sim-fast`) of their samples on the main thread, and read flat from 1 to 6 participants. Serial means on `sim-work`: `sim_pass` 8.78, `behave` 2.70, `think` 2.43, `space_membership` 1.76, `navigate` 1.74 ms. On `sim-fast`: `behave` 3.51, `think` 3.38, `navigate` 2.96, `neighbours` 1.57, `effect_tick` 1.44. | `profile/*.threads.txt`, `sweep/workers-read.txt`, `gate-read.txt` |
| A3 | `D-311`'s `map` lends an owned `shared` and a range. A system that writes its own rows' columns (`effect_tick`'s count-down, `sim_pass`'s tier, `think`'s minds) cannot ride it without copying the World out. `crates/tungsten-core/src/workers.rs` (`map`) | `agents/sys-lead.md` |
| A4 | `e01-stress` `physics_step` p50 reads 20.92, 16.78, 13.26 and 12.80 ms at 1, 2, 4 and 6 participants: 11.76 of 12.69 ms run serially (the solve 3.09, the arrival, the pair refresh). `e01-shock`'s p95 reads 63.90, 46.54, 34.26 and 31.59: about 24 ms of its p95 frame is serial, the arrival 12.1 of it. | `sweep/workers-read.txt`, `agents/phys-steady-lead.md`, `agents/phys-tail-lead.md` |
| A5 | `e01-shock`'s asserts (`pit_shock`'s `frozen` ≥ 3 at 690, `shocks` ≥ 3 at the end) hold on the base's one pile. The base fails them on 4 of 7 neighbouring fills (11,820 to 12,000 balls), and every trajectory-changing prototype fails them (streams: 2, colour: 1, keep-pairs: 0). | `proto/phys-streams.md` ("e01-shock's asserts across piles"), `timed/w1.log` |
| A6 | Count sweeps: `sim_pass` grows with exponent 1.94 and 1.39 in its two knobs, `space_membership` with 2.21 and 1.72. `e01-stress` `total` p50 at 3,000, 6,000, 9,000 and 12,000 balls reads 2.81, 9.40, 13.34 and 21.82 ms. | `sweep/*.table.txt` |

## 2. Design

### 2.1 The fork

`workers::lease_map::<Q, F, S, O>(world, shared, chunk, min, out, f)` lends the columns of a query's matching archetypes to `D-311`'s parked map workers, by value:
- **Columns.** A read column (`&'static A`, `A: Send + Sync`) moves whole. A written column (`&'static mut A`, `A: Send`) is cut into owned chunks of rows and rejoined in index order. `Option` items and `Entity` are supported.
- **Chunks and outputs.** The cut depends on the rows and the chunk alone, never on the participants. Participants claim chunks through one counter, and the outputs are laid out by chunk index. So the forked path is bit-identical to the serial path at every participant count, as `map`'s is.
- **The serial path.** With no workers, one participant, or under `min`, it is one call a matching archetype over the query's own walk: nothing moves and nothing is allocated.
- **Panics.** A panic on a chunk is resumed after every column is back.
- **Bounds and rules.** `Send`/`Sync` are bounds of the call alone (`D-131`). There is no `unsafe`, no thread and no dependency. `map` itself is untouched.

Three designs were judged against it by a panel of three (`agents/fork-design-*.md`, `agents/fork-judge-*.md`; the lease scored 50, 50 and 49 against 31–41). It rides the map's workers: no design or judge priced a pool of its own as a gain.

### 2.2 Items

The exactness classes:
- **Exact:** every row's state and capture digests equal to the gate's, `D-342`'s five checks, 01's stills byte-equal.
- **Deterministic-changed:** one digest a row across repeated runs and at 1, 2 and 6 workers; 01's tests, `D-341`'s differential tests and the physics probes (three spawn orders, frame dt 1/60, 1/30, 0.05 and 0.1 s) hold; the digests and pins that move are re-pinned under the item's own decision; a before/after loop of 01's pile.

"Probe" is the item's prototype timed alone against the base (`timed/`, three runs a variant, means of the runs' p50). The floor is the item's own move (§2.3) as a share of its judged metric's gate reading.

| # | Item | Class | Decision | Patch | Judged on | Floor | Probe | Rows |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| I1 | FORK: `workers::lease_map`, `lease_forks`, `lease_len` (`crates/tungsten-core/src/ecs/lease.rs`, `workers.rs`); the kit's `effect_tick` count-down and quiet verdicts and 01's `ball_look` on it | exact | new, at landing: the lease on `D-311`'s workers | `proto/fork.patch` | `sim-fast` `effect_tick` p50; `e01-stress` `ball_look` p50 | −40 %; −40 % | windows 1 and 2: `effect_tick` −74.8 % and −73.6 %; `ball_look` −64.2 % (window 1); `stage.total` p50 `sim-fast` −1.07 and −0.44, `sim` −0.51 and −0.64, `sim-work` −0.57 and +0.46 (noisy), `e01-stress` −0.98 | SIM, E01 |
| I2 | SIM-PASS: the sim pass's character tier on the fork. Each character event of a round's tier is a pure step over the holder's own leased rows (`SimState`, `Stats`, `Effects`, `Tags`) that returns an outcome; a serial apply runs the rest in the tier's order; the slow path is detected and runs serially in place (`crates/tungsten-kit/src/sim/pass_tier.rs` new, `pass.rs`, `spaces.rs`, `effects.rs`) | exact | none: it rides I1's | `proto/port-simpass-b.patch` (on I1) | `sim` `system.sim_pass` p50; `sim-work` `system.sim_pass` p50 | −25 %; −25 % | window 3 (`timed/w3-sim`), the fixed patch (marks drained after every tier, `aa307f2`), digests equal on 15 of 15 runs: `sim_pass` p50 −68.9 % on `sim`, −64.7 % on `sim-work`; `stage.total` p50 / p95 / p99 `sim` −6.53 / −5.89 / −6.28, `sim-work` −5.92 / −5.74 / −5.58, `sim-front` −5.97 / −6.44 / −7.13, `sim-sweep` −6.63 / −5.50 / −5.70, `sim-fast` p99 −7.89. Window 2's build was not exact (Q5) | SIM, `e01-play` |
| I3 | PHYS-STACK: wave 1's six exact physics levers in one change. CONSUME-1 (the narrow slot carries the consume loop's pure reads), BUILD-WALK (the pair walk's dedupe), UNION-OFF (the sleep islands' union kept off the serial path), the tiles' split rule (statics), ARR-COMPACT (the arrival over a compact table), TAPER (narrow) (`crates/tungsten-core/src/physics/broadphase.rs`, `step/{arrival,mod,pairs,pool,sleep,solver,sweep}.rs`) | exact | new, at landing: amends `D-298`'s rule (1) (UNION-OFF lends a stage whole to one worker beside the caller's serial work, taken back before any reader and the next fork), `D-080` (BUILD-WALK: the step's grids dedupe by each record's first cell) and `D-203`'s cost rule (statics) | `proto/phys-stack-exact.patch` | `e01-stress` `system.physics_step` p50; `e01-shock` `stage.total` p95 | −4 %; −3 % | window 2, digests equal: `physics_step` p50 `e01-stress` −8.9 %, `blast` −7.1 %; `stage.total` p50 / p95 `e01-stress` −1.10 / −1.35, `e01-pit` −1.04 / −2.00, `e01-shock` −1.11 / −3.10 (−6.8 %), `blast` −0.63 / −1.31; parts alone in window 1: `physics_step` p50 −0.05 to −0.40 each on `e01-stress`, `e01-shock` p95 −0.31 to −1.59 | E01, PHYS |

### 2.3 Reading a step

- **The sitting.** One base, `68ea5a2a`, for every sitting: `WGPU_BACKEND=vulkan just perf sitting --base 68ea5a2a --rows <rows> --wait-quiet 900 --keep`, on the step's uncommitted tree.
- **Before the sitting.** `tools/tree_build.sh <packages>` builds the candidate as the sitting's B side does, so the state, digest and stills checks read the candidate and the sitting reuses that build.
- **After the sitting.** `sha256sum target/perf/base-aligned/release/example-02-bench` equals the kept `target/sys-solver/base-bin/` copy's (`c6bb22e5…`).
- **An item's own move** is Δ(this sitting) − Δ(the last sitting that read the metric). Δ is the mean over the two judged pairs of candidate − base (`tools/step_delta.py`); the gate is Δ = 0.
- **Rows.**
  - **SIM** = `sim-fast`, `sim`, `sim-work`, `sim-front`, `sim-sweep`, `crowd`, `horde`, `minds`, `navigation`, `encounters`.
  - **E01** = `e01-stress`, `e01-pit`, `e01-shock`, `e01-play`.
  - **PHYS** = `blast`, `physics`, `physics-sparse`, `friction`, `slopes`, `terrain`.
  - `template` and 01's area rows are read at the close; `sim-skip` and `sim-catchup` at the gate and the close only.
- **Kept** when:
  - the floor is met;
  - no owned metric is `regressed` in both pairs, a neighbour's included;
  - every judged pair's digests are equal, or equal to the item's re-pinned digests (`tools/judged.py --digests`).

  Otherwise the item is restored (§6).

### 2.4 Left for 9.2, with their numbers

Built or priced, not landed here (two out-of-memory kills of the session, 19:40Z and 22:38Z, cost about six hours of the fan-out; `README.md`):

- **COLOUR, the lane solve** (deterministic-changed, amending `D-063`'s solve order). A substep of 4,096 contacts or more solves in 12 fixed contact-balanced lanes, then even, odd and far seams: two forks a substep, against the coloured solve's ~72 barriers. Timed alone (`timed/w1-physics`), `stage.total` p50 / p95:
  - `e01-stress` −1.61 / −1.31;
  - `e01-pit` −1.46 / −5.71;
  - `blast` −2.12 / −3.03.

  Its 1- and 2-participant paths are untimed: the model prices one participant at +1.2 ms on `e01-stress`. It needs SHOCK-V2 first (A5).
- **SHOCK-V2:** `e01-shock`'s script at `workload_version` 2, with asserts that hold on any settled pile (`proto/phys-shock-retune*`, unfinished). A sitting runs the candidate's script on both sides, so the base stays.
- **K interleaved streams** (deterministic-changed): −0.6 to −1.1 at p50 (`proto/phys-streams.md`).
- **The pair list kept across frames** (deterministic-changed): `e01-pit` −0.78 / −3.41 alone, `ball_impacts` +0.033 `regressed`; 01's goblin test re-aimed (`proto/phys-keep-pairs.patch`).
- **LEVEL-ORDER** (exact by construction: a body's contacts keep their order) −0.6 to −1.2 est., unbuilt. SOLVE-RUN −0.45 est.
- **The arrival levers** on `e01-shock`'s tail (12.1 ms serial at its p95 frame):
  - ARR-PARTNERS: deterministic-changed, −3.0 est.;
  - a cap on arrival rounds: deterministic-changed, −2.2 est.;
  - ARR-BODIES and ARR-DEDUPE: exact, −1.0 and −0.8 est.;
  - REPAIR-INPLACE: exact, −0.8 est.

  All are in `agents/phys-tail-lead.md`.
- **SENSOR-1 and the pair grid as the queries' index:** −0.25 to −0.4. **EVENTS-BESIDE, TAIL-FORK and a 48-byte `CollisionEvent`:** −0.15 to −0.35 each.
- **More systems on the fork**, partly ported (`proto/port-*-partial.patch`, `proto/port-*.md`):
  - think: −1.3 `sim`, −2.3 `sim-fast`, est.;
  - navigate: −1.1, −1.8;
  - neighbours: −0.41, −0.87;
  - smart objects and the top-down mover: −0.22 to −0.67;
  - `space_membership`'s serial mark dedup: −0.5 to −1.1;
  - 01's `ball_impacts`, `body_impacts` and `animation_tick`: −0.27 to −0.43 each;
  - `behave`'s serial fixes: −0.3 to −0.7.

  Each needs the lease's phase 2 (`LeaseView` reads of other rows, staged writes; `proto/port-fork2-partial.patch`) or a snapshot as SIM-PASS takes.

## 3. Steps

Each item:
1. Apply its patch (`patch -p1 --forward --no-backup-if-mismatch`; `git apply` is refused) and run its checks.
2. Run `/code-review xhigh` on its diff (the owner's level for this pass's concurrency and motion code, in place of medium). Check each finding against the code, then fix it or record why it stands in the evidence row.
3. Sit the step.
4. Commit each kept item alone (`perf(<scope>): …`) with this plan's evidence row, and push.

The checks per kind:

- **Kit:**
  - `cargo test -p tungsten-kit --locked --lib`, which includes the item's forked-equals-serial oracle at 1, 2, 3, 4, 6 and 12 participants under `SystemWorkers::forced`, its negative control, and `sim::differential`.
  - `cargo test -p tungsten --locked --lib kit_recipes`, then again under `TUNGSTEN_KIT_RECIPE_WORKERS` = 2, 3, 4, 6 and 12.
  - `cargo test -p example-02-bench --locked guards_`.
  - `cargo clippy -p tungsten-kit --locked --all-targets -- -D warnings`.

  All → exit 0. On the prebuilt candidate:
  - `tools/timed.py states` on the bench rows → every end state equal to the base binary's;
  - `tools/timed.py digests` on the step's rows, at the default and at `TUNGSTEN_PHYSICS_WORKERS=1` and `2` → equal.
- **Core:**
  - the kit's checks, plus `cargo test -p tungsten-core --locked` (the lease's grid, the physics lockstep tests `*at_every_count*`) and, for physics, `just physics-release`;
  - `nm -S` of the touched functions against `base-nm/`: a function grown, shrunk or gone is named in the evidence row.
- **01:** `cargo test -p example-01-platformer --locked`; on the prebuilt candidate, `tools/stills.py` → `9 of 9 equal`.
- **Deterministic-changed:**
  - the digests twice and at 1, 2 and 6 workers → one digest a row;
  - core's containment, tunnelling and determinism tests and the physics probes → pass;
  - the re-pins → each named in the evidence row with the item's decision;
  - `tungsten render --loop` of 01's pile, before and after, 1–2 s at 20 fps, linked in the evidence row.
- **Allocation pins.** A guard's allocation pin that moves is rewritten with `TUNGSTEN_GUARDS_WRITE=1` on that test, run twice, and named with its cause in the evidence row. Its state digests must not move.

### Step 1: FORK

- **Files:**
  - `crates/tungsten-core/src/ecs/lease.rs` (new), `crates/tungsten-core/src/ecs/mod.rs`, `crates/tungsten-core/src/ecs/world.rs`, `crates/tungsten-core/src/workers.rs`, `crates/tungsten-core/src/tests/lease.rs` (new);
  - `crates/tungsten-kit/src/damage/effects.rs`, `crates/tungsten-kit/src/tests/effects.rs`;
  - `examples/01_platformer/src/features/toys/systems.rs`, `examples/01_platformer/tests/game/workers.rs`;
  - `DECISIONS.md`, `docs/DECISION_INDEX.md`;
  - this plan.
- **Change:** I1 from `proto/fork.patch`, with its decision; the plan's `status` to `in progress`.
- **Done-when:**
  - the core, kit and 01 checks → exit 0;
  - digests on SIM and E01, at 6, 1 and 2 workers → equal;
  - stills → `9 of 9 equal`;
  - the sitting (SIM, E01, `template`) → I1 at its floors, nothing `regressed`, digests equal.
- **Commit:** `perf(core): lend a system's columns to the map workers`
- **Moves:** none.

### Step 2: SIM-PASS

- **Files:** `crates/tungsten-kit/src/sim/pass_tier.rs` (new), `crates/tungsten-kit/src/sim/pass.rs`, `crates/tungsten-kit/src/sim/spaces.rs`, `crates/tungsten-kit/src/damage/effects.rs`, `crates/tungsten-kit/src/tests/sim_differential.rs`, the sim guards' JSON pins if they move, this plan.
- **Change:** I2 from `proto/port-simpass-b.patch` as fixed (Q5).
- **Done-when:** the kit checks → exit 0, with I2's forked-equals-serial oracle at 1, 2, 3, 4, 6 and 12 participants and its negative control; `tools/timed.py states` and `digests` on SIM, `sim-catchup`, `sim-skip`'s state and `e01-play`, at 6, 1 and 2 workers → equal; the sitting (SIM, `e01-play`, `e01-stress`, `e01-shock`: the last two are I3's judged rows, and I2's `effects.rs` reaches them) → I2 at its floors, nothing `regressed`, digests equal.
- **Commit:** `perf(kit): the sim pass's character tier on the map workers`
- **Moves:** the sim guards' allocation pins, if the lease's chunks show in them.

### Step 3: PHYS-STACK

- **Files:** `crates/tungsten-core/src/physics/broadphase.rs`, `crates/tungsten-core/src/physics/step/{arrival,mod,pairs,pool,sleep,solver,sweep}.rs`, `crates/tungsten-core/src/tests/physics/{broadphase,step,workers}.rs`, `examples/02_bench/src/tests/guards/crowd.json`, `DESIGN.md` (the narrow slot's and the pool's paragraphs), `DECISIONS.md`, `docs/DECISION_INDEX.md`, this plan.
- **Change:** I3 from `proto/phys-stack-exact.patch`, with its decision: the new entry, the amended entries' marker lines and their index rows (`proto/phys-stack-exact.md` §8).
- **Done-when:** the core and 01 checks → exit 0; `just physics-release` → exit 0; digests on E01 and PHYS, at 6, 1 and 2 workers → equal; stills → `9 of 9 equal`; `nm -S` of `physics_step` and its callees against `base-nm/` named; the sitting (E01, PHYS) → I3 at its floors, nothing `regressed`, digests equal; `e01-shock`'s `ball_look` (not owned; window 1 read CONSUME-1 +0.043 ms there) named in the evidence row.
- **Commit:** `perf(physics): six exact levers on the step's serial path`
- **Moves:** `crowd`'s allocation pin (1,393 → 1,392 allocations, 618,312 → 617,952 bytes: the stack's kept buffers).

### Step 4: Close

- **Files:** this plan (deleted), the files that cite it, `ROADMAP.md`, `docs/perf/benchmarks.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`.
- **Change:**
  - the close's full sitting against `68ea5a2a`, `sim-skip` and `sim-catchup` included;
  - p50 / p95 / p99 of `stage.total` and `stage.update` per stress row from its captures (`tools/rows_read.py`);
  - the benchmarks doc's reference lines for the rows that moved, and its levers (§2.4);
  - a decision recording what landed;
  - the plan and its citations deleted; `workers-physics` out of Now.
- **Done-when:**
  - the sitting → every row `ok`, no owned metric `regressed` in both pairs, digests equal or re-pinned;
  - `just check` → exit 0;
  - `just repo-check` → exit 0;
  - `tools/stills.py` → `9 of 9 equal`, or the re-pinned stills;
  - `just smoke` → exit 0.
- **Ends with:**
  - the commits;
  - a before/after p50 / p95 / p99 table for every stress row;
  - the spend;
  - what to feel in 01, with the loops;
  - `e01-stress`'s ball-count curve (scratch runs on the pass's tree, not landed);
  - the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | An item misses its floor narrowly. | Restored however near, as `D-345` did; its patch and reading join the levers. |
| Q2 | Two items share a sitting. | Not in this plan: each step lands one item. Every step's sitting also reads each row a later item is judged on, so a later item's move subtracts a reading of the tree just before it. A restored item's step is sat again on those rows before the next step. |
| Q3 | An owned metric reads `regressed` in both pairs. | The verdict stands: the runner's A/A and its own rerun already judged it. Fix it within the step or restore the item that reaches it. A retake replaces it only on evidence the capture was bad (a foreign process or a load spike in the sitting's record), named in the evidence row. |
| Q4 | The meter or the clock. | Check `tools/spend.py` and `/usage` at each step's start. No item starts past 95 % of the week, or past 2026-12-14T07:50Z, or after the meter's reset (2026-12-14T08:00Z) if it would take the new week past 5 %. The close runs regardless. |
| Q5 | SIM-PASS is not exact. The build window 2 timed reads `sim`'s digest `f0d8bb66`, where the base reads `8391a4c4`; its oracles never ran before the session died. An engineer is finding the cause in its export. | Step 2 starts only on a fixed patch whose digests, end states and oracles are all equal. A fix that moves the price by more than its floor's margin is timed alone first. Without such a patch by Step 2's start, Step 2 is skipped and the item joins the levers. |

## 5. Invariants

- **May move:**
  - the guards' allocation and byte pins, each named with its cause in the evidence row;
  - function sizes (`nm -S`, named for physics);
  - every perf reading;
  - a deterministic-changed item's digests, physics pins and stills, under its decision;
  - `e01-shock`'s script under `workload_version` 2 (SHOCK-V2's decision).
- **Must not move** (outside a deterministic-changed item's decision):
  - every row's state digest (the gate's);
  - the kit recipe pins (`crates/tungsten/tests/fixtures/kit/digests.txt`);
  - the guards' state digests (`examples/02_bench/src/tests/guards/digests.txt`);
  - 01's stills;
  - the save format.

## 6. Stop conditions

- **A done-when check fails or a floor is missed.**
  1. Take the item out by reversing its own patch (`patch -R -p1 --no-backup-if-mismatch < <its patch>`; each applied patch is kept in the evidence folder), or by `git show HEAD:<path> > <path>` when it is its step's only item.
  2. Delete its new files.
  3. Rerun the step's surviving items' checks.
  4. Mark it skipped with its reading in the evidence log, and continue with the items that don't depend on it.
- **`nxcodec.bin`, a foreign build or an agent's build appears:** wait (`--wait-quiet 900`). Agents preparing later items pause their builds while a capture runs (`tools/capture_wait.sh`).
- **A digest differs on an exact item:** it is not exact; restore it.
- **A deterministic-changed item reads two digests for one row:** it is not deterministic; restore it.

## 7. Critique

Codex (`gpt-6-astra`, xhigh, `--repo`), 2026-12-14, on the uncommitted plan over `68ea5a2a`, round 1: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 4000), 249.5 s, tokens in 992248 (cached 915701), out 6316 (reasoning 2628), commands 18, output 412.8 KB (largest 196 KB), usage 5h 0% → 79%, week 7% → 19%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | [MEDIUM] A step's reading may not isolate its item: Q2 lets items share a sitting, and Step 2's sitting skips `e01-stress`, whose effects code I2 touches, so I3's later move would subtract an older reading | Q2; I2's `crates/tungsten-kit/src/damage/effects.rs` (`proto/port-simpass-b.md` §5); §2.3's difference of sittings | Confirmed | Q2: one item a step. Every step's sitting reads each row a later item is judged on, and Step 2's sitting adds `e01-stress` and `e01-shock`. |
| 1.2 | [MEDIUM] Q3's retake could dismiss a regression the sitting already confirmed | `docs/perf/profiling-workflow.md` (Sittings 4–5: both pairs, the A/A, one rerun) | Confirmed | Q3: the verdict stands; a retake only on recorded bad capture conditions. |
| 1.3 | [MEDIUM] PHYS-STACK changes `D-298`'s rule (1) and amends `D-080` and `D-203`, but lists no decision | `proto/phys-stack-exact.md` §8; `DECISIONS.md` `D-298`, `D-080`, `D-203` | Confirmed | I3 takes a decision at landing amending the three, with their markers and index rows and `DESIGN.md`'s two paragraphs, in Step 3's files. |

Round 2 not run. Round 1 changed done-when checks (Step 2's rows) and Q2's and Q3's rules, but the 5-hour window reads 79 % after it, and a round costs about that much. A round 2 would wait on the window's reset, and the owner skips such a round.

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| Plan | 2026-12-14 | written | gate sitting at `68ea5a2a`, every row `ok`; 43 agents in waves 1, 2 and 2b (two out-of-memory kills of the session); windows 1 and 2 | `perf-runs/20261213T110956Z-sitting/`, `perf-runs/20261213-systems-solver/` |
| 1 FORK | 2026-12-14 | kept | Own moves against the gate (`tools/step_delta.py`, two pairs; sim-fast and sim reran):

- `sim-fast` `effect_tick` p50 1.439 → 0.384 ms (−73 %, floor −40 %); `e01-stress` `ball_look` p50 0.945 → 0.335 (−64.5 %, floor −40 %).
- `stage.total` p50 / p95: `sim-fast` −0.75 / −0.99 (p99 −1.09), `e01-stress` −1.01 / −1.07, `e01-shock` −0.64 / −1.05, `sim-work` −0.51 / −0.53, `sim-sweep` −0.42 / +0.09, `sim` −0.40 / −0.12, `sim-front` −0.29 / −0.67, `e01-pit` −0.13 / −0.27.
- All 15 rows `ok`; 30 of 30 judged pairs' digests equal. `sim-fast` `navigate` p50 read `regressed` in one rerun pair only (+0.13 ms), not in the other.
- Base binary `c6bb22e5`.

Checks:

- core 2,038 passed, kit 2,238, `kit_recipes` 387 serially and at 2, 3, 4, 6 and 12 workers, `guards_` 43, 01 536, clippy clean; after the review's fixes, core 1,970 lib tests passed and clippy is clean.
- Stills 9 of 9; digests 14 of 14 at 6, 1 and 2 workers; states 10 of 10.

`/code-review xhigh`: no bug, 7 nits.

- Fixed: a lease whose worker ended now drops the pool, as `map` does; `out` after a panic is documented as unspecified; `LOOK_CHUNK`'s cost measured (80 ns a ball); the decision added (`D-347`).
- Standing:
  - `known` is lost on a caught panic in `effect_tick`: release builds abort on panic (`D-041`), so only a test that catches one could see it.
  - The lease's tests sit in `mod lease_tests`, because `workers.rs` already holds `mod tests`.
  - Archetype matching runs four times a fork: that cost is inside the measured gain. | `perf-runs/20261214T033659Z-sitting/`, `perf-runs/20261213-systems-solver/step1/` |
| 2 SIM-PASS | 2026-12-14 | kept | Own moves against Step 1's sitting (`tools/step_delta.py`, two pairs, no rerun):

- `sim` `sim_pass` p50 8.70 → 2.67 ms, own −5.93 (−68 %, floor −25 %); `sim-work` 8.95 → 3.17, own −5.70 (−64 %, floor −25 %).
- `stage.total` p50 against the gate, both pairs: `sim` 18.68 → 12.17 and 18.57 → 12.02 ms, `sim-work` 20.78 → 14.57 and 20.54 → 14.52, `sim-front` 18.58 → 12.93 and 18.96 → 12.98, `sim-sweep` 18.74 → 12.08 and 18.61 → 11.97, `sim-fast` 17.16 → 15.83 and 17.02 → 15.96: all five under 16.7 ms.
- Own `stage.total` p50 / p95 / p99: `sim` −6.13 / −5.54 / −5.53, `sim-work` −5.61 / −5.59 / −5.29, `sim-front` −5.52 / −5.43 / −6.65, `sim-sweep` −6.23 / −5.57 / −5.71, `sim-fast` −0.44 / −0.21 / −6.66; the other rows within ±0.2 ms (`e01-shock` p95 +0.18 in one pair only, p99 −0.38).
- All 13 rows `ok`, nothing `regressed`; 26 of 26 judged pairs' digests equal. Not owned: `sim-front` `effect_tick` p99 +0.85 (a one-frame spike at the first forked verdict walk, which the verifier saw in every run; cause open), `sim-work` `sim_work` p50 +0.016.

Checks:

- kit 2,240 passed, `kit_recipes` 387 serially and at 2, 3, 4, 6 and 12 workers, `guards_` 43 (no pin moved), clippy and fmt clean; after the review's fixes kit 2,240, `kit_recipes` 387 serially and at 6.
- The tier oracles at 1, 2, 3, 4, 6 and 12 participants: 4 passed, two of them the exactness verifier's (outputs, `status_strength`, scaled lines, the queues digested; the release pool at its thresholds). Negative controls: the unfixed marks fail the outdoors oracle; a definitions cache never taken again fails the forked oracle (`step2/nc-defs.log`).
- Digests 12 of 12 at 6, 1 and 2 workers (SIM, `sim-catchup`, `e01-play`); states 12 of 12 (with `sim-catchup` and `sim-skip`).

Verifiers (`agents/verify-simpass-*.md`): exactness stands; the price stands; rules weakened on `D-342` for the definitions cache's missing negative control, now run.

`/code-review xhigh`: no bug, 7 nits.

- Fixed: two doc links; the test's `println!`; the share's capacity and occupants answers fail debug builds if reached; the serial path's `Tags` get after its early returns.
- Standing:
  - A table with a capacity source never forks, though a holder without a body reads 1: kept narrow, as no bench table has one.
  - A tier mostly of holders with a body forks and runs them whole: no bench row has one.
  - The READ rule's oracle reads no space value a person's step changes: the release-size oracle and the digests cover the path. | `perf-runs/20261214T053833Z-sitting/`, `perf-runs/20261213-systems-solver/step2/` |
| 3 PHYS-STACK | 2026-12-14 | kept | Own moves (`tools/step_delta.py`, two pairs, no rerun; against Step 2's sitting for `e01-stress`, `e01-shock` and `e01-play`, Step 1's for `e01-pit`, the gate for the rest):

- `e01-stress` `physics_step` p50 12.79 → 11.57 and 12.93 → 11.54 ms, own −1.33 (−10.3 %, floor −4 %); `e01-shock` `stage.total` p95 45.24 → 41.52 and 46.06 → 41.65, own −3.20 (−7.0 %, floor −3 %).
- Own `stage.total` p50 / p95 / p99: `e01-stress` −1.30 / −1.64 / −2.01, `e01-shock` −1.03 / −3.20 / −4.09, `e01-pit` −1.11 / −1.72 / −1.84, `blast` −0.71 / −1.36 / −1.44, `physics` −0.30 / −0.30 / −0.28, `friction` −0.14 / −0.18 / −0.23, `slopes` −0.03 / 0.00 / +0.04, `physics-sparse` −0.01 / −0.03 / −0.01, `terrain` +0.01 / +0.04 / +0.07 (`unchanged`, `noisy`), `e01-play` −0.01 / +0.02 / 0.00.
- All 10 rows `ok`, nothing `regressed`; 20 of 20 judged pairs' digests equal. Not owned: `e01-shock` `ball_look` p50 own +0.008 ms (0.23 after the fork), `chemistry` p95 +0.046; `e01-stress` `ball_look` +0.003, `iron_friction` p50 +0.012, `impact_damage` p50 +0.009; `blast` peak RSS +9.8 and +11.3 MiB, `regressed` in both pairs (not owned).
- `nm -S`: 54 `tungsten_core::physics` symbols change, 1,056,703 → 1,059,089 B in 01 (+2,386), as the stack's notes read; `physics_step` unchanged; new out of line `Workers::lend_first` 2,769, `arrival::depth_pass` 1,747 (`step3/nm/`).

Checks:

- core 2,047 passed (the lockstep scenes at 2, 3, 4, 6 and 12 participants, `physics_determinism`), kit 2,242, `kit_recipes` 387 serially and at 2, 3, 4, 6 and 12 workers, `guards_` 43 with `crowd` at 1,392 allocations and 617,952 bytes (a step grid's 90-entry marks table no longer grows in the window), 01 536, `just physics-release` 16 passed, clippy and fmt clean; after the review's fix core 2,047 and clippy clean.
- Digests 10 of 10 at 6, 1 and 2 workers (E01, PHYS); states 6 of 6, but the physics rows' bench states hash an empty World, so they check nothing; stills 9 of 9.
- The bit-level oracles are core's lockstep scenes, `physics_determinism`'s pinned hash at serial and 2 to 12, and the stills.

Verifiers (`agents/verify-physstack-*.md`): exactness not shown, nothing diverged.

- 73 of 73 digest runs equal at 1, 2, 3, 4, 6 and 12 participants.
- Five levers' order breaks fail tests.
- CONSUME-1's wake re-read, kept from the base loop, fails no test: only `e01-pit`'s and `e01-shock`'s digests catch its removal.
- No check varies the spawn order beyond the serial probes.
- Pricing: weakened, the floors met in window 2; this sitting's own moves meet them.
- Rules: weakened; its drafts are `D-348`, which now names `D-298`'s fork shape and chunk sizes as well as rule (1).

`/code-review xhigh`: no bug, 4 nits.

- Fixed: the public walks of a grid (`query`, `for_each_in`) refuse a distinct grid in release builds too; the decision, its markers, index rows and DESIGN's paragraphs added (`D-348`).
- Standing:
  - A distinct grid's owners each stage an id once: a debug check per insert would cost a set per grid, and the lockstep scenes compare every pair.
  - TAPER names the chunk taper, not the narrow phase, whose chunks stay as they were. | `perf-runs/20261214T063904Z-sitting/`, `perf-runs/20261213-systems-solver/step3/` |

## Follow-ups
