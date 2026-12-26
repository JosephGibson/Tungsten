# The body is the build (`sexton` step 9) — in progress

- **status:** in progress
- **goal:** Make the Sexton's build of his dead neighbours (the roadmap's Step 9). Six parts of him to wear grafts on, and 15 bases, each rolled for its donor's traits or a salvaged part's past, and four relics, found on raiders alone, that do what no other graft can. A slab in the chapel, where a body becomes a graft, and where a graft goes on him or comes off him in world hours, live or skipped. Supply that powers grafts, heat that locks them, use that runs out. Machine that takes no wound, flesh that keeps its needs, and a part that is gone, which costs him something of its own. A town of three factions, two that mind his machine and one that likes it. An eye that lights the dark in the day's own colour and shows him to it. The body's page, which says all of it in the game's words before he pays for it.
- **non-goals:**
  - Any art: the figure, the six prints and every locked picture stay as they are, so the figure always wears the machine and a part's print stands for all its bases (Steps 12a, 12d and 13c). `ui_print` gains the nine-slice its size on the page needs, and that is data.
  - An engine or kit change. The four gaps met here are worked around in the game and logged (rows 60 to 63).
  - Flesh that grows back, modules (Step 23), ten slots (Step 25).
  - Ammunition and better weapons, the owner's to make later (Q5): no relic touches the gun or his supply.
  - What opinion does beyond a greeting, or a faction beyond its opinion (Step 12), skills on grafts (Step 10), the Skills, Map and Law pages.
  - A new save schema: it stays 9. A new site generator: its version stays 1, so no seed moves.
- **files to touch:**
  - Step 1: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/data/{item_bases,affixes,rarities}/*.json`, `examples/04_sexton/assets/data/stats/grafts.json`, `examples/04_sexton/assets/data/body_plans/humanoid.json`, `examples/04_sexton/assets/data/interactions/{claw,shot}_wounds_flesh.json`, `examples/04_sexton/assets/prefabs/{sexton,graft_drop}.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/mod.rs`, `examples/04_sexton/src/features/graft/{mod,slab}.rs`, `examples/04_sexton/tests/fixtures/graft.json`, `examples/04_sexton/tests/game/{graft,main,skeleton}.rs`, `docs/plans/sexton/roadmap.md` (row 60), this plan.
  - Step 2: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/data/stats/fuels.json`, `examples/04_sexton/assets/data/effects/{heat,hot}_*.json`, `examples/04_sexton/assets/data/abilities/{gun,litany,saw,sprint,wrack}.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/graft/{mod,slab,systems}.rs`, `examples/04_sexton/src/features/parish/components.rs`, `examples/04_sexton/src/features/skills/{components,systems}.rs`, `examples/04_sexton/src/features/spiral/mod.rs`, `examples/04_sexton/src/features/trip/systems.rs`, `examples/04_sexton/src/features/hud/systems.rs`, `examples/04_sexton/tests/game/{graft,skeleton}.rs`, this plan.
  - Step 3: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/prefabs/{slab,raider}.json`, `examples/04_sexton/assets/rooms/town.json`, `examples/04_sexton/src/features/graft/{components,mod,slab,systems}.rs`, `examples/04_sexton/src/features/dead/mod.rs`, `examples/04_sexton/src/features/hud/prompt.rs`, `examples/04_sexton/src/features/site/mod.rs`, `examples/04_sexton/tests/game/{graft,skeleton}.rs`, this plan.
  - Step 4: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/data/item_bases/gone_{arm,head,leg,torso}.json`, `examples/04_sexton/assets/data/effects/operating.json`, `examples/04_sexton/assets/data/abilities/{gun,litany,saw,sprint,wrack}.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/prefabs/slab.json`, `examples/04_sexton/src/features/graft/{components,mod,slab,systems}.rs`, `examples/04_sexton/src/features/parish/components.rs`, `examples/04_sexton/src/features/skills/{components,systems}.rs`, `examples/04_sexton/tests/game/{graft,skeleton}.rs`, `docs/plans/sexton/roadmap.md` (row 61), this plan.
  - Step 5: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/rarities/relic.json`, `examples/04_sexton/assets/data/uniques/{hangmans_arm,martyrs_ribs,pilgrims_leg,widows_eye}.json`, `examples/04_sexton/assets/data/stats/grafts.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/prefabs/{raider,sexton}.json`, `examples/04_sexton/src/features/graft/{mod,slab,systems}.rs`, `examples/04_sexton/src/features/parish/{components,light,mod}.rs`, `examples/04_sexton/src/features/people/mod.rs`, `examples/04_sexton/src/features/sexton/{mod,systems}.rs`, `examples/04_sexton/src/features/trip/systems.rs`, `examples/04_sexton/tests/fixtures/relic.json`, `examples/04_sexton/tests/game/{graft,skeleton}.rs`, this plan.
  - Step 6: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/ui/game/{body,hud,notebook}.json`, `examples/04_sexton/assets/ui/themes/sexton.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/input.json`, `examples/04_sexton/tools/families/ui_him.json`, `examples/04_sexton/tools/ui.md`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/mod.rs`, `examples/04_sexton/src/features/body/{mod,page,card,cords}.rs`, `examples/04_sexton/src/features/rail/mod.rs`, `examples/04_sexton/src/features/graft/{mod,slab}.rs`, `examples/04_sexton/src/features/parish/components.rs`, `examples/04_sexton/src/features/harm/mod.rs`, `examples/04_sexton/src/features/hud/mod.rs`, `examples/04_sexton/src/features/notebook/{mod,page,tracery}.rs`, `examples/04_sexton/tests/game/{body,hud,main}.rs`, `docs/plans/sexton/roadmap.md` (rows 62, 63), this plan.
  - Step 7: `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/src/features/graft/{marks,mod}.rs`, `examples/04_sexton/src/features/hud/{marks,systems}.rs`, `examples/04_sexton/tests/game/{blight,graft,stages}.rs`, this plan.
  - Step 8: `examples/04_sexton/scripts/graft.json`, `examples/04_sexton/README.md`, this plan.
  - Step 9: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md` (the Now line), `docs/known-issues.md` (follow-ups only).
- **ordered steps:** (1) grafts are items; (2) power, wear and heat; (3) the dead by name, the slab and salvage; (4) the slab's work; (5) a light, relics, factions and a walk; (6) the body's page; (7) his body's marks; (8) the demo and the readme; (9) close.
- **done-when:** every step's done-when passes, quoted in the evidence log. `cargo test --locked -p example-04-sexton` exits 0 with the roadmap's tests: a donor's trait draws that trait's affixes on a fixed seed; surgery through a skip equips at its end; an unpowered graft gives nothing, at the level of §2.3; the light graft shows him a foe the dark hid, gives him away to it and goes out with its power; a save round trip holds the body; a 16th base loads from a fixture with no Rust; and with those of the owner's answers (§4): a part taken off is gone and costs him its own until another is put on, each faction takes his machine its own way, a lit eye tints nothing, and a fifth relic loads from a fixture. `CLI check`, `CLI run --script scripts/graft.json` and `CLI render --screen body -o target/tungsten/review/body/screen.png` exit 0, the still linked. The roadmap's evidence row and rows 60 to 63 are written, this plan is deleted with its citations, and `ROADMAP.md`'s Now line is on Step 10.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 9 of [its roadmap](roadmap.md) (rows SX3, SX7–SX9, SX11, SX26, SX52, SX56), from [the concept](README.md) and `D-352`. Written 2026-12-25 at `9760487a`, and revised on 2026-12-26 at `2c692af7` to the owner's answers (§4). Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- Steps 1–8f landed: a town, a site and its foes, four fuels, the dark rule, the annals and the notebook, the screens' look with the body page's art already drawn and locked (8d), an item's own `data` and `condition` (8f, `D-358`). The Sexton still has no items, no slots and no build. This step is the game's premise, and Step 10's skills, Step 12a's figure and Step 13c's prints stand on it.
- The kit has the parts: slots at body sites, rolled items, uniques, adverts with hours, statuses with intensity, a skip. What it lacks is small: a roll from a chosen seed, an item taken by its number, when a mending status ends. The game works each around.
- One idea carries the rest. What a worn graft gives now is its item's `condition`: whole, half, or nothing. What is left where one was taken off is an item in the slot too, with a cost for its lines. So his speed, his health, the HUD and the page all read one number, and a skip stops wherever that number would change.
- **Machine-local start.** All of Steps 1–8 was built and tested at plan time in a scratch copy, since deleted. `target/sexton/body-trial/` holds `step-1.patch` to `step-8.patch`, each against the state before it (`patch -p1` from the root, clean at `2c692af7`), with stills beside them; the folder is git-ignored. Each state was run on its own: clippy, the whole suite, `tungsten check` and the scripts. Each mechanism §3 marks "Off:" was switched off there, and its test failed. It is a start, not a source: a step takes its patch, reads each hunk against §2 and reviews it. Without it, §2 is enough.

## 1. Audit

Read at `9760487a`, and A21 to A23 at `2c692af7`, which changed no code. `kit/` is `crates/tungsten-kit/src/`, `core/` `crates/tungsten-core/src/`, `04/` `examples/04_sexton/`. "Probe" is a run of the scratch copy on 2026-12-25.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | He has no inventory. A prefab's `items` fill the bag's cells and its slots spawn empty. Two slots of one kind take each other's items, and a sited slot gives its item's tags to the rules that match at that site alone | `04/assets/prefabs/sexton.json`; `kit/items/inventory.rs:1329-1346`; `D-355` |
| A2 | A line scoped by tags reaches only a read with a context, never `Stats::get`, by which his speed, his health and the pages read. `condition` scales every line and 0 removes them; each change builds the worn item anew, so it is written on a change and not each step | `kit/foundation/stats.rs:406-411`, `:4041-4073`; `kit/items/item.rs:746-775`; `kit/items/inventory.rs:842-896` |
| A3 | A roll weighs an affix by the first of its `weights` whose tag the roll carries. `roll_item` draws its seed from the run's `KitRng`; nothing public rolls from a given one. `ItemGenPlugin` is not in the kit's own set | `kit/build/itemgen.rs:187-192`, `:308-314`, `:590-596`; `kit/build/mod.rs:60-65`; `04/src/game.rs:60-61` |
| A4 | `take` takes by base, from the first cell that holds one. No call takes one item by its number | `kit/items/inventory.rs:582-606` |
| A5 | A `Body` keeps a closed wound's site until the next one lands, and nothing public says when a status that mends by the world hour will end | `kit/sim/body.rs:305-315`; `kit/sim/explain.rs:140-150` |
| A6 | Supply falls by a shot and the road alone and rises by salvage; nothing in town refills it. `supply_rate` stands with no line | `04/assets/data/stats/fuels.json`; `04/assets/data/abilities/gun.json:5`; `04/assets/data/parish/parish.json:37` |
| A7 | In a skip a status's `decay` and `duration` stand still, being the game second's, and a band's crossing lands the step after it | Probe: `heat_arm_right` 0.799 before an hour's skip and after |
| A8 | Every skip of the game's is one loop, which stops at each firing of the storyteller and each dawn | `04/src/features/spiral/mod.rs:403-425` |
| A9 | A place on an advert is dropped by a restore and by the advert's own `when` failing | `kit/ai/smart.rs:1735-1744`, `:2073-2083`, `:2530-2551` |
| A10 | A body laid in the chapel is the engine's at once, for three of tallow; anywhere else it lies there. Its `Source` is who died, and a dead townsperson stays in the world. Save IDs count from 0 in a run, and a site's bodies have the same ones every day | `04/src/features/dead/mod.rs:117-143`; `kit/foundation/source.rs:117-122`; `core/save/id.rs:115-146` |
| A11 | A save holds what changed, so a save of today's, without the new names, loads with the new prefab's bag and slots, all flesh. A wound on a foot keeps its site's name | Probe; `04/src/save.rs:42` |
| A12 | A viewer with no faction is neutral at any opinion and hostile starts under −25, so opinion alone changes nothing today | `kit/ai/relations.rs:58-64`, `:604-616` |
| A13 | A clip's speed is one clamped number, carried across clips. His walk is drawn for 168 px/s | `core/assets/animation.rs:284-290`; `kit/present/character.rs:1775-1782`; the roadmap's follow-ups |
| A14 | The site's probe counts every pickup as salvage, so a dropped graft fails two asserts of `sortie.json` | `04/src/features/site/mod.rs:203-204`; probe |
| A15 | Pins the steps move: `skeleton.rs`'s lists, and `hud.rs`'s four signs that open nothing. Pins they must not: `harm.rs`, where every site takes a wound within 40 claws; `people.rs`, where a person's effects are their traits and no more, so an opinion of him is no effect | `04/tests/game/skeleton.rs:115-187`; `04/tests/game/hud.rs:327-334`; `04/tests/game/harm.rs:78`; `04/tests/game/people.rs:84`, `:119-122` |
| A16 | `hud::systems::line`, with `Line`, `cause` and `band`, has no caller in the game; two test files read it. `source_word` has two, in the annals | `04/src/features/hud/systems.rs:12-160`; `04/tests/game/blight.rs:8`; `04/tests/game/stages.rs:9`; `04/src/features/annals/mod.rs:31`, `:161` |
| A17 | A node of `fill` height keeps its content's height as its least, so what stands over a list that scrolls needs `min_height: 0`. Words shrink only through a named style. A button's own words take no size from a file | `core/ui/layout/taffy.rs:148`, `:528-536`; `core/ui/screen_file.rs:1578-1592` |
| A18 | A file's row that holds a mount is built anew at each refresh and loses the focus. A screen file has no include, so the rail stands once a page | `core/ui/screen_build.rs:444-450`; `04/assets/ui/game/notebook.json` |
| A19 | Headless words are half an em a glyph, wider than the faces. A test opens every screen file with no run | `core/ui/measure.rs:76-79`; `04/tests/game/screens.rs:21-41` |
| A20 | The theme is an input of the locked `ui_paper` family, whose painter skips a tab's `disabled` look. A name not yet his reads 2.3 to 1 on its paper, where `ui.md` asks 3.7 | `04/tools/families/ui_paper.json:3`; `04/tools/ui_paper.py:195`; `04/assets/ui/themes/sexton.json:209`; `04/tools/ui.md:225` |
| A21 | A `uniques` entry is one base's: it holds no affixes, its lines come after the base's own, and it shows a name of its own. A rarity that is `unique` draws among those of the base already rolled, and with none goes on under its `fallback` | `kit/build/itemgen.rs:333-349`, `:386-413`; `kit/items/item.rs:565-603` |
| A22 | The kit's `factions` say who is hostile to whom: a member's stance turns so under −25 of their opinion. Nobody in the town is of one | `kit/ai/relations.rs:58-64`; `04/assets/prefabs/person.json:26` |
| A23 | Lit by a cyan eye the yard's ground reads 0.44 1.00 0.59 in linear light, and 1.00 0.98 0.58 by day: the tint is the eye's | Stills of the scratch copy, 2026-12-26 |

## 2. Design

Every number here is a first number and lives in data; Step 11 tunes them with the rest. A day is 24 world hours, five minutes of play.

**Where it lives.** `src/features/graft/`: `mod` (what a graft is and how it stands), `systems` (what moves it), `slab` (the slab's work), `components` (`Donor`, `Deed`, `Operation`, saved), `marks` (the HUD's words). `src/features/body/`: `page` (the state and its keys), `card` (what is said of a part, a graft or a body, in strings and no nodes), `cords` (the meshes). `src/features/rail/`: the names along the top of every page. `GraftPlugin` registers the script probe `body`, `{parts, bench, waiting, open}`, a part `{base, relic, state, left, donor, traits}`, `{base, state: "gone"}` where one was taken off, or null for flesh; and the action `graft`, `{base, slot, donor, post, traits, left, heat}`, which gives him one with no hours, a relic by its own ID.

### 2.1 What he wears (SX3, SX52)

His `inventory` is a bench of 12 cells and six slots, each a kind at a site, in the page's order: `head`, `torso`, `arm_right`, `arm_left`, `leg_right`, `leg_left`, of the kinds `graft_head`, `graft_torso`, `graft_arm`, `graft_leg`. A left and a right take each other's grafts. The body plan's feet go, each leg taking its foot's cover (0.15), so six sites stand for six slots. He gains the stats the lines are on: `damage_dealt` 1, `damage_taken` 1, `crit_chance` 0, `cooldown_rate` 1 and, from the new `stats/grafts.json`, `draw` 0, `glow` 0, `heat_gain` 1, with the relics' four: `glow_heat` 1, `kill_health` 0, `kill_use` 0, `road` 1.

**A base** is an item base of the tags `graft` and `graft.<part>`, granting `body.graft`, on the ground as `graft_drop`, with its part's print as its icon, and named as its ID reads (`An iron arm`, `Two lenses`, `The lit eye`). Its `implicit` lines give, take and draw supply, an hour:

| Part | Base | Gives | Takes | `draw` |
| --- | --- | --- | --- | --- |
| Head | `two_lenses` | `crit_chance` +0.12 | `rest_rate` −0.0035 | 0.02 |
| | `lit_eye` | `glow` +1: §2.7's light | `mood_target` −0.05 | 0.05 |
| | `choir_ear` | `faith_rate` +0.01 | `rest_rate` −0.003 | 0.02 |
| Torso | `bellows_lung` | `max_stamina` +4 | `food_rate` −0.006 | 0.04 |
| | `plated_ribs` | `max_health` +2 | `move_speed` −5 % | 0.03 |
| | `cooling_frame` | `heat_gain` −30 % | `food_rate` −0.004 | 0.04 |
| Arm | `iron_arm` | `damage_dealt` +50 % with `skill.saw` | `food_rate` −0.006 | 0.05 |
| | `breech_arm` | `damage_dealt` +50 % with `skill.gun` | `rest_rate` −0.003 | 0.05 |
| | `quick_hand` | `cooldown_rate` +25 % | `mood_target` −0.05 | 0.05 |
| | `grave_hand` | `corruption_rate` −0.003 | `damage_dealt` −10 % | 0.03 |
| | `hook_arm` | `damage_dealt` +25 % | `max_stamina` −2 | 0.03 |
| Leg | `iron_shin` | `move_speed` +8 % | `rest_rate` −0.002 | 0.04 |
| | `piston_leg` | `max_stamina` +3 | `food_rate` −0.004 | 0.05 |
| | `braced_leg` | `damage_taken` −10 % | `move_speed` −3 % | 0.02 |
| | `stilt` | `move_speed` +12 % | `damage_taken` +10 % | 0.05 |

**An affix** is one line of one tier, a whole number times a step: a `prefix` that gives, `<source>_gift`, or a `suffix` that takes, `<source>_price`, each weighing 1000 on its source's tag. `<part>_make`, a small gift for a body with too few traits, weighs 200 on `graft.<part>`.

| Source | Gift | Price |
| --- | --- | --- |
| `trait.hardy` | `max_health` +1 to 2 | `food_rate` −0.002 to −0.004 |
| `trait.glutton` | `max_stamina` +1 to 2 | `food_rate` −0.006 to −0.010 |
| `trait.sleepless` | `crit_chance` +0.04 to 0.08 | `rest_rate` −0.004 to −0.007 |
| `trait.devout` | `faith_rate` +0.005 to 0.010 | `cooldown_rate` −3 to −6 % |
| `trait.sour` | `damage_dealt` +5 to 10 % | `mood_target` −0.05 to −0.10 |
| `trait.diligent` | `cooldown_rate` +8 to 12 % | `rest_rate` −0.002 to −0.004 |
| `trait.idle` | `rest_rate` +0.002 to 0.004 | `cooldown_rate` −6 to −10 % |
| `past.mill` | `cooldown_rate` +8 to 14 % | `heat_gain` +10 to 20 % |
| `past.war` | `damage_dealt` +10 to 16 % | `draw` +0.01 to 0.02 |
| `past.road` | `move_speed` +4 to 7 % | `food_rate` −0.003 to −0.006 |
| `graft.arm`, `.leg`, `.torso`, `.head` | `damage_dealt` +4 to 8 %; `move_speed` +2 to 4 %; `max_stamina` +1 to 2; `crit_chance` +0.02 to 0.04 | |

**Rarities**, by weight and affixes (gifts at most, prices at most): `common` 6, two (1, 1); `fine` 3, three (2, 1); `rare` 1, four (2, 2); `salvaged` 0, two (1, 1), which only its own drop names. A rarer graft holds more of its donor.

**Relics** (Q4) are the better grafts that are found and not made: four `uniques`, each on a base the dead give plain, whose own give, price and draw it keeps, with lines no other graft has:

| Relic | On | What no other does | Beside it |
| --- | --- | --- | --- |
| The widow's eye | `lit_eye` | `glow_heat` −100 %: its light never heats | `glow` +0.2 to 0.4; `mood_target` −0.1 |
| The hangman's arm | `hook_arm` | `kill_health` +1: a foe he kills heals him | `damage_dealt` +10 to 25 %; `corruption_rate` +0.003 |
| The martyr's ribs | `plated_ribs` | `kill_use` +2 to 4 %: a foe he kills mends each graft that runs | `damage_taken` +10 % |
| The pilgrim's leg | `stilt` | `road` −40 to −60 %: the hours of the road | `food_rate` −0.004 |

They are of a fifth rarity, `relic`, weight 0, `unique`, with `salvaged` for its `fallback`, which a raider's drop names (§2.6). A roll picks its base first, so a raider's graft on one of the four bases is always that relic, 4 in 15, about one a week for who goes out each day; and those four bases are plain from the dead alone (A21).

An item's `data` says whose it was: `donor`, `post`, `traits`, `day` (when it was rendered), and its use, `left` and `since` (§2.4). None of it is a line. So a 16th base, a fifth relic on the stats there are, or a new trait's affixes, is files, a manifest row each and a word of the parish's, with no Rust.

### 2.2 Machine and flesh (SX9)

- **Machine takes no wound.** Each base grants `body.graft`, which a sited slot gives to the rules that match there alone, and `claw_wounds_flesh` and `shot_wounds_flesh` gain `"none": ["body.graft"]`. The blow still takes health.
- **What replaces flesh drops its wounds.** `slab::put_on` moves a graft from its cell to the slot, what was there back to the cell, and ends each wound sited there that his `Effects` still run, since a `Body` also names closed ones (A5).
- **What is left keeps its needs.** Food, rest and mood stay his own, and a graft's price is on them.
- **A part can be gone (Q1).** Flesh does not grow back, so where a graft was taken off and nothing put on, `slab::take_off` leaves an item in the slot, one of four bases of weight 0 that nothing rolls, whose one line is what that costs him until another is put on:

| Gone | What is there | Costs him |
| --- | --- | --- |
| The head's | An empty socket | `mood_target` −0.15 |
| The torso's | A hollow chest | `max_health` −2 |
| An arm | An empty sleeve | `max_stamina` −3 |
| A leg | A peg leg | `move_speed` −20 % |

  It draws, wears and heats nothing, takes no wound, and is no part of him that is machine. `gone.<slot>` is a tag of his while it is there, by which its part's skill is refused as `gone`, a sprint by either leg. It is never on the bench, where the script's `graft` lays none either: what is put on in its place, in a swap's hours, is the end of it.

### 2.3 Power (SX7)

- **The draw.** `supply_rate` takes one line, from `draw`: `{ "add": { "from": "draw", "curve": [[0, 0], [10, -10]] } }`. Six grafts draw 0.15 to 0.29 an hour, before a past's price, of a supply of 12 at most.
- **Going dark.** `graft::dark` is his supply at or under `graft::reserve`, plus 0.01. The reserve is the road's price (`trip.supply`, 2) in town and 0 at the site, where the road is paid. A dark graft gives nothing, its `draw` with it, so the supply stands still and nothing flickers. His grafts never eat the road that would feed them, and at the site they run on what is left. `graft::darkens` says when: it walks what is still ahead of each, a failing one's draw halved and a seized one's gone, so a supply that outlasts them has no such hour. A graft its heat has locked counts as drawing, as it will again within 24 world minutes, so the hour is at most that much early while a lock runs. The dark stops their wear, so `graft::seizes` gives a graft's last hour only where it comes before that one.

### 2.4 Wear (SX7)

- `left` is the share of its use at the world time `since`; with no `since` it stands still. A graft lasts the parish's `grafts.hours`, 192 of running, and `graft::left` reads the clock, so a skip needs no step to wear it. A dark or seized one, and one on the bench, does not wear.
- `graft::State`: **Sound**; **Failing**, at `failing` 0.25 or under, which gives `half` 0.5 of every line, its price and draw too; **Hot** (§2.5), **Dark** and **Seized**, at 0, which give nothing.
- `graft_keep` runs after the kit's `SIM_PASS` and writes only on a change of state: the item's `condition` to the share it gives, `left`, and `since` or none. It is `condition` and not lines scoped by a tag, since those never reach `Stats::get` (A2).
- **A skip stops at each change.** `spiral::pass` runs `keep` before its first span and at each stop, and stops also at `graft::next`: the first world time a worn graft fails or seizes, or all go dark at the rate the supply falls now, each a millisecond past the change. Use is wound at whole milliseconds, so a time only rounded up can fall a float's rounding short of the change, and the skip would then never look again. So hours slept leave what hours ticked do, while no part is hot (§2.5).

### 2.5 Heat (SX7)

- A status a slot, `heat_<slot>`, `{ "intensity": { "max": 1, "decay": 0.06 } }`, falls by the game second. At 1 it applies `hot_<slot>`, five seconds that grant `hot.<slot>`, which the part's skill holds in its `blocked_by`: the saw the right arm, the gun the left, the litany the torso, the wrack the head, the sprint both legs. A hot graft gives nothing. As it ends it takes its part's heat with it (`on_end`), so every lock is as far off as the first.
- `graft_heat` reads `AbilityUsed` and adds the parish's `grafts.heat`, times his `heat_gain`: saw 0.2, gun 0.25, litany 0.5, wrack 0.4, sprint 0.0037 a step. Flesh, and a graft that gives nothing, take none. The sixth stroke of the saw in a row locks an iron arm, six seconds of sprint a pair of shins.
- A skip has no heat, since `decay` stands still in it (A7): `graft::cool` ends his heat and his locks as one starts, and the lit eye gathers none. So a skip draws as cool parts do, where in play a lock spares 0.02 of supply at most, and the eye's a twentieth of its draw.

### 2.6 The dead, the slab and the work (SX8, SX26)

- **Whose it was.** `graft_claim` gives each body with none a `Donor`: name, post and traits, from the townsperson its `Source` names; a stranger has one trait and no name. With it comes the graft that body would give, rolled at once into a bag of one cell, so the page shows what each gives and not a promise. Its seed is drawn from the parish's (a stranger's from the site's) and the save ID of who died, by `graft::rolled`, which puts the run's own random stream back where it was.
- **The slab**, a prefab on the cot's sprite at tile `[10.75, 14]` of the chapel, holds an advert, `operate`, of 48 hours, open while its counter `job` is over 0. A body laid within 48 px of it **waits** there; elsewhere in the chapel it is the engine's at once, as today. He is **at** the slab within 96 px, so he is with any body that waits in his reach.
- **A deed** is `Wear { slot, graft }`, `TakeOff { slot }`, `Mend { slot }` or `Render { body }`. An `Operation`, saved on him, is a deed and the hours left of it.

| Deed | Hours | Supply | Ends in |
| --- | --- | --- | --- |
| Put a graft on flesh | `flesh` 48 | | §2.2's `put_on` |
| Put a graft on in place of another, or where one is gone | `swap` 24 | | the same, the old one on the bench |
| Take a graft off, with nothing in its place | `off` 12 | | it on the bench, and the part gone (§2.2) |
| Mend what he wears | `mend.hours` 4 | takes `mend.supply` 2 | `left` 1 |
| Render a body | `render.hours` 4 | | its graft on the bench, `render.dregs` 1 of tallow to the engine, the body gone |
| Scrap a graft on the bench | none | gives `scrap` 1 | the graft gone |
| Burn a body at the slab | none | | `render.tallow` 3 to the engine, the body gone |

- **`slab::may`** says whether a deed can begin, or the first thing against it, which the page says in the price's place: `Whole`, nothing to mend, though a mending once begun goes on, however whole his kills have made the graft since; `Away`; `Open`, another is not done; `Nothing`, no graft, or no body there; `Full`, no cell for what a rendering or a taking off gives; `Supply`, under the price and the road's together; `Starving`, for hunger has woken him once and would not again, and two days of it would kill him.
- **`slab_operate`**, in the frame's update once the page has closed, opens `job`, puts him on the advert, runs `spiral::pass` for the hours watching him, and lets him go. The advert's status `operating` keeps him: his own food falls at a sixth of its rate, with what his grafts take still on it, and rest fills. A pass that reaches the end ends in the deed; a toast says what came of it.
- **What wakes him** leaves the hours that are left, and no other deed begins while they are. A part a graft was going on or coming off lies open: `open.<slot>` is a tag of his, and its skill is refused as `cut open`. A mending or a rendering cuts nothing. Any graft but the one he is opened for (`slab::held`) can still be scrapped, since a full bench may be what stops him. A rendering whose body was taken away holds nothing up.
- **The prompts** say which: `Lay it by the slab`, `Render it for the engine`, `Lay it down`; over the slab and what waits at it, `Open the slab` and `1 body, 2 on the bench`.
- **Salvage.** A raider's `killed` cue also drops a graft at offset `[10, 8]`, in his reach by any wall, carrying the three pasts, of rarity `salvaged`, and from Step 5 `relic`, whose name on the ground is lit by the theme's `rarity.relic` (Step 6). Walked over, it is on the bench; with the bench full it stays on the ground. The site's probe counts it as `grafts`, beside its `salvage`.

### 2.7 The light (Q15), what the relics do, what people make of him, his walk

- **The light** is `lit_eye`, on the head, on power and heat as any other. `graft::shine`, at the end of `parish_light`'s `follow`, writes his light: his lenses' 0.12 within 60 px, in their own cyan, or, while his `glow` is over 0, the parish's `grafts.eye`: 0.64 times that `glow` within 240 px, in the day's own colour, which is the parish's `light.day` at its brightest. So it lights and does not tint (Q2): the yard's ground by it reads 1.00 0.97 0.59 (A23). By night that lights whatever stands within 94 px past the rule's 0.16, twice the dark's range, himself too: he sees a raider the dark hid, and it sees him. At his feet it is a lamp's 0.56 and no more, by the widow's eye 0.67 to 0.78, and the edges of the view stay near black. It heats his head by 0.07 a second, a little over what the head cools, so it goes dark for five seconds after every hundred; with a cooling frame, or in the widow's eye, it never does.
- **What a kill gives.** `graft_feed`, in the react phase, reads the kit's `Damaged`: each kill of his heals him by his `kill_health` and gives each graft that runs his `kill_use` of its use back, never past whole. `trip::depart` skips the road's hours times his `road`, which stops at a quarter, since two pilgrim's legs are over the whole of it. All are stats, so a relic that is dark, hot or seized does nothing, and a failing one half.
- **What people make of him (Q3).** The parish's `factions`, in order, each with the traits or the posts it takes; a person is of the first that takes them, so none of it is saved. `put_on` moves the opinion of everyone alive by what their faction makes of a part more of him machine, or takes that back for a part less:

| Faction | Who | A part | A greeting |
| --- | --- | --- | --- |
| Lychgate | the devout | −6 | to one part |
| Stokehold | stokers and menders, the engine's hands | +3 | always |
| Hearth | all others | −2 | to four |

  A swap moves nothing, and a part taken off undoes what it did, so there is nothing to win by fitting and taking off, but where an opinion stands at the kit's −100, falls no further by a graft, and rises by what comes off. A greeting, which lifts the spirit, asks for −9 or better. They are the parish's own and not the kit's `factions` (A22), by which a devout neighbour would turn hostile at the fifth part: what a faction does about him is Step 12's.
- **His walk** follows his speed: `sexton_stride` plays his clip at his `move_speed` over his prefab's, a sprint's over 1.5 times that, so a wounded or a quickened leg no longer slides.

### 2.8 The body's page (SX11, SX52)

One page, one file (`assets/ui/game/body.json`), three lists. The figure, the glass, the caption's town and supply, and the keys are the same for each:

| List | A slip each for | Its cord | The card's deeds | First line under him |
| --- | --- | --- | --- | --- |
| His parts | the six slots | each to its part | *Mend*, *Swap*, which is *Take off* with no graft on the bench to put there; for flesh and for a part gone *Replace*; one cut open has *Go on*, then its *Swap* or *Replace* | `3 of 6 parts machine` |
| The bench | the grafts that fit the part he came from, and with one worn there *Nothing*, last | the chosen one's, to that part | *Fit*, *Scrap*; on *Nothing*, *Take off* | `2 for your left arm` |
| The dead | the bodies that wait at the slab | the chosen one's, to the part its graft fits, flesh first | *Render*, *Burn* | `1 by the slab` |

- **Ways in:** the action `body` (B, a pad's View) and the HUD's heart, over gameplay; the rail; a press on the slab or on what waits there, which opens the dead when any does. His parts open where the slab's work was broken off, else on the first part that is wrong, else on his head. *Swap*, *Take off* and *Replace* open the bench for that part. Back goes from the glass to its slip, from the bench or the dead to his parts, and then closes, as the action does. The page opens anywhere, and the bench from it; away from the slab a deed stands dim, `only at the slab`.
- **A slip** is 346 × 74, 99 px apart: the part, its state at the right (its use left as `88 %`, `failing`, `too hot`, `no power`, `seized`; `gone`; for flesh `whole` or `cut`; `cut open` for a part broken off), what it wears without its article, and what that gives him (Q4), `+12 % telling`: the first line of its base, a relic's own first, with all else it does to that stat, at its state's share. A part gone says what it costs, `-3 stamina`; flesh, and a graft that is hot, dark or seized, say nothing. On the bench its left is whose the graft was, in the dead a name with the post for its state. Past words of 125 % what it gives goes on a line of its own and the column scrolls. The looks go `slip`, `slip_b`, `slip_c` in turn, so no two neighbours are one sheet; the chosen one is glass (`_open`).
- **The card:** print, title, whose it was and `rendered day 3`; two gauges, use left with when it seizes, or `for 7 days` where the dark comes before that, and heat with where it locks; *It gives* and *It takes*, a line each: what, why, how much; the supply it draws. While it is hot, dark or seized those read *It would give* and *It would take*, half of it all for one that fails. Flesh has no gauges: `as you were born`, or what its wound costs him. On the bench a stat both have stands once, the sum of its lines, its why what is there now does to it, `now +8 %`, or `was +8 %` of a worn one that is dark or too hot; *You lose* holds what only a worn one gives, *It ends* what only a part gone costs him. Each counts as its use stands: half for a failing one, nothing for a seized one; with his supply out the bench's cards read *It would give* as well. *Fit*'s price says what he is without until it holds, `2 days, no gun`; a part cut open says it of itself. A graft for flesh or for a part gone, and *Nothing*, end in *The town*: each faction, who they are and what their opinion would do, `Lychgate`, `the devout`, `+6`. *Nothing* is titled by what would be there, `An empty sleeve`, `in place of your right arm`, and begins with what he would be without, `right arm gone`, `until replaced`, `no saw`, as the card of a part gone does.
- **In the game's words (SX11).** A line's what is `stat.<id>`, one in a single skill with that skill's tag after it. Its why is the affix's own: `why.<source>` (`was hardy`, `the mill`), `why.make`, `why.base` for what every one of its base has, `why.relic` for a relic's own, `why.gone` where nothing is there; while it is failing, hot, dark or seized, that state instead. A slip's is `bonus.<id>`, a word or two. The parish's `grafts.tells`, by stat, says how its number reads: percents, or `points`, whose lines are then `add` and no `pct`; a rate `daily`; `turned` for one of what he has that reads as what he lacks; `worse` where more is. A stat with no row reads in percents, by its own ID. The numbers come from the kit's `built` item at its state's share; the item's own text would round an hourly rate to `+0`.
- **A deed's price** (`2 days`, `2 supply, 4 h`, `+1 supply`, `go on, 14 h`) gives way to what is against it: `only at the slab`, `another is not done`, `too little supply`, `no room on the bench`, `nothing on the bench`, `nothing to mend`, `eat first`. *Swap* and *Replace* say how many fit, `2 on the bench`, and the hours when one can be begun now; they open the bench whatever is not done, which is how a full one is cleared. The graft a part is cut open for is no scrap at any bench. X, a pad's west, is the second deed's key, or that of an only one that opens the bench; *Nothing*'s *Take off* has none. The deeds of each card stand where the last card's did, so for 0.35 s after the list has turned, or lost one, none is taken: neither a key pressed twice nor a double click on *Swap* scraps a graft or takes his own off. One that takes hours closes the page and `slab_operate` runs it; the toast is `It holds: An iron arm`, `Taken off: …`, `Mended: …`, `On the bench: …`, or `You wake; the slab still wants 14 hours`. After a scrap or a burning the rest keep their order, and he stands on what is nearest and never on *Nothing*.
- **The town, under him** (Q3): the faction that thinks the most of him and the one that thinks the least, each by the mean of its living, `+12 Stokehold, -24 Lychgate`, or one number while all think the same.
- **Room.** The print gives way from 160 to 104 px, then the lines scroll between the title and the deeds. Words of 50 to 200 % fit; the caption's supply line keeps to its 88 % from 100 % up, since the recess is no wider. A headless word is wider than the face (A19), so a fit in the tests is one in play.
- **The rail** (`rail::{free, asked, turn, wire}`): Body and Notebook turn to each other by a click, Q and E, or LB and RB, past the ends too. Skills, Map and Law stay faded, their ink `#2e2416`, 3.76 to 1. It stands in both files (A18), held equal by a test.
- **`tools/ui.md`** changes with its screens, seven lines: a part says what it gives, and the caption which of the town likes him most and least; Rendering is laid out as the body's page, the dead as slips; Surgery begins, goes on, takes off or scraps, with nothing in a graft's place one of its slips; a slip's second line, and a part gone in red ink; the italic's use; the faded ink; the lines under him keep their width. Rendering leaves the notebook's page since one file and one state then do the work of two, and the cord shows which part of him a body would be.

### 2.9 The HUD's marks (SX9)

`graft::marks` hangs his body's marks over his needs', one a kind at most, each on the worst of its kind with how many more there are:

| Mark | Sign | Grade | Words |
| --- | --- | --- | --- |
| A wound | `bleeding` | At once | `Right leg cut, closes at 08:01 on day 3, and 3 more`: the last to close |
| Wear | the part's | Failing | `Left arm seizes at 06:08 on day 9, and 1 more`: the first to; `Left arm failing` where the dark comes before that; `Left arm has seized`. A part gone is one of them, named with none worse, `Left arm gone`, at *Mind it* |
| Heat | `heat` | Failing | `Right arm too hot` |
| Power | `supply` | Mind it, within six hours; then Failing | `The grafts go dark at 12:14`; `The grafts are dark` |

- `harm::wounds` gives each wound's site and when it closes, from what is left of its status and the effect's own rate (A5).
- Wear goes by a graft's use alone, too hot or in the dark as it may be, and one that has seized asks for no power. The lit eye's heat goes in ahead of the sim's pass: the HUD reads no mark while he has a change the pass has not read, and he would have one at every frame.
- `source_word` names a worn graft by its base, so a cause in the notebook reads `a bellows lung`. `hud::systems::line`, `Line`, `cause` and `band` go, some 125 lines, with the words `rising`, `falling` and `steady`; the two tests that read them read `source_word` (A16).

### 2.10 What can go wrong

- **A save from before** loads as flesh with an empty bench (A11). A wound it had on a foot closes in its time and reads `Left foot cut`; it has no slip.
- **Out of supply in town.** His grafts stop at the road's price and no deed goes under it. The gun still may, as today; scrapping a graft is a way back (Q5).
- **A deed may outlast the engine.** Two days burn 24 of tallow, fed by the stokers as ever. The page says the hours and does not warn of the engine (follow-up).
- **A restore on the slab** drops his place and its status (A9). The `Operation` is saved, so what is left is still to do; its supply was paid once, when it began.
- **Test traps**, each met at plan time. The slab has no `Position`: read its `Transform`. A crossing lands the step after a skip (A7). `stamina_regen` leaves him `pending` one step in six, when a rate cannot be read: step until it can. He starves over a long skip, and the deed breaks off: set `food` first; `need.starving` starts at 0.08. A sprint in the town meets its edge: turn about. A body left by a kill may have save ID 0.

### 2.11 Where this plan differs from the roadmap

- An unpowered graft's lines drop at a level the game reads, and not at a band of `supply`: a band cannot know where he stands, and its crossing lands a step after a skip (A7).
- "Maintenance on `condition`": the use left is a clock reading in the item's `data`, and `condition` is what it gives now. A graft that lost a little every hour would be built anew every hour (A2) and say nothing the page can put a date on.
- The slab is a prefab of the town's, and a body is laid by it; the roadmap names no slab. The body page's files are named by the roadmap as `examples/04_sexton/**`; `tools/ui.md` and one key of `ui_him.json` are in them.
- A body rendered for a graft gives the engine 1 of tallow, burned whole 3, as today: the follow-up on tallow over the engine's clamp asked this step what a body gives.
- The site's generator lays nothing new: salvage with a past is a raider's drop.
- A part taken off, the relics and the factions are the owner's (§4), past the roadmap's Step 9. Its "people's opinion reads the share of the Sexton that is machine" is each faction's own number a part.

## 3. Steps

Every code step's done-when also holds `cargo fmt --all -- --check`, `just check`, `just repo-check` and `cargo test --locked -p example-04-sexton` → exit 0; `just check` runs by `just capped`. `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`; its `run` and `render` need the GPU and a display. `GAME <names>` is `cargo test --locked -p example-04-sexton --test game -- --exact <names>`, with as many `ok` as it names. `SCRIPTS` is `CLI run --script scripts/<name>.json` → exit 0 for `day`, `walk`, `notebook`, `sortie`, `menus` and `ten-days`, then `git diff --quiet HEAD -- examples/04_sexton/scripts` → exit 0. Before each step `just preflight docs/plans/sexton/body.md --step N`; a pin only the step forces joins it, with its reason. A mechanism marked "Off:" is switched off once, by hand, to see its test fail, and put back; the evidence row says which. Logs go under `target/sexton/body/`. A forced-change row's commit column is filled at the close.

### Step 1: Grafts are items

- **Files:** as listed for Step 1.
- **Change:** this plan's `status: in progress`. §2.1's data and §2.2: the bag and the slots, the feet folded into the legs, 15 bases, 24 affixes, four rarities, `stats/grafts.json`, `graft_drop`, the wound rules' `none`, `ItemGenPlugin`; the module with `SLOTS`, `rolled` and `slab::put_on`. Tests in the new `tests/game/graft.rs`:
  - `a_graft_draws_its_donors_traits_on_a_fixed_seed`: that trait's affixes before a make's; the same seed twice gives one graft and another seed another; the run's own next draw is what it would have been. Off: the stream put back.
  - `every_base_fits_its_part_and_has_its_price`: the 15, worn at each slot of their part and at no other, each with a `draw` over 0.
  - `a_sixteenth_base_loads_from_a_file_and_is_worn`: `tests/fixtures/graft.json` staged beside the game's data; rolled by its name, worn, its line on him. No Rust names what it adds.
  - `machine_takes_no_wound_and_drops_the_fleshs`: a wounded leg replaced has no wound; claws, and shots, then wound every other site and never that one. Off: each rule's `none`; the wounds ended.
  - Row 60, `worked around`: a roll from a chosen seed (A3), its line count.
- **Done-when:** `GAME` with the four, each after `graft::` → `4 passed`; `CLI check` → exit 0; `SCRIPTS`; `rg -q '^\| 60 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(sexton): grafts as items, six parts to wear them on`
- **Moves:** `skeleton.rs`'s lists; the body plan's sites, eight to six; row 60.

### Step 2: Power, wear and heat

- **Files:** as listed for Step 2.
- **Change:** §2.3 to §2.5: `supply_rate`'s line, the 12 heat statuses, the abilities' tags and `blocked_by`, the parish's `grafts` rule, `graft_keep` and `graft_heat`, `spiral::pass`, the probe and the action; a refusal that names the tag that blocked it (`Refusal::tag`, `too hot`); `source_word` naming a worn graft. Tests:
  - `without_supply_the_grafts_go_dark_at_the_roads_price_and_light_at_the_site`: his speed and stamina with two grafts, then on 2.4 of supply his own two numbers, `draw` 0 and the road's price whole; fed, or at the site, theirs again. Off: the reserve; `dark`.
  - `hours_slept_leave_his_grafts_as_hours_ticked_do`: eight hours each way, an arm failing in the second and all dark in the fourth, equal within 0.001 and their use within 0.0001, dark at the hour `darkens` said. Off: the stop at `next`; `keep` in the pass; what is ahead in `darkens`.
  - `a_graft_wears_to_half_and_then_to_nothing`: sound, failing at half its line, seized with none, and no wear while dark; of a thousand uses, each has changed by the time `reaches` gives; one that seizes before the supply is out has no dark hour, and one that starts to fail while locked has. Off: the millisecond; what is behind a graft counted as ahead.
  - `heat_locks_a_part_and_refuses_its_skill`: the sixth stroke locks an iron arm, the next press is refused as `too hot`, and five seconds on it cuts again; flesh never heats.
  - `a_skip_cools_him`: no heat and no lock left, and the supply drawn as by a sound graft. Off: `cool`; the pass's first `keep`.
- **Done-when:** `GAME` with the five → `5 passed`; `CLI check` → exit 0; `SCRIPTS`.
- **Commit:** `feat(sexton): grafts draw supply, wear out and run hot`
- **Moves:** `skeleton.rs`'s effects; the abilities' refusals.

### Step 3: The dead by name, the slab and salvage

- **Files:** as listed for Step 3.
- **Change:** §2.6's donor, slab, laying down, prompts and salvage: `Donor`, `graft_claim`, the `slab` prefab in the town, without its advert, `dead::{lays, feed}`, the raider's cue, the site probe's `grafts`. A press on the slab does nothing until Step 6. Tests:
  - `each_body_carries_who_it_was_and_the_graft_it_would_give`: a townsperson's name, post and traits on their body and in its graft; a stranger's one trait, another on another day; the run's own stream unmoved. Off: `claim`'s own seed.
  - `a_body_laid_by_the_slab_waits_and_elsewhere_feeds_the_engine`: the three prompts, and the body kept or gone and the engine's tallow as each said.
  - `a_raiders_graft_brings_its_past`: it drops one, `salvaged`, of a past's affixes, a relic of Step 5's passed over; walked over, it is on the bench; with the bench full it stays.
- **Done-when:** `GAME` with the three → `3 passed`; `CLI check` → exit 0; `SCRIPTS`; `CLI render --at 344,448 --view 240 --after start_run -o target/tungsten/review/body/slab.png` → exit 0, the slab looked at.
- **Commit:** `feat(sexton): the dead keep their names, and a slab in the chapel`
- **Moves:** `skeleton.rs`'s prefabs; the site probe by one field; the town by one object.

### Step 4: The slab's work

- **Files:** as listed for Step 4.
- **Change:** the rest of §2.6, and §2.2's part that is gone: `Deed`, `Operation`, `Price`, `Why`, `slab::{open, price, may, begin, scrap, take_off, operate}`, the status `operating` and the slab's advert that puts it on him, the four `gone_` bases, which the script's `graft` lays on no bench, the `open.<slot>` and `gone.<slot>` tags. Tests:
  - `surgery_through_a_skip_equips_at_its_end`: 48 hours to the minute on the advert and off it after; worn at the end and not before. Off: the hours.
  - `a_wake_keeps_the_hours_left_and_the_part_open`: a swap broken off by hunger; its part's skill refused as `cut open`, another deed as `Open`, through a save too; taken up again it takes those hours and no more, and ends, the old graft on the bench with the use it had. Off: `open.<slot>`; the hours kept.
  - `a_rendered_body_gives_the_graft_it_carried`: that very graft with its donor's name, one of tallow, the body gone; a full bench refuses it.
  - `a_rendering_broken_off_holds_the_slab_while_its_body_lies_there`: and not once the body is carried away. Off: the body gone reading as none.
  - `a_mending_makes_it_whole_and_never_takes_the_roads_price`: 3.9 of supply refuses it, 4.1 pays; broken off, it leaves nothing of him open, goes on though the graft is whole by then, and is not paid for twice. Off: the price; a mending that opens its part; what is begun goes on.
  - `a_part_taken_off_is_gone_until_another_is_put_on`: twelve hours, no flesh and with no cell free no graft comes off; the graft is then on the bench and wears no more, the part costs him its stamina, its skill is refused as `gone`, claws find nothing there and no mending; another goes on in a swap's day, and nothing of what was there is left; a script lays none on the bench. Off: the hours; `gone.<slot>`; the end of what was there; the script's refusal.
  - `each_part_that_is_gone_costs_him_its_own`: the four of §2.2, each by its stat and its number.
  - `a_save_round_trip_holds_the_body`: grafts worn, failing and seized, one on the bench, a part gone, a body by the slab, a deed broken off: in a new game the probe, his speed and his supply's rate read the same.
  - `a_save_from_before_his_grafts_loads_as_flesh`: a file without the two component names.
  - Row 61, `worked around`: an item taken by its number (A4), its line count.
- **Done-when:** `GAME` with the nine → `9 passed`; `CLI check` → exit 0; `SCRIPTS`; `rg -q '^\| 61 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(sexton): surgery in days, mending and rendering at the slab`
- **Moves:** `skeleton.rs`'s item bases and effects; row 61.

### Step 5: A light, relics, factions and a walk

- **Files:** as listed for Step 5.
- **Change:** §2.7, and §2.1's relics: `graft::shine` in the day's colour (`HourLight::hue`) and `graft_glow`; the four `uniques`, their rarity, their four stats and the raider's drop of it, `graft_feed`, the road's hours; the parish's `factions` with the load's check of their traits and posts, `people::{faction, factions}`, the opinion in `put_on` and the greeting's `when`; `sexton_stride`. Tests:
  - `the_lit_eye_shows_him_a_foe_and_him_to_it_until_its_power_goes`: at the site at 23:00, 90 px apart: by his lenses neither sees the other, by the eye both do, with the supply out neither. Off: `shine`.
  - `a_lit_eye_tints_nothing`: the plain eye's light and the widow's have the day's colour, part for part, and with the supply out his lenses their own. Off: the day's colour.
  - `each_faction_takes_his_machine_its_own_way`: everyone is of one, the devout first whatever their post; the opinion of each is their faction's number times his parts, after one fitted, one swapped, two, one taken off and it put on again. Off: the opinion; that a part taken off gives it back; the traits before the posts.
  - `a_faction_greets_him_by_what_it_makes_of_him`: one of the devout greets him at one part and not at two, one of the engine's hands at four. Off: the greeting's `when`.
  - `a_relic_is_found_on_raiders_alone_and_a_fifth_loads_from_a_file`: of 300 of a raider's rolls each on one of the four bases is its relic and no other is; of 300 of the dead's none, nor of those the town's own dead carry, one on a relic's base among them; within 20 raiders killed at the site one drops one; `tests/fixtures/relic.json` rolled, worn, its line on him. Off: the drop's rarity; the dead's.
  - `each_relic_does_what_no_other_graft_can_while_it_has_power`: the widow's eye has no heat where the plain one has; a foe killed by the saw and one by the gun heal him by the hangman's arm, never past whole; one killed mends by the martyr's ribs each graft that runs, one too hot and one that fails, which is sound again until a skip stops at its new hour, and none that has seized; with the supply out, none of it. Off: `glow_heat`; `kill_health`; `kill_use`; which of them it mends.
  - `the_pilgrims_leg_shortens_the_road_until_its_power_goes`: about an hour of its two less, and none less where the leg is dark. Off: `road`.
  - `his_walk_follows_his_speed`: playback 1 walking and sprinting, under 1 with a wounded leg, over 1 on shins.
- **Done-when:** `GAME` with the eight → `8 passed`; `CLI check` → exit 0; `SCRIPTS`; three stills of the site from one spot, by day, and at 23:00 by his lenses and by the eye, from a run script under `target/` (the start's `light.json` is one), named in the evidence row for Q2.
- **Commit:** `feat(sexton): a lit eye, four relics and three factions`
- **Moves:** `skeleton.rs`'s rarities, and its new kind `uniques`.

### Step 6: The body's page

- **Files:** as listed for Step 6.
- **Change:** §2.8, with `harm::wounds`, `slab::{press, feed}`'s page and `ui.md`'s seven lines. The locked families stay locked: `ui_him`'s manifest entry gains `nine_slice` in its family file and in the manifest alike, and no picture is built anew. Tests in the new `tests/game/body.rs`:
  - `every_state_of_a_part_says_what_it_is`: each state's slip with what it gives, gauges and card, line by line, `ui.md`'s rules held. Off: *It would give*; the dark before the seizing; what a slip gives.
  - `a_relic_says_its_own_and_a_part_that_is_gone_its_cost`: slip and card of three relics, an arm and a leg gone; the page opens on what is gone. Off: a relic's own first.
  - `every_card_fits_from_half_the_words_size_to_twice_it` and `the_bench_and_the_dead_fit_from_half_the_words_size_to_twice_it`: at 50, 100, 125, 150 and 200 %, no word over another and no control out of reach.
  - `a_cord_hangs_from_each_slip_and_the_picked_ones_lies_over_the_rest`.
  - `the_pad_reaches_every_slip_deed_and_line_that_scrolls`: by the focus's own walk, at 100 and 200 %.
  - `the_page_opens_and_closes_each_way_he_has` and `the_page_opens_over_the_title_with_no_run`.
  - `the_rail_turns_both_ways_by_its_names_its_keys_and_the_shoulders`, the two files' rails equal.
  - `a_deed_is_done_at_the_slab_and_says_why_not_elsewhere`: the refusals and prices of §2.8, and a part cut open, with what he is without before and after and its two deeds. Off: `cut open`; the second deed.
  - `the_bench_opens_anywhere_and_makes_room_for_what_is_not_done`: looked at away from the slab; a rendering held up by a full bench goes on, by keys alone; the graft one arm is cut open for is no scrap at the other's. Off: the bench opening whatever is not done; that refusal.
  - `the_bench_weighs_each_graft_as_its_use_stands`: a failing and a seized one, worn and on the bench, two lines on one stat, a worn one with no power, and a part gone. Off: the use; the sum; `was`; *It would give*; *It ends*.
  - `a_part_comes_off_by_the_last_slip_of_its_bench`: *Nothing* stands last, says what he would be without, what it costs and what each faction makes of it, and is alone on an empty bench; away from the slab a look; at the slab the key that opened it takes nothing off, however often it is pressed, nor does the second click of two, there or on the first graft's *Scrap*, nor the key once the last graft is scrapped; then twelve hours, the part gone, and another put on it, by which what it cost him ends. Off: *Nothing*; where he stands after a scrap; the town; the pause; the key of an only deed.
  - `a_neighbour_becomes_a_part_of_him_by_the_pages_keys`: from a press on the slab to the graft worn, by keys alone.
  - Rows 62, when a mending status ends (A5), and 63, the rail in two files for want of an include (A18): `worked around`, their line counts.
- **Done-when:** `GAME` with the fourteen, each after `body::` → `14 passed`; `CLI check` → exit 0; `SCRIPTS`; `PATH="$PWD/target/py/bin:$PATH" just sexton-check` → exit 0, `no drift`; `git diff --quiet HEAD -- examples/04_sexton/tools/locks.json` → exit 0; `CLI render --screen body -o target/tungsten/review/body/screen.png` → exit 0, linked; `rg -q '^\| 63 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(sexton): the body's page, its bench and its dead`
- **Moves:** `hud.rs`'s signs that open nothing, four to three; the notebook's hour row, 280 to 240 wide; the theme's `slip` looks, faded ink and `rarity.relic`; rows 62 and 63.

### Step 7: His body's marks

- **Files:** as listed for Step 7.
- **Change:** §2.9. `graft::his_bodys_marks_hang_over_his_needs`: each of the four kinds with its words, its grade and how many more, the worst of a kind first, over the marks of his needs; no hour for a part the dark will stop first; a part gone counted with the worn, and named with none worse. Off: a part gone. `blight.rs` and `stages.rs` read `source_word`.
- **Done-when:** `GAME graft::his_bodys_marks_hang_over_his_needs` → `1 passed`; `rg -q 'fn line' examples/04_sexton/src/features/hud/systems.rs; test $? -eq 1` → exit 0; `CLI check` → exit 0; `SCRIPTS`.
- **Commit:** `feat(sexton): what is wrong with his body, on the HUD`
- **Moves:** the two files' asserts on `line` to `source_word`; three words of the parish's.

### Step 8: The demo and the readme

- **Files:** as listed for Step 8.
- **Change:** `scripts/graft.json`, 108 steps over 3,500 frames, 24 asserts and 8 captures: a raider shot at the site and its salvage picked up, its body carried home, laid by the slab and rendered in four hours, his right leg replaced with the stranger's, a wake with 20 hours left, a meal, the rest, an iron shin that was sleepless on him the third day, and the same leg taken off by the fourth. The readme's bullet on the body, its keys (B, X, the slab) and the script's line.
- **Done-when:** `CLI run --script scripts/graft.json` → exit 0, its last line quoted; its eight stills looked at, one by one, and named; `just repo-check` → exit 0; `rg -q 'scripts/graft.json' examples/04_sexton/README.md` → exit 0.
- **Commit:** `feat(sexton): a neighbour becomes a part of him, the demo`
- **Moves:** nothing.

### Step 9: Close

- **Files:** this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `docs/known-issues.md` (follow-ups only)
- **Change:** the roadmap's evidence row for Step 9 and the commit column of rows 60 to 63; its follow-ups settled here taken out, each with the step that settled it (tallow over the clamp, the walk's pace, the rail, `hud::systems::line`), and this plan's own moved in; this plan deleted with its citations. With all eight landed, Step 9's `Plan:` line reads landed, Q15 has its answer and `ROADMAP.md`'s Now line goes to Step 10. With one of them skipped Step 9 stays open in both files: they say what landed and what of its done-when is not met, and Now names a plan for the rest. Whatever was a skipped step's to settle stays as it was.
- **Done-when:** `just check` → exit 0; `just repo-check` → exit 0; `just ctx` → exit 0; `rg -l 'sexton/body\.md' docs ROADMAP.md; test $? -eq 1` → exit 0; `CLI run --script scripts/graft.json` → exit 0, the demo; with Step 8 skipped, `scripts/sortie.json` in its place, and no demo claimed.
- **Commit:** `docs: close body, sexton step 9 landed`, or in part `docs: close body, sexton step 9 in part`
- **Ends with:** the commits, the evidence, what the owner should try (about ten minutes from a release build: B anywhere; a body to the slab, rendered, its graft put on and one taken off; the eye at the site by night; what each faction makes of two parts, on the page and in who still greets him; a raider's drop, one in four a relic), and Step 10's prompt, to write its plan, or in part the prompt to plan the rest.

## 4. The owner's answers

The owner answered all six on 2026-12-26, and this plan is revised to them. What each became is a first number or a file, theirs to turn at any time. Nothing is open, and the run asks nothing.

| # | Question | Answer | What it became |
| --- | --- | --- | --- |
| Q1 | Whether a graft comes off with nothing put in its place | It can, and brings a debuff of its own | Twelve hours on the slab, and a part gone: −0.15 of spirit, −2 of health, −3 of stamina or −20 % of speed, by the part, until another is put on (§2.2, §2.6) |
| Q2 | The light graft's look, slot and cost (the roadmap's Q15) | An eye must not change the light's colour | The day's own colour (§2.7). The rest is the default: the head; a pool of 240 px at 0.64, a lamp's brightness at his feet, by which he sees to 94 px; 0.05 of supply an hour, 0.05 of his mood, and five seconds dark after every hundred lit. His own lenses, which are no graft, keep their faint cyan within 60 px |
| Q3 | How much a town minds his machine | It varies by faction, and some prefer it | Three factions by trait and post, −6, +3 and −2 of opinion a part, and a greeting that follows (§2.7); the page says it before he pays and after (§2.8) |
| Q4 | Whether he chooses the part a body gives | The default, a body gives the part it was rolled with, shown beforehand; each part shows its bonus, and better grafts are found, unique and strong | What each part gives on its slip (§2.8), and four relics on raiders, about one graft in four (§2.1) |
| Q5 | What keeps the road's price of supply from him in town | Nothing for now: an ammunition and weapon system of the owner's comes later | As it was: nothing but the gun can take the last 2. A follow-up for Step 10's plan |
| Q6 | What a base's print is until Step 13c draws one each | The default | Its part's, six in all, for a relic and a part gone too |

## 5. Invariants

- **May move:** what each step's **Moves** names; the forced-change log by rows 60 to 63; a number of §2, when its own test needs it, with the reason in the evidence row.
- **Must not move:** the engine, the kit, the template, `Cargo.lock` and `api/*.txt`; the save's schema (9) and the site generator's version (1); `tools/locks.json` and every picture; `src/shell/`; the asserts of 04's tests as they stand, but those a **Moves** names; the asserts of the six scripts; 01's and 02's pins and every golden image; the game's two fixed content lines, and that a donor is an adult.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, delete those it added, mark the step skipped, and go on with the steps that don't depend on it. Each of 2 to 6 needs the one before it, and 7 and 8 need 6: with one of 1 to 5 skipped nothing is left but the close. Step 9 lands only with all eight, and else closes in part.
- A step needs a change in the engine, the kit or the template: stop it. The game's fallback and a row of the log come first; the change is a step of its own (the roadmap's §2.2).
- A test or script of the ten days fails in Steps 1 to 5: stop with its counts. A Sexton with no graft lives ten idle days as he did, and a change there is a system that acts without one.
- An assert of `harm.rs`, `people.rs`, `fuels.rs` or `fit.rs` fails: the step's data is wrong and not the test.
- Hours slept and hours ticked, with no part hot, differ by more than 0.001 in Step 2: stop it with the stat and both numbers. Everything after stands on that.
- `asset build --check` reports a drift, or a lock would have to move, in Step 6: stop it. The locks are the owner's.
- A card, a slip or a deed fails its fit at one of the five sizes in Step 6: stop it with the size and the node; §2.8 says what gives way first.
- A hunk of the start that contradicts §2, or a bug the review finds in it: §2 holds. Fix it in the step and say so in the evidence row.

## 7. Critique

**Round 1,** 2026-12-25. gpt-6.3-astra through Codex at xhigh, `--repo`, read at `9760487a` with this plan untracked, under a focus file naming the clock arithmetic, the reserve, the saved deed, the donors' seeds, the steps' order and the page's words. Nine findings, all right: five faults of the start and four of this text, all applied, each new mechanism switched off once to see its test fail, and every state run again. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 200.1 s, tokens in 1176951 (cached 1113266), out 6991 (reasoning 1479), commands 20, output 111.9 KB (largest 5.9 KB), usage 5h 0% → 7%, week 0% → 1%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. A rendering broken off under a full bench cannot go on from the page: the bench opens only when a graft may be put on | The start's `card.rs`, `second`; `slab.rs`, `may` | Right | The bench opens wherever he is and whatever is not done (§2.8); a test by keys alone |
| 1.2 | High. Hours slept and ticked draw apart where a part is hot: a lock spares 0.02 of supply, and the lit eye's add up | `spiral::pass`, `graft::cool`, `graft_glow` | Right, the text's fault: a skip waives heat on purpose | §2.4, §2.5 and the stop condition say so, and how much |
| 1.3 | Medium. The test of the two clocks never crosses a failing | Its three grafts are fresh, 144 hours from one | Right | Its arm starts two hours from one, and the use is compared within 0.0001 |
| 1.4 | Medium. A grafted man's food does not fall at a sixth, since `operating` adds a fixed 0.05 | `operating.json`; `04/assets/prefabs/sexton.json:45` | Right, the text's fault | §2.6: his own does, and a graft's price stays on it, as in his sleep |
| 1.5 | Medium. The bench weighs a failing or a seized graft as a sound one | `card.rs`, `against` | Right | Each as its use stands (§2.8); a test |
| 1.6 | Medium. The page and the HUD give an hour to a darkness that a graft's seizing first averts | `graft::darkens` | Right | It walks what is ahead of each graft (§2.3); two tests |
| 1.7 | Medium. A mending broken off leaves its part's skill, which §2.6 did not say | `Operation::slot` | Right, the text's fault | §2.6: only a graft going on cuts; in a test |
| 1.8 | Medium. No card says what he cannot do until it heals, which `ui.md` asks of Surgery | `04/tools/ui.md:49` | Right; and a part broken off read `whole` | `no gun` in the price of putting it on and on the part cut open (§2.8); in a test |
| 1.9 | Medium. The close asks for the demo after §6 lets it be skipped | §3's Step 9; §6 | Right | The demo and each follow-up go with their own step |

**Round 2,** 2026-12-25, since round 1 changed mechanisms: the same critic at xhigh, `--repo`, on this plan without this section and the log, under a focus file naming round 1's changes. Eight findings, all right, seven applied and one kept with its reason: five faults of the start, one of this text and a test too weak. Each new mechanism was switched off once to see its test fail, and the states run again. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 199.6 s, tokens in 704035 (cached 653221), out 6884 (reasoning 3111), commands 14, output 81.7 KB (largest 6 KB), usage 5h 11% → 17%, week 2% → 3%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High. With a step skipped the close still lands Step 9 and moves Now on, and the demo claims an opinion that is Step 5's | §3's Steps 8 and 9; §6; the roadmap's Step 9 | Right | It lands with Steps 1 to 6 and 8, else in part, and Now then plans the rest |
| 2.2 | Medium. A graft that starts to fail while its heat locks it leaves the forecast twice, and the dark has no hour | The start's `graft::darkens` | Right | Only what is still ahead of a graft is walked (§2.3); in a test |
| 2.3 | Medium. The forecast draws through a live lock | `graft::darkens`; A7 | Right, kept: the hour is 24 world minutes early at most, and right again five seconds on. The lock's end is there to read (`EffectInstance::left`), but not worth a term of the walk | §2.3 says so |
| 2.4 | Medium. Full numbers stand under *It gives* on a graft that is hot, dark or seized | `card.rs`, `rows` | Right | *It would give* (§2.8); in two tests |
| 2.5 | Medium. The bench weighs the first alone of two lines on one stat | `card.rs`, `against`; `leg_make` on an `iron_shin` | Right | A stat's lines are summed (§2.8); in a test |
| 2.6 | Medium. A part cut open hides its bench behind *Go on*, and the other arm's bench offers to scrap the graft it waits for | `card.rs`, `second` and `benched`; `slab::scrap` | Right | Two deeds on such a part, and one rule for both benches (§2.8); in two tests |
| 2.7 | Medium. A seizing is dated though the dark comes first and stops the wear | `card.rs`, `gauges`; `marks.rs`; `graft_keep` | Right | `graft::seizes` (§2.3), read by the card and the HUD; in two tests |
| 2.8 | Medium. No test holds a deed taken up again to the hours that were left | `a_wake_keeps_the_hours_left_and_the_part_open` | Right | It does now |

**The amendment's round,** 2026-12-26, the one the owner's answers asked for: the same critic at xhigh, `--repo --force`, on this plan as revised, without this section and the log, and on the start's patches, under a focus file naming a part gone, the factions, the relics, the page's new words, the new tests and the steps. Ten findings, all right, nine applied and one kept with its reason: five faults of the start, three tests too weak, one end of a rule and one of this text. Each new mechanism was switched off once to see its test fail, and Steps 4 to 8's states were run again; those of 1 to 3 did not change. None asks for another round. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 240.6 s, tokens in 864224 (cached 804430), out 7584 (reasoning 2796), commands 16, output 95 KB (largest 6.3 KB), usage 5h 23% → 29%, week 4% → 5%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 3.1 | High. X twice takes a graft off: the first opens an empty bench, the second does *Nothing*'s only deed | The start's `page.rs`, `last`, `ask`; `body.json`'s `deeds` | Right, and wider: the deeds stand one under another, so a double click on *Swap* fell on the first graft's *Scrap*, which takes no hours and cannot be undone | No deed for 0.35 s after the list has turned, and no key for *Nothing*'s (§2.8); in a test by key and by click |
| 3.2 | High. A mending broken off, whose graft his kills then make whole, can neither go on nor let another deed begin | The start's `slab.rs`, `may`, `open`; `graft_feed` | Right, for the two hours until it has worn a hundredth | What is begun goes on (§2.6); in a test |
| 3.3 | Medium. At −100 a graft put on costs him nothing and one taken off lifts the opinion | `kit/ai/relations.rs:762`, `:774`; `04/assets/data/acts/heresy.json` | Right, kept: ten heresies before the same witness, and six points a part of a hundred, where a greeting asks for −9. To undo it exactly each person would save what was really taken | §2.7 says where its rule ends |
| 3.4 | Medium. The script's `graft` lays a part that is gone on the bench, where it is scrapped for supply | The start's `systems.rs`, `give`; `kit/build/itemgen.rs:311` | Right, for a script alone | It refuses one without a slot (§2.2, Step 4); in a test |
| 3.5 | Medium. The card of a graft for a part gone does not weigh what that part costs him now | The start's `card.rs`, `benched` | Right | Both on one line, `now -3`, and *It ends* for the rest (§2.8); in two tests |
| 3.6 | Medium. The bench says `now +25 %` of a worn graft that is dark or too hot | The start's `card.rs`, `against` | Right; and a failing one in the dark read as whole | `was`, *It would give*, and half for one that fails, in the dark too (§2.8); in a test |
| 3.7 | Medium. The factions' tests take who is of which from the code they test | The start's `graft.rs`, `each_faction_takes_his_machine_its_own_way` | Right | Five people of its own, a devout stoker first |
| 3.8 | Medium. The ribs' test mends sound grafts alone | The start's `graft.rs`, `each_relic_does_what_no_other_graft_can_while_it_has_power` | Right | One too hot, one failing with its new hour through a skip, one seized |
| 3.9 | Medium. The test that the dead give no relic rolls its own and not `graft_claim`'s | The start's `graft.rs`; `systems.rs`, `claim` | Right | The grafts of the town's own dead as well |
| 3.10 | Medium. The close lands with Step 7 skipped, against the header | §3's Step 9; §6; the header's done-when | Right | It lands with all eight, else in part |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-26 | done | The start's `step-1.patch`, its data compared with §2.1's tables: equal. `cargo test --locked -p example-04-sexton` → exit 0, `141 passed; 0 failed`, among them `GAME`'s four, each `ok`: `graft::a_graft_draws_its_donors_traits_on_a_fixed_seed`, `graft::every_base_fits_its_part_and_has_its_price`, `graft::a_sixteenth_base_loads_from_a_file_and_is_worn`, `graft::machine_takes_no_wound_and_drops_the_fleshs`. `CLI check` → exit 0, `tungsten check: no errors`. `SCRIPTS` → exit 0 each (`day` 920 frames and 12 asserts, `walk` 660 and 4, `notebook` 760 and 2, `sortie` 1,150 and 32, `menus`, `ten-days` 4,678 and 32), the scripts unchanged → exit 0. `rg` for row 60 → exit 0. `cargo fmt` → exit 0, `just check` → exit 0 (234 s), `just repo-check` → exit 0, `0 error(s)`. Off, each exit 101 for its own reason: the stream put back (`the run's own stream stands`); the claw's `none` and the shot's (`leg.left by a claw`, `leg.left by a shot`); the wounds ended (`the flesh went, its wound with it`, 1 left for 0). Review at medium: no findings. Preflight: one pin on `Effects`' size, which nothing here moves | `target/sexton/body/step-1/`, `target/sexton/body/off-1.log`, `target/capped/20261226-040535-1269694-cargo-test-locked-p-example-04-sexton.log` |
| 2 | 2026-12-26 | done | The start's `step-2.patch`, with six bugs the review found in it fixed here. (1) An iron arm's +50 % with `skill.saw` and a breech arm's with `skill.gun` never reached a hit, whose context is a skill sheet's: `saw.json` and `gun.json` name their damage in a `skill` block. (2) Out of breath with the key down, he walked and his legs heated: `state.winded` blocks the sprint's ability too. (3) His grafts went dark for the 17 frames between the road paid and the site: `reserve` is 0 from the payment on. (4–6) The script's `graft` wrote no `traits`, warmed one that did not fit and panicked at a trait that is no tag or a heat under 0: it writes them, and answers with an error. Two stand: a lock crossed in the very frame a skip starts lands after it, five seconds of it, since the kit queues a band's `enter` to the next step; and a script's name past the kit's length panics with the kit's words. `cargo test --locked -p example-04-sexton` → exit 0, `147 passed; 0 failed`, among them `GAME`'s five, each `ok`, and `graft::an_arm_strikes_harder_by_its_own_skill_alone_while_it_has_power`, new: 2 a blow by his own arms, 3 by each arm's own skill, 2 in the dark. `CLI check` → exit 0, `no errors`. `SCRIPTS` → exit 0 each (frames and asserts as in Step 1, `ten-days` 4,678 and 32), the scripts unchanged → exit 0. `cargo fmt` → exit 0, `just check` → exit 0 (`7700 tests run: 7700 passed`, 202 s), `just repo-check` → exit 0. Off, 13, each exit 101 for its own reason: the reserve; `dark`; the road paid (`lit all the way`); the stop at `next` (8.0 hours, 3.82 said); `keep` in the pass (8.0, 3.82); what is ahead in `darkens` (3.82, 3.50 said); the millisecond (`0.25 after 19200 ms`); what is behind counted as ahead; `cool`; the pass's first `keep`; the winded leg; each arm's sheet | `target/sexton/body/step-2/`, `target/sexton/body/off-2.log` |
| 3 | 2026-12-26 | done | The start's `step-3.patch`, with the stranger's half of `each_body_carries_who_it_was_and_the_graft_it_would_give`, which it lacked: six days' strangers, on one save ID, give six different results, and the run's own stream stands. The review at medium found one bug, fixed here: at `[10, 20]` the graft of a raider that fell against a wall to its south lay 21 px from the nearest he can stand, and he reaches 16. It drops at `[10, 8]` (§2.6), 10 px from beside the body and 14 in a corner once the body is lifted; `graft::a_raiders_graft_is_in_his_reach_by_the_walls` is new. The salvage beside it, older than this plan, is a follow-up. `cargo test --locked -p example-04-sexton` → exit 0, `151 passed; 0 failed`, among them `GAME`'s three, each `ok`. `CLI check` → exit 0, `no errors`. `SCRIPTS` → exit 0 each (frames and asserts as in Step 1), the scripts unchanged → exit 0. The slab's still → exit 0, looked at: a cot in the chapel's grey-green, clear of the engine and the board. `cargo fmt` → exit 0, `just check` → exit 0 (`7704 tests run: 7704 passed`, 208 s), `just repo-check` → exit 0. Off, 4, each exit 101 for its own reason: `claim`'s own seed (30 draws of the run's stream for 0); the site's seed in a stranger's (one kind for six); the slab keeping a body (`Engine` for `Slab`); the drop at `[10, 20]` (still on the ground at the south wall). Preflight: no pins | `target/sexton/body/step-3/`, `target/sexton/body/off-3.log`, `examples/04_sexton/target/tungsten/review/body/slab.png` |
| 4 | 2026-12-26 | done | The start's `step-4.patch`, with the two bugs the review at medium found in it fixed here. (1) Hours refused partway through a deed left him all of them, though the clock had moved on: what is left is read from the clock, and a refusal says no `You wake`. No stop there is can bring it about, so no test holds it. (2) Hunger wakes him once, as he starts to starve; a deed gone on with then ran its hours unwarned and could kill him where he lay. A starving man begins none and goes on with none until he eats: `Why::Starving` (§2.6), `eat first` on the page (§2.8), asserted in `a_wake_keeps_the_hours_left_and_the_part_open`. `cargo test --locked -p example-04-sexton` → exit 0, `160 passed; 0 failed`, among them `GAME`'s nine, each `ok`. `CLI check` → exit 0, `no errors`. `SCRIPTS` → exit 0 each (frames and asserts as in Step 1), the scripts unchanged → exit 0. `rg` for row 61 → exit 0. `cargo fmt` → exit 0, `just check` → exit 0 (`7713 tests run: 7713 passed`, 213 s), `just repo-check` → exit 0. Off, 13, each exit 101 for its own reason: the hours of a putting on and of a taking off (each over in 0.004 h); `open.<slot>` and `gone.<slot>` (`The saw: no aim` for `cut open` and for `gone`); the hours kept (24 left for fewer); the body gone reading as none (`Open` for `Ok`); the mending's price (4.01 of supply still there), the road's kept back (`Ok` for `Supply`), a mending that opens its part, and what is begun going on (`Whole` for `Ok`); the end of what was there (2 on the bench for 1); the script's refusal; the starving. Preflight: 96 files outside the step's, 95 by name and one by rule, no pins | `target/sexton/body/step-4/`, `target/sexton/body/off-4.log` |
| 5 | 2026-12-26 | done | The start's `step-5.patch`, with the two bugs the review at medium found in it fixed here. (1) A lit eye heated by the frame's dt in each fixed step, so its heat hung on the frame rate: after five seconds 0.40 at 30 frames a second, 0.05 at 60, 0.0005 at 144. It takes the step's own; `graft::a_lit_eye_heats_alike_at_any_frame_rate` is new. (2) Two pilgrim's legs, −80 to −120 % between them, left a road of next to no hours or none: `road` stops at 0.25 (§2.7), asserted in `the_pilgrims_leg_shortens_the_road_until_its_power_goes`. One finding stands: a heresy seen, −10, ends its witness's greeting by itself, since §2.7's −9 asks after an opinion and not after what moved it; that nothing gives it back is in the follow-ups. The gaunts of `each_relic_does_what_no_other_graft_can_while_it_has_power` drop nothing: on this tree's draws one left salvage, which filled the supply the test had emptied. `cargo test --locked -p example-04-sexton` → exit 0, `169 passed; 0 failed`, among them `GAME`'s eight, each `ok`. `CLI check` → exit 0, `no errors`. `SCRIPTS` → exit 0 each (frames and asserts as in Step 1), the scripts unchanged → exit 0. `cargo fmt` → exit 0, `just check` → exit 0 (`7722 tests run: 7722 passed`, 212 s), `just repo-check` → exit 0. Q2's stills, by `target/sexton/body/step-5/light.json` → exit 0, 3 asserts, looked at: `day.png` at 08:40; `lenses.png` at 23:05, a dim pool at his feet and the rest near black; `eye.png` at 23:13, the yard in the day's own colour, dark at the view's edges. Off, 16, each exit 101 for its own reason: `shine` (no foe seen by the eye); the day's colour (`0.35 0.9 1.0`, his lenses'); the opinion (0 for −6); a part taken off giving it back (−12 for −6); the traits before the posts; the greeting's `when`; the drop's rarity; the dead's (a relic among them); `glow_heat` (0.05 for 0); `kill_health`; `kill_use`; which of them it mends (0.02 on a seized one); `road` (2.31 h of 2.34); its floor (0.56 h by two); his walk's pace (1 at a speed of 0.76); the step's dt. Preflight: 141 files outside the step's, all by name, no pins | `target/sexton/body/step-5/`, `target/sexton/body/off-5.log`, `examples/04_sexton/target/tungsten/review/body/{day,lenses,eye}.png` |
| 6 | 2026-12-26 | done | The start's `step-6.patch`, with the three bugs the review at medium found in it fixed here. (1) A wound in its last hour said an hour, whatever was left of it, since `harm::wounds` took what it mends from its value an hour on, by when it has ended: it divides what is left by the effect's own rate (§2.9), and `body::a_wound_says_when_it_closes_to_the_minute` is new. (2) `slab::scrap` left what lay first on the bench in the scrapped graft's cell, so he stood on another than the nearest: it goes back to its place (§2.8), and `body::a_scrapped_graft_leaves_the_rest_in_their_order` is new. (3) With the notebook's own key bound to Q or E the page turned and never closed: a page reads its own key before the rail's, asserted in the rail's test. The fourth finding was wrong: with both legs cut each card gives half of what his pace has lost, and each cut does take that, 0.6 of its own site at any depth, which `harm::a_wound_takes_what_its_site_gives` holds. `eat first` stands on the page's deeds, in the deeds' test. `cargo test --locked -p example-04-sexton` → exit 0, `185 passed; 0 failed`, among them `GAME`'s fourteen and the two new, each `ok`. `CLI check` → exit 0, `no errors`. `SCRIPTS` → exit 0 each (frames and asserts as in Step 1), the scripts unchanged → exit 0. `just sexton-check`, numpy on the path, → exit 0 (`no drift: 14 families, 316 files and 279 entries hold`, 82 tests), `locks.json` unchanged → exit 0. `CLI render --screen body` → exit 0, looked at: six slips with their cords to him, the glass on the first, the rail between Q and E, the caption's three lines. `rg` for row 63 → exit 0. `cargo fmt` → exit 0, `just check` → exit 0 (`7738 tests run: 7738 passed`, 260 s), `just repo-check` → exit 0. Off, 21, each exit 101 for its own reason: *It would give* on a part that gives nothing; the dark before the seizing (`seizes day 8` for `for 7 days`); what a slip gives; a relic's own first (`+123 % light`); `cut open` (`whole`); the second deed beside *Go on*; the bench opening whatever is not done; the graft he is open for no scrap (`+1 supply`); the use (`+8 %` for `+4 %`); the sum (two lines of one stat); `was` (`now`); *It would give* with the supply out; *It ends*; *Nothing*; where he stands after a scrap; the town; the pause; the key of an only deed; a wound's last hour (30 minutes late); what lay first put back (2, 3, 1 for 1, 2, 3); the notebook's own key first (it opened the body's page). Preflight: 60 files outside the step's, all by name, no pins | `target/sexton/body/step-6/`, `target/sexton/body/off-6.log`, `examples/04_sexton/target/tungsten/review/body/screen.png` |
| 7 | 2026-12-26 | done | The start's `step-7.patch`, with three bugs in it fixed here, two the review at medium found and one a still showed (§2.9). (1) A graft that fails lost its mark while it was too hot or in the dark, and a part gone was named in its place. (2) `The grafts are dark` hung over grafts that had all seized. (3) From Step 5 on no mark moved while he wore a lit eye, his needs' among them: `graft_glow` heated him after the sim's pass at each step. The review's third finding stands, its cure being outside the step's files: a mark's words keep their room while they are not shown, so the eight that can hang now end at 1,073 px on a page of 720 with words at 200 %, at 701 with words at 150 %, and fit under that; with the marks that wait while he sprints it is a follow-up. `cargo test --locked -p example-04-sexton` → exit 0, `186 passed; 0 failed`, among them `graft::his_bodys_marks_hang_over_his_needs`, `ok`, with several wounds, two parts too hot, what has seized and a lit eye in it now. `rg` for `fn line` finds none → exit 0. `CLI check` → exit 0, `no errors`. `SCRIPTS` → exit 0 each (frames and asserts as in Step 1), the scripts unchanged → exit 0. The still, by `target/sexton/body/step-7/marks.json` → exit 0, looked at: `Left arm seizes at 19:30, and 1 more`, `Torso too hot`, `Starving` and `Despair` under the hour. `cargo fmt` → exit 0, `just check` → exit 0 (`7739 tests run: 7739 passed`, 245 s), `just repo-check` → exit 0. Off, 8, each exit 101 for its own reason: a part gone (no `and 1 more`); an hour for a part the dark stops first; wear by its state (`Left arm too hot` first); power asked for by what has seized; the worst first (the arm for the leg); how many more; the last wound to close (07:01 tomorrow for 08:01 on day 3); the eye's heat ahead of the pass (no read within 30 frames). Preflight: 34 files outside the step's, 33 by name and one by rule, no pins | `target/sexton/body/step-7/`, `target/sexton/body/off-7.log`, `examples/04_sexton/target/tungsten/review/body/marks.png` |
| 8 | 2026-12-26 | done | The start's `step-8.patch`, the readme with two sentences more: the marks on the HUD, and a part that comes cool out of its lock. `CLI run --script scripts/graft.json` → exit 0, `tungsten run: 3500 frames, 8 captures, 24 asserts: passed`, its 108 steps as §3 tells them. Its eight stills, looked at one by one: `slab.png`, 12:30 on the first day, `Open the slab` with `1 body, 1 on the bench`; `dead.png`, the stranger's card, an iron shin that `was sleepless`, `Render 4 h` or `Burn +3 tallow`; `bench.png`, 16:33, that shin on the bench at 100 %, `Fit 2 days, no sprint`; `woken.png`, 21:17 on the second night, `Starving` and `You wake; the slab still wants 20 hours`; `goes_on.png`, 22:39, his right leg `cut open` and `Go on 20 h`; `worn.png`, 18:01 on the third day, the shin on him, `+3 Stokehold, -6 Lychgate`, his supply out on day 6; `nothing.png`, what a peg leg would change and `Take off 12 h`; `gone.png`, 06:05 on the fourth day, the leg `gone`, `-20 % speed`. `rg` for the script in the readme → exit 0. `cargo test --locked -p example-04-sexton` → exit 0, `187 passed; 0 failed`. `CLI check` → exit 0, `no errors`. `SCRIPTS` → exit 0 each (frames and asserts as in Step 1), the scripts unchanged → exit 0. `cargo fmt` → exit 0, `just check` → exit 0 (`7740 tests run: 7740 passed`, 248 s), `just repo-check` → exit 0. **A mend ahead of it, `727b6c06`,** outside this step's files and in Steps 2's and 5's: with the readme held to the game, a lit eye was dark for five seconds after its first hundred and after every thirty from then on (99.75 s lit, then 29.98 each time), where §2.7 and the owner's answer to Q2 have every hundred. A lock left its part at 0.7 of its heat, so the arm locked again at the second stroke too, where §2.5 has the sixth in a row. Each `hot_<slot>` now takes its part's heat with it as it ends (§2.5): 99.75, 99.77 and 99.77 s lit, five dark between. `graft::a_locks_end_takes_its_parts_heat` is new, and `graft::heat_locks_a_part_and_refuses_its_skill` strikes six more. Off, 3, each exit 101 for its own reason: the head's (0.71 of its heat a second on); the left leg's ending the right one's (0.64 left); the right arm's (locked by the fifth). The review at medium, of both diffs: no findings. Preflight: 31 files outside the step's, all by name, no pins | `target/sexton/body/step-8/`, `target/sexton/body/off-8.log`, `examples/04_sexton/target/tungsten/review/body/{slab,dead,bench,woken,goes_on,worn,nothing,gone}.png` |

## Follow-ups

- The kit's three gaps are each small and each a second game's too: a roll from a given seed (row 60), an item taken by its number (row 61), when a mending status ends (row 62). A step of their own before Step 23, which rolls modules.
- An include in a screen file, or the rail as a row of the pages (row 63): Step 10 adds a third copy.
- The engine can starve while he lies on the slab, and no page says so (§2.10). Step 12's plan decides.
- Opinion gates a greeting and nothing else, and a faction is no more than its opinion (Q3). Step 12, with the kit's `factions` (A22) and their stance; Step 15 gives them faces. Nothing gives an opinion back but a part the Stokehold likes, or one taken off for the others, so one heresy seen, −10, ends that one's greeting for good, whatever he wears.
- Ammunition and a better weapon system are the owner's, later (Q5). Step 10's plan asks for it before its twelve skills: today supply is the gun's ammunition, the road's price and the grafts' power at once.
- An opinion moves when a part does. Nobody comes to the town or takes a dead one's post today; who does, once Step 15 brings them, starts with nothing for or against his machine.
- Eleven of the 15 bases have no relic. Each is a file on the stats there are, and a line that does something new a stat and its reader.
- The figure and the prints show no part gone, no relic and no base from another (Q6). Steps 12a, 12d and 13c.
- A raider that falls against a wall to its south leaves its salvage, dropped at `[0, 16]` since Step 4 of the roadmap, 17 px from the nearest he can stand, where he reaches 16. Nearer the body, as the graft is now, with `dead.rs`'s own place for it. Step 10, whose foes it is.
- The marks' words keep their room while they are not shown, and a sprint, which spends his stamina at each step, has the marks wait until he stops. `hud/mod.rs`'s `come` would collapse the first, with the body's four in `fit.rs`'s test of the HUD; the kit's `sim::settle` ahead of the read would end the second. Step 10, which edits the HUD next.
