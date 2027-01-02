# Sexton: concept (working title)

The concept for the engine's second proof game, settled in a design dialogue with the owner on 2026-12-17 (branch 0.124), to run in place of starting Phase 9. Its pillars, hook, scope and cut list are settled; every name is a working name. The owner amended it on 2026-12-22 (the dark, grafts that show, and props in Must) and on 2026-12-30 (a Sexton the player makes and names, bodies and heights, and sneaking).

Files in this folder: this README, the concept; [roadmap.md](roadmap.md), the phase plan that builds the game a step at a time (`D-352`), with its build sheet against the engine, its evidence log and the log of every engine change the game forces; and each step's plan, `<topic>.md`, from its writing to its close.

## The game

An isometric action RPG with a simulated town, single-player. Runs are endless and end at the player's death, most near 90 minutes. Built in `examples/04_sexton`, started from `tungsten new`, extracted to its own repository after 1.0.

**Pitch.** An isometric action RPG in a dying gothic world where the machines run on the rendered dead. You are a parish's Sexton: you keep its sacred machines alive, graft its dead into your own body, and go out alone or with hired blades into a wasteland of spreading corruption, while an indifferent Church court judges you and everyone else for the same sins. Every person in town is a simulated individual, and so are you. Runs are endless; corruption, or the law, ends them.

**Hook.** Your build is made of your neighbours.

**Pillars.**

1. **One of many.** You are a person, not a hero: the same body, needs, law, sin and grace bind you and everyone else.
2. **Every strength is paid for.** A graft, a forbidden rite, a hired blade, a report to the Assize: someone pays, in flesh, in the town or in your soul.
3. **The dead are never gone.** They drive the machines, fill your grafts, grant the blessings, and rot into corruption when neglected.

**Player fantasy.** The cleric who keeps a dying town's holy machines running, a person and not a hero, more machine and more made of the dead with every graft.

## Loops

- **Seconds.** Isometric ARPG combat with saws, guns, rites and forbidden powers, each on its fuel; salvage; carry the dead home.
- **A day** (about five real minutes played through, skippable). Dawn rites and requests; stay (repairs, rendering, grafting, people) or go out (sites, salvage, threats); back before dark or risk the night; at dusk render, install and deal with what happened.
- **A run** (endless). The spiral, corruption → harsher edicts → fear and falling faith → dark lamps → more corruption, rises until it kills you or the Assize does. A chronicle records the run.
- **Between runs.** A dead Sexton may be canonised; saints' blessings open in later runs; each death adds a verse of the hidden truth.

## Systems

- **Who you are.** As each run starts you make and name your Sexton from the bodies, faces, hair and scars every neighbour has, in the red habit and with no iron in you yet. It is a look and changes no rule.
- **The body is the build.** Ten slots. Grafts are items: a base, rolled stats from the donor's traits or the salvage's past, rarity, and modules as supports. Grafts take maintenance, draw power and make heat; installing one takes days of surgery. The flesh that remains keeps its needs, and people react to how much of you is machine.
- **Four fuels.** Supply (machines, guns, grafts), flesh (stamina, wounds), faith (rites through the Choir) and corruption (forbidden powers drawing on the Pit directly: stronger, and heresy if anyone sees).
- **The town.** 30–50 individual agents with needs, traits, jobs, schedules, factions, families and memories. The machines bear the skulls of their dead. A Prior (an NPC like any other: pious or venal, reportable, mortal, replaceable) runs the parish under the Assize's law, and the Sexton serves beneath both. Storylets and barks give them voices, and a 30-day pre-history means each run starts mid-story.
- **Corruption.** One substance on tiles, machines and bodies. In people it moves through stages: whispers → marks → turned → lost. Light and rites hold it; darkness and despair spread it; only the early stages can be cured.
- **The law.** The Assize's edicts are data, judged the same for everyone. Wardens patrol the town, Censers purge the outside, and the Knell comes when discord or your heresy climbs. Confession, indulgences and purges. You can side with the law: favour buys licences, never immunity.
- **Time.** A calendar, day and night, schedules, holy days (feasts, fasts, vigils) and the tithe.
- **What you know.** Only what your character has seen or been told, dated and sourced in the Sexton's notebook, and nobody sees far in the dark. Go low and slow and nobody hears you, and you are seen from less far. The region map is fogged, and people lie.
- **Things.** A prop behaves as what it is made of: what one person could shift can be pushed, carried or thrown, what would burn burns, and the townsfolk use it as you do. Some are owned, and the law judges whoever is seen to take or break one.
- **The outside.** Sites generated from the region's state: demons, raiders, cultists, and mercenaries for hire. Travel costs time and supply.
- **Hired help.** Townsfolk or mercenaries, no cap. Each costs pay, food, morale, an empty job and the law's attention.

## Setting and tone

- **The faith.** God is silent and far. The Choir's hymn, sung by the rendered dead inside every machine, keeps His gaze on the world, and the prayer-lamps are that gaze. The Pit and the damned lie beneath. Sacraments are machine rites (rendering, investiture, confession, exorcism, blessing), and the best of the dead become saints. The hidden truth, that grace and damnation run on one power, is revealed in fragments across runs and never confirmed.
- **The look.** Soot black, tarnished brass and bone, with candle amber and blue-white light. Days are gloomy, and nights and unlit rooms near black: in them, what no lamp, fire or graft lights can barely be seen. Discord shows as oil-slick iridescence, glitch and colour splitting. The machines are made of people, and grafts remember their donors and show on the body that wears them.
- **Sound.** The hymn inside the machines, bells for the law, and discord that puts the score out of tune.
- **Tone guide** (tunable). Grimdark, body horror, a cruel Church. Two lines are fixed: no sexual violence, and children, wherever they appear, are never harmed, rendered or corrupted. By default the seminaries keep the town adult.
- **Original IP.** Grimdark gothic sci-fi in tone only. No Warhammer 40,000 names, factions, symbols or renamed stand-ins: no machine god, no warp or daemons, no servitors, flagellant cyborgs or penitent walkers, no two-headed eagle or skull in a cog, and no corpse-god on a throne. The Wardens' full plate and a clergy that is part machine are this game's own, at the owner's word, drawn from [`people.md`](../../../examples/04_sexton/tools/people.md) and nobody else's designs. Every horror comes from rendering.

## Cut list

- **Must** (the playable game the grey box grows into). 30 people and one town layout. A Sexton the player makes and names. 12 skills and 4 forbidden powers. 4 demon kinds, raiders, Wardens and Censers. 6 body slots and 15 graft bases, with stats from donors' traits, each showing on whoever wears it. Corruption's stages and the spiral. 8 edicts, the purge and confession. The calendar, day and night, and schedules. The notebook. Sneaking. 3 site kinds and 2 outside terrains. About 100 props to use, move and break. One save per run, and the chronicle. 80 storylets.
- **Should.** 50 people, 2 town layouts, and neighbouring settlements run as background rows. The pre-history. Hired help. The Knell. The faith tree (about 60 blessings) and saints across runs. Indulgences. 8 demon kinds and 3 human bands. 10 slots, 30 graft bases, 60 affixes and 12 modules. 6 site kinds and 3 terrains. 200 storylets.
- **Could.** Rising to Prior. A secret-cantor path. Chains of apocryphal texts. Weather events.

## The riskiest question

Does the push-back read as choices or as punishment, for a player who only knows what their character knows?

The grey box answers it before any art: 15 people in placeholder art, one machine to keep running, one site outside, the four fuels, and corruption spreading over ten in-game days. **Go/no-go:** a tester explains why each bad thing happened, without the debug views. If they can't, making the game legible comes before any content.

## Engine coverage: what it proves

| Engine area | What the game uses |
| --- | --- |
| 8.7 ARPG | Grafts as items with stats from traits, modules as supports, the faith tree as the passive tree, one rule set for player and NPCs, `explain` |
| 8.9 Simulation | Needs, mood, health by body part, traits; calendar, day and night, weather; utility choices over machines and places; neighbouring settlements as rows; the spiral as the director; time skips for the pre-history |
| 8.14 NPC behaviour | Factions and stances, opinion, heresy as reputation, witnessed acts and gossip, requests, hiring and reporting in both directions, crowds, surround and attack tokens |
| 8.2 AI | Perception for everyone, the player's knowledge included; navigation; squads and cover for Censers, raiders and hired help; weapons as data; hit-stop |
| 8.1 Story | Storylets on the condition vocabulary, the notebook, inventory and shops, the world clock and schedules, cone lights, loading between areas, saves of many areas |
| 8.12, 8.13 | The isometric view; floors in the tenements, the bell tower and the ossuary under the chapel |
| Chemistry | Corruption spreading on tiles, machines and bodies; the Censers' fire; rust, shock through grafts, overheating |
| Light and post | Prayer-lamps as visible faith, the day-and-night grade, sight that follows the light and walls that stop it, glitch and aberration for discord |
| Physics | Props pushed, carried, thrown and broken under a top-down walker |
| 8.3, 8.16 | Generated art families; a library of people in layers; 8-facing bodies with layered grafts from the 3-D trace |

**Not proved here:** the platformer (01's job), dense bullet patterns (Static Front's), and the scale of 5,000 characters and 100,000 background rows (the fixtures' scale scene).

**What "proved" means:** the owner's playthroughs; every engine change the game forced, logged with its cause; the game's Rust against its data; frame time in its peak scene (a night purge in town: fire, crowds, spreading corruption, the Knell); agent tasks on it with 8.6's evaluation harness.

## Next

1. **Recorded** as `D-352`, which reverses the roadmap redo's "no vertical-slice games" answer: the game runs before Phase 9, which resumes at 9.1 with the game's peak scene among its benchmark rows.
2. **[The roadmap](roadmap.md)** is written. Its first step makes the game's home and a walking skeleton; a kit step and three grey-box steps follow, ending in the go/no-go.
3. **Asset sessions at max** once the grey box passes.

**Open, with defaults in the roadmap's §4:** input (mouse and keyboard, a pad), the final names, the faith tree's shape and the demon roster.
