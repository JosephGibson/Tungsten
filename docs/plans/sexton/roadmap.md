# Sexton's roadmap (`sexton`) — in progress

- **status:** in progress
- **goal:** Build the game of [the concept](README.md) in `examples/04_sexton`, a step at a time, as the engine's proof before Phase 9 (`D-352`): the grey box and its go/no-go on the concept's riskiest question first, then its Must list, its Should list, and the concept's five proof measures, each engine or kit gap landing ahead of the game step that needs it.
- **non-goals:**
  - The concept's pillars, hook, scope and cut list, which are settled; a finding against one is an open question in §4, not a change.
  - The Could list (rising to Prior, the secret-cantor path, every graft slot on the sprite, apocryphal chains, weather events): a Later line at the owner's word, nothing more.
  - Each step's mechanisms: its own plan specifies them from the tree of its day.
  - Phase 9's steps, which wait unchanged; the game's extraction to its own repository, which is after 1.0.
  - A cap on the weekly meter: the owner set none for the game.
  - Kit or engine work no build-sheet row names; a new idea is a Later line.
- **files to touch:** by step, each step's own plan narrowing them:
  - Steps 1, 3–5, 9, 10, 12, 15, 17, 19, 20, 24–26: `examples/04_sexton/**`; Step 1 also `Cargo.toml`, `Cargo.lock`, `scripts/release.py`, `scripts/test-release.py`, `.github/workflows/release.yml`, `docs/LLM_INDEX.md`, `README.md`, `docs/validation.md`, `justfile`, `scripts/preflight.py`, `scripts/test-preflight.py`, `.claude/skills/tungsten-next/prompts.md`; Steps 15, 24 and 26 also `scripts/perf-rows.json`, `docs/perf/benchmarks.md`, `.claude/skills/tungsten-perf/SKILL.md`.
  - Steps 2, 8, 11, 23: `crates/tungsten-kit/src/**`, `crates/tungsten/src/**` (the umbrella's `sim`, `story`, `items`, `areas` and the recipes under `tests/kit_recipes/`), `crates/tungsten/tests/fixtures/kit/**`, `crates/tungsten-core/src/save/**`, `api/*.txt`, `docs/getting-started.md`, `docs/known-issues.md`, `ROADMAP.md` (the Later lines a step lands), `examples/02_bench/src/tests/guards/**` and `examples/01_platformer/tests/game/guards/**` (pins a kit change moves).
  - Step 14: `crates/tungsten-render/src/**`, `assets/shaders/**`, `crates/tungsten/src/**`, `crates/tungsten-core/src/**`, `crates/tungsten-kit/src/chemistry/**`, `examples/03_fixtures/**` (the scenes and goldens it moves), `api/*.txt`, `docs/**`.
  - Step 16: `crates/tungsten-core/src/**`, `tools/cli/src/**`, `crates/tungsten/src/**`, `templates/basic/**`, `examples/01_platformer/src/shell/**`, `examples/04_sexton/src/shell/**`, `docs/levels.md`, `docs/getting-started.md`, `api/*.txt`.
  - Steps 7, 13, 18, 21, 27: `examples/04_sexton/tools/**`, `examples/04_sexton/assets/**`.
  - Steps 6, 22: this file and `ROADMAP.md`; Step 22 also `scripts/release.py`, `tools/launcher/src/main.rs` and `.github/workflows/release.yml` if the owner ships the game (Q8). Step 28: `perf-runs/713g-eval/harness/**` (machine-local), `examples/04_sexton/README.md`, this file. Step 29: this file (deleted), `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/plans/roadmap-redo.md`, `docs/plans/sexton/README.md`, `examples/04_sexton/README.md`.
  - Every step: this file's evidence log and forced-change log, and `ROADMAP.md`'s Now line.
- **ordered steps:** (1) home and walking skeleton; (2) kit: causes, the player's use, tiles that persist; (3) grey box: the town's day; (4) grey box: the outside and the four fuels; (5) grey box: corruption, the law's eye and the notebook; (6) the go/no-go; (7) the look; (8) kit: items for a body; (9) the body is the build; (10) the fight; (11) kit: a town's memory and the law's tools; (12) the law and corruption's stages; (13) assets: people, foes, the law's soldiers; (14) engine: floors' light, materials, a voice's rate; (15) the town; (16) engine: generator parameters and a run's one save; (17) the outside; (18) assets: places, machines, the UI; (19) storylets and barks; (20) runs: one save, death, the chronicle; (21) assets: sound and score; (22) the Must playthrough; (23) kit: Should's gaps; (24) Should: the wider world and its people; (25) Should: the build and the faith; (26) Should: threats and places; (27) assets: Should's families; (28) the proof; (29) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the go/no-go's and both playthroughs' verdicts are the owner's, quoted there; the five proof measures of §2.6 are recorded; the tests pass and the game plays a full run from a release build; this plan deleted with its citations, `sexton` out of Now and `phase-9` back in it.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), from [the concept](README.md) of 2026-12-17 and `D-352`. Written 2026-12-17 at `52d20954`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md) as a phase plan: a step at a time on one track, each step with a plan of its own (§2.7). This plan records only where it differs.

## Context digest

- Phase 8 closed on 2026-12-16 (`D-351`). Its proof was breadth: 30 agent tasks on sketches and `tungsten new` copies. No game runs 8.7's, 8.9's, 8.12's, 8.13's and 8.14's systems together. On 2026-12-17 the owner settled a second game's concept and asked for it in place of starting Phase 9, reversing the redo's answer "no vertical-slice games" (`D-352`).
- The game: an isometric action RPG with a simulated town of 30–50 individuals, the player one of them; four fuels; corruption and a Church court as the push-back; endless runs. Its riskiest question: does the push-back read as choices or as punishment, to a player who knows only what their character knows?
- Five read-only audits at `52d20954` gave each concept system a verdict against `api/*.txt`, the kit's recipes and the fixtures' sketches (§1). Of 55 rows: 10 data only, 26 game Rust, 18 with a gap, one as built; rumble is the one blocked part and is out. Most of the town, the fight and the law are data or game Rust today.
- Three findings set the order. A time skip runs no step and an unloaded room drops its tile statuses, so corruption needs a home in the sim's world time (§2.1). Sim bands raise no event and act on nothing, and a skip records a watched holder's tags alone, so the causes the go/no-go needs have no record, in live play or through a night slept. A player's use of a smart object runs none of it, so "the same rules" fails at the one machine. All three are Step 2, ahead of the grey box.
- The kit admits an item on the game's need with recipes in two genres (`D-172` as `D-352` amends it); game-specific systems stay in `examples/04_sexton`.
- Phase 9 waits, its numbers unchanged, and resumes at 9.1 when Step 29 closes (§2.6).

## 1. Audit

Read at `52d20954` by five fresh-context audits, each row's spans searched in the tree.

### 1.1 The repository

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | `tungsten new` refuses `04_sexton`: a name starts with a lowercase letter. It pins the engine by a Git tag and appends the workspace's profiles; a second `tungsten` in the graph fails `tungsten check`'s gate | `tools/cli/src/new.rs:138`, `tools/cli/src/new.rs:196`, `tools/cli/src/cargo.rs:39` |
| A2 | Every `examples/*/src/shell/` is held byte-equal to the template's, with `assets/ui/screens/` and the masked shell theme, by `just repo-check`; 04 is held from the commit its shell exists in | `scripts/check-repo.py:180-225` |
| A3 | Every `examples/*` member ships in a release unless `NOT_SHIPPED` and the workflow's `--exclude` name it; `scripts/test-release.py` holds the lists to the workspace | `scripts/release.py:124-135`, `.github/workflows/release.yml:142` |
| A4 | `docs/LLM_INDEX.md` is 12,281 B of its 12,288 B cap | `scripts/check-agent-context.py:28` |
| A5 | Smoke, the asset coverage, `just checks` and the manifest tests find an `example-*` package by its folder; `Cargo.toml`'s `members` is an explicit list | `scripts/smoke-examples.sh:26-40`, `scripts/check-repo.py:73-81`, `Cargo.toml:9-21` |
| A6 | 8.6's harness is machine-local and knows two workspace kinds, a `tungsten new` copy and example 01 (`E = "examples/01_platformer"`); its `PLAN` names the deleted `proof` plan | `perf-runs/713g-eval/harness/eval.py:92-93`, `.gitignore:31` |
| A7 | A perf row is an entry in `scripts/perf-rows.json` run from the game's folder on its script actions, with a section in `docs/perf/benchmarks.md`, its name in the perf skill and a guard test with a JSON pin | `scripts/perf.py:297`, `examples/01_platformer/tests/game/guards.rs` |
| A8 | `D-172`'s admission, as `D-215` amended it, names 01, the template, a paper design and 8.4 as the using side; 04 had no path before `D-352` | `DECISIONS.md:2455`, the redo's §5.3 |
| A9 | tungsten-next's `step` prompt reads a redo row; this plan's steps have none | `.claude/skills/tungsten-next/prompts.md:11` |

### 1.2 The build sheet

Verdicts as the paper designs': **data only** (prefabs, rooms and data kinds alone), **game Rust** (the engine gives the parts and the game writes the rest, of the size shown), **gap** (a part no item provides, with its smallest change, its crate by `AGENTS.md`'s split and the step that lands it), **blocked**. Evidence is a span that matches a line of `api/*.txt` (`kit:` `tungsten-kit.txt`, `comp:` `tungsten-kit-components.txt`, `core:` `tungsten-core.txt`, `umb:` `tungsten.txt`, `cli:` `tungsten-cli.txt`), or `none:` a pattern that matches no line of the kit's, the components' and the umbrella's listings, case ignored. Recipes are tests in `crates/tungsten/src/tests/kit_recipes/<genre>.rs`; sketches are `examples/03_fixtures/src/<name>.rs`. A size is S under 200 lines, M 200–800.

**The body, the fight and the build**

- **SX1 · Movement, aim and the pad · game Rust (~60 lines).** WASD along the ground under the view, eight facings, cursor aim and pad axes are data; click-to-move (a press, `cursor_to_world`, `navigate`) and aim by the device last used are the game's. Evidence: `kit: tungsten_kit::navigate(`, `kit: tungsten_kit::cursor_to_world`, `core: tungsten_core::Binding::GamepadAxis`. Start: `crypt`'s `click`; `arpg`'s `isometric_move_up_walks_along_the_ground_diagonal`. Steps 1, 10.
- **SX2 · Skills on four fuels · data only.** A cost is any stat of the user's, a sim-owned one paid through the sim's delta; a use adds to a stat by an instant effect's `restore`; a cue rule's `act` on `ability_used` makes the witnessed act a forbidden power needs. Guns are `weapon` bursts and charges with a reload, saws cones and hitboxes. Evidence: `comp: field restore: shape effect_restore = null`, `comp: field act: shape act_action`, `comp: shape weapon_burst:`. Start: `shooter`'s `the_pulse_carbine_bursts_three_and_reloads_its_magazine`; `arpg`'s `nine_ones_volley_spends_its_sheets_cost`; `rpg`'s `a_seen_theft_turns_the_constable`. Steps 4, 10.
- **SX3 · Grafts as items · data only.** A base a graft, affixes by tag and item level, tiers, rarity, up to 32 worn slots. Evidence: `comp: field slots: slot name → slot kind = {}`, `comp: field weights: list of shape affix_weight = []`, `kit: tungsten_kit::Item::with_affix`. Start: `arpg`'s `the_wand_from_its_json_equips_shows_its_lines_and_saves_round_trip`; `barrow`, `items`. Step 9.
- **SX4 · Stats from the donor's traits · gap: a roll that carries tags.** `roll_item` weighs affixes by the base's tags alone and the pool is crate-private, so a game would copy the kit's eligibility rules (~150 lines). Change: `ItemRoll::with_carried(tags)` and the `roll_item` action's field, with EV-99's public pool; `tungsten-kit`, S. Evidence: `kit: tungsten_kit::build::ItemRoll::with_tags`, `none: ItemRoll::with_(donor|seed|carried|affixes)`, `crates/tungsten-kit/src/build/itemgen.rs:292`. Step 8.
- **SX5 · The donor on the graft · gap: an item instance's own data.** An item holds its uid, base, level, rarity, seed, lines, name and count, nothing else. Change: a saved `data` map on an instance; `tungsten-kit`, S–M. Until then a game table keyed by uid. Evidence: `kit: tungsten_kit::Item::with_name`, `none: Item::(data|meta|note|custom|extra|with_data|with_tag)`. Step 8.
- **SX6 · Modules as supports · gap: an item that grants a support.** Supports link per skill on `Abilities`; no item field names one and nothing fires at a take-off. Change: a base's or affix's `supports`, linked while worn; `tungsten-kit`, M. Evidence: `kit: tungsten_kit::Abilities::link`, `kit: tungsten_kit::build::Hook::Equip`, `none: socket`. Start: `arpg`'s `threefold_ricochet_and_rimecraft_link_to_cinder_volley_from_data`; `sanctum`. Step 23 (the 12 modules are Should).
- **SX7 · Upkeep: power, heat, maintenance · data only for power and heat; gap for maintenance and a hard lock.** Power is a dynamic stat's `rate` the grafts' implicit lines add to, per world hour; heat a status with `intensity`, `decay` and bands. No item has state of its own. Change: an item `condition` that scales its lines, M, and `blocked_by` on an ability, S; `tungsten-kit`. Evidence: `comp: field intensity: shape effect_intensity = null`, `comp: field implicit: list of shape item_line = []`, `none: Item::(condition|durability|charge|wear)`. Start: `rpg`'s `a_ration_goes_stale_on_the_road`; `shooter`'s `an_acid_stream_builds_through_a_blocked_rung_to_its_top`. Steps 8, 9.
- **SX8 · Surgery over days · game Rust (~100 lines).** An advert with `hours` and `work` on a progress stat is the timed activity, live and in a skip; the equip at its end is a game system, since sim lists call nothing. Evidence: `comp: field work: shape advert_work = null`, `kit: tungsten_kit::move_item`, `kit: tungsten_kit::sim::skip(`. Start: `sim`'s `a_colonist_builds_a_hauled_wall`; `colony`. Step 9.
- **SX9 · The body plan under hits and grafts · data only for wounds by site; gap for the site's record and its tie to a slot.** A hit on a `body` holder draws a site and the hit's type is a stimulus there; a sited status impairs a capacity. `Health` is one pool beside it, so the game says which kills (Q9). No public record names the site, and no rule tells a grafted site from flesh. Change: the site on `DamagedPart` and `HitRecord`, S; a worn slot's `site`, its item's `grant` tags joining rule matching there, M; `tungsten-kit`. Evidence: `comp: component body:`, `comp: component hit_site:`, `kit: tungsten_kit::sim::Body::sited`, `none: (DamagedPart|HitRecord|Struck)::(site|with_site)`. Start: `rpg`'s `a_linen_wrap_used_on_a_companions_arm_eases_its_cut`. Steps 4, 8, 9.
- **SX10 · The faith tree, blessings across runs · data only for the tree; game Rust (~120 lines and its screen) for the unlocks; gap: a node's lock.** `passive_trees` and `passives` with `allocate` and `refund`; a node has links and lines only. Change: a node's `when`; `tungsten-kit`, S. Evidence: `comp: component passives:`, `comp: shape passive_node:`, `kit: tungsten_kit::build::allocate(`. Start: `sanctum`. Steps 23, 25.
- **SX11 · One rule set, and `explain` in play · data only for the rules; game Rust (~250 lines) for a panel.** NPC prefabs take the same `abilities`, `stats`, `inventory` and `health`. `explain_stat`, `explain_hit` and `explain_item` are kit functions on `&World` whose records print; neither the umbrella nor the CLI shows them, so the panel and its wording are the game's. Evidence: `kit: tungsten_kit::build::explain_hit`, `kit: tungsten_kit::KitExplain::with_capacity`, `kit: tungsten_kit::LineRecord::source`. Start: `arpg`'s `the_lasher_strikes_with_the_wand`; `sanctum`. Steps 5, 9.
- **SX12 · Foes · data only.** A level with stat curves, `monster_rarity`, packs by spawner or storyteller, `attack_tokens` and `surround` on the target, `squad` morale and a mind's `cover` for gunmen. Evidence: `comp: component monster_rarity:`, `comp: component attack_tokens:`, `comp: component surround:`, `comp: component squad:`. Start: `arpg`'s `twelve_raveners_take_eight_slots_and_four_wait_outside`; `shooter`'s `three_troopers_take_three_cover_points_from_the_breacher`; `barrow`, `squads`. Steps 4, 10.
- **SX13 · Salvage and carrying the dead · data only for drops; game Rust (~60 lines) for the carry.** `roll_item` on `killed`, a labelled `ground_item`, `pickup`. `carry` is a Rust call, used top-down in a recipe and unverified under the isometric view (Step 1 probes it). Evidence: `comp: field roll_item: shape roll_item_action`, `comp: component ground_item:`, `kit: tungsten_kit::carry(`. Start: `arpg`'s `a_rare_wand_on_the_ground_is_labelled_and_picked_up`; `rpg`'s `the_warden_lobs_a_crate_onto_its_mark`. Step 4.
- **SX14 · Hit feel · data only, one limit.** `hit_stop`, `knockback`, `hit_flash`, labels and death clips are data. A cue rule cannot filter on the event's other entity, so a stop on the player's hits alone is game Rust until Step 11. Evidence: `comp: field hit_stop: shape hit_stop_action`, `comp: component knockback:`, `comp: component hit_flash:`. Start: `range`, `cores`. Step 10.

**The town and its people**

- **SX15 · A person, and the player as one · data only, plus game Rust (~80 lines) for rolled traits and names.** Needs are dynamic stats with `urgency`, mood a `toward` stat, traits effects or weight lines, the body a plan of sites. The player carries `sim`, `stats` and `body` with no mind, as `sim_night`'s Pell does. Evidence: `comp: component sim: A simulated holder`, `comp: field urgency: curves ID or entry = null`, `examples/03_fixtures/src/sim_night.rs:399`. Start: `sim`'s `two_colonists_choose_the_larder_or_the_bench_by_hunger`. Steps 1, 3.
- **SX16 · The player's use of a smart object · gap: a player's use runs none of its advert.** The press reserves a place; the stock, the `using` status and the `work` run in a crate-private `begin_use`, so eating, praying, feeding or repairing a machine as the townsfolk do cannot be had from a game. Change: a player's use runs the advert as a mind's does; `tungsten-kit`, S. Evidence: `kit: tungsten_kit::reserve(`, `none: begin_use|use_advert|end_use`, `crates/tungsten-kit/src/ai/smart.rs:1887`. Step 2.
- **SX17 · Jobs and schedules · data only, plus game Rust (~80 lines) for assignment and vacancy.** A day of blocks, adverts tagged by activity, utility scoring, reservations and a band that breaks work are data; a job as a post that can stand empty is the game's. Evidence: `comp: shape schedule_block: A block of a resident's day`, `kit: tungsten_kit::sim::set_priority(`, `kit: tungsten_kit::reserved(`. Start: `sim`'s `a_hungry_band_breaks_the_seconds_work`; `square`. Steps 3, 15.
- **SX18 · A machine kept running · data only.** `sim_night`'s stove: a fuel stat on a `rate`, a band at empty that grants a tag, `contributes` lines on its space while the tag is absent, adverts with `stock` and `work`. A sim band's lists spawn, damage and call nothing, so what a dead machine does to the world is game Rust on SX22's event. Evidence: `comp: shape advert_stock: The stock a use draws from its object`, `comp: shape advert_work: The work a use does on its object`, `comp: component contributes: Lines an object puts on the space that holds it`. Start: `sim_night`; `sim`'s `the_larders_last_meal_goes_to_the_first_in_save_order`. Step 3.
- **SX19 · Calendar, day and night, holy days, the tithe · data only for the calendar; game Rust (~150 lines) for dated entries.** Seasons, 1–16 phases a day each with a world cue, ambient and weather are data; nothing is dated, so a holy day or the tithe is a game kind and a system on `PhaseBegan`. Evidence: `comp: shape calendar_phase: A phase of a calendar's day`, `comp: shape weather_state: A weather's state`, `kit: tungsten_kit::sim::PhaseBegan::day`, `none: weekday|holiday|holy|feast|festival|tithe`. Start: `harbour`; the `sim` fixtures' `calendar/colony.json`. Steps 3, 24.
- **SX20 · A five-minute day, the skip, the pre-history · data only for the clock; game Rust (~300 lines) for the pre-history.** `ratio: 288` gives the day and `skip` runs world time forward: spans, bands, sim statuses, weather, the storyteller and abstract activities. No step runs in it: no movement, perception, acts, opinions, chemistry or deaths. A 30-day history is a loop of day skips plus the game's own rules for what happened. Evidence: `comp: field ratio: f32 (> 0) = 60`, `umb: tungsten::sim::skip(`, `kit: tungsten_kit::sim::SimClock::set_speed(`. Start: `sim`'s `a_night_skip_sleeps_the_colony`, `sixty_days_replay_from_the_seed`; `colony`. Steps 3, 24.
- **SX21 · The town while the Sexton is away · game Rust (~120 lines), by a layout choice.** The areas driver keeps one room live, its residents rows that catch up in abstract mode. Example 01's layout keeps the town as the game's own room (`World::spawn_room`), sites as driver rooms at an origin, `areas::leave` back, so the town runs live under every rule. The second is this plan's default (§2.1) and unverified with minds: Step 1 probes it. Evidence: `core: tungsten_core::World::spawn_room`, `umb: tungsten::areas::leave(`, `kit: tungsten_kit::sim::catch_up(`. Start: `examples/01_platformer/src/features/level/rooms.rs`; `sim`'s `a_hamlet_demotes_and_promotes`. Step 1.
- **SX22 · A band's crossing as an event with its causes · gap.** A skip records a watched holder's tags entered and left, with no cause and nothing for a holder it does not watch; live play raises nothing, so a stage rising, a lamp going dark or a need breaking has no record a notebook can keep, slept through or seen. Change: an event when a dynamic stat's or a sim status's band enters or leaves, with the world time and the lines that moved it, in live play and in a skip alike, for every holder; `tungsten-kit`, S–M. Evidence: `kit: tungsten_kit::sim::SkipEvent::entered`, `none: BandEntered|band_entered|StatusChanged|status_history`. Step 2.
- **SX23 · Neighbouring settlements · game Rust (~100 lines).** Not `populations`, whose rows are members frozen between loads: one global `sim` holder a settlement, with dynamic `corruption`, `faith` and `population` that advance in skips. Evidence: `comp: kind populations: A`, `kit: tungsten_kit::sim::SimState::value(`. Start: `sim_night`'s stove as a mindless holder. Step 24.
- **SX24 · The spiral as a director · game Rust (~150 lines); gap: conditions on the clock and the world.** The storyteller is one a World: 32 events with cost, weight, cooldown and a `when` over the game's flags, counters and quests, each firing a world cue; its saved log is the chronicle's spine. It reads no world stat, so the game mirrors the town's aggregates into counters. Change: conditions on the phase, day and hour and on a world or space stat, and public `world_stat` and `world_tags` (EV-84, EV-86); `tungsten-kit`, S each. Evidence: `comp: shape storyteller_event: A storyteller's event`, `kit: tungsten_kit::WorldSources::set(`, `none: world_stat|world_tags`. Start: `arpg`'s `a_warlord_paces_packs_by_kills`; the `sim` fixtures' `storytellers/steady.json`. Steps 2, 5.
- **SX25 · Families and memories · game Rust (~300 lines).** Opinions are sparse, saved and carry no reason or date; nothing models kin. A kinship table and a dated memory are the game's. Evidence: `comp: field most: u32 (>= 1, <= 64) = 16`, `kit: tungsten_kit::set_opinion(`, `none: kinship|\bkin\b|spouse|sibling|grief`. Start: `market`. Step 15.
- **SX26 · The dead · game Rust (~200 lines).** A corpse fits an item: name words, affixes for traits, a seed, a `spoils` rot and a ground prefab that haulers move; or the dead entity kept and carried. Rendering has no crafting kind. Evidence: `comp: shape spoils: A base's spoiling`, `comp: field despawn_on_death: f32 (>= 0) = null`, `none: corpse|remains|carcass`. Start: `sim`'s `bread_is_fresh_stale_then_bad`, `a_hauler_stocks_the_yard`. Steps 4, 9.
- **SX27 · Hired help · game Rust (~250 lines).** Following is a pattern's `follow` or `formation` contributor; pay and food are a need charged on `PhaseBegan`; the job empties by itself. A travel moves one entity, so companions cross with the game's help. Evidence: `comp: shape follow_contributor:`, `comp: shape squad_morale: A squad's morale`, `none: hire|wage|salary|upkeep|recruit|mercenar|companion`. Start: the `rpg` fixtures' `patterns/follow.json`; `squads`. Step 24.
- **SX28 · Requests · game Rust (~300 lines).** An NPC's mind may choose a `meet` advert the player carries and its behaviour may `say`, open a dialogue or start a quest; no recipe shows it (Step 1 probes it). What is asked, by whom and by when has no model. Evidence: `comp: shape meet: An advert as a meeting with the character carrying it`, `kit: tungsten_kit::meeting_of(`. Start: `market`, `story`. Step 15.

**Corruption, the law and what the Sexton knows**

- **SX29 · Corruption and fire on tiles, in a loaded room · data only.** A status with `intensity`, bands and `emit` on any cell with a material; spread is its emission met by an `interactions` rule; a lamp holds it by its own emission; fire is a second status whose rule consumes it; `set_tile` at a band draws it. A step runs at most 256 queue entries, so spread is coarse and slow by design. Evidence: `comp: field emit: shape effect_emit`, `comp: field set_tile: shape set_tile_output`, `kit: tungsten_kit::TileStatuses::intensity`. Start: `top_down`'s `a_grass_strip_burns_across_from_a_crate`, `a_lamp_doused_by_water_relights`. Step 5.
- **SX30 · Corruption off-screen and across a skip · gap, twice.** An unloaded room's tile statuses and waiting reverts are dropped at the next chemistry step, an open P2 with two ignored tests; and no public call writes or walks a room's tile statuses, so a game cannot seed cells from a coarser level or fold them back. Change: the statuses and reverts kept by area through the unload, S–M, in `tungsten-kit` and core's unload; a public build and iteration on `TileStatuses`, S. Evidence: `docs/known-issues.md:39`, `crates/tungsten-kit/src/tests/chemistry.rs:4626`, `crates/tungsten-kit/src/sim/skip.rs:4`, `none: TileStatuses::(iter|cells|build|apply|set|insert)`. Step 2.
- **SX31 · Corruption in a body or a machine, by stages · data only for the stages; game Rust (~60 lines) for the turn.** As a dynamic stat: a signed `rate`, bands that grant tags and lines, running on rows and in skips, and the one form `sim::explain_rate` explains. A sim band cannot `become` or call Rust, so the turn at `turned` is a game system on SX22's event; the early cure is an effect the later stages' tags block. Evidence: `comp: field bands: list of shape stat_band`, `comp: field blocked_by: list of tag`, `core: tungsten_core::CommandBuffer::replace_prefab`. Start: `top_down`'s `suppression_builds_bands_and_decays`; `sim_night`. Steps 5, 12.
- **SX32 · Despair and darkness as its drivers · data only.** Lines on the rate, scoped `while` tags that mood bands, light bands and a space's statuses grant; a row reads the world's `light` stat. Neither the tile nor the entity light stimulus reads ambient light, so day and night reach corruption through the sim alone. Evidence: `comp: field world: text = null`, `core: tungsten_core::lighting::light_level`. Start: `top_down`'s `a_lamp_lights_a_lurker`; `rpg`'s `a_pilgrims_needs_fall_and_the_inns_hearth_warms_the_hall`. Step 5.
- **SX33 · Edicts as data · game Rust (~250 lines).** No rule set maps an act to an offence. The parts: `acts` entries, `make_act`, a public `Condition` with `holds`, the storyteller's cue setting a flag, and `WorldSources::set`, which puts lines on everyone a tag filter passes, the player included. The game registers an `edicts` kind and judges each person by it. Evidence: `comp: shape act:`, `kit: pub fn tungsten_kit::make_act(`, `kit: tungsten_kit::Condition::holds`, `none: edict|offen[cs]e|\bcrime|\blaw\b|verdict|sentence|arrest|bounty`. Start: `rpg`'s `a_seen_theft_turns_the_constable`; `market`. Steps 5, 12.
- **SX34 · Heresy and the law's answer · data only for stance, patrol, confrontation and escalation; game Rust (~200 lines) for arrest, purge and a person's heresy.** Reputation is one counter a faction, for a rated faction's members, so "the same for everyone" is a `counters` entry a person. In a skip the law does not act: abstract mode reads `witnessed`, `opinion` and `stance` as 1. Evidence: `comp: shape reputation_band:`, `comp: field rated: bool = false`, `kit: pub fn tungsten_kit::hostile(`. Start: `rpg`'s `reputation_turns_the_watch`; `top_down`'s `a_tracker_walks_its_beat`; `watch`. Step 12.
- **SX35 · Gossip, reports and lies · gap: act records at a town's scale.** A witness keeps four records for 30 game seconds, unsaved, tells each once, and a record names no teller; no public call writes a told record, and `witnessed` is a cue with no event. Change: a public witnessed event, S (Step 2); a public `tell`, the teller on the record, the cap and keep time as `relations` fields, records saved, M (Step 11); `tungsten-kit`. Evidence: `comp: field share: shape perception_share`, `kit: tungsten_kit::AgentAct::told`, `none: fn tungsten_kit::(tell|report|inform)`, `crates/tungsten-kit/src/ai/acts.rs:34`. Start: `rpg`'s `two_gossips_meet_and_part`. Steps 2, 11, 12.
- **SX36 · Confession and indulgences · data only.** A dialogue choice's `when` (counter, item, opinion, stance) and `do` (`take`, `counter`, `opinion`). Evidence: `comp: shape dialogue_choice:`, `comp: shape counter_action:`, `comp: field opinion: shape opinion_condition`. Start: `rpg`'s `low_trust_refuses_the_trader`; `story`. Steps 12, 25.
- **SX37 · The notebook · game Rust (~350 lines).** Perception is unsaved and holds sightings for seconds; the story journal is quest stages. The notebook is the game's saved model of dated, sourced entries, fed by the Sexton's `Perception::memory()` and SX22's and SX35's events, on a Rust-built scroll screen, since a screen file has no scroll node. Evidence: `kit: tungsten_kit::Perception::memory`, `kit: tungsten_kit::Sense::Told`, `umb: tungsten::story::open_journal`, `core: tungsten_core::ui::tree::UiTree::scroll_panel`. Start: the fixtures' `story/ui/screens/journal.json`; `templates/basic/src/shell/saves.rs`. Steps 5, 17.
- **SX38 · Causes a player can read · game Rust (~250 lines); gap: a reaction's record.** Public in play: `sim::explain_rate` (a stat's inputs, each line's source, the bands ahead with their times), `explain_choice`, `sim::explain_skip`, `explain_stat` and `explain_hit`, the storyteller's log. Missing: any past record (SX22) and why a stimulus met a rule. Change: an `explain` record for a reaction (`D-241`'s Later line); `tungsten-kit`, M. Evidence: `kit: pub fn tungsten_kit::sim::explain_rate(`, `kit: tungsten_kit::sim::RateRecord::inputs`, `kit: pub fn tungsten_kit::explain_choice(`, `none: status_history|explain_status|explain_reaction|ReactionRecord`. Start: `rpg`'s `a_villagers_choice_explains_its_winner_and_lines`; `square`, `colony`. Steps 5, 11.
- **SX39 · Storylets and barks · data only for plain barks; game Rust (~250 lines) for storylets.** A bark is a cue rule with `say`, a tag filter and a `min_interval`. A storylet is a game kind (a condition, a weight, a cooldown, a conversation or an event) tested by `Condition::holds` and drawn by a keyed roll; a kit selector waits for a second genre's need. Cue rules lack `when` and a speaker's run-time name (`D-315`'s Later lines), S each, Step 11. Evidence: `comp: field say: shape say_action`, `kit: pub fn tungsten_kit::talk(`, `kit: tungsten_kit::Barks::text_of`, `none: storylet`. Start: `rpg`'s `the_lit_lamp_barks_over_its_post`; `colony`'s `story`. Steps 11, 19.
- **SX40 · The chronicle · game Rust (~150 lines).** A saved resource of dated entries on the storyteller's log and the game's events. Evidence: `kit: tungsten_kit::sim::Storyteller::log`, `core: tungsten_core::World::register_saved_resource`. Start: `sim`'s `sixty_days_replay_from_the_seed`. Step 20.
- **SX41 · The condition vocabulary · gap for the clock and the world.** Reads today: flags and counters (self, other, game), a stat (self, other), tags (a band's among them), quests, items, stance, opinion. Missing: phase, day and hour, and a world or space stat (SX24's change); kinship and has-witnessed stay the game's. Evidence: `comp: field stance: shape stance_condition`, `none: shape (clock|phase|calendar|date)_condition`. Start: `rpg`'s `the_chandler_sells_the_hood_from_day_four_at_the_trusted_price`. Step 2.

**The world, a run, light and sound**

- **SX42 · The isometric view · data only.** A room's `orientation`, a layer's `z`, a tile's `cut`, `view_focus`, `draw_height` and `depth_sort`. One World holds one view; picking under the cursor is the game's. Evidence: `core: tungsten_core::assets::room::Room::orientation`, `core: tungsten_core::components::ViewFocus::fade`. Start: `crypt`; `arpg`'s `isometric_facing_snaps_eight_ways_on_the_screen_and_turns_to_the_view_angle`. Step 1.
- **SX43 · Floors · data only; gap: a light mask and chemistry per floor.** `floors`, a `floor` on layers, objects and places, a link's `climb`, `above` as hide or cut. The last floored room spawned sets the World's one table, so the game fixes its table once (Step 1). The frame's focus-floor lamps also light lower floors near them on screen, which misreports lamps that mean "faith here"; chemistry's emissions reach every layer. Change: a light mask per floor, `tungsten-render`, M; chemistry per floor, `tungsten-kit`, M (`D-335`'s Later lines). Evidence: `core: tungsten_core::assets::room::RoomFloors::storey`, `core: tungsten_core::floors::Above::Cut`, `kit: tungsten_kit::NavGoal::on_floor`. Start: `house`; `arpg`'s `ossuary_a_sexton_on_the_gallery_sees_is_struck_and_walks_on_floor_1_alone`. Steps 1, 14, 15.
- **SX44 · Areas and travel · game Rust (~150 lines).** `AreasPlugin` holds one room live with a fade, a stopped clock and a kept record a room; `travel` takes one entity, global or unsaved; the game saves its own current room. Evidence: `umb: tungsten::areas::travel`, `core: tungsten_core::World::unload_room`, `core: tungsten_core::save::enter_area`. Start: `harbour`; `rpg`'s `a_cellar_door_takes_the_walker_down_and_back`. Steps 1, 4.
- **SX45 · Generated sites · game Rust (~300 lines a site kind); gap: a generator's parameters.** A generator sees its seed, RNG and templates; `Generation` saves the generator, seed, prefix and version. The region's state reaches it today as seed bits or a generator a variant. Change: a parameter value on `generate_rooms`, saved in `Generation` and passed by `regenerate`, the check's seed sweep and `level generate`; `tungsten-core` and the CLI, S. `travel` into a generated room has no test (Step 1 probes it). Evidence: `core: tungsten_core::World::generate_rooms(&mut self, &str, u64, &str)`, `core: tungsten_core::Generation::seed: u64`, `core: tungsten_core::save::regenerate`. Start: `docs/levels.md`'s generators. Steps 4, 16, 17.
- **SX46 · The region map and travel time · game Rust (~450 lines).** No map widget: `mesh` for routes, `image` for markers and a screen file's `mount` host them; travel time is a skip. Evidence: `core: tungsten_core::ui::tree::UiTree::set_mesh`, `core: tungsten_core::ui::screen_build::UiBindings::mount`. Start: `sim_night`'s skip. Step 17.
- **SX47 · A run's one save · game Rust (~200 lines); gap: the shell's run mode.** The save is the World: kept areas, generations as seed plus changes, rolled items, the sim, tile statuses. The template's shell assumes three autosaves, ten slots and an Autosave switch, says "Change it only to fix it", and is byte-held in 01 and 04 (A2). Change: a run mode in the template's shell, one autosave slot deleted at the run's end, chosen at the seam; template, S, copied to both games in its commit. Evidence: `core: tungsten_core::save::capture_world`, `core: tungsten_core::save::SaveSlots::delete`, `templates/basic/AGENTS.md:9`. Start: `templates/basic/src/save.rs`. Steps 16, 20.
- **SX48 · What outlives a run · game Rust (~150 lines).** A profile type implementing `SaveData`, written beside the slots, which the shell never lists. Evidence: `core: tungsten_core::save::SaveData::migrate_step`, `core: tungsten_core::persist::write_atomic`. Start: `templates/basic/src/save.rs`. Step 25.
- **SX49 · Day and night, prayer-lamps · data only, plus game Rust (~120 lines).** The calendar's `ambient`, point and cone lights, `render.light_cap` from 16 to 256 and `Light::priority` are data; a lamp's intensity follows its fuel by a status's `look_light` or a system; the grade is a system writing the post stack from the clock. A room's ambient and the calendar's overwrite each other, so rooms leave theirs out. Evidence: `comp: field ambient: shape calendar_ambient`, `core: tungsten_core::components::Light::with_priority`, `core: tungsten_core::config::RenderConfig::light_cap`, `comp: shape look_light:`. Start: `sim_night`, `lighting`, `harbour`. Steps 3, 15.
- **SX50 · Discord in post and on sprites · game Rust (~100 lines and WGSL); gap: a material from data.** Glitch and chromatic aberration are stock passes and a custom pass takes values a frame. A prefab's `sprite` cannot name a material and a tile layer takes a tint only. Change: a prefab sprite's material and a tile status's look through one; the umbrella and `tungsten-kit`, S–M. Evidence: `core: tungsten_core::post::PostPass::ChromaticAberration(f32)`, `core: tungsten_core::post::PostPass::Glitch`, `core: tungsten_core::post::CustomPost::set_f32`, `crates/tungsten/src/asset_loader/scene.rs:72`. Start: `post`. Steps 14, 18.
- **SX51 · The hymn, bells and a score out of tune · data only for loops; game Rust (~150 lines) for layers; gap: a voice's rate.** A `loop` action or a status's `look_sound` is a positional loop, one voice a sound ID; stems fade by `set_voice_volume` and `duck_bus` ducks. No voice has a rate. Change: a rate on a play and a set-rate command, resampled in the mixer; `tungsten-core` and the umbrella, S. Evidence: `comp: field loop: shape loop_action`, `core: tungsten_core::audio::AudioCommands::set_voice_volume`, `core: tungsten_core::audio::AudioCommands::duck_bus`, `none: pitch|detune|playback_rate|semitone`. Start: `top_down`'s `a_campfires_crackle_rises_and_pans_as_the_hero_walks_past`. Steps 14, 15, 21.
- **SX52 · The screens · data only for dialogue, shop and inventory; game Rust (~650 lines) for the HUD, the body and the notebook.** `StoryUiPlugin` and `ItemsUiPlugin` run on screen files copied from the engine's fixtures; a HUD is `meter` nodes on the game's bindings; worn slots repeat as one list, so a body layout is a `mount`. Evidence: `umb: tungsten::items::ItemsUiPlugin`, `core: tungsten_core::ui::screen_build::UiBindings::rows`. Start: `items`, `story`; `templates/basic/src/sample/hud.rs`. Steps 3, 5, 9.
- **SX53 · Input · data only; rumble blocked.** `input.json` binds keys, the mouse, pad buttons and stick axes, and menus move by pad. Rumble needs a third thread (P8-14) and stays out. Evidence: `comp: field aim: list of text = null`, `none: rumble|vibrat|haptic`. Start: `templates/basic/input.json`; `range`. Step 10.
- **SX54 · Eight-facing bodies and their layers · game Rust (~150 lines) and the toolkit.** `character_animator` shows eight facings from five clips and `at_point` hangs a child on a frame's point; nothing plays a child layer on its parent's clip, which only the Could list's visible slots need. The toolkit's `trace` draws eight facings from one model with baked normals. Evidence: `comp: component at_point:`, `core: tungsten_core::assets::animation::AnimationState::frame_index`, `templates/basic/tools/toolkit/trace.py`. Start: `arpg`'s `a_strider_shows_eight_facings_from_five_clips_the_west_side_mirrored`. Steps 7, 13.
- **SX55 · Review and debug surfaces · as built.** `run --script` with cursor steps on a floor, probes and captures; `render --at`, `--sheet` and `--loop` through the view; `describe`; the explain records through script probes. Evidence: `cli: render      Render the game to PNG`, `kit: tungsten_kit::KitExplain::last_choice`, `kit: tungsten_kit::sim::explain_skip`. Every step.

**Counts.** 55 rows by their worst part: 10 data only, 26 game Rust (about 6,500 lines where a size is given, a site kind counted once), 18 with a gap, one as built; one blocked part, rumble, inside SX53. The gaps are 26 changes: 15 S, 4 S–M, 7 M. Gaps by step: Step 2 takes SX16, SX22, SX24, SX30, SX35's event and SX41; Step 8 SX4, SX5, SX7 and SX9; Step 11 SX14, SX35, SX38 and SX39; Step 14 SX43, SX50 and SX51; Step 16 SX45 and SX47; Step 23 SX6 and SX10.

**Unverified, each probed by the step that stands on it:** minds in a kept town beside a driver room (SX21, Step 1); `travel` into a generated room (SX45, Step 1); `carry` under the view (SX13, Step 1); an NPC choosing an advert the player carries (SX28, Step 1); stems started together staying in time (SX51, Step 14); 30 days of skips for 50 people in about two seconds, scaled from `sim_skip`'s 2,360 ms for 5,000 over 8 hours (SX20, Step 24).

## 2. Design

### 2.1 What the audit settles

- **Corruption has three homes on two clocks.** A district is a World-owned `sim` holder whose `corruption` stat moves in world time, through skips and while the Sexton is elsewhere: it is the truth. A loaded room's tile statuses are its picture, seeded from the district at entry and after a skip and folded back at the unload (SX30). A body's or a machine's corruption is a dynamic stat with bands for its stages (SX31). The concept's "one substance" holds in the fiction and in the data's names; no one mechanism carries it.
- **Each fuel names its clock.** Combat statuses move by the game second, dynamic stats and sim statuses by the world hour. Supply and faith are sim-owned stats spent by costs; flesh is stamina by the second with wounds as sited statuses; corruption is SX31's stat. A game system that changes a sim-owned stat calls the sim's delta, never the `Stats` base, which is the sim's mirror.
- **The town stays loaded.** The town is the game's own room and sites are driver rooms at an origin, as example 01 keeps its level (`D-343`), so townsfolk are plain saved entities under every rule while the Sexton is out, and no person is ever a row. Step 1 probes it; if minds fail beside a driver room, the fallback is the areas driver with residents, whose retired-resident gap joins Step 2.
- **Sim bands act on nothing.** A stage's turn, a dead machine's darkness and a starved death are game systems on SX22's event, never a sim list.
- **Legibility stands on cause records.** `sim::explain_rate` gives a stat's inputs by source and the time its next band enters, which is most of what the go/no-go asks a player to read; SX22 gives the past. The notebook is the game's saved model, since perception and act records are unsaved and combat-sized.
- **The law is a game kind on kit parts.** Edicts are data the game judges every person by (SX33); the storyteller is the director that enacts them; heresy is a counter a person.
- **The shell is not the game's to change.** 04's `src/shell/` is the template's bytes (A2). What a run needs of it is a template change copied to both games (Step 16).

### 2.2 Where code goes

`AGENTS.md`'s split, with `D-172` as `D-352` amends it. A gap row names its crate. A kit change lands with recipes in two genres, the kit's coverage test holding them, and the game as its user; an engine change lands in core, render or the umbrella with its own test and, in render, under `crates/tungsten-render/AGENTS.md`. Everything else is the game's: edicts, kinship, the notebook, storylets, rendering the dead. A game system that a second genre would use is a Later line, not a kit item. When a kit step stops on a gap, the row's game-Rust fallback carries the game step, and the forced-change log records the debt.

### 2.3 The grey box and its go/no-go

The concept's grey box, built by Steps 1–5: 15 people in placeholder art, one machine to keep running, one site outside, the four fuels, corruption spreading over ten in-game days. This plan reads two things into it and nothing more: the notebook, since the question is about a player who knows only what their character knows; and one edict with one Warden (Q6), since the corruption fuel's cost is the law's eye. No graft, no storylet, no art past placeholders, no second site.

- **The truth log.** Under a switch the owner sets at launch, the game writes each bad event with its recorded causes, and whether it reached the Sexton, to a file in its user folder: a death, a person's stage rising, the machine stopping, a lamp going dark, an edict enacted, a confrontation, a fuel running out. Without the switch it writes none. It is the answer sheet, never shown in play.
- **The session.** A tester (Q7) plays ten in-game days, about 50 minutes, from a release build on a seed the owner has not shown them, the truth log on and the debug views out of reach. They learn of an event as a player does, from the grey box's own surfaces: the notebook, the HUD and its cause lines, what people tell them. At each bad event that reaches them, or at the end from the notebook, they say why it happened.
- **The scored set.** The truth log's events marked reached: one with a notebook entry, seen or told, or on a stat the HUD shows. An event that never reached the Sexton is not scored, since the player knows only what their character knows; its count is quoted beside the verdict, and a town whose harm mostly goes unseen is the owner's to read as a miss of another kind.
- **Go:** the tester gives the recorded cause of each scored event, at least five of them in the one session. The owner judges and the verdict is theirs. A smaller set with no miss gives no verdict: the session runs again on another seed.
- **No-go:** one scored event the tester cannot explain, whatever the set's size, so a miss is never dropped with a short session. Step 6b makes the game legible before any content, as the concept says, and the session runs again on a new tester or seed. Two no-goes in a row stop the roadmap for the owner (§6).

### 2.4 Art and sound

The redo's §6 on 8.16's tools, every asset session on Opus 5.5 at max. An asset step's plan session, at xhigh, writes the brief: the family files in `examples/04_sexton/tools/families/`, the review scenes, and from Step 7 the game's direction file, `examples/04_sexton/tools/direction.md`, from the concept's look, sound and tone guide and `docs/art-rubric.md`. The asset session then works on that brief alone: `tungsten asset build`, `asset review` with its checks, a fresh-context look recorded with `--look`, the owner's rounds, `asset lock`. Code steps build on the families' placeholders and leave `tools/` art alone. Captures stay lean and each review links its contact sheet and folder. The concept's two fixed lines and its original-IP list are in the game's `AGENTS.md` from Step 1 and in every brief.

### 2.5 The forced-change log

One of the proof measures. A row for every engine, kit, template or tool change the game forced, added by the commit that lands it: what changed, the build-sheet row or play finding that forced it, the crate, the commit. A gap the game worked around in its own Rust is a row too, marked `worked around` with its line count. The table is below the evidence log.

### 2.6 The proof and Phase 9

The concept's five measures, recorded by Step 28:

1. **The owner's playthroughs:** a full run at Step 22 and again at Step 28, each verdict quoted.
2. **Every engine change the game forced:** §2.5's log, complete, counted by crate.
3. **The game's Rust against its data:** `tokei examples/04_sexton/src/features -t Rust -o json`'s `code` beside the line count of `examples/04_sexton/assets/data`, 8.4's measure, with 01's 19,118 and 4,650 for scale. Reported, no bar (Q11).
4. **Frame time in the peak scene:** the row `e04-purge`, a night purge in town (fire, crowds, spreading corruption, and the Knell from Step 26), with its counter guard. Its timing is read at the next release sitting and budgeted by 9.1; a plan's own run of it is functional only, never evidence (`D-226`).
5. **Agent tasks on the game:** a pass on `D-291`'s harness with the game as a third workspace kind (A6), at xhigh (`D-237`).

Phase 9 resumes at 9.1's plan when Step 29 closes: `e04-purge` joins 9.1's genre rows, the log's open rows and the pass's seams join 9.4, 9.5 and 9.6, and what the game forced informs 9.3's policy. If the owner cuts Should at Step 22 (Q10), Step 28 runs on Must and the row keeps its Step 15 workload.

### 2.7 How a step runs

- **Its plan.** A large plan under the tungsten-plan skill, `docs/plans/sexton/<topic>.md`, with its own critique round at xhigh, written when the step before it closes and deleted at its own close. Steps 6 and 22 are the owner's sessions and have none. The game's tests are those a done-when names.
- **Its prompt.** `Use the tungsten-plan skill. Write the plan for sexton's step <N> (<name>) from ROADMAP.md: read docs/plans/sexton/roadmap.md's Step <N>, the §1 rows it names and §2, and docs/plans/sexton/README.md; audit only the code it touches; name it docs/plans/sexton/<topic>.md; critique it last as the skill says; commit it and end with the run prompt.` Step 1 widens tungsten-next's `step` shape to it (A9).
- **Its close.** The step's last commit adds its row to this plan's evidence log, its rows to the forced-change log, and moves `ROADMAP.md`'s Now line to the next step; it ends with what the owner should try.
- **Releases** are the owner's call. Three points are worth a cut: the go at Step 6, the Must playthrough at Step 22, the proof at Step 28.

## 3. Steps

Every code step's done-when also holds `cargo fmt --all -- --check` → exit 0, `just check` → exit 0 and `just repo-check` → exit 0; a step that changes a public item adds `just api` then `just api-check` → exit 0. `CLI` below is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`. A `run --script` or `render` check needs a GPU and a display and runs locally.

### Stage A: the grey box

### Step 1: Home and walking skeleton

- **Plan:** `home`, landed 2026-12-18; the evidence log's Step 1 row. Rows: SX1, SX15, SX21, SX42–SX45; A1–A5, A9.
- **Files:** `examples/04_sexton/**` (new); `Cargo.toml`, `Cargo.lock`; `scripts/release.py`, `scripts/test-release.py`, `.github/workflows/release.yml`; `docs/LLM_INDEX.md`, `README.md`, `docs/validation.md`, `justfile`; `scripts/preflight.py`, `scripts/test-preflight.py`; `.claude/skills/tungsten-next/prompts.md`; this plan.
- **Change:**
  1. The copy: `cargo run -q --locked -p tungsten-cli -- new examples/sexton`, the folder renamed `examples/04_sexton`; its engine lines to `{ workspace = true }`, the dev-dependency keeping `features = ["testing"]` as 01's does, since the copied tests use `tungsten::testing`; the appended profiles, its own `Cargo.lock`, `rust-toolchain.toml` and `CLAUDE.md` removed; the package `example-04-sexton`, its crate's uses renamed with it; `cargo fmt`; the root's `members` and lock.
  2. The repository's lists: not shipped until Step 22 (Q8: `NOT_SHIPPED`, the workflow's `--exclude`); a row in the LLM index inside its cap (A4); a `just` recipe for the game's `asset build --check` and `check`; the `step` prompt's source clause (A9).
  3. The game's `AGENTS.md`, cut to its own rules: the concept's two fixed content lines, the original-IP list, §2.2's split, §2.1's clocks.
  4. The skeleton in place of the sample: one isometric town room spawned as the game's own, the World's floors table fixed for the whole game (by default levels −1 to 3, inside the 32 physics layers a game has), the Sexton as a `sim`, `stats` and `body` holder under `action_input` with no mind, WASD and click-to-move, 15 placeholder people standing, one site room through the areas driver at an origin and back by `areas::leave`; placeholders from family files.
  5. Four probes kept as tests: a mind choosing in the kept town while a driver room is live; `travel` into a generated room and back; `carry` under the view; an NPC choosing a `meet` advert the Sexton carries. A probe that fails records its fallback (§2.1, the row's text) in the forced-change log and names the step that takes it.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, the four probes and a save round trip across the trip among its tests; `CLI check` → exit 0; `CLI asset build --check` → exit 0; `CLI run --script scripts/walk.json` → exit 0, the Sexton walking to the site and back; `CLI render --at <the town's centre> -o target/tungsten/review/skeleton/town.png` → exit 0, the PNG linked in the evidence row; `rg -q 'git = ' examples/04_sexton/Cargo.toml; test $? -eq 1`; `python3 -B scripts/test-release.py` → exit 0; `just ctx` → exit 0; `just smoke` → exit 0 with 04 among its runs.
- **Commit:** its plan's, the last `docs: close home, sexton step 1 landed`; the first sets this plan's `status: in progress`.
- **Moves:** `Cargo.lock`; the release's unshipped set; the LLM index's bytes.

### Step 2: Kit: causes, the player's use, tiles that persist

- **Plan:** `greybox-kit`, landed 2026-12-18; the evidence log's Step 2 row. Rows: SX16, SX22, SX24, SX30, SX35 (its event), SX41.
- **Files:** `crates/tungsten-kit/src/{ai/smart.rs,ai/acts.rs,sim/**,story/**,chemistry/tiles.rs,react/cues.rs}` and `crates/tungsten-kit/src/tests/**`; `crates/tungsten-core/src/save/**`; `crates/tungsten/src/{sim.rs,areas.rs,tests/kit_recipes/**}`; `crates/tungsten/tests/fixtures/kit/**`; `api/*.txt`; `docs/getting-started.md`, `docs/known-issues.md`; `ROADMAP.md` (EV-84's and EV-86's lines); `examples/02_bench/src/tests/guards/**`; this plan.
- **Change:** each item test-first, with a recipe in `sim` and one other genre:
  1. a player's use of an advert runs it as a mind's does: its stock, its `using` status and its `work`, ended at release (SX16);
  2. an event when a dynamic stat's or a sim status's band enters or leaves, with the world time and the lines that moved it, for every holder, raised in live play and in a skip alike: a skip's are kept, in time order, for the game's systems to read at the next step, since no step runs inside one, so sleep and travel lose neither a cause nor a consequence. Today a skip records a watched holder's tags alone, with no cause (SX22);
  3. a public witnessed event: the witness, the act, the actor, seen or told, the world time (SX35);
  4. conditions on the clock's phase, day and hour and on a world or space stat, with public `world_stat` and `world_tags` (EV-84, EV-86; SX24, SX41);
  5. an unloaded room's tile statuses and waiting reverts kept by area and put back at its entry, the open P2's named fix, and a public build and iteration on `TileStatuses` (SX30).
- **Done-when:** `cargo test --locked -p tungsten-kit -- --include-ignored a_tile_status_outlasts_its_rooms_unload_and_next_entry a_tile_revert_waiting_at_its_rooms_unload_still_brings_the_old_tile_back` → `2 passed`; `rg -q 'known issue: a tile' crates/tungsten-kit/src/tests/chemistry.rs; test $? -eq 1`; `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, each new recipe its plan names printed `ok`, one of them that a band's crossing gives one event with the same world time and cause lines ticked and skipped, for a holder the skip does not watch, and that a system at the step after a skip reads each of the skip's events once; `rg -q 'EV-84|EV-86' ROADMAP.md; test $? -eq 1`; the P2 row gone from `docs/known-issues.md`'s table.
- **Commit:** its plan's, the last `docs: close greybox-kit, sexton step 2 landed`.
- **Moves:** the kit recipes' digests the new behaviour reaches, each named in its plan; `api/` snapshots; 02's guard pins where an event or a system joins.

### Step 3: Grey box: the town's day

- **Plan:** `docs/plans/sexton/town-day.md`. Rows: SX15, SX17–SX20, SX49, SX52.
- **Files:** `examples/04_sexton/{src/features/**,assets/**,tests/game/**,scripts/**,tools/families/**}`; this plan.
- **Change:** 15 people as data: needs, mood, rolled traits and names, a job and a schedule each, the Sexton on the same stats. One machine on the stove's pattern: a fuel on a rate, a band at empty, `contributes` on its space, adverts to feed, repair and use, the Sexton's use through Step 2. The calendar at `ratio: 288` with day and night, the ambient and the lamps following it, sleep as a skip. A HUD of the Sexton's needs, and a line from `sim::explain_rate` for what moves each.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that a day passes headless with every person's needs met, that the machine unfed stops and its space's lines change, and that a skipped night gives the sim state and the band events a ticked night gives; `CLI check` → exit 0; `CLI run --script scripts/day.json` → exit 0; a `CLI render --loop` of dusk linked.
- **Commit:** its plan's, the last `docs: close town-day, sexton step 3 landed`.
- **Moves:** none outside the game.

### Step 4: Grey box: the outside and the four fuels

- **Plan:** `docs/plans/sexton/sortie.md`. Rows: SX2, SX9, SX12, SX13, SX26, SX44, SX45.
- **Files:** as Step 3's.
- **Change:** the four fuels as stats, each on §2.1's clock, on the HUD. Four skills, one a fuel; the forbidden one raises corruption and makes its act. One site outside from one generator, the region's state in its seed; the trip there and back costs world time and supply. One demon kind and raiders as data with tokens and surround; salvage as drops; a dead body carried home. Which model kills (Q9). The Sexton's death ends the run at the shell's game over.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that each fuel's cost refuses at empty with its reason, that the forbidden skill's use raises its stat and makes its act, that the trip moves the clock by its cost, and that a save taken at the site loads there; `CLI check` → exit 0 over seeds 0–15 of the site's generator; `CLI run --script scripts/sortie.json` → exit 0.
- **Commit:** its plan's, the last `docs: close sortie, sexton step 4 landed`.
- **Moves:** none outside the game.

### Step 5: Grey box: corruption, the law's eye and the notebook

- **Plan:** `docs/plans/sexton/spiral.md`. Rows: SX11, SX24, SX29–SX34, SX37, SX38.
- **Files:** as Step 3's.
- **Change:** corruption in §2.1's three homes: a district holder's stat, tile statuses seeded and folded through Step 2, a person's stat with its four stages as bands; the machine's lamp and light holding it, darkness and low mood driving it; the turn at `turned` on Step 2's band event. The spiral through the storyteller on Step 2's conditions. One edict, on the forbidden power, as a game kind judged for everyone, and one Warden who confronts what he witnesses (Q6). The notebook: a saved model of dated, sourced entries from what the Sexton saw or was told, on a Rust-built scroll screen, with a cause line a bad event from the explain records. The game's consequences of a band event (a turn, a machine stopping) run at the step after a skip as they do in live play. §2.3's truth log under its switch, each event marked reached or not, and the tester's configuration, in which no key opens a debug view.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that ten in-game days headless on a fixed seed with the Sexton idle, each night slept as a skip, raise the district's corruption, change at least one person's stage and stop the machine, every bad event in the truth log carrying a cause; that the same seed twice gives one state digest; that the same ten days with the machine fed each day end with a lower district stat (the push-back answers a choice); that an event the Sexton neither saw nor was told of makes no notebook entry and is marked unreached; that each event he saw or was told of makes one and is marked reached, at least five in those ten days, one of them from a skipped night; that a run without the switch writes no truth log; that the tester's configuration opens no debug view; `CLI run --script scripts/ten-days.json` → exit 0; a `CLI render --loop` of a lamp failing linked; `CLI asset build --check` → exit 0.
- **Commit:** its plan's, the last `docs: close spiral, sexton step 5 landed`.
- **Moves:** none outside the game.

### Step 6: The go/no-go

- **Plan:** none; the owner's session by §2.3.
- **Files:** this plan, `ROADMAP.md`.
- **Change:** the session; its verdict recorded.
- **Done-when:** `cargo build --release --locked -p example-04-sexton` → exit 0; the evidence row quotes the owner's verdict, the seed, the tester, the truth log's path and "explained n of m reached, k unreached": a go needs n = m and m at least five, and any miss is a no-go. On a go, the Now line names Step 7.
- **Step 6b, on a no-go only:** a plan, `docs/plans/sexton/legible.md`, from the misses: for each scored event the tester could not explain, and each unreached one the owner names, the signal that was missing (a notebook entry, a bark, a HUD line, a sound), built in the game, a kit gap first where a cause has no record. Its done-when is Step 5's with a test a miss; then Step 6 again.
- **Commit:** `docs(plans): record sexton's go/no-go`.

### Stage B: Must

### Step 7: The look

- **Plan:** `docs/plans/sexton/look.md`, the brief (§2.4); its run is an asset session at max. Row: SX54.
- **Files:** `examples/04_sexton/tools/**`, `examples/04_sexton/assets/**`.
- **Change:** the direction file from the concept: soot black, tarnished brass and bone, candle amber and blue-white light, machines made of people. The first families: the town's ground and standing tiles for one terrain, the Sexton's eight-facing body from the toolkit's trace (idle, walk, a strike), one machine with its death mask, a prayer-lamp.
- **Done-when:** `CLI asset review <the families>` → exit 0, its checks passing; the look recorded by `CLI asset review <the families> --look <answer>` → exit 0; the owner's acceptance quoted; `CLI asset lock <the families>` → exit 0; `CLI asset build --check` → exit 0; the contact sheet and folder linked.
- **Commit:** `feat(sexton): add the first art families`, then `docs: close look, sexton step 7 landed`.
- **Moves:** none outside the game. A look the owner rejects repeats this step; it does not hold the code steps, which build on placeholders.

### Step 8: Kit: items for a body

- **Plan:** `docs/plans/sexton/body-kit.md`. Rows: SX4, SX5, SX7, SX9.
- **Files:** `crates/tungsten-kit/src/{build/**,items/**,intent/ability.rs,damage/**,chemistry/mod.rs}` and its tests; the recipes and fixtures as Step 2's; `crates/tungsten/src/items.rs`; `api/*.txt`; `docs/getting-started.md`; `ROADMAP.md` (EV-99's line); 02's guard pins; this plan.
- **Change:** each with recipes in `arpg` and one other genre: a roll that carries tags beside the base's, with the public pool (SX4, EV-99); a saved `data` map on an item instance (SX5); an item `condition` from 0 to 1 that scales its lines, shown by `explain_item` (SX7); `blocked_by` on an ability, a refusal with its reason (SX7); the struck site on `DamagedPart` and `HitRecord`, and a worn slot's `site` whose item's `grant` tags join rule matching there (SX9).
- **Done-when:** `cargo test --locked -p tungsten-kit` → exit 0 and `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, each new test and recipe its plan names printed `ok`, among them a roll with carried tags drawing only what they weigh and a save round trip keeping `data` and `condition`; `rg -q 'EV-99' ROADMAP.md; test $? -eq 1`.
- **Commit:** its plan's, the last `docs: close body-kit, sexton step 8 landed`.
- **Moves:** an item's saved form, with its migration; digests; `api/`.

### Step 9: The body is the build

- **Plan:** `docs/plans/sexton/body.md`. Rows: SX3, SX8, SX11, SX26, SX52. Must: 6 body slots, 15 graft bases, stats from donors' traits.
- **Files:** as Step 3's.
- **Change:** six worn slots on body sites; 15 graft bases with their affix pools; rendering a corpse (an item with its donor's name, traits and seed) into a graft whose roll carries the donor's traits; salvaged grafts with a past; surgery as a timed advert in world days ending in the equip; power as a rate on supply, heat as a status, maintenance on `condition`; a replaced site drops its wounds and the flesh left keeps its needs; people's opinion reads the share of the Sexton that is machine; the body screen; a graft's explanation in the game's words.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that a graft rendered from a donor with a trait draws that trait's affixes on a fixed seed, that surgery through a skip equips at its end, that an unpowered graft's lines drop at its band, that a save round trip holds the body, and that a 16th base loads from a fixture file with no Rust; `CLI check` → exit 0; `CLI run --script scripts/graft.json` → exit 0; `CLI render --screen body -o target/tungsten/review/body/screen.png` → exit 0, linked.
- **Commit:** its plan's, the last `docs: close body, sexton step 9 landed`.
- **Moves:** none outside the game.

### Step 10: The fight

- **Plan:** `docs/plans/sexton/fight.md`. Rows: SX1, SX2, SX12, SX14, SX53. Must: 12 skills and 4 forbidden powers; 4 demon kinds, raiders.
- **Files:** as Step 3's, and `examples/04_sexton/input.json`.
- **Change:** 12 skills as sheets on the fuels and 4 forbidden powers with their acts; four demon kinds (Q4) and raiders with levels, rarity, packs, tokens, surround and cover; hit feel; pad bindings and aim by the device last used (Q1); a townsperson and a raider on the Sexton's own sheets.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that one skill a fuel resolves as `explain_hit` prints it, that an NPC's use of a skill costs what the Sexton's does, that twelve attackers hold to their tokens, and that a 13th skill and a fifth foe each load from a fixture file with no Rust; `CLI check` → exit 0; `CLI run --script scripts/fight.json` → exit 0; a `CLI render --loop` a skill family linked.
- **Commit:** its plan's, the last `docs: close fight, sexton step 10 landed`.
- **Moves:** none outside the game.

### Step 11: Kit: a town's memory and the law's tools

- **Plan:** `docs/plans/sexton/law-kit.md`. Rows: SX14, SX35, SX38, SX39.
- **Files:** `crates/tungsten-kit/src/{ai/acts.rs,ai/relations.rs,react/cues.rs,chemistry/**,foundation/explain.rs,story/**}` and its tests; `crates/tungsten/src/story.rs`; the recipes and fixtures as Step 2's; `api/*.txt`; `docs/getting-started.md`; `ROADMAP.md` (the Later lines it lands: `D-241`'s reaction record, `D-315`'s `when`, other-entity filter and run-time speaker name); `examples/01_platformer/tests/game/guards/**` and 02's pins; this plan.
- **Change:** each with recipes in `rpg` and one other genre: act records at a town's scale: a public `tell`, the teller on the record, the cap and keep time as `relations` fields in world time, records saved (SX35); an `explain` record for a reaction, the stimulus, the rule and why, on a receiver or a cell (SX38); cue rules' `when`, a filter on a `witnessed` act's tags and a filter over the event's other entity, and a speaker's name set at run time (SX14, SX39).
- **Done-when:** `cargo test --locked -p tungsten-kit` → exit 0 and `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, each new test and recipe its plan names printed `ok`, among them a told record kept through a save and a reaction's record naming its rule; `cargo test --locked -p example-01-platformer --test game guards` → exit 0, a moved pin named with its cause.
- **Commit:** its plan's, the last `docs: close law-kit, sexton step 11 landed`.
- **Moves:** 01's pit pins if the cue path's counts move; a saved section for act records, with its migration; digests; `api/`.

### Step 12: The law and corruption's stages

- **Plan:** `docs/plans/sexton/law.md`. Rows: SX31, SX33–SX36. Must: corruption's stages and the spiral; 8 edicts, the purge and confession; Wardens and Censers.
- **Files:** as Step 3's.
- **Change:** eight edicts as data, enacted and repealed by the director; a person's heresy as a counter, the Sexton's the same; Wardens who patrol, confront, arrest and report; Censers who purge the outside and, at the director's call, the town, their fire against corruption with Step 11's records as its causes; confession with the Prior; reports both ways through `tell`, a lie a told record its teller knows false; each stage's behaviour and the early cure; favour as a counter that buys an edict's licence, never immunity.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that one act is judged the same for the Sexton and a neighbour, that a reported neighbour is confronted within a day, that a purge burns corruption back and its cause reads in the notebook, that 30 days headless on a fixed seed end the run by the spiral alone and do not with the lamps kept, and that a ninth edict loads from a fixture file with no Rust; `CLI check` → exit 0; `CLI run --script scripts/purge.json` → exit 0.
- **Commit:** its plan's, the last `docs: close law, sexton step 12 landed`.
- **Moves:** none outside the game.

### Step 13: Assets: people, foes, the law's soldiers

- **Plan:** `docs/plans/sexton/people-art.md`, the brief; its run an asset session at max.
- **Files:** as Step 7's.
- **Change:** families on Step 7's accepted direction: townsfolk from a parts rig in eight facings (idle, walk, work, pray, sleep, carried, dead), the Sexton's clips for Step 10's skills, Wardens, Censers, four demon kinds, raiders, the fight's effects and their sounds.
- **Done-when:** as Step 7's, a family at a time.
- **Commit:** `feat(sexton): add the people's and foes' families`, then `docs: close people-art, sexton step 13 landed`.
- **Moves:** none outside the game.

### Step 14: Engine: floors' light, materials, a voice's rate

- **Plan:** `docs/plans/sexton/presentation-engine.md`. Rows: SX43, SX50, SX51. Read `crates/tungsten-render/AGENTS.md` first; the tungsten-wgpu skill applies.
- **Files:** `crates/tungsten-render/src/**`, `assets/shaders/**`; `crates/tungsten/src/{light_extract.rs,asset_loader/**,audio.rs,tilemap_extract.rs}`; `crates/tungsten-core/src/{lighting.rs,audio.rs,assets/audio.rs}`; `crates/tungsten-kit/src/chemistry/**`; their tests; `examples/03_fixtures/**` (the `house` and `lighting` scenes and goldens it moves); `api/*.txt`; `docs/**`; `ROADMAP.md` (`D-335`'s two lines); this plan.
- **Change:** a light mask per floor, so a floor's lamps light that floor alone (SX43); chemistry's tile statuses and fields per floor (SX43); a prefab `sprite`'s material and a tile status's look through one (SX50); a rate on a voice, set at its play and after, resampled in the mixer on `D-034`'s ring (SX51), and the score's premise probed beside it: voices started in one frame start on one sample and stay in step.
- **Done-when:** `just visual` → exit 0 on the reference machine, only the goldens its plan names retaken and every orthogonal one unchanged; a pixel test that a lamp on floor 1 leaves floor 0 dark; a kit test that a status on floor 1's cell reaches no cell of floor 0; audio tests that a voice at half rate takes twice the frames and that two voices started in one frame stay sample-aligned over a minute at one rate; `just smoke` → exit 0.
- **Commit:** its plan's, the last `docs: close presentation-engine, sexton step 14 landed`.
- **Moves:** the light data's layout if the mask needs a field, with the pins it moves; the `floors` and `iso` rows' guard pins; the audio ring's commands.

### Step 15: The town

- **Plan:** `docs/plans/sexton/town.md`. Rows: SX17, SX25, SX28, SX43, SX49, SX51 (its layers). Must: 30 people and one town layout; the calendar, day and night, and schedules.
- **Files:** as Step 3's, and `scripts/perf-rows.json`, `docs/perf/benchmarks.md`, `.claude/skills/tungsten-perf/SKILL.md`.
- **Change:** 30 people with families and dated memories, jobs across the town's machines; one layout with floors: tenements, the bell tower, the ossuary under the chapel; machines bearing the death masks of named dead; the Prior as a person, pious or venal by a rolled trait, reportable, mortal and replaced; requests at dawn; the score's layers on placeholder stems, each stem's volume by the town's state and the rate by discord's band (SX51); the row `e04-purge` at Must's scale, a night purge in the town, with its counter guard.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that 30 people pass ten days headless with each job held or reported vacant, that the Prior's death raises a successor, that the ossuary's lamps light its floor alone, that discord at its top band sets the score's rate below 1 and a calm town plays its base stems alone, and that the town's save round trip holds; `cargo test --locked -p example-04-sexton --test game guards` → exit 0; `just perf run e04-purge` → exit 0, functional only (`D-226`); `CLI check` → exit 0; `CLI run --script scripts/town.json` → exit 0.
- **Commit:** its plan's, the last `docs: close town, sexton step 15 landed`.
- **Moves:** the perf rows' list; the perf skill's row names.

### Step 16: Engine: generator parameters and a run's one save

- **Plan:** `docs/plans/sexton/run-engine.md`. Rows: SX45, SX47.
- **Files:** `crates/tungsten-core/src/{assets/room/**,save/**}`; `tools/cli/src/**`; `crates/tungsten/src/**`; `templates/basic/{src/**,tests/**,AGENTS.md}`; `examples/01_platformer/src/shell/**`, `examples/04_sexton/src/shell/**`; `docs/levels.md`, `docs/getting-started.md`; `api/*.txt`; this plan.
- **Change:** a parameter value on a generation, read by the generator, saved in `Generation`, passed by `regenerate`, `tungsten check`'s sweep and `level generate` (SX45); a run mode in the template's shell: one autosave slot, no manual slots, the save deleted at the run's end, chosen at the seam, the default as it is, the shell's bytes copied to 01 and 04 in the same commit (SX47).
- **Done-when:** a core test that a generation with a parameter regenerates equal after a save and a load; a template test that run mode writes one slot and deletes it at the run's end; `tokei templates/basic/src/shell -t Rust -o json`'s `code` at most 2,900 (`D-199`); `bash scripts/template-check.sh` → exit 0; `cargo test --locked -p example-01-platformer` → exit 0.
- **Commit:** its plan's, the last `docs: close run-engine, sexton step 16 landed`.
- **Moves:** `Generation`'s saved form, with its migration; the shell's bytes in three places.

### Step 17: The outside

- **Plan:** `docs/plans/sexton/outside.md`. Rows: SX37, SX45, SX46. Must: 3 site kinds and 2 outside terrains; the notebook.
- **Files:** as Step 3's.
- **Change:** three site kinds as generators that take the region's state (who holds the site, its corruption, what was taken before) and two terrains; packs placed by data; the region map, showing the sites and routes the notebook holds and nothing else; travel that costs world time and supply; the notebook in full: entries by person, place and day, their sources, and a contradiction marked when two sources disagree.
- **Done-when:** `CLI check --seeds 16` → exit 0 over every generator; `cargo test --locked -p example-04-sexton` → exit 0, with tests that a site generated at high corruption holds more of its packs than at low, that a site left and entered again keeps its changes and its tile corruption, that the map shows no site the notebook lacks, and that travel moves the clock and spends supply; `CLI run --script scripts/expedition.json` → exit 0.
- **Commit:** its plan's, the last `docs: close outside, sexton step 17 landed`.
- **Moves:** none outside the game.

### Step 18: Assets: places, machines, the UI

- **Plan:** `docs/plans/sexton/places-art.md`, the brief; its run an asset session at max.
- **Files:** as Step 7's.
- **Change:** the town's full tileset with its stairs, roofs and cut walls; two outside terrains and the sites' props; machines with death masks; item and graft icons; the HUD, the body screen, the notebook, the map and their theme; discord's look: corrupted tiles, the oil-slick material through Step 14, the post stack by local corruption.
- **Done-when:** as Step 7's, a family at a time.
- **Commit:** `feat(sexton): add the places' and screens' families`, then `docs: close places-art, sexton step 18 landed`.
- **Moves:** none outside the game.

### Step 19: Storylets and barks

- **Plan:** `docs/plans/sexton/storylets.md`. Row: SX39. Must: 80 storylets.
- **Files:** as Step 3's.
- **Change:** a `storylets` kind (a condition, a weight, a cooldown, a conversation or an event, its effects) and its selector; barks as cue rules under Step 11's `when` and run-time names; 80 storylets on the town's people, the law, the dead and the machines.
- **Done-when:** `CLI check` → exit 0, every storylet's references and conditions resolving; `jq 'length'` over the storylets' files summing to at least 80; a test that 30 days headless on three seeds fire at least 40 distinct storylets and none twice inside its cooldown; a fresh-context read of every storylet against the concept's two fixed lines and original-IP list, its findings fixed and its report quoted; an 81st storylet loading from a fixture file with no Rust.
- **Commit:** its plan's, the last `docs: close storylets, sexton step 19 landed`.
- **Moves:** none outside the game.

### Step 20: Runs: one save, death, the chronicle

- **Plan:** `docs/plans/sexton/runs.md`. Rows: SX40, SX47. Must: one save per run, and the chronicle.
- **Files:** as Step 3's.
- **Change:** the shell's run mode on; the Sexton's death, by corruption, the law or wounds, ends the run: the save deleted and the chronicle shown, a saved resource of dated entries on the storyteller's log and the game's events; a new run rolls a new town from its seed.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that a death deletes the slot and the title offers no continue, that a fixed seed's chronicle matches its pinned digest, and that two seeds roll two towns; `CLI run --script scripts/run-end.json` → exit 0; `CLI render --screen chronicle -o target/tungsten/review/runs/chronicle.png` → exit 0, linked.
- **Commit:** its plan's, the last `docs: close runs, sexton step 20 landed`.
- **Moves:** none outside the game.

### Step 21: Assets: sound and score

- **Plan:** `docs/plans/sexton/sound.md`, the brief; its run an asset session at max. Row: SX51.
- **Files:** as Step 7's.
- **Change:** the hymn as loops inside the machines, a sound ID a part; the law's bells; the world's sounds (machines, doors, fire, rendering); the score's stems in place of Step 15's placeholders, under its layers, with no game source changed.
- **Done-when:** as Step 7's, with the review's loop and loudness checks; `cargo test --locked -p example-04-sexton` → exit 0, Step 15's score tests unchanged.
- **Commit:** `feat(sexton): add the sound and score families`, then `docs: close sound, sexton step 21 landed`.
- **Moves:** none outside the game.

### Step 22: The Must playthrough

- **Plan:** none; the owner's session.
- **Files:** this plan, `ROADMAP.md`; `scripts/release.py`, `tools/launcher/src/main.rs` and `.github/workflows/release.yml` if the owner ships it (Q8).
- **Change:** the owner plays a full run, about 90 minutes, from a release build. Their notes are triaged in the session: fixes as one medium plan, the rest parked. The re-cut: Stage C's steps confirmed, cut or reordered (Q10); a Could line to Later only at the owner's word.
- **Done-when:** `cargo build --release --locked -p example-04-sexton` → exit 0; the evidence row quotes the owner's verdict and the re-cut, and holds §2.6's third measure as read that day.
- **Commit:** `docs(plans): record sexton's must playthrough`.

### Stage C: Should

Re-cut at Step 22; each step's plan is written only after it.

### Step 23: Kit: Should's gaps

- **Plan:** `docs/plans/sexton/should-kit.md`. Rows: SX6, SX10, and what Step 22 adds.
- **Files:** `crates/tungsten-kit/src/{build/**,items/**,intent/**}` and its tests; the recipes and fixtures as Step 2's; `api/*.txt`; `docs/getting-started.md`; `ROADMAP.md` (EV-103's line if the link check rides); this plan.
- **Change:** a base's or affix's `supports`, linked while worn and unlinked at the take-off (SX6); a passive node's `when` (SX10).
- **Done-when:** `cargo test --locked -p tungsten-kit` → exit 0 and `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, each new test and recipe its plan names printed `ok`, among them a support that leaves its skill when its item is taken off.
- **Commit:** its plan's, the last `docs: close should-kit, sexton step 23 landed`.
- **Moves:** digests; `api/`.

### Step 24: Should: the wider world and its people

- **Plan:** `docs/plans/sexton/wider-world.md`. Rows: SX19, SX20, SX23, SX27. Should: 50 people, 2 town layouts, neighbouring settlements as background rows; the pre-history; hired help.
- **Files:** as Step 15's.
- **Change:** 50 people and a second layout; neighbouring settlements as holders whose stats the director and the sites read; the 30-day pre-history as day skips under the game's history rules, its events in the chronicle and the notebook; hired townsfolk and mercenaries with pay, food, morale, an empty job and the law's attention, no cap; holy days and the tithe as dated entries (Q5).
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that a run starts with at least ten dated events before day one, that the pre-history takes under five seconds headless, that a hired neighbour's job stands vacant and their pay is charged each day, and that a settlement's corruption changes what a site near it holds; `cargo test --locked -p example-04-sexton --test game guards` → exit 0, the pin re-read at 50 people; `CLI run --script scripts/prehistory.json` → exit 0.
- **Commit:** its plan's, the last `docs: close wider-world, sexton step 24 landed`.
- **Moves:** `e04-purge`'s guard pin and workload version.

### Step 25: Should: the build and the faith

- **Plan:** `docs/plans/sexton/faith.md`. Rows: SX6, SX10, SX36, SX48. Should: 10 slots, 30 graft bases, 60 affixes and 12 modules; the faith tree (about 60 blessings) and saints across runs; indulgences.
- **Files:** as Step 3's.
- **Change:** ten slots, 30 bases, 60 affixes, 12 modules on Step 23's supports; the faith tree as a passive tree of about 60 blessings (Q3); a profile beside the save: a dead Sexton canonised, a saint's blessings unlocked in later runs, a verse of the hidden truth a death; indulgences.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that a blessing unlocked by one run's saint is allocable in the next and not before, that the profile survives a run's deleted save and loads from its pinned older form, and that a 13th module loads from a fixture file with no Rust; `CLI check` → exit 0; `CLI render --screen faith -o target/tungsten/review/faith/tree.png` → exit 0, linked.
- **Commit:** its plan's, the last `docs: close faith, sexton step 25 landed`.
- **Moves:** none outside the game.

### Step 26: Should: threats and places

- **Plan:** `docs/plans/sexton/threats.md`. Rows: SX12, SX34, SX39, SX45. Should: the Knell; 8 demon kinds and 3 human bands; 6 site kinds and 3 terrains; 200 storylets.
- **Files:** as Step 15's.
- **Change:** four more demon kinds and three human bands; the Knell, called when discord or the Sexton's heresy climbs; three more site kinds and a third terrain; storylets to 200, read as Step 19's were; `e04-purge` with the Knell.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0, with tests that the Knell comes at its threshold and not below; `CLI check --seeds 16` → exit 0; the storylets' count at least 200 and their read quoted; `just perf run e04-purge` → exit 0, functional only (`D-226`), and its guard → exit 0 at the new workload version.
- **Commit:** its plan's, the last `docs: close threats, sexton step 26 landed`.
- **Moves:** `e04-purge`'s workload version and pin.

### Step 27: Assets: Should's families

- **Plan:** `docs/plans/sexton/should-art.md`, the brief; its run an asset session at max.
- **Files:** as Step 7's.
- **Change:** the second layout's and third terrain's tiles, the new foes, the Knell, the new grafts' and modules' icons, the faith tree's screen, their sounds.
- **Done-when:** as Step 7's, a family at a time.
- **Commit:** `feat(sexton): add should's families`, then `docs: close should-art, sexton step 27 landed`.
- **Moves:** none outside the game.

### Stage D: the proof

### Step 28: The proof

- **Plan:** `docs/plans/sexton/proof.md`. §2.6.
- **Files:** `perf-runs/713g-eval/harness/**` (machine-local); `examples/04_sexton/README.md`; this plan.
- **Change:** the harness's third workspace kind: the game in a whole-repository export, a frame that keeps changes under `examples/04_sexton/`, its suite line, scope rule and warm build (A6). A pass of ten tasks at xhigh: §8's five on the game (add a foe, a site template, a sound, a status with an interaction, and fix a broken prefab) and five of its own (add a graft base, an edict, a storylet, a machine, and a blessing, or a skill where Step 25 was cut). Each seam fixed, or a Later line. The other four measures read.
- **Done-when:** the pass's ten verdicts quoted, each `complete` or its seam named; the owner's second full run's verdict quoted; the forced-change log's rows counted by crate, none without a commit or a `worked around` mark; §2.6's third measure read again; `just perf run e04-purge` → exit 0 and its guard → exit 0.
- **Commit:** its plan's, the last `docs: close proof, sexton step 28 landed`.
- **Moves:** none.

### Step 29: Close

- **Files:** this plan (deleted), `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/plans/roadmap-redo.md`, `docs/plans/sexton/README.md`, `examples/04_sexton/README.md`, `docs/known-issues.md`.
- **Change:** a decision, through the tungsten-decision skill, recording the proof's five measures; the forced-change log moved into the game's README; open follow-ups to known issues or Later; this plan and its citations deleted; `sexton` out of Now and `phase-9` back in it; the redo's §3 naming 9.1 as next.
- **Done-when:** `just check` → exit 0; `just repo-check` → exit 0; `rg -q 'plans/sexton/roadmap' ROADMAP.md docs crates examples templates scripts; test $? -eq 1`; the game plays a full run from a release build, quoted.
- **Ends with:** the commits, the evidence, what the owner should try, and 9.1's plan prompt.

## 4. Open questions

The concept left the first four to this plan.

| # | Question | Default |
| --- | --- | --- |
| Q1 | Input | Mouse and keyboard through the grey box; pad bindings and aim by the device last used at Step 10; rumble out (SX53) |
| Q2 | The final names | The working names stand through Must, each held in data (speakers, items, the game's title in `tungsten.json`), so a rename is a data edit; the owner settles them at Step 22 |
| Q3 | The faith tree's shape | A passive tree of about 60 blessings in three branches, designed by Step 25's plan from the Must playthrough |
| Q4 | The demon roster | Four kinds by Step 10's plan, each pressing a different fuel, grown from the grey box's one; four more at Step 26 |
| Q5 | Holy days and the tithe, which the concept's systems name and its cut list does not | Should, in Step 24; the Must calendar is day and night and schedules, as the cut list says |
| Q6 | Whether the grey box holds any law | One edict, on the forbidden power, and one Warden: without the law's eye the corruption fuel costs nothing a tester could read |
| Q7 | The tester | Someone who has not read the concept; failing that, the owner on a seed they have not seen |
| Q8 | Whether releases ship the game | Not shipped until the owner accepts Step 22's run; then `TITLES` and the launcher's `FOLDERS` |
| Q9 | Which health model kills | `Health`, one pool; the body's sites carry wounds that impair, and a graft replaces a site |
| Q10 | Whether Should is built in full | Yes, re-cut at Step 22; a cut Should leaves Step 28 on Must's scale |
| Q11 | A bar for the game's Rust against its data | None: reported beside 01's, with each "loads from a fixture file with no Rust" test as the data-only check |
| Q12 | The town's layout while the Sexton is out | The town kept loaded (§2.1), probed at Step 1 |
| Q13 | A second critique round on this roadmap | Only if round 1 changes a mechanism, as the skill says |

## 5. Invariants

- **May move:** `Cargo.lock` and the release's lists (Step 1); kit recipe digests, `api/` snapshots and 02's guard pins where a kit step's plan names them (Steps 2, 8, 11, 23); 01's pit pins if the cue path's counts move (Step 11); the goldens Step 14's plan names; saved forms with a migration each (Steps 8, 11, 16); the shell's bytes, in the template and both games at once (Step 16); `e04-purge`'s pin and workload version (Steps 15, 24, 26). Each new value goes in the step's evidence row.
- **Must not move:** the concept's pillars, hook, scope and cut list; 01's and the template's tests and goldens outside the named moves; an orthogonal game's pixels; the other perf rows' workloads; Phase 9's steps and numbers; the two fixed content lines.

## 6. Stop conditions

- A done-when check fails: the step's own plan restores, marks it skipped and carries on with what does not depend on it, as the skill says; this plan's evidence row records it.
- A probe of Step 1 fails with no fallback in its row: stop, and put the choice to the owner.
- A gap proves a size larger than its row's (S to M, M to L), or needs a new dependency or a change to the core/render seam: the kit or engine step stops at its plan's critique with the finding; the game step runs on the row's fallback and the log records it.
- Two no-goes in a row at Step 6: the roadmap stops. A change to the concept is the owner's.
- The owner rejects the look twice at Step 7: the asset steps stop for a direction conversation; the code steps carry on.
- A step would change the concept's scope or cut list: stop, and put it to the owner as a question.

## 7. Critique

**Round 1.** gpt-6-astra through Codex at xhigh, `--repo --force` (the plan is over the size guard), 2026-12-17, read at `52d20954` with the working tree, under a focus file naming the order's premises, Step 1's wiring, the done-when checks and the go/no-go. Five findings, all right, all applied. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 4000), 174.9 s, tokens in 563419 (cached 502067), out 6282 (reasoning 3437), commands 5, output 90.8 KB (largest 49.4 KB), usage 5h 0% → 35%, week 0% → 6%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. Step 2 called its band event "the record a skip already gives"; a skip keeps a watched holder's tags alone, with no cause, and runs no step, so sleep (Step 3) and travel (Step 4) would lose Step 5's causes and the consequences hung on band events | `crates/tungsten-kit/src/sim/explain.rs:265-275` (`SkipEvent`: `at`, `entered`, `left`); `crates/tungsten-kit/src/sim/skip.rs:96-98` ("No step runs", a record of each watched holder's events), `:251-258` | Right | SX22 reads in live play and in a skip, for every holder, S–M (the counts: 15 S, 4 S–M); Step 2's item 2 keeps a skip's events for the next step, with a recipe that ticked and skipped agree for an unwatched holder; Step 3's skipped night compares band events; Step 5 sleeps its ten nights as skips and runs the consequences at the step after; the digest's line |
| 1.2 | Medium. The go/no-go scored every event of the truth log, while Step 5 keeps an unseen, untold event out of the notebook, so keeping the character's knowledge could force a no-go; "from the chronicle" is Step 20's | §2.3; Step 5's done-when; Step 20 | Right | §2.3 gains the scored set (events marked reached; the unreached counted beside the verdict, not scored; under five, no verdict and another seed), the surfaces a tester learns from, and "from the notebook"; the truth log marks each event reached or not; Step 5 tests both marks and at least five reached, one from a skipped night; Step 6's row reads "n of m reached, k unreached"; 6b takes the unreached the owner names |
| 1.3 | Medium. Step 1's `{ workspace = true }` drops the dev-dependency's `testing` feature the copied tests need | `templates/basic/Cargo.toml:15`; `Cargo.toml:35`; `templates/basic/tests/game/main.rs:24`; `examples/01_platformer/Cargo.toml:22` | Right | Step 1's item 1 keeps `features = ["testing"]` on the dev-dependency, as 01's line does |
| 1.4 | Medium. Step 21, an asset step on `tools/**` and `assets/**`, promised the score's game Rust and a test of it | Step 7's files; SX51 ("game Rust (~150 lines) for layers") | Right | The layers and their test move to Step 15 on placeholder stems (its rows gain SX51); the stems-in-time probe becomes an audio test of Step 14, beside the rate; Step 21 swaps the stems with no game source changed and re-runs the game's tests |
| 1.5 | Medium. Step 28's pass adds a blessing, which exists only if optional Step 25 ran | Q10; §2.6; Step 25 | Right | The fifth task is a blessing, or a skill where Step 25 was cut |

**Round 2**, the last. The same critic at xhigh, `--repo --force`, 2026-12-17, on this plan without §7 and the logs, under a focus file naming round 1's six changes (none rejected). One finding, right, applied; no third round. Footer: `critique: model gpt-6-astra, effort xhigh, context 872000, mode repo (output cap 4000), 184.8 s, tokens in 842561 (cached 778934), out 5109 (reasoning 2410), commands 4, output 25.3 KB (largest 13.9 KB), usage 5h 35% → 68%, week 6% → 11%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | Medium. Round 1's five-event minimum made a short session "no verdict" even with a miss in it, so four reached events with one unexplained could be followed by a go on another seed, the miss never fixed | §2.3; Step 6; the concept's `README.md:60` ("If they can't, making the game legible comes before any content") | Right | The minimum binds a go alone: at least five scored events in one session, each explained. One unexplained scored event is a no-go whatever the set's size; a smaller set with no miss gives no verdict. Step 6's row says the same |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-18 | done | `home` in six commits: the copy (`d05079d2`), the game's rules (`6f0d0c25`), the repository's lists (`40392131`), the skeleton (`edc14ac3`), the probes (`e36d52c8`) and the close. Probes, kept as five tests in `tests/game/probes.rs`: SX21 holds (with the Sexton in the site, a town-owned person chose a bench's `sit` and walked toward it, still the town's after the leave); SX45 holds (the driver's travel entered a room generated from the site's template at its `entry`, and its leave put him at the gate's return); SX13 under the view holds (at each of the eight moves the held remains sat within 0.5 px of his point plus the hold's offset as the kit faces it), and home from the site fails (the leave's unload despawns the remains the site owns, held or not: the forced-change log's row 2, `open`, for Step 4's carry; the test kept ignored); SX28 holds (a townsperson's mind took the Sexton's `greet`, a meeting he hosts with no mind). `cargo test --locked -p example-04-sexton` → exit 0 (the game suite 31 passed, 1 ignored); `cargo fmt --all -- --check` → exit 0; `just check` → exit 0 (7,289 run, 7,289 passed, 76 skipped); `just repo-check`, `just ctx`, `just script-test` and `just sexton-check` → exit 0; `just smoke` → exit 0 (`example-04-sexton ... OK`, four of four examples); `CLI run --script scripts/walk.json` → exit 0 (`660 frames, 0 captures, 4 asserts: passed`: through the gate to the site and back, within 8 px of `gate_return`); `CLI render --after start_run --at 768,768 --frame 120` → exit 0, `target/sexton/home/town.png` (machine-local): the town's placeholder ground, the Sexton at its centre and five of the 15 people; `git diff --quiet b0dc3e6f -- crates templates tools api examples/01_platformer examples/02_bench examples/03_fixtures` → exit 0. Forced changes: row 1 (`worked around`, 51 lines) and row 2 (`open`) | `examples/04_sexton/`, `Cargo.toml`, `Cargo.lock`, the release and preflight scripts, `docs/LLM_INDEX.md`, `justfile` |
| 2 | 2026-12-18 | done | `greybox-kit` in eight commits: the plan (`c01d9262`), a player's use (`8269613e`), band crossings (`1884d3fd`), the witnessed event (`8bb97ccc`), the clock and world conditions (`b78b7e7a`), kept tile statuses (`55e3a620`), the decision (`9a4504b9`, `D-353`) and the close. Each item test-first with a recipe in two genres, ten recipes and 22 digest lines added, no existing line moved: SX16, `a_colonist_at_the_keys_eats_at_the_larder_as_a_mind_does` (sim) and `a_pressed_tap_pours_and_stops_when_the_drinker_walks_off` (rpg), its eight kit tests from `0 passed; 8 failed` on a reserve-only stub to `8 passed`; SX22, `a_hunger_crossing_reads_once_alike_ticked_or_skipped` (sim: the ticked and the skipped world's digests equal at each step size, `40c0efd57a8d0c0f` and `3fcb4414f9e02e61`) and `a_scavengers_wake_is_one_crossing_with_its_rest_lines` (top_down), nine tests from `1 passed; 8 failed` to `9 passed`; SX35's event, `a_seen_theft_sends_one_witnessed_each_seen_or_told` (rpg) and `a_keepers_sight_of_a_poach_is_one_witnessed` (top_down), four tests from `0 passed; 4 failed` to `4 passed`; SX24 and SX41, `the_watch_storyteller_fires_by_hour_day_and_the_mess_halls_stat` (sim: twelve firings over 52 live world hours) and `the_night_stall_sells_after_dusk_while_it_is_cold` (rpg), seven tests from `0 passed; 7 failed` to `7 passed`; SX30, `the_yards_blight_waits_out_a_walk_down_the_lane` (sim) and `the_ridges_smoke_waits_out_ten_seconds_in_the_bunker` (top_down), the two tests ignored as a known issue and seven new ones from `0 passed; 9 failed` to `2 passed` and `7 passed`, the P2 row out of known issues. Moved, each by its item: 02's `encounters` guard (`events_sent: 0 -> 31`, `allocations: 1958 -> 1989`, `allocated_bytes: 705234 -> 706413`, the event) and its `perception` guard (`allocated_bytes: 618450 -> 619890`: `TileStatuses`' kept map, 24 bytes boxed again at each of the window's 60 steps, the allocation count unmoved); the describe census (shapes 233 → 237, numeric fields 431 → 439); `tile_statuses`' saved version 1 → 2; `ROADMAP.md`'s EV-84 out and EV-86 cut to what stays. At the close: `cargo fmt --all -- --check` → exit 0; `just check` → exit 0 (`7337 tests run: 7337 passed, 74 skipped`); `just repo-check` and `just ctx` → exit 0; `just smoke` → exit 0 (`example-04-sexton ... OK`, four of four examples; `Benchmarks passed: 65/65`); `cargo test --locked -p tungsten --lib -- kit_recipes` → exit 0 (`397 passed; 0 failed; 0 ignored; 0 measured; 1106 filtered out`), each of the ten `ok`; `git diff --quiet 3b5e5276 -- examples/04_sexton crates/tungsten-core templates tools` → exit 0; the deleted plan's path cited nowhere under `ROADMAP.md`, `docs`, `crates` or `examples`, and its name nowhere under `crates` or `examples` → exit 0 each. Forced changes: rows 3–7, each `landed` in `tungsten-kit`. Open, as known issues' follow-ups: a storyteller's check reads a condition at the clock's now, not at its own time, so a skip fires none of the events the clock forms gate (the first of this plan's follow-ups below), and five smaller | `crates/tungsten-kit/src/{ai,sim,story,chemistry,damage}/`, `crates/tungsten/src/tests/kit_recipes/`, `crates/tungsten/tests/fixtures/kit/`, `examples/02_bench/src/tests/guards/{encounters,perception}.json`, `api/`, `docs/getting-started.md`, `docs/known-issues.md`, `DECISIONS.md` |

## Forced-change log

| # | Change | Forced by | Crate | Commit |
| --- | --- | --- | --- | --- |
| 1 | `worked around` (51 lines): the areas driver's `Areas::current` outlives a run, since only `leave` clears it and nothing resets it, so a run ended in the site leaves the next run's driver naming it. The game keeps where the Sexton is in its own `Trip`, owned by the gameplay state, set by `AreaChanged`'s `to` and a continue's `start`, and reads the save's room from it, by the side of `SITES_AT` he stands on while a landing's `AreaChanged` waits for the clock to run. The umbrella's smallest change: `areas` resets its `current` when the run's state goes, or a `reset` call | SX21 and SX44: a New Game, Retry or town load after a run left in the site | tungsten (`areas`) | `edc14ac3`, `feat(sexton): a walking skeleton in an isometric town` |
| 2 | `open`: the areas driver's leave unloads the room it leaves, and `unload_room` despawns every saved entity the room's area owns, a carried one with the rest, so the site's remains carried out through its exit stays in the site's kept record (`crates/tungsten/src/areas.rs:667`, `crates/tungsten-core/src/assets/room/spawn.rs:715-746`; Step 1's probe `the_dead_he_carries_from_the_site_reach_town`, kept ignored). The fallback, game Rust (about 60 lines) taking the carried body out of the site before the leave and holding it in town, lands with Step 4's carry | SX13: a dead body carried home from a site | tungsten-core (`unload_room`), tungsten (`areas`) | `e36d52c8`, `test(sexton): probe minds, generated travel, carry and meet` |
| 3 | `landed`: a player's use of a smart object's advert runs it as a mind's does: a press, and `use_advert` naming the advert, draw its stock, apply its `using` status and begin its `work`, each ended when its place goes; `UseRefused` names a refusal, which draws and replaces nothing | SX16: the Sexton eating, praying, and feeding or repairing a machine as the townsfolk do | tungsten-kit (`ai/smart.rs`) | `8269613e`, `feat(kit): a player's use runs its advert's stock, status and work` |
| 4 | `landed`: `sim::BandCrossed`, an event at each dynamic stat's and sim status's band entered or left, with its world time, the amount applied and the lines in force, for every holder; built alike in live play, a skip and a catch-up, a skip's sent in time order at the next step; opt-in by registering it | SX22: a cause and a consequence for a stage rising, a lamp going dark or a need breaking, slept through or seen | tungsten-kit (`sim/pass.rs`, `damage/effects.rs`) | `1884d3fd`, `feat(kit): a band's crossing as an event with its time and lines` |
| 5 | `landed`: `Witnessed`, an event once a witness keeps a record of an act, seen or told, with the act's world time on the record and the event | SX35 (its event): who saw or heard of an act, for the law and the notebook | tungsten-kit (`ai/acts.rs`, `ai/relations.rs`) | `8bb97ccc`, `feat(kit): a public witnessed event, seen or told` |
| 6 | `landed`: the conditions `phase`, `day`, `hour`, `world` and `space` in the closed `Condition`, and the public reads `sim::world_stat` and `sim::world_tags` | SX24 and SX41: the director's and the storylets' gates on the clock, the weather and a district's stat, with no mirror into counters | tungsten-kit (`story/condition.rs`, `sim/mod.rs`) | `b78b7e7a`, `feat(kit): conditions on the clock's phase, day and hour and the world` |
| 7 | `landed`: an unloaded room's tile statuses and waiting reverts kept by area in the kit's saved `TileStatuses` (version 2), clocks stopped, and put back at its next entry, core untouched; `apply_tile_status`, `end_tile_status`, `TileStatuses::iter` and `kept` build and walk them from Rust | SX30: a district's corruption on its tiles across a walk away, a save and a seed from the coarser level | tungsten-kit (`chemistry/tiles.rs`) | `55e3a620`, `fix(kit): an unloaded room's tile statuses and reverts wait for entry` |
| 8 | `worked around` (27 lines): the kit's sim clock steps on the title and between runs, since `Time` holds only under a covered state's `holds_clock` and nothing resets `SimClock`, so a New Game or a Retry would start at the world time the title or the last run reached. The game's `parish::begin_run` opens gameplay's entry with `SimClock::new()`, reseeded with the parish's seed, and `KitRng` reseeded, which a continue's restore then overwrites, and despawns the kit's outdoors holder, whose events are stamped at the old world time and which the next pass makes again; and gameplay's exit takes the old run's `SimState`s off, since the frame that swaps two runs steps the new clock, its first step, while the old run's entities live until that frame's flush. The kit's smallest change: the sim holding its clock until a run starts it, or a `sim::reset` that also starts the outdoors holder and the sim's world-time resources again | SX19: the parish's calendar, every run from its first dawn | tungsten-kit (`sim/clock.rs`) | `feat(sexton): the parish's clock, its lamps and the hour's light` |
| 9 | `worked around` (in data, no Rust): kinematic `top_down_mover`s cast against one another with a filter set in code alone (`TopDownMover::with_filter`, not saved), so fifteen people walking to shared boards and cots stop one another head-on and behind a seated row, and a day's needs go unmet. The game's `person` carries no `rigid_body`: it walks its navigator's grid path with no cast, and the Sexton walks through people. The kit's smallest change: `top_down_mover` taking `mask` and `without` in data, as the platformer controller's casts do (`D-239`) | SX17: fifteen people through a day of shared furniture | tungsten-kit (`motion/top_down.rs`) | `feat(sexton): fifteen people with needs, posts and a day` |
| 10 | `worked around` (in data, no Rust): a game has no read of a stat's declared bounds (`StatDecl` is the kit's own), so a meter of a dynamic stat cannot find the value it is full at. The parish's `hud` rows each carry their meter's `max`, 1 for each need, beside `stats/needs.json`'s own. The kit's smallest change: a public read of a declared stat's `min` and `max` | SX52: the HUD's three meters | tungsten-kit (`foundation/stats.rs`) | `feat(sexton): a hud of his needs and what moves each` |

## Follow-ups

- A storyteller's check time (Step 2; known issues' greybox-kit follow-ups): a storyteller tests an event's `when` at the clock's now, so a skip fires none of the events a `phase`, `day` or `hour` form gates. Step 5's plan lands `Condition::holds_at` and the check passing its own time ahead of the director (SX24), or the spiral sleeps through each night's events.
- The Settings screen offers Damage numbers, which nothing in the game reads since the sample's cue rule went (Step 1's review): the step that brings damage-number cues back sets the `show.damage_numbers` flag from `GameOptions::damage_numbers` on gameplay's enter and resume, as the template sample's `show_damage_numbers` does.
