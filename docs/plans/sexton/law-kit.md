# Kit: a town's memory and the law's tools (`sexton` step 11) — in progress

- **status:** in progress
- **goal:** Give the kit what Step 12's law stands on: acts a town remembers, reports and lies about; cue rules that ask when, and what was done; a speaker named as the game runs; a reaction that says why it ran. And pay the forced-change log's rows 8 and 15: a run's own clock, and a game's rule for a storyteller's firing, run at its own hour through a slept night. Both workarounds leave `examples/04_sexton` in the commits that pay for them.
- **non-goals:**
  - Step 12's law: no edict, beat, report or confession here, and no act, opinion or word of the game's data changes. The notebook naming who told him is Step 12's too.
  - Edicts, kinship, storylets, the notebook's words: the game's own (`examples/04_sexton/AGENTS.md`).
  - Row 14's dawn reckoning, the game's own rule, which Step 28a judges.
  - The roadmap's follow-ups this ground touches and nothing here needs: a cue rule group across the late pass (`docs/known-issues.md:128`), a world cue's unsaved spawns (`:298`), an opinion that never decays (`:187`).
  - A new dependency, a new perf row, a sitting (`D-226`): no row's workload changes, and the counter guards are the perf checks.
- **files to touch:** by step. Each step: this plan and `docs/plans/sexton/roadmap.md` (its forced-change row).
  - Step 1: `crates/tungsten-kit/src/ai/{acts,agent,behaviour,relations}.rs`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/{acts,agent,describe,relations}.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/{digests.txt,rpg/prefabs/constable.json,top_down/prefabs/keeper.json}`; `examples/01_platformer/tests/game/guards/play.json`; `examples/02_bench/src/tests/guards/{digests.txt,encounters.json}`; `examples/04_sexton/src/features/{law,notebook}/mod.rs` (a comment each); `docs/{getting-started,known-issues}.md`, `DESIGN.md`; `api/tungsten-kit{,-components}.txt`.
  - Step 2: `crates/tungsten-kit/src/{react/cues.rs,story/condition.rs,ai/{acts,perception}.rs,lib.rs}`, `crates/tungsten-kit/src/tests/cues.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`, `crates/tungsten/tests/fixtures/kit/rpg/{manifest.json,data/cue_rules/theft.json}`, `crates/tungsten/tests/fixtures/kit/top_down/{manifest.json,data/cue_rules/poach.json}`; `docs/getting-started.md`, `DESIGN.md`; `api/tungsten-kit-components.txt`.
  - Step 3: `crates/tungsten-kit/src/{story/runner.rs,lib.rs}`, `crates/tungsten-kit/src/tests/runner.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `docs/getting-started.md`, `DESIGN.md`; `api/tungsten-kit.txt`.
  - Step 4: `crates/tungsten-kit/src/{chemistry/{explain,mod,outputs}.rs,foundation/explain.rs,lib.rs}`, `crates/tungsten-kit/src/tests/{chemistry,explain}.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/01_platformer/tests/game/guards/play.json`; `docs/getting-started.md`; `api/tungsten-kit.txt`.
  - Step 5: `crates/tungsten-kit/src/{sim/{clock,mod,pass,run,spaces}.rs,ai/acts.rs,lib.rs}`, `crates/tungsten-kit/src/tests/{acts,sim_skip}.rs`; `crates/tungsten/src/tests/kit_recipes/{rpg,sim}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/04_sexton/src/features/{parish/{light,mod}.rs,spiral/mod.rs,town/mod.rs}`, `examples/04_sexton/tests/game/clock.rs`; `docs/{getting-started,known-issues}.md`; `api/tungsten-kit.txt`.
  - Step 6: `crates/tungsten-kit/src/{sim/{activity,mod,skip,spaces,storyteller}.rs,ai/{behaviour,smart}.rs,lib.rs}`, `crates/tungsten-kit/src/tests/{sim_activity,sim_skip}.rs`; `crates/tungsten/src/sim.rs` (a doc comment), `crates/tungsten/src/tests/kit_recipes/{arpg,sim}.rs`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/04_sexton/src/features/{notebook/mod.rs,spiral/{components,mod}.rs,stages/mod.rs}`, `examples/04_sexton/tests/game/{director,fuels}.rs`; `docs/{getting-started,known-issues}.md`, `DESIGN.md`; `api/tungsten-kit.txt`.
  - Step 7: `DECISIONS.md`, `docs/DECISION_INDEX.md`, `ROADMAP.md`, `docs/known-issues.md`; this plan deleted.
- **ordered steps:** (1) acts at a town's scale; (2) a cue rule's `when` and `act`; (3) a speaker's name at run time; (4) a reaction's record; (5) a run's clock, and row 8; (6) a firing's rule, and row 15; (7) the decision and the close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the roadmap's Step 11 done-when holds at the close; the game plays as before, but for what §2.8 says a slept night changes; this plan is deleted with its citations and `ROADMAP.md`'s Now line is on Step 12's plan (`law`).

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 11 of [its roadmap](roadmap.md), from its rows SX14, SX35, SX38 and SX39 and its forced-change log. Written 2026-12-27 at `9a09a2ce`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

Step 12 writes the law: Wardens who look for an offender where he was last seen or said to be, neighbours who report and lie, a purge whose fire says what it burned and why. Today a witness keeps four acts for half a minute, a save drops them, nothing in the kit tells one, and no record says who told it. That is Steps 1, 2 and 4. Step 3 is Step 19's: a bark or a talk under a person's own name.

Two gaps are the game's debts since Step 5. The sim's clock runs on the title and between runs, so the game puts it back by hand (row 8). And a storyteller's firing ends a skip and tells nobody, so the game reads the log at every stop and skips on (row 15). Steps 5 and 6 pay both, with the game's way round them gone in the same commit and no assert changed but those on its own parts (the roadmap's §2.5).

All six changes were built and run in a copy of the tree before this plan was committed, each step's tree on its own (§2.1). A kit item needs recipes in two genres (`D-172`, `D-352`).

Decisions: `D-329` (relations), `D-353` (the `witnessed` event), `D-315` (story), `D-241` (chemistry), `D-319` and `D-330` (the sim). One new decision amends them at the close (§2.9).

## 1. Audit

Read at `9a09a2ce`. `kit/` is `crates/tungsten-kit/src/`, `core/` is `crates/tungsten-core/src/`, `game/` is `examples/04_sexton/src/features/`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | A witness keeps four records, each for its act's own `forget` game seconds; a fifth puts out the oldest. The game's one act of weight, `heresy`, asks 300 s, one game day | `kit/ai/acts.rs:38`, `:443`, `:467`; `examples/04_sexton/assets/data/acts/heresy.json` |
| A2 | A record says that it was told, not by whom, nor where the act was done. A witness's sharing tells an act it saw once; no public call tells one | `kit/ai/acts.rs:128-136`, `:541-587` |
| A3 | Records are unsaved, and an act's second is `Time::elapsed`, which starts at 0 in every session, so a saved record's age would be wrong. Act numbers start again too | `kit/ai/relations.rs:997`; `kit/ai/acts.rs:203`, `:238` |
| A4 | Two parked bugs stand in the same code, each with an ignored test: a told act's opinion of a dead actor can put out a live one, and an area's entry keeps an opinion of an entity that did not come back | `docs/known-issues.md:24`, `:25`; `news_of_a_gone_actor_evicts_no_live_opinion`, `an_areas_entry_drops_an_opinion_whose_entity_did_not_come_back` |
| A5 | A cue rule filters by its subject's tags, the game's flags and, on damage, a hit's kinds. It reads neither the other entity, nor the act a `witnessed` is about, nor the hour. Rules are tested in two places, a group's choice and the match | `kit/react/cues.rs:4014-4046`, `:4321`, `:5661`, `:5736` |
| A6 | `Condition::holds(world, subject, other)` reads all of that but the act: tags of the `other`, counters, flags, the hour, the phase. It checks its own names at load | `kit/story/condition.rs:407`, `:608`, `:652` |
| A7 | 01 has 97 cue rules and an occurrence is pinned at 64 bytes, so a rule without the new fields must cost what it does today | `kit/tests/cues.rs:3259`; 01's `play.json` |
| A8 | A line's name is read in one place, as it shows, from the `speakers` entry. The umbrella's box copies it | `kit/story/runner.rs:474-497`; `crates/tungsten/src/story.rs:143` |
| A9 | A reaction is decided in one place, for an entity or a cell, with its rules, its tags and its credit at hand. A stimulus no rule names is never queued | `kit/chemistry/mod.rs:673-774`, `:145`; `kit/chemistry/rules.rs:208` |
| A10 | `KitExplain` keeps a ring of 64 records of every kind, made only while the World holds it. No example puts one in | `kit/foundation/explain.rs:17`, `:51`, `:219` |
| A11 | The clock's own system is the one reader that takes a `SimClock` for granted; every other, in the kit, the umbrella and the game, asks first whether it is there | `kit/sim/clock.rs:895-917`; `kit/sim/pass.rs:650`, `:3340`; `kit/sim/weather.rs:352`, `:505` |
| A12 | A check that fires pays its cost, logs the event and queues its cue; the skip it falls in then ends as `SkipReason::Story`. In live play nothing hears of it but the cue, at the next step | `kit/sim/skip.rs:203-214`; `D-330` (`DECISIONS.md:5367`) |
| A13 | The game's way round row 8, 27 lines: a fresh clock and the outdoors despawned as a run begins, each `SimState` taken off as it ends | `game/parish/mod.rs:176-212`; `game/town/mod.rs:215-226` |
| A14 | Its way round row 15, 59 lines: `enact` reads the storyteller's log past `Spiral::handled`, each step and at each stop of the game's own skip, `pass`, which runs the kit's on from every firing | `game/spiral/mod.rs:360-425`; `game/spiral/components.rs:16-19` |
| A15 | The fixtures have storytellers in `sim` and `arpg` alone, and calendars in `rpg`, `top_down` and `sim` | `crates/tungsten/tests/fixtures/kit/*/manifest.json` |
| A16 | `docs/getting-started.md:335` ends by saying a storyteller's check inside a skip reads the clock as the skip began. It reads its own time since `181ff10c` | `kit/story/condition.rs:63-65`; `kit/sim/storyteller.rs:672` |
| A17 | Baselines: the game's `features` 10,976 lines of Rust; the describe census 440 numeric fields; the recipes 422 tests and 938 digest lines; the game's suite 235 tests | `tokei`; `kit/tests/describe.rs:582`; §2.1's runs |

## 2. Design

### 2.1 The drafts

Machine-local, under the git-ignored `perf-runs/law-kit-probe/`: six patches cut against `9a09a2ce`, each on top of the last, applied from the root by `patch -p1 < perf-runs/law-kit-probe/<name>`. Each holds its step's code, tests, recipes, fixtures, digest lines and counts. It lacks what the step writes: §2.11's lines, `api/`, and the recipe files' own lists (`//!`). A draft is a start, not the step: the step reads every line of it.

Each step's tree was built and run by itself, with no warning and no test failing:

| Draft | Step | The kit's tests | `kit_recipes` | The game's tests |
| --- | --- | --- | --- | --- |
| `acts.patch` | 1 | 2,378 | 424 | 235 |
| `rules.patch` | 2 | 2,379 | 426 | 235 |
| `names.patch` | 3 | 2,380 | 428 | 235 |
| `reaction.patch` | 4 | 2,382 | 430 | 235 |
| `clock.patch` | 5 | 2,387 | 432 | 235 |
| `firing.patch` | 6 | 2,397 | 434 | 236 |

With them each time: 01's and 02's guards and 02's other tests, with the lines §3's MOVED names written and no other. The drafts were not written test-first, so each new test was then run in a copy with the lines it guards undone, and each failed there (`undone.txt`: every line and every failure).

On all six together: `just check`, 7,841 tests and the doc tests; `just api`, where `tungsten-kit.txt` gains 142 lines and `tungsten-kit-components.txt` 4, none goes and no other listing moves; `CLI check`; the eight scripts, and the lamp family's. Not run on a draft: `just smoke`.

### 2.2 Acts at a town's scale (SX35; row 67)

`relations` takes two fields. `acts` is how many records its holder keeps at most, 1 to 64, 4 by default. `keep` is how many world hours it keeps each; without it an act's own `forget` seconds hold, as today. The hour is the calendar's, so a skip's hours count, where an act's seconds stand still; a World with no sim clock counts 3,600 game seconds for one. With no room left the oldest record goes, by the act's number, since seconds also stand still in a skip; holders whose prefab's `acts` fell since a save are brought under it the same way as they load. Both fields are written in a save only when they differ from the default.

A record gains where the act was done (`point`), who told it (`teller`) and whether it was made up (`lie`). The place is taken as the act is made, as its times are: its witnesses are still found at the next pass, by who sees its actor then, and by then the actor may be a step on or, after a skip, across the map. `Witnessed` and `AgentAct` carry them with the act's `number`, `AgentAct` the world time it lacks too, and the `agent` probe prints them.

**Saved.** A holder's records go into its `relations`, their entities as references: a record whose actor did not come back is dropped, and one whose teller did not says none. What makes an old record's age right is a saved resource, `acts`, made by a World's first act: the acts made so far and the acts' clock, so an act's second runs on over a load and no number is given twice. A World with no act has no such resource. An act still waiting for its witnesses is not saved; it waits one step. A restore drops what the World held before it: the acts waiting, the count where the save brings none, and the records of whoever the save does not hold, which go by the count that went.

`relations` goes to version 2, with a step that passes version 1 on, as items did (`D-358`). An older build would refuse a loaded holder's records by their unknown field, but would keep an unloaded area's unread and drop `acts`, and with it their age (`core/save/world.rs:1909-1915`, `:2359-2370`); by the version it refuses the save whole.

**The two parked bugs** go in the same change, since records meet both: a told act moves an opinion only of an actor still alive, and what drops an unresolved reference runs after an area's entry as after a restore.

A holder that stays while an area unloads loses its records of that area's people, as it loses its opinions of them today: they count as forgotten at once, and the next pass drops them. The Sexton's town stays loaded while he is out, so no one in it forgets.

### 2.3 Telling, and lying

`tell(world, teller, listener, number) -> bool`: of an act the teller keeps, seen or told, and has not forgotten, the listener now keeps a record as told by them, with the act's own times and place. `false` when the listener has no `relations`, is the actor or the teller, or keeps it already; when it would have forgotten the act by now, had it seen it; or when all it keeps is newer and it has no room. The listener's opinion of the actor moves by the act's `opinion × told`, as sharing moves it; no reputation moves; its `Witnessed` goes out, told. Hearsay may be told on, which sharing never does.

`tell_lie(world, teller, listener, act, actor, point) -> Option<u64>`: the same for an act that was never done. It takes a number of its own and its record says `lie`, which `tell` carries on; the teller keeps none, so what they know is the mark and their own name on it. Whoever passes it on keeps a record of their own, which tells good faith from bad. A refusal takes no number.

Neither wakes the listener's mind, nor plays the `witnessed` cue, which stays a sight's (`D-353`). Sharing refuses the same stale news, which it can only meet where a listener keeps acts for less time than its teller, and is else unchanged.

### 2.4 A rule's `when` and `act` (SX14, SX39; row 68)

- **`when`** takes a `Condition`, tested last, with the event's subject and other. That is the filter over the other entity the roadmap asks for: `{ "tags": { "any": ["team.player"] }, "target": "other" }`. No field of its own for it: a second way to write one test would be two sets of words to keep. A `when` that reads the other on an event that has none is refused at load.
- **`act`** takes a tag filter over the act, on a `witnessed` rule alone. Its names are checked as the mind input `witnessed` checks them.

Both are tested before a rule's name and its limits, in the group's choice and in the match alike, so a rule they turn away spends no `min_interval`. A rule without them runs the code it runs today (A7).

### 2.5 A speaker's name (SX39; row 69)

`add_speaker_name(world, speaker, name)` with `SpeakerName = fn(&World, Entity) -> Option<String>`: asked as each line of that speaker's shows. The conversation's own speaker is asked for the entity that talks, any other for its listener. `None` leaves the entry's name. Unsaved, set by the plugin that needs it, as `add_hit_prep` is. A bark shows no name, so none is asked there.

### 2.6 A reaction's record (SX38; row 70)

While the World holds a `KitExplain`, each reaction leaves a `ReactionRecord`: what it ran on, an entity or a cell of a placed map; the stimulus, its amount and who it is credited to; the tags the rules were read against; each rule that answers that stimulus with what became of it (`Ran`, `Outranked`, `BelowMin`, or `Skipped` with the tag that failed it); and the outputs run, with why one did nothing. `explain_reaction(world, on, back)` finds the last on that receiver, or the `back`th before it, and `KitExplain::last_reaction` the last on any. `Display` prints it a line each.

A stimulus no rule names is never queued (A9), and an entry whose receiver is gone runs nothing: neither leaves one. The ring is shared with every other record, so a game that reads causes in play gives it more room than 64, or takes a `handler` output, which already runs at the reaction (`KitExplain::with_capacity`). Step 12's plan chooses.

### 2.7 A run's clock (row 8)

`sim::end_run(world)` takes the `SimClock` out of the World, so no world time passes until the next run, and `skip` answers `NoClock`. `sim::begin_run(world, seed)` puts in a clock that reads its calendar's start. Both take out what the last run's world time left: the outdoors, each holder's `SimState`, the storyteller, the population's and the residents' rows, the acts' count with every record and waiting act, and what the pass had waiting. So a game calls `begin_run` before it gives the run its rows, its storyteller or its outdoors' stats.

A holder that outlives its run, which no recipe has and any game may, is left fit for the next. It keeps its values and its plain statuses. It loses the tags its bands granted; its statuses that move in world time, which the kit lets no one hold whom the sim does not run (`kit/damage/effects.rs:5279-5284`); and its space, with the one instance of each of that space's statuses that walking out would end. It is out of world time until the game gives it a new `SimState`. One spawned between runs is the next one's. With no clock its space takes it in, as today, without the statuses that move in world time, so `begin_run` takes it out again and it enters, with every status of that space, at the run's first step. What an unloaded area holds is the save state's, which a game drops with the run, as this one does (`game/town/mod.rs:198`).

The row offers a clock that waits for a run, or a `reset`. This is the first, by the clock's absence: a waiting clock would need every reader to ask it whether it waits, and every reader already asks whether it is there (A11).

A game that calls neither has today's clock, from its first step.

**The game.** `parish::begin_run` calls `sim::begin_run` on the parish's seed in place of the clock and the outdoors; `parish::end_run`, at gameplay's exit, calls `sim::end_run`, in place of the `SimState`s taken off in `town`; its plugin calls `end_run` once as it is built, for the title; and `spiral::begin_run` no longer takes out a last run's storyteller, which is gone by then. The random stream's seed stays the game's.

**Asserts that change,** all on the workaround's own part: the two that the title's clock ran on (`examples/04_sexton/tests/game/clock.rs:51-60`, `:95-98`) now say the title has no clock. What each is for, a run that starts at its calendar's first dawn, is asserted as before.

### 2.8 A firing's rule (row 15)

`sim::on_firing(world, name, rule)`, a rule being `fn(&mut World, &Firing) -> bool`: run at each firing, after the event's cost is paid and its cue waits, with the clock reading the firing's own time. Rules run in the order they were registered.

- **In a skip**, any `true` lets it go on, a wake or a choice the rules raised is honoured, and every holder's next event is looked for again. All `false`, or no rule, ends it as today.
- No step runs in a skip, so what a step's systems do for who and what the rules changed is done at the firing. One they spawned enters the space it stands in, with that space's statuses. One they despawned gives up its place, its work and its lines. Whoever was at an object that went, or at an advert whose `when` no longer holds, stops there and chooses again, by the test a behaviour loses its choice by in live play. Whoever was in a space that went enters the one it stands in now, and spaces run outer before inner by the tree as the rules left it. Any other holder keeps the space the skip found it in, as today.
- **Ticked**, the rules run at the end of the firing's own step, after the pass, where the game's `enact` runs now, and the answer changes nothing. What a holder came to by then stands, and a delta lands at its last event, so a ticked hour and a slept one may differ by what one step held.
- A `skip` called inside a rule is refused, `SkipError::InFiring`. A rule begins and ends no run.
- A rule that sets a base, a line or a tag itself calls `sim::changed` after, as any game system does. What it queues lands at the first step after, so a cue's prefabs still spawn live (`D-330`), and an act it makes finds its witnesses then, its record saying the hour and the place it was done (§2.2).
- `explain_skip` still lists a watched holder's own events alone, not what a rule did to it: the storyteller's log has the firing.

An event for each firing would come after the hours its consequence should have changed (the roadmap's Step 11), and a catch-up still runs no storyteller.

**The game.** `spiral::enact` becomes that rule: its three events, no log read, always `true`. `pass` keeps its stops at each dawn (row 14) and at a graft's change. `Spiral::handled` goes, and with it a save's: the resource goes to version 2 with a step that drops the field, so the game's `SCHEMA` stays 10 and today's saves load. `stages` and `notebook` order by the storyteller's own system.

**Asserts that change:** the two on `handled` (`examples/04_sexton/tests/game/director.rs:114`, `:163`) go with it. None of `ten_days`'s does.

**What the player may see.** Ten idle days on the parish's seed (`ten_days.txt`) have the same fifteen events, and the discord ends at the same 0.441. The engine's, the lamps', the edict's and his own two fall at the same hours. The neighbours' come from 16 hours sooner to 26 later, and 10 events reach him in place of 11. The cause is the stop that goes: a skip's end ends every neighbour's activity and has each choose again (`kit/sim/activity.rs:361-377`), so today each firing in a slept night does that to the whole town. They move about as far already by when he goes to bed: on Step 5's tree, a minute later brings four events fewer and the neighbours' up to 19 hours later, and ten minutes later brings theirs from 16 hours sooner to 4 later (`bedtime.txt`; Q8).

One thing stays that `ROADMAP.md:187` lays on those stops: a slept night leaves the fifteen more rested than the same night ticked, 14.78 of `rest` against 14.33. It is 14.80 after this step, and a night with no firing gives the very same figures (`night.txt`), so it is the skip's own way of choosing, which reads no distance (`docs/known-issues.md:188`).

### 2.9 The decision, `D-36[0]`

One entry at the close: what §2.2 to §2.8 fix for later work. It amends `D-329` (what a record holds, that it is saved, `tell` and `tell_lie`), `D-315` (`when` and `act` on a rule, a speaker's name), `D-241` (a reaction's record), `D-319` (a World between runs has no clock) and `D-330` (a skip stops at a firing no rule answers). `D-353` stands.

### 2.10 Where this differs from the roadmap's Step 11

- No filter field over an event's other entity: `when` is it (§2.4). The follow-up at `roadmap.md:977` closes so.
- The records' migration is a version and a step that changes nothing (§2.2): an older save has no record to bring over.
- Row 15's recipes are in `sim` and `arpg` and row 8's in `rpg` and `sim`: the roadmap's "`rpg` and one other genre" is its first sentence's, and no other fixture has a storyteller (A15). `D-172` asks for two genres.

### 2.11 Documents

| Where | Says after |
| --- | --- |
| `docs/known-issues.md:24`, `:25`, `:241` | Out, Step 1: fixed |
| `docs/known-issues.md:187` | Tokens, threat tables and meetings are unsaved, records are saved; sharing tells an act once, and `tell` tells it on |
| `docs/known-issues.md:242` | "its four-record cap" becomes its cap |
| `docs/known-issues.md:188`, its sentence on abstract mode | What that costs a town, measured: §2.8's 14.80 against 14.33 (Step 6) |
| `docs/known-issues.md:230`, its example | A `sim_skip` on the title no longer moves a clock: it is refused there, for want of one, as the actions that need the run are (Step 5) |
| `docs/getting-started.md`, the kit's list | A line each for `acts` and `keep` with `tell` (Step 1), a rule's `when` and `act` (Step 2, in `:322`, whose last sentence says a condition is the game's Rust), `add_speaker_name` (Step 3), `explain_reaction` (Step 4, at `:328`), `begin_run` and `end_run` (Step 5) and `on_firing` (Step 6), the two in `:335` |
| `docs/getting-started.md:335`, its last sentence | A storyteller's check reads them at its own time, in a skip too (A16; Step 6) |
| `docs/getting-started.md:337`, its sentence on `Witnessed` | The act's number, place and teller, and whether it was made up, join the list (Step 1) |
| `DESIGN.md:592` | "no conditions on a rule" goes: a rule takes a `when` and, on `witnessed`, an `act` (Step 2) |
| `DESIGN.md:696`, `:742`, `:750` | A clause each: a speaker's name asked at run time (Step 3); records saved, kept by the hour and told on (Step 1); a skip runs on through a firing the game answers (Step 6) |

The game's two comments on a record that is unsaved (`law/mod.rs:9`) and names no teller (`notebook/mod.rs:19-20`) change in `acts.patch`. `docs/LLM_INDEX.md`, `AGENTS.md` and the template's have no room and need nothing.

## 3. Steps

**Every step 1 to 6** passes, each → exit 0: `cargo fmt --all -- --check`; `just capped just check`, which runs the game's suite, every recipe with its pinned digest and both examples' guards; `just repo-check`; `just api`, then `just api-check`. `/code-review medium` reads its diff before the commit. Each new test was seen to fail with the lines it guards undone (§2.1). A test the step adds or changes past its draft is seen to fail the same way, the failure quoted. Heavy commands go through `just capped`. It adds or turns its row in the forced-change log with its commit.

- `KIT` is `cargo test --locked -p tungsten-kit --lib --` and `UMB` the same of `tungsten`. After each, the names; the count it prints is the count of names given.
- `GAME` is `cargo test --locked -p example-04-sexton`: exit 0, `0 failed`, no assert changed but those §2.7 and §2.8 name, each quoted in the evidence row.
- `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`.
- **MOVED** → exit 0, printing the lines the step names and no other: against the last commit, each recipe or bench row with a digest line `new`, `gone` or `moved` and how many (`x2`), and each guard's count the same, by how much:

```sh
python3 -B -c "
import collections,json,subprocess as s
old=lambda p: s.check_output(['git','show','HEAD:'+p],text=True)
rows=lambda t: dict(l.rsplit(' ',1) for l in t.splitlines() if l and l[0]!='#')
for p in s.check_output(['git','ls-files'],text=True).split():
    lines=p.endswith('/digests.txt')
    if not lines and not ('/guards/' in p and p.endswith('.json')): continue
    a,b=[(rows if lines else json.loads)(t) for t in (old(p),open(p).read())]
    for word,keys in ('new',b.keys()-a.keys()),('gone',a.keys()-b.keys()),('moved',[k for k in a if k in b and a[k]!=b[k]]):
        if not lines: [print(p.split('/')[-1],word,k,b.get(k,0)-a.get(k,0)) for k in sorted(keys)]
        elif keys: print(word,*(f'{k} x{n}' for k,n in sorted(collections.Counter(k.split('#')[0] for k in keys).items())))"
```

A digest line is written by `TUNGSTEN_KIT_DIGESTS=write` on the recipes the step names alone, 02's state digest by the same variable on `guards_encounters`, then the counts by `TUNGSTEN_GUARDS_WRITE=1`, in that order: a moved state stops the counts' writing. **The guards run with `RUST_LOG` unset:** with it `off`, `pit` and 02's `boot` read fewer allocations than their pins and fail.

What has cost earlier plans a run, for this ground: `cargo test` takes one filter before `--` and exits 0 when none matches; events need an `EventCursor`, and a queue keeps one frame's; seconds are saved as whole milliseconds, since `serde_json` reads a float back a bit off; a field one step adds to a resource that a system takes out and puts back moves 02's byte pins; pass `Ok` itself to `.step(1, Ok)`.

### Step 1: Acts at a town's scale

- **Files:** Step 1's list in the header, as each step's below.
- **Change:** §2.2, §2.3; `acts.patch`; §2.11's lines. Row 67. Sets this plan's `status: in progress`.
- **Done-when:**
  - `KIT a_report_is_kept_told_with_its_teller a_lie_is_told_as_an_act_and_marked_one relations_say_how_many_acts_a_holder_keeps_and_how_long a_told_record_is_kept_through_a_save an_areas_entry_keeps_its_peoples_records a_world_without_an_act_saves_no_count news_of_a_gone_actor_evicts_no_live_opinion an_areas_entry_drops_an_opinion_whose_entity_did_not_come_back news_its_listener_would_have_forgotten_teaches_it_nothing a_full_listener_keeps_the_newest_by_the_acts_numbers a_save_from_before_records_loads_and_a_newer_builds_is_refused a_record_says_where_and_when_its_act_was_done a_cap_lowered_since_a_save_keeps_the_newest_it_remembers records_are_bounded_and_forgotten` → `14 passed`. The seventh and eighth are no longer ignored; the last stands but for its stale record's number, 0 for 999, since an older act has a lower one.
  - `UMB rpg::a_reported_theft_is_kept_told_through_a_save top_down::a_lie_told_to_the_keeper_is_a_told_poach_marked_one` → `2 passed`.
  - MOVED → six lines:
    - `new`, the two recipes, `x4` each;
    - `moved`, `x2` each, `rpg::a_seen_theft_sends_one_witnessed_each_seen_or_told`, `rpg::a_seen_theft_turns_the_constable`, `top_down::a_keeper_sees_a_poach_in_its_cone` and `top_down::a_keepers_sight_of_a_poach_is_one_witnessed`, whose states hold records, now saved;
    - `play.json moved allocated_bytes 180` and `play.json moved allocations 5`: 01 has no relations and makes no act, so this is the new area hook and saved resource, registered;
    - `moved encounters x1`, 02's row, its records saved too, and `encounters.json moved allocated_bytes 1632`, a record's longer form.
  - `GAME`.
- **Commit:** `feat(kit): a town's acts are kept by the hour, saved and told on`
- **Moves:** what MOVED prints; the census, 440 numeric fields to 442; the saved `relations`, to version 2, and a saved resource `acts`; `api/`.

### Step 2: A cue rule's `when` and `act`

- **Change:** §2.4; `rules.patch`; §2.11's lines. Row 68.
- **Done-when:**
  - `KIT a_witnessed_rule_filters_by_its_act_and_its_when a_rule_checks_its_event_its_filters_tags_and_its_actions` → `2 passed`.
  - `UMB rpg::a_theft_is_cried_by_night_alone top_down::a_keeper_knows_a_tallied_poacher_again` → `2 passed`.
  - MOVED → one line, `new`, the two recipes, `x2` each.
- **Commit:** `feat(kit): a cue rule asks when, of whom and about which act`
- **Moves:** what MOVED prints; `api/`.

### Step 3: A speaker's name at run time

- **Change:** §2.5; `names.patch`; §2.11's lines. Row 69.
- **Done-when:**
  - `KIT a_speakers_run_time_name_is_who_says_the_line` → `1 passed`.
  - `UMB rpg::two_keepers_of_one_entry_speak_under_their_own_names top_down::a_notice_speaks_under_the_name_the_player_typed` → `2 passed`.
  - MOVED → one line, `new`, the two recipes, `x2` each.
- **Commit:** `feat(kit): a speaker's name is asked of its entity as it speaks`
- **Moves:** what MOVED prints; `api/`.

### Step 4: A reaction's record

- **Change:** §2.6; `reaction.patch`; §2.11's lines. Row 70.
- **Done-when:**
  - `KIT a_reaction_records_its_rule_and_why_each_other_did_not_run a_cells_reactions_and_a_statuss_own_list_are_recorded` → `2 passed`.
  - `UMB rpg::a_brass_hands_snare_says_why_it_cut_nothing top_down::a_burning_meadow_says_what_lit_it` → `2 passed`.
  - MOVED → three lines: `new`, the two recipes, `x2` each; `play.json moved allocated_bytes -212` and `play.json moved allocations -12`, since a status's own list no longer copies its stimulus's name.
- **Commit:** `feat(kit): a reaction leaves a record of its rule and why`
- **Moves:** what MOVED prints; `api/`.

### Step 5: A run's clock

- **Change:** §2.7; `clock.patch`, the game's part in it; §2.11's lines. Row 8, `landed`.
- **Done-when:**
  - `KIT a_run_begins_at_its_calendars_start_and_none_runs_between a_holder_that_outlives_its_run_lives_on_in_the_next a_runs_end_takes_a_rooms_status_and_no_other_of_its_effect one_staged_between_runs_lives_in_its_room_from_the_next_ones_start a_second_runs_acts_count_from_one` → `5 passed`.
  - `UMB rpg::each_run_begins_at_the_vales_first_morning sim::a_colonys_second_run_begins_with_nothing_of_the_first` → `2 passed`.
  - MOVED → one line, `new`, the two recipes, `x2` each.
  - `GAME`; `rg -q 'SimClock::new|is_outdoors|remove_component::<SimState>' examples/04_sexton/src; test $? -eq 1` → exit 0.
- **Commit:** `feat(kit): a run has its own clock, and none runs between two`
- **Moves:** what MOVED prints; `api/`.

### Step 6: A firing's rule

- **Change:** §2.8; `firing.patch`, the game's part in it; §2.11's lines. Row 15, `landed`.
- **Done-when:**
  - `KIT a_skip_crosses_a_firing_its_rule_answers a_firing_no_rule_answers_ends_the_skip a_rule_may_not_skip a_rules_newcomer_joins_the_skip_and_one_it_ends_leaves a_rules_newcomer_lives_in_the_space_it_stands_in a_rule_that_takes_a_worker_ends_his_work_and_frees_his_place a_rule_that_takes_an_object_sends_its_user_elsewhere a_rule_that_closes_an_advert_ends_the_work_at_it a_hall_a_rule_raises_runs_before_the_room_it_holds a_ticked_firing_is_answered_at_the_end_of_its_step a_firing_check_ends_a_skip_at_its_time` → `11 passed`, the last as it stands today.
  - `UMB sim::a_slept_span_runs_through_the_watchs_firings_under_its_rule arpg::a_warlords_packs_are_met_inside_one_skip` → `2 passed`.
  - MOVED → one line, `new`, the two recipes, `arpg`'s `x2` and `sim`'s `x4`.
  - `GAME`, `a_save_that_counts_its_last_firing_loads` and the three of `ten_days` among its `ok`; `test "$(rg -c handled examples/04_sexton/src/features/spiral/mod.rs)" -eq 1` → exit 0, the migration's line alone; `CLI check` → exit 0.
  - `CLI run --script scripts/<s>.json` for `day` and `ten-days` → exit 0.
- **Commit:** `feat(kit): a game answers a storyteller's firing, and the skip goes on`
- **Moves:** what MOVED prints; the game's saved `spiral`, to version 2; `api/`.

### Step 7: Close

- **Change:**
  1. The decision (§2.9) under the tungsten-decision skill, a commit of its own, `docs(decisions): record the town's memory and the sim's two debts`, with each amended entry's marker and the index rows.
  2. The roadmap: Step 11's plan line to `law-kit`, landed; its evidence row; rows 8, 15 and 67 to 70 checked against their commits; the follow-up at `:977` out. `ROADMAP.md`: the Later lines this lands out (`:154`, `:174`, `:176`, `:184`, `:187`), `:175` cut to its second half, a rule's filter by its subject's prefab, and the Now line to Step 12's plan, `law`. This plan's own follow-ups go where each says.
     A skipped step makes this a partial close, since `roadmap.md:428` asks for every test and recipe this plan names. Step 11 stays open there, its row naming what is missing; the skipped step keeps its row, its follow-up and its Later line, with the finding; the commit reads `docs: close law-kit, sexton step 11 in part`; and the Now line and the next prompt are a plan for what is missing, before `law`.
  3. The checks, a release build for the owner, this plan deleted.
- **Done-when:** `cargo test --locked -p tungsten-kit` → exit 0; `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, the two recipes of each step that landed `ok`; `GAME`; `cargo test --locked -p example-01-platformer --test game guards` → exit 0; `test "$(tokei examples/04_sexton/src/features -t Rust -o json | jq .Rust.code)" -lt 10976` → exit 0 once Step 5 or 6 has landed, both numbers quoted; `just check`, `just repo-check`, `just ctx` and `just smoke` → exit 0; `CLI run --script scripts/<s>.json` for all eight in `scripts/` → exit 0; `rg -q 'plans/sexton/law-kit' ROADMAP.md docs crates examples; test $? -eq 1` → exit 0.
- **Commit:** `docs: close law-kit, sexton step 11 landed`
- **Ends with:** the commits, the evidence, what the owner should try, about five minutes from the release build (a New Game after a minute on the title, which opens at the first dawn; a night slept through an edict, whose hour the notebook and the notice give; a save made before this step, continued), what §2.8 says of the neighbours' hours, and Step 12's plan prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Whether being told wakes the listener's mind, as seeing does | No: it chooses at its next look. Step 12 asks for more if a Warden answers late |
| Q2 | Whether the `witnessed` cue plays for a told act | No (`D-353`). A game that wants it reads the event, `told` on it |
| Q3 | Whether the liar keeps a record of the lie | No. It would be an act they witnessed, which sharing would tell. The mark and their name on the listener's record are what Step 12 reads |
| Q4 | Whether `keep` should be a field of the act, not of its holder | The holder's: a clerk remembers what a passer-by forgets. An act's own `forget` stays for a holder that gives none |
| Q5 | Whether a rule may see that a skip, not a step, is running it | No: it does the same thing at the same hour either way. That is the point of it |
| Q6 | Whether `begin_run` reseeds the kit's random stream | No: `KitRng` is the kit's, not the sim's, and a game without the sim has one. The game's own line stays |
| Q7 | A row whose payment stops | It stays as it is in the log with the finding, the others land, and the close is a partial one (Step 7), which names what Step 12 then lacks |
| Q8 | Whether the neighbours' other hours (§2.8) are a payment that "would change how the game plays", which the roadmap's §2.5 leaves worked around | No. The roadmap's Step 11 asks for the skip that goes on; no rule, number or line of the game changes, its asserts hold, and going to bed ten minutes later moves these hours about as far. What goes is the way round's own disturbance of a sleeping town. The close tells the owner |

## 5. Invariants

- **May move:** each digest line, state and count §3's MOVED lines name, and no other; the census's 440 to 442; the saved `relations` and the game's `spiral`, each to version 2, and the new saved resource `acts`; `api/`; the game's asserts §2.7 and §2.8 name. Each new value is in its step's evidence row; a skipped step moves none of its own.
- **Must not move:** every other pinned digest line and count; the goldens; 01's, 03's and the template's code, data and tests; a rule, a `relations`, a speaker, a reaction or a game that uses none of the new fields and calls; any perf row's workload; how the game plays, but for what §2.8 says of a firing: its consequence at its own hour, and a town that sleeps through one as it ticks through it.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and carry on. A later patch is applied by hand where a file the two share (`lib.rs`, `ai/acts.rs`, `sim/mod.rs`, `spiral/mod.rs`, a test or recipe file, the digests) does not take it. Each step was left out in turn and the rest type-checked with its tests. Only two need more by hand:
  - Without Step 1, Step 5 leaves out `end_acts`, with its import and its call in `sim/run.rs`, and `a_second_runs_acts_count_from_one`, so its `KIT` prints `4 passed`.
  - Without Step 5, Step 6 keeps `Storyteller` among the game's imports, for the start that fails (`game/spiral/mod.rs:172`), and brings the helpers `raided`, `warm_shack` and `lodger` to `kit/tests/sim_skip.rs` itself, without the imports `EffectInstance` and `Effects`, which Step 5's tests alone use.
- A pinned digest line, a count or a golden §5 does not name moves: the step stops, since that is a change of behaviour this plan did not name.
- A gap proves larger than its row's size, or needs a new dependency or a change of the core/render seam: the step stops with the finding (the roadmap's Step 11).
- A step would need an assert of the game changed that §2 does not name: it stops, and its row stays `worked around`, saying so.
- A forced pin outside a step's list (a census count, a pinned list) joins it with its reason; functional code outside the list stops the step.

## 7. Critique

**Round 1,** 2026-12-27. gpt-6.3-astra through Codex at xhigh, `--repo`, read at `9a09a2ce` with this plan untracked, under a focus file naming §2.8, §2.7, §2.2 with §2.3 and §2.4, each with its draft, then §3's checks, §2.10 and Q8. Ten findings: eight right, one right that stands as it is, one half right. Seven changed the drafts, whose new tests each fail with their mechanism undone, and every suite ran again (§2.1). Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 296.8 s, tokens in 2415088 (cached 2302101), out 11063 (reasoning 2247), commands 28, output 410.6 KB (largest 26.8 KB), usage 5h 2% → 36%, week 0% → 6%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. A worker a rule despawns inside a skip leaves its line on its object and its place held | `kit/sim/activity.rs:504-518`; `kit/ai/smart.rs:2509-2511` | Right | The skip does at the firing what a step's systems do for who and what went (§2.8), in `firing.patch`; two tests in Step 6, a worker's and an object's |
| 1.2 | High. A newcomer joins the skip and no space, so it reads the outdoors in a heated room | `kit/sim/spaces.rs:1430-1444`; `kit/sim/pass.rs:816-821` | Right | It enters the space it stands in at the firing, as does whoever stood in a space that went (§2.8); a test beside the same hours ticked |
| 1.3 | High. Ticked, a rule cannot undo what the firing's own step already processed | `kit/sim/storyteller.rs:768-773`; `kit/sim/pass.rs:3095-3100` | Right, and it stands: it is the game's `enact` today, and one step is the most it can differ. A check run between two holders' events would change the pass for every storyteller, which is more than row 15 | §2.8 and `on_firing`'s doc say it; a test in Step 6 holds the bound |
| 1.4 | High. An older build keeps an unloaded area's records and drops `acts`, and their age with it | `core/save/world.rs:873-875`, `:1909-1915`, `:2359-2370` | Right | `relations` to version 2 with a step (§2.2, §2.10); a test in Step 1 |
| 1.5 | High. News its listener would have forgotten moves an opinion and sends `Witnessed`, and leaves a record nothing reads | `acts.patch`'s `hear` and `keep` | Right | Refused whole, in sharing too (§2.3); a test in Step 1 |
| 1.6 | Medium. In a skip, where seconds stand still, a full listener can lose a newer act for an older one | `kit/ai/acts.rs:466-479` | Right | The act's number orders them (§2.2); a test in Step 1 |
| 1.7 | Medium. A holder that outlives its run keeps its bands' tags with no owner, and never starts again | `kit/sim/pass.rs:2513-2537`, `:3352-3364`; `kit/damage/effects.rs:6773-6780` | Right for a game's; no recipe or example keeps one | §2.7 says what it keeps and loses, and `clear` does it; a test in Step 5 over two runs |
| 1.8 | Medium. The next run counts its acts on from the last one's, and so does a restore of a save without `acts` | `clock.patch`; `core/save/world.rs:2513-2516` | Right | A run's end and a restore both drop the count (§2.2, §2.7); tests in Steps 1 and 5 |
| 1.9 | Medium. MOVED reads a set of recipes, so a line gone beside one moved shows nothing, and neither does a guard's key gone | §3's script | Right | It compares whole keys both ways and counts a recipe's lines |
| 1.10 | Medium. Unchanged asserts do not show that the game plays as before, which the roadmap's §2.5 asks | `ten_days.txt`; `roadmap.md:189` | Half right: nothing said how far these hours move already | A control on Step 5's tree: his bed one or ten minutes later moves them about as far (§2.8, `bedtime.txt`). Q8's default stands |

**Round 2,** the same day, since round 1 changed mechanisms. The same critic at xhigh, `--repo`, read the plan at `9a09a2ce` without this section and the log, under a focus file naming round 1's changes and what it left standing. Ten findings: nine right, one half right. All ten changed the drafts or this text, and each mechanism has a test that fails with it undone. No third round. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 328.2 s, tokens in 2751736 (cached 2638557), out 10764 (reasoning 2753), commands 28, output 410.2 KB (largest 21.6 KB), usage 5h 36% → 66%, week 6% → 10%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High. A survivor's status of two hours becomes permanent | `kit/damage/effects.rs:5279-5284`; `kit/sim/pass.rs:1257-1275` | Right | Its statuses that move in world time end with the run, as no one outside world time may hold one (§2.7); Step 5's survivor carries one |
| 2.2 | High. A record's `point` is read at the next pass, when its actor may be elsewhere | `kit/ai/acts.rs:274-275`, `:359` | Right | Taken as the act is made (§2.2); a test in Step 1, with a victim who saw nothing |
| 2.3 | Medium. Once a space goes or comes, the others keep their old order, and one may read its former parent | `kit/sim/spaces.rs:946-955`, `:1122-1137` | Half right: the order. That a room reads its former parent until its own next event is live play's way too | The order is taken again (§2.8), with a test in Step 6; the other is a follow-up |
| 2.4 | Medium. A firing that closes an advert leaves its worker at it | `kit/ai/smart.rs:1570-1577`, `:2535-2546` | Right | A behaviour's own test for a lost choice and the step's own sweep run at the firing (§2.8); a test in Step 6 |
| 2.5 | Medium. One spawned in a room between runs never has the room's status | `kit/sim/spaces.rs:1226-1239`; `kit/damage/effects.rs:5279-5284` | Right | It enters again at the run's first step (§2.7); a test in Step 5. No membership at all without a clock was tried first, and `the_weight_reads_its_lines_in_the_candidates_context`, a World with spaces and no clock, failed |
| 2.6 | Medium. A run's end takes a survivor's own instance of a room's effect with the room's | `kit/damage/effects.rs:3493-3500` | Right | One instance of each goes, as walking out would end (§2.7); a test in Step 5 |
| 2.7 | Medium. A save's records outnumber a cap lowered since | `core/save/world.rs:2236-2243` | Right | Trimmed as they load, the forgotten first (§2.2); a test in Step 1, by a restore and an area's entry |
| 2.8 | Medium. An act of someone whose area just unloaded can still be told | `core/save/world.rs:1628-1642` | Right | Such a record counts as forgotten at once (§2.2); `an_areas_entry_keeps_its_peoples_records` tries it before the next step |
| 2.9 | Medium. A save without `acts`, restored over a World with records, gives their numbers again, and the next act is refused as known | `kit/ai/acts.rs:456-462`; `core/save/world.rs:1399-1406` | Right, though core asks for a fresh run there | The records go with the count (§2.2); the test runs on to an act that is witnessed |
| 2.10 | Medium. Step 1 skipped breaks a test of Step 5's, Step 5 skipped an import of Step 6's, and Step 6 skipped leaves the roadmap's done-when unmet | §6; `game/spiral/mod.rs:169-172`; `roadmap.md:428` | Right | Each tree with one step left out was type-checked, and §6 says what each takes; Step 7 and Q7 tell a partial close from a whole one |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-27 | done | **`acts.patch`**, every line read and taken, with three changes from the review and §2.11's lines. `KIT` with its fourteen names → `test result: ok. 14 passed; 0 failed`; `UMB` with its two → `ok. 2 passed; 0 failed`; `GAME` → exit 0, `235 passed; 0 failed`, no assert changed. **MOVED** → exit 0, its six lines and no other: `new rpg::a_reported_theft_is_kept_told_through_a_save x4 top_down::a_lie_told_to_the_keeper_is_a_told_poach_marked_one x4`; `moved` the four named recipes, `x2` each; `play.json moved allocated_bytes 180`; `play.json moved allocations 5`; `moved encounters x1`; `encounters.json moved allocated_bytes 1632`. `cargo fmt --all -- --check`, `just capped just check` (`7811 tests run: 7811 passed (3 slow), 70 skipped`, then the doc tests), `just repo-check`, `just api` (15 lines join `tungsten-kit.txt` and 2 `tungsten-kit-components.txt`, none goes) and `just api-check` → exit 0. **`/code-review medium`**, four findings, each checked against the code. (1) Right, fixed: a restore kept the records made after the save by a named holder the save found unchanged, since such a save says nothing of it; `resume_acts` now drops the records of any holder the `relations` system has met since it was put. (2) Right, fixed: trimming records on an area's entry attached the calendar again, which would have marked a phase as seen and lost its `PhaseBegan` and its cue; the call is gone. (3) Right, fixed: a lie's place that is no finite number would have made its save unreadable; it is kept as no place. (4) Right, and it stands: a resident or a population member comes back from its row as another entity, so records of its acts no longer name it, as opinions of it do not (`D-330`); a sentence in the known issues says so. Two tests go past the draft, and each fails with its change undone: `a_world_without_an_act_saves_no_count`, `assertion failed: !kept(&world, clerk)`; `a_lie_is_told_as_an_act_and_marked_one`, `no place, which no save could hold` with `left: Some(Vec2(8.0, NaN))`, `right: None`. **Found by Step 2's review in this step's code** and fixed in a commit of its own, `fix(kit): an act seen stays over news told while it waited`: an act waiting for its pass has a lower number than news told meanwhile, so a full holder put out the act it had just seen, and lost its opinion, reputation, cue and event with it; `keep` now makes room for an act seen before it joins. `an_act_seen_is_kept_over_news_told_while_it_waited` fails without it: `it was the victim`, `left: 0`, `right: -60` | `target/sexton/law-kit/step-1/` (machine-local) |
| 2 | 2026-12-27 | done | **`rules.patch`**, every line read and taken, with the review's two changes and §2.11's lines. `KIT` with the plan's two names and the review's two → `test result: ok. 4 passed; 0 failed`; `UMB` with its two → `ok. 2 passed; 0 failed`; `GAME` → exit 0, `235 passed; 0 failed`. **MOVED** → exit 0, one line: `new rpg::a_theft_is_cried_by_night_alone x2 top_down::a_keeper_knows_a_tallied_poacher_again x2`. `cargo fmt --all -- --check`, `just capped just check` (`7816 tests run: 7816 passed (3 slow), 70 skipped`, then the doc tests), `just repo-check`, `just api` (2 lines join `tungsten-kit-components.txt`, none goes, and `tungsten-kit.txt` is as it was) and `just api-check` → exit 0; one doc comment was wrapped again after `just check` and before the others ran. **`/code-review medium`**, two findings, each checked against the code and shown by a test that failed. (1) Right, fixed: a grouped rule's `when` was read again as the rule ran, so what an earlier rule of the step did could leave a subject with neither its group's choice nor the rule under it; it is read once, as the group chooses. `a_groups_choice_by_its_when_stands_for_each_subject_of_a_step` without it: `left: [1, 0]`, `right: [2, 0]`. (2) Right, and in Step 1's code, whose row has it and its commit. Found beside them and left, since §5 keeps a rule that uses none of the new fields as it stands: a grouped rule's `flags` is read twice in the same way (Follow-ups) | `target/sexton/law-kit/step-2/` (machine-local) |
| 3 | 2026-12-27 | done | **`names.patch`**, every line read and taken, with three sentences the review added to `add_speaker_name`'s doc and §2.11's lines. `KIT a_speakers_run_time_name_is_who_says_the_line` → `test result: ok. 1 passed; 0 failed`; `UMB` with its two → `ok. 2 passed; 0 failed`; `GAME` → exit 0, `235 passed; 0 failed`. **MOVED** → exit 0, one line: `new rpg::two_keepers_of_one_entry_speak_under_their_own_names x2 top_down::a_notice_speaks_under_the_name_the_player_typed x2`. `cargo fmt --all -- --check`, `just capped just check` (`7819 tests run: 7819 passed (3 slow), 70 skipped`, then the doc tests), `just repo-check`, `just api` (2 lines join `tungsten-kit.txt`, none goes) and `just api-check` → exit 0. **`/code-review medium`**, two findings, both right about the code and both standing, since they are §2.5's rule: whose name is asked is read from the line's `speakers` ID alone. So (1) a line of someone who is neither of the two is asked of the listener, and (2) where two of one entry talk, a line of the listener's is asked of the speaker. The function's doc says both now, and the way round each: an entry of its own for the one who answers, and for a third a function that finds the name without the entity | `target/sexton/law-kit/step-3/` (machine-local) |
| 4 | 2026-12-27 | done | **`reaction.patch`**, every line read and taken, with the review's change and §2.11's lines. `KIT` with its two names → `test result: ok. 2 passed; 0 failed`; `UMB` with its two → `ok. 2 passed; 0 failed`; `GAME` → exit 0, `235 passed; 0 failed`. **MOVED** → exit 0, its three lines and no other: `new rpg::a_brass_hands_snare_says_why_it_cut_nothing x2 top_down::a_burning_meadow_says_what_lit_it x2`; `play.json moved allocated_bytes -212`; `play.json moved allocations -12`. `cargo fmt --all -- --check`, `just capped just check` (`7823 tests run: 7823 passed (3 slow), 70 skipped`, then the doc tests), `just repo-check`, `just api` (120 lines join `tungsten-kit.txt`, none goes) and `just api-check` → exit 0. **`/code-review medium`**, two findings. (1) Right, fixed: a tile's record named an output as run where the cell took none of it, as a status built there from nothing; it is `skipped` now, with why. `a_cells_reactions_and_a_statuss_own_list_are_recorded` without the change: `left: None`, `right: Some("the cell took none of it")`. A status, damage or a spawn on an entity is a request its own system answers later, and `OutputRecord`'s doc says the record tells only that it was made. (2) Right, and it stands: reactions share `KitExplain`'s one ring with hits, choices and skips (§2.6), so a busy fire pushes older records out; the resource's doc says so and names `with_capacity`, and Step 12's plan sizes the game's (Follow-ups) | `target/sexton/law-kit/step-4/` (machine-local) |
| 5 | 2026-12-27 | done | **`clock.patch`**, every line read and taken, with the review's two changes and §2.11's lines. `KIT` with the plan's five names and the review's one → `test result: ok. 6 passed; 0 failed`; `UMB` with its two → `ok. 2 passed; 0 failed`; `GAME` → exit 0, `235 passed; 0 failed`; the plan's `rg -q` for the three ways round in `examples/04_sexton/src` finds none, its `test $? -eq 1` → exit 0. **MOVED** → exit 0, one line: `new rpg::each_run_begins_at_the_vales_first_morning x2 sim::a_colonys_second_run_begins_with_nothing_of_the_first x2`. `cargo fmt --all -- --check`, `just capped just check` (`7831 tests run: 7831 passed (3 slow), 70 skipped`, then the doc tests), `just repo-check`, `just api` (2 lines join `tungsten-kit.txt`, none goes) and `just api-check` → exit 0. **`/code-review medium`**, four findings, each checked against the code. (1) Right, fixed: a holder that outlives its run and stands still was never taken into its room again, since the index had checked where it stands; a run's end now forgets what it checked. `a_holder_that_outlives_its_run_lives_on_in_the_next`, given a newcomer the index meets first, without the change: `assertion failed: has(&world, "status.hungry") && has(&world, "status.fed")`. (2) Right, fixed: a mind's wait in world hours kept the end it had on the last run's clock; it begins again. `a_wait_in_world_hours_begins_again_with_the_next_run` without it: `left: None`, `right: Some(1800000)`. (3) and (4) Right, and they stand: food that outlives a run reads fresh until the new clock passes the minute it was made, and food laid with no clock is never stamped. Their fix is in two files outside this step's list and no example's data spoils, so `end_run`'s doc says both and the Follow-ups keep them. Nothing else on an entity holds a world time across a run (searched) | `target/sexton/law-kit/step-5/` (machine-local) |
| 6 | 2026-12-27 | done | **`firing.patch`**, every line read and taken, with what the reviews changed and §2.11's lines. `KIT` with the plan's eleven names and the reviews' nine → `test result: ok. 20 passed; 0 failed`; `UMB` with its two → `ok. 2 passed; 0 failed`; `GAME` → exit 0, `236 passed; 0 failed`, `a_save_that_counts_its_last_firing_loads` and the three of `ten_days` among its `ok`; `test "$(rg -c handled examples/04_sexton/src/features/spiral/mod.rs)" -eq 1` → exit 0; `CLI check` → exit 0; `CLI run --script` for `day` and `ten-days` → exit 0. **MOVED** → exit 0, one line: `new arpg::a_warlords_packs_are_met_inside_one_skip x2 sim::a_slept_span_runs_through_the_watchs_firings_under_its_rule x4`. `cargo fmt --all -- --check`, `just capped just check` (`7853 tests run: 7853 passed (3 slow), 70 skipped`, then the 332 doc tests), `just repo-check`, `just api` (three lines more in `api/tungsten-kit.txt`: `on_firing`, `FiringRule` and `SkipError::InFiring`) and `just api-check` → exit 0. The first `just check` stopped at clippy, which called one local's type in `catch_up_at_once` too complex; that list is sorted by a cached key now, the same holders in the same order (the sim's 186 tests pass, and the settle's own still fails without it), and everything above ran after it. **`/code-review medium`** four times, of the draft and then of each round's fixes: sixteen findings, all but the first about someone brought back, each checked against the code. Eleven right and fixed, each by a test that failed on the code it read. *The draft:* (1) ticked, a rule's change was dated at the firing, while a room's event later in that step still waited to reach who is in it; it lands at the step's end now, a departure from §2.8's "a delta lands at its last event" (`a_ticked_rule_finds_everyone_at_its_steps_end`: `changed before it settled`, `mark`'s assert). (2) Someone brought back got their room's statuses twice and kept those of the room they were saved in; they enter by the membership's own code (`one_a_rule_brings_back_is_in_one_room_at_a_time`: `warmed since 07:19: 5.69999… against 4.69999…`). (3) They lived the hours after the firing twice (`one_brought_back_in_a_skip_lives_each_hour_once`: `left: 2.0`, `right: 1.0` of a meal). *Round two:* (4) so did one brought back just before a skip began (6.6 hours at the mill for 4.7). (5) What a rule did to them came before their time away, so a delta went (`a_rule_changes_one_it_brings_back_after_the_time_they_were_away`: `0 hours at the mill`). (6) A rule's change to an object they had used stopped a debug build (`a_rule_changes_what_one_it_brings_back_worked_at_from_the_firing`: `mark`'s assert). (7) Their room did not count them until its next event (`a_room_counts_one_a_rule_brings_back_from_the_firing`: `0.05 hours' smoke` for 2). (8) The skip's band crossings went out of order (`a_skips_crossings_keep_their_order_past_one_a_rule_brings_back`). *Round three:* a skip that began as they came back (9) lost what woke them while away and (10) rang a cue as it settled the rest (`a_skip_catches_up_whoever_is_just_back_as_a_skip_does`: it ran on to 10:00 for 9:00; 1 bell). *Round four:* (11) a wake from their time away ended the skip before the firing it had run through (`a_skip_ends_no_earlier_than_a_firing_it_ran_through`: it ended at 8:30, `left: (30600000, Wake(…), …)`, for one at 10:18, `right: (37080001, Wake(…), …)`). Three stand, as the sim's own rules (Follow-ups): two that one rule brings back do not meet while away, since each is caught up as `promote` returns; a room keeps its past for 64 steps and the event before, so the settle before a catch-up cuts it as any event does; and what they did at an object counts from its last event. The last two were about a try at the second of those three, taken back | `target/sexton/law-kit/step-6/` (machine-local) |

## Follow-ups

- Step 12's plan: what the law reads from a record (`teller`, `lie`, `point`), how large a ring it gives `KitExplain` or whether its purge takes a `handler`, the notebook's line for who told him (`notebook/mod.rs:18-20`), and `acts` and `keep` for a Warden, a neighbour and the Prior.
- Found beside this work and left: a space despawned outright leaves its occupant statuses on whoever was in it, ticked and slept alike, since what would end them is read from the space (`kit/sim/spaces.rs:1414-1421`). A line in the known issues at the close.
- Found by Step 2's review and left, a line in the known issues at the close: a grouped cue rule's `flags` is read as its group chooses and again as the rule runs, so a flag an earlier rule of the same step sets can leave a subject with neither the group's choice nor the rule under it (`kit/react/cues.rs`, `match_rules`). Tried: two witnesses of one theft and a rule that sets the flag its own `flags` forbids; the second witness had neither (`left: [1, 0]`, `right: [2, 0]`). `flags` was so before this plan, and `when` is read once.
- Found by Step 5's review and left, a line in the known issues at the close: food keeps the minute it was made across a run's end. A survivor's reads fresh until the next run's clock passes that minute, and food a scene lays with no clock is never stamped, so it does not spoil until a bag takes it (`kit/items/inventory.rs`, `kit/items/ground.rs`). `end_run`'s doc says both, with what a game does. No example's data has `spoils`.
- Found by the second critique and left, a line each in the known issues at the close:
  - A room whose parent changed, by a hall raised round it or taken away, reads the former one until its own next event, in live play and a skip alike: nothing marks it (`kit/sim/spaces.rs:1122-1137`). Tried: a room kept its gone hall's 30 °C for 59 minutes.
  - Inside a skip an advert's `when` on the hour, the day or a world's stat reads the clock as the skip began, since a skip moves it at its end (`kit/story/condition.rs:565-584`). Tried: a mill open from 8 to 9 was worked for five and a half hours of a skip from 8:01 to 14:00. No advert of the game's asks the hour.
- Found by Step 6's reviews and left, a line each in the known issues at the close. All but the last are a resident's brought back, and no example has residents but 02's `areas`, which has no storyteller:
  - Two that one rule brings back each live their time away as if the other were not there: each is caught up as `promote` returns, so that what the rule does next comes after it. `on_firing`'s doc says so.
  - Outside a rule the time away waits for the residents' next tick, as before this plan (`kit/sim/activity.rs`, `arrived`). A system that changes them in the same step stops a debug build at `mark`'s assert, and a delta it gives takes the place of those hours. Tried: `fatigue` 10 where 12.25 was due. A change waiting on an object they had used moves back to when they used it, or stops a debug build. Tried: 0.74 of craft where 0.08 was due. And the room they were saved in counts them again only at its own next event (`kit/sim/spaces.rs`, `membership`). Tried: 0.05 of smoke from two hours of one occupant.
  - They read the room they lived in at their own events alone, and no further back than it keeps, 64 steps and the event before: a jump between two of theirs is seen from the next. Tried: fifty more of smoke at nine, for a worker with no event until 10:18, left 6.4 of soot where 72 was due. What they did at an object counts from its last event. An area's own catch-up runs its rooms and its objects too.
  - `occupants` declared with bounds alone is not kept: the sim runs a stat with a rate, a source, a line or a band (`kit/sim/pass.rs`, `runs`). A band on it is enough.
- Step 12's data: the town's ground has no `material` tag and `blight.json` grants none, so a purge's fire has nothing to answer to until both do.
