# Benchmarks

The rows `just perf` measures (`D-078` as redo 7.3 amends it), each owning one cost, and the counter guards that `just check` runs. `scripts/perf-rows.json` is the one registry: each row's package and folder, its launch, resolution, warm-up, frames, repeats, GPU runs, owned metrics, guards, known-drift metrics, budgets and `workload_version`, and for a row whose frames outrun 50 ms its run deadline's seconds a frame, `deadline_per_frame_s`. [`profiling-workflow.md`](profiling-workflow.md) covers running them, captures, sittings and verdicts. Dated results live in the captures under `perf-runs/` and in the history of this file; the levers below point at them.

```bash
just perf list                                   # every row, its kind and repeats
just perf run ecs                                # one capture
just perf sitting --quick                        # the working tree against the last tag, CPU rows, informational
cargo run -p example-02-bench                    # physics at `default`, interactive; Tab cycles the thirty-two benchmarks
TUNGSTEN_BENCH=gpu TUNGSTEN_BENCH_PRESET=min cargo run -p example-02-bench
```

**Reference machine.** Ryzen 5 6600H, Radeon 660M (Mesa RADV `REMBRANDT`), Vulkan, `immediate` present mode with latency 1, governor `performance`, generic x86-64 release builds with frame pointers, every function and non-fallthrough block aligned to 64 bytes (`just perf`'s default flags). Its numbers are informational (`D-070`).

## Harness

- **Two kinds of row.** The thirty-two benchmarks of `examples/02_bench/` (package `example-02-bench`) run one per launch, selected by `TUNGSTEN_BENCH` and `TUNGSTEN_BENCH_PRESET` and captured under `TUNGSTEN_SMOKE_FRAMES`, which pins dt to 1/60 s. The game rows run a game's own build in script mode (`D-225`) on an inline script the registry holds: setup steps, then the warm-up and the window, ending on the row's asserts; script mode pins dt too.
- **The bench binary.** `main.rs` resolves the configuration (`knobs.rs`: preset, then scale, then overrides, then validation) and builds the app through `bench_app`, which the counter guards build alike. `TUNGSTEN_BENCH_DESCRIBE=1` prints every benchmark's knobs and presets as JSON and `=config` the resolved configuration, before a window opens. `TUNGSTEN_OVERLAYS_ON=physics,systems,inspector` enables overlays. In an interactive run Tab relaunches the binary on the next benchmark, keeping the preset when it has it.
- **Determinism.** Every random choice comes from `Pcg32::seeded(seed)` and dt is pinned, so one build replays one workload. No rendered text depends on wall-clock time. A capture's runs share a digest over the window's `physics:` and `bench:` lines.
- **Assets.** `gen.rs` generates every bench texture under `bench_` IDs through a `TextureSink`: the renderer uploads them, and the counter guards' headless sink hands out the harness's handles and uploads nothing, so both register the same sprites, pages and batch keys. The bench's only asset files are `examples/02_bench/assets/manifest.json` and the `bench_heavy` shader and material it lists, which `gpu` loads after the root manifest; `boot` writes its own, seeded, under `target/bench-boot/`.
- **Lean view.** `view.rs` is a culled, unsorted extract over `Position` plus `ViewSprite`. `physics`, `ecs` and `churn` draw through it, so their render cost stays flat as they scale; `gpu` and `particles` use the engine's extracts.
- **Telemetry.** `counters.rs` logs `bench-config:` once and `bench:` counters every frame, on log target `bench`; a frame's `bench:` line prints in the next frame. The app logs one `startup:` line once loaded and presented (redo 7.9, `StartupTimings`): its phases and milestones in ms, `n/a` for one not measured, which `perf_stats.py` reads as one sample a run of `startup.<field>`.
- **Engine hook.** `Bench::engine_config` runs before the window opens; `gpu` applies `aa` and `bloom_mips` there unless `TUNGSTEN_RENDER_MSAA`, `TUNGSTEN_RENDER_POST_AA` or `TUNGSTEN_RENDER_BLOOM_MAX_MIPS` is set. The runner clears those variables.
- **Workload version.** A change to a row's work bumps its `workload_version` in the registry; engine changes never do. Every row is at version 1.
- **Peak RSS** is reported for every row and judged only between captures of one sitting.

## `physics` and `physics-sparse`

`physics` (pachinko) owns the narrow phase, contact build, solve, collision events and sleep bookkeeping; `physics-sparse` owns proxy gather, broadphase build and pair query. Warm-up 120 frames. Module: `physics.rs`.

- **Pachinko.** Balls fall through a staggered peg field into bins and recirculate: a bin floor teleports a ball to the spawn band on its first contact, `bumpers` of the pegs kick a touching ball to at least `kick`, and a ball below 30 px/s for 0.25 s gets a seeded kick and respawns at 0.4 s, so nothing sleeps. The board width follows `balls · mean area / (fill · 1,824)` in whole bins; the culled view draws only visible balls.
- **Sparse.** `bodies` circles of `radius` move at 600–1,400 px/s with no gravity and restitution 1 in an arena sized by `density`, their speeds renormalized every frame; about 6,660 are visible at zoom 0.5.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `mode` | `pachinko` | `pachinko`, `sparse` | | |
| `balls` | 8,000 | 200–400,000 | yes | Board width follows |
| `fill` | 0.36 | 0.05–0.40 | | Ball area ÷ board area |
| `radius_mix` | `mixed` | `uniform`, `mixed`, `wide` | | |
| `peg_radius` | 5 | 2–12 px | | |
| `bumpers` | 0.2 | 0–1 | | Share of pegs that kick |
| `kick` | 260 | 0–1,000 px/s | | |
| `gravity` | 900 | 100–3,000 px/s² | | |
| `restitution` | 0.3 | 0–1 | | |
| `bodies` | 8,000 | 1,000–2,000,000 | yes | Sparse only |
| `radius` | 2 | 1–8 px | | Sparse only |
| `speed_min`, `speed_max` | 600, 1,400 | 50–8,000 px/s | | Sparse only |
| `density` | 0.01 | 0.001–0.05 | | Sparse only |
| `substeps`, `iterations`, `cell` | 4, 1, 32 | | | `PhysicsConfig` fields |
| `sleep` | `on` | `on`, `off` | | |
| `render` | `culled` | `culled`, `none` | | |
| `seed` | 1 | u64 | | Every benchmark has it |

- **Presets:** `min` (1,000 balls), `default`, `sparse-min` (2,000 bodies) and `sparse` (the `physics-sparse` row).
- **Owned:** `physics`: `physics_step` p50/p95 and `update` p95. `physics-sparse`: `physics_step` p50/p95.
- **Guards:** `physics.sleeping <= 0` on both; `bench.teleports >= 1` on `physics`.
- **Reference machine**, 2026-11-23, after the engine performance pass (the same close sitting, `perf-runs/20261123T170209Z-sitting/`): `physics` `physics_step` p50 6.35 → 4.67 and 6.33 → 4.65 ms, p95 6.59 → 4.82; `physics-sparse` 3.24 → 2.57; and in their own rows `friction` 6.61 → 4.59, `slopes` 2.15 → 1.64, `terrain` 4.30 → 3.94: each row's pile is past the pool's thresholds.
- **Reference machine**, 2026-11-24, after the CPU threads pass (its close sitting's ten runs against `eef99146`, `perf-runs/20261124T233225Z-sitting/`, digests equal): `physics` `physics_step` p50 4.66 → 3.95 and 4.68 → 3.96 ms, p95 4.82 → 4.13 and 4.86 → 4.12; `physics-sparse` p50 2.57 → 2.45 and 2.56 → 2.44: the pair loop consuming the narrow phase's chunks as they finish and a repair's walks and removal on the step's pool. At one worker both read `unchanged` (`perf-runs/20261125T000810Z-sitting/`). A profile-guided build read `physics` `physics_step` 3.9 to 4.5 % slower, `regressed` (the levers' PGO line).

## `ecs`

Owns steady-state query iteration. Warm-up 60 frames. Modules: `ecs.rs`, `ecs/systems.rs`.

- **Components.** Up to 16 per entity (`Position`, `Vel`, `Acc`, `Heading`, `Health`, `Regen`, `Cooldowns`, `Brain`, `Team`, `Faction`, `Stats`, `Tint`, `Phase`, `Age`, `Follow`, `Bag`) and zero-sized tags that fragment the archetypes.
- **Systems,** each a different query shape: `brain`, `cooldowns`, `buffs`, `regen`, `stats_decay`, `accelerate`, `follow` (one random-access lookup per follower), `integrate`, `bounds_wrap`, `heading`, `tint`, `age_phase`, `team_bags` and `faction_histogram`, then `ecs_audit`. Nothing structural happens after startup.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `entities` | 250,000 | 1,000–4,000,000 | yes | |
| `fragmentation` | 8 | 1–256 | | Tag combinations |
| `optional` | `on` | `on`, `off` | | |
| `followers` | 0.1 | 0–0.5 | | |
| `systems` | `all` | `all`, `dense`, `sparse` | | |
| `view` | 4,096 | 0–65,536 | | Rendered sample |

- **Presets:** `min` (1,000 entities) and `default`.
- **Owned:** `update` p50/p95 and each of the 14 systems at p50.
- **Guards:** `bench.structural <= 0` and `bench.entities constant`.
- **Reference machine**, 2026-11-21: `update` p50 10.12 → 9.74 and 10.15 → 9.74 ms once a query's collection walks its shape's set bits and gives no entry for an archetype with no rows (7.14's C4, `ebc81a73`, `perf-runs/20261121T102443Z-sitting/`); the guard's window fell from 7,920 allocations and 35.6 MB to 1,860 and 11.7 MB.

## `churn`

Owns structural change: command recording, `World::flush`, archetype moves, and entity allocation and free. Warm-up 60 frames. Module: `churn.rs`.

- **Population.** A pre-aged population is replaced FIFO, each entity living `1/turnover` frames; each spawn inserts `components` components, applied as one move by the flush in `deferred` mode and one move each in `immediate` mode. Survivors gain and lose one of `statuses` status components on a one-frame cycle.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `population` | 125,000 | 1,000–2,000,000 | yes | |
| `turnover` | 0.05 | 0–0.5 | | |
| `toggles` | 0.05 | 0–0.5 | | |
| `components` | 6 | 2–12 | | |
| `statuses` | 3 | 1–8 | | |
| `mode` | `deferred` | `deferred`, `immediate` | | |
| `view` | 0 | 0–16,384 | | Rendered sample |

- **Presets:** `min` (population 1,000) and `default`.
- **Owned:** `flush` p50/p95 and `churn_scan`, `churn_despawn`, `churn_toggle`, `churn_spawn` at p50.
- **Guards:** `bench.population constant` and `bench.spawned == bench.despawned`.

## `gpu` and `gpu-throughput`

Own the render path: the default extract, encode, text shaping and every GPU pass. Warm-up 60 frames; each run has a GPU run beside its timing run. Modules: `gpu.rs`, `gpu/scene.rs`.

- **Scene.** `sprites` screen-locked sprites over `z_layers` interleaved layers (lit orbs and crates, `shader_share` drawn with `bench_heavy`, unlit textures), `glow` alpha-blended overdraw sprites, `lights` moving point lights plus a directional one, a render-only tilemap `tile_layers` deep under a ping-ponging camera, 100 text sections of which `text_change` change each frame, and the `post` chain with `aa` and `bloom_mips`. `bench-config` derives the expected batch count, which the startup checks.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `sprites` | 2,000 | 0–2,000,000 | yes | |
| `sprite_px` | 24 | 4–128 | | |
| `textures` | 4 | 1–8 | | |
| `z_layers` | 8 | 1–64 | | Drives the batch count |
| `lit` | 0.5 | 0–1 | | |
| `lights` | 16 | 0–16 | | |
| `glow`, `glow_px` | 20,000, 48 | | `glow` | |
| `shader_share`, `shader_iters` | 0.1, 32 | | | `lit + shader_share <= 1` |
| `tile_layers`, `tile_px` | 3, 16 | | | |
| `scroll`, `zoom` | 600, 1.0 | | | |
| `glyphs`, `text_change` | 4,000, 1.0 | | `glyphs` | |
| `post` | `light` | `none`, `light`, `full` | | |
| `aa` | `smaa_high` | `off`, `smaa_high`, `msaa4` | | |
| `bloom_mips` | 6 | 1–8 | | |
| `resolution` | 1920x1080 | up to 3840x2160 | | |

- **Presets:** `min`; `default` (the `gpu` row); `throughput` (the `gpu-throughput` row: 400,000 unlit 8 px sprites in one batch, nothing else); `visual`, which `just visual` compares with `examples/02_bench/tests/fixtures/gpu-visual.png`; `cones` (the `gpu-cones` row, 8.1's third plan): the default's knobs, its sixteen moving lights cones of the same radius and colour, each beam 1.2 rad wide, facing its own way and turning at its own rate through its `Transform`. The switch is the preset's, not a knob, so the other rows' knobs, which a capture's workload holds, stay as the last tag's.
- **Owned:** `gpu`: the scene pass (`gpu.scene`) and `render_span` p50/p95; `post0_bloom_threshold`, `post0_bloom_composite`, `post1_vignette`, `smaa_edges`, `smaa_blend_weights`, `smaa_neighborhood` and `text` at p50; `extract` and `render_encode` p50/p95. `gpu-throughput`: `extract` and `render_encode` p50/p95. `gpu-cones`: `gpu.scene` and `gpu.render_span` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** none. A GPU run needs 95 % of its window sampled on an adapter with timestamp queries.
- **GPU counters** (`just perf counters`): both rows pin `draw_calls`, `upload_bytes`, `text_renders` and `sprite_batches`.
- **`gpu-throughput`'s `extract` is half stall** (7.14's gate, 2026-11-21). The stage reads about 12 ms a frame (mean 11.890, p50 11.984 of a 13.662 ms `total` over the 0.118 release sitting's ten runs, `perf-runs/20261121T011258Z-sitting/`), but a run's first frame, with no GPU frame in flight, reads 5.5–6.7 ms and the second 12.2–12.9, the GPU's scene pass being 9.45 ms p50. In 9 of those 3,000 window frames the stall sat on the encode's copy of the same 19,200,128 instance bytes instead (6.17–7.11 ms against its 1.33 p50) with the frame's `total` unchanged: it follows the integrated GPU's pass onto whichever stage writes memory under it. With the fill cut to a quarter (`sprite_px=4`, the same 400,000 sprites) the extract's p50 reads 6.67–6.71 ms against 11.86–11.96, 0.56–0.57 of the row's, in three pairs on a quiet machine (`fill_cut.py` in `perf-runs/20261121-cpu-pass-plan/tools/`, `perf-runs/714-cpu-pass/step-1/fill-cut.log`). The ratio shows the reading follows the fill, not where the extract's own floor is, so the stage's reading is not a quantity a CPU fix can halve: 7.14's C6 is judged on a reading taken with the GPU idle.
- **The headless extract control** (7.14's second plan, 2026-11-21) is that reading. `the_extract_headless`, an ignored release test in `examples/02_bench/src/tests/guards.rs`, steps `gpu-throughput`'s scene (400,000 sprites in one batch) through the shared frame loop with no renderer (`D-110`), so no GPU pass shares memory with the extract: 60 warm-up frames, then 300 whose `FrameTimings::extract_ms` it prints as p50, p95 and lowest, with the frame before the window and the one after it checked to draw every sprite.
  - **Run:** five times in turn with the runner's flags, alone on a quiet machine with no capture running: `RUSTFLAGS="-C force-frame-pointers=yes -C llvm-args=-align-all-functions=6 -C llvm-args=-align-all-nofallthru-blocks=6" CARGO_TARGET_DIR=target/perf/tree-aligned cargo test --release -p example-02-bench --locked the_extract_headless -- --ignored --nocapture`.
  - **Read:** a reading is the median of the five p50s, which outvotes the one run in five that lands in a slower mode. A candidate reads lower than a base when its median is and at least four of its five runs sit under the base's lowest.
  - **Why no row:** no windowed variant has the GPU idle. At one pixel a sprite (`sprite_px=4,zoom=0.25`) a GPU timing run still reads the scene pass 2–3 ms a frame (2.07–3.00, against 9.4 on the row), and the extract's p50 4.9 ms there against 12.0 on the row and 5.8 headless.
  - **Its milliseconds are its own:** the test binary compiles the extract's row loop to 250 instructions a sprite where the bench binary's is 217, so a base and a candidate are both read on the control and neither against a row.
  - **The first reading** (`d1c1ea22`'s tree with the control added): 5.833, 5.832, 5.791, 5.809 and 5.791 ms, median 5.809; a set on the same source before `rustfmt` moved one import read 5.789, 5.792, 5.788, 5.793 and 5.801, so two builds of one loop sit 0.3 % apart. `gpu-throughput` `stage.extract` read p50 11.94, 12.03 and 12.04 ms in a capture between them (`perf-runs/20261121T185742Z-gpu-throughput/`).
  - **After 7.14's C6** (2026-11-21, the next reading's base): the plain row loop read 3.568, 3.533, 3.547, 3.547 and 3.552 ms (`e2f0487c`, median 3.547) and the keyless frame 3.335, 3.337, 3.317, 3.314 and 3.308 (`a32172fe`, median 3.317), each beside five runs of its parent's build (`perf-runs/714-cpu-pass-2/step-3/`, `step-4/`).
- **`gpu`'s `render_encode` reads the scene pass inversely** (7.15, 2026-11-22). The stage's own work on this row is mostly text (1.74 ms mean of an 11.04 ms `total` at 7.15's gate, 0.23 with nothing drawn), but its reading rises as the GPU's scene pass falls. On one build the gate's light sweep read it 1.74 / 2.02 / 2.10 / 2.22 ms at `lights=` 16 / 8 / 4 / 0, the scene pass 6.93 / 6.22 / 5.79 / 5.36 (`perf-runs/715-gpu-pass/step-1/bench/`). The fragment's range test, a change of the lit shader's text alone, read it p50 1.664 → 1.950 and 1.686 → 1.938 ms, `regressed`, beside `gpu.scene` 6.942 → 6.330, `render_span` 10.432 → 9.822 and `total` 10.708 → 10.106, with the same 76 draw calls and the same upload bytes, p50 1,664,304 (`perf-runs/20261122T035647Z-sitting/`, and again in `perf-runs/20261122T040840Z-sitting/`): the acquire's wait fell 7.660 → 6.616 ms while `render_encode_pre_acquire` rose 1.600 → 1.886 and `render_submit_present` 0.504 → 0.652. So a change that shortens this row's GPU frame is judged on `total`, with the stage named as the one that reads the contention ([profiling workflow](profiling-workflow.md), "Judge relocated work on frame time"); judged on the stage, the range test stopped in 7.15's first plan; the second landed it, and the light skip after it, judged on `total` (known issues).
- **After 7.15's first plan** (2026-11-22, `02de1761`): `gpu` reads as before it, the scene pass p50 6.940 → 6.938 and 6.942 → 6.940 ms and `render_span` 10.428 → 10.418 and 10.420 → 10.424 against 0.118 at the plan's close (`perf-runs/20261122T045713Z-sitting/`). Each of its sixteen point lights reaches about half the view, so the light list by reach drops none, and its lit path, the scene pass less the same frame with lit batches drawn plain, reads 1.742 ms against 1.738 at the gate (`perf-runs/715-gpu-pass/step-2/gpu-g1.log`): G1's target on this row, at most 0.869, was open with the range test.
- **After 7.15's second plan** (2026-11-23, `dc89562f`): the lit path reads 0.832 ms, under G1's target. A lit fragment computes a point light's attenuation first and skips the rest of its term where that is 0 (`4fa9ea27`: the lit path 1.133 ms, the scene pass p50 6.938 → 6.334), and a quad's vertices mark the lights that cannot reach it, which its fragments pass over (`a0f4574c`: 0.832, the scene pass 6.326 → 6.014; off under MSAA). The split that led to the mark, the lit shader swapped by its asset file on one build (`perf-runs/20261122-gpu-pass-2-plan/bench/`): sixteen terms a fragment cost 1.573 ms and sixteen rejections 0.647, 41 % of a term each, with 35 % of the light and fragment pairs in reach, so after the range test alone the lit path was about 0.16 ms with no light, 0.55 of terms in reach and 0.42 of rejections. On the landed shader the light sweep reads the scene pass 6.022 / 5.694 / 5.521 / 5.366 ms at `lights=` 16 / 8 / 4 / 0 and 5.190 with lit batches plain, 0.175 of the lit path with no light (`perf-runs/715-gpu-pass-2/step-2/g1.log`). Against 0.118 at the plan's close the scene pass reads p50 6.938 → 6.016 ms, `render_span` 10.428 → 9.498 and `total` 10.710 → 9.796, with `render_encode` 1.660 → 2.020, the inverse reading above, accepted (`perf-runs/20261123T024118Z-sitting/`; known issues). The row draws under `cpu_stable` and its sprites are generated and unmeasured, so the depth sort and the clip move nothing on it.
- **`gpu-throughput`'s `render_encode` p95 follows the base's run mix** (2026-11-22). In the four sittings from 7.14's close on that hold the row, the tree's ten captures read it 2.75–3.46 ms, where `v0.118.0`'s read 1.72–2.44 in five captures and 5.55 in a sixth: `noisy` at 7.14's close (2.438 → 2.752 and 2.214 → 3.166), unmoved across the light list's commit (2.848 → 2.866 and 3.264 → 2.808, `perf-runs/20261122T030739Z-sitting/`), `regressed` at 7.15's first plan's close (1.720 → 2.910 and 2.200 → 3.460, `perf-runs/20261122T045713Z-sitting/`) and `ok` in that row's rerun (5.548 → 3.166 `noisy`, 1.980 → 2.842 `regressed`, `perf-runs/20261122T054937Z-sitting/`). Its p50 read `noisy` in all eight pairs, and the row's `extract` `improved` in every pair against `v0.118.0`.
- **After the GPU foundation pass** (2026-11-24, `ce88ffc2`, `D-305` to `D-310`; `perf-runs/20261124T131621Z-sitting/` against `b12958b4`, both pairs). The frame is declared as a graph over pooled targets (`D-305`) and the swapchain's first full write loads `DontCare` (`D-306`): `render_span` p50 9.458 → 9.308 and 9.454 → 9.308 ms with the scene pass as it was (6.020 → 6.016), the whole of it `smaa_neighborhood`, the pass that writes the swapchain, 0.80 → 0.66 ms. The composer (`D-307`) fuses nothing on this row, whose stack ends ahead of an SMAA tail: with the row's last pair fused ahead of it the frame read 67 pixels past one 8-bit step, the furthest 115, SMAA's edge test turning a one-step difference into another blend. The row's sixteen lights are a frame of the block's loop (`D-310`), and `gpu-throughput` reads as before.

## `particles`

Owns particle emit, tick and count refresh, and animation playback. Warm-up 180 frames. Module: `particles.rs`.

- **Emitters** move on Lissajous paths and draw on `configs` generated configs spanning every emission kind and velocity model, each targeting about 150 × `rate` live particles; bursts re-arm on their periods (`D-143`). **Animated sprites** play `clips` generated 8-frame clips on one atlas page. Both draw through the default extract, whose cost `gpu` owns.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `emitters` | 280 | 0–20,000 | yes | |
| `configs` | 12 | 1–64 | | |
| `rate` | 1.0 | 0.1–10 | | |
| `budget` | 100,000 | 1,000–5,000,000 | yes | `ParticleBudget::global_cap` |
| `animated` | 8,000 | 0–1,000,000 | yes | |
| `clips`, `anim_fps` | 8, 12 | | | |
| `motion` | `on` | `on`, `off` | | |

- **Presets:** `min` (8 emitters, 500 animated sprites) and `default`.
- **Owned:** `particle_count_refresh`, `particle_emit`, `particle_tick` and `animate_sprites`, each p50/p95 (`D-133`).
- **Guard:** `bench.live within ±10% of its median`.
- **Reference machine**, 2026-11-21, after 7.14's C3 (a clip's slot kept in `AnimationState`, `63c4fa78`): `animate_sprites` p50 0.232 → 0.102 and 0.236 → 0.104 ms and p95 0.278 → 0.172 and 0.280 → 0.166 in its sitting's two pairs (`perf-runs/20261121T192806Z-sitting/`), 0.240 → 0.104 and 0.242 → 0.100 ms against 0.118 at the pass's close (`perf-runs/20261121T224015Z-sitting/`), the row's digest unchanged.

## `terrain`

Owns the runtime terrain's share of `physics_step` (redo 7.8): the registry's writes and journal, the tile cache's chunk re-traces and the edited map's proxy rebuild, the pair grid's tile restage and the sensors' re-test of the cells written under them. Warm-up 120 frames. Module: `terrain.rs`.

- **Cave.** A seeded cave of 16 px cells under a sky band an eighth of the map's height: noise smoothed four times, cut by a two-column drain every 64 columns, in a collision layer and a styled art layer of 16 generated variants and a brush, auto-tiled by open sides. Each frame refills the cells it broke 60 frames before, then breaks `edits` floors (solid cells under air), a seeded one in each column of a seeded walk, in both layers, so from the 60th frame on the solid count holds. Circles of 3, 4.5 and 6 px fall on it and through the floors broken under them; one below the map respawns in the sky. Each of the `sensors` sensors is a column the map's height. The art layer draws through the engine's tilemap extract and the bodies through the lean view, the camera fitting the map.
- **Settling.** Bodies collect in the cave's pits slowly, the awake count falling from 1,200 to about 960 over a `default` capture, while `physics_step` holds: the edited map's proxy rebuild and the tile restage lead it (p50 5.35 ms, p95 5.77 ms on the reference machine, 2026-10-30; 4.26 and 4.49 ms on 2026-11-11, after the CPU stress pass).

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `width`, `height` | 512, 192 | 32–4,096, 32–1,024 | | Cells of 16 px, the sky's band included |
| `bodies` | 1,200 | 0–20,000 | yes | |
| `edits` | 32 | 1–256 | yes | Floors broken a frame in both layers; as many refilled |
| `sensors` | 4 | 0–16 | | |

- **Presets:** `min` (64 × 32 cells, 60 bodies, 4 edits, one sensor) and `default`.
- **Counters:** `bench:` `bodies`, `edits`, `refills`, `traced` (chunks traced that frame), `awake`, `respawns` and `visible`.
- **Owned:** `physics_step` p50/p95 and `update` p95.
- **Guards:** `bench.edits constant` and `bench.traced <= 256`, 8 × `edits`: each of a frame's 2 × `edits` collision writes re-traces at most the chunks within one cell of it.

## `saves`

Owns a world save's capture (redo 7.9): `capture_world` over named objects and a named spawner's runtime spawns, then `serde_json::to_vec`, each frame. Warm-up 60 frames. Module: `saves.rs`.

- **World.** One area of named objects with `Health`, `Stats` and `Tags`, and a named spawner's runtime spawns from an empty prefab, each a kinematic circle with a velocity; everything drifts across the viewport, bouncing off its edges, so each save holds changed positions. The kit's health, stats and tags plugins and the physics plugin build into a schedule the app never runs: their saved components register, their systems stay out of the frame. `save_snapshot` runs in `pre_update`, after the counters, where the command buffer is empty; the lean view draws everything.
- **Cost.** At `default`, 12,101 saved entities and about 1.61 MB a save, the 12,000 spawns one table (format 2, `D-295`): `save_snapshot` p50 4.8 ms, p95 4.9 ms (reference machine, 2026-11-21, ten runs: p50 12.99 → 4.85 and 12.94 → 4.82 ms in the two pairs of the table's sitting, `perf-runs/20261121T222526Z-sitting/`, the save 3,072,770 → 1,608,917 bytes and the run's peak RSS 95.6 → 74.1 MiB; 18.33 → 4.84 and 18.27 → 4.81 ms against 0.118 at the pass's close, `perf-runs/20261121T224015Z-sitting/`). Before the table a record a spawn was a `Value` tree, its text and its drop: 12.9 ms once the capture's own costs went (18.23 → 12.93 and 18.17 → 12.89 ms, `perf-runs/20261121T132058Z-sitting/`: the spawns read an archetype at a time, each record only the components its archetype holds, its error's label built on an error alone, its area found without cloning the name, no waiting reference looked up while none waits), 17.87 ms p50 at 7.14's gate, whose target for C5 was half that, 8.934 ms, and 26.5 and 29.2 ms on 2026-10-31 (a diagnostic sitting beside a remote desktop). What remains is a row's own work: each column's keyed read, its leaves' pushes and their text.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `objects` | 100 | 1–10,000 | yes | Named objects in the area |
| `spawns` | 12,000 | 0–100,000 | yes | The named spawner's runtime spawns; 12,000 is example 01's full pit |

- **Presets:** `min` (20 objects, 200 spawns) and `default`.
- **Counters:** `bench:` `saved` (records), `bytes` (the serialized save) and `visible`.
- **Owned:** `system.save_snapshot` p50/p95 and `stage.update` p95.
- **Guards:** `bench.saved constant` and `bench.bytes <= 3,080,192`, the first valid reading's 3,074,117 rounded up to 64 KiB. The bound stays format 1's though a format-2 save is 1,608,190 bytes, so a sitting against a base from before the table holds its guard on both sides.

## `boot`

Owns a boot on a game's assets (redo 7.9): the load plan's units in slices behind boot frames, from the window's opening to the first frame on the loaded game. Module: `boot.rs`.

- **Workload.** Before its run the bench writes seeded assets under `target/bench-boot/<preset>/` and their manifest: PNG sprites of 16 to 96 px, eight-frame sheets of 16 to 64 px frames and 16-bit mono WAV sounds, five in 117 a minute long and the rest a quarter second, with a boot group of the root manifest's `sans`, `green_circle` and `blue_square`; a stamp of the configuration skips the writing when the files stand. The app then boots on the root manifest and that one. The frames after it draw nothing of the bench's.
- **What it measures.** The `startup:` line (`StartupTimings`, one sample a run): `first_frame` and `loaded` from the window's opening, and `slice_max`, the longest boot slice; `boot_frames` and `slice_max` hang on the clock, so they stay on that line, outside the workload digest.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `sprites` | 2,700 | 1–20,000 | yes | PNG sprites, 16 to 96 px; 2,700 is example 01's scale |
| `sheets` | 40 | 0–1,000 | yes | Eight-frame sheets of 16 to 64 px frames |
| `sounds` | 117 | 0–2,000 | yes | 16-bit mono WAVs, five in 117 a minute long, the rest 0.25 s |

- **Presets:** `min` (64 sprites, 4 sheets, 4 sounds, none a minute long) and `default`.
- **Counters:** `bench:` `sprites`, `frames` (sheet frames), `sounds` and `units` (the load plan's), fixed by the seed.
- **Owned:** `startup.first_frame`, `startup.loaded` and `startup.slice_max`, p50.
- **Guards:** `bench.units constant`. No budget (9.1).
- **`slice_max` is the pack and the decode's remainder** (7.15's second plan, 2026-11-22). A boot slice runs units until 12 ms have passed, so the slice that holds the pack unit, about 60 ms, also holds what the decode units left of their last slice, between nothing and 12 ms: 2.4 ms at `a0f4574c`. A change that adds a millisecond to the decode moves the metric by as much, and one that adds it to the pack too: a byte-wise pass over every sprite's pixels inside the pack read `slice_max` p50 63.3 → 70.3 ms and `pack` 60.7 → 66.4, and the same pass as word arithmetic at the decode 63.7 → 63.9 (`perf-runs/20261122T201205Z-sitting/`, `perf-runs/20261122T210419Z-sitting/`). The pack also read 3.3 ms longer with the scene depth target unallocated at start-up, its atlas pages' uploads paying for it; no profile was taken (known issues' render F11).
- **The candidate's side reads apart from the base's** (the same plan's sittings). In all twelve judged pairs of the six sittings that hold the row the candidate read `startup.first_frame` p50 8 to 10 ms under the base's (93–94 against 102–104 ms), and in eleven of them its peak RSS 2 to 16 MiB over it, one commit's code among them read as a candidate and then as the next sitting's base. The reading follows the side, not the change; its cause was not looked for.
- **The plan's units read 2,883 from `9829c851` on,** where they read 2,882: the load plan's `PostEffects` unit (`D-308`), which this row's `bench:` line counts. The row's digest hashes that line, so a sitting across the commit reads its first-run digests apart, and nothing else of the row's workload moves.
- **`slice_max` across the GPU foundation pass** (2026-11-24, `D-305` to `D-310`): no reading the pass can be held to. Over its eight sittings against `b12958b4` the tree's p50 read 63.9 to 70.0 ms and the base's own binary 63.9 to 68.0, means of 66.5 and 65.5: `regressed` in both pairs once (`dcfe3b5e`'s sitting, 65.0 → 70.0 and 63.9 → 68.1, and `ok` in its retake), `regressed` in one pair of two at the close (63.886 → 67.448 and 64.950 → 67.680, the second `noisy`; `perf-runs/20261124T131621Z-sitting/`), and `unchanged`, `noisy` or `improved` between. By hand, 25 interleaved runs a binary, the tree read level with the base at `dcfe3b5e` (medians 64.11 and 64.31 ms) and 3.5 ms under it at the close (64.75 against 68.22, the pack 60.51 against 63.87): the same two binaries a sitting had read the other way round an hour before. The metric follows the run and the side more than the change, as `first_frame` does (above); the pass left start-up allocating no target (`D-305`), which the probe before it read at no cost to the pack (60.5 to 61.7 ms).
- **Across the CPU threads pass** (2026-11-24, `perf-runs/20261124T233225Z-sitting/` against `eef99146`): the side reading above again, `first_frame` p50 104.10 → 94.55 and 104.25 → 95.11 ms, peak RSS 13.6 MiB over the base's in one pair (`regressed`) and 6.0 in the other (`noisy`), the row `ok`. A profile-guided build read `first_frame` −4.8 % (the levers' PGO line).

## `spread`

Owns chemistry's spread over a saturated field (redo 7.10b): `chemistry`'s run (the emissions through its grid, the queue's merge, its take of 256 and the builds it applies), `chemistry_tick` and `effect_tick`, whose instances count the emission clocks. Warm-up 60 frames. Module: `spread.rs`.

- **Field.** `entities` bodiless receivers tagged `flammable` on a square grid 24 px apart, every one lit at the start with `burning` (an intensity of max 4 and decay 0.5, sending `heat` 1 within 50 px every 0.25 s), and the rule `heat` on `flammable` building `burning` by 1, all inserted in code. Each receiver emits every 0.25 s, so the queue holds one `heat` entry per receiver and drains its cap of 256 a run, and no receiver goes out. The kit's tags, health, effects and chemistry plugins run in the app's schedule with their phases (no `KitPlugins::set()`); the lean view draws the dots.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `entities` | 12,000 | 1–100,000 | yes | Receivers on a square grid 24 px apart; 12,000 is the redo's spread row |

- **Presets:** `min` (200 receivers) and `default`.
- **Counters:** `bench:` `entities`, `burning` (receivers carrying it), `pending`, `dropped`, `cut` and `ran` (chemistry's queue and counts), read from the frame's final state.
- **Owned:** `system.chemistry`, `system.chemistry_tick` and `system.effect_tick` p50/p95, and `stage.update` p95.
- **Guards:** `bench.pending <= 16,384` (the queue's bound), `bench.dropped <= 0` and `bench.burning >= 12,000`, its first valid reading rounded down to a thousand: the whole field stays lit.
- **Reference machine**, 2026-11-21, after 7.14's C2 (its close sitting's ten runs against 0.118, `perf-runs/20261121T143639Z-sitting/`): `system.chemistry` p95 5.11 → 2.42 and 5.10 → 2.44 ms, p50 0.20 → 0.14, and `stage.update` p95 6.62 → 3.87 ms, the digest unchanged. An emission step's frame, one in fifteen, read 4.0 ms of `chemistry` before the last step: the grid's scan 1.6, the spread's merges 1.0, the queue's index probes 0.9, the cells' sort 0.19 (`perf-runs/714-cpu-pass/step-9/spread-hot-before.txt`). The grid's cell directory, packed centres and squared test took 1.1 ms of the p95 (`f2e4597b`), and a receiver's kept slot as a hint across runs, compact entity buckets, the cells' order kept and the take keyed to its cut-off age 1.5 (`c33f83f7`).
- **A profile-guided build** (the CPU threads pass's probe, 2026-11-24, not shipped): `update` p50 −22 % (the levers' PGO line).

## `rooms`

Owns a live room's patch (redo 7.12), the path a script's `level` step and a room file's reload share: `World::apply_room_batch` applies a batch to a copy of the room's document, compiles it for the batch's check and again for the patch, checks its objects against the prefabs, compares the cells and writes the changed ones in place, and despawns the moved objects and spawns them again under their names; and, every 120 frames, the room's whole spawn. Warm-up 120 frames. Module: `rooms.rs`.

- **Room.** Built in code (`World::insert_room`): a seeded cave of 16 px cells, a floor four rows deep and two walls, a ramp every 20 columns rising right four rows, 45° and 2:1 in turn, seeded ledges and a one-way bridge line a third of the way down, in an art layer and a collision layer on a styled rock brush with its slope tiles; `bodies` circles of a prefab registered in code, dynamic bodies the step never moves, since the physics plugin builds into a schedule the app never runs, as `saves`'s does. Each frame's batch moves the first `moves` bodies a cell right and paints `paints` seeded art cells; the next frame's moves them back and erases the cells, so from the second frame on every frame patches the same work. Every 120 frames the room's instance and objects despawn at once, freeing their names, and the room spawns again. A moved body's new spawn takes its lean-view sprite from the instance through the spawn inheritance; the art layer draws through the engine's tilemap extract, the camera fitting the room.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `width`, `height` | 120, 68 | 40–512, 24–256 | | Cells of 16 px |
| `bodies` | 400 | 1–10,000 | yes | |
| `moves` | 16 | 1–1,000 | yes | Bodies a batch moves a cell, at most `bodies` |
| `paints` | 32 | 1–1,000 | yes | Art cells a batch paints, or erases on the next |

- **Presets:** `min` (40 × 24 cells, 40 bodies, 4 moves, 8 paints) and `default`.
- **Counters:** `bench:` `moved` (bodies the frame's patch spawned again), `painted` (cells it wrote in place), `spawned` (entities the frame's whole spawn made, else 0) and `visible`.
- **Owned:** `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.moved constant` and `bench.painted constant`.


## `generate`

Owns a generated run's churn (redo 7.12, P7-16): `World::generate_rooms` runs a generator registered in code over a template room, each room it adds compiled and registered with its generation, then spawned at its origin with its objects named; the frame after, every room's instance and objects despawn and `World::remove_room` takes each room out with its map and its area before the next seed's run. Warm-up 60 frames. Module: `generate.rs`.

- **Rooms.** The template is built in code (`World::insert_room`): a 24 × 14 hall of 16 px cells, a floor two rows deep and a wall at its left, in an art layer and a collision layer, holding one circle from a prefab registered in code, a dynamic body the step never moves, since the physics plugin builds into a schedule the app never runs, as `rooms`'s does. The generator adds `rooms` copies side by side, SF22's chain, each with `objects` circles at cells the generation's seeded stream picks. Each frame despawns the last run, removes its rooms, generates the next seed's and spawns them, so a frame pays a run's whole churn; runs alternate the prefixes `run_a` and `run_b`, so a removal that left a run's rooms or areas behind would show. The art layer draws through the engine's tilemap extract and the circles through the lean view, the camera fitting the chain.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `rooms` | 8 | 1–64 | | Rooms a generation adds side by side |
| `objects` | 24 | 1–1,000 | yes | Circles each room holds |

- **Presets:** `min` (2 rooms of 4 circles) and `default`.
- **Counters:** `bench:` `rooms` (rooms the frame generated and spawned), `spawned` (entities their spawns made), `removed` (rooms it removed) and `visible`.
- **Owned:** `stage.update` p50/p95.
- **Guards:** `bench.rooms`, `bench.spawned` and `bench.removed` constant over the window.
## `friction` and `slopes`

`friction` owns `physics_step`'s friction and rolling rows; `slopes` its slope tiles' contacts (phase 7's piles). One benchmark, `piles`, whose `mode` knob names its row as `physics`' names `physics-sparse`. Warm-up 120 frames. Module: `piles.rs`.

- **Friction.** A bin of 16 px tiles, walls down both sides and a floor, their physics material built in code: boxes and circles of 3, 4 and 5 px, every other one a circle that rolls, under the material's `friction` and `rolling` and their own, fall into it from its upper three fifths and are stirred by kinematic paddles of 16 × 80 px, one to each 24 cells of floor, sweeping it at `paddle_speed`. Each turns back two cells short of its section's ends, so none pins a body against a wall: a kinematic push has no bound, and a body crushed into a corner cell leaves through the map's edge.
- **Slopes.** The same bodies and tiles in a field: below a spawn band a quarter of its height, rows of slope-cell diamonds four rows apart, staggered, a 45° one (`45 br` and `45 bl` over `45 tr` and `45 tl`) and a 2:1 one (`2:1 low br`, `high br`, `high bl` and `low bl` over the four ceilings) by turns, two clear cells at each wall: every slope kind. The bodies start spread over the field's empty cells, so the stream is in flight from the first frame; each whose collision event names a floor cell returns to the band's upper half at rest.
- **Sleep** is off by default, so every body stays in the solve: one paddle per 24 cells still left a straggler asleep in its wake for a second at a time.
- **Reference machine**, 2026-10-31, one run each: `friction` `physics_step` p50 7.21 ms, p95 8.05 ms, `update` p95 8.10 ms; `slopes` 2.33, 2.44 and 2.50 ms.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `mode` | `friction` | `friction`, `slopes` | | Names the row |
| `width`, `height` | 96, 40 | 16–512, 16–256 | | Cells of 16 px |
| `bodies` | 3,000 | 0–50,000 | yes | |
| `friction`, `rolling` | 0.5, 0.02 | 0–2, 0–0.5 | | The bodies' and the tiles' alike |
| `paddle_speed` | 240 | 0–2,000 | | `friction` only; px/s |
| `sleep` | `off` | `off`, `on` | | `on` lets resting bodies sleep |

- **Presets:** `default` and `friction` (the defaults), `friction-min` (24 × 24 cells, 400 bodies), `slopes-min` (32 × 32 cells, 300 bodies, friction 0.3) and `slopes` (96 × 48 cells, 2,000 bodies, friction 0.3).
- **Counters:** `bench:` `bodies`, `awake`, `sleeping`, `escaped` (bodies past the walls' or the floor's cells), `spinning` (circles turning faster than 0.5 rad/s), `recycled` (returns to the band over the last 60 frames), `inside` (bodies whose centre is inside a slope cell's polygon) and `visible`.
- **Owned:** `physics_step` p50/p95 and `update` p95, each row.
- **Guards:** `friction`: `bench.sleeping <= 0` and `bench.escaped <= 0`. `slopes`: `bench.recycled >= 60`, at least one a frame over each second, and `bench.inside <= 0`.
- **Reference machine**, 2026-11-24, after the CPU threads pass (the same close sitting, `perf-runs/20261124T233225Z-sitting/`): `friction` `physics_step` p50 4.55 → 3.98 and 4.55 → 3.97 ms, p95 5.10 → 4.47 and 5.09 → 4.47; `slopes` p50 1.63 → 1.47 in both, p95 1.75 → 1.58 and 1.76 → 1.59. At one worker both read `unchanged` (`perf-runs/20261125T000810Z-sitting/`).

## `blast`

Owns `physics_step` over a dense pile's sleep, wake and blasts, with no game system beside it (the CPU stress pass): example 01's full pit as a bench, so a physics change reads apart from 01's own systems. Warm-up 480 frames. Module: `blast.rs`.

- **Pile.** `bodies` circles of `radius` start at rest on a hexagonal lattice in a closed bin of 16 px tiles, `width` cells across with a floor, two walls and a ceiling, under 01's gravity, restitution and broadphase cell. They settle and sleep, one island, inside the warm-up: by frame 400 at `default`.
- **Blasts.** From window frame 20 a blast lands every `period` frames: `apply_radial_impulse` of `impulse` over `reach` px, centred on the highest body within a body's width of a seeded column, as a projectile meeting the pile there would land it. The first wakes the island whole, and at `period` 20 the pile never sleeps again, so a window holds 20 frames asleep, the wake, and 14 blasts on an awake pile.
- **Reference machine**, 2026-11-11, after the CPU stress pass (its close sitting's ten runs, `perf-runs/20261111T115945Z-sitting/`): `physics_step` 0.65 ms asleep, 20.8 ms in the wake's frame and 36.6 ms six frames on, about 17.8 ms before the next blast; p50 19.8 to 20.0 ms, p95 31.3 to 31.6 ms, p99 35.5 to 35.8 ms. Before the pass, 2026-11-10: 0.68, 25.2, 48.8 and about 24.3 ms; p50 26.9 to 27.3 ms, p95 40.8 to 41.2 ms, p99 46.3 to 46.7 ms. The step sends about 50,000 collision events a frame while the pile is awake, one a penetrating pair (`D-270`; about 200,000 before it, one a pair a substep).
- **Reference machine**, 2026-11-23, after the engine performance pass (the same close sitting, `perf-runs/20261123T170209Z-sitting/`): `physics_step` p50 20.14 → 14.13 and 20.00 → 14.20 ms, p95 31.73 → 22.10 and 31.51 → 22.03; `total` p99 36.38 → 25.79 and 36.23 → 25.52.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `width`, `height` | 98, 144 | 18–512, 24–512 | | Cells of 16 px, the walls', the ceiling's and the floor's included; 96 cells inside is 01's pit |
| `bodies` | 12,000 | 100–50,000 | yes | 12,000 is 01's full pit |
| `radius` | 7.5 | 2–16 px | | 01's small ball |
| `period` | 20 | 1–600 | | Frames between blasts |
| `reach`, `impulse` | 288, 2,500 | 16–1,024 px, 0–10,000 | | A blast's radius and its impulse at the centre, falling linearly to none at the reach; 01's fire missile |
| `gravity`, `restitution`, `cell` | 3,600, 0.85, 64 | | | 01's gravity, its small ball's restitution and its broadphase cell |

- **Presets:** `min` (34 × 48 cells, 600 bodies, reach 96, impulse 1,200) and `default`.
- **Counters:** `bench:` `bodies`, `awake`, `sleeping`, `escaped` (bodies outside the bin), `blasts` (1 on a blast's frame), `pushed` (bodies its impulse reached), `events` (the step's collision events) and `visible`.
- **Owned:** `physics_step` p50/p95/p99 and `update` p95.
- **Guards:** `bench.bodies constant` and `bench.escaped <= 0`.
- **Reference machine**, 2026-11-24, after the CPU threads pass (the same close sitting, `perf-runs/20261124T233225Z-sitting/`): `physics_step` p50 14.12 → 12.21 and 14.14 → 12.21 ms, p95 21.96 → 18.44 and 21.94 → 18.40, p99 25.23 → 21.01 and 25.07 → 20.99; `update` p95 22.03 → 18.51 and 22.01 → 18.49. By the pass's batches, each step against the last on kept binaries: the pair loop consuming the narrow phase as it runs −1.61 ms p50, a repair's walks and removal on the pool −0.39 p50 and −1.54 p95. At one worker every owned metric `unchanged` (`perf-runs/20261125T000810Z-sitting/`). A profile-guided build read `physics_step` 1.5 % slower (the levers' PGO line).

## `story`

Owns the story systems over a field of NPCs (8.1's first plan): `interact` (each walker's focus among the interactables in reach, and its presses), `interact_prompt` (a world label over each focus), `say_tick` (the live barks) and `quest_tick` (each holder's active stages, their objectives and their rewards). Warm-up 60 frames. Module: `story.rs`.

- **Field.** `npcs` interactables on a square grid 48 px apart, each offered while `{ "all": [{ "not": { "flag": "hushed" } }, { "counter": { "name": "visits", "max": 1000000 } }] }` holds, its `interacted` cue barking "Evening." with `say`, adding a `visits` and adding to the game's `talks`. `walkers` interactors walk seeded closed paths, a sine on each axis, over the grid's full rows, so each always has an interactable within its 48 px reach and its focus moves every few frames; each presses its `interact` slot every `period` frames, staggered, the bench writing its `Intent` in `Phase::Intent` before `interact`. `holders` entities hold `quests` quests of sixteen stages each, stage `i` of quest `q` complete once `talks` reaches `quests × i + q + 1` and paying its holder one `earned`, the holders starting at stages 0 to 3 in turn; a default run's 360 frames reach about 96 talks, under the 128 that would finish every quest. The kit's counters, cues, interact, say and quests plugins run in the app's schedule with their phases (no `KitPlugins::set()`); the lean view draws the walkers and the interactables, and the prompts and barks draw as world labels.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `walkers` | 8 | 1–64 | yes | Interactors on seeded closed paths through the field |
| `npcs` | 400 | 1–20,000 | yes | Interactables on a square grid 48 px apart, each with a `when` |
| `holders` | 64 | 1–4,096 | yes | Entities holding `quests` quests each |
| `quests` | 8 | 1–32 | | Quests a holder holds, sixteen stages each |
| `period` | 30 | 1–600 | | Frames between a walker's presses |

- **Presets:** `min` (2 walkers, 40 interactables, 8 holders of 4 quests) and `default`.
- **Counters:** `bench:` `walkers`, `focused` (the walkers with a focus), `npcs`, `holders`, `barks` (the live ones), `talks` (the game's) and `stages` (completed so far: every holder's `earned`), read from the frame's final state.
- **Owned:** `system.interact`, `system.interact_prompt`, `system.say_tick`, `system.quest_tick` and `stage.update` p50/p95.
- **Guards:** `bench.focused constant` (every walker focused), `bench.barks <= 64` (the barks' cap) and `bench.stages >= 300`, its first valid reading, 384, rounded down to a hundred.

## `items`

Owns the items over swapping holders and a field of ground items (8.1's second plan): `pickup_tick` (each collector's sweep over the ground items, each taken whole into its bag), `ground_item_labels` (a world label over each ground item in its rarity's style), `effect_tick` and `stats_apply` (the equipment statuses each swap ends and applies, and the stats their lines move). Warm-up 60 frames. Module: `items.rs`.

- **Workload.** `holders` inventories of 24 cells and four worn slots (`hood`, `charm`, `ring`, `belt`), each wearing one of its slot kind's two bases with its spare in the bag; every `period` frames each holder, staggered, swaps its next slot's worn item for its spare through `move_item` in the bench's own system in `Phase::Intent`, one equipment status ended and one applied, their `warmth` and `luck` lines moving between them. `ground` labelled flasks lie on a square grid 24 px apart; `collectors` walk seeded closed paths over it, a sine on each axis, each with a bag of four cells, the pickup's tag and a hurtbox, and every unit a bag took is dropped back a unit at a time by `drop_item` at the next frame's start, in `PreUpdate` before the fixed steps, so the ground and the bags keep every unit and each frame labels as many ground items however many steps it runs (a collected flask lies, labelled, until the frame's command flush). The kit's tags, stats, counters, cues, effects, abilities, hit, pickup and items plugins run in the app's schedule with their phases (no `KitPlugins::set()`); the lean view draws the collectors and the grid's flasks, and the labels draw as world labels.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `holders` | 64 | 1–4,096 | yes | Inventories of 24 cells and 4 worn slots, each slot's spare in the bag |
| `ground` | 400 | 1–20,000 | yes | Labelled ground items on a square grid 24 px apart |
| `collectors` | 8 | 1–64 | yes | Collectors on seeded closed paths over the ground |
| `period` | 10 | 1–600 | | Frames between a holder's swaps |

- **Presets:** `min` (2 holders, 20 ground items, 1 collector) and `default`.
- **Counters:** `bench:` `holders`, `worn` (the items worn), `swaps` (so far), `ground` (the ground items), `labels` (pushed by the frame), `collectors`, `held` (the units the bags hold) and `taken` (the units dropped back so far), read from the frame's final state.
- **Owned:** `system.pickup_tick`, `system.ground_item_labels`, `system.ground_item_tick`, `system.effect_tick`, `system.stats_apply` and `stage.update` p50/p95.
- **Guards:** `bench.worn constant` (every slot worn), `bench.swaps >= 300` and `bench.taken >= 80`, their first valid readings, 384 and 81, rounded down, and `bench.labels == bench.ground` (every ground item labelled; one taken in the frame draws none, `b6d2918e`).

## `areas`

Owns room changes behind the areas driver (8.1's third plan): `areas_travel` unloading the room a traveller leaves into kept records, its residents taken out whole as rows, spawning the other in slices and entering it, its residents put back. Warm-up 60 frames. Module: `areas.rs`.

- **Rooms.** Two built in code (`World::insert_room`), `east` and `west`, each `objects` objects 24 px apart on a grid of forty columns, a static body from a prefab registered in code, drawn by the lean view through the driver's bundle; each with a `door` and a `square`. `residents` residents of a code-built `residents` entry keep two day schedules, half in each room by day, so each room's load promotes half of them and its unload demotes them. A calendar at ratio 1 from 10:00 keeps every block for the run. The physics plugin builds into a schedule the app never runs, as `rooms`'s does.
- **Travel.** The first frame enters `east` with `tungsten::areas::start`, once the clock has started, and spawns the traveller, global and unsaved; `period` frames after each change completes, it travels to the other room's door with fades of 0. A change slices by `slice_ms` wall-clock milliseconds, or by `slice_objects` objects when set, which the guard sets so its frames are the same on every machine.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `objects` | 1,000 | 1–20,000 | yes | Objects in each room, a static body each |
| `residents` | 12 | 0–64 | | Residents on schedules across the two rooms |
| `period` | 30 | 1–600 | | Frames from a change's end to the next travel |
| `slice_ms` | 4.0 | 0.1–100 | | Wall-clock ms of whole objects a change's frame spawns |
| `slice_objects` | 0 | 0–100,000 | | Objects a change's frame spawns; 0 slices by `slice_ms` |

- **Presets:** `min` (100 objects a room, sliced 25 objects a frame) and `default`.
- **Counters:** `bench:` `since_change` (frames since the last change completed), `residents` (live plus rows), `changes` (completed so far) and `changing`, read from the frame's final state.
- **Owned:** `system.areas_travel` p50, p95 and p99, `system.residents_tick` p50 and p95 and `stage.update` p99: a change's unload, slice and entry frames are about a tenth of the window, so its worst frames sit in the p99, and `update`, the `frame:` line's field for every schedule stage, holds the driver's `PreUpdate`; its first capture is functional only (`D-226`).
- **Guards:** `bench.since_change <= 120` (well past a change's own frames on a slow machine, so it fails only once travel stops completing) and `bench.residents constant`.

## `cutscene`

Owns a cutscene on the game clock (8.1's third plan): `cutscene_tick` applying its steps and writing its pan, fades and changes, and `cutscene_move` writing its moves' points. Warm-up 60 frames. Module: `cutscene.rs`.

- **Loop.** `actors` puppets on a grid 64 px apart, each tagged by its index. The cutscene `loop` pans its scripted rig across them, moves every actor out on an eased move of `move` seconds, fades the screen half way, runs a two-line talk the bench advances every `advance` frames, waits for every move, moves them back, fades in and pans home; the bench plays it again in the frame it ends, after the tick, so one always runs. The kit's dialogue and cutscene plugins run in the app's schedule with their phases (no `KitPlugins::set()`); the lean view draws the actors.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `actors` | 64 | 1–120 | yes | Puppets the cutscene moves, out and back; a loop holds `2 × actors + 7` steps |
| `move` | 1.0 | 0.1–10 | | Game seconds a move takes |
| `advance` | 20 | 1–600 | | Frames between the bench's advances of the talk |

- **Presets:** `min` (8 actors, 0.25 s moves, an advance every 10 frames) and `default`.
- **Counters:** `bench:` `actors`, `steps` (the running cutscene's steps), `loops` (played so far) and `talking`.
- **Owned:** `system.cutscene_tick` p50/p95, `system.cutscene_move` p50/p95 and `stage.update` p95, the fixed steps' frame among every stage's; its first capture is functional only (`D-226`).
- **Guards:** `bench.steps constant` (a loop runs every frame).

## `navigation`

Owns grid navigation (8.2's first plan): `navigate` bringing the grids up to date by their maps' journals, serving the search queue, building and sampling the flow fields and moving every navigator. Warm-up 60 frames. Module: `navigation.rs`.

- **Room.** One map built in code at startup, 64 × 40 cells of 32 px: 2 × 2 cover blocks on a lattice and a line of 120 cells across its middle, rows 16 to 23 of columns 25 to 39, open at the start. At frame 30 a blast breaks the line into rubble, walls across every path, and every `period` frames after it is set back or broken again, in the collision layer and the drawn one. A path searches again only when a changed cell lies across it (the navigator's repath rule), so every navigator, each after a goal past the line, searches again at frame 30, a later break catches the paths searched across the open line, and each change rebuilds the movers' field; the room is never divided, the way round the line's ends staying open.
- **Walkers.** `navigators` bodiless path navigators at 192 px a second start on seeded cells above the line, within its columns, and walk a loop of three goals, the first below the line and the others above either end of it, the bench sending each that arrives after the next in `Phase::Intent` after `navigate`; by frame 300 of a `default` run each has finished a leg. `movers` bodiless flowing movers at 48 px a second start there too, after the loop's first goal on one shared field. The kit's top-down mover and navigator plugins run in the app's schedule with their phases (no `KitPlugins::set()`); the walls draw through the engine's tilemap extract, the walkers through the lean view.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `navigators` | 24 | 1–256 | yes | Bodiless path navigators walking a loop of three goals |
| `movers` | 2,000 | 0–20,000 | yes | Bodiless flowing movers after the loop's first goal, on one field |
| `period` | 120 | 1–600 | | Frames between the line's changes after its break at frame 30 |

- **Presets:** `min` (4 navigators, 200 movers, a change every 40 frames) and `default`.
- **Counters:** `bench:` `navigators`, `movers`, `queued` (the search queue), `fields` (kept), `searches` (cumulative), `repaths` (searches since the line first broke, cumulative), `laps` (goals the loop gave), `arrived` (movers), `broken` and `changes`, read from the frame's final state.
- **Owned:** `system.navigate` p50, p95 and p99 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.navigators constant`, `bench.movers constant`, `bench.queued <= 24` (every navigator queued at most once), `bench.fields <= 8` (the fields kept) and `bench.repaths >= 24` (every navigator having searched again after frame 30's break).

## `perception`

Owns perception (8.2's first plan): `perceive` aging the memories, hearing the step's noises, and each due look's sight rays, smoke test and dark test and its telling. Warm-up 60 frames. Module: `perception.rs`.

- **Room.** One map built in code at startup, 64 × 40 cells of 16 px: 2 × 2 pillars on a lattice in a collision layer the sight rays meet, and a carpet 50 cells wide whose tile's material is `carpet`, `smoke` cells in all. Pots on a lattice over the carpet emit `smoke` within 60 px every 0.25 s, which settles on a `carpet` cell as the status `smoke` (4 s, granting `tile.smoke`), so every carpet cell stays smoky, built from inline data as `spread` builds its chemistry. `lights` point lights of 120 px stand on a lattice over an ambient of 0.08, under the sight's dark threshold.
- **Senses.** `perceivers` bodiless perceivers on a lattice, every point of the room within 120 px of one at `default`, each looking every 0.2 s, staggered, at the players within 320 px, past pillars, smoke (`tile.smoke`) and the dark (below 0.2, seen within 48 px), hearing the players' noises and telling what they sense to the others within 200 px. `walkers` players on seeded closed paths over the room each make `noises` noises a second, 320 px in reach, staggered, the bench moving them in `Phase::Tick` before `perceive`. The kit's tags, health, effects, chemistry and perception plugins and the physics, whose index the rays read, run in the app's schedule with their phases (no `KitPlugins::set()`); the carpet and pillars draw through the engine's tilemap extract, the rest through the lean view.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `perceivers` | 24 | 1–256 | yes | Perceivers on a lattice, each looking every 0.2 s, hearing and sharing |
| `walkers` | 4 | 1–64 | yes | Players on seeded closed paths, each making noises |
| `noises` | 10 | 1–60 | | Noises a second each walker makes |
| `smoke` | 1,500 | 50–1,500 | | Carpet cells the pots keep smoky, 50 a row |
| `lights` | 28 | 0–256 | yes | Point lights over a dim ambient, on a lattice |

- **Presets:** `min` (6 perceivers, 2 walkers, 100 smoky cells, 4 lights) and `default`.
- **Counters:** `bench:` `perceivers`, `looks` (this frame), `noises` (made), `heard` (each noise by each perceiver that heard it), `dropped` (noises past the queue's bound), cumulative but `looks`, and `seeing` and `told` (the perceivers holding a sighting younger than a look's interval and a telling), read from the frame's final state.
- **Owned:** `system.perceive` p50, p95 and p99 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.perceivers constant`, `bench.looks <= 4` (two looks a step at `default`, two steps a frame at most), `bench.heard >= 40` (a second's noises by the window, each heard) and `bench.dropped <= 0`.

## `minds`

Owns the minds (8.2's second plan): `think` gathering each due mind's adverts within its search and scoring them, at most 32 choices a step, and `behave` running each behaviour's steps; the simulation's live choices on bodiless movers (`sim.live_5000`'s). Warm-up 60 frames. Module: `minds.rs`.

- **Field.** One map built in code at startup, 100 × 100 cells of 32 px, every cell free, so the minds' navigators search paths on its grid. `objects` smart objects on seeded cells, meals, beds, benches and wells in turn: a meal's `eat` (4 places, food) and `chat` (2, social), a bed's `sleep` (1, rest), a bench's `rest` (2, rest) and `chat` (2, social), a well's `drink` (6, food and social); 450 adverts at `default`.
- **Minds.** `minds` bodiless top-down movers at 96 px a second on seeded cells, each with a path navigator and the mind `bench_villager`: `benefit` (each advert's needs by their urgency, `food`, `rest` and `social` declared with urgency `[[0, 1], [1, 0]]`) and `distance` (`[[0, 1], [4600, 0]]`), within its search, 4,600 px, the field's diagonal, so a choice scans every advert (Q13's scan). Each advert's behaviour walks to its spot and waits 2 to 5 s. Every 60 frames the bench lowers each mind's needs by seeded draws, a need past 0 met again. The minds' data is staged at startup from files in the OS's temp folder, through each kind's load check.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `minds` | 600 | 1–5,000 | yes | Bodiless minds on path navigators, each choosing among the adverts near it |
| `objects` | 300 | 4–2,000 | yes | Smart objects: meals, beds, benches and wells in turn, 1.5 adverts each |

- **Presets:** `min` (60 minds, 30 objects) and `default`.
- **Counters:** `bench:` `minds`, `adverts`, `choices` (this frame), `over` (places held past their advert's capacity) and `started` (behaviours, cumulative), read from the frame's final state.
- **Owned:** `system.think` p50, p95 and p99, `system.behave` p50 and p95, `system.smart_objects` p50 and p95 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.minds constant`, `bench.adverts constant`, `bench.choices <= 64` (32 a step, two steps a frame at most), `bench.over <= 0` and `bench.started >= 600` (every mind started a behaviour before the window).
- **Reference machine**, 2026-12-10, after the kit perf pass (its close sitting against `34bbdcaf`, `perf-runs/20261210T155535Z-sitting/`, both pairs, digests equal; `D-342`): `think` p95 5.33 → 3.22 and 5.33 → 3.21 ms, `behave` p50 0.14 → 0.11 and 0.15 → 0.11, `stage.update` p50 0.48 → 0.33 and 0.48 → 0.33, by KP2's reservation index, which its own sitting read so.

## `squads`

Owns squads in cover (8.2's second plan): `think` gathering each due trooper's cover points from its navigator's grid and scoring them with its threat, `squads` telling each board's freshest hostile sighting to its members, and `behave` checking each held cover place; Static Front's `sf.squads_awake` and the cover `sf.blast_chain` breaks. Warm-up 60 frames. Module: `squads.rs`.

- **Room.** One map built in code at startup, 64 × 40 cells of 32 px, 2 × 2 cover blocks on an 8-cell lattice in the collision layer and the drawn one. At frame 30, and every `period` frames after, the bench sets the last broken block back and breaks the block beside the first held cover place in entity order, so its trooper loses its cover and chooses again.
- **Troopers.** `units` kinematic troopers at 160 px a second on seeded free cells, dealt into `squads` squads in turn, morale off, so the room keeps its numbers: each with a perception (sight 320 px, every 0.2 s, staggered), a path navigator and the mind `bench_trooper`, whose cover points within 256 px are adverts of one place, scored by `cover`, `threat`, `range` and `distance`. A breacher, a kinematic body tagged `team.player`, walks a loop round the room's middle at 96 px a second. The mind's data is staged at startup from files in the OS's temp folder.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `units` | 24 | 1–512 | yes | Troopers, each perceiving, navigating and choosing cover |
| `squads` | 6 | 1–128 | | Squads the troopers are dealt into in turn |
| `period` | 120 | 1–600 | | Frames between the blasts after the first at frame 30 |

- **Presets:** `min` (8 troopers in 2 squads) and `default`.
- **Counters:** `bench:` `units`, `squads` (the boards), `choices` (this frame) and `lost` (cover places lost, cumulative), read from the frame's final state.
- **Owned:** `system.think` p50, p95 and p99, `system.squads` p50 and p95, `system.behave` p50 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.units constant`, `bench.squads constant`, `bench.choices <= 64` and `bench.lost >= 1` (frame 30's blast took a held place).

## `bullets`

Owns the projectiles at a bullet field's density (8.2's third plan, SF23's): `ability_tick` firing each emitter's ring on its interval and `projectile_tick` sweeping every shard against the targets' hurtboxes. Warm-up 120 frames, by which the field is full: the first rings fly at 0.25 s and six runs are alive from 1.75 s. Module: `bullets.rs`.

- **Field.** 1,920 × 1,080 px, built in code, the camera showing it whole. 128 targets on a 16 × 8 lattice, each moved from its cell's centre by a seeded draw of up to 24 px on each axis: bodiless, each with a hurtbox (circle 8) and 1,000,000 health, so none dies.
- **Emitters.** `emitters` emitters spawned at the centre and orbiting it 240 px out at half a radian a second, evenly round it, each owning the ability `bench_ring`: an `interval` trigger of 0.25 s and a volley of `count` shards ringing it, fixed at 0° and turned 7° a run, each at 240 px a second with a range of 360 px, linear motion and a hitbox (circle 3, damage 1, on `bench.target`). A shard ends at its first hit or its range, which it reaches on its 90th step or, under the f32 drift of its steps' lengths, its 91st, so at most seven runs fly at once (a field without hits holds up to 1,943). Core's physics plugin snapshots each step's `PrevPosition`, which a shard's sweep starts from.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `emitters` | 12 | 1–512 | yes | Emitters orbiting the field's centre, each ringing a volley every 0.25 s |
| `count` | 24 | 1–256 | | Shards a volley rings |

- **Presets:** `min` (4 emitters of 12 shards) and `default`.
- **Counters:** `bench:` `emitters`, `targets`, `rounds` (shards alive) and `struck` (the frame's hits), read from the frame's final state.
- **Owned:** `system.projectile_tick` p50, p95 and p99, `system.ability_tick` p50 and p95 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.emitters constant`, `bench.targets constant`, `bench.rounds >= 1008` (half the bound, so an empty field fails) and `bench.rounds <= 2016` (`emitters` × `count` × the seven runs alive at once).
- **Reference machine**, 2026-12-10, after the kit perf pass (its close sitting against `34bbdcaf`, `perf-runs/20261210T155535Z-sitting/`, both pairs, digests equal; `D-342`): `projectile_tick` p50 0.31 → 0.27 and 0.31 → 0.27 ms, p95 0.34 → 0.30 and 0.34 → 0.31; `stage.update` p50 0.39 → 0.34 and 0.38 → 0.35 (KP9: a round's reads once).

## `volleys`

Owns a skill's rounds forking and chaining through a pack (8.2's third plan, AR9's): `ability_tick` casting each caster's skill on its interval, `projectile_tick` striking, forking and chaining each family's rounds, and `damage_resolve` resolving their sheet's damage. Warm-up 120 frames, by which every caster's volleys land. Module: `volleys.rs`.

- **Field.** 1,920 × 1,080 px, built in code, the camera showing it whole. `targets` targets on a lattice 36 px apart, four columns to three rows (20 × 15 at `default`), its first column at x = 1,080 and its rows centred: bodiless, each with a hurtbox (circle 10) and 1,000,000 health, so none dies.
- **Casters.** `casters` casters down the lattice's west side in cycles of up to eight, the nearest 300 px from it and each next one of a cycle further by an equal share of the 158.4 px a bolt flies in an interval, so a cycle's volleys land through the interval. Each owns an inline skill: an `interval` trigger of 0.33 s at the nearest target within 640 px, its sheet's damage 4–6 `physical`, and a volley of 5 bolts across 40° at 480 px a second (a range of 600 px, linear motion, a hitbox of circle 4 on `bench.target`), each forking once at its first strike and its two children chaining three times within 240 px; a run's rounds are a family that strikes a target once. The kit's random stream is seeded from `seed`.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `casters` | 8 | 1–512 | yes | Casters west of the lattice, each casting a forking, chaining volley every 0.33 s |
| `targets` | 300 | 1–100,000 | yes | Targets on a lattice 36 px apart, four columns to three rows |

- **Presets:** `min` (2 casters, 60 targets) and `default`.
- **Counters:** `bench:` `casters`, `targets`, `rounds` (alive) and `struck` (the frame's hits), read from the frame's final state.
- **Owned:** `system.projectile_tick` p50, p95 and p99, `system.ability_tick` p50 and p95, `system.damage_resolve` p50 and p95 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.casters constant`, `bench.targets constant`, `bench.rounds <= 4608` (`casters` × the family bound of 64 × the nine families a caster has in flight: a family lives at most two flights of 1.25 s, its first bolts' and then their children's, since a chain renews no range, and a cast starts one each 0.33 s, so ⌈2.5 / 0.33⌉ + 1) and `bench.struck >= 1`.

## `surround`

Owns a pack surrounding one target (8.14's first plan, A25): `steer` mapping each attacker's context, its `surround` keeping, taking or waiting for a slot about the target, `neighbours` building the index its separation reads, and `top_down_mover` moving the pack. Warm-up 120 frames. Module: `surround.rs`.

- **Field.** One map built in code at startup, 80 × 45 cells of 24 px, the viewport exactly, a wall round its border in the collision layer and the drawn one, the camera showing it whole. A bodiless target, tagged `bench.target`, orbits the field's centre at 160 px and 0.4 rad a second, its `surround` rings of 8 slots at 40 px, 16 at 80 px and 24 at 120 px: 48 slots.
- **Attackers.** `attackers` kinematic circles (radius 6) at 90 px a second on seeded points inside the wall, clear of the target's outer ring at its start, each with the pattern `bench_pack`: `surround` of the nearest target, waiting 200 px off with no free slot, `separation` at 14 px and `walls`. No `AiDetail`: every attacker is near, the ARPG's in-view case. The pattern's data is staged at startup from a file in the OS's temp folder.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `attackers` | 120 | 1–1,000 | yes | Attackers on seeded points, each taking a slot about the target or waiting |

- **Presets:** `min` (24 attackers) and `default`.
- **Counters:** `bench:` `attackers`, `slotted` (the slots held) and `steered` (this frame's steers that moved an attacker), read from the frame's final state.
- **Owned:** `system.steer` p50, p95 and p99, `system.neighbours` p50 and p95, `system.top_down_mover` p50 and p95 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.attackers constant` and `bench.slotted >= 48` (120 attackers take the 48 slots at their first steer).

## `crowd`

Owns two crowds crossing through one gate (8.14's first plan): `steer` mapping each agent's context, `neighbours` building the index its separation, queue and passing side read, `influence` refreshing the layer its danger reads, and `navigate` sampling the two flow fields. Warm-up 120 frames. Module: `crowd.rs`.

- **Field.** One map built in code at startup, 240 × 135 cells of 16 px (3,840 × 2,160 px), walled round its border and down its middle two cells thick, in the collision layer and the drawn one, with a gate of `gate` cells at its middle rows (from row (135 − `gate`) / 2). The camera is centred on the gate and `AiDetail` inserted, so agents more than 224 px outside the view are far.
- **Agents.** `agents` kinematic circles (radius 5) at 60 px a second, tagged `bench.agent`, half each side: each side's first eight in a column at the gate's mouth, the rest on seeded points over its half. Each follows a flow navigator toward a point a quarter of the field in from the far end and steers by the pattern `bench_crowd`: `path`, `separation` at 12 px, `walls`, `queue`, `pass` and `influence` on the layer `crowding` (from every agent, 48 px) at weight 0.5, at tolerance 0.25. At the contributor's full weight the layer, which counts each agent's own disc, fills at the gate's mouth and the columns stand there. A bench system, once a step after the motion, counts an agent crossed once its disc clears the wall's far face, so one wavering in the gate counts nothing, and turns an agent back 320 px past the middle, so the gate carries traffic both ways. The layer's and the pattern's data are staged at startup from files in the OS's temp folder.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `agents` | 400 | 2–5,000 | yes | Agents, half each side of the wall, each crossing to the far side and back |
| `gate` | 6 | 0–20 | | The gate's cells in the wall; 0 shuts it |

- **Presets:** `min` (60 agents, a gate of 4) and `default`.
- **Counters:** `bench:` `agents`, `far` (the index's far members at its last build), `crossed` (the crossings so far), `stalled` (the steps since the last crossing, or since the start) and `steered` (this frame's steers that moved an agent), read from the frame's final state.
- **Owned:** `system.steer` p50, p95 and p99, `system.neighbours` p50 and p95, `system.influence` p50 and p95, `system.navigate` p50, `system.ai_queue` p50 and p95 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.agents constant`, `bench.stalled <= 120` (a crossing at least every 2 s at the pinned 60 Hz, so a gate that jams before the measured run's last 2 s fails; `the_crowd_row_stalls_with_its_gate_shut` reads it past 120 with the gate shut) and `bench.far >= 1`.

## `encounters`

Owns villagers meeting and a watch seeing thefts in one square (8.14's second plan): `relations` keeping the factions' table and the opinions, `perceive` the looks and each act's witnesses, `think` the minds' choices and the partner searches they read, and `neighbours` building the index those searches walk. Warm-up 120 frames. Module: `encounters.rs`.

- **Field.** One map built in code at startup, a square of 32 px cells, two a character a side and 16 at the least (46 × 46 at `default`, 16 × 16 at `min`), walled round its border in a collision layer, not drawn. The camera is on the square's centre and `AiDetail` inserted.
- **Characters.** `villagers` bodiless villagers of the faction `villagers` (tagged `bench.villager`) at 48 px a second and `guards` guards of the faction `watch` (`bench.guard`) at 64, on seeded cells inside the border, and a well for every 20 villagers (3 at the least) offering a `stroll` of 32 places. A villager sees the villagers within 160 px all round, shares what it sees with its friends within 120 px and offers a `chat` meeting and a `confront`; its mind, searching 480 px, chooses another's `chat` by distance (1 at 0 px to 0 at 320) or a well's `stroll` (0.4 to 0.2 over 1,600 px), and walks a stroll by the pattern `bench_wander` before it waits by `bench_amble`. A guard sees the villagers within 240 px and its mind chooses a thief's `confront` by `witnessed`. Every `thefts` frames a seeded villager makes a `theft` act (opinion −20, kept 30 s) on its nearest other villager. The data is staged at startup from files in the OS's temp folder.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `villagers` | 500 | 2–5,000 | yes | Villagers, each meeting another to chat or strolling to a well |
| `guards` | 20 | 0–500 | yes | Guards of the watch, each confronting a thief it saw |
| `thefts` | 60 | 0–240 | | Frames between thefts, each a seeded villager's on its nearest neighbour; 0 for none |

- **Presets:** `min` (60 villagers, 4 guards) and `default`.
- **Counters:** `bench:` `villagers`, `meetings` (the meetings started so far, each a villager's hosting begun), `quiet` (the steps since the last start, or since the start), `witnessed` (the thefts a character other than the victim keeps a record of, read once the acts' pass has run) and `unseen` (the steps since the last), read from the frame's final state.
- **Owned:** `system.relations` p50 and p95, `system.perceive` p50 and p95, `system.think` p50, p95 and p99, `system.neighbours` p50 and `stage.update` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.villagers constant`, `bench.quiet <= 120` (a meeting started at least every 2 s at the pinned 60 Hz) and `bench.unseen <= 240` (a theft witnessed at least every 4 s, four thefts at the default 60 frames; `the_encounters_row_goes_unseen_without_thefts` reads it past 240 with `thefts=0`).
- **Reference machine**, 2026-12-10, after the kit perf pass (its close sitting against `34bbdcaf`, `perf-runs/20261210T155535Z-sitting/`, both pairs, digests equal; `D-342`): `think` p50 0.23 → 0.18 and 0.23 → 0.18 ms, p95 0.77 → 0.59 and 0.78 → 0.59, `stage.update` p50 0.97 → 0.92 and 0.98 → 0.92, by KP2's reservation index, which its own sitting read so.

## `sim`, `sim-fast`, `sim-front`, `sim-sweep`, `sim-skip`, `sim-catchup`, `sim-save` and `sim-work`

Own the design's §12 living area (8.9's second part, its §14 rows): `sim_pass` running the holders' events, the minds' choices, `tiers` trading near characters' bodies, and three operations, `sim_skip` (an 8-hour skip from 22:00), `sim_catchup` (an area's load 72 world hours after its unload) and `sim_save` (a save); `sim-work` (8.11) adds the town's jobs, `hauling` and `construction`. Warm-up 120 frames, 3 for the three operation rows, which measure 30, `sim-skip` 5: a skip frame takes about 20.6 s on 0.122, the timed skip's 7.7 s and the untimed day's 12.7 s, so 30 frames made a capture of about 55 minutes and 5 make one of 12. The frames of `sim-fast`, `sim-skip`, `sim-catchup` and `sim-save` outrun 50 ms, so each sets `deadline_per_frame_s` (0.25, 40, 1.5 and 1.5 s), about twice a frame's time; `sim`, `sim-front`, `sim-sweep` and `sim-work` take about a third of the default's 51 s. Module: `sim.rs`.

- **Area.** `characters` simulated characters on an open area sized so about 400 stand inside `AiDetail`'s near band of the 1920×1080 view (the view and 160 px round it), three bands' worth at the least: each a `sim` holder with needs (`food`, `rest`, and `wet`, which its space's `rain` moves), a mind choosing among the adverts within its search (about 30) by `available`, `schedule`, `benefit` and `distance`, a top-down mover with a flowing navigator (no grid, so it walks straight), a `Tier` whose near prefab holds only a kinematic body that meets nothing, tags and a lean-view disc. `objects` smart objects, larders, cots, workshops and seats in turn, give 1.5 adverts each; `spaces` rect spaces on a jittered grid cover a fifth of the area. `rows` population rows of the character prefab wait in 50 unloaded areas, each generated; the first `touched` hold the state a template row took from a real demotion. The calendar runs 60 world seconds a game second through four seasons of 15 days, with daylight and a weather of six states and 6-hour periods. The data is staged at startup from files in the OS's temp folder.
- **Modes.** `live` at speed 1 or 3; `front`, a weather of one-minute periods turning clear and rain, so rain starts over the outdoor characters every two world minutes; `sweep`, the camera crossing the area at the near band's width in 2 s, turning at its edges; `skip`, each frame `sim_skip`'s 8-hour skip from 22:00 (timed), then `sim_skip_day`'s on to 22:00 (untimed), the rows untouched; `catchup`, no town: each frame `sim_catchup` loads the room `bench_village`, `area_rows` rows of §10.5's villagers and a granary whose meals they draw, 72 world hours after its unload, then `sim_catchup_reset` restores the meals, unloads it and moves the clock 72 hours on; `save`, each frame `sim_save` captures the World and serializes it; `work`, `live` at speed 1 with jobs: a tenth of `objects` build sites (8 at the least), each a log and a blueprint needing it, and a twentieth yards (8 at the least), each two stones and a stockpile of one cell, each beside one of the first characters, whose `haul` priority is high, and a storyteller checking every 36 world seconds. `sim_work` keeps the jobs coming: a stored stone is moved out of its cell, so `hauling` clears it and hauls it again, and a framed blueprint is set again with a new log; every 20 steps a carrier faints for a step (`kill`, then its health removed), so `hauling_lay` lays its cargo.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `characters` | 5,000 | 1–20,000 | yes | Simulated characters on the area, about 400 near on bodies and the rest far |
| `objects` | 2,500 | 4–10,000 | yes | Smart objects, larders, cots, workshops and seats in turn: 1.5 adverts each |
| `spaces` | 600 | 0–5,000 | yes | Rect spaces on a jittered grid, a fifth of the area indoors |
| `rows` | 100,000 | 0–1,000,000 | yes | Unloaded population rows of the character prefab, in 50 areas |
| `touched` | 0 | 0–100,000 | | Rows holding a demoted character's state, the first of the table; at most `rows` |
| `area_rows` | 500 | 1–1,000 | | Rows of the area `catchup` loads each frame |
| `speed` | 1 | 1–3 | | World speed: 1, or 3 with `live` |
| `mode` | `live` | seven | | `live`, `front`, `sweep`, `skip`, `catchup`, `save` or `work` |

- **Presets:** `min` (120 characters, 60 objects, 12 spaces, 2,000 rows with 100 touched, 16 area rows), `default` (`sim`), `fast` (speed 3, `sim-fast`), `front`, `sweep`, `skip` and `catchup` (each its mode's row), `save` (20,000 rows, all touched, `sim-save`) and `work` (`sim-work`).
- **Counters:** `bench:` `characters` (the holders of a sim state and a mind), `rows` (the population table's), `near` (a tier's holders on bodies), `swaps` (the frame's promotions and demotions), `deferred` (the holders due by now at the frame's end: the pass's budget leftovers and the holders the step's later phases marked after it), `choices` (the frame's), `promoted` (the members the frame's load made) and `bytes` (the frame's save), read from the frame's final state; `work` adds `carrying` (the haulers holding cargo), the frame's `stored` (stones stored), `cleared` (stored stones cleared after their move), `framed` (blueprints framed) and `laid` (cargo laid by a fainted carrier), and `checks` (the storyteller's so far). The pass's event count sits in the kit's crate-private runtime, so no counter reads it.
- **Owned:** `sim` and `sim-fast` `stage.update` p50/p95 and `system.sim_pass` p95; `sim-front` `system.sim_pass` p95 and p99. From 8.11, which found `effect_tick` alone 37 % of `sim` with no sitting judging it, the three also own the entries of `effect_tick`, `behave`, `think`, `stats_apply`, `navigate` and `space_membership` whose A/A read steady at 0.123's gate: `sim` `effect_tick` p50/p95, `think` p95 and `stats_apply` p95; `sim-fast` `effect_tick` p50/p95, `behave` p95, `think` p95, `stats_apply` p95, `navigate` p50 and `space_membership` p50/p95; `sim-front` `behave` p95, `think` p50/p95, `stats_apply` p50/p95, `navigate` p50 and `space_membership` p50; `sim-sweep` `system.tiers` p95 (the kit's `TIERS`) and `stage.update` p95; `sim-skip` `system.sim_skip`, `sim-catchup` `system.sim_catchup` and `sim-save` `system.sim_save`, each p50/p95; `sim-work` `system.hauling`, `system.construction` and `stage.update` p50/p95. `sim-work` hosts `storyteller` and `hauling_lay` without owning them: the storyteller checks once in 36 frames and `hauling_lay` lays a cargo once in 20, so each reads 0.00 ms at p50 and p95 under the capture's 10 µs resolution; the guard asserts their work instead. Read functional only beside the design's §6.3 and §6.6 prices until a release sitting (`D-226`).
- **Guards:** `bench.characters constant` on every row but `sim-catchup`; `bench.rows constant` on `sim`, `sim-fast`, `sim-front`, `sim-skip`, `sim-catchup` and `sim-work`; `bench.near >= 1` on `sim`, `sim-fast`, `sim-sweep` and `sim-work`; `bench.swaps <= 64` on `sim-sweep` (at most 32 each way a step); `bench.promoted constant` on `sim-catchup`; `bench.bytes >= 1` on `sim-save`.
- **Reference machine**, 2026-12-10, after the kit perf pass (its close sitting against `34bbdcaf`, `perf-runs/20261210T155535Z-sitting/`, both pairs, digests equal; `D-342`): `sim` `stage.total` mean 48.27 → 21.51 and 48.09 → 21.47 ms, `stage.update` p50 46.69 → 23.64 and 47.02 → 23.71, p95 56.27 → 25.45 and 56.33 → 25.52; `effect_tick` mean 18.55 → 1.23 and 18.49 → 1.24 (KP1's stamp), `stats_apply` 2.97 → 0.73 and 2.97 → 0.72 (KP3), `think`, `behave` and `navigate` together 13.54 → 6.57 and 13.49 → 6.56 (KP2's index, KP4's order). `sim-fast` `stage.update` p50 126.0 → 28.09 and 126.0 → 27.76, `effect_tick` mean 74.36 → 4.46 and 74.63 → 4.45; `stage.update` p50 on `sim-front` 53.92 → 24.17 and 52.62 → 23.97, on `sim-work` 53.18 → 26.17 and 53.34 → 25.88; `sim_skip` p50 7,962 → 2,826 and 7,970 → 2,781 ms; `sim_catchup` p50 785.8 → 312.4 and 783.0 → 310.9 (KP2). `sim_pass` on `sim` and `sim-front`, `tiers` and `sim_save` p50 read `unchanged`: the pass took no lever on the events (KP6 dropped) or the save.

## `horde`

Owns a crowd's skill sheets (redo 8.7's plan, the design's §13 `arpg.horde_sheets`): `horde_cast` using each monster's skill on its turn, the use resolving its sheet over the monster's passive lines, its skill's and its links', and `ability_tick` running the timed uses' wind-ups and recoveries. Warm-up 120 frames, past the tally's first second. Module: `horde.rs`.

- **Field.** 1,920 × 1,080 px, built in code, the camera showing it whole. `monsters` monsters on a grid 40 px apart, closer past 1,296 to keep it on the field, sixteen columns to nine rows (24 × 13 at `default`), centred: bodiless, each built from the kinds a player's build uses. A passive tree of 12 nodes, a chain from its start, all allocated, gives 24 stat lines scoped to `skill.spell` or `skill.area` (damage, crit chance and multiplier, area, use speed and cooldown). An inline skill tagged `skill.spell` and `skill.area`, manual, its sheet's damage 4–6 `physical`, a cooldown of 0.5 s, a use time of 0.6 s half of it a wind-up and one line of its own, is linked to two supports on spells of two lines each. Its payload arms a 0.1 s hitbox window the monster lacks, so a use hits nothing and the row prices the sheet. The tree and the supports are data, inserted at startup; the kit's random stream is seeded from `seed`.
- **Turns.** `horde_cast` (`Phase::Intent`) uses monster `i`'s skill on the steps `s` with `(s + i) % 72 = 0`, every 1.2 s, so 300 monsters resolve 250 sheets a second. `horde_status` chills the next monster in turn every 3 steps: a 1 s status granting `status.chilled` with a −10 % damage line, 20 applied and 20 ended a second from 20 monsters up (fewer chill a monster again before its chill ends).

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `monsters` | 300 | 1–20,000 | yes | Monsters on a grid, each with 24 passive lines and two links, using its skill every 1.2 s |

- **Presets:** `min` (60 monsters) and `default`.
- **Counters:** `bench:` `monsters` (the passives' holders), and over the last 60 frames, a second at the pinned dt: `sheets` (the uses `horde_cast` made, a sheet each), `lines` (the lines a sheet read on average, counted at its use: its holder's stat lines, its skill's and its links'), `refused` (the turns the kit refused) and `statuses` (the kit's `effect_applied` and `effect_expired` events).
- **Owned:** `system.horde_cast` p50, p95 and p99, `system.ability_tick` p50 and p95, `system.effect_tick` p50 and p95 and `stage.update` p50/p95; read functional only (`D-226`): the design gives no price, and 9.1 sets its budget.
- **Guards:** `bench.monsters constant`, `bench.sheets >= 240` and `<= 252` (300 monsters, 4 or 5 to each of a cycle's 72 steps, of which a second meets 60), `bench.lines >= 29` (24 passive, the skill's 1 and the supports' 4), `bench.refused <= 0` and `bench.statuses >= 39` and `<= 41` (20 each way, one either way for an expiry's step).
- **Reference machine**, 2026-12-10, after the kit perf pass (its close sitting against `34bbdcaf`, `perf-runs/20261210T155535Z-sitting/`, both pairs, digests equal; `D-342`): `ability_tick` p50 0.13 → 0.02 and 0.14 → 0.02 ms, mean 0.139 → 0.024 and 0.140 → 0.023; `stage.update` p50 0.22 → 0.09 and 0.22 → 0.09. KP7: the tick takes its holder's `Abilities` instead of cloning them, so the guard's 60-frame window at `min` allocates 4,944 times, where it allocated 100,010.

## `loot`

Owns a boss's drop (redo 8.7's second plan, the design's §13 `arpg.boss_drop`), an operation row: `loot_roll` rolling the frame's items, and `monster_rarity_apply` rolling the frame's monsters' rarities and putting them on. Warm-up 60 frames. Module: `loot.rs`.

- **Data.** Generated at start, in code, to the design's §11: 48 item bases, 24 of them weapons (twelve kinds, two each, the second from level 31) with a block of `physical` damage and 24 armour and jewellery over ten slots, 11 slots in all, each base with one implicit line; 90 affixes, 45 prefixes and 45 suffixes, each weighing on a class in turn (any item, weapons, armour, jewellery), of 4, 5 or 6 tiers from level 1 to at most 67, 440 tier entries; 30 uniques on 30 of the bases, from level 1 to 64, with no handler; 20 monster affixes of three tiers on the monsters' tag. The item rarities weigh as a boss's drop: normal 100, magic 400 (1–2 affixes), rare 450 (3–6, named from two word lists) and unique 50, falling back to rare; the monster rarities normal 80, magic 12 (1), rare 7 (2) and unique 1 (3). The kit's random stream is seeded from `seed`.
- **Field.** 1,920 × 1,080 px, built in code, the camera showing it whole: the frame's monsters on a grid 40 px apart, sixteen columns to nine rows, centred, each tagged `monster` at the fixed `level`, with stats, effects and a bare `monster_rarity`.
- **Frame.** `loot_roll` (`pre_update`, after the counters) despawns the last frame's monsters and spawns `monsters` new ones, which roll at their first step in `monster_rarity_apply` (the tick phase), then rolls `drops` items at `level` through `roll_item`, any base and rarity, and discards them.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `drops` | 40 | 1–10,000 | yes | Items rolled a frame through `roll_item` and discarded |
| `monsters` | 9 | 0–1,000 | yes | Monsters spawned a frame with a bare `monster_rarity`, the last frame's despawned |
| `level` | 80 | 1–100 | | The items' and the monsters' level |

- **Presets:** `min` (4 drops, 1 monster) and `default`.
- **Counters:** `bench:` the frame's `rolls` (the items rolled), `affixes` (their affixes), `uniques`, `monsters` (the frame's monsters, rolled) and `refused` (the rolls that came back with none).
- **Owned:** `system.loot_roll` p50, p95 and p99, `system.monster_rarity_apply` p50 and p95 and `stage.update` p50/p95; read functional only (`D-226`): the design gives no price, and 9.1 sets its budget.
- **Guards:** `bench.rolls constant`, `bench.monsters constant` and `bench.refused <= 0`; the affixes are counted, not guarded, since a frame of few drops may draw none.

## `iso`

Owns the isometric view at scale (redo 8.12), drawn through the engine's default extracts: the tile extract placing each cell's tile on its diamond, a standing layer's diagonals sorted among depth-sorted sprites, the merge of the batches that draw alike, and the kit's `depth_sort`. Warm-up 60 frames. Module: `iso.rs`.

- **Map.** `Orientation::Isometric` inserted and one seeded map built in code at startup, `cells` × `cells` cells of 32 ground units at the origin: a ground layer of four generated 64 × 32 floors on every cell and a standing layer (`z` 0) of two generated 64 × 96 blocks on the `standing` share of the cells (4,094 at `default`). The camera is fixed on the view point of the map's centre.
- **Actors.** `actors` generated 48 × 64 sprites in four hues, anchored at their feet and sorted by the kit's `DepthSort` (base 0), each on a seeded point walking a seeded heading at 40 to 80 units a second, turned back 16 units inside the map's edges. Floors, blocks and actors share one generated page, unlit, so the frame draws in two sprite batches: the ground's, then the actors with the standing diagonals among them.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `cells` | 128 | 8–512 | | The map's side in cells of 32 ground units |
| `actors` | 1,000 | 1–50,000 | yes | Depth-sorted actors walking straight lines that bounce inside the map |
| `standing` | 0.25 | 0–1 | | Share of cells whose standing layer holds a block |

- **Presets:** `min` (24 cells, 50 actors) and `default`.
- **Counters:** `bench:` `actors`, `standing` and `ground` (the standing and ground tiles drawn, by the tile extract's test over the view) and `batches` (the frame's sprite batches, `RenderCounts`), read from the frame's final state.
- **Owned:** `stage.extract` p50/p95, `stage.render_encode` p50/p95 and `system.depth_sort` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.actors constant`, `bench.standing constant` and `bench.ground constant` (the fixed camera draws the same tiles each frame) and `bench.batches <= 4` (the merge at scale; 2 a frame at `default`).

## `floors`

Owns storeys at scale (redo 8.13), drawn through the engine's default extracts under the isometric view: the floors pass in the physics step, each navigator's search on its own floor and over the stairs, the climbs, and the extract's bands, lift and `hide`. Warm-up 120 frames. Module: `floors.rs`.

- **Block.** One room built in code at startup and compiled (`World::insert_room`) with the row's own `PhysicsLayers`, `world` at 0 and each level's copy, `world_<f>`, from 24 up: 40 × 24 cells of 32 ground units, isometric, `storeys` floors each holding the same plan on its own copy, a ground layer, a standing layer of walls (`z` 0) and their collision layer. The walls cut each floor into four rooms joined by doorways two cells wide, and a stair at either end of the block joins each floor to the next, each way, `climb` 0.5. A watcher at the block's centre on floor `focus` holds the `ViewFocus`, so under `above: hide` the floors over it draw nothing. The camera fits the whole block, every floor lifted, so nothing is culled.
- **Residents.** `residents` kinematic top-down navigators at 96 units a second, each on a seeded open cell of a seeded floor, their casts seeing walls alone, so none blocks another; each that arrives goes to a seeded open cell on a seeded floor, so most cross a stair or more. The kit's top-down mover, navigator and depth-sort plugins and the physics run in the app's schedule (no `KitPlugins::set()`). Ground, walls and residents share one generated page, unlit.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `storeys` | 4 | 2–8 | | Floors in the block from 0 up, joined by a stair at either end |
| `residents` | 400 | 1–4,000 | yes | Kinematic top-down navigators sent to seeded cells on seeded floors |
| `focus` | 1 | 0–7 | | The view focus's floor, below `storeys`: the floors over it draw nothing |

- **Presets:** `default` and `stress` (8 storeys, 2,000 residents, the focus on floor 4).
- **Counters:** `bench:` `residents`, `climbing` (those mid-climb), `climbs` (the floors climbed to over the last 60 fixed steps, a second at the pinned dt), `f0` up to the top floor (the residents on each floor) and `batches` and `instances` (the frame's sprite batches and instances, `RenderCounts`), read from the frame's final state.
- **Owned:** `system.navigate` p50, p95 and p99, `system.physics_step` p50/p95 and `stage.extract` p50/p95; its first capture is functional only (`D-226`).
- **Guards:** `bench.residents constant`, `bench.climbs >= 1` (a climb in every second) and `bench.batches <= 4` (two a floor drawn at `default`; 2 a frame).
- **Reference machine**, 2026-12-10, after the kit perf pass (its close sitting against `34bbdcaf`, `perf-runs/20261210T155535Z-sitting/`, both pairs, digests equal; `D-342`): `navigate` p95 0.27 → 0.24 and 0.27 → 0.24 ms, by KP4's order, which its own sitting read so; the other owned metrics `unchanged` or `noisy`.

## `fray`

Hosts the gameplay systems no other row ran with work (8.11): `waves` sending each nest's walkers, `walker` walking them, `threat` keeping their tables, the hit stop's four (`hit_stop_tick`, `_hold`, `_release`, `_present`), `handlers` calling a unique's handler on its wearer's hits, `point_follow` putting each lamp at its walker's sprite point and `passives_apply` applying each walker's passive nodes at its first step. Warm-up 240 frames, by which every nest's first wave is out. Module: `fray.rs`.

- **Lanes.** 1,920 × 1,080 px, built in code, the camera showing it whole. Four static strips 1,600 px long from x = 160, their tops at y = 216, 432, 648 and 864, each with two nests 40 px over it at x = 480 and 1,440. Each nest's schedule sends three waves of `walkers` / 8 of its lane's walker, a member each 0.05 s and the next wave 0.5 s after the last clears; `fray_rearm` sets a schedule again once all three have cleared.
- **Walkers.** A kinematic body (16 × 24) with a platformer controller at 100 px a second that the `walker` component walks, turning at its strip's ends; tags `bench.walker` and its lane's; a hurtbox (circle 12); 8 health, despawned at death; a threat table (half-life 2 s, at most 4); a passive tree of two linked nodes (+2 `max_health`, +10 % `move_speed`), both allocated; a 0.1 s hit stop on each damaged cue; and a lamp, its child, following the `hand` point (4, 0) that startup sets on the lean view's rect.
- **Turrets.** `turrets` turrets taking the lanes and their two ends in turn (x = 120 and 1,800), stacked 10 px apart up from a walker's height. Each owns an inline skill: an `interval` trigger of 0.12 s at its lane's nearest walker within 1,800 px, its sheet's damage 4–6 `physical`, and a bolt at 900 px a second (a range of 1,800 px, linear motion, a hitbox of circle 4 on `bench.walker`). Each wears the unique `bench_fray_mark`, a ring whose handler, on `Hook::Hit`, counts its wearer's hits. The kit's random stream is seeded from `seed`.

| Knob | Default | Range | Scales | Notes |
| --- | --- | --- | --- | --- |
| `walkers` | 240 | 8–2,048 | yes | Walkers a wave across the eight nests, two a lane, three waves to a schedule |
| `turrets` | 24 | 4–96 | yes | Turrets at the lanes' ends, each casting a bolt at its lane's nearest walker every 0.12 s |

- **Presets:** `min` (48 walkers, 8 turrets) and `default`.
- **Counters:** `bench:` `turrets`, `walkers` (alive), `bolts` (in flight), `walking` (the walkers whose last grounded step judged the way ahead), `stopped` (under a hit stop), `threat` (holding a threat), `followers` (lamps put at their hand), `passive` (holding their nodes' lines), `waves` (started so far across the nests) and `marks` (the handler's calls so far), read from the frame's final state.
- **Owned:** `system.walker` and `stage.update` p50/p95. The other hosted systems read 0.01 ms or less at p50 at `default`, under the 0.02 ms an owned entry needs. Its first capture is functional only (`D-226`).
- **Guards:** `bench.turrets constant` and `bench.waves >= 8` (every nest's first wave started).

## `e01-pit`

Example 01's heaviest frame: the full ball pit under the rope bridge with six enemies awake about the player (`features/run/pit.rs`). The script: `start_run` at frame 2, `fill_pit` to 12,000 balls at 30, `wake_foes` at 630, then 180 warm-up frames (warm-up 810 in all) and 300 measured; it ends asserting the `pit` probe (`balls` = 12,000, `foes_alive` = 6, `foes_awake` ≥ 5). 1920×1080, CPU, five repeats.

- **Owned:** `total` p50/p95; `update`, `physics_step` and `extract` p50.
- **Guard:** the script's report.
- **Reference machine**, 2026-11-21, after 7.14's first plan (its close sitting's ten runs against 0.118, `perf-runs/20261121T143639Z-sitting/`): `total` p50 23.93 → 22.55 and 23.88 → 22.57 ms, p95 37.08 → 35.89 and 37.07 → 35.76; `physics_step` p50 19.00 → 18.21; `extract` p50 0.43 → 0.37. In a gated profile of the window the ECS query and keyed-access paths read 1.10 → 0.43 ms a frame (C4: the collection's walk 0.52 → 0.04) and the sensor pass with the query index 1.40 → 0.58 (C1): the area zone over the pit pairs with each of its 12,000 balls every step, and the pass now compares those pairs with the last step's in visit order and keeps an unchanged pass whole. The window holds 75 frames with the pile asleep, 190 awake and 35 between.
- **Reference machine**, 2026-11-23, after the engine performance pass (its close sitting's ten runs against `95939269`, `perf-runs/20261123T170209Z-sitting/`; `D-298`, `D-299`): `total` p50 22.66 → 16.52 and 22.63 → 16.54 ms, p95 36.03 → 25.50 and 36.05 → 25.38, p99 40.32 → 28.55 and 40.51 → 28.44; `physics_step` p50 18.39 → 12.28; `update` p50 21.48 → 15.39; `extract` p50 0.35 → 0.32. At six participants, the automatic count here: the pair build's walks, the arrival rounds' searches and the pair loop's narrow phase fork on the step's pool, digests equal. At one worker (`TUNGSTEN_PHYSICS_WORKERS=1`, `perf-runs/20261123T175839Z-sitting/`) the serial levers alone read `total` p50 22.56 → 20.45, p95 35.77 → 34.57, p99 40.23 → 39.04.
- **After the perf proposals** (`perf-runs/20261124T005701Z-sitting/` against `3940a739`): `total` p50 / p95 / p99 lower by 0.08 / 0.11 / 0.07 ms, `ok` and within the sitting's noise; the pool parks by default (`D-304`). With `physics.worker_spin_ms: 3` two sittings read 0.07 / 0.28 / 0.60 ms lower (the worker-pool lever).
- **Reference machine**, 2026-11-24, after the CPU threads pass (its close sitting's ten runs against `eef99146`, `perf-runs/20261124T233225Z-sitting/`, digests equal): `total` p50 16.42 → 15.14 and 16.39 → 15.17 ms, p95 25.42 → 22.58 and 25.22 → 22.72; `physics_step` p50 12.18 → 10.98 and 12.18 → 10.99; `update` p50 15.32 → 14.01 and 15.28 → 14.04. By the pass's batches: the pair loop consuming the narrow phase as it runs −1.18 ms of `physics_step` p50, a repair's walks and removal −1.21 of its p95, 01's friction scan on the systems' map −0.17 of `iron_friction` (`D-311`). At one worker every owned metric `unchanged` (`perf-runs/20261125T000810Z-sitting/`). A profile-guided build read `update` p50 −2.4 to −2.6 %, under the owner's gate of 5 % (the levers' PGO line).

## `e01-stress`

Example 01's full pit under a storm of spells (the CPU stress pass): the frames where blasts, a pile's wake, fire, impacts and enemies load the step together. `e01-pit`'s setup and warm-up (`start_run` at frame 2, `fill_pit` to 12,000 at 30, `wake_foes` at 630, warm-up 810), then `cast_at`, which lands a spell's toy at a point free of mana and cooldown, through the 300 measured frames, numbered from 0:

- **Blasts:** a fire missile's on the pile's surface every 20 frames from frame 20, at five points in turn, and one on the deck among the enemies every 100 from frame 30.
- **Other spells:** lightning onto the deck every 96 frames from 25 and onto the pile every 96 from 73; a force push along the deck, east every 120 from 35 and west every 120 from 95; an iron block dropped onto the pile at 44, 104, 164 and 224; a black hole over the pile at 149.

The window holds the pile asleep for 20 frames, its one island's wake at the first blast and the storm on an awake pile; the fire reaches every ball by about frame 90. It ends asserting the `pit` probe (`foes_alive` = 6, `foes_awake` ≥ 5, `balls` ≥ 11,000, the hole sweeping some up) and the `pit_fire` probe (`burning` ≥ 10,000). 1920×1080, CPU, five repeats.

- **Reference machine**, 2026-11-11, after the CPU stress pass (its close sitting's ten runs, `perf-runs/20261111T115945Z-sitting/`): `total` 5.4 ms asleep and 32.3 to 32.6 ms in the wake's frame; p50 38.7 ms, p95 45.3 to 45.4 ms, p99 47.9 ms. Of the 20 highest frames' 46.6 ms, `physics_step` holds 73.1 %, 01's `fire_spread` 8.8 %, `fire_exposure` 5.6 %, `body_impacts` 1.8 % and `iron_crush` 1.1 %. Before the pass, 2026-11-10: 5.8 and 42.7 ms; p50 55.1 to 55.2 ms, p95 63.2 to 64.1 ms, p99 67.2 to 67.3 ms; of the 20 highest frames' 64.8 ms, `physics_step` 58.9 %, `fire_spread` 18.4 %, `iron_crush` 5.3 % and `fire_exposure` 4.6 %.
- **Reference machine**, 2026-11-21, after 7.14's first plan (the same close sitting): `total` p50 37.90 → 36.26 and 37.89 → 36.37 ms, p95 45.02 → 43.22, p99 47.51 → 46.16; `iron_crush` p95 1.36 → 0.46 ms, which fell when `has` came to answer through the archetype's slot (K12, `581b6ac7`): the sittings either side of that commit read it 1.33 and 0.46 ms.
- **Reference machine**, 2026-11-23, after the engine performance pass (the same close sitting, `perf-runs/20261123T170209Z-sitting/`): `total` p50 36.63 → 28.18 and 36.50 → 28.11 ms, p95 43.75 → 32.55 and 43.50 → 32.59, p99 46.72 → 33.15 and 46.54 → 33.32; `physics_step` p50 24.04 → 16.11, p95 31.37 → 20.66; `update` p50 35.33 → 26.98; the kit's `effect_tick` p50 1.53 → 1.06 (a counted effect's entry found by its slot). At one worker (`perf-runs/20261123T175839Z-sitting/`): `total` p50 36.61 → 33.02, p95 43.66 → 39.94, p99 46.50 → 43.31.
- **After the perf proposals** (`perf-runs/20261124T005701Z-sitting/` against `3940a739`): `total` p50 / p95 / p99 lower by 0.09 / 0.10 / 0.11 ms, `ok` and within the sitting's noise; the pool parks by default (`D-304`). With `physics.worker_spin_ms: 3` two sittings read 0.27 / 0.34 / 0.11 ms lower (the worker-pool lever).
- **Reference machine**, 2026-11-24, after the CPU threads pass (the same close sitting, `perf-runs/20261124T233225Z-sitting/`): `total` p50 28.04 → 23.82 and 28.00 → 23.91 ms, p95 32.39 → 27.71 and 32.50 → 27.64, p99 33.10 → 28.60 and 33.22 → 28.78; `physics_step` p50 16.06 → 13.86 and 16.09 → 13.81, p95 20.52 → 17.60 and 20.62 → 17.32; `update` p50 26.83 → 22.64 and 26.81 → 22.71; `fire_exposure` p50 3.30 → 1.51, `fire_spread` 1.05 → 0.83 and `iron_friction` 0.33 → 0.16 in both, those three on the systems' map (`D-311`). At one worker every owned metric `unchanged` (`perf-runs/20261125T000810Z-sitting/`): the serial paths kept their code. A profile-guided build read `update` p50 −0.8 to −1.6 %, under the owner's gate of 5 % (the levers' PGO line).
- **Owned:** `total` p50/p95/p99; `update` p50/p95; `extract` p50; `physics_step` p50/p95; `fire_spread`, `fire_exposure`, `body_impacts`, `iron_friction` and `animation_tick` p50; `iron_crush` p95.
- **Guard:** the script's report. It has no counter guard: `pit`'s pins the full pit's frame and `blast`'s the engine's pile under blasts.

## `e01-shock`

Example 01's full pit while a chain reaction runs through it (the chemistry shock pass): the frames where chemistry's queue drains a chain of 01's handlers, 48 reactions a step (01's cap), each with a blast. The script:

- `start_run` at frame 2, `fill_pit` to 12,000 at 30.
- From 600 to 690 the wizard, held at (4,330, 3,400), sprays cold at (4,330, 3,600) through `cast_at`'s `ice_spray`, freezing a patch of the pile's east face. A fire missile at (3,300, 3,600) at 640 lights the pile from the west, and the fire runs east.
- At 690 it asserts `pit_shock`'s `frozen` ≥ 3 and `pit_fire`'s `burning` ≥ 5,000: frozen balls among burning ones.
- Then the 480 measured frames (warm-up 690), the chain's frames. A missile on the frozen patch at 696, whose heat sets off its thermal shocks (heat on `status.frozen`, 01's `thermal_shock` handler); one at (3,840, 3,560) at 700. From 712 the wizard at (3,840, 3,400) sprays cold at (3,840, 3,600) to the end.
- Cold on a burning small ball is 01's `steam` rule, whose burst sends `cold` to every burning small ball within 96 px. So the steam chain runs through the pile: about 12,000 bursts in about 455 frames.
- It ends asserting `pit_shock`'s `shocks` ≥ 3 and `steams` ≥ 11,000, and the `player` probe's health above 0.

1920×1080, CPU, five repeats.

- **Owned:** `system.chemistry` and `system.chemistry_tick` p50/p95/p99; `stage.total` p95/p99.
- **Guard:** the script's report. It has no counter guard: like `e01-stress`'s, its chain is 480 frames of up to 100 ms. The kit's chemistry tests and `pit`'s pins cover its code.
- **Frozen script.** A quick sitting, cut at 150 frames, reads the row `invalid`, as it reads `e01-stress`.
- **Reference machine**, 2026-11-25, the chemistry shock pass's close sitting (its ten runs against `fc974507`, the row and its counters landed, `perf-runs/20261125T070754Z-sitting/`, digests and chain counts equal):
  - `chemistry` p50 21.56 → 0.96 and 21.41 → 0.96 ms, p95 99.27 → 2.51 and 98.96 → 2.55, p99 106.73 → 3.26 and 106.71 → 3.28.
  - `total` p95 139.90 → 46.85 and 139.24 → 46.80, p99 152.96 → 56.69 and 152.64 → 57.26.
  - At the base the step's 48 reactions spent 88 of 91 ms in the kit's public `blast()`. It built chemistry's grid anew at each call over every `Tags` holder, about 9,500 burning balls, sorted by save order with a `Saved` lookup each comparison.
  - By the pass's steps, `chemistry` p95 against the step before: a stimulus-free blast gathering the health holders alone 98.7 → 3.8, the grid's sort over keys read once −0.44, a game's stimulus checked over its kinds' entries in place −0.97.
  - The counters (`chemistry:`, p50/p95): 48/48 taken, 28/151 made, 2,887/3,576 waiting, the oldest taken 60/74 runs old, depth 0 (01's handlers queue at depth 0), the kit's blasts 0.11/0.22 ms where they took 19.8/94.5.
  - What is left of the frame is the pile's physics, `physics_step` p95 33.2 to 33.4 ms of `total`'s 46.8, as before: the chain shoves and despawns the balls.

## `e01-play`

Example 01 in ordinary play (the engine performance pass ahead of 7.16): a tour of its six areas with no pit fill, the frame a run pays between the stress rows' storms. The script: `start_run` at frame 2 and 90 warm-up frames in the clearing, then 1,200 measured frames, 200 an area in the map's order, at the area rows' standing points. In each the wizard is set down by `place_player`, walks out and back with a jump each way on held presses, fires the missile and calls lightning by their keys at the cursor and the gun for half a second, and `cast_at` lands a blast, a strike, a push and a second blast on the area's own foes or props: the clearing's crates, keg and dummy, the aqueduct's crawler, the ravine's bats, the hollow's wisps, the mine's beetle and goblin, who fight him hand to hand, and the bridge's troll, fought from a walk away. It ends asserting the `area` probe names the troll bridge, the `player` probe's health above 0 and gameplay alone on the state stack. 1920×1080, CPU, five repeats.

- **A window of 1,200 frames,** where every other row measures 300. An area's entry shows its banner and autosaves, 7 to 16 ms of `shell_save` in that frame and once in the first capture's fifteen a write that waited 394 ms on the disk, and the window's five entries are its five highest frames: 0.4 % of it, so p99, its twelfth highest frame, is a frame of play.
- **Frozen script.** A sitting refuses a base whose registry holds the row's script otherwise at the same `workload_version` ([sittings](profiling-workflow.md#sittings)); a quick sitting, cut at 150 frames, reads the row `invalid`, as it reads `e01-stress`.
- **Owned:** `total` p50/p95/p99; `update`, `physics_step` and `extract` p50.
- **Guard:** the script's report; its counter guard is `play`.
- **Reference machine**, 2026-11-23, the row's first capture (three runs, `perf-runs/20261123T053411Z-e01-play/`): `total` p50 2.91 ms, p95 4.61 to 4.63, p99 4.97 to 5.02; `update` p50 0.89 to 0.90, `physics_step` 0.31 to 0.32 of it, the largest of the frame's 185 systems, over 10,190 proxies and 24 dynamic bodies; `extract` 0.12; `render` 1.83 to 1.86, the acquire's wait 1.14 to 1.17 of it.
- **Reference machine**, 2026-11-23, after the engine performance pass (the same close sitting, `perf-runs/20261123T170209Z-sitting/`): `update` p50 0.880 → 0.746 and 0.882 → 0.750 ms; `physics_step` p50 0.302 → 0.144 (the frame start's comparison leaves the tile supports out while the tile cache holds, and the sleep passes stop at the entity proxies); `extract` p50 0.118 → 0.116; `total` p50 2.910 → 2.854 and 2.910 → 2.850, p95 4.62 → 4.55 and 4.62 → 4.54, p99 4.95 → 4.97 and 4.97 → 4.91. The row's `total` is the GPU's frame (`render_span` 2.72 ms at 1080p, the acquire's wait 1.16 of `render`), so the `update` saving lengthens the wait and what moved `total` is bloom's cheaper recording; its p95 and p99 are the compositor's slice, which the hint in the levers below takes off (4.56 → 3.36 and 4.95 → 3.55 by hand).
- **Reference machine**, 2026-11-23, after the perf proposals (`perf-runs/20261124T005701Z-sitting/` against `3940a739`, both pairs, digests equal): `total` p50 2.846 → 2.592 and 2.860 → 2.594 ms, p95 4.54 → 4.33 in both, p99 4.90 → 4.67 and 4.91 → 4.65; `render` p50 1.95 → 1.74, the vignette's pass off the GPU's frame (`D-302`); `update` p50 0.744 → 0.680 and 0.742 → 0.674. Its entry frames, which no percentile reads (`D-303`): `shell_save` 3.6 to 13.7 ms a save frame → 1.8 to 3.9, and those frames' `total` 8.9 to 15.8 → 4.1 to 7.6, the sync and the rename on the slots' writer thread; the pass's close sitting had held one 225 ms wait in ten runs, the kind that now leaves the frame.
- **Reference machine**, 2026-11-24, after the GPU foundation pass (`perf-runs/20261124T131621Z-sitting/` against `b12958b4`, both pairs, digests equal): `total` p50 2.582 → 2.434 and 2.576 → 2.438 ms, p95 4.32 → 4.10 and 4.31 → 4.10, p99 4.66 → 4.48 and 4.63 → 4.45; the swapchain's clear, off the pass that writes it (`D-306`).
- **Reference machine**, 2026-11-24, after the CPU threads pass (`perf-runs/20261124T233225Z-sitting/` against `eef99146`, both pairs, digests equal): every owned metric `unchanged`, `total` p50 2.440 → 2.436 and 2.438 → 2.442 ms, `update` p50 0.664 → 0.668 and 0.662 → 0.668: its 24 dynamic bodies fork no stage, and the systems' map maps 01's systems serially under their thresholds. A profile-guided build read `update` p50 −11 % and `total`, the GPU's frame, `unchanged` (the levers' PGO line).

## `template`

The template's sample game, the frame a new game starts from. The script: `start_run` at frame 2, then 120 warm-up frames (warm-up 122) and 300 measured; it ends asserting the `player` probe's health above 0, since the template has no state probe. 1920×1080, CPU, five repeats.

- **Owned:** `total` p50/p95; `update` and `extract` p50.
- **GPU counters:** pinned in `just perf counters`.
- **After the GPU foundation pass** (2026-11-24, `perf-runs/20261124T131621Z-sitting/` against `b12958b4`): `total` p50 1.500 → 1.388 and 1.506 → 1.396 ms, the swapchain's clear (`D-306`); its draws and uploads hold their pins.

## `e01-areas`

Six rows of example 01 at 3840×2160, GPU runs only, three repeats: `e01-area-clearing`, `-aqueduct`, `-ravine`, `-hollow`, `-mine` and `-bridge`, the areas of M77's survey. The script: `start_run` at frame 2, then `place_player` from frame 30 through the last frame at a point standing in the area (`clearing`, `aqueduct_floor`, `rv_ledge_2`, `hollow_floor_1`, `cut_floor_1`, `troll_bridge` of `tools/level.json`), 60 warm-up frames (warm-up 90) and 300 measured, asserting the `area` probe names the area.

- **Owned:** the scene pass and `render_span` p50/p95; `post0_bloom_threshold_quarter` and `post0_bloom_composite_vignette` p50. At 2160p bloom's pyramid starts at a quarter (`D-301`), where the threshold reads each texel's 4×4 footprint, and bloom's composite draws the stack's vignette (`D-302`); both passes are timed under labels of their own, since each does another pass's work as well. A capture from before them reads `post0_bloom_threshold`, `post0_bloom_composite` and `post1_vignette` in their place, which a comparison across them leaves without a verdict: `render_span` judges it.
- **GPU counters:** `e01-area-clearing` is pinned in `just perf counters`.
- **The scene pass, split at 7.15's gate** (2026-11-21, `65d82c00`, `perf-runs/715-gpu-pass/step-1/`). A GPU pass is timed whole, so the gate read the scene pass's parts as differences of captures under knock-out switches, applied to the tree for the measurement and restored (`perf-runs/20261121-gpu-pass-plan/tools/`, its `README.md`), three GPU runs a label through the runner on a quiet machine. Clearing / aqueduct / ravine / hollow / mine / bridge:
  - **The scene pass** 16.105 / 20.207 / 7.980 / 28.068 / 19.446 / 12.431 ms of a 22.160 / 26.278 / 13.936 / 34.213 / 25.487 / 18.398 ms `render_span`.
  - **The lit path,** the pass less itself with lit batches drawn through the plain pipeline: 12.858 / 16.899 / 5.269 / 24.691 / 16.080 / 9.378 ms. 01's World holds 23 lights and every area packs 16, one of them dark (two in the hollow); a lit fragment loops over all sixteen.
  - **The backdrops and tile layers,** under the plain draw: 2.664 / 2.873 / 2.358 / 2.629 / 2.777 / 2.507 ms; with both out the pass reads 0.582 / 0.435 / 0.353 / 0.748 / 0.589 / 0.545, the `Sprite` entities and an empty pass.
  - **Particles:** knocking emission out moves no area by 0.01 ms.
  - **The post passes** sum to 5.43–5.56 ms in every area, bloom's chain 3.73–3.83 and the vignette 1.69–1.73, each pass's time following its target's pixels and taps (`step-1/areas/passes.txt`); the stack reads 5.34 ms on `gpu` at 3840x2160 with nothing drawn.
- **After 7.15's first plan** (2026-11-22). Only the lights that can light the view are packed (`928e5dae`): a dropped light's term is exactly zero at every fragment of the view, and the six areas' stills are byte for byte the same. Against 0.118 at the plan's close (`perf-runs/20261122T045713Z-sitting/`), clearing / aqueduct / ravine / hollow / mine / bridge:
  - **The scene pass** p50 16.090 → 7.453, 20.187 → 6.777, 7.980 → 3.440, 27.833 → 10.240, 19.280 → 6.500 and 12.293 → 4.290 ms; `render_span` p50 21.917 → 13.270, 26.020 → 12.587, 13.727 → 9.147, 33.763 → 16.173, 25.107 → 12.303 and 18.057 → 10.010.
  - **The lit path,** by the gate's knock-out: 4.217 / 3.471 / 0.738 / 7.083 / 3.287 / 1.364 ms, under half its gate reading in every area (`perf-runs/715-gpu-pass/step-2/areas/gate.txt`). Of the gate's parts the post passes, unchanged at 5.43–5.56 ms, now lead every area but the hollow, where the lit path still does, and the backdrops and tile layers (2.36–2.87 ms) pass the lit path in the ravine and at the bridge.
  - **A light's `priority`** (`02de1761`, `D-296`) moved no scene pass: `unchanged` in all fourteen judged pairs of its sitting, `gpu`'s two among them (`perf-runs/20261122T043956Z-sitting/`).
  - **Landed in the second plan:** the fragment's range test, which stopped in this one at `gpu`'s `render_encode`.
- **After 7.15's second plan** (2026-11-23, `dc89562f`, `D-297`). Example 01 draws under `render.depth_sort = gpu_depth`, which draws `cpu_stable`'s picture: the six areas' stills are byte for byte the same at every step. Clearing / aqueduct / ravine / hollow / mine / bridge:
  - **The scene pass, a step at a time** (p50, each step's own sitting): the fragment's range test 7.457 → 5.630, 6.780 → 5.523, 3.440 → 3.250, 10.240 → 6.790, 6.503 → 5.340 and 4.290 → 3.983 ms (`4fa9ea27`); a quad's skip of the lights that cannot reach it, to 4.770 / 4.960 / 3.180 / 5.273 / 4.840 / 3.873 (`a0f4574c`); the depth sort with the backdrop's batches marked solid, to 3.820 / 3.570 / 2.160 / 3.757 / 3.293 / 2.770 (`3db5c6e8`); the strips clipped to the rows their sprites draw, to 3.433 / 3.270 / 2.093 / 3.740 / 3.233 / 2.477 (`dc89562f`).
  - **Against 0.118** at the plan's close (`perf-runs/20261123T024118Z-sitting/`): the scene pass p50 16.090 → 3.430, 20.190 → 3.270, 7.983 → 2.090, 27.830 → 3.740, 19.287 → 3.240 and 12.297 → 2.480 ms; `render_span` p50 21.920 → 9.213, 26.033 → 9.040, 13.740 → 7.820, 33.770 → 9.657, 25.120 → 9.003 and 18.060 → 8.190. The post passes, unchanged at 5.4–5.6 ms, are now the larger part of every area's `render_span`.
  - **The backdrops and tile layers** (G2), by the gate's formula on the measured tree, the scene pass with lit batches plain less the same with backdrops and tile layers out: 1.691 / 1.609 / 1.346 / 1.166 / 1.291 / 1.561 ms on the sort and 1.316 / 1.309 / 1.277 / 1.153 / 1.225 / 1.276 with the clip, against 2.664 / 2.873 / 2.358 / 2.629 / 2.777 / 2.507 at the gate: at or under half in four areas, 46 and 49 % down in the ravine and at the bridge (`perf-runs/715-gpu-pass-2/step-5/`, `step-6/`).
  - **The census behind the sort** (`perf-runs/20261122-gpu-pass-2-plan/census/`): one frame an area, rasterized offline from a dump of 01's batches, counted 3.39 / 3.70 / 3.16 / 3.43 / 3.74 / 3.44 views of backdrop and tile fragments drawn and 46.1 / 53.5 / 54.7 / 72.1 / 65.7 / 50.7 % of them behind a later fragment of a batch of two-level sprites, where wholly opaque sprites hide 0.0 / 0.0 / 0.0 / 48.2 / 2.0 / 4.8 %: 01's strips are two-level, every texel clear or opaque. Of what the test leaves, about one view is fragments that write and 0.79 / 0.67 / 0.37 / 0.01 / 0.29 / 0.69 views are clear texels of the strips' and clouds' quads. A view of fragments cost 0.74–0.79 ms before; under the depth path a written one costs about 0.9 ms a view, a clear texel's 0.6–0.67 and a hidden one's about 0.09 (the plan session's fit).
  - **The window** opens at 3840×2040 for the rows' 3840×2160 request on the reference desktop, and always has.
- **After the perf proposals** (2026-11-23, `D-301`, `D-302`). Bloom's pyramid starts at a quarter of a 2160-row target and bloom's composite draws the stack's vignette. Clearing / aqueduct / ravine / hollow / mine / bridge:
  - **`render_span`** p50 against `3940a739` (`perf-runs/20261123T224403Z-sitting/`, both pairs `improved` in p50 and p95; the six rows `ok` in `perf-runs/20261123T232734Z-sitting/`, once both passes were timed under their own labels): 9.13 → 6.56, 8.96 → 6.39, 7.73 → 5.19, 9.57 → 6.93, 8.92 → 6.36 and 8.09 → 5.57 ms, the scene pass `unchanged`. Against 0.118: 21.92 → 6.56, 26.03 → 6.39, 13.74 → 5.19, 33.77 → 6.93, 25.12 → 6.36 and 18.06 → 5.57.
  - **A step at a time,** by hand on the clearing and the mine, alone, two runs a binary agreeing to 0.01 ms (`perf-runs/20261123-engine-perf-proposals/gpu-by-hand/`, machine-local): the quarter base 9.14 → 7.52 and 8.92 → 7.31 ms (−1.62, −1.61), bloom's chain 3.75 → 2.13; the vignette in the composite 7.52 → 6.56 and 7.31 → 6.36 (−0.96, −0.95, what 7.15's audit had estimated; the step's plan had asked 1.0), the vignette's 1.69 ms pass gone and the composite 1.19 → 1.93, since it now writes the swapchain. `render.bloom_base: "half"` reads the base's time (+0.02, +0.01).
  - **The post passes** now sum to 2.9 ms an area, against 5.4–5.6: the composite with the vignette 1.93, the quarter-size threshold 0.35 (the half-size threshold and first downsample were 0.27 and 0.49), the rest of the chain 0.6.
  - **Pixels:** under `half` the six areas' stills are the base's byte for byte; under the default they read 46.5 to 63.4 dB of PSNR against it for the pyramid and within one 8-bit step a channel for the fold, the review sheets in `perf-runs/20261123-engine-perf-proposals/bloom-review/`.
- **After the GPU foundation pass** (2026-11-24, `ce88ffc2`, `D-305` to `D-310`). Clearing / aqueduct / ravine / hollow / mine / bridge:
  - **`render_span`** p50 against `b12958b4` (`perf-runs/20261124T131621Z-sitting/`, both pairs `improved`): 6.56 → 6.00, 6.40 → 5.85, 5.19 → 4.64, 6.93 → 6.39, 6.35 → 5.81 and 5.58 → 5.03 ms; against 0.118, 21.92 → 6.00, 26.03 → 5.85, 13.74 → 4.64, 33.77 → 6.39, 25.12 → 5.81 and 18.06 → 5.03. The whole of it is the swapchain's clear (`D-306`): bloom's composite with the vignette, the pass that writes the swapchain, 1.93 → 1.40 ms. The frame graph, the composer (the pair it fuses here is the one `D-302` folded), a game's own effects, `render.hdr` at `off` and a light cap of 16 move nothing: each step's sitting read the step before's, and the six stills are the base's byte for byte at every step.
  - **Target memory** at 3840×2160: the fixed set's 138.2 MB (three colour textures and the depth target at 33.2 each, the pyramid 5.5) → 71.9 MB, a frame holding only the targets it uses (one colour texture, the depth target, the pyramid).
  - **`render.hdr`** by hand on the clearing and the mine, two runs agreeing to 0.01 ms: `rg11b10` +1.10 and +1.12 ms of `render_span`, `rgba16f` +1.96 and +2.05. The tail is 1.06 of it (the pass that ends in it 1.40 → 2.46), and `rgba16f` adds 0.44 to the scene pass and 0.44 to the quarter-size threshold. The tail's first cut, an encode and a decode of every pixel, read 2.49: every operation of a full-screen pass costs about 0.025 ms at 2160p on the reference machine. The stills change where the scene passes 1 (the hollow most: 1.59 M pixels past one step, 39.2 dB), and under `rg11b10` a colour 8 bits hold lands up to 3 steps off (`D-309`).
  - **Lights:** the areas pack 5, 3, 2, 4, 3 and 2 lights since 7.15's view cull, so no frame here walks tiles and `render.light_cap` changes no still (`D-310`).

## Counter guards

Ordinary tests that pin what a frame does, so a change that adds work fails `just check` without a sitting (redo 7.3). `tungsten::testing::CounterGuard::measure` steps a headless harness through a warm-up and a window with `CountingAlloc` installed in the test binary and reads the window's allocations and bytes on the test's thread, `World::counters()`' archetype moves, spawns, despawns and events, and the most sprite batches and instances one frame extracted. The log console's feed stays detached while it counts, since in a test binary it carries every thread's records. `CounterGuard::measure_script` runs a script as `Harness::run_script` does and counts its frames from a given frame through its last, the script's own steps included, so a scripted row's guard pins the row's own window. `check` compares the reading with its own JSON pin, one file per guard; `TUNGSTEN_GUARDS_WRITE=1` rewrites that file. Pins are Linux's; elsewhere a guard prints its reading and passes.

| Guard | Test | Configuration | Asserted first |
| --- | --- | --- | --- |
| `physics` | `example-02-bench` `guards_physics` | `physics` at `min` | `Ball` count = `balls`; every frame's instances = the view's drawable `ViewSprite`s |
| `physics-sparse` | `guards_physics_sparse` | `physics` at `sparse-min` | `Ball` count = `bodies`; view instances |
| `ecs` | `guards_ecs` | `ecs` at `min` | entity count = `entities`; view instances |
| `churn` | `guards_churn` | `churn` at `min` | `Life` count = `population`; view instances (none at `view` 0) |
| `particles` | `guards_particles` | `particles` at `min` | emitters and animated sprites; instances = visible sprites by the default extract's cull |
| `gpu` | `guards_gpu` | `gpu` at `min` | field and glow sprites, lights, tilemap; instances = sprites plus visible tiles |
| `gpu-throughput` | `guards_gpu_throughput` | `gpu` at `throughput`, scale 0.01 | as `gpu` |
| `terrain` | `guards_terrain` | `terrain` at `min` | `Body` count = `bodies`, `Sensor` count = `sensors`, one map; the warm-up's last frame and the window's last break and refill `edits` cells each and trace 1 to 8 × `edits` chunks; every frame's instances = bodies in view plus visible art tiles |
| `friction` | `guards_friction` | `piles` at `friction-min` | `Body` count = `bodies`, one paddle, one map; each window frame no body asleep or out of the bin and a circle spinning; instances = bodies and paddles in view plus visible art tiles |
| `slopes` | `guards_slopes` | `piles` at `slopes-min` | `Body` count = `bodies`, no paddle, one map; each window frame no centre inside a slope cell's polygon and at least 60 returns over the last 60 frames; instances as `friction` |
| `blast` | `guards_blast` | `blast` at `min` | `Body` count = `bodies`, one map; before window frame 20 no body awake and no collision event; at 20 the blast reaching bodies and leaving no sleeper, then a blast every `period` frames; each window frame no body out of the bin; instances = bodies in view plus visible art tiles |
| `saves` | `guards_saves` | `saves` at `min` | records = `objects` + 1 + `spawns`; view instances |
| `spread` | `guards_spread` | `spread` at `min` | the receivers tagged and every one lit; each window frame every one burning, chemistry's queue at most one entry a receiver, nothing dropped; view instances |
| `story` | `guards_story` | `story` at `min` | the walkers, interactables and holders spawned; each window frame every walker focused and at most 64 barks; by the window's end barks, talks and completed stages; view instances |
| `items` | `guards_items` | `items` at `min` | every slot worn, the ground and the counters; each window frame every slot still worn, every unit on the ground or in a collector's bag and as many labels as ground items; by the window's end swaps and units taken; view instances |
| `areas` | `guards_areas` | `areas` at `min`, sliced by `slice_objects` | the two rooms registered; each window frame every resident live or a row and a change completed within 120 frames of the last; by the window's end two changes completed; view instances |
| `cutscene` | `guards_cutscene` | `cutscene` at `min` | the actors spawned; each window frame the loop running; by the window's end a loop played again; view instances |
| `navigation` | `guards_navigation` | `navigation` at `min` | the navigators, the movers and one map; each window frame at most `navigators` queued, one to eight fields and every navigator having searched again since the line's break at frame 30; by the window's end three changes of the line and every navigator with a way round; instances = walkers in view plus visible wall tiles |
| `perception` | `guards_perception` | `perception` at `min` | the perceivers, the lights and one map; each window frame at most four looks and no noise dropped; by the window's end every noise heard and every carpet cell smoky; instances = walkers and perceivers in view plus visible tiles |
| `gpu-cones` | `guards_gpu_cones` | `gpu` at `cones`, scale 0.05 | as `gpu`, every moving light a cone |
| `rooms` | `guards_rooms` | `rooms` at `min` | `RigidBody` count = `bodies`, one map; each window frame `moves` bodies spawned again and `paints` cells written in place; instances = bodies in view plus visible art tiles |
| `generate` | `guards_generate` | `generate` at `min` | the template and the generator registered; each window frame `rooms` rooms generated and spawned, `rooms` × (`objects` + 1) entities, `rooms` removed; instances = bodies in view plus visible art tiles; after the frames, `the_generate_row_keeps_only_the_live_runs_rooms_and_areas` finds the template and the live run's rooms alone, the other prefix's areas neither loaded nor kept |
| `boot` | `guards_boot` | `boot` at `min`, its assets' load run by `LoadPlan::run_headless`, no frame stepped | the plan's units = `bench.units`; every sound the manifests name loaded, no sprite packed (the reading is the load's: its sprite batches read 0, and its bytes, which carry the checkout's canonical path, are not pinned) |
| `minds` | `guards_minds` | `minds` at `min` | the minds and the smart objects; each window frame every mind having started a behaviour, at most 64 choices (32 a step, two steps a frame) and no advert's places held past its capacity; view instances |
| `squads` | `guards_squads` | `squads` at `min` | the troopers; each window frame the two squads' boards, a cover place lost to frame 30's blast in the warm-up and at most 64 choices; instances = troopers and the breacher in view plus visible art tiles |
| `bullets` | `guards_bullets` | `bullets` at `min` | the emitters, the targets and the counters; each window frame the emitters and targets kept and the shards alive within half the bound and the bound (`emitters` × `count` × 7); view instances |
| `volleys` | `guards_volleys` | `volleys` at `min` | the casters, the targets and the counters; each window frame the casters and targets kept and the rounds alive within the bound, and a strike in every 20 frames (one cast's interval); by the window's end a target damaged; view instances |
| `surround` | `guards_surround` | `surround` at `min` | the attackers and the counters; each window frame the attackers kept, as many slots held as attackers up to the rings' 48, and an attacker steered since the last frame; instances = attackers and the target in view plus visible wall tiles |
| `crowd` | `guards_crowd` | `crowd` at `min` | the agents and the counters; each window frame the agents kept and at least one far; an agent crossed by the window's first frame, another after it, and `stalled` at most 120 in every window frame; instances = agents in view plus visible wall tiles |
| `encounters` | `guards_encounters` | `encounters` at `min` | the villagers and the counters; each window frame the villagers kept; a meeting started and a theft witnessed by the window's first frame, more of each after it, and `quiet` at most 120 and `unseen` at most 240 in every window frame; instances = villagers, guards and wells in view (the walls are not drawn) |
| `sim` | `guards_sim` | `sim` at `min`, `mode=live` | the characters, objects, spaces and rows; each window frame the characters and the rows kept, some near on bodies and some far, and world time a world second a frame; view instances |
| `sim-fast` | `guards_sim_fast` | `sim` at `min`, `mode=live,speed=3` | as `sim`, world time three world seconds a frame |
| `sim-front` | `guards_sim_front` | `sim` at `min`, `mode=front` | as `sim` before the frames; each window frame the characters kept, and a rain period begun inside the window; view instances |
| `sim-sweep` | `guards_sim_sweep` | `sim` at `min`, `mode=sweep` | as `sim` before the frames; each window frame the characters kept and at most 32 promoted and 32 demoted in a step, both over the window; view instances |
| `sim-skip` | `guards_sim_skip` | `sim` at `min`, `mode=skip`, warm-up 3 | as `sim` before the frames; each window frame the characters kept and the night's skip 8 world hours from 22:00, a world day after the last; view instances |
| `sim-catchup` | `guards_sim_catchup` | `sim` at `min`, `mode=catchup`, warm-up 3 | no town, the rows; each window frame the load promoting the area's 16 rows, the granary's meals drawn, the area unloaded again and the rows back; view instances |
| `sim-save` | `guards_sim_save` | `sim` at `min`, `mode=save`, warm-up 3 | as `sim` before the frames; each window frame the characters kept and the save above 0 bytes; view instances |
| `sim-work` | `guards_sim_work` | `sim` at `min`, `mode=work` | as `sim`, with 8 build sites, 8 yards and a storyteller; over the window a stone stored and cleared, a blueprint framed, a cargo laid and a storyteller's check and story; view instances |
| `horde` | `guards_horde` | `horde` at `min` | the monsters, their links and the counters; each window frame the monsters kept, the last second's sheets 48 to 60, at least 29 lines a sheet, no turn refused and 39 to 41 statuses; by the window's end every monster's 24 passive lines and one chilled; view instances |
| `loot` | `guards_loot` | `loot` at `min` | the counters; each window frame the 4 drops rolled with none refused and the one monster spawned and rolled at its first step; by the window's end an affix drawn; view instances |
| `iso` | `guards_iso` | `iso` at `default` | the actors, one map, the isometric view and the counters; each window frame the actors kept, the same standing and ground tiles drawn (some of each), the `bench:` line's counts and at most 4 sprite batches; instances = actors in view, each from its view point less its anchor, plus the standing and ground tiles drawn |
| `floors` | `guards_floors` | `floors` at `default` | the residents, one block, the isometric view and the table; each window frame the residents kept, every floor holding some, a climb in the last second, the `bench:` line's counts and at most 4 sprite batches; instances = the residents and tiles on the focus's floor and under it, the camera fitting the block |
| `fray` | `guards_fray` | `fray` at `min` | each window frame the turrets kept; over the window a wave started and the handler called, and at some frame walkers walking, under a hit stop, holding threat and their passive lines, and lamps at their hands; view instances |
| `pit` | `example-01-platformer` `guards::the_full_pit_holds_its_counts` | `start_run`, 2,000 balls, 120 settle frames, `wake_foes`, a 60-frame window | the `pit` counts (headless 01 loads no sprite assets, so its batches read 0) |
| `play` | `example-01-platformer` `guards::the_tour_holds_its_counts` | `e01-play`'s script read from the registry and composed as the runner composes it, run from the title with the user folder off, so an entry's autosave builds its save and writes no file; its 1,200 window frames counted by `measure_script` | the script's report passes (headless 01 loads no sprite assets, so its batches read 0) |
| `idle-screen` | `tungsten` `screens::tests::an_idle_screen_lays_out_no_root` | a `Menu` screen pushed and past its entrance, then 60 frames without input | `UiHarness::layout_totals` unchanged over the 60, with no pin file: the zero is the assertion; a focus move then lays out no root and one label's new text exactly one, so the guard sees work (redo 7.17) |
| `views-closed` | `tungsten` `debug_views::tests::views_guard_closed` | a default app, every debug view off, a 30-frame `UiHarness` warm-up, a 60-frame window | nothing: the reading is what every game's frame pays for the views and the system timings they read (debug-pass) |
| `views-open` | `debug_views::tests::views_guard_open_idle` | the five views open at 1280×720 on 1.75, each refresh interval infinite, the console on 40 records of its own feed, a 300-frame `UiHarness` warm-up past the HUD graph's 240 samples, a 60-frame window | the five laid out; 60 more laid-out frames then print the roots and nodes they lay out (debug-pass) |

Each bench guard runs its row's warm-up and a 60-frame window at the configuration named, and asserts the row its configuration measures before any pin. It pins its World's end state before its counters: core's `save::state_digest` of every registered value after the window against the row's line of `examples/02_bench/src/tests/guards/digests.txt`, checked when `TUNGSTEN_KIT_DIGESTS` is unset, rewritten under `write` and skipped under `off`, never under `TUNGSTEN_GUARDS_WRITE`. The `physics`, `physics-sparse`, `ecs`, `churn`, `terrain`, `friction`, `slopes`, `blast` and `boot` guards register no value and pin the empty digest, `cbf29ce484222325`. A bench run under `TUNGSTEN_BENCH_STATE=1` logs its own end state as `bench-state: <16 hex>` once, in its last frame before the frame's command flush. A rise in a cost counter needs a fix, or its cause in the change's plan, or in its commit's one-line subject when the change has none. The template has none: `tungsten new` copies the template's tests into every game.

**GPU counters** stay local: `just perf counters [--write]` runs `gpu`, `gpu-throughput`, `template` and `e01-area-clearing` at the row's warm-up plus 30 frames and checks every window frame's `counters:` line against the row's `counters` pin in the registry, `{"each": n}` for a count every frame shares or `{"sum": n}` for the window's total. `draw_calls` and `upload_bytes` are the engine's own; glyphon's text work is `text_renders`.

## Levers for 9.2

<a id="engine-findings"></a><a id="open-proposals"></a>Every engine finding, open proposal and item left open by a pass in this file at `2464cbc9`, one line each: an open lever with its evidence, or `closed` with what closed it. The evidence is this file's history (`git show 2464cbc9:docs/perf/benchmarks.md`, the section named) and the decisions. 9.2 picks from the open ones.

- **Burst latch:** closed (`D-143`).
- **Tiles at `z_norm` 0:** closed (`D-297`): under `gpu_depth` a batch's depth is its place in the frame's list, so no depth reads a tile's `z_norm` and the frame's order draws a sprite over the tiles, as under `cpu_stable`.
- **Lit-plus-material warning:** closed (0.61, M43).
- **Text-cache RSS:** closed (`D-085`).
- **Default extract:** open in part. Rewritten (`D-086`), interned (`D-113`) and culled (`D-114`); it still leads `gpu-throughput` (12.15 of 13.68 ms `total` p50 on 2026-10-04), and the bound test costs rows with every sprite in view; Engine findings, `gpu`. About half of that `gpu-throughput` reading is a stall that follows the GPU's scene pass onto whichever stage writes memory under it, 5.5–6.7 ms being the extract's own (7.14's gate, the `gpu` section above): 7.14's second plan took the row loop (C6) on the headless control (the `gpu` section), bit for bit: an archetype with no override block and no flip takes a loop of its own, which keeps what a sprite ID and material resolve to while the next row names the same pair (`e2f0487c`: 5.795 → 3.547 ms on the control; `gpu-throughput` `stage.extract` p50 11.944 → 11.692 and 11.666 ms, `gpu` 0.870 → 0.816 and 0.866 → 0.800, `perf-runs/20261121T201656Z-sitting/`), and the frame after a one-batch frame writes no key a kept sprite (`a32172fe`, `D-294`: 3.548 → 3.317 ms; `gpu-throughput` 11.696 → 11.074 and 11.672 → 11.062, `perf-runs/20261121T210845Z-sitting/`). C6 ended `stopped` there, 0.413 ms over its target of 2.904: the control's profile reads 37.9 cycles and 160 instructions a sprite (66 and 250 at the gate) with no key store, lookup or hash left in the loop, the view test and its branch 58.9 % of the loop's samples (with skid toward it), `z_norm` and the instance's store 8.4 %, the order and its bits 7.9 %, the row's step and visibility 6.9 %, the transform's loads and the size 6.3 %, the sprite's load and the memo's compare 5.6 % (`perf-runs/714-cpu-pass-2/step-4/`). Left to take: a cheaper view test for a frame wholly in view (below), non-temporal or raw instance stores (`unsafe`, refused) and instances kept between frames while nothing moved, a design of its own. A windowed frame now reads the extract over the control's: at one pixel a sprite (`sprite_px=4,zoom=0.25`) `stage.extract` p50 reads 3.99, 4.01 and 4.04 ms by hand against the control's 3.317, where it read 4.89 and 4.93 against 5.8 before the two steps, and the row reads 11.97 → 11.09 and 11.91 → 11.05 ms against 0.118 in the pass's close sitting (`perf-runs/20261121T224015Z-sitting/`), so a row that times the extract needs a headless run (ROADMAP.md, Later). The stall itself is the machine's.
- **The instance pool's bins:** open. `InstancePool` bins an emptied vector by the floor of its capacity's power of two and takes by the ceiling of the count's, so a vector reserved to a frame's exact count sits a class under the one the next frame asks for and is never taken: 7.14's plain loop reserves its keys and not its records, whose vector reaches its size by doubling on a frame whose count jumps (`records.reserve(rows)` broke `single_batch_frames_match_reference_as_the_count_changes` in the prototype). A take that reads the class below when the capacity fits, or a reserve rounded up to the class's size, would let pass 1 reserve.
- **Surface clear and present blit:** closed: the blit by `D-087`, the clear by `D-306`. The pass that first writes the swapchain loads it with `LoadOp::DontCare`, the render crate's one `unsafe` call, when it is a full-screen pass on the engine's own shader; a scene pass that writes the swapchain itself still clears. The clear had cost that pass about 0.7–0.8 ms more at 2160p than an offscreen target, whichever pass it was: bloom's chain read 4.48–4.59 ms with the vignette off, the scene pass 0.66–0.83 more with both off, and an empty scene's clear 0.53 against 0.25 (7.15's audit, 2026-11-21, by hand; `perf-runs/20261121-gpu-pass-plan/knock/`). Without it the GPU foundation pass's probe read `render_span` p50 6.565 → 6.025 ms in the clearing and 6.365 → 5.820 in the mine, all of it in bloom's composite (1.93 → 1.39), and 9.455 → 9.335 on `gpu` (2026-11-24, by hand; `perf-runs/20261123-gpu-foundation/probe/`).
- **Tile collision proxies:** open in part. Kept across steps (`D-203`) and re-traced by 16 × 16 chunk after an edit (runtime-terrain); a frame with an edit still rebuilds the edited map's proxies and restages the pair grid's tiles, which led `terrain`'s 5.35 ms `physics_step` p50 (2026-10-30; 4.26 ms on 2026-11-11, once the support record is compared without a whole sort, `1517795a`); dropping the interior cells, which make no contact, is the measured next step (ROADMAP.md, Later).
- **Contact wakes rebuild the pair list:** closed (`D-234`): a woken body is repaired into the list; `e01-pit`'s total p95 −7.13 and −6.95 ms and p99 −14.8 and −13.9 ms in its sitting (`perf-runs/20261102T013307Z-sitting/`).
- **The pair grid's walk:** open in part. The build, the repair and the arrival pass take a query's cells run by run since the CPU stress pass (`55104ae7`: `physics` `physics_step` p50 −0.69 and −0.66 ms, `blast` −2.35 and −2.38, `perf-runs/20261111T035427Z-sitting/`), in `D-080`'s visit order; a point's and a ray's visitors keep the walk by entries. Before it the three's queries, their visits included, held 18.1 % of the 31.3 ms of `physics_step` in `e01-pit`'s 20 highest frames (`perf-runs/20261101-physics-tail/close/`); their share is not profiled since.
- **01's collision-event readers:** open in part. Each walks the step's collision events, and one event a pair a step (`D-270`) cut those fourfold: `e01-stress` `fire_spread` p50 13.01 → 5.00 ms, `body_impacts` 2.42 → 0.77, `iron_friction` 1.18 → 0.34 and `iron_crush` p95 4.44 → 1.31 (the CPU stress pass's close sitting, `perf-runs/20261111T115945Z-sitting/`). The readers are 01's, and 7.13 rewrites them. Since the CPU threads pass `friction`'s scan of the events forks on the systems' map (`e01-stress` `iron_friction` p50 0.33 → 0.16 ms, `D-311`).
- **`CollisionEvent`'s layout:** open. 72 bytes, public API (`D-229`'s speed and `Option<TileHit>`); in `e01-pit`'s 20 highest frames the pair loop's push, the drain and the queue's sends took 0.92, 0.92 and 0.63 ms of the 31.3 ms of `physics_step` (2026-11-01). Since the CPU stress pass the step hands its events over in one append (`EventQueue::append`, `a7a4c7ed`: `blast` `physics_step` p50 −1.75 ms in both pairs) and sends a quarter as many (`D-270`); the layout's cost at that count is not measured.
- **Bundle insert:** closed (`D-135`).
- **Archetype count:** open. `ecs` `update` p50 9.14 / 10.52 / 19.15 ms at 64 / 488 / 3,189 archetypes, consistent with each column's first cache lines missing; no candidate without `unsafe`; Engine findings.
- **String sprite IDs:** closed (`D-113`); animation IDs stay strings (below).
- **G1 kinematic bodies in a row:** open. The engine side landed (`D-154`); a row that uses them is a workload change.
- **G2 sensor bins in `physics`:** open. Sensors landed (`D-154`); a workload change.
- **G3 more than 16 lights:** closed for the engine (`D-310`), open as a row. `render.light_cap` packs up to 256, and a frame that packs more than 16 bins its lights into 32-pixel screen tiles its lit fragments walk: on the fixtures' lamp grid at 2160p, 41 lights on a lit floor that fills the view, the scene pass reads 5.40 ms with a `light_tiles` pass of 0.01, against 5.71 for 16 lights by the block's loop and 47.60 with every lamp in every tile (by hand, 2026-11-24). No row packs more than 16, so none times the walk: a row that does is a workload change (ROADMAP.md, Later). With tiles in every lit frame the walk read 0.32 to 0.90 ms over the loop on example 01's six areas, which pack 2 to 5 lights, and 0.29 on `gpu`, so a frame of 16 or fewer keeps the loop.
- **G4 GPU particle simulation:** open.
- **T1 particle and tween timings:** closed (`D-133`).
- **T2 a `startup:` line:** closed (redo 7.9): the line, its `startup.<field>` metrics and the `boot` row that owns them.
- **M1 a counting allocator:** closed (redo 7.3: `CountingAlloc` in test binaries, the counter guards).
- **Below the calibration band:** open. `physics` (6.07 ms `total` p95 against 14.58 at calibration), `physics-sparse` (3.73 against 10.11), `churn` (4.06 against 11.3) and `particles` (4.92 on 2026-10-04 against 11.6) run under the 8–16 ms band; recalibrating is a workload change; Open proposals. `integrated`'s line is closed: the row is retired (redo 7.3).
- **RSS growth threshold:** open. Judge growth for `churn` only (32 KiB/s median, 16 KiB/s every run); Open proposals.
- **`ecs`'s per-run mode:** open. Seven system rows take a second value in some runs with the same digest; cause not looked for; `ecs`.
- **The scene pass's two values in the GPU run:** closed (7.15's gate, 2026-11-21). They followed the blocking readback's timing, and redo 7.3's ring reads timestamps without blocking: the five GPU runs of a `gpu` capture read the scene pass p50 6.94, 6.93, 6.94, 6.94 and 6.94 ms (`perf-runs/20261122T022830Z-gpu/`), and the twenty of 7.14's close sitting 6.93–6.96 (`perf-runs/20261121T224015Z-sitting/`).
- **`integrated`'s row note naming the old text cache:** closed (the row is retired, redo 7.3).
- **Compositor-bypass hint on X11:** open, the owner's decision (it needs an X11 dependency or FFI: winit exposes no such hint). Measured by hand on `e01-play`, three runs a side, `_NET_WM_BYPASS_COMPOSITOR` and `_KDE_NET_WM_BLOCK_COMPOSITING` set by `xprop` as the window mapped and KWin reporting compositing off for the run: `total` p95 4.55 to 4.57 → 3.35 to 3.37 ms and p99 4.88 to 5.00 → 3.53 to 3.57, p50 unchanged (2026-11-23, `perf-runs/20261123-engine-perf/tools/proposals.py`). KWin's acquire stall also sets `gpu`'s tail at `min`; Session B's list.
- **Shape-run cache for text shaping:** open; Session B's list.
- **Frame cap overshoot:** open. 0.06 ms per frame at a cap of 60, each deadline counting from the frame's own start; a deadline grid would remove it; Session B's list.
- **The HUD's `fps` row:** closed (M57, `D-165`).
- **Interned animation IDs:** open in part; M33's list. `animation_tick` finds a row's clip once and keeps it while the next row names the same one (`4b09dd3b`: `e01-stress` `animation_tick` p50 1.04 → 0.46 ms, 12.4 ns a sprite in the kit's criterion row). 7.14's gate kept the rest as C3: `particles` `animate_sprites` paid a hash and a probe of the registry's string map a sprite through `AnimationState::advance`, 0.243 of the row's 4.517 ms mean `total` (5.37 %), its eight clips interleaving by row. Its second plan closed C3 by a clip's slot kept in `AnimationState` (`63c4fa78`): the registry keeps its clips in a list, a state keeps its clip's slot in the four bytes `frame_index` gave up as a `u32`, and a lookup takes the clip at that slot when its ID equals `animation_id`, compared a word at a time, else looks the name up and keeps the slot it finds: `animate_sprites` p50 0.232 → 0.102 and 0.236 → 0.104 ms against a target of 0.120 (`perf-runs/20261121T192806Z-sitting/`). Open past it: `animation_id` stays a `String` any caller may write, so a lookup still compares its bytes and a state holds a heap string; an interned ID, as sprites took (`D-113`), is a public type change.
- **`particles`' `unattributed` reading after `D-113`:** open, mechanism not established; M33's list.
- **A cheaper cull for all-in-view rows and a view test for `extract_mesh_particles`:** open; M33's list.
- **The arrival pass:** open. Its search and sort were cut bit for bit (`9b2c12f0`: `blast` `physics_step` p95 −3.31 and −3.13 ms); reading a listed body's candidates from the pair list instead of the grid then missed its target twice (`blast` p95 −0.11 and −0.05 ms bit for bit), a listed body's walk and cut costing about 0.5 µs by then. The variants that read faster changed motion, clamping a body against every pair partner in reach (ROADMAP.md, Later; `perf-runs/20261110-cpu-stress/step-6/`). Since the engine performance pass (2026-11-23) a round's search forks on the step's pool, so what a pass without a search could still save is the searches' wall time: 0.40 ms a frame of `e01-pit` and 3.4 to 3.6 of its 20 highest frames, 0.82 and 1.9 in `e01-stress`, 0.88 and 3.1 in `blast` (a scratch build with timers, two runs a row). Rebuilt as a gated probe on 2026-11-23, on the owner's word (every proxy's partners taken when a first round lists one body in 256 pairs; that round's bodies within their pair budgets read them, on the calling thread; the rest walk): today's tree holds every behaviour check with it, example 01's black-hole sweep among them, and the containment hash moves, but it reads slower than the forked search: `physics` `physics_step` p50 4.69 → 5.20 ms, `e01-stress` `total` p95 +2.0, `blast` p95 +1.8, `e01-pit` p95 −0.44 and p99 +2.8 (`perf-runs/20261124T002654Z-sitting/`), so it stopped at its sitting and nothing landed. Left: the partners taken once a pair build, with a repair's pairs added, and read on the pool, inside the bound above. Rounds of 128 to 255 bodies forking too (chunks of 32) were tried in the CPU threads pass with the banded fill and taken back out (the FILL-1 line below).
- **The pair list kept across frames:** open. On a blasted pile of 12,000, 66 of 112 steady frame starts could keep the list (59 %), under the CPU stress pass's gate of two in three: a budget covers one frame's travel at the speed it was built for, so a body over about 250 px/s outruns it at the next frame's start (the release test `a_blasted_pile_of_12_000_prints_the_frame_starts_that_could_keep_their_pairs`). The build's walks, which a kept list saves, cost 1.0 to 1.2 ms a frame at six participants since the engine performance pass (2.98 to 3.37 serial).
- **A worker pool for the step's pure stages:** closed for the engine performance pass (`D-298`) and the CPU threads pass, open past them. The pair build's candidate walks (from 1,024 moving proxies), a repair's walks (256 members) and its removal's scan (16,384 pairs), an arrival round's search (256 listed bodies) and the pair loop's narrow phase (4,096 pairs) fork on the step's pool, bit-identical at every worker count; since the CPU threads pass the pair loop consumes each narrow chunk as soon as it is whole, computing one itself when no worker has taken it, and a forking build remaps the warm-start carry beside its walks. With the engine pass's serial levers, `e01-pit` `total` p50 / p95 / p99 22.66 → 16.52 / 36.03 → 25.50 / 40.32 → 28.55 ms and `e01-stress` 36.63 → 28.18 / 43.75 → 32.55 / 46.72 → 33.15 at the reference machine's six participants (`perf-runs/20261123T170209Z-sitting/`). The CPU threads pass's two physics steps, each against the last on kept binaries (`perf-runs/20261124-cpu-threads-pgo/batch/`, machine-local): the consuming loop `physics_step` p50 −1.90 / −1.18 / −1.61 ms in `e01-stress` / `e01-pit` / `blast`, the repair's forks p95 −0.97 / −1.21 / −1.54; its close sitting read `e01-pit` `total` p50 16.42 → 15.14 and p95 25.42 → 22.58 ms, `e01-stress` 28.04 → 23.82 and 32.39 → 27.71 (`perf-runs/20261124T233225Z-sitting/` against `eef99146`). Left serial, by the two passes' reviews: the staging (0.3–0.4 ms), the arrival merge (up to 0.7 in the wave), the fill and the arrival's small rounds (tried and taken back out, the FILL-1 line below), and the pair loop's order-dependent part (its pure reads carried by the prepass read about 0.6 ms, the CONSUME-1 line below). Since `D-300` the workers can spin for their step's next fork (`physics.worker_spin_ms`; 0, the default, parks, `D-304`) and park when the step ends. At 3 ms the step's own sitting and the proposals' full sitting, each against `3940a739`, read `total` p50 / p95 / p99 0.07 / 0.28 / 0.60 ms lower in `e01-pit`, 0.27 / 0.34 / 0.11 in `e01-stress` and 0.03 / 0.42 / 0.59 in `blast` over their four pairs (`perf-runs/20261123T234321Z-sitting/`, `perf-runs/20261123T224403Z-sitting/`), digests equal: about half of what the pass's probe had read (0.24 / 0.56 / 0.86 and 0.38 / 0.88 / 1.00), with up to five cores busy while a forking step runs.
- **Chemistry's emission step:** closed for 7.14's C2, open past it. `spread` `system.chemistry` p95 10.15 → 5.11 ms after the CPU stress pass (`4d616236`: a cheaper hasher on the queue's maps, a receiver's slot kept through a pass's emissions, one tile check a pass), then 5.11 → 2.43 ms in 7.14 (`f2e4597b`, `c33f83f7`: the grid's cell directory, packed centres and squared test; a kept slot as a hint across runs, the cells' order kept, the take keyed to its cut-off age), bit for bit. What remains is the 142,000 reaches of the step where every receiver emits: the grid's scan and the merges. Spreading the emissions over steps moves the kit's pin; skipping a merge is not exact, sums running to `f32::MAX`.
- **Chemistry under a chain of a game's handlers:** closed for the public `blast()`'s gather, the grid's sort and a game stimulus's checks by the chemistry shock pass (2026-11-25, `e01-shock` above). Open, each exact:
  - A game's `stimulate` still checks its name over the rules, the damage types and the tags at each call, about 30 % of the chain's remaining `chemistry`. A cache by name would need a revision on the data registry, which core lacks.
  - The public `blast()` boxes its kept lists anew at each call: an allocation and its bytes a blast.
  - 01's bin by a cell directory (Step 6) read `chemistry` p50 −0.065 ms but p95 −0.03 and −0.07 against its floor of 0.15, so it was reverted (`perf-runs/20261125T061918Z-sitting/`; known issues).
  - Changing the chain: 01's cap at 24 read `chemistry` p95 2.6 → 1.7 ms and `total` p95 48 → 37, the chain 458 → 746 frames and 2,354 fewer bursts (ROADMAP's Later).
- **The sensor pass and the query index:** open past 7.14's C1 (1.40 → 0.58 ms a frame of `e01-pit`, `f49e58dc`, `37d7137e`). The pass still tests each of a sensor's candidates, 12,000 under 01's pit zone, and a refresh still copies every proxy's entry and compares its box; an awake pile stages the bodies' grid whole each step (known issues, `refresh`). The pair grid as the queries' index would end the second grid, a repaired or oversize body being outside it today; a mask on 01's zones is data.
- **The query paths past 7.14's C4:** open (1.10 → 0.43 ms a frame of `e01-pit`, `ebc81a73`). Keyed gets and `has` hold 0.28 of it, 01's `FastBodies::has` and its event readers, and the column setup 0.12, a key scan an item an archetype: the setup through the slot table, or a part list kept between calls. The engine performance pass's reviews (2026-11-23) priced two exact steps it did not take: a multiplier in place of the slot table's shift, for the archetype keys no shift separates (0.035 ms a frame of `e01-play`'s `update`, amending `D-083`), and a query matched without cloning its bits (0.007 to 0.02).
- **The save capture past the table:** closed for 7.14's C5, open past it. `saves` `system.save_snapshot` p50 17.87 → 12.9 ms by the capture's bit-exact costs (`1ed0aa58`), then 12.99 → 4.85 and 12.94 → 4.82 ms against a target of 8.934 by a prefab's runtime spawns saved as a table (`441f3440`, `D-295`, format 2; `perf-runs/20261121T222526Z-sitting/`). What remains is the named records' patches, the erased reads (a keyed `get` a component a spawn), the leaves' pushes, `to_vec`'s floats and the ID map. A table rests on its group's lowest-ID spawn: a spawn whose references or layout differ from that one's is written as a record, so a group whose lowest-ID spawn is the odd one (a field its form skips, a reference of its own) writes records alone, at format 1's cost; choosing the commonest shape needs a first walk that reads values. Cells equal in every row are still written a row, which keeps 01's balls off the table (S-35; ROADMAP.md, Later).
- **The statics staged a pair build, and the oversize collider:** open. Every pair build stages each entity static's whole cell span again, and a collider past the loader's 16,384 px half extent stages its whole cell area into every grid (known issues, `build_pairs` and staging): unchanged statics kept staged across builds, as `D-203` keeps the tiles. No row shows the cost, so 7.14's gate left both.
- **01's `ball_look` (S-90):** open, 01's own. 0.31 of `e01-pit`'s 19.9 ms mean `total` (1.6 %) and 1.34 ms of `e01-stress` (3.6 %) at 7.14's gate: a `powf` a hued ball, 0.13 ms in the pit, and the status reads, 1.06 ms under the storm; a tint table moves a test's pinned colours (known issues). A scoped fork that borrows its column slices, est. −0.9 ms of `e01-stress` (the systems' map line below).
- **An idle tar pool's allocations in 01's pit (EV-41):** open. No profile of 7.14's gate puts it in the query paths; its fixture is the evaluation's workspace, so it needs a row of its own before any work.
- **The lit path past 7.15 (G1):** closed for 7.15, `done` on every kept row; open past it. The light list packs only the lights that can light the view (`928e5dae`: the lit path of 01's six areas at 2160p 12.858 / 16.899 / 5.269 / 24.691 / 16.080 / 9.378 → 4.217 / 3.471 / 0.738 / 7.083 / 3.287 / 1.364 ms), a lit fragment skips a light's term out of its reach (`4fa9ea27`) and a quad's vertices mark the lights that cannot reach it (`a0f4574c`): `gpu`'s lit path 1.738 → 1.133 → 0.832 ms against a target of 0.869. This line once said a list of lights "would skip only range tests"; a rejection costs 41 % of a term (the `gpu` section's split), and the mark takes most of them. What is left on `gpu`, split on the plan session's build with the mark in (`perf-runs/20261122-gpu-pass-2-plan/final-g1/`): 0.18 ms with no light, 0.25 of the terms' own arithmetic for the fragments in reach and 0.39 of reach arithmetic and mark tests for the lights the mark leaves. Levers, each exact: a cheaper rejection in the fragment, a squared distance against a squared radius under a slack before the square root and the division, worth at most the rejections the mark leaves, about 0.09 ms on `gpu`; the mark under MSAA, by a quad's box widened by a pixel's reach, which the light block would have to carry; a finer mark than a quad's, a light grid or lists a tile. A clear texel's early exit added 0.1–0.35 ms in the first plan's probe; under `gpu_depth` a solid lit batch's clear texels are discarded before the loop.
- **Overdraw past 7.15's depth sort (G2):** closed for 7.15 in four of 01's areas, `stopped` in the ravine and at the bridge; open past it. What is left is the frame's own (the `e01-areas` section's census): about one written fragment a pixel, the clear texels inside the strips' silhouette bands and the clouds, and the hidden fragments the depth test turns away at about a tenth of a drawn one's cost. Two levers change the picture or rest on a promise: quads trimmed to a sprite's drawn box, in the art or at decode, whose vertices snap to the sub-pixel grid apart from the whole quad's, so a nearest sample within about a thousandth of a texel's edge can change; and farther layers cut at a nearer strip's foot line, which covers the view below its strip only if adjoining copies meet without a gap, a promise a strip's fractional position does not make. Exact, and on no row 7.15 kept (`ROADMAP.md`'s Later): `Sprite` entities' batches marked solid, the engine's own backdrops clipped, the bench's generated sprites measured, an opaque sprite under a linear sampler counted solid, and `gpu_depth` as the default sort. Example 01's own backdrop cull is still worth 0.07–0.14 ms a frame under the depth test and stays; the depth target attached with no batch solid costs 0.03–0.05 ms of the scene pass.
- **The scene depth target under `cpu_stable`:** closed (`D-305`). The frame's targets are pooled and a frame holds only those it uses, so the depth target exists only while `gpu_depth` attaches it: 138.2 → 71.9 MB of targets in example 01's frame at 4K. `boot` did not move: its pack read 60.5 to 61.7 ms with the targets left unallocated in the pass's probe, and `startup.slice_max` `unchanged` or `noisy` in its sittings (the `boot` section).
- **`gpu`'s owned `render_encode`:** open, 9.1's with the budgets. The stage reads the scene pass inversely (the `gpu` section), so a change that shortens the row's GPU frame is judged on `total` and reads the stage `regressed`; owning `stage.total` there in the stage's place would end that reading, and an owned-metric change is a decision's.
- **Bloom and the post stack (G3):** open; every lever known changes the picture or needs `unsafe`, so 7.15 stopped the item at its gate (5.43–5.56 ms an area at 2160p, 5.34 with nothing drawn). A pyramid whose first level follows a 1080-line reference, so 2160p starts at a quarter (bloom 3.78 → 2.03 ms with a wider finest glow in 7.15's audit): landed as `D-301` on the owner's decision of 2026-11-23, `render.bloom_base` taking a quarter above 1440 rows; example 01's six areas at 2160p read 46.5 to 63.4 dB of PSNR against the half-size pyramid, the difference in the halo of a light, and `half` draws the pyramid of before byte for byte. A trailing vignette folded into bloom's composite (about 0.95 ms and one 8-bit rounding fewer in 7.15's audit): landed as `D-302` on the owner's decision of 2026-11-23, for a vignette that ends the stack directly after bloom with no SMAA after it and both shaders compiled-in; the stack's output stays within one 8-bit step a channel of the two passes'. `Rg11b10Ufloat` for the pyramid: 3.78 → 3.66. The swapchain's clear (above). The first two together read about 2.8 ms against a target of about 2.75 (7.15's audit, 2026-11-21, by hand; `perf-runs/20261121-gpu-pass-plan/knock2/`). The engine performance pass (2026-11-23) landed what is exact: the sub-passes' debug groups inside their passes and `Load` on the targets a pass overwrites whole, `gpu.render_span` p50 −0.08 to −0.12 ms on the six area rows (`perf-runs/20261123T170209Z-sitting/`). And it measured by hand, at 2160p on two areas: `render.bloom_max_mips` at 4 takes 0.13 to 0.15 ms off `render_span` and at 3 0.27 to 0.30, about 0.04 % of a still's pixels changing, since the chain's cost is its top (threshold 0.27, first downsample 0.52, last upsamples 0.30 and 1.18, composite 1.21 ms); the vignette's own pass costs 1.69 to 1.70 ms (0.45 at 1080p), the bound for folding it into the composite, which skips an 8-bit store and so can move a pixel by a rounding step. The GPU foundation pass (2026-11-24) made the fold the composer's (`D-307`): a stack's last two stages draw in one generated pass when the last only mixes its pixel, within one 8-bit step of the two passes'. By hand at 2160p on the fixtures' post scene: a screen transition's fade over example 01's stack, `bloom_vignette_fade`, 4.66 → 3.74 ms of `render_span`, and game over's last pair, `pair:pixelate:fade`, 2.57 → 1.77. A fused pass's first build reads 2.4 to 3.5 ms with the driver's shader cache off and 0.5 to 0.7 warm, so none is prewarmed. Under a float scene (`render.hdr`) whole runs fuse.
- **Particle quads (G4):** open beside the GPU simulation above. On `particles` the scene pass follows the quads drawn, 42–48 ns a quad (1.997 ms for 41,443, 0.876 for 20,901 at `rate=0.5`; 7.15's gate), and the bench's soft dots reach their quads' rims, so 7.15 stopped the item there; 01's area rows read it under 0.01 ms and no row sprays. A quad trimmed at decode to its sprite's drawn box would cut the fill of sprites with clear margins (01's `ex10_mote` holds an 18 px dot).
- **The encode's instance copy (G5):** open. `gpu-throughput`'s `render_encode` is one copy of the frame's 19,200,128 instance bytes into the staging view: mean 1.597 of a 12.872 ms `total` at 7.15's gate, 11.48 % of the window's cycles under `record_main_draws` with 99.2 % of them libc's copy, and no fresh memory a frame (`perf-runs/715-gpu-pass/step-1/g5/`), so 7.15 stopped the item there. What would lower it crosses the seam (`D-018`): the extract writing the staging view itself, or instances kept between frames while nothing moved (the default extract's line above); a narrower instance is a public type and loses `z_norm`'s range.

- **The engine performance pass's exact levers left (2026-11-23):** open. Each keeps every digest and pixel and was priced by its reviews (`perf-runs/20261123-engine-perf/agents/`, machine-local): the tile proxies' and pair arrays' tails kept in place while the entity count and the tile version hold (0.065 ms of `e01-play`'s `physics_step`, 0.1 of an awake pile's; it rewrites the gather's and the build's row loops); a merged build's tile refs copied from the kept tile grid (0.4); the walk's reference-cell dedupe and branchless acceptance (0.85 + 0.35 serial, about a third of it under the pool; the dedupe needs a grid that proves its IDs distinct); the arrival pass's depth pass over a compact array (0.6 of a wave frame); sensors by a kept grid and a cheaper zone sort (0.1 + 0.15); one instance-buffer bind a sprite pass (0.006; a shader that reads `instance_index` would see absolute indices); the kit's save-order sorts over keys read once, chemistry's rule snapshot reused and the typed save load (0.02, 0.012 and 0.55 a save frame). A serial function is held still while such a lever lands: a call or a field added inside `physics_step` moved `e01-play`'s step by 0.010 ms until it was taken out of line.
- **The impact record's cursor:** closed, no gain. A dense list of the hitters in the record pass's row order, read by a cursor in the damage pass, took `e01-stress` `impact_damage` p50 0.340 → 0.282 ms and put 0.05 to 0.06 on `impact_record`: its 192 KB of writes a step cost what its reads save (the engine performance pass, by hand, 2026-11-23).
- **Saves off the frame:** closed for the perf proposals (`D-303`, on the owner's decision of 2026-11-23): a window's run stages a save on the frame and commits it on the slots' writer thread. Before it an area's entry autosaved whole on the frame: 7 to 16 ms of `shell_save` in `e01-play`'s five entry frames and once a write that waited 394 ms on the disk; no owned percentile reads them (the `e01-play` section).
- **Fusing ahead of an SMAA tail:** stopped at its measurement (the GPU foundation pass, 2026-11-24). The stack's output stays within one step fused, but SMAA's edge test turns a one-step difference into another blend: the bench's `visual` frame read 67 of 921,600 pixels past one step, the furthest 115, where the plan's line was none past eight. So a stack ahead of SMAA fuses nothing (`D-307`), and `gpu`'s `post1_vignette` keeps its pass (0.26 ms at 1080p).
- **Loads on a tile-based GPU:** open. SMAA's edges and weights targets and the stack's offscreen full-screen passes `Load` what they then overwrite whole, which costs nothing on the reference machine and a tile's load on a tile-based GPU; `DontCare` there needs each pooled texture's first use cleared, since D3D12 asks a new render target to be initialised (`D-306` keeps `DontCare` to the surface).
- **The HDR tail's arithmetic:** open. 1.06 ms a frame at 2160p on the reference machine, about 0.025 ms an operation a pixel (`D-309`; the `e01-areas` section). Its noise is about half of its operations, the Bayer level from the pixel's bits: a noise of two multiplies and two `fract`s would take about 0.3 ms off and changes the matrix the decision names; a non-sRGB view of the output would let the tail write stored values with no slope at all.
- **The tile walk at 16 lights or fewer:** closed, no gain (`D-310`). Walked in every lit frame it read 0.32 to 0.90 ms over the block's loop on the six areas and 0.29 on `gpu`, its tile read and bit loop costing more than the 2 to 5 range tests they save; it serves frames of more than 16 lights, where it draws 41 in the time of 16.

- **A parallel map for systems:** closed for the CPU threads pass (`D-311`), open past it. `tungsten_core::workers::{map, forks}` forks a system's pure per-item function over owned inputs on a pool beside the physics step's, chunked and laid out in index order, so every count gives the serial map's output bit for bit; `App::run` starts it at `PhysicsWorkers`' count, and a world without it maps serially. Example 01's `flame_exposure`, `spread_fire`'s lit-centre search and `friction`'s scan of the collision events take it: `e01-stress` `fire_exposure` p50 3.30 → 1.51 ms, `fire_spread` 1.05 → 0.83, `iron_friction` 0.33 → 0.16 (`perf-runs/20261124T233225Z-sitting/`). Open past it: a scoped fork that borrows column slices (`std::thread::scope` and a mutable slice query) for `ball_look` (est. −0.9 ms of `e01-stress`) and the kit's `effect_tick` (−0.8), which write the rows they read, and the map's own count key (both ROADMAP.md, Later).
- **PGO:** open, measured and not shipped (the CPU threads pass, 2026-11-24). A profile trained in the window on six rows at the bench's aligned flags and `-C target-cpu=native` took `update` p50 −0.80 to −1.56 % on `e01-stress` and −2.38 to −2.56 % on `e01-pit` against the owner's gate of 5 %, every digest equal, and read `physics_step` slower (`physics` +3.9 to +4.5 %, `regressed`; `blast` +1.5 %) while it sped the rest of the frame (`body_impacts` −38 %, `ball_impacts` −26 %, `spread`'s `update` −22 %, `e01-play`'s `update` −11 %, `boot`'s `first_frame` −4.8 %; `perf-runs/20261124-cpu-threads-pgo/pgo/`, machine-local). Why the step slows under a profile is not established; its hand-placed inlining against the profile's is the first suspect. The release design, a headless script run in the shipped binary and each job's instrumented build trained on every perf row at four workers with atomic counts and merged with the toolchain's `llvm-profdata`, is the pass's PGO review's (`perf-runs/20261124-cpu-threads-pgo/agents/pgo.md`).
- **01's impact readers by a speed bitset:** open. `ball_impacts` and `body_impacts` look up each event's bodies to test their speed; a column scan of the velocities into a bitset of the fast bodies by entity index, under the same test and rebuilt for each (`iron_crush` between them changes velocities), est. −0.3 ms each, −0.55 on both stress rows (the CPU threads pass's map review, `perf-runs/20261124-cpu-threads-pgo/agents/map.md`).
- **`animation_tick`'s clip compare:** open, beside the interned IDs above. A row's clip compared by its name's pointer and length before its bytes, est. −0.3 ms of `e01-stress` (the same review).
- **One burning list a step:** open. Four of 01's fire systems rebuild the burning set from a `Tags` scan, `spread_fire` 0.56 ms, `flame_exposure` 0.25, the hole's douse 0.10 and the crackle 0.28 in `e01-stress`; one list a step read by the four, about −0.5 ms, once its order is shown to hold while balls light mid-phase (the same review).
- **The pair grid's fill by bands (FILL-1) and arrival rounds from 128 (ARRIVAL-MIN):** closed, tried and taken back out (the CPU threads pass's Step 6, `bc4a6d93` then `ffc5ab37`). Together, bit for bit, `physics_step` p50 read −0.050 ms on `e01-pit` against a floor of 0.12, −0.134 on `e01-stress`, −0.184 on `blast` and −0.228 on `physics`, `improved` there alone (`perf-runs/20261124-cpu-threads-pgo/batch/s6/`). Each band scanned every staged record twice, so at twelve bands the scans cost about what the forked fill saved; records bucketed by band once, or the statics kept staged (the line above), would come first.
- **The pair loop's pure reads carried by the prepass (CONSUME-1):** closed at its probe (the CPU threads pass, 2026-11-24). A scratch build whose serial prepass carried every pure per-pair value the consuming loop reads (velocities, inverse masses, restitution, the seeds, μ, spins, rolling, keys, entities and the other side's sleep at the loop's start) read the loop 3.371 → 2.754 ms a frame at p50 on `e01-pit` (p95 4.386 → 3.736) and 3.991 → 3.413 on `e01-stress` (p95 4.472 → 3.871), digests equal: about 0.6 ms, under the 1 ms its plan asked before a design (`perf-runs/20261124-cpu-threads-pgo/probe/consume-1/`).
- **The kit perf pass's levers (8.11, `D-342`):** open. Each was read at the pass's gate (`perf-runs/20261209T212452Z-sitting/` against `v0.122.0`) or at its step's sitting. The dropped items' changes were digest-equal; each is kept as a patch in the pass's machine-local folder, which `D-342` names, its profiles under the folder's `gate/`.
  - **KP5, `space_membership`'s occupant searches:** 4.95 % of `sim`'s mean `total` at the gate, under the pass's 5 % floor, so not started.
  - **KP6, `sim_pass`'s per-event clones and sorts:** five changes took `sim`'s `sim_pass` mean 8.60 → 7.63 and 8.59 → 7.67 ms, short of a 1.18 ms cut, and cut the `sim*` guards' allocations by up to 74 % (`step-10/kp6-dropped.patch`). They were no effect ID cloned, `derive`'s early return and kept reads, kept solve scratch, one scan to choose a round, and a partial selection of the backlog. A sixth, a round's memo of world tags, the next world event and world-stat names (about 1 ms of 10.8), was not written.
  - **KP8, `roll_affixes`' pool built once:** `loot`'s `loot_roll` mean 0.425 → 0.323 and 0.429 → 0.325 ms against a cut of 0.148. Its guard window's allocations fell 15,275 → 8,926 and its bytes 25.97 → 6.09 MB (`step-12/kp8-dropped.patch`).
  - **KP10, the effect ticker passing over sim holders with nothing due:** `sim-fast`'s `effect_tick` mean 4.51 → 2.21 and 4.50 → 2.22 ms against a cut of 3.11, set when KP1's sitting read the metric at 6.48 (`step-14/kp10-dropped.patch`).
  - **KP11, a look's candidates bucketed by cell:** `encounters`' `perceive` mean 0.203 → 0.196 and 0.204 → 0.199 ms against a cut of 0.047 (`step-15/kp11-dropped.patch`). The out-of-reach tests it skips cost little of a look.
  - **The map (`D-311`):** in gated profiles `navigate`'s served searches read no sample of 13,493 on `sim` and 2 of 1,509 on `navigation`, 0.17 % of that row's mean `total`. `space_membership`'s lookups (`SpaceIndex::at`, about 1 % of `sim`) read their grid through core's `SpatialGrid::for_each_in(&mut self)`, so a fork needs a `&self` query in core (the folder's `step-16/`).
  - **Order-key sorts outside KP4's seven:** `ability.rs:4545`, `contact.rs:898`, `pickup.rs:510` and `:691`, `pattern.rs:1827`, `level.rs:754`, `cooldown.rs:447` and `hauling.rs:461`, at `2e3d28d7`, still read `Order::key` inside each comparison.
  - **`sim_save`:** `WorldSave`'s `Value` intermediate costs 576 ms a save (capture 283, `to_vec` 143, drop 150). It is core's and 9.1's save work, since a direct writer changes the bytes. Borrowing `Serialize` for `Population` and `Stats`, and `SpawnTable::sort_rows`' clones, about 59 and 50 ms, need two serializers that agree.
  - **The skip:** `choose_at`'s gather over every smart object and each chooser's `Stats` and `Tags` clones, 15.7 % of `sim-skip`, are order-sensitive. An index of static smart objects is `D-325`'s Later line.
  - **`hauling` on `sim-work`:** 0.44 ms at ×1 and 1.98 at ×2, a growth exponent of 2.02, and 0.7 % of the row at `default`. Under the floor there; its growth is the lever.
  - **`fray`'s walkers:** `platformer_controller`, `walker` and `physics_step` held 13.2, 10.0 and 6.2 % of the row at the gate, and physics queries 24.9 % of its profile's samples. Read only, since the pass's list was fixed at its gate.
  - **Under the floor or past the kit:**
    - `perceive`'s `status_on`, a registry and hash lookup a cell: 22 % of the perceiver on `perception`, 2 % of the row.
    - `think`'s per-candidate `bounds_of` and `declaration`: 10 % of `think` on `minds`, about 0 on `sim` after KP2.
    - `navigate`'s `Grid::update` a mover through `grid_at`: 0.1 of 0.59 ms on `navigation`. It needs a proof that no tile was written.
    - `steer`'s `Layer::value` and `crowd`'s influence refresh: under 10 % of worker time, and 1.8 % of `crowd`. Fewer sources would change behaviour.
    - `quest_tick`'s clone of a whole `Quest`: 0.04 ms.
    - The `iso` row's extract allocations and hiding test: 26.8 MB a window, 4.6 % of the frame, in umbrella code.
    - The ECS's `Any::type_id` a `get`: 11 % of `sim` and 22 % of `navigation`. It is core's, and removing the downcast needs `unsafe`.
    - Stat folds, condition reads and cover: 2.6 % of `sim`, under 2 % and 0.003 ms.
  - **The borrowing fork** for `stats_apply`, `neighbours` and `effect_tick`, and live `think` on the workers: none taken. `D-311` left the fork undecided (`D-330`).

## Adding a row

A row and its counter guard land with the system step that needs them (redo §5.8).

1. **Workload.** A bench benchmark under `examples/02_bench/src/<bench>.rs`, registered in `main.rs`, seeded from `seed`, with knobs, presets (`min` and `default` at least) and `bench:` counters that prove the workload; or a game row's script on hooks its game registers.
2. **Registry.** An entry in `scripts/perf-rows.json` at `workload_version` 1: package, folder, launch, resolution, warm-up, frames, repeats, `gpu`, owned metrics, guards. `just perf list` shows it; the bench's `every_registry_row_resolves_to_its_row` test checks a bench row's preset.
3. **Counter guard.** A test beside the row's game that builds it headless, asserts its workload, then checks a `CounterGuard` against its pin; a scripted row's can run the row's own script through `CounterGuard::measure_script`, as `play` does. Write the pin with `TUNGSTEN_GUARDS_WRITE=1` and run it twice.
4. **Smoke rows** for a bench's `min` and `default` in `scripts/smoke-examples.sh`, with their expected runs in `scripts/test-smoke-examples.sh`.
5. **Capture.** A valid `just perf run <row> --repeat 3` with matching digests; a GPU row with a draw or upload change gets a `counters` pin (`just perf counters --write`).
6. **Docs.** A section here. A change to an existing row's work bumps its `workload_version`.
