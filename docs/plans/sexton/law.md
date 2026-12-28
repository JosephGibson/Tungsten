# The law (`sexton` step 12) — in progress

- **status:** in progress
- **goal:** Give the town its law and corruption its stages (the roadmap's Step 12). Eight edicts as data, enacted and lifted by the director as the district darkens, that judge the Sexton and his neighbours by one path. Wardens who walk a beat, look for an offender where he was last seen or said to be, confront, arrest and hold him in the stocks. Neighbours who carry what they saw to a Warden, or a lie, by what they think of him, and he who can do the same. A stage of corruption that shows in what its bearer does, and an early cure. The Prior's confession, favour and the licences it buys. Censers who come at the director's call and burn corruption back, in the town and outside it, with causes he can read. Three screens' worth of it: the law's eye, the Law page and Confession.
- **non-goals:**
  - The Knell, the end of a run by the law and the law's faces (Step 26). Here the law costs him penance, hours, parts of his standing and his health, never his run.
  - Indulgences (Step 25), talk and denials (Step 15), barks (Step 19), storylets.
  - The Prior as a person: pious or venal, reportable, mortal, replaced (Step 15). Here he is a stand-in with a post, an ear and no name.
  - Bodies for the townsfolk and what a skill does to them (Step 14d): no neighbour can be struck, and nobody strikes a Warden or a Censer.
  - Art and sound. Every new thing is a sprite the game has, tinted; `tools/` moves by `ui.md` alone.
  - A kit or engine change. What the kit lacks is worked around in the game and logged (row 71).
- **files to touch:**
  - Step 1: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/acts/{abroad,crossed,damage,desecration,left,machine,marks,theft}.json`, `examples/04_sexton/assets/data/behaviours/confront.json`, `examples/04_sexton/assets/data/edicts/{curfew,damage,dead,gate,machine,marks,pit,theft}.json`, `examples/04_sexton/assets/data/effects/sleeping.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/storytellers/spiral.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/scripts/ten-days.json`, `examples/04_sexton/src/{game,save}.rs`, `examples/04_sexton/src/features/law/{components,mod,watch}.rs`, `examples/04_sexton/src/features/{annals,graft,notebook,spiral,stages}/mod.rs`, `examples/04_sexton/tests/fixtures/{act,edict}.json`, `examples/04_sexton/tests/game/{annals,director,edicts,fuels,law,main,notebook,skeleton,stages,trip}.rs`, this plan.
  - Step 2: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/abilities/{mallet,saw,scythe,spade,toll,wrack}.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/prefabs/{casks,engine,flare,nail,pellet,scrap,slug}.json`, `examples/04_sexton/assets/rooms/town.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/graft/slab.rs`, `examples/04_sexton/src/features/hud/prompt.rs`, `examples/04_sexton/src/features/law/{components,mod,owned}.rs`, `examples/04_sexton/src/features/sexton/sleep.rs`, `examples/04_sexton/src/features/skills/systems.rs`, `examples/04_sexton/src/features/spiral/mod.rs`, `examples/04_sexton/src/features/trip/{components,systems}.rs`, `examples/04_sexton/tests/game/{graft,hud,main,owned,skeleton,trip}.rs`, this plan.
  - Step 3: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/acts/arrested.json`, `examples/04_sexton/assets/data/behaviours/{arrest,seek,stand}.json`, `examples/04_sexton/assets/data/effects/held.json`, `examples/04_sexton/assets/data/minds/{townsfolk,warden}.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/stats/needs.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/prefabs/{person,seek,sexton,stocks,warden}.json`, `examples/04_sexton/assets/rooms/town.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/law/{components,mod,search,stocks}.rs`, `examples/04_sexton/tests/game/{law,main,notebook,skeleton,stocks}.rs`, this plan.
  - Step 4: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/acts/{comforted,prayed,served}.json`, `examples/04_sexton/assets/data/behaviours/report.json`, `examples/04_sexton/assets/data/factions/{hearth,lychgate,stokehold}.json`, `examples/04_sexton/assets/data/minds/townsfolk.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/prefabs/{person,sexton,warden}.json`, `examples/04_sexton/assets/ui/game/notebook.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/annals/{components,mod}.rs`, `examples/04_sexton/src/features/law/{components,mod,report}.rs`, `examples/04_sexton/src/features/notebook/{mod,page}.rs`, `examples/04_sexton/src/features/parish/components.rs`, `examples/04_sexton/src/features/people/mod.rs`, `examples/04_sexton/tests/game/{annals,fit,graft,law,main,notebook,people,report,skeleton}.rs`, `examples/04_sexton/tools/ui.md`, `docs/plans/sexton/roadmap.md` (row 71), this plan.
  - Step 5: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/effects/{absolved,tainting}.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/prefabs/{person,turned}.json`, `examples/04_sexton/src/{game,save}.rs`, `examples/04_sexton/src/features/{notebook,people,site,spiral}/mod.rs`, `examples/04_sexton/src/features/stages/{components,mod}.rs`, `examples/04_sexton/tests/game/{main,notebook,people,site,skeleton,stages}.rs`, this plan.
  - Step 6: `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/ui/game/hud.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/hud/{marks,mod}.rs`, `examples/04_sexton/src/features/law/{eye,mod}.rs`, `examples/04_sexton/tests/game/{eye,fit,hud,main}.rs`, this plan.
  - Step 7: `examples/04_sexton/input.json`, `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/ui/game/{law,rail}.json`, `examples/04_sexton/assets/ui/themes/sexton.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/body/card.rs`, `examples/04_sexton/src/features/graft/slab.rs`, `examples/04_sexton/src/features/hud/mod.rs`, `examples/04_sexton/src/features/law/{components,mod,page}.rs`, `examples/04_sexton/src/features/rail/mod.rs`, `examples/04_sexton/tests/game/{body,fit,hud,law_page,main,screens,skill_page}.rs`, this plan.
  - Step 8: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/prefabs/{prior,sexton}.json`, `examples/04_sexton/assets/ui/game/confession.json`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/src/features/law/{components,confession,mod,prior}.rs`, `examples/04_sexton/tests/game/{confession,fit,main,screens,skeleton}.rs`, this plan.
  - Step 9: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/assets/data/behaviours/cense.json`, `examples/04_sexton/assets/data/damage_types/harm.json`, `examples/04_sexton/assets/data/effects/{blight,censing}.json`, `examples/04_sexton/assets/data/interactions/{cense_burns_blight,cense_burns_demons,cense_burns_him,cense_burns_the_marked,cense_burns_the_turned}.json`, `examples/04_sexton/assets/data/minds/censer.json`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/storytellers/spiral.json`, `examples/04_sexton/assets/data/tags.json`, `examples/04_sexton/assets/prefabs/{brand,cense_fire,censer,censer_out,person,sexton,turned}.json`, `examples/04_sexton/assets/tilesets/skeleton.json`, `examples/04_sexton/scripts/ten-days.json`, `examples/04_sexton/src/{game,save}.rs`, `examples/04_sexton/src/features/mod.rs`, `examples/04_sexton/src/features/annals/{components,mod}.rs`, `examples/04_sexton/src/features/{blight,law,site,spiral}/mod.rs`, `examples/04_sexton/src/features/harm/systems.rs`, `examples/04_sexton/src/features/notebook/{causes,mod}.rs`, `examples/04_sexton/src/features/purge/{components,mod}.rs`, `examples/04_sexton/tests/game/{annals,blight,director,main,purge,site,skeleton,ten_days}.rs`, this plan.
  - Step 10: `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/data/stats/engine.json`, `examples/04_sexton/assets/data/storytellers/spiral.json`, `examples/04_sexton/scripts/{purge,ten-days}.json`, `examples/04_sexton/README.md`, `examples/04_sexton/tools/ui.md`, `examples/04_sexton/tests/game/{main,stages,ten_days,thirty_days}.rs`, this plan.
  - Step 11: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md` (the Now line), `docs/known-issues.md` (follow-ups only).
- **ordered steps:** (1) eight edicts, enacted and lifted; (2) what is owned, and four new acts; (3) Wardens who look, arrest and hold; (4) reports, lies and stances; (5) each stage's behaviour, and the early cure; (6) the law's eye; (7) the Law page, favour and licences; (8) the Prior and confession; (9) Censers and the purge; (10) thirty days, the demo and the words; (11) close.
- **done-when:** every step's done-when passes, quoted in the evidence log. `cargo test --locked -p example-04-sexton` exits 0 with the roadmap's seven tests: one act is judged the same for the Sexton and a neighbour (`one_act_is_judged_the_same_for_him_and_a_neighbour`); an owned thing taken in a Warden's sight is judged and one taken unseen is not (`a_theft_seen_is_judged_and_one_unseen_is_not`); a Warden with no sight and no word of an offender walks his beat (`with_no_sight_and_no_word_he_walks_his_beat`); a reported neighbour is confronted within a day (`a_reported_neighbour_is_confronted_within_a_day`); a purge burns corruption back and its cause reads in the notebook (`a_purge_burns_corruption_back_and_the_notebook_says_why`); 30 days headless on the parish's seed end the run by the spiral alone and do not with the lamps kept (`idle_the_spiral_ends_the_run`, `with_the_lamps_kept_he_lives`); a ninth edict loads from a fixture file with no Rust (`a_ninth_edict_is_a_file`). `CLI check` and `CLI run --script scripts/purge.json` exit 0. Row 71 and the roadmap's evidence row are written; this plan is deleted with its citations, and `ROADMAP.md`'s Now line is on Step 12a.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 12 of [its roadmap](roadmap.md) (rows SX31, SX33–SX36, SX56, SX60), from [the concept](README.md) and `D-352`. Written 2026-12-27 at `c775e21f`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- Steps 1–11 landed: the town, its spiral, the notebook, a body built of neighbours, the fight, and the kit's records of acts, told and lied about (`D-360`). The law is still one edict and one Warden who knows where everyone is. The owner's half hour of play (12a) judges what this step leaves.
- One idea carries it: **a thing the law forbids is an act, and an act is judged only by who saw it or was told.** A theft, a blow, a state like the marks: each becomes the kit's act once somebody sees it, and one function judges all of them, whoever did it.
- The second: **the law and the spiral push each other.** Discord brings edicts and, at 0.28, the purge; the purge takes discord back and lifts edicts, and costs people. Reports, favour, confession and the cure are what he can do about it.
- What was proven at plan time in a scratch copy: the search with one Warden and two, what the Prior carries on, the hold with its hunger stilled and a neighbour kept in the stocks by it, a faction turning at his fifth part, the walking purge and the skip that finishes it, and over ten parish seeds the thirty days in both arms (§2.10). Everything else here is design on parts the game has.
- **Machine-local start.** `target/sexton/law/start/`, git-ignored, holds the scratch copy's changed files at their paths: `src/features/law/search.rs`, `src/features/purge/mod.rs`, `people::even`, the data of the search, the hold, the stocks, the Prior and the purge, the tests `law_lab.rs`, `thirty.rs` and `ten_days.rs`, and `sweep/run2.py` with its jobs and results. It is a start, not a source: scratch code with prints and no save. Without it, §2 is enough.

## 1. Audit

Read at `c775e21f`. `kit/` is `crates/tungsten-kit/src/`, `04/` `examples/04_sexton/`. "Probe" is a run of the scratch copy on 2026-12-27.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | One path judges: `judge` keeps each act an edict in force forbids, on its actor, and never asks who that is; `answer` takes the penance. Being in force is a flag test in the entry's own `when` | `04/src/features/law/mod.rs:154`, `:198`; `04/assets/data/edicts/pit.json:4` |
| A2 | The director's edict is Rust that knows one ID, and nothing lifts it but a new run | `04/src/features/spiral/mod.rs:56`, `:181`, `:315`, `:368` |
| A3 | The storyteller draws one event a check, one check an hour, from at most 32; a cost may be 0. `spoil` waits for 46 of 12 points a day, so what else is paid for moves it | `kit/sim/storyteller.rs:58`, `:254`, `:629-663`; `04/assets/data/storytellers/spiral.json` |
| A4 | The Warden is told everything: his mind scores an offender's advert 1 at any distance to 1,600 px, seen or not | `04/assets/data/minds/warden.json` |
| A5 | A townsperson who crosses into the marks makes the act `heresy`, so they are confronted "for the rite" | `04/src/features/stages/mod.rs:258` |
| A6 | What a neighbour saw reaches a Warden within 120 px of them at their next look, wanting to or not: perception's share. It tells each act once, at that look, to whoever is there then, and never one it was told; `tell` passes on both, at any time | `04/assets/prefabs/person.json:32`; `kit/ai/acts.rs:739-764`, `:831`; probe |
| A7 | `tell` wants the act's number. The kit gives it in `Witnessed` and keeps it in records a game cannot read, so the game must keep it. An act nobody saw sends nothing, not even to who made it | `kit/ai/acts.rs:318`, `:831`, `:850`; `kit/ai/relations.rs:898` |
| A8 | A faction's entry makes its member hostile to one it holds under −25 by default. The Lychgate takes −6 a machine part, so the fifth, −30, crosses it, and the fourth, −24, does not. A game cannot set a holder's faction but by a new `Relations` | `kit/ai/relations.rs:64-69`, `:631`, `:920`; `04/assets/data/parish/parish.json:29` |
| A9 | His press runs the first advert of a thing with room and stock, and `use_advert` refuses one with a mind. So a theft is an object of its own, and a neighbour takes by his mind | `kit/ai/smart.rs:1781-1789`; `04/src/features/sexton/sleep.rs:87` |
| A10 | Nothing in the town can be struck: no prop has a `hurtbox`, and each blow and shot names `team.foe`, `team.player` and `team.thrall`. Nothing lies on the ground there either; salvage and grafts lie at the site | `04/assets/data/abilities/saw.json:8`; `04/assets/prefabs/slug.json:6`; `04/src/features/site/mod.rs:246` |
| A11 | Discord is the source and blight its picture: each world hour repaints `(discord − 0.15) × 120` cells, so one cell is 1/120 of discord, and a cell burned comes back unless discord falls with it | `04/src/features/blight/mod.rs:186-195`; `04/assets/data/parish/parish.json:44` |
| A12 | A purge's fire has nothing to answer to: the ground names no `material` and `blight.json` grants no tag. With both, `remove: blight` and a `handler` work, and the handler is given the cell or the body | `04/assets/tilesets/skeleton.json:5-9`; `04/assets/data/effects/blight.json`; probe |
| A13 | The town stays live while he is at the site, so only `spiral::pass` jumps its hours, and that runs on past a storyteller's stop. A purge that began inside a skip was over before a Censer had walked in, and two seeds then ran to 0.98 discord | `04/src/features/town/mod.rs:1-4`; `04/src/features/spiral/mod.rs:391`; probe |
| A14 | The spiral today cannot pass the roadmap's test: seed 1187 ends on day 11 idle and on day 20 with the engine fed by his hand each dawn, his own corruption ending both. With the lamps kept by a script and him idle it ends on day 12: what holds him is the hymn, −0.008 an hour, heard in the chapel alone | `04/assets/data/stats/engine.json`; probe |
| A15 | Nobody takes a dead one's post. Once the last cook is dead the whole town starves within three days: in 1 of 10 kept seeds ticked, and in 2 of 10 with the days skipped | `04/src/features/people/mod.rs:118`; probe |
| A16 | At the suite's own profile a ticked kept run of thirty days takes 144 s and an idle one 52 s; the suite takes 127 s today. With each day passed as the game's own skip they take about 30 s and under 1 s | `04/tests/game/ten_days.rs:82`; probe |
| A17 | The turned are a picture: no health, no sim, no behaviour. `watched` reads three crossings, so the fourth, `lost` at 0.97, does nothing | `04/assets/prefabs/turned.json`; `04/src/features/stages/mod.rs:121` |
| A18 | The Law page's tab, its signs, the eye's and the hand bell's are drawn and listed; `rail_shut` keeps the tab closed | `04/assets/ui/game/rail.json:197`; `04/src/features/rail/mod.rs:58`; `04/assets/manifest.json:575-615`, `:2240-2480` |
| A19 | One he is told of by witnessing has no teller in the notebook, which drops the kit's; the wording for a named one stands | `04/src/features/notebook/mod.rs:257`, `:334`, `:505` |
| A20 | The slab's card says a deed's hours, and not that two days burn 24 of the engine's tallow | `04/src/features/body/card.rs:1122-1168` |
| A21 | A faction gates a greeting and nothing more, and one heresy seen, −10, ends that one's greeting for good | `04/assets/prefabs/sexton.json` (`greet`); [roadmap](roadmap.md), its follow-ups of Step 9 |
| A22 | Pins that move with new data: `skeleton.rs` counts every data entry, `fuels.rs` holds the save's schema, `ten-days.json` reads the one edict, `stages.rs` holds the hymn's 0.008 and `ten_days.rs` holds ranges | `04/tests/game/skeleton.rs:322`; `04/tests/game/fuels.rs:427`; `04/scripts/ten-days.json:47`; `04/tests/game/stages.rs:64` |
| A23 | A mind cannot ask whether it sees an advert's owner: `threat` is the age of its one remembered threat, whoever that is. So what one Warden's look opens is open to every Warden | `kit/ai/mind.rs:1070` |
| A24 | `make_act` waits for the kit's next step, which finds the witnesses by where everyone stands then. The gate's road and the slab skip hours in the same call, so an act made there would find who stands about when they are over, and `left` nobody | `kit/ai/acts.rs:427-429`, `:504`; `04/src/features/trip/systems.rs:148-178`; `04/src/features/graft/slab.rs:319` |
| A25 | The notebook shows the annals' events alone. A witnessing of his marks the event that keeps the act, and an act with none, as a neighbour abroad would be, leaves him nothing to read or to tell of; an event with no cause is refused | `04/src/features/notebook/mod.rs:235-262`, `:445`; `04/src/features/annals/mod.rs:235`, `:277` |
| A26 | Who starves is charged 1 of health each 6 world hours for as long as the band holds, whether the food falls or stands still | `04/src/features/harm/systems.rs:52-80`; `04/assets/data/parish/parish.json:34` |
| A27 | A listener refuses an act it would have forgotten had it seen it: told to a Warden who keeps 48 hours, one of 49 is not heard | `kit/ai/acts.rs:632`, `:803` |
| A28 | A turned one keeps the `Townsperson` it was, so a hit that kills it is that neighbour's death in the annals; one despawned leaves none | `04/src/features/stages/mod.rs:326-342`; `04/src/features/annals/mod.rs:302` |
| A29 | The purge burns the idle town back on day 9, from 0.375 to 0.150, so what reads the last day's discord fails with it: `ten_days.rs`, 0.224 idle under 0.280 fed, and the script's 0.4. Read by the most of the ten days, 0.375 and 0.280, both tests hold, and at the hymn's −0.014 too. The rest of the suite does not notice the purge, and seven free edict events move only `director.rs` and `trip.rs` | `04/tests/game/ten_days.rs:148`, `:189`; `04/scripts/ten-days.json:68`; probe |
| A30 | The gate, the slab and the bed run once a frame, in `Update`; an act is witnessed and a death recorded in the fixed step, which a fast frame may not hold. The slab's deed is paid under its page, which holds the clock until `slab::begin` has said yes | `kit/foundation/phases.rs:135`; `04/src/features/trip/mod.rs:61`; `04/src/features/graft/mod.rs:124`; `04/src/features/graft/slab.rs:247`; `04/src/features/body/page.rs:443`; `04/src/features/town/mod.rs:216` |
| A31 | `trip_cross` reads each step which leg his place asks for, and drops it once he is off the gate | `04/src/features/trip/systems.rs:57-69` |
| A32 | The four forbidden skills' `heresy` is made by a cue rule, not by the game's Rust | `04/assets/data/cue_rules/skills.json:2` |
| A33 | A look past its memory's slots, 16 at most, pushes records out, and `sees` still says yes to who has none | `kit/ai/perception.rs:498`, `:556`, `:1476-1486`; probe |

## 2. Design

Every number is a first number and lives in data; Step 10 tunes what the thirty days need, and the owner plays the rest at 12a. No choice here constrains the engine or a format outside the game, so no decision is written.

**Where it lives.** `src/features/law/`: `mod` (an edict in force, `judge`, `answer`, the game's own acts), `watch` (a state seen is an act), `owned`, `search`, `stocks`, `report`, `prior`, `confession`, `eye`, `page`, `components` (what is saved). `src/features/purge/`: the call, the Censers, the fire's account. `src/features/stages/`: what each stage does.

### 2.1 Edicts, enacted and lifted (SX33)

An edict is a file: `name`, `act`, an optional narrower `when`, `counter`, `heresy`, `penance`, an optional `every`, the hours in which it is one offence, an optional `state`, the condition that makes whoever it holds of its doer, an optional `licence` `{ favour, hours }`, and its own `words` (`forbids`, `offence`, `seen`, `told`).

- **In force** is the game flag `edict.<id>`, asked by `law::in_force` for every entry alike; `pit.json` loses its flag test. `spiral::enact` reads `enact_<id>` and `repeal_<id>` from a firing's ID and looks the rest up in the data, so a ninth edict is an entry and two events, with no Rust. A run begins under none: `begin_run` clears each entry's flag.
- **The director's sixteen events** cost 0, but `enact_pit`, which keeps its 8, since the balance was measured with it. They fire by day alone, so no night's draw is theirs; by day each can hold `spoil` back an hour (A3), which `ten_days.rs`'s ranges allow.
- **Lifting** answers the edict's open offences without penance. What the law no longer forbids it forgets; heresy stays.
- **In the annals** each is a `Kind::Edict`, `edict.<id>` or `repeal.<id>`, its cause the district's discord then. The parish holds one sentence a kind of law event and the edict's own word goes in it, so a ninth reads right too.
- **For a script and a test:** the actions `enact` and `repeal` `{ "edict": "theft" }`, and a `law` probe: what is in force since when, and his offences, heresy, favour and licences.

| Edict | Forbids | The act, and who makes it | Enacted at | Lifted at | Heresy | Licence |
| --- | --- | --- | --- | --- | --- | --- |
| `theft` | Taking what is owned | `theft`: a use of its `take` | 0.11 | 0.08 | 1 | never |
| `damage` | Breaking what is owned | `damage`: a blow on it, an hour's as one | 0.13 | 0.10 | 1 | never |
| `curfew` | Being abroad from 23:00 to 05:00 | `abroad`: a state, every 4 hours | 0.16 | 0.12 | 1 | 1 favour, 12 h |
| `pit` | The forbidden powers | `heresy`: a use, as today | 0.20 | 0.14 | 2 | never |
| `marks` | Bearing corruption's marks in sight | `marks`: a state, every 12 hours | 0.21 | 0.16 | 1 | never |
| `dead` | Making a neighbour into a part of oneself | `desecration`: the slab, as the deed begins | 0.23 | 0.17 | 2 | 3 favour, 48 h |
| `gate` | Leaving by the gate | `left`: the trip out | 0.25 | 0.19 | 1 | 2 favour, 24 h |
| `machine` | More than three parts of six machine | `machine`: a state, every 24 hours | 0.26 | 0.20 | 1 | 3 favour, 72 h |

Discord rises about 0.018 a day in a kept town (0.114 at the end of day 3, 0.240 on day 10), so the law speaks about once a day from day 3 to day 11, and the purge is called at 0.28 (§2.9), on day 12 in most of the probe's runs. A purge leaves discord near 0.15, which lifts the last four, and they come back as it climbs. Penance: `pit`'s as today (mood −0.3, faith −0.25); the rest mood −0.1 and faith −0.1.

### 2.2 One path to a judgment (SX33, SX34)

- **`law::act`** makes each of the game's own acts and, when the Sexton is its actor, keeps it among his `Deeds` (what, when, of whom), at most 16, what an edict counts once in its `every` hours once here too. The forbidden skills' act stays their cue rule's (A32), and `skills_told`, which hears their use, notes the deed alone. An unseen act tells nobody (A7), and he knows what he did all the same: confession reads it.
- **A skip begins clean.** The kit finds an act's witnesses a step later, and the gate and the slab make one and skip hours in the same call (A24). So each skip asks `spiral::ready` before he or the clock moves: the gate before the driver and the road's supply, the bed, the stocks, and the slab in `slab_operate`, its deed paid and its page gone by then. It says no while an act waits, and while a purge burns, which it then has finished (§2.9). Both end in a fixed step, so it holds until one has run, however many frames that takes (A30). A script's `night` action asks nothing: a purge it jumps over ends by its own hour.
- **The gate takes him first** (A31). Once his supply covers the road and the day's site stands, `Trip` holds the leg, `left` is made, and `trip_cross` leaves that leg alone wherever he steps until the driver has it. So nobody is charged for a road not taken; a leg the driver refuses for good is a fault it logs, as today.
- **A state seen is an act** (`law_watch`, twice a second). For each living townsperson and the Sexton, and each edict in force with a `state` that holds of them: when someone's last look saw them, the act is made if the edict's `every` hours have passed since they last made it, or, where a Warden sees them, since it was last judged. It reaches all who see. `judge` keeps one offence of an edict in its `every` hours, by the acts' own times, whoever brought it. So a neighbour's look never uses up a Warden's, and one who walks in on the two makes no second offence. These acts move no opinion, since who stands there sees one every few hours. Abroad is neither asleep nor held in the stocks: the tag `state.asleep`, which `sleeping.json` grants, and `state.held` (§2.4), named here and granted from Step 3. His machine parts are a counter, `machine`.
- **The marks** have acts of their own, not `heresy` (A5): `crossed`, made once as a neighbour crosses into them, −10 as today and under no edict, and the state's, `marks`.
- **Judging** adds the edict's `heresy` to a standing counter on the actor beside today's `offence`. An offence is answered; heresy stands until the stocks or a confession takes it down. An act from before its edict came, by the annals' own hour, is not judged, however late it is told. An offence answered is kept until 240 hours after its act, as long as anyone can still tell of it (A27), so none is judged twice, whichever Warden hears it; the most kept goes from 16 to 256.

### 2.3 What is owned (SX60)

- **`owned { by }`** is the game's component on a prefab, `by` a faction of the parish or `parish`: the one Step 14d's props will carry. His prompt names the owner before he presses.
- **Three things are owned:** the engine; its `casks`, in the chapel; and `scrap` in the square, the menders', which is the item on the ground (A10). The last two have one advert, `take`, open to him alone until Step 14d gives a neighbour a want of it, with a stock that refills over days: a cask is 2 of the engine's tallow and 3 of supply to him, a piece of scrap 2 of supply. Both stand over 64 px from any other spot, so no press meant for the engine or a bench finds them.
- **A theft** is made as a use of `take` begins, by whoever holds the place (`law_owned` reads the reservations), so a neighbour's is the same act.
- **Damage** is made by whatever hits an owned thing, its `source` the actor. `owned` and `team.turned` (§2.6) join the filter of the six blows and the four shots. The engine has health it gets back at once: a blow costs it condition, 0.02 a point, and never ends it.
- **The dead:** a neighbour's body, `remains.known`, rendered into a graft is `desecration` at the deed's start, when those in the chapel can see it. Rendering one for the engine is his work, and no act.

### 2.4 Wardens (SX56)

- **Two**, the second starting by the chapel; both walk the lamps' beat. Neither knows more than he saw or was told: `relations` with 64 acts for 240 hours, as long as any teller keeps one (A27), and a memory of 16, the kit's most, for 4 seconds.
- **To act on an offender he must see him.** An offender has an offence unanswered, or 3 of heresy. `law.seen` stands on an offender while a Warden's look, at most 0.6 s old, holds him, and it opens `confront` and `arrest`. That look may be the other Warden's (A23), so `warden.json` scores either from 1 down to 0 at 260 px, his sight's reach and a little: the one who sees him takes him, and one across the town walks on.
- **To look for one** he goes where the law last knew him to be: `Sought { point, at, searched }`, saved, on the offender. A sight sets it to the point the Warden's own memory holds, never to where the offender is: one that memory has no room for (A33) leaves it as it was. A word sets it to the act's place. An invisible `seek` marker there scores 0.9, under an offender in sight (1) and over the beat (0.6). Once a Warden has stood there 2.5 s it is searched, and he goes back to his beat with the offence still open. A new sight or word sets it anew. The place is the law's, not one Warden's: whoever sets out for it rings his hand bell (a `sound` step in `seek.json`, the `bell` the game has), and it may be the one who saw nothing.
- **An arrest** takes a confrontation's place at 3 of heresy: the act `arrested`, in the annals a `confrontation` of that detail. All open offences are answered, the stocks their only penance, heresy falls by 3 and to 2 at most, so nobody steps out of the stocks into them, and it is the stocks for 6 hours, in the square. Nobody confronts or arrests one who is held. A status, `held`, keeps hunger and tiredness still, so a missed 19:00 meal starves nobody. And the law feeds who it holds: food under 0.15 is lifted to it as they are taken, out of the starving band and its charge (A26).
- **He** is stood there and the hours pass as his sleep does, by `spiral::pass`, with no wake. **A neighbour** walks there and stands (`stand.json`): `held` takes a new stat of theirs, `free`, to 0, by which their mind weighs everything but the stocks.
- **It is over after.** Each townsperson who thinks ill of whoever stood there thinks 5 better of them.

### 2.5 Reports, lies and stances (SX35)

- **What each remembers.** A neighbour 8 acts for 24 hours; the law, the Prior and he 64 for 240. The game keeps each act's number, name, actor and hour beside them (`Known`), since the kit's records are closed to it (A7). Row 71.
- **Sharing stays among neighbours**: `team.law` leaves the townsfolk's share. The law hears only what someone comes to say.
- **Who tells.** Each faction has a `report` opinion: the Lychgate 0, the Hearth −10, the Stokehold −20. One who knows of an act that an edict in force forbids, made since it came and not judged yet, and holds its actor at or under that, is bound to tell: they walk to a Warden, over their work and under a need, and `tell` it. So a rite seen, −10, is told by the Lychgate and the Hearth, and a Stokehold hand keeps quiet until the second.
- **Who lies.** The kit's `factions`, one entry each, set as a neighbour's name is rolled: with the default band a devout neighbour is hostile to him at his fifth part (A8). A hostile one with nothing true to say makes something up, `heresy` or, with no edict on that, `theft`, at most once a day, at the place they last saw him. A Warden cannot tell. The notebook names who told, so he can.
- **What he learns of is an entry** (A25). As he sees or is told of another's act that an edict in force names, `law::note` records it: `Kind::Act`, theirs, private, its cause the edict's own event. One a person and act in 24 hours, and none for `marks`, whose stage has its entry already.
- **He tells** from there. An entry about someone whose act he knows of, which an edict in force forbids and the law has not judged, has a deed, `Tell the law`, given while the law is near (`law::near`: a Warden or the Prior within 120 px who sees him), and otherwise the reason. It tells the newest he knows of. The Prior carries it on (§2.8). An act he told that is judged after is 1 favour, by its number, whoever carried it the last of the way. His own lies wait for talk (Q2).
- **An opinion comes back** by what he does, once a day for each who sees it: `comforted` +10 (§2.6), `prayed` +2, `served` (the engine fed or mended by him) +2.

### 2.6 Each stage's behaviour, and the early cure (SX31)

| Stage | What they do | What ends it |
| --- | --- | --- |
| Whispers | Mutter, now and then: a mark over the head, which he can make out within 120 px, and the look makes the notebook's entry. Until now whispers showed on nobody (`notebook::stands_seen`). Mood sinks, as today | `absolved`: −0.2 of corruption |
| Marks | Shows, works less, and the law has an edict for it | The Censers' fire, or the turn |
| Turned | Wanders nowhere, and taints whoever stands within 40 px, as blight does. Has 2 health, and he may strike them down: a turned one is no neighbour, and no edict names it | His arm, or the fire |
| Lost | The first night at least 48 hours after the turn they go out by the gate, and discord loses its daily 0.03 for them. The next site he visits has one more demon for each, three at most, and its body is theirs | His arm |

- **`absolved`** is an effect `stage.marks` and `team.turned` block, on him or a neighbour. He gives it by hand, `Pray with` them, to a neighbour who whispers, for 0.25 of his faith; the Prior gives it to him (§2.8).
- **An empty post is filled.** At each dawn, when a post holds under half the share of the fullest, one from the fullest takes it (`people::even`; A15). Newcomers and the Prior's own appointments are Step 15's.

### 2.7 The law's eye, the Law page, favour (SX35)

- **The eye** ([ui.md](../../../examples/04_sexton/tools/ui.md)'s row). A mark at the head of the HUD's column: dim green, he stands in the light; bright green, someone he can see sees him; red, an offence of his was seen, or, with the hand bell's sign, he is sought. And an eye over each one he can see who sees him, red over one who saw an offence. He is never shown a look he could not know of: one out of his own sight has no eye, and the mark does not count them.
- **The Law page** is the notebook's fourth, on L and the rail's shut tab. An entry an edict, those in force first: what it forbids, since when and why, from the annals' own causes, its penance, its licence and what that costs. Over them what the law holds against him, in words, and his favour, a number, since it is spent.
- **A licence** is bought there with the law near, as he tells. It is held in hours (`Licences`, saved, each with its start and its end until 240 hours after) and while it runs the watch makes no act of its state, and what its holder did under that edict then is not judged, however late it is told. It answers nothing already judged, stops no arrest and no fire, and four edicts sell none.
- **The slab's card** says what the engine will burn while he lies there and whether what it holds will last (A20): the decision that follow-up left here is to say so and let him choose.

### 2.8 The Prior and confession (SX36)

- **The Prior** stands by the engine from 05:00 to 20:00, and is not there after: the same body, stood outside the map with nothing in its sight, since a despawn would take what he saw with it. He has a Warden's sight and a team of his own, `team.prior`, so his look judges nobody. What he saw or was told he tells the next Warden within 120 px of him, by `tell` and his `Known`; the share would be over at his next look (A6). He is not one of the fifteen.
- **Confession** opens at his press: an entry for each of his deeds that some edict names, in force or not, and not yet confessed. Each has what he did, the penance (the edict's own), and two deeds, confess and hold back.
- **Confessed**: he pays the edict's penance. Where the law had judged it, the offence is answered and its heresy comes off, never under 0. Where it had not, nothing comes off, and `judge` passes over a later report of it, known by the act and its time, within its edict's `every` or a step. A confessed deed is kept for that apart from the sixteen, saved, for 240 hours. The Prior tells nobody.
- **Held back**: nothing, unless the law or he himself knows of it. Then he says so, it is 1 heresy more, and there is no absolution that day. The Sexton is not told beforehand which are known: that is the choice.
- **Absolution** comes once no sin is left unanswered: the whispers' cure. Once a day.

### 2.9 Censers and the purge (SX32, SX33)

- **Called, then come.** The storyteller's `purge` (by day, discord 0.28 or more, cost 20, cooldown 4 days, not while one is called) only calls it, for the next seven in the morning. Three Censers come in by the gate then, or at the first moment after it outside a skip and before 17:00, and else the morning after; he may be at the site by then. So a skip never has to stop for it, on the road, on the slab or in the stocks (A13), and he always has a night to make ready: hide his marks, confess, pray with who whispers.
- **They walk.** An invisible `brand` stands on each blighted patch, with the advert `cense`; a turned one carries the same, and so does a marked one whom the law or a Censer has seen that day. A Censer takes the best by distance, goes, and lights a fire of 44 px for 1.6 s (`stimulus.cense`).
- **What it burns**, each an interaction in data with the one handler `cense`:
  - Blight: the cell goes, and 1/120 of discord with it.
  - The turned: 1 of their 2 health a half second.
  - The marked, neighbour or Sexton: 0.5 health and 0.05 of corruption a half second, three times at most, once a day. It hurts, and it can take someone back to whispers. It can kill a neighbour and never him: `cense_burns_him` leaves the hurt to the handler, which stops at 0.5 of health and burns his corruption alone.
- **It ends** when nothing is left to burn, or at 20:00, and they go. Over the probe's 61 purges it took 31 to 100 game seconds, eight hours of the town's at most, and took discord from 0.31–0.78 to 0.14–0.15.
- **A skip finishes it.** Nobody walks in the hours the road, the bed, the slab or the stocks take. So `spiral::ready` (§2.2) has what is left burned at once by the same measure: each cell with its discord, and the fire's own hits on each turned one and each marked neighbour seen that day (A28). The next fixed step records the deaths and closes the account, and only then is it ready. It spares him, who got away. In the probe 7 cells burned and 15 were settled, discord 0.34 to 0.15, and the next hour painted none back.
- **Its own three** it knows by entity, so its end never puts away the pair at the site.
- **Its account.** `Kind::Purge`, `purge.called` with discord as its cause and `purge.ended` with what burned, counted by the handler from the reaction the kit hands it (Step 11). Each death by that fire names the purge as its cause, so the notebook's causes run from a neighbour's death through the purge to the district. The game keeps no `KitExplain`: the handler has all it needs.
- **Outside**, one site in three, by a draw of the day, has two Censers who hunt its demons with the same fire, and who come for him if he bears the marks and they see him. They are spawned as he arrives, not generated, so an old site reproduces.
- **Saved**: the call, the purge's account, the Censers and the brands. A load goes on with it, and a new run begins with none.

### 2.10 Thirty days

- **The arms** are `ten_days.rs`'s: idle in the square; and kept, the engine fed by his own hand each dawn. The kept arm passes each day from there to 20:00 by `spiral::pass`, stopped at the seven a purge is due and ticked only while it burns, so it costs about 30 s (A16). The idle arm is skips straight through, under 1 s: in those the law does nothing, and a purge is called and never begins, its mornings all skipped, so what ends it is the spiral alone.
- **Two numbers move**: the hymn, −0.008 to −0.014 an hour; and the purge's own.

| Probe: ten parish seeds, those numbers, two Wardens, the purge called at 0.28 and due at seven, a skip finishing it, the posts filled | Lives thirty days | His corruption then | Most discord at a dusk | Dead of 15 |
| --- | --- | --- | --- | --- |
| Kept, days ticked | 10 of 10 | 0.07–0.46 | 0.62 | 3–6 |
| Kept, days skipped | 10 of 10 | 0.07–0.19 | 0.42 | 6–9 |
| Idle, days skipped straight through | 0 of 10, all on day 12 | — | — | 0 |

Called at 0.30, one ticked town of the ten ended on day 30; called at 0.26, all twenty kept ones live too. Seven of the edicts' free events change none of it. A run has three or four purges, and every death here is by their fire: none starved, as two skipped towns did with the posts left empty (A15). Before the purge waited for its morning, one Warden kept the town as well as two, and ticked the idle one ended on day 12 too. The first stage falls on day 6 of an idle run and the first silence on day 5 where there is one, inside `ten_days.rs`'s ranges. The probe's law and purge are this plan's without the sight on the marked, the arrests, the reports, the cure and the lost: the last two take corruption out of the town, the others move people about, and Step 10 measures it all again.

### 2.11 What can go wrong

- **The law as a wall of punishment**, the concept's riskiest question. Every edict is announced with its reason, each cost has something that takes it back, and nothing here ends a run. 12a judges it.
- **A crowd of reports.** One walk tells all a neighbour knows, and an act once judged binds no one to tell it.
- **Two Wardens on one offender.** `confront` has one place, and only one within 260 px takes it; the marker has one place too.
- **An arrest in a bad moment.** It waits, as his sleep does, for gameplay on top and no change running.
- **A neighbour held at a meal, or as the Censers come.** `held` keeps hunger still, and a held one can be burned: the stocks are in the square.
- **An edict's flicker**, enacted and lifted in turn. Each has a gap of at least 0.03 between the two, over a day of drift.
- **A purge that finds nobody and nothing**, as when he burned the blight's cause himself: it ends at once and says so.
- **The fire on him by surprise.** Only with the marks, only when seen, and the night's warning names it.
- **Old saves.** `SaveGame::SCHEMA` goes to 11 at Step 1, once for all the step saves.

### 2.12 Where this plan differs from the roadmap

- **The purge is called and comes in the morning**, not at the firing: A13, and a warning is worth more than a surprise.
- **The thirty days are passed as skips** in the suite and ticked on ten seeds as evidence.
- **Two follow-ups are met by game Rust**: `Known` (row 71) and `people::even`.
- **The lost leave the town** instead of hunting in it, since the townsfolk have no bodies until 14d.
- **Reporting has a deed on the notebook's page**, which ui.md's table did not have: Step 4 adds the row, for the owner to see with the screen.

## 3. Steps

Every code step's done-when also holds `cargo fmt --all -- --check`, `just check`, `just repo-check` and `cargo test --locked -p example-04-sexton` → exit 0; `just check` runs by `just capped`. `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`; its `run` and `render` need the GPU and a display. `GAME <names>` is `cargo test --locked -p example-04-sexton --test game -- --exact <names>`, with as many `ok` as it names. `SCRIPTS` is `CLI run --script scripts/<name>.json` → exit 0 for `day`, `walk`, `notebook`, `menus`, `sortie`, `graft`, `fight` and `ten-days`, each as `HEAD` has it but for one the step lists. Before each step `just preflight docs/plans/sexton/law.md --step N`; a pin only the step forces joins it, with its reason. A mechanism marked "Off:" is switched off once, by hand, to see its test fail, and put back; the evidence row says which. Logs go under `target/sexton/law/logs/`. Each step that saves something new holds it through a save and a load in one of its tests.

### Step 1: Eight edicts, enacted and lifted

- **Files:** as listed for Step 1.
- **Change:** this plan's `status: in progress`; §2.1 and §2.2 but his `Deeds`. The `Edict` fields and their load check (a `state` with `every` over 0, a `licence` with both over 0, the act an entry); `law::in_force`; `enact` and `repeal` by a firing's ID, the lifting's answers; the sixteen events; `watch.rs`; `state.asleep`; the counter `machine`; the marks' own act; the heresy counter; the notebook's sentences; what a Warden says at a confrontation, which today is of the rite and has to fit any edict; the two actions and the `law` probe, by which `ten-days.json` reads the edict; the schema. `theft`, `damage`, `dead` and `gate` stand as files and wait for Step 2's acts. Tests in the new `tests/game/edicts.rs`:
  - `the_director_enacts_and_lifts_each_of_the_eight`: with discord set past each threshold and back, by day, each once and in the annals with its cause. Off: the lifting; the day.
  - `a_ninth_edict_is_a_file`: `fixtures/edict.json` and its act, a state no Rust names, enacted by the action, judged, and worded in the notebook.
  - `one_act_is_judged_the_same_for_him_and_a_neighbour`: each bears the marks in one Warden's sight, and each has the same offence, heresy and penance. Off: a branch that spares him.
  - `a_state_seen_is_an_act_once_in_its_hours`: abroad at 23:30, seen by a neighbour and then a Warden, and the other way round, the first still there: one offence and 1 of heresy each time, and still once the neighbour's own act is told to that Warden, after his look and before it; again after four hours; never asleep, never unseen. Off: the judged clock; `judge`'s one in its hours; the tag.
  - `a_run_begins_under_no_edict_and_a_lifted_one_forgets`: and a new one judges nothing from the hour before it, told after. Off: `begin_run`'s clearing; the lifting's answers; the edict's hour.
- **Done-when:** `GAME` with the five, each after `edicts::` → `5 passed`; `GAME ten_days::ten_idle_days_turn_the_spiral ten_days::feeding_the_engine_each_day_holds_the_district` → `2 passed`; `CLI check` → exit 0; `SCRIPTS`.
- **Commit:** `feat(sexton): eight edicts as data, enacted and lifted by the director`
- **Moves:** `SaveGame::SCHEMA` 10 to 11; `skeleton.rs`'s lists; `fuels.rs`'s schema; `law.rs`, `director.rs`, `notebook.rs`, `stages.rs` and `trip.rs` by the edict's flag, its event's ID and the marks' act; `ten-days.json`'s one line.

### Step 2: What is owned, and four new acts

- **Files:** as listed for Step 2.
- **Change:** §2.3 and `Deeds`: the component, `law_owned`, the two objects, the engine's hurtbox and health, the ten filters, `desecration` at `slab::begin`, `left` in `trip_depart` as the gate takes him, the leg held in `Trip`, the four forbidden skills' deeds by their use, `spiral::ready` in the three callers of a skip there are, the prompt's owner. Tests in the new `tests/game/owned.rs`:
  - `a_theft_seen_is_judged_and_one_unseen_is_not`: a cask with a Warden 100 px off, and one with him out of sight, and dark between; the engine is 2 poorer both times. Off: the act; the Warden's sight.
  - `a_blow_on_what_is_owned_is_damage_by_whoever_struck_it`: his saw and a shot on the engine, its condition down, the engine whole after fifty. Off: the health given back.
  - `a_neighbours_graft_and_the_gate_are_acts_an_edict_names`: the slab with a known body and with a stranger's; the trip out and not the way back; each seen by who stood by as it began, before an hour has passed; he steps back off the gate in the step between and goes all the same; short of supply no act. Off: `spiral::ready`; the held leg.
  - `what_he_did_is_kept_whoever_saw`: five deeds unseen, through a save; the seventeenth pushes out the first; ten blows in an hour are one; a forbidden skill used once is one deed and one act.
- **Done-when:** `GAME` with the four, each after `owned::` → `4 passed`; `CLI check` → exit 0; `SCRIPTS`.
- **Commit:** `feat(sexton): what is owned, and theft, damage, the dead and the gate`
- **Moves:** `skeleton.rs`'s lists; what a shot stops at in the town.

### Step 3: Wardens who look, arrest and hold

- **Files:** as listed for Step 3.
- **Change:** §2.4, from the start's `search.rs`, with `Sought` saved, its marker made again after a load, and an offender in the dark by the rule Step 8a gave all sight; the stocks ask `spiral::ready`. Tests in `law.rs` and the new `stocks.rs`:
  - `with_no_sight_and_no_word_he_walks_his_beat`: an offender in the dark within 260 px of the beat, never seen and no place told, for 3,000 frames. Off: `law.seen` on the advert, by which he is taken.
  - `he_looks_where_he_last_saw_him_and_not_where_he_stands`: fled to four places 300 px and more from the last look; the marker within 8 px of that look; searched once, then the beat, the offence still open; and one seen but not remembered, the memory at one slot and a neighbour beside him, whose place stays what it was as he moves. Off: the memory's point, the body's own in its place.
  - `a_word_sends_him_to_the_place_of_the_act`.
  - `the_one_who_sees_him_takes_him_and_the_other_comes_when_called`: an offender over 260 px from the beat, seen by a Warden whose mind is taken off: the other walks on while that look lasts, and comes to the marker once it is lost. Off: the 260 px, by which he comes at once.
  - `stocks::three_of_heresy_is_six_hours_in_the_stocks`: him, the clock 6 hours on, his offences answered, heresy from 7 to 2, his food as it was, and not taken again as he steps out; and starving, 5 hours into a charge, unhurt and at 0.15. Off: `held`; the feeding; the 2 at most.
  - `stocks::a_neighbour_walks_to_the_stocks_and_nothing_else`: from the refectory, through a meal and past 23:00 with no offence for it, and to work after. Off: `free`; the curfew's `state.held`.
  - `stocks::who_stood_there_is_thought_the_better_of`.
- **Done-when:** `GAME` with the seven, the first four after `law::` → `7 passed`; `CLI check` → exit 0; `SCRIPTS`.
- **Commit:** `feat(sexton): wardens look where he was last seen, arrest and hold`
- **Moves:** `law.rs`'s confrontations by the search; a second Warden in the town, so `notebook.rs` by who walks where.

### Step 4: Reports, lies and stances

- **Files:** as listed for Step 4.
- **Change:** §2.5: `Known`, the walk and its telling, the lie, the three `factions` entries set as a name is rolled with the prefab's own `acts` and `keep`, the share without `team.law`, the notebook's teller and its deed, favour's counter, the three kind acts. `tools/ui.md` gains the row for the notebook's `Tell the law`. Row 71, `worked around`: a holder's records of acts cannot be read by a game, so it keeps each act's number itself (`law::report`, its lines counted); the smallest change is a public read of `Relations`' records; Step 28a. Tests in the new `tests/game/report.rs`:
  - `a_reported_neighbour_is_confronted_within_a_day`: a neighbour abroad at night, seen by him alone: the entry it makes, and its deed pressed with a Warden by; then the same told by a neighbour who saw. Off: the entry; the telling's place.
  - `who_tells_is_by_what_their_faction_thinks`: one rite seen by one of each. Off: the faction's number.
  - `a_devout_neighbour_lies_at_his_fifth_part_and_the_law_believes`: not at the fourth; once a day; the notebook names them once he is confronted. Off: the once.
  - `the_law_hears_nothing_from_standing_near`. Off: the share, put back.
  - `he_tells_with_the_law_near_and_is_favoured_once_it_judges`: the reasons it is refused; a second telling of one act gives nothing, nor one to the other Warden once twenty more offences are answered; one of 100 hours ago is heard. Off: the law's 240 hours; the answered kept as long.
  - `what_he_does_wins_an_opinion_back_once_a_day`.
  - `fit::the_notebook_fits_with_its_deed`, at the five sizes of page and words.
- **Done-when:** `GAME` with the seven, the first six after `report::` → `7 passed`; `CLI check` → exit 0; `SCRIPTS`; `rg -q '^\| 71 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0; `CLI render --screen notebook -o target/tungsten/review/law/notebook.png` → exit 0, looked at.
- **Commit:** `feat(sexton): neighbours tell the law what they saw, or make it up`
- **Moves:** how the law hears; `graft.rs`'s factions by their stance.

### Step 5: Each stage's behaviour, and the early cure

- **Files:** as listed for Step 5.
- **Change:** §2.6: the mutter, `tainting`, the turned one's body, the night the lost go and what the site makes of them, `absolved`, `Pray with`, `people::even` at the dawn's reckoning. Tests:
  - `stages::whispers_are_cured_and_marks_are_not`: him and a neighbour. Off: `blocked_by`.
  - `stages::he_prays_with_who_whispers_for_his_own_faith`: refused without it, and offered to nobody else. Off: its price.
  - `notebook::a_mutter_he_sees_tells_him_who_whispers`: near, and not across the square. Off: the 120 px.
  - `stages::the_turned_taint_who_stands_near_and_fall_to_his_arm`: no offence for it under all eight edicts. Off: the taint.
  - `stages::the_lost_go_by_night_and_are_met_outside`: ticked and by a skip; the site one demon more, its body named; through a save. Off: the 48 hours.
  - `people::an_empty_post_is_filled_from_the_fullest_at_dawn`: five cooks dead and one left. Off: the filling.
- **Done-when:** `GAME` with the six → `6 passed`; `GAME ten_days::ten_idle_days_turn_the_spiral ten_days::feeding_the_engine_each_day_holds_the_district` → `2 passed`; `CLI check` → exit 0; `SCRIPTS`.
- **Commit:** `feat(sexton): what each stage does, and the early cure`
- **Moves:** the ten days' history, by a turned one's nearness, within its ranges; `notebook.rs`'s rule that whispers show on nobody.

### Step 6: The law's eye

- **Files:** as listed for Step 6.
- **Change:** §2.7's eye: `law::eye` reads who sees him and what he can know of it, the mark at the head of `hud::marks`, the eye over a head on `struck`'s way of standing a thing there. Tests in the new `tests/game/eye.rs`:
  - `the_mark_says_light_then_seen_then_sought`: in the dark none, under a lamp, before a neighbour, an offence seen, and sought with nobody near. Off: each step of it.
  - `an_eye_stands_over_who_sees_him_and_goes_when_they_do_not`: red over the one who saw the rite; none once he is sought. Off: the red.
  - `a_look_he_cannot_see_is_not_shown`: a Warden in the dark beyond his sight. Off: his own sight.
  - `fit::the_laws_mark_fits_with_its_words`, at the five sizes.
- **Done-when:** `GAME` with the four, the first three after `eye::` → `4 passed`; `CLI check` → exit 0; `SCRIPTS`; `CLI run --script` on a script kept under `target/sexton/law/`, him walking from the dark past a lamp and a Warden, captured every third frame to `target/tungsten/review/law/eye/` → exit 0, the loop looked at.
- **Commit:** `feat(sexton): the law's eye, on him and over whoever sees him`
- **Moves:** `hud.rs`'s column by a mark at its head.

### Step 7: The Law page, favour and licences

- **Files:** as listed for Step 7.
- **Change:** §2.7's page, on the skills page's model: `law.json` with the rail's include, `law/page.rs`, the fourth of `PAGES`, `law` on L and the Controls page, the HUD's sign opened, `Licences` and `judge`'s pass over them, the slab's card. Tests in the new `tests/game/law_page.rs`:
  - `the_page_lists_the_eight_with_what_is_in_force_and_why`. Off: the order.
  - `what_the_law_holds_against_him_is_words_and_his_favour_a_number`.
  - `a_licence_lets_him_by_until_it_ends`: the gate under `gate`, unjudged, and told of after the licence ended, unjudged still; taken again an hour later, judged; through a save. Off: the pass; the end.
  - `a_licence_stops_no_arrest_and_four_edicts_sell_none`.
  - `a_licence_is_bought_with_the_law_near_and_refused_with_its_reason`: too little favour, nobody near, one held already.
  - `the_slabs_card_says_what_the_engine_burns_while_he_lies`: enough, and not. Off: the engine's own store.
  - `the_rail_turns_through_his_four_pages_by_keys_and_pad`.
  - `fit::the_law_page_fits_with_each_edict_on_its_glass`, at the five sizes.
- **Done-when:** `GAME` with the eight, the first seven after `law_page::` → `8 passed`; `CLI check` → exit 0; `SCRIPTS`; `CLI render --screen law -o target/tungsten/review/law/page.png` → exit 0, looked at.
- **Commit:** `feat(sexton): the law's page, favour and the licences it buys`
- **Moves:** `body.rs`, `screens.rs` and `skill_page.rs` by the rail's fourth name; `hud.rs` by its sign.

### Step 8: The Prior and confession

- **Files:** as listed for Step 8.
- **Change:** §2.8: the prefab, there by the hour, his sight and what he carries on; `law::near` counts him in, and the Sexton's `see` lists him; `confession.json`, the notebook's page without its rail; the list, the two deeds, the absolution. Tests in the new `tests/game/confession.rs`:
  - `the_prior_stands_from_five_to_twenty_and_the_law_hears_him`: at 04:59, 05:01, 20:01, and through a skip; a rite he alone sees, told the next morning, and a neighbour's he is told of, each judged once a Warden comes near and not before. Off: his telling; `team.law` on him.
  - `a_sin_confessed_costs_its_penance_and_is_answered`: one the law had, its heresy off; one it had not, nothing off, and a neighbour's report of it, seventeen deeds and a load later, judged by nobody. Off: the heresy taken off; the passing over.
  - `a_sin_held_back_costs_only_if_the_law_knows`: and nothing on the page says which. Off: the test of what is known, the law's and the Prior's own.
  - `the_whispers_are_absolved_once_a_day_and_the_marks_never`.
  - `keys_and_pad_reach_each_sin_and_both_its_deeds`.
  - `fit::confession_fits_with_sixteen_sins`, at the five sizes.
- **Done-when:** `GAME` with the six, the first five after `confession::` → `6 passed`; `CLI check` → exit 0; `SCRIPTS`; `CLI render --screen confession -o target/tungsten/review/law/confession.png` → exit 0, looked at.
- **Commit:** `feat(sexton): confession, and a sin held back`
- **Moves:** `skeleton.rs`'s lists; `screens.rs` by one screen.

### Step 9: Censers and the purge

- **Files:** as listed for Step 9.
- **Change:** §2.9, from the start's `purge/mod.rs` and its data, with the marked by sight, the once a day, the account, the save and the outside, which the start has not; its `settle` is there, but despawns the turned. The chemistry goes in by `KitPlugins::set().with(…)` with its handler. The hymn stays at −0.008 here. `ten_days.rs` reads the most discord of its ten days in place of the last, its numbers as they are, and `ten-days.json` asks over 0.35 as he wakes on day 9 and under 0.3 on day 11 in place of its 0.4 (A29). Tests in the new `tests/game/purge.rs`:
  - `a_purge_is_called_by_day_and_comes_at_seven`: called at noon and nobody till seven, with him at the site; a skip from the call to 14:00 the next day, and they come then; to 18:00, and they come the morning after; one call while one is called. Off: the hour.
  - `a_purge_burns_corruption_back_and_the_notebook_says_why`: discord 0.34, blight, two turned; discord under 0.2 after, no blighted cell left at the next hour; a death's causes read through the purge to the district. Off: discord's fall with a cell, which paints them back; the fire's name on a death.
  - `the_fire_takes_the_marked_it_sees_once_a_day_and_him_too`: a neighbour in the square and one abed in the dark; him, 1.5 of health and 0.15 of corruption, and from 0.5 of health alive, in the town and at the site. Off: the sight; the once; the stop.
  - `a_skip_finishes_a_purge_that_burns`: the gate taken, and a deed begun from the slab's page, with cells left, one turned and one marked and seen: no cell and no turned one after, discord lower by the cells' share, the account closed, him unburned, and the turned one's death at the hour he left, the purge its cause, read after a load. Off: `ready`'s half of it.
  - `a_purge_saved_goes_on_and_one_with_nothing_to_burn_ends`.
  - `censers_outside_burn_its_demons_and_come_for_the_marked`: a day that has them and one that has not; an old site reproduces; a purge ending in the town leaves the pair outside. Off: the purge's own three.
- **Done-when:** `GAME` with the six, each after `purge::` → `6 passed`; `CLI check` → exit 0; `SCRIPTS`.
- **Commit:** `feat(sexton): censers come at the director's call and burn it back`
- **Moves:** `annals.rs` by a kind; `blight.rs` by the ground's material; `skeleton.rs`'s lists; what `ten_days.rs` and `ten-days.json` read of discord. A run past day 9 on any seed.

### Step 10: Thirty days, the demo and the words

- **Files:** as listed for Step 10.
- **Change:** §2.10: the hymn's number and, where the thirty days ask, the purge's, within §6's bounds; the new `tests/game/thirty_days.rs`; `stages.rs`'s 0.008; `scripts/purge.json`: an edict enacted, his marks seen and judged, a purge called and come at seven, what it burned read in the notebook, with asserts on the `law` probe and the annals; captured as two loops (the Warden's confrontation, the fire) and stills of the eye, the Law page, Confession and the causes; the README's list; `ui.md`'s three rows marked as landed.
  - `idle_the_spiral_ends_the_run`: by day 30, his own corruption the cause, and no confrontation, arrest or end of a purge in the annals.
  - `with_the_lamps_kept_he_lives`: thirty days, his corruption under 0.75, discord under 0.6 at each dusk, and a third of the town or more alive.
  - Evidence, not a test: ten parish seeds (1187 and 1–9), kept with the days ticked and idle by skips, in release, by `sweep/run2.py` or its like from a copy of the game a seed. The kept arm lives in nine or more and the idle one in none.
- **Done-when:** `GAME thirty_days::idle_the_spiral_ends_the_run thirty_days::with_the_lamps_kept_he_lives` → `2 passed`; `cargo test --locked -p example-04-sexton --test game -- ten_days stages` → exit 0; the ten seeds' table in the evidence row; `CLI check` → exit 0; `CLI run --script scripts/purge.json` → exit 0; `SCRIPTS`; its captures under `target/tungsten/review/law/` looked at one by one and linked; `rg -q 'scripts/purge.json' examples/04_sexton/README.md` → exit 0.
- **Commit:** `feat(sexton): thirty days end by the spiral, or are kept`
- **Moves:** the hymn, −0.008 to −0.014 an hour; `ten-days.json`'s stages and its turned one by day 11, 9 and 1 before it and 2 and none after in the probe.

### Step 11: Close

- **Files:** this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `docs/known-issues.md` (follow-ups only).
- **Change:** the whole of the checks and the demo; the roadmap's evidence row, Step 12 marked landed, row 71's commit, and its follow-ups that this step met taken out: the slab's tallow, what a faction does, what the law reads, a purge's fire; this plan's own follow-ups moved there or to known issues; the plan and its citations deleted; the Now line on 12a, the owner's play check.
- **Done-when:** `just capped just check` → exit 0; `cargo test --locked -p example-04-sexton` → exit 0; `just smoke` → exit 0; `CLI check` → exit 0; `CLI run --script scripts/purge.json` → exit 0; `SCRIPTS`; `cargo build --locked --release -p example-04-sexton` → exit 0; `just repo-check` → exit 0; `rg -q 'sexton/law\.md' ROADMAP.md docs examples; test $? -eq 1` → exit 0.
- **Commit:** `docs: close law, sexton step 12 landed`
- **Ends with:** the commits, the evidence, what the owner should try, the review folder and the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | How many Wardens? | Two. Ten seeds live with one as with two, and one leaves half the town unwatched. |
| Q2 | Does he lie to the law, and does anyone find a lie out? | Not here: both want talk (Step 15). A neighbour's lie costs him as the truth would, and the notebook names the liar. |
| Q3 | May he strike down a turned one, and does the law mind? | He may, and it does not: the Censers would burn them. The body is a neighbour's, so the `dead` edict still guards it. |
| Q4 | Does a called purge say when it comes? | Yes: he is told it is called, and that they come at seven. |
| Q5 | Is favour ever lost? | Only spent. A telling the law had already is worth nothing. |
| Q6 | What does the Prior do with what he hears? | Nothing: he keeps it. A venal one is Step 15's. |
| Q7 | Does an old save load? | No: the schema refuses it, as at Steps 9 and 10. |

## 5. Invariants

- **May move:** the game's own pins, each by the step that names it under Moves, its new value in the evidence log: `skeleton.rs`'s lists, `SaveGame::SCHEMA` (once, Step 1), `ten-days.json`, the hymn (Step 10), what `ten_days.rs` reads (Step 9), the HUD column's first mark, the rail's fourth name.
- **Must not move:** anything under `crates/`, `api/`, `templates/` or `docs/` but the roadmap and known issues; `src/shell/`; `tools/` but `ui.md`; the site generator's version and what an old site reproduces; `ten_days.rs`'s ranges; the dark's curve; `dark.rs`'s rule of who sees whom; the two lines of content: no sexual violence, and no child anywhere in this step.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and continue with steps that don't depend on it. Each of Steps 2 to 5 needs the one before it; Step 6 needs 3; Step 7 needs 4; Steps 8 and 9 need 5; Step 10 needs every step before it. Step 11 closes only when all ten landed: with one skipped this plan stays, its status in progress, the Now line says which steps are left, and the report names them.
- `ten_days.rs` leaves its ranges in a step before the tenth: the spiral was moved by something meant to leave it alone. Find which event or status did it; do not tune.
- The thirty days fail at Step 10 on the parish's seed, or on two or more of the ten: tune the hymn between −0.010 and −0.018, the purge's threshold between 0.26 and 0.32 and its cooldown between 3 and 5 days, and nothing else, for three sweeps at most. If none passes, keep the last landed numbers, record the table, and stop for the owner: the design is wrong, not the number.
- A mechanism needs a kit or engine change to work at all: work around it in the game with a forced-change row (72 on), or, where that takes over 150 lines, skip the step and say so.
- The suite passes 200 s at its own profile: move the kept arm's purges to a shorter town day first; never drop an arm.

## 7. Critique

**Round 1:** gpt-6.3-astra at xhigh, `--repo`, 2026-12-27, over the draft at `c775e21f`. Footer: context 872000, output cap 2000, 216.1 s, tokens in 1011618 (cached 939520), out 7924 (reasoning 1636), 16 commands, 5h window 0 → 8 %, week 0 → 1 %. Ten findings, all confirmed.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | The stop conditions leave dependencies out, so a run could close with steps missing | §2.5's `Known` and `law::near` in Step 8, §2.3's filters in Step 5, Step 10's demo | Confirmed | §6's graph is whole; Step 10 needs every step, and Step 11 closes only when all ten landed |
| 2 | Holding the road's skip does not hold the journey, which is asked of the driver first | `04/src/features/trip/systems.rs:149-180`; `crates/tungsten/src/areas.rs:329`, `:527`, `:644` | Confirmed | `spiral::ready`, asked by all four callers of a skip before the travel and the payment; tested with no step between |
| 3 | Nothing makes the notebook's entry that a report needs | `04/src/features/notebook/mod.rs:235-262`; `04/src/features/annals/components.rs:8` | Confirmed | A25, `law::note` and `Kind::Act`; the test presses the deed on that entry |
| 4 | The fire can end the run, which §2.11 and the non-goals rule out | `04/src/features/town/mod.rs:222-228` | Confirmed | `cense_burns_him` stops at 0.5 of health; tested in the town and at the site |
| 5 | Two clocks cannot say who gets an act: one who walks in makes a second offence | `kit/ai/acts.rs:540-594`; `04/src/features/law/mod.rs:168-178` | Confirmed | `judge` keeps one offence of a state's edict in its hours; both orders tested; those acts move no opinion |
| 6 | A deed confessed before it is judged can be reported after, and paid for twice | `04/src/features/law/mod.rs:168-178` | Confirmed | `judge` passes over a confessed deed, and heresy comes off only where it was judged |
| 7 | `held` stills the food and not the charge for starving | `04/src/features/harm/systems.rs:52-80` | Confirmed | A26; the law feeds who it holds; tested from 5 hours into a charge |
| 8 | A Warden who keeps 48 hours refuses what the Prior keeps for 240 | `kit/ai/acts.rs:632`, `:791-803` | Confirmed | A27; the law keeps as long as any teller |
| 9 | The start's `settle` despawns the turned, which leaves no death to cite | the start's `purge/mod.rs:129`; `04/src/features/annals/mod.rs:302` | Confirmed | A28; `ready` burns them by the fire's own hits in the step it holds; tested after a load |
| 10 | Q4 promises seven o'clock and §2.9 let them come at once | §2.9, §4 | Confirmed | Called by day for the next seven, and the thirty days measured again: 9 of 10 ticked towns live with the call at 0.30 and 10 of 10 at 0.28, so it is 0.28 and the edicts under it moved (§2.10) |

**Round 2:** gpt-6.3-astra at xhigh, `--repo`, 2026-12-27, over the plan with round 1's fixes, §7 left out, round 1's changes named. Footer: context 872000, output cap 2000, 243.9 s, tokens in 887887 (cached 815743), out 9564 (reasoning 3536), 14 commands, 5h window 8 → 16 %, week 1 → 2 %. Eight findings, all confirmed; none is left open.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | The slab cannot wait for a step while its page holds the clock | `04/src/features/graft/slab.rs:247`; `04/src/features/body/page.rs:443`; `04/src/features/town/mod.rs:216` | Confirmed | A30; the slab asks in `slab_operate`, its deed paid and its page gone; tested from the page under a purge |
| 2.2 | He can step off the gate after `left` is made and before the driver is asked | `04/src/features/trip/systems.rs:57-69`, `:160` | Confirmed | A31; `Trip` holds the leg once the gate takes him; tested |
| 2.3 | A confessed deed is forgotten after sixteen more | §2.8, Step 2's own test; `kit/ai/acts.rs:795` | Confirmed | Kept apart from the sixteen, saved, for 240 hours; tested after seventeen and a load |
| 2.4 | 64 offences do not keep one from being judged twice: each Warden keeps his own records | `kit/ai/acts.rs:656`, `:783`; `04/src/features/law/mod.rs:135` | Confirmed | An answered offence goes by age, 240 hours, and not by number; `every` makes an hour's blows one; tested with both Wardens |
| 2.5 | The idle row's nobody dead came from runs with no purge event | the start's `sweep/j14.json`; `tests/game/thirty.rs:39` | Confirmed | Run again with every event in and the days skipped straight through (`sweep/o16.jsonl`): the same row, a purge called and none begun |
| 2.6 | The start's search reads the offender's body when the memory has no record of them | the start's `src/features/law/search.rs:57`; `kit/ai/perception.rs:556` | Confirmed | A33; the place stays what it was, in the start too: at one slot it followed his body in 237 looks of 237 before, and in none after |
| 2.7 | The forbidden skills' act is made by a cue rule, so `law::act` would make a second | `04/assets/data/cue_rules/skills.json:2` | Confirmed | A32; their use notes the deed alone; tested as one deed and one act |
| 2.8 | The state's test passes with `judge`'s hours off, since the first act never reaches the Warden | Step 1's test; `04/src/features/law/mod.rs:174` | Confirmed | The neighbour's act is told to the Warden, in both orders |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-28 | Landed | `GAME` with the five after `edicts::` → `5 passed; 0 failed`; with the two after `ten_days::` → `2 passed; 0 failed` (94.75 s). `cargo fmt --all -- --check` exit 0; `just check` exit 0; `just repo-check` `0 error(s)`; `cargo test --locked -p example-04-sexton` `241 passed; 0 failed`; `CLI check` `no errors`; `SCRIPTS` all exit 0 (`ten-days` 4678 frames, 32 asserts). Off, each failed its test: the lifting, the day, a branch that spares him, the judged clock, one in its hours, the tag asleep, a new run's clearing, the lifting's answers, the edict's hour, the crossing before the offence. Differs from the plan: `scripts/ten-days.json`'s edict assert moved from frame 2463 to 2902, day 7's dawn, since the pit's edict comes by day only and the spoil had emptied the purse; `SCHEMA` 11. Review: three findings. A confrontation at the very time of a lifting was passed over, fixed (`Offences.confronted`); one for the marks could cite a crossing made after the offence, fixed and held by `law::the_edict_judges_a_townsperson_as_it_judges_him`; four acts are all a body remembers today, so an act made of a state can push a rite out, stands until Steps 3 and 4 set what each remembers | `target/sexton/law/logs/s1-checks.log`, `s1-game.log`, `s1-off.log`, `s1-off2.log` |
| 2 | 2026-12-28 | Landed | `GAME` with the four after `owned::` → `4 passed; 0 failed`. `cargo fmt --all -- --check` exit 0; `just check` exit 0; `just repo-check` exit 0; `cargo test --locked -p example-04-sexton` `245 passed; 0 failed`; `CLI check` `no errors`; `SCRIPTS` all exit 0 (`sortie` 35 asserts, `graft` 24, `fight` 19, `ten-days` 4678 frames, 32). Off, each failed its test: the theft's act, the Warden's sight in the dark, the engine's health given back, a blow past that health, `spiral::ready`, the held leg, the body known, the blows' one hour, the powers' deed, one act a power, the sixteen, the deeds saved, the engine's tallow, the place let go, whose blow, the prompt's owner. Differs from the plan: `scripts/sortie.json` joins the step as a pin only it forces, its frames from 520 one later, since the gate waits a step for who saw `left`, its asserted values as they were; the casks stand over 64 px from every spot he presses at, but 54 from the nearest bench and from the lamp's beat, the chapel having no place 64 from all; `game.rs` and `trip.rs` needed nothing. Review: three findings. One blow of 50 or more ended the engine for good, a heal not raising the dead, fixed and held by a blow of 60; a press taking twice in a frame of two steps does not happen, measured, and the theft is now tested in such a frame; a held leg reads its supply and its day no more, stands, since `depart` waits out any change and it holds for one step | `target/sexton/law/logs/s2-checks.log`, `s2-game.log`, `s2-off.log`, `s2-off2.log` |
| 3 | 2026-12-28 | Landed | `GAME` with the seven, four after `law::`, three after `stocks::` → `7 passed; 0 failed`. `cargo fmt --all -- --check` exit 0; `just check` exit 0 (319 s); `just repo-check` exit 0; `cargo test --locked -p example-04-sexton` `252 passed; 0 failed`; `CLI check` `no errors`; `SCRIPTS` all exit 0 (`sortie` 35 asserts, `graft` 24, `fight` 19, `ten-days` 4678 frames, 32). Six lamps walked with an offender 196 px off in the dark; fled 1104, 922, 902 and 746 px, a Warden stood within 4 px of the last sight of him; the other Warden kept 351 px off while the look lasted and took him 440 frames after it; the stocks held him 6.003 hours, food 0.690 to 0.690, heresy 7 to 2. Off, 22 mechanisms, each failed its test: `law.seen`, the memory's point, searched once, `Sought` saved, no older word, a newer word's marker, a word in its hours, the 260 px, `held`'s hunger, its weight, the feeding, the 2 at most, the hour home, ahead of the gate and of the slab, the dropped leg, the deed broken off, the curfew's `state.held` with the law's own rule for the held, `Held` saved, the 5 better, the stay's start, the arrest's own time. Differs from the plan: no `free` stat, since the kit makes up for how many considerations apply, so one more on every choice moved `ten_days`' ranges; `held` sets the kit's own `weight` to 0 for all but the stocks. The marker scores 0.8, not 0.9, the kit adding a tenth to what a mind is doing. The numbers are the `stocks` component's, the hours `held`'s. One let out has an hour to get home before what they are is judged again. `state.held` on the curfew changed nothing alone: the law lets be whom it holds, for any state, the marks too. A leg he paid for is dropped at his arrest and a deed at the slab broken off. Three pins only the step forces: `owned.rs`'s `alone` puts every Warden away; `fight.json` and `sortie.json` spawn or press a few frames off, since a second Warden moves every later foe's first look, each assert as it was. Review: four findings. A stay had no start, so it let earlier acts go (fixed, `Stay`); a word inside an edict's hours did not move the place (fixed); an arrest he watched never reached his notebook (fixed); a place no Warden can reach would ring the bell for ever: refuted, five in walls and things were each walked up to and searched | `target/sexton/law/logs/s3-checks.log`, `s3-off.log`; `target/tungsten/review/law/stocks-board.png` |
| 4 | 2026-12-28 | Landed | `GAME` with the seven, the first six after `report::` → `7 passed; 0 failed`. `cargo fmt --all -- --check` exit 0; `just check` exit 0 (337 s); `just repo-check` exit 0; `cargo test --locked -p example-04-sexton` `259 passed; 0 failed`; `CLI check` `no errors`; `SCRIPTS` all exit 0, no script changed (`sortie` 35 asserts, `graft` 24, `fight` 19, `ten-days` 4678 frames, 32); the `rg` on row 71 exit 0; the render exit 0 and looked at, with three staged pages of the deed. A neighbour abroad told 317 frames into the morning, 15 px from the Warden, and was confronted 356 frames on; told by him, 1644 frames on; a lie 956 frames on, 15 px. The ten days as they were: 0.441 idle, 0.280 fed. Off, 14 mechanisms, each failed its test: the entry, the telling's place, the walk after the Warden, the entry cited, the faction's number, the once, the share, the law's 240 hours, the answered kept as long, the favour, the once a day, the deed's row, the act his memory has lost, the one done let go at once. Differs from the plan: `prayed` and `served` are no acts, so their two data files were not added: every witness of an act chooses again at once, and the act each hour he feeds the engine made moved the stoker's fourth night and the fed run from 0.280 to 0.395. Who sees him at it thinks the better of him by the same numbers. A `go` keeps to where its object stood, so a teller spoke to a place 266 px from the Warden: the game turns them after him (row 72). `report` weighs 1.75, or work already begun won over it. `src/game.rs` and the tests of the annals, the grafts and the people did not have to change. One pin only the step forces, outside the list: `stocks.rs`'s row says who told the Warden, now that the row names them. Review: two findings, both fixed and tested: an act older than its holder's memory still sent them to the law, and one who had told could be sent straight back | `target/sexton/law/logs/s4-checks.log`, `s4-off.log`; `target/tungsten/review/law/notebook.png`, `notebook-near.png`, `notebook-alone.png`, `notebook-told.png` |
| 5 | 2026-12-28 | Landed | `GAME` with the six → `6 passed; 0 failed`; with the two after `ten_days::` → `2 passed; 0 failed`, the ten days as they were: 0.441 idle, 0.280 fed. `cargo fmt --all -- --check` exit 0; `just check` exit 0 (347 s); `just repo-check` exit 0; `cargo test --locked -p example-04-sexton` `265 passed; 0 failed`; `CLI check` `no errors`; `SCRIPTS` all exit 0, no script changed (`sortie` 35 asserts, `graft` 24, `fight` 19, `ten-days` 4678 frames, 32). The looks were staged and looked at: the mark over one who mutters with the deed beside them, the prayer refused for want of faith, and the entry it leaves. Off, 16 mechanisms, each failed its test: `blocked_by`, the taint, his arm, that nobody else is offered it, its price, the refusal, the 120 px, the look's entry, the 48 hours, gone in a skip, the lost kept through a save, met outside, their end there, the fallen counted, the body's name, the filling. As built: a turned one goes at the first dusk 48 hours after the turn, walked to the gate and gone inside it, or gone at that dusk where the night is skipped; one of the lost whom he does not strike down stands in the next day's site too; one moved to another post keeps the faction the kit has them of, since a new one would forget all they think and saw. `src/save.rs` and the tests `main.rs` and `site.rs` did not have to change. Review: one finding, fixed and tested: killed, one of the lost no longer counted to the day's three, so coming back the same day let in more | `target/sexton/law/logs/s5-checks.log`, `off5.txt`; `target/tungsten/review/law/mutter-prompt.png`, `prayer-refused.png`, `whispers-seen.png` |
| 6 | 2026-12-28 | Landed | `GAME` with the four → `4 passed; 0 failed`. `cargo fmt --all -- --check` exit 0; `just check` exit 0 (347 s); `just repo-check` exit 0; `cargo test --locked -p example-04-sexton` `269 passed; 0 failed`; `CLI check` `no errors`; `SCRIPTS` all exit 0, no script changed (`sortie` 35 asserts, `graft` 24, `fight` 19, `ten-days` 4678 frames, 32). The eye's own loop, exit 0, 220 frames, 61 captures, looked at: no mark in the dark, the eye over the Warden and at the column's head once he stands under the lamp, the confrontation, the plain eye back; the red eye with `Seen: the rite` staged beside it. Off, 18 mechanisms, each failed its test: the light, the look, the offence, sought, the red, his own sight, that he saw them see it, what they saw kept through a save, off the window, no eye once sought, the plain mark's silence, a change speaks, the arrest speaks, its words end with it, his next look, over the mutter, as large as its picture, the mark at the head. As built: by day an eye stands over every neighbour who sees him, up to nine in the square at noon, for the owner's play check; the law's mark says its words by itself only when red, and again when they change; `assets/ui/game/hud.json` and `src/game.rs` did not have to change. Pin joined, its reason: `tests/game/graft.rs`, whose `his_bodys_marks_hang_over_his_needs` read the whole column and now leaves out the eye at its head. Review: five findings, all fixed and tested: a body's mark whose sign changed spoke though it had got better; a witness who looked before he did stayed plain; sought to arrest was unsaid; the red's words softened within their turn; the eye covered the mutter's sign | `target/sexton/law/logs/s6-checks.log`, `off6.txt`; `target/tungsten/review/law/eye/`, `eye-red.png`, `eye-over-a-mutter.png` |
| 7 | 2026-12-28 | Landed | `GAME` with the eight → `8 passed; 0 failed`. `cargo fmt --all -- --check` exit 0; `just check` exit 0 (352 s); `just repo-check` exit 0; `cargo test --locked -p example-04-sexton` `277 passed; 0 failed`; `CLI check` `no errors`; `SCRIPTS` all exit 0, no script changed (`sortie` 35 asserts, `graft` 24, `fight` 19, `ten-days` 4678 frames, 32). `CLI render --screen law` exit 0, looked at, with the page open under two edicts, a licence bought and one refused, and the slab's card, staged beside it. Off, 20 mechanisms, each failed its test: the order, the why only while in force, one thing more, the stocks, the pass, the end, no word for what was before it, no act made of a state, kept through a save, its price, the law near, too little favour, held already, not in force, back to the list, back out of the glass, the engine's own store, whoever feeds it, the hours left, where he can lie. As built: the deed is `Buy`, since `Buy a licence` left no room beside `only with a Warden by` at words of 200 %; the slab's two lines stand first on the card where the tallow runs out while he lies there and last where it lasts, since a long card's end is out of sight; what it burns is what it burns now with nobody feeding it; the `law` probe names the licences running; the fit runs at all eight windows and scales; `assets/ui/themes/sexton.json`, `src/game.rs` and `tests/game/screens.rs` did not have to change. Review: no finding | `target/sexton/law/logs/s7-checks.log`, `off7.txt`, `off7b.txt`; `target/tungsten/review/law/page.png`, `page-open.png`, `page-bought.png`, `page-short.png`, `slab-burns.png` |

## Follow-ups

- A Warden confronts or arrests one who walks on from where they stood as his walk began, 113 to 125 px off at a neighbour's pace (Step 4, row 72): the kit's `go` in Step 28a.
- The prompt over one who whispers names no price, a quarter of his faith: `hud/prompt.rs` reads a price from an advert's own stock, which is the thing's and not his (Step 5): Step 28a.
- What a turned one taints reads as the blight underfoot among its causes: the two share a word (Step 5): Step 28a.
- One asleep sees and tells as one awake does, since the kit's sight reads no tag of who looks: all fifteen abed under the dormitory's lamp have an eye on him (Step 6): Step 28a.
