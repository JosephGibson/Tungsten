# Sexton's grey-box kit: causes, the player's use, tiles that persist (`sexton` step 2) — draft

- **status:** draft
- **goal:** Land the roadmap's Step 2 in `tungsten-kit`, each item test-first with kit tests and recipes in two genres, so the grey box (Steps 3–5) stands on kit parts: (1) a player's use of a smart object's advert runs it as a mind's use does, its stock, its `using` status and its `work`, ended at the place's release (SX16); (2) a `BandCrossed` event when a dynamic stat's or a sim status's band is entered or left, for every holder, with its world time and the lines that moved it, raised in live play and kept from a skip, in time order, for the next step (SX22); (3) a public `Witnessed` event, the witness, the act, the actor, seen or told, the game and world times (SX35's first half); (4) conditions on the clock's phase, day and hour and on a world or space stat, with public `world_stat` and `world_tags` (SX24, SX41; EV-84 and EV-86's public reads); (5) an unloaded room's tile statuses and waiting reverts kept by area and put back at its entry, the open P2's fix, and a public build and iteration on `TileStatuses` (SX30); one decision recording the five.
- **non-goals:**
  - Game code: `examples/04_sexton` does not move. Steps 3–5 use these parts; their plans say how.
  - The rest of EV-86 (a mind's context and the holder-side factor reads taking the world's tags): `ai/mind.rs` and `damage/effects.rs` are outside the roadmap's Step 2 files, the change moves rpg's and top_down's choices and digests, and the grey box needs neither. EV-86's Later line keeps that half.
  - SX35's second half (a public `tell`, a teller on the record, the cap and keep time as `relations` fields, saved records): Step 11's.
  - The P3 epoch row (`docs/known-issues.md:79`), the relations restore-hook row (`:25`), the forced-change log's rows 1 and 2 (the areas driver's `current`, the carried remains: Step 4's), the advert queue (EV-85).
  - World time for a kept tile status: kept statuses and reverts wait with their clocks stopped until their room's next entry. The district's truth in world time is the game's (the roadmap's §2.1).
  - Saving unsent crossings: a capture between a skip and the next step keeps the crossings' results (bands, tags, lines), not their events.
  - Crossing events for a combat status's bands (an effect with a `decay`, not run by the sim).
  - Perf sittings: no row's workload changes (`D-226`); 02's guards are the perf checks.
- **files to touch:**
  - Step 1: `crates/tungsten-kit/src/ai/smart.rs`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/smart.rs`; `crates/tungsten/src/tests/kit_recipes/{sim.rs,rpg.rs}`; `crates/tungsten/tests/fixtures/kit/rpg/{manifest.json,prefabs/tap.json,data/stats/tap.json}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `api/tungsten-kit.txt`; `docs/getting-started.md`; this plan.
  - Step 2: `crates/tungsten-kit/src/sim/{pass.rs,skip.rs,mod.rs,activity.rs}`, `crates/tungsten-kit/src/damage/effects.rs` (`sim_reach`, `end_sim_status`), `crates/tungsten-kit/src/tests/{sim_pass.rs,sim_skip.rs}`; `crates/tungsten/src/tests/kit_recipes/{sim.rs,top_down.rs}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `api/tungsten-kit.txt`; `docs/getting-started.md`; this plan.
  - Step 3: `crates/tungsten-kit/src/ai/{acts.rs,relations.rs}`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/acts.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg.rs,top_down.rs}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/02_bench/src/tests/guards/encounters.json`; `api/tungsten-kit.txt`; `docs/getting-started.md`; this plan.
  - Step 4: `crates/tungsten-kit/src/story/condition.rs`, `crates/tungsten-kit/src/sim/{weather.rs,pass.rs,mod.rs}`, `crates/tungsten-kit/src/tests/{condition.rs,describe.rs,sim_weather.rs}`; `crates/tungsten/src/tests/kit_recipes/{sim.rs,rpg.rs}`; `crates/tungsten/tests/fixtures/kit/sim/{manifest.json,data/storytellers/watch.json}`, `crates/tungsten/tests/fixtures/kit/rpg/{manifest.json,data/shops/night_stall.json}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; `docs/getting-started.md`; `ROADMAP.md` (EV-84's line out, EV-86's cut to its rest); this plan.
  - Step 5: `crates/tungsten-kit/src/chemistry/{tiles.rs,mod.rs}`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/chemistry.rs`; `crates/tungsten/src/tests/kit_recipes/{sim.rs,top_down.rs}`; `crates/tungsten/tests/fixtures/kit/sim/{manifest.json,data/effects/blight.json}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/02_bench/src/tests/guards/**` and `examples/01_platformer/tests/game/guards/**` (only a pin the chemistry hooks move, explained); `api/tungsten-kit.txt`; `docs/getting-started.md`, `docs/known-issues.md` (the P2 row out, `:182`'s sentence); this plan.
  - Step 6: this plan (deleted); `docs/plans/sexton/roadmap.md` (Step 2's plan line, the evidence row, the forced-change rows); `DECISIONS.md`, `docs/DECISION_INDEX.md`; `ROADMAP.md` (the Now line); `docs/known-issues.md` (only for a follow-up).
- **ordered steps:** (1) the player's use; (2) band crossings; (3) the witnessed event; (4) conditions on the clock and the world; (5) tiles that persist; (6) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; `just check` passes and the new recipes print `ok`; `just smoke` runs all four examples; one decision records the five contracts; the roadmap's evidence row and forced-change rows written; this plan deleted with its citations and `ROADMAP.md`'s Now line on Step 3's plan.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 2 of [its roadmap](roadmap.md), from [the concept](README.md) and `D-352`. Written 2026-12-18 at `3b5e5276`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- `D-352` builds Sexton in `examples/04_sexton` as the engine's proof; Step 1 (`home`) gave it a walking skeleton. This step is the kit work the grey box needs before Steps 3–5 write any game Rust, so its users are those steps: the machine fed and repaired by the Sexton (Step 3), the notebook's causes and the truth log (Step 5), sleep as a skip that loses no cause (Steps 3 and 5), the spiral's storyteller reading the clock and a district (Step 5), corruption on a site's tiles surviving the trip home (Steps 4 and 5).
- Five gaps, each confirmed by this plan's audit at `3b5e5276`: a player's press only reserves a place (A1–A6); no band crossing raises anything, and a skip records a watched holder's tags alone (A7–A13); a witness's record raises nothing a game can read (A14–A15); conditions read no clock, world or space (A16–A20); an unload drops its room's tile statuses and waiting reverts at the next chemistry step (A21–A26).
- Each change is additive: no existing recipe's digest, no 02 guard but `encounters` (Step 3) and no 01 pin moves, save one the chemistry hooks force in Step 5 (§5). The kit admits each item with recipes in two genres (`D-172` as `D-352` amends it).
- Decisions it stands on: `D-325` and `D-330` (smart objects, a player's use reserving, `using`, `stock`, `work`), `D-319` (the sim: spans, bands, events at their own times), `D-329` (acts and witnesses), `D-315` (the closed `Condition`), `D-320` (areas, unloads, kept records), `D-241` (chemistry). One new decision, `D-35[3]`, amends them at the close (Q6).

## 1. Audit

Read at `3b5e5276` by four fresh-context audits (the player's use, band crossings, the witness and conditions, tiles across an unload), each span then searched in the tree. Paths under `crates/tungsten-kit/src/` drop that prefix; `fx/` is `crates/tungsten/tests/fixtures/kit/`; the roadmap's rows are cited as SX*n*.

**The player's use (SX16)**

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | A press reaches `Runner::run`, which skips a holder with a `Mind` and calls `player_use`: the first advert with room is reserved as a use (`by_use`), held while the interactor's focus stays, a meeting started at once; a second press on the object does nothing. No stock, `using` status or `work` runs | `ai/smart.rs:2161-2186`, `:2219-2244`, `:2192-2213` |
| A2 | `begin_use` (crate-private, 52 lines) settles and draws the advert's stock (`Err("out of stock")` when short; a sim delta, else a base change), begins its `work` line, applies its `using` status apart with the object as source and bounds a sim status at the advert's `hours`; it reserves nothing, its callers reserve first | `ai/smart.rs:1887-1938`, `:1986-2019` |
| A3 | A mind's use is its behaviour's `use` step; it ends in `behaviour::end_use` (`end_using`, `end_work`) at the behaviour's end, a `release` step, a switch or abstract mode's end. A dropped place ends its work (`drop_idle_works`), never a `using` status; the stock is drawn once and never refunded | `ai/behaviour.rs:419-427`, `:850-893`; `ai/smart.rs:2065` |
| A4 | Public today: `reserve(world, object, advert, holder) -> Option<u16>` (held, not a use) and `release_place(world, holder) -> bool`; no use or end call | `ai/smart.rs:1556-1559`, `:1635-1639`; `api/tungsten-kit.txt:15572` |
| A5 | Nothing of a use is saved: `Reservations`, `Works` and a mind's run are unsaved; a restore drops every place and meeting and ends every `using` status and work line | `ai/smart.rs:1743-1751`, `:1802`, `:2095` |
| A6a | A place goes by `hold`'s replacement (every `reserve_at` drops the holder's old place first), `drop_holder`, `drop_unkept`, `drop_object` and `drop_every`, none with World access; `Held` is `Copy`, kept in the `held` list and an index. `drop_idle_works` ends a work line whose user holds no place on its object, by holder and object alone, so a work outlives its advert's place where the user holds another on the same object | `ai/smart.rs:1374-1434`, `:1395-1400`, `:2063-2088`, `:2040-2052` |
| A6 | No fixture puts `interactable` beside `using`, `stock` or `work`: sim's larder (`using: eating`, `stock: meals`) is not interactable; rpg's interactable bench and ward gate carry no uses. The press recipes assert the place alone; 04's bench (`sit`) carries no uses | `crates/tungsten/src/tests/kit_recipes/rpg.rs:1130`, `top_down.rs:4569`; `tests/smart.rs:232`; `examples/04_sexton/assets/prefabs/bench.json:4` |

**Band crossings (SX22)**

| # | Finding | Evidence |
| --- | --- | --- |
| A7 | A dynamic stat's bands are a per-stat mask; a crossing is solved ahead as the holder's next event and found there: `event_rest` loops `band_flips_of` and `run_flips`, which set the mask, grant or release tags, replace the band's lines, run its outputs and push interrupts. A sim status's bands are reached in `run_work` through `sim_reach`, which returns the bands left and entered; `run_work` gets no `t` | `sim/pass.rs:927-1015`, `:1986`, `:2027-2087`, `:1259-1293`; `damage/effects.rs:3862` |
| A7a | A sim status that ends (expired, at zero, past its hours) takes `Work::End`, and every end, in the pass or outside it (a use's end, an effect removed), goes through `end_sim_status`, which takes its band lines and tags away without `sim_reach` | `sim/pass.rs:1238-1241`, `:1263`; `damage/effects.rs:3595`, `:3625`, `:3716-3722` |
| A8 | Live play, a skip and an area's catch-up run the same serial path; a skip sets `skipping`, which mutes a band's `cue` outputs; a forked tier hands every flip back to the serial pass | `sim/skip.rs:105-340`; `sim/outputs.rs:64-75`; `sim/pass_tier.rs:609-615`; `sim/activity.rs:713-822` |
| A9 | A skip records `SkipEvent`s (time, tags entered, tags left) for the holders in its `watch` list alone, only while `KitExplain` is present, read through `explain_skip`; no cause, no event | `sim/skip.rs:137-144`, `:251-263`, `:331-337`; `api/tungsten-kit.txt:6314-6317` |
| A10 | `run_event_into` knows the delta it applies (`delta: Option<(StatId, f64)>`) at the event that finds a crossing | `sim/pass.rs:868-921` |
| A11 | `explain_rate` builds a full record (context, compiled inputs, a ring entry), too heavy a crossing; the motion's inputs (`CompiledMotion::inputs`) and `Stats::lines_on` give each line's source and modifier cheaply | `sim/explain.rs:85-153`; `sim/pass.rs:69`; `foundation/stats.rs:1581`; `api/tungsten-kit.txt:11598-11603` |
| A12 | An event sent in a fixed step reaches that step's later readers, and later steps of the frame read only what was sent since; but the frame's flush moves `current` into `previous`, which the next frame's first fixed step reads again, so only an `EventCursor`, which reads by sequence, reads an event once. `SimPlugin` registers `Skipped` and `PhaseBegan`; `SpaceEntered` is a plain event | `crates/tungsten-core/src/ecs/event_queue.rs:23-30`, `:169-183`, `:292-314`; `sim/mod.rs:294-295` |
| A13 | 02's eight sim guards compare `events_sent` and allocations exactly, and every sim bench crosses bands; live order is per holder (the budget defers, `settle` runs one holder ahead), a skip's across holders by its heap | `crates/tungsten/src/testing/guard.rs:268-298`; `examples/02_bench/src/sim.rs:889-905`; `sim/pass.rs:2950-2963`, `:2525-2537` |

**The witness (SX35) and conditions (SX24, SX41)**

| # | Finding | Evidence |
| --- | --- | --- |
| A14 | An act is an `ActRecord` (act, actor, `at` in game seconds, number, `told`, `passed`), at most four a witness, unsaved; `make_act` stamps `Time::elapsed`; `witness_one` keeps a record for the victim and each perceiver that sees it and fires the `witnessed` cue only where the witness names it, carrying no act; `tell_acts` copies untold records to listeners as told, firing nothing | `ai/acts.rs:123`, `:186`, `:213-238`, `:289-378`, `:389-425`, `:463-509` |
| A15 | `RelationsPlugin` registers no event; `KIT_EVENTS` are the 32 cue names, not event types; 02's `encounters` makes acts and pins `events_sent` 0 | `ai/relations.rs:1116-1141`; `react/cues.rs:131-164`; `examples/02_bench/src/encounters.rs:363` |
| A16 | `Condition`'s forms: flag, counter, stat, tags, all, any, not, quest, item, stance, opinion; `holds(&World, subject, other)`; doors, interactables, adverts, items, shops, dialogue, quests and storyteller events (`holds(world, None, None)`) use them; minds and cue rules do not | `story/condition.rs:81-124`, `:350-468`, `:1060`; `sim/storyteller.rs:671` |
| A17 | The clock: `Calendar::phase_at`, `phase_name`, `read` (`CalendarTime`: its day of the season from 1 and its hour); `PhaseBegan.day` counts from world time 0. The clock's start and a load mark the current phase seen, so the first phase never sends `PhaseBegan` or plays its cue (EV-84) | `sim/clock.rs:119-124`, `:485`, `:548-566`, `:589-612`, `:951`, `:965-985` |
| A18 | `world_stat` (temperature, light, wind, the weather's lines) and `world_tags` (`time.day` or `time.night`, the season, the weather) are crate-private and take a world time; only the pass calls them; a mind's context and the factor reads take no world tags | `sim/weather.rs:413-452`, `:458-473`; `ai/mind.rs:1303-1320`; `docs/known-issues.md:280` |
| A19 | A space is a holder with its own tags, stats and statuses and a shape (a room's place, a rect, a polygon), no ID; `space_at` and `space_of` are public; the exact read of a space's stat at a time is the pass's private `space_value`, `Stats` holding its last event's mirror | `sim/spaces.rs:224-231`, `:298-305`, `:868`, `:891`; `sim/pass.rs:1050` |
| A20 | rpg's calendar has four phases and a world; top_down's two and a world; sim's (`colony`) neither. Every recipe adds `SimPlugins::set()`, so every genre has a clock. The rpg chandler gates on a `day` counter the test sets | `fx/rpg/data/calendar/default.json`; `crates/tungsten/src/tests/kit_recipes/mod.rs:137-140`; `fx/rpg/data/shops/chandlery.json:8` |

**Tiles across an unload (SX30)**

| # | Finding | Evidence |
| --- | --- | --- |
| A21 | `TileStatuses` keys a status by map, origin, layer, row and column and a waiting revert by map, layer, row and column (no origin); its public surface is `carries` and `intensity`. `tick` first drops the cells no live placement shows and the reverts of a map none shows | `chemistry/tiles.rs:42-58`, `:411-453`, `:676-697`; `api/tungsten-kit.txt:14728-14731` |
| A22 | It is the saved resource `tile_statuses`, version 1, `TileStatusesSave { cells, reverts }` under `deny_unknown_fields`; a save and load in one room keeps both | `chemistry/tiles.rs:29`, `:1006-1011`, `:1108-1110`; `chemistry/mod.rs:360-363` |
| A23 | Core's unload runs the area's unload hooks before its capture, then despawns and keeps the record (`AreaSave`: named, gone, spawns, tiles; no slot for a kit's data); `on_area_load` hooks run at the end of an entry, after the record applies, never after `restore_world`; `remove_room` drops the kept record with no hook; `SaveState::is_kept` and `is_loaded` say which | `crates/tungsten-core/src/save/world.rs:108-119`, `:1360-1386`, `:1424-1523`, `:1882-1914`; `crates/tungsten-core/src/assets/room/spawn.rs:880-893`; `crates/tungsten-core/src/save/id.rs:155-164` |
| A23a | A restore keeps each saved area the World has not loaded as a kept record and applies a loaded one where it stands, while `TileStatuses` restores whole into its live cells, keyed at the saved origins, and no area-load hook runs after a restore: a save taken in room A and loaded in room B, or with A at another origin, drops A's statuses at the next tick | `crates/tungsten-core/src/save/world.rs:1685-1731`, `:1716`, `:1375`; `chemistry/tiles.rs:1061-1068`, `:690-697` |
| A24 | The areas driver unloads the room it leaves and begins the next in one frame; the entry lands in a later frame; chemistry's tick runs in the fixed step, so its first step after the entry drops the old room's statuses and reverts. An entry re-applies the room's tile edits, so a kept revert's `write_back` finds its tile | `crates/tungsten/src/areas.rs:667`, `:701`, `:733-760`; `chemistry/tiles.rs:889-939` |
| A25 | The two ignored tests reproduce the P2 row (`ash` where `grass` was due; `soaked` gone) by `unload_room`, `spawn_room` and `enter_area`; `known issue: a tile` matches their two `ignore` lines | `tests/chemistry.rs:4566-4651`; `docs/known-issues.md:39`, `:182` |
| A26 | The per-area precedent: residents' unload and load hooks move an area's rows into and out of the saved `Population` | `sim/residents.rs:930-960`; `sim/population.rs:933-976`, `:1110-1124` |

**Census and digests**

| # | Finding | Evidence |
| --- | --- | --- |
| A27 | The describe census: 81 components, 36 kinds, 233 shapes, 431 numeric fields, each with a message naming its parts | `tests/describe.rs:173-177`, `:578-580` |
| A28 | A recipe's digest hashes each registered saved value's text, not its version, and reads no event, unsaved resource or kept area. Its line is keyed by each recipe a test builds, `<genre>::<test>#<n>`, so a test over both `DTS` writes two and a two-world test four; a missing line is written under `TUNGSTEN_KIT_DIGESTS=write`, which rewrites only the running tests' lines | `crates/tungsten-core/src/save/state.rs:40-60`, `:111-129`; `crates/tungsten/src/tests/kit_recipes/digests.rs:1-10`, `:132-140`, `:197-202`; `crates/tungsten/src/tests/kit_recipes/mod.rs:44`; `crates/tungsten/tests/fixtures/kit/digests.txt:736-737` |

## 2. Design

### 2.1 The player's use (SX16)

- **One owner a use.** A mind's use stays its behaviour's (A3). A player's use, by a press or by `use_advert`, is its place's: `Reservations` keeps a list of players' uses apart from `Held` (its holder and its `using` status's serial), empty unless a player uses, so no bench's place list grows (A6a). Every path inside `Reservations` that removes or replaces a holder's place (`hold`, `drop_holder`, `drop_unkept`, `drop_object`) moves that holder's use, if it has one, to an ended list, needing no World, so no removal goes unseen, the same place taken again by `reserve` included.
- **A press** reserves the first advert with room as today and runs `begin_use` on it: an advert whose stock is short is released and the next with room tried; a meeting starts as today. The place is held while the focus stays (A1).
- **`use_advert(world, object, advert, holder) -> Result<u16, UseRefused>`** names the advert (the machine's feed, repair and use adverts: the Sexton picks one) and holds the place as `reserve` does, until `release_place`, a failing `when`, or the holder or object leaving play or dying. `UseRefused` (`#[non_exhaustive]`): `NoAdvert`, `Full`, `OutOfStock`, `Minded` (a holder with a mind uses through its behaviour). Nothing is drawn or applied on a refusal.
- **The end.** The ended list is drained, each use's `using` status ended through `end_using` and its work through `end_work`, by holder, since `drop_idle_works` would keep a replaced advert's work on the same object (A6a): at once by `release_place`, a press and `use_advert` (the old use ended before the new one begins), and by the `smart_objects` step, before its presses and with its idle gate counting the ended list, for every other path (`drop_stale`: the focus left, a failing `when`, a holder or object gone or dead; `drop_object`; a `reserve` from Rust). A restore already ends every use. The stock is not refunded, as a mind's is not. A status bounded by the advert's `hours` may end first; the place stays until released (Q1).
- **Unchanged:** a minded holder's press (still skipped), a restore (already ends every use), every advert without uses (a press on it draws, applies and begins nothing, so no recipe digest moves).

### 2.2 Band crossings (SX22)

- **The event.** `tungsten_kit::sim::BandCrossed` (`#[non_exhaustive]`, plain event, not a cue name): `holder`, `at` (the world time of the event that found it), `band` (`CrossedBand::Stat { stat, index }` or `CrossedBand::Status { effect, serial, index }`), `entered`, `delta` (the amount an `add_delta` applied to that stat at that event, `None` when its motion carried it across) and `lines` (each line on the inputs of the motion that carried it: `CrossingLine { stat, source, modifier }`, read through `lines_on`, the lines in force at the crossing). A status's lines are its span's motion's; the status's source entity is on the event while it lives.
- **Where it is built.** In `run_flips` for each stat band flip; in `sim_reach` for each status band left and entered (`t` passed down from `event_rest` through `run_work`); and in `end_sim_status` for each band an ending status held, `entered: false`, at the end's world time (A7a), so a status that runs out or is ended leaves its bands with an event. Each is pushed to an unsaved buffer on `SimRuntime`. Every path reaches those points (A7a, A8), so live play, a skip and an area's catch-up build the same events; the build is serial, so the forked tier changes nothing (A13).
- **When it is sent.** `Pass::run` sends the buffer, oldest first, before its own round's crossings, at its end beside the interrupts' drain. A skip and a catch-up run no `Pass::run`, so their crossings, in their heap's time order, wait in the buffer for the next fixed step's pass; a `settle` or a status's end outside the pass waits likewise. A reader keeps an `EventCursor`, wherever it runs, and reads each crossing once; a reader without one reads a crossing again in the next frame's first fixed step (A12). The docs say so.
- **Opt-in (Q2).** `SimPlugin` does not register the event. A game opts in with `world.register_event::<BandCrossed>()`; while no queue exists the pass builds nothing, so 02's sim guards and every digest hold (A13, A28). Sexton registers it at Step 3.
- **Restore.** A restore clears the buffer: its crossings belong to the World replaced. A capture between a skip and the next step saves the results, not the events (non-goal).
- **Order.** A step's batch is in the order the pass met the crossings: time order per holder, and across holders for a skip's. Each event carries its `at`, so a reader sorts if it needs a global order.
- **Unchanged:** `SkipEvent`, `explain_skip`, `watch`, band outputs and their muting in a skip.

### 2.3 The witnessed event (SX35, first half)

- **The event.** `tungsten_kit::Witnessed` (`#[non_exhaustive]`): `witness`, `act` (its `acts` entry ID), `actor`, `told` (`false` seen, `true` told), `at` (the act's game seconds, as its record keeps) and `world` (the act's world time, `Option<u64>`, `None` without a `SimClock`). Registered by `RelationsPlugin`.
- **Sent** once a record is kept: in `witness_one` for the victim and each perceiver that sees the act, in `tell_acts` for each listener that takes a told record. A record a witness already holds, or forgot, sends nothing.
- **The world time.** `make_act` stamps `world` from `SimClock::now` at the act, on `Made` and on `ActRecord`, so a told record carries the act's time, not the telling's; `AgentAct` gains it (`#[non_exhaustive]`, so additive).
- **Unchanged:** the `witnessed` cue and `KIT_EVENTS` (32), records unsaved, the four-record cap and the 30-second keep.

### 2.4 Conditions on the clock and the world (SX24, SX41)

- **Forms**, each false where its read has nothing to read (no `SimClock`, a calendar with no phases or no world, a target with no space):
  - `{ "phase": "night" }` or `{ "phase": ["dusk", "night"] }`: the calendar in use's phase at the clock's now is one of them (`phase_at`).
  - `{ "day": { "min": 3, "max": 9 } }`: the day as `PhaseBegan` counts it, from 0 at world time 0 (Q3); either bound optional.
  - `{ "hour": { "min": 22, "max": 5 } }`: the hour of the day (`CalendarTime::hour`); a `min` above `max` wraps past midnight.
  - `{ "world": { "stat": "temperature", "min": -5 } }`: `world_stat` at now.
  - `{ "space": { "stat": "corruption", "min": 0.4, "target": "self" } }` or `{ "space": { "stat": "corruption", "min": 0.4, "tag": "district" } }`: the space holding the target (`space_of`), or a space carrying `tag` (holds when one of them does); exactly one of `target` and `tag`. The stat read at now as the pass reads a space (`space_value`, made crate-visible), not `Stats`' mirror of its last event (A19).
- **Checks.** Each bound finite, `min` at most `max` except the hour's, the hour's in `[0, 24)`, a phase name non-empty, a `space` with one of `target` and `tag`. A phase name no calendar declares holds false; no cross-kind check (Q8).
- **Public reads.** `tungsten_kit::sim::world_stat(world, name) -> Option<f64>` and `world_tags(world) -> [Option<&str>; 3]` at the clock's now, beside the crate's time-taking ones.
- **Described** like the existing forms, so the components snapshot and the describe census move by their shapes and numeric bounds (A27).
- **Unchanged:** the existing forms, the storyteller's and every user's call shape, the phase cue's first-phase behaviour (EV-84 needed the condition, not the cue).

### 2.5 Tiles that persist (SX30)

- **Kept by area in the kit.** `TileStatuses` gains `kept`, by area: each unloaded room's statuses keyed by layer, row and column with the origin they left from, and its waiting reverts. Core's kept record has no slot for a kit's data and needs none (A23): the kit's own saved resource holds them, as `Population` holds residents' rows (A26).
- **Unload.** `ChemistryPlugin` registers `on_area_unload` (`kit.chemistry`): the statuses of map `area` at its live placement's origin, and the reverts of map `area`, move into `kept[area]`. It runs before the capture, so a game's hook registered after it reads them there.
- **Entry.** An `on_area_load` hook puts `kept[area]` back at the room's live placement's origin, re-keyed: a live status on the same cell and effect wins over the kept one, a kept revert's `write_back` finds the tile the entry re-applied (A24). The kit's tick puts back any kept entry of an area that is loaded (an unload that failed after its hooks) and drops one whose area core neither keeps nor has loaded (`remove_room`, a restore that dropped it).
- **Restore.** An `on_restore` hook (`kit.chemistry`) moves the restored live statuses and reverts of each map no placement shows and whose area the restore kept (`SaveState::is_kept`) into `kept`, at the origin they were saved at, so a save taken in room A and loaded in room B keeps A's for its entry (A23a); and it re-keys the restored cells of a map with one live placement at another origin to that origin (a save taken with A at X, loaded with A at Y). A map placed twice keeps the cells that match one of its origins. The kept ones the save held come back as saved.
- **Clocks.** A kept status's time left and a kept revert's wait stop while their room is away (non-goal).
- **Saved.** `tile_statuses` version 2: `kept` added under `serde(default)`, skipped when empty, with a step from version 1 (none kept). A save with nothing kept writes the same text, so no digest moves (A28); an older build refuses a version-2 save as newer.
- **Public build and iteration.** `TileStatuses::iter()` over loaded cells and `TileStatuses::kept(area)` over an unloaded area's, each a `TileStatusView` (its `TileCell`, at the origin it left from for a kept one; its effect ID; its intensity); `tungsten_kit::apply_tile_status(world, cell, status, amount) -> bool` and `end_tile_status(world, cell, status) -> bool`, the crate's `apply` and `remove` with no credit at depth 0.
- **Known issues.** The P2 row goes; `:182`'s sentence says statuses and reverts wait with their room; the P3 epoch row (`:79`) stands.

### 2.6 Where this plan differs from the roadmap

- **Files added:** `lib.rs` (the exports), `chemistry/mod.rs` (the hooks and the saved version), `ai/relations.rs` (the event's registration), `damage/effects.rs` (a status band's crossing and a status's end, A7a), the fixture files named per step, `examples/01_platformer/tests/game/guards/**` (Step 5, only a pin the hooks force; in the roadmap's header for kit steps), and `DECISIONS.md` and `docs/DECISION_INDEX.md` (Q6).
- **Files dropped:** `crates/tungsten-core/src/save/**` (the kit's hooks and saved resource carry the kept tiles, A23), `crates/tungsten/src/{sim.rs,areas.rs}` (the umbrella re-exports nothing of the sim; `tungsten::kit::sim::*` reaches the new items), `react/cues.rs` (no cue name changes) and `story/**` past `condition.rs`.
- **Genres:** the witness's recipes are rpg's and top_down's, the only fixtures with acts and relations; the other four items have a sim recipe and one other.
- **EV-86:** its public reads land; its line keeps the mind's context and the factor reads (non-goal), so the roadmap's absence check on EV-86 becomes a check that its line no longer names `world_stat` (Step 4).
- **Saved forms:** `tile_statuses` moves to version 2 with its step, which the roadmap's §5 lists for Steps 8, 11 and 16 alone.

## 3. Steps

Every code step's done-when also holds `cargo fmt --all -- --check` → exit 0, `just check` → exit 0 and `just repo-check` → exit 0; each changes a public item, so `just api` then `just api-check` → exit 0. New recipes take their digest lines under `TUNGSTEN_KIT_DIGESTS=write`, run on the new recipes alone (one line a recipe each test builds, A28). **The digest checks**, with `P` the pin file `crates/tungsten/tests/fixtures/kit/digests.txt` and `N1`, `N2` the step's two new recipes as `<genre>::<test>`: `git show HEAD:P | rg -qvxFf P; test $? -eq 1` → exit 0 (every line pinned at the step's base kept); `rg -vxFf <(git show HEAD:P) P | rg -qv '^(N1|N2)#'; test $? -eq 1` → exit 0 (each added line a new recipe's); `rg -q '^N1#' P && rg -q '^N2#' P` → exit 0. Checks that compare files read exit codes, not diff text, which this machine's shell hook rewrites, and compare with `HEAD`, the step's base, so a staged change counts. Each step is test-first: its tests fail before its change, the failure quoted in its evidence row.

### Step 1: The player's use

- **Files:** as listed for Step 1.
- **Change:**
  1. Tests first in `tests/smart.rs`: `a_players_press_runs_its_adverts_stock_using_and_work`, `a_players_use_ends_its_status_and_work_when_its_focus_leaves`, `use_advert_runs_the_named_advert_until_release_place`, `use_advert_refuses_with_its_reason_and_spends_nothing`, `a_press_passes_an_unstocked_advert_for_the_next_with_room`, `a_use_replaced_by_another_advert_or_dropped_with_its_object_ends`, `a_use_replaced_on_its_own_object_ends_its_work`, `a_place_taken_again_by_reserve_ends_the_use_it_replaced`.
  2. The uses and ended lists on `Reservations`, filled by its removal paths; `player_use` calls `begin_use`; `use_advert` and `UseRefused`; `release_place`, the press and `use_advert` drain the ended list at once, and the `smart_objects` step drains the rest (§2.1); exported from `lib.rs`.
  3. Recipes: sim's `a_colonist_at_the_keys_eats_at_the_larder_as_a_mind_does` (a colonist under `action_input` by `use_advert`: the meals drawn, `eating` applied with the larder its source, hunger's lines as a minded colonist's at the same advert, both ended by `release_place`); rpg's `a_pressed_tap_pours_and_stops_when_the_drinker_walks_off` (a new `tap` prefab, interactable, an advert `drink` with `using: dining` and `stock` on its own `ale` stat: the press draws and applies, the focus leaving ends the status).
  4. `docs/getting-started.md`'s sim paragraph: a press or `use_advert` runs an advert as a mind's use does, `release_place` ends it.
- **Done-when:** `cargo test --locked -p tungsten-kit --lib -- a_players_press_runs_its_adverts_stock_using_and_work a_players_use_ends_its_status_and_work_when_its_focus_leaves use_advert_runs_the_named_advert_until_release_place use_advert_refuses_with_its_reason_and_spends_nothing a_press_passes_an_unstocked_advert_for_the_next_with_room a_use_replaced_by_another_advert_or_dropped_with_its_object_ends a_use_replaced_on_its_own_object_ends_its_work a_place_taken_again_by_reserve_ends_the_use_it_replaced` → `8 passed`; `cargo test --locked -p tungsten-kit --lib -- ai::smart::tests ai::behaviour::tests ai::meetings::tests` → exit 0; `cargo test --locked -p tungsten --lib -- kit_recipes::sim::a_colonist_at_the_keys_eats_at_the_larder_as_a_mind_does kit_recipes::rpg::a_pressed_tap_pours_and_stops_when_the_drinker_walks_off` → `2 passed`; the digest checks on those two → exit 0; `cargo test --locked -p example-02-bench -- --exact tests::guards::guards_minds tests::guards::guards_squads` → `2 passed` and `git diff --quiet HEAD -- examples/02_bench/src/tests/guards` → exit 0; `cargo test --locked -p example-04-sexton` → exit 0.
- **Commit:** `feat(kit): a player's use runs its advert's stock, status and work`; it also sets this plan's `status: in progress`.
- **Moves:** the two recipes' digest lines; `api/tungsten-kit.txt`.

### Step 2: Band crossings

- **Files:** as listed for Step 2.
- **Change:**
  1. Tests first: in `tests/sim_pass.rs`, `a_stat_bands_crossing_sends_one_event_with_its_time_and_lines`, `a_sim_statuss_band_crossing_names_its_effect_and_serial`, `a_crossing_at_a_delta_names_its_amount`, `an_ending_sim_status_leaves_its_held_bands_with_events`, `nothing_is_built_without_the_event_registered`, `a_restore_clears_unsent_crossings`, `a_cursor_reads_each_crossing_once_across_frames`; in `tests/sim_skip.rs`, `a_skips_crossings_wait_in_time_order_for_the_next_pass`, `an_unwatched_holders_crossing_is_the_same_ticked_or_skipped`.
  2. `BandCrossed`, `CrossedBand`, `CrossingLine`; the buffer on `SimRuntime`; the builds in `run_flips`, `sim_reach` (`t` passed down) and `end_sim_status`; the send in `Pass::run`; the restore hook's clear; `sim/activity.rs` only if the catch-up's path needs the buffer's hand-off named (§2.2).
  3. Recipes: sim's `a_hunger_crossing_reads_once_alike_ticked_or_skipped` (the event registered; two worlds from one seed, one ticked eight world hours and one skipped with an empty `watch`: the same crossings, each `at`, band, `entered` and `lines` equal; a recipe system with an `EventCursor` counts each of the skip's crossings once over the frames after it, two fixed steps a frame at most); top_down's `a_scavengers_wake_is_one_crossing_with_its_rest_lines` (the scavenger's night by a skip: its `wake` band's crossing, its lines naming the rest stat's inputs).
  4. `docs/getting-started.md`'s sim paragraph: the event, its opt-in, a skip's crossings at the next step, a reader's cursor.
- **Done-when:** `cargo test --locked -p tungsten-kit --lib -- a_stat_bands_crossing_sends_one_event_with_its_time_and_lines a_sim_statuss_band_crossing_names_its_effect_and_serial a_crossing_at_a_delta_names_its_amount an_ending_sim_status_leaves_its_held_bands_with_events nothing_is_built_without_the_event_registered a_restore_clears_unsent_crossings a_cursor_reads_each_crossing_once_across_frames a_skips_crossings_wait_in_time_order_for_the_next_pass an_unwatched_holders_crossing_is_the_same_ticked_or_skipped` → `9 passed`; `cargo test --locked -p tungsten-kit --lib -- sim:: damage::effects::` → exit 0; `cargo test --locked -p tungsten --lib -- kit_recipes::sim::a_hunger_crossing_reads_once_alike_ticked_or_skipped kit_recipes::top_down::a_scavengers_wake_is_one_crossing_with_its_rest_lines` → `2 passed`; `TUNGSTEN_KIT_RECIPE_WORKERS=2 cargo test --locked -p tungsten --lib -- kit_recipes::sim::a_hunger_crossing_reads_once_alike_ticked_or_skipped` → `1 passed`; `cargo test --locked -p example-02-bench -- --exact tests::guards::guards_sim tests::guards::guards_sim_skip tests::guards::guards_sim_catchup tests::guards::guards_sim_front` → `4 passed` and `git diff --quiet HEAD -- examples/02_bench/src/tests/guards` → exit 0; the digest checks on the two recipes → exit 0.
- **Commit:** `feat(kit): a band's crossing as an event with its time and lines`.
- **Moves:** the two recipes' digest lines; `api/tungsten-kit.txt`.

### Step 3: The witnessed event

- **Files:** as listed for Step 3.
- **Change:**
  1. Tests first in `tests/acts.rs`: `a_seen_act_sends_witnessed_to_the_victim_and_each_who_sees_it`, `a_told_act_sends_witnessed_told_once_to_each_new_listener`, `a_told_record_keeps_the_acts_world_time`, `an_act_without_a_sim_clock_carries_no_world_time`.
  2. `Witnessed`, registered in `RelationsPlugin::build`; `world` on `Made`, `ActRecord` and `AgentAct`; the sends in `witness_one` and `tell_acts` (§2.3); exported.
  3. Recipes: rpg's `a_seen_theft_sends_one_witnessed_each_seen_or_told` (the stallholder's theft: the constable's seen event, the gossip's told one, each with the act's world time); top_down's `a_keepers_sight_of_a_poach_is_one_witnessed`.
  4. 02's `encounters` guard rewritten once (`TUNGSTEN_GUARDS_WRITE=1`), its `events_sent` and allocation moves quoted and attributed to the event.
  5. `docs/getting-started.md`'s social-layer sentence names the event.
- **Done-when:** `cargo test --locked -p tungsten-kit --lib -- a_seen_act_sends_witnessed_to_the_victim_and_each_who_sees_it a_told_act_sends_witnessed_told_once_to_each_new_listener a_told_record_keeps_the_acts_world_time an_act_without_a_sim_clock_carries_no_world_time` → `4 passed`; `cargo test --locked -p tungsten-kit --lib -- ai::acts::tests ai::relations::tests` → exit 0; `cargo test --locked -p tungsten --lib -- kit_recipes::rpg::a_seen_theft_sends_one_witnessed_each_seen_or_told kit_recipes::top_down::a_keepers_sight_of_a_poach_is_one_witnessed kit_recipes::rpg::a_seen_theft_turns_the_constable` → `3 passed`; `cargo test --locked -p example-02-bench -- --exact tests::guards::guards_encounters` → `1 passed`; `git diff --quiet HEAD -- examples/02_bench/src/tests/guards ':!examples/02_bench/src/tests/guards/encounters.json'` → exit 0; the digest checks on the two new recipes → exit 0.
- **Commit:** `feat(kit): a public witnessed event, seen or told`.
- **Moves:** 02's `encounters` pins; the two recipes' digest lines; `api/tungsten-kit.txt`.

### Step 4: Conditions on the clock and the world

- **Files:** as listed for Step 4.
- **Change:**
  1. Tests first in `tests/condition.rs`: `a_phase_holds_in_its_phase_alone`, `day_and_hour_bounds_hold_and_an_hour_range_wraps_midnight`, `a_world_stat_reads_the_weathers_temperature_now`, `a_space_stat_reads_its_targets_space_or_a_tagged_one_now`, `the_clock_and_world_forms_hold_none_without_a_clock_or_a_world`, `the_new_forms_refuse_bad_bounds_at_the_check`; in `tests/sim_weather.rs`, `world_stat_and_world_tags_read_the_clocks_now`.
  2. The forms and their checks and descriptions (§2.4); `space_value` crate-visible; the public `world_stat` and `world_tags`; the census's counts and messages in `tests/describe.rs`.
  3. Recipes: sim's `the_watch_storyteller_fires_by_hour_day_and_the_mess_halls_stat` (a new `watch` storyteller whose events gate on `hour`, `day` and the stat of the space tagged `space.mess`, the stat given at the hall's spawn so its prefab and every other sim recipe hold; which fire on which day); rpg's `the_night_stall_sells_after_dusk_while_it_is_cold` (a new `night_stall` shop whose entries gate on `phase` and `world`).
  4. `docs/getting-started.md`: the forms beside the sim paragraph's reads; `ROADMAP.md`: EV-84's line out, EV-86's cut to the mind's context and the factor reads.
- **Done-when:** `cargo test --locked -p tungsten-kit --lib -- a_phase_holds_in_its_phase_alone day_and_hour_bounds_hold_and_an_hour_range_wraps_midnight a_world_stat_reads_the_weathers_temperature_now a_space_stat_reads_its_targets_space_or_a_tagged_one_now the_clock_and_world_forms_hold_none_without_a_clock_or_a_world the_new_forms_refuse_bad_bounds_at_the_check world_stat_and_world_tags_read_the_clocks_now` → `7 passed`; `cargo test --locked -p tungsten-kit --lib -- story:: describe` → exit 0; `cargo test --locked -p tungsten --lib -- kit_recipes::sim::the_watch_storyteller_fires_by_hour_day_and_the_mess_halls_stat kit_recipes::rpg::the_night_stall_sells_after_dusk_while_it_is_cold kit_recipes::coverage` → exit 0, the two recipes `ok`; `rg -q 'EV-84' ROADMAP.md; test $? -eq 1`; `rg -c 'EV-86' ROADMAP.md` → `1`; `rg 'EV-86' ROADMAP.md | rg -q 'world_stat'; test $? -eq 1`; the digest checks on the two recipes → exit 0.
- **Commit:** `feat(kit): conditions on the clock's phase, day and hour and the world`.
- **Moves:** the census's shapes and numeric fields (233 and 431 to the counts the forms add, each named in its message); `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; the two recipes' digest lines.

### Step 5: Tiles that persist

- **Files:** as listed for Step 5.
- **Change:**
  1. Tests first in `tests/chemistry.rs`: the two ignored tests un-ignored; `kept_statuses_follow_their_room_to_a_new_origin`, `a_removed_rooms_kept_statuses_are_dropped`, `kept_statuses_round_trip_a_save_while_their_room_is_away`, `a_save_taken_in_the_room_and_loaded_away_keeps_it_for_the_entry`, `a_restore_with_the_room_at_another_origin_moves_its_statuses_there`, `a_version_1_save_loads_with_nothing_kept`, `apply_and_end_tile_status_and_iter_walk_each_cell`.
  2. `kept`, the unload, load and restore hooks, the tick's put-back and drop, the saved version 2 and its step, `TileStatusView`, `iter`, `kept`, `apply_tile_status`, `end_tile_status` (§2.5); exported.
  3. Recipes: sim's `the_yards_blight_waits_out_a_walk_down_the_lane` (a new `blight` status, no duration, applied by `apply_tile_status` to three yard cells; the yard unloaded for the lane and entered again: the same cells and intensities, `iter` and `kept` agreeing in between); top_down's `the_ridges_smoke_waits_out_ten_seconds_in_the_bunker` (its `smoke`, four seconds, applied by `apply_tile_status` to two cells of `ridge`; a second there, ten in `bunker`, then back: still carried, gone three seconds later, so a kept status's clock stopped while away). The revert's case is the un-ignored kit test's: no top_down data writes a tile.
  4. `docs/known-issues.md`: the P2 row out, `:182`'s sentence; `docs/getting-started.md`: tile statuses wait with their room, the build and iteration.
  5. Any 02 or 01 guard the hooks move, rewritten once and its move attributed in the evidence row (a hook list cloned at each unload or restore, as 8.10's run saw); any other move stops the step.
- **Done-when:** `cargo test --locked -p tungsten-kit -- --include-ignored a_tile_status_outlasts_its_rooms_unload_and_next_entry a_tile_revert_waiting_at_its_rooms_unload_still_brings_the_old_tile_back` → `2 passed`; `rg -q 'known issue: a tile' crates/tungsten-kit/src/tests/chemistry.rs; test $? -eq 1`; `cargo test --locked -p tungsten-kit --lib -- kept_statuses_follow_their_room_to_a_new_origin a_removed_rooms_kept_statuses_are_dropped kept_statuses_round_trip_a_save_while_their_room_is_away a_save_taken_in_the_room_and_loaded_away_keeps_it_for_the_entry a_restore_with_the_room_at_another_origin_moves_its_statuses_there a_version_1_save_loads_with_nothing_kept apply_and_end_tile_status_and_iter_walk_each_cell` → `7 passed`; `cargo test --locked -p tungsten-kit --lib -- chemistry::` → exit 0; `cargo test --locked -p tungsten --lib -- kit_recipes::sim::the_yards_blight_waits_out_a_walk_down_the_lane kit_recipes::top_down::the_ridges_smoke_waits_out_ten_seconds_in_the_bunker` → `2 passed`; `rg -q 'a_tile_revert_waiting_at_its_rooms_unload_still_brings_the_old_tile_back' docs/known-issues.md; test $? -eq 1`; the digest checks on the two recipes → exit 0.
- **Commit:** `fix(kit): an unloaded room's tile statuses and reverts wait for its entry`.
- **Moves:** `tile_statuses`' saved version (1 to 2); the two recipes' digest lines; `api/tungsten-kit.txt`; a guard pin the hooks force, if any, named.

### Step 6: Close

- **Files:** as listed for Step 6.
- **Change:**
  1. The decision under the tungsten-decision skill: `D-35[3]`, the five contracts of §2, amending `D-325` (a player's use), `D-319` (crossings), `D-329` (the witnessed event), `D-315` (the forms) and `D-320` (kept tile statuses), each old entry's marker line and the index rows in the same change.
  2. The roadmap: Step 2's plan line to `greybox-kit`, landed, with its date; the evidence row; forced-change rows 3–7, one an item, each with its commit; the Now line to Step 3's plan (`town-day`).
  3. The checks and the demo; follow-ups to known issues or Later; this plan deleted.
- **Done-when:** `cargo fmt --all -- --check` → exit 0; `just check` → exit 0; `just repo-check` → exit 0; `just ctx` → exit 0; `just smoke` → exit 0, four of four examples (the demo: the kit's change under every game, Sexton's among them); `cargo test --locked -p tungsten --lib -- kit_recipes` → exit 0, the ten new recipes `ok` in its output; `git diff --quiet 3b5e5276 -- examples/04_sexton crates/tungsten-core templates tools` → exit 0; `rg -q 'plans/sexton/greybox-kit' ROADMAP.md docs crates examples; test $? -eq 1`; `rg -q 'greybox-kit' crates examples; test $? -eq 1`.
- **Commit:** `docs: close greybox-kit, sexton step 2 landed` (`docs(decisions): …` before it for the decision, if the skill commits it apart).
- **Ends with:** the commits, the evidence, what the owner should try (the new recipes' names and the APIs Step 3 will call), the next prompt (Step 3's, the roadmap's §2.7 shape).

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Whether a player's use ends when its `using` status runs out (an advert's `hours`) | No: the place's release ends it, as the roadmap says; the status's bound ends the status alone. A game releases on the status's end if it wants the mind's shape |
| Q2 | `BandCrossed` always on, or opt-in | Opt-in by registering the event: the sim benches cross bands at 5,000 holders, and an always-on event would move 02's eight sim guards and the sim rows' timings for games that read none |
| Q3 | Which day the `day` form reads | `PhaseBegan`'s count, from 0 at world time 0, so the kit has one day; a game that counts from its run's start adds the offset in data |
| Q4 | Whether a told `Witnessed` names its teller | No: SX35's teller is Step 11's, with `tell` |
| Q5 | Kept tile statuses' clocks | Stopped while away; the game re-seeds from its district at entry (the roadmap's §2.1) |
| Q6 | A decision for the five contracts | One, `D-35[3]`, at the close: a saved form moves and the event contracts bind Steps 3–5. The roadmap's Step 2 file list names no records file; this plan adds the two |
| Q7 | EV-86's other half | Stays in Later under EV-86 (non-goal) |
| Q8 | A load check on phase names against the calendars | None: the calendar in use is chosen at run, and a name it lacks holds false |
| Q9 | Recipe names the run finds wrong for its fixture | Kept as written; a rename is a plan edit in the step's commit, quoted in its evidence row |

## 5. Invariants

- **May move:** the new recipes' digest lines (added, one a recipe build; none removed); `api/tungsten-kit.txt` (each step) and `api/tungsten-kit-components.txt` (Step 4); the describe census's shapes and numeric fields (Step 4); 02's `encounters` guard (Step 3); a guard pin the chemistry hooks force (Step 5); `tile_statuses`' saved version (Step 5). Each new value in the step's evidence row.
- **Must not move:** every existing line of `crates/tungsten/tests/fixtures/kit/digests.txt`; 02's other guards; 01's pins (`pit.json`, `play.json`) save a Step 5 hook move explained; `KIT_EVENTS` (32) and `KIT_TAGS`; the kit's determinism pins and the physics hashes; the goldens; `examples/04_sexton`, `crates/tungsten-core`, `templates` and `tools`.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and continue with steps that don't depend on it. The five items are independent; only the close depends on all.
- An existing recipe's digest line or a must-not-move pin moves: the step stops; the move is a behaviour change the plan did not name.
- A gap proves larger than its row's size (S to M, M to L), or needs a core or umbrella change this plan dropped: the step stops with the finding, its game step runs on the row's fallback and the roadmap's forced-change log records it (the roadmap's §6).
- A forced pin outside the step's files: admitted with its reason when the step's own change forces it (a census count, a pinned list); functional code outside the list stops the step.

## 7. Critique

**Round 1.** gpt-6-astra through Codex at xhigh, `--repo`, frugal (output cap 2000, a focus file naming four risks and asking at most 16 commands; it ran 9), 2026-12-18, read at `3b5e5276` with the working tree. Five findings, all right, all applied. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 178.3 s, tokens in 607264 (cached 562963), out 5347 (reasoning 1940), commands 9, output 120.9 KB (largest 39.3 KB), usage 5h 0% → 25%, week 15% → 19%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. A save taken with a room loaded and loaded while the room is away restores that area as kept, its tile rows into the live cells; no load hook runs after a restore, so the next tick drops them | `crates/tungsten-core/src/save/world.rs:1685-1731` (an unloaded saved area kept), `:1375`; `chemistry/tiles.rs:1061-1068`, `:690-697` | Right | §2.5's restore hook moves them into `kept`; A23a; Step 5's `a_save_taken_in_the_room_and_loaded_away_keeps_it_for_the_entry` |
| 1.2 | High. A reservation's replacement (`hold`) drops the old place past `release_place` and `drop_stale`, leaving the old use's status | `ai/smart.rs:1395-1400`, `:1583-1595` | Right | §2.1: a use ends whenever its place goes, at once for `release_place`, a press and `use_advert`, else at the `smart_objects` step's reconcile; A6a; Step 1's `a_use_replaced_by_another_advert_or_dropped_with_its_object_ends` |
| 1.3 | High. A reader after `SIM_PASS` with no cursor reads a crossing again in the next frame's first fixed step | `crates/tungsten-core/src/ecs/event_queue.rs:169-183` | Right | §2.2: a reader keeps an `EventCursor`, the docs saying so; A12 corrected; Step 2's `a_cursor_reads_each_crossing_once_across_frames`, the recipe's counter on a cursor |
| 1.4 | Medium. A sim status's end takes its bands away without `sim_reach`, so leaving them sends nothing | `sim/pass.rs:1238-1241`, `:1263`; `damage/effects.rs:3595`, `:3625`, `:3716-3722` | Right | §2.2 builds status crossings in `sim_reach` and `end_sim_status`; `damage/effects.rs` joins Step 2's files; A7a; Step 2's `an_ending_sim_status_leaves_its_held_bands_with_events` |
| 1.5 | Medium. "Two digest lines" a step miscounts: a line is a recipe build, two for a test over both `DTS` | `crates/tungsten/src/tests/kit_recipes/digests.rs:132-140`; `crates/tungsten/tests/fixtures/kit/digests.txt:736-737` | Right | §3's digest checks by exit code: every pinned line kept, each added line a new recipe's, each new recipe present; A28 |

With round 1, the author's own change: a player's use is kept in a list apart from `Held`, which is `Copy`, indexed and in every bench's place list (A6a), so Step 1 runs 02's `minds` and `squads` guards.

**Round 2**, the last. The same critic at xhigh, `--repo`, frugal (output cap 2000, a focus file naming round 1's five changes and the author's, none rejected, asking at most 12 commands; it ran 6), 2026-12-18, on this plan without §7 and the log. Four findings, all right, all applied; no third round. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 2000), 160.0 s, tokens in 374669 (cached 331013), out 4846 (reasoning 2029), commands 6, output 160.7 KB (largest 77.8 KB), usage 5h 25% → 44%, week 19% → 22%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High. `drop_idle_works` keys a work by holder and object, so a use replaced by another advert on the same object keeps its work | `ai/smart.rs:2063-2088`, `:1924-1928` | Right | §2.1 ends a player's use's work by `end_work`, by holder, with its status; A6a; Step 1's `a_use_replaced_on_its_own_object_ends_its_work` |
| 2.2 | Medium. A reconcile by holder, object, advert and place cannot see the same place taken again through `hold` | `ai/smart.rs:1395-1400`, `:1583-1595` | Right | §2.1: `Reservations`' removal paths move a use to an ended list, drained at once or at the `smart_objects` step; Step 1's `a_place_taken_again_by_reserve_ends_the_use_it_replaced` |
| 2.3 | Medium. A restore with the room loaded at another origin than the save's keeps its cells at the saved origin, which the tick drops | `crates/tungsten-core/src/save/world.rs:1716`; `chemistry/tiles.rs:690-697` | Right | §2.5's restore hook re-keys a map with one live placement to its origin; A23a; Step 5's `a_restore_with_the_room_at_another_origin_moves_its_statuses_there` |
| 2.4 | Medium. `git diff --quiet -- <path>` compares the tree with the index, so a staged guard change passes | git's `diff` without a commit | Right | The guard checks compare with `HEAD`, the step's base; §3's preamble says so |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |

## Follow-ups
