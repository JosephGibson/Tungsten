# The fight (`sexton` step 10) — in progress

- **status:** in progress
- **goal:** Give the Sexton his fight (the roadmap's Step 10). Sixteen skills, four a fuel, each done with a part of him: twelve paid in flesh, supply and faith, and four forbidden ones that raise his corruption. A slot holds one of its fuel's four, set on a page of his skills. Aim by the device he last used, a pad with his four slots, and a strike that plays where he aims. Blows that stop, shake, sound and show their number, and the health of the foe he struck last. Four kinds of demon, each after another of his fuels, and raiders who fight on his own sheets with their own supply, by level and rank, in packs and bands that hold to their places, take cover and break. Each kind warns him out of the dark before its first blow lands. And an include in a screen file, so that three pages have one rail.
- **non-goals:**
  - Art, music and finished sound. Every sprite, sign and sound here is a stand-in: Step 13b draws the foes and the effects, 13c his clips, 18 the signs.
  - Ammunition and better weapons, the owner's to make later (Q1). No skill here needs more than the one supply.
  - A kit change. What the kit lacks is settled in data, or worked around in the game and logged (rows 64 to 66).
  - Levels, supports or modules on skills (Step 25), hired help, the purge, foes in the town.
  - Bodies for the town's people (Steps 14c and 14d): his skills pass through them, as today.
- **files to touch:**
  - Step 1: `crates/tungsten-core/src/ui/{screen_file,screen_build}.rs`, `crates/tungsten-core/src/tests/ui/{screen_file,screen_build}.rs`, `crates/tungsten/src/asset_loader/{mod,check,reload}.rs`, `crates/tungsten/src/tests/{asset_loader,check}.rs`, `api/tungsten-core.txt`, `docs/assets.md`, `DESIGN.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/ui/game/{body,notebook,rail}.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/{body,notebook}/page.rs`, `examples/04_sexton/src/features/rail/mod.rs`, `docs/plans/sexton/roadmap.md` (row 63), this plan.
  - Step 2: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/data/abilities/{flare,grasp,hallow,litany,mallet,maw,nails,rising,saw,scatter,scythe,spade,toll,veil,vigil,wrack}.json`, `examples/04_sexton/assets/data/cue_rules/skills.json`, `examples/04_sexton/assets/data/damage_types/harm.json`, `examples/04_sexton/assets/data/effects/{hallowed,mawed,mired,raises,stilled,veiled,vigil}.json`, `examples/04_sexton/assets/data/interactions/{blow_stills,hallow_burns_demons,maw_holds_all,rise_lifts_the_dead,toll_stills}.json`, `examples/04_sexton/assets/data/minds/{gaunt,raider}.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/patterns/shamble.json`, `examples/04_sexton/assets/prefabs/{flare,flare_light,gaunt,hallow,maw,nail,pellet,raider,raising,sexton,slug,thrall}.json`, `examples/04_sexton/assets/sprites/{flare,hallow,maw,nail,pellet,thrall}.png`, `examples/04_sexton/assets/sprites/ui_sign_{flare,hallow,mallet,maw,nails,rising,scatter,scythe,spade,toll,veil,vigil}.png`, `examples/04_sexton/assets/sprites/ui_sign_{flare,hallow,mallet,maw,nails,rising,scatter,scythe,spade,toll,veil,vigil}_dim.png`, `examples/04_sexton/src/features/body/card.rs`, `examples/04_sexton/src/features/{dead,foes,town}/mod.rs`, `examples/04_sexton/src/features/graft/systems.rs`, `examples/04_sexton/src/features/hud/{mod,windows}.rs`, `examples/04_sexton/src/features/parish/{components,mod}.rs`, `examples/04_sexton/src/features/sexton/{mod,systems}.rs`, `examples/04_sexton/src/features/skills/{components,mod,systems}.rs`, `examples/04_sexton/tests/fixtures/skill.json`, `examples/04_sexton/tests/game/{body,fuels,graft,main,sixteen,skeleton,skills}.rs`, `examples/04_sexton/tools/README.md`, `examples/04_sexton/tools/outputs.json`, `examples/04_sexton/tools/placeholders.py`, `examples/04_sexton/tools/families/{outside,ui_skills}.json`, `docs/plans/sexton/roadmap.md` (row 64), this plan.
  - Step 3: `examples/04_sexton/input.json`, `examples/04_sexton/assets/prefabs/sexton.json`, `examples/04_sexton/src/features/sexton/{mod,systems}.rs`, `examples/04_sexton/src/features/skills/systems.rs`, `examples/04_sexton/tests/game/{aim,main}.rs`, `docs/plans/sexton/roadmap.md` (row 65), this plan.
  - Step 4: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/cue_rules/{hits,skills}.json`, `examples/04_sexton/assets/prefabs/{gaunt,raider,sexton}.json`, `examples/04_sexton/assets/sounds/{bell,click,fall,growl,hit,hurt,power,shot,swing}.wav`, `examples/04_sexton/assets/sprites/ui_skill_hot.png`, `examples/04_sexton/assets/ui/game/{foe,hud}.json`, `examples/04_sexton/assets/ui/themes/sexton.json`, `examples/04_sexton/src/features/{skills,town}/mod.rs`, `examples/04_sexton/src/features/hud/{mod,prompt,showing,struck,windows}.rs`, `examples/04_sexton/tests/game/{body,fit,hits,hud,main,screens,skeleton}.rs`, `examples/04_sexton/tools/README.md`, `examples/04_sexton/tools/outputs.json`, `examples/04_sexton/tools/{placeholders,sounds}.py`, `examples/04_sexton/tools/families/{sounds,ui_skills}.json`, `docs/plans/sexton/roadmap.md` (row 66), this plan.
  - Step 5: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/data/abilities/{claw,hush,pilfer,pounce,raider_shot}.json`, `examples/04_sexton/assets/data/behaviours/{harry,hush,maul,pilfer,pounce}.json`, `examples/04_sexton/assets/data/cue_rules/{skills,warnings}.json`, `examples/04_sexton/assets/data/damage_types/harm.json`, `examples/04_sexton/assets/data/effects/{coiled,gloamed,hushing,levelled,poised,roused,stilled}.json`, `examples/04_sexton/assets/data/interactions/{gloam_taints,hush_takes_faith,pilfer_takes_supply}.json`, `examples/04_sexton/assets/data/loot_tables/{demon_drops,gaunt_drops}.json`, `examples/04_sexton/assets/data/minds/{demon,gaunt,raider}.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/patterns/{flee,skirmish}.json`, `examples/04_sexton/assets/prefabs/{demon,gaunt,gleaner,gloam,hush,raider,raider_slug,sexton,starveling,thrall}.json`, `examples/04_sexton/assets/rooms/site.json`, `examples/04_sexton/assets/sprites/{gaunt,gleaner,gleaner_eyes,gloam,gloam_eyes,hush,hush_eyes,hush_ring,raider,raider_glint,starveling,starveling_eyes}.png`, `examples/04_sexton/scripts/{graft,menus,sortie}.json`, `examples/04_sexton/src/features/site/mod.rs`, `examples/04_sexton/tests/fixtures/foe.json`, `examples/04_sexton/tests/game/{dark,dead,demons,foes,graft,harm,hits,main,site,sixteen,skeleton,skills,trip}.rs`, `examples/04_sexton/README.md`, `examples/04_sexton/tools/README.md`, `examples/04_sexton/tools/outputs.json`, `examples/04_sexton/tools/placeholders.py`, `examples/04_sexton/tools/families/outside.json`, `docs/known-issues.md`, this plan.
  - Step 6: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/data/abilities/{bead,heft,raider_shot}.json`, `examples/04_sexton/assets/data/behaviours/{harry,rout,rush,take_cover}.json`, `examples/04_sexton/assets/data/cue_rules/{hits,skills,warnings}.json`, `examples/04_sexton/assets/data/curves/{demon_hit,gleaner_life,gloam_life,hush_life,raider_hit,raider_life,starveling_life}.json`, `examples/04_sexton/assets/data/effects/{hefted,levelled,reloading,routed}.json`, `examples/04_sexton/assets/data/minds/raider.json`, `examples/04_sexton/assets/data/monster_rarities/{common,dire,old}.json`, `examples/04_sexton/assets/data/patterns/flee.json`, `examples/04_sexton/assets/data/stats/foes.json`, `examples/04_sexton/assets/prefabs/{demon,gleaner,gloam,hush,person,raider,raider_slug,sexton,starveling,thrall}.json`, `examples/04_sexton/assets/rooms/site.json`, `examples/04_sexton/assets/sprites/{rank_dire,rank_old}.png`, `examples/04_sexton/scripts/{graft,sortie}.json`, `examples/04_sexton/src/{game,save}.rs`, `examples/04_sexton/src/features/hud/struck.rs`, `examples/04_sexton/src/features/site/mod.rs`, `examples/04_sexton/tests/game/{dark,dead,foes,fuels,main,packs,site,skeleton,trip}.rs`, `examples/04_sexton/tools/README.md`, `examples/04_sexton/tools/outputs.json`, `examples/04_sexton/tools/placeholders.py`, `examples/04_sexton/tools/families/outside.json`, this plan.
  - Step 7: `examples/04_sexton/input.json`, `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/ui/game/{hud,rail,skills,windows}.json`, `examples/04_sexton/assets/ui/themes/sexton.json`, `examples/04_sexton/src/features/hud/{mod,windows}.rs`, `examples/04_sexton/src/features/notebook/page.rs`, `examples/04_sexton/src/features/rail/{list,mod}.rs`, `examples/04_sexton/src/features/skills/{mod,page}.rs`, `examples/04_sexton/tests/game/{body,fit,hud,main,screens,skill_page}.rs`, this plan.
  - Step 8: `examples/04_sexton/scripts/fight.json`, `examples/04_sexton/README.md`, `examples/04_sexton/tools/ui.md`, this plan.
  - Step 9: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md` (the Now line), `docs/known-issues.md` (follow-ups only).
- **ordered steps:** (1) an include in a screen file, and one rail; (2) sixteen skills, one a slot; (3) aim, the pad and the strike; (4) what a blow shows; (5) four demons, and their warnings; (6) raiders, levels, ranks and packs; (7) the page of his skills; (8) the demo and the words; (9) close.
- **done-when:** every step's done-when passes, quoted in the evidence log. `cargo test --locked -p example-04-sexton` exits 0 with the roadmap's tests: one skill a fuel resolves as `explain_hit` prints it (`one_skill_a_fuel_reads_as_its_hit_explains`); an NPC's use of a skill costs what the Sexton's does (`a_raider_spends_his_own_supply_and_then_his_flesh`, `a_neighbours_litany_costs_what_his_does`); twelve attackers hold to their tokens (`twelve_attackers_hold_to_their_tokens`); each kind warns a Sexton who cannot see it before its first blow lands (`each_kind_warns_him_out_of_the_dark_before_its_first_blow`); a 13th skill and a fifth foe each load from a fixture file with no Rust (`what_he_sets_is_saved_and_an_old_save_learns_what_it_lacks`, `a_fifth_kind_loads_from_a_file`). `CLI check` and `CLI run --script scripts/fight.json` exit 0, a loop a skill family linked. Row 63 is `landed` and rows 64 to 66 are written, the roadmap's evidence row too; this plan is deleted with its citations, and `ROADMAP.md`'s Now line is on Step 11.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 10 of [its roadmap](roadmap.md) (rows SX1, SX2, SX12, SX14, SX53, SX56; the forced-change log's row 63), from [the concept](README.md) and `D-352`. Written 2026-12-26 at `2cfa77c5`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- Steps 1–9 landed: a town, a site outside it, four fuels, one rule of sight for all, the notebook, the screens' look, and a body built of his neighbours. The fight is still the grey box's: one skill a slot, two foes that both do nothing but wound, no sound, no number, aim by the mouse alone. The law's acts (Steps 11 and 12), the owner's half hour of play (12a) and the art of foes and clips (13b, 13c) stand on this step.
- The kit has nearly all of it as data: skill sheets, cue rules, stimuli, tokens, rings, squads, cover, rarities (SX1, SX2, SX12, SX14, SX53). What it lacks is small: three ways round it stand in the game's Rust. The engine lacks one thing the third page needs, an include.
- One idea carries the rest: **a slot, a fuel and a part of him are one thing.** What a skill costs, what heats and what locks it, its window and its place on the page all follow from one tag, `skill.<slot>`. So a skill is a file, and so is a foe.
- **Machine-local start.** All of Steps 1–8 but Step 1's decision, docs and API listing and Step 8's words was built and tested at plan time in a scratch copy, since deleted. `target/sexton/fight/`, git-ignored, holds `s1/` to `s8/`: every file that the steps up to that one add or change, whole, at its path in the repository. `python3 -B target/sexton/fight/take.py N` lays Step N's onto the tree, merging where an earlier step landed otherwise, and prints what it touched. `step-N.patch` is the same for reading alone, since it holds pictures and sounds; `stills/` holds what the demo draws. Each state was run on its own: fmt, clippy, the whole suite, `tungsten check`, the scripts, and the art check where `tools/` moves; `just check` on the first and the last, where one test failed for the copy's sake alone (`the_embedded_template_is_the_tracked_one` asks Git for the template's files). Each mechanism §3 marks "Off:" was switched off there and its test failed; `off/off.json` lists the game's for `perf-runs/sexton-checks/off.py`. It is a start, not a source: a step takes its files, reads each against §2 and reviews it. Without it, §2 is enough.

## 1. Audit

Read at `2cfa77c5`. `kit/` is `crates/tungsten-kit/src/`, `core/` `crates/tungsten-core/src/`, `04/` `examples/04_sexton/`. "Probe" is a run of the scratch copy on 2026-12-26.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | He has four abilities, one a slot, and a press names its ability's trigger. `Abilities` adds one and takes none out, a game may set an intent slot, and `use_ability` charges any entity alike | `04/assets/prefabs/sexton.json:9-19`; `04/assets/data/parish/parish.json:35-41`; `kit/intent/ability.rs:2282`, `:2308`, `:2879`; `kit/intent/action_input.rs:326` |
| A2 | A use is paid, cooled and told at its press. A wind-up delays the payload alone, which then takes its aim anew; nothing tells that it landed | `kit/intent/ability.rs:4256-4337` |
| A3 | A skill's volley is a family: its rounds strike a target once between them, each run of a burst a family of its own | `kit/intent/volley.rs:70-84` |
| A4 | An effect's modifiers are skipped on a holder with no `Stats`. No foe has any | `kit/damage/effects.rs:5012`; `04/assets/prefabs/gaunt.json` |
| A5 | `aim` has one source, in data, which a game may set again; the router knows the device last used. An `eight` clip reads his `Facing`, which follows his walk and never his aim | `kit/intent/aim.rs:204-221`; `core/ui/route.rs:341-346`; `kit/present/character.rs:84-90` |
| A6 | `hit_stop` takes `target: other`, so a stop on whoever struck is data. SX14's limit is none | `kit/react/cues.rs:367`; the roadmap's SX14 |
| A7 | A kit label has no outline, and a health bar is one bar, hid by a death or a full health alone. Core's `WorldLabel` has an offset, a colour and an outline | `kit/present/labels.rs:72-88`; `kit/present/health_bar.rs:48-55`; `core/text.rs:696-733` |
| A8 | `spotted` tells of a target the last look did not see, and `heard` of a noise; one a squad told of tells nothing. A noise is heard from centre to centre | `kit/ai/perception.rs:200-204`; `kit/react/cues.rs:5015` |
| A9 | An `attack` step takes a token, closes, aims and uses its ability within `reach` in one step, and gives the token back after `hold` seconds without a use. A target has one pool of tokens and at most 16 adverts | `kit/ai/tokens.rs:44-66`; `kit/ai/smart.rs:60` |
| A10 | A mind's cover wants a threat it remembers; its advert takes no `when`, and nothing peeks. A mind weighs a stat of its holder's | `kit/ai/cover.rs:108-118`; `kit/ai/mind.rs:96-100` |
| A11 | Squads of one `id` are one board across the World, its settings its first member's; no save keeps it | `kit/ai/squad.rs:90-101` |
| A12 | A monster's rarity with no `seed` draws two from the run's `KitRng`, and every roll after it moves | `kit/build/monsters.rs:225-230` |
| A13 | The site's generator is version 1: a gaunt or a raider on any free cell. The save's schema is 9 | `04/src/features/site/mod.rs:237-239`; `04/src/save.rs:42` |
| A14 | A screen file has 23 kinds of node and none that takes another file's; the rail stands in two files, 297 lines of each | `core/ui/screen_file.rs:220`; `04/assets/ui/game/{body,notebook}.json` |
| A15 | The gun is heard at 345 px and the wrack at 150; the saw and the litany make no noise. A foe that something silent strikes from past 48 px in the dark turns on nobody | `04/assets/data/cue_rules/skills.json`; the roadmap's follow-ups |
| A16 | His stamina comes back 2 a second, and not at all while he starves or is spent | `04/assets/data/effects/stamina_regen.json` |
| A17 | Settings offers Damage numbers, which nothing reads. A mark's words keep their room while they are not shown, so eight marks run off the page at words of 200 %; and one that comes while he sprints waits until he stops | The roadmap's follow-ups; `04/src/features/hud/mod.rs` |
| A18 | The town's people have health and no body, so nothing of his can strike them | `04/assets/prefabs/person.json`; the forced-change log's row 9 |
| A19 | `gaunt` is also a creature's name in the setting the concept's *Original IP* line keeps out | `docs/plans/sexton/README.md:49` |
| A20 | `tungsten render` presses no key and spawns nothing; a script does both, and captures each nth frame of a span | `api/tungsten-cli.txt:86-107`; `04/scripts/menus.json` |
| A21 | His iron arm is his left; the saw heats and needs the right, and the gun the left | `04/tools/direction.md:17`; `04/assets/data/parish/parish.json` (`grafts.heat`) |
| A22 | Pins the steps move: `skeleton.rs`'s lists in 2, 4, 5 and 6, and what names a gaunt or a slug's shape (§3's **Moves**). Pins they must not: `ten_days.rs`, `people.rs`, `night.rs`, and the scripts `day`, `walk`, `notebook` and `ten-days` | `04/tests/game/skeleton.rs:115-187`; probe |
| A23 | `explain_hit` prints a sheet's numbers and what landed, and leaves out what the user's `damage_dealt` made of them between: a cut of 1.5 by half again reads `1.50`, then `→ 2.25` | `kit/damage/pipeline.rs:1846-1888`; `kit/intent/sheet.rs:1444`; probe |

## 2. Design

Every number here is a first number and lives in data; Step 11 tunes them with the rest, and the owner plays them at 12a.

**Where it lives.** `src/features/skills/`: `mod` (a family, what stands in a slot, what a use burns, what locks it), `systems` (the press handed on, what a use did), `components` (`Chosen`, saved as `skills`), `page` (his Skills page). `src/features/sexton/systems.rs`: his aim and his strike. `src/features/hud/`: `struck` (numbers and the foe's bar), `windows` (a slot's window, on the HUD and on the page). `src/features/rail/`: `mod` (the names along the top), `list` (what the pages of the notebook's layout share). `src/features/site/mod.rs`: levels, ranks and packs. The rest is data: a new kind of foe is a prefab and an object in the site's room, a new skill an ability.

### 2.1 An include in a screen file (row 63)

`{ "kind": "include", "screen": "rail", "layout": { … } }` takes in, under a group of its own with the common fields, what the named file's bare `root` holds. The format stays at version 1, since every file of it still reads.

- The included file is an ordinary `ui_screens` entry with its own `root`; its `layer` is not read. An include has no `children`.
- `UiScreenRegistry::link` fills every include after the files have loaded and again after a reload, and gives back what does not link, each with its path: a name that is no screen, with the nearest one that is; a file included in itself, with the trail; a root that is no bare `root`; one over 16 files deep, or over 4,096 nodes taken in, since a few small files that each take in the next twice would fill the memory; a key that stands twice once all is taken in. `includers(id)` names the files that take in `id`, at any depth.
- A game's load fails on the first issue, as on any other of a screen file. `tungsten check` reports each at the including file's path, once. A reload of one file rebuilds the open screens that include it. Files saved together come in together or, when one of them does not load or link, not at all, as data files do, and what stood stays: a key moved between two is never in both, nor in neither. A manifest reload drops a new file that does not link.
- `to_canonical` writes the file as it was written, never what it took in.

`rail.json` then holds the strip, its keys and the hour, which `body.json` and `notebook.json` include. Each page tells `rail::over` which it is; a tab's look and its sign are bound by name (`rail_<page>`, `rail_<page>_sign`), and a tab with no page yet is disabled (`rail_shut`).

### 2.2 A slot holds one of its fuel's four (SX2)

| Slot | Key, pad | Fuel | Part | Heat a use, at 1 of fuel |
| --- | --- | --- | --- | --- |
| `gun` | Q, RB | supply | left arm | 0.25 |
| `saw` | right button, RT | stamina | right arm | 0.067 |
| `rite` | R, LB | faith | torso | 2 |
| `pit` | F, LT | corruption | head | 3.34 |

- **He has all sixteen**, always: each keeps its cooldown, its level and its lines whichever stands. `skills::learn` gives him those the data has and he has not, as a run starts, new or from a save.
- **A family is a tag.** Every ability tagged `skill.<slot>` stands in that slot or can. The parish's `skills` list is the four slots, each with its `fuel`, its `first` skill and, for the forbidden one, the `cap` that stops it.
- **The press.** His intent slots are named as their actions (`skill_saw`), and each ability's trigger is its own ID. `skills_given`, between `action_input` and the kit's `ability_tick`, hands a slot's press to the skill that stands in it and none to the rest of its family. (Row 64.)
- **The choice** is `Chosen`, a saved component, slot by skill. A skill the data no longer has falls back to the slot's first. `skills::choose` refuses with a foe in his sight; a script's `skill` action, `{ "set": "scythe" }`, does not.
- **Heat** goes by what a use burns, once a use: 0.067 a point of stamina is a saw stroke's 0.2 and a mallet's 0.4. The kit tells each round of a burst as a use, so a round of the nails heats him by its share (`skills::rounds`). Each ability's `blocked_by` names its part's three locks (`hot.`, `open.`, `gone.`), as Step 9's did.
- **What the annals write** of a use is its own word (`skill.scythe`), and for all four forbidden ones the one word there is, `taint`.

### 2.3 The sixteen (SX2)

Each is a sheet where it does damage, so the lines of a graft reach it. What it hits is `team.foe`, `team.player` or `team.thrall`, whoever uses it, since a hit's filter knows what it meets and not who strikes: a raider's saw falls on his risen as on him, and so does his own (Q7). Of its user only the maw takes hold. Each is on the clip he has, his strike.

| Slot | Skill | Burns | Between uses | Does |
| --- | --- | --- | --- | --- |
| saw | `saw` | 3 | 0.35 s | A cone of 34 px, 50° each side: cut 2 |
| | `scythe` | 5 | 1 s | All round him to 40 px: cut 1.5, throws back 160 |
| | `spade` | 4 | 0.7 s | He lunges at 220 px/s; a cone of 54 px, 14° each side: cut 3 |
| | `mallet` | 6 | 1 s | 0.42 s to rise; 38 px, 40° each side: blow 5, throws back 260 and stills |
| gun | `gun` | 1 | 0.5 s | One slug to 320 px: shot 2 |
| | `nails` | 2 | 0.9 s | Four nails 0.07 s apart, 5° of spread, to 240 px: shot 1.25 each |
| | `scatter` | 2 | 1.1 s | Seven pellets over 42°, to 120 px: shot 3 to each foe one strikes, once (A3) |
| | `flare` | 1 | 2 s | A slow shot to 220 px: shot 1, and where it ends a light of 150 px for 12 s |
| rite | `litany` | 0.25 | 2 s | Mends 2 |
| | `hallow` | 0.3 | 6 s | Ground of 48 px under him for 6 s, on which a demon takes 0.5 each half second |
| | `toll` | 0.35 | 6 s | A ring that sweeps to 96 px at 480 px/s: 0.5, throws back 220 and stills |
| | `vigil` | 0.25 | 8 s | For 4 s he takes 60 % less |
| pit | `wrack` | +0.12 | 1.2 s | A cone of 140 px, 35° each side: pit 4 |
| | `maw` | +0.15 | 5 s | A pit of 40 px, 90 px ahead, for 4 s: 0.5 each half second and half speed to all in it, him too |
| | `rising` | +0.2 | 5 s | The strangers' dead within 36 px of a point he aims at, to 160 px off, rise for 20 s |
| | `veil` | +0.15 | 8 s | For 5 s nobody sees or hears him |

- **Stilled** (`stilled`, 1.5 s): no speed, its mind held, and its `damage_dealt` times 0, since a hold cancels no wind-up (A2). A blow and a toll put it on.
- **The ground's three** are stimuli of a prefab that ends with its time: `stimulus.hallow` on `kind.demon`, `stimulus.maw` on foes, his risen and him, `stimulus.rise` on `remains`.
- **The risen** is a prefab, `thrall`: health 4, speed 70, a claw of 1 each 0.9 s at the nearest foe; from Step 5 his foes see it and fight it. It has no `stats`, so what strikes it hurts it and neither slows nor stills it. One he cuts down himself feeds no graft of his: `graft_feed` counts foes alone. A body laid by name never rises: `graft_claim` tags a neighbour's `remains.known`, which `rise` passes over, so no neighbour is spent for him.
- **The veil** grants `state.veiled`, which every foe's sight and hearing passes over.
- **At the cap** all four forbidden ones are refused as today's wrack is (`state.given`). Each use is the act `heresy`.
- **Noise a use,** so that whoever it strikes turns on him (A15): the flesh ones and `hallow` 90 px, `toll` and the forbidden but `veil` 170, the guns 345, as today. `litany`, `vigil` and `veil` strike nobody and are silent.

### 2.4 Aim, the pad and the strike (SX1, SX53)

- **Aim** is `sexton_aim`'s, between `action_input` and the kit's `aim`. By mouse and keys he aims at the ground under the cursor. By pad he aims 96 px along the right stick while it is pushed; with the stick at rest, the way he goes; standing, the last way; before any, the way he faces. The router's last device decides, and a move of the mouse takes it back.
- **The strike** (`sexton_strike_<way>`) plays by his aim, the nearest of its eight ways, and leaves him facing it, at each use of any of the sixteen. The arc is up to 22.5° off his aim, which is accepted: the damage goes by the aim. (Row 65, with the aim.)
- **The keys** of `input.json` stay first in each action's list, since a script's press takes the first; a pad's button follows each. The Controls page names them by what they burn: `Flesh skill`, `Supply skill`, `Faith skill`, `Forbidden skill`. The keys that turn a page and sort a list stay off that page, which knows no contexts and would offer Q and E as a clash.

### 2.5 What a blow shows (SX14)

- **Stops.** A cut or a blow on a foe stops both for 0.05 s, a shot the foe alone for 0.034 s. Nothing of a foe's stops him.
- **Shake** of 0.35 when he is struck and 0.4 for his mallet, 12 by 8 px at 18 Hz at the most, by the settings' option as before. A foe struck flashes and is thrown by its blow; one that dies does no more harm (`disarm`).
- **Sounds,** nine stand-ins: `swing`, `shot`, `bell`, `power` by the skill's fuel; `hit`, `hurt`, `fall`; `growl` and `click`, the warnings of §2.7. They are heard from where he stands.
- **Numbers,** while the settings have them (the option that did nothing, A17): the amount to a tenth, rising 10 px over 0.7 s, bright over a foe and red over him, in `grenze_semibold` 15 with an outline, over whoever is struck, seen or not: a shot into the dark says that it landed. Hunger and blight show none.
- **The bar** of the foe he struck last, while he sees it: 9 × 4 px a point of health up to ten, past which each bar stands for more. (Row 66, with the numbers.)
- **A slot's window** has its dim sign while it cools, filled from the foot, and an amber frame while its part is hot, open or gone.
- **The marks** (A17): one at a time says its words, in turn, the one under the pointer first, in one panel that stands beside its tile and is held 12 px inside the window. The HUD settles his sim before it reads him, so a mark that comes while he sprints comes then.

### 2.6 Four demons, and the raider on his sheets (SX12, SX56)

The grey box's `gaunt` becomes `starveling` (A19), and three join it. `demon.json` is what they share, a prefab nobody spawns: body, health, `level`, `stats` (so that a status slows them, A4), sight, hearing, navigator, the mind `demon`. Each kind extends it with its speed, its life, one ability and one tag, `style.*`, by which his adverts (`fight_maul`, `fight_pilfer`, `fight_hush`, `fight_pounce`, `fight_harry`, `fight_rush`, `rout`) offer it the one behaviour that is its own.

| Kind | Speed, health | Its blow | What it is after |
| --- | --- | --- | --- |
| `starveling` | 95, 3 | Claw 1 within 22 px, 0.3 s to land | His flesh: a wound |
| `gleaner` | 130, 2 | A snatch, 0.5 within 26 px, 0.28 s; then it runs for 1.4 s | 1 of his supply. It always leaves salvage |
| `hush` | 45, 5 | A ring of 56 px on the ground, 0.5, 0.9 s | 0.15 of his faith |
| `gloam` | 70, 3 | A leap at 340 px/s from 60 px, 1, 0.48 s | His corruption, +0.05, to the cap and never past it |
| `raider` | 80, 2 | His own gun from its own supply of 6, then his own saw from its own stamina of 10 | His flesh: a wound |

- **What a blow takes** is an interaction on its damage type (`pilfer`, `hush`, `gloam`) that moves his sim's own stat, never below 0 or past the cap. A thrall loses health alone.
- **A blow can be walked out of.** From the use to the landing a foe goes at a fifth of its speed, and its blow lands where it then is.
- **The raider** raises its gun at 150 px (`bead`, a glint of 0.6 s), fires half a second after, and reloads for 1.6 s, behind the nearest thing that hides it within 160 px, a mind's `cover` weighed by its `reload` stat (A10). Out of supply it comes at him (`rush`): it raises the blade (`heft`, a glint of 0.4 s), and 0.3 s after strikes with the saw at 34 px. It carries a lantern, 220 px at 0.6, white, which tints nothing: he sees the raider by it from afar, and by night the raider sees him by it out to 130 px and not at 200, where it had 48. It keeps 90 to 130 px off (the roadmap's follow-up of Step 8a).
- **A neighbour** who is devout says the litany when hurt, at a quarter of their own faith, on his own sheet.
- **One rule binds them.** A raider's shots strike what stands between, foes too. His sight finds a foe by the dark rule as theirs finds him. A pack is told what one of it sees.

### 2.7 A warning before a blow (SX56)

A foe that sees or hears its prey, or uses anything, is `roused` for 6 s, by which a demon shows its kind's own eyes, unlit, in the dark as by day: two red, two amber, one long pale slit, four yellow. It growls as it sees or hears him and as it leaps or rings. A raider shows no eyes: its gun clicks as it sees or hears him, and again as it rises, with a glint; its lantern shows it from afar. Noticing always comes first, since a mind fights what its senses remember; then the wind-up. The kit holds a sound back by its name alone, here for 0.1 s, so two that notice him within it sound as one, and each still shows its own eyes or its own glint.

Measured on Step 6's data, in frames of 1/60 s from the first growl or click that sounds to the first blow that lands:

| Kind | Called by a noise at 150 px, unseen by him | Come upon at 44 px, unseen till then |
| --- | --- | --- |
| `starveling` | 98 | 58 |
| `gleaner` | 76 | 54 |
| `hush` | 204 | 81 |
| `gloam` | 226 | 57 |
| `raider`, its lantern taken off | 50 | 35 |
| `raider`, as it is | 92, at 200 px, seen by its light | 48, at 130 px |

The test asks for 30 at least, from the sound and from what is then seen: a demon's eyes within two frames of its growl, a raider's glint 34 to 49 before the blow.

### 2.8 The site: levels, ranks and packs (SX12)

The generator's version is 2, and the save's schema 10: an older save is refused, as Step 8's was.

- **Kinds.** The site's room holds one exemplar of each demon, and every object there that is no raider, body or cache is one. A kind more is an object more.
- **Packs.** The state's demons, 2 and one a threat, stand in one pack, or in two from a threat of 2, each of one kind on the free cells nearest one another, each a squad (`pack_0`). The raiders, 2 and one more from a threat of 2, are a squad too (`band`). No two groups stand beside each other, none on the lane from the entry, a raider none nearer than column 16.
- **Level** 1, one more a threat and one each three days, 10 at most: a foe's life grows fourfold over ten levels and its blow twofold, by curves.
- **Rank** of the first of each group, on a draw of twelve: `old` on three (half again the life), `dire` on one from a threat of 2 (two and a half times the life, half again the blow, always salvage). Each wears its mark over its head. The rank and its seed are written into the room, so no roll of the run's moves (A12).
- **Nerve.** The last of a band breaks, of two as of three: 12 s in flight at a quarter more speed (`routed`). A band breaks under a morale of 0.5, and the generator writes what each loss takes of it, 1.2 over the band's size. Demons have none.
- **Tokens and places.** Two at him hand to hand, one shooting, one ringing; the rest wait in six places at 36 px and beyond them at 72. A risen body has the same of its own.
- **The first day's site** on the parish's seed: two gleaners at (4656, 432) and (4688, 432), a raider at (4656, 112) and an old one at (4688, 144), a body at (4656, 336), salvage at (4784, 688) and (4624, 720).

### 2.9 The page of his skills (SX52)

The rail's second name, by K, by its sign on the HUD, or by turning to it; the notebook's layout, on its own file.

- **The list:** a group a fuel, named `supply`, `flesh`, `faith`, `forbidden`; the slot's first skill, then the rest by what each burns. An entry says its name and its cost, and the one that stands its key.
- **The glass:** the part's print, the skill's name, a sentence of what it does (`does.<skill>`), and lines: each use, between uses, a blow, done with. The time between uses is read at the rate his body readies them, which six of the worst grafts leave at 0.04 and nothing takes to 0. A blow reads as his body makes it, `explain_stat` in the skill's own context: `2`, `+50 % with what you are`. What a forbidden one costs is said in words, never as a number.
- **Setting it.** His four windows stand at the foot, the HUD's own (`windows.json`, included by both). Right or accept goes from the entry to its window, accept there sets it, a pointer clicks it; back goes to the list, then closes. The lines are stops for the keys while they scroll.
- **Not with a foe in sight,** which it says.

### 2.10 What can go wrong

- **He sets a skill to be rid of a cooldown.** Each has its own, and it runs on; none is set in a fight.
- **A scatter as a cannon.** Its pellets are one family, so a foe takes 3 and no more; without that rule seven would do 21.
- **A demon that takes faith or supply he has not.** Each stat stops at 0, and the blow's health is all it takes then.
- **A foe that cannot reach him** gives its token back after three seconds, so the next one comes.
- **The maw in the town** holds no neighbour, and no skill strikes one (A18), until Step 14d gives them bodies. The heresy is seen all the same.
- **A load in a fight** gives a broken band its nerve back (A11), its flight ending with its own 12 s.
- **An old site.** `reproduces` refuses version 1's rooms, and the schema refuses the save before that.
- **Lights.** The engine draws sixteen at once (`render.light_cap`'s default). A site has some twelve at the most: three lanterns, seven flares, his lenses and a lit eye.

### 2.11 Where this plan differs from the roadmap

- **Row 63 is an engine change.** The roadmap gives Step 10 the game's files and "none outside the game", and §2.5 gives it the row. Step 1 pays it in core and the umbrella, with a decision and its docs, and nothing else here leaves the game.
- **A loop a skill family** is `scripts/fight.json`'s, not `CLI render --loop`'s, which presses no key (A20).
- **SX14's limit** is none (A6), so no stop waits for Step 11.
- **`tools/` moves** in a code step, against the game's own rule: the roadmap asks here for the signs and the warnings as placeholders. They go in `placeholders.py`, `sounds.py` and their families; no locked file moves.
- **The gaunt's name** (A19), the save's schema and the generator's version.

## 3. Steps

Every code step's done-when also holds `cargo fmt --all -- --check`, `just check`, `just repo-check` and `cargo test --locked -p example-04-sexton` → exit 0; `just check` runs by `just capped`. `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`; its `run` and `render` need the GPU and a display. `GAME <names>` is `cargo test --locked -p example-04-sexton --test game -- --exact <names>`, with as many `ok` as it names. `SCRIPTS` is `CLI run --script scripts/<name>.json` → exit 0 for `day`, `walk`, `notebook`, `menus`, `sortie`, `graft` and `ten-days`, each as `HEAD` has it but for one the step lists. The art check is `PATH="$PWD/target/py/bin:$PATH" just capped just sexton-check` → exit 0, from the root. Before each step `just preflight docs/plans/sexton/fight.md --step N`; a pin only the step forces joins it, with its reason. A mechanism marked "Off:" is switched off once, by hand, to see its test fail, and put back; the evidence row says which. Logs go under `target/sexton/fight/logs/`. A forced-change row's commit column is filled at the close.

### Step 1: An include, and one rail

- **Files:** as listed for Step 1.
- **Change:** this plan's `status: in progress`; §2.1. In core the kind, `link`, `includers` and `remove` on the registry, and the build's group; in the umbrella the link at a load, in the check and at both reloads. The decision `D-35[9]`, short, with its index row and `D-236`'s marker as `D-315`, `D-317` and `D-356` left theirs; `docs/assets.md`'s line on screens and `DESIGN.md`'s two, what a screen file is and how one reloads; `just api`. In the game `rail.json`, the two pages' includes and `RailPlugin`. Row 63 reads `landed`. Tests, in core:
  - `an_include_takes_in_what_the_named_files_root_holds`; `an_include_names_its_file_and_holds_nothing_of_its_own`; `an_include_builds_what_it_took_in_under_a_group`. Off: what it took in left out of the build.
  - `a_file_that_does_not_link_says_why_at_its_path`: the six refusals of §2.1, 4,096 nodes taken in and one more refused, alike at a second link. Off: the check of what was taken in; each of the two bounds.
  - And in the umbrella: `a_screen_that_does_not_link_fails_the_load`; `check_reports_an_include_once_and_at_its_path`; `an_included_files_reload_rebuilds_the_screens_that_include_it`; `a_manifest_reload_drops_a_new_screen_that_does_not_link`. The third also holds that a save comes in whole or not at all. Off: the link in each of the first two; the includers; the whole save; the drop.
- **Done-when:** `cargo test --locked -p tungsten-core --lib -- an_include a_file_that_does_not_link` → `4 passed`; `cargo test --locked -p tungsten --lib -- does_not_link an_included_files_reload check_reports_an_include` → `4 passed`; `just api-check` → exit 0; `just ctx` → exit 0; `just smoke` → exit 0; `CLI check` → exit 0; `SCRIPTS`; `CLI render --screen body -o target/tungsten/review/fight/body-before.png` and the notebook's alike before the step's first edit, `…-after.png` after its last, and each pair equal but for the open page's name: `cmp` of the two as `magick <png> -fill black -draw 'rectangle 380,28 440,58 rectangle 608,28 720,54' rgb:-` gives them → exit 0.
- **Commit:** `feat(ui): a screen file takes in another, and one rail for the pages`
- **Moves:** `api/tungsten-core.txt` by the registry's three calls, each under its two paths; the format's kinds, 23 to 24; the open page's name on the rail, which stands 6 % smaller, at the size it has while closed: one file cannot give a name two paddings, and it no longer grows as he turns to it.

### Step 2: Sixteen skills, one a slot

- **Files:** as listed for Step 2.
- **Change:** §2.2 and §2.3: the parish's four slots, the twelve new sheets and `wrack`'s, `grasp`, what they lay and leave (seven effects, five interactions, eight prefabs and the raider's `slug` made anybody's), `family`, `chosen`, `learn`, `choose`, `given`'s hand, the `skill` action, the `sexton` probe's `skills`; heat by slot and by what a use burns; `graft_feed` by foes alone, since what he raised can be cut down; a body's `remains.known`; the noises and the acts; the words; six stand-ins and the signs of twelve skills, bright and dim, in the family `ui_skills`. Tests in the new `tests/game/sixteen.rs`:
  - `a_slot_holds_one_of_its_four_and_its_key_fires_that_one`. Off: the press handed to the whole family.
  - `each_of_the_sixteen_burns_its_slots_fuel_by_its_own_cost`.
  - `a_use_heats_its_part_once_by_what_it_burned`: each of the sixteen, with a machine at the part it is done with. Off: a round's share.
  - `what_he_sets_is_saved_and_an_old_save_learns_what_it_lacks`: a 13th from `tests/fixtures/skill.json`, named by no Rust, in a run saved without it. Off: `learn`; the saved name.
  - `one_skill_a_fuel_reads_as_its_hit_explains`: the scythe, the scatter, the toll and the wrack, each with half again on every blow of his: the print holds its sheet, and the health it took is that number by what he is, which the print leaves out (A23).
  - `the_scythe_goes_round_the_spade_steps_in_and_the_mallet_stills`. Off: the lunge; the blow's rule.
  - `the_nails_run_the_scatter_spreads_and_the_flare_stays_alight`.
  - `hallowed_ground_burns_demons_the_bell_stills_and_the_vigil_bears_it`. Off: `kind.demon`; the toll's rule.
  - `the_maw_holds_him_too_the_rising_ends_and_the_veil_hides`. Off: his own place in the maw; the body with a name; the veil in a foe's sight.
  - In `graft.rs`, `each_relic_does_what_no_other_graft_can_while_it_has_power` also holds that one he raised, cut down, heals him nothing. Off: the feed's foes.
  - In `graft.rs`, `each_body_carries_who_it_was_and_the_graft_it_would_give` also holds that a neighbour's body is `remains.known` and a stranger's is not. Off: the tag.
  - Row 64, `worked around`: an ability's trigger names one intent slot and nothing puts another in its place (`skills::systems::hand`, 21 lines). The smallest change is a slot in `Abilities` that holds one of a list. Step 28a.
- **Done-when:** `GAME` with the nine, each after `sixteen::` → `9 passed`; `CLI check` → exit 0; the art check; `SCRIPTS`; `rg -q '^\| 64 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(sexton): sixteen skills, one of its four in each slot`
- **Moves:** `skeleton.rs`'s lists; `fuels.rs`, `body.rs` and `skills.rs` by the slots' names and two of their words.

### Step 3: Aim, the pad and the strike

- **Files:** as listed for Step 3.
- **Change:** §2.4. Tests in the new `tests/game/aim.rs`:
  - `he_aims_by_the_device_last_used`: the cursor; the stick; the way he goes; standing; the cursor again. Off: the stick; the way he goes; the mouse taking it back.
  - `the_pads_buttons_use_his_four_slots_and_the_hud_names_them`. Off: one button.
  - `his_strike_plays_by_his_aim_and_leaves_him_facing_it`: walking one way and striking another. Off: the strike; the turn.
  - Row 65, `worked around`: no aim follows the device last used and no clip is chosen by an aim (`sexton::systems`' `aim` and `strike`, 38 lines). The smallest change is `"from": "device"` on `aim`, and an `eight` clip that reads the aim. Step 28a.
- **Done-when:** `GAME` with the three, each after `aim::` → `3 passed`; `CLI check` → exit 0; `SCRIPTS`; `rg -q '^\| 65 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(sexton): aim by the last device, a pad's four skills, the strike`
- **Moves:** the way he faces after a use.

### Step 4: What a blow shows

- **Files:** as listed for Step 4.
- **Change:** §2.5. Tests in the new `tests/game/hits.rs`, `hud.rs` and `fit.rs`:
  - `a_blow_stops_both_and_a_foes_stops_nothing_of_his`: a cut both, a shot the foe alone, a claw and hunger nobody. Off: his own stop.
  - `a_number_rises_over_whoever_is_struck_while_the_settings_have_it`, and none for hunger. Off: the option.
  - `the_foe_he_struck_last_shows_its_health_while_he_sees_it`. Off: his sight.
  - `a_slot_cools_from_the_foot_up_and_is_amber_while_its_part_is_locked`. Off: the lock.
  - `hud::marks_that_come_together_say_their_words_in_turn`. Off: the turn.
  - `fit::the_hud_and_the_prompt_fit_with_all_of_them_shown`: all eight marks, each one's words under the pointer, at the five sizes of page and words. Off: the 12 px.
  - Row 66, `worked around`: a kit label takes no outline and has one offset a type, and its health bar no points, no fade and no sight (`hud::struck`, 130 lines). The smallest change is an outline and an anchor on `LabelStyle`, and points on `health_bar`. Step 28a.
- **Done-when:** `GAME` with the six, the first four after `hits::` → `6 passed`; `CLI check` → exit 0; the art check; `SCRIPTS`; `rg -q '^\| 66 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(sexton): what a blow shows, its stop, its sound and its number`
- **Moves:** `skeleton.rs`'s lists; `screens.rs`'s files by `foe.json`; a mark's words, one at a time.

### Step 5: Four demons, and their warnings

- **Files:** as listed for Step 5. `gaunt`'s prefab, sprite, mind and loot table are deleted.
- **Change:** §2.6 but for the raider's own sheets and the neighbour's, and §2.7. `demon.json` and the four that extend it, the mind `demon`, their abilities, behaviours, interactions, wind-ups, eyes, growls and clicks; the raider's lantern, its nearer `skirmish` and `levelled` ahead of its shot; the adverts by style on him and on the thrall, his ring's token; `damage_dealt` in `stilled`, which the foes' `stats` now carry; the rename, in `docs/known-issues.md`'s one line too. The roadmap's history keeps the old name. Tests in the new `tests/game/demons.rs` and in `dark.rs`:
  - `each_demon_takes_a_fuel_of_its_own`: the wound, 1 of supply, 0.15 of faith, 0.05 of corruption, and nothing else of him but a blow's health. Off: the snatch's rule.
  - `no_demon_carries_him_past_the_marks`. Off: the cap, by a higher `max`.
  - `each_kind_warns_him_out_of_the_dark_before_its_first_blow`: the five kinds by night, by a noise from afar, at the edge of what each sees, and under a lamp from 200 px, the raider with its lantern off and on: its kind's own sound as it notices him, a demon's eyes drawn with it and a raider's glint before its shot, and half a second at least from each to the blow. Off: the growl on `spotted`, and on `heard`; the click on each; a kind's eyes.
  - `one_warning_hides_no_other`: two of each kind, the second a fifth of a second after the first: two sounds, and each demon's eyes. Off: the 0.1 s, for the growl and for the click.
  - `a_blow_can_be_walked_out_of`. Off: the wind-up's slowness.
  - `one_stilled_as_it_winds_up_strikes_nobody`. Off: the `damage_dealt` of `stilled`.
  - `whatever_strikes_a_foe_from_the_dark_turns_it_on_him`: the eleven that strike, each at its farthest. Off: a noise.
  - `the_risen_draw_his_foes`. Off: a style in the thrall's adverts.
  - `a_fifth_kind_loads_from_a_file`: `tests/fixtures/foe.json`, `husk`, named by no Rust, warns, comes and strikes.
  - `dark::he_sees_a_foe_by_the_same_rule`; `dark::a_raiders_lantern_shows_him_the_raider_and_the_raider_him_within_its_range`; `dark::a_shot_out_of_the_dark_names_nobody`. Off: his own dark rule; the lantern.
- **Done-when:** `GAME` with the twelve, the first nine after `demons::` → `12 passed`; `CLI check` → exit 0; the art check; `SCRIPTS`; `rg -q 'gaunt' examples/04_sexton/assets examples/04_sexton/src examples/04_sexton/tests examples/04_sexton/tools; test $? -eq 1` → exit 0.
- **Commit:** `feat(sexton): four kinds of demon, each with its warning`
- **Moves:** `skeleton.rs`'s lists; the gaunt's name in ten test files; `menus.json`'s one spawn; in `sortie.json` and `graft.json` where he aims and where he picks up, since the raider keeps to other ground; `dark.rs`'s distances for the raider, which now stands in its own light.

### Step 6: Raiders, levels, ranks and packs

- **Files:** as listed for Step 6. `raider_slug`'s prefab and `raider_shot` are deleted.
- **Change:** the rest of §2.6, and §2.8: the raider on his `gun` and `saw`, `bead`, `heft`, `reloading`, `routed`, its cover, its band and its three behaviours; seven curves, three ranks and their marks, `MonsterRarityPlugin`; the neighbour's litany; the site's version 2 and the save's schema 10; a raider's salvage at `[-10, 8]`, out of a wall's way; the bar's ten. Tests in the new `tests/game/packs.rs` and in `site.rs`:
  - `twelve_attackers_hold_to_their_tokens`: the four kinds and raiders, twelve round one man for 20 s: two hand to hand, one shooting and one ringing at the most in any step, each limit reached, and each of the twelve strikes, a gun or a blade raised not counted. Off: the pool.
  - `a_level_and_a_rank_make_a_foe_harder`. Off: the life's curve.
  - `a_raider_spends_his_own_supply_and_then_his_flesh`: a shot and a stroke each cost it what they cost him, its order is gun, gun, saw, saw on two of supply, and each comes 30 or 18 frames at least after the gun or the blade is raised. Off: the rush.
  - `a_raiders_shot_and_its_blade_fall_on_the_risen`, with supply and with none. Off: `team.thrall` in the slug's filter; in the saw's.
  - `a_neighbours_litany_costs_what_his_does`, and one who is not devout says none. Off: the trait.
  - `a_band_that_has_lost_two_breaks`, and runs from him. Off: the loss.
  - `the_last_of_a_band_breaks_whatever_its_size`: the site's own band of two and of three. Off: the band's share.
  - `a_raider_reloads_behind_what_stands_there`. Off: `reloading`.
  - `site::sixteen_states_lay_their_objects_clear_of_the_walls`: a pack of one kind, near one another, and a band's share of its nerve. Off: a pack drawn apart.
  - `site::the_day_and_its_threat_set_the_level_of_all_its_foes`: days 1, 3, 4, 7 and 40 at a threat of 0 and of 2. Off: the days; the threat.
- **Done-when:** `GAME` with the ten, the first eight after `packs::` → `10 passed`; `CLI check` → exit 0, with `generator `site` (version 2): seeds 0+16, 16 rooms`; the art check; `SCRIPTS`.
- **Commit:** `feat(sexton): raiders on his own sheets, levels, ranks and packs`
- **Moves:** the site's layout, by which `sortie.json` and `graft.json` are written anew; the save's schema, 9 to 10; `skeleton.rs`'s lists; `fuels.rs`'s refused save.

### Step 7: The page of his skills

- **Files:** as listed for Step 7.
- **Change:** §2.9: `skills.json`, `windows.json` with the HUD's own include of it, the page, the rail's second name opened, `rail/list.rs` cut from the notebook's page, the action `skills` on K, sixteen sentences. Tests in the new `tests/game/skill_page.rs` and in `fit.rs`:
  - `the_page_lists_every_skill_by_its_fuel_with_what_it_costs_and_does`. Off: the first skill first.
  - `a_blow_reads_with_what_he_is_and_his_corruption_as_no_number`. Off: the skill's own context.
  - `the_wait_he_reads_is_the_wait_he_has`: a skill with a sheet and one with none, by a body that readies them sooner and by one that does later. Off: the rate.
  - `what_he_sets_stands_in_its_window_and_answers_its_key`.
  - `the_keys_reach_each_skills_window_and_its_lines_while_they_scroll`. Off: the lines as stops.
  - `nothing_is_set_with_a_foe_in_his_sight_and_the_page_says_so`. Off: the foe.
  - `the_rail_turns_through_his_three_pages_by_keys_and_pad`.
  - `fit::the_skills_page_fits_with_each_skill_on_its_glass`, at the five sizes of page and words.
- **Done-when:** `GAME` with the eight, the first seven after `skill_page::` → `8 passed`; `CLI check` → exit 0; `SCRIPTS`; `CLI render --screen skills -o target/tungsten/review/fight/page.png` → exit 0, the page looked at.
- **Commit:** `feat(sexton): the page of his skills`
- **Moves:** `body.rs` and `screens.rs` by the rail's second name, which opened nothing before; `hud.rs` by a prompt more.

### Step 8: The demo and the words

- **Files:** as listed for Step 8.
- **Change:** `scripts/fight.json`: 860 frames, 19 asserts. He sets the scatter, the scythe, the toll and the maw, walks out by day and meets the four kinds at 60 px: the bell stills them, the maw holds the starveling, the scythe goes round twice, the scatter ends the hush, and he is unhurt. Then a skip to nine at night, the four at 100 px in the dark, a shot for a noise, their eyes, and a raider's lantern. A loop a skill family under `target/tungsten/review/fight/{faith,forbidden,flesh,supply}/`, every third frame, and three stills. The words, by hand:
  - `examples/04_sexton/README.md`: *The outside* says the sixteen, the four kinds, the raider and the ranks as §2 has them; the keys gain K and the pad; the scripts gain `fight.json`.
  - `examples/04_sexton/tools/ui.md`, where it still says what Step 10 would settle: the slots' windows and their states; a foe's bar, past ten points too; the numbers; the marks' words, one at a time; the ranks' marks, over the head; the Skills page with its words and its *Not with a foe in sight*; the keys as they stand, K among them; the turn and sort keys on no list, and why.
- **Done-when:** `CLI run --script scripts/fight.json` → exit 0, its last line quoted; its four loops and three stills looked at, one by one, and linked; `rg -q 'scripts/fight.json' examples/04_sexton/README.md` → exit 0; `just ctx` → exit 0.
- **Commit:** `feat(sexton): the fight, its demo and its words`
- **Moves:** nothing.

### Step 9: Close

- **Files:** this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `docs/known-issues.md` (follow-ups only)
- **Change:** the roadmap's evidence row for Step 10 and the commit column of rows 63 to 66; §2.5's line on row 63, and SX14's limit; its follow-ups settled here taken out, each with the step that settled it (the damage numbers, the site's version, the strike and its aim, what foes cannot see, the raider by a wall, the marks), those that stay reworded where they name a gaunt or Step 10, and this plan's own moved in; this plan deleted with its citations. With all eight landed, Step 10's `Plan:` line reads landed and `ROADMAP.md`'s Now line goes to Step 11. With one skipped Step 10 stays open in both files: they say what landed and what of its done-when is not met, and Now names a plan for the rest.
- **Done-when:** `just check` → exit 0; `just repo-check` → exit 0; `just ctx` → exit 0; `rg -l 'sexton/fight\.md' docs ROADMAP.md; test $? -eq 1` → exit 0; `CLI run --script scripts/fight.json` → exit 0, the demo; with Step 8 skipped, `scripts/sortie.json` in its place, and no demo claimed.
- **Commit:** `docs: close fight, sexton step 10 landed`, or in part `docs: close fight, sexton step 10 in part`
- **Ends with:** the commits, the evidence, what the owner should try (about ten minutes from a release build: K, and each slot's other three; a site by day and one by night; a raider let run dry; the maw with him in it; a pad), and Step 11's prompt, to write its plan, or in part the prompt to plan the rest.

## 4. Open questions

The run asks nothing: each has a default, and the owner may answer any of them at any time.

| # | Question | Default |
| --- | --- | --- |
| Q1 | The owner's own ammunition and better weapons come later, and Step 9's plan has this one ask before its twelve skills: must any of it come first? | No. Supply stays the one ammunition: a supply skill burns 1 or 2, and one may still take the last 2 in town. What a skill burns is one number in its file, so a later system changes no skill's code |
| Q2 | May any skill stand in any slot? | No: one of its fuel's four, since a slot, a fuel and a part of him are one thing |
| Q3 | How does he come by them? | He has all sixteen from the start, the forbidden ones too. Finding or earning them is Step 25's to add |
| Q4 | When may he change them? | At any time, in town or out, but with a foe in his sight |
| Q5 | What are the four kinds called? | `starveling`, `gleaner`, `hush`, `gloam`. They are names in data, and the owner settles names at Step 22. `gaunt` goes now (A19) |
| Q6 | Which arm is the blade's? | The right, as Step 9 has it, though his iron arm is the left (A21). Step 13c draws the clips. To turn it is data alone: two rows of heat in `parish.json`, and the locks that each of the eight skills names |
| Q7 | Do his own blows fall on the dead he raised? | Yes, one rule for whoever strikes, since a raider fights with his own files. The other way is a change to the kit, a hit's filter by its striker's side, small, for Step 28a |

## 5. Invariants

- **May move:** what each step's **Moves** names; the forced-change log by rows 63 to 66; a number of §2, when its own test needs it, with the reason in the evidence row.
- **Must not move:** the kit, the renderer, the template, `Cargo.lock` and `api/tungsten-kit*.txt`; the screen format's version (1); `tools/locks.json`, every locked picture and the seven older sounds; `src/shell/`; `ten_days.rs`, `people.rs` and `night.rs`; the scripts `day`, `walk`, `notebook` and `ten-days`; 01's and 02's pins and every golden image; the game's two fixed content lines, and its *Original IP* line.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, delete those it added, mark the step skipped, and go on with the steps that don't depend on it. 3 and 4 need 2; 5 needs 2 and 4; 6 needs 5; 7 needs 1 and 5; 8 needs them all. Step 10 lands only with all eight, and else closes in part.
- A step needs a change in the kit, the renderer or the template: stop it. The game's fallback and a row of the log come first; the change is a step of its own (the roadmap's §2.2).
- In Step 1 a guard, a golden image, the template's or another example's screen file moves, or `api/` by more than its **Moves**: stop it with the difference. Nothing but this game uses an include.
- A test or script of the ten days fails in any step: stop with its counts. A foe or a skill that acts on a town nobody left is a fault here.
- `asset build --check` reports a drift, or a lock would have to move: stop. The locks are the owner's.
- A page, a mark or a window fails its fit at one of the five sizes: stop with the size and the node.
- The start contradicts §2, or the review finds a bug in it: §2 holds. Fix it in the step and say so in the evidence row.

## 7. Critique

**Round 1,** 2026-12-26. gpt-6.3-astra through Codex at xhigh, `--repo`, read at `2cfa77c5` with this plan untracked and its start beside it, under a focus file naming where a fault would cost most. Ten findings, all right and all taken. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 333.2 s, tokens in 2103077 (cached 1997140), out 10690 (reasoning 1243), commands 26, output 347.6 KB (largest 22.3 KB), usage 5h 0% → 14%, week 5% → 7%`

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. A burst of nails heats his arm four times: the kit tells each round as a use | `kit/intent/weapon.rs:445-457`; the start's `graft_heat` | Right | A round heats by its share, §2.2; `sixteen::a_use_heats_its_part_once_by_what_it_burned` |
| 1.2 | High. A raider fights the risen and never hurts one: the slug and the saw strike foes and him alone | The two files; a hit's filter reads tags | Right | All that strike take `team.thrall` too, his own blows with a raider's (Q7); his grafts feed on foes alone; `packs::a_raiders_shot_and_its_blade_fall_on_the_risen` |
| 1.3 | High. The last of a band of two never breaks: 1 − 0.4 is not under 0.5 | `kit/ai/squad.rs:429-432`; the start's generator | Right | The generator writes a loss's share by the band's size, §2.8; a test at both sizes |
| 1.4 | High. The warning is counted from a tag that he cannot see: a raider that only hears him makes no sound | The start's `warnings.json` and its test | Right | It clicks as it hears him; the test counts from the first sound, with the raider's lantern off and on; §2.7 measured again |
| 1.5 | Medium. The raider fires 0.5 s after its gun is raised and strikes 0.3 s after its blade, not 0.6 and 0.4 | `kit/ai/tokens.rs:733-740`; its behaviours | Right: 0.6 and 0.4 are the glints' | §2.6 says so; its test holds 30 and 18 frames |
| 1.6 | Medium. A few small files that each take in the next twice fill the memory | The start's `fill` | Right | Two bounds, §2.1, in the test of what does not link, at a second link too |
| 1.7 | Medium. The page's time between uses leaves out `cooldown_rate`, which grafts move | `kit/intent/ability.rs:4843-4889`; five lines of grafts | Right | The page divides by it; `skill_page::the_wait_he_reads_is_the_wait_he_has` |
| 1.8 | Medium. Step 1's two renders fail without `-o` | `tools/cli/src/render.rs:308` | Right | Paths, and the pair of before taken ahead of the first edit |
| 1.9 | Medium. Step 7's tests spawn a `starveling`, which is Step 5's | The start's `skill_page.rs` and `fit.rs` | Right | §6: 7 needs 1 and 5 |
| 1.10 | Medium. The level's test lays day 0 alone, so the days' part could go unseen | The start's `site.rs` | Right | `site::the_day_and_its_threat_set_the_level_of_all_its_foes` |

**Round 2,** 2026-12-26, since round 1 changed mechanisms: the same critic and effort, reading this plan without this section and the log, and the start, under a focus file naming round 1's changes, none of them rejected. Seven findings: six right and taken, one that the data rules out. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 274.3 s, tokens in 987699 (cached 909347), out 9322 (reasoning 1948), commands 16, output 246.2 KB (largest 28.8 KB), usage 5h 14% → 22%, week 7% → 8%`

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | Medium. One foe's warning silences another's: a sound is held back by its name alone, the growl for 0.4 s and the click for 0.2 | `kit/react/cues.rs:5960-5965`; the start's `warnings.json` | Right | 0.1 s for each, and §2.7 says what it still hides; `demons::one_warning_hides_no_other` |
| 2.2 | Medium. The warning's test reads a tag for the eyes, and a raider has no eyes to show | The start's `demons.rs`; the raider's prefab | Right | The test asks for the kind's own sound and for the picture drawn; §2.7 says what a raider shows |
| 2.3 | Medium. The bound on what an include takes in counts each file's root too, so 4,092 nodes count as 6,138 | The start's `fill` | Right | It counts what is taken in; the test links 4,096 and refuses one more |
| 2.4 | Medium. With Step 5 skipped, Step 2's risen has no health and nothing to hit, against §2.3 | The start's `thrall.json` at Steps 2 and 5 | Right | Its health, its hurtbox and a feed by foes alone land in Step 2 and are tested there |
| 2.5 | Medium. The tokens' test counts a gun or a blade raised as a strike | The start's `packs.rs` | Right | It counts blows. Each of the twelve strikes, four times at the least in its 20 s |
| 2.6 | Medium. Of two files saved together, one that does not parse lets the other in, so a key moved between them can be in neither | The start's `reload.rs`; what `reload_json_files` says of data files | Right | A save comes in whole or not at all, §2.1, in the reload's test |
| 2.7 | Low. At a `cooldown_rate` of 0 the page reads 100 s for a wait that never ends | `devout_price`, `idle_price`; his six places | It cannot be reached: a graft takes 16 % at the most and six leave 0.04, at which the page is right | None. §2.9 says it |

Found after it, by running Step 1's own done-when: its pairs of renders differ in the open page's name, and in nothing else. The step's **Moves** and its check say so now.

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-26 | done | `just check` → exit 0 after 604 s, `7748 tests run: 7748 passed (3 slow), 72 skipped`; the game's suite → `187 passed; 0 failed`; core's four → `4 passed`; the umbrella's four → `4 passed`; `cargo fmt --all -- --check`, `just repo-check`, `just ctx`, `just api-check` and `just smoke` → exit 0. `CLI check` → `no errors`; the seven scripts → exit 0, each as `HEAD` has it: day 12 asserts, walk 4, notebook 2, menus 1, sortie 32, graft 24, ten-days 32. The pairs of renders, body and notebook: `cmp` → exit 0 each. `api/tungsten-core.txt` moved by six lines, the three calls under two paths. **Off,** each seen to fail: what an include took in; the check of it; the depth; the nodes; the includers; the whole save; the link at a load; in the check; the drop. **The review** found three: a screen a manifest reload drops, and one refused for its link, each stay out until saved again, and the messages now say so, with a test; `scripts/check-repo.py` follows no `include`, so one of a game's own shell menus that took its keys through one would fail `just repo-check`: none does, and it is a follow-up. A first `just check` ended at an 8 GB cap in the kit's build, no test's failure: a change of core asks 12. Not run: pixel comparisons (`TUNGSTEN_VISUAL_REGRESSION`), for nothing but this game holds an include | `target/sexton/fight/logs/step1/` |
| 2 | 2026-12-26 | done | `GAME` with the nine → `9 passed`; the game's suite → `196 passed; 0 failed`; `just check` → exit 0 after 378 s, 7,757 tests; `CLI check` → `no errors`; the art check → exit 0, its 82 unittests `OK`; `SCRIPTS`, all seven as `HEAD` has them → exit 0: day 12 asserts, walk 4, notebook 2, menus 1, sortie 32, graft 24, ten-days 32; `cargo fmt --all -- --check`, `just repo-check`, `just api-check` and row 64's `rg` → exit 0. **Off,** 13, each seen to fail: the press handed to the whole family; a round's share; `learn`; the saved name; the lunge; the blow's rule; `kind.demon`; the toll's rule; his own place in the maw; the body with a name; the veil in a foe's sight; the feed's foes; the tag of a neighbour's body. **Against §2,** the start lacked `hallow`'s noise of 90 px until its Step 5: it is here. **The review** found three: what harmed him was called by its bare tag for the maw, a bell, a blade and a blow, which now have words, tested; the maw slows no foe until foes carry `stats`, which Step 5 gives them and tests; and a run saved by an older build may hold a neighbour's body without its tag, which stands, since Step 6's schema refuses those saves | `target/sexton/fight/logs/step2/` |
| 3 | 2026-12-26 | done | `GAME` with the three and a fourth → `4 passed`; the game's suite → `200 passed; 0 failed`; `just check` → exit 0 after 260 s; `CLI check` → `no errors`; `SCRIPTS`, all seven as `HEAD` has them → exit 0; `cargo fmt --all -- --check`, `just repo-check` and row 65's `rg` → exit 0. **Off,** nine, each seen to fail: the stick; the way he goes; the mouse taking it back; the strike; the turn; one button; and the review's three below. **The review** found three, all fixed beyond the start: a pad's aim, saved, stayed his after a load though the cursor was used, so the game now keeps whom the cursor has; with no cursor on the page yet he aimed at the page's corner, and now keeps the way he had (`with_no_cursor_yet_he_keeps_the_way_he_had`); and the nails began the strike again at each of their four rounds, where a burst is one strike | `target/sexton/fight/logs/step3/` |
| 4 | 2026-12-26 | done | `GAME` with the six and a seventh → `7 passed`; the game's suite → `206 passed; 0 failed`; `just check` → exit 0 after 264 s, `7767 tests run: 7767 passed (5 slow), 72 skipped`; `CLI check` → `no errors`; the art check → exit 0, its 82 unittests `OK`; `SCRIPTS`, all seven as `HEAD` has them → exit 0; `cargo fmt --all -- --check`, `just repo-check` and row 66's `rg` → exit 0. **Off,** seven, each seen to fail: his own stop; the option; his sight; the lock; the turn; the 12 px; and the bars read on the blow's own frame. **The review** found four, all fixed beyond the start: the marks' queue lost the words of a mark that worsened as it spoke, held up a mark under the pointer behind the one in turn, and kept a healed one's place, so it is now `Turns` in `showing.rs`; and a foe newly struck showed the last one's bars for up to a tenth of a second (`whoever_he_strikes_shows_its_own_bars_at_once`, which the mechanism first passed without, and now fails at each frame) | `target/sexton/fight/logs/step4/` |
| 5 | 2026-12-26 | done | `GAME` with the twelve → `12 passed`; the game's suite → `216 passed; 0 failed`; `just check` → exit 0 after 312 s, `7777 tests run: 7777 passed (6 slow), 72 skipped`; `CLI check` → `no errors`; the art check → exit 0, its 82 unittests `OK`; `SCRIPTS`, all seven → exit 0: day 12 asserts, walk 4, notebook 2, menus 1, sortie 32, graft 24, ten-days 32, of which `menus`, `sortie` and `graft` changed as the step says; `cargo fmt --all -- --check` and `just repo-check` → exit 0; `gaunt` under the game's four folders → no line, exit 1. **Off,** 16, each seen to fail: the snatch's rule; the cap; the wind-up's slowness; the `damage_dealt` of `stilled`; a noise; a style on the thrall; his dark rule; the lantern; the growl and the click on `spotted` and on `heard`; the 0.1 s of each; a kind's eyes; the veil on his own places. **The review** found three. A word of the old name in a test: changed. A foe that saw one of his risen took a place on him through the veil: his `fight_*` adverts now ask that he is unveiled, and `the_risen_draw_his_foes` watches the place a foe holds, for a first try that watched only for a blow passed without it. A gloam stilled as it coils still leaps, harmless: it stands, a follow-up. The maw is now tested to halve a starveling's speed, Step 2's finding | `target/sexton/fight/logs/step5/` |
| 6 | 2026-12-26 | done | `GAME` with the ten and an eleventh → `11 passed`; the game's suite → `226 passed; 0 failed`; `just check` → exit 0 after 396 s, `7787 tests run: 7787 passed`; `CLI check` → `no errors`, with ``generator `site` (version 2): seeds 0+16, 16 rooms``; the art check → exit 0, its 82 unittests `OK`; `SCRIPTS`, all seven → exit 0: day 12 asserts, walk 4, notebook 2, menus 1, sortie 35, graft 24, ten-days 32, of which `sortie` and `graft` are written anew as the step says; `cargo fmt --all -- --check` and `just repo-check` → exit 0. **Off,** 13, each seen to fail: the pool; the life's curve; the rush; `team.thrall` in the slug and in the saw; the trait; the loss; the band's share; `reloading`; a pack drawn apart; the days; the threat; the blade's wound. **One file outside the list,** `assets/data/interactions/cut_wounds_flesh.json`, with its line in the manifest and in `skeleton.rs`: §2.6 has a raider's saw wound him as his shot does, and the start had no rule for a cut (`a_raiders_blade_wounds_him_as_its_shot_does`). **The review** found that and four more, which stand, their mechanisms the kit's and each a follow-up: a raider with its gun raised, he out of its reach or a bandmate with the one token, shoots later with no fresh glint; its blade the same; it may fire into the block it hides behind; and a return on the same day, or a load, gives a band its nerve back. A first run of the suite found a test that measured his costs on a Sexton the raider's cuts had worn: it takes a fresh one | `target/sexton/fight/logs/step6/` |
| 7 | 2026-12-26 | done | `GAME` with the eight and a ninth → `9 passed`; the game's suite → `235 passed; 0 failed`; `just check` → exit 0 after 292 s, `7796 tests run: 7796 passed (3 slow), 72 skipped`; `CLI check` → `no errors`; `SCRIPTS`, all seven as `HEAD` has them → exit 0: day 12 asserts, walk 4, notebook 2, menus 1, sortie 35, graft 24, ten-days 32; `CLI render --screen skills` → exit 0, looked at: its frame, with no run behind it and so an empty list; the page in a run, by a script of the review's own, looked at in four stills: the gun, the flare, and the focus gone to the flare's window; `cargo fmt --all -- --check` and `just repo-check` → exit 0. **Off,** five, each seen to fail: the first skill first; the skill's own context; the rate; the lines as stops; the foe. **The review** found four, all fixed beyond the start: a skill half cooled read on the page as just used, and on the HUD by the wait of the one it took the place of, so the share is now of the skill's own cooldown (`a_skill_cools_by_its_own_wait_on_the_page_as_in_the_hud`); a click on another fuel's window lost the keys their place; and a window refused or used a moment before K hid the focus on it | `target/sexton/fight/logs/step7/`; `examples/04_sexton/target/tungsten/review/fight/page.png`, `page_in_a_run.png` |
| 8 | 2026-12-26 | done | `CLI run --script scripts/fight.json` → exit 0, `tungsten run: 860 frames, 63 captures, 19 asserts: passed`; its four loops, 60 frames, and its three stills looked at, one by one: the bell stills the four and throws them off, the maw holds the starveling as it is hurt, the scythe takes the two beside him and the second round the starveling, the scatter ends the hush; by night the four stand dark, their eyes light at a shot, and a raider's lantern lights the ground before it is seen. `rg -q 'scripts/fight.json' examples/04_sexton/README.md` → exit 0; `just ctx` and `just repo-check` → exit 0; the game's suite over these files, in a copy → `235 passed; 0 failed`. The bell and the scythe have no picture but his strike, and twelve signs are letters: Steps 13b, 13c and 18 draw them. The raider the script spawns logs that its settings differ from the site's band's, whose hold. No code, so no review | `target/sexton/fight/logs/step8/`; `examples/04_sexton/target/tungsten/review/fight/{faith,forbidden,flesh,supply}/`, a sheet (`.png`) and a loop (`.webp`) of each beside them, `dark.png`, `warned.png`, `lantern.png` |

## Follow-ups

- `scripts/check-repo.py`'s `screen_names` reads one file and follows no `include`, so a shell menu that took its keys through one would fail `just repo-check` though the game loads it. No menu does.
- Ammunition and better weapons, the owner's (Q1).
- Rows 64, 65 and 66 are small in the kit and a second game's too: a slot that holds one of a list, an aim by the last device with the clip it chooses, an outline and points on its labels. Step 28a.
- `explain_hit` leaves out the user's `damage_dealt`: its record's `before` is the sheet's, and what lands is already multiplied (A23). A line of the kit's record, for known issues.
- More that data settled here and 28a may want: a mind's `hold` cancels no wind-up, so `stilled` also takes the blow's damage; a cover advert takes no `when`; an effect on a `nearest` target cannot reach its user.
- Bodies for the town's people (14d) make each skill's filter a question: who is struck by mistake, and what the law makes of it.
- `dark`, what a foe sees by, now stands in five prefabs: his, the people's, the wardens', `demon.json`'s for its four, and the raider's.
- The ten-days script still turns on his place to 2 px.
- A load in a fight gives a broken band its nerve back (§2.10).
- 13b draws the four kinds, their eyes, warnings and effects; 13c a clip a skill; 18 the twelve signs. Step 26's four kinds more are each a prefab and an object in the site's room.
- The ID `saw` is the owner's to rename with the rest (Q5).
- A demon stilled as it coils still leaps, though it does no harm: the kit's impulse reads no stat and a hold cancels no wind-up (A2). With a cue that cancels a wind-up, `stilled` needs neither this nor its `damage_dealt`.
- A mind's advert cannot ask whether its seeker remembers the object it is of, so in the dark a foe that sees one of his risen may go for him unseen, though no longer through the veil.
- A raider with its gun or its blade raised, he out of its reach or a bandmate with the token, strikes later with no fresh glint, and it may fire into the block it hides behind: the kit's `attack` step has no time limit and asks for no clear line.
- A return to the site on the same day gives a band its nerve back, its dead uncounted, as a load does (§2.10, A11).
