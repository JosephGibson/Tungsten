# Engine and kit: what the body and the fight would work around (`sexton` step 8f) — in progress

- **status:** in progress
- **goal:** Pay eleven rows of the forced-change log in the engine and the kit before the body (Step 9) and the fight (Step 10) build on the game's ways round them: an item that keeps data and wears down, a body that leaves a room in its carrier's hold, a refused use that says why, and eight smaller gaps. Each workaround goes from `examples/04_sexton` in the commit that pays for it, and the game plays as it does today.
- **non-goals:**
  - Step 9's body and Step 10's fight: no graft, weapon, foe, screen or art here.
  - Rows with a step of their own (8, 9, 12, 14–16, 21). Row 9's mover mask is Step 14c's.
  - The other writers of a plain stat that mark no sim (an ability's cost, an air jump's, an advert's stock): one Later line (§2.6).
  - `dead::lay`'s clamp (the roadmap's follow-up for Step 9), and `hud::systems::line` and its helpers, which only tests call since Step 8c.
  - A new dependency, a new perf row, a sitting (`D-226`): no row's workload changes, and the counter guards are the perf checks.
- **files to touch:** by step. Each step: this plan and `docs/plans/sexton/roadmap.md` (its forced-change rows).
  - Step 1: `crates/tungsten-core/src/save/registry.rs`; `examples/02_bench/src/tests/guards/{areas,sim-catchup}.json`.
  - Step 2: `crates/tungsten-kit/src/items/{ground,inventory,item,mod}.rs`, `crates/tungsten-kit/src/{lib.rs,sim/hauling.rs}`, `crates/tungsten-kit/src/tests/{inventory,item,sim_hauling}.rs`; `crates/tungsten/src/tests/kit_recipes/{arpg,rpg}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/02_bench/src/tests/guards/{items,sim-work}.json`; `docs/getting-started.md`; `api/tungsten-kit{,-components}.txt`.
  - Step 3: `crates/tungsten-kit/src/items/{base,inventory,item,mod}.rs`, `crates/tungsten-kit/src/intent/sheet.rs`, `crates/tungsten-kit/src/build/{explain,monsters}.rs`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/{build_explain,describe,inventory,item}.rs`; `crates/tungsten/src/items.rs`, `crates/tungsten/src/tests/items.rs`, `crates/tungsten/tests/fixtures/items/ui/screens/item_tooltip.json`; `crates/tungsten/src/tests/kit_recipes/{arpg,rpg}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `docs/{getting-started,known-issues}.md`; `api/tungsten-kit{,-components}.txt`.
  - Step 4: `crates/tungsten-core/src/{save.rs,save/world.rs,tests/save/area.rs}`; `crates/tungsten-kit/src/motion/carry.rs`; `crates/tungsten/src/areas.rs`, `crates/tungsten/src/tests/areas.rs`; `examples/04_sexton/src/save.rs`, `examples/04_sexton/src/features/{dead/mod.rs,sexton/systems.rs,trip/{components,mod,systems}.rs}`, `examples/04_sexton/tests/game/{dead,main,probes,trip}.rs`; `examples/01_platformer/tests/game/guards/play.json`; `docs/{known-issues,levels}.md`; `api/tungsten{,-core}.txt`; `ROADMAP.md`.
  - Step 5: `crates/tungsten-kit/src/foundation/stats.rs`, `crates/tungsten-kit/src/tests/stats.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/04_sexton/src/features/{hud/{systems,windows}.rs,parish/components.rs}`, `examples/04_sexton/assets/{data/parish/parish.json,data/stats/fuels.json,prefabs/sexton.json}`, `examples/04_sexton/tests/game/{blight,fuels,stages}.rs`; `docs/getting-started.md`; `api/tungsten-kit.txt`; `ROADMAP.md`.
  - Step 6: `crates/tungsten-kit/src/{damage/effects.rs,sim/pass.rs}`, `crates/tungsten-kit/src/tests/sim_pass.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{rpg,top_down}/**` (the recipes' own data); `examples/04_sexton/assets/{manifest.json,data/abilities/sprint.json,data/effects/strain.json}` (the last deleted), `examples/04_sexton/tests/game/{fuels,skeleton}.rs`; `ROADMAP.md`.
  - Step 7: `crates/tungsten-kit/src/{intent/ability.rs,react/cues.rs,lib.rs}`, `crates/tungsten-kit/src/tests/ability.rs`; `crates/tungsten/src/tests/kit_recipes/{arpg,platformer}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/arpg/data/abilities/piston_blow.json`; `examples/04_sexton/src/features/skills/{components,mod,systems}.rs`, `examples/04_sexton/src/features/{hud/{mod,systems,windows}.rs,sexton/{mod,systems}.rs,trip/systems.rs}`, `examples/04_sexton/assets/data/{abilities/{gun,saw,litany,wrack,sprint}.json,tags.json}`, `examples/04_sexton/tests/game/{main,skills,trip}.rs`; `docs/getting-started.md`; `api/tungsten-kit.txt`; `ROADMAP.md`.
  - Step 8: `crates/tungsten-kit/src/{intent/ability.rs,present/character.rs}`, `crates/tungsten-kit/src/tests/{ability,describe}.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{rpg,top_down}/**`; `examples/04_sexton/src/features/sexton/{mod,systems}.rs`, `examples/04_sexton/assets/data/abilities/sprint.json`, `examples/04_sexton/tests/game/fuels.rs`; `docs/getting-started.md`, `DESIGN.md` (`:652`); `api/tungsten-kit{,-components}.txt`; `ROADMAP.md`.
  - Step 9: `crates/tungsten-kit/src/{ai/{behaviour,mind}.rs,nav/navigator.rs}`, `crates/tungsten-kit/src/tests/behaviours.rs`; `crates/tungsten/src/tests/kit_recipes/{shooter,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{shooter,top_down}/**`; `examples/04_sexton/src/{game.rs,features/foes/mod.rs}`, `examples/04_sexton/assets/data/behaviours/hunt.json`; `docs/{getting-started,known-issues}.md`; `api/tungsten-kit-components.txt`.
  - Step 10: `crates/tungsten-kit/src/{overlap/interact.rs,ai/smart.rs,lib.rs}`, `crates/tungsten-kit/src/tests/{interact,meetings,smart}.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/{rpg,top_down}/prefabs/*.json`; `examples/04_sexton/src/features/hud/{mod,prompt}.rs`, `examples/04_sexton/assets/prefabs/sexton.json`; `docs/{getting-started,known-issues}.md`; `api/tungsten-kit{,-components}.txt`.
  - Step 11: `crates/tungsten-core/src/{text.rs,ui/{layout/taffy,node,paint}.rs}`, `crates/tungsten-core/src/tests/ui/**`; `crates/tungsten-render/src/text/{nodes,gpu}.rs`, `crates/tungsten-render/src/tests/{text_nodes,text_batches}.rs`; `examples/04_sexton/src/features/notebook/causes.rs`, `examples/04_sexton/assets/ui/{game/notebook.json,themes/sexton.json}`, `examples/04_sexton/tools/ui.md`; `templates/basic/tests/fixtures/title.png`; `api/tungsten-core.txt`.
  - Step 12: `DECISIONS.md`, `docs/DECISION_INDEX.md`, `ROADMAP.md`, `docs/known-issues.md`; this plan deleted.
- **ordered steps:** (1) the save registry shares its migration steps; (2) an item's data; (3) its condition; (4) a carried body leaves its room, and a run's end; (5) a stat's bounds; (6) fuel and `restore` mark the sim; (7) a refused use as an event; (8) a held trigger that asks its holder to move; (9) a step to a remembered goal; (10) the prompt and the press; (11) a label's tails; (12) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the roadmap's Step 8f done-when holds at the close; the game's own suite, its scripts and a release build play as before; this plan is deleted with its citations and `ROADMAP.md`'s Now line is on Step 9's plan (`body`).

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 8f of [its roadmap](roadmap.md), from its forced-change log and `D-352`. Written 2026-12-25 at `5dd9da8a`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

Since 2026-12-24 a gap the game worked round is a debt with a step that pays it (the roadmap's §2.5): the engine or the kit lands the row's smallest change, the workaround goes in the same commit, no assert changes but those on the workaround's own parts, and a payment that would change how the game plays is not made. A kit item needs recipes in two genres (`D-172`, `D-352`). Step 8 wrote an item's `data` and stopped it: its saved version 2 made two of 02's guards allocate more, since core clones its save registry, migration steps included, at each area restore. Step 1 here ends that, and a probe has Step 2's patch with the pins still.

Six of the changes were built and run in a copy of the tree before this plan was committed: Steps 1, 2, 4, 6, 9 and 11's code (§2.1). The rest are designed from audits whose key lines were read again.

Later steps stand on it: Step 9 keeps a donor's name and seed in `data`, a graft's wear in `condition`, and lifts bodies out of sites; Step 10's weapons and foes use the refused use, the triggers and the remembered goal; Steps 9 to 11's screens use the label and the press.

Decisions: `D-317` (items), `D-320` and `D-343` (areas), `D-319` (the sim's writers), `D-244` (abilities), `D-315` (the interactor), `D-325` (minds, smart objects), `D-147` (text clipping). One new decision amends them at the close (§2.12).

## 1. Audit

Read at `5dd9da8a`. `kit/` is `crates/tungsten-kit/src/`, `core/` is `crates/tungsten-core/src/`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | An area restore clones the whole `SaveRegistry`; an `Entry`'s migration steps are a `BTreeMap`, so each clone allocates once for every component with a step. The steps are never changed after registration | `core/save/registry.rs:407-412`, `:470`; clones at `core/save/world.rs:362`, `:1654`, `:1895` |
| A2 | Step 8's stopped patch was cut at `532b9d17`; ten of its 17 files have changed since. Merged by hand onto today's tree it passes its own tests, both recipes and every guard, with Step 1 under it | §2.1; `perf-runs/debts-probe/data.patch` |
| A3 | Step 8's plan holds the full design of `data` and `condition`; Step 6 of that plan has since landed `wear_again`, the re-wear `condition` needs, with two of its tests | `git show 6d070219:docs/plans/sexton/body-kit.md` §2.2, §2.3; `kit/items/inventory.rs:1025`; `kit/tests/inventory.rs:1826`, `:1983` |
| A4 | A room's object is saved by name: its `Saved` has an authored ID, its area and no prefab. A run's spawn has an ID of the run's counter and a prefab. `take_entity` and `put_entity` already move a run's spawn between areas, as a new entity; a named one is refused | `core/save/id.rs:247-319`, `:356-367`; `core/save/world.rs:260-285`, `:342-422` |
| A5 | An unload despawns every live `Saved` of its area and every entity a name of the area points at; a name whose entity no longer holds its ID is written as `gone`. A room object's prefab is the `class` of the map object with its name | `core/save/world.rs:1477-1492`, `:627-631`; `core/assets/room/compile.rs:245-252` |
| A6 | The areas driver unloads the room left at full cover, for a travel and a leave alike, and clears `current` at a leave's end alone. A run's end clears nothing: `current`, a waiting leave or travel, a kept announcement and the last error outlive it | `crates/tungsten/src/areas.rs:666-667`, `:677-679`, `:365-377` |
| A7 | The old state's `on_exit` runs before the new one's `on_enter`, so a call at a run's end is before the next run's `start` | `crates/tungsten/src/state.rs:847-891` |
| A8 | The kit's unload hooks (population, residents, work) ask each entity's `Saved` area, so one given away before the unload stays live and gets no row | `kit/sim/population.rs:950-958`, `kit/sim/residents.rs:930-943`, `kit/ai/smart.rs:1998-2016` |
| A9 | The bounds are there, crate-private: `Stats::bounds_id` | `kit/foundation/stats.rs:1579` |
| A10 | An effect's `fuel` and a plain `restore` call `set_base` and mark nothing. `tick_entity` runs with its holder's `Effects` taken out, so a mark inside its loop would lose the holder's sim statuses | `kit/damage/effects.rs:6671`, `:4850-4880`, `:6625`; `kit/tests/sim_pass.rs:1561` |
| A11 | `use_with` ends every refused use with a `Used`, and pushes a cue only when a rule names it. A held trigger refuses each step it is held, 60 times a second. `BandCrossed` is an event a game opts into, and a World without its queue builds none | `kit/intent/ability.rs:4031-4051`; `kit/sim/pass.rs:2172-2178` |
| A12 | The form the log suggests, `{ "held": "sprint", "moving": true }`, cannot be used: a one-of shape takes each field alone and refuses two, and a test asks both of every shape | `kit/tests/describe.rs:328-356` |
| A13 | A switch of behaviour never stands the navigator, a known issue with an ignored test; only a `go` turns one on. So a step to a memory alone would leave a foe that breaks a search off walking on | `docs/known-issues.md:17`; `kit/ai/mind.rs:2343`; `kit/tests/behaviours.rs:906` |
| A14 | The prompt draws for every interactor with a focus. What a press runs is decided inside `player_use`, over crate-private reads | `kit/overlap/interact.rs:708-735`; `kit/ai/smart.rs:2467`, `:1570`, `:1615`, `:2116` |
| A15 | A label's ink is cut at its content box, `height` lines high. The face's own ascent and descent reach past a line set low, by `(ascent + descent - line height) / 2` | `core/ui/paint.rs:173-197`; `core/ui/layout/taffy.rs:472`, `:868`; `crates/tungsten-render/src/text/nodes.rs:660` |
| A16 | "Cut at its box's sides alone", the log's first idea, is unsafe: a text taller than its box would show its next line, against `TextOverflow::Clip` and `D-147` | `core/ui/paint.rs:393-401`; `text_bounds_are_the_box_intersected_with_the_clip` |
| A17 | The game's skills fire only with gameplay on top, the shell idle, no change of area and the Sexton alive. The kit's own triggers would also fire in four short windows: a change's 0.25 s fade in, a run change's fades, the frame a pushed screen waits, and a dead man's last frame | `examples/04_sexton/src/features/skills/systems.rs:48-60`, `examples/04_sexton/src/features/sexton/systems.rs:47-68` |
| A18 | Baselines at `5dd9da8a`: `features`' Rust 6,666 lines of code; the describe census 439 numeric fields and 146 one-of probes; the game's suite 129 tests | `tokei`; `kit/tests/describe.rs`; §2.1's runs |

## 2. Design

### 2.1 The drafts

Machine-local, under the git-ignored `perf-runs/debts-probe/`, each cut against `5dd9da8a` and applied from the root by `patch -p1 < perf-runs/debts-probe/<name>`. A draft is a start, not the step: the step still writes the tests and recipes it lacks, and reads every line. Run in order in a copy of the tree, one on top of the other:

| Draft | Step | Holds | What ran on it |
| --- | --- | --- | --- |
| `registry.patch` | 1 | the change whole | 02's guards: `areas` 3,306,010 → 3,294,618 allocated bytes, `sim-catchup` 160,399,740 → 160,346,940, the allocations unmoved (23,049; 2,499,237), no other pin |
| `data.patch` | 2 | the change whole: code, tests, two recipes, digests, pins, `api/`, docs | core's save tests 170 passed; the kit's item, bag, hauling and describe tests 162 passed; both recipes; 01's guards; 02's as above and its own two pins |
| `areas.patch` | 4 | core, the driver, the kit's `carried_by`, the game, their tests; no docs, no `api/`, no pin | core's save tests, 174 passed; the driver's, 24; the game's whole suite, 129, three asserts changed (§2.5); 02's guards with the registry's two falls alone; 01's tour pin, two allocations and 144 bytes lower |
| `marks.patch` | 6 | `effects.rs`, `pass.rs`, the game's data; no tests, no recipes | the kit whole, 2,330 passed; the game's 129; `kit_recipes`, every pinned digest; 02's and 01's guards, no pin moved |
| `goal.patch` | 9 | `behaviour.rs`, `mind.rs`, `navigator.rs`, the game's `foes_hunt` gone; one of Step 9's tests, no recipes | the same runs, and the known issue's ignored test, which passes |
| `tails.patch` | 11 | core's and render's code, two of Step 11's tests; nothing of the game's, no golden | core's UI and text tests, 477 passed; render's, 266; `just visual`'s commands one by one, where the template's title alone moves, by 30 pixels; the four rows of `just perf counters`, each `ok`, before round 2's fixes, which only take overhang away or lengthen a line read right to left |

All six together: every test of `tungsten-core` (2,058 passed), `tungsten-render` (266), `tungsten-kit` (2,331) and `tungsten` (1,543, each recipe's pinned digest and the views' guards in it), the game's 129, and its scripts `walk`, `sortie`, `day`, `notebook`, `menus` and `tools/families/sexton/sprint.json`. Not run on any draft: `ten-days`, `just check`, `just smoke`.

### 2.2 The save registry shares its steps (Q21)

`Entry.steps` becomes an `Rc` of its map, made once at registration. Nothing public changes, and a clone copies a pointer where it copied a map. The two guards whose areas restore fall in bytes; Step 2's three new versions then cost no allocation, which is what stopped Step 8.

### 2.3 An item's data (row 39)

Step 8's §2.2, unchanged: at most 16 names, each a string of at most 200 characters, a number, a bool or a list of at most 32 of those, never `null` or an object; `Item::{with_data,data,data_entries}` and `set_item_data`. Items stack only with equal data. One boxed field, empty until used: an item grows from 120 to 128 bytes. Written only when not empty, so today's saves and digests hold; `inventory`, `ground_item` and `hauling` go to version 2, each with a step that passes version 1 through.

One test is added to the patch's: a save's text from before the step with an item worn, one on the ground and one in a haul, all three loaded in one World.

### 2.4 An item's condition (row 40)

Step 8's §2.3, on today's code: 0 to 1, 1 unwritten, `Item::{with_condition,condition}` and `set_item_condition`. An added, percent, convert, extra or resistance line gives its value × c; a `mul` gives 1 + (v − 1) × c; an `override` stays whole; a count stat's `add` rounds away from 0. At 0 an item gives no line. Its block numbers, grants, handlers and `use` list stand. A worn item is worn again in its place by `wear_again`, unheard: no event, cue or handler. Texts show the scaled number, `explain_item` a `condition 40%` below 1, and the umbrella binds text `item.condition`.

The drafts beside Step 8's records (`perf-runs/body-kit/step-3-drafts/*.py`) were never run, and 11 of their 16 edits still find their place. Two of their tests have since landed (A3); each takes the change of condition as a further case. `condition` joins `data`'s box, so no saved version moves again.

### 2.5 A body that travels, and a run's end (rows 2 and 1)

- **Core: `save::move_entity(world, entity, area: Option<&str>) -> Result<Moved, TakeError>`.** It changes whose the entity is, and nothing else: it stays alive, with its components and the references to it. Its answer, `Moved`, holds the entity, the ID it bears since and the identity it had. A run's spawn keeps its save ID. A room's object takes the run's next ID and its map object's `class` as its prefab, since the room's next spawn takes the name's ID again; the old name then points at no entity, so the unload passes the body by and the record says `gone`. References it waits on follow its new ID. Refused, changing nothing: an area not loaded (`TakeError::NotLoaded`, new), no ID left (`NoId`, new), a name that is no map object's, and what `take_entity` refuses but a waiting command, since the entity stays. Its rustdoc names the losses: fields the room's file set that no save writes are the prefab's after a load, `SpriteVariants` pick again, and a kept record that named it finds nothing.
- **Core: `save::move_back(world, &Moved) -> bool`,** a move's undo: the area, and an object's name with the references it waits on, so a capture reads as before the move but for the run's ID counter, one on, since no ID is given twice. False, changing nothing, while the area is not loaded, while another live entity holds the name, or when the entity bears another ID than its move left it, so neither another's answer nor a stale one is taken. `save::name` cannot do it: it takes the entity as it stands for what a capture writes over.
- **The driver.** At full cover, before the unload, a body its live traveller carries that an area owns is given to none. A travel gives it to the room entered. A leave gives it to the loaded area whose live map holds the landing point, the first by name, or leaves it global on a map that is no area. A change that fails gives it back as it was, by `move_back`. A body core refuses to move, such as one the game named itself, stops the change where it stands with the error kept, since the unload would despawn it. The landing moves it with its carrier, floor and all. A global or an unsaved body stays what it was, so a carried friend never becomes a room's. The kit's `carried_by` asks first whether anything is carried (`World::has_any`), since its query alone cost `guards_areas` two allocations; 01's trolls ask it too, so its tour's pin falls by two.
- **`areas::reset(world)`** forgets the run: the room, a change in flight with its clock stop and fade, a leave or a travel that waits, kept announcements, the last error. It despawns nothing. A call and not a hook on the state: the driver does not know which state owns its rooms, and Sexton's `despawn_rooms` is already the place (A7).
- **The game.** `bring_home`, `dead::spawn` (its last caller) and the leave's workaround go; `set_down` at the gate stays, a rule of the game's. `Trip` loses `room` and `saved_room`: `trip::room(world)` reads the driver. `despawn_rooms` calls `reset`. `dead::spawn`'s two test callers take a helper in `tests/game/main.rs`.
- **Asserts that change,** each on a workaround's own part: `probes.rs`' "the site's own is gone" becomes "the body he lifted"; `trip.rs`' two that the driver still names the site become that it names none.

### 2.6 A stat's bounds (row 10) and the sim's marks (row 23)

- **`Stats::bounds(&self, stat: &str) -> Option<(f32, f32)>`,** beside `get`, an end it lacks infinite. The skills' windows read a fuel's own finite `max` as its full; `full` stays in `parish.json` for `stamina`, whose full is `max_stamina`, and goes for `supply` and `faith`. `faith_cap` goes, since nothing else reads it; `supply_cap` stays, the end `salvaged` restores to. `hud::systems::line` loses its `max` parameter, and its three test calls their `1.0`.
- **The marks.** `sim::pass::reads(world, entity, stat)` asks whether a stat the entity has reads the plain stat in its sim: a motion's input, a derived stat's source, a line's amount. `tick_entity` notes a burn or a restore that moved such a stat and marks once, after the effects are back in place (A10); a `restore` payload marks as it lands. An entity whose sim reads none of it is marked never, so no guard moves.
- **The game.** `strain`, its manifest entry and its payload line go; `wind` stays, since a band on a plain stat is a load error. The winded band then flips a step sooner, and clears at rest at the next landing of `stamina_regen` where it could wait up to a world hour: the row's own fault, mended.
- **Left, one Later line:** three more writers of a plain stat mark nothing, an ability's cost (`intent/ability.rs`), the platformer's air jump and an advert's stock.

### 2.7 A refused use (row 11)

- **`AbilityRefused { entity, name, reason: Used, stat: Option<String>, tag: Option<String> }`,** `#[non_exhaustive]`, sent by `use_with` for every refused use of an ability the entity owns, whoever asked. `stat` is the cost's for `NoCost`; `tag` for `Blocked` is the first of the ability's `blocked_by`, which its load keeps by name, that the user carries. A game opts in by `register_event`, as with `BandCrossed` (A11): with no queue nothing is built, and no guard moves. The cue stays as it is.
- **The game.** `gun`, `saw`, `litany` and `wrack` take `action` triggers on their slots. Two systems replace `cast`: `given`, before `ability_tick`, and `told`, after it.
  - `given` keeps two tags on the Sexton: `state.given` while the forbidden skill's fuel stands at its cap, by the window's own `spent`; and `state.away` while any of `cast`'s four gates is shut (A17). `wrack` is blocked by both, and with both carried the refusal names `state.away`, the first by name; the other four abilities by `state.away`. The block is asked before the cooldown, the charge and the cost, so a shut window refuses as `Blocked` alone. That keeps the four windows shut, so the game plays as today.
  - `told` reads both events for the parish's skills on the Sexton and applies a step's in the parish's order, since abilities fire in the prefab's, which has the saw before the gun: a use takes its word in the annals and lights its window; a refusal becomes the `Refusal`; one blocked by `state.away` says nothing, as today.
- **One press counts that is lost today.** `cast` drops a press whose slot the step before read as down, its guard against a press that two steps of one frame both read; the fixed view of input now gives each press to one step (`core/input.rs:740`, `:776`). So a slot let go and pressed again inside one step is a second press, used or refused aloud as one a step later is today (Q10).
- `Why` goes: `Refusal.why` is a `Used`, `Blocked` worded `refused.lost`. `cast`, `spent` and `EDGE` go with it.
- **Asserts:** the five that name `Why` in `skills.rs` and `trip.rs` name the `Used` instead, and mean the same.

### 2.8 A held trigger that asks its holder to move (row 22)

- **`{ "held_moving": "<slot>" }`,** `Trigger::HeldMoving(String)`, a fifth form beside `held` (A12). Its slot is down while held or pressed that step, as the game's own system reads it, so a tap let go between two steps, or in a hit stop, still runs once; a plain `held` drops one, and stays as it is. It fires while the slot is down and its holder goes: its `Intent` moves it or its navigator is on, and its `Velocity` is at or over `CharacterAnimator`'s own 10 px/s, so a wall and a stalled path stop it. A step it does not go is no use and no refusal. A weapon that charges or spins up keeps `held`.
- **The game.** `sprint` takes the trigger and `state.away`; `sexton::systems::sprint` and its registration go. No test holds the sprint today, so one is added: held while he walks he spends stamina, held while he stands or against a wall he spends none.

### 2.9 A step to a remembered goal (row 46)

- **`{ "go": { "remembered": { "within": 6, "sense": "heard" } } }`,** the navigator's own `Remembered`: `within`, in seconds, asked for, and `sense` optional. Done at the goal, or when the memory fades on the way; failed with no path, no navigator or nothing remembered. Its navigator stays on, as after every `go`: a memory that wakes in a later step of the same behaviour is walked to at once, as the game's foe does today through all of `hunt`.
- **`start` stands the holder** at every behaviour's start, a `machine`'s too, by the `stand` a behaviour's end calls: its navigator off, its walker's goal cleared and the walker off, its movement zero. So a switch to one with no `go` stops the walk (A13), a leading `go` takes it up again in the same step, and the known issue narrows to an abort's walk until the next choice. Not in `end`: a behaviour's own cooldown stop would then come early in the game's `dark` tests.
- **The game.** `hunt.json` is the search, the walk to what he last sensed and the wait; `foes_hunt` and its plugin go.
- **What it asks of a game:** a prefab's navigator, or a walker given its goal in code, meant to run under a behaviour with no `go` now stops as the behaviour starts. The two examples, the template and every recipe hold as they are (§2.1).

### 2.10 The prompt and the press (row 55)

- **`"prompt": false`** on an interactor (`Interactor::with_prompt`), true by default: the kit draws none for it. The component is unsaved.
- **`press_use(world, object, presser) -> Option<PressUse<'_>>`,** `#[non_exhaustive] enum PressUse { Runs(&Advert), Holds(&Advert), Refused(&Advert, UseRefused) }`: what a press would do now, by the same reads as `player_use`, which settles the sim and then asks it. So between steps the two differ by what a step does before its presses: a crossing the sim has yet to land, and a place whose holder has left, which reads as taken until the step's own clean-up. When nothing would run, it names the first advert offered to the presser, `OutOfStock` before `Full`: the order the press asks in, and what the game's prompt says today. `None` with no advert for the presser. It reserves nothing.
- **The game.** `sexton.json` turns the kit's prompt off; `prompt::quiet` and its registration go; `offer` asks `press_use` in place of its own pick. Its asserts stand.

### 2.11 A label's tails (row 56)

- **`TextMetrics` gains `overhang`,** how far the face reaches under the last line: half of ascent plus descent less the line's height, never under 0, filled by render's `line_metrics` from the last line it draws, and 0 when the box's height cuts lines off after it or nothing measures. The commit, whose metrics are the run's own after a shrink, keeps it on the node when the text fits its content box in height, in the place of that box's `Option` tag, since the node's size is pinned (`NODE_SIZE`) and the views' guards count it. `text_command` adds it under the run's rect, at the run's scale, after that rect has shrunk about its centre to its scale step, so no run moves. The content box, which the caret reads too, stands, and so does every layout; a text taller than its box, and `TextOverflow::Clip`, are as today (A16). A text that reveals bounds each line by itself (`gpu.rs`'s `reveal_bounds`): its last line, read either way, runs to the text's own bounds, so its tails come with their letters; an inner line's tails come with the line under it, as today. The seam stands: render fills core's `TextMetrics` as it does now.
- **What moves:** one golden, the template's `title.png` (tolerance 0), whose `g` and `p` gain a row of pixels. Every other golden of `just visual` holds.
- **The game.** `TAILS` goes, and the notebook's and the notice's lines take their words' own height: `sexton.json`'s notice line 28 → 22, `notebook.json`'s `said` 31 → 29.75 and `how` 27 → 24.5, with their margins and padding; `tools/ui.md`'s "Tails" says so.
- **A cost to watch:** a box drawn just under a Grenze label now overlaps its ink's bounds, and can end a text batch. `text_renders` is pinned at 2 for the `template` and `e01-area-clearing` rows, and holds on the draft.

### 2.12 The decision

One, `D-35[8]`, at the close: the contracts of §2.3 to §2.11 that landed, amending `D-317` (data, condition, version 2), `D-320` and `D-343` (`move_entity`, a carried body, `reset`), `D-319` (which writers mark, and that a writer's caller settles first, which `docs/known-issues.md:45` asks for), `D-244` (`AbilityRefused`, `held_moving`), `D-325` (`go` to a memory, `start`'s stand, `press_use`), `D-315` (`prompt`) and `D-147` (the overhang).

## 3. Steps

**Every step 1 to 11** passes, each → exit 0: `cargo fmt --all -- --check`; `just capped just check`, which runs the game's suite, every recipe with its pinned digest and both examples' guards; `just repo-check`; and with a public item changed `just api`, then `just api-check`. `/code-review medium` reads its diff before the commit. New behaviour is test-first, its test's failure quoted. Heavy commands go through `just capped`, `just smoke` and `just visual` alone. It marks its rows `landed` in the forced-change log with its commit, and takes its Later lines out of `ROADMAP.md`.

- `KIT` is `cargo test --locked -p tungsten-kit --lib --`, `CORE` the same of `tungsten-core`, `UMB` of `tungsten`. After each, the names; the count it prints is the count of names given.
- `GAME` is `cargo test --locked -p example-04-sexton`: exit 0, `0 failed`, no assert changed but those §2 names, each quoted in the evidence row.
- `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`.
- **DC**, the digest check, with `P` = `crates/tungsten/tests/fixtures/kit/digests.txt` and `N1`, `N2` the step's two recipes as `<genre>::<test>`, their lines written by `TUNGSTEN_KIT_DIGESTS=write` on those two alone, each → exit 0: `git show HEAD:P | rg -qvxFf P; test $? -eq 1` (no pinned line moved); `rg -vxFf <(git show HEAD:P) P | rg -qv '^(N1|N2)#'; test $? -eq 1` (each new line a new recipe's); `rg -q '^N1#' P && rg -q '^N2#' P`.
- **PINS**, the guard check → exit 0, printing the lines the step names and no other, one for each count of a pin that differs from the last commit's:

```sh
python3 -B -c "
import json,subprocess
for p in subprocess.check_output(['git','ls-tree','-r','--name-only','HEAD'],text=True).split():
    if '/guards/' not in p or not p.endswith('.json'): continue
    old=json.loads(subprocess.check_output(['git','show','HEAD:'+p])); new=json.load(open(p))
    assert old.keys()==new.keys(), p
    for k in new:
        if new[k]!=old[k]: print(p.split('/')[-1], k, new[k]-old[k])"
```

A test's name below is the step's to keep or better; what it proves is not. What has cost earlier plans a run, for this ground: events need an `EventCursor`, and a queue keeps one frame's; a new `arpg` manifest entry moves every `arpg` digest line; a new `&mut self` method on `Stats` needs its case in `known_changes`; a one-of form is `rg`ed in every crate's tests as the "unknown" example; pass `Ok` itself to `.step(1, Ok)`; `cargo test` takes one filter before `--` and exits 0 when none matches; `docs/LLM_INDEX.md` has about 14 bytes left and `AGENTS.md` 5; a scratch copy needs its own target folder.

### Step 1: The save registry shares its migration steps

- **Files:** Step 1's list in the header, as each step's below.
- **Change:** §2.2, `registry.patch`; its two pins by `TUNGSTEN_GUARDS_WRITE=1` on those guards alone. Sets this plan's `status: in progress`.
- **Done-when:** `CORE save` → exit 0; PINS → `areas.json allocated_bytes -11392` and `sim-catchup.json allocated_bytes -52800`.
- **Commit:** `perf(core): the save registry's clones share their migration steps`
- **Moves:** the two pins' bytes.

### Step 2: An item's data

- **Change:** §2.3, `data.patch`, then the test it lacks. Row 39.
- **Done-when:**
  - `KIT item_data_round_trips_and_is_unwritten_when_empty item_data_refuses_a_bad_name_a_null_an_object_and_past_its_bounds items_stack_only_with_equal_data an_item_is_128_bytes a_stack_laid_over_cells_keeps_its_data_in_each set_item_data_writes_or_removes_a_held_items_value a_version_1_bag_and_ground_item_load_and_version_3_is_refused a_version_1_cargo_loads_and_version_3_is_refused a_save_from_before_item_data_loads_one_worn_one_laid_and_one_hauled` → `9 passed`.
  - `UMB arpg::a_brass_arm_keeps_its_donor_on_the_ground_and_through_a_save rpg::a_labelled_flask_keeps_to_its_own_stack` → `2 passed`; DC on the two.
  - PINS → `items.json allocated_bytes 184` and `sim-work.json allocated_bytes 960`, so `areas` and `sim-catchup` keep Step 1's.
- **Commit:** `feat(kit): an item instance keeps data of its own`
- **Moves:** `inventory`, `ground_item` and `hauling` to saved version 2; an item's size, 120 to 128 bytes; the two pins; digest lines added; `api/`.

### Step 3: An item's condition

- **Change:** §2.4: tests, the field and its reads, the scaled `ItemLine::build` and `local_term` (`items/base.rs`) that `built` passes the condition to (monsters keep the full form), the re-wear, the explain and the binding with the fixture tooltip's label; the census's count and message; `known-issues.md:40` says a change of condition reads `status_strength` again too. Row 40.
- **Done-when:**
  - `KIT each_kind_of_line_scales_by_its_items_condition an_item_at_condition_0_gives_no_line_and_its_bases_block a_count_line_rounds_away_from_0_and_never_past_its_value a_lines_own_text_shows_its_scaled_number condition_round_trips_refuses_out_of_range_and_parts_stacks a_condition_past_whole_panics set_item_condition_wears_the_item_again_in_its_place_unheard set_item_condition_refuses_an_empty_place_and_a_nan a_worn_rate_line_settles_at_the_change_of_condition explain_item_shows_a_condition_below_1_beside_the_scaled_lines` → `10 passed`; `KIT a_worn_items_lines_keep_their_places_through_a_change_and_a_restore a_dead_wearers_item_is_worn_again_and_kept_through_a_restore` → `2 passed`, each with a change of condition.
  - `UMB a_worn_down_items_tooltip_shows_its_condition` → `1 passed`; `UMB arpg::the_worn_wand_weakens_with_its_condition_and_saves rpg::a_charm_wears_down_to_nothing_and_is_mended` → `2 passed`; DC on the two; PINS → nothing.
- **Commit:** `feat(kit): an item's condition scales its lines`
- **Moves:** the census's 439 numeric fields to 440; digest lines added; `api/`.

### Step 4: A carried body leaves its room, and a run's end

- **Change:** §2.5, `areas.patch`; `docs/levels.md:72` gains the carried body and `reset`; `docs/known-issues.md:135` names `move_entity` as how a game re-homes a drop. Rows 1 and 2; the Later lines "The areas driver forgetting" and "A leave that keeps".
- **Done-when:**
  - `CORE a_rooms_object_moved_out_saves_there_and_is_gone_from_its_rooms_record a_moved_object_keeps_the_references_it_waits_on a_moved_object_is_given_back_its_name_and_its_record move_entity_refuses_what_it_cannot_move` → `4 passed`.
  - `UMB a_travel_takes_a_carried_body_into_the_room_it_enters_and_back a_leave_gives_a_carried_body_to_the_area_it_lands_in_or_none a_change_that_fails_leaves_a_carried_body_as_it_was a_body_that_cannot_leave_stops_the_change a_traveller_gone_by_the_cover_takes_nothing_along reset_forgets_the_run_the_driver_was_in` → `6 passed`.
  - `GAME`, with `the_dead_he_carries_from_the_site_reach_town`: the body he lifted is the one in his hold in town, the town's, and out of the site's record. PINS → `play.json allocations -2` and `play.json allocated_bytes -144`.
  - `CLI run --script scripts/walk.json` and `CLI run --script scripts/sortie.json` → exit 0.
  - `rg -q 'bring_home|saved_room|dead::spawn' examples/04_sexton/src examples/04_sexton/tests; test $? -eq 1` → exit 0.
- **Commit:** `feat(areas): a body goes with its carrier, and a run's end resets`
- **Moves:** `api/`; three asserts of the game (§2.5); 01's tour pin.

### Step 5: A stat's bounds

- **Change:** §2.6's first and its part of the game. Row 10; the Later line "A public read of a declared stat's bounds".
- **Done-when:**
  - `KIT bounds_reads_a_stats_two_ends_an_open_one_and_none` → `1 passed`; `UMB rpg::a_pilgrims_food_reads_its_declared_bounds top_down::a_scavengers_rest_reads_its_declared_bounds` → `2 passed`; DC on the two; PINS → nothing.
  - `GAME`, with a new test in `fuels.rs`: each skill's window is full at the value it is full at today, and a save that still holds `faith_cap` loads (Q6).
  - `rg -q 'faith_cap' examples/04_sexton/src examples/04_sexton/assets; test $? -eq 1` → exit 0.
- **Commit:** `feat(kit): a public read of a stat's bounds`
- **Moves:** digest lines added; `api/`.

### Step 6: Fuel and `restore` mark the sim

- **Change:** §2.6's second, `marks.patch`, its tests and recipes. Row 23; the Later line "Fuel and restores that mark", with the one §2.6 adds in its place.
- **Done-when:**
  - `KIT a_burn_flips_the_band_that_reads_its_fuel a_restore_flips_the_band_that_reads_its_stat_as_it_lands a_burn_no_sim_event_reads_marks_nothing a_periodic_restore_keeps_its_holders_sim_status_spans` → `4 passed`; the third with two holders under one table, of which the one without the stat that reads the fuel is never marked.
  - `UMB top_down::a_couriers_wind_goes_as_its_dash_burns_and_returns_at_rest rpg::a_storm_lantern_gutters_on_low_oil_until_it_is_refilled` → `2 passed`, each tag asserted while the fuel still burns, since an effect's end marks already; DC on the two; PINS → nothing.
  - `GAME`, with new tests in `fuels.rs`: `state.winded` comes as his stamina falls under its band and clears at rest with no skill used; a save with a `strain` running loads (Q6). `CLI run --script tools/families/sexton/sprint.json`, which pins the frames he is winded at, → exit 0.
  - `rg -q 'strain' examples/04_sexton/assets/data examples/04_sexton/assets/manifest.json; test $? -eq 1` → exit 0.
- **Commit:** `feat(kit): an effect's fuel and restore mark their holder's sim`
- **Moves:** digest lines added; `state.winded` a step sooner, and cleared at rest.

### Step 7: A refused use

- **Change:** §2.7. Row 11; the Later line "A refused use as an event".
- **Done-when:**
  - `KIT a_refused_use_tells_its_reason_its_stat_and_the_tag_that_blocked_it no_refused_use_is_told_without_its_queue` → `2 passed`: every `Used` but the first and `NoAbility`; of three tags in `blocked_by` with two carried, the first of them by name.
  - `UMB arpg::a_refused_blow_names_the_mana_it_wants_or_the_tag_that_locks_it platformer::a_mage_short_of_mana_is_told_so_by_its_own_press` → `2 passed`; DC on the two; PINS → nothing.
  - `GAME`: `each_fuels_cost_refuses_at_empty_with_its_reason` also uses the wrack just under its cap; new tests press each skill in each of the four windows of A17 and want nothing used, spent or refused; the gun and the saw at once with both empty, wanting the refusal shown today, the saw's; and the gun on two steps running, wanting one shot and its cooldown's refusal (Q10).
  - `CLI run --script scripts/sortie.json` → exit 0; `rg -q 'enum Why|Why::|fn cast' examples/04_sexton/src examples/04_sexton/tests; test $? -eq 1` → exit 0.
- **Commit:** `feat(kit): a refused use is an event with its reason`
- **Moves:** digest lines added; `api/`; the five asserts that name `Why`.

### Step 8: A held trigger that asks its holder to move

- **Change:** §2.8. Row 22; the Later line "A held trigger that asks".
- **Done-when:**
  - `KIT a_held_moving_trigger_fires_while_its_holder_goes a_held_moving_trigger_follows_an_on_navigator a_held_moving_trigger_at_rest_or_at_a_wall_tries_nothing a_tap_on_a_held_moving_trigger_fires_once a_one_of_shape_takes_each_field_alone_and_refuses_two` → `5 passed`; the fourth with a tap let go between two steps and one let go in a hit stop.
  - `UMB top_down::a_sprinter_spends_no_stamina_standing_or_into_a_wall rpg::a_warden_runs_only_while_it_goes` → `2 passed`; DC on the two; PINS → nothing.
  - `GAME`, with a new test in `fuels.rs`: the sprint spends as he walks by the keys and by a click, and nothing as he stands, at a wall or on a change of area.
  - `CLI run --script tools/families/sexton/sprint.json` → exit 0; `rg -q 'pub fn sprint|systems::sprint' examples/04_sexton/src; test $? -eq 1` → exit 0.
- **Commit:** `feat(kit): a held trigger that asks its holder to move`
- **Moves:** the census's 146 one-of probes to 147; digest lines added; `api/`.

### Step 9: A step to a remembered goal

- **Change:** §2.9, `goal.patch`, its tests and recipes; the known issue's test no longer ignored and `docs/known-issues.md:17` narrowed to an abort's walk until the next choice; `:185` gains the form. Row 46.
- **Done-when:**
  - `KIT a_switch_to_a_behaviour_without_a_go_stops_the_walk_to_the_released_place a_go_to_a_memory_ends_at_its_goal_or_as_it_fades a_go_to_a_memory_fails_with_nothing_remembered_no_path_or_no_navigator a_remembered_go_reads_its_two_fields_and_refuses_others a_walker_stands_as_its_minds_behaviour_starts` → `5 passed`, none ignored: the second also wakes the memory again in the `wait` after its `go`, and wants the walk taken up; the fourth refuses a goal with no `within`; the fifth has a side-on walker with a goal of its own at a first choice, at a switch and under a `machine`, and a haul whose leading `go` to its cell still walks.
  - `UMB top_down::a_searcher_walks_to_where_it_lost_the_sneak_and_gives_up shooter::a_sweeper_walks_to_the_shot_it_heard_and_breaks_off_to_fight` → `2 passed`; DC on the two; PINS → nothing.
  - `GAME`, no assert changed; `CLI run --script scripts/sortie.json` → exit 0; `rg -q 'foes_hunt|FoesPlugin' examples/04_sexton/src; test $? -eq 1` → exit 0.
- **Commit:** `feat(kit): a behaviour walks to what its mind remembers`
- **Moves:** digest lines added; one line of `api/tungsten-kit-components.txt`.

### Step 10: The prompt and the press

- **Change:** §2.10; `docs/known-issues.md:231` says `press_use` names a full object. Row 55.
- **Done-when:**
  - `KIT an_interactor_with_no_prompt_draws_none_and_presses_as_before press_use_says_what_the_press_then_does press_use_refuses_an_unwilling_host` → `3 passed`; the second reads, presses and compares, a row for each outcome and each `UseRefused` a press can meet, one for a place just left, read as taken before the step that frees it, and three with several adverts refused: a short one before a full one, the reverse, and one both short and full.
  - `UMB rpg::a_tap_says_what_a_press_would_pour_or_why_not top_down::the_porter_reads_the_well_free_or_taken_before_it_presses` → `2 passed`; DC on the two; PINS → nothing.
  - `GAME`, no assert changed; `CLI run --script scripts/day.json` → exit 0; `rg -q 'prompt::quiet|short_of' examples/04_sexton/src; test $? -eq 1` → exit 0.
- **Commit:** `feat(kit): a prompt to turn off, and what a press would do`
- **Moves:** digest lines added; `api/`.

### Step 11: A label's tails

- **Change:** §2.11, `tails.patch`, its tests and the game; `crates/tungsten-render/AGENTS.md` read first. Row 56.
- **Done-when:**
  - `cargo test --locked -p tungsten-render --lib -- a_low_lines_overhang_is_its_faces_reach a_low_line_keeps_its_tails a_revealing_last_line_shows_its_tails` → `3 passed`: Inter at 16 on a line of 14 reaches 2.68 past it, 0 once the box cuts a line off, whichever of them is low; a last line that reveals, left to right or right to left, shows its tails, and an inner one nothing of the next. `CORE an_overhang_moves_no_layout_and_no_scaled_run a_text_taller_than_its_box_shows_no_more_of_it a_panel_under_a_tail_draws_over_it` → `3 passed`.
  - `just visual` → fails on the template's title alone; its capture (`tungsten-template-title.png` in the system's temporary folder) looked at, then copied over the fixture; `just visual` → exit 0; `git diff --name-only HEAD -- '*.png'` → `templates/basic/tests/fixtures/title.png` alone.
  - `WGPU_BACKEND=vulkan just perf counters` → exit 0, its four rows `ok` (§2.11).
  - `GAME`, with `fit.rs` and `notebook.rs` as they are; the notebook and the notice rendered (`CLI render --screen`) before and after, linked in the evidence row; `rg -q 'TAILS' examples/04_sexton/src; test $? -eq 1` → exit 0.
- **Commit:** `fix(ui): a label keeps the tails of its last line`
- **Moves:** the one golden; `api/`.

### Step 12: Close

- **Change:**
  1. The decision (§2.12) under the tungsten-decision skill, a commit of its own, `docs(decisions): record the engine's and kit's paid debts`, with each amended entry's marker, the index rows and `docs/known-issues.md:45`'s row out.
  2. The roadmap: Step 8f's plan line to `debts`, landed; the evidence row; the forced-change rows checked against their commits; each follow-up that waits on this step out only where its step landed (the dead and the gate, Step 4; an item's own data, Steps 2 and 3), and the tallow's says the bounds are there only with Step 5. A skipped step keeps its row, its follow-up and its Later line, with the finding. `ROADMAP.md`: any Later line of a landed step still there, the Now line to Step 9's plan, `body`, naming what it then lacks.
  3. The checks, a release build for the owner, this plan deleted.
- **Done-when:** `cargo test --locked -p tungsten-core`, `cargo test --locked -p tungsten-kit` and `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, the two new recipes of each step 2, 3 and 5 to 10 that landed `ok`; `GAME`; `test "$(tokei examples/04_sexton/src/features -t Rust -o json | jq .Rust.code)" -lt 6666` → exit 0, both numbers quoted; `just check`, `just repo-check`, `just ctx`, `just smoke` and `just visual` → exit 0; `CLI run --script scripts/<s>.json` for `day`, `menus`, `notebook`, `sortie`, `ten-days` and `walk` → exit 0; `rg -q 'plans/sexton/debts' ROADMAP.md docs crates examples; test $? -eq 1` → exit 0.
- **Commit:** `docs: close debts, sexton step 8f landed`
- **Ends with:** the commits, the evidence, what the owner should try, about ten minutes from the release build (a body carried home from the site and laid in the chapel; each skill used and refused; the sprint, standing and walking; a foe that loses him; the prompts at a cot, a board and the engine; the notebook), and Step 9's plan prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Whose a carried body is after a leave | The loaded area whose live map holds the landing point, so Sexton's is the town's with no call; on a map that is no area, none's. An area named by the leave would change a call two games make |
| Q2 | `reset` as a call, or a hook on the state | A call. A game that forgets it has today's behaviour |
| Q3 | Whether the kit's triggers may fire in the four windows the game shuts today (A17) | No: `state.away` keeps them shut, about eight lines, since a payment may not change how the game plays (the roadmap's §2.5) |
| Q4 | Whether `AbilityRefused` goes out for an ability the entity does not own | No, as its cue: there is no ability to name |
| Q5 | Whether a use refused each step of a hold is thinned | No: the event is opt-in and says what happened. The cue's `min_interval` thins what is shown |
| Q6 | A game save that holds `faith_cap`, or a `strain` still running | It loads, by the tests of Steps 5 and 6. If one is refused, `examples/04_sexton/src/save.rs` joins that step and its `SCHEMA` goes from 9 to 10, as the game has done before |
| Q7 | Whether `start` stands a walk under a `machine` behaviour too | Yes: one rule; a machine that walks sets its own goal |
| Q8 | The top of a label's first line, cut the same way | Left. Capitals fit; an accent on one may lose its tip, and no text here has one |
| Q9 | A row whose payment stops | It stays as it is in the log with the finding, the others land, and the close names what Step 9 or 10 then lacks |
| Q10 | A slot let go and pressed again inside one step, which `cast` drops today (§2.7) | It counts, as any later press does. Keeping the drop would keep the workaround's own state for a press no hand makes at 60 frames a second; at 20 frames a second it is a press lost |

## 5. Invariants

- **May move:** the saved version of `inventory`, `ground_item` and `hauling`, 1 to 2, and an item's 120 bytes to 128 (Step 2); four guard pins, in `allocated_bytes` alone (Steps 1 and 2); 01's `play.json`, two allocations and 144 bytes fewer (Step 4); the census's 439 to 440 (Step 3) and 146 to 147 (Step 8); digest lines added, two recipes' a step (Steps 2, 3, 5 to 10); `title.png` (Step 11); `api/`; the game's asserts §2.5 and §2.7 name. Each new value is in its step's evidence row; a skipped step moves none of its own.
- **Must not move:** every digest line pinned today; every other count of every guard; the other goldens; 01's, 03's and the template's code and tests; any perf row's workload; an item, a save, a prefab or a screen that uses none of the new fields; how the Sexton's game plays, but for row 23's own fault mended and Q10's press.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and carry on. Step 3 needs Step 2, which needs Step 1; Step 8 needs Step 7's `state.away`; every other step stands alone.
- `guards_areas` or `guards_sim_catchup` allocates more often than today after Step 2: Steps 2 and 3 are taken back and rows 39 and 40 stay `open`, the plan closing without them (the roadmap's Step 8f).
- A pinned digest line, or a pin §5 does not name, moves: the step stops, since that is a change of behaviour this plan did not name.
- A row proves larger than its size in the log, or needs a new dependency or a change of the core/render seam: the step stops with the finding, and the game keeps its way round it.
- A step would need an assert of the game changed that §2 does not name: the step stops and its row stays `worked around`, saying so.
- A forced pin outside a step's list (a census count, a pinned list) joins it with its reason; functional code outside the list stops the step.

## 7. Critique

**Round 1,** 2026-12-25. gpt-6.3-astra through Codex at xhigh, `--repo`, read at `5dd9da8a` with this plan untracked, under a focus file naming §2.5 with its draft, §2.7 with §2.8, §2.11, §2.9, §2.6, §2.10 and §3's checks. Ten findings, all right, all applied, and the drafts changed and run again (§2.1). Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 213.0 s, tokens in 975739 (cached 909984), out 8008 (reasoning 2390), commands 18, output 180 KB (largest 14.8 KB), usage 5h 0% → 7%, week 26% → 27%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. A body core refuses to move goes on the ground of the room that unloads, and is despawned with it | `areas.patch`'s `take_along`; `core/save/world.rs:1477-1492` | Right | The change stops where it stands with the error kept (§2.5); a test in Step 4 |
| 1.2 | High. A failed journey leaves a room's object a run's spawn: a new ID, its name gone, its variant picked again; the test ran its second failure on a body the first had changed | `core/save/id.rs:247-319`; `core/save/world.rs:627-631`; `areas.patch`'s tests | Right | `save::move_back` (§2.5); each failure on a body of its own, its identity, name and record compared. The run's counter stays one on, since an ID is never used twice |
| 1.3 | Medium. The sprint also reads a press, so a tap let go between two steps, or in a hit stop, works today and a held trigger drops it | `examples/04_sexton/src/features/sexton/systems.rs:55-56`; `kit/intent/ability.rs:4810`; `kit/intent/action_input.rs:478-480` | Right | The new form's slot is down while held or pressed (§2.8); a test in Step 8 |
| 1.4 | Medium. Two skills refused in one step would show the other refusal, since abilities fire in the prefab's order | `parish.json:31-34`; `sexton.json:19`; `kit/intent/ability.rs:4740` | Right | `told` applies a step's events in the parish's order (§2.7); a test in Step 7 |
| 1.5 | Medium. The preview can differ from the press with no crossing: a step frees the places left before it reads its presses | `kit/ai/smart.rs:2418-2433`, `:2436-2460` | Right | §2.10 says what a read between steps shows; a row in Step 10's test |
| 1.6 | Medium. A text that reveals bounds its lines by themselves, so a revealed `g` gets its tail with the line's last letter | `crates/tungsten-render/src/text/gpu.rs:352-430`; `examples/04_sexton/src/shell/game_over.rs` reveals | Right | The last line's band runs to the text's bounds (§2.11), in `tails.patch`; an inner line's stays, since more would show the next line's tops |
| 1.7 | Medium. `within` is asked for, where §2.9 called both fields optional | `kit/nav/navigator.rs:122-131` | Right, the text's fault | §2.9; Step 9's test refuses a goal without it |
| 1.8 | Medium. `stand` also clears a walker's goal and the movement | `kit/ai/behaviour.rs:429-466` | Right | §2.9 names all three, with what it asks of a game; a test in Step 9. The kit, the recipes and 01 pass with it (§2.1) |
| 1.9 | Medium. The close asks for 16 recipes after §6 lets steps be skipped | §3's Step 12, §5, §6 | Right | Both count by the steps that landed |
| 1.10 | Low. `reads` asks the whole table, so it marks a holder without the stat that reads | `kit/sim/pass.rs:1659`, `:1772`, `:1970` | Right | It asks the stats the holder has (§2.6), in `marks.patch`; the test holds two holders |

**Round 2,** 2026-12-25, since round 1 changed mechanisms. The same critic at xhigh, `--repo`, read at `5dd9da8a` without §7 and the log, under a focus file naming round 1's changes. Nine findings, eight right and one half right, all applied; four changed the drafts, whose new tests each fail with their mechanism taken out, and every suite ran again (§2.1). No third round. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 194.7 s, tokens in 696886 (cached 640801), out 7336 (reasoning 3203), commands 14, output 130.4 KB (largest 13.1 KB), usage 5h 7% → 13%, week 27% → 28%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High. A failed journey spends a save ID, where §2.5 says a capture reads as before | `core/save/id.rs:181-187`; `core/save/world.rs:728` | Right, the text's fault: an ID is never given twice, a gap breaks nothing, and another may have been given since | §2.5 names the counter; the test compares the whole save but for it, with a spawn between the move and its undo |
| 2.2 | Medium. `move_back` takes any free name's identity for any entity | `areas.patch` | Right | `move_entity` answers with a `Moved` that binds the entity and its ID; two moves at once and a stale answer are in the test |
| 2.3 | Medium. `cast` drops a press on the step after its slot was down; the kit's trigger tries it | `examples/04_sexton/src/features/skills/systems.rs:63-70`; `core/input.rs:740`, `:776` | Right | Named in §2.7, with Q10's default; a test in Step 7 |
| 2.4 | Medium. A last line read right to left returns before the draft lengthens it | `crates/tungsten-render/src/text/gpu.rs:388-393` | Right | Both ways share one bottom, in `tails.patch` with its test |
| 2.5 | Medium. The fit reads the lines drawn, the overhang the last line stored | cosmic-text's `layout_runs`, which stops at the buffer's height; `crates/tungsten-render/src/text/nodes.rs:660` | Right; a line of a fallback face reaches it | The overhang is the last drawn line's, 0 when lines are cut off after it, in `tails.patch` with its test |
| 2.6 | Medium. A walk done as its memory fades can start again in the `wait` after it | `kit/ai/behaviour.rs:672`, `:821`, `:839`; `examples/04_sexton/src/features/foes/mod.rs` | Half right: unsaid, but it is every `go`'s way and today's foe | §2.9 says it; the draft's test holds it |
| 2.7 | Medium. Which advert and reason `press_use` names when several refuse | `kit/ai/smart.rs:2467`; `examples/04_sexton/src/features/hud/prompt.rs:80-106` | Right | §2.10 gives the order, today's; three rows in Step 10's test |
| 2.8 | Medium. The close takes out follow-ups of steps that may have been skipped | Step 12; §6 | Right | Each goes only with its own step |
| 2.9 | Low. PINS passes over a count or a guard file taken away | §3's script | Right | It walks the last commit's files and asks for the same counts |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-25 | done | Red, the change in under the old pins: `guards_areas` and `guards_sim_catchup` fail on `allocated_bytes` alone, `3306010 -> 3294618` and `160399740 -> 160346940`, no other count. `CORE save` → exit 0, `170 passed`. PINS → `areas.json allocated_bytes -11392` and `sim-catchup.json allocated_bytes -52800`. `cargo fmt --all -- --check` and `just repo-check` → exit 0. `just check` ran here, and runs in the steps below, as its three parts side by side, each under `just capped`: `just fmt-check`, `just lint` with a target folder of its own, `just test` (`7603 passed`, 73 skipped, then the doctests) → exit 0 each. Review: no finding | `crates/tungsten-core/src/save/registry.rs`, 02's two pins |
| 2 | 2026-12-25 | done | Red, the tests alone over the old code: clippy → exit 101, 20 errors in the kit's tests and 4 in the umbrella's, first `cannot find function set_item_data in this scope` and `no method named with_data found for struct items::item::Item`. The nine `KIT` tests → `9 passed`; the two `UMB` recipes → `2 passed`; DC on them → exit 0, eight lines added and none of the pinned moved. PINS → `items.json allocated_bytes 184` and `sim-work.json allocated_bytes 960` alone, so `guards_areas` and `guards_sim_catchup` allocate as after Step 1. `just fmt-check`, `just lint`, `just test` (`7614 passed`, 73 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: one finding, right and kept to the docs: a stack compares its data exactly, and a long fraction can come back from a save one bit off (`serde_json` without `float_roundtrip`), so `Item::data` and `stacks_with` now say to keep such a one as a string; lint, the item doctests (`18 passed`), `repo-check` and `api-check` again → exit 0 | the step's list, whole |
| 3 | 2026-12-25 | done | Red, the tests alone over Step 2's code: clippy → exit 101, 26 errors in the kit's tests and 6 in the umbrella's, first `no method named with_condition found for struct items::item::Item` and `cannot find function set_item_condition in this scope`. The ten `KIT` tests → `10 passed`; the two that take a change of condition as a further case, and one from the review → `3 passed`; `UMB a_worn_down_items_tooltip_shows_its_condition` → `1 passed`; the two recipes → `2 passed`; DC on them → exit 0, six lines added and none of the pinned moved; PINS → nothing. `just fmt-check`, `just lint`, `just test` (`7628 passed`, 73 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: one finding, right and mended: an item whose status the game had ended kept its `added` and `pen` lines at their old strength through a change of condition; `an_ended_items_skill_lines_follow_its_condition` failed first (`at 0.5`, left `[[1.0, 3.0], [1.0, 1.0]]`, right `[[0.5, 1.5], [1.0, 1.0]]`), and `wear_again` now lays the skill lines itself, so `put_on` and `take_off` lost their quiet forms; every check above but `just api` ran again after it | the step's list but `build/monsters.rs`, which needed no change |
| 4 | 2026-12-25 | done | Red, the tests alone over Step 3's code, in a copy: `cargo check --tests` → exit 101, 5 errors in core's and 6 in the umbrella's, first `unresolved import crate::save::move_entity` and `cannot find function reset in this scope`. `CORE`, the four → `4 passed`; `UMB`, the six → `6 passed`; `GAME` → exit 0, `129 passed; 0 failed`, `the_dead_he_carries_from_the_site_reach_town` among them. The asserts §2.5 names, and no other: `probes.rs`' "the site's own is gone" is `assert_eq!(held, remains, "the body he lifted")`, and `trip.rs`' two `current(), Some(YARD)` are `None`. PINS → `play.json allocations -2` and `play.json allocated_bytes -144`. `CLI run` on `walk.json` and on `sortie.json` → exit 0; the `rg` → exit 0, after a module comment in `probes.rs` that still named `bring_home` was put right. `just fmt-check`, `just lint`, `just test` (`7642 passed`, 73 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: four findings, all right, each mended after its own test failed. (1) `move_back` gave an entity that had replaced a room's object, and so holds its ID with a prefab of its own, the object's name as well, so a save held it twice: `a_replacement_given_back_leaves_the_name_of_what_it_replaced_gone` (`gone` `[]`, wanted `["cave.bat_1"]`). (2) A body landed on another floor in its carrier's hold was let go on its old floor's layers: `a_held_body_is_let_go_on_the_floor_it_was_put_on` (left `(Dynamic, 1, 5)`, right `(Dynamic, 2, 6)`); the kit's release now puts it on its `Floor`. (3) `reset` in the fade after a leave onto no area took a body that had landed: `reset_takes_a_body_on_its_way_and_none_that_has_landed` (in its hold: left `None`, right `Some(..)`). (4) A body let go, or whose carrier died, while the next room loaded kept its old room's coordinates: `a_body_let_go_as_the_next_room_loads_lies_where_its_carrier_lands` (left `Vec2(26.0, 18.0)`, right `Vec2(16.0, 48.0)`). The four → `4 passed`. One more than §2.5 says: `reset` despawns the body its change had taken out of a room, which no room's unload would take | the step's list, with the kit's `src/tests/carry.rs` for the review's second test |
| 5 | 2026-12-25 | done | Red, the tests and the game's data alone over Step 4's code: `cargo clippy --tests` → exit 101, 5 errors in the kit's tests and 2 in the umbrella's, first `no method named bounds found for reference &foundation::stats::Stats in the current scope`; in the game `each_skills_window_is_full_where_its_fuel_is` failed, `gun: 1 at 6 of 12`. `KIT` → `1 passed`; the two `UMB` recipes → `2 passed`; DC on them → exit 0, four lines added and none of the pinned moved; PINS → nothing. `GAME` → exit 0, `131 passed; 0 failed`, `a_save_that_holds_a_faith_cap_loads` among them, so a save from before loads (Q6) and `SCHEMA` stays 9; the `rg` → exit 0. `just fmt-check`, `just lint`, `just test` (`7647 passed`, 73 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: no finding in the code | the step's list, whole |
| 6 | 2026-12-25 | done | Red, the tests alone over Step 5's code, in a copy: the four `KIT` → `0 passed; 4 failed`, the burn's `step 21, at 2.900002` (left `false`, right `true`), the restore's `at once`; in the game `he_is_winded_as_his_stamina_runs_out_and_has_his_breath_again_at_rest` failed, `his breath again: true, 3.0999997 to 3.0999997`. The four → `4 passed`; the two `UMB` recipes → `2 passed`; DC on them → exit 0, four lines added and none of the pinned moved; PINS → nothing. `GAME` → exit 0, `133 passed; 0 failed`, `a_save_with_a_strain_running_loads` among them (Q6); `CLI run` on `sprint.json` → exit 0; the `rg` → exit 0. `just fmt-check`, `just lint`, `just test` (`7655 passed`, 73 skipped, then the doctests) and `just repo-check` → exit 0 each; `just api` not run, no public item having changed. Review: two findings, both right and mended: a band took no mark where it reads the fuel at one remove, by a line counted per a primary that burns, or from an occupant of the space that burns it. `a_burn_flips_a_band_that_reads_its_fuel_per_a_primary_or_from_a_space` failed on the reviewed code (`step 11, at 3.900001`, left `[false, false]`, right `[true, false]`), then `1 passed`. `reads` takes a primary as read by any stat of its holder that reads one, since the `per` lines are in `foundation/stats.rs`, outside the step's list, so a burn of a primary may mark a holder none of whose lines is counted per it | the step's list, whole |
| 7 | 2026-12-25 | done | Red, the tests alone over Step 6's code, in a copy: `cargo check --tests` → exit 101, 7 errors in the kit's tests and 2 in the umbrella's, first `cannot find type AbilityRefused in this scope`. With the step's code, `a_press_while_he_is_away_does_nothing_and_says_nothing` fails with each gate of `given` open: `under the curtain` (left `["saw", "gun", "litany", "wrack"]`, right `[]`), `as a screen opens`, `as the site fades in` and `dead`. The last did not fail at first, since the shell's own change covers him from the frame after: the test now also asks for his tag in a step before it. The two `KIT` → `2 passed`; the two `UMB` recipes → `2 passed`; DC on them → exit 0, four lines added and none of the pinned moved; PINS → nothing. `GAME` → exit 0, `136 passed; 0 failed`: `each_fuels_cost_refuses_at_empty_with_its_reason` uses the wrack just under its cap, `the_gun_and_the_saw_refused_at_once_say_the_saw` and `the_gun_pressed_on_two_steps_running_fires_once_and_says_why` (Q10) are new, and the five asserts that named `Why` name the `Used`. `CLI run` on `sortie.json` → exit 0; the `rg` → exit 0. `just fmt-check`, `just lint`, `just test` (`7662 passed`, 73 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: no finding | the step's list; the HUD's three files, `sexton/mod.rs` and `tests/game/main.rs` needed no change |
| 8 | 2026-12-25 | done | Red, the tests alone over Step 7's code, in a copy: `cargo check --tests` → exit 101, `no variant, associated function, or constant named HeldMoving found for enum ability::Trigger`, twice. The five `KIT` → `5 passed`; the two `UMB` recipes → `2 passed`; DC on them → exit 0, four lines added and none of the pinned moved; PINS → nothing; the census's one-of probes 146 → 147. `GAME` → exit 0, `137 passed; 0 failed`, `a_sprint_spends_only_as_he_goes` among them: by the keys and after a click, and not as he stands, at the town's edge or on a change of area. `CLI run` on `sprint.json` → exit 0; the `rg` → exit 0. `just fmt-check`, `just lint`, `just test` (`7669 passed`, 73 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: two findings, both right and mended, each case failing first on the reviewed code: a holder that has arrived, its navigator still on, was taken as going when pushed (`pushed off its goal`, left 1, right 0) and a platformer's fall as its going (`falling, 0 across`, left 1, right 0), and one moved with no `Velocity` never fired (`no velocity`, left 0, right 1). A navigator now counts until it has arrived, a platformer in the air by its speed across alone, and a holder with no `Velocity`, which nothing stops, as it means to go | the step's list, whole |
| 9 | 2026-12-25 | done | Red, the tests and the recipes alone over Step 8's code, in a copy: the five `KIT` → `0 passed; 5 failed`: the three that write `remembered` on the load's error (``{ "place": "<room>.<place>" }``), the walker's `at its first choice` (left `Some(Vec2(700.0, 288.0))`, right `None`) and the switch's `120 px on, at [162, 0]`; the two recipes → `0 passed; 2 failed`, their entries `search` and `sweep` refused at the load. The five `KIT` → `5 passed`, none ignored; the two `UMB` recipes → `2 passed`; DC on them → exit 0, four lines added and none of the pinned moved; PINS → nothing. `GAME` → exit 0, `137 passed; 0 failed`, no assert changed; `CLI run` on `sortie.json` → exit 0; the `rg` → exit 0. `just fmt-check`, `just lint`, `just test` (`7679 passed`, 72 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: four findings. Three right and mended, each test failing first on the reviewed code: a hold that ended on the step of a new choice turned the old walk on again under it (`a_choice_as_a_hold_ends_takes_up_no_walk`), a remembered goal on a floor no link leads to left the holder waiting until it was forgotten (`a_go_to_a_memory_on_a_floor_no_link_leads_to_fails`), and a start zeroed the movement of a holder its pattern steers (`a_start_leaves_a_steered_holder_its_patterns_movement`): left `Vec2(120.0, 0.0)`, right `Vec2(60.0, 0.0)` for the hold; left `[]`, right `[("go", "unreachable")]` for the floor; left `Vec2(0.0, 0.0)`, right `Vec2(1.0, 0.0)` for the steered one. One stands: a foe that remembers him where no path leads fails its `go` and gives the hunt up for its mind's far recheck, 4 s, where `foes_hunt` left its navigator on. The site's blocks are laid a cell or more apart and off its walls (`site/mod.rs`), so its open ground is one region, and a foe is no wider than he is | the step's list, whole |
| 10 | 2026-12-25 | done | Red, the tests alone over Step 9's code, in a copy: `cargo check --tests` → exit 101, 10 errors in the kit's tests and 2 in the umbrella's, first `unresolved import crate::ai::smart::PressUse` and `no method named with_prompt found for struct interact::Interactor`. The three `KIT` → `3 passed`; the two `UMB` recipes → `2 passed`; DC on them → exit 0, four lines added and none of the pinned moved; PINS → nothing. `GAME` → exit 0, `137 passed; 0 failed`, no assert changed; `CLI run` on `day.json` → exit 0; the `rg` → exit 0. `just fmt-check`, `just lint`, `just test` (`7684 passed`, 72 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. The first run of `just test` compiled no test: its lane was killed at a cap of 9 GB with the kit's and the umbrella's test crates building at once (`capped: exit 137`), and the same lane ran again, the rest built, for the number here. Review: no finding | the step's list, with one comment of the game's `tests/game/hud.rs`, no longer true of the kit's prompt |
| 11 | 2026-12-25 | done | Red, the tests alone over Step 10's code, in a copy: `cargo check --tests` → exit 101, 12 errors in render's tests (`no field overhang on type tungsten_core::TextMetrics`) and 3 in core's (`no method named with_overhang found for struct text::TextMetrics`). Render's three → `3 passed`; core's three → `3 passed`; PINS → nothing. `just visual`, alone, → exit 101 on the template's title and nothing else (`the_title_matches_its_fixture`: `max_delta: 137`, `pixels_above_tolerance: 30`). Its capture, looked at beside the golden, differs in one row, y 238, under the title's `g` and `p`, which the label's box cut. Copied over the fixture, `just visual` → exit 0, and `git diff --name-only HEAD -- '*.png'` → `templates/basic/tests/fixtures/title.png` alone. `WGPU_BACKEND=vulkan just perf counters` → exit 0, `gpu: ok`, `gpu-throughput: ok`, `template: ok`, `e01-area-clearing: ok`. `GAME` → exit 0, `137 passed; 0 failed`, `fit.rs` and `notebook.rs` as they were; the `rg` → exit 0. The pictures before and after are `perf-runs/debts-probe/step-11/{before,after}/{notice,notebook_linked,notebook}.png` (machine-local), captures of `CLI run` on `menus.json` and `notebook.json` (→ exit 0 each), which stand in for `CLI render --screen`, since a notice and an entry need a game behind them: the notice is 6 px shorter with its words whole, an entry's second line sits 1 px lower with the tails of `felt` kept, and the page with no entry is the same file, byte for byte. `just fmt-check`, `just lint`, `just test` (`7690 passed`, 72 skipped, then the doctests), `just repo-check`, `just api` and `just api-check` → exit 0 each. Review: no finding | the step's list, whole |

## Follow-ups

- `hud::systems::line` and its helpers (116 lines) have no caller in the running game since Step 8c; the step that next edits the HUD takes them out with their tests.
- `dead::lay`'s clamp on the engine's tallow is Step 9's, on `Stats::bounds` (the roadmap's follow-ups).
- A body held by a climber stays on its own floor until it is set down or its carrier lands by the driver; the carry's own gap, for the first game with stairs and bodies.
