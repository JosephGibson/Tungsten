# Changelog

Records all notable project changes. Versioned entries preserve historical filenames and commands; use [the source index](docs/LLM_INDEX.md) for current locations. Plan status statements describe their release-time scope; later retirement does not imply every proposed step shipped. Earlier `docs/plans/Phase3.md` references now correspond to the [archived Phase 3 plan](docs/plans/archive/phase3.md).

Format reference: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.123.0] - 2026-12-16

Summary: Phase 8's end. 8.10, the kit debug pass, pins every kit recipe's state digest and fixes 57 of its 143 findings (`D-341`); 8.11, the kit perf pass, lands six exact items on those pins (`D-342`), and two off-roadmap passes ahead of 9.2 land ten more and then a column lease on the map workers with six physics levers, every one exact, taking the five sim rows under 16.7 ms at p50 (`D-344`–`D-349`). 8.4 refreshes 01 on Phase 8's systems: foes that see and walk by the kit's perception and walker, a satchel, and a cellar with a lamplighter's talk, quest and cutscene (`D-343`). 8.5 finishes the template with `tungsten new feature`, `new enemy` and `new status` and `tungsten engine` (`D-350`), and 8.6's proof completes 30 tasks over six genres, each genre accepted by the owner, closing Phase 8 (`D-351`). The kit's census stays at 81 components, 36 kinds and 233 shapes. Against 0.122.0 the release sitting reads 51 rows `ok` and three `new`, no owned metric regressed: `sim-fast`'s update p50 falls 117.9 → 15.6 ms and `e01-stress`'s frame 24.0 → 20.7. 01's save schema moves 41 → 43 and the template's stays at 5. Phase 9's 9.1, benchmarks part 2 and C1, is next.

### Added

- **State lines and recipe pins** (`D-341`, 8.10): core's `save::state_lines` and `state_digest`, every registered value of a World in its saved form; a pinned digest for each kit recipe, 855 pins over 385 tests (`TUNGSTEN_KIT_DIGESTS` unset, `write` or `off`; `TUNGSTEN_KIT_RECIPE_WORKERS` runs them on a forced pool); `sim::differential`'s 30 tests, a skip against its steps, a capture, a round trip through rows and the seeded draws after a load, 21 running and 9 ignored as known issues.
- **A column lease** (`D-347`): `workers::lease_map` lends a query's World columns by value to the map workers, written ones cut into owned chunks rejoined in index order, so every count gives the serial output, with `lease_len` and `lease_forks`; `effect_tick`, 01's `ball_look` and the sim pass's character tier run on it.
- **01's refresh** (`D-343`, 8.4): the kit walker's `set_goal`, `arrived`, `blocked`, `set_toward`, `set_heading`, `set_pace` and `hop.none`; minds on a platformer's walker, `go` setting its goal, and cover with no grid from the line to the threat; `AreasPlugin::origin` and `areas::leave` back to a game's own map; 01's foes on the kit's perception and walker and its tomes on interact, a satchel with drag and drop, a cellar through the ravine's cave mouth, the lamplighter's talk, fetch quest and intro cutscene, draught icons, the lamplighter and the keepsake drawn, and 01's family checks.
- **The scaffolds** (`D-350`, 8.5): `tungsten new feature`, `new enemy` and `new status` write a part and its test into the game in the current folder as one write set, a clashing name refused before any write; `tungsten engine` prints the root of the engine checkout a game builds, which the template's index opens with.
- **Explanations** (`D-351`, 8.6): a hit's explanation names its level curve (`PartOrigin::curve`) and its pierces (`HitRecord::pierced`); `tungsten asset add` prints each animation's frames, pace and end.
- **Rows and digests** (`D-342`): the benchmark rows `sim-work` and `fray`, owned metrics for the sim rows, state digests on the counter guards and at a bench run's end (`TUNGSTEN_BENCH_STATE=1`); core's `DataStamp` and `DataRegistry::stamp`.

### Changed

- **Source breaks**: `tungsten::areas::AreaChanged::to` is an `Option<String>`, `None` when `areas::leave` took the traveller out (`D-343`).
- **Kit and physics speed**, each item exact, the guards' state digests and every judged pair's capture digests equal: 8.11's `DataStamp` check of the sim's stat table, the reservations' place index, `stats_apply` by ID, a repeated `Order::sort`, `ability_tick` taking `Abilities` and a projectile round's reads once (`D-342`); the deep perf pass's quiet sim holders skipped by the effect ticker, `sim_pass` without per-event clones, `Stats`' known values inline at 64 bytes, reservations by entity slot, occupant sets, an effect-ID mask making `Effects` 96 bytes, a sim round's world reads once, slowed bands from a table and narrow slots of contact pairs only (`D-345`); the lease's `effect_tick`, `ball_look` and sim-pass tier, and six levers on the physics step's serial path (`D-347`, `D-348`, `D-349`). At the workers pass's close `stage.total` p50 read `sim` 18.52 → 12.10 ms, `sim-work` 20.72 → 14.45, `sim-front` 18.75 → 12.93, `sim-sweep` 18.56 → 11.97, `sim-fast` 17.09 → 16.21 and `e01-stress` 22.73 → 20.46, still over 16.7 ms, its pit at 16.7 ms near 10,430 balls.
- **The evaluation** (`D-350`, `D-351`): pass 3's five copy tasks `complete` on Claude Code 2.1.346, the weekly meter's gate and a copy-only setup; pass 4's 30 tasks, whole-file fixtures and a spend cap, 28 `complete`, and pass 5's two reruns `complete`; seams EV-67–EV-155; the records machine-local in `perf-runs/713g-eval/`.
- **The roadmap**: Phase 8 closed and Phase 9 entered Now; the deep perf pass and the workers and physics pass ran off-roadmap ahead of 9.2 on the owner's answers (`D-344`, `D-346`).
- **The release sitting** (`perf-runs/20261216T202558Z-sitting/`, machine-local): against 0.122.0 on `38a2e816`, 51 rows read `ok` and three `new`: `sim-work` and `fray`, new rows, and `items`, whose base fails the labels guard 8.11's gate tightened (`34bbdcaf`) on the label 8.10 fixed (`b6d2918e`), its `update` p50 0.142 → 0.144 ms without a verdict. No owned metric regressed. In both pairs `sim-fast`'s `stage.update` p50 reads 117.90 → 15.64 and 118.66 → 15.79 ms, `sim`'s 45.28 → 11.57 and 45.47 → 11.63 and `sim-sweep`'s p95 54.48 → 14.16 and 54.25 → 14.43; `e01-stress`'s `total` p50 24.01 → 20.71 and 23.97 → 20.67, `e01-pit`'s 15.27 → 13.44 and 15.29 → 13.45, `e01-shock`'s `total` p95 48.01 → 41.91 and 47.09 → 42.01; `physics`' `physics_step` p50 3.90 → 3.29 and 3.92 → 3.29 and `blast`'s 12.07 → 10.28 and 12.40 → 10.33; `boot`'s `first_frame` p50 142.4 → 133.2 and 143.4 → 131.9 ms. `e01-play`'s `total` p50 (2.44), the template's (1.39), `saves`' `save_snapshot` (4.96 → 4.93 and 4.93 → 4.90) and `gpu.scene` p50 (6.30) read `unchanged`. `blast`'s peak RSS, not an owned metric, reads 154,102 → 162,367 and 155,162 → 163,961 KiB, `regressed` in both pairs.
- **Records**: DESIGN's status and its sections on areas, the walker, the CLI and performance; the guide, `docs/levels.md`, `docs/assets.md` and the template's `AGENTS.md` take the proof's doc seams; known issues take 8.10's 47 parked findings, the passes' readings and the proof's rows; ROADMAP's Later takes 8.10's 36 unverified findings and the seams' lines; `docs/perf/benchmarks.md` takes the passes' readings and the levers left for 9.2. The plans are deleted, done.

### Fixed

- **The kit** (`D-341`): 57 of 8.10's verified findings, a commit each, in the sim (status spans, tags, bands, seeds, derived stats, spaces and their index, skips, catch-ups, hauls, storytellers, population rows, residents, kept uses, saved contributors), the story (quest turn-ins, the journal, tags conditions, dialogue, waits, cutscene skips and restores), items and shops, drops and interact; no interact prompt while the clock stops or a talk runs.
- **Areas**: an area's change is announced once the clock runs, and a travel keeps a cover a cutscene's fade left up.
- **The items UI**: a refused drop of a worn item leaves it worn.
- **The template**: the pause key waits out a running cutscene, before the story UI's skip (`D-350`).
- **01**: the dialogue's lines wrap, the satchel's icons centre, the cellar's view fits it, the cave mouth's bat keeps off, and its own screen files are in canonical form.
- **The CLI**: a feature's notes name what one with nothing to register drops, and a name a part's test binds already is refused with the advice to give a paired part a name of its own.
- **The perf runner**: a sitting rebuilds a stale base and runs both sides cold.

## [0.122.0] - 2026-12-08

Summary: Phase 8's middle. 8.2, shooter and AI systems, closes in three plans (`D-322`, `D-325`, `D-327`): navigation and perception, minds and squads, weapons and payloads. 8.14 adds NPC behaviour in two (`D-328`, `D-329`): crowds and patterns, then relations and encounters. 8.9's second part brings a living world to the simulation set (`D-330`), and 8.7, ARPG systems, closes in two (`D-331`, `D-332`): skills and passives, then item generation and monsters. 8.12 adds the isometric view (`D-333`) and 8.13 floors (`D-335`). 8.3 loads hand-made content: Aseprite files, derived maps and contracts (`D-336`, `D-337`). 8.16's two plans add generated content: family files, `tungsten asset build`, `lock` and `review`, and a toolkit a game carries, with its checks (`D-339`, `D-340`). 8.15, a workflow health pass, runs between them (`D-326`). The kit grows from 60 components, 23 kinds and 152 shapes to 81, 36 and 233. Against 0.121.0 the release sitting reads 31 rows `ok`, the 20 new rows `new` and one `regressed`, `gpu`'s `gpu.scene` p50 by 0.2 ms, a known issue. 01's save schema stays at 41 and the template's at 5. 8.10, the kit debug pass, is next.

### Added

- **Navigation** (`D-322`, 8.2): core's `cell_at`, `cell_centre` and `SpatialFilter::sees_*`; `NavGrids` built from the tiles by the journal, `find_path`'s A\* under `NavBudget`, flow fields and bodiless movers that sample them; the `navigator` (point, place, target and remembered goals, path or flow, repaths, `arrived`, saved) and `navigate`; the `door`, door links between rooms by places' `to`, and residents that walk them; the `walker`, a platform mover that hops, drops and leaps by casts.
- **Perception** (`D-322`): sight with smoke and the dark, hearing, memory and sharing, unsaved; `make_noise`, the `noise` action, `spotted` and `heard`.
- **Minds and squads** (`D-325`, 8.2): `smart_object` adverts (needs, a behaviour, places, `when`, spots) and `Reservations`; the `minds` kind and `mind` (considerations through curves, weights in context, inertia, `MindBudget`, `hold`, `rethink`); the `behaviours` kind; `explain_choice` and `ChoiceRecord`; the threat, `cover`, `flank` and `range`, cover points as adverts of one place; `squad` and `Squads` (telling, morale, the break), unsaved.
- **Weapons and payloads** (`D-327`, 8.2): the `volley` payload (`count`, `arc`, `spread`, `spin`, `fixed`, `pierce`), `direction: away` and recoil; `projectile_count`, `pierce`, `repeats`, `chain` and `fork` from the sheet; the `weapon` block (`bloom`, `burst`, `spin_up`, `charge` levels), reloads and the `reload` op; projectile families that pierce, fork and chain; `hit_stop` per entity and its action; `waves` that spawn groups and clear.
- **Crowds and patterns** (`D-328`, 8.14): `Neighbours`, one index a step that perception's sharing and hearing read; `AiDetail`'s bands by the view (opt-in) and `AiQueue`'s lanes under `AiBudget::cap`; the `pattern` component and `patterns` kind, context steering with 18 contributors, flocking and queueing among them, steered on the workers bit for bit; `explain_steer`; `surround`, `formation` and `Slots`; the `influence` kind. ORCA stays out.
- **Relations and encounters** (`D-329`, 8.14): the `factions` kind, `stance` and one `hostile` query over opinion, reputation and the matrix; `Who`, a tag filter with `stance`; saved opinions, the `opinion` action, condition and input; meetings on character adverts held on both sides, partner searches on the index; `attack_tokens` with pressure and steals; `threat_table`, `taunt` and `threat_level`; the `acts` kind, witnessed acts told once; `describe_agent` and the `agent` probe.
- **A living world** (`D-330`, 8.9's second part): needs-driven choices (`satisfaction`, `using` bounded by `hours`, advert stocks); priorities, stockpiles and hauling with saved cargo; food that spoils by world time; blueprints built by skill into tiles; the `storytellers` kind, paced by wealth and time; `population` rows, their generator and saves; abstract mode in skips and an area's catch-up from departures, on the workers; near and far tiers; the `sim` genre.
- **Skills and passives** (`D-331`, 8.7): `primary` stats and `per` lines; `projectile_speed`, `area` and `use_time` with a wind-up and a recovery from the sheet; the `supports` kind linked in `SkillState`; the `passive_trees` kind and saved `passives` with `allocate` and `refund`; `build::explain_stat` and `explain_hit`; opt-in `BuildPlugins`.
- **Item generation and monsters** (`D-332`, 8.7): `build::roll_item` and `ItemRoll`, saved whole, with drop levels, weights, affix names and the `roll_item` action; the `rarities` and `uniques` kinds; named handlers on five hooks (equip, use, hit, kill, chain); fixed levels and stat bases from curves; the `monster_rarities` kind and saved `monster_rarity`; an attack that reads its main-hand weapon; `build::explain_item`.
- **The isometric view** (`D-333`, 8.12): core's `Orientation`, set by a room's `orientation`, and the fixed 2:1 `to_view` and `to_ground` at extract; ground layers under the sprites and standing tiles sorted at their cell's centre; walls that fade or cut before a `ViewFocus`; lights, particles, the camera, controls, facing, eight-way clips and the cursor through the view; the `view` probe and overlay. Physics, navigation, AI and saves stay on the ground plane.
- **Floors** (`D-335`, 8.13): core's `Floor` and `Climb`, saved, and the `Floors` table of physics-layer copies per level; a room's `floors`, a link's `climb` and a rect's `cutaway`; floors drawn in bands, the focus floor's lights, roofs hidden; casts, movers, doors, hits, interactables, spawns, perception, neighbours and spaces kept to a floor; stairs and ladders; the `floors` probe and overlay marks.
- **Hand-made content** (`D-336`, `D-337`, 8.3): Aseprite files load as they are, each frame composed at load and tags as clips; sprite `boxes` beside the points, an Aseprite slice a point and a box; `normal_map` and `emissive_mask` recipes derived from the image at load and reload; an entry's `expect`, held by `tungsten check`; bodies and hit areas from sprite boxes, the kit's `points` and `at_point`; eight clips by prefix, the west side mirrored; `tungsten asset add`; the level editor through the isometric view and on floors.
- **Generated content's loop** (`D-339`, 8.16): family files in `tools/families/`; `tungsten asset build` (stamps, waves of builders over a staged copy, PNGs compared by pixels, adoption of equal files and entries, refusals before any write, `--check`); placeholders drawn to `expect`; `asset lock` and `unlock` on `tools/locks.json`; `asset review` with rounds, notes, scenes and `--serve`; the template's and 01's generators as families, 01's contracts as `expect` blocks.
- **Generated content's quality** (`D-340`, 8.16): `templates/basic/tools/toolkit/` on Python's standard library (`png`, `colour`, `shapes`, `canvas`, `noise`, `rig`, `trace`, `sheet`, `synth`), the template's builders and 03's and 01's generators on it, every byte as before; a family file's `checks`, ten of them, each miss on the review page with exit 1; each round's fresh-context look against `docs/art-rubric.md` and a game's `tools/direction.md`; one asset command at a time in a game (`target/tungsten/serial.lock`); `asset-session.py --review`.
- **Rows and sketches**: the benchmark rows `navigation`, `perception`, `minds`, `squads`, `bullets`, `volleys`, `crowd`, `surround`, `encounters`, the seven `sim` rows, `horde`, `loot`, `iso` and `floors`, each with its counter guard; a row's own seconds a frame in its run deadline; the fixtures' `watch`, `ledges`, `square`, `squads`, `range`, `cores`, `herd`, `market`, `colony`, `sanctum`, `barrow`, `crypt` and `house` sketches, the `town` scene and its isometric `town_iso`; the kit's recipes take the `ossuary` and the `tenement` on floors.

### Changed

- **Source breaks**: `SpriteEntry`'s and `SheetEntry`'s `normal_map` and `emissive_mask` are `MapSource`s, a file or a recipe, and both take `boxes` and `expect`; `ManifestError::InvalidAseprite`, `Cursor::Floor` and `SkipReason::Story` are new variants of exhaustive enums; `PrefabError::Component`'s source is boxed; `prefab_body`, `FrameLights::pack` and `spawn_particle_via` take new arguments (`D-333`, `D-335`, `D-337`).
- **The kit's sets and census**: each plan's plugins join `KitPlugins::set()`, `SimPlugins::set()` or the opt-in `BuildPlugins`, idle with nothing of their own in the World; the census, the saved censuses and the recipes run on them, 81 components, 36 kinds and 233 shapes.
- **Dependencies**: core reads Aseprite files through `miniz_oxide` 0.8 (`D-336`); `tungsten-cli` reads and writes PNG through the workspace's `image` 0.25, `png` alone, with its own SHA-256 (`D-338`); `serde_json` 1.0.157 for RUSTSEC-2026-0649, -0650 and -0659.
- **Workflow health** (`D-326`, 8.15): unused connectors and skills off, `MEMORY.md` capped at 8 KiB, a 400k compaction window, PreCompact, format and Stop hooks in `scripts/claude/`, tests on nextest with a `cargo test` fallback, `/code-review` before each code step.
- **The roadmap**: the isometric view and floors as 8.12 and 8.13 (`D-321`), NPC behaviour as 8.14 (`D-323`), workflow health as 8.15 (`D-324`) and tooling for generated content as 8.16 (`D-334`).
- **The release sitting** (`perf-runs/20261208T232545Z-sitting/`, machine-local): against 0.121.0 on `f9034a65`, 31 rows read `ok`, the 20 new rows `new` and `gpu` `regressed` on `gpu.scene` p50, 6.10 → 6.30 and 6.10 → 6.29 ms in both pairs, with its p95 and `gpu.render_span` `unchanged`; a uniform branch in the lit loops in place of the isometric rescale's `select` measured no change and was reverted (`perf-runs/20261209T004923Z-sitting/`), so the cost is recorded in known issues, unlocated. `e01-pit`'s `total` p50 reads 15.09 → 15.14 and 15.08 → 15.19 ms, `e01-stress`'s 23.86 → 23.82 and 23.88 → 23.85, `e01-play`'s 2.44 → 2.45 and 2.44 → 2.44, `e01-shock`'s `total` p95 46.54 → 46.59 and 47.21 → 47.15 and the template's 1.40 → 1.39; `physics`' `physics_step` p50 3.88 → 3.89, `saves`' `save_snapshot` 4.86 → 4.90 and `spread`'s `effect_tick` 1.04 → 1.08, `noisy` in one pair and `regressed` in the other, the row `ok`. `boot`'s `first_frame` p50 reads `improved`, 117.2 → 108.9 and 117.3 → 109.1 ms, but 0.121.0 read 94 ms as its own sitting's candidate, so the gap is the base side's and no speed-up.
- **Records**: DESIGN's status and its sections on each plan's systems; `docs/assets.md`, `docs/getting-started.md`, `docs/levels.md`, `docs/art-rubric.md`, `docs/perf/benchmarks.md` and the template's `AGENTS.md`; known issues take the plans' findings and follow-ups; ROADMAP's Later takes their open items. The plans are deleted, done.

### Fixed

- **Windows**: the tests' asset builder compares its folder canonically, the in-place reload test names the file as the registry does, `tungsten asset add`'s refusals name a staged map with `/` throughout, and the pair loop's chunk test holds the workers until the loop's own thread takes its first chunk, no longer a timing test.
- **The kit**: a resident's promotion reads its schedule only when it navigates; a space change settles its spaces first, and again while one lags.
- **The review**: rounds copy the game's direction file.

## [0.121.0] - 2026-11-30

Summary: Phase 8's first steps. 8.1, story systems, closes in three plans (`D-315`, `D-317`, `D-320`): conversations, quests and an interactor; items, an inventory and shops; cutscenes, travel between rooms and residents on schedules. 8.8's paper design adds simulation games, survival and colony, to what 1.0 promises (`D-316`), and 8.9's first part lands their foundations as an opt-in set, stats that move in world time and can be skipped (`D-319`). The UI takes a text field, a grid, item drags, images, tooltips and popups, the renderer a cone light. Against 0.120.0 the release sitting reads every game row `ok` and the five new rows `new`; one row reads `regressed`, `spread`'s `effect_tick` p50 by 0.06 to 0.09 ms, a known issue. 01's save schema stays at 41 and the template's at 5. 8.2, shooter and AI systems, is next.

### Added

- **Conditions and the interactor** (`D-315`, 8.1): `Condition`, a closed form of one key (`flag`, `counter`, `stat`, `tags`, `quest`, `all`, `any`, `not`), checked at load and read without allocating; an `interactor` focuses the nearest `interactable` in reach and draws its prompt, and a press sends the `interacted` cue event.
- **Conversations and barks** (`D-315`): the `speakers` and `dialogue` data kinds, a conversation run by calls (`talk`, `advance`, `choose`, `end`), the `dialogue` and `say` cue actions, and `tungsten::story::StoryUiPlugin`, which opens a game's `dialogue` screen file over a talk and reveals each line at its speaker's pace (`UiReveals`, no relayout); `save::on_restore` hooks.
- **Quests** (`D-315`): the `quests` kind, stages with objectives and rewards on a holder or the game, saved, the `quest` cue action and journal bindings for a game's screen file.
- **Typed text** (`D-315`): `RawInput::Text` records and a `text_field`, the eighth widget kind, also in screen files; both harnesses `type_text`.
- **Items and an inventory** (`D-317`, 8.1): the `item_bases` and `affixes` kinds and item instances checked at load; an `inventory` of cells and worn slots, saved, whose calls give, take, move and use items, a worn item one status apart from every other; ground items collected into bags and labelled by rarity; the `item` condition and the `give` and `take` actions. Rolling items stays 8.7's.
- **Shops** (`D-317`): the `shops` kind with stock, prices scaled by a counter and sales under what the shop charges, the `shop` action, and `tungsten::items::ItemsUiPlugin`'s inventory, shop and item-tooltip bindings.
- **Grid, drags, images, tooltips and popups** (`D-317`): `ui::Grid` tracks on the flex solver; a drag from a source to a drop target with a ghost of its image (`DragStarted`, `Dropped`, `DragCancelled`); screen files take `layout.columns` and `rows`, `drag` and `drop`, the `image` kind, bound text styles, a `tooltip` on any node and the `popup` action (`tungsten::screens::popup`).
- **Simulation foundations** (`D-319`, 8.9's first part): `SimPlugins::set()`, which a game adds beside the kit's set: world time on `SimClock` and a `calendar`; dynamic stats as closed-form spans with events, bands and derived values; sim statuses scaled by four holder-side factor stats; body plans, sites on hits and uses; seasons, weather and world stats; spaces with membership, occupant statuses and contributions; speeds, and a `skip` that leaves the world bit for bit as living the same hours does; `explain_rate`, `explain_skip` and the sim's script probes and actions.
- **Cutscenes** (`D-320`, 8.1's third plan): the `cutscenes` kind, up to 256 steps (camera, move, talk, say, fade, music, light, clock, wait, cue) on the game clock, with an input lock, `cutscene::play` and `skip`, the `cutscene` action, and the story UI's Cancel as the player's skip.
- **Areas and travel** (`D-320`): a room unloads into the saves' kept records and spawns again a slice at a time; area load and unload hooks; `take_entity` and `put_entity` move a saved entity whole; the `travel` action and `tungsten::areas::AreasPlugin`, opt-in, carry a traveller between rooms behind a `ScreenFade`.
- **The day and residents** (`D-320`): a calendar's `phases` send `PhaseBegan` and play a world cue at their hour; the `schedules` and `residents` kinds keep each resident live in its block's room while it is loaded, and as a saved row while it is not.
- **Cone lights** (`D-320`): `LightKind::Cone { radius, facing, spread }` in the point light's slot, turned by its holder's rotation and read on the CPU by `light_at`; a scene's `light` takes `"kind": "cone"`. No light is occluded.
- **Rows and sketches**: the benchmark rows `story`, `items`, `areas`, `cutscene` and `gpu-cones` with their counter guards, and the fixtures' `story`, `items`, `sim_night` and `harbour` scenes, each with a smoke row and a scripted demo.

### Changed

- **Source breaks**: `LightKind::Cone`, `ScreenAction::Popup` and `ReadAt::Event` are new variants of exhaustive enums; `PaintList::reveals` and `ScreenNames`' `image`, `popups`, `style` and `tooltips` are new public fields; `Stats::WELL_KNOWN` holds 16 names, `status_build`, `status_rate`, `status_duration` and `status_strength` among them (`D-315`, `D-317`, `D-319`, `D-320`).
- **The kit's sets and census**: the story, items and cutscene plugins join `KitPlugins::set()`, each idle with nothing of its own in the World; `SimPlugins::set()` stays apart; the census, the saved censuses and the recipes run on both sets, 60 components, 23 kinds and 152 shapes (`D-315`, `D-317`, `D-319`, `D-320`).
- **Stat IDs** (`D-319`): `StatId`, a hash of a stat's name, sits beside each name; the `stats` kind refuses two names with one ID.
- **Keybindings on a grid** (`D-317`): the template's keybindings screen and 01's copy lay out on one grid.
- **Example 01's pins**: its captures name the kit's new saved components, its schema unchanged, and its `play` guard rises 40 allocations and 6,295 B (`D-315`, `D-317`).
- **The roadmap**: simulation games are 1.0's sixth genre, 8.8 designing them and 8.9 building them (`D-316`, [the design](https://github.com/JosephGibson/Tungsten/blob/v0.121.0/docs/plans/sim-design.md)); two kit passes, a debug pass (8.10) and a perf pass (8.11), run before example 01's refresh (`D-318`).
- **The release sitting** (`perf-runs/20261130T045751Z-sitting/`, machine-local): against 0.120.0 on `1a463e41`, 26 rows read `ok`, `particles` after its rerun, `story`, `items`, `areas`, `cutscene` and `gpu-cones` read `new`, and `spread` read `regressed` on `effect_tick` and `update`: the tick read sim state and factor stats in a World with neither, which it now does only where the World holds them (`c31beafa`). The rows that run the tick re-sat there (`perf-runs/20261130T055931Z-sitting/`): `e01-pit`, `e01-stress`, `e01-shock`, `e01-play` and `template` read `ok`, and `spread`'s `update` p95 `unchanged` (3.97 → 4.04 and 3.95 → 4.04 ms) with its `effect_tick` p50 still `regressed` (1.016 → 1.078 and 0.996 → 1.086 ms), added work recorded in known issues for 8.11. In that sitting's first pair `e01-pit`'s `total` p50 reads 15.25 → 15.27 ms, `e01-stress`'s 24.02 → 24.00, `e01-play`'s 2.44 → 2.45, `e01-shock`'s `total` p95 47.38 → 47.78 and the template's 1.40 → 1.39; in the full sitting `physics`' `physics_step` p50 reads 3.97 → 3.97, `saves`' `save_snapshot` 4.93 → 4.96 and `gpu`'s `stage.render_encode` 1.92 → 1.90. `boot`'s `first_frame` p50 reads `improved`, 102.24 → 93.76 and 102.62 → 93.46 ms, but 0.120.0 read 94 ms as its own sitting's candidate, so the gap is the base side's and no speed-up.
- **Records**: DESIGN's status and its sections on the story systems, items and shops, the simulation foundations and cutscenes, the clock and areas; `docs/assets.md`, `docs/getting-started.md`, `docs/levels.md`, `docs/perf/benchmarks.md` and the template's `AGENTS.md`; known issues take the four plans' findings and follow-ups, `spread`'s residual and the `boot` row's base side; ROADMAP's Later takes their open items. The four plans are deleted, done.

## [0.120.0] - 2026-11-26

Summary: Phase 7's last steps and its close. 7.16, agent guidance, ships a `tungsten new` game an `AGENTS.md` that indexes the engine's files in Cargo's checkout (`D-312`); example 01 floats "Immune", strikes with its bowling ball and warms its staff light (`D-313`), and the template's boot splash draws on true black; then the two passes the owner set ahead of the close, the test audit and the QA pass (`D-314`), and Step 17, which carries Phase 7's 37 open rows into the roadmap redo's Phase 8 rows. The test audit cuts 98 low-value tests and merges 69 into 27 tables with no covered library line or region lost; the QA pass fixes 31 bugs and 15 doc comments, deletes the frozen 1.0 records and the plans archive and takes tracked Markdown from 10.8 to 3.9 MB. Against 0.119.0 the release sitting reads all 27 rows `ok` with no rerun, `boot`'s `first_frame` p50 105.0 → 94.4 ms `improved` in both pairs. 01's save schema stays at 41. Phase 8, Genres, is next.

### Added

- **Agent guidance in the template** (`D-312`, 7.16): a `tungsten new` game's `AGENTS.md` takes `## The engine's files`, an index of the engine's repository in Cargo's checkout at the pinned revision (found through `cargo metadata`'s `manifest_path`): the guide, the level and asset formats and every kit field at this version, each read a section at a time or by search. `just ctx` holds the file to 13,312 B and checks its paths (`D-183` amended), and `docs/agent-setup.md` says where a guidance fix lands. No skills, task guides, copied docs or client configuration ship.
- **Immune parts as cues** (`D-313`): the kit's `ImmunePart` is the `immune_part` cue event, with the `kind` and `periodic` filters and the part label; a type label's `text` floats words in the amount's place, one a window its repeats hold open, and its `offset` moves it off the event's point. Example 01 floats "Immune" where an immunity drops a part, under the damage numbers' option.
- **01's bowling strike** (`D-313`): the ball, tossed at 1,120 px/s, stuns an enemy it meets at 800 px/s or more for 0.6 s, a troll too, with a strike's crash (`bowling_strike`), and flies too fast for a troll to catch.
- **01's staff light** (`D-313`): a warm amber core in a golden halo that breathes in a slow two-second pulse, a soft second light, a flare as it kindles and a 0.7 s gutter in smoke when the mana runs out; its reach stays at 175.
- **`just history <path>`** (`D-314`): a deleted record at its last commit, read from the owner's `old-records` tag.

### Changed

- **The test audit**: 98 low-value tests cut (78 subsumed, 7 duplicates, 7 restating another, 4 testing a dependency, 2 tautologies), 69 merged into 27 tables, and 12 gap tests added for the saves' writer death, slot errors, area restores, the kit's saved requests, chemistry queues and ability forms. 5,363 → 5,235 test functions; library coverage 85.7 → 85.8 % of lines and 86.2 → 86.3 % of regions, no line or region the baseline covered lost; nextest's wall stays near 59 s, set by the slowest tests.
- **The QA pass's records** (`D-314`): the frozen 1.0 records (`docs/plans/1.0/`) and the plans archive (`docs/plans/archive/`) deleted ahead of the redo's 9.7, their last commit `2f0ffeb0`, every rule naming them updated and their citations read as notes; `just status` drops its frozen-record check. DESIGN, known issues, example 01's README and tools guide, the getting-started guide and the rules, guides and skills compressed: tracked Markdown 191 files and 10.8 MB → 49 files and 3.9 MB.
- **Phase 7's close** (Step 17): its 37 open rows carried by ID into the roadmap redo's §3 Phase 8 rows, the registers and records that cited its plan pointed at the redo or at the plan's last commit (`baaecc20`), and preflight's register check reading the redo's Phase 8 rows; `phase-8`, Genres, in ROADMAP's Now.
- **01's beetles and lava**: the beetle under the iron by the hollow's exit is off the map, which places thirty-five enemies, and lava throws a beetle whole, past its half fire resist.
- **The boot splash** draws on true black whatever the game's clear colour, in the template's shell and 01's.
- **01's sounds locked** (`D-223`): the accepted sounds in `tools/locks.json`.
- **The release sitting** (`perf-runs/20261127T004844Z-sitting/`, machine-local): against 0.119.0 on `48febc23`, the base rebuilt from its export, all 27 rows read `ok` with no rerun. `boot`'s `first_frame` p50 105.03 → 94.44 and 105.56 → 93.52 ms reads `improved` in both pairs; every other owned metric reads `unchanged` or `noisy`: `e01-pit`'s `total` p50 15.24 → 15.25 ms, `e01-stress`'s 23.94 → 23.92, `e01-play`'s 2.43 → 2.42, `e01-shock`'s `total` p95 47.25 → 47.49, the template's 1.39 → 1.39, `physics`' `physics_step` 3.96 → 3.97, `saves`' `save_snapshot` 4.94 → 4.89 and `gpu`'s `stage.render_encode` 1.96 → 1.93.
- **Records**: DESIGN's status (Phase 7 complete, Phase 8 in progress); known issues take the QA pass's ten deferred bugs and 7.16's two findings and drop the rows its fixes closed; ROADMAP's Later takes 7.16's follow-ups (task guides as skills, a `tungsten` verb for the engine checkout's paths, test failures that name their answer, 01's read path), the test audit's coverage recipe and a second QA slice for what the pass left unaudited. The missing-docs baseline lowers to core 864 and render 164. The plans are deleted, done.

### Fixed

- **Core** (the QA pass): a save made after the saves' writer dies supersedes the slot's staged save (`D-303`); a script assert compares integers past 2^53 exactly; a theme or Tiled colour with a digit that is not hex is refused; a sheet cut into more than `u32::MAX` frames is refused; a paint or erase `rect` far past the room fails its bounds check instead of exhausting memory, and a shape shifted past `i32` gives the same error; a `set` whose path creates its parent undoes byte for byte (`D-264`); a prefab's sprite hint lists every name `sprite_id` accepts.
- **Kit**: `KitTrace::clear` keeps the debug log's place; a blast's credit is checked as each hit is built, so a dead credit credits nobody; a stat line on `skill_level`, `cost` or `cooldown` that waits for the hit is refused at load instead of panicking where it lands; a level above its curve's top no longer panics a debug build; `Skill::with_damage` panics in its own name; a full-circle cone's rays cover distinct directions; a far pickup's magnet bin no longer overflows; a projectile whose hitbox is off hits nothing; a key burst with an unknown config evicts no live burst.
- **Render**: a kept world label takes its new outline and shadow; a text clip whose edge passes `i32::MAX` keeps its bounds; a light at a NaN position no longer pins the cap's ranking.
- **The umbrella**: `tungsten check` accepts a prefab on `engine_white` and refuses a manifest that declares a reserved sprite or material; a manifest reload no longer warns that the engine's own sprite and materials were removed; hot reload matches file extensions in any case; two captures of one frame at one path keep the file, and a second capture into a new folder makes it; a script's world `cursor` follows the camera's rotation; the HUD graph's guides under one unit tall no longer panic.
- **Examples**: 01's cascade drops its cached bin at a run's change, so a loaded run's first blast or steam reaches its bodies; 02's `rooms` refuses `paints` past the cave's paintable cells instead of hanging.
- **Fifteen doc comments** in core, the kit, the umbrella and the examples that documented a neighbour or a stale list.

## [0.119.0] - 2026-11-25

Summary: Phase 7's steps 7.14 and 7.15, the CPU and GPU performance passes, each closed by two plans (`D-294`–`D-297`), then four passes the owner set ahead of 7.16: the engine and kit performance pass and its proposals (`D-298`–`D-304`), the GPU foundation pass (`D-305`–`D-310`), the CPU threads and PGO pass (`D-311`) and the chemistry shock pass. The physics step's pure stages and a system's map fork on worker threads, bit for bit at every count; the frame is a declared graph over pooled targets, with fused post passes, a game's own post effects, an opt-in float scene and lights past 16 binned by screen tiles; saves write behind on a thread. Against 0.118.0 the release sitting reads `e01-pit`'s `total` p50 24.1 → 15.2 ms, `e01-stress`'s 37.9 → 23.9 and example 01's scene pass at 2160p 8.0–27.8 → 2.1–3.8 ms over its six areas; 25 rows read `ok`, `e01-shock` `new`, and `gpu`'s `stage.render_encode` p50 `regressed` beside a shorter scene pass and frame, the known issue 7.15 accepted. 01's save schema stays at 41; a World save writes format 2, which 0.118 cannot read, and 0.118's saves load. A profile-guided build missed the owner's 5 % gate and does not ship. 7.16, agent guidance, is next.

### Added

- **Worker threads** (`D-298`, `D-311`): `PhysicsWorkers` from `physics.workers` (0: half the logical CPUs, at most 6; 1: serial), on which the pair build's walks, an arrival round's search, the pair loop's narrow phase, consumed as its chunks finish, and a repair's walks and removal scan fork in fixed chunks laid out in index order; `tungsten_core::workers::map` and `workers::forks`, a system's map on a pool of its own (`SystemWorkers`); both in `App::run` only, so tests and guards run serially. `physics.worker_spin_ms` (`D-300`), 0 by default (`D-304`).
- **Saves written behind** (`D-303`): `SaveSlots::write_behind`, called by `App::run`, a save serialized and staged on the caller's thread and synced and renamed on the `tungsten-saves` thread; `load`, `list` and `delete` see the staged save at once.
- **World save format 2** (`D-295`): sixteen or more spawns of one area, prefab and set of saved components as a table, captures byte-equal; `save::expand_tables` for a migration that walks spawns; a slot's header read without its data.
- **A game's own post effects** (`D-308`): the manifest's `post_effects` section, a shader on the stock post prefix with a block of defaults; `PostEffectRegistry::pass`, `PostPass::Custom`, `Renderer::upload_post_effect`, timed as `post<N>_custom` and rebuilt on reload.
- **Render keys** (`D-301`, `D-307`, `D-309`, `D-310`): `render.hdr` (`off`, `rg11b10`, `rgba16f`), a float scene whose last pass dithers to 8 bits; `render.light_cap`, 1 to 256 lights a frame, a frame past 16 walking 32-pixel screen tiles from a compute pass (`light_tiles`; `render.light_tiles` off for the pixel test's control); `render.post_fuse`; `render.bloom_base` (`auto`, `half`, `quarter`; `TUNGSTEN_RENDER_BLOOM_BASE`).
- **Lights and sorting** (`D-296`, `D-297`): a light's `priority`, kept first past the cap, with 01's lantern on it; `SpriteBatch::solid` and `SpriteAlpha`, a sprite's alpha measured at its decode, for `gpu_depth`.
- **Perf rows and counters**: `e01-play`, 01's six areas in ordinary play over 1,200 frames, with its guard and the script freeze; `e01-shock`, a chain reaction through the burning pit; the headless extract control (`the_extract_headless`); chemistry's work a frame on the perf log (`chemistry:` taken, made, waiting, oldest, depth and the blasts' time).

### Changed

- **7.14, the CPU pass** (`D-294`, `D-295`): a query walks its shape's matches and skips archetypes with no rows, `has` answers through the archetype's slot, the sensor pass compares its pairs in visit order, the query index keeps its grid while its entries hold, chemistry's emissions find receivers by a cell table, the save capture drops its per-record waste, a clip's slot is kept in `AnimationState` (`frame_index` a `u32`), the default extract gives plain archetypes a row loop of their own and writes no sort key while a frame stays one class, and a prefab's runtime spawns save as a table. 01's pit guard 60,786 → 40,267 allocations and 60.8 → 5.1 MB; `saves`' `save_snapshot` p50 18.3 → 4.8 ms with its 12,000-spawn save 3.07 → 1.61 MB.
- **7.15, the GPU pass** (`D-296`, `D-297`): only the lights that can reach the view are packed, a lit fragment skips a light out of its reach and a quad's vertices mark the lights that cannot reach it; `gpu_depth` draws `cpu_stable`'s picture with its solid batches first, and example 01 draws on it with its backdrop marked and its strips clipped to the rows they draw. Example 01's scene pass at 2160p 8.0–27.8 → 2.1–3.7 ms over its six areas, its stills byte for byte the same; `gpu`'s lit path 1.74 → 0.83 ms.
- **The engine and kit performance pass and its proposals** (`D-298`–`D-304`): the pool above; warm starts kept by proxy index when bodies change (`D-299`); tile supports skipped, sleep passes bounded, two overwritten pair fills dropped and bouncing contacts listed; a counted effect's entry found by its slot and the counting pass's token kept on its holder; the extract's sort orders biased by the frame's lowest z; bloom's passes grouped, its pyramid started at a quarter above 1440 rows (`D-301`) and a vignette that ends the stack drawn in its composite (`D-302`, superseded by `D-307`). `e01-pit`'s `total` p50 22.66 → 16.52 ms and `e01-stress`'s 36.63 → 28.18 at the pass's close.
- **The GPU foundation pass** (`D-305`–`D-310`): the frame declared as a graph over pooled targets, deriving the swapchain's writer, loads, stores and the acquire's split, a texture freed 240 frames and four seconds after its last use; the surface's first full write loads with `DontCare`, the render crate's one `unsafe` call (`D-306`); a stack's last two stages drawn as one generated pass under 8-bit targets (`D-307`); a dither in light by the output curve's slope. Every frame pixel-identical where no new key is set; example 01 and the template keep HDR off and a cap of 16.
- **The CPU threads pass** (`D-311`): the systems' map with 01's fire and friction scans on it, the pair loop consuming the narrow phase as it runs, a repair's walks and its removal's scan forked. `e01-pit`'s `total` p50 16.42 → 15.14 ms, `e01-stress`'s 28.04 → 23.82 and its `fire_exposure` 3.30 → 1.51, every owned metric `unchanged` at one worker. A profile-guided build read `update` p50 −0.8 to −2.6 % against the owner's 5 % gate and is not shipped; the banded pair-grid fill and arrival's 128 were taken back out.
- **The chemistry shock pass**: a stimulus-free blast gathers the bodies with health, chemistry's grid sorts by save order over keys read once, in place where the world keeps no save order, and a game's stimulus is checked over its kinds' entries in place. `e01-shock`'s `chemistry` p95 99.27 → 2.51 ms and `total` p95 139.90 → 46.85, the rest of its frame the pile's physics; 01's cascade bin by sorted cells was taken back out at its floor.
- **The release sitting** (`perf-runs/20261125T085258Z-sitting/`, machine-local): against 0.118.0 on `687ffe24`, the base rebuilt from its export, 25 of 27 rows read `ok` with no rerun and `e01-shock` reads `new`. In both pairs `e01-pit`'s `total` p50 24.10 → 15.19 and 24.09 → 15.22 ms, p95 37.41 → 22.71; `e01-stress`'s p50 37.91 → 23.92 and 37.88 → 23.85, p95 45.04 → 27.38; `e01-play`'s p50 6.91 → 2.42; the template's 1.54 → 1.38; `physics`' `physics_step` p50 6.33 → 3.97; `saves`' `save_snapshot` p50 18.28 → 4.86; `boot`'s `first_frame` p50 102.7 → 94.7; `spread`'s `chemistry` p95 5.13 → 2.47; and the six areas' scene pass p50 8.0–27.8 → 2.1–3.8 ms, all `improved`. `gpu` reads `stage.render_encode` p50 1.674 → 1.952 and 1.670 → 1.926 ms `regressed`, its A/A `unchanged`, beside `gpu.scene` 6.94 → 6.02 and `total` 10.69 → 9.60, draws and uploads equal: within the bound of the known issue 7.15's second plan accepted, which records this sitting.
- **Records**: DESIGN, `docs/assets.md`, `docs/getting-started.md`, `docs/perf/benchmarks.md`, `docs/perf/profiling-workflow.md`, the render crate's `AGENTS.md`, 02's fixtures README and 01's README; the agent rules' thread list takes the physics and map workers and the saves' writer. Known issues take a replaced post shader's block past 256 bytes, `spread`'s `effect_tick` by code placement (accepted by the owner), the light skip on `gpu`'s encode, save tables and the depth sort's solid batches, and the shock pass's follow-ups; the closed rows dropped. ROADMAP's Later takes the passes' follow-ups (the map's own worker count, a borrowing fork over World columns, a perf row past 16 lights, a room's named post effect, 01's chain cap and merged blasts, a cached `stimulate`). The passes' plans are deleted, done.

### Removed

- **The render pass descriptions** (`D-305`): `tungsten_render::passes` (`PassDesc`, `TargetId`, `PresentPath`), `RenderTargetPool`, `SceneTarget` and `PresentSource`, the frame graph in their place; `lighting::cull_to_cap` and `LightingResources::new` take the cap (`D-310`).
- **01's frame-time test**, which the `e01-pit` row replaced.

### Fixed

- **Bloom's quarter-base threshold** times under its own label (`D-301`).
- **The physics pool's spin** stays off unless a game sets it (`D-304`).
- **The systems' map test** waits for a worker in its slow phase.

## [0.118.0] - 2026-11-21

Summary: the roadmap redo's Phase 7 step 7.13, example 01 on the new systems, run as eighteen plans (`D-271`–`D-293`): 01's elements on chemistry, its saves on the engine's World saves, its hits, foes, drops, casts, toys, sounds, geysers, lift and level parts on the kit and the engine, the template's shell and 01's copy on `tungsten::screens`, 01's art tools and whole big props, and a fresh-agent evaluation run before and after its fixes; the owner accepted 01, closing 7.13. 7.14, the CPU performance pass, is next. A perf gate before the cut took `e01-stress`'s `effect_tick` from 5.8 to 1.51 ms and its `fire_spread` 4.0 ms lower; against 0.117.0 the release sitting reads all 25 rows `ok`. 01's save moves from schema 24 to 41, which refuses every schema before 29, so 0.117's saves read as an older version's and never load; the template's stays at 5. The pre-release QA pass on 01 (2026-11-20) found nothing blocking: its tests, clippy, `just level-check` and its scripted tours in release and debug builds ran clean.

### Added

- **Chemistry builds** (`D-271`): a build's `per`, its amount over the receiver's stat, and `stimulate`, a game's own stimulus.
- **Save identities and checks** (`D-272`, `D-273`): `save::take_id`, `Saved::kept(id)` for an identity whose holder the game saves itself, `PreparedPrefab::saved` and `save_id`; `SaveOptions::capture_as`, what a capture and its references read; `save::check_world`, a restore's checks alone.
- **Dealt damage, blasts and impacts** (`D-276`, `D-277`): the kit's dealt damage and named hit preparations, a blast a game shapes and sets off from Rust, impact damage after the step, moving bodies as a projectile's walls and its own shape, pickups that fall and a magnet that draws bodies, a centred spawn at its prefab's scale; cue bursts under a budget (`burst`, `BurstBudget`, `at`, `offset`), a rule's `group` and the part label's step order.
- **Looks, holds and steering** (`D-278`, `D-279`): an overlay's plain `sprite`, `bob` and `flip: false`, a look's particles' `offset`, `character_animator`'s `hold`, `health_bar`'s `offset`, a bodiless prefab centred on its shapes; `Hold::centred`, `with_held_drop` and `carrier_of`; steering's `pace` and `on` and a mover's `steered_direction`; a projectile's `seconds` and wall `shape`, a hitbox's `credit: live`.
- **Conduction, facing and cooldowns** (`D-280`): `conduct_from` with a blast's hits, `Conducted` per jump, `stop_struck`, `past_gone` and chains saved by save ID; a facing read off a `LinearMotion`'s velocity; `Cooldown::set_left`.
- **Abilities and caps** (`D-281`, `D-282`): `AbilityReady`, an ability's ready edge; a clip set's `side: aim` and aim strips held from their frames; `admit_spawn` with `Admission::culled`, `cap_refuses`, the saved `cap_admitted` mark and `count_dead`; a cue rule's `ability` and `reason` lists and `at: aim`.
- **Sprite sizes and tweens** (`D-283`): `note_sprite_size`, `sprite_size` and `sprite_anchor` with no texture (`Harness::note_sprite_sizes`), a bodiless prefab centred by them; a tween's `with_channel_eased`, `channels()` and `with_despawn_at_end`.
- **Listeners, lifts and paths** (`D-285`, `D-286`): `CueListener::following_body`; a rider rule's `filter` and `two_way`; `PathFollower`'s `set_paused`, `turn_back`, `end` (`PathEnd`), `returning`, `points` and `speed`.
- **Named map objects** (`D-287`): `World::prepare_map_objects_named`.
- **Small additions** (`D-292`): `tungsten::core::Vec2` and `vec2`, `glam`'s re-exported; `TopDownMover::started` and `set_started`.
- **Example 01's big props** (`D-290`, `D-292`): props larger than a tile drawn and placed whole (`<name>_big`), the iron block whole with its brick and frost as two children; chambers in the level source.
- **The evaluation** (`D-291`, `D-293`): thirteen fresh headless agents' tasks in example 01 and a `tungsten new` copy, run before and after its fixes, every task `complete`, the friction rows 101 → 88 as 66 seams in phase 7's register with 26 doc fixes landed; the harness, local in `perf-runs/713g-eval/harness/`, for 8.5 and 8.6.

### Changed

- **Example 01 on the kit and the engine** (7.13a–7.13e): its targets' ailments, bodies' fire and cold, props, fuses, lava crust and hazards' douse as chemistry statuses and its endings as rules (`D-271`); its spell power, armour, orbs, foes' clips, tells, timers, looks, carry, flight and snowball, its blasts, shakes, impacts, bursts and damage numbers (`D-276`–`D-279`); its lightning, missile, tracers, shots' wall answers and black hole (`D-280`); its HUD's flashes as UI tracks, its spells' icons, gestures and poses as ability data and its seven caps the kit's (`D-281`, `D-282`); its art sizes, sweeps, beams, rings and pulses (`D-283`); its restated values read off its prefabs and data (`D-284`); its sounds on one registration and its jumps and landings the controller's cues (`D-285`); its world cues and its geysers on a timed machine (`D-286`); its lift the kit's two-way lift in prefab data, its toys' box and kill row on `WorldBounds` and `despawn_outside`, its gravity and particle budget in `tungsten.json` (`D-287`); its tree despawn, drawn clock, glows and emitters (`D-288`).
- **Example 01's saves** (`D-275`, schema 24 → 41): the player and the map's saved objects as patches over their fresh spawn, the run's spawns the World save's records, `check_world` before a three-pass restore. Schema 41 migrates 29 to 40 and refuses every older schema (`examples/01_platformer/src/save.rs`, `every_schema_before_the_engines_saves_is_refused`), so 0.117's saves (schema 24) read as an older version's in 0.118 and never load; their autosaves give way to the run's, oldest first.
- **The shell on `tungsten::screens`** (`D-289`): in the template and 01's copy, screen changes, the change of run, the confirm and toasts are the engine's; menu sounds, slider commits and the capture timeout the router's; the theme, reference height, floor, 75 % scale and HUD corner in `tungsten.json`'s `ui`; the options in `Settings`' game section, an older `options` file read once; Bloom, the focus mute, the display keys and game over's passes (`PostTail`) the engine's; 01's gameplay on `holds_clock`.
- **Example 01's art tools** (`D-290`): five copies on the helpers they copy and `art.clip` writing every clip record, outputs byte-equal; `just level-check` runs `tungsten check` between `--check` and the tests; the scenery and effects families locked again on the owner's acceptance.
- **The perf gate** (`perf-runs/20261120T192601Z-0118-perf/`, machine-local): the kit counts effects that only run down in place and keeps its counting pass off those that tick, keeps the impact record by entity index, unboxed, and an impact rule's names in the rule; 01's fire passes mark burning balls by index and hash cells by a multiply, its impact walks pass slow contacts unread, its flames leave buried balls' statuses unread, a block's frozen hits read iron's rows alone and an ice shell is culled by view before its tags. `e01-stress`'s `effect_tick` 5.8 → 1.51 ms a frame and `fire_spread` 4.0 ms lower, its `total` p50 38.7 → 37.8 ms against 0.117; the per-ball costs left are in known issues.
- **Example 01's pit pin**: 608 allocations and 3.0 MB lower with its map (`D-287`), 184 and 85,376 B with its level parts (`D-288`), 119 and 15,312 B with its shell (`D-289`), three GPU counter pins moved; a counter guard's rise needs a fix, its cause in the plan or in its commit's subject (`D-292`).
- **The release sitting** (`perf-runs/20261121T011258Z-sitting/`, machine-local): against 0.117.0 on `bbd57da4` all 25 rows read `ok` with no rerun; in both pairs `boot`'s `startup.first_frame` p50 and `e01-stress`'s `fire_spread`, `fire_exposure` and `body_impacts` p50 read `improved`, `spread`'s `effect_tick` p50 in one, and every `e01-pit` metric `unchanged`.
- **Records**: DESIGN, `docs/assets.md`, `docs/getting-started.md`, `docs/levels.md`, `docs/validation.md`, `docs/perf/benchmarks.md`, the template's `AGENTS.md` and 01's README and tools README, with the doc fixes the evaluations' agents tripped on; known issues take two captures on one frame, a named body's velocity through a restore's teleport, 01's loose props as the run's records, a query's empty archetypes, `level generate --into` outside the manifest's folder, the kit's ends at the frame's flush, the headless sprite hint, `place_player`'s doc, `engine_white` in `tungsten check` and the gate's per-ball costs, the fixed rows dropped. ROADMAP's Later takes 7.13's follow-ups (kit cones, places, held casts, throws and charges, a chemistry cap per stimulus, status looks past a count, lifts that hold, a modal screen's opener by key and the evaluations' kit and room additions among them). 7.13's plans are deleted, done.

### Removed

- **The kit's ailment ladders** (`D-271`): `damage_types`' ladders, their buckets, `ailment_threshold`, `ailment_feed` and `ailment_tick`, for statuses built with bands; the fixtures ported.
- **The shells' `confirm.rs` and `toast.rs`** (`D-289`), the engine's confirm and toasts in their place; 01's generator's `groups` and `spray_clips` (`D-290`).

### Fixed

- **The engine's confirm** closes on any first answer, its countdown naming its answer; `ui.theme` applies before the first frame's update; the router's menu sounds copy no name unheard (`D-289`).
- **The headless load** (`D-281`, `D-292`): `Harness::load_manifest` interns the manifest's sprite names and loads the physics names, tilesets and rooms before the prefabs, as the window does; a prefab's `sprite.asset_id` is checked at its load.
- **Chemistry's queue** saved in the run's order by save ID, as its load reads it, its dead entries kept dead (`D-274`).
- **The template's checkpoint** runs after the kit's trace (`D-292`).
- **Example 01** (`D-289`, `D-292`): a hazard's touch on the player at a save bites no sooner after the load; the title's stars keep their pace under a cover; status tints multiply into a creature's own; touches skip sensors; its dead state is gone and its run's resources are owned by its state; the shell's boot splash draws from the template's group.

## [0.117.0] - 2026-11-11

Summary: the roadmap redo's Phase 7 steps 7.18, camera rigs (`D-249`); 7.11, the template on the engine's settings, input, music and boot (`D-250`, `D-265`); 7.21, core hardening, fourteen physics and save fixes behind two seeded oracles (`D-251`–`D-263`); 7.12, rooms in our own format, seeded generation and an in-game level editor with the `tungsten level` command line (`D-264`, `D-266`–`D-268`); and a CPU pass ahead of 7.13 (`D-269`, `D-270`) that takes `e01-stress`'s `total` p95 from 63.9 to 45.3 ms and `e01-pit`'s from 47.8 to 36.1 against its base; against 0.116.0 the release sitting reads every row it can compare `ok`. CI's Linux job runs on `ubuntu-24.04` (`D-248`). 7.13 is next. The template's save moves to schema 5 and 01's stays at 24.

### Added

- **Camera rigs** (`D-249`): `CameraRig`s that follow (an offset, a dead zone, per-axis smoothing and a lead), stay fixed or follow a script, with bounds, a view height, a priority and a blend; the highest live rig wins, ties to the latest raised (`camera::raise`), and a switch blends from the last drawn view by the game time since it; core's `camera::update`; the shake a layer after the winning rig, times `shake_scale`; the kit's `camera_rig` and `camera_zone` components, the follow's aim and the `camera` cue action; the rigs' debug shapes and a `rigs` probe.
- **The engine under the template** (`D-250`): `Settings`' `game` section (`game::<T>()`, `set_game`), `bloom` and `mute_unfocused`; `input.json`'s action `labels`, bindings by device, `shipped` and `reset`; the harness's taps and audio log; typed script actions and tag hooks, the kit's `place` and `tagged`; `GameState::music`, music per state on the stack; the hit flash's material in the engine; the boot group's `hold`.
- **Seeded oracles** (7.21): a random-scene oracle for the physics step and seeded oracles for the World, command buffers and saves, in core's tests; the stopped findings' cases kept as ignored tests until their fixes.
- **Rooms** (`D-264`, `docs/levels.md`): room and tileset files at version 1, compiled to 7.8's terrain and listed in the manifest's `rooms` and `tilesets`; `World::spawn_room`, objects named `<room>.<id>`; `RoomCommand` batches with exact inverses and a `RoomJournal`; level rules for spawns, `support`, budgets, links and routes; live rooms patched on reload and by a script's `level` step; a prefab's `extends` variants; tiles drawn whole at their sprite's size; `tungsten.json`'s `physics` and `particles` sections; the bench's `rooms` row and guard.
- **Seeded generation** (`D-266`): `RoomGenerator`s registered by ID and run by `World::generate_rooms` from a seed and templates, rooms named `<prefix>_<local>` with their `Generation`; a save's generated areas kept as their seed and changes (`save::regenerate`), matched, migrated or refused at the restore; `tungsten check` and `level check` over many seeds; `TilemapRegistry::remove` and `World::remove_room`; a script's `generate` step; a prefab's `scale` and sprite `variants`; the bench's `generate` row and guard.
- **The level editor** (`D-267`, `D-268`): in-game on F10 where assets are watched, modal, with the game clock stopped (`Time::set_editing`); a panel with a button for every action, a click's effect drawn in the world before it lands, Pick, Mark, place, paint and erase in rectangle strokes, rename, set, override and link through a one-line prompt, and any registered room opened and put away (`World::despawn_room`); each edit checked, journaled and written to the room's file. A room object's `generator`, detached by a hand edit, and `World::author_rooms`, which regenerates a room around its author's objects; room redo (`World::redo_room_batch`).
- **`tungsten level`** (`D-264`, `D-266`–`D-268`): `new`, `apply` (from a file or stdin, `--redo`, `--dry-run`), `query`, `map`, `describe`, `check`, `render` and `generate` (behind `TUNGSTEN_GENERATE`, every file decided before any is written); help by verb; JSON Schemas for a batch and a script; room errors with a `reason` and the nearest name; a script's `redo` and its `room` and `editor` probes; `just template-check` takes a room through it.
- **The template** (`D-250`, `D-265`): a boot splash, a tungsten atom built as the load runs and held 2 s, drawn from one white disc (`tools/boot.py`); the sample on the kit's spawners, a flag and `holds_clock`; keybindings on the action map; its sound tools as one module (`tools/synth.py`) that 01 imports.
- **Benchmarks**: the `blast` and `e01-stress` rows, `blast`'s guard.
- **Tooling**: `just preflight <plan> [--step N]` lists the files outside a plan step's list that name what the step changes; the genre jam register (`docs/plans/genre-jam.md`).

### Changed

- **The camera** (`D-249`): `CameraState` is the camera's output alone, never read back; the template's camera a rig on the player's prefab, its screen shake setting the camera's shake scale; 01's level and title cameras rigs in data.
- **Collision events** (`D-270`): a pair sends one event a step, in the first substep its contact penetrates or at the safety net's clamp, with that substep's normal, penetration, speed and tile, where it sent one a substep; order kept, about a quarter of the events.
- **The CPU pass** (`D-269`, `D-270`, `perf-runs/20261110-cpu-stress/`): the arrival pass's search and sort cut, the pair grid walked by cell runs, warm starts seeded by proxy index, the support record compared without a whole sort, a step's events handed to their queue in one append, `TypeId` keys hashed by a pass-through hasher, and the kit's effect definitions, sprite clips and chemistry queue probes and tile lookups resolved once; `e01-stress`'s `total` p95 63.9 → 45.3 ms and `e01-pit`'s 47.8 → 36.1 against the pass's base.
- **The release sitting** (`perf-runs/20261111T174332Z-sitting/`, machine-local): against 0.116.0 all 21 rows both trees run read `ok` with no rerun, and `rooms`, `generate`, `blast` and `e01-stress`, new in this release, read `new`; in both pairs `terrain`'s and `friction`'s `physics_step` p50 and p95 and `update` p95, `spread`'s `chemistry` and `effect_tick` p50 and p95 and `update` p95, `e01-pit`'s `total`, `update` and `physics_step` p50 and `boot`'s `startup.first_frame` p50 read `improved`, and `e01-pit`'s `total` p95 `unchanged`.
- **Split references** (`D-257`): a key split between a loaded area and a kept one loads in two calls, each in saved order, the resolved ones at the restore and the waiting ones at the entry.
- **The template's sample**: its fallen enemies' timers kept by the kit's spawners, at save schema 5, which reads schema 4 as an older version's; music per state on the stack.
- **CI** (`D-248`): the Linux job on `ubuntu-24.04`, the release build's image, not `ubuntu-latest`, whose 26.04 uutils `date` broke the script tests.
- **Records**: DESIGN, the LLM index, a new levels guide (`docs/levels.md`), `docs/getting-started.md`, `docs/assets.md`, `docs/validation.md`, `docs/perf/benchmarks.md` (the `blast`, `e01-stress`, `rooms` and `generate` rows), the template's `AGENTS.md`, README and tools README, 01's README and tools README, and known issues: 7.21's eight stopped findings, what the level editor pass leaves, the level format's and generation's follow-ups and the template pass's confirm, theme and menu-sound findings; the fixed rows dropped. ROADMAP's Later takes the level format's, generation's and the level editor's follow-ups, rigs past 7.18's, record and replay of play, a Windows icon from the splash, mipmaps for minified sprites and the CPU pass's physics follow-ups (a worker pool, a wider arrival clamp, a kept pair list, a soft step and a wake by reach). 7.11's shell steps moved to 7.13; the plans of 7.18, 7.11, 7.21, 7.12's three, the editor pass and the CPU pass are deleted, done.

### Removed

- **`CameraMode`** and `CameraController`'s `mode`, `bounds`, `dead_zone_size`, `smoothing_factor`, `zoom_multiplier` and its record and resolve methods, replaced by rigs (`D-249`).

### Fixed

- **Physics** (7.21): a fast body's pair box past 64 cells takes an oversize path (`D-251`); the safety net leaves a hit ending within the slop to the next contact (`D-252`); kinematic bodies in the support record, so one that goes wakes its sleepers (`D-254`); a circle at an open slope corner meets the rounded vertex (`D-255`); a body's mass capped at 1e12 (`D-256`); a static body's velocity moves nothing (`D-258`); touching static boxes and maps placed edge to edge mask their shared faces (`D-259`, `D-260`); a pair budget takes its own gravity scale (`D-261`); a body gravity pulls with nothing under it stays awake (`D-262`); a spinner's angle wraps into one turn (`D-263`).
- **Saves** (7.21): a restore leaves a resting body within the resting band (`D-253`); a restore names no save state when the save names nothing; a named entity's references load onto its saved form.
- **F9 and F11** (`D-250`): vsync and fullscreen write and save `Settings`.
- **The smoke script** (`D-248`): rows timed by `EPOCHREALTIME`, not `date`.

## [0.116.0] - 2026-11-06

Summary: the roadmap redo's Phase 7 step 7.10, the kit pass: stats and hits (`D-238`), pushes and riders (`D-239`), statuses, the light at a point and chemistry (`D-240`, `D-241`), looks and cues with named game cue events (`D-242`, `D-243`), abilities, their payloads, caps and the five genre tags (`D-244`, `D-245`), and clips, facing, the lifecycle, looks by tag and a health bar (`D-246`, `D-247`); a pass over the debug views; session tiers past art and sound (`D-237`). 7.18 is next. 01's save moves to schema 24 and the template's stays at 4.

### Added

- **Stats and hits** (`D-238`, `tungsten_kit`): stat lines scoped by `with`, `while` and `against` and read in a context, `crit_chance`, `crit_multiplier` and `damage_taken` well known; `WorldSources`; a hit's context, state and side read by the defender's `damage_taken` and resist lines, resist floors before penetration and none on periodic hits; an open crit drawn at the resolve from the source's stats; skill sheets on abilities with a `Delivery` snapshot; conversion and extra damage at use, with history; `KitExplain` why-records of a sheet and a hit; the damage-number label's `merge`, `ticks` and `crit`.
- **Pushes and riders** (`D-239`): core's `apply_impulse` and `apply_radial_impulse`, a kinematic body's mass and its push record by contact begins (`take_push`); the platformer controller's slope and slide limits, a drop through one-way edges, its filter layers in data, pushes by bodies, a plough, a cast carry and a push-out of moving platforms (`crushed`); `TopDownMover::push`, stacking knockback and a steering that drives a mover.
- **Statuses and the light at a point** (`D-240`): an effect with an `intensity` is a status, built by a request's amount times its `status_effect`, worn by its `decay` and granting `bands`, its curve reading the intensity; a `fuel` stat burnt while it runs; `EffectRequest::with_lines`; core's `light_at` and `light_level`, the lit shader's terms read on the CPU.
- **Chemistry** (`D-241`, `tungsten_kit::chemistry`): the `interactions` kind, a stimulus (a damage type or a declared tag, the kit's `stimulus.impact`, `stimulus.light` and `stimulus.blast`) answered by the most specific rule alone; `Chemistry`'s saved queue, one entry per stimulus and receiver, capped at 256 a run and bounded at 16,384 and 8 deep; the outputs `build`, `apply`, `remove`, `consume`, `damage`, `spawn`, `emit`, `set_tile`, `become`, `blast` and `handler`; spread by `emit`, impacts by closing speed and light every 0.25 s; statuses on material tile cells and `set_tile` with a revert; core's `replace_prefab`, which hands on a save identity; the bench's `spread` row.
- **Looks and cues** (`D-242`, `D-243`): cue rule filters (`periodic`, `amount`, `flags`, `effect`, `fresh`, `ended`, `absorbed`) and limits (`min_interval`, `cap`); a following, panning `CueListener`, `loop` and `stop` on one voice per sound, a shake's falloff and `SoundOnEvent::with_point`; the `world_cues` kind (`WorldCue`); `HitFlash`'s interval and shield colour with `Damaged::absorbed`; core's named sprite points and `sprite_point`; status looks (a tint, an overlay clip, a glow, particles at a point, a light and a sound loop) as plain entities; a game's events brought in by name (`CuesOnEvent::with_names`, `CueEvent::named`) and the platformer controller's `jumped`, `air_jumped`, `jump_refused` and `landed` at its feet, sent only when named.
- **Abilities, payloads and caps** (`D-244`, `D-245`): a `held` trigger, `direction: movement` and `Abilities::refill_left`; `ability_refused` with its `reason`, `ability_ready`, `ability_held` and `ability_released`, sent only when named; spawns by their centre with their acceleration kept and a `lob` onto `Aim::point`; the `cone` and `conduct` payloads; a projectile's `end` blast through chemistry; a `cap` on a prefab group's live instances, past which the oldest end (`culled`) or the spawn is refused; the `place` payload, set down at the aim's point and refused before the spend as `no_target`, `no_room` or `capped`.
- **The genre tags** (`D-244`): the five genres as the recipe fixtures' folders (`shmup` renamed `shooter`, `grid` `rpg`, a new `arpg` with its first recipes), each component claiming exactly its fixtures' genres; the kit recipes' hash moved to `0xa2de_8a8e_2368_07d3`.
- **Clips, facing and the lifecycle** (`D-246`): one-shot clips (`CharacterAnimator::play`, the `clip` action), clip rules, aim sets and an ability's `icon` and `clip`; `Facing::face`, `face_toward`, a mirrored turn and hit shapes by facing; `KitDebug`'s `shapes`, `trace` and key; `disarm`, `on` switches, a lethal `kill` and a lifetime's `blink`; a spawner's `alive` and `first` (`spawned`), `WorldBounds` and `despawn_outside`'s `world` and `kill`; `StateMachinePlugin::after` and `starting_at`; a path's `wait` and `rider` (`arrived`, `departed`); a carry (`carry`, `Hold`, `carried_by`, `release`).
- **Looks by tag and the health bar** (`D-247`): `Looks` and `TagLook` show a look's tint, overlay, glow and particles while an entity's tags pass a filter, whole or growing over `grow` seconds, mirrored as the holder is drawn or by its facing's side; `look_overlay`'s `scale` by the share; `HealthBar`, a back and a fill at the holder's health share; both plugins in `KitPlugins`; core's `World::has_any`, a presence read that keeps no query shape, so a World with no holder runs no new query.
- **The systems overlay** (F2): a flat view by frame total and a pause.

### Changed

- **The debug views** (the debug pass): on the UI pass's keys and widgets (`D-235`); the HUD's rows in aligned two-tone columns, each time before its name, the GPU's render time beside the CPU's in the fps row and no glyph count; heavier stripes and rules and a tidier console controls line; the frame's system timing names reused, so the timing path allocates nothing once warm, and `HudActiveState` written only on a change; the views' closed and idle-open frames pinned by the `views-closed` and `views-open` counter guards.
- **Example 01**: its crit, blast share and difficulty on the kit's rules (`D-238`), at save schema 24, which gives a player saved without stats a fresh run's; the double jump's cue event renamed `double_jumped`, `air_jumped` being the kit's (`D-243`). Its other kit sites moved to 7.13.
- **Session tiers** (`D-237`, `docs/operating-rules.md`): 9.1's budgets and 9.3's stability policy at Opus 5.5 max, §8's evaluation agents at xhigh at every checkpoint, every other session at xhigh.
- **The release sitting** (`perf-runs/20261106T075038Z-sitting/`, machine-local): against 0.115.0 all 20 rows both trees run read `ok`, `gpu` after its one rerun, and `spread`, new in this release, reads `new`; `boot`'s `startup.first_frame` p50 reads `improved` in both pairs.
- **Records**: DESIGN, the LLM index, `docs/assets.md`, `docs/getting-started.md`, `docs/perf/benchmarks.md` (the `spread` row, the views' guards), 01's README, the template's `AGENTS.md`, and known issues: the debug dock's padding, a tile floor's impact stimulating each spanned cell, a status look's emitter a frame behind, an evicted loop voice, a restore keeping loops, the debug pass's open costs and the harness's sprite interning; the masked-vertex slope cast's row dropped, fixed. The Phase 7 plan moves the kit's 01 sites to 7.13 and the template's to 7.11; ROADMAP's Later takes the systems overlay's sorting, filter, run counts, shares, log button and idle fold, and 7.10's deferred kit lines. The debug-pass plan and 7.10's ten plans are deleted, done.

### Fixed

- **Slope casts** (`D-239`, `core/physics/step/slope.rs`): a box whose path runs through a slope cell's masked vertex enters through the exposed face.
- **The debug views** (the debug pass): UI bounds (F5) outline only what each clip shows, building their list only while on; a reopened HUD starts its graph and averages afresh; a paused console keeps its rows as its ring turns; the entity inspector picks a sprite where its anchor and parallax draw it; the physics overlay's (F1) outlines keep a fixed width on screen.

## [0.115.0] - 2026-11-02

Summary: the roadmap redo's Phase 7 steps 7.17 and 7.20: the UI pass, with widget keys, named text styles with outlines and shadows, the shell's builders in core, modal screens and the UI's configuration (`D-235`), and screens as data, screen files bound to the game's names, with the template's pause, game over, settings and title as files (`D-236`); a physics review's fixes and the physics tail pass, with the contact record left to the game (`D-233`) and contact wakes repaired (`D-234`); and `just release minor` waiting for CI to pass on HEAD (`D-232`). 7.10, the kit pass, is next. 01's save stays at schema 23 and the template's at 4.

### Added

- **Widget keys and in-place styles** (`D-235`, `tungsten_core::ui`): `UiKey`, a 64-bit FNV-1a hash of a name, so a Rust constant and a data file name one key, on widgets and their activation, focus and value events, found by `UiTree::find_key`; styles edited in place (`edit_layout`, `edit_overrides`); a bare `group` panel that paints only its own overrides; `UiTree::plain_text`.
- **Named text styles** (`D-235`, `docs/assets.md`): a theme file's `text_styles`, which a node takes by `set_text_style` and which alone carry an `outline`, a `shadow` (copies of the text painted under it) and a `shrink` that keeps a label to one line; the file's `sizes` (`widgets::size`), the menu's `focus`, `activate` and `back` sounds, and the `scrim` and `raised` tokens, any colour naming a token.
- **`ui::widgets`** (`D-235`, `tungsten_core::ui::widgets`): the shell's tree-only builders in core: the modal screen card, text in named styles, buttons and setting rows named by their captions, the tab rail, the prompt row, `Menu`, a meter and a radial fill.
- **Routing, tracks and roots** (`D-235`): `ValueCommitted` once a slider's drag ends, timed captures (`capture_next_input_for`) and short binding labels, a root cancelled by its control keyed `back`, the theme's menu sounds played at the end of `ui_route`, and `input::pressed` on the routed input; tracks on the game clock, chained; roots snapped to whole pixels or anchored to a world point; the pointer sprite painted last while shown.
- **The state stack** (`D-235`): a reset under one transition, the game clock held under a covering state that asks (`holds_clock`), and a state's own resources removed at its exit.
- **Modal screens** (`D-235`, `tungsten::screens`): opt-in by `ScreensPlugin`, which adds no system: modal screens slide on and off the stack one change at a time, with a confirm, toasts above every screen and screens opened by name. `tungsten.json`'s `ui` sets the starting theme, the reference height, the floor, the default scale, the HUD's corner and a cursor sprite.
- **`UiHarness` queries** (`D-235`): controls found from the front, `assert_fits` and the tree dumped as JSON; the `idle-screen` guard holds a still screen to no root laid out.
- **Screen files** (`D-236`, `tungsten_core::ui::screen_file`, `screen_build`, `docs/assets.md`): one JSON object in the manifest's `ui_screens` at version 1, a tree of `ui::widgets`' kinds whose nodes carry a key, a layout, overrides and a named text style, their text literal or bound; the game names its bindings, row providers, mounts and actions in `UiBindings`; `screen_build::build` records a root in `UiScreens`, `refresh` writes the bindings compare-on-write, never over the control the router captured, and `reload` rebuilds an edited file's open screens under their roots, keeping focus by key; `ScreenFile::to_canonical` is the form a repository keeps.
- **Data screens** (`D-236`): `tungsten::screens::open` opens a file as a `DataScreen` that runs the `pop`, `push`, `action` and `setting` actions, one event per control kind; `ModalScreen::adopt`.
- **The command line's screens** (`D-236`, `tools/cli`): `tungsten check` holds a screen file's names to the game's; `describe` lists the screens and the names they may use, its JSON at version 2; a script's `screen` step and `tungsten render --screen` open one; `tungsten schema ui_screen` and `ui_theme` print the formats' JSON Schemas (draft 2020-12) for an editor.

### Changed

- **The template's shell** (`D-235`, `D-236`): built from `ui::widgets`, its spacing, sizes and text styles read from its theme file, each control handled by its key; pause, game over, settings and title are screen files in `assets/ui/screens/`, their states keeping the shell's change machine until 7.11 (2,462 lines). The sample builds its HUD from `ui::widgets` and calls `shell::enter`, no longer the shell's `theme` and `widgets`; 01's shell copy holds the screen files byte for byte. `docs/getting-started.md` and the template's `AGENTS.md` follow.
- **Contact events are the game's** (`D-233`): `PhysicsPlugin` registers `CollisionEvent`, `SensorEntered` and `SensorExited` and leaves `ContactBegan` and `ContactEnded` to the game, so the contact record runs only once a game registers either; at 0.114 it cost `e01-pit` 18 of `physics_step`'s 42.7 ms p50.
- **Contact wakes** (`D-234`): a body a contact wakes is repaired into the pair list with the tripped proxies, the quarter rule counting the union, instead of a rebuild; pair order after a mid-frame wake changes.
- **Physics cost** (the physics review and the physics tail pass): the sleep diff reuses last frame's sorted supports, the safety net skips its walk when few statics meet the box, a slope's normal is placed among the axes by its quadrant, the same-round arrival pair search runs after the cheap cuts, and the pair build's and repair's candidates are tested against bounds kept beside the pair boxes in one lane-wise compare. Against 0.114.0 the release sitting (`perf-runs/20261102T202624Z-sitting/`) reads all 20 rows `ok`, `e01-pit`'s total p95 61.9 → 36.3 ms and `physics_step` p50 42.8 → 22.8 ms, and `physics_step` p50 `improved` in `physics`, `physics-sparse`, `terrain`, `friction` and `slopes`.
- **Releases** (`D-232`, `scripts/release.py`): `just release minor` waits for `ci.yml`'s run on HEAD, the pushed branch tip, and refuses one that didn't pass, naming the cause. `release.yml` builds each target and CPU level in a job of its own, gathers a target's builds and refuses a missing level, checks that the tag still names the built commit before publishing and bounds apt; its rehearsal (`v0.0.0-test.20261101.g91a59ab`, run 41294119363) took 16.3 min by step times against 0.114.0's 22.5.
- **CI** (`ci.yml`): every check runs and reports past a failing one, installs are bounded and pull requests save no caches. A trial linking the Windows tests with rust-lld was reverted: its warm compile sat inside link.exe's run-to-run spread.
- **Records**: DESIGN, the LLM index, `docs/assets.md`, `docs/getting-started.md`, `docs/perf/benchmarks.md` (the `idle-screen` guard; contact wakes closed; the pair grid's walk, 01's collision-event readers and `CollisionEvent`'s layout open), the operating rules, validation and release guides (`D-232`), `SpatialGrid`'s dense-id contract, and known issues: a P1 priority, the physics review's 19 rows (2 P1: a fast body's pair box growing with the square of its speed, and the safety net stopping a fast body dead along a static face; 8 P2; 9 P3), the UI pass's follow-ups for 7.11, two rows on screen reloads, the CI audit's open checks, Windows CI's critical path, two tags without a release and a sitting's stale base; the contact queues' and the label width's rows dropped, fixed. The Phase 7 plan moves the shell's screens to 7.11 with 11 rows; ROADMAP's Later takes the rest of the screens' agent surface and a counter guard that sees physics work. The physics tail, UI pass and screens-as-data plans are deleted, done.

### Fixed

- **The physics review** (2026-11-01, `perf-runs/20261101-physics-review/`, machine-local): a slope vertex contact has a finite normal at distance 0; the safety net passes a sweep that starts touching; a tile's slope is folded into the map fingerprint; a late-woken sleeper keeps its resting contacts in the record; a slope's face reads exactly on wide and tall cells; a box's slope contact skips a zero-length sum edge; the tiles are restamped when a new materials resource arrives, the cache comparing materials bit for bit; friction and rolling stay bounded at 0 where an overflow meets 0; casts' entry quadratic keeps a far circle's surface; a box cast finds its slope point in the cell's own frame; `free_spot` counts a collider without a body as a solid; a flat box picks its sides by the cone at a doubled vertex; a same-round arrival pair is skipped only when it was built; a pair of two static sides ends once they stop overlapping.
- **Masses and restitutions**: `RigidBody::with_mass` panics on a mass of 0 or below, NaN, infinite or subnormal, as the `rigid_body` loader refuses one, where it gave a dynamic body an inverse of 0 that fell through statics and tiles, or an infinite one; `with_restitution` panics on one that is not finite.
- **Labels** (`core/ui/layout/taffy.rs`): a label commits its text at the width it measured, so its last word no longer wraps onto a line its box does not hold when the glyph advances are not exact in f32.
- **The bench's `boot` guard** pins its allocations, not its bytes, which carry the checkout's path.
- **Example 01**: the haze over the stone cleared, the geysers' sounds quieter and their plume frayed, the scenery and sounds families locked again on the new files (`D-223`).

## [0.114.0] - 2026-11-01

Summary: the roadmap redo's Phase 7 steps 7.8 and 7.9: runtime terrain, with tiles edited in place, auto-tiled and one-way (`D-228`), and physics on it, with friction, rolling circles, contact and sensor events, predicate casts and slope tiles (`D-229`); saves of many areas, the World saved by name per area (`D-230`); and boot loading in slices, with sprite sheets, sound reload and the small seams 7.5's register named (`D-231`). 7.17, the UI pass, is next. 01's save stays at schema 23; the template's moves to 4.

### Added

- **Runtime terrain** (`D-228`, `tungsten_core::assets::tilemap`, `assets::terrain`, `physics/step/outline.rs`): tileset properties `material`, `health`, `broken`, `one_way`, the auto-tile `style`, `mask` and `weight`, and a collision layer's `layers` and `mask`; `TilemapRegistry::set_tile` and `damage_tile` edit a map in place through a journal that `cursor` and `changes_since` read back; brushes auto-tile by their open sides; the solid region is traced per 16 × 16 chunk and re-traced around written cells, contacts staying on the cells and casts meeting the runs; one-way edges are solid from above; `SpatialHit::tile` and `layers` name what a cast met; the physics overlay draws the outline.
- **Physics on the terrain** (`D-229`): the manifests' `physics_layers` and `physics_materials`, with `rigid_body` naming its layers and a `material`; Coulomb friction (0 by default), a kinematic platform carrying what rides it; opt-in rolling circles (`RigidBody::rolls`, `Spin`); `ContactBegan` and `ContactEnded` with closing speeds and a tile's cell; `SensorExited` and swept sensors; `cast_ray_where` and `cast_shape_where`, which pass the hits a predicate refuses; 45° and 2:1 slope tiles in contacts, the safety net and queries; `RigidBody::gravity_scale`, `physics::teleport`, `Collider::world_box` and `Shape::distance`.
- **Saves of many areas** (`D-230`, `tungsten_core::save`): `save::name` gives an entity a `SaveId` in an area, and a saved source's spawns take one at the flush; `SaveRegistry` (`register_saved`, `register_saved_resource`, `register_saved_with` for versions, migration steps, saved forms and reference codecs), filled by physics, the app and the kit (28 of its 45 components, its RNG, counters, flags and request queues); `capture_world` writes a `WorldSave` of patches over each named entity's fresh spawn, spawns whole, gone names, tile edits and resources, byte-equal across two captures; `restore_world` checks everything first, resolves references by save ID and sets bodies out of solids at `physics::free_spot`; kept areas, `World::spawn_area` and `enter_area`; `SaveData::migrate_step`, `SaveSlots::save_stamped` and `TilemapRegistry::revert`.
- **Boot loading** (`D-231`, `LoadPlan`): the manifest loads in 12 ms slices behind a boot view drawn between them (`App::set_boot_view`), a manifest `boot` group (`logo`, `bar`, `font`) first; one `startup:` line under `TUNGSTEN_PERF_LOG` and a `startup` script probe; `tungsten.json`'s `assets.manifest` and `assets.hot_reload`.
- **Assets and audio** (`D-231`): a `sheets` manifest section cuts one file into frames, and a sprite's `anchor` is the point drawn at its entity; an edited sound file reloads, the audio restarting as after a lost device; `Pan`, `SetVoicePan`, `DuckBus` and `audio::play` by manifest ID.
- **Animation, particles and sprites** (`D-231`): a clip's speed, a despawn at a one-shot's end and frame sounds; a particle config's `z_order`, `clip`, `stretch`, `stop`, `attractor` and `start_color`, an emitter's `rate_scale`, `direction` and `paused`, and a state's exit taking its emitters' particles; `SpriteFlip`, `Unlit`, lit sprites that flash and `TweenChannel::LightIntensity`; the kit's `Facing` flips, and a `CharacterAnimator` without `left` shows `right` flipped.
- **Tiles, backdrops and materials** (`D-231`): a tile layer's Tiled `z`, `unlit` and `tintcolor` place it among the sprites; `Extracts::add_sprites_under_tiles` and `add_sprites_over_tiles`; `Backdrop` with parallax, repeat, fill and drift; fragment-only material modules, the reserved `engine_glow` and `engine_white`; `SpriteInstance::flat` and `segment`, and `sprite_instance`, `Batches`, `view_box` and `beam` for a game's own extract; 03's `seams` fixture checks each piece by its pixels.
- **Benchmark rows** (`docs/perf/benchmarks.md`): `terrain`, `friction`, `slopes`, `saves` and `boot`, each with its counter guard.

### Changed

- **`Shape` is `#[non_exhaustive]`** (`D-229`): a match on it outside core takes a wildcard arm.
- **The template's saves** (`D-230`): `SaveGame` holds the run's `WorldSave` at schema 4, through `capture_world` and `restore_world`; gameplay names the entities a save keeps, older sample saves read as older, and a `reload_run` script hook reloads the run. `docs/getting-started.md`'s saves section follows it.
- **Example 01's saves** migrate a schema at a time through `migrate_step`; its records stay at schema 23 until 7.13.
- **The kit** orders a step's work by save ID while the World saves.
- **The Phase 7 plan** (`docs/plans/phase-7.md`): one track, the UI steps after 7.9; 7.10's motion plan, with PA-3, PA-4 and PA-9 moved to 8.7; what 7.8 and 7.9 did not land (impulses and the controller's slope and push rules, the kit's loops on entities, music per state, sprite variants, text outlines, the resting index) moved to 7.10, 7.11, 7.12, 7.17 and 7.14.
- **Records**: DESIGN, the LLM index, `docs/assets.md`, `docs/perf/benchmarks.md` and known issues (six rows added: the template's windowed scripted runs, a hand-edited save naming an entity both changed and gone, a slope cast's vertex tie, the `rigid_body` row of the component table, and the release sitting's physics regressions, the contact record that `PhysicsPlugin`'s queues keep on doubling 01's pit `physics_step`; the kit's unsaved request queues dropped). The runtime terrain, physics on terrain, saves and seams and boot and seams plans are deleted, done.

### Fixed

- **The kit's requests across a save** (`D-230`): a damage, heal or effect request queued after a step's resolve lands once after a load, the kit saving its queues.
- **The bench's physics overlay** (`examples/02_bench`): the physics rows run without interpolation, so the overlay draws where the lean view draws the bodies.
- **Windows CI** (0.113's pull request #118): `tungsten render`'s tests build their expected paths with `Path::join`, as the script does, which writes `\` on Windows; the Windows job runs every crate's tests past a failing one (`--no-fail-fast`), so a failure no longer hides the crates after it.

## [0.113.0] - 2026-10-30

Summary: the roadmap redo's Phase 7 steps 7.2 to 7.5: scripted runs, with `tungsten run --script`, `render` and `describe` (7.2, `D-225`); the benchmark runner, judged in sittings, with counter guards and GPU timings read without a stall (7.3, `D-226`); H2's releases on a tag push through `just release`, `just status` and the lean skills (7.4, `D-227`); and the analysis pass, whose seam register is triaged into the Phase 7 plan (7.5). 7.8's runtime terrain plan is written. 01's save stays at schema 23.

### Added

- **Scripted runs** (`D-225`, `tungsten_core::script`, `tungsten/script.rs`, `tools/cli/`): `tungsten run --script FILE [--report FILE] [--user-dir DIR]` runs a game in its window from a JSON script of inputs, captures, probes and asserts (version 1) and writes a JSON report; `tungsten render` builds that script from its flags (`--sheet`, `--loop from..to/every`, `--at`, `--after`, `--zoom`, `--view`, `--size`, `--overlay`, `--no-ui`, `--frame`, `--save-script`) for contact sheets, loops and stills; `tungsten describe [--json]` lists the World's components, script hooks and asset IDs. Each runs the game's own build through handshake variables, as `check` does. Script mode pins dt at 60 Hz, drops the window's input and focus loss, and starts no watcher or gamepad backend. A `capture` with `until` writes a loop of `NNNN.png` frames in one run, and a script's camera draws at extract only.
- **Script hooks** (`ScriptHooks`, `World::add_script_action`, `World::add_script_probe`): the engine's `frame`, `entities`, `count`, `camera`, `states` and `log`, plus the template sample's and 01's run plugin's own; `Harness::run_script` runs a script headless, and `ComponentRegistry::count` counts a registered component.
- **The benchmark runner** (`D-226`, `scripts/perf.py`, `scripts/perf_stats.py`, `scripts/perf-rows.json`): one registry of rows (the bench's five benchmarks as seven rows, `e01-pit`, `template` and the `e01-areas` group; the game rows run as inline scripts), driven by `just perf list`, `run`, `sitting`, `compare`, `baseline` and `counters`. A sitting runs a start check (the encoder, a process over 20 % of a core, a changing tree; `--wait-quiet S`), builds the base from `git archive` beside the candidate, and captures A1 B1 A2 B2 per row. An owned metric reads `regressed` only when both direct pairs and a stable A/A say so, with one rerun. `--quick` is informational. Both sides align every function and non-fallthrough block to 64 bytes, budgets read `within`, `near` or `over`, and peak RSS is judged within one sitting.
- **Counter guards** (`tungsten::testing::CounterGuard`, `CountingAlloc`, `allocations`; `World::counters`, `WorldCounters`): pins of a headless window's allocations, archetype moves, spawns, despawns, events and sprite batches, as ordinary tests that `just check` runs, on the bench's rows and 01's pit (`tests/game/guards.rs`); `TUNGSTEN_GUARDS_WRITE=1` rewrites a pin.
- **Render frame counters** (`FrameCounters`, `Renderer::frame_counters`): draw calls and upload bytes per frame, pinned locally by `just perf counters [--write]`.
- **`just status`** (`scripts/status.py`): the project's state, read from the tree, in place of `tungsten-next`'s state script.
- **Repository settings**: `.editorconfig`, `.gitattributes` and `deny.toml`'s bans of the hard rules' ECS, engine and async crates, which were the five carried workflow proposals, plus the agent allow list's `just api`, `notices`, `template-check` and `level-check`.

### Changed

- **Releases publish on a tag push** (`D-227`, superseding `D-079`'s merge clause): `just release minor '<summary>'` cuts, runs the ten checks in order and commits the cut; `just release rehearsal` checks a unique `v0.0.0-test.*` tag. The owner's one block tags, pushes the tag, which publishes, starts the next branch from the version branch and opens the pull request, `main`'s merge, which publishes nothing. `release.yml` runs on tags and dispatch only. Rehearsed on `v0.0.0-test.20261029.ge76c32f`.
- **GPU timings** (`render/timing.rs`, `GpuFrameSample`, `Renderer::set_frame_number`): timestamps come from a ring of four readbacks, polled without blocking and tagged with the frame they measured (`gpu_passes: from=N`, up to four frames late); timing no longer creates a query set each timed frame.
- **Skills** (`.claude/skills/`): a lean `tungsten-plan` replaces `tungsten-milestone`; `tungsten-finalize` folds into `tungsten-release`; `tungsten-next` and `tungsten-decision` are rewritten; `tungsten-perf` follows the new runner.
- **`just repo-check`** reports frozen records' dead links as notes, and checks `ROADMAP.md`'s sections and one-line items.
- **The 1.0 plan** (`docs/plans/`): the Phase 7 plan (7.7, `phase-7.md`) assigns every register row by ID; the owner's answers to the ARPG design are recorded; the seam register (7.5, `seam-register.md`) holds 193 verified S-rows, triaged into the plan's tables; 7.8's runtime terrain plan (`runtime-terrain.md`) is next. Perf policy: no per-plan sitting, and one sitting for each minor or major release (`D-226`).
- **Records**: DESIGN, README's perf commands, the LLM index, `docs/perf/benchmarks.md` and `profiling-workflow.md` rewritten for the runner, `docs/agent-setup.md`'s instruction loading checked again on Claude Code 2.1.311 and Codex CLI 0.160.0, and known issues (the shot recipes 7.2 replaced dropped; 01's release frame-time test, which fails at 0.113, and 7.5's leftover rows added). The agent tooling, bench runner, H2 and analysis pass plans are deleted, done.

### Fixed

- **A sitting's default base** (`scripts/perf.py`'s `last_tag`): the highest `vX.Y.Z` tag on HEAD's history, as `release.py` and `status.py` read it, not `git describe`'s nearest tag, which took the rehearsal tag `v0.0.0-test.20261029.ge76c32f` for 0.113's release sitting instead of `v0.112.0`.

### Removed

- **The old perf runner** (`D-226`): `scripts/bench.py`, `bench_report.py` and their tests, the bench's `integrated` benchmark and knobs, capacity search, sweeps, `--profile` and the HTML reports.
- **`just release-cut`**, preflight's `--message` hand-off and its post-merge block (`D-227`).
- **`smaa_luts::upload_area` and `upload_search`** from `tungsten-render`'s public surface; the renderer calls them itself, so it counts their uploads.

## [0.112.0] - 2026-10-28

Summary: the Phase 6 QA pass's correctness list (`qa6`, redo Q10), which closes Phase 6, and the roadmap redo's first Phase 7 step, `quick-wins` (7.1, plan `docs/plans/quick-wins.md`, deleted when done): the deprecated surface gone, one integration-test binary per crate, gamepads read through `gilrs` with a radial stick dead zone, and example 01's map objects keyed by authored names, its tileset only the tiles it uses, its assets generated and locked by family and its actors' bodies read from data; save schema 23. Beside them, action RPGs become a fifth 1.0 genre (`D-218`), scoped by the ARPG paper design (7.19, `docs/plans/arpg-design.md`, awaiting the owner's triage), and the redo gains a UI pass, camera rigs and screens as data.

### Added

- **Gamepads** (`D-220`, `tungsten/input_bridge.rs`): the `gilrs` 0.11 backend behind the umbrella's default `gamepad` feature, polled on the main thread each frame, force feedback off so its one backend thread is the engine's third; core's pad buttons, sticks, bindings and UI navigation, in since 0.74, now read a real pad. Licence texts for `gilrs`, `gilrs-core` and SDL_GameControllerDB in `licenses/`, and `libudev-dev` in CI's and the release run's Linux jobs. The menus' d-pad and stick moves are unchecked with a pad attached (known issues).
- **Stick response** (`D-221`, `core/input.rs`): `StickResponse { dead_zone, sensitivity }` in `InputState` (0.15 and 1.0 by default, clamped to 0–0.9 and 0.25–2), which `ActionMap::value` applies over both of a stick's axes together, rescaling past the zone along the stick's direction; the digital presses stay raw. `Settings` holds the player's `stick_dead_zone` and `stick_sensitivity`, applied at startup and by `apply_settings` and passed to `RoutedInput` at each routing; gilrs's own dead zone is off.
- **Example 01's authored map IDs** (`D-222`, `save.rs`, `tools/level.json`): every saved map object has a unique authored name (the lava pools, decks and geysers newly) and takes its save ID from it (`SaveId::authored`, FNV-1a with bit 31 set; the player's from `player`), runtime spawns counting below bit 31; a saved `map` flag on the map's crates and kegs replaces the ID range the summon cap read. An enemy added to the map needs no schema bump (`an_enemy_added_to_the_map_needs_no_schema_bump`).
- **Example 01's asset families and locks** (`D-223`, `tools/generate.py`, `tools/locks.json`): `generate.py --family NAME` builds only those families and their post-steps; the 19 accepted art and sound families and the actors' bodies are locked by each file's SHA-256, a run that would change a locked file fails, and an unlock (`--unlock`) is the owner's; the level and `content` are never locked.
- **Example 01's bodies as data** (`assets/data/bodies/`): the generator writes each actor's frame, body half extents and centre, hurtbox and named points (each enemy's eye, the troll's fist and hands, the goblin's hand, the crawler's snowball, the beetle's plough) beside its sprites; 01 reads them through a `bodies` data kind in place of its consts, and `--check` holds every prefab's body and hurtbox to them.

### Changed

- **One integration-test binary per crate** (`tests/integration/main.rs`): core's eight, the umbrella's four and the fixtures' four, run as `--test integration` with a module filter; the justfile, `docs/validation.md` and `check-repo.py` follow.
- **Example 01's tileset** (`tools/tileset.json`, `tools/level.py`): only the 676 tiles the map uses, under IDs that are only ever added; `level.tmj` writes a map row and an object a line (204,369 → 36,918 lines, the same JSON); each terrain and background cell seeds its tile variant from its place, so a sprite change outside the terrain touches no level file and a terrain change moves only its props. This re-rolled every variant once (stills in `perf-runs/20261028-quick-wins-tileset/`); a platform the owner names at a playtest takes its old picks back (`ROADMAP.md`'s Later).
- **Example 01's generator** leaves a file whose bytes are unchanged untouched, so the hot-reload watcher and `git status` see only real changes.
- **Example 01's save** (`save.rs`): schema 23 maps schema 22's map IDs 0–56 to the authored ones through a frozen table of their names and sets the `map` flag inside schema 22's map-prop range; runtime IDs keep their numbers, and every older fixture loads to the state its tests pin.
- **State commands** (`D-217`, `tungsten/state.rs`): a command that would exit a state entered earlier in the same dispatch waits for the next frame with every command after it, so the state's buffered spawns are live when its exit despawns them.
- **Game ids and save slot names** ending in `.` are refused (`D-219`), since Windows drops the dot and two ids would share a user folder.
- **Shader IDs** (`core/assets/shader.rs`, `tungsten/asset_loader/`): core records the IDs the renderer mints (`ShaderRegistry::register`, `Renderer::resolve_or_allocate_shader_id`) instead of allocating its own, so the two always agree.
- **The 1.0 plan** (`D-218`, `docs/plans/roadmap-redo.md`): action RPGs are a fifth 1.0 genre, scoped by the ARPG paper design (7.19, written and verified; the owner's triage of its 22 `PA-` rows and six questions is next) and built by 8.7; the UI pass (7.17), camera rigs (7.18) and screens as data (7.20, from the 1.x backlog) join Phase 7.
- **Release merges** take the pull request's title as their message (`docs/releases.md`, the repository's settings).
- **Records**: DESIGN's status line (Phase 6 complete, Phase 7 in progress), known issues (the rows `qa6` left rehomed to Phase 7's passes and 01 stops, a gamepad check added), `ROADMAP.md`, the LLM index, `docs/assets.md` and 01's tools README; the quick wins plan, deleted when done.

### Fixed

- **Material depth under `gpu_depth`**: `damage_flash.wgsl` and the template's copy, 01's `soft_glow.wgsl` and the bench's `bench_heavy.wgsl` write `z_norm` as clip depth, as the stock sprite shaders do.
- **Culling during a resize** (`tungsten/tilemap_extract.rs`, `sprite_extract.rs`, `app.rs`): tiles and lights cull at the surface's size, not a windowed request's pending `WindowSize`, so a pending shrink drops nothing the old surface still shows.
- **Lights past the cap** (`render/lighting.rs`): past 16 lit lights in view, the cull keeps those nearest the view's centre, not the first queried.
- **Font family IDs** (`render/text/engine.rs`): a text section resolves a family ID as well as a face ID, so a world label in a family draws in it, and an unknown font ID warns once.
- **Inert post settings** (`render/post/`): `DitherMode::Bayer8` and `BlueNoise` (drawn as Bayer 4), `CrtParams::bleed` and a `PixelOutline` under a clear alpha at or above its threshold are documented and warn once; drawing them waits for a game that asks.
- **Unregistered particle meshes** warn once per mesh name, not on every emission.
- **Stale pending entities** (`core/ecs/command_buffer.rs`): a `PendingEntity` carries its buffer's flush count, and recording with one from before the buffer's last flush panics instead of inserting on a later spawn.
- **Manifest paths** (`D-224`, `ManifestError::PathEscapes`): an entry whose path is absolute or climbs out of its manifest's folder is refused at every load, `tungsten check` and `package` included; `just template-check` seeds two such entries as errors both report.
- **State hooks** (`tungsten/state.rs`): `active_id()` and `depth()` read the state whose hook or `update` runs, not the one below it.
- **The inspector** picks a flipped sprite where it draws.
- **The first frame's dt** no longer holds `AudioSystem::init`'s resampling: the frame is stamped after it.
- **`UiHarness::click`** aims where a widget paints under a debug scale other than 1.
- **Tweens** (`tungsten/tweens.rs`): `Loop` and `Times` carry a cycle's overshoot into the next, and `PingPong` reflects it at a turn, so their periods hold.
- **The kit's all-charges refill** (`charges { all: true }`) counts from the last charge spent, not the first.
- **A whole knockback resist** (`resist` 1) neither launches nor locks a platformer controller, nor stores a push.
- **`render.max_frame_latency = 0`** warns and falls back at load, as `display.max_frame_latency = 0` does.
- **The bench's particles** draw and tick with the alpha blend.
- **Smaller ones**: core's manifest tests remove their temp folders; `just checks` recommends `just script-test` for the template's tool scripts; `UiTree`'s doc says a replaced tree needs a fresh router mid-press; DESIGN's reload matrix lists png alone; `D-041`'s marker line, the bloom shader-ID note and the fonts README's SemiBold copy.

### Removed

- **The deprecated surface** (W4b): the eleven arity-named queries (`query2`, `query3_mut` and the rest; the tuple forms stay), `DeltaTime`, `InspectorState::new_with_defaults`, `register` and `registered_len` (the overlay reads `InspectRegistry` alone, so `InspectorState` is now `Send` and `Sync`), `LightUbo::byte_size`, and `display.scale_mode` with `ScaleMode` (a file that still sets it loads as with any unknown display key).
- **`BlendMode::Premultiplied`**, which drew alpha twice and no shipped config used.
- **`ShaderRegistry::allocate`**, replaced by `register` (Changed).

## [0.111.0] - 2026-10-28

Summary: one example 01 stop from the owner's notes (feedback plan `docs/plans/1.0/example-01-feedback.md` §3.12) and a follow-up on the map's foes, with no engine, kit, template or shell change: `e01flask`, the toxic flask (an eleventh spell whose splash poisons living things, poison as a fifth damage type, armour on the beetle and the bridge's troll, and Corrosive, poison and shock together melting that armour away for good); then seven more enemies on the map and a crawler that leaps higher; save schemas 20 to 22.

### Added

- **The toxic flask** (feedback §3.12, `features/toys/flask.rs`, `toxic_flask` prefab, `data/abilities/toxic_flask.json`): an eleventh spell on 5 at 12 mana and 0.6 s, a glass flask lobbed through the cursor on an arc under the world's gravity, three in flight at most; it bursts on the first tile or body it meets but the wizard, or in the air at the end of its 3,000 px, into a splash that poisons every living thing within 96 px but the wizard, 16 at its centre to 8 at its reach, 01's sixth hand-rolled radial hit (K10). The tome of arcane power doubles its cost and its splash.
- **Poison** (`damage.poison`, `data/effects/poisoned.json`): a fifth damage type, in green, for targets tagged `living`, every creature but the wisp, and the dummy, never the wizard; its rung poisons for 3 every 0.5 s over 6 s, bubbling green, and holds the troll's and the dummy's regeneration.
- **Armour and Corrosive** (`features/enemies/armour.rs`, `data/effects/corroded.json`): the `armoured` tag, the beetle's and the bridge troll's in place of the beetle-only checks, turns bullets off the front; the armoured troll takes a quarter of physical and three quarters of every other type. A target poisoned and shocked at once is corroded for good, consuming both: every type whole and no bullet turned, a melt charged with lightning over it and stripped frames from then on, the troll's plates eaten to verdigris-crusted remnants and the beetle's shell eaten through.
- **The armoured troll** (`troll_armoured` prefab): the bridge's troll in iron plates, its variant a saved field on `Enemy`, and the summon slot's tenth type.
- **The stop's art and sounds** (`tools/`): the flask in flight and bursting, the poisoned look, the corroded melt and stripped frames, the armoured troll and the flask's icon, and four sounds (`Sound::ALL` 87 → 91), from an asset session the owner reviewed remotely as an artifact and accepted in its third round.

### Changed

- **The slots** (`SLOTS`, `SLOT_ACTIONS`): eleven, the bar eleven tiles wide; the force push, the hole, iron, the bowling ball and the small balls one key right, the summon on −, and zoom on the wheel (was = and −).
- **More foes**: seven more enemies, the map at 36: two more crawlers in the aqueduct, two in the ravine (one on its channel, one more by the falls' pool), two more wisps in the hollow and a fifth beetle in the mine.
- **The frost crawler** (`enemies/crawler.rs`): its leap rises about 80 px and carries 270 px (lift 620 → 760), its lock ending just past the landing; it hops at 840 px/s, about 98 px, and leaps a gap at 740 up; its snowball reaches 290 px (was 360), rising 160.
- **The wisp**: 30 health, from 40.
- **Example 01's save** (`save.rs`): schema 20 moves a saved selected slot past the flask's and gives the flask's ability; 21 keeps the tags, the bridge troll's armour and the flasks in flight; 22 moves the save IDs from the orbs on by 7, past the new enemies, and each wisp's health to its new maximum, keeping its share; each tested on older saves.
- **Lean asset-review captures** (`docs/plans/roadmap-redo.md`, the owner's of 2026-10-28): loops only of what moves, one to two seconds a beat at 20 fps, stills for static art, each round re-shooting only what changed and the close nothing; sequence capture waits in `ROADMAP.md`'s Later.
- **Records**: the feedback plan's §3.12 landing, the design's spell, type and colour rows, example 01's READMEs, DESIGN's status line and `ROADMAP.md`; the flask's plan, deleted when done.

## [0.110.0] - 2026-10-28

Summary: three example 01 stops from the owner's fourth playtest (feedback plan `docs/plans/1.0/example-01-feedback.md` §3.9 to §3.11), shipped together, with one opt-in kit addition, a kit debug fix and no engine, template or shell change: `e01foes`, the foes (a beetle's charge that ploughs through props, frost crawlers that back out of the light, hop and throw snowballs, a troll that lifts kegs and clears its way, goblins that dash in and panic while they burn); `e01sfx`, sounds and effects (sound by distance on the kit's cue listener, lightning's ground strike, crackling shock, a pulse at the screen's edge for each hit, crates that break into planks, sprays that burst on whatever they meet); `e01hollow`, the aqueduct and the hollow (a second gargoyle and new scenery, the hollow's mouth and cave redrawn, fire geysers, rubble stones and three more foes); save schemas 17 to 19.

### Added

- **The kit's cue listener** (`react/cues.rs`, feedback K29): `CueListener::new(full, silent)`, a resource placed with `at` or `set_position`, plays a cue's sound at its volume within `full` of it, at `(1 − t)²` of that on the way to `silent` and not at all from there (`gain`), an unheard cue leaving its interval to a nearer one. Opt-in, the kit hash unmoved; `SoundOnEvent`, whose events carry no position, waits in `ROADMAP.md`'s Later with pan and looping cue voices.
- **Sound by distance in example 01** (feedback §3.10, `audio/`): the player is the listener, full within 1,024 px and silent from 3,072 whatever the zoom; the hums and the crackle take the same curve from their nearest source, the crackle's being any burning thing (lit crates and planks, burning small balls, live targets tagged burning); the ambience, the music and the combat layer stay unplaced.
- **Lightning's ground strike** (`lightning/`): a strike says what it met; a body keeps its sparks and snap, the ground or a moving deck sparks low and wide under an electric crackle, the ground alone keeping a scorch that fades over 5 s, six at most; the thunder rolls 3.2 s with a later rumble.
- **The damage edge** (`player/`, `combat/draw.rs`): each damage tick on the player pulses the screen's edge red at half with a soft tick, a blow at full, gone over 0.4 s; it ships at 22 and 40 of 255, since the game's sRGB target blends in linear light.
- **Planks** (`props/`, `plank` prefab): a crate breaks into five planks of mass 2 when a dynamic body meets it with a mass times speed of 5,600 or more, its speed toward the crate and the pair's closing speed each at least 300 px/s, or when it is thrown at 600 px/s or more and lands on anything. Planks burn as crates do, a burning crate's on its fire for 4 s at most, and past 40 the oldest crumbles.
- **Fire geysers** (feedback §3.11, `level/geyser.rs`, a `Geyser` component of its own, not a `Hazard`): three in the hollow idle 2.5 s, sputter 0.6 s and erupt 0.8 s on offsets 0, 1.3 and 2.6 s, 12 fire every 0.5 s with a 1,000 px/s throw, combat's reactions adding the burn 12 fire alone falls short of; 0.5 s of the ice spray on a vent chokes it for 6 s in steam.
- **Rubble stones** (`stone_small`, `stone_medium`, `stone_large`): nine in three heaps, of mass 10, 15 and 20, bodies as a goblin's rock is that freeze nowhere and knock on landing, saved apart from the props.
- **The hollow's new foes**: a goblin, a bat and a fourth wisp, the map at 29 enemies, 8 of them bats.
- **The stops' art and sounds** (`tools/`): four asset sessions whose sheets the owner accepted, the foes' in one round, the sounds' and effects' in two, the aqueduct's and the hollow's in three; fourteen new sounds (`Sound::ALL` 73 → 87).

### Changed

- **The beetle's charge** (feedback §3.9, `enemies/beetle.rs`): it launches again each step under its lock, so a body stops it for one step, and a box before its face kicks each body lighter than it by its mass (a crate 1,000 px/s, a keg 750, under the keg's threshold), iron a wall it presses until the charge ends; it throws the player at 800 px/s with a lift, rears for 0.8 s with scraping dust and a rising scrape, and charges behind bold streaks.
- **The frost crawler** (`enemies/crawler.rs`, `enemies/hop.rs`, `enemies/snowball.rs`): redrawn with graded plates (`pixels.grade`); it fears the staff light out to 1.3 × its reach (227.5 px) and backs out of it facing the player, standing only when cornered; it runs at 210 and hops and steps down on the goblin's hop, now shared, leaping a gap of about 140 px; dark, or held at its fear's edge, it throws a snowball over 140–360 px at most every 4 s, 12 cold at its factor. It walks on the shared helpers, and that known issue goes.
- **The troll** (`enemies/troll.rs`): it lifts an unlit keg as it lifts a crate, a keg it threw that blows counting as its own; in Search and Return it lifts what blocks it and kicks aside what it can't, and on patrol sets down what it holds.
- **Goblins** (`enemies/goblin.rs`): they rest 2.5 s after a throw or a dash-in; one approach in three is a 0.3 s crouch and a 560 px/s dash that stabs on reaching; burning, a goblin yelps and panics from the player until the fire ends.
- **Shock** crackles through four frames at 16 Hz, its violet tint on the even ones, with brighter, quicker sparks; a chain's arcs crackle on new paths for 0.35 s.
- **The sprays** burst a surface hit on walls, props and the floor every 0.2 s, reversing M82's "a wall bursts nothing".
- **The aqueduct** (feedback §3.11): 8 streams, its spouts gone for a second gargoyle, a drake in profile at x 137 with its own pour; a coping course along the channel's top, an oculus pier top alternating over the piers with four bases, a broken pillar at its start, a pool with reeds and wet stones under the tome's arch, a floor paved in a prop family of its own, stains on 2 of the 6 gap piers at half the dither and a water-bearer statue.
- **The hollow**: its mouth opens 5 rows under a lintel a row lower, of rough-dressed wet stone with roots, ravine bat c flush under it, five of its 14 props kept beside scree, obsidian and a fallen slab, every launch, playthrough and area row passing unchanged; the cave's basalt has sixteen variants, receding backs, deep recesses, pillars drawn whole, stalactites in eight shapes, animated lava pools and heat; the lavafall is 23 px wide with a splash at its foot; `AMBIENT_INDOOR` is (0.22, 0.205, 0.235).
- **Example 01's save** (`save.rs`): schema 17 moves each crawler's run to 210 and holds the cooldowns, the snowballs in flight, the dash and the panic; 18 keeps the planks in a list of their own; 19 keeps the geysers and the stones and moves the save IDs from the orbs on by 3 and from the player on by 6; each is tested on a save from the code before it.
- **Example 01 runs from its folder** in `AGENTS.md`'s and `docs/LLM_INDEX.md`'s run instructions (`cd examples/01_platformer && cargo run`, `D-197`).
- **Records**: the feedback plan's §3.9 to §3.11 landings, example 01's README, DESIGN's status line, `ROADMAP.md` and known issues; the three stops' plans, deleted when done.

### Fixed

- **The kit's debug shapes leading their sprites** (`foundation/debug.rs`): under interpolation a shape drew at its body's `Position`, up to a step ahead of its sprite and collider outline; it now draws at the interpolated point, where `physics_sync` puts the sprite.
- **Example 01's blow boxes** (`enemies/draw.rs`): the enemies' blows' debug boxes draw where their enemy is drawn, not a step ahead.
- **Walkers on moving platforms** (`enemies/systems.rs`): the ground check counts a moving platform and the elevator's deck as ground, as it does a static body.
- **The fire missile's trail** (`fire_missile` prefab and its source): it centres on the missile, its offset 20 → 8.

## [0.109.0] - 2026-10-26

Summary: two example 01 stops from the owner's notes (feedback plan `docs/plans/1.0/example-01-feedback.md` §3.7a and §3.8), the first release under the operating rules (`D-215`, `D-216`), with two opt-in kit additions and no engine, template or shell change: `e01quick2`, the second quick fixes (kegs weighed by what strikes them, a harder, farther push, a longer flamethrower, sight that bodies block, every enemy conducting, bolts that meet an enemy across its art, cheaper summons on the arrows); `e01tomes`, three hidden tomes (the demonic pact, bounding and arcane power) on the kit's paid air jumps and stat-scaled ability costs; save schema 16.

### Added

- **The kit's paid air jump** (`motion/platformer.rs`): `PlatformerController::with_air_jump_cost` and `set_air_jump_cost` charge a stat's amount for each air jump past the free ones, with no cap; a buffered press pays, `paid_air_jumped` reports the jump and `air_jump_refused` a refusal, once a press. Off by default, the recipes hash unmoved; the free count set at run time and an unlimited free count wait in `ROADMAP.md`'s Later.
- **An ability cost's `scale`** (`intent/ability.rs`): a stat whose value for the user multiplies the cost (`Ability::with_cost_scale`, `cost_scale`, `cost_for`); the plain amount for a user without it, none when left out.
- **Example 01's tomes** (feedback §3.8, `features/tomes/`, `tome_*` prefabs): three books in the hollow over the dark pool (`pact_shelf`), the ravine's shaft east of the zigzag (`bound_shelf`) and the aqueduct's bay between the piers at 116 and 120 (`arcane_ledge`), each reached by the stock double jump, which the route test makes. A panel over the book in reach names it, its gift and its cost over "E Take"; the take plays its clip, sparks and sound, and the HUD's strip shows the tomes held in order.
- **The demonic pact**: halves the maximum health in the take's step for a shield of 50 that comes back 3 s after a hit at 20 a second, a light-blue layer over the health bar with its "+50"; the kill row kills through it.
- **Bounding**: 25 mana for each air jump past the double jump, with its ring, sparks, trail and sound, the refusal sounding once; the player's world box has no top, since gravity brings a bound back.
- **Arcane power**: the ten slots' costs doubled through `spell_cost`, the staff light's burn and the gun excepted, and every hit a spell makes itself doubled through `spell_power`, its build-up with it: the blast 20 → 40, the strike 40 → 80, the chain's first jump 28 → 56, a flamethrower pulse 3 → 6.
- **The tomes' art and sounds** (`tools/art.py`, `tools/effects.py`, `tools/sfx.py`): each book's idle and take clips with normal and emissive maps, motes and take sparks, the bound's ring, sparks and trail, the HUD's shield liquid, three tome icons and four sounds, from an asset session whose sheet the owner accepted in one round.

### Changed

- **The force push** (feedback §3.7a, `toys/wave.rs`): the wave runs at 1,620 px/s for 0.3 s to 486 px, its throw, shove and hops half again as hard (at 1.5 tiles a crawler 243 px, a goblin 209), its crescent larger with the reach.
- **The flamethrower**: it reaches 5.9 tiles, its puffs and sparks 30 % faster to fill it (`flame_spray`).
- **Sight** (`enemies/systems.rs`): crates, kegs, iron, scrap, dummies and frozen enemies hide the player; the one ray looks past up to eight other bodies, the rest of the line clear past them. A check across a full pit costs 144 µs, a 480 px line 22 µs, from 14.8 and 2.4, dev profile.
- **Lightning's chain** (`lightning/mod.rs`): every live enemy conducts, and a receiver whose shock factor is 0 stops the chain.
- **The summons**: on Arrow Down and Up (down the next, as the wheel), the D-pad unchanged, at 10 mana, with 8 dummies and 10 enemies at most; the map's own crates and kegs, known by a fresh run's save IDs, stand outside the caps.
- **Example 01's save** (`save::to_16`): schema 16 keeps the tomes held and the shield, records the books taken off the map by kind rather than in `gone`, and sets a body saved inside a new support on its top.
- **Agents push the version branch after each commit** (`D-216`, amending `D-215`): `AGENTS.md`, the operating rules, the release guide, the plans README and the `tungsten-milestone` and `tungsten-next` skills.
- **Records**: the feedback plan's §3.7a and §3.8 landings, example 01's READMEs, DESIGN's status line and kit sections, `ROADMAP.md` and known issues; the tomes' plan, deleted when done.

### Fixed

- **Kegs blown by light bodies** (`elements::body_impacts`): a keg goes off at 1,050 px/s closing (a fall of about 150 px) against terrain, a still body or anything of a bowling ball's mass or more, faster in proportion against a lighter body, and never against one under 4, a small ball or a goblin's bomb; frozen shatters keep 600. A bowling ball tossed level at 700 px/s no longer sets one off, and small balls the push throws shove a keg 3–4 tiles without blowing it; the known issue goes.
- **Bolts through the flyers' art** (`lightning/mod.rs`): a bolt passed through the bat's and the wisp's art to the ground and met the walkers only from the ground beside them; it now meets an enemy within its kind's strike width, the opaque columns of its frames about its body's centre: wisp 17, crawler and beetle 32, bat 31, troll 41, goblin 22.

## [0.108.0] - 2026-10-25

Summary: the roadmap redo adopted as the plan of record after Phase 6 (plan `docs/plans/roadmap-redo.md`; `D-215`), and its H1 in place: `ROADMAP.md` replaces the 1.0 register, catalog, roadmap page and owned README fields, which are frozen behind banners; the operating rules; a commit-message hook, so agents commit from the next session; a `missing_docs` ratchet. The last release on the old pipeline. It also carries the owner's notes of 2026-10-25 as five more example stops. No engine, kit, template, shell or example code change.

### Added

- **`ROADMAP.md`** (`D-215`): Now, Next and Later, one line per item; `check-repo.py`'s `check_roadmap_md` holds Now to one to three one-line items under the three headings in order.
- **The operating rules** (`docs/operating-rules.md`): status, the owner's habits (toward agile by a gradient), Git, records, plans, decisions, the removed freeze process, releases, tiers, assets and docs, each rule naming the failure it prevents.
- **A commit-message hook** (`.githooks/commit-msg`, `just hooks`, `scripts/test-commit-msg.py`): Conventional Commits, one line of at most 72 characters, no body or trailer; Git's merge, revert, fixup, squash and amend messages pass.
- **The `missing_docs` ratchet** (`scripts/missing-docs.py`, `scripts/missing-docs.json`, `just docs-ratchet`, run first by `release-cut`): public items without rustdoc per crate, counted once each, may only fall from 1,165 (core 880, render 219, umbrella 66).
- **Example 01's remaining stops** from the owner's notes of 2026-10-25 (feedback plan §3.7a and §3.9–§3.12, K29–K31): the second quick fixes, foes, sounds and effects, the aqueduct and the hollow, and the toxic flask, around the tomes; `ROADMAP.md` carries them.
- **A 1.x backlog note**: `tungsten new --genre`, a starter per 1.0 genre, which the template's final pass (the redo's step 8.5) leaves out.

### Changed

- **The roadmap redo** (`D-215`): rechecked at `bb1e4c0` by three fresh-context checkers, with the facts that moved marked; the paper designs' 37 register rows folded into Phases 7 and 8 by ID; step 8.5, the template's final pass, with proof at 8.6; the owner's agile gradient as H1's habits; one artifact-only critique round, five findings accepted; the overhead baseline of M76–M85 (22 % of tool calls and 20 % of output tokens on bookkeeping, a median of 12 record files per release).
- **Decisions** (`D-215`): supersedes `D-102`, `D-103`, `D-105`, `D-108`, `D-109`, `D-118`, `D-132`, `D-152` and `D-195`, and amends `D-079`, `D-140`, `D-150`, `D-151`, `D-153`, `D-157`, `D-172` and `D-194`: example 01 is the acceptance game, 1.0 promises capability in four genres, agents commit, plans by size, tiers by rule, no freeze process.
- **Records frozen** behind a one-line banner: the implementation plan, `roadmap.json`, the 1.0 README's owned fields, `w04-api-freeze.md`'s break ledger, the 1.0 workflow, `acceptance-game.md` and w13 §14's field rule; the release checklist's RC-A1, RC-B2 and RC-B4 retired.
- **Skills**: `tungsten-next` reads `ROADMAP.md` and the Git state (`state.sh`) and no longer syncs the roadmap page; `tungsten-milestone` writes or runs a large plan under the operating rules.
- **Docs**: `AGENTS.md`'s read path, commit and decision rules; the LLM index, the doc map, the plans README's routes, agent setup, validation, DESIGN's status links and known issues; the release guide's release subjects (`chore(release): X.Y.Z …` from 0.109) and merge commits in place of squashes once the repository allows them.

### Removed

- **The roadmap tooling** (`D-215`): `scripts/roadmap.py` and its test, `check-repo.py`'s `check_roadmap` and `check_summary`, `release-cut`'s summary write, and `tungsten-next`'s `page.html` and `roadmap.md`. The published roadmap page stays until the owner deletes it.
- **The Phase 7 rewrite**, superseded by the roadmap redo and archived at `docs/plans/archive/phase7-rewrite.md`.

## [0.107.0] - 2026-10-25

Summary: a fix with no plan, from the owner's note of 2026-10-25 that enemies falling into example 01's lava took no harm: lava's bite now burns and throws an enemy as it does the player. No kit, engine, template, shell or save change; the tomes stop (feedback plan §3.8) moves to 0.108.

### Fixed

- **Lava bites the enemies** (`D-208`'s lava, `tools/level.py`, `ex10_lava_<n>.json`): each basin's touch filters `any: [team.enemy, team.player]` where it filtered the player alone, so an enemy that falls through the surface takes the same 16 fire, by its kind's fire resistance, starts burning and is thrown up and toward the pool's nearer bank, its knockback resist applied: the beetle is thrown at half the speed, and the troll, which resists whole, sinks to the bed and burns out in about 4 s. Before, an enemy fell in and sat on the bed unhurt. `hazards::lava_bites_an_enemy_that_falls_in_and_throws_it_up_and_out` drops a goblin over each end of each basin; the crawler's sinking check in the player's throw test goes with it.
- **Records**: the `Hazard` doc, example 01's README, DESIGN's status line and the feedback plan's tomes version.

## [0.106.0] - 2026-10-25

Summary: M85, example 01's scenery, aqueduct and start from the owner's playtest of 2026-10-24 (N1, N2, N5 and N21) and their three reviews of the plan's art sheet (plan archived at `docs/plans/archive/1.0/phase6-milestone-85-example-01-scenery.md`; `D-214`), with no kit, engine, template or shell change: a generator check that fails the build on any scenery that floats, and props standing on what the terrain draws; a walled start with a boundary and save schema 15; the aqueduct's broken spans, pours and gargoyle; lava that freezes and thaws by one front.

### Added

- **The floating check** (`D-214`, `tools/placement.py`): `placement.floating` lists every prop, group, stream, support and decoration of the built level that floats, sinks or states no way it stands (a foot within 2 px of the drawn surface over 60 % of its columns and sunk no more than 6 px, a hung top within 2 px, a wall touch, a stream's source, joins and foot, a pier column to its base, a springing beside its capital); `generate.py --floating` reports them and `build_level` fails on any. It found 135 at 0.105.
- **The start's wall and boundary** (`D-214`): `start_wall` over columns 0–1 from row 21, its variants from a stream of its own, and `level::BOUNDARY`, a static box left of the map in the slabs' layer, so nothing flies off the west edge.
- **The aqueduct's pass** (`D-214`): three ragged broken ends a side (`channel_break_<side>_<k>`), spills past each lip, 10 px pours (`pour_wide`) with splash feet (`pour_foot`), three spouts (`spouts`), each gap's arcade tops broken along one profile (`arcade_gap_*`) onto wet piers (`pier_wet_*`), fallen voussoirs, lime drips (`channel_drips`) and a fuller ambience.
- **The lava's freeze and thaw** (`D-214`, `level/lava.rs`): one front down through the whole basin as the chill builds and the crust sets, nine crust frames that dull, hold and crack, and a second front down as it melts; `Sound::LavaChilled`, `LavaCracked` and `LavaMelted` with their sounds and cue rules, and `lava_mist`, `lava_frost`, `lava_sparks` and `lava_spatter` bursts, each over within a second.

### Changed

- **Placement** (`D-214`): `build_level` makes the terrain tiles first and `prepare` moves each supported prop and group by the smallest 0–12 px that passes the check's rule on the drawn terrain; a group takes the pieces inside its box and two groups may not share one; the pours, the lavafall, the falls, the gargoyle (`anchor: wall`), the fissure (`anchor: back`), a bone pile and a boulder set by hand.
- **The start's props** (`D-214`): the crates, keg and dummy right of the moving deck under the perch, the oak and its roots two columns right; the spawn stays at 6.5.
- **Save schema 15** (`D-214`, `src/save.rs`): `to_15` sets each body saved in the new wall or left of the map at rest on the clearing's floor, clear of every other body and the moving deck, the player at the spawn when no spot is clear, and drops any other with no room, logged, a map dummy or enemy into `gone`.
- **The gargoyle and the far arcade** (`D-214`): the gargoyle a horned beast on a corbel in pale limestone, a 4-frame clip with its water over its tongue; `far_arcade` a two-tier ruin with broken spans.
- **Records**: the feedback plan's §3.7 landing, the design's as-built bullet, example 01's READMEs and the register.

### Removed

- **The old pieces** (`D-214`): `channel_break_left` and `_right`, the static `gargoyle`, the 6 px `pour` clip and `Crust::stage`.

## [0.105.0] - 2026-10-25

Summary: M84, example 01's pushes and spells from the owner's playtest of 2026-10-24 (N4, N6, N9, N15, N19 and N20) and their review of the plan's art sheet (plan archived at `docs/plans/archive/1.0/phase6-milestone-84-example-01-pushes-spells.md`; `D-213`), with two kit additions and no engine, template or shell change: the kit's platformer controller shoving light bodies and climbing low steps when set; the wizard walking bodies aside and walkers stepping over the balls in their way; the force push as a wave toward the cursor that throws what its front meets, the troll a little; a black hole that lifts bowling balls, tears open over 0.3 s and holds bats and wisps about its core; a chilled creature's frost in four white stages from the first point of cold; save schema 14 unchanged

### Added

- **The kit's shove and step height** (`D-213`, amending `D-158`, `kit::motion::platformer`): `PlatformerController::with_shove(mass, share)` gives a light dynamic body it walks into its horizontal speed less the body's share of its mass, the faster kept, and wakes it; `with_step_height(height)` climbs a ledge or a body no taller than that from the ground, by casts up, across and down, and sets its `Position` at the landing, so it shoves nothing it climbs. Both are off by default, with the `platformer_controller` component's `shove_mass`, `shove_share` and `step_height` and the saved form's `shove` and `step_height`, left out when off; the recipes hash holds.
- **Walking bodies aside** (`D-213`): the wizard shoves at 60 × 0.5 (`player::shove_bodies`), 448 px/s behind a crate; walkers shove balls, rocks and bombs up to 8 by their kind's mass and step 32 px, looking past bodies to the walls and ground behind them (`enemies::walk_on_rock`, `WALK_SHOVE_MOST`, `WALK_STEP`).
- **The force push's wave** (`D-213`, `toys/wave.rs`): a front from the wizard's hand toward the cursor at 1,200 px/s for 0.3 s, widening from 15° to 30°, taking each body and enemy once where it meets the front and throwing it along the aim, half as hard at 360 px, an enemy by its kind's `KindInfo::wave` and the troll launched past its resist; drawn as `push_wave`, a crescent of bent air, with `push_dust` and `push_grit` where it scrapes a floor, under a new whoosh.
- **A black hole's opening and its hold** (`D-213`): over 0.3 s its layers grow in, a ring of its photon ring art closes on it and a rush of 72 sparks comes in (`hole_open`), with a generated `black_hole_open.wav`; a bat or a wisp in reach is held circling about its core on its own mover (`toys_hold`), its own direction given back after the movers (`toys_release`).
- **The frost's build-up** (`D-213`, `combat::frost_level`): a creature that freezes frosts from the first point of cold in four stages, white rime on its hurtbox from the feet to a crust (`frost_<kind>_<stage>`, `frost_<class>_<stage>`), with flakes by stage (`chill_flakes_1` to `_4`).

### Changed

- **The force push** (`D-213`, amending `D-209`): the wave in place of the radial push; `radial_push` stays the missile's blast.
- **The black hole** (`D-213`, amending `D-209`): bowling balls take 0.625 of the pull and lift within about 200 px of the core, iron staying down; the flyers' knockback renewed each step is gone.
- **The chill's look** (`D-213`): its tint turns toward a whiter `FROST_TINT` before the chill and toward a pale `CHILL_DEEP` from it, frozen keeping its cold, and `chill_flakes` is white.
- **A left-facing enemy's overlays** (`D-213`): its frost and its ice cube sit on its body, the troll's 20 px back.
- **Records**: the feedback plan's §3.6 landing and K7, K18, K20, K21 and K28, backlog rows for K7's other half, K20, K21 and K28, the break ledger's row, known issues, DESIGN's controller paragraph, example 01's READMEs and the register.

### Removed

- **The radial force push** (`D-213`): `Ring::Push`, `FORCE_PUSH_RADIUS`, `toys::force_push`, `toys::push` and the `warp_burst` particles.
- **The hand-authored hole sound** (`D-213`): `black_hole.ogg`; `HAND_AUTHORED_SOUNDS` is empty.

## [0.104.0] - 2026-10-24

Summary: M83, example 01's fixes and tuning from the owner's playtest of 2026-10-24 and their review of the run's frames (plan archived at `docs/plans/archive/1.0/phase6-milestone-83-example-01-tuning.md`; `D-212`), with two kit fixes and no engine, template or shell change: frost crawlers that leap twice as far and touch for 15; a floor on body hits; an ice beam at half damage that freezes as fast; difficulty on the enemies alone; bats flush on their roosts; an elevator that turns back over the courier, who idles riding it; drops that land where their enemy fell, fall and are drawn in from 192 px; lava that takes what falls in; F1's hit boxes while a blow lands; a double jump that sounds like a jump; no hint toasts; a faster troll whose slam cools down; a darker theme and a slower, scattered starry title; save schema 14

### Added

- **Lava takes what falls in** (`D-212`, `level/lava.rs`): a dynamic body with no health in an open basin's burn goes in steam and embers, one sizzle a basin a step (`Sound::LavaTook`); a keg or a bomb goes off, and a frozen prop is left to the heat's thermal shock.
- **F1's hit boxes** (`D-212`, `enemies/draw.rs`): the colliders' overlay turns the kit's debug shapes on with it, and the troll's swipe and slam and the goblin's stab draw in the kit's hitbox red at 1.5 px only while that blow's attack runs.
- **Falling drops** (`D-212`, `enemies/drops.rs`): a drop lands at its enemy's body centre, which the kill records (`orb_fallen`), clear of the rock, and falls at 120 px/s to the first tile, wall or lava surface unless the courier's 192 px reach draws it in at 480 px/s.
- **The troll's slam cooldown** (`D-212`): 2 s from a slam to the next, kept in its saved brain (`troll::SLAM_COOLDOWN`); the swipe stays free.

### Changed

- **The crawler** (`D-212`): it lunges at a courier within 300 px, 53 px up and 224 px out, about 290 px with its skid, and touches for 15, from 12.
- **Body hits** (`D-212`, `elements::body_hit`): a hit under 2 lands nothing, its throw flying on, and a body lighter than 4 counts half its mass.
- **The ice beam** (`D-212`): 15 a second, half the flamethrower's 30, on a cold ladder whose gates halve (0.15, 0.5, 0.5) and whose windows double (6 s), so it chills and freezes at the old times; a crawler's touch now chills the courier at once.
- **Difficulty** (`D-212`): the courier has 100 health at every difficulty, and the New Game card reads "enemy health ×f · enemy damage ×f".
- **The bats** (`D-212`): each hangs flush under its roof from the start, which `level.py` checks.
- **The elevator** (`D-212`, `level/elevator.rs`): a courier caught in its deck is set out above or below, and a falling deck whose swept box meets one turns back to the top.
- **The kit's `CharacterAnimator`** (`D-212`, amending `D-174`): a grounded platformer's kinematic floor's velocity comes off its own before the clip is picked, so a still rider idles; the recipes hash holds.
- **The kit's debug hitboxes** (`D-212`, amending `D-175`): `kit_debug_draw` draws a hitbox only while it is armed, in a deep red at 1.5 px.
- **The troll** (`D-212`): it walks at 91 px/s, 30 % faster.
- **The double jump's sound** (`D-212`, `tools/sfx.py`): 0.25 s, a breathy puff over a soft thump into a rising whoosh, the chime and the flutter gone.
- **Example 01's theme and title** (`D-212`): the theme's background `#020306` and surface `#060812`; the title's forty twinkles became 56 stars in three sizes, each slow, out of step and scattered, thinning toward the treeline.
- **Example 01's save** (`D-212`): schema 14; `migrate` drops the hints, keeps the courier's health share of the new maximum, moves its reach, each crawler's damage and each troll's walk to their new bases with their modifiers kept and halves each saved cold build-up with the gates, taking schemas 7 to 13 through it.
- **Records**: the feedback plan's §3.5 landing and K19, K22, K23 and K24, the 01 design's notes for (i), backlog rows for K19 and K22, known issue K23, example 01's READMEs and the register.

### Removed

- **Hint toasts** (`D-212`): `Reaction`, `react`, `Hints` and `combat_hints`, and the save's `hints`.

## [0.103.0] - 2026-10-24

Summary: M82, example 01's look from the owner's notes of 2026-10-21 and their three reviews of the plan's art-review sheet (plan archived at `docs/plans/archive/1.0/phase6-milestone-82-example-01-look.md`; `D-211`), with no kit, engine, template or shell change: a wizard with a big hat whose staff's orb is the staff light, who casts each spell with a gesture, reels when hurt and falls on his back when he dies; one icon family; liquid bars in their own colours and an action bar with each slot's live key, flashes and the gun set apart with its cartridges; the fire missile as a rocket; the sprays 30 % longer, drawn as animated sprites with a light and bursting on what they hit; 01's own theme colours; a starry title in OLED black; save schema 13

### Added

- **The wizard** (`D-211`, `tools/actors.py`): example 01's player on a 96 px frame, a robed wizard with a big felt hat, a white beard and a gnarled staff whose amber orb is the staff light, plain glass that the glow lights, its anchors the drawn glass's centre from the rig; new clips for a hurt, the bolt, push and conjure gestures and the staff's pose, the aim clip now his pistol, and a death that falls back onto the ground; each spell casts with its gesture (`player::Gesture`, `Spell::gesture`), a spell flares the staff light and a blow plays the hurt clip.
- **The sprays' look** (`D-211`, `toys/spray_look.rs`): a muzzle flare and a light at the flame, a stream of animated puffs that stop where their lines meet something, a splash at the contact and the ice's core beam, the particles kept as accents; every second damage pulse each live target bursts in ice crystals or embers.
- **The starry title** (`D-211`, `level/title.rs`): while no run is live the title draws the night in OLED black, the view low under the treeline, with forty twinkles and a shooting star every 4 s owned by the title, their particles gone the first frame a run is live.
- **Art**: the wizard's 66 frames, the icon family's 36 px tiles with a new pistol, mana's blues `И Й З Ю`, the bars' liquids, the cartridges, the fire missile's rocket and its icon, the sprays' seven clips and the title's star, each from the plan's sheet.

### Changed

- **Example 01's HUD** (`D-211`): bars of 168 × 10 texels filled with a scrolling liquid in their own colours, health pulsing at a third or less; each slot's icon tile with its live key on a corner plate, no cost or slot number, the ring in the theme's focus, a white flash as a cooldown of 0.5 s or more ends and a red one on a press refused as not ready, and the summon's name over slot 0 after a turn; the gun set apart with its rounds as cartridges, reading "reloading" through any reload.
- **The fire missile and the sprays** (`D-211`): the missile flies its own clip, a rocket of fire, its drips gone; the ice spray reaches 9.1 tiles and the flamethrower 4.55, 30 % further, each newborn particle trimmed by its own spray's reach.
- **Example 01's theme** (`D-211`): the generator writes it from the template's text through a colour map, darker backgrounds and a vivid purple accent, and `check_shell_copies` holds it to the template's structure with its colours masked, amending `D-199`; 01 checks its own contrast.
- **Example 01's save** (`D-211`): schema 13; `migrate` moves a save's player corner by (−16, −32) onto the wizard's frame, so the body stands where it stood, taking schemas 7 to 12 through it.
- **Records**: the feedback plan's §3.4 landing, the 01 design's notes for (h), known issue P3's light count, example 01's READMEs and the register.

## [0.102.0] - 2026-10-23

Summary: M81, example 01's props and foes from the owner's notes of 2026-10-21 (plan archived at `docs/plans/archive/1.0/phase6-milestone-81-example-01-props-foes.md`; `D-210`), with no kit, engine, template or shell change: pine crates that burn and fall in and powder kegs on a fuse that blow and set each other off, credited to whoever lit them; a goblin sapper that throws rocks that stay and one rolling bomb in five, stabs a courier too close and hops what it can; the troll's quicker slam with a dust ring, a grunt and a shake, a fast swipe and a kick by mass; "!" and "?" over the enemies and one sting an alert; crates, kegs and seven goblins on the map and in the summon slot; save schema 12.

### Added

- **Example 01's crates and kegs** (`D-210`, `src/features/props/`): pine crates that burn 8 s, light the crates and kegs beside them after 2 s and the small balls touching them at once, go out under cold, steam and a hole with their fire kept, and fall in; powder kegs on a 1.5 s fuse, set off at once by a hard impact, a bullet, lightning or a blast, and never lit while frozen; both in every place iron's rules name iron and the troll's lift for crates; a keg's or a bomb's blast as `CascadeKind::Detonation` in the saved cascade queue, its lighter credited through every ending it sets off (`queue_from`, `thermal_shock_from`); nine crates and five kegs that a fresh run sets down at the map's markers (`tools/level.json`'s `crates` and `kegs`); a crate and a keg among the summon slot's types (`Summoned`), 16 and 8 at most.
- **The goblin** (`D-210`): a sixth enemy that keeps 140–420 px from the courier, winds up for 0.45 s and lobs a rock, a stone body whose first blow lands 8 physical at its damage factor and which then bounces, rolls and stays, 24 at most, or, one throw in five by `KitRng`, a lit bomb that rolls with its fuse turning on it; a 0.2 s tell and a 6-point stab for a courier too close, then a leap back; hops over crates, rocks and low steps, short drops stepped down, a patrol's look back or skip, and flight when badly hurt; seven on the map: the clearing's meadow, the aqueduct, the mine's upper level, the cut's two floors and the troll bridge's two.
- **The troll's swipe and the marks** (`D-210`): under 90 px the troll swipes, a 0.3 s tell and a box hit ahead of it for 18 physical; a fresh alert shows "!" for 0.8 s and a search past its first 0.4 s shows "?".
- **Art and sound**: `tools/props.py` (the crates, the keg, the char overlays and their particle sprites), the goblin's rig, clips, knife, rock and bomb, the troll's swipe clips, the marks, icons and fitted cubes; eleven sounds and a crackle loop that follows the nearest burning crate.

### Changed

- **The troll** (`D-210`): its slam tells for 0.8 s, from 1.2, with a dust ring about its fist, a grunt and a shake by the courier's distance, and it recovers in 0.35 s, each kind with its own recovery (`KindInfo::recover`); the slam and the swipe kick each body by its mass, where every body took a small ball's kick.
- **The alert's sting** (`D-210`): it sounds once for a fresh alert and those it passes to, through `Sound::Alerted`, where the `spotted` cue played it on every regained sight (I10).
- **Example 01's save** (`D-210`): schema 12; `props` with the goblins' rocks, a thrown rock's credit in `throws`; `migrate` moves every save ID from schema 11's first placed orb's up by seven, past the map's goblins (`SHIFT_12`), taking schemas 7 to 10 through 11; a ball's array leaves its trailing nulls off, so a full pit with the map's 26 enemies and 14 props saves in 1,787,829 bytes, under 2 MiB.
- **Records**: the feedback plan's §3.3 landing and K3, K10 and K11, the 01 design's notes for (g), backlog rows for K3 and K10, known issues for the bat's "!", older saves without the new props, short keg falls and the indicative frame readings, example 01's READMEs and the register.

## [0.101.0] - 2026-10-23

Summary: M80, example 01's feel from the owner's notes of 2026-10-21 (plan archived at `docs/plans/archive/1.0/phase6-milestone-80-example-01-feel.md`; `D-209`), with no kit, engine, template or shell change: pushes, blasts and iron knock enemies back and the level's edge takes them; up to three longer black holes hum, collapse and sweep up small balls; iron is heavier, splats what it kills and refuses a spot it won't fit; a jump shoves off what buries the courier; blood, burning, a building chill and warned thaws; the sprays draw over the enemies; the gun holds nine rounds and reloads on R; every refusal and the missing actions sound; and 01 saves at schema 11, migrating 0.100's.

### Added

- **Example 01's feel** (`D-209`): the force push, a missile's blast and iron's blows knock enemies back through the kit's `knock_back` at each kind's pull (`toys::radial_push`), the troll standing; holes that hum on one shared voice, shrink over their last 0.5 s, collapse with a sound and a ring, and sweep up the small balls at their core, 12 a hole a step; iron's extra fall, its gore on a killing blow, its thud on a hard landing and its fit check before the spend; the jump's shove off bodies over and beside the courier, with a launch for a blocked jump that spends no air jump; blood on a blow to flesh or the courier, a spurt as bleeding starts, burning's embers, ember tint and glow, a chill whose slow and frost grow with its bucket, a cube that cracks before its thaw, the courier red for 0.12 s after a blow; key bursts that take a cosmetic burst's slot at the cap; the gun's `reload` on R and pad West, its click and rack, a warm muzzle light; refusals that say why (no mana, not ready, no room with a fizzle); sounds for the air jump, a spell switch, kills, the dummy, a dropped orb that pops and blinks, a strike's snap, a thaw, hard landings and the flamethrower's end; the small balls' pouring loop; a gravity-purple ramp for the push and the holes; nine particle configs and the cracked cubes.

### Changed

- **Example 01's tuning** (`D-209`): a black hole lasts 6 s, from 4, with three open at once and a third of the particles each; iron weighs 400, from 200, its scraps 25; the gun fires nine rounds 0.2 s apart, from twelve at 0.12 s, with a 0.1 shake; the troll's two chill stages become every freezable creature's graded slow; the hole draws under the actors and props; drips are denser and the flamethrower hotter; the force push and the shot are synthesized again; an enemy's kill plays a death sound with a shake and the dummy's a thump; the sprays' loops fade over 0.08 s, and small balls no longer play the place sound.
- **Example 01's save** (`D-209`): schema 11; `black_holes` holds every open hole; `migrate` moves schema 10's hole into the list and keeps the gun to nine rounds, taking schemas 7 to 9 through 10.
- **Records**: the feedback plan's §3.2 landing and K2, K4 and K7, the 01 design's notes for (f), backlog rows for K2, K4, K7 and the killing blow's cue, known issues for the kit's `knock_back` on a whole resist and P2's tint table, example 01's READMEs and the register.

### Fixed

- **Example 01** (`D-209`): an enemy thrown out of the level fell forever (X3); two open holes could overflow the particle cap (X4); a death's burst was lost at the burst cap (I5); a shot's push launched the troll at zero and locked its input for 0.2 s; a spray's loop stopped with a click (I12).

## [0.100.0] - 2026-10-23

Summary: M79, example 01's level and title pass from the owner's notes of 2026-10-22 (plan archived at `docs/plans/archive/1.0/phase6-milestone-79-example-01-level-title.md`; `D-208`): the kit's contact damage can push a target inside its window, and its platformer controller reports the body it stands on; example 01's lava is a surface the courier never sinks below, biting, burning and throwing toward the nearer bank, with a crust under the ice spray; an elevator is the only way to the mine's upper level and its fourth beetle; a beetle's paw and charge are drawn; the hollow's cave mouth is drawn, the ravine's pool ending against fallen stones; the difficulty picker shows a card for each difficulty in the template and 01; and 01 saves at schema 10, migrating 0.99's.

### Added

- **The kit's `ContactDamage::with_push_always` and `PlatformerController::ground`** (`D-208`): a touch whose request the resolution ignores for the target's invulnerability window still pushes it by its knockback, once a step, with no damage, flash or `Damaged` (scene `push_always`); the body a controller's last step ended standing on, not saved, none after a load until the step after its still first one. Additions in the break ledger; the `contact_damage` and `damage_resolve` rows within ±3 % of the code before them.
- **Example 01's level and title pass** (`D-208`): lava's crust under 0.5 s of ice spray, held 6 s, its cracks glowing in three stages, set with steam and a hiss; the mine's elevator, the only way up to an upper level on timber supports with a fourth beetle, starting when stood on and holding for an unsafe rider, with start and stop sounds and its cable from the gantry; a beetle's glint, dust and streaks as it paws and charges; the hollow's cave mouth drawn as its own rock, the ravine's pool running out against fallen stones, with vines, glowcaps, crystals and a stalagmite; a sizzle at lava's bite.

### Changed

- **The template's difficulty picker** (`D-208`): a card for each difficulty, Normal focused, each with its name, its rank's three squares and `game::difficulty_note`'s facts a line each; example 01's shell copy the same; `docs/getting-started.md` gives the note's form.
- **Example 01's lava** (`D-208`): a surface in physics layer 4 that only the courier's controller meets, its touch 16 fire every 0.1 s pushing up and toward the nearer bank past the window, where it bit 34; the lake two pools round its stone and the shelf pool a column wider; enemies' controllers leave layer 4 out.
- **Example 01's save** (`D-208`): schema 10; only what a save names takes a save ID, so an art change moves none; each basin's chill and crust and the elevator's trip are saved; `migrate` maps schema 9's IDs to their places, drops the old ping-pong deck and sets a courier saved in or under a lake on its nearest bank, taking schemas 7 and 8 through 9.
- **Records**: the feedback plan's §3.1b landing and K16 and K17, the 01 design's notes for the pass, the break ledger, example 01's READMEs, the template's README and the register.

### Removed

- **Example 01**: the steam and heat columns at the hollow's mouth (`steam_big`, `steam_small`, `heat`) and the pool's wall-edge tile at its east end.

### Fixed

- **Example 01** (`D-208`): a courier fallen into lava sank under its surface while the window ignored the next touches (feedback K16); the cave mouth's opening showed the ravine's far wall; the ravine's pool stopped in mid-air at the mouth.

## [0.99.0] - 2026-10-22

Summary: M78, example 01's quick fixes from the owner's notes of 2026-10-22 (plan archived at `docs/plans/archive/1.0/phase6-milestone-78-example-01-quick-fixes.md`; `D-207`): the kit sends `ImmunePart` for each part of a hit that an immunity drops, so example 01's fire and lava blow a frozen wisp apart; example 01's crawler lunge lands, its orbs glow and sound like potions with eight placed around the level, its death takes two seconds with a clip and a sound, its ambience is half as loud, its area titles are bold over no box, its staff light starts off, four more bats and a leashed crawler join the map, its cave ceilings close, and it saves at schema 9, migrating 0.98's.

### Added

- **The kit's `ImmunePart`** (`D-207`): an event for each part of a hit that the target's immunity drops (a resist factor of 0), sent in part order whether the rest of the hit lands or it is ignored, with the part's amount before the resistances, its kinds, source, position and flags; `HealthPlugin` registers its queue. An addition in the break ledger; `damage_resolve`'s rows within noise.
- **Example 01's quick fixes** (`D-207`): eight health orbs placed around the level from `level.json`'s `pickups`, never fading, a taken one gone through a save; red and blue halos on the orbs, a potion sound and a burst; the courier's death clip and a death sound; four bats, two in the aqueduct and two in the ravine, and a crawler at the falls' foot on a leash (`enemy.leash`); the crawler's wind-up, leap and landing clips; lava's frost touch, which blows apart what is frozen; Source Serif 4 Bold in 01's serif family.

### Changed

- **Example 01** (`D-207`): game over two seconds after the death, not three; ambience at half its volume; area titles bold, larger and letter-spaced over a shadow, with eased fades of 0.8 s in and 1.2 s out; the staff light off at a new run's start, a load keeping its own; a frozen enemy's touch set aside until the thaw; an orb's glow with no light of its own (`Glow` with `light` 0).
- **Example 01's save** (`D-207`): schema 9; `migrate` moves a schema 8 save's IDs at or above its player's up by the thirteen new map objects, and takes schema 7 through 8.
- **Records**: the feedback plan's §3.1a landing and K15, the 01 design's death clip and its quick fixes' notes, `docs/known-issues.md` (a dark light holds a light slot), the break ledger, example 01's READMEs and the register.

### Fixed

- **Example 01** (`D-207`): a crawler lunge that stopped flush against the player dealt nothing, since its touch was its body's width, and its wind-up fired at players on ledges far above; a frozen fire wisp ignored fire, since the kit dropped the part before any event, and lava never touched it; a lighter stripe under the ravine's and the hollow's ceilings, where the backdrop showed through; the area banner's box, its root panel's fill and border.

## [0.98.0] - 2026-10-22

Summary: M77, example 01's fifth stop, 01 (e) fixes (plan archived at `docs/plans/archive/1.0/phase6-milestone-77-example-01-fixes.md`; `D-205`), widened by the owner's prompt of 2026-10-22 to the engine and the template: the held spells' frame-time collapse and the full pit's per-ball scans are gone (from 0.97, release, the idle spawn 2.504 → 0.485 ms, an ice spray into air 13.740 → 0.569 ms, the frame-time harness 6.091 → 3.547 ms); core physics keeps a tilemap's collision proxies across steps (`D-203`) and queries keep their matching archetypes (`D-206`); the template's autosave writes over an older version's autosaves again (`D-204`); example 01 fixes its readouts, area titles, bloom, damage numbers, lightning, troll, crawler and death, halves its spell costs, turns its lantern into a staff light that burns mana and scares the crawlers, and saves at schema 8, migrating 0.97's.

### Added

- **Core physics keeps a tilemap's collision proxies** (`D-203`): the tile proxies, their pair grid, their spatial-index entries and each unchanged sensor's tile pairs come from a cache rescanned only when a map's collision layers, origin, tile size or the slop change; the tiles take a grid of their own while they outnumber a build's moving proxies, walked with the entity grid in one grid's order; the substep's passes walk the entity proxies alone. No result, order, event or digest changes; the `integrated` row's `physics_step` p50 5.38 → 4.71 ms, example 01's idle spawn 1.88 → 0.15 ms.
- **Queries keep their matching archetypes** (`D-206`): each query shape tests an archetype once and keeps the answer as a bit, keyed by its `matches` functions' addresses, and collects the matching slices before it iterates; example 01 builds 146 queries a frame over about 270 archetypes, and its frame-time harness reads 3.947 → 3.547 ms.
- **Example 01 (e)** (`D-205`): the staff light, a kit ability that burns 3 mana a second while lit, handed back at full mana, gutters out with a puff and a sound and relights at 10, labelled "Staff light"; the crawler's scared clip at the light's drawn edge, with a hiss and a puff of frost breath; an area banner of 01's own in the theme's heading face; a three-second fall before game over; a `player_hurt` cue event for a blow or the killing hit; a test of every constant that restates data; two sounds and two bursts from the generators.

### Changed

- **The template's autosave** (`D-204`): it writes to an empty autosave slot, then over one an older schema left that `migrate` refuses (`SlotState::Older`, "Saved by an older version"), then over the oldest, and over a damaged one only when nothing else can be written; never over a newer build's. An upgrader whose three autosaves came from an older schema autosaves again. Example 01 takes the shell by copy.
- **Example 01's save** (`D-205`): schema 8; `migrate` gives a schema 7 save the staff light's ability, and `lantern_guttered` is saved.
- **Example 01's tuning** (`D-205`): every spell costs half, mana comes back at 30 a second, the bowling ball every 0.3 s, the push every 1 s, the black hole every 0.5 s; creatures freeze 7.5 s, the troll 3 s at 1 × its threshold, its stun at 3 ×; bloom 0.22 → 0.6, its halos and the moon's glow following the Bloom option.
- **The dev profile** (P8, `D-205`): `tungsten`, `tungsten-kit` and example 01 at opt-level 1, beside `tungsten-core`: example 01's dev frames about 2.5 times faster (the idle spawn 2.627 → 0.974 ms, ice beside a full pit 15.188 → 5.549 ms).
- **Records**: `DESIGN.md` (the physics, queries and template paragraphs), example 01's README, the getting-started guide's autosave order, the template's README, the 01 design's "After (d)", the feedback plan's (e) landing, `docs/perf/benchmarks.md` (`D-203`'s and `D-206`'s results), `docs/known-issues.md` (the full-map scan out; `World::has`, the clip hash, the index's rebuild and the rotation's header reads in), two backlog rows (a cue filter for a tick, a draining effect) and the register.

### Fixed

- **Example 01's playtest bugs** (`D-205`): the held sprays' collapse (B1, P1–P6, each identical in outcome); the readouts on one line, health rounded up and mana down; area titles stacking; a troll that never froze and a stun out of reach; damage numbers that waited; a bolt that stopped at the cursor or snapped to a rod; a crawler parked at the light unexplained, reading a fixed light offset; the hurt sound on every burn tick; a held spray restarting each step the regeneration paid for; held small balls spending mana at the cap; a zoom that never came back to 1; the README's and the shatter hint's text.
- **The GPU's share of 0.97's level** (`D-205`): its extra GPU time was the integrated GPU's clock ramp after a longer CPU frame, gone with `D-203` (slow scene frames 44 % → 1 %); example 01's backdrop drops the quads its opaque tiles cover, frame for frame the same.

## [0.97.0] - 2026-10-22

Summary: M76, example 01's fourth stop, 01 (d) new level (plan archived at `docs/plans/archive/1.0/phase6-milestone-76-example-01-new-level.md`; `D-202`): a 430 × 72 map in six areas flowing into each other, a lantern clearing with the ball pit under a rope bridge, a broken aqueduct, a waterfall ravine, an ember hollow, an iron mine open to the sky and a troll bridge, each with its light, far strip and ambience loop; shots turn off the mine's iron and pass the bridges' wood, through a kit change: projectiles meet walls by their physics layers. Saves move to schema 7, refusing the old map's; the kit's hash holds.

### Added

- **The kit's projectile walls by layer** (`D-202`): `Projectile::bounce_layers` (every layer by default, so today's projectile stands) and `pass_layers` (none), set from data as `bounce_layers` and `pass_layers` lists of physics layers; a wall in a pass layer is passed, one in a bounce layer turns the shot while it has bounces left, and the rest end it; `ProjectileBounced`, `ProjectilePassed` and `ProjectileExpired::wall` with `WallContact` and `at_wall`; tiles meet as layer 0. The platformer recipe's bolt turns off armour and the top-down recipe's arrow passes hedges; `api/tungsten-kit.txt` gains 138 lines, with no break.
- **Example 01 (d)** (`D-202`): the new level from `tools/level.json`: six areas and five transitions, today's start kept; tile families (masonry with undersides and the pit's lining, wet rock, basalt, mine rock with iron cladding, the aqueduct's channel, the bridge's deck) with masks, variants and borders; cave backs, shoring and tunnel mouths, the gorge's far wall and the cut's far terraces under the review's far tint, unlit, behind their mist, with the far scaffold; 720 props and 21 clips (water, the river, pools, falls, the pour, lava and the lavafall) and the lava's heat haze; five far strips, a true-black night sky over the ravine, the mine and the bridge, which drop the woodland (the ravine the ridges too), and the ravine's mist, crossfaded over each border and held in view as the camera goes deep; a cave's light eased down with the moon out; six ambience loops; the ball pit, 24 × 32 tiles, with a chute at each end, a two-deck rope bridge and ten shelves up its middle; the aqueduct's way up its ledges, through a fallen span and over its channel's fallen spans, and the ravine's descent down rocks across the falls, with lifts up the aqueduct's third span and by the ravine's east ledges; the falls' mist and the steam and heat at the hollow's mouth animated; no spikes or roaming fireballs; the mine's iron in physics layer 2 and its wood and the rope bridge in layer 3; four loose iron blocks at markers on a fresh run; two lava basins that hurt and never go out; 13 enemies by area; the bullet turning off iron twice and passing wood with a splinter's sound, the missile banking once; C1's frame-time capture (`tests/game/frame_time.rs`, `perf-runs/20261022-e01d-frame/`, `total` p50 6.306 ms on the 48 × 20 pit, owed again on the 24 × 32 one); 207 tests.

### Changed

- **Example 01's save** (`D-202`): schema 7, the trait's default `migrate`, so schemas 1 to 6 are refused and their slots read "Damaged"; schema 4's and 5's migrations and their fixtures are gone. A full pit with the map's 13 enemies saves in 2,079,145 bytes.
- **Records**: `DESIGN.md`, example 01's README and `tools/README.md`, the 01 design's "As built (M76)", the kit catalogue's wall row, `docs/known-issues.md` (the light cull's ties past 16), two backlog rows (a cue event for wall meetings, materials on tiles), W10's C1 follow-up and the register.

## [0.96.0] - 2026-10-21

Summary: M75, example 01's third stop, 01 (c) bestiary (plan archived at `docs/plans/archive/1.0/phase6-milestone-75-example-01-bestiary.md`; `D-201`): five enemies, a fire wisp, a frost crawler, a rust beetle, a cave bat and a cave troll, patrol, see the courier along a clear line, alert their neighbours, chase, attack after a tell, search and return on the kit's state machine; they hurt each other, scale with the difficulty, drop health and mana orbs and bring in a combat music layer; the troll slams, lifts and throws; and saves at schema 6 keep every enemy, migrating 01 (b)'s. The kit gains saved forms for `StateMachine` and `TopDownMover`, `StateMachine::pending` and `set_held`, `Hitbox::set_hit_targets` and `ContactDamage::set_touches`, and its hash holds.

### Added

- **The kit's exact saves** (`D-201`): `StateMachine<S>` serializes its state, previous state, elapsed, pending `go`, first visit and hold, so a loaded machine runs no enter hook again and enters a pending `go` once; `pending()`, `set_held()` and `is_held()`, a held machine's visit skipped whole; `Hitbox::hit_targets` and `set_hit_targets`; `ContactDamage::touches` and `set_touches` with `ContactTouch`; `TopDownMover`'s saved form, its kept velocity carried through a loaded mover's still first step. The top-down and shmup recipes resume a guard mid-swing and a drone mid-volley exactly; `api/tungsten-kit.txt` gains 63 lines, with no break.
- **Example 01 (c)** (`D-201`): the five enemies on the map's last layer, `enemies`, and in the summon slot, six at most; line of sight, alerts and dormancy; the beetle's shell, which turns bullets off its front and takes 01's hits whole from behind; the bat's roost and dive; the troll's slam, its hold of an iron block, a bowling ball or a frozen enemy or dummy, and its throws, credited to it at its damage factor; health and mana orbs rolled on `killed` and drawn by the player's `pickup_radius`; the combat layer over the exploration loop; ice cubes fitted to each kind's hurtbox, with icy particles; generated art, sixteen sounds and the combat loop; 209 tests.

### Changed

- **Example 01's save** (`D-201`): schema 6, with the enemies (their movers, machines, knowledge, health and effects, their attacks' targets and touches, a troll's hold), the throws in flight and the orbs; a schema-5 save migrates, its save IDs from the player's moved up by the map's nine enemies, and its player gains the orbs' magnet.
- **Records**: `DESIGN.md`, example 01's README, the 01 design's "As built (M75)", `docs/known-issues.md` (the lit flash answered, a loaded top-down mover's still step, the hazards' contact times, a shot ended past iron or a beetle's front, a left-facing troll's overlays), two kit rows in the backlog and the line-of-sight row's alert, and the register.

## [0.95.0] - 2026-10-21

Summary: M74, example 01's second stop, 01 (b) elements and weapons (plan archived at `docs/plans/archive/1.0/phase6-milestone-74-example-01-elements-weapons.md`; `D-200`): example 01's hits are typed on the kit's damage types with crits, its targets take the kit's effects and ailment ladders and its bodies keep their own element states, thermal shock, shatters, steam bursts and conduction run through a saved queue capped per step, lightning strikes from the sky onto rods, a gun fires from a magazine, damage numbers float by type, a training dummy stands in the clearing and a summon slot places more, first-time hints toast, and saves at schema 5 migrate 01 (a)'s. The kit gains `Effects::set_source`, `float_label`, `DamageKinds::label_style`, a rung's `blocked_by` and `DamagedPart::crit`, and its hash moves.

### Added

- **The kit's additions** (`D-200`): `Effects::set_source(serial, source)` names a loaded instance's source again; `float_label` floats a game's number in a `LabelStyle`; `DamageKinds::label_style` reads the style a type's label takes; `AilmentRung::with_blocked_by` and `blocked_by` in data, a grant still pending in the step counting as carried by ancestor; `DamagedPart::crit` and `with_crit`. Six recipes join the top-down and shmup fixtures; `api/tungsten-kit.txt` gains 14 lines and the components snapshot 1, with no break.
- **Example 01 (b)** (`D-200`): a damage model on `damage.physical`, `damage.fire`, `damage.cold` and `damage.shock` with their ladders and 5 % crits; the endings in `Cascades`, at most 48 a step; lightning in slot 4 with rods and a six-jump chain; the gun on `shoot` (left mouse, RT), twelve rounds, one decision a bullet a step; damage numbers merged by type, a crit's at once in yellow; the training dummy in the Lantern clearing and the summon in slot 0, its type turned by E and Q; hints for the first freeze, shatter, steam burst and shock; generated art (the bolt, the status overlays, the dummy, the icons, the muzzle flash and the tracer), nine particle configs and nine sounds; 159 tests.

### Changed

- **Example 01's save** (`D-200`): schema 5, with the dummies, the map's gone ones, the cascades, the bullets, the hints, the summon's type and the player's ailment buckets, effect sources and reload; a schema-4 save migrates, its save IDs from the player's moved up by the map's one dummy.
- **The kit hash** moves to `0x3334_9665_de0c_501a`, through the top-down fixture's chilled rung, now blocked by chilled.
- **Records**: `DESIGN.md`, example 01's README and tools README, the 01 design's "As built (M74)", `docs/known-issues.md` (the kit's unsaved queues, `charges.all` refilling from the first spent charge, the lit sprites' flash and effect sources), four kit rows in the backlog and the register.

## [0.94.0] - 2026-10-21

Summary: M73, the template final pass (plan archived at `docs/plans/archive/1.0/phase6-milestone-73-template-final-pass.md`; `D-198`, `D-199`), the owner's request of 2026-10-20 before 01 (b): UI text takes letter spacing; the template's continued runs survive their first seconds, its toggles take their first click, its saves rotate through three autosaves the player can turn off and ask before an older version's save loads, its settings gain Bloom, a 75 % UI, a smaller outlined slider thumb and Uncapped from 60 fps, its game over lands as a band over a pixelating world, its play area clears to black, its sample gains a still enemy and its builds a Windows icon; example 01 takes each shell change by copy, and every maintained doc was read and brought to the tree. `templates/basic/tests/fixtures/title.png` moved twice, for the 75 % UI and the black clear (sha256 `304c9257…cd311f` → `9ac6dc5a…30052a` → `9f7141e4…e49581`); no hash moves.

### Added

- **Letter spacing on UI text** (`D-198`): `TextOverrides::letter_spacing`, in em, passes down the tree with the other text properties, a non-finite value ignored; a theme file sets it as `text.letter_spacing`; the debug views pin it at 0. One break-ledger row.
- **The template's Autosave and Bloom options** (`D-199`): `GameOptions::autosave` on the Gameplay tab and `GameOptions::bloom` on the Display tab, both on by default; while Bloom is off the shell's one `PostStack` edit a frame takes the game's Bloom passes out, and puts them back when it comes on, so a game builds its stack whole.
- **A still enemy and a Windows icon** (`D-199`): `enemy_still` stands at the sample's second orbiter's place; `templates/basic/tools/icon.py` draws the gem into `windows/icon.ico` and `windows/icon.res`, which `build.rs` links into a Windows MSVC build, its `--check` in `just script-test`.

### Changed

- **The template's saves** (`D-199`): three autosaves, `autosave_1` to `autosave_3`, written in turn (the run's last while no fixed step has run since, else the first empty, else the oldest) while the Autosave option is on, a 0.93 `autosave` renamed into them at the shell's start; Continue and the Load screen ask before a save an older version wrote loads (`shell::older`); the save screen groups autosaves and slots, each row its name and muted details.
- **The template's settings and screens** (`D-199`): the frame-rate limit runs from 60 to 480 fps beside an Uncapped toggle; an unset UI scale applies as 75 % (`theme::UI_SCALE`); an 18-unit slider thumb outlined in `#0b0c10`; each tab's Reset resets its own rows; game over's "YOU DIED" band fades in over 1.6 s while the world pixelates and dims, then its buttons; the window clears to black; `src/shell/` within 2,900 lines of code and `src/` within 3,400.
- **Example 01 and the repository check** (`D-199`): example 01 copies each shell change; `check_shell_copies` holds each shell example's `assets/ui/themes/shell.json` to the template's.
- **Records**: `DESIGN.md`, the getting-started guide, the template's `AGENTS.md`, READMEs and tools README, example 01's READMEs, `docs/{agent-setup,assets,known-issues,LLM_INDEX,README,releases,validation}.md`, W12 and the W4 ledger.

### Fixed

- **The template's death loop** (`D-199`): a continued run's player spawns under `spawn_grace`, 2.5 s of `status.spawning`, which every enemy's touch filters out, so a save made within an enemy's reach no longer dies again on each load.
- **The template's toggles** (`D-199`): a Settings toggle takes its first click, right after the screen opens or its tab changes.

## [0.93.0] - 2026-10-20

Summary: M72, example 01's first stop, 01 (a) (plan archived at `docs/plans/archive/1.0/phase6-milestone-72-example-01-rebuild.md`; `D-197`): example 01 rebuilt from scratch as a game on the template, run from its own folder with the template's shell byte for byte, its player on the kit's platformer controller with an air jump, eight spells on the kit's abilities paid in mana on its effects, a HUD, a headless playthrough and saves that load back to themselves. The kit gains air jumps, the `restore` payload, `suppressed_by` and saved runtime state for its controller, path follower and random stream; the template's due autosaves are captured after the last frame's flush; the release archives run the platformer from its folder. With them ship the session tiers (`D-195`) and the players' release archives (`D-196`). No hash moves.

### Added

- **Air jumps, restore and suppression, and saved state in the kit** (`D-197`): `PlatformerController::with_air_jumps`, `air_jumps` in data, `air_jumped` and `air_jumps_left`; an effect's `restore` payload (a stat's base raised up to another stat's value) and `suppressed_by` (tags that hold a running instance); serde for `PlatformerController` (its filter and first step left out), `PathFollower` and `KitRng`, which saves its generator's words through `Pcg32`'s new serde in `tungsten-core`; `World::component_types`; the recipes of a mage's mana, a runner's stamina and an air jump onto a ledge.
- **Example 01 on the template** (`D-197`): `examples/01_platformer` with its own `tungsten.json`, `input.json` and `assets/`, the template's shell in `src/shell/`, and the game in `src/features/` (level, player, run, audio, toys, elements, spells): the level's placements as Tiled object layers of generated prefabs, eight spells with mana and a HUD of health, mana and the spell bar, saves of schema 4, generated art for the bowling ball, the spell icons, the toss, the aim frames and the lantern's cast, generated music and sounds, a README that maps each mechanic to its kit item, and 105 tests, the save round trip, coverage and divergence and a scripted playthrough among them.

### Changed

- **Session tiers** (`D-195`): a stop's own `tier` in `docs/plans/1.0/roadmap.json` sets its session stages' model and effort ahead of `D-151`'s rule, and example 01's four stops run every plan and run session on Opus 5.5 at max.
- **Release archives for players** (`D-196`): each platform's release is one zip, `tungsten-examples-<version>-windows-x64.zip` or `-linux-x64.zip`. Its top folder holds the launchers under player-facing names from `TITLES` in `scripts/release.py` (`Platformer`, `Benchmark`, `Template`), a README written for players, `LICENSE.txt` and `THIRD-PARTY-NOTICES.txt`, and a `data/` folder with the builds and the files they read, which the launcher (`tools/launcher`) runs them from. The notices file ends with the Rust standard library's notices, converted from the toolchain's HTML to plain text.
- **The template's autosaves** (`D-197`): `shell_save` captures the due autosaves at the start of `PreUpdate`, after the previous frame's command flush, so a save holds a cast's cost and its spawn; a requested autosave waits until `capture` returns a save.
- **Smoke, the repository check and the archives** (`D-197`): an example whose folder holds `tungsten.json` runs from it in `just smoke` and loads its manifest as its own root in the manifests test; `just repo-check` holds each example's `src/shell/` to the template's; a folder game ships `tungsten.json`, `input.json` and `assets/` under `data/<folder>/`, and the launcher runs `Platformer` from `data/examples/01_platformer/`.
- **Records**: `DESIGN.md`, the getting-started guide, `docs/validation.md`, `docs/releases.md`, known issues, the backlog, W12, W1, w13, example 01's design and the LLM index.

### Removed

- **Debug archives and the HTML notices** (`D-196`): releases no longer ship `tungsten-debug-*` archives, `THIRD-PARTY-NOTICES-rust-std.html` or a Linux `.tar.gz`; packaging strips each Linux binary, `release.yml` no longer uploads the PDBs, and the release guide's crash-report check on a released build is gone. The crash-report probe stays in the build jobs.
- **Example 01's old code** (`D-194`, `D-197`): its hand-written systems, extract, death screen and restart, the orbs and their bindings, and the generated `src/level_layout.rs`.

## [0.92.0] - 2026-10-20

Summary: M71, the example fixtures stop (plan archived at `docs/plans/archive/1.0/phase6-milestone-71-example-fixtures.md`): examples 03, 04 and 05 and example 01's lighting fixture become one test-only crate, `examples/03_fixtures` (package `example-03-fixtures`), whose `TUNGSTEN_FIXTURE` picks the `post`, `transition`, `ui` or `lighting` scene. It keeps 14 smoke rows and three of `just visual`'s suites, with every capture byte-equal and the two UI fixture PNGs unchanged, and stays out of the release archives. The template's shell is the only UI reference. No hash moves.

### Added

- **The fixtures crate** (`D-193`): `examples/03_fixtures`, a library and a binary run from the repository root. Its scenes are `post` (04's), `transition` (03's), `ui` (05's, the default) and `lighting`, five lit `walk_*` sprites beside an unlit quad under example 01's M29 lights. It has one manifest, the union of the three, each sprite on a file of its own; the post, transition and UI pixel tests; seven of the UI lab's 19 headless screen tests, the engine rules the template's tests do not reach; and the UI sprite generator with the fixture capture commands in `tools/README.md`.

### Changed

- **Smoke and visual** (`D-193`): `just smoke`'s 14 fixture rows, M29's among them, run `example-03-fixtures` with `TUNGSTEN_FIXTURE`, and the stub test checks the scene; `just visual`'s post, transition and UI lines test the crate.
- **Release archives** (`D-193`): `scripts/release.py`'s `NOT_SHIPPED` leaves the crate out of `examples()`, the licence data and the archive, and `release.yml` builds without it.
- **Example 01** (`D-193`): `TUNGSTEN_LIGHTING_FIXTURE` moved to the crate's `lighting` scene, and what only it used is gone: the orbiting lights, their system and types, and the lit player and balls. The default frame is unchanged.
- **Records**: `DESIGN.md`'s status line, workspace-root sentence and the UI fixture, routing, world-label, control, prompt and listening-host sentences; the getting-started guide, `docs/assets.md`, known issues, the LLM index's rows, example 01's design and the template's visual test comment; the register and the w12 file.

### Removed

- **Examples 03, 04 and 05** (`D-193`): `examples/03_scene_state`, `examples/04_shader_playground` and `examples/05_ui_lab`, with the twelve UI lab screen tests that the template's or the engine's tests cover; `docs/showcase/`, the README's row for it and the two quick-start lines.

## [0.91.0] - 2026-10-20

Summary: The template polish, its playtest passes and the template audit, the roadmap's w12qa (the polish plan archived at `docs/plans/archive/template-polish.md`; the audit as bounded maintenance with no saved plan, `D-140`): `templates/basic` gets a serif title, mono numbers, scrims and cards over the screen below, quick motion and a run curtain, a UI sized from the window's height under a floor, eleven save slots, quit questions, sprites, sounds and music of its own, and a sample that eases, shoots and fights four red enemies; the audit fixes the shell's focus loss, display keys, exit save and failed deletes and holds the template's kit catalogue to the kit. The engine gains the monitor's modes, shipped volumes, a window-relative UI scale and a danger colour, and the kit's top-down mover eases. No hash moves.

### Added

- **The template's engine opt-ins** (`D-184`): `MonitorInfo` and `VideoMode`, the current monitor's size, refresh and modes, as a resource `App` keeps; `AudioConfig`, `tungsten.json`'s `audio` section, with `shipped_volume`, which unset volumes return to; `ScaleFactor`'s reference height and minimum viewport; `ColorTokens.danger`. A game that sets none behaves as at 0.90.
- **Mover easing** (`D-185`): `TopDownMover::with_acceleration` and `with_deceleration`, and the scene form's optional `acceleration` and `deceleration`.
- **The template in the release archives** (`D-186`): `release.yml` builds the template with the examples at every CPU level, `scripts/release.py` stages its files under its own folder, and the launcher runs it from there.
- **The kit catalogue check** (`D-192`): `check_kit_catalogue` in `scripts/check-repo.py` fails `just repo-check` when a template's `AGENTS.md` lacks a scene component, data kind or cue event that `api/tungsten-kit-components.txt` lists, and `just checks` recommends it when that snapshot moves.

### Changed

- **The template polish** (`D-187`): the shell gets a serif title, mono numbers, scrims and cards over the screen below, quick card motion and a curtain for run changes, a UI sized from the window's height under a 731 × 411-unit floor that keeps its layout at every UI and text scale, slider readouts, a frame-rate slider with Unlimited, 80 % shipped volumes, window sizes from the monitor, eleven save slots, quit questions and no mute hotkey; the sample eases in and out, shoots at the cursor, mends a target dummy, takes a heal and a speed pickup, frames its play space at any window size and plays synthesized sounds and two original music loops; `SaveGame` goes to schema 3.
- **The playtest passes** (`D-188`–`D-191`): sprites of their own for the bolt, the target dummy, the gem and the pickups, drawn by `tools/sprites.py`, with hit circles their size; four red, spinning enemies that move, take three hits and come back, the hazard among them; a hurt sound; game over in red, "You died" over a darkening scrim with a sting and music of its own; Apply for the window mode and size; a larger title kept on one line under a text-scale cap, smaller buttons further below it and a title song; no Gameplay Options on pause; the kit's shapes and the aim on the sprites' middles; a menu-wide confirm; window sizes with their aspect ratios; a faster, longer shot that bursts into sparks; bodies that keep the player out of the enemies and the dummy; a harder hit shake; the UI scale offered 50–200 %, a 30-fps floor, and the engine's text scale down to 50 % (`D-188`).
- **The template audit** (`D-192`): countdowns on `Timer`; the sample tags its damage-number wearers through one query and drops `GemSlot`; the template's `AGENTS.md` names every kit component, data kind and cue event and where the engine's own components are documented, and, after a cold start that built a game from the template alone, words its rules on features, kept spawns, queries, the shell names a game may lean on and the gameplay options plainly; the getting-started guide's player prefab, label face and layout match the template, with what goes with the sample, `cargo fmt` after `new`, and pointers to scene files, collision layers, the engine's own components, materials, a camera with no target and `KitRng`; the template's tests read the game's title from `tungsten.json`, and the title's song and game over's music are tested with the shell's screens.
- **Records**: decisions 184 to 192 with their marker lines; `DESIGN.md`'s template sections and the status line; the template's `AGENTS.md`, `README.md` and `tools/README.md`; the getting-started guide; the w12 file's follow-up; the backlog, with a `spawner` area and cap; known issues (F9 and F11 narrowed to the engine, `new`'s formatting, the template's licence terms); `docs/assets.md` on what a game's own check covers; the API snapshots and the W4 ledger for the additions and `ColorTokens.danger`'s break; `docs/releases.md` and the launcher for the template's archive.

### Fixed

- **The template's shell** (`D-192`): a focus loss during a screen change, such as a run's curtain, pauses once gameplay is back on top; F11 and F9 are kept in `Settings` and saved, so a later Settings change or a restart no longer undoes them; closing the window from the Settings screen saves its changes, a question on screen taking its safe answer first, so a window mode not yet kept reverts; a slot delete that fails keeps the slot read-only and says so.
- **Rustdoc and the check's wording**: the table in `tungsten::core::component_registry` gains `rigid_body`'s `layers` and `mask` (`D-178`), `CameraMode` and `camera_update_system` say what a game may write, and the content check's error reads "found 1 error" for one (`D-192`).

## [0.90.0] - 2026-10-19

Summary: M70, W14b (plan archived at `docs/plans/archive/1.0/phase6-milestone-70-project-cli.md`): `tungsten`, the engine's command line for a game project, in `tools/cli/`: `new` makes a game from the template pinned to the release tag, `check` loads every file a game reads inside the game's own build behind the `TUNGSTEN_CHECK` handshake and reports every error with its file, and `package` writes a portable Linux x86-64 players' archive with its notices and a debug archive; `just template-check` runs all three on `new`'s output at every release. No hash moves.

### Added

- **The command line** (`D-182`): the `tungsten-cli` package, binary `tungsten` with `doc = false`: `new <path>`, `check` and `package`, `-h`/`--help` and `-V`/`--version`, exit 0, 1 or 2 for a usage error; `check` and `package` need the game's engine at the command line's version and name the `cargo install` line otherwise; arguments parsed by hand and no new crate.
- **`tungsten check`** (`D-182`): `tungsten.json` and `input.json` through the engine's loaders, then `cargo run` with `TUNGSTEN_CHECK`: `App::new` resolves no user folder and `App::run`, in place of the window, checks the manifest roots (every path inside the game's folder), each sprite with its siblings, the animations, themes, materials, sounds, tilemaps, particle configs, data entries and prefabs, each map's objects and every unlisted JSON file as a scene, against everything the game's plugins registered, and writes every error with its file; core's `ManifestIssue`, `ResolvedManifest::load_for_check` and `StagedLoad::commit_for_check` share their bodies with the first-error loaders.
- **`tungsten package`** (`D-182`): on Linux x86-64, a release build with `RUSTFLAGS="-C target-cpu=x86-64 -C link-arg=-Wl,--build-id"` (a set `RUSTFLAGS` refused), the binary staged with `tungsten.json`, `input.json`, `assets/` and the game's licence files, the debug split checked by build-id and `.debug_line` (`D-120`), the staged binary's check from the stage, the notices by `D-122`'s rules ported to Rust (the engine's crates under its `LICENSE`, a game's own `licenses/clarifications.json`, a drift test against `release.py`), and `dist/<name>-<version>-<target>.tar.gz` with its `-debug` twin, written by `tar`.
- **`tungsten new`** (`D-182`): the template embedded at the build under the folder's name, both engine lines on `v<version>`, the workspace's profiles and lock; it never overwrites.

### Changed

- **`just template-check`** (`D-183`): it runs on `new`'s output: the pin, a clean check, the build, tests and smoke run, `tungsten package` into `target/package-check` and its archive's smoke run, two files outside the stage, five seeded content errors and two config errors; the floor's default rises from 3 to 6 GiB.
- **The API**: `ManifestError` gains `OutsideFolder`, a break with its ledger row, beside a row of additions for the freeze; `api/tungsten-core.txt` moves and `api/tungsten-cli.txt` holds the help (`D-183`).
- **Records**: decisions 182 and 183 with their marker lines on `D-106`, `D-107` and `D-123`; `DESIGN.md`'s template paragraph, an M70 section and the status line; the template's `AGENTS.md`, which `just ctx` now budgets at 12 KiB and 100 lines, `README.md` and a `.gitignore`; the getting-started guide's start and a Check and package section; the validation matrix's template and CLI rows, the release guide's outside check and `just checks`' routes; the template and CLI row of `docs/LLM_INDEX.md`; w14, Q20 answered by its default, two backlog rows and four known issues.

## [0.89.0] - 2026-10-19

Summary: M69, the W12 shell (plan archived at `docs/plans/archive/1.0/phase6-milestone-69-template-shell.md`): `templates/basic` becomes a shell every game copies unchanged (title, pause, game over, save and load over an autosave and three slots, tabbed settings with a Display tab, keybindings, a confirm dialog and toasts, in a dark, square theme) and a sample game it deletes, joined through a six-name seam within a line budget; the engine gains an exit request with one last frame for quit and window close, and the player's frame-rate limit. No hash moves.

### Added

- **The exit request** (`D-180`): `request_exit`, `Exiting` and `ExitReason` at the umbrella's root; the frame after a request runs whole, render included, with `Exiting` present, and is the run's last; the window's close button runs its last frame at once from the event, so a minimized window still ends after it; `Harness::request_close`, and `step` keeps the last frame's draw, audio and count; `engine_exit` and the smoke exit end the run as before.
- **The player's frame-rate limit** (`D-180`): `FrameRateCap` (`Uncapped`, `Fps`) with `Settings::frame_rate_cap` and `set_frame_rate_cap`; the file's `display.frame_rate_cap` holds an integer of at least 1 or `"uncapped"`, and any other value sets the file aside; `Config::apply_settings` layers it under `TUNGSTEN_DISPLAY_FRAME_RATE_CAP`, and `apply_settings` sends it with the display request.
- **The template shell** (`D-181`): `templates/basic/src/shell/` with the title and its difficulty picker, pause, game over with Retry, the save and load screen, tabbed settings (Display, Audio, Interface, Controls, Gameplay) whose window changes revert after 10 s, keybindings with a 5 s capture, a device check, a swap and resets, a confirm dialog with a countdown, toasts on the real clock, `shell::goto` applied by `shell_flow`, four slots with fixed autosave triggers and per-slot read-only, `GameOptions` in their own store, pause and mute on focus loss, and the theme `assets/ui/themes/shell.json`; the seam in `game.rs` and `save.rs`; the sample in `src/sample/` with its HUD, its difficulty as the `max_health` base and `SampleRun`; damage numbers as the `labels` cue rule behind a tag; 85 tests in `tests/game/`, among them every screen's fit at 731 × 411 and 1920 × 1080 UI units, and the title's pixel test in `just visual`.

### Changed

- **The template** (`D-181`): `src/states.rs` and `src/components.rs` give way to `src/shell/`, `src/sample/`, `src/game.rs` and `src/save.rs`; `SaveGame` goes to schema 2, migrated from 1; `main.rs` turns `engine_exit` off, and `input.json` binds `state_pause` to P, Escape and Start; the engine's debug HUD starts hidden (F4 shows it); the schedule snapshot moves.
- **Records**: decisions 180 and 181 with their marker lines on `D-159` and `D-123`; `DESIGN.md`'s frame loop, its template section, an M69 section and the status line; the template's `AGENTS.md` and `README.md`; the getting-started guide; the w12 and w13 files; the backlog's eight rows; known issues (the F9 and F11 row); the template row of `docs/LLM_INDEX.md`; the API snapshots, additive with no ledger row.

### Fixed

- **The template's camera shake** moved nothing (known issues): the sample sets a shake that the Screen shake option scales.
- **No exit from game code** (M59 Q14, known issues): a menu's Quit calls `request_exit`.

## [0.88.0] - 2026-10-19

Summary: M68, W6b and W6c (plan archived at `docs/plans/archive/1.0/phase6-milestone-68-layers-audio-buses.md`): collision layers and masks on bodies, sensors and spatial queries; every sound on the music or effects bus, whose volumes the player sets and keeps; a voice from every play that fades, sets or stops; a voice limit per sound; linear gain ramps, a clamp and stereo channel mapping in a mixer that never allocates; a 1,024-command ring whose overflow waits in order, with a latch that resynchronizes a stalled callback and rebuilds a lost device; the UI lab as the listening host. No hash moves.

### Added

- **Collision layers and masks** (`D-178`): `RigidBody::layers` and `mask`, one bit per layer 0 to 31, with `DEFAULT_LAYERS`, `ALL_LAYERS`, `with_layers`, `with_mask` and `meets`, and `RigidBodyBundle::with_layers` and `with_mask`; two bodies touch only when each one's mask holds a layer the other is in, the pair build and repair, the safety net and the arrival pass skipping the rest; a sensor reports what its own mask holds; `SpatialFilter::with_mask`; tiles in layer 0 meeting every layer; a sleeper's or a support's changed layers wake the island; `rigid_body`'s `layers` and `mask` lists.
- **Buses and voices** (`D-179`): `AudioBus` (`Music`, `Effects`), `Voice` and `MAX_VOICES` at the crate root; `AudioCommands::play_faded`, `stop_voice`, `set_voice_volume` and `set_bus_volume`; a manifest sound's `bus` and `max_voices`, kept per sound by `SoundRegistry` (`set_bus`, `get_bus`, `set_max_voices`, `get_max_voices`) and set by `load_sounds`; `Settings::bus_volume` and `set_bus_volume` with the file's `bus_volumes`, which `apply_settings` sends for every bus and startup queues when set.
- **The mixer and the ring** (`D-179`): a callback-owned mixer of 64 voice slots that never allocates, each voice at its volume × its bus × the master, gains ramping linearly per frame (fades, at least 10 ms for a voice change or a stop, 10 ms for the master and the buses), a sound's oldest one-shot ending before its oldest loop at its limit, the mix clamped to [-1, 1], stereo into a wider device's first two channels and the mean on a mono one; the stage caps a frame's plays of a sound at its limit; a 1,024-command ring whose overflow waits in order behind `AudioSystem::flush`, called every frame, one-shot plays dropped only while 4,096 wait and a queue past 65,536 resynchronized from the outbox's latch; a callback takes at most 1,024 commands before it renders.
- **The lost device** (`D-179`): the error callback only flags a lost stream (`DeviceNotAvailable`, `StreamInvalidated`) or counts other errors, logged at most once a second; the stage drops the lost stream, opens the default device again and replays the latch's master, buses and loops into the new ring, trying every two seconds.
- **The listening host** (`D-179`): the UI lab's play state fades `music_main` in over a second and out over half a second, its settings screen gains Music and Effects sliders (an effects change plays `sfx_blip`), and M crossfades the music into a new voice over two seconds; the root manifest puts `music_main` on music and `sfx_blip` on effects.

### Changed

- **API breaks** (`D-178`, `D-179`; the W4 ledger): `RigidBody` gains two public fields, and the workspace's three struct literals moved to its constructors; `AudioCommand` and its `Play` turn `#[non_exhaustive]`, `Play` gaining `voice` and `fade` and the enum `StopVoice`, `SetVoiceVolume` and `SetBusVolume`; `play`, `play_looping` and `play_with` return the `Voice` they start; `SoundEntry` and `ResolvedSound` gain `bus` and `max_voices` and turn `#[non_exhaustive]`; `AudioSystem::send` waits for room instead of dropping.
- **Records**: decisions 178 and 179 with their marker lines on `D-033`, `D-065`, `D-154`, `D-156`, `D-029`, `D-034` and `D-159`; `DESIGN.md`'s M68 section, its Physics and Audio sections and the status line; known issues (two recorded limits); the asset doc's Sound row; the W4 ledger's six rows; the w06 file; the backlog's four rows; the API snapshots.

### Fixed

- **Audio's known issues** (`D-179`): a device with more than two channels read three source frames per output frame; a `Play` could grow a vector in the callback; full rings dropped commands; a lost or switched output device left the game silent for the session and the error callback logged on the audio thread at every underrun (App 4); the summed output had no clamp (App 6).

## [0.87.0] - 2026-10-18

Summary: M67, W13k (plan archived at `docs/plans/archive/1.0/phase6-milestone-67-kit-effects-abilities.md`): the kit catalogue's E, effects, abilities, curves, offers and levels as data kinds and scene components, every kit payload queued for one `effect_resolve` after the damage; the ailment ladder on `damage_types` entries, fed by typed parts and climbed from the top down; a periodic flag through the pipeline; the hitbox window; four cue events and two actions; twelve recipes in the four fixtures. The template's hazard slows the player.

### Added

- **Effects** (`D-177`): `Effect` and the `effects` kind (timed, infinite or instant; a payload of typed damage or a heal, once or each period, a periodic hit passing the invulnerability window and starting none; stacks with `refresh` and `expire` rules; modifiers on the target's `Stats` and `Resist` per stack; granted and blocking tags; a `scale` curve into the duration, the payload and the modifiers; an `on_expire` transition); `Effects`, the scene component's pending list and instances with a granted-tag table, and `EffectInstance`; `EffectRequest` applied at once or queued, `Applied` and `end_effect`; `EffectApplied` and `EffectExpired`; `Curve` and the `curves` kind; `EffectsPlugin`, with `effect_tick` after `stats_apply` and `effect_resolve` after `damage_resolve`.
- **Abilities** (`D-177`): `Ability` and the `abilities` kind (a trigger by action, by interval or by hand; a cost in a stat's base; a cooldown at `cooldown_rate`; charges with a refill; a target of the entity, its aim, the nearest or a random live match; payloads of a spawn, an effect, an impulse or a hitbox window); `Abilities` by ID or `#<index>`; `use_ability` and `Used`; `AbilityUsed`; `AbilitiesPlugin`, with `ability_tick` after `action_input` and `aim`; `Hitbox::with_window`, `arm`, `is_armed` and `window`, a windowed hitbox hitting only while armed.
- **Levels** (`D-177`): `Level` and the `level` scene component, a counter climbed along a curve, at most 16 levels a step; `Offers`, `Offer` and the `offers` kind, drawn by weight without replacement, an effect or an ability the game's `choose` applies; `LevelUp`; `LevelPlugin`, with `level_tick` before `cues`.
- **Ailments** (`D-177`): `ailments` on a `damage_types` definition, a ladder of `AilmentRung`s inherited down the dotted tree and climbed from the top down, with `needs`, `requires`, `chance` and `window`; `AilmentThreshold` (`ailment_threshold`, times the `ailment_threshold_mult` stat) and `AilmentBuckets`; `ailment_feed` after `damage_resolve`, filling a bucket per resolved ladder from each typed, non-periodic `DamagedPart`, and `ailment_tick` draining it over the first `needs` rung's window.
- **Cues** (`D-177`): the events `effect_applied`, `effect_expired`, `ability_used` and `level_up`; the actions `effect` (queued on the subject from the other, or on the other from the subject) and `ability` (use or refill); `CueAction::effect`, `ability` and `refill_ability`.
- **Proof** (`D-177`): twelve recipes across the four fixtures (a burning slime, a wand on an interval with a dash, a volley with ammo, gems into levels and an offer, chill then freeze with a thaw immunity, a poison by chance, a corrupting wither, a cannon that reloads, a pulse once per window, a regen, a haste, an inline effect and a level that grants an ability), stacking, expiry and the ladder at three frame rates, the seven edges pinned with their plugins alone and the set reversed, and the kit bench's 39 rows (`effect_tick`, `effect_resolve`, `ailment_tick`, `ailment_feed`, `ability_tick` and `level_tick` new) within the per-entity bound.
- **Template** (`D-177`): the hazard's `hit` cue applies `slowed`, a `data.effects` entry, to the player, whose `stats` declares `move_speed`; the README, `AGENTS.md` and the getting-started guide name the new items.

### Changed

- **The pipeline, the set and the kit hash** (`D-177` amends `D-172`, `D-173`, `D-175` and `D-176`): `DamageRequest::with_periodic` passes the window guard with no window, flash, knockback or crit, and `Damaged` and `DamagedPart` carry `periodic`; `hitbox_tick` skips a disarmed hitbox; `KitPlugins::set()` adds the effects, abilities and level plugins, its resolved schedule and the template's gaining the six systems; the kit hash moves to `0x6fbd_8f24_2114_15a5`, its script pressing attack and fire, spawning an ammo orb and sending a cold hit on the golem and a digital one on the mainframe.
- **Records**: decision 177 with its marker lines on `D-172`, `D-173`, `D-175` and `D-176`; `DESIGN.md`'s M67 section and status line; known issues (E's limits); the W4 ledger's additions row; w13-kit's Q28–Q32 answered and Q33–Q41 recorded; the backlog's `apply` list, `event` trigger and `jump_speed` rows; the LLM index's decision range; the profiling workflow's kit rows; the phase table's members.

### Fixed

- **The template's README** (M67 step 7): its first paragraph still called `hazard_touch` the template's one piece of game Rust and named no gems, after M65 moved the touch into `contact_damage` and added three gems; it now names the contact damage, the gems and the slow, and the known-issues row is gone.

## [0.86.0] - 2026-10-18

Summary: M66, W13 damage types (plan archived at `docs/plans/archive/1.0/phase6-milestone-66-kit-damage-types.md`): the kit catalogue's DT, damage types a game declares in the `damage_types` data kind, none named by the kit; a hit as typed parts, each converted, penetrated and resisted on its own before one fall through the shield and health; `DamageKinds` on `Damaged` and on a new `DamagedPart`; the `damaged_part` cue event, a rule's `kind` filter and labels in a type's style; recipes in a fantasy (top-down) and a sci-fi (shmup) set. No template change.

### Added

- **Typed hits** (`D-176`): `DamagePart` and `DamageRequest::from_parts`, `with_penetration` and `with_conversion`; `Penetration` (points off matching resistances in (0, 1), never piercing an immunity) and `Conversion` (shares of a part turned into other types in one pass, never chained), each a hit's own and, as the `penetration` and `conversion` components, its source's; `Hitbox`'s and `ContactDamage`'s `damage` as a map of damage types with `pen` and `convert`, the map's parts scaled by the `damage` stat at each hit; a projectile's hits take its hitbox's parts.
- **Damage types and kinds** (`D-176`): the `damage_types` data kind, entries keyed by declared tags whose fields inherit down the dotted tree (`label_style`), defined by one entry each, at most 64 per World, their bits kept across reloads; `DamageKinds` (`NONE`, `is_empty`, `has`, `names`) on `Damaged` (`kinds`, `with_kinds`) and on the new `DamagedPart` event, one per part before the hit's `Damaged`.
- **`Resist` modifiers** (`D-176`): `add_modifier`, `remove_modifiers` and `base`, under `Stats`' formula, a base of 0 immune whatever its modifiers; a save writes a factor with modifiers beside the bases 0.85 wrote.
- **Cues** (`D-176`): the event `damaged_part`, read before `damaged`; a rule's `kind` filter on `damaged`, `killed` and `damaged_part`; `CueAction::type_label`, `{ "label": {} }`, floating a part in its type's `label_style`; `FieldType::Damage`.
- **Proof** (`D-176`): four recipes in the top-down and shmup fixtures, a scan that finds no fixture damage type named in the kit's sources with its negative control, and the kit bench's 33 rows (`damage_resolve_typed`, `cues_typed`) within the per-entity bound.

### Changed

- **The resolution and the kit hash** (`D-176` amends `D-173` and `D-175`): every hit resolves as parts and sends a `DamagedPart` per part before its `Damaged`, traced as `damaged_part`, and a one-part hit computes as before; `damage_resolve` runs about 1.7 times its M65 cost per request; the kit hash moves to `0x2288_2ee7_97d4_aba9`, its script spawning a typed spellblade on a golem and a hacker's payloads on a mainframe.
- **Records**: decision 176 with its marker lines on `D-173` and `D-175`; `DESIGN.md`'s M66 section and status line; known issues (`Damaged`'s missing tags settled, DT's limits); the W4 ledger's two rows; w13-kit's Q17–Q27 answered; the guide's `health` and `cues` paragraphs; the LLM index's decision range; the profiling workflow's kit rows.

### Removed

- **`From<Resist> for BTreeMap<String, f32>`** (`D-176`): it would drop a factor's modifiers; `TryFrom<BTreeMap<String, f32>>` stays for bases, and `Resist::base` reads one.

## [0.85.0] - 2026-10-18

Summary: M65, W13j (plan archived at `docs/plans/archive/1.0/phase6-milestone-65-kit-overlap-damage.md`): the kit catalogue's C, overlap and damage: hit shapes on a kit grid, each hit tested over the step's relative motion so that a fast bolt skips nothing; one damage pipeline that hitboxes, contact damage, projectiles and a game's Rust share, resolved once a step through resistances, a shield and health, with heals and a death policy; contact damage, projectiles walled by tiles and static colliders, pickups with a magnet and drops rolled from loot tables in data, each proven by recipes in two genres; and the template's hazard and gems in data alone.

### Added

- **Hit shapes and the kit grid** (`D-175`): `HitShape` (a circle or a box), `Hitbox` (damage, damage tags, a filter and a knockback, each target once per activation until `rearm`), `Hurtbox` and the `Struck` event under `HitPlugin`; `hit_grid` gathers the live hurtboxes into 64-px cells each step, and two shapes meet at the earliest point of their relative motion over the step, a ray against their Minkowski sum, so a bolt faster than a hurtbox per step and two paths crossing inside a step each meet once, without substeps; a hit spares its own entity, the entity that spawned it and its spawn chain's `Source`.
- **The damage pipeline** (`D-175`): `DamageRequest` (a source, damage tags, a position, a knockback and a crit flag), applied at once or queued for `damage_resolve`, which resolves the step's requests sorted by target, then source; `Resist` (a factor per damage tag, 0 an immunity) and `Shield` (with an optional recharge after a delay); `Hit::Absorbed`; `HealRequest`, `heal` and `Healed`; `Health`'s `despawn_on_death`, after the `killed` cues. `damage` is the pipeline's immediate form, its outcome and `Damaged::new(..)` unchanged.
- **Contact damage, projectiles and pickups** (`D-175`): `ContactDamage` (an aura or its entity's hurtbox, a hit each interval while touching); `Projectile` (pierce, range and bounces, ended by tile layers and static colliders, never by kinematic or dynamic bodies, with `ProjectileExpired`); `Pickup` (collected once by the first collector its filter passes, with `PickedUp`, and a magnet toward the nearest collector within its `pickup_radius` stat); each with its plugin, scene component, description, inspector rows and debug drawing.
- **Drops, cues and proof** (`D-175`): `WeightedTable` and the `loot_tables` data kind; the cue action `roll`, drawing on `KitRng` and spawning at the occurrence; the cue events `hit`, `healed`, `picked_up` and `expired`; `FieldType::Data`. 16 recipes across the four genres, fixtures for each item in two genres, 20 harness tests and a test of each of the 23 new within-phase edges in both orders; eight kit bench rows, the kit bench's 31 within the per-entity bound (ratios 0.65–1.33).

### Changed

- **The kit's schedule, despawns and hash** (`D-175` amends `D-158`, `D-172` and `D-173`): `KitPlugins::set()` adds `shield_tick`, `pickup_magnet`, `hit_grid`, `hitbox_tick`, `contact_damage`, `projectile_tick`, `pickup_tick`, `damage_resolve` and `kit_despawn`, and `despawn_outside` moves after C's overlap systems; `kit_despawn` is the kit's one end-of-step removal, so `Lifetime` and `despawn_outside` now despawn after the step's cue spawns from their entity, and the kit's despawns and a cue's `despawn` mark every descendant; `damaged` and `killed` occurrences take the request's source as their other entity; `stats_apply` writes `damage` into hitboxes and contact damage; `health_tick` costs up to twice its M64 time per entity, the death policy's cost; the kit determinism hash moves to `0x5a73_d4a5_51f4_0bfa`, its script spawning C's prefabs and its rows adding each entity's shield; the physics hashes, row digests and `DefaultPlugins`' schedule are unchanged.
- **The template**: the hazard's touch moves into data, `contact_damage` on `prefabs/hazard.json` over the player's new `hurtbox`, and `Hazard` and `hazard_touch` go; gameplay spawns three gems (`prefabs/gem.json`) whose magnet answers the player's `pickup_radius` and whose `picked_up` cue counts them; `AGENTS.md` and the guide's "Composing with the kit" name C's items, the cue events, `roll`, `DamageRequest` and `heal`.
- **Records**: decision 175 with its marker lines on `D-158`, `D-172` and `D-173`; `DESIGN.md`'s M65 section and status line; known issues (the waits on the kit grid and on contact damage settled, M63's dropped-`prefab`-cue limit narrowed, C's limits, the template README's stale `hazard_touch` line); the W4 ledger's two rows; six backlog rows; the LLM index's kit row; the profiling workflow's kit bench at 31 rows; w13-kit's revision and settled follow-ups; the 2026-10-18 roadmap amendment, at the owner's request, adds W13 damage types (the catalogue's DT) between W13j and W13k. `api/tungsten-kit.txt` gains 994 lines and `api/tungsten-kit-components.txt` 72 with one changed (`health`'s events gaining `Healed`), none removed; no new dependency.

## [0.84.0] - 2026-10-17

Summary: M64, W13i (plan archived at `docs/plans/archive/1.0/phase6-milestone-64-kit-motion-facing.md`): the kit catalogue's M, motion and facing: thirteen movers, constraints and presentation items with targets and a knockback call, under one motion write rule in which movers move roots before the physics step, a kinematic body has one driver, constraints correct after the step and presentation writes once a frame, each proven by recipes in two genres, and the template's hazard, a patrolling, wobbling enemy whose touch hurts and knocks the player back.

### Added

- **Movers** (`D-174`): `LinearMotion` (exact under a constant acceleration), `Oscillator` (position, rotation and scale waves on the fixed-step clock, starting where it is), `Follow` (a lagged chase with a top speed), `Orbit`, `Steering` (`seek`, `flee` and `arrive` with a bounded acceleration) and `Knockback` with `knock_back(world, entity, velocity) -> bool`, each with its plugin; `Target`, the entity's source, the nearest other entity whose tags pass a filter (within a range, ties to the lower index) or a world point, resolved each step.
- **Constraints** (`D-174`): `SpeedLimit` (the length, then each axis, and a dynamic body again after the solver in `speed_limit_settle`), `Wrap` and `StayInView`, on a region or the last frame's camera view without its shake.
- **Facing and presentation** (`D-174`): `Aim` (the intent's aim, the cursor, the movement or a target); `Facing` (from motion, intent or aim, free or snapped horizontal, four or eight ways, turning the rotation when asked); `CharacterAnimator` with `Clips` (idle, move, rise and fall, one clip or a set by facing, every ID checked at load, a new clip's first frame shown the frame it starts); `DepthSort` (`base + round(y + offset)` into `Sprite.z_order`); the oscillator's rotation and scale, drawn once a frame by `oscillator_present`.
- **Seeing motion** (`D-174`): thirteen scene components with descriptions and four shapes in the components snapshot, inspector rows, and `kit_debug_draw`'s orbit circles, follower goals, regions and aim rays; 11 recipes, fixtures for each item in two genres, 15 harness tests and a test of every within-phase edge in both orders; 15 bench rows, the kit bench's 23 rows within a per-entity bound at their first measured run.

### Changed

- **The kit's schedule and hash** (`D-174` amends `D-172` and `D-173`): `KitPlugins::set()` adds `aim` after `action_input`; `linear_motion`, `oscillator`, `steering`, `follow`, `orbit`, `knockback` and `speed_limit` around the controllers in `kit_move`, by within-phase edges; `speed_limit_settle`, `wrap` and `stay_in_view` after the step; `oscillator_present`, `facing`, `character_animator` (after `animation_tick`) and `depth_sort` in `kit_present`; `stats_apply` writes `move_speed` into a `Steering`'s top speed; the kit determinism hash moves to `0xd651_23fe_e583_03ee`, its script now spawning M's prefabs and pushing three of them, its rows adding rotation, sprite depth and clip; the physics hashes, row digests and `DefaultPlugins`' schedule are unchanged.
- **The template**: a hazard (`prefabs/hazard.json` and the game's checked `Hazard`) patrols below the player's start on an oscillator; touching it through the game's `hazard_touch` in `Phase::Overlap` deals a hit and a knockback, the player gains `knockback`, and a player whose health runs out starts gameplay over, with tests; `AGENTS.md`, the README and the guide's "Composing with the kit" name M's items, the write rule and `knock_back`.
- **Records**: decision 174 with its marker lines on `D-172` and `D-173`; `DESIGN.md`'s M64 section and status line; known issues (M64's motion limits, the template's camera shake that moves nothing, the kit grid's milestone corrected to W13j); the W4 ledger's two rows; the LLM index's kit row; the profiling workflow's kit bench bound; w13-kit's revision, landed motion review and follow-ups. `api/tungsten-kit.txt` gains 1,293 lines and `api/tungsten-kit-components.txt` 106, none removed; no new dependency.

## [0.83.0] - 2026-10-17

Summary: M63, W13h (plan archived at `docs/plans/archive/1.0/phase6-milestone-63-kit-data-reactions.md`): the kit catalogue's A, data and reactions: stats with ordered modifiers that the movers, health and cooldowns read, cues that react to events in data with a closed set of actions and timed damage labels, cooldowns, counters, flags, a seeded random stream, child spawns and an event trace, each proven by recipes in two genres, and the template's player shaking the camera and floating its damage on a hit.

### Added

- **Stats** (`D-173` amends `D-158`): `Stats`, `Modifier` and `StatsPlugin`: named values with modifiers keyed by source in the order `((base + Σadd) × (1 + Σpct) × Πmul)`, the last override winning, clamped and always finite; the well-known stats (`move_speed`, `max_health`, `damage`, `cooldown_rate`, `area`, `pickup_radius`, `projectile_speed`) and a game's own in the `stats` data kind or at build, checked at load; `stats_apply` in `kit_tick` writes them into the movers' speeds, `Health`'s max (keeping the fraction left) and `Cooldown`'s rate when present.
- **Cues** (`D-173`): `Cues`, `CueAction`, `CueEvent`, `CuesOnEvent<E>` and `CuesPlugin`: an entity's `cues` and the shared `cue_rules` kind react to `damaged`, `killed`, `zone_entered`, `cooldown_elapsed` and a game's own events with `prefab`, `counter`, `flag`, `despawn`, `sound` (with `min_interval`), `shake`, `squash`, `flash` and `label`, own cues before rules and despawns after spawns, every ID, tag and event checked at load; `LabelStyle`, the `label` action's timed world labels that rise, pop and fade on the game clock.
- **State items** (`D-173`): `Cooldown`, `CooldownElapsed` and `CooldownPlugin` (repeating, at most 16 elapses a step, a jitter per cycle); `KitRng`, the kit's seeded stream; `Counters`, `Flags` and `CountersPlugin`, on entities and the game's own; `SpawnChildren` and `SpawnChildrenPlugin`, children queued at the flush and adopted in order; `SoundOnEvent::with_min_interval`.
- **Seeing reactions** (`D-173` amends `D-172`): `KitTrace`, `TraceEntry` and `TraceKind`, a ring of what the items did that `KitDebugPlugin` inserts and logs while `KitDebug` is on; described shapes (`FieldType::I64`, `FieldType::Shape`, `one_of`, `KitDescriptions::add_shape`) in the components snapshot; 13 recipes, fixtures for each new item in two genres and the `stats_apply`, `cooldown_tick` and `cues` bench rows.

### Changed

- **The kit's schedule and hash** (`D-173`): `KitPlugins::set()` adds `stats_apply` and `cooldown_tick` after `health_tick`, `spawn_children`, `cues` and `kit_trace_step` after `spawner_tick`, and `label_tick` before `kit_debug_draw`; the kit determinism hash moves to `0xd2a0_6495_3ac2_b9c1`, its script now spawning the new prefabs and landing hits, its rows adding counters, flags and stats; the physics hashes, row digests and `DefaultPlugins`' schedule are unchanged.
- **The template**: the player prefab's `cues` shake the camera and float a hit's amount, with a test; `AGENTS.md`, the README and the guide's "Composing with the kit" name cues, rules, stats, cooldowns, counters, flags and children.
- **Records**: decision 173 with its marker lines on `D-155`, `D-158` and `D-172`; `DESIGN.md`'s M63 section and status line; known issues (a label's unchecked font face, world labels resolving faces only, a child's first frame, a cue on a subject despawned earlier, labels after a state's exit, a cue's step lag); the W4 ledger's two rows; the LLM index's kit row; w13-kit's revision, answered questions and follow-ups. `api/tungsten-kit.txt` gains 1,107 lines and `api/tungsten-kit-components.txt` 86, none removed; no new dependency.

## [0.82.0] - 2026-10-16

Summary: M62, W13g (plan archived at `docs/plans/archive/1.0/phase6-milestone-62-kit-foundations.md`): the kit catalogue's F3, the kit's foundations: domain folders behind unchanged paths, seven phases every kit system joins, tags, intents and a camera target, a scene component per item, inspector rows, debug drawing and field descriptions under `just api-check`, recipes in four genre fixtures as the admission rule, and the template's player as a prefab of kit components.

### Added

- **Kit foundations** (`D-172` amends `D-155`, `D-158`): `tungsten::kit::prelude` and `KitPlugins::set()`, every kit plugin that takes no game type; seven phase anchors (`Phase`, `ensure_phases`, `KIT_TICK` to `KIT_PRESENT`) that every kit system joins and a game's system joins with `Phase::join`; `Tags`, `TagFilter`, `TagsPlugin` and the `tags` data kind, every tag a scene names checked at load; `Source` and `SourcePlugin`, the spawn chain's origin derived at the flush; `Zone`, `ZoneEntered` and `ZonePlugin`, a tag-filtered sensor; `ActionInput`, `Intent` and `ActionInputPlugin`, the action map read into each entity's intent on the fixed step, every action checked at load, which the movers take; `CameraTarget` and `CameraTargetPlugin`; a scene component per item (`lifetime`, `despawn_outside`, `spawner`, `health`, `hit_flash`, `path_follower`, `top_down_mover`, `platformer_controller`, with `tags`, `zone`, `action_input` and `camera_target`); the top-down mover without a body, moving its `Position`; `Health` as data.
- **Seeing the kit** (`D-172` amends `D-107`): inspector rows for every kit component; `KitDebug` and `KitDebugPlugin`, which draws each shaped item through `DebugDraw`; `ComponentDescription`, `FieldDescription`, `FieldType`, `Bound` and `KitDescriptions`, each plugin's description of its scene components, rendered by the kit's `components` example into `api/tungsten-kit-components.txt`, which `just api` writes and `just api-check` compares, and held to the DTOs by a test over samples, defaults, variants and bounds.
- **Recipes** (`D-172`): four genre fixtures of prefabs and data under `crates/tungsten/tests/fixtures/kit/`, the recipe tests at two frame lengths, the coverage test over every registered scene name and data kind, the kit determinism hash `0x2b64_8d77_6dff_9170`, and the `kit` criterion bench; `Harness::load_manifest` loads a manifest's headless sections.

### Changed

- **The kit's schedule** (`D-172`): `lifetime_tick`, `despawn_outside` and `spawner_tick` run on the fixed step, in their phases; `health_tick`, the state machines, the movers, the path follower and the trigger zones join theirs in place of pairwise constraints; every kit plugin calls `ensure_phases` first. With `DefaultPlugins` then `KitPlugins::set()` the stages resolve to `fixed_update: physics_prev_snapshot, kit_tick, lifetime_tick, health_tick, kit_intent, action_input, kit_move, path_follow, platformer_controller, top_down_mover, physics_step, kit_overlap, despawn_outside, zone_tick, kit_resolve, kit_react, spawner_tick` and `post_update: physics_sync, transform_propagate, particle_count_refresh, particle_emit, particle_tick, tween_tick, squash_stretch_trigger, squash_stretch_tick, shake_tick, transform_propagate_late, kit_present, animation_tick, hit_flash_tick, camera_target, kit_debug_draw, camera_update`. A kit plugin built twice registers once.
- **The template**: the player prefab composes the kit's `tags`, `action_input`, `top_down_mover`, `health`, `hit_flash` and `camera_target` beside its `player` marker, with `KitPlugins::set()` before `GamePlugin` and no game Rust for movement, health or the camera; `assets/data/tags.json`, the `damage_flash` shader and material in its manifest; pause pauses the game clock and saves the body's `Position` on the first frame that runs no step; a camera dead zone so the player's movement shows; the tests load the manifest through `Harness::load_manifest`; `AGENTS.md` carries the growth rule and the kit's composition.
- **Records**: decision 172 with its marker lines on `D-107`, `D-155` and `D-158`; `DESIGN.md`'s M62 section and status line; the guide's "Composing with the kit" and its examples off `player_movement`; known issues (the bodiless mover, zones over bodies only, the child spawner's one-frame lag, the per-frame command flush); the W4 ledger's "for the freeze" row; the LLM index's kit row and the root rules' admission line; the profiling workflow's criterion list; w13-kit's revision and landed follow-ups. `api/tungsten-kit.txt` gains 1,460 lines and `api/tungsten.txt` one, none removed; `serde_json` joins the kit's runtime dependencies (`D-015` rule 2); the physics hashes, row digests and `DefaultPlugins`' schedule are unchanged.

## [0.81.0] - 2026-10-16

Summary: M61, W13f (plan archived at `docs/plans/archive/1.0/phase6-milestone-61-kit-core-data-assets.md`): the kit catalogue's F2 in core, a `data` manifest section of shared definitions by kind and ID that prefabs and other entries name, and a two-phase load in which every prefab and data entry may name any other.

### Added

- **Data entries** (`D-171` amends `D-017`, `D-052`): a manifest's `data` section of kinds, each an object of entries by ID with a file each (`DataEntry`, `ResolvedDataEntry`, `ManifestError::MissingDataFile`); an ID is unique within its kind across roots, and one file backs one prefab or data entry (`ManifestError::SharedFile`). Plugins register kinds into a core `DataRegistry` with `World::register_data_kind` and `register_data_kind_with_assets`; `DataRef<T>` names an entry from a field, by ID or written in place, with `resolve` and an asset `check`; `World::check_prefab_id` checks a field that names a prefab. `tungsten::asset_loader::reload_data` hot-reloads one entry.
- **The two-phase load** (`D-171` amends `D-157`): `StagedLoad` reads and parses every prefab and data file, then its `commit` puts them in place and checks every entry loaded from a file against the World, keeping all or none (`DataError`, `StagedLoadError`), so a prefab may name another prefab or a data entry whatever the order; a missing prefab or data ID suggests the nearest.

### Changed

- **Prefab loading and reloading** (`D-171`): `load_prefabs` loads the `data` entries with the prefabs and adds over the World's registries; a hot-reload batch's prefab and data edits commit together, a manifest reload reads every prefab and data file again and keeps all or none, and `PrefabRegistry::insert` and `insert_with_path` drop an ID's old file. Known issues record that edits saved apart which need each other load at the next manifest save.
- **Records**: `DESIGN.md`'s M61 section and reload-matrix rows, `docs/assets.md`'s Data entry row, the template's `AGENTS.md` rule, three break-ledger rows, the LLM index's merged manifest row, the asset coverage check and Layer 1 over data files, and w13-kit's follow-ups. `api/tungsten-core.txt` gains 526 lines and `api/tungsten.txt` one, none removed; the kit and render snapshots, the determinism and containment hashes, the row digests and `DefaultPlugins`' schedule are unchanged.

## [0.80.0] - 2026-10-16

Summary: M60, W13e (plan archived at `docs/plans/archive/1.0/phase6-milestone-60-kit-core-events-ownership.md`): the kit catalogue's F1 in core, an event cursor that reads each event once from any stage and counts what the queue dropped, and spawn inheritance applied at the command flush, so the kit's spawner's entities leave with its state.

### Added

- **Event cursors** (`D-170` amends `D-040`): `EventCursor<T>`, a reader's place in an `EventQueue<T>` by sequence. `read` returns an `EventRead`, an exact-size, fused iterator of the events past the cursor, oldest first, which moves the cursor past them all and counts in `missed()` what flushes or the 256-frame hold cap dropped first. It ignores the fixed steps' views and reads held frames, so a reader in any stage, step or place among its senders reads each event once; a new cursor starts at the queue's oldest event, and one whose queue was replaced at the new queue's. Both types at `tungsten_core` and `tungsten_core::ecs`.
- **Spawn inheritance** (`D-170` amends `D-157`): `World::inherit_from_source::<T>()` and `World::derive_from_source::<T>(derive)` register what a spawn from a source takes when it lacks a `T`, a clone or a function of the source; `CommandBuffer::spawn_prefab_from(source, prepared)` queues a prefab that takes it at the flush, after its own fields and `with` bundles, in one more archetype move, and a source an earlier command despawned drops the spawn. `StatePlugin` registers `SceneEntity`.

### Changed

- **The kit's spawner spawns from its spawner** (`D-170`): `spawner_tick` queues each spawn with `spawn_prefab_from`, so under `StatePlugin` a spawn takes its spawner's `SceneEntity` and leaves with its state, and a spawner due in its state's exit frame spawns nothing. Known issues keep an entity that takes a state's marker in its exit frame ahead of the dispatcher's despawns.
- **`SoundOnEvent` and `TriggerZone` read through cursors** (`D-170` amends `D-155`); their plugins, names, stages and behaviour are unchanged.
- **Records**: `DESIGN.md`'s M60 section, the template's `AGENTS.md` and the getting-started guide on `spawn_prefab_from`, two break-ledger rows, the LLM index's event, prefab and kit rows, and w13-kit's follow-ups. `api/tungsten-core.txt` gains 76 lines, none removed; the umbrella's, kit's and render snapshots, the determinism and containment hashes and the six CPU rows' first-run digests are unchanged.

## [0.79.0] - 2026-10-16

Summary: M59, UI lab reference and QA (plan archived at `docs/plans/archive/1.0/phase6-milestone-59-ui-lab-reference.md`): a QA pass over the UI work since M54, windowed mode that keeps a hand-sized or maximized window's size through settings applies and display-mode switches, and example 05 reworked into the reference later examples copy

### Added

- **Inventory screen** (example 05): a scroll panel of 30 focusable slots in rows of five, ten example items with generated 32×32 icons, a rarity stripe and stack counts; a detail pane that follows focus with Use, Equip (one item per gear kind) and Drop; a drop confirmation with Cancel focused; `inventory_use`, `inventory_equip` and `inventory_drop` hotkeys (U/West, E/North, Delete/Select) read from the raw input behind the modal screen's own guards, and `inventory_open` (I/North) from play; an "Inventory" button on the pause menu. The paint-path fixtures build it directly with the confirmation open.
- **Reference layout** (example 05): one module per pattern (`theme`, `widgets`, `hud`, `labels`, `controls`, `menus`, `inventory`, `budget`, `screens`, `fixtures`), each opening with the pattern it shows, and `lib.rs` as the map; shared builders for screen roots, windows, buttons, action rows, setting rows and prompt rows.
- **Fixtures** (example 05): `display`, the settings screen through a resize to 1600×900, a volume step and the display-mode cycle, printing the engine's view of the window at each change (not a smoke row); `TUNGSTEN_UI_LAB_BOUNDS=1` shows the layout bounds from the first frame; the `menus` script opens and closes the inventory and prints `top 'play', settled` within its 150 frames.

### Changed

- **Hand-sized windows keep their size** (`D-169` amends `D-159`): in windowed mode `apply_settings` sends the resolution only when the set or shipped one differs from the last one it sent, so an unrelated apply (a volume step) no longer returns a window sized by hand to 1280×720, and a resolution set while fullscreen is sent on the return to windowed.
- **Exclusive fullscreen at runtime**: a request for exclusive over borderless changes no mode, since exclusive runs as borderless, and the downgrade warning logs once a run instead of at every apply.
- **Example 05's look and motion**: one theme whose text keeps 4.5:1 and whose focus borders, rarity stripes and control indicators keep 3:1 in linear light; buttons centred, padded 6 by 14 and at least 96 units wide; every screen centred and its rows on shared caption and control columns, checked at three window sizes; fades of 0.08 s, a 0.12 s slide over 12 units and a 0.08 s popup fade; the controls window titled "Controls" and owned with `Hide` under pushed screens. `ui-visual.png` `79b1c659…5971330` → `ebd096ca…a048dbd902`, `ui-labels.png` `72c3308f…42133ae266` → `564403ae…2b4eda7613` (sha256).
- **Records**: `DESIGN.md`'s Settings and Save Slots paragraph and the getting-started guide on hand sizes; two break-ledger rows; w01 §11's note; a backlog row for drag and drop between widgets; a known-issues row for a label that grows past its committed width, and a follow-up for a game's Quit.

### Fixed

- **A frozen root's explicit focus neighbour** (known issues, M56): `UiTree::focus_direction` no longer moves focus to a neighbour set with `set_focus_neighbor` whose root is frozen.
- **The UI inspector's first refresh** (known issues, M58): a pick made before its widget's first layout refreshes once the widget is laid out, not 500 ms later.

## [0.78.0] - 2026-10-15

Summary: M58, W1 M5 polish (plan archived at `docs/plans/archive/1.0/phase6-milestone-58-debug-views-polish.md`): M57's debug views become readable on any display and tidy at their defaults, on the OS scale alone with zoom keys and a step down on small windows, docked so that no two overlap, in one dark palette whose colours carry meaning, with the engine font's SemiBold, window chrome and new HUD, systems, inspector and log console columns.

### Added

- **The debug layers' own scale** (`D-167`): `UiTree::set_debug_scale`, `debug_scale` and `layer_viewport`; a `Debug` or `DebugPopup` root lays out in the viewport divided by the debug scale, paints at the paint scale times it with its text runs unstepped, and is hit, dragged and wheel-scrolled in its own units. The game layers are unchanged.
- **Raise, shadows and a zoom** (`D-167`): `UiTree::raise`, and a primary press the UI takes over a `Role::Window` root raises it over its layer's roots; `UiShadow` (`color`, `blur`, `offset`) with `UiTree::set_shadow` and `shadow`, painted as one mesh before the node's box; `WindowPlacements::zoom` and `set_zoom`.
- **The views' scale and zoom keys** (`D-168`): the views draw at `zoom × step / ui_scale`, so their 15-unit text follows the OS scale whatever the player's UI and text scales, the step falling to 7/8 or 3/4 when the OS-logical viewport is under 960×540; Ctrl+=, Ctrl+- and Ctrl+0 zoom in eighths from 1/2 to 2, saved with the places.
- **Docking and snap** (`D-168`): with no saved place the HUD and the entity inspector dock on the left, the systems overlay and the UI inspector on the right and the log console as a strip along the bottom, each given a fixed height from what its content asked for at the last layout, so no two overlap; a dropped window within 16 units of the margin snaps onto it.
- **Window chrome** (`D-168`): a title bar with the view's toggle key and collapse and close buttons, an optional fixed header above a scrolling table whose cells keep one line and end in an ellipsis, a brighter border under the pointer and a shadow.
- **New columns** (`D-168`): the HUD's graph block with min, mean, max and 1% low, and its `ui` row split into `ui`, `text` and `labels`; the systems overlay's stage groups in frame order with their totals, each system's most over four refreshes, its share of the frame and a bar (`SystemStages`, from the resolved schedule); a row per component in the entity inspector, values in hues by type; the log console's time, level, target and message columns read from each raw record, level filters, pause and clear (`LogConsole::clear`).
- **SemiBold face** (`D-168`): the engine font's `JetBrainsMono-SemiBold.ttf`, embedded as `engine_mono_semibold`, the `engine_mono` family's weight 600 face for titles, headers and key numbers; the release notices name both faces.

### Changed

- **Core UI rules** (`D-167` amends `D-147`, `D-149`, `D-163`): `set_text_scale` marks the game layers only; `set_window_position` clamps to the root's layer's viewport; `FixedAdvanceMeasure` keeps an ellipsis's line limit at a definite width.
- **The views' defaults** (`D-168` amends `D-123`, `D-165`, `D-166`): `font_size` 15, `line_height` 20, `padding_px` 8 and `outline_px` 1 in physical pixels; `color`, `background` and `outline_color` from one palette whose text colours keep 4.5:1 composited in linear light; the corners as docked; `debug_windows.json` keeps places in OS-logical units with a `zoom`; the template's HUD sits top right, clear of its title.
- **UI lab**: the `debug` fixture opens every view docked and logs an `ERROR`, a `WARN` and an `INFO` record of its own through a `log` dependency.
- **Records**: `DESIGN.md`'s Debug Views Polish section; three break-ledger rows; w01's M5 row; two backlog rows (the UI inspector's on-screen outline, breadcrumbs and swatches; a debug menu) in place of the raise row; `docs/assets.md` reserves `engine_mono_semibold`.

### Fixed

- **Overlapping debug views** (known issues' M57 row): at 1280×720 the five windows overlapped and the HUD's `ui` row widened its window to the viewport; they now dock apart inside their caps, long rows ending in an ellipsis.

## [0.77.0] - 2026-10-15

Summary: M57, W1 M5 (plan archived at `docs/plans/archive/1.0/phase6-milestone-57-engine-debug-views.md`): the engine's debug views become movable windows on the core UI's debug layer, on scroll panels, drag handles and places saved in the user folder, with a frame-time graph drawn by a new mesh paint command, a log console on the engine logger and a picked-widget panel.

### Added

- **Debug views as windows** (`D-165`): the HUD, the system timing overlay and the entity inspector draw as windows on `UiLayer::Debug`, a title bar that drags them over label columns sized by layout, every node overriding every style; `window()` and `background` on `DebugHud`, `SystemTimingOverlay` and `InspectorState`; the HUD's frame-time graph of the last 240 intervals, amber over 16.7 ms.
- **Log console and UI inspector** (`D-165`): `LogConsole` (F8, `engine_toggle_log_console`) shows the engine logger's records, `ERROR` red and `WARN` amber, following the newest until the wheel moves it off; `UiInspector` (F7, `engine_toggle_ui_inspector`) shows the widget a middle click picked on any layer, with its rects, look, text style, state, flags, pending work and text batch; `UI_INSPECTOR_TOGGLE` and `LOG_CONSOLE_TOGGLE`.
- **Mesh paint command** (`D-165`): `WidgetKind::Mesh`, `UiVertex`, `UiTree::mesh`, `set_mesh` and `mesh_vertices`; `PaintCommand::Mesh` with `PaintList::vertices` and `mesh_vertices`; the overlay's mesh pipeline and `tungsten_render::ui::MeshVertex`.
- **Scroll panels** (`D-165`): `UiTree::scroll_panel`, `set_scroll`, `scroll`, `scroll_max` and `scroll_into_view`; the wheel moves the innermost panel (`UiRouteSettings::scroll_line`, `UiEvent::Scrolled`), focus scrolls into view and a thumb shows the view; `UiHarness::wheel`.
- **Movable windows and saved places** (`D-165`, `D-166`): `UiTree::set_drag_handle`, `drag_handle`, `set_window_position` and `window_position`; `UiRouteSettings::drag_threshold` and `UiEvent::WindowMoved`; `WindowPlacements`, kept in the user folder's `settings/debug_windows.json`.
- **Pending work** (`D-165`): `UiTree::widget_dirty` and `WidgetDirty`.
- **UI lab**: the `debug` fixture (smoke's `Debug views` row) opens every view over a selected entity and a picked widget, then scrolls the timing overlay and moves the HUD at frame 30.

### Changed

- **The views' look and time base** (`D-165`): they add no text section; `font_id` names a UI font family, `engine_mono` over the engine face, which joins the manifest's families; `outline_color` and `outline_px` are the window's border; sizes are UI units; the rows refresh on the frame interval.
- **The inspector's pick and the engine actions** (`D-165` amends `D-149`): `inspector_pick` runs after `ui_route` and reads the routed input at the press's position; `pre_update` gains `ui_inspector_toggle` and `log_console_toggle`; the default map and the root `input.json` gain F7 and F8; the template and examples' pinned schedule strings follow.
- **Engine logger** (`D-165`): the `Tee` carries stderr whenever stderr or the file is on and copies each record into the console's bounded channel; a debug build without a log file prints plain level labels.
- **Breaks for the freeze**: `PaintList` gains `vertices` (`D-165` amends `D-147`).
- **Records**: `DESIGN.md`'s Engine Debug Views section and its engine actions, logger and schedule lines; four break-ledger rows; w01's M5 row; three backlog rows (scrollbar dragging and horizontal scroll panels, saved open state, raising a window on click); the LLM index's debug views row; smoke's template row forbids `Unknown font`.

### Fixed

- **Refresh throttles**: the HUD's and the overlay's 500 ms refresh counted the frames' work time, so under vsync or a frame cap it stretched to seconds; it counts the frame interval.
- **The HUD's fps**: it divided by the CPU frame time; it reads `1000 / EWMA(interval)`.
- **Picking through the UI**: a middle click on a UI root also picked the entity behind it; a press the UI took now picks nothing.

## [0.76.0] - 2026-10-15

Summary: M56, W1 M4 (plan archived at `docs/plans/archive/1.0/phase6-milestone-56-gameplay-screen-fixture.md`): gameplay screens on the core UI, with roots a state owns, which fade with its transition and freeze while covered, UI animation tracks, binding-aware prompts, a capture-next-input rebind, a text scale and a glyph prewarm, shown in the UI lab as a pause menu, a HUD and a settings screen.

### Added

- **State-owned UI roots** (`D-163`): `StateStack::own_root(root, RootCover)` gives a root to the state being dispatched, by its place on the stack; a covered owner's `Hide` root hides and its `Show` root stays shown and frozen, an uncovered one is restored, and the owner's pop or replace removes it after `on_exit`; while a transition runs every owned root is frozen and faded by `1 − transition_cover()`. `ui_state_roots_system` (`UI_STATE_ROOTS`) syncs them before the routing.
- **Paint-only properties** (`D-163`): `UiTree::set_opacity`, `set_translation` and `set_scale` with getters, a root's `set_fade` and `set_frozen`, and `visual_rect`; text draws at the composed scale rounded down to a 32nd inside its box; hit testing and a slider's pointer follow the painted box.
- **UI animation tracks** (`D-163`): `UiTrack` and `UiProperty` (opacity, translation, scale, background, border, text colour) with core's easing, repeat and direction and a `u32` tag; `UiTree::animate`, `stop_animation` and `is_animating`; `ui_animate_system` (`UI_ANIMATE`) on the real clock; `UiEvent::AnimationFinished` and `EventQueue::<UiEvent>::animation_finished`.
- **Prompts and rebinding** (`D-164`): `Binding::label` and `key_serde`'s label functions; `UiTree::set_prompt` templates with `{action:NAME}` placeholders resolved after each routing for the last device; `UiRouter::capture_next_input`, `cancel_capture` and `capturing`, with `UiEvent::InputCaptured`, `CaptureCancelled` and `EventQueue::<UiEvent>::input_captured`.
- **Text scale and allocation-free text** (`D-163`): `UiTree::set_text_scale` and `text_scale`; `Settings::text_scale`, `set_text_scale` and `TEXT_SCALE_RANGE`, applied by `apply_settings` and at startup; `UiTree::set_plain_text`.
- **Prewarm** (`D-163`): `UiTree::prewarm`, `prewarm_pending` and `paint_prewarm`; `Renderer::prewarm_ui_text` and `TextPipeline::prewarm` returning `TextPrewarm`, logging `UI prewarm: …`; `FrameDraw::ui_prewarm`.
- **UI lab**: the interactive run is a `play` state with a HUD row, a pause menu and a settings screen (display mode, UI and text scale, volume, a `jump` rebind, Back); the `menus` fixture (smoke's `UI screens` row) and the `menu`, `menu-prewarm` and `menu-cold` perf fixtures.

### Changed

- **Schedule** (`D-163` amends `D-149`): `pre_update` runs `display_input, ui_state_roots, ui_route, ui_animate, state_dispatcher`, so a state's `update` reads this frame's routing; the template and examples' pinned schedule strings follow.
- **Paint and style rules** (`D-163` amends `D-125`, `D-147`, `D-149`, `D-159`): a label's colour-only change repaints without re-setting its text, render bakes no style colour into glyphs, a widget under a disabled container looks disabled, and a frozen root takes no input while it blocks.
- **Breaks for the freeze**: `PaintCommand::Text` gains `scale`, and its `rect` is the label's content box.
- **Records**: `DESIGN.md`'s Gameplay Screens section and frame map; three break-ledger rows; w01's M4 row; five backlog rows (interaction-state easing, size tracks, fading a span with its own colour, prompt icons, keymap-aware names) and the T2 row's atlas readout; the LLM index's UI, state stack and UI lab rows.

### Fixed

- **UI F4**: a padded label measured, wrapped and painted at its border box; it now measures and commits at its content box.
- **UI F2's remainder**: a widget inside a disabled container kept its own look; it now applies its `disabled` variant.

## [0.75.0] - 2026-10-14

Summary: M55, W1 BC (plan archived at `docs/plans/archive/1.0/phase6-milestone-55-broader-controls.md`): checkboxes and horizontal sliders in the core UI, the two controls M4's settings screen needs, changed by the pointer, the keys and the `ui_*` actions and reported as `UiEvent::ValueChanged`.

### Added

- **Checkboxes and sliders** (`D-162`): `WidgetKind::Toggle` and `Slider`, focusable, interactive leaves with the roles `Role::CheckBox` and `Slider`; `UiTree::toggle`, `slider`, `toggled`, `set_toggled`, `slider_value`, `set_slider_value`, `slider_range` and `set_slider_range`; `SliderRange` (`new`, `with_step`, `min`, `max`, `step`) in the new `tungsten_core::ui::control`, continuous or stepped, snapping in `f64` with `max` always reachable; natural sizes from the line height; `UiEvent::ValueChanged` with `UiValue` (`Bool`, `Number`) and `EventQueue::<UiEvent>::value_changed`. An activation flips a toggle after its `Activated`; a primary press and the moves while it holds set a slider from the pointer; `ui_left` and `ui_right` step a focused slider on the navigation repeat. The setters send nothing.
- **Theme kinds**: `KindStyles::toggle` and `slider` with built-in looks from the tokens, and the theme file's `toggle` and `slider` kinds; the mark, the fill and the thumb paint in the kind's text colour.
- **UI lab**: a "Settings" window in the interactive run whose controls switch and pace the damage numbers and show a volume readout, with the lab theme's control looks.

### Changed

- **Paint, relayout and direction rules** (`D-162` amends `D-125`, `D-147` and `D-149`): a toggle paints a mark after its box when on and a slider its track, fill and thumb in place of its box; a control's colour-only style change repaints without relayout; left and right step a focused slider instead of moving focus.
- **Breaks for the freeze**: `KindStyles` gains two fields.
- **Records**: `DESIGN.md`'s Broader Controls section; the break ledger's two M55 rows; w01's BC row; a backlog row for the controls beyond checkboxes and sliders, which takes `D-149`'s popup and click-outside limits; the workflow and the release guide label the next session's prompt with its mode, model and effort from the catalog.

## [0.74.0] - 2026-10-14

Summary: M54, W1 WL with W5a (plan archived at `docs/plans/archive/1.0/phase6-milestone-54-world-labels-gamepad.md`): world-anchored labels for damage numbers and name tags, drawn as one text batch under the UI, and gamepad input in core with its bindings, analog values and UI navigation. The `gilrs` backend did not land, since neither `gilrs` nor `gilrs-core` ships a licence file, so no window reads a pad yet ([known issues](docs/known-issues.md)).

### Added

- **World labels** (`D-161`): `WorldLabel` and the `WorldLabels` resource, pushed each frame and drained by the extract, which projects through the new `CameraState::world_to_screen`, culls outside the view grown by 64 UI units, keeps the first 512 and snaps each label's scale to eighths; `WorldLabelRun`, `Renderer::update_world_labels` and `FrameDraw::world_labels`; the labels draw as one glyphon batch on the shared layout cache, counted under the trim rule; `RenderCounts` and `TextStats` count them, and the HUD's `ui` row shows the counts.
- **Gamepad input in core**: `GamepadId`, `GamepadButton`, `GamepadAxis`, `AxisDirection`, `STICK_PRESS` and `STICK_RELEASE`; `InputState` keeps each pad's buttons, stick directions and axes with edges in both views and records them in the raw stream; the `gamepad_button` and `gamepad_axis` bindings in `input.json`; `ActionMap::value` for analog movement; the UI router navigates, repeats and activates on pad buttons and stick directions, keyed by their pad, and `RoutedInput` reads a stick the UI holds as 0; `InputDevice::Gamepad`; the harness presses pad bindings on pad 0.
- **UI lab**: a `labels` fixture compared with `ui-labels.png`, and floating damage numbers in the interactive run.
- **Template**: the moves bind the left stick and the d-pad, mute binds North, and movement reads `ActionMap::value`.

### Changed

- **The `ui_*` defaults** bind South, East, the shoulders, the d-pad and the left stick; `ui_prev` is LeftShoulder rather than empty. Focus shows after a pad press, and focus loss releases pad input and zeroes the axes.
- **Overlay order and layout cache** (`D-161` amends `D-085` and `D-147`): world labels draw before the paint list, and the layout cache ages once per frame in which the sections or the labels changed.
- **Example 02**: the `integrated` row's name tags are world labels at the same pixels; its `bench:` line gains `labels`, `label_glyphs` and `text_layouts`, which move its digest to `6ae63eae31b75278` while the work stays at `workload_version` 1.
- **Breaks for the freeze**: `Binding` is `#[non_exhaustive]`; `RenderCounts` and `TextStats` gain fields.
- **Records**: `DESIGN.md`'s World Labels and Gamepad section; the break ledger's five M54 rows; the LLM index's input and text rows; w01's WL row; w05's placement; four backlog rows; a known-issues row for the missing gamepad backend.

## [0.73.0] - 2026-10-14

Summary: M53, W11b and W11c (plan archived at `docs/plans/archive/1.0/phase6-milestone-53-settings-save-slots.md`): a shipped game keeps its player's settings and saves in the user folder. One atomic write serves the action map, the settings and the save slots; typed settings (display mode, resolution, vsync, UI scale, master volume) sit between `tungsten.json` and the environment; the player's bindings go over the shipped `input.json`; a corrupt user file falls back to defaults beside a `.bad` backup; save slots hold the game's own serde types in a versioned envelope with the game's own migrations (`D-159`, amending `D-008`, `D-045` and `D-119`; `D-160`). The template mutes on M and continues from an autosave that pause writes. Smoke mode has no user folder, so captures read no user file; the engine schedule, the physics hashes, the benchmark digests and the pixel references are unchanged.

### Added

- **Atomic writes** (`D-159`): `tungsten_core::persist::write_atomic` and `WriteError`: a synced temp file renamed over the target, the folder synced on Unix, a Windows rename blocked by another process retried five times before `Busy`.
- **Settings**: `Settings`, a `World` resource read from and saved to `<settings>/settings.json` with only the values the player set, `SettingsError`, `Config::apply_settings` and `tungsten::apply_settings`, which applies a change at runtime as a restart would; `ScaleFactor::ui_scale` and `set_ui_scale`, with `get()` the OS scale times the UI scale.
- **Bindings in the user folder**: `ActionMap::with_user_layer`, `user_layer_path` and `take_load_warnings`; a rebinding saves only the actions that differ from the shipped file, to the user folder.
- **`UserFolder`**: `GameConfig::user_folder`, set in code, `Platform`, `At(dir)` or `Off`, ahead of `TUNGSTEN_USER_DIR`, so tests never touch the developer's own files.
- **Save slots** (`D-160`): `SaveData`, `SaveSlots` (`save`, `load`, `list`, `delete`), `SlotInfo`, `SlotList`, `SaveError` and the `Value` re-export: a versioned envelope, one migration per older schema through the game's `migrate`, a newer schema refused, lowercase slot names.
- **Template**: `toggle_mute` on M, saved in the settings; gameplay continues from slot `autosave`, which pause writes and which is never overwritten after a failed load; `log` in its manifest; its tests run with `UserFolder::Off` or a temp folder.

### Changed

- **Loading order** (`D-159` amends `D-008`): `tungsten.json`, then the player's settings, then the environment overrides; a user file the game wrote never stops it, while the shipped files stay fatal when invalid.
- **Action map persistence** (`D-159` amends `D-045`): under `App`, `persist` writes the user folder's `input.json`, never the shipped one, and returns `MissingSourcePath` without a folder; a hot reload keeps the player's layer.
- **Records**: `DESIGN.md`'s Settings and Save Slots section, its config, input and user-folder text and the save/load non-commitment narrowed to World snapshots; the getting-started guide's Settings and saves section; the LLM index's config, user-folder and input rows; the break ledger's two rows; the W11 and W6 files.

### Fixed

- **Core F4**: a binding with no name in `input.json` (`KeyCode::Other`) is skipped on save with a warning instead of failing the whole save, an action left with none is left out, and `"button0"` loads, so every saved button loads at the next start.

## [0.72.0] - 2026-10-14

Summary: M52, W13c and W13d (plan archived at `docs/plans/archive/1.0/phase6-milestone-52-controllers-helpers.md`): the kit's character controllers and gameplay helpers, a platformer controller and a top-down mover on kinematic bodies, health and damage with an invulnerability window and a hit flash, trigger zones, a path follower and a per-entity state machine, with the systems that drive a body or count a window in `fixed_update` before `physics_step` (`D-158`). Example 01's player stays its own: its move onto the platformer controller stopped at the plan's stop condition, since the route test found a corner (`gate_step` to `gate_crest`) that only the dynamic solver's push-out passed. No core, render or umbrella runtime file changes; the physics hashes, the benchmark digests and the pixel references are unchanged.

### Added

- **Platformer controller** (`D-158`): `PlatformerController` and `PlatformerControllerPlugin` (`platformer_controller`): run, a ground check, coyote time, a jump buffer and variable jump height, with `launch`, `push` and `lock_input`, moving a kinematic body by casts that slide along walls, land on floors and ride a kinematic ground; a jump lies on the exact parabola at each step.
- **Top-down mover**: `TopDownMover` and `TopDownMoverPlugin` (`top_down_mover`), sliding along walls and stopping at bodies.
- **Health and the hit flash**: `Health`, `damage`, `Hit`, `Damaged`, `HitFlash` and `HealthPlugin`, the windows counted by the fixed step (`health_tick`) and the flash drawn through the `damage_flash` material after the tweens (`hit_flash_tick`), restoring the sprite's own material and override block.
- **Trigger zones**: `TriggerZone<Z, T>` and `TriggerEntered<Z, T>`, over the step's `SensorEntered` and keyed by the game's own component types.
- **Path follower**: `PathFollower`, stopping, looping or ping-pong and eased per segment, and `PathFollowerPlugin` (`path_follow`).
- **State machine**: `StateMachine<S>` and `StateMachinePlugin<S>`, with enter, exit and update hooks per state.

### Changed

- **The kit's stages** (`D-158` amends `D-155`): a kit system that drives a body or counts a window runs in `FixedUpdate` after the history snapshot and before `physics_step`, and a trigger zone's after the step.
- **Records**: `DESIGN.md`'s Controllers and Gameplay Helpers section; the LLM index's kit row; known issues gain the controllers' recorded limits and example 01's route corner; the backlog gains slopes, one-way platforms and ladders; criteria Q22 answered by its default; the W13 file's follow-ups, the break ledger's addition row and the roadmap's `w13cd` stop.

## [0.71.0] - 2026-10-14

Summary: M51, W16b (plan archived at `docs/plans/archive/1.0/phase6-milestone-51-prefabs-tiled-objects.md`): prefab files in a `prefabs` manifest section, spawned by ID at once or through the command buffer; Tiled object layers whose object classes name prefabs, their properties written over the prefabs' components; the asset-checked registration form with the engine's `particle_emitter` and `tilemap` components on it; a `#[non_exhaustive]` `TilemapData` with a builder for maps built in code; and the kit's spawner (`D-157`, amending `D-032` and `D-153`). The template's player and example 01's ten ambient emitters spawn from prefabs. The determinism and containment hashes, the `integrated`, `gpu` and `gpu-throughput` digests, `gpu-visual.png`, the post-stack, transition and UI overlay references, `DefaultPlugins`' and the template's schedules and `api/tungsten-render.txt` are unchanged.

### Added

- **Prefab files** (`D-157`): a `prefabs` manifest section of files under `assets/prefabs/`, each a scene entry's fields without `transform`, parsed as strictly and checked against the World at load (`PrefabData`, `PrefabRegistry`, `PrefabError`); `tungsten::asset_loader::load_prefabs`, and `reload_prefab` for later spawns, a bad edit keeping the previous prefab.
- **Spawning by ID**: `World::prepare_prefab` and `spawn_prefab`, `PreparedPrefab::with` and `spawn`, and `CommandBuffer::spawn_prefab` for a system, each one archetype move; a failed spawn leaves the World as it was.
- **Tiled objects**: object layers load into `TilemapData::object_layers` (`ObjectLayer`, `MapObject`); `World::spawn_map_objects` spawns each classed object's prefab, its custom properties written over the prefab's components by dotted path, all or nothing, with `check_map_objects` and `prepare_map_objects` beside it.
- **Asset-checked components**: `ComponentRegistry::register_with_assets` and `check_in` and `World::register_component_with_assets`, with `MissingAsset` and `ComponentError::MissingAsset`; the engine's `particle_emitter` (`ParticlesPlugin`) and `tilemap` (`App`) components, for scenes and prefabs alike.
- **Tilemap builder**: `TilemapData::new`, `add_tile`, `add_layer`, `set_tile` and `fill`, for a map built in code.
- **Spawner**: the kit's `Spawner` and `SpawnerPlugin` (`spawner_tick`): a prefab at its entity's position once per interval of game time.

### Changed

- **Breaks** (the W4 ledger's five W16b rows): `TilemapData` is `#[non_exhaustive]`, built outside core with `new` and the setters; the manifest types gain `prefabs` and `ManifestError::MissingPrefabFile`; a Tiled object that is templated, classed and rotated, or given two classes or one property twice fails the load; `particle_emitter` and `tilemap` are default component names.
- **Template and example 01**: the template's player is a prefab, its harness loads the manifest's prefabs, and its `AGENTS.md` and the getting-started guide say how prefabs spawn; example 01's ten ambient emitters are one prefab class on its level's `emitters` object layer, which `tools/level.py` writes.
- **Records**: `DESIGN.md`'s Prefabs and Tiled Objects section, the reload matrix's Prefab row and the tilemap paragraph's object layers; the assets table's Tilemap and Prefab rows; the LLM index's prefab route; known issues, the backlog and the W13 and W16 files take M51's follow-ups; the roadmap's `w13cd` summary drops the spawner.

## [0.70.0] - 2026-10-14

Summary: the 0.70 review fixes (plan archived at `docs/plans/archive/review-fixes-0-70.md`), a break from the road to 1.0 that fixes the confirmed, high-value findings of the 2026-10-14 correctness review of `026f9e4`, with regression tests (device-free policy tests and scratch GPU probes where a failure needs a device), and files the rest in `docs/known-issues.md` by home. Crashes, hangs and silent losses become errors, fallbacks or no-ops; a disabled container disables what is inside it and nested focus scopes restore focus (`D-125`, `D-149`); a sleeping island wakes when its static or tile support changes (`D-156`, amending `D-065`). The determinism and containment hashes are unchanged, and `integrated` and `particles` read no owned metric `regressed` against 0.69 (`perf-runs/20261014-r070-review-fixes/`).

### Fixed

- **Text line height** (UI F1, render F2): a theme file's `line_height` must be finite and above 0, and a `TextSection` or style line height that is not, `TextSection::default()`'s 0 among them, lays out at 1.25 times the font size, where cosmic-text's assert panicked.
- **Shaders and SMAA** (render F3, F6): the shader cache parses and validates with the device's Naga capabilities and creates each module inside a validation error scope, so a shader using a feature the device lacks is an error at load or reload, not a panic; turning SMAA on builds its pipelines inside an error scope and stays off when they fail.
- **MSAA 2 and 8** (render F1): the renderer asks for the adapter's own format features and falls back to 4, then 1, with a warning, when the surface format or, with depth, `Depth32Float` cannot take the count; `msaa: 8` panicked on the reference machine.
- **Sizes past device limits** (assets F2, render F8, F9): a sprite larger than an atlas page fails `load_sprites` with an error and leaves a repack's previous atlas; a window past `max_texture_dimension_2d` renders at that size; instance buffers stay within `max_buffer_size`, and a frame past it draws the first instances that fit.
- **Asset and config input** (assets F3, F6, core F6): a decoded sample rate outside 1,000–384,000 Hz is `AudioDecodeError::UnsupportedSampleRate`; `AnimationData::total_duration_ms` saturates; `tungsten.json` and `input.json` parse past a UTF-8 byte-order mark, which a persist keeps.
- **Runtime edges** (core F1, F2, F3, UI F5, F7): a `call` that despawns a spawn recorded after it drops that spawn's inserts instead of panicking at the flush; a written tween `duration` that is not finite and positive acts as `Tween::new`'s; `CameraBounds::clamp_position` survives a NaN rotation or bound; `FixedAdvanceMeasure` no longer hangs on an advance of 0 or below; UI clip rectangles far from the origin no longer overflow `i32`.
- **Font reload** (render F7): data with no face keeps the font's faces and logs an error, where the faces went first and the log said it had reloaded.
- **Volumes** (assets F5, UI F9, app 6): a volume that is not finite or is negative plays at 0, in `AudioCommands` and again in the mixer; a manifest sound `volume` must be finite and at least 0. The summed output still has no clamp (`D-029`).
- **UI input** (UI F2, F3): a widget inside a disabled container takes no focus, press or click, and disabling releases the focus, hover and press under it (`D-125`); focus records a scope only when it enters from outside, and closing scopes restores the newest record that can still take focus (`D-149`).
- **Sleeping** (physics F1, F4, `D-156`): a sleeping island within the speculative slack of a static or tile support that goes, moves or changes wakes at the next step; a `time_to_sleep` of 0 or less no longer sleeps a moving body.
- **Tools and reload** (app 8, 10, 11, render F5): the inspector picks through `CameraState::screen_to_world`, so a rotated camera picks right; an unknown tilemap ID warns once; the watcher logs its errors and dropped events once, and a stopped watcher hands over its last paths and turns hot reload off; a material whose first upload failed builds when its shader is fixed.
- **Manifests and maps** (assets F7, F8): an ID repeated inside one manifest section is a parse error (`D-017`), and a Tiled group layer is an error, where its layers were skipped.

### Removed

- **`MaterialRegistry::id_for_path`** (assets F9): its path-to-ID map named one material per manifest path, though every material of a manifest shares it; nothing outside its tests called it.

### Changed

- **API** (`api/*.txt`, the W4 break ledger): `Renderer::reload_font` and `TextPipeline::reload_font` return whether the data held a face; `AudioDecodeError` gains `UnsupportedSampleRate`; `tungsten_core::assets::oversized` and `assets::audio::SUPPORTED_SAMPLE_RATES` are new; `Pcg32::next_range`'s doc says `[lo, hi]`.
- **Known issues**: 26 rows carry the review's open findings to their homes (W1 M4, W6c, W7b, W11b, W12b with W1 M6 and the Phase 6 QA pass), and the inspector's entry goes.

## [0.69.0] - 2026-10-14

Summary: M50, W13a and W13b (plan archived at `docs/plans/archive/1.0/phase6-milestone-50-kit-basics-hierarchy.md`): `tungsten-kit`, a fourth crate on core alone, re-exported as `tungsten::kit` behind the default `kit` feature, with opt-in plugins for an animated sprite, lifetimes, despawn outside a region or the view and a sound per event, `cursor_to_world`, and a positions-only transform hierarchy propagated after the physics sync and again after the tweens; the engine's system names move to core (`D-155`, amending `D-006`, `D-107`, `D-128` and `D-133`). The determinism and containment hashes, the `integrated` and `particles` digests, `gpu-visual.png`, the post-stack, transition and UI overlay references, `DefaultPlugins`' schedule and `api/tungsten-render.txt` are unchanged; one direct pair's `particles` `particle_count_refresh` p50 reading (0.620 → 0.654 ms) is accepted by the owner as the recorded same-build drift.

### Added

- **`tungsten-kit`** (`D-155`): a crate on `tungsten-core` alone with no new third-party dependency, private modules re-exported at its root and `#![deny(missing_docs)]`; an item joins when it is generic and has a user, with a rustdoc example and a harness test. Each item is an opt-in plugin a game adds after the engine's; `DefaultPlugins` holds none, and the kit's ordering constraints are if-present.
- **Animated sprite**: `AnimationPlugin` advances each `AnimationState` on the game clock and writes the current frame into `Sprite.asset_id`, and registers the `animation` scene component.
- **Lifetimes and despawn outside**: `Lifetime::new(seconds)` with `LifetimePlugin`; `DespawnOutside::region(min, max)` and `DespawnOutside::view(margin)` with `DespawnOutsidePlugin`; both despawn the entity with its children.
- **Sound on an event**: `SoundOnEvent::<E>::new(name, sound)` and `select(name, pick)` play each event once at the manifest volume, whatever the system's order against the senders.
- **Cursor in world space**: `cursor_to_world(&World)` and `CameraState::screen_to_world`, `view_projection`'s inverse, rotation included.
- **Transform hierarchy**: `Parent`, `Children`, `LocalOffset`, `spawn_child`, `despawn_recursive` and `HierarchyPlugin` (`transform_propagate` after `physics_sync`, `transform_propagate_late` after the tween tick). Positions only; bodies stay on roots (`D-132`), a child whose parent died goes at the next propagation, and a recursive despawn spares a child detached earlier in the same flush.

### Changed

- **System names** (`D-155`, amending `D-133`): the engine's 17 name constants live in `tungsten_core::schedule::names`; `tungsten::plugins` re-exports each, so no path changes.
- **Snapshots and routing**: `api/tungsten-kit.txt` is a fourth snapshot (`D-107`); `check-repo.py`'s selector routes `crates/tungsten-kit/` to the kit's tests and the umbrella's `kit_tests`.
- **Records**: `AGENTS.md` lists the kit and gains its "Where code goes" row; the template's `AGENTS.md` takes generic gameplay from `tungsten::kit`; `DESIGN.md`'s Kit and Transform Hierarchy section; the LLM index routes the kit (the platformer row trimmed to its folder); known issues gain the kit's limits and the inspector's rotated pick; the break ledger lists the kit for the freeze; the roadmap's `w13ab` summary drops W13d's health and damage.

## [0.68.0] - 2026-10-13

Summary: M49, W6a (plan archived at `docs/plans/archive/1.0/phase6-milestone-49-kinematic-sensors-queries.md`): kinematic bodies, sensors and spatial queries in core physics. A kinematic body moves by its velocity, pushes dynamic bodies and is never pushed, and its contact events name the dynamic body; a sensor reports each body or solid tile it begins to overlap as `SensorEntered`; ray and shape casts, overlaps and nearest-surface queries read the last step's bodies, sensors and tiles from `&World`. A probe of 500 bodies pressing on a kinematic body set two rules: a world with a kinematic body runs a step past 1/60 s in up to twice the substeps, and a moving kinematic body's wake reaches through the island it presses (`D-154`, amending `D-033`, `D-064`, `D-065`, `D-066`, `D-081`, `D-092` and `D-094`). The determinism and containment hashes, the eight row digests and `gpu-visual.png` are unchanged.

### Added

- **Kinematic bodies** (`D-154`): `BodyKind::Kinematic`, `RigidBody::kinematic` and `RigidBodyBundle::kinematic`. A kinematic body moves by its `Velocity` each substep without gravity, pushes dynamic bodies from inverse mass 0, passes static and kinematic bodies and tiles, and wakes a sleeper it touches or closes on at any speed; a body touching a moving one keeps its island awake.
- **Sensors** (`D-154`): `BodyKind::Sensor`, `RigidBody::sensor`, `RigidBodyBundle::sensor` and `SensorEntered { sensor, other }`, sent once for each pair a sensor begins to overlap at the step's end (`other: None` for a solid tile); `PhysicsPlugin` registers its queue.
- **Spatial queries** (`D-154`): `cast_ray`, `cast_shape`, `overlap` and `nearest`, with `SpatialFilter` and `SpatialHit`, over an index of the last step's final positions built at most once per step; a tile face its solid neighbours hide is never hit.
- **Scene and overlay**: `rigid_body` entries take `"kinematic"` and `"sensor"`; `PhysicsDebugOverlay` outlines them in `color_kinematic` and `color_sensor`.
- **Crowd probe**: three release-only tests in `crates/tungsten-core/tests/physics_containment.rs`, 48 cases over shapes, spawn orders and frame dts.

### Changed

- **Physics API** (`D-154`): `BodyKind` and `CollisionEvent` are `#[non_exhaustive]`; code outside the crate builds an event with `CollisionEvent::new`, whose `a` is the body the contact pushed.
- **Kinematic contacts** (`D-154`, amending `D-064`, `D-065` and `D-094`): a world with a kinematic body that has a collider runs `clamp(⌈substeps · dt · 60 − 0.001⌉, substeps, 2 · substeps)` substeps, eight at 1/30 s, and a moving kinematic body's island wakes the sleepers ahead of it at any speed; every other world, the benchmark rows among them, keeps `substeps`.
- **Records**: `DESIGN.md`'s Physics section; known issues gain the sensor, query and kinematic limits; the LLM index routes `core/physics/query.rs`; the benchmarks' G1 and G2 landed; four break-ledger rows.
- **Critique cost** (`tungsten-milestone` step 7, skeleton §9): a second plan round drops §9 and the evidence log from the artifact and passes a focus file of round 1's changes and rejections; §9 records the footer's output cap, command count and output size. The user-level `critique` gains `--focus-file`, `--dry-run`, a per-run command trace and a 4,000-token cap on each command's output, and its repository prompt asks for narrow, batched reads.

## [0.67.0] - 2026-10-13

Summary: M48, W16a (plan archived at `docs/plans/archive/1.0/phase6-milestone-48-component-registry.md`): scene entries name registered components. A `ComponentRegistry` World resource maps names to serde types; a game registers with `App::register_component`, a plugin through `World::register_component`; a scene entry's `"components"` object is checked at load against the World, its errors naming the file, the entry and the field, and spawns with the entry; the engine registers `rigid_body`, `light`, `parallax_layer` and `squash_stretch` where their readers live, and scene files reject unknown keys (`D-153`, amending `D-046` and `D-103`). The determinism and containment hashes, `DefaultPlugins`' schedule and the `just visual` comparisons are unchanged.

### Added

- **Component registry** (`D-153`): `tungsten_core::component_registry` with `ComponentRegistry` (`register`, `register_with`, `contains`, `name_of`, `names`, `len`, `is_empty`, `check`, `prepare`), `PreparedComponent`, `SpawnContext` (the entity's transform and `&World`) and `ComponentError` (`Unknown`, `Invalid` with the field path), re-exported at the core root; `World::register_component` and `register_component_with`, which insert the registry on a bare World; `App::register_component`. One new dependency, `serde_path_to_error` 0.1.20 (`D-015` rule 3), and a `serde` edge for the umbrella.
- **Scene components** (`D-153`): `SceneEntry.components`; `spawn_scene` prepares every component with `&World` before it changes anything, then queues each entry's components after its fields in name order, in one archetype move; `rigid_body` (`PhysicsPlugin`, a `RigidBodyBundle` at the entry's position), `light` and `parallax_layer` (`App`, beside the default extracts) and `squash_stretch` (`GameFeelPlugin`), their JSON shapes in the module doc.

### Changed

- **Scene loading** (`D-153`, amending `D-046`): `SceneData::load(path, world)` and `asset_loader::load_scene(world, path)` check each entry's transform (finite, positions within ±2^24), tweens and components against the World's registry, stopping at the first error with `entities[<i>]` and the field; the five scene structs deny unknown keys, and a repeated component name or key fails the parse; example 03 loads through `load_scene`.
- **File-format promise** (`D-153`, amending `D-103`): from 1.0 the component names `App` and `DefaultPlugins` register are fixed; a minor release adds names only in plugins a game adds itself.
- **Records**: `DESIGN.md` gains "Component Registry — M48"; the index routes `core/component_registry.rs`; three break-ledger rows; the W16b, W6a and W14 follow-ups; the core scene tests remove their temp directories, so known issues keep only the manifest helper's.
- **Critique effort** (`tungsten-milestone` step 7): plan critiques run at the critic's default, xhigh; only a level C plan's first round passes `--effort max`. Three parallel `gpt-6-astra` runs exhausted the ChatGPT plan's 5-hour usage window in under 10 minutes on 2026-10-13, and a plan can need up to three critique runs.
- **Critique usage** (skeleton §9): the critic's footer shows the ChatGPT plan's 5-hour and weekly usage windows before and after each run, and §9 records them with the rest of the footer.

## [0.66.0] - 2026-10-13

Summary: the 0.66 project-health pass (plan archived at `docs/plans/archive/project-health-pass.md`), a short break from the road to 1.0 that makes its remaining stops faster to run. The road runs without owner-approval stops (`D-150`), Opus 5.5 max stays only where a session's judgment is final (`D-151`), and records written at a release's cut hold through its merge (`D-152`). Two Phase 6 stops fold into others, the agent docs and memory lose stale and duplicated text, and the plan critic moves to `gpt-6-astra` with a larger budget. No engine code, public API, asset or shader changes.

### Changed

- **No approval stops** (`D-150`, amending `D-109`, `D-118` and `D-140`): plan and QA-plan sessions end with the run prompt, and their open questions take their stated defaults; a level C run critiques its step 1 API and template diff in place of the owner's review; gates run in auto mode, take each question's stated default and sign their records; graduation sessions end. `prompts.md` drops `approve`, `answer`, `run-c1`, `run-c-rest`, `game-spec` and `graduate` and keeps one Release flow for every level; `roadmap.py` derives `plan` → `run` from the plan's status header and evidence rows. The roadmap page, the milestone skill and skeleton, workflow §1–§4, §8 and §9, the plan routes, `AGENTS.md` and validation follow, and q2, q3 and q22 gain defaults.
- **Session tiers** (`D-151`, superseding the Opus max clauses of `D-118` and `D-136`): Opus 5.5 max only for level C plans and gates at complexity 2–4, xhigh for every other session stage. Of the session stages left, 8 of 42 stay at max, where 43 of 46 were before.
- **Records at the cut** (`D-152`): the 1.0 README's owned fields count a cut, tagged or merged stop as closed, `just release-cut` runs `roadmap.py summary --write`, and register rows record the cut and are not edited after a merge.
- **Roadmap**: W11b and W11c run as one candidate, and W5a pairs with W1 WL ahead of M4, whose playthrough needs a gamepad, so 23 stops remain where 25 did. The register's released rows keep their release facts, the implementation plan drops its revisions list (87 KB → 64 KB), and the workflow drops its Step 0 proposals.
- **Tooling**: `check-repo.py` prints errors and a note count (`--notes` lists the notes); `roadmap.py status` names archived plans as archived; `state.sh` shows whether a plan's run has started and its critique is recorded, and loses the Step 0 block.
- **Docs**: the render rules point at `just smoke` and `just visual`; tungsten-wgpu names `ui.rs` and `text/gpu.rs`; agent setup names cargo-shear's `ignored-paths`; validation lists the UI overlay comparison; the LLM index drops its committing row; the AI-workflow research plan is archived, its proposals 4–7 and 9 carried to known issues with this pass's follow-ups.
- **Critique**: step 7 and skeleton §9 name the user-level critic, now `gpt-6-astra` at effort max with its 872,000-token context window, up to ten findings, a 60,000-character soft size limit, and repository reads that check every claim a plan names.

## [0.65.0] - 2026-10-13

Summary: M47, W1 M3 (plan archived at `docs/plans/archive/1.0/phase5-milestone-47-ui-input-routing.md`): the UI takes input before gameplay. One `ui_route` system in `pre_update` turns the frame's ordered raw input into hover, press, capture, focus and `UiEvent`s against the last committed layout, the engine-owned `ui_*` actions drive tab order and directional focus with the router's own repeat, focus shows after keyboard use, a hovered widget sets the system cursor, and the opt-in `RoutedInput` gives gameplay the input the UI did not take, with no key left stuck on either side (`D-149`, amending `D-125`). The determinism and containment hashes, the row digests and the 37 visual captures are unchanged.

### Added

- **Routing** (`D-149`): `tungsten_core::ui::ui_route_system`, `UiRouter` (`settings`, `last_device`, `pointer_over_ui`, `wants_keyboard`, `cursor`), `UiRouteSettings` (repeat 0.5 s then 0.1 s, double click within 0.5 s and 4 units), `InputDevice`, and `UiEvent` (`PointerEntered`, `PointerLeft`, `Pressed`, `Released`, `PressCancelled`, `Activated`, `DoubleClicked`, `FocusGained`, `FocusLost`, `Cancel`) with `widget()` and `EventQueue::<UiEvent>::activated`, which reads one activation once; `RoutedInput`, an `InputState` only the router feeds, which `ActionMap` reads through `Deref`.
- **Tree and focus** (`D-149`): `UiTree::set_modal` and `modal`, `set_cursor` and `cursor` with `CursorIcon`, `hovered`, `pressed`, `focus_visible`, `set_focus_neighbor`, `focus_neighbor`, `set_focus_wrap`, `focus_wrap` and `focus_direction` with `NavDirection` (the explicit neighbour, else the nearest focusable widget that way, scored by the distance plus twice the offset across); `WidgetState::{Hovered, Pressed}`; the default map's `ui_accept` (Enter, Space), `ui_cancel` (Escape), `ui_next` (Tab), `ui_up`, `ui_down`, `ui_left`, `ui_right` (the arrows) and `ui_prev` (unbound), with name constants.
- **Engine and harness** (`D-149`): `UiPlugin` (`ui_route` after `state_dispatcher`) in `DefaultPlugins`; `App` inserts `UiRouter` and `RoutedInput`, drives `RoutedInput`'s fixed view beside `InputState`'s and sets the window's system cursor; `UiHarness::pointer_to`, `pointer_down`, `pointer_up`, `click`, `key_down`, `key_up` and `find`; the root re-exports `RoutedInput`, `UiEvent` and `UiRouter`; `ui_route_bench` (an empty routing 179 ns, a 100-button menu's move and click 3.7 µs).

### Changed

- **Hit testing** (`D-149`, amending `D-125`): paint order reversed through the paint clip stack, so a child overflowing a parent that does not clip is hit where it paints and one outside a clipping ancestor is not; a root not yet laid out takes no hits, and a shown modal root blocks the roots below it. Hiding or collapsing a focus scope restores the focus recorded on entering it, as removal does; re-entering a scope replaces its record.
- **Styles** (`D-149`): the `focused` variant applies only while focus is visible, layered under `hovered` and `pressed`; `disabled` applies alone; `widget_state` names the top layer.
- **The frame**: the exit check reads `engine_exit` in the routed input, so an Escape the UI took does not exit, and raw for a press made after `PreUpdate`; smoke runs drop the window's key, button, pointer and wheel events; `UiHarness` lays out at the logical viewport and `hit` takes window pixels; the schedule snapshots of the template and examples 01, 03 and 04 gain `ui_route`.
- **Example 05**: the popup is modal, Escape or its buttons hide it and the window's "Drop" shows it again with "Drop it" focused; the buttons ask for the pointer cursor; the HUD's icon and counter are pointer-transparent.
- **Records**: `DESIGN.md` gains "UI Input Routing — M47"; the index routes routing; the guide names it and `RoutedInput`; known issues lose the hit-test and paint-clip row; w01 §11's M3 row, three break-ledger rows and a backlog row for game cursors, visibility and grab.
- **Perf** (M47 step 5): every CPU row against 0.64 (`git archive 0c2f652`) on two direct pairs and an aligned pair, digests 8 of 8 in every compare: `churn` `flush` p50 reads `regressed` in one direct pair (+0.084 ms) and `unchanged` on the aligned pair (`World::flush_reusing` moved modulo 64); both A/A pairs clean but for `gpu-throughput` `render_encode` p95, a two-valued reading; the 37 visual captures byte-equal; the physics release tests green.

## [0.64.0] - 2026-10-13

Summary: M46, W1 M2 (plan archived at `docs/plans/archive/1.0/phase5-milestone-46-ui-overlay-paint-list.md`): the UI draws. `UiTree` roots paint through one ordered paint list into the overlay pass: SDF rectangles with borders and corner radii, images and nine-slices from the sprite atlases, and text batches on glyphon's shared atlas under the T1b trim rule (`D-126`), clipped by integer physical-pixel rectangles under one rounding rule (`D-127`); a manifest theme asset restyles a running game, a layout-bounds overlay and a hide-UI action help debug it, and example 05 is the fixture (`D-147`, `D-148`). The determinism and containment hashes, the row digests, the 26 visual captures of examples 02–04 and every CPU row's owned metrics are unchanged. No new dependency.

### Added

- **The paint list** (`D-147`): `tungsten_core::ui::paint` with `PaintList`, `PaintCommand` (`Rect`, `Image`, `Text`), `ClipRect`, `to_physical` (the rounding rule: `floor(min · scale)` to `ceil(max · scale)`), `UiDebug` and `UiTree::paint`, which walks the layers low to high and each root's nodes in order, in physical pixels, with a clip stack from `set_clip_children`; `WidgetKind::Image` and `Role::Image` with `UiTree::image`, `set_image`, `image_sprite` and `set_image_tint`, a leaf measured at its natural size; `set_theme_asset` and `theme_id`; `layout` records its viewport, relayouts every root when it changes and marks paint when it laid a root out.
- **The UI pipeline** (`D-147`): `tungsten_render::ui` with `UiInstance` (80 bytes; shadow and gradient fields reserved) and `UiPipeline` on the internal `ui.wgsl`: a rounded-rectangle signed distance for fill and border, one-pixel analytic anti-aliasing, straight-alpha blending, sRGB colours decoded in the shader as glyphon's `Accurate` mode does; images sample the sprite atlas pages through the sprite pipeline's texture layout. The overlay pass draws the list's items in paint order, each under its scissor clamped to the attachment, then the text sections; `render_frame_full` and `render_frame_full_timed` take `ui: &PaintList`, and an empty list records nothing.
- **Text batches** (`D-126`, `D-147`): one glyphon `TextRenderer` per paint-list batch on the shared atlas; `trim` runs only before a full frame, forced every 16 changed frames, on `AtlasFull`, on a font reload and on every changed frame without batches; between full frames only batches whose signature changed re-prepare, a failed batch is not drawn and a batch absent for a frame prepares again; text node revisions; `TextStats` through `Renderer::text_stats`.
- **The frame** (`D-147`, `D-148`): `App::run_frame` lays the tree out at the window size in logical units through the renderer's text nodes before the extract, which repaints the retained list when the tree is paint-dirty or the scale, `UiDebug` or `AssetRegistry::sprite_epoch()` moved; `App` inserts `UiTree`, `UiDebug` and `UiThemeRegistry`; `UiHarness::paint` and `dump_paint`; `FrameDraw.ui`; the actions `engine_toggle_ui_bounds` (F5) and `engine_toggle_ui` (F6) with `ui_debug_toggle` in `PreUpdate` beside the HUD toggle; the HUD's `ui` row and `RenderCounts`' UI and text fields.
- **Theme asset and skins** (`D-148`): the manifest's `ui_themes` section, `ThemeFile` (optional fields over the built-in theme, colours `#rrggbb` or `#rrggbbaa`, an unknown field an error), `UiThemeRegistry`, `load_ui_themes`, `reload_ui_theme` (re-applied to the tree following the ID; a bad file keeps the previous theme) and the manifest reload's diff; `nine_slice` on sprite entries, carried to `SpriteAsset` through `set_sprite_nine_slice`; `AssetRegistry::sprite_epoch`.
- **Example 05, the UI lab**: a HUD with an icon and a live counter, a window with a nine-slice frame, a wrapped body and buttons, and a popup over it, with the theme `ex05_default` reloaded live; `TUNGSTEN_UI_LAB_FIXTURE={default|empty|hidden}` and `TUNGSTEN_UI_LAB_POST={off|vignette}`; `tests/screens.rs` (the paint dump's two batches) and `tests/ui_regression.rs` (the golden at tolerance 0, the direct and capture paths with UI visible under no AA, SMAA and a vignette, the hidden UI byte-equal to an empty one) in `just visual`; `tools/generate.py` writes its two sprites with the standard library.

### Changed

- **The partition rule** (`D-147`; w01 §6): as written, a text command over the union of the non-text commands since its batch opened closed the batch, so a label over its own panel started a new batch (seven for the lab's three roots). Turned around: every later text command joins, and a non-text command over any of the batch's text boxes closes it before itself; a batch draws where it closes. The lab paints two batches.
- **The overlay pass** keeps its label `tungsten_text_overlay_pass` and its `text` timing label (the `gpu` row's owned metric) and now holds the UI before the text; `TextPipeline::prepare` takes the paint list and `TextPipeline::post_frame` is gone (the break ledger's rows); the pass-order docs, the render crate's rules and the perf docs say so.
- **Records**: `DESIGN.md` gains "UI Overlay and Paint List — M46", the overlay in its frame order and the UI theme in its hot-reload matrix; `docs/assets.md` the `ui_themes` row and the `nine_slice` field; the index its UI paint, theme asset and example 05 rows; known issues the unreadable atlas size and the hit-test clip mismatch; w01 §11's M2 row; the schedule snapshots of the template and examples 01, 03 and 04 gain `ui_debug_toggle`.
- **Perf** (M46 step 7): every CPU row against 0.63 (`git archive f41e3c3`) on two direct pairs and an aligned pair, digests 8 of 8 in every compare: `churn` `flush` p50 reads `regressed` in both direct pairs (+0.098 and +0.076 ms) and `unchanged` on the aligned pair (code placement); both A/A pairs clean; `gpu` `text` p50 (0.070 ms) and `render_span` p50 `unchanged`; GPU engine time per frame `unchanged` on `gpu` and `integrated`; the physics release tests green.

## [0.63.0] - 2026-10-12

Summary: Phase 5's QA pass, its fourteenth and last milestone, M45 (plan archived at `docs/plans/archive/1.0/phase5-milestone-45-qa-pass.md`), in the 0.40 shape: an audit of what Phase 5 changed (0.42–0.62), its two bugs fixed with a failing test first, the follow-ups Phase 5 left to the pass, the records brought in line with the tree, and a close-out compare of every CPU row against 0.62.

### Added

- **`just clean-target`** (another session's maintenance, outside M45's plan, shipped as it stands under its Q6): `scripts/clean-target.py` reports the build artifacts cargo leaves behind in `target/debug`, keeping the newest two units per crate; `--apply` deletes them, `--keep N` and `--profile release` adjust it, and `just script-test` runs its tests.

### Changed

- **Example 01's history and timers** (M45 A6, A7): the swept hazard contact reads the engine's `PrevPosition`, which `physics_prev_snapshot` writes at the head of `fixed_update`, in place of the example's own `PreviousPosition`; the impact, sizzle and crush cooldowns, `Health`'s immunity and control lock and the black hole's lifetime count with `Timer::once`, the HUD's refresh with `Timer::repeating`. Ages and burn times stay `f32`.
- **Dependency hygiene** (M45 A3–A5): the template and the guide's snippet drop the unused `log` dependency; `just udeps` passes, with the 53 test modules included through `#[path]` listed under `[workspace.metadata.cargo-shear]` `ignored-paths`; `sync_position_to_transform` reads `Position` without borrowing it mutably.
- **Skills and prompts** (M45 A9): the decision skill's next-ID command no longer uses `$1`, which skill arguments replace; the milestone skeleton asks for expected decision IDs as bare numbers, since `just repo-check` rejects a plan's `D-` ID before its entry exists; the `qa-plan` prompt critiques the plan as the `plan` prompt does.
- **Records** (M45 A8, A11–A13): known issues lose the entries the pass fixed or closed (the hand-written loops stay, as system tests; a test that asserts stage order runs on `Harness`) and their stale line numbers; the index routes `crates/tungsten/build.rs`, files committing under `D-105` and the clock under `D-146`; the W8a and M44 register rows record their squash commits.
- **Perf** (M45 step 7): every CPU row against 0.62 (`git archive e95d973`) on two direct pairs and an aligned pair, digests 8 of 8 in every compare: `ecs` `bounds_wrap` and `churn` `churn_scan` read `regressed` in a direct pair and `unchanged` on the aligned pair (code placement), and `ecs` `buffs` p50 (0.64 → 0.66 ms) `unchanged` on the aligned pair run again at `--repeat 10`; both A/A pairs clean outside the listed exceptions once `gpu`'s ran again; the 26 visual captures byte-identical to 0.62's and the physics release tests green, the determinism and containment hashes unchanged.

### Fixed

- **A press made during a pause** (`D-146`, amends `D-137`; the break ledger's row): a frame with no fixed step whose game clock stood still while real time ran, paused or at a scale of 0, now drops the fixed view's input edges, so a press or release made on a stopped clock no longer reaches the first fixed step after the resume; a frame with no time at all keeps them. The template's `AGENTS.md` and the guide say so.
- **Debug picks** (M45 A2): the inspector's collider pick tests a body where the last frame drew it, its `Transform`, not the step's `Position`, which runs up to a step ahead at uncapped frame rates; `rustdoc::private_intra_doc_links` no longer warns on `just api` (M45 A10).

## [0.62.0] - 2026-10-12

Summary: Phase 5's thirteenth milestone, M44 (W1 M0b with W2 R2, plan archived at `docs/plans/archive/1.0/phase5-milestone-44-input-groundwork-late-acquire.md`). Input groundwork: 28 more `KeyCode` variants, the frame's raw input in arrival order, focus loss releasing held keys and buttons, modifiers, pointer leave and the `ScaleFactor` resource (`D-144`). Late acquire: a frame records and submits every pass before the stage that writes the swapchain before it waits for the surface, and records the rest after (`D-145`); the `gpu` row's `extract` is an accepted regression, the cost moved from its recording. The determinism and pinned containment hashes, the row digests and the pixel fixtures are unchanged. No new dependency, asset or manifest change.

### Added

- **Key codes** (`D-144`; the break ledger's `KeyCode` row): Home, End, Delete, PageUp, PageDown, both sides of Shift, Control, Alt and Super, KeyE, KeyG, KeyO, KeyQ, KeyT, KeyX, KeyZ, Digit4, Digit9, F5–F8, F10 and F12, named in `input.json` by their winit variant names (`D-045`). Every other key stays `Other`, whose number lasts one build and never serializes.
- **The raw input stream** (`D-144`): `InputState::raw_events()` lists the frame's `RawEvent { seq, input }`s in arrival order, recorded by the existing mutators and cleared by `begin_frame`: `RawInput` keys (with a repeat flag and the modifiers held), mouse buttons, pointer moves (only adjacent moves coalesce), pointer leave, the wheel, modifiers and focus. Nothing routes it yet (W1 M3). With it come `Modifiers`, `WheelDelta`, `focused`/`set_focused`, `modifiers`/`set_modifiers`, `pointer_in_window`, `pointer_left` and `suppress_until_release`.
- **`ScaleFactor`** (`D-127`, `D-144`): the display's scale factor as a core resource, 1.0 until the window reports its own at `resumed` and on `ScaleFactorChanged`; `get()` will multiply in the user's UI scale (W11b), and nothing applies it before W1 M2.
- **`render_encode_pre_acquire`** (`D-145`; the break ledger's row): `CpuFrameTimings::encode_pre_acquire_ms`, `FrameTimings::render_encode_pre_acquire_ms` and the `frame:` key, the part of `render_encode` recorded before the surface acquire.

### Changed

- **Late acquire** (`D-145`, W2 R2): `render_frame_internal` records the camera upload, the text preparation and every pass before the one that writes the swapchain (`D-087`'s stage) into a first command buffer and submits it before the acquire, so the GPU can start on them while the CPU waits; the swapchain stage, the text overlay and a capture frame's blit and readback record after it, and the GPU timestamps resolve there. An acquire that resized the targets records the first part again at the new size. A bloom slot that writes the swapchain stays whole after the acquire. Both presentation paths draw byte-equal frames: `just visual`'s eleven captures match the tree before.
- **Render timings** (`D-145`): `render_encode` stays the frame's whole recording, `render_submit_present` includes the early submit and `render_span` the gap across the acquire; the profiling workflow's telemetry and `render` classification say what each field measures.
- **Window input** (`D-144`; `tungsten/input_bridge.rs`): the bridge applies `Focused`, `ModifiersChanged`, `CursorLeft` and `ScaleFactorChanged` through one key table, drops winit's synthetic releases, keeps a key held across a focus change released until it is pressed again (its synthetic press and X11's auto-repeat are ignored until its release) and drops a repeat of a key not held.
- **Perf** (M44 step 5): every owned metric of every CPU row reads not `regressed` on both pairs against the tree before and on the aligned pair, or is cleared under the plan's Q10, except `gpu` `stage.extract`: p50 0.61 → 0.83 ms and p95 +0.15 to +0.20 ms in all three pairs and with the early submit off, while the row's `render_encode` reads 2.04 → 1.63 ms and `total` p50 10.76 → 10.65 ms; the owner accepted it as cost moved between CPU stages (`D-145`). GPU engine time per frame reads `unchanged` on `gpu` and `integrated`, both A/A pairs are clean outside the listed metrics and the digests match 8 of 8.

### Fixed

- **Keys held across a focus change** (`D-144`): focus loss releases every held key and mouse button with release edges and clears the modifiers, so a key no longer sticks after an alt-tab where winit sends no release (Wayland and macOS, which have no host to check them; known issues).
- **A timed frame resized in its acquire**: with GPU timing on, an acquire that resized the targets to a size with more bloom mips could overrun the frame's timestamp query set and panic; the frame now rebuilds its timing resources (`D-145`).

## [0.61.0] - 2026-10-12

Summary: Phase 5's twelfth milestone, M43 (W8a, plan archived at `docs/plans/archive/1.0/phase5-milestone-43-render-result-engine-bugs.md`), with the AI development workflow changes (`D-140`, `D-141`). Render results: each `render_frame*` call returns its frame's `RenderOutcome`, presented with the result of the capture armed for it or skipped, or the failed frame as `Err`; `TUNGSTEN_CAPTURE_FRAME` arms one frame, a capture that writes no file fails the run, and `App::run` returns the render failure, else the capture error (`D-142`). Burst `once: false` re-arms and zero pulses emit nothing (`D-143`); the default extract warns once per sprite ID. The far-plane tile step was skipped at its control and goes to W8b. The determinism and pinned containment hashes, the row digests and the pixel fixtures are unchanged. No new dependency, asset or manifest change.

### Added

- **`RenderOutcome`** (`D-142`, M43). `tungsten_render::RenderOutcome`, `#[non_exhaustive]`: `Presented { capture }`, where `capture` is the armed capture's result, the path written or the readback, encode or IO error; `Skipped` when the surface gave no texture (timeout, occluded, or still outdated after one reconfigure), which presents nothing and drops an armed capture unwritten.
- **`ParticleEmitterState::burst_fired` and `rearm_burst()`** (`D-143`): the burst latch, which `continuous_accum` no longer doubles as, and the call that re-arms a `once: false` burst; it does nothing on a drained emitter.

### Changed

- **Render frames return their result** (`D-142`, amending `D-047`; the break ledger's row): `render_frame`, `render_frame_with_quads`, `render_frame_full` and `render_frame_full_timed` return `Result<RenderOutcome, RenderError>`, where `Err` is a failed frame, a surface lost again after its recreation or a failed recreation; `capture_frame` and `capture_frame_direct` return `()` and arm the next frame only. The 0.27.0 acquire policy is unchanged and now recorded. wgpu's fatal paths (a validation error at the acquire with no error scope, device loss inside a blocking poll) still panic into the crash hook (known issues).
- **Captures and `App::run`** (`D-142`; `tungsten/capture.rs`): `TUNGSTEN_CAPTURE_FRAME=N` counts frames that reach render, presented or skipped, and arms frame N alone; a skipped frame N, a run that ends before it, or a readback, encode or IO failure is the run's capture error, logged once, and the run goes on. A failed render ends the loop at once. `App::run` returns the render failure, else the capture error, so a binary that returns `app.run()` exits non-zero; `captured frame N -> path` is logged only for a written file. Two visual tests check a capture past the last frame and an unwritable path.
- **Burst and pulse semantics** (`D-143`; the break ledger's rows): `Burst { once: false }` fires again on the first tick after each `rearm_burst()` and never drains; `once: true` is unchanged. `Pulse { total_pulses: Some(0) }` emits nothing and drains, and `ParticleConfig::validate` rejects it. The bench's `particles` row calls `rearm_burst` on its old schedule, so its workload and digest stay.
- **Once-per-ID extract warnings**: `extract_sprites_default` warns once per sprite ID, for as long as the app's extract scratch lives, for a sprite ID with no loaded asset (silent before) and for a lit sprite carrying a material (per sprite and frame before; lit still wins, `D-061`), from a cold helper outside the row loop. The shorter loop retires about 8.6% fewer instructions in `gpu-throughput`'s extract.
- **Perf** (M43 step 5): every owned metric of every CPU row reads not `regressed` on both direct pairs and the aligned pair, or on its row's `--repeat 10` rerun (`gpu-throughput` `render_encode` p95), except `ecs` `bounds_wrap` p50, 0.315 → 0.368 ms on plain builds in its rerun, whose code is untouched and whose address moved to 48 mod 64; the aligned pair reads 0.316 → 0.316 ms, and it is accepted as code placement. Both A/A pairs read 0 regressed and 0 improved, digests 8 of 8, and the visual captures are byte-identical to the baseline's.
- **Workflow audit follow-through** (`D-141`): reuse derived roadmap status in session guidance, consolidate authoring validation instructions, refuse known perf background load before building, enable shader-playground hot reload, accept renamed games in the template's config test, and remove the duplicate platformer smoke launch. Existing capture validity and hardware gates remain.
- **AI development workflow, approved proposals 1–3** (`D-140`): repair commit/status/profiling guidance, check owned roadmap fields and active-document links, shorten navigation/current snapshots, scale maintenance planning to scope, and centralize validation with a read-only path/Git check selector; regressions and byte measurements are recorded in [the execution record](docs/plans/archive/ai-development-workflow.md#approved-subset-execution). Proposals 4–9 remain unapproved.

### Fixed

- **CI's owned-field check** (`scripts/check-repo.py`): `just repo-check` compared the roadmap's First open stop and Stop state, which `roadmap.py` derives from tags and `origin/main`, in CI's shallow checkout, which has neither, so the CPU checks job failed since the `D-140` change. Without an unshallowed `origin/main` it now compares only Workspace and Next milestone and notes the skip.

## [0.60.0] - 2026-10-08

Summary: a feature release with no plan, mostly example 01: hold F to freeze iron, then shatter it with fireballs or hard iron impacts into tumbling metal scraps. Heavier bricks crush more marbles, fireball blasts push farther with richer effects, and fatal falls open the animated death screen. The engine gains `KeyCode::KeyF`; no decision or dependency change.

### Added

- **Ice spray in example 01** (`ice.rs`): holding F channels an occluded 28-degree cone out to 448 pixels. Iron freezes after 1.5 game seconds of exposure; partial frost thaws, while a completed coating persists and reduces sliding friction. Crystals, translucent mist, contact splashes, frost overlays, completion pulses and synthesized looping audio follow the caster and aim every drawn frame; release, death or caster removal stops the channel even between fixed steps.
- **Frozen iron shattering** (`brick.rs`): a fireball blast within 72 pixels of a frozen surface or a head-on iron impact at 600 pixels/second breaks a full block into sixteen physical scraps that preserve its total mass. Dedicated lit broken-metal sprites tumble with matching frost; scraps launch outward, ride lifts, respond strongly to black holes and can be refrozen and broken into chips. Freeze completion and fracture have separate particle, ring and sound cues.
- **`KeyCode::KeyF`** (`tungsten-core`, `tungsten`): the key enum, action-map JSON name and winit bridge recognize F. The public API snapshot includes it; exhaustive matches on `KeyCode` need the new variant (recorded in the [W4 break ledger](docs/plans/1.0/w04-api-freeze.md#break-ledger)).

### Changed

- **Heavier iron and stronger crushing**: bricks weigh 200 balls, with a cap of 24 and stronger supported friction. Crushing uses pre-resolution velocity and current physics contacts, selects the most head-on marbles first, breaks up to 64 per step and retains 90% of incoming speed. Larger glass-chip bursts and a shared crunch-sound cooldown mark impacts; black holes can drag full bricks and readily collect scraps.
- **Fireball blast presentation and push** (`fireball.rs`, `extract.rs`): push reaches 288 pixels at 2,500 pixels/second for a unit-mass body at the centre. Larger flame, ember, dust and smoke bursts accompany a hot flash, two expanding shock fronts, stronger camera shake and a brighter, wider light flare.
- **Death screen and fatal falls** (`death.rs`, `systems.rs`, `extract.rs`): falling below the kill plane or outside the world now kills the player, including during hit immunity. Death pixelates and dims the scene under an animated red title and pulsing restart prompt, hides the gameplay HUD and keeps text sharp above the post stack. Enter still rebuilds the run behind a fade, using real time.
- **Platformer asset generation and controls**: the deterministic generators and inventories include the ice, frost, scrap, blast and sound assets, and the compact control hints include F. The [platformer tools guide](examples/01_platformer/tools/README.md) records behavior, test coverage and remaining audio/resized-window review.

## [0.59.0] - 2026-10-08

Summary: a feature release with no plan, mostly example 01: R drops an iron brick at the cursor, losing the last heart opens a death screen with a restart, fireballs push what they blast, and burning piles read as coals under a flickering crest. The one engine change is a `KeyCode::KeyR` variant. No decision or dependency change; the physics hashes and row digests are unchanged.

### Added

- **`KeyCode::KeyR`** (`tungsten-core`, `tungsten`): the key enum gains `KeyR`, with its `"KeyR"` name in the action-map JSON and the winit translation in `input_bridge`. `api/tungsten-core.txt` lists it under `input::KeyCode` and `KeyCode`.
- **Iron brick in example 01** (`brick.rs`): R places a brick at the cursor, up to twelve at once (`BRICK_CAP`). It is four large-ball diameters on a side with the mass of sixty balls, shoves balls aside and barely yields to the player. A brick moving at 360 pixels/second or more into a body costs the player one heart per further 600 pixels/second and smashes one more small ball per further 120, keeping 0.75 of its speed through a layer it smashed. Four new `ex10_iron_brick_big_*` sprites with normal and emissive maps, the `ball_smash` particle config and the `level.tmj` tile set carry it.
- **Death screen and restart in example 01** (`death.rs`): the last heart dims the frame under a title; Enter (the `restart` action) then fades to black, rebuilds the world as a fresh launch does (`setup::restart_world`) and fades back in. It runs on real time, so a paused or scaled game clock cannot hold it, and uses the stock `fade` post pass.
- **Player hit feedback**: every hit goes through `gameplay::damage_player`, which plays `ex10_player_hit_sfx`, flashes the damage material, kicks the camera and starts the immunity blink.
- **Fireball blast push**: a blast pushes every dynamic body within 160 pixels away from it, 1,100 pixels/second for a unit-mass body at the centre, falling linearly and divided by mass, and shakes the camera for a blast near the view. It adds a `blast_dust` ring; the missile lives 2.1 seconds, up from 1.4, and carries a warm point light.

### Changed

- **Burning balls read as coals under a flickering crest**: each burning ball takes an ember tint and darkens to char over its last two seconds; only balls with nothing resting on them (`burning::flame_exposure`) draw a flame tongue and glow, from eight 32-pixel frames chosen by ball id. Up to 64 surface balls share 128 emitters, with lower per-pair rates and caps. The asset generators (`polish_art.py`, `generate.py`, `sfx.py`) and `examples/01_platformer/tools/README.md` describe the new art and sounds.

## [0.58.0] - 2026-10-08

Summary: a small interactive feature with no plan: example 02's bench window moves to the next benchmark on Tab. No engine, decision, dependency, asset or manifest change; captures, smoke runs and the row digests are unchanged.

### Added

- **Tab cycles the benchmarks in example 02**: in a window run (`TUNGSTEN_SMOKE_FRAMES` unset or 0) Tab starts the binary on the next benchmark in `BENCHES` order (`physics`, `ecs`, `churn`, `gpu`, `particles`, `integrated`, then `physics` again) and closes the old window. The preset carries over when the next benchmark has one of that name, else it falls back to `default`; `TUNGSTEN_BENCH_SCALE` carries over and `TUNGSTEN_BENCH_SET` is dropped, since its knobs belong to the benchmark left. The title ends with `- Tab: next benchmark`. Under `TUNGSTEN_SMOKE_FRAMES` no `bench_cycle` system registers, so capture `systems:` lines keep their rows. `physics-sparse` and `gpu-throughput` are knob modes, not cycle entries. The binary still runs one benchmark per launch (`D-078`); `docs/perf/benchmarks.md` (Harness) describes the key, and `next_bench_visits_every_bench_and_wraps` pins the order.

## [0.57.1] - 2026-10-08

Summary: a maintenance release with no plan, for what example 01 still showed at uncapped frame rates after 0.57: the physics debug overlay outlines bodies where their sprites are drawn, and the example's scene animations move in every frame, not only in frames that step (`D-137`, `D-139`). Engine behaviour outside the `F1` overlay is unchanged. No new dependency, asset, manifest or decision.

### Fixed

- **Physics debug overlay follows interpolation** (`D-137`): `F1` outlines a body that carries a `PrevPosition` at `prev + (cur - prev) * alpha` while `Time::interpolate()` is on, the point `physics_sync` draws it at, and every other collider at its `Position`. Since 0.55 it drew the step's `Position`, up to a step ahead of the sprite and moving only at 60 Hz, so at uncapped frame rates the outline lurched against the smoothly following camera and showed as two copies of the player's box.
- **Example 01's scene animations move every frame** (`D-139`'s known issue): the cloud drift, glow and light flicker, the black hole's rings and the burning emitters read `extract::drawn_scene_time`, `SceneTime − (1 − alpha) × step` while interpolation is on, the time the bodies are drawn at. Since 0.55 they read `SceneTime`, which `move_obstacles` advances once a step, so at uncapped frame rates they moved only in frames that stepped (about two frames in five at 150 fps) and stuttered against the scrolling camera. Gameplay (`move_obstacles`, `motion_velocity`) stays on the step's clock. `at_144_hz_the_scene_clock_is_drawn_forward_in_every_frame` pins it.

## [0.57.0] - 2026-10-07

Summary: a fixed-step health pass outside the register (plan archived at `docs/plans/archive/fixed-step-health-pass.md`) for what example 01 showed at uncapped frame rates since 0.55: a frame with no fixed step holds its event queues for the next step, example 01's HUD counts each step's contacts and its slab platforms are one collider each, and the step defaults stay 60 Hz and two steps a frame (`D-139`). The determinism and pinned containment hashes, the row digests and the pixel fixtures are unchanged. No new dependency, asset or manifest change.

### Fixed

- **Fixed-step health pass** (`D-139`; plan archived at `docs/plans/archive/fixed-step-health-pass.md`): above the 60 Hz step most frames run no step, and their flush dropped a step's collision events before the next step's earlier readers ran (0 of 512 at 1/144 and 1/1000 s). A frame with no step now holds its event queues while the game clock advances (`World::hold_events_for_fixed_step`, new), so the next frame's first step reads them through `iter`, `len` and `is_empty`; at most 256 frames, and a pause drops them; the frame view and `iter_current` are unchanged. Example 01's HUD counts each step's own contacts after the contact readers (it read 0, and two steps' events or 0 at 1/30 s), and each slab platform is one collider (155 slabs, 27 colliders), so the player no longer stops at x = 1580.25 on a join; the solver's ghost collision between touching static boxes stays in known issues. Measured on a 3,000-ball pile, 120 and 240 Hz cost the fixed systems 2× and 4× per game second at the same 0.32 ms a step, so the windowed defaults stay 60 Hz and 2. A regime test runs example 01 at 1/30, 1/60, 1/144 and 1/1000 s.

## [0.56.0] - 2026-10-07

Summary: Phase 5's eleventh milestone, M42 (W15c, plan archived at `docs/plans/archive/1.0/phase5-milestone-42-additive-extracts.md`). Additive extracts: the `Extracts` resource holds the frame's sprite, quad and text channels, which games and plugins add to in registration order; the default sprite channel draws the tilemaps at the far plane, then the `Sprite` entities; `App::set_extract_*` stay as the explicit replace; `extract_tilemap_layers` and lit tiles let example 01 draw its tile layers through the engine, and the template's text goes through its plugin (`D-138`). The determinism and pinned containment hashes, the row digests and the pixel fixtures are unchanged. No new dependency, asset or manifest change.

### Added

- **`Extracts`** (`D-138`, M42). `tungsten::extract::Extracts`, also at the crate root: a `World` resource that `App` inserts before any plugin builds, with sprite, quad and text channels. `add_sprites`, `add_quads` and `add_text` append a contribution, drawn after the channel's base in registration order, engine plugins before a game's; `replace_sprites`, `replace_quads` and `replace_text` replace the base and keep the contributions, the last call winning. A contribution keeps the `z_norm` its closure wrote.
- **`extract_tilemap_layers`** (`D-138`): the named render layers of every tilemap, each map's in file order, for a game that draws between its layers.

### Changed

- **The default sprite extract draws tilemaps** (`D-138`, amending `D-042`; the break ledger's row): the sprite channel's default draws `extract_tilemaps` with its tiles at `z_norm` 1.0, the far plane, then `extract_sprites_default`, so under `gpu_depth` every sprite still draws over the tiles. Quads and text have no default.
- **Lit tiles** (`D-138`; the break ledger's row): `extract_tilemaps` keys a layer's batches on atlas page and lighting, so a tile whose sprite has a normal map draws lit, as a sprite does (`D-061`); an unlit tile's batches and bytes are unchanged.
- **`App::set_extract_*` forward to `replace_*`** with the same signatures: `App`'s three extract slots and `install_default_extracts` are gone, and `Harness::new` installs nothing.
- **Example 01's tile layers through the engine**: its extract keeps the explicit replace, since its parallax layers and the engine's particles are `Sprite` entities it draws itself, and calls `extract_tilemap_layers` at its three depths; its own tile extract is gone, with the same per-layer output on the real level.
- **The template and the guide**: `GamePlugin` adds its text through `Extracts` and `register` only adds the plugin; the template's `AGENTS.md` and the getting-started guide's new "Drawing" section give the rule. `DESIGN.md`'s render path, default extract and tilemaps paragraphs follow, and tile layers ordered among sprites by z is a 1.x backlog row.
- **Perf**: no benchmark row draws through the default channel, so only the stage's dispatch moved. Every owned metric of every CPU row reads not `regressed` on both direct pairs and the aligned pair, both A/A pairs read 0 regressed and 0 improved, digests 8 of 8; `gpu` `extract` p50 0.628 → 0.638 ms and `gpu-throughput` 12.076 → 12.104 ms read `unchanged`, and a scratch probe of `gpu-throughput` on the default channel with two contributions reads `extract` p50 12.014 → 12.014 ms. The `gpu` visual and `integrated` captures are byte-identical to 0.55's.

## [0.55.0] - 2026-10-07

Summary: Phase 5's tenth milestone, M41 (W3b, plan archived at `docs/plans/archive/1.0/phase5-milestone-41-fixed-step-interpolation.md`). A bounded fixed-step accumulator in `Time` that runs `fixed_update` zero or more times a frame, with `Time::delta()`, `DeltaTime.dt`, input edges and event queues on the step inside it; render interpolation on by default for bodies spawned through `RigidBodyBundle`, which now carry `PrevPosition`, written by `PhysicsPlugin`'s `physics_sync`; `tungsten.json`'s `time` section; example 01 on the fixed loop (`D-129`, `D-137`). At the pinned 1/60 s every frame runs one step with `alpha` 0, so the determinism and pinned containment hashes, the row digests and the pixel fixtures are unchanged. No new dependency, asset or manifest change. The roadmap's model tiers change beside it (`D-136`).

### Added

- **Fixed step** (`D-129`, `D-137`, M41). `Time::fixed_step()` (1/60 s, `1.0_f32 / 60.0`, the smoke pin bit for bit) and `max_steps_per_frame()` (2), with `set_fixed_step` and `set_max_steps_per_frame` (panicking on a non-finite or non-positive step and a bound of 0), `fixed_steps_this_frame()`, `dropped_this_frame()`, `alpha()`, `interpolate()` and `set_interpolate`, and `enter_fixed_step` and `leave_fixed_steps`. `advance_frame` adds the game dt to a saturating `f32` sum, runs whole steps up to the bound, drops the whole steps past it and keeps the fraction as `alpha`; a paused frame runs none. The app runs `fixed_update` once per step with `Time::delta()` and `DeltaTime.dt` the step inside it and the game dt outside; a world without `Time` runs it once.
- **Step views for input edges and events** (`D-137`, amending `D-040`). `InputState::set_fixed_view` and `end_fixed_step`: inside a step the edge queries, and `ActionMap` with them, answer from a fixed view, so a press reaches exactly one step and a frame with no step keeps it for the next; level queries, the cursor and the deltas stay per frame. `World::set_fixed_event_view` and `end_fixed_step_events`: a later step reads only the events sent since the step before it, and outside the steps a queue reads the whole frame; an event sent outside the steps reaches a `fixed_update` reader only in a later step of its frame or the next frame's first step.
- **Render interpolation** (`D-137`). `PrevPosition(pub Vec2)`, re-exported at `physics` and the crate root; `physics_prev_snapshot` (`PHYSICS_PREV_SNAPSHOT`) heads `fixed_update` and copies `Position` into it; `physics_sync` writes `Transform.position` at `prev + (cur − prev) × alpha` for a body with history while interpolation is on, `Position` otherwise, on the slice forms. A teleport writes both; the physics overlay keeps drawing `Position`.
- **The `time` section** (`D-137`). `TimeConfig { fixed_step_hz, max_steps_per_frame, interpolate }` at `Config.time` (60, 2, true; `#[non_exhaustive]`), validated by `Config::load` and `App::new`, which refuse `time.fixed_step_hz` below 30 and `time.max_steps_per_frame` of 0, and applied to `Time` by `App::new`. No checked-in `tungsten.json` carries it.
- **`FrameTimings::fixed_steps`** (`D-137`): the frame's step count. `system_timings` lists each name once a frame, a later step's runs added to the first step's entries, and a frame with no step lists each `fixed_update` system at 0 ms.
- **`physics_sync_12k`**: a criterion group in `physics_bench` over 12,000 bodies, `sync_position_to_transform`, `physics_sync` at `alpha` 0.5 and `physics_prev_snapshot`.

### Changed

- **`RigidBodyBundle` puts `PrevPosition`** (`D-137`; the break ledger's row): a static body has four components and a dynamic one five, `PrevPosition` at the spawn point; a game spawns a tuple for a body without history.
- **`PhysicsPlugin` steps and interpolates** (`D-137`): `physics_prev_snapshot`, then `physics_step`, in `fixed_update`, and `physics_sync` under `PHYSICS_SYNC` in `post_update` in place of `sync_position_to_transform`, which stays public for worlds driven by hand. The five schedule snapshots gain `physics_prev_snapshot` at the head of `fixed_update`.
- **`FrameTimings` gains a field** (the break ledger's row): a struct literal needs `..Default::default()`.
- **Example 01 on the fixed loop** (`D-137`): its extract draws each body with history at its interpolated point (`drawn_position`, `lerp_drawn`), its anchored emitters follow the parent's `Transform` in `anchor_emitters` after the sync, `pending_effect` is set only on an accepted jump, a grounded jump takes the buffered press, the ball budget counts the balls the frame's earlier steps queued, and its fixed systems scale by the step. Its bodies and attached visuals draw one step behind at the pin, and its schedule snapshot gains `anchor_emitters`.
- **The guide and the template teach the step**: the getting-started guide the stage rule, the step dt, the edge and event views, interpolation and a custom extract's lerp, the teleport rule and the `time` section, and the template's `AGENTS.md` the stage rule, the step dt, the views and the teleport rule. `DESIGN.md` has an M41 section, and the deep-pile lever, `contact_hertz` 60 on the constant step, is a 1.x backlog row.
- **Roadmap tiers** (`D-136`, amending `D-118`): `scripts/roadmap.py` recommends Fable 5.1 only for level C releases, gates and spikes; level A and B releases take Opus 5.5 at max.
- **Perf**: no capture runs a step's new work beyond the clock arithmetic and the view calls, since `02_bench` keeps its hand-wired step in `update`. Every owned metric of every CPU row reads not `regressed` on both direct pairs, digests 8 of 8, every `systems:` name and `workload_version` unchanged; `particles` `particle_count_refresh` p50 and p95 read `regressed` in the tree's own A/A pair, one low first suite, and were accepted as A/A drift (M41 Q14). `physics_sync` reads 4.66 µs against the copy's 3.35 µs at 12,000 bodies in criterion, an accepted cost (M41 Q13).

## [0.54.0] - 2026-10-06

Summary: Phase 5's ninth milestone, M40 (W15b, plan archived at `docs/plans/archive/1.0/phase5-milestone-40-tuple-queries-bundles.md`). Tuple queries with `With`/`Without` filters in `tungsten-core`, which take over `World::query` and `query_mut` from the thirteen arity-named functions, now deprecated; bundles, `spawn_with`, `insert_bundle` and `RigidBodyBundle`, which spawn an entity into its archetype in one move; a panicking resource accessor; every engine, example and template call site on the new forms (`D-130`, `D-135`). No new dependency, asset or manifest change; the determinism and pinned containment hashes, the row digests and the pixel fixtures are unchanged; the `ecs` row's `bounds_wrap` carries `D-130`'s budgeted cost on the block-aligned pair.

### Added

- **Tuple queries** (`D-130`, `D-135`, M40). `tungsten_core::ecs::query`: a query names its data as a type, `&A`, `&mut A`, `Option<&A>`, `Option<&mut A>` or `Entity`, alone or in a tuple of up to eight, with a filter `With<T>`, `Without<T>`, `()` or a tuple of up to four as a second type parameter, checked once per archetype. `World::query`, `query_filtered`, `query_mut` and `query_mut_filtered`, and `query_slices`, `query_slices_filtered`, `query_mut_slices` and `query_mut_slices_filtered`, which yield `(rows, slices)` per archetype for a loop written by hand, with `OptionalColumn` for an optional column. Rows come in archetype order then row order; every mutable column is borrowed through one `slice::get_disjoint_mut` call per archetype, no `unsafe`; a mutable query naming one component twice panics with the query's type name. `With`, `Without` and `OptionalColumn` are re-exported at both crate roots.
- **Bundles** (`D-130`, `D-135`). `tungsten_core::ecs::bundle::Bundle`, with one method, `put`, implemented for tuples of one to sixteen components, for `Chain` (two bundles joined with `Bundle::with`) and for game types. `World::spawn_with((A, B, C))` and `insert_bundle` apply the components as one archetype move through the command-buffer flush's `insert_run`, with a run of inserts' result (a type named twice keeps the later value, a type the entity has is overwritten) and the World untouched until the move, so a panic in a game's `put` leaves it consistent; `CommandBuffer::spawn_with`, `insert_bundle` and `insert_bundle_pending` record the same run. A tuple element is a component, never a bundle. `tungsten_core::physics::RigidBodyBundle` (`dynamic`, `r#static`, `with_velocity`, `with_body`) carries `Position`, `Velocity` when there is one, `Collider` and `RigidBody`.
- **`World::resource::<T>()` and `resource_mut`** (`D-135`): the resource, or a panic naming the type; `get_resource` and `get_resource_mut` stay as the `Option` forms.
- **`tuple_query_bench`**: a criterion bench of thirteen shape pairs, the tuple forms against the arity functions, built under `CARGO_TARGET_DIR=target/criterion-native`.

### Changed

- **`World::query::<T>()` and `query_mut::<T>()` take query data** (`D-130`, `D-135`; the break ledger's two rows): a component type there no longer compiles, and callers write `query::<&T>()` or `query::<(Entity, &T)>()`. Every engine, example and template call site reads the tuple forms, body-preserving; the `ecs` and `churn` benchmark systems take the access each needs, with every digest unchanged.
- **The eleven other arity-named query functions are deprecated** (`D-135`): `query_entities`, `query2`, `query2_entities`, `query3`, `query3_entities`, `query2_opt2`, `query3_opt2`, `query2_opt2_mut`, `query2_mut`, `query3_mut` and `query3_mut_without` are `#[deprecated(since = "0.54.0")]` shims whose notes give their tuple form; W4b removes them (the break ledger's row).
- **Example 01 and the template spawn through bundles**: the player in one `spawn_with` of `RigidBodyBundle::dynamic(..).with_body(..).with((..))` in place of thirteen inserts, the platform colliders through `RigidBodyBundle::r#static`, the seeded balls through `dynamic(..).with_velocity(..).with_body(..).with(..)`; every body keeps its components, so the solve order is unchanged (a 165-body order probe read the same hash before and after). The template's `spawn_player` is one `spawn_with`, its `player_movement` one `query_mut_filtered::<&mut Transform, With<Player>>()` over `resource::<Time>()`, and its `AGENTS.md` and the getting-started guide show a tuple query, a bundle spawn and the accessor.
- **The default sprite extract reads the slice form** (`D-135`): `query_slices` over its six-item shape, each archetype's rows zipped through `OptionalColumn` with `for_each`, since the tuple row iterator in that shape spills its state to the stack (+163% a row in criterion, +12% on `gpu` `stage.extract` p50 in the first capture); on the slice form both `extract` rows read `unchanged`.
- **Perf**: `ecs` `bounds_wrap` p50 reads `unchanged` on the direct pairs and +0.046 ms `regressed` on the block-aligned pair, LLVM's layout of the lone mutable column's loop, `D-130`'s budgeted cost recorded in `D-135`; `churn` `churn_scan` p50 +0.028 ms on the direct pairs is placement (`unchanged` aligned, the function's address moving 0 → 16 modulo 64). `ecs` `update` and every other owned row read not `regressed`, digests 8 of 8.

## [0.53.0] - 2026-10-06

Summary: Phase 5's eighth milestone, M39 (W3a, plan archived at `docs/plans/archive/1.0/phase5-milestone-39-game-clock-timers.md`). A `Time` resource in `tungsten-core` with a real clock and a game clock, time scale, pause, elapsed time on both clocks and a frame index, and a plain `Timer`; every engine, example and template reader of the frame's dt reads `Time`, transitions run on the real clock, and `DeltaTime` is deprecated for W4b to remove (`D-129`, `D-134`). No new dependency, asset or manifest change; the determinism and pinned containment hashes, the row digests and the pixel fixtures are unchanged.

### Added

- **Game clock and timers** (`D-129`, `D-134`, M39). `tungsten_core::time::Time`, re-exported at the crate root with `Timer` and `TimerMode`: `advance_frame(real_dt)`, `delta()` (the game dt a system reads), `game_delta()`, `real_delta()`, `elapsed()` and `real_elapsed()` (summed in `f64`), `frame()` (frames started), `scale` and `set_scale`, and `pause`, `resume`, `set_paused` and `is_paused`, the setters taking effect from the next frame. A negative or non-finite dt or scale counts as zero, and the game dt saturates at `f32::MAX`. `Timer::new(duration, mode)`, `once` and `repeating`: `tick(dt)` returns how many times the timer finished, saturating at `u32::MAX` with `elapsed()` kept within the duration, beside `finished`, `just_finished`, `times_finished_this_tick`, `elapsed`, `remaining`, `fraction`, `duration`, `mode`, `reset` and `set_duration`, which clamps `elapsed()` to the new duration. A negative, non-finite or zero repeating duration panics.

### Changed

- **The frame advances `Time`** (`D-134`): `App::new` inserts it, and `stage_time`, the frame's first step in place of `stage_delta_time`, advances both clocks by the pinned dt as given (`D-110`) or the wall frame's capped dt (`D-088`), zero for a wall frame with no previous frame time, so a smoke run's frames see the dts they saw before; it then writes the game dt into `DeltaTime`.
- **Engine systems read `Time` alone** (`D-134`): `physics_step`, `tween_tick`, `particle_emit`, `particle_tick`, `shake_tick`, `squash_stretch_tick` and `camera_update` read `Time::delta()`, so a pause freezes them and a scale slows or speeds them, and the state dispatcher advances transitions by `Time::real_delta()`, so a fade finishes over a paused game (`D-093` as `D-129` amends it). Nothing falls back to `DeltaTime`: a world built by hand inserts `Time` and calls `advance_frame` before its direct system calls, as the engine's, the examples' and the template's tests and benches now do. Under a pause the camera's shake shows one new offset on the first paused frame, a camera at smoothing 1 still snaps to a moving target, and pending burst and pulse emissions still fire (W8a's emission semantics).
- **`DeltaTime` is deprecated** (`D-134`): `#[deprecated(since = "0.53.0")]`, and the app writes the game dt into it each frame until W4b removes it (the break ledger's row).
- **Examples, template and docs on `Time`**: examples 01–04 and the template's `player_movement` read `Time::delta()`; the template gains `clock_half_scale_moves_the_player_half_as_far` and an `AGENTS.md` rule on which clock a system reads; the getting-started guide gains "Time and timers", `DESIGN.md` the clock stage and "Game Clock and Timers — M39", and `docs/LLM_INDEX.md` a route to `time.rs`. The API snapshot gains `Time`, `Timer` and `TimerMode` and loses nothing (`D-107`). In the milestone's sitting (`perf-runs/20261006-m39-clock/`, machine-local) every compare matched the digests 8 of 8 and the second direct pair read 0 `regressed`; the first read `ecs` `buffs` and `stats_decay` p50 `regressed` against a tree suite that caught the `ecs` per-run mode in five runs of five, which the plan's Q7 accepts.

## [0.52.0] - 2026-10-06

Summary: Phase 5's seventh milestone, M38 (W15a, plan archived at `docs/plans/archive/1.0/phase5-milestone-38-schedule-stages-plugins.md`). A `Schedule` of five closed stages with named systems, stage-local `before`/`after` constraints and plugins in `tungsten-core`, which `App` drives and the headless harness steps; the engine registers as `DefaultPlugins`, and the template and examples 01, 03 and 04 name no engine system (`D-128`, `D-133`). No new dependency, asset or manifest change; the determinism hash, the row digests and `gpu-visual.png` are unchanged.

### Added

- **Schedule, stages and plugins** (`D-128`, `D-133`, M38). `tungsten_core::schedule` holds `Schedule` over `Stage::{Startup, PreUpdate, FixedUpdate, Update, PostUpdate}`, `system(name, f)` with `before`/`after` constraints on names in the system's own stage (required, or `_if_present`), `ScheduleError` (duplicate, unknown, cycle with its path) and `Plugin` with `PluginSet::{with, without}`; `resolve` sorts each stage once and keeps registration order for ties, and `resolved_text` is the snapshot the tests pin. `tungsten::plugins` holds `DefaultPlugins` (`DebugPlugin`, `DisplayPlugin`, `StatePlugin`, `PhysicsPlugin`, `ParticlesPlugin`, `TweensPlugin`, `GameFeelPlugin`, `CameraPlugin`) and fifteen public system-name constants. `App::new` is `App::with_plugins(config, DefaultPlugins::set())`, and `add_plugin`, `add_plugins`, `add_system_to`, `schedule` and `resolve_schedule` join it; `add_system` registers into `Update`; the engine's resources stay `App`'s, so leaving a plugin out never fails startup. `PhysicsPlugin` lives in core (`physics/plugin.rs`) with `PHYSICS_STEP` and `PHYSICS_SYNC`; `World` gains `register_event`, `has_event`, `registered_event_count` and `flush_events`, and `InspectRegistry` (a `World` resource, read first by the inspector overlay) with `InspectFn`. `Harness::new` builds the same schedule and times every engine system under its public name. `WindowSize` moves to `tungsten_core::display` and stays re-exported at `tungsten_core::WindowSize`, `tungsten::WindowSize` and `tungsten::app::WindowSize`, so no caller changes.

### Changed

- **The frame runs the five stages** (`D-128`): `startup` once on the first frame (the clock is reset after it, so a slow startup system does not inflate the next frame's dt), `pre_update`, `fixed_update` (once a frame until W3b), `update`, the exit check, `post_update`, then the engine's own steps. The seven engine systems, particles and tweens are no longer a flat list ahead of the game's systems plus two untimed steps; each is a named, timed system in its plugin's stage.
- **Template and examples on stages** (`D-133`): the template is one `GamePlugin` (`startup: setup`, `update: player_movement`); examples 03 and 04 register through `fn configure(app: &mut App)`; example 01's `RUNTIME_SYSTEM_ORDER` is a table of stage slots that `install_runtime` registers, with its input, spawners, forces and the three riders in `fixed_update` before `PHYSICS_STEP`, the five contact systems after it, six in `update` and four in one `post_update` group ahead of the engine's chain. Each has a schedule snapshot test, and example 01 gains `a_press_moves_the_player_on_the_next_step`. `02_bench` builds from an explicit set without physics, game feel and the camera and wires those systems by hand, so its digests are the old wiring's.
- **The `particles` row owns its three named systems** (`D-133`): `system.particle_count_refresh`, `system.particle_emit`, `system.particle_tick` (the bottleneck) and `system.animate_sprites`, each at p50 and p95, in place of `stage.unattributed`, which now holds the event flush alone; compare reports the change as a schema change, so the row's baseline restarts at 0.52, and `workload_version` stays 1. In the milestone's sitting (`perf-runs/20261006-m38-schedule/`, machine-local) every tracked CPU row read 0 `regressed` on both direct pairs with digests 8 of 8, and `stage.unattributed` p50 fell 2.19 → 0.00 ms into the three new systems (`particle_tick` 1.46, `particle_count_refresh` 0.60, `particle_emit` 0.10 ms p50) with `total` unchanged. The benchmarks guide's T1 proposal is closed, since the stage is timed under its names.
- **`InspectorState`'s row API is deprecated** (`D-133`): `new_with_defaults`, `register` and `registered_len` are `#[deprecated(since = "0.52.0")]` shims that keep their behaviour until W4b removes them (the break ledger's row); `App::new` fills the registry from `tungsten::inspector::default_inspect_registry`.
- **Docs and rustdoc**: `DESIGN.md` gains the frame-loop block and "Schedule, Stages and Plugins — M38"; the getting-started guide and the template's `AGENTS.md` gain the stage rules, including the `fixed_update` opt-in rule; `docs/LLM_INDEX.md`, the profiling workflow, the benchmarks guide, known issues and w15 follow. `display.rs`'s older public items and `Inspectable::inspect_rows` gain the rustdoc `missing_docs` wants at the freeze. The API snapshots gain `schedule`, `InspectRegistry`, `PhysicsPlugin`, `plugins` and the new `App` methods; nothing leaves (`D-107`).

## [0.51.0] - 2026-10-06

Summary: the glyph gate and the frame-loop gate (`D-126`–`D-132`, recorded in `docs/plans/1.0/implementation-plan.md` §11), run in one owner session on 2026-10-06 and signed, every item on its default, outside the register and with no plan file; W15, W2 and W3 graduated into their workstream files the same day. Plans and decisions only: no engine code, dependency, asset or manifest change.

### Changed

- **Glyph gate and frame-loop gate** (`docs/plans/1.0/`, `D-126`–`D-132`): both 1.0 gates ran on 2026-10-06 in one owner session and are signed, every item on its default. The glyph path is T1b, several glyphon renderers on one atlas with a deferred trim, with the owned path (T2) and W2 R3 in 1.x and the damage numbers popping per label (`D-126`); the DPI model is logical layout drawn at physical size with hinting off, and `display.scale_mode` leaves before the freeze (`D-127`). The frame-loop decision set: a `Schedule` of five closed stages with named systems and plugins in core (`D-128`, amends `D-018`, `D-040`); a `Time` resource with a fixed step bounded at two steps a frame, interpolation on by default and the clock table (`D-129`, amends `D-088`, `D-093`, `D-094`); tuple queries on `query`/`query_mut` with bundles (`D-130`); R1 dropped after its spike, no worker mechanism and no `Send`/`Sync` bounds in 1.0 (`D-131`, amends `D-102`); the W6 and W13 tiers confirmed from the acceptance game, bodies on roots, the tilemap builder in W16b and world labels as W1 WL (`D-132`). Phase 6's rows and cards, the backlog, the break ledger and the roadmap catalog follow. Plans and decisions only.
- **W15 graduated** (`docs/plans/1.0/w15-authoring-api.md`): criteria §8.6 moved into the workstream file on 2026-10-06 with the frame-loop gate's decisions and implementation plan amendments 7, 8, 16 and 18 folded in, and its three candidates (W15a stages and plugins, W15b tuple queries and bundles, W15c additive extracts) written as steps with a done-when each; criteria keeps a placement paragraph, and the roadmap's W15 stops read the file.
- **W2 graduated** (`docs/plans/1.0/w02-multi-core-rendering.md`): criteria §5 moved into the workstream file on 2026-10-06, its subsections as headings there, with R0's decisions, the glyph and frame-loop gates' multi-core answers and implementation plan amendment 7 folded in; its two 1.0 candidates written as steps with a done-when each, R0 (landed in 0.45) and R2, the late-acquire split, which W1 M0b's plan carries; criteria keeps a placement paragraph, the plan files that cited its subsections link the new headings, and the roadmap's W2 stops read the file.
- **W3 graduated** (`docs/plans/1.0/w03-frame-loop.md`): criteria §6 moved into the workstream file on 2026-10-06 with the frame-loop gate's decisions (`D-128`, `D-129`, `D-131`) and implementation plan amendments 7, 16 and 18 folded in, and its two candidates (W3a `Time` and `Timer`, W3b the fixed step and interpolation) written as steps with a done-when each; criteria keeps a placement paragraph, the implementation plan's Track C row and W3b card drop the seam change, the break ledger cites the file, and the roadmap's W3 stops read the file.

## [0.50.0] - 2026-10-05

Summary: Phase 5's sixth milestone, M37 (W1 M1, plan archived at `docs/plans/archive/1.0/phase5-milestone-37-core-ui-model.md`). The core UI model: one `UiTree` resource in `tungsten-core` with generational widget IDs, roots on layers, a closed set of widget kinds, roles and labels in node data, a theme-token style model with text-only inheritance, a layout pass solved by Taffy behind Tungsten-owned style types, hit testing and keyboard focus, all tested headless through a fixed-advance text double and the `UiHarness` on the headless harness (`D-124`, `D-125`). Nothing draws yet. One new dependency: `taffy` 0.14 (`D-015` rule 3).

### Added

- **The core UI model** (`D-124`, `D-125`, M37). `tungsten_core::ui::UiTree` is a `World` resource: `add_root` on a `UiLayer` (`Game`, `GamePopup`, `Debug`, `DebugPopup`), `panel`, `label` and `button` (a `Button` holding one `Label`) behind generational `WidgetId`s, with `Role`, an accessible name, `Visibility` (`Hidden` keeps its box, `Collapsed` leaves layout) and the `interactive`, `focusable`, `focus_scope` and `hit_testable` flags in node data; each setter marks only what it changes layout- or paint-dirty, and `set_text` compares first. `LayoutStyle` (`Sizing`, `Edges`, `Direction`, `Align`, `Justify`, `Anchor`, `Placement`) is the only layout surface; `taffy` 0.14 solves it, one tree per dirty root inside a viewport-sized parent, rounding off, after the M37 spike passed every case and a second solve measured nothing (`perf-runs/20261005-taffy-layout-spike/`). `Theme` (tokens, per-kind defaults with `focused`, `disabled`, `hovered` and `pressed` variants) and per-node `StyleOverrides` resolve inside `layout()`; text properties inherit down the tree, nothing else does, and a resolved text change relayouts its root. `layout(viewport, &mut dyn TextNodeStore)` drives labels through the new `tungsten_core::text::TextNodeStore` seam (`font_epoch`, `create_node`, `remove_node`, `set_text`, `commit_layout`, `committed`), which `TextEngine` and `TextNodes` implement by forwarding; `rect`, `dump_layout`, `hit_test` (layers high to low, latest sibling first, disabled widgets block), `focus`, `focus_next` and `focus_prev` (tree order inside the nearest focus scope, wrapping; focus clears when its widget or an ancestor leaves the traversal, and removing a scope restores the focus it took over). `tungsten_core::ui::FixedAdvanceMeasure` is a `TextNodeStore` with no fonts for headless tests, and `tungsten::testing::UiHarness` wraps `Harness`, inserts a `UiTree` when the world has none and lays it out at the `WindowSize` viewport after each frame. 62 `ui::` tests and 6 harness tests; `DESIGN.md` gains "Core UI Model — M37".

### Changed

- **`DECISIONS.md`:** `D-110` and `D-117` are amended by `D-125` (the `UiHarness` beside `Harness`; the `TextNodeStore` seam beside `TextMeasure`). The API snapshots gain the `ui` module, the seam, render's two trait impls and the harness; nothing is removed (`D-107`). `licenses/clarifications.json` gains Taffy's upstream MIT text (`licenses/taffy/LICENSE`), since the package ships no licence file (`D-122`).

## [0.49.0] - 2026-10-05

Summary: Phase 5's fifth milestone, M36 (W9a with W12a, plan archived at `docs/plans/archive/1.0/phase5-milestone-36-licence-notices-template.md`). Every release archive carries the third-party license notices of what its binaries link: each statically linked crate's license texts, the Rust standard library's notices and the works the engine compiles in (`D-122`). A game lives in its own folder: the engine owns its font, the action map reloads from its own path, and `templates/basic` is the supported game layout, built, tested and smoke-run in the workspace and from a copy outside it, with the getting-started guide's first draft (`D-123`). No new dependency.

### Added

- **Third-party license notices, the engine font and the game template** (`D-122`, `D-123`, M36). Each build job runs `release.py licenses <target>`, which records the crates `cargo tree -e normal` reaches from the examples and the launcher, with their license, notice and font files, and the toolchain's standard-library notices; `package` and `release.py notices` write `THIRD-PARTY-NOTICES.txt` (the embedded works, an index of crates with the license each is used under, each text once) and `THIRD-PARTY-NOTICES-rust-std.html` into every archive and fail on a crate with no license text. `licenses/clarifications.json` supplies four crates' upstream texts, `sctk-adwaita`'s bundled Cantarell font (OFL 1.1, Linux) and reviewed font files, and `just notices` joins the release checks. `tungsten::ENGINE_FONT_ID` (`engine_mono`), JetBrains Mono Regular compiled into `tungsten` with its OFL text, registers before the manifests and is the default font of the HUD, the systems overlay and the inspector; a face loaded under a registered ID now replaces that ID's faces, and byte-identical faces no longer warn. The action map reloads only from its own canonical path. `templates/basic` (title, gameplay and pause states, a player, harness tests, `AGENTS.md`) joins the workspace, layer 1, `just repo-check` and `just smoke`; `just template-check` builds, tests and smoke-runs a copy outside the repository, and `docs/getting-started.md` is the guide's first draft.

## [0.48.0] - 2026-10-05

Summary: Phase 5's fourth milestone, M35 (W11a with W7a, plan archived at `docs/plans/archive/1.0/phase5-milestone-35-logs-crash-reports.md`). A game names itself in `tungsten.json`'s `game.id` and gets a per-user folder; `App::new` installs one engine logger, which applies `logging.level` and writes a log file per run, and a panic hook that writes a crash file (`D-119`). Release builds keep their line tables in a separate debug archive per platform, and `scripts/crash-report.py` symbolizes a crash file against it (`D-120`). Windows release builds open no console, and CI gains a CPU-only Windows test job (`D-121`). No new crate: `env_logger` moves from the examples into `tungsten`. The `physics` row digest, `gpu-visual.png`, the post and transition regressions and a capture's logging are unchanged.

### Added

- **User folder, engine logger, crash reports, release symbols, a Windows test job** (`D-119`–`D-121`, M35). `Config.game` (`GameConfig`: `id`, `version`, `validate`, `#[non_exhaustive]`) names the user folder: XDG folders on Linux, `%APPDATA%` and `%LOCALAPPDATA%` on Windows, `~/Library` on macOS, `TUNGSTEN_USER_DIR` to override, none in smoke mode or without an id; an invalid `game.id` or `logging.level` is fatal, from the file or set in code. `App::new` installs `env_logger` unless the game set a logger (`RUST_LOG`, else `logging.level`; stderr in debug builds and while `RUST_LOG` is set; `<logs>/<stem>-<UTC stamp>-<pid>.log`, ten kept), logs `Config::take_load_warnings()` and the errors it and `App::run` return, and installs a once-per-process panic hook that writes `<stem>-<stamp>-<pid>-crash.txt` (versions, target, the GNU build-id or PDB identity, an anchor address, the backtrace with addresses and, on Linux, the mappings) and then calls the previous hook; `TUNGSTEN_TEST_PANIC` panics in the first frame. The examples drop `env_logger::init()` and, like the launcher, open no console in Windows release builds; the root `tungsten.json` names `tungsten-examples`. `release.yml` keeps line tables (`-Wl,--build-id` on Linux), `release.py package` splits Linux binaries with `objcopy` (equal build-ids and `.debug_line` checked; `.debug_gdb_scripts` dropped) and matches each Windows PDB to its CodeView record, into `tungsten-debug-<tag>-<target>` archives that extract over the player archives (`sha256sum -c --ignore-missing` for player-only downloads); `scripts/crash-report.py` checks a crash file's build identity, then symbolizes it, and the release run probes `tools/crash-probe` on both runners; CI's `windows-tests` job runs `cargo test --workspace --locked` on `windows-2025`; its first run failed only in `tungsten-render`'s shader-coverage test, whose messages printed Windows paths with `\`, and that checker now shows `/`-separated paths everywhere. Both reports are informational (`D-070`). `Config` can no longer be built by literal outside core (break ledger).

## [0.47.0] - 2026-10-04

Summary: the 1.0 roadmap page's stages and session recommendations (`D-118`), outside the 1.0 register and with no plan file: the roadmap catalog gives each stop its stages from `tungsten-next`'s Flow table and each session stage a mode, model and effort, and the page draws them. No engine code, dependency, asset or manifest change.

### Changed

- **Roadmap page: every stop's stages, a session recommendation per stage, Dracula on black** (`D-118`): `scripts/roadmap.py catalog` reads each stop's stages from `prompts.md`'s Flow table by kind and level and gives each session stage a mode, model and effort from the stop's complexity and effort (Fable 5.1 xhigh for architectural stops, Opus 5.5 max at complexity 2–3, plan mode for gates), as catalog schema 2 (a 55.4 KB payload, from 30.3 KB), and `just repo-check` fails when a stop matches no Flow row; the page draws each stop's stages with the current one marked, on OLED black with Dracula accents that each mean one thing; the Next panel adds the headline, the step's recommendation, plan progress, the stop's open questions, "After that" and the tree at sync time (`meta/now` drops `flow`, gains `next.rec`, `recovery[].rec` and `tree`); `/tungsten-next`'s new-session label shows the recommendation; expanded stop bodies no longer print "[object HTMLSpanElement]" for sources and questions. Process and tooling only.

## [0.46.0] - 2026-10-04

Summary: Phase 5's third milestone, M34 (W1 M0a, plan archived at `docs/plans/archive/1.0/phase5-milestone-34-text-engine-split.md`). Text splits into a device-free engine and a GPU half, with neutral text types in core and retained nodes that layout measures (`D-117`); font families and a fallback chain join the manifest (`D-115`); text draws with packaged fonts only unless a game sets `render.system_fonts` (`D-116`). One new direct dependency, `unicode-script` 0.5.8, which cosmic-text already locked. `gpu-visual.png` moves on purpose, since the old fixture showed a system font; the row digests, the post and transition regressions and the physics hashes are unchanged.

### Changed

- **Text engine split, font families, packaged-only fonts** (`D-115`–`D-117`, M34). `tungsten_render::text` splits into `TextEngine` (device-free: fonts, families, the fallback chain, `FontEpoch`, the section cache, retained nodes) and `TextPipeline` (the GPU half, its methods unchanged, plus `with_font_source`); `tungsten_core::text` adds `TextStyle`, `TextLayout`, `StyledText`, `TextMetrics`, `TextNodeId`, `FontEpoch` and the `TextMeasure` trait. Nodes measure min-content, max-content and definite widths on one shaped buffer and commit a final box, and `Renderer::text_nodes` lends them to layout. `TextSection` gains `layout` (alignment, wrap, ellipsis, hinting, letter spacing in em, OpenType features) and `Default`, so literals need `..Default::default()`. The manifest gains `font_families` and `font_fallback` (`ManifestError` gains two variants); the shared manifest groups `sans` with `sans_bold`, and `mono`. The font database holds only packaged faces, loaded in sorted ID order with the chain as fallback, and `render.system_fonts` (`RenderConfig::system_fonts`) adds the system's after them, so startup no longer scans system fonts. `gpu-visual.png` is regenerated: the old fixture showed JetBrains Mono 2.304 installed on the reference machine instead of the packaged 2.211 (2155 HUD pixels). `gpu` and `integrated` read 0 regressed against both A/A captures.

## [0.45.0] - 2026-10-04

Summary: Phase 5's second milestone, M33 (W2 R0, plan archived at `docs/plans/archive/1.0/phase5-milestone-33-interned-asset-ids.md`). Sprites name their asset by an interned `SpriteAssetId` (`D-113`, a public API break and W4's first ledger row), and the default extract culls stock-pipeline sprites outside the view (`D-114`). No dependency, asset or manifest change; the row digests, the pinned extract output, the pixel tests and the physics hashes are unchanged.

### Changed

- **Interned sprite IDs and extract culling** (`D-113`, `D-114`, M33). `Sprite.asset_id` is a `SpriteAssetId`, `Copy`, that `AssetRegistry::intern_sprite` mints: one ID per name, registered or not, append-only, sorted at manifest load. Animation frames hold IDs (`AnimationData::load` takes the registry, and `AnimationData` and `AnimationFrame` drop `Deserialize`). `current_sprite` and `advance` return IDs, `spawn_particle_via` takes one, and `sprite_ids()` and `sprite_id_for_path` become `sprite_names()` and `sprite_name_for_path`. Files keep names. The default extract indexes the registry by ID, and it now skips a stock-pipeline sprite wholly outside the view render projects with (the surface size the app passes, else `WindowSize`). A culled sprite keeps its sort key, so batch order and `z_norm` do not change, and material sprites are never culled. `particles` `total` p50 6.50 → 4.44 ms, `gpu-throughput` `extract` p50 13.25 → 12.16 ms, `integrated` `total` p50 8.59 → 7.93 ms. Accepted: `particles` `unattributed` p50 +0.12 ms (15 runs a side) and `gpu` `extract` p50 +0.06 ms from culling.

## [0.44.0] - 2026-10-04

Summary: a test-suite overhead pass (plan archived at `docs/plans/archive/test-suite-overhead.md`): example 01's route test replays known launches, redundant unit tests go, dev and test builds keep debuginfo out of the test binaries (`D-111`) and CI builds the benchmarks in the dev profile (`D-112`), taking `cargo test --workspace` from 10.9 s to 1.9 s. No runtime code, dependency, asset or manifest change.

### Changed

- **Test-suite overhead** (`D-111`, `D-112`; plan archived at `docs/plans/archive/test-suite-overhead.md`): example 01's route test replays a table of the 45 known launches and searches only for a stale or missing row (9.7 s → 0.5 s); 14 redundant unit tests go, five of them as compile-time checks (one already existed), and two lighting tests now also check the lit shader's light array and the manifest's shader keys (941 → 927 tests); dev and test builds keep debuginfo in unpacked `.dwo` files instead of linking it into every test binary, taking a core-edit test build from 18.1 s to 4.8 s and a cold target directory from 10.6 GB to 5.2 GB (medians); CI builds the benchmarks in the dev profile instead of the thin-LTO bench profile; `just level-check` runs the platformer generator's `--check` and unittests locally. Together, by median: `cargo test --workspace` 10.9 s → 1.9 s and a core-edit `just check` 19.8 s → 8.2 s. No runtime behavior, asset or hash changes; gating the GPU pixel tests behind a feature saved under 1 s per core edit and was not adopted.

## [0.43.0] - 2026-10-04

Summary: Phase 5's first milestone, M32 (W14a, plan archived at `docs/plans/archive/1.0/phase5-milestone-32-headless-harness.md`): a headless test harness that runs the window loop's own frame body (`D-110`), with example 01's frame tests moved onto it. No dependency, asset or manifest change; the row digests, pixel tests and physics hashes are unchanged.

### Added

- **Headless test harness** (`D-110`, M32): `App::run_frame` is the frame body that the window loop runs and that `tungsten::testing::Harness` steps with no window, renderer or audio device. The harness sits behind the umbrella's off-by-default `testing` feature and steps at a pinned dt, written as given (amends `D-088`). Tests inject actions and the cursor between steps, then read the world, the frame's events, its extract (`FrameDraw`) and the audio commands it would have played. Example 01's frame tests run on it, its 2,366-line test file is split into topic modules, and the API snapshot lists the feature (amends `D-107`). Row digests, the pixel tests and the physics release tests are unchanged, and the suite reads no regression against the `w14a-pre` baseline.

### Changed

- **Critique rounds record their run** (`tungsten-milestone` skeleton §9): a round's header line also takes the model, effort, wall time and tokens from the user-level `critique` skill's footer line.

## [0.42.0] - 2026-10-04

Summary: 1.0 Step 0, the planning tooling every milestone plan needs (`D-106`, `D-107`; `docs/plans/1.0/workflow.md` §8), the owner's sign-off of the definition gate with W4, W9, W11, W12 and W14 graduated and the gate's amendments folded into the 1.0 plans, sessions that leave work uncommitted until the release commit (`D-105`), a road with fewer owner prompts: each milestone releases from its own run session, and small neighbours may share a release (`D-108`), and a roadmap page fed from a checked catalog of the road to 1.0 (`D-109`; plan `docs/plans/roadmap-artifact-rework.md`, which closes after the post-merge sync). No engine code, dependency, asset or manifest change.

### Added

- **`tungsten-next` skill** (`.claude/skills/tungsten-next/`, linked from `.agents/skills/`): reads where the road to 1.0 stands from the repo (git and release state, other agent sessions in the tree, uncommitted edit groups, what the release commit would take, the 1.0 README's "Now" lines, the open register rows and Step 0's items), flags records that lag the tree, gives the owner the next session prompt and whether it runs in a new or the same session, and syncs the roadmap artifact. It writes nothing in the repo; `docs/agent-setup.md` lists it with `tungsten-milestone`, and `.gitignore` tracks both.

### Changed

- **Sessions don't commit before the release commit** (`D-105`, superseding `D-097`'s and `D-098`'s commit clauses and amending `D-104`): plan, execution, gate, graduation and Step 0 work stays uncommitted on the milestone branch, and the release block's `git add -A` and one-line commit make the release's only commit; a session ends with the list of files it changed, and pushes, tags and merges stay with the owner. `docs/plans/README.md`, `docs/plans/1.0/workflow.md` and the implementation plan follow. Process and docs only.
- **1.0 definition gate signed, workstreams graduated** (`docs/plans/1.0/`): the owner signed the gate record on 2026-10-03. W4, W9, W11, W12 and W14 graduated into their workstream files with amendments 4, 5, 6, 9, 11, 14, 16, 17 and 19 folded in; the remaining amendments (1–3, 7, 8, 10, 13, 15–18) and the gate's answers went into `criteria.md`, w01 and the skeletons of W2, W3, W5–W8, W10, W13 and W15. Criteria §9 now links the implementation plan as the only order, and the release checklist and the 1.x backlog cite the graduated files. Plans only.
- **1.0 Step 0, planning tooling** (`D-106`, `D-107`; `docs/plans/1.0/workflow.md` §8): `just repo-check` also reads `docs/plans/<program>/*.md`, skipping the archive and each README, and names `docs/plans/archive/<program>/` for a finished plan; the `docs/LLM_INDEX.md` budget is 12 KiB and `AGENTS.md`'s asset table moved to `docs/assets.md` (`AGENTS.md` 6,127 → 5,332 B); a `tungsten-milestone` skill holds the milestone plan skeleton and the execution rules plans cite; `just api` writes the library crates' public API to `api/<crate>.txt` with `cargo-public-api` 0.52.0 from the pinned toolchain's rustdoc JSON, and `just api-check` joins the release checks.
- **Milestone plans are critiqued last** (`tungsten-milestone` step 7, `docs/plans/1.0/workflow.md` §2; plan archived at `docs/plans/archive/critique-in-planning.md`): once a plan is complete and before its approval line, the user-level `critique` skill reviews it from another model family, in the background, with `codex:rescue` as the read-only fallback and never a self-review in its place; each finding is checked against the repo or the docs it cites before anything changes and is recorded in the plan; one round, a second only when the first changed a done-when check or the step order. Process only.
- **Fewer owner prompts per 1.0 candidate** (`D-108`; `docs/plans/1.0/workflow.md` §1–§3, §9): a milestone plan's last step is its release, run in the session that ran the plan, so the cut happens once and the checks run once, after it; a separate release session stays for resumes and plan-less releases. `just release-preflight` also prints a post-merge block that starts the next milestone branch (`git switch -c 0.<NN+1> --no-track origin/main`, `git push -u`), with a case in `scripts/test-release-preflight.py`. Each session ends with the next one's prompt, so `tungsten-next` runs once per release; the `tungsten-milestone` skill and its skeleton gain the release step. Two small adjacent level A or B candidates that touch different files may share one plan and one release, revising the definition gate's one release per candidate: W9a with W12a and W1 M0b with W2 R2 join W11a with W7a. Process, docs and release tooling only.
- **Roadmap page fed from a checked catalog** (`D-109`): `docs/plans/1.0/roadmap.json` holds the road to 1.0's 47 stops and 24 owner questions, and `just repo-check` fails when its rows differ from the register's, a level from its card, a source path is missing or a question id is unknown, with cases in `scripts/test-check-repo.py`; `scripts/roadmap.py`, tested by `scripts/test-roadmap.py` under `just script-test`, writes the catalog payload and derives each stop's status from the tree. `tungsten-next`'s `prompts.md` becomes the one prompt home, with keys and a Flow table, and `docs/plans/1.0/workflow.md` §3 links it. The roadmap artifact's source moved into the repo as `.claude/skills/tungsten-next/page.html`, a 29.4 KB viewer (from 198.8 KB) that reads `meta/catalog`, `meta/now` and `stops/*` from its database; `/tungsten-next` writes them with no hand edits, and the `questions` collection is gone. Process, docs and tooling only.

## [0.41.0] - 2026-10-03

Summary: the 1.0 definition gate (`D-102`–`D-104`, recorded in `docs/plans/1.0/implementation-plan.md` §11, awaiting the owner's sign-off), a review of the 1.0 drafts in `docs/plans/1.0/` against the 0.40 tree, and an SMAA fix. No dependency, asset or manifest change.

### Changed

- **1.0 definition gate** (`D-102`, `D-103`, `D-104`): 1.0 means definitions A and B of `docs/plans/1.0/criteria.md` §1, a complete engine for making games and a stable library, tested by one acceptance game, a top-down survivors-like auto-shooter in its own GitHub repository on this repository's git tags, using the public API and the kit only (`D-102`). Sliders and checkboxes (W1 BC), gamepad play and save slots are in; text fields, IME and the pipelined render thread (R4) move to `docs/plans/1.0/backlog-1.x.md`. From 1.0, semver covers the `tungsten` crate's API with the kit re-export, the game file formats and the CLI; direct core/render/kit dependencies and `wgpu`/`winit` types are outside, MSRV rises only in a 1.x minor and deprecated items stay until 2.0 (`D-103`, amends `D-069`). `cargo-public-api` will snapshot each library crate's public surface per milestone (`D-104`). Criteria questions Q1, Q4, Q8, Q9, Q11, Q16 and Q24 are answered; the implementation plan, workflow and release checklist move from draft to in progress; `acceptance-game.md` gains the genre, a proposed pitch, screens and mechanics. Decisions and plans only: no code change.
- **1.0 drafts reviewed against the 0.40 tree** (`docs/plans/1.0/`): Q12 moves to the feature gate, W12a no longer waits for Q2, W1 M2 also waits for W2 R2, the follow-up table gains capture provenance and `cargo shear`, the definition gate agenda gains the release count and the acceptance game's repository, `validate_wgsl_source` leaves criteria §7, the release checklist gains RC-A10 (display and present modes), and the register records the 0.40 release. Plans only.

### Fixed

- **SMAA washed out the frame** (`crates/tungsten-render/src/renderer.rs`): the neighborhood-blending pass, which writes the sRGB swapchain, sampled the non-sRGB view of its source and so encoded the frame to sRGB twice. It now samples the source's sRGB view, decoded to linear on read; edge detection keeps the non-sRGB view.

## [0.40.0] - 2026-10-03

Summary: the 0.40 QA and cleanup pass (plan archived at `docs/plans/archive/qa-cleanup-0.40.md`) and the 1.0 planning drafts in `docs/plans/1.0/`. The pass fixes eight bugs (B1–B8, `D-099`–`D-101`), removes dead API, unused dependencies, a duplicate shader and probe tests, splits `physics/step.rs` and `tungsten::asset_loader` into modules, builds `tungsten-core` at opt-level 1 in dev (`D-096`) and guards perf captures against background load (`D-095`). Agents now commit plan work locally (`D-097`, `D-098`). Both physics hashes, every benchmark digest and `gpu-visual.png` are unchanged.

### Added

- **Perf runner background-load guard and digest comparison** (`D-095`, 0.40 QA step 1): `scripts/bench.py` scans `/proc` before, once a second during and once after each measured run for `nxcodec.bin` and for `cargo`/`rustc` outside its own process tree, rechecks the commit and dirty-tree hash after each run, records both in the capture's provenance and marks the run invalid (`background load: <name>`, `background load: tree changed`) unless `--allow-background` makes it a note. Compare prints whether the first-run digests match, suite compare lists the rows whose digests differ, and `run --compare` takes a suite's row of the same name. Runner and docs only: no engine change, hash or digest moved.
- **Pinned determinism hash** (0.40 QA step 2): `physics_step_is_bit_identical_across_runs` (`crates/tungsten-core/tests/physics_determinism.rs`) now also asserts the run hash equals `0x088ec07a73c1b168`, the value `just physics-release` printed on the 0.40 tree at `afbc330`, so a physics change that moves it fails instead of only printing. Test only: the hash and digests are unchanged.
- **Repo check for missing plan citations** (0.40 QA step 11): `scripts/check-repo.py` (`just repo-check`) reads every tracked `*.rs`, `*.py`, `*.sh`, `*.md`, `*.toml` and `*.yml` file outside `docs/plans/` and fails on a `docs/plans/<name>.md` citation whose file is missing. Archive citations are notes and are never opened; `CHANGELOG.md`, `DECISIONS.md` and the script tests' fixtures are exempt. It caught `DESIGN.md`'s status line citing `docs/plans/1.0-criteria-draft.md`, which moved to `docs/plans/1.0/criteria.md`. Tooling only.

### Changed

- **Faster debug physics for the gate** (`D-096`, 0.40 QA step 3): dev and test builds compile `tungsten-core` at opt-level 1 (`[profile.dev.package.tungsten-core]` in the workspace `Cargo.toml`), which takes the platformer's `authored_routes_and_recovery_shelves_traverse_with_real_physics` from 81.0 s to 8.9 s and a warm `just check` from 89.7 s to 11.1 s with the same 928 tests passing. Release, bench and perf-runner builds are unchanged: no hash, digest or reference image moved.
- **Shader test coverage** (0.40 QA step 5): `crates/tungsten-render/tests/shader_coverage.rs` also Naga-validates each example's `assets/shaders/` (70 paths, 39 distinct contents and 31 mirror pairs, up from 68 and 37), which puts `examples/02_bench/assets/shaders/bench_heavy.wgsl` under a test for the first time. The ten tests it already covered are gone: the bloom and SMAA per-shader Naga and mirror tests in `crates/tungsten-render/src/tests/{bloom,smaa}.rs` and the platformer's `soft_glow_shader_passes_naga_validation`. Tests only: no hash, digest or image moved.
- **Stale comments and plan citations** (0.40 QA step 10): comments that cited `docs/plans/physics-scale-and-ccd.md`, the archived benchmark-suite plan, "the M26 plan", "see plan" or a "Step-9 invariant" now cite the decisions that hold the rationale (`D-058`, `D-059`, `D-061`, `D-063`–`D-067`, `D-078`). `PostPass` is documented as 18 stock effects, the speculative sweep's threshold comment no longer names the removed substep picker, the material doc names `tungsten::asset_loader::load_materials`, `Entities::free` says its stale-handle check is debug-only, and `CameraState::view_projection` calls its full view extents `view_w`/`view_h`. Comments and one local rename: no hash, digest or image moved.
- **Script, CI and justfile follow-ups** (0.40 QA step 12): `scripts/check-repo.py` drops the stale deletion-candidate entry for the platformer's `player.png`, which its manifest registers, and the test that covered it; `just --list` shows `quick`'s comment whole on one line; `just ctx` runs `python3 -B` like every other recipe; both workflows stop installing `libudev-dev`, which no locked crate links (the next CI run checks the workflows, `D-070`). The three `docs/known-issues.md` entries are gone. Tooling only.
- **Render module layout** (0.40 QA step 14): `STOCK_SHADERS` in `crates/tungsten-render/src/post/mod.rs` lists each stock effect's manifest ID and `include_str!` path directly, replacing seventeen four-line `post/<effect>.rs` modules, and the inline tests of `targets.rs`, `timing.rs` and `post/smaa_luts.rs` moved to `src/tests/` behind `#[path]` like the crate's other unit tests. Same 917 tests; no hash, digest or image moved.
- **1.0 planning** (`docs/plans/1.0/`): the 1.0 criteria draft moved, revised, from `docs/plans/1.0-criteria-draft.md` to `docs/plans/1.0/criteria.md` and the UI draft from `docs/plans/ui-text-suite-draft.md` to `w01-ui-text-suite.md`, beside an implementation plan (phases 5–7, gates, Phase 5 candidate cards, the definition gate agenda), a Claude Code workflow, a release checklist, an acceptance game, a 1.x backlog and skeletons for workstreams W2–W16. Every file is a draft; start at `docs/plans/1.0/README.md`. No code, decision or dependency change.
- **Agents commit plan work locally** (`D-097`, `D-098`): on a milestone branch the agent stages only the paths a plan touched and commits once per plan or phase, while push, tags, merges and history rewrites stay with the human and release pull requests stay squash-merged. Plan evidence rows shrink to one line and a plan adds one changelog line. The per-step patch hand-off is gone: the `tungsten-patch-handoff` skill, `scripts/patch-series.py` and its tests. Process, docs and tooling only.

### Removed

- **Physics probe tests** (0.40 QA step 4): `crates/tungsten-core/tests/physics_timing.rs` (two debug-build timing probes that asserted nothing) and `substep_probe.rs` (two ignored dense-pile diagnostics of a finished plan) are gone; the `physics` and `integrated` benchmark rows, `benches/physics_bench.rs`, `physics_containment.rs` and the sleep tests in `src/tests/physics/step.rs` cover what they printed. `physics_determinism.rs` and `physics_containment.rs` now share `spawn_pile` and a `spawn_static_box` that takes the wall thickness from `tests/common/mod.rs`. Tests only: both physics hashes and the digests are unchanged.
- **Unused dependencies** (0.40 QA step 6): `image` from `tungsten-core`, `wgpu` from `tungsten`, `tungsten-core` and `tungsten-render` from `example-02-bench` (its pixel test imports `tungsten::render::compare_png`) and `tungsten-core` from `example-04-shader-playground` (which reaches it as `tungsten::core`); `Cargo.lock` loses only those edges. No behavior change: both physics hashes and the reference image are unchanged. Symbol hashes change with the dependency set, so the step 29 suite judges code placement.
- **Dead `sprite.wgsl` mirror** (0.40 QA step 7): `crates/tungsten-render/src/sprite.wgsl` is gone. The renderer and the sprite pipeline compile in `assets/shaders/sprite.wgsl`, as `D-057` states, so the copy was only a byte-equal mirror that agents had to edit twice. `shader_coverage.rs` checks the stock mirror alone (69 paths, 30 mirror pairs) and the render `AGENTS.md` names the single file. No compiled shader changed: hash, digests and images are unchanged.
- **Dead render API and fields** (0.40 QA step 8): `PostStackRenderer::record_bloom_slot` and `final_target`, `BloomPipeline::record_pass`, `MaterialPipeline::write_uniforms` and its never-read `material_bind_group_layout`, `MaterialBuildError`, `Renderer::capture_armed`, `ScreenshotError::DeviceLost`, the `requested_present_mode_label` wrapper, `create_capture_target`'s unused format, the sprite pools' never-read texture views, the bloom pyramid's never-read texture handle (its mip views keep the texture alive) and `TextPipeline::new`'s sample-count and depth parameters, which its one caller fixed at 1 and none. These were public `tungsten-render` items with no caller in the workspace. Hash, digests and images are unchanged, and the `gpu`, `gpu-throughput` and `integrated` rows read 0 regressed against `qa-0.40-pre`.
- **Unused `CycleMode::None`** (0.40 QA step 13): the platformer's orbit-light cycle mode loses the variant no light used, its `#[allow(dead_code)]` and its match arm in `systems.rs`. No behavior change.

### Fixed

- **Release guide** (`docs/releases.md`): a new milestone branch is created with `git switch -c 0.NN --no-track origin/main` and published with `git push -u origin 0.NN`. Created the old way, 0.40 tracked `main`, and an editor sync pushed its work to `main`, which was then restored to the 0.39 release commit.
- **0.40 QA close-out** (0.40 QA steps 9 and 15–29): the dead core API is gone (`AnyColumn::len` and `type_id`, `Archetype::id` and `row_count`, `Shape::min_half_extent` and `LightKind::Point`'s never-read `falloff`; step 9). `tungsten::asset_loader` is a directory module (`atlas`, `reload`, `scene`) whose load, rebuild and hot-reload paths share one sibling decode and one page blit, with the same public paths (step 15). `tungsten-core`'s animation, tilemap and audio loaders return `AnimationError`, `TilemapError` and `AudioDecodeError` with the same messages, and the crate no longer depends on `anyhow` (step 16). `physics/step.rs` is split by stage into `physics/step/{sleep,pairs,solver,arrival,sweep,gather}.rs`, a pure move (step 17). `just ci` runs CI's six recipes locally and `just udeps` runs `cargo shear`; `.claude/settings.json` allows `just physics-release` (step 18). `just script-test` and CI lint the workflows with `actionlint` 1.7.12 (step 19). `docs/LLM_INDEX.md` routes the smoke runner, the pixel tests, the context checker and the Criterion benches (step 20). Fixed: a `Tween` queued through the `CommandBuffer` in the frame the old one completes is no longer deleted by the old one's removal; `CommandBuffer::call` queues a plain function at flush (B4, `D-099`, step 21); an unsupported `render.msaa` or `render.bloom_max_mips` in `tungsten.json` is reported as `ConfigError::InvalidValue` naming the file, not as an env override (B7, step 22); a scene tween whose `uniform_vec4_lane` lane is above 3 fails validation instead of driving lane 3 (B6, step 23); camera smoothing is a rate per 1/60 s, so the camera converges the same at any frame rate (B5, `D-100`, step 24); a sprite hot-reloaded to a smaller image keeps its UV and size together and draws at its new size instead of squeezed (B3, step 25); a shader or material edit that passes Naga but fails wgpu pipeline validation logs and keeps the live pipeline instead of panicking (B2, step 26); every batch of a material draws with a uniform buffer of its own, so two sprites with one material and different overrides no longer both draw the last one, and the `integrated` row now shows each walker's own flash (B1, `D-101`, step 27); a broadphase AABB whose max edge lies exactly on a cell boundary no longer claims the next cell far from the origin (B8, step 28). Both physics hashes, every row digest and `gpu-visual.png` are unchanged, and the final suite reads no owned metric `regressed` against the 0.40 baseline (step 29).

## [0.39.0] - 2026-10-02

Summary: agent tooling and documentation only, with no plan executed. No engine, example, asset or dependency change, no decision and no determinism or benchmark digest change. Two skills and a patch-series tool cover work while Git is human-only, the profiling workflow records the capture rules the recent perf passes learned, and a new discussion draft, `docs/plans/1.0-criteria-draft.md`, scopes what 1.0 means; it and `docs/plans/ui-text-suite-draft.md` stay drafts.

### Added

- **`tungsten-decision` skill** (`.claude/skills/tungsten-decision/SKILL.md`): adds, amends or supersedes a `DECISIONS.md` entry, with the next `D-NNN` ID, the entry shape, the `Superseded by` marker and the `docs/DECISION_INDEX.md` row the same change needs.
- **`tungsten-patch-handoff` skill and `scripts/patch-series.py`:** when Git mutations are human-only, `init`, `cut`, `verify` and `script` export HEAD, cut one patch and commit message per step, replay the series on a fresh export and compare it byte for byte, and write a `commit.sh` the human runs (`git apply --cached` and `git commit -F` per step). The tool is read-only toward the repository; `scripts/test-patch-series.py` runs under `just script-test`.
- **`just physics-release`:** runs `physics_determinism`, `physics_tunneling` and `physics_containment` in release with the perf runner's flags. Determinism and containment are ignored in debug, so `just check` does not cover them; `docs/LLM_INDEX.md` points physics changes at the recipe.
- **`docs/plans/1.0-criteria-draft.md`:** a rough draft of the 1.0 definition, eleven candidate workstreams with proposed tiers (among them the UI and text suite, a multi-core rendering pass, a frame loop with a game clock and timers, an API freeze, and logs, crash reports, settings and save slots), an order sketch and questions for the owner. No decision, code or dependency change.
- **Plan execution rules** in `docs/plans/README.md`: treat the plan as the map, do only the requested steps, quote done-when results, keep `status` current, and hand over per-step patches when Git is human-only.

### Changed

- **Profiling workflow** (`docs/perf/profiling-workflow.md`): nothing else may load the machine during a sitting, including other agent sessions, `cargo` builds and the agent's own commands; peak RSS compares only within one sitting (transparent huge pages moved one build 62 MiB). A new "Writing done-when checks" section asks for "not `regressed`" in τ's dead zone, a capture of every CPU row a shared change can move, a cost estimate on the judged rows, and frame-time judgment for relocated work. A/B-build rules cover confirming the rebuild after restoring files, predicting code placement with `nm`, de-inlining by a second caller and a helper's return type changing a hot loop. Criterion benches need a quiet machine and compare through saved baselines. The `tungsten-perf` skill points at these rules.
- **`docs/plans/ui-text-suite-draft.md`** revised again: glyphon's atlas growth and AccessKit's Linux thread checked against their sources, the measurement contract corrected, the first milestone split, and a section on adjacent systems the foundation must not preclude. It stays a draft.
- **`docs/agent-setup.md` and `docs/LLM_INDEX.md`** list the new skills, the recipe and the patch-series tests.

## [0.38.0] - 2026-10-02

Summary: example 01's ball extract is about three times faster (plan `docs/plans/archive/ball-pit-extract.md`). No engine, physics or render code changes, no decision and no determinism or benchmark digest change; it is an example-level rework of one extract loop, plus a revised discussion draft.

### Changed

- **Example 01 ball extract** (`extract_balls` in `examples/01_platformer/src/extract.rs`): two zipped `query2_opt2::<Ball, Position, _, _>` queries read all six columns with no per-ball component lookup; a last-batch memo and a 32-slot direct-mapped sprite cache replace a `HashMap` entry and a registry lookup per ball; balls outside the camera view are skipped; the flame sprite IDs are a `const` array instead of eight formatted strings a frame. Indicative timing, taken with a video encoder running and a clean rerun owed: about 0.10 µs per ball before and 0.03 µs after (1.2 ms to 0.35 ms at 12,000 balls in view). Two batches on one texture now come out in first-seen order instead of `HashMap` iteration order.
- **`rainbow_rgba`** takes one `powf` instead of three, since at full saturation and value only one channel ramps; the output is bit-identical.
- **`docs/plans/ui-text-suite-draft.md`** revised: constraints checked against the text, window and input code and the locked crate sources, a proposal summary, a text-engine seam sketch and a milestone ladder. It stays a draft: no decision, no code and no dependency change.

## [0.37.0] - 2026-10-02

Summary: a slow frame no longer collapses a dense awake pile (`D-094`, plan `docs/plans/archive/physics-dense-pile-collapse.md`). One physics step advances at most 1/30 s, so below 30 FPS physics runs slow instead of softening its contacts; example 01 caps its balls at 12,000. Nothing changes at a 1/60 s step: the determinism hash and all eight benchmark digests are unchanged, and no owned metric reads `regressed`.

### Added

- **`PhysicsConfig::max_step_dt` (`D-094`):** the longest simulated time one `physics_step` call advances, 1/30 s by default; `<= 0` is unbounded. Code that builds a `PhysicsConfig` as a full literal adds the field.

### Changed

- **Example 01** stops spawning at `BALL_CAP = 12_000` live balls, and a spawner at the cap drops its accumulated time. The cap is a presentation guard, not the fix.
- **Recorded limit** in `docs/known-issues.md`: a soft contact carries a bounded load (about 65 ball weights at gravity 3,600), so a deep pile is compressed at any frame rate. `contact_hertz` is the lever and needs a constant substep first.

### Fixed

- **Dense pile collapse on slow frames (`D-094`):** contact stiffness is capped at a quarter of the substep rate and the substep was the frame dt over 4, so a frame longer than 1/30 s softened every contact, the softer pile cost more, and the dt ended pinned at the 0.1 s cap of `D-088`. In example 01 a pit of 10,000+ balls went above 200 ms of physics a frame, lost balls through the floor and never recovered; three stalled frames were enough, in any container and with any body shape. The step now clamps the dt it advances. An 11,502-ball pile keeps every body through 15 s of 0.1 s frames (938 below the floor before), and with the frame dt fed from the step time the pit fills to 18,000 balls at a 25–31 ms step (448–536 ms before). Below 30 FPS simulated time falls behind frame time, and other systems still see the frame dt.

## [0.36.0] - 2026-10-02

Summary: M31, the last Phase 4 milestone (`D-093`, plan `docs/plans/archive/phase4-milestone-31-mesh-particles-transitions.md`): a particle config can draw an instanced triangle mesh instead of a sprite quad, and a state change can run behind a screen transition (fade, radial wipe, dissolve, pixelate). Accepted with it: `particles` `stage.unattributed` p50 reads `regressed` at the threshold after the mesh particle work (2.07 → 2.14 ms; `noisy` at 2.10 ms in the final suite), and `churn` `stage.flush` p50 reads `regressed` in the final suite (2.41 → 2.54 ms; `noisy` in two recaptures), which no M31 change touches.

### Added

- **Mesh particles (`D-093`):** the manifest section `particle_meshes` holds inline triangle meshes (`vertices`, `u16` `indices`), and `ParticleConfig.render` selects `{"kind": "quad"}` (default) or `{"kind": "mesh", "mesh": "<id>"}`. A mesh particle is still one entity and carries `MeshParticle` in place of `Sprite`. New in core: `ParticleMesh`, `ParticleMeshAssetId`, `ParticleMeshRegistry`, `ParticleRender`, `MeshParticle`, `ManifestError::InvalidParticleMesh`. New in render: `MeshParticlePipeline`, `MeshParticleBatch`, `MeshParticleInstance`, `Renderer::upload_particle_mesh` and `Renderer::update_mesh_particles`. New in the umbrella crate: `asset_loader::load_particle_meshes`, `extract_mesh_particles` and `spawn_mesh_particle_via`. A manifest reload registers new meshes and re-uploads changed ones under the same ID.
- **Screen transitions (`D-093`):** `Transition`, `TransitionEffect` (`Fade`, `WipeRadial`, `Dissolve`, `Pixelate`), `TransitionPhase` and `TransitionState`, with `StateStack::request_push_transition`, `request_pop_transition` and `request_replace_transition` (each returns `false` when a transition is already queued or active) and `is_transitioning`, `transition_state`, `transition_cover` and `transition_pass`. The command applies on the frame the cover completes; the pass draws as the last post-stack slot.
- **Fixtures and checks:** example 04 trails its first bouncer with mesh particles (`TUNGSTEN_MESH_TRAIL_FIXTURE=off` leaves the trail out); example 03 takes `TUNGSTEN_TRANSITION_FIXTURE={none|fade|wipe_radial|dissolve|pixelate}`. `just smoke` gains a five-row M31 section, and `just visual` also runs `mesh_trail_draws_instanced_triangles` and example 03's `each_transition_effect_changes_the_frame`.

### Changed

- **`ParticleConfig.sprite`** is optional for a mesh config and still required for a quad config. Code that builds a `ParticleConfig` literal adds `render: ParticleRender::Quad`.
- **Example 03** changes state through engine transitions (fade, pixelate, radial wipe, dissolve) and fades its text with the cover; its tweened overlay sprite and `TweenComplete`-driven replace are gone.
- **Recorded limits** in `docs/known-issues.md`: a transition does not cover screen-space text, mesh particles draw above every sprite, the radial wipe's center pixel at an odd window size, and pixelate never hides the frame.

## [0.35.0] - 2026-10-02

Summary: five correctness fixes (`D-088`–`D-092`, plan `docs/plans/archive/p2-correctness-pass.md`): the frame dt is capped, manifest roots validate and reload as one merged graph, a stock post effect can repeat with different parameters, stock post shaders hot-reload, and a physics arrival pass stops a pushed body at the gate behind it. The pass costs the two physics benchmark rows 5–9% of `physics_step`. Documentation cleanup and plan retirement.

### Changed

- **Documentation cleanup:** archive the GPU performance, platformer polish and debug/docs cleanup plans; shorten the current design status and shipped Phase 4 scope; correct architecture, reload support, font IDs, capture availability and stale references; route local skills to canonical guides.
- **`docs/known-issues.md`:** the live home of open findings, recorded limits, unchecked platforms and follow-ups, with rows in `docs/README.md` and `docs/LLM_INDEX.md`. The repository review of 2026-09-25 moves to `docs/plans/archive/repo-review-2026-09-25.md` without its four P2 rows.
- **`asset_loader::reload_manifest`** takes the list of manifest roots where it took one path (`D-089`). `just visual` also runs example 04's `post_regression` test.

### Fixed

- **Frame dt cap (`D-088`):** `DeltaTime.dt` is the elapsed time capped at 0.1 s. A stall no longer reaches the systems and the physics step as one long step: a 2 s step put 1 of 5 stacked boxes and 6 of 30 piled circles through the floor. Smoke runs keep 1/60 s.
- **Manifest roots (`D-089`):** a material in one manifest root can name a shader in another, in either root order. An edit to any root manifest reloads the merged graph, where a reload used to load one root over it and report the other roots' sprites as removed. The watcher is built when the app runs, so the order of `enable_hot_reload` and `set_manifest_roots` no longer matters.
- **Repeated stock post effects (`D-090`):** each post-stack slot owns its params buffer, so two passes of one effect draw with their own parameters. Both used to draw with the parameters written last.
- **Stock post shader reload (`D-091`):** a body edit to one of the 17 stock post shaders rebuilds that effect's pipeline. The edit used to be validated, cached and logged as reloaded while the frame did not change.
- **Pushed bodies (`D-092`):** a body the solver accelerates is checked against every neighbour its new velocity reaches, clamped and moved again within the substep. A resting body hit by a pusher of up to 1,000 times its mass no longer ends beyond the gate behind it (246 of 1,536 cases before, in three spawn orders), and a slow push no longer crosses a thin static wall (9 of 320). Simulation results change: the determinism hash and the `physics`, `physics-sparse` and `integrated` digests are new. Accepted with it: `physics_step` p50 reads `regressed` in `physics` (5.61 → 6.08 ms) and `physics-sparse` (3.45 → 3.63 ms), the pass's own work in two collision-heavy scenes; `integrated` reads `unchanged`. Two cases stay open in `docs/known-issues.md`.

## [0.34.0] - 2026-10-02

Summary: GPU and render-path performance pass (`D-085`–`D-087`, plan `docs/plans/archive/gpu-perf-pass.md`, with three experiments left unapproved). The text pipeline keeps a bounded layout cache and the post chain keeps its GPU objects between frames, the default extract and the tilemap extract write one pass into kept buffers, and the last full-screen stage renders into the swapchain. Measured on benchmark suite v2: `gpu-throughput` runs at 68.7 FPS where it ran at 38.6, `particles` at 158.5 against 89.7, `integrated` at 117.7 against 94.9 and the empty frame at 2,074 against 1,101; `gpu` peak RSS falls from 720.9 to 168.9 MiB and no frame of it exceeds 1.5 × the run's p50. `display.frame_rate_cap` and the perf runner's pacing overrides now take effect, and telemetry reports the frame `interval`. Pixels are unchanged. In the render crate, the post-chain recording functions take `&mut self` and `default_pass_order` takes a `PresentPath`.

### Added

- **`TUNGSTEN_DISPLAY_PRESENT_MODE` and `TUNGSTEN_DISPLAY_MAX_FRAME_LATENCY`:** environment overrides for `display.present_mode` and `display.max_frame_latency`. Unlike the `TUNGSTEN_RENDER_*` pair, they win over values the `display` section of `tungsten.json` sets.
- **`TUNGSTEN_CAPTURE_DIRECT=1`** and `Renderer::capture_frame_direct`: beside `TUNGSTEN_CAPTURE_FRAME`, capture what the direct present path draws (`D-087`) instead of the blit path's source. A test hook: `just visual` uses it to check that both paths draw the same image.
- **Frame-cap smoke row:** `just smoke` ends with 20 frames of `example-03-scene-state` at `display.frame_rate_cap = 20`, which must take at least 0.9 s.
- **`interval` in the `frame:` telemetry line and `FrameTimings::interval_ms`:** the time from the previous frame's start to this frame's start, `n/a` and `None` on the first frame. It is the frame's period, so FPS is 1000 / mean `interval`; `total` leaves out the telemetry logging, a frame cap's wait and the event loop's turnaround, 0.05–0.13 ms per frame in the benchmark rows. `just perf` reports it as a stage that no row owns and counts it in neither `unattributed`, the stacked stage bars nor capacity's limiting stage.
- **Spikes and the largest frame per run:** `capture.json` holds `runs[].spikes`, the measured frames whose `total` exceeds 1.5 × the run's p50, and the capture README lists it per run beside the run's p50 and largest `total`.

### Changed

- **Text layout cache (`D-085`):** the text pipeline looks a section up before it builds a buffer, keeps about three frames of layouts where it kept 360 frames' worth, recycles evicted buffers, and skips glyphon's prepare and the atlas trim on a frame whose sections and viewport equal the last one drawn. Pixels are unchanged.
- **Post-chain GPU objects (`D-085`):** bloom's uniform buffers and bind groups, the stock effects' source bind groups, SMAA's four bind groups and the present blit's one are built once per target allocation (`RenderTargetPool::generation`), not every frame. Camera, light, material, stock-effect and bloom uniform writes are skipped when the buffer already holds the bytes, and `stage_render` borrows the `PostStack`. `PostStackRenderer::record_pass` and `record_bloom_slot`, `BloomPipeline::record_pass`, the `SmaaPipeline::record_*` functions and `Renderer::update_lights` now take `&mut self`. Pixels are unchanged.
- **Measured** (`just perf compare`, the session baseline `gpu-pass-a0` against `gpu-pass-a3`, five runs a side): `gpu` `render_encode` p50 2.72 → 2.18 ms and p95 3.15 → 2.53 ms, `extract` p50 2.00 → 1.27 ms; no frame above 1.5 × p50 in 300 or 900 frames, where there were 2 and 8; largest frame 23.34 → 14.41 ms; peak RSS 720.9 → 168.9 MiB, and 904.7 → 168.7 MiB at 900 frames. `integrated` `total` p50 10.59 → 9.64 ms and p95 11.25 → 10.27 ms, 94.9 → 104.7 FPS, peak RSS 271.8 → 167.4 MiB. `gpu` creates no bind group and 5 buffers per frame, where it created 31 and 38. Its frame rate is unchanged (88 FPS): the row waits on the GPU.
- **Default extract and tilemap extract (`D-086`):** `extract_sprites_default` writes one instance and one 16-byte sort key per visible sprite in a single pass, sorts the keys only when the query is not already in painter order, and resolves asset IDs through a small cache. `extract_tilemaps` resolves a tileset entry once per map and call. Both reuse buffers the app keeps between frames (`App::new` inserts them as a world resource) and allocate per call without them. Batches, instances and pixels are unchanged, and so are both signatures; a tile layer that spans two atlas pages now yields its batches in first-seen order.
- **Measured** (`just perf compare`, `gpu-pass-a3` against the tree with `D-086`, five runs a side): `gpu-throughput` `extract` p50 24.27 → 13.06 ms and 38.6 → 68.7 FPS, with 1,610 → 2 page faults and 8.81 → 0.17 ms of kernel time per frame; `particles` `total` p50 11.05 → 6.17 ms, 89.7 → 158.5 FPS; `integrated` `total` p50 9.64 → 8.58 ms and p95 10.27 → 9.20 ms, 104.7 → 117.7 FPS; `gpu` `extract` p50 1.27 → 0.66 ms. Accepted with it: `particles` `animate_sprites` p95 reads `regressed` (0.38 → 0.40 ms; 0.37 → 0.40 ms with 15 runs a side), peak RSS rises by 2 to 5 MiB in `particles` and `integrated`, and both rows now run below their calibration bands.
- **Direct present path (`D-087`):** the last full-screen stage of a frame renders into the swapchain and the text overlay draws there: SMAA's neighborhood pass, else the last post pass or bloom's composite, else the scene pass or its MSAA resolve. The present blit and `PresentSource` are used only on a frame with a screenshot armed, whose source and pixels do not change. `default_pass_order` takes a `PresentPath`, GPU timings have no `present` pass on a normal frame, `render_span` ends with the text overlay, and the `gpu` benchmark row no longer owns `gpu.present`. Both paths draw byte-equal images.
- **Measured** (`gpu-pass-a2-landed` against the tree with `D-087`): the empty frame runs at 2,074 FPS against 1,101 (`render_span` p50 0.41 → 0.15 ms); `gpu` `total` p50 11.05 → 10.72 ms, 88.3 → 90.2 FPS; GPU time per frame 10.93 → 10.60 ms in `gpu`, 6.70 → 6.30 ms in `integrated` and 1.45 → 0.72 ms in `physics`; a `gpu` frame records 18 render passes against 19 and wgpu adds no clear pass. Accepted with it: the surface clear moves into the pass that first writes the swapchain, so `gpu` `smaa_neighborhood` p50 reads `regressed` (0.61 → 0.79 ms) while the three tail passes sum to 0.97 → 0.85 ms, and `particles` `unattributed` p95 reads `regressed` (2.47 → 2.71 ms) with the row's `total` unchanged.
- **`docs/perf/benchmarks.md`, `docs/perf/profiling-workflow.md`:** dated numbers for `gpu`, `gpu-throughput`, `particles` and `integrated`; the text-cache finding closed; the default extract's per-frame allocation and its rewrite; the surface clear; code placement on the `ecs` and `churn` rows and the per-run mode of `ecs`; the per-frame values of the scene pass in the GPU diagnostic run; the direct present path; where a GPU-bound frame waits.
- **Measured on 2026-10-02** (Session B of the render-path pass; its suite reads no `regressed` and no `improved` owned verdict against the session's baseline): by `interval` the rows run at 89.7 FPS (`gpu`), 67.5 (`gpu-throughput`), 157.8 (`particles`) and 117.8 (`integrated`), 0.5–1.5% below 1000 / mean `total`. Capacity at 60 Hz is scale 1.61 for `gpu`, 1.04 for `gpu-throughput` (417,708 sprites) and 1.76 for `integrated` (4,391 actors). The docs add the pacing matrix of that day (`immediate`, `mailbox` and `fifo` on `gpu`, `integrated` and `gpu` at `min`), the `ecs` rows that move with its per-run mode, and what the session left open: extract culling, the X11 compositor-bypass hint and the shape-run cache experiment were not run.

### Fixed

- **`display.frame_rate_cap` limits the frame rate.** Every frame requested its next redraw at frame end, which woke the event loop before `ControlFlow::WaitUntil` could wait, so a cap changed nothing. A capped frame now leaves the request to `App::about_to_wait`, which makes it once `frame_start + 1 / cap` has passed; uncapped frames are unchanged. Measured on `gpu` at `min`, 360 frames: 6.22 s at a cap of 60 and 2.81 s at 144, where both took 1.5–1.6 s before. The rate reached is 59.7 and 142.1 FPS, because each deadline counts from the frame's own start; on a quiet machine the `interval` field reads 16.70–16.72 ms at p50 and at most 17.30 ms at p99 at a cap of 60 (59.8 FPS). The HUD `fps` row still shows `1000 / CPU frame time` and overstates the rate under a cap.
- **`just perf run --present-mode` and `--max-frame-latency` apply.** They set `TUNGSTEN_RENDER_PRESENT_MODE` and `TUNGSTEN_RENDER_MAX_FRAME_LATENCY`, which lose to the `display.*` fields the checked-in `tungsten.json` sets, so every override capture ran `immediate / 1` and still read valid. The runner now sets the two `TUNGSTEN_DISPLAY_*` overrides, and a run whose `backend:` line does not confirm the requested mode and latency makes the capture invalid. `docs/perf/profiling-workflow.md` states the precedence.

## [0.33.0] - 2026-10-01

Summary: release procedure rework (`D-079`) and physics and ECS performance pass 2 (`D-080`–`D-084`, plan `docs/plans/archive/physics-ecs-perf-pass.md`). For releases, the agent runs every check and hands over five plain commands; merging the release pull request in GitHub publishes. The performance pass, measured on benchmark suite v2, cuts `physics_step` by 58% in both physics rows, `churn` `flush` by 68%, `integrated` `total` by 13% and `ecs` `follow` by 11%. Physics trajectories change (pair order), so the three physics-bearing benchmark digests did; no API is removed. No example or asset changes.

### Added

- **`World::flush_reusing(&mut CommandBuffer)` (`D-084`):** flushes a buffer and leaves it empty with its storage. `App` keeps one buffer and drains it every frame; `World::flush(CommandBuffer)` is unchanged for one-off buffers.
- `ecs_bench`: `command_buffer_reused_flush_1k_spawns`.

### Changed

- **Physics broadphase layout (`D-080`):** the safety-net sweep queries a statics-only grid once a frame's sweep queries reach the static count; compact worlds get a direct cell table, with the hashed table as the fall-back; cell coordinates use an inline floor; the pair query reads one flag byte per proxy. Results and candidate order are unchanged.
- **Physics pair repair (`D-081`):** a proxy that exhausts its travel budget has only its own pairs rebuilt, under a budget with the exact gravity term and a `2·linear_slop` margin. A full rebuild remains for frame start, a contact wake and more than a quarter of the awake bodies tripping. Pair order, and so solver order and trajectories, differ from 0.32; the step stays deterministic.
- **Physics sleep state (`D-082`):** per-body sleep entries sit in arrays parallel to the proxies and are rebuilt by entity key only when the body sequence changes.
- **ECS column storage (`D-083`):** an archetype's columns are a `Vec` in sorted type-key order, created with the archetype, and rows move between columns without boxing. `World::get` and `get_mut` find their column through a per-archetype slot table. Iteration order is unchanged.
- **Command buffer (`D-084`):** recording an insert or a removal no longer boxes a command (typed value queues, function-pointer removals), and a flush applies consecutive inserts on one entity as one archetype move. Flush results equal one-by-one application.
- **Measured** (`just perf compare`, the baseline `pre-physics-ecs-pass` against the final suite, five runs a side, p50 unless stated): `physics` `physics_step` 13.25 → 5.56 ms; `physics-sparse` `physics_step` 8.05 → 3.42 ms (p95 9.82 → 3.48); `churn` `flush` 8.48 → 2.69 ms, with 208 `malloc` calls per frame where there were 293,960; `ecs` `follow` 1.95 → 1.74 ms and `update` 10.74 → 10.46 ms (`noisy`, just under the 3% threshold); `integrated` `total` 12.12 → 10.55 ms. One owned metric reads `regressed`: `particles` `animate_sprites` p95, 0.35 → 0.38 ms, accepted in `D-084`.
- **`docs/perf/benchmarks.md`:** the three physics-bearing digests; dated numbers for the six rows the pass moved, with the `churn` mode table and the `integrated` `actors` sweep and `tile_collision` numbers measured again; the two accepted readings; new engine findings (contact wakes still rebuild the pair list, the cost of many archetypes, readings that follow the allocator's state through string sprite IDs); and a "Below the calibration band" note for `physics`, `physics-sparse` and `churn`, whose `total` p95 now sits under 8 ms with unchanged defaults. `DESIGN.md` §ECS follows `D-083` and `D-084`; `docs/perf/profiling-workflow.md`'s hotspot list no longer names boxed commands.
- **Release procedure (`docs/releases.md`, `D-079`):** one hand-off replaces the seven pasted blocks. The agent cuts, runs every check and ends with `git add`, `git commit`, `git tag`, `git push origin 0.NN vX.Y.Z` and `gh pr create`; the human pastes them and merges the pull request in GitHub. The local squash merge, refspec pushes and post-merge tag are gone; the tag names the tested milestone commit.
- **`.github/workflows/release.yml`:** runs when a pull request merges into `main`, on pushed prerelease tags and on `gh workflow run release.yml --ref TAG`. A merge publishes when `v<workspace version>` names its head commit and the merge commit has that tree; pushing a final tag publishes nothing by itself.
- **`just release-preflight`:** prints the remaining commands in every state. `--message` accepts the uncommitted cut as the release commit; it checks that `main` is contained in the branch, reports the pull request and its merged tree, matches pull-request and manual runs, and proposes `gh workflow run` when nothing started one. `--branch` defaults to the checked-out branch; `--base` and `--no-pr` are new.
- **`scripts/release.py version`** prints the workspace version of a consistent tree.
- `tungsten-release` and `tungsten-finalize` skills, `AGENTS.md`, `docs/agent-setup.md` and `docs/LLM_INDEX.md` follow the new procedure. `DECISIONS.md` adds `D-079`, superseding the tag-push-only trigger of `D-071` and the post-merge tag and local squash of `D-074`.

## [0.32.0] - 2026-09-30

Summary: benchmark suite v2 (`D-078`), plan `docs/plans/archive/benchmark-suite-redesign.md`. Six scalable, deterministic benchmarks in `example-02-bench` and a standard-library Python runner replace the four `STRESS_SCENE` scenes of `example-02-sprite-stress` and `scripts/perf-capture.sh`. No engine or library-crate behavior changes: two comments in `crates/tungsten/src/app.rs` name the new runner. Perf numbers from the old scenes aren't comparable with the new suite.

### Added

- **Benchmark suite (`examples/02_bench/`, `D-078`):** one binary runs `physics` (pachinko and sparse rows), `ecs`, `churn`, `gpu` (default and throughput rows), `particles` or `integrated`, selected by `TUNGSTEN_BENCH` and configured by `TUNGSTEN_BENCH_PRESET`, `TUNGSTEN_BENCH_SCALE` and `TUNGSTEN_BENCH_SET`; `TUNGSTEN_BENCH_DESCRIBE` prints the knob schema. Each benchmark owns one bottleneck, logs `bench-config:` and per-frame `bench:` counters, declares validity guards and is calibrated to a `total` p95 of 8–16 ms on the reference machine. Textures are generated in code; the only asset files are the `bench_heavy` shader and material.
- **Benchmark runner (`scripts/bench.py`, `scripts/bench_report.py`):** `just perf describe | run | suite | compare | capacity | baseline`. Captures record provenance, per-run statistics, peak RSS through `os.wait4`, RSS growth, guards and a determinism digest, and exit 3 when invalid. Compare judges owned metrics with per-run Welch intervals and practical thresholds (jitter takes p99's) and writes `compare.md`, a self-contained `compare.html` and `compare.json`, for single captures and whole suites. Capacity search reports each row's largest scale within a 60 Hz or 144 Hz budget and its limiting stage. `scripts/test-bench.py` (23 tests) runs in `just perf-test`.
- **`docs/perf/benchmarks.md`:** the ownership table; one section per benchmark with its workload, knobs, presets, counters, guards, owned metrics, calibrated defaults and version history; the engine findings the suite exposed; open proposals; a checklist for adding a benchmark.
- **Smoke and visual coverage:** a Benchmarks section in `scripts/smoke-examples.sh` runs every benchmark at `min` and `default`, plus physics `sparse-min` and `sparse` and gpu `throughput` (15 rows). `examples/02_bench/tests/visual_regression.rs` compares the `gpu` benchmark's `visual` preset with the new fixture `gpu-visual.png`.

### Changed

- **`docs/perf/profiling-workflow.md` rewritten** for the new suite: capture rules (including no remote-desktop encoder during captures), configuration, capture layout, telemetry lines, validity, compare verdicts, capacity search, memory, tracked rows, suites and the `--preset` rule, profiling, hotspots, frame pacing, backends and Criterion. The fixed stage guardrails are dropped; the capacity budgets remain.
- **Recipes:** `just perf` runs `scripts/bench.py`, `just visual` runs `-p example-02-bench`, and `just perf-test` runs `scripts/test-bench.py`.
- **Python 3.12 for the shared checks:** `just script-test` runs the runner's tests through `just perf-test`, so `README.md` and `docs/agent-setup.md` now ask for Python 3.12+ instead of 3.9+.
- **Smoke:** the M25 MSAA × depth-sort matrix runs on `gpu` at `min`, the render-features GPU-timing row folds into the `gpu` default row, and the generic example loop covers four examples.
- `AGENTS.md`, `README.md`, `DESIGN.md`, `docs/LLM_INDEX.md` and the `tungsten-perf` skill name only the new suite; `scripts/check-repo.py` checks `docs/perf/benchmarks.md`; `.cargo/config.toml`'s flags note names the new runner.
- `DECISIONS.md`: adds `D-078`, which holds the April 2026 Vulkan pacing matrix and narrows clause 6 of `D-044` (HUD overhead is measured on the new suite).

### Removed

- **`examples/02_sprite_stress/`** (package `example-02-sprite-stress`): the `baseline`, `ecs-high-load`, `physics-stress` and `render-features` scenes, `STRESS_SCENE` and `STRESS_COUNT`, its visual test and `baseline-sprite-stress.png`.
- **`scripts/perf-capture.sh`** and `scripts/test-perf-capture.sh`.

## [0.31.0] - 2026-09-29

Summary: platformer ball pit, spreading fire, a fireball spell and burning-ball intensity (plans `docs/plans/archive/platformer-ball-pit-effects.md`, `docs/plans/archive/platformer-spreading-fire.md`, `docs/plans/archive/platformer-fireball-spell.md`, `docs/plans/archive/platformer-fire-intensity.md`), plus the owner-directed art passes of `docs/plans/archive/platformer-polish-pass.md` (steps 6–12 and D7; its Rust refactor steps were deferred). The engine gains PCM WAV decoding (`D-077`); no library API or rendering output changes.

### Added

- **PCM WAV decoding (`D-077`):** symphonia's `pcm` codec feature joins the existing `wav` demuxer, so ordinary PCM WAV files decode at load time like OGG, MP3 and AAC. `crates/tungsten-core/tests/audio_decode.rs` now checks the stereo PCM fixture's rate, channels and exact 11,025-frame length instead of pinning its rejection.
- **Platformer ball pit:** middle mouse spawns half-size glass marbles at five times the orb rate with their own spin animation. Small-ball impacts above a 420 px/s closing speed burst rainbow particles under per-frame caps, and black-hole vortex births spiral inward; a regression test fills the level with 2,048 mixed balls. `S` alone stops audio, and `platformer_bindings` (`examples/01_platformer/src/setup.rs`) keeps the example-local bindings across shared `input.json` hot reloads.
- **Spreading fire (`examples/01_platformer/src/burning.rs`):** fire hazards ignite small balls, including swept crossings, and still destroy normal balls. Burning balls ignite touching small balls through symmetric current-frame contacts, and resting piles spread one contact hop per pass. A burn lasts 10 s without refresh and leaves a charcoal ball that never reignites; black holes douse burning balls inside their radius with a steam puff and a throttled sizzle. Each burning ball shows layered flickering flames, a glow and flying sparks from a rotating, bounded pool of 128 emitters that drains after burnout.
- **Fireball spell (`examples/01_platformer/src/fireball.rs`):** Mouse 4 (winit `Back`) casts a missile from the player toward the cursor. It falls under low gravity, bends around black holes and explodes on the first solid it touches, igniting nearby small balls.
- **Synthesized sound effects:** `examples/01_platformer/tools/sfx.py` writes deterministic 44.1 kHz mono 16-bit PCM WAVs for `ex10_fireball_cast_sfx`, `ex10_fireball_blast_sfx` and `ex10_extinguish_sfx`.
- **Soft-glow material:** example-local `examples/01_platformer/assets/shaders/soft_glow.wgsl`, with `ex10_soft_halo` and `ex10_soft_flame` materials, draws glows as analytic, dithered falloffs. Tests cover its Naga validation and the glow material batch.

### Changed

- **Platformer player redrawn:** a new hooded lantern-courier rig with clips idle ×8, walk ×12, jump ×3, fall ×4 and land ×3, plus a double-jump tuck clip (`ex10_player_double_jump`) that plays while rising after an aerial jump. The jump clip is retimed to 200 ms.
- **Fire hazard becomes a fireball:** the 10-frame `ex10_fireball` is drawn unlit, flips to face its travel and stretches with speed. `ex10_fire_trail` is retuned for it, and a new `ex10_fireball_drips` emitter hangs under each one (48 particles per fire across both). The `ball_burn*` configs are unchanged.
- **Scenery, terrain and backdrops redesigned:** new generator modules `actors.py`, `terrain.py`, `backdrops.py`, `scenery.py`, `effects.py` and the shared `pixels.py` under `examples/01_platformer/tools/`. Masonry is periodic and seam-safe, decks stay 23 px, supports form an X-braced trestle, and every backdrop strip wraps. New tiles `cliff_left`, `cliff_right` and `cliff_back_top`; legacy IDs remain as restyled copies. Terrain and big pieces get relief normals and most props are now lit. Gameplay constants, collision and layer occupancy are unchanged; only derived prop and torch-emitter y positions move.
- **Balls redesigned:** the left-click orb is an untinted bronze sphere with rolling teal runes, and the untinted fallback is white instead of magenta. The middle-click marble is neutral glass with a turning cat's-eye ribbon and is the only ball carrying `BallHue`.
- **Glow sprites:** `halo` and `flame_glow` use dithered gradients and the `linear` filter; `push_instance` no longer merges into material batches. The moon, `dust`, `droplet` and `mote` (now blinking fireflies) are redrawn.
- `examples/01_platformer/tools/README.md` documents the new modules, sound synthesis and visual limits; `docs/LLM_INDEX.md` adds `src/fireball.rs` and `src/burning.rs`. `DECISIONS.md`: adds `D-077`, extending `D-028`.

### Removed

- **Platformer grids:** the `fire_dance` animation and every file under `examples/01_platformer/tools/grids/` (six player key poses plus `gate`, `lantern`, `marker`, `orb` and `vines`); the art is now drawn in code. `polish_art.py` keeps only the hearts, burning-ball flames, black-hole and glow sprites.

## [0.30.0] - 2026-09-28

Summary: a profiling-driven performance pass on the three stress scenes (`ecs-high-load`, `physics-stress`, `sprite-stress`), plan `docs/plans/archive/stress-perf-optimization.md`. No shipped behavior, pacing default or public rendering output changes; the empty-stack frame stays byte-identical.

### Added

- **Persistent broadphase pair lists (`D-075`):** physics pair finding runs once per frame instead of once per substep, with per-proxy travel budgets that force a rebuild on velocity/gravity drift, a contact wake or a proxy-set change; the narrow phase, solver, wake test, island union and collision events stay per substep over that list. `crates/tungsten-core/src/physics/broadphase.rs` gains a single-cell fast path (`for_each_in`) that skips per-query dedupe bookkeeping when every staged entry still covers one cell.
- **Persistent warm-start impulses (`D-076`):** while a `D-075` pair list is reused, each substep's solved normal impulse carries by pair index in a parallel array instead of a full keyed-map rebuild; the map still synchronizes at frame boundaries and pair rebuilds so a pair absent for even one substep returns to zero.
- **GPU per-pass timing (`crates/tungsten-render/src/timing.rs`):** `GpuFrameTimings` now reports `render_gpu_ms` (first scene timestamp through the present blit) and `pass_gpu_ms` (per named render pass, including every bloom mip and post-stack slot) alongside the existing scene-only `frame_gpu_ms`, via a timestamp-query pool sized to the active post stack.
- **Render-attribution stress workload:** `examples/02_sprite_stress/src/render_features.rs` exercises mixed sprite batches, materials, lights, bloom, vignette, SMAA and text together against the root manifest's assets, giving GPU per-pass timing a baseline scene.
- **Perf-capture tooling gaps closed:** `scripts/perf-capture.sh` adds awake-frame-only filtering (frames where `physics:` reports `sleeping < dynamic`), per-system and per-GPU-pass timing tables, a `--repeat <n>` mode with a median `summary.md` across runs, an `ecs-high-load` density-preserving sweep (`--ecs-density preserve`), a `physics-stress` sleep toggle (`--physics-sleep off`), `--call-graph`/`--sample-frequency` flags, and dirty-tree provenance fingerprinting.

### Changed

- **ECS archetype maps use a pass-through `TypeId` hasher:** `columns`, `add_edges` and `remove_edges` are now `TypeIdMap` (Bevy's `NoOpHash` equivalent), since `TypeId` is already a high-quality hash and re-hashing it through SipHash on every lookup was wasted work.
- **`World` gains `query3_opt2` and `query3_mut_without`:** columnar three-required-plus-optional and exclude-one-type query shapes that resolve column presence once per archetype, avoiding per-entity `get`/lookup calls in hot systems.
- **Sprite instance upload writes directly into the mapped GPU buffer** (`SpritePipeline::upload`, via `queue.write_buffer_with`) per batch instead of flattening every batch into an intermediate `Vec` first; the flatten was 21% of samples at 100k sprites.
- **`crates/tungsten/src/app.rs` perf-line formatting** is split into named helpers (`format_perf_systems_line`, `format_perf_physics_line`) so per-system and physics summary lines share one formatter.
- `docs/perf/profiling-workflow.md` and `.claude/skills/tungsten-perf/SKILL.md` document the awake-phase filtering, density sweeps and tracked-row conventions above.
- `DECISIONS.md`: `D-062` and `D-066` are partially superseded by `D-075` (staging/drift-budget/prefilter and event-order clauses only; the flat hash and per-substep narrow phase/solve stand); `D-063` is partially superseded by `D-076` (per-substep impulse-map rebuild only; warm-start values and solver order stand). Adds `D-075`, `D-076`.

## [0.29.0] - 2026-09-26

Summary: the platformer art and gameplay revamp (plan `docs/plans/archive/platformer-art-revamp.md`) plus the internal release workflow ([plan](docs/plans/archive/release-workflow.md), `D-074`). The revamp is entirely example-local: no engine, renderer, shader-source or dependency change and no new decision. `docs/plans/phase4.md` carries the user-approved scoped exception that allows this authoring before M32.

### Added

- **64×64 platformer art:** `examples/01_platformer/assets/` is regenerated as a midnight moss-covered ruin — 156 registered sprites across 296 PNGs, with normal and emissive maps for every player, orb, terrain and prop frame. Every tile, character, prop and particle sprite is authored at 64×64; only the sky, moon and parallax strips exceed it. The local `ex10_black_hole_sfx` registration is retained.
- **Offline authoring generator:** `examples/01_platformer/tools/` holds the palette, hand-placed `*.grid` char grids, declarative `level.json` and an explicit 319-entry output inventory (`outputs.json`). `python3 examples/01_platformer/tools/generate.py` rewrites every owned output deterministically; `--check` regenerates into a temporary directory and byte-compares without touching tracked files. `python3 -B -m unittest discover -s examples/01_platformer/tools -p 'test_*.py'` (13 tests) covers malformed grids, palette membership, GID/reference validity, support anchors, opaque bounds versus collision and byte determinism. Authoring is offline only — it never runs at startup, during a Cargo build or during asset loading, and `just script-test` does not discover it (`examples/01_platformer/tools/README.md`).
- **Level:** `assets/tilemaps/level.tmj` is regenerated from `tools/level.json` at 128×48 tiles of 64 px — 8192×3072 world units, within `D-033`'s 128×128 budget — with `background`, `decorations`, `terrain`, `foreground` and `collision` layers, so foreground art stays ornamental while collision is independent. Generated `src/level_layout.rs` supplies dimensions, spawn, kill row, 41 route platforms, 10 named routes, 260 prop placements, 155 shallow slab colliders, 23 lantern anchors, 10 ambient emitters, 12 hazards and 3 moving platforms; game code still resolves assets through the registries and loads no new filesystem paths.
- **Player animation:** `PlayerPresentation` in `src/state.rs` selects `ex10_player_idle` (4 frames), `_walk` (12), `_jump` (2), `_fall` (2) and `_land` (3) after ground detection, holds facing and a landing lock, and resets `AnimationState` only when the clip changes. Facing flips in extract and leaves the collider alone; landing frames share the M30 `SpriteSquashStretch` envelope rather than squashing twice. Props animate through the existing `AnimationState` (`ex10_torch_flicker`, `ex10_waterfall_flow`, `ex10_vines_sway`, `ex10_fire_dance`).
- **`examples/01_platformer/src/gameplay.rs`:** a three-heart `Health` with immunity, knockback and safe respawn; six static spike traps and six moving flames using swept relative contact; one bounded explosion per destroyed ball; three prescribed moving platforms that carry supported riders and release accepted jumps through public `physics` APIs; per-prop `Glow` with native point lights; and vortex particle steering that reuses the engine's single particle loop. A `PlayerLantern` halo and light follow the per-frame lantern anchor, facing and squash; `L` toggles both.
- **Air jump:** one fresh-press aerial jump per landing or respawn (`Player::air_jump_used`), with an `ex10_double_jump` burst and a jump-clip restart. Holding jump cannot spend it and a third press is rejected.
- **Particles:** `ex10_landing_dust`, `ex10_jump_puff`, `ex10_double_jump`, `ex10_torch_embers`, `ex10_waterfall_spray`, `ex10_wind_motes`, `ex10_fire_trail` and `ex10_ball_explosion` join the retuned `ex10_black_hole`. Transient emitters are capped at 16 and despawned only after `ParticleEmitterState` reports drained, ambient emitters live for the level, and the example sets a 2048 global `ParticleBudget`.
- **HUD and post stack:** three camera-independent pixel hearts read `Health` directly and hold their screen size across zoom. The example inserts a stock `PostStack` of Bloom (threshold 0.72, intensity 0.22) and Vignette (strength 0.18) over the pixel art; no new shader source.
- **Release operations (`D-074`):** `docs/releases.md` and the shared `tungsten-release` skill cover preparation, exact-commit publication/verification, unique rehearsals and recovery by release state. `just release-preflight` checks committed files, live Git refs and GitHub state without changing them; temporary-repository tests cover Git failure and resume cases.

### Changed

- **Platformer scale:** `TILE` 32 → 64, `PLAYER_HALF` `(20, 28)`, move 560 units/s, jump impulse 1280, gravity 3600, a 15 px ball collision radius against a 32 px rendered diameter, and black-hole radius/force derived from `TILE`. Balls no longer damage the player. `src/state.rs` derives every grid constant from `level_layout`.
- **Platformer camera:** base zoom fits 18 tile rows instead of the whole map height, follow and clamping work on both axes, and the user zoom multiplier spans 35–300%. Parallax coverage is derived from camera bounds, parallax factors, minimum zoom, viewport aspect and shake overhang; two cloud strips drift independently behind the ridges, woodland and moon.
- **Platformer extraction (`src/extract.rs`):** an example-local extractor over public `TilemapData`/`TilemapRegistry` culls tiles and props to the viewport and draws parallax → background/decorations → terrain → world props, actors and effects → foreground → hearts → cursor, keeping deterministic atlas/filter runs inside each stage. It now also renders animated props, hazards, explosions and the vortex.
- **Platformer systems:** `RUNTIME_SYSTEM_ORDER` captures accepted jumps before physics, detects landings and hazard contacts after it, then selects animations, cleans up drained emitters and synchronises transforms before the squash and camera stages. Material lookup moved into the startup callback, after the manifests register `damage_flash`.
- **`docs/plans/phase4.md`:** records the approved scoped exception letting the platformer author assets and gameplay presentation before M32, and narrows the asset-preprocessing non-goal to engine pipelines so an example-local offline generator with checked-in outputs is permitted. The M32 → M33 ordering, M33 acceptance requirements and the `examples/05_showcase/` prohibition are unchanged.
- **Finalize handoff:** recognizes already-cut versions and hands off to the internal release guide; future milestone tags select the final merged commit. Release checks/cuts retain DESIGN version validation and leave README untouched.

### Removed

- **Superseded platformer art:** the 32×32 tiles and the `cloud_*`, `mountain_*`, `sky_1`/`sky_2`, `lantern_big_*` and `vines_big_*` strips are replaced by the generated roster. The previously unregistered `sprites/player.png` is now the registered 64×64 idle frame, so it no longer needs an asset-coverage exception.
- **README release content:** version/branch/milestone status and release procedure moved out of the project overview.
- `DECISIONS.md` adds `D-074`.

## [0.28.0] - 2026-09-26

Summary: M30 game feel — per-layer parallax scroll, trauma-enveloped camera shake and one-shot squash/stretch (plan `docs/plans/archive/phase4-milestone-30-parallax-shake-squash.md`, `D-073`), demoed in `examples/01_platformer/` and `examples/04_shader_playground/`. No render-crate change; a sprite without `ParallaxLayer` and a `CameraController::default()` reproduce the pre-M30 output exactly.

### Added

- **Parallax (`D-073`):** `ParallaxLayer { scroll_factor: Vec2 }` and `parallax_world_position` in `core/components.rs`. `tungsten/sprite_extract.rs` remaps a layer entity's instance position against `CameraState.position` at extract time (`1.0` = world-locked, `0.0` = screen-locked); `BatchKey`, `z_norm` and `crates/tungsten-render/` are untouched, and `Sprite.z_order` stays the only ordering authority.
- **Camera shake trauma (`D-073`):** `CameraController` gains `shake_trauma`, `shake_decay` and `shake_max_offset` plus `add_trauma` and `shake_offset()` in `core/camera.rs` — a trauma-squared envelope over the existing sine carrier, additive with `shake_amplitude` and inert at zero. `tungsten/camera.rs` calls `shake_offset()` in place of its inline sine block.
- **Squash/stretch (`D-073`):** `SpriteSquashStretch`, `SquashTrigger` and `SquashStretchState` in `core/components.rs`, driven by the symmetric `sin(easing(t) * π)` envelope over `Transform.scale`. Not a `Tween`: `TweenRepeat` has no out-and-back one-shot and `D-055`'s one slot per entity is spent on the M26 damage flash.
- **`tungsten/game_feel.rs`:** `shake_tick_system`, `squash_stretch_trigger_system` and `squash_stretch_tick_system`, exported from `tungsten/lib.rs` and registered by examples like `camera_update_system`. All three read the current event window, so an example registers them after the systems that send, the trigger before the tick, and `shake_tick_system` before `camera_update_system`. Structural work routes through `CommandBuffer` (`D-039`); a re-trigger restarts an in-flight envelope in place.
- **Events:** `ShakeEvent { trauma_add }` and `SquashEvent { entity, trigger }` in `core/ecs/event_queue.rs`, registered in `App::new` alongside `CollisionEvent`.
- **Tests:** parallax remap and squash-envelope cases in `core/tests/components.rs`, trauma cases in `core/tests/camera.rs`, the three systems in `tungsten/tests/game_feel.rs`, parallax extract cases in `tungsten/tests/sprite_extract.rs`, and a new `tungsten/tests/camera.rs` covering follow, dead zone, bounds and shake not accumulating into the base position.
- **Smoke:** an M30 section in `scripts/smoke-examples.sh` — the playground under `TUNGSTEN_GAME_FEEL_FIXTURE=on` (arms trauma and every squash at startup, so a three-frame run reaches both paths) and the platformer's parallax backdrop.

### Changed

- **Platformer:** three parallax backdrop layers (sky `0.05`, mid-hills `0.35`, near foliage `0.6`) spawn in `setup.rs` from existing sprite IDs and are emitted first by the custom extract; `level.tmj`'s fully-filled `background` tile layer is emptied so the sky layer supplies it. The player squashes on the rising edge of `grounded` (new `Player.was_grounded`) and a ball hit now sends `ShakeEvent` alongside the M26 damage flash, so shake and flash fire together. The player quad reads `Transform.scale` and stays bottom-centered on its physics AABB.
- **Shader playground:** three tinted `ex04_quad` parallax layers under a camera that lazily follows one bouncer, with trauma shake and squash on wall and pair impacts. No new assets in either example.
- `DECISIONS.md` adds `D-073`.

## [0.27.0] - 2026-09-25

Summary: the branch-`0.27` release — a physics scale and CCD pass (plan `docs/plans/archive/physics-scale-and-ccd.md`, `D-062`–`D-067`), the agent/tooling restructure and dependency refresh (plan `docs/plans/archive/agentic-restructure.md`, `D-068`–`D-070`), a repository review with targeted correctness fixes, and a tag-triggered release pipeline (`D-071`). No rendering or gameplay features; physics behavior and `PhysicsConfig` change (see Changed and Removed).

### Added

- **Physics island sleeping (`D-065`):** an island of touching dynamic bodies sleeps once every member stays below `PhysicsConfig::sleep_threshold` (20 px/s; `<= 0` disables) for `time_to_sleep` (0.5 s). It wakes on a fast contact, an external `Position`/`Velocity` write, member removal or `physics::wake(world, entity)`; `PhysicsBuffers::{wake, is_sleeping, sleeping_count}` expose the state. A sleeping island emits no `CollisionEvent`s.
- **Columnar optional-component queries (`D-066`):** `World::query2_opt2` / `query2_opt2_mut` (two required plus two optional components, column presence resolved per archetype) back the once-per-frame physics gather and writeback.
- **Physics regression suite:** `crates/tungsten-core/tests/physics_tunneling.rs`, `physics_containment.rs`, `physics_determinism.rs` (identical state hashes across runs) and `substep_probe.rs`; `physics_bench.rs` gains `dense_pile` (3k/10k/25k) and `pile_plus_bullet` scenarios; `scripts/perf-capture.sh --stress-count <n>` scales a scene's body count and reports `update` percentiles.
- **Repository QA:** `just repo-check` checks asset coverage, active-plan lifecycle, documentation links/decision references and agent configuration; `just quick` adds a shorter edit-loop check tier. Synthetic checker tests join `just script-test`, and CPU CI runs repository QA.
- **Shared commands:** `justfile` (`check`, `lint`, `test`, `bench-build`, `smoke`, `visual`, `perf`, `deps`, `ctx`, `script-test`, …) wrapping the raw cargo commands; `just check` runs format check, `clippy -D warnings` and all tests.
- **Dependency policy:** `deny.toml` for `cargo-deny` (advisories, licenses, bans, sources; no git sources). One reasoned advisory exception remains (RUSTSEC-2026-0192, unmaintained `ttf-parser` via cosmic-text).
- **CPU-only CI:** `.github/workflows/ci.yml` (PRs, manual dispatch, pushes to `main`/`0.*`), SHA-pinned actions, read-only token, informational only (`D-070`).
- **Checks and tests:** `tests/shader_coverage.rs` (Naga-validates all 67 WGSL files and the 31 mirror pairs), `tests/audio_decode.rs` with synthetic WAV/Ogg/MP3/AAC fixtures, surface-acquire transition tests, `scripts/test-smoke-examples.sh` (stubbed-cargo smoke regressions), `scripts/check-agent-context.py` (instruction budgets, links, skill symlinks).
- **Visual baseline:** `examples/02_sprite_stress/tests/fixtures/baseline-sprite-stress.png` with reference-machine provenance.
- **Release pipeline:** `.github/workflows/release.yml` builds the examples for Linux and Windows x86-64 on pushed `v*` tags and publishes one archive per platform (binaries plus the runtime files they read), `SHA256SUMS` and the tag's changelog section as a GitHub Release; build only; pre-release tags without their own section (such as `v0.0.0-test`) rehearse as GitHub pre-releases (`D-071`). `scripts/release.py` with `just release-check` (tag/version/changelog/status-line agreement, also in `just repo-check` and as the first CPU CI step) and `just release-cut X.Y.Z` (moves `[Unreleased]`, bumps the workspace version, status lines and `Cargo.lock`); tests join `just script-test`. The `tungsten-finalize` skill is the pre-finalize docs pass; README "Releases" documents tagging, verification and rehearsal tags.
- **Fastest build per CPU (`D-072`):** release archives carry `x86-64-v3` and portable builds of every example. Each example at the archive root is a copy of the new standard-library-only `tools/launcher`, which runs the fastest build the CPU supports with the archive folder as working directory, so examples start from anywhere (`TUNGSTEN_CPU_LEVEL` overrides). Measured on the reference machine: physics-bound frames about 5% faster, ECS-bound frames within 1%; `native` and fat LTO were no faster.
- **Agent setup:** scoped `crates/tungsten-render/AGENTS.md`, tracked `.claude/skills/` shared with Codex via `.agents/skills/` symlinks, `.claude/settings.json`, `.ignore`, `docs/agent-setup.md` (`D-068`).

### Changed

- **Physics broadphase (`D-062`):** the `HashMap` grid becomes a flat prefix-sum spatial hash, staged once per frame and restaged only when accumulated travel exceeds the half-cell margin; candidate pairs pass an AABB-overlap prefilter.
- **Physics solver (`D-063`):** the narrow phase runs once per substep into a contact buffer, and warm-started, clamped accumulated impulses with a soft-constraint bias replace per-iteration MTV projection. New `PhysicsConfig` fields: `contact_hertz`, `contact_damping_ratio`, `linear_slop`, `max_push_speed`, `restitution_threshold`. Bodies rest at about `linear_slop` penetration, and deep overlaps recover over several frames instead of in one push.
- **Physics CCD and substeps (`D-064`):** speculative signed-distance contacts are the primary CCD. A fixed `PhysicsConfig::substeps` (4) with `solver_iterations = 1` replaces the velocity-derived substep count. Collision events fire only on real penetration, so a first touch can be reported one substep later (one frame at a frame boundary).
- **Physics staging (`D-066`, `D-067`):** body state is gathered and written back once per frame instead of every substep. The step stays single-threaded: a color-parallel solver was built, measured and dropped.
- **Physics measurements (Ryzen 5 6600H):** 10k settled-pile jitter 114 → 11.5 px/s; `dense_pile/3000` under its 4 ms budget; 25k awake churn 124.9 ms, still above the ≤ ~16 ms goal.
- **Toolchain:** Rust pinned to 1.98.1 with `rust-version = "1.98.1"`; workspace on edition 2024 / resolver 3 (`D-069`); `rustfmt.toml` sets `style_edition = "2024"`.
- **Dependencies:** wgpu 30.0.1 with glyphon 0.12.0 from crates.io (was a git pin) and cosmic-text 0.19; symphonia 0.6.1; cpal 0.18.2; notify 8.2.0; glam 0.33.10; pollster 1.0.1; criterion 0.8.2; rtrb 0.3.5; compatible refresh of the rest.
- **Rendering:** surface acquire now reconfigures after suboptimal frames (once per window size), retries once on outdated surfaces at the window's current size, recreates lost surfaces and fails clearly if that doesn't recover; `SurfaceColorSpace::Auto` keeps SDR output. Pixels match the pre-upgrade baseline.
- **Audio:** decoding keeps a truncated file's decoded prefix but now reports real I/O errors; MP3/Ogg gapless trimming removes codec padding; cpal opens the default device at its native rate (48 kHz on the reference machine) and the mixer resamples.
- **Instructions:** `AGENTS.md` condensed (≈6 KB), `CLAUDE.md` imports it, `docs/LLM_INDEX.md` and `docs/DECISION_INDEX.md` condensed, plan conventions moved to `docs/plans/README.md`; both project skills corrected (shader hot reload, canonical perf scene).
- **Scripts:** smoke discovery fails on metadata errors or zero examples, and timeouts are reported as timeouts; perf captures record compiler and build flags (`TUNGSTEN_PERF_RUSTFLAGS`) and keep all profiler output in the capture directory.
- **Status docs:** `README.md` and `DESIGN.md` name workspace `0.27.0` on branch `0.27`; the `DESIGN.md` physics section and the README stack line describe the `D-062`–`D-067` pipeline instead of the per-substep uniform grid. `docs/plans/agentic-restructure.md` is done and archived; its platform checks and follow-ups moved to `docs/plans/archive/repo-review-2026-09-25.md`.
- `DECISIONS.md` adds `D-062`–`D-072`.

### Removed

- `PhysicsConfig::max_substeps`, replaced by the fixed `substeps` count (`D-064`).
- `.claudeignore` (not honored by Claude Code; replaced by `.ignore` and a Glob setting).

### Fixed

- Piles under pressure no longer push bodies through thin walls (a 3k pile in 80 px walls leaked 7 bodies in ~400 steps; now 0 over 2,400, `D-063`), and fast bodies no longer tunnel through circles, dynamic walls or each other up to 15,360 px/s (`D-064`).
- Input-map persistence uses exclusive temporary files without a global counter, preserves stale temporary files and cleans up failed writes.
- Animation playback survives shortened hot-reloaded clips; Tiled loading resolves sparse tile IDs and rejects invalid GIDs without underflow.
- Stopped/empty audio voices retire without another mixed callback; commands drain when no audio device is available.
- Sprite/atlas hot reload keeps the previous lit bundle when declared normal/emissive siblings fail validation.
- App initialization failures reach the process result; surface creation returns a typed error; renderer honors `WGPU_BACKEND`.
- Returning from pause to the scene demo menu removes the underlying gameplay state and entities.
- Removed three unread renderer fields and ten unused direct dependency declarations without upgrading packages; corrected documentation and archived completed audits.

## [0.26.0] - 2026-07-06

Summary: the branch-`0.26` release — M29 2D forward normal-mapped lighting plus a performance pass: engine-wide performance-overhead audit, mutable multi-component ECS queries (audit follow-up item #1), migration of every hot engine/example call site off the naive `query_entities` + per-entity `get`/`get_mut` pattern, and a new `physics-stress` canonical capture scene.

### Added

- M29 — 2D forward normal-mapped lighting. New `Light { kind, color, intensity }` component and closed `LightKind::{Point, Directional}` enum live in `tungsten-core::components`; `AmbientLight(Vec3)` is a world resource defaulting to `Vec3::ONE`. Render-side `LightingResources` owns a 544-byte `LightUbo` (cap 16) bound at group 2 of a sibling `LitSpritePipeline` reusing the sprite vertex/instance layout. Manifest-tracked `normal_map` and `emissive_mask` sibling fields on `sprites.<id>` pack into parallel atlas pages keyed by the existing albedo `TextureHandle`. `extract_sprites_default` flips `SpriteBatch.lit` on `SpriteAsset.lit_atlas.is_some()`; lit + material warns and lit wins. `extract_lights` culls by camera-AABB squared-distance, retains directionals first, caps at `LIGHT_CAP = 16`. Empty light list + no aux atlases keeps the captured frame byte-identical to the M28 baseline. New shader id triple (`lit_sprite`, `emissive_mask`, `rim_light`) extends the `D-053` body-edit hot-reload table; helpers are validated-only. The platformer example gains four `walk_*_n.png` and four `walk_*_e.png` sibling assets, an `orbit_lights_system`, and a `TUNGSTEN_LIGHTING_FIXTURE=on|off` env switch wired into the smoke matrix and showcase capture. See `D-061`. No new runtime dependency.
- **Mutable multi-component ECS queries (`tungsten_core::ecs`):** `World::query_mut<T>`, `World::query2_mut<A, B>`, and `World::query3_mut<A, B, C>` yield `(Entity, &mut …)` tuples via per-archetype split column borrows; all yielded refs are mutable (the migrated call sites need double-mut shapes), and distinct `TypeId`s are asserted per call — duplicate component types panic. Backed by new `Archetypes::archetypes_with_mut` / `_two_mut` / `_three_mut` iterators. Extends `D-036`; no new decision entry. Six new unit tests cover in-place mutation, superset archetypes, order-equivalence with the immutable queries, and the duplicate-type panics.
- **`query2_mut_10k` criterion bench (`crates/tungsten-core/benches/ecs_bench.rs`):** 3.44 µs median beside `query2_homogeneous_10k` at 6.69 µs — ~172× under the 591 µs `naive_query2_via_entities_10k` pattern the engine hot loops previously used.
- **`physics-stress` capture scene (`example-02-sprite-stress`):** 3,000 dynamic circle bodies with `Collider`s piling under gravity in a static box, driven through the engine-default extract — the first canonical scene exercising the narrow phase and solver (`ecs-high-load` spawns bodies without colliders). Registered in `scripts/perf-capture.sh` and `docs/perf/profiling-workflow.md`.
- **Performance-overhead audit report (`docs/plans/archive/perf-overhead-audit.md`):** 16 verified findings across rendering, physics, and engine logic with capture artifacts under `perf-runs/20260703T*`, plus a 12-item follow-up backlog ordered by measured impact. Item #1 (this release's ECS work) is marked implemented with measured deltas; items #2/#8 remeasure against the new baselines.

### Changed

- **Engine hot paths migrated to columnar iteration:** physics step (`compute_substeps`, `apply_gravity_and_integrate`, collider gather — `PhysicsBuffers` dropped its per-substep `collider_entities` / `dynamic_entities` scratch lists), `sync_position_to_transform`, `tween_tick_system` (single columnar `Tween` pass with buffered channel application), `particle_count_refresh_system` / `particle_tick_system`, and the four `ecs-high-load` example systems (steer/confine/orient/tint).
- **Measured impact (AMD Ryzen 5 6600H + Radeon 660M, Vulkan, `--release`):** ecs-high-load avg total 80.46 → 63.08 ms (update 76.8 → 62.04 ms); physics-stress avg total 4.88 → 4.41 ms (update 4.36–4.51 → 4.02 ms). sprite-stress and platformer p50 unchanged (0.88 / 1.07 ms). Captures: `perf-runs/20260706T*`.
- Behavioral note: `apply_gravity_and_integrate` now requires `Position` in addition to `Velocity` + dynamic `RigidBody`; a dynamic body carrying `Velocity` but no `Position` (none exist in-tree) no longer accumulates gravity. Recorded in the audit doc's item #1 implementation record.
- Workspace version corrected to `0.26.0`: branch `0.26` ships as `0.26.0`. The interim `0.27.0` bump from the M29 integration commit is rolled back, and the M29 notes previously cut as `[0.27.0]` are folded into this entry.
- `README.md`, `AGENTS.md`, `DESIGN.md`, `CLAUDE.md`, and `docs/plans/phase4.md` status lines now agree on workspace `0.26.0`, branch `0.26`, with M25–M29 shipped.
- `docs/perf/profiling-workflow.md` registers `physics-stress` in the canonical capture rules and quick-start examples; `docs/LLM_INDEX.md` sprite-stress row lists the scene modules.

### Fixed

- **0.26 release-polish QA pass:** clippy debt from the M29 ship (which skipped the `-D warnings` gate) is cleared — `LitSpritePipeline::new` and the three M29 emissive-decode functions in `asset_loader.rs` carry documented `#[allow]`s matching the repo's stable-surface convention, two `Rebuild … atlas` log lines use inlined format args, and the platformer's `extract.rs` moves its test module below the items it tests plus documents the HSV-math single-char bindings.
- Release QA pass completed locally: `cargo fmt --all -- --check`, `cargo test --workspace` (599 passed), `cargo clippy --workspace --all-targets -- -D warnings`, `bash scripts/test-perf-capture.sh`, and `WGPU_BACKEND=vulkan ./scripts/smoke-examples.sh` (4/4 examples, all fixture matrices) all passed. Full perf verification for the ECS work ran against the audit baselines: `cargo bench -p tungsten-core --bench ecs_bench`, `WGPU_BACKEND=vulkan ./scripts/perf-capture.sh ecs-high-load 300`, and `WGPU_BACKEND=vulkan ./scripts/perf-capture.sh physics-stress 300`.

## [0.25.0] - 2026-04-25

### Added

- M28 bloom (`D-060`). New `PostPass::Bloom(BloomParams { threshold, knee, intensity, radius })` ships as the 18th `PostPass` variant on the existing reorderable `PostStack`. Each bloom slot runs a multi-subpass program against a new `Rgba16Float` `BloomPyramid` allocated on `SceneTarget`: bright-pass extract into mip 0, an `N-1` 13-tap Karis-weighted downsample chain, an `N-1` 9-tap tent additive upsample chain, and a replace-blend composite that writes `mix(src, src + bloom * intensity, radius)` into the slot's `dst`. Pyramid mip count is sized by `bloom_mip_count_for_size(width, height, render.bloom_max_mips)` with mip 0 starting at half resolution; `bloom_max_mips` is config-validated to `1..=8` (default 6) and overridable via the new `TUNGSTEN_RENDER_BLOOM_MAX_MIPS` env var. Bloom is the first `PostPass` recorded at encoder level — the renderer detects the variant before `PassRecorder::begin` and dispatches `BloomPipeline::record_pass`, which opens its own per-subpass `RenderPass`es. Four new manifest-tracked stage shaders (`bloom_threshold`, `bloom_downsample`, `bloom_upsample`, `bloom_composite`) live under `crates/tungsten-render/src/shaders/stock/` with byte-equal mirrors under `assets/shaders/stock/`; body-edit hot-reload routes through `Renderer::reload_shader` → `BloomPipeline::rebuild_stage_with_module` with `naga` validation and last-known-good fallback. `SceneColor` stays sRGB — only the pyramid is HDR. With `PostStack` empty the captured frame remains byte-identical to the M27 baseline. `example-04-shader-playground` gains a `KeyL` bloom toggle, `Y/H U/J I/K` live-tune bindings, an HUD row for the active bloom params, an emissive-quad sprite for the LDR demo fixture, and the new `TUNGSTEN_BLOOM_FIXTURE=on|off` and `TUNGSTEN_POST_STACK_FIXTURE=bloom_only` env pins. `scripts/smoke-examples.sh` gains a bloom row over the playground.

### Changed

- Workspace version bumped to `0.25.0`.
- `README.md`, `AGENTS.md`, `DESIGN.md`, `CLAUDE.md`, and `docs/plans/phase4.md` now reflect branch `0.25` with M25, M26, M27, and M28 shipped.

### Fixed

- **M28 release-polish QA pass:** top-level status docs now consistently include M28 as shipped, `scripts/smoke-examples.sh` reports the M27/M28 fixture denominators correctly, and the 0.25 changelog entry is cut as `[0.25.0] - 2026-04-25`.
- Release QA pass completed locally: `cargo fmt --all -- --check`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `bash scripts/test-perf-capture.sh`, `bash -n scripts/smoke-examples.sh scripts/perf-capture.sh scripts/test-perf-capture.sh`, `WGPU_BACKEND=vulkan ./scripts/perf-capture.sh ecs-high-load 300 --telemetry-only`, and `WGPU_BACKEND=vulkan ./scripts/smoke-examples.sh` all passed.

## [0.24.0] - 2026-04-25

Summary: Phase 4 Milestone 27 - SMAA 1x presentation AA (runtime post-AA modes, renderer-owned SMAA tail passes, manifest-tracked stage shaders, internal lookup textures, and shader-playground controls). Phase 4 scope is tracked in [`docs/plans/phase4.md`](docs/plans/archive/phase4.md).

### Added

- M27 SMAA 1x presentation AA (`D-059`). New `RenderConfig.post_aa` (`Off / SmaaLow / SmaaMedium / SmaaHigh / SmaaUltra`, `#[non_exhaustive]`) and matching `TUNGSTEN_RENDER_POST_AA` env override; renderer-owned three-pass tail (edge → blend weights → neighborhood blend) splices between the M26 `PostStack` and the screen-space text overlay, writing into a new `PresentSource` target that the present blit + screenshot path source. Three new manifest-tracked stage shaders (`smaa_edge`, `smaa_blend_weights`, `smaa_neighborhood_blend`) live under `crates/tungsten-render/src/shaders/stock/` with byte-equal mirrors under `assets/shaders/stock/`; the `area` and `search` lookup textures ship as `include_bytes!` engine-internal content under `crates/tungsten-render/src/assets/smaa/` with MIT attribution. Preset knobs ride a 256-byte UBO so switching presets neither rebuilds nor recompiles a pipeline. `SceneColor` and the post ping/pong targets carry a non-sRGB twin in `view_formats` while SMAA is active so edge detection sees gamma-encoded values. Runtime changes go through new `tungsten::request_post_aa(world, mode)` and apply at a frame boundary — no relaunch (unlike `msaa`). `post_aa = Off` is byte-identical to the M26 frame across the full msaa × depth_sort × post-stack-length matrix. `example-04-shader-playground` gains Tab-cycle and 0/5/6/7/8 quick-set bindings plus a new HUD row showing the applied mode; `TUNGSTEN_POST_AA_FIXTURE` pins a preset for smoke runs.
- `scripts/smoke-examples.sh` appends a `TUNGSTEN_POST_AA_FIXTURE=smaa_high` row over `example-04-shader-playground` with `TUNGSTEN_POST_STACK_FIXTURE=empty`.

### Changed

- Workspace version bumped to `0.24.0`.
- `README.md`, `AGENTS.md`, `DESIGN.md`, `CLAUDE.md`, and `docs/plans/phase4.md` now reflect branch `0.24` with M25, M26, and M27 shipped.

### Fixed

- **M27 release-polish QA pass:** SMAA rustdoc now avoids overindented list items, SMAA pass/LUT builders are marked `#[must_use]`, the intentional GPU-layout / bind-layout naming in `SmaaPresetUbo` and `SmaaLayouts` is locally documented for clippy, and shader-playground fixture parsing uses inlined format args. This keeps `cargo clippy --workspace --all-targets -- -D warnings` green without changing runtime behavior.
- **Checked-in input map startup fix:** canonical key serde and the winit bridge now cover the M27 shader-playground bindings (`Tab`, `Digit0`, `Digit5`-`Digit8`), and a core test parses the workspace `input.json` so future key-name drift fails in `cargo test` before example startup.
- Release QA pass completed locally: `cargo fmt --all --check`, `cargo build --workspace`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `bash scripts/test-perf-capture.sh`, `WGPU_BACKEND=vulkan ./scripts/perf-capture.sh ecs-high-load 300 --telemetry-only`, and `WGPU_BACKEND=vulkan ./scripts/smoke-examples.sh` all passed.

## [0.23.0] - 2026-04-24

Summary: Phase 4 Milestone 26 — materials + post-stack + tween→material bridge (manifest-tracked materials, a reorderable 17-effect post stack, entity-local uniform overrides shared with tween channels, and a new shader-playground example). Phase 4 scope is tracked in [`docs/plans/phase4.md`](docs/plans/archive/phase4.md).

### Added

- M26 materials + post-stack + tween→material bridge (`D-058`). New `materials` section in the manifest graph maps a stable material id to a WGSL shader id + 256-byte `MaterialUniformDefaults`; render-side `MaterialPipeline` reuses the built-in sprite layout and adds a per-material UBO at group 2. New `PostStack` world resource (default empty, byte-identical to the M25 baseline) carries a reorderable `Vec<PostPass>` — 17 stock effects (tonemap, vignette, lut, chromatic_aberration, color_adjust, tone_mono, crt, film_grain, dither, pixel_outline, fade, wipe_radial, dissolve, glitch, pixelate, fog, god_rays) ping-pong between `PostPing` / `PostPong` offscreen targets before the present blit. New `UniformOverrideBlock` component + `TweenChannel::UniformVec4Lane` / `UniformScalar` / `UniformInt` drive per-entity animation into the same 256-byte payload shared with the M32 MSDF outline/glow slot. Stock shaders live under `crates/tungsten-render/src/shaders/stock/` with MIT LYGIA-derived helpers; `assets/shaders/stock/` mirrors them for manifest-driven hot reload. New workspace `damage_flash` material + platformer ball-hit tween fires through the new `Sprite.material_id` path. New `example-04-shader-playground` crate exercises the 17-effect fixture under `TUNGSTEN_POST_STACK_FIXTURE`.
- `scripts/smoke-examples.sh` appends a `TUNGSTEN_POST_STACK_FIXTURE ∈ empty, all` matrix over `example-04-shader-playground`.

### Changed

- Workspace version bumped to `0.23.0`.
- `README.md`, `AGENTS.md`, `CLAUDE.md`, and `docs/plans/phase4.md` now reflect branch `0.23` with both M25 and M26 shipped; the detailed M26 plan moved to [`docs/plans/archive/phase4-milestone-26-materials-post-stack.md`](docs/plans/archive/phase4-milestone-26-materials-post-stack.md).
- `AGENTS.md` §Asset Rules lists the new `materials` manifest section and the vendored `assets/shaders/stock/` mirror rule.
- `DESIGN.md` §Status and §Hot Reload matrix: M26 row added; `shader` row widened to include material-pipeline rebuilds on shader reload.

### Fixed

- **M26 release-polish QA pass:** `MaterialUniformDefaults::to_override_block()` now builds its `UniformOverrideBlock` in one initializer, `PostStack::{as_slice, as_slice_mut}` are marked `#[must_use]`, and `UniformOverrideBlock` no longer exposes its reserved padding tail as a public field. This keeps `cargo clippy --workspace --all-targets -- -D warnings` green without weakening the lint surface.
- Release QA pass completed locally: `cargo fmt --all --check`, `cargo build --workspace`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `bash scripts/test-perf-capture.sh`, `WGPU_BACKEND=vulkan ./scripts/perf-capture.sh ecs-high-load 300 --telemetry-only`, and `WGPU_BACKEND=vulkan ./scripts/smoke-examples.sh` all passed.

## [0.22.0] - 2026-04-24

Summary: Phase 4 Milestone 25 — render foundation (offscreen `SceneTarget` with optional depth + MSAA, named/ordered pass list with an engine-internal present blit, manifest-tracked WGSL with body-edit hot reload, and opt-in GPU depth-test sprite path). Phase 4 scope is tracked in [`docs/plans/phase4.md`](docs/plans/archive/phase4.md).

### Added

- M25 render foundation (`D-057`): offscreen `SceneTarget` (color + optional depth + optional MSAA) driven by a named, ordered pass list (`scene` → `present`). The present pass blits `SceneColor` into the swapchain via an engine-internal `shaders/present_blit.wgsl` with exact-texel `textureLoad` so the default `msaa=1`, `depth_sort=cpu_stable` config stays byte-identical to the 0.21 baseline.
- M25 config knobs in `RenderConfig`: `msaa` (1 | 2 | 4 | 8, default 1), `depth_enabled` (default `true`), `depth_sort` (`cpu_stable` default, `gpu_depth` opt-in) with matching `TUNGSTEN_RENDER_MSAA`, `TUNGSTEN_RENDER_DEPTH_ENABLED`, `TUNGSTEN_RENDER_DEPTH_SORT` env overrides.
- M25 WGSL hot reload: shaders move into `assets/shaders/` under a manifest `shaders` section with a core-side `ShaderRegistry` + render-side `ShaderModuleCache`. Body edits hot-reload through the existing umbrella `notify` watcher after `wgpu::naga` parse + validation; the previous `ShaderModule` + live pipeline stay intact on any validation or rebuild failure.
- M25 GPU depth-test sprite path: `SpriteInstance` gains a `z_norm` field derived from deterministic `(z_order, Entity::id)` painter order; under `depth_sort = "gpu_depth"` the sprite pipeline attaches `Depth32Float` with `depth_compare = LessEqual` so the depth buffer reproduces the same visible order as the CPU-stable path.
- `scripts/smoke-examples.sh` appends a `{msaa ∈ 1, 4} × {depth_sort ∈ cpu_stable, gpu_depth}` matrix over `example-02-sprite-stress` via the new env overrides.

### Changed

- Workspace version bumped to `0.22.0`.
- `README.md`, `AGENTS.md`, `DESIGN.md`, `CLAUDE.md`, `docs/plans/phase4.md`, and `docs/plans/phase4-milestone-25-render-foundation.md` now reflect branch `0.22` as the active integration line.
- `AGENTS.md` §Asset Rules: shaders are now manifest-tracked with body-edit hot reload (`D-057`).
- `DESIGN.md` §Status + §Hot Reload matrix: `shader` row added, `SceneColor` format noted.
- `tungsten.json` `render` block documents the new `msaa` / `depth_enabled` / `depth_sort` defaults.
- `renderer.rs` is split: surface/present-mode helpers moved to `surface.rs`, frame timing types moved to `timing.rs`, and the main frame now loops over a `PassOrder` instead of a single inline `begin_render_pass`.
- `SpriteInstance` grew from 40 B to 48 B (+20%) to carry the new `z_norm: f32` and an explicit 4-byte `_pad` for 16-byte GPU alignment. The default-data path still writes `z_norm = 0.0` for callers that build instances by hand (`SpriteInstance::whole`, tilemap extract, custom example extracts).
- Screenshot path simplified: captures now read directly from `SceneColor` after the scene pass (single draw, no duplicate capture-only pass). Under `msaa > 1` the read picks up the resolved target. Baseline image-diff is still byte-stable for the default config.

### Fixed

- **Smoke-mode dt is now deterministic.** Under `TUNGSTEN_SMOKE_FRAMES`, `App::stage_delta_time` pins the per-frame `DeltaTime.dt` to `1/60 s` instead of reading wall-clock. Previously the visual-regression fixture run and a subsequent test re-run would integrate different `dt` values at frame N, so sprite positions (and therefore pixels) diverged across otherwise-identical runs. With the pin in place, smoke-mode captures are reproducible across build profiles and host load, which is what the `visual_regression` fixture requires. Outside smoke mode, dt continues to come from `Instant::now()` as before.
- **M25 QA pass:** four `GpuDepth` / MSAA bugs that would have reached 0.22 release without this sweep.
  - `depth_sort = gpu_depth` now forces the quad / debug-line / text pipelines to carry a matching read-only `DepthStencilState` (`Always` + no write). Previously they declared no depth state and wgpu rejected them the moment the pass attached `SceneDepth`.
  - `Renderer::new` now builds the sprite pipeline with the correct `depth_write` up front; the first frame under `gpu_depth` no longer boots a `depth: None` pipeline against a depth-attached pass.
  - `SceneColorMsaa` drops `COPY_SRC` + `TEXTURE_BINDING` from its usage flags — multisampled textures reject `COPY_SRC` in wgpu, and nothing reads from the MSAA color target directly (the present blit reads the resolved `SceneColor`).
  - `depth_sort = gpu_depth` + `depth_enabled = false` used to panic in the recorder (requested a depth target the pool never allocated). `Renderer::new` now logs and falls back to `cpu_stable` for that combination; `default_pass_order` takes `depth_enabled` so the depth attachment can never disagree with the pool.
- **Painter-order depth orientation:** `z_norm` now decreases along painter order (`(total-1-i)/total`) so `LessEqual` accepts later-drawn fragments as they overwrite earlier overlaps. The previous ascending formula silently culled every later-drawn sprite in overlapping stacks under `gpu_depth`.

## [0.21.0] - 2026-04-23

Summary: Phase 3 Milestone 24 — tween system (closed-enum easings, multi-channel tweens on one component, `TweenComplete` via `EventQueue`, scene-authored tweens, and a fade-on-state-transition demo in `03_scene_state`).

### Added

- **Tween primitives (`tungsten_core::tween`):** `Easing` (Linear/Quad/Cubic/Quart/Sine/Expo/Back/Bounce × In/Out/InOut; `Easing::apply(t)` pre-clamped `[0,1]` — Back/Bounce overshoot intentionally), `TweenChannel` (per-property track for `PositionX/Y`, `Rotation`, `ScaleX/Y`, `ColorR/G/B/A`), `TweenRepeat { Once, Loop, PingPong, Times(u32) }`, `TweenDirection`, `Tween { channels, easing, duration, elapsed, repeat, direction, completed_cycles, on_complete_tag, pending_remove }` with `Tween::new(duration, easing).with_channel().with_repeat().with_tag()` builders, `lerp_f32` / `lerp_u8` helpers, and `TweenComplete { entity, tag }`. Closed `enum` avoids a trait-object dependency per `D-054` / `D-015` rule 3.
- **Scene-authored tweens (`tungsten_core::assets::scene`):** `SceneEntry.tweens: Vec<SceneTween>` plus `SceneTween { duration, easing, repeat, tag, channels }`, `SceneTweenChannel` (tagged-union mirror of `TweenChannel`), and `SceneTweenRepeat` (`once | loop | ping_pong | { "times": n }`). `SceneData::load` runs `SceneTween::validate()` on every tween — non-finite / non-positive durations and empty channel lists are fatal via a new `SceneError::Validation` variant.
- **`tween_tick_system` (`tungsten::tweens`):** advances every `Tween` using `DeltaTime.dt`, writes interpolated `Transform` / `Sprite` fields in-place, and defers terminal completion through `EventQueue<TweenComplete>` + `CommandBuffer::remove_component::<Tween>`; `Once` / `Times(n)` emit exactly one `TweenComplete` and latch `pending_remove` so subsequent ticks cannot re-fire before the next frame-end flush; `Loop` rewinds silently, `PingPong` flips direction at each boundary.
- **Frame-order slot:** `App::render_frame_*` now runs `stage_tweens` between `stage_particles` and `stage_flush_commands`, so tween writes override particle writes on the same frame and `TweenComplete` enqueues before the event flush window rotates (D-039 / D-040).
- **`App::new` event registration:** `EventQueue<TweenComplete>` is pre-registered alongside `CollisionEvent`, `ParticleBurstEmitted`, and `ParticleSystemDrained`.
- **Scene spawn (`tungsten::asset_loader`):** `spawn_scene` inserts one `Tween` per entry; entries carrying more than one tween log `ERROR` and keep the first (D-055 archetypal one-component-per-type).
- **Example 03 fade transitions (`examples/03_scene_state`):** `scene.json` now ships `color_a 0 → 255 / cubic_out / 0.45s` fade-in tweens on five representative hub/ring sprites. `GameplayState::on_enter` spawns a full-viewport black `fade_overlay` that tweens `color_a 255 → 0`. Pressing `state_back` inserts a reverse `color_a → 255 / 0.35s / cubic_in` tween tagged `state_exit`; the new `handle_tween_complete_system` reads `EventQueue<TweenComplete>` and calls `StateStack::request_replace(MainMenuState)` only after the opaque frame arrives. A `PendingTransition` resource gates re-presses while the fade-out is in flight.
- **`tween_tick` bench (`crates/tungsten-core/benches/tween_tick.rs`):** 5 000 entities each carrying `Tween + Transform + Sprite` with two channels and `cubic_in_out` easing; one `criterion` iteration advances the inline equivalent of `tween_tick_system`. Baseline additive to the existing `particle_tick_5k` / `position_integration_50k` / `broadphase_rebuild_5k` / `action_map_dispatch` benches.
- **Integration tests (`crates/tungsten/src/tests/tweens.rs`):** `tween_once_completes_and_removes_component`, `tween_times_fires_once_after_n_cycles`, `tween_loop_never_completes`, `tween_pingpong_reverses_at_boundary`, `tween_position_and_color_together_at_u_half`, `tween_complete_carries_tag`, `tween_without_target_components_is_noop`, `scene_tween_spawns_component_through_command_buffer`. Core unit tests in `crates/tungsten-core/src/tests/tween.rs` cover every easing endpoint + known-sample values and `lerp_u8` clamp behavior. Scene tween parsing + validation covered in `crates/tungsten-core/src/tests/assets/scene.rs`.
- **Decision records:** `DECISIONS.md` adds `D-054` (closed-enum easings, no trait object, no dependency), `D-055` (single `Tween` component per entity with `Vec<TweenChannel>`), and `D-056` (`TweenComplete` routes through `EventQueue`, component removal through `CommandBuffer`). `docs/DECISION_INDEX.md` carries matching takeaways.

### Changed

- Workspace version bumped to `0.21.0`.
- `README.md`, `AGENTS.md`, `DESIGN.md`, `CLAUDE.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.21.0` / branch `0.21` release line, `M24` complete, and Phase 3 closeout.
- `docs/LLM_INDEX.md` gains a Tweens subsystem row and a "Change tween easing/channel behavior or scene-tween authoring" task row.
- `docs/plans/Phase3.md` marks `M24` as `complete` at `v0.21.0` / `2026-04-23`; the implementation plan is archived at `docs/plans/archive/phase3-milestone-24-plan.md`.
- `CLAUDE.md` Status line now reflects `0.21.0` on branch `0.21` with M24 shipped.
- Release QA pass completed locally: `cargo fmt --all`, `cargo test --workspace`, and `./scripts/smoke-examples.sh` all passed.

## [0.20.0] - 2026-04-20

Summary: Phase 3 Milestone 23 — particle system (ECS-native emitters with Arc-snapshot hot reload, per-emitter/global caps, burst/continuous/pulse modes, lifecycle events, and a platformer black-hole demo).

### Added

- **In-tree PRNG (`tungsten_core::rng`):** `Pcg32` (PCG32 XSH-RR, seeded via `Pcg32::seeded(u64)`, `next_u32`, `next_f32`, `range_f32`) plus a `splitmix64(u64) -> u64` helper and a `WorldRngSeed` resource that mints per-emitter seeds through SplitMix64 so emitters are decoupled from spawn order. No new dependency — `rand` / `getrandom` were both rejected under the three-rule acceptance test (`D-049`). Unit tests cover statistical sanity, deterministic replay, and SplitMix64 distribution.
- **Particle asset + registry (`tungsten_core::assets::particle`):** `AssetId<ParticleConfig>`, `Range`, `BlendMode { Alpha, Premultiplied }`, `EmissionKind { Burst { count, once }, Continuous { rate_hz }, Pulse { count_per_pulse, interval_sec, total_pulses } }`, `InitialVelocity { Cone, Radial, Vector }`, `Curve<V: Copy + Lerp>` with a piecewise-linear sampler, and `ParticleConfig` carrying `sprite / max_alive / seed / blend / emission / lifetime / initial_velocity / gravity / drag_per_sec / angular_velocity / start_scale / scale_over_life / color_over_life / alpha_over_life / tint`. `ParticleConfig::load(path)` parses JSON and runs `validate()` (checks ranges are min ≤ max, lifetimes positive, emission parameters non-negative, curves sorted and non-empty). `ParticleConfigRegistry` holds `Arc<ParticleConfig>` per id and exposes `register / replace / get / id_for_name / name_for_id / id_for_path / path_for_id`. `ParticleBudget { global_cap }` and `ParticleActive { count }` are engine-owned resources.
- **Manifest `particles` section (`tungsten_core::assets::manifest`):** `RawManifest` / `ResolvedManifest` gain `particles: HashMap<String, ParticleEntry { path }>`; `ResolvedManifest::load` resolves every `particles.*.path` relative to the manifest directory and reports `MissingParticleFile` when the sibling does not exist; `merge` treats duplicate particle IDs as fatal through the existing `DuplicateId` error. Three new unit tests cover the resolve + merge paths.
- **Particle components (`tungsten_core::components`):** `ParticleEmitter { config: AssetId<ParticleConfig>, seed_override: Option<u64> }`, `ParticleEmitterState { config_snapshot: Option<Arc<ParticleConfig>>, rng: Pcg32, elapsed, continuous_accum, pulse_timer, pulses_fired, active_count, drained, first_tick_done, drain_reported }`, and `Particle { config: Arc<ParticleConfig>, emitter: Option<Entity>, age, lifetime, velocity, angular_velocity, start_scale, base_rgba }`. `ParticleEmitter::new(id)` is the default constructor; `ParticleEmitterState::default()` constructs without a snapshot (resolved on first tick).
- **Particle systems (`tungsten::particles`):** three frame-order-hardened systems — `particle_count_refresh_system` walks live particles and rewrites each emitter's `active_count` + drain latch; `particle_emit_system` resolves the `Arc` snapshot on first tick (from `ParticleConfigRegistry` + `WorldRngSeed`), plans one frame's emission through `plan_emission` (Burst uses a one-shot latch, Continuous uses a rate-hz accumulator, Pulse fires at most one pulse per tick from a `pulse_timer`), clips against per-emitter `max_alive` and global `ParticleBudget.global_cap`, and spawns each particle via `CommandBuffer` (`Particle + Transform + Sprite + Visibility`); `particle_tick_system` ages every particle, integrates `(velocity + gravity * dt) * exp(-drag_per_sec * dt)`, samples `scale_over_life` / `color_over_life` / `alpha_over_life`, applies CPU-side `Premultiplied` RGB premultiply when requested, and despawns age-outs through the command buffer. Events: `ParticleBurstEmitted { emitter, count }` fires on every Burst/Pulse discrete spawn; `ParticleSystemDrained { emitter }` fires exactly once when a drained emitter's `active_count` reaches zero (latched via `drain_reported`). A `spawn_particle_via(world, buf, cfg, origin, rng)` helper is exposed for external callers.
- **Asset loader + hot reload (`tungsten::asset_loader`):** new `load_particles(manifest, world)` parses every `ResolvedParticle`, validates each config's `sprite` against the live `AssetRegistry`, and registers into `ParticleConfigRegistry`. `reload_particle(id, path, world)` parses, validates, and calls `ParticleConfigRegistry::replace`; parse errors and unknown-sprite references warn and retain the previous config (last-known-good per `D-031`). `load_all` runs particle loading after sprite loading so cross-references are verifiable. `HotReloadWatcher` `.json` dispatch tries `AnimationRegistry` first, then `ParticleConfigRegistry`.
- **App wiring (`tungsten::app`):** `App::new` inserts `ParticleConfigRegistry`, `ParticleActive`, `ParticleBudget`, and `WorldRngSeed` resources plus the `ParticleBurstEmitted` / `ParticleSystemDrained` event queues; the frame loop runs `particle_count_refresh_system → particle_emit_system → particle_tick_system` immediately after user systems and before the `CommandBuffer` flush, so spawned particles are visible to the extract path in the same frame.
- **Integration tests (`crates/tungsten/tests/particles.rs`):** six headless tests — `burst_once_emits_exactly_count_then_drains`, `continuous_rate_matches_expected_count` (60 ticks @ 100 Hz → 99–101 particles), `pulse_emits_fixed_pulses_then_drains` (exactly 3 pulses), `per_emitter_max_alive_clips_emissions` (1000 requested, 16 `max_alive` → 16), `global_budget_cap_clips_across_emitters` (cap 10, two emitters → ≤ 10), `hot_reload_snapshot_preserves_live_particles` (`Arc::as_ptr` unchanged after `replace`).
- **Particle tick bench (`crates/tungsten/benches/particle_tick.rs`):** `particle_tick_5k` measures ~657 µs per frame for 5000 live particles with gravity, drag, `scale_over_life`, `color_over_life`, and `alpha_over_life` all active (Ryzen 7 + RADV, release profile).
- **Platformer black-hole emitter:** `examples/01_platformer/assets/particles/black_hole.json` ships a `continuous { rate_hz: 160 }` emitter with premultiplied blend, `0.4–1.1 s` lifetime, `40–140` radial speed, `drag_per_sec = 1.2`, `±6 rad/s` angular velocity, `0.6–1.2` start scale, `scale_over_life` `[0→0, 0.15→1, 1→0]`, purple-to-magenta `color_over_life`, and matching `alpha_over_life`. A new `ex10_spark` 8×8 radial-falloff sprite backs the emitter. `spawn_black_hole_system` attaches `ParticleEmitter + ParticleEmitterState + Transform` to each black hole entity and updates the `Transform` position on every drag frame.
- **Decision records + archived plan:** `DECISIONS.md` gains `D-049` (in-tree PCG32 + SplitMix64), `D-050` (Arc snapshot semantics on hot reload), and `D-051` (entity-per-particle, no pool); `docs/DECISION_INDEX.md` carries the new takeaways; `docs/LLM_INDEX.md` adds a Particles subsystem row and a "Tune or add particle effects" task row; the implementation plan is archived at `docs/plans/archive/phase3-milestone-23-particle-system.md`.

### Changed

- Workspace version bumped to `0.20.0`.
- `README.md`, `AGENTS.md`, `DESIGN.md`, `CLAUDE.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.20.0` / M23 release line and the next-step `M24` planning state; `DESIGN.md` Non-Commitments drops the stale "Texture atlases / sprite sheet packing" bullet now covered by M22.

## [0.19.0] - 2026-04-20

Summary: Phase 3 Milestone 22 — sprite atlases (shelf-next-fit packer, per-filter pages, half-texel UV inset, renderer-minted texture handles, rebuild-on-growth hot reload), and release-line alignment.

### Added

- **CPU-side atlas packer (`tungsten_core::assets::atlas`):** new module `crates/tungsten-core/src/assets/atlas.rs` ships `UvRect { min, max }` (plus the `UvRect::FULL` constant), `PackInput { id, width, height }`, `PackedSprite { id, page, x, y, width, height }`, `AtlasPage { width, height }`, and `PackResult { pages, sprites }`. `pack_shelf(inputs, max_dim, padding)` sorts a stable copy by `(height desc, width desc, id asc)`, fills shelves inside the current page until either axis overflows `max_dim`, then opens a new power-of-two-sized page. Panics when a single sprite exceeds `max_dim - 2 * padding` on either axis. Unit tests cover empty input, single-sprite origin placement, shared-page packing, two-page overflow, oversize panic, and determinism.
- **Per-filter atlas registry (`tungsten::asset_loader`):** new `AtlasRegistry { nearest_pages, linear_pages, packed: HashMap<String, PackedSprite> }` resource partitions sprites by `FilterMode` and records each sprite's packed rect. `build_atlas_for_filter` packs one filter class, uploads every page through `Renderer::upload_texture`, and registers each sprite with a half-texel-inset `UvRect` so bilinear sampling cannot reach the transparent padding column. `load_sprites` logs `Packed N sprites → M atlas pages (X nearest + Y linear)` for every manifest load.
- **Renderer-minted texture handles (`tungsten_render::sprite`):** `SpritePipeline::allocate_texture_handle()` returns a monotonically increasing `TextureHandle`; `drop_texture(handle)` removes the `GpuTexture` pool entry on rebuild shrink; `upload_texture(handle, bytes, w, h, filter)` now takes the filter up front so the bind group bakes in the sampler and `SpritePipeline::draw` no longer switches samplers per batch. `write_subtexture(queue, handle, rgba, x, y, w, h)` supports in-place sub-region uploads. `Renderer::max_2d_texture_dimension()` exposes the backend's max page dimension clamped to 8192. A `SpriteInstance::whole()` constructor builds an instance with `uv_min = [0.0, 0.0]` / `uv_size = [1.0, 1.0]` for callers that want full-texture behaviour.
- **Per-instance UV slice on the GPU:** `SpriteInstance` gains `uv_min: [f32; 2]` at `@location(6)` and `uv_size: [f32; 2]` at `@location(7)`. `sprite.wgsl` computes `out.tex_coord = instance.inst_uv_min + vertex.uv * instance.inst_uv_size`, so one atlas texture serves many sprites within a single bind group.
- **Hot-reload rebuild-on-growth (`tungsten::asset_loader`):** `reload_sprite` takes the in-place fast path via `write_subtexture` when the new decode is `≤` the packed rect on both axes (leaving `SpriteAsset.uv` untouched); otherwise `rebuild_atlas_for_filter` re-reads every sprite in the affected filter class from disk, repacks, reuses old `TextureHandle`s 1:1, drops excess, and writes the new atlas bindings through `AssetRegistry::update_sprite_entry`. Decode errors anywhere in the rebuild partition abandon the rebuild and keep the previous atlas (last-known-good per `D-031`). Manifest additions run through the same rebuild path with placeholder (`atlas = TextureHandle(0)`, `uv = UvRect::FULL`) entries so the orphan case is bounded.
- **Atlas integration test:** `crates/tungsten/tests/atlas_integration.rs` asserts that two sprites sharing an atlas collapse to a single `SpriteBatch` with distinct `uv_min` slices, and that three sprites across two atlases produce two batches sized `2` and `1` through the default extract path.
- **Atlas pack bench baseline:** `atlas_pack_startup_200` ≈ `7.45 µs` on AMD Radeon 660M / RADV Vulkan — first recorded number on this machine; future runs guard the `≤20%` regression rule from `docs/plans/Phase3.md`.
- **Decision record + archived plan:** `DECISIONS.md` now includes `D-048` covering the six coupled M22 choices (shelf packer, per-filter pages, half-texel inset, rebuild-on-growth hot reload, renderer handle authority, manifest-addition path); the implementation plan is archived at `docs/plans/archive/phase3-milestone-22-sprite-atlases.md`; `docs/DECISION_INDEX.md` and `docs/LLM_INDEX.md` carry the new subsystem/task rows.

### Changed

- Workspace version bumped to `0.19.0`.
- **`AssetRegistry::register_sprite` signature (`tungsten_core::assets::registry`):** now takes `(id, filter, width, height, path, atlas: TextureHandle, uv: UvRect)` — the registry no longer mints handles, and every sprite carries its packed UV slice. `SpriteAsset` gains `atlas: TextureHandle` and `uv: UvRect` alongside the existing `filter / width / height / path`. `update_sprite_entry(id, atlas, uv, width, height)` replaces the M9-era `update_sprite_dimensions` path used by hot reload.
- **Batch key (`tungsten::sprite_extract`):** the default extract now groups by `(asset.atlas.0, asset.filter)` and emits one `SpriteInstance` per entity with `uv_min = asset.uv.min` and `uv_size = asset.uv.max - asset.uv.min`. Sprites that share an atlas page collapse into a single batch; `SpritePipeline::draw` warns and skips when the pool entry's filter disagrees with the batch's filter.
- **`SpriteInstance` size grew from 24 B to 40 B (+66%)** to carry the per-instance UV slice. `sprite_extract_batch_build_2k` measures pre-M22 ≈ `6.32 µs` vs. post-M22 ≈ `7.72 µs` (+22%). The bench pre-allocates 10 fixed batches and does not exercise batch collapse, so the synthetic regression is stride-dominated; the engineered-in wins (fewer bind-group switches, fewer live textures) land in the real-scene draw path.
- Image diff (Pillow per-pixel RGBA, tolerance `0`): `01_platformer`, `02_sprite_stress`, and `03_scene_state` are pixel-identical against the pre-M22 HEAD capture.
- `README.md`, `DESIGN.md`, `AGENTS.md`, `CLAUDE.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.19.0` / M22 release line and the next-step `M23` planning state.

## [0.18.0] - 2026-04-20

Summary: Phase 3 Milestone 21 — debug tooling (geometric overlays, text inspector, screenshot + image-diff), and release-line alignment.

### Added

- **Core debug primitives (`tungsten_core`):** `DebugDraw`, `DebugShape::{Aabb, Circle, Line}`, `DebugCommand`, and `DEFAULT_CIRCLE_SEGMENTS` ship as pure POD in `crates/tungsten-core/src/debug_draw.rs`. `Inspectable` (`crates/tungsten-core/src/inspect.rs`) is a trait with blanket impls for `Tag`, `Transform`, `Visibility`, `Position`, `Velocity`, and `Sprite`. `KeyCode::{F1, F2, F3}` are new variants and round-trip through the input bridge and `key_serde` tables.
- **Engine overlays (`tungsten`):** `PhysicsDebugOverlay` (`F1`), `SystemTimingOverlay` (`F2`, EWMA-smoothed per-system timings sourced from `FrameTimings`), and `InspectorState` (`F3`, LMB pick + registered `Inspectable` row renderers) ship as independent action-toggled resources; `App::register_inspectable::<T: Inspectable>(label)` wires new component types into the inspector.
- **Action-map defaults + `input.json` entries:** `engine_toggle_physics_debug` (`F1`), `engine_toggle_systems_overlay` (`F2`), `engine_toggle_inspector` (`F3`) merge into user input maps via `ActionMap::merged_with_defaults`.
- **Render seam (`tungsten_render`):** new `DebugLinePipeline` + `DebugLineInstance` draws oriented lines and circle polylines and borrows `QuadPipeline`'s camera bind group layout so only one `view_proj` uniform ships on the GPU. `Renderer::render_frame_full[_timed]` gain `debug_quads: &[QuadInstance]` and `debug_lines: &[DebugLineInstance]` parameters; AABB edges expand into four thin `QuadInstance`s drawn through the existing pipeline. `QuadPipeline::camera_bind_group_layout()` / `camera_bind_group()` are now public accessors.
- **Screenshot + visual-regression helpers (`tungsten_render`):** `Renderer::capture_frame(path)` renders into an offscreen `RENDER_ATTACHMENT | COPY_SRC` texture and encodes the readback via `image::save_buffer`; `image_diff::compare_png(lhs, rhs, tolerance)` returns a `DiffReport { width, height, max_delta, mean_delta, pixels_above_tolerance }`. Capture is armed via `TUNGSTEN_CAPTURE_FRAME=<n>` plus optional `TUNGSTEN_CAPTURE_PATH` / `TUNGSTEN_CAPTURE_RESOLUTION=<WxH>` and is off by default. An opt-in integration test (`examples/02_sprite_stress/tests/visual_regression.rs`) gated on `TUNGSTEN_VISUAL_REGRESSION=1` shells out to `example-02-sprite-stress` and diffs against the committed baseline.
- **GPU debug groups + explicit wgpu labels:** the encoder wraps each frame in `push_debug_group("tungsten_frame")`; the main pass opens named groups for `quads`, `sprites`, `debug_quads`, `debug_lines`, and `text`. Always-on, no feature gate; RenderDoc captures are self-describing.
- **Perf-capture scaffolding:** `examples/02_sprite_stress` parses `TUNGSTEN_OVERLAYS_ON=physics,systems,inspector` to flip overlay `.enabled` flags before `App::run`, so the overlays-on vs. overlays-off capture pair is driven purely from the command line. A perf-run skeleton lives at `perf-runs/M21-debug-tooling/README.md`.
- **Decision record + archived plan:** `DECISIONS.md` now includes `D-047`; the implementation plan is archived at `docs/plans/archive/phase3-milestone-21-debug-tooling.md`; `docs/DECISION_INDEX.md` and `docs/LLM_INDEX.md` carry the new subsystem/task rows.

### Changed

- Workspace version bumped to `0.18.0`.
- `App::new` now inserts `DebugDraw`, `PhysicsDebugOverlay`, `SystemTimingOverlay`, and `InspectorState` world resources; engine toggle systems (`__physics_debug_toggle`, `__systems_overlay_toggle`, `__inspector_toggle`, `__inspector_pick`) register at the head of the engine chain so they observe `just_pressed` before user systems. `physics_debug_emit_system` runs at the start of the extract stage before `DebugDraw::drain`, then commands are split into `Vec<QuadInstance>` (AABB edges) + `Vec<DebugLineInstance>` (lines / circle polylines) and passed through to `Renderer::render_frame_full[_timed]` alongside the existing quad / sprite / text channels.
- `example-01-platformer`'s header `Controls:` block documents the new `F1` / `F2` / `F3` overlays.
- `tungsten-render` gains `image = { workspace = true }` as a direct dependency (the workspace dep already existed for `asset_loader`); no new workspace dependency.
- `README.md`, `DESIGN.md`, `AGENTS.md`, `CLAUDE.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.18.0` / M21 release line and the next-step `M22` planning state.

## [0.17.0] - 2026-04-20

Summary: Phase 3 Milestone 20 — scene / state dispatcher, `scene.json` data-driven spawn path, and release-line alignment.

### Added

- **Scene / state system (`tungsten::state`):** `StateStack`, the `GameState` trait, `StateContext`, `StateId`, and a `SceneEntity { state_id }` marker now ship in the umbrella crate. A single engine-owned `state_dispatcher_system` drains deferred `request_push` / `request_pop` / `request_replace` requests each frame, fires the `on_pause` / `on_enter` / `on_exit` / `on_resume` matrix, auto-despawns scene-owned entities through `CommandBuffer` on exit, and mirrors the active state id into `HudActiveState` so the M18 `state` HUD row keeps rendering.
- **Scene data model (`tungsten_core::assets::scene`):** `SceneData`, `SceneEntry`, `SceneTransform`, `SceneSprite`, and `SceneError` define a minimal JSON schema that reuses the M15 `Transform` / `Sprite` / `Visibility` / `Tag` components. `SceneData::load` parses a `scene.json` file; `asset_loader::load_scene` and `asset_loader::spawn_scene` wrap the load + `CommandBuffer` spawn path so scenes land at the canonical frame boundary.
- **State-transition action defaults:** `ActionMap::default_map()` now ships `state_start` (`Enter`), `state_pause` (`KeyP`), and `state_back` (`Backspace`) so examples drive transitions without an edited `input.json`. `KeyCode::Backspace` and `KeyCode::KeyP` are new variants on the core-owned keyboard enum (and route through the input bridge + serde tables).
- **New example — `example-03-scene-state`:** end-to-end demo of the `MainMenu → Gameplay → Pause → Gameplay` flow. Gameplay entities come from `scene.json` via `spawn_scene` (25-entity constellation: pulsing hub + three counter-rotating orbital rings); Pause overlays Gameplay without tearing the scene down; the HUD `state` row mirrors the active state id.
- **Decision record + detailed plan:** `DECISIONS.md` now includes `D-046`; the implementation plan is archived at `docs/plans/archive/phase3-milestone-20-scene-state-system.md`; `docs/DECISION_INDEX.md` and `docs/LLM_INDEX.md` reflect the new subsystem.

### Changed

- Workspace version bumped to `0.17.0`.
- `App::new` now inserts `StateStack` and `HudActiveState` as world resources and registers `__state_dispatcher` immediately after `__display_input` so state transitions fire before user systems observe this frame's input.
- `README.md`, `DESIGN.md`, `AGENTS.md`, `CLAUDE.md`, `docs/LLM_INDEX.md`, `docs/DECISION_INDEX.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.17.0` / M20 release line and the next-step `M21` planning state.
- Release QA pass completed locally: `cargo fmt --all --check`, `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `bash scripts/test-perf-capture.sh`, and `WGPU_BACKEND=vulkan bash scripts/smoke-examples.sh` all passed (4/4 examples).

## [0.16.0] - 2026-04-19

Summary: Phase 3 Milestone 19 — input mapping, mouse support, runtime rebind persistence, and release-line alignment.

### Added

- **Core action map (`tungsten_core::input`):** `ActionMap`, `Binding`, and `ActionMapError` now ship as the core-owned boolean input binding surface. Actions resolve through keys, mouse buttons, or discrete wheel directions and are re-exported from both `tungsten_core` and `tungsten`.
- **Workspace-root `input.json`:** default bindings now live in a checked-in action-map file with hot reload, missing-file fallback, startup-fatal invalid JSON handling, and a runtime persist path that writes atomically back to disk.
- **Mouse input surface:** `InputState` now exposes current cursor position, per-frame cursor delta, wheel line delta, and wheel pixel delta; extra mouse buttons serialize as `button4`, `button5`, etc.
- **Engine-owned actions:** HUD toggle, vsync toggle, fullscreen toggle, and exit now route through action names (`engine_toggle_hud`, `engine_toggle_vsync`, `engine_toggle_fullscreen`, `engine_exit`) instead of hardcoded key branches.
- **Action-map micro-bench:** `crates/tungsten-core/benches/action_map_bench.rs` now records per-call keyboard and mouse dispatch costs. Current local medians: `action_map_is_pressed_key` ~`51.051 ns`, `action_map_just_pressed_key` ~`34.912 ns`, `action_map_is_pressed_mouse_button` ~`32.267 ns`, `action_map_just_pressed_scroll` ~`35.365 ns`.

### Changed

- Workspace version bumped to `0.16.0`.
- `example-01-platformer` now consumes gameplay input exclusively through action lookups, demonstrates mouse-button bindings (`LMB` jump, `RMB` music toggle, `MMB` stop-all) plus scroll zoom, and renders live cursor / wheel telemetry in the on-screen text.
- `docs/plans/Phase3.md`, `AGENTS.md`, `CLAUDE.md`, `README.md`, `DESIGN.md`, `docs/LLM_INDEX.md`, and `docs/DECISION_INDEX.md` now reflect the shipped M19 release line; the detailed plan moved to `docs/plans/archive/phase3-milestone-19-input-mapping.md`.
- Release QA pass completed locally: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo fmt --all --check`, `./scripts/smoke-examples.sh`, and `cargo bench -p tungsten-core --bench action_map_bench` all passed.

### Fixed

- **Reserved-key drift:** `F4`, `F9`, `F11`, and `Escape` now share the same action-map pipeline as gameplay bindings, removing the last hardcoded key checks from the shipped engine flow.
- **Mouse extra-button coverage:** the input bridge now preserves `winit` back/forward mouse buttons as rebindable extra-button IDs instead of collapsing them into an unusable fallback.
- **Action-map persistence coverage:** runtime rebinds can now round-trip back to `input.json` without discarding unrelated top-level fields when the existing file layout can be safely patched.

## [0.15.0] - 2026-04-18

Summary: Phase 3 Milestone 18 — runtime telemetry HUD, diagnostic counters, and release-line alignment.

### Added

- **Runtime telemetry HUD (`tungsten::debug_hud`):** `DebugHud`, `HudCorner`, `HudRow`, `HudActiveState`, `hud_toggle_system`, and built-in/custom row providers now ship in the umbrella crate. Built-in rows cover FPS/frame ms, camera state, display state, tagged player position/speed, live entity + sprite counts, and top-N slowest systems.
- **Diagnostic counters:** `tungsten::RenderCounts` mirrors per-frame entity and sprite counts into the `World`, while `tungsten_core::World::entity_count()` exposes the live ECS entity count in O(1).
- **HUD toggle + example wiring:** `KeyCode::F4` is now plumbed through the input bridge, `example-01-platformer` tags the player entity for HUD lookup, and the controls text documents the new developer HUD toggle.
- **Decision record + archived plan:** `DECISIONS.md` now includes `D-044`, the detailed M18 rollout plan now lives at `docs/plans/archive/phase3-milestone-18-runtime-telemetry-hud.md`, and the capture summary lives at `perf-runs/M18-hud/README.md`.

### Changed

- Workspace version bumped to `0.15.0`.
- `README.md`, `DESIGN.md`, `AGENTS.md`, `CLAUDE.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.15.0` / M18 release line and the next-step `M19` planning state.
- The shipped HUD defaults now favor readability in busy scenes: larger text, taller line spacing, and a throttled text refresh interval while the EWMA timing row keeps updating from frame telemetry.
- Release QA pass completed locally: `cargo fmt --all`, `cargo build --workspace`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`, `bash scripts/test-perf-capture.sh`, `WGPU_BACKEND=vulkan ./scripts/perf-capture.sh sprite-stress 300 --telemetry-only`, and `WGPU_BACKEND=vulkan ./scripts/smoke-examples.sh` all passed.

### Fixed

- **Perf-capture README quoting:** `scripts/perf-capture.sh` now escapes the literal `` `STRESS_SCENE` `` / `` `STRESS_COUNT` `` notes in its generated README so shell command substitution cannot corrupt the notes section.
- **Sprite-stress lint noise:** `example-02-sprite-stress` now uses `usize::div_ceil` for row count calculation and gates the `leader` field's dead-code allowance to non-test builds.

## [0.14.0] - 2026-04-17

Summary: Phase 3 Milestone 17 — display state/config, frame-boundary runtime display changes, and release-line alignment.

### Added

- **Display model (`tungsten_core::display`):** `DisplayState`, `DisplayConfig`, `DisplayMode`, `ScaleMode`, `Resolution`, and `DisplayValidationError` now ship as the core-owned display data/validation surface. The checked-in `tungsten.json` now includes a canonical `display` block while legacy `window.*` / `render.*` display inputs remain valid for M17 compatibility.
- **Single runtime display request path:** `tungsten::request_display_settings(&mut World, DisplayState)` validates requests up front, queues one pending change, and lets `App` apply fullscreen, resize, surface-pacing, and frame-cap deltas only at the top of `RedrawRequested`.
- **Display telemetry:** `tungsten::DisplayTelemetry` mirrors authoritative resolution, display mode, vsync intent, lower-case applied present-mode label, max-frame-latency hint, scale mode, and frame-rate cap back into the `World`.
- **Runtime display demo wiring:** `example-01-platformer` now exercises the runtime path directly: `F11` toggles borderless fullscreen and `F9` toggles `vsync` while re-running auto present-mode selection.
- **Decision record + archived plan:** `DECISIONS.md` now includes `D-043` for the single-file display config shape and frame-boundary apply rule, and the detailed M17 rollout plan now lives at `docs/plans/archive/phase3-milestone-17-display-state-config.md`.

### Changed

- Workspace version bumped to `0.14.0`.
- `README.md`, `DESIGN.md`, `AGENTS.md`, `CLAUDE.md`, `docs/plans/Phase3.md`, and `docs/perf/profiling-workflow.md` now reflect the shipped `0.14.0` / M17 release line and the `display.*` config surface.
- `example-02-sprite-stress` and `example-03-component-sprites` now express startup sizing through `config.display.resolution` instead of post-load legacy `config.window.*` mutations that are shadowed by the checked-in `display` block.
- `scripts/perf-capture.sh` help text now describes pacing overrides without pointing at superseded pre-M17 config wording.
- Release QA pass completed locally: `cargo fmt --all`, `cargo test --workspace`, and `./scripts/smoke-examples.sh` all passed.

### Fixed

- **Release metadata drift:** top-level docs, planning docs, and changelog entries now agree on branch `0.14`, workspace `0.14.0`, and M17 shipped state.
- **Example display override drift:** sprite-stress and component-sprites no longer rely on legacy startup window overrides that do not win over the resolved `display` block after `Config::load()`.
- **Config error masking:** `example-03-component-sprites` now propagates `Config::load` failures instead of silently falling back to defaults.

## [0.13.0] - 2026-04-17

Summary: Phase 3 Milestone 16 — shared camera module and authoritative camera flow.

### Added

- **Shared camera data model (`tungsten_core::camera`):** `CameraState { position, zoom, rotation }`, `CameraController`, `CameraMode`, and `CameraBounds` centralize camera ownership and follow behavior. The default camera still matches the pre-M10 top-left pixel-ortho matrix at `(0, 0)` / `zoom = 1.0`.
- **Shared camera update system:** `tungsten::camera_update_system` reads `CameraController`, `DeltaTime`, `WindowSize`, and a followed entity `Transform`, then writes the authoritative `CameraState` for the frame.
- **Controller features:** follow/free/scripted modes, dead-zone sizing, smoothing, bounds clamp, zoom multiplier, and deterministic shake fields (`shake_amplitude`, `shake_frequency_hz`, `shake_phase`).
- **Camera test coverage:** `crates/tungsten/tests/camera.rs` covers follow, bounds clamp, scripted zoom scaling, pre-M10 zero-rotation matrix parity, zoom-multiplier changes, and deterministic shake; `tungsten-core::camera` unit tests cover bounds math plus rotated visible-AABB over-coverage.

### Changed

- Workspace version bumped to `0.13.0`.
- `App::new` now inserts `CameraState` and `CameraController` resources by default alongside the existing runtime resources.
- `example-01-platformer` now configures player follow and map-bounds clamp through `CameraController`, recomputes base zoom from window height each frame, and runs `camera_update_system` after `sync_position_to_transform`.
- `extract_tilemaps` now culls through `CameraState::visible_world_aabb(...)`, so tile visibility follows the shared camera state and still over-covers safely when camera rotation is non-zero.
- `README.md`, `DESIGN.md`, `AGENTS.md`, `CLAUDE.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.13.0` / M16 release line.

### Fixed

- **Base-camera stability:** shared camera bookkeeping now avoids compounding `zoom_multiplier` or shake offsets when gameplay rewrites the base camera pose/zoom each frame before `camera_update_system` runs.

## [0.12.0] - 2026-04-16

Summary: Phase 3 Milestone 15 — canonical render components (`Transform`, `Sprite`, `Visibility`, `Tag`) and a default sprite-extract path that removes the need for per-example extract closures in the common case.

### Added

- **Render components (`tungsten_core::components`):** `Transform { position, rotation, scale }`, `Sprite { asset_id, color, z_order }`, `Visibility { visible }`, and `Tag { name }` ship as the baseline gameplay/render component types. Re-exported from `tungsten_core` for convenience.
- **One-way physics sync:** `tungsten_core::sync_position_to_transform` copies physics `Position.0` into `Transform.position` for every entity that carries both. Explicit, opt-in registration; there is no reverse sync (`D-033`).
- **Default sprite extract:** `tungsten::extract_sprites_default` iterates `Transform + Sprite + Visibility`, resolves each sprite against `AssetRegistry`, and builds per-`(texture, filter)` `SpriteBatch`es stably sorted by `z_order`. Installed automatically by `App::run` when no custom sprite extract is set. `Visibility` is required — no implicit fallback (`D-042`).
- **Per-instance rotation + tint on the GPU:** `SpriteInstance` now carries `rotation: f32` (radians, CCW, around the quad centre) and `color: [u8; 4]` (RGBA `Unorm8x4`). The WGSL pipeline rotates around centre and multiplies the sampled texel by the tint.
- **`KeyCode::KeyV`:** added for the new example's `Visibility` toggle demo.
- **Example `examples/03_component_sprites`:** renders rotating, pulsing, tint-cycling, and z-stacked sprites through the default extract path with no `set_extract_sprites` call. `V` toggles visibility on a tagged entity.
- **Bench `sprite_components_query3_2k`:** new ecs_bench entry that regression-tests `query3::<Transform, Sprite, Visibility>` over 2 000 matching entities spread across five archetypes.
- **DECISIONS.md D-042:** records the four coupled M15 choices — component ownership in `tungsten-core`, the one-way physics sync, the `SpriteInstance` layout change, and the `Visibility`-required default extract.

### Changed

- Workspace version bumped to `0.12.0`.
- `SpriteInstance` size grew from 16 bytes to 24 bytes; all in-tree call sites (`tilemap_extract`, `01_platformer`, `02_sprite_stress`, render bench) migrated in the same commit with no backwards-compat shim.
- `sprite.wgsl` now applies centre-origin rotation. When `rotation == 0.0`, `world_pos` reduces algebraically to the pre-M15 top-left-anchored expression so existing sprites render unchanged.
- `FilterMode` derives `Hash` so `(TextureHandle, FilterMode)` can key batch maps.
- `DESIGN.md`, `docs/LLM_INDEX.md`, and `docs/plans/Phase3.md` updated to reference the new component surface and default extract path.
- Release QA pass completed locally: `cargo fmt --all -- --check`, `cargo build --workspace`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`, `bash scripts/test-perf-capture.sh`, `./scripts/smoke-examples.sh`, `cargo bench -p tungsten-core --bench ecs_bench -- sprite_components_query3_2k`, and `cargo bench -p tungsten-render --bench render_bench -- sprite_extract_batch_build_2k` all passed. Current local bench medians: `sprite_components_query3_2k` ~`711 ns`, `sprite_extract_batch_build_2k` ~`5.79 us`.

### Fixed

- `SpritePipeline::draw` now advances its packed instance-buffer cursor even when a batch is skipped for a missing GPU texture, so later batches keep the correct instance slice instead of rendering misaligned sprite data.

## [0.11.0] - 2026-04-16

Summary: Phase 3 Milestone 14 — typed event queues and fixed-frame event flush.

### Added

- **Typed event buffering:** `tungsten_core::EventQueue<T>` adds a reusable two-window event resource with `send`, `iter`, `iter_current`, `flush`, `len`, `is_empty`, and `Default`.
- **App-level event registration:** `App::register_event::<T>()` inserts an `EventQueue<T>` resource and schedules its per-frame flush alongside the existing command-buffer lifecycle.
- **Event-queue benchmark:** `event_queue_flush_10_types` added to the `tungsten-core` ECS Criterion suite; current local result is ~2.44 us for 10 queue types with 100 events each.
- **DECISIONS.md D-040:** Records the two-window event design, frame-boundary flush order, startup-only registration contract, and initial benchmark result.

### Changed

- Workspace version bumped to `0.11.0`.
- `App` frame order is now explicit: run systems, flush command buffers, flush event queues, then hot reload, extract, and render.
- Physics collision signaling migrated from the bespoke `CollisionEvents` resource to `EventQueue<CollisionEvent>`.
- `example-01-platformer` now consumes collision contacts through `EventQueue<CollisionEvent>` for grounded detection and HUD contact counts.
- `README.md`, `DESIGN.md`, `CLAUDE.md`, `AGENTS.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.11.0` release line and Phase 3 M14 completion.
- Release QA pass completed locally: `cargo fmt --all`, `cargo test --workspace`, `./scripts/smoke-examples.sh`, and `cargo bench -p tungsten-core --bench ecs_bench -- event_queue_flush_10_types` all passed.

### Fixed

- **Release metadata drift:** top-level status docs and workspace version metadata now agree on the active `0.11.0` release line instead of mixing `0.10.0` and M14-complete language.

## [0.10.0] - 2026-04-15

Summary: Phase 3 Milestone 13 — command buffers and fixed-frame structural mutation flush.

### Added

- **Deferred ECS mutation path:** `tungsten_core::CommandBuffer` and `PendingEntity` provide queued `spawn`, `despawn`, `insert`, `insert_pending`, and `remove_component` operations without requiring structural mutation during system iteration.
- **`World::flush`:** New two-pass flush API resolves pending spawns first, then replays queued mutations in registration order with dead-entity guards for late inserts/despawns.
- **Flush telemetry:** `tungsten::FrameTimings` now records `flush_ms`, and `App` logs flush timing in `TUNGSTEN_PERF_LOG` output.
- **M13 ECS coverage:** New unit/integration tests cover command buffer queueing, pending-entity resolution, command ordering, dead-entity guards, and empty-buffer no-op behavior.
- **Command-buffer benchmark:** `command_buffer_flush_1k_spawns` added to `tungsten-core` Criterion benches; current local result is ~252 us for 1k spawns plus 2k deferred inserts.
- **Frame-pacing config knobs:** `render.present_mode` and `render.max_frame_latency` are now typed `tungsten.json` fields backed by `PresentModeConfig`.
- **Perf-capture parser regression test:** `scripts/test-perf-capture.sh` exercises metadata parsing plus nearest-rank `p50`/`p95`/`p99` calculations against a synthetic telemetry log.
- **DECISIONS.md D-039:** Records the resource-based command-buffer delivery model, two-pass flush design, and initial benchmark numbers.

### Changed

- Workspace version bumped to `0.10.0`.
- `App` now inserts a fresh `CommandBuffer` resource on startup and drains/replaces it once per frame between system execution and hot reload/extract.
- `tungsten-render` now resolves present mode through explicit precedence rules: concrete `render.present_mode` overrides `window.vsync`, unsupported concrete modes fail fast, and `render.max_frame_latency = 0` is rejected at renderer init.
- `scripts/perf-capture.sh` now records renderer backend/adapter/present-mode metadata as separate README rows and reports post-warm-up `p50`/`p95`/`p99` for total and acquire timing.
- `docs/perf/profiling-workflow.md`, `README.md`, `DESIGN.md`, `CLAUDE.md`, `AGENTS.md`, and `docs/plans/Phase3.md` now reflect the shipped `0.10.0` release line instead of a pre-release state.
- Release QA pass completed locally: `cargo fmt --all`, `cargo test --workspace`, `./scripts/smoke-examples.sh`, `cargo clippy --workspace --all-targets`, `bash scripts/test-perf-capture.sh`, the new `command_buffer_flush_1k_spawns` bench, and steady-state ECS regression benches all passed.

### Fixed

- **Perf metadata wording:** release docs now describe `max_frame_latency` as the requested `wgpu` hint rather than a backend-confirmed effective queue depth.
- **Sprite-stress capture note:** example docs now describe the checked-in default auto no-vsync path without implying that the example hard-overrides `render.present_mode` from `tungsten.json`.

## [0.9.0] - 2026-04-15

Summary: Phase 3 Milestone 12 — performance baseline, telemetry, and profiling harness.

### Added

- **CPU frame telemetry:** `tungsten::FrameTimings` resource now records per-frame stage timings (`update`, `extract`, `render`, `audio`, `hot_reload`, `total`) plus a per-system timing breakdown. The render stage is also split into `render_acquire`, `render_encode`, and `render_submit_present` for finer profiling. `App::add_system_named()` allows stable system labels for diagnostics while preserving existing unnamed-system registration.
- **GPU timing diagnostics:** `tungsten_render::GpuFrameTimings` and `Renderer::render_frame_full_timed()` add an opt-in timestamp-query path for render-pass GPU timing. Backend, adapter, chosen present mode, and max-frame-latency metadata are exposed for downstream tooling and HUD work.
- **Benchmark suite expansion:** `tungsten-core` now ships `physics_bench` alongside the existing ECS benchmarks, and `tungsten-render` now has a Criterion-backed `render_bench` target for CPU-side render-data construction costs.
- **`example-02-sprite-stress`:** Canonical 2k-sprite stress scene for repeatable perf captures. Uses a startup-uploaded placeholder texture, named systems, and periodic telemetry logging.
- **Profiling workflow docs:** `docs/perf/profiling-workflow.md` documents canonical capture rules, backend overrides, manual profiling commands, RenderDoc workflow, and perf budgets.
- **Automated capture script:** `scripts/perf-capture.sh` builds a release binary with frame pointers, captures engine telemetry and GPU timing logs, and integrates optional `cargo flamegraph`, `perf stat`, and `perf record` runs into one timestamped output directory.
- **`perf-runs/.gitkeep`:** Placeholder directory for local machine-specific baseline captures.
- **DECISIONS.md D-037 / D-038:** Render-side Criterion rationale and the inline `Instant`-based telemetry decision are now recorded.

### Changed

- Workspace version bumped to `0.9.0`.
- `README.md`, `DESIGN.md`, `AGENTS.md`, `CLAUDE.md`, and `docs/LLM_INDEX.md` now reflect that Phase 3 M12 is complete and point to the new perf tooling/docs.
- `scripts/perf-capture.sh` bounds flamegraph capture with `TUNGSTEN_SMOKE_FRAMES`, matching the rest of the scripted capture flow.
- Engine defaults now ship with `vsync = false`, and the renderer prefers lower-latency no-vsync present modes plus a 1-frame latency hint when the backend supports them.
- Release QA pass completed locally: `cargo test --workspace`, `cargo clippy --workspace --all-targets`, all three benchmark targets, `./scripts/smoke-examples.sh`, and short release perf sanity runs all passed.

## [0.8.0-alpha] - 2026-04-15

Summary: Phase 2 integration — comprehensive platformer demo, example consolidation, and Phase 3 planning.

### Added

- **`example-01-platformer` (comprehensive demo):** Single example that exercises every Phase 2 engine feature in one scene: ECS, physics (AABB player + bouncing circles + tilemap collision), sprites, walk-cycle animation, audio (one-shot SFX, looping music, volume levels), HUD text, camera follow with zoom (= / −), keyboard input, and hot reload. Supersedes and retires the ten separate milestone examples.
- **`KeyCode::Equal` / `KeyCode::Minus`:** New key code variants to support zoom-in / zoom-out input.
- **`docs/plans/Phase3.md`:** Execution plan for M13–M21: command buffers, event queues, transform/render components, input mapping, scene/state system, sprite atlases, debug tooling, particle system, and tween system.

### Changed

- Workspace version bumped to `0.8.0-alpha`.
- Previous milestone examples (`01_window` through `10_platformer`) removed; their feature coverage is consolidated into `01_platformer`.
- `PHASE2.md` archived to `docs/plans/archive/phase2.md`.

### Fixed

- **First-frame dt spike:** `App` now stamps `last_frame` after the startup callback completes rather than before. Asset-load time no longer registers as game time, preventing fast-moving physics bodies from tunneling through thin geometry on the very first frame.
- **Walk animation frame timing:** `walk_2` frame duration corrected from 1500 ms to 150 ms (copy-paste typo in the original JSON).

## [0.7.0-alpha] - 2026-04-14

Summary: Phase 2 Milestone 12 — Archetypal ECS rewrite.

### Added

- **Archetypal storage engine:** Replaced naive `HashMap<TypeId, HashMap<EntityId, Box<dyn Any>>>` with a proper archetype table. Components of the same type within an archetype are stored in a contiguous `TypedVec<T>` column. Query iteration is now cache-friendly across homogeneous entity sets.
- **Archetype graph:** Lazy-cached add/remove edges between archetypes. First transition builds the edge; subsequent transitions follow the cached pointer in O(1).
- **Generational entity IDs:** Entity handles now carry a generation counter. Stale handles to recycled slots are detected and rejected.
- **Multi-component queries:** `query2` / `query2_entities` / `query3` / `query3_entities` iterate over all archetypes that contain the requested component set, yielding contiguous slices per archetype.
- **Criterion benchmark suite:** Benchmarks on ≥10 000 entities with 3+ component types. Results: ~6× improvement on single-type queries; ~200× on multi-component queries vs. the M2 baseline.
- **DECISIONS.md D-036:** Decision to proceed with the rewrite (cites D-030 "skip if naive suffices"), storage design rationale, and benchmark results.

### Changed

- Workspace version bumped to `0.7.0-alpha`.
- All 10 existing examples compile and smoke-test clean without API changes — the `World` public surface is unchanged.
- PHASE2.md: M12 marked complete.

### Fixed

- **Sound path canonicalization:** `ResolvedManifest::load` now canonicalizes resolved sound asset paths, consistent with sprites, animations, fonts, and tilemaps.
- **Window creation error handling:** `App::resumed` now logs and calls `event_loop.exit()` on window creation failure instead of panicking — consistent with the existing renderer initialization failure path.
- **ECS clippy polish:** `Archetype::move_components_to` uses `entry().or_insert_with()` (avoids double lookup); `split_two_mut` parameter narrowed from `&mut Vec<Archetype>` to `&mut [Archetype]`.
- **Stale doc comment in tilemap extract:** comment updated to reflect that M11 ships as `physics_step` reading collision layers directly.

## [0.6.0-alpha] - 2026-04-14

Summary: Phase 2 Milestone 11 — 2D Physics.

### Added

- **`tungsten-core::physics` module:** Hand-rolled 2D collision subsystem. Exports `Position`, `Velocity`, `Collider`, `RigidBody`, `Shape { Aabb, Circle }`, `BodyKind { Static, Dynamic }`, plus `PhysicsConfig` and `CollisionEvents` resources. No external physics crate — `rapier2d`/`box2d`/`parry2d` all rejected (see D-033).
- **Narrow-phase shape tests:** `aabb_vs_aabb`, `circle_vs_circle`, `aabb_vs_circle` in `physics::collision`. Each returns `Option<Contact { normal, penetration }>` with a consistent convention: `normal` points from `a` into `b`'s free space (the direction `a` should move to escape). MTV on the axis of minimum overlap for AABB, closest-point test for AABB/circle, distance check for circle/circle. No SAT — AABB axes are world-aligned and circles need no SAT; the generalization is documented as a learning note.
- **Uniform-grid broad-phase:** `SpatialGrid` (`HashMap<IVec2, Vec<ProxyId>>`) keyed on `floor(pos / cell_size)`. Cell size is tunable via `PhysicsConfig::broadphase_cell_size` (default 32.0 px). Rebuilt from scratch each physics substep — no incremental state.
- **`physics_step` system:** Registered by the user via `app.add_system(physics_step)`. Per substep: integrate (`position += velocity * dt`, `velocity += gravity * dt`), gather entity proxies + transient tilemap-tile proxies, broad-phase, narrow-phase with MTV resolution split along inverse-mass ratio, velocity impulse `j = -(1+e)·(v·n)/Σ(1/m)`, collision events pushed into `CollisionEvents`. Substep count = `ceil(max_dynamic_speed * dt / min_half_extent)` capped at `PhysicsConfig::max_substeps` (default 8) — guards against tunneling without swept CCD.
- **Tilemap collision layers:** The step walks every `TilemapInstance` and emits one static AABB per non-negative tile on any `LayerKind::Collision` layer, fresh each substep. Hot-reloaded collision layers take effect on the next frame with zero extra machinery. `CollisionEvent.b = None` marks tile contacts.
- **`PhysicsConfig` resource:** `broadphase_cell_size`, `max_substeps`, `gravity` (default `Vec2::ZERO` so top-down games cost nothing). Auto-inserted by `App::new`; games override before `app.run()`.
- **`CollisionEvents` resource:** Per-frame event stream populated each step. Game code reads `events` for ground detection, triggers, damage, etc. `CollisionEvent { a: Entity, b: Option<Entity>, normal, penetration }`.
- **`example-10-platformer`:** Side-scrolling platformer with a player AABB driven by A/D + Space, three bouncing circles at restitution 0.85, gravity override (`Vec2::new(0.0, 900.0)`), a 48×18 tilemap with ground/platforms/walls on a `LayerKind::Collision` layer, grounded detection via `CollisionEvents` scan (`normal.y < -0.5`), and a camera that follows the player horizontally clamped to level bounds. Exercises AABB↔AABB, circle↔circle, AABB↔circle, dynamic↔tilemap-static, event consumption by game code, and non-zero gravity in one scene.
- **DECISIONS.md D-033:** Hand-rolled physics, uniform spatial grid broad-phase, AABB+circle only, library-level `Position`/`Velocity` placement, transient tilemap colliders.

### Changed

- Workspace version bumped to `0.6.0-alpha`.
- `App::new` inserts `PhysicsConfig` and `CollisionEvents` resources alongside the existing resource set.
- `aabb_vs_circle` normal convention fixed to match `aabb_vs_aabb` and `circle_vs_circle` — normal now consistently points from `a` into `b`'s free space across all three helpers.
- PHASE2.md: M11 marked complete.

## [0.5.0-alpha] - 2026-04-13

Summary: Phase 2 Milestone 10 — Tilemaps.

### Added

- **Tilemap data types:** `TilemapData`, `TilemapLayer`, `LayerKind { Render, Collision }`, `TileIndex` (alias for `i32`), and `EMPTY_TILE = -1` sentinel in `tungsten-core`. Custom `.tmj` JSON format (tilemap JSON) with `tile_width`, `tile_height`, `width`, `height`, `tileset: Vec<String>`, and `layers: [{name, kind, tiles}]`. Flat row-major `tiles` array with `-1` as the empty-tile marker; non-empty indices look up into `tileset` (D-010 precedent).
- **`TilemapRegistry` resource:** String-ID → `TilemapData` lookup mirroring `AnimationRegistry`, with path-indexed hot-reload lookup (`insert_with_path`, `id_for_path`, `ids`).
- **`TilemapInstance` component:** Plain-data ECS component (`id: String`, `origin: Vec2`) placed on an entity to draw a tilemap at a world position. Multiple instances are supported.
- **`Camera2D` resource:** World-space `position` (top-left) and `zoom`, with a `view_projection(viewport_w, viewport_h) -> Mat4` method. The default (position zero, zoom 1.0) produces the exact same matrix the sprite pipeline built before M10, so examples 01–08 are pixel-identical.
- **Camera-aware pipelines:** `SpritePipeline::update_camera` and `QuadPipeline::update_camera` now take a view-projection `&Mat4` directly; the ortho is computed by the umbrella crate from the `Camera2D` resource each frame. Text is deliberately *not* transformed by the camera — HUD/UI remains screen-space (glyphon owns its own viewport).
- **Manifest tilemaps section:** `assets/manifest.json` gains a `tilemaps` section, with the same fatal missing-file and duplicate-ID checks as sprites/fonts/sounds/animations. `ManifestError::MissingTilemapFile` added.
- **`extract_tilemaps(&World) -> Vec<SpriteBatch>`:** Free function in the umbrella crate that walks every `TilemapInstance`, computes the visible world-AABB from `Camera2D` + `WindowSize`, clips to the tile grid (this is the culling), and batches tiles per texture handle per layer. Returned in layer order so draw order is preserved. Callers concatenate it with their own sprite extract inside `set_extract_sprites` — flat API, caller controls ordering (behind or in front of entity sprites).
- **Tilemap hot reload:** Editing a `.tmj` file re-parses it and replaces the entry in `TilemapRegistry` live. Tileset sprite IDs are revalidated on every reload; a bad reference logs an error and keeps the stale data rather than crashing. Manifest hot reload handles added/removed tilemap entries the same way it already handles sprites/animations/fonts.
- **`example-09-tilemap`:** 48×30 two-render-layer tilemap (ground + decorations) with a non-rendering `collision` layer (M11 seam, accepted by the loader but skipped by extract). WASD/arrows pan a `Camera2D` at 280 px/sec clamped to map bounds. HUD text stays screen-space while the world scrolls. Edit `assets/tilemaps/demo.tmj` live and changes apply within a frame.
- **DECISIONS.md D-032:** `.tmj` extension picked for hot-reload watcher dispatch, tilemaps reuse sprite pipeline, Camera2D default preserves pre-M10 behavior.

### Changed

- Workspace version bumped to `0.5.0-alpha`.
- `Renderer::render_frame_full` now takes `&Mat4` view-projection as its first parameter.
- `SpritePipeline::update_camera` / `QuadPipeline::update_camera` take `&Mat4` instead of `(width, height)`.
- `App::new` inserts `Camera2D` and `TilemapRegistry` resources alongside the existing asset/animation/font/sound registries.
- PHASE2.md: M10 marked complete.
- CLAUDE.md: status line updated to Phase 2 through M10 complete, branch `0.5`.

## [0.4.0-alpha] - 2026-04-13

Summary: Phase 2 Milestone 9 — Hot Reload.

### Added

- **Hot reload watcher:** `HotReloadWatcher` uses `notify` v6 (`RecommendedWatcher`) to watch the `assets/` directory on a background thread. Events cross to the main thread via `std::sync::mpsc` only — no `Arc<Mutex>`, no async (D-031).
- **50ms debounce:** Events are coalesced per path; a path is only dispatched to the reload handler after no new events have arrived for 50ms. Collapses editor double-writes into a single reload per save.
- **Sprite hot reload:** Editing a PNG re-uploads the decoded RGBA bitmap behind the same `TextureHandle`. If dimensions change the old `wgpu::Texture` is replaced in-place (deferred GPU destruction). No restart needed.
- **Animation hot reload:** Editing an animation JSON file reparses the data and replaces the entry in `AnimationRegistry` live. Running `AnimationState` components pick up the new frame timings on the next advance.
- **Font hot reload:** Editing a TTF/OTF removes the old `fontdb` face IDs, trims the glyph atlas, and re-registers the new bytes — text using that font updates within a few frames.
- **Manifest hot reload:** Adding entries to `assets/manifest.json` while running loads new sprites, animations, and fonts immediately. Removed entries log a warning and stay stale (no crash). Duplicate IDs log an error and are skipped.
- **`App::enable_hot_reload(assets_dir, manifest_path)`:** Opt-in per example. Has no effect if the watcher fails to start (the error is logged and the engine continues without hot reload).
- **`FontRegistry` resource:** New resource in `tungsten-core` tracking path→font ID for hot-reload reverse lookup. Inserted by `load_fonts`.
- **`AnimationRegistry` path index:** Added `insert_with_path`, `id_for_path`, `ids()` to `AnimationRegistry`.
- **`AssetRegistry` path index:** Added `path` field to `SpriteAsset`, `path_to_sprite_id` reverse map, `sprite_id_for_path`, `update_sprite_dimensions`.
- **`example-08-hot-reload`:** Demonstrates all three live asset types — a static sprite, a walk-cycle animation, and an instruction text label. Edit any of the watched files while the example is running; no restart needed.
- **DECISIONS.md D-031:** `notify` v6 rationale under D-015 rule 1.

### Changed

- Workspace version bumped to `0.4.0-alpha`.
- `load_fonts` now takes `world: &mut World` to insert the `FontRegistry` resource.
- `register_sprite` now takes a `path: PathBuf` parameter (stored for hot-reload reverse lookup).
- AGENTS.md, CLAUDE.md, DESIGN.md: status updated to M9 complete, M10 tilemaps next.
- PHASE2.md: M7/M8 condensed; M9 marked complete with all acceptance criteria checked.

## [0.3.0-alpha] - 2026-04-13

Summary: Phase 2 Milestone 8 — Audio.

### Added

- **Audio subsystem:** `cpal` output device init with a hand-rolled mixer running on a dedicated callback thread. Game code writes to `AudioCommands` resource; the audio thread drains it each callback. No async runtime (D-027, D-029).
- **Sound decoding:** `symphonia` decodes OGG/WAV/MP3/AAC files eagerly at startup into `SoundData` (f32 PCM). Linear interpolation resampling and mono→stereo upmix happen at decode time, so the mixer callback stays simple (D-028).
- **Sound manifest section:** `assets/manifest.json` extended with a `sounds` section (`looping`, `volume` fields). Sounds are loaded by string ID — consistent with the sprite/animation/font registry pattern.
- **Audio registry:** `SoundRegistry` resource maps string IDs → `AudioHandle(u32)` and stores manifest-declared default volume and looping per handle (`get_volume()`, `get_looping()`). `AudioHandle` is opaque and cheap to copy.
- **`AudioCommands` resource:** `play()`, `play_looping()`, `play_with()`, `stop()`, `stop_all()`, `set_master_volume()` — synchronous API from any system.
- **`AudioSystem` integration in `App`:** Initialized after the startup callback (so sounds are decoded first). Non-fatal if no audio device is available (logs a warning and continues).
- **`KeyCode` variants:** Added `KeyM`, `Digit1`, `Digit2`, `Digit3` to the engine key enum and input bridge.
- **`exit_on_escape` on `App`:** `set_exit_on_escape(false)` lets game code claim the Escape key for pause menus.
- **`assets/sounds/`:** `sfx_blip.ogg` (short one-shot blip) and `music_main.ogg` (30-second looping tone).
- **`example-07-audio`:** Demonstrates one-shot SFX (Space), looping music toggle (M), master volume levels (1/2/3), and stop-all (S), with live status text using M7 fonts.
- **Asset smoke test** (`crates/tungsten/tests/asset_smoke.rs`): headless integration test that loads the workspace manifest, decodes all animations and sounds, and runs as part of `cargo test --workspace` — catches codec/format bugs before example runtime.
- **DECISIONS.md D-027–D-030:** `cpal`, `symphonia`, hand-rolled mixer, and M12 conditional framing.

### Changed

- Workspace version bumped to `0.3.0-alpha`.
- AGENTS.md: structured AI session workflow (startup checklist, session types, principles checklist); font family directory exception documented.
- DESIGN.md: audio architecture section, resolved Phase 2 gating questions table.
- PHASE2.md: M8 complete, M12 conditional on ECS pain.
- CLAUDE.md: current status updated to M8 complete; font family exception documented.

### Fixed

- **OGG Vorbis playback:** Added `vorbis` feature to the `symphonia` workspace dependency. The `ogg` feature only enables the container demuxer; `vorbis` is the required codec. Without it, any OGG file panicked at runtime with "unsupported codec".
- **Manifest sound defaults ignored:** `SoundRegistry::register()` now accepts `volume` and `looping` and stores them per handle. `load_sounds()` passes the manifest-declared values. Previously the `volume` and `looping` fields in the manifest `sounds` section were parsed but silently dropped, so all sounds played at volume 1.0 regardless of their manifest entries.
- **`example-07-audio` volume mixing:** The example now issues `play_with(handle, manifest_volume, looping)` and relies on `set_master_volume` for global scaling, rather than incorrectly passing the master volume as the per-sound volume.

## [0.2.0-alpha.0] - 2026-04-12

Summary: Phase 2 Milestone 7 — Text rendering.

### Added

- **Text rendering pipeline:** GPU text rendering via `glyphon` (built on `cosmic-text` + `swash`), integrated alongside the existing quad and sprite pipelines in `tungsten-render` (D-026).
- **Font manifest section:** `assets/manifest.json` extended with a `fonts` section. Fonts are loaded by string ID, never by file path — consistent with the sprite/animation registry pattern.
- **Font loading:** TTF/OTF files decoded and registered at startup. Three font families staged in `assets/fonts/`: Inter (sans), Source Serif 4 (serif), JetBrains Mono (mono).
- **Text extraction API:** `ExtractTextFn` added to `App`; `TextSection` type in `tungsten-render` for specifying text content, position, font ID, size, and color. The renderer resolves font IDs at draw time via an internal atlas.
- **`example-06-text`:** Demonstrates multi-font text rendering, labels at fixed positions, and a live FPS overlay using the debug text path.
- **DECISIONS.md D-026:** Rationale for `glyphon`/`cosmic-text` under D-015 rule 2.

## [0.1.0-alpha] - 2026-04-12

Summary: Phase 1 complete (milestones M0 through M6).

### Added

- **Workspace scaffold:** Three-crate Cargo workspace (`tungsten-core`, `tungsten-render`, `tungsten`) with pinned dependencies and `rust-toolchain.toml`.
- **Hand-rolled ECS:** `World` with entity lifecycle, type-erased component storage, singleton resources, and typed queries (`query`, `query_entities`). Panic on programmer error, `Option` on runtime lookups (D-022).
- **wgpu renderer:** GPU initialization, surface management, window resizing, and a clear-color render pass. Shaders embedded via `include_str!` from `.wgsl` files (D-023).
- **Colored-quad pipeline:** Instanced rendering of axis-aligned colored rectangles with an orthographic camera.
- **Textured-sprite pipeline:** Instanced sprite rendering with per-sprite nearest/linear filter modes (D-011), a GPU texture pool keyed by opaque `TextureHandle`s (D-016), and alpha blending.
- **Data-driven config:** `tungsten.json` loaded at startup via `serde_json`, with sensible defaults when the file is missing (D-008).
- **Manifest-driven asset loading:** `assets/manifest.json` registers sprites and animations by string ID. Paths resolve relative to the manifest. Multiple manifests compose by extension with fatal duplicate-ID checks (D-017). Validation catches missing files and unresolved sprite references at load time (D-009).
- **Frame-based animation:** Custom JSON animation format with per-frame sprite IDs and durations (D-010). `AnimationState` component advances frames, supports looping and one-shot playback, and guards against zero-duration infinite loops.
- **Edge-triggered input:** Keyboard and mouse input with `is_pressed`, `just_pressed`, and `just_released` semantics. Engine-specific key/button enums decoupled from `winit` via an input bridge.
- **Frame timing:** `DeltaTime` resource updated each frame.
- **Five examples:** `01_window` (clear screen), `02_ecs` (stdout ECS demo), `03_dots` (bouncing quads with keyboard/mouse input), `04_sprites` (textured sprites from manifest), `05_animation` (looping walk cycle).
- **MIT license.**
