# Roadmap redo

The plan of record from Phase 6's tail to 1.0, adopted on 2026-10-25 (`D-215`); [ROADMAP.md](../../ROADMAP.md) holds the status. It replaces the 1.0 roadmap after Phase 6. It brings the workflow cutover forward into Phase 6's tail and the cheap, high-leverage fixes and agent tooling to the head of Phase 7. It reworks the benchmark suite in two parts, and replaces today's Phase 7 with three phases (Seams, Genres, Release), defining 1.0 as a fully featured engine, tooling and kit rather than a frozen API. Written from the owner's review session of 2026-10-22 and 2026-10-23 at `6773e75` (0.101). The transition session of 2026-10-25 rechecked it at `bb1e4c0` (0.107), after M81–M85 and 0.107 had landed under the old flow, and folded in the [paper designs](paper-designs.md). Facts marked `@be16369` were measured at that commit; facts marked `@bb1e4c0` moved since the draft, with the draft's figure beside them. The same session adopted it and put H1 in place.

- **status:** in progress
- **goal:** Re-aim 1.0 at the bottleneck example 01 measured, the cost of making a game, not engine speed or API stability, and do the work that pays back soonest first:
  1. Health in two parts: the cutover's essentials (H1) before 01's remaining stops, the rest (H2) once the quick wins and tooling give it real tasks. A third, H3 (8.15, added 2026-11-30, `D-324`), on what a session's context costs.
  2. Phase 7, Seams: quick wins, agent tooling and the benchmark runner first; then the analysis pass and the paper designs; then the engine, kit, template and level work they scope, with physics and slopes before saves, a chemistry-style interaction model, and saves the engine does for the game; then a CPU and a GPU performance pass.
  3. Phase 8, Genres: the systems a story-driven RPG, a shooter with complex enemy AI, an action RPG (added 2026-10-28, `D-218`) and simulation games (added 2026-11-27, `D-316`) need, an isometric view and floors for the last two (added 2026-11-30, `D-321`), NPCs' movement patterns and encounters (added 2026-11-30, `D-323`), a workflow health pass (added 2026-11-30, `D-324`), tooling for the art and sound agents generate (added 2026-12-05, `D-334`), a debug and a perf pass on the kit's Phase 8 systems (added 2026-11-28, `D-318`), then 01 refreshed on them.
  4. Phase 9, Release: the benchmark expansion pass with budgets, performance, quality, docs and tests, release candidates, 1.0. Before it, one game built on the engine as its proof (added 2026-12-17, `D-352`), on [its own roadmap](sexton/roadmap.md).
- **non-goals:**
  - Edits outside this file before adoption: the register, `roadmap.json`, decisions, workstream files, the Phase 7 rewrite, skills.
  - Changes to the example stops from `e01quick2` on, beyond carrying them into `ROADMAP.md`.
  - Dates and time estimates.
  - Each step's mechanisms: its own plan specifies them from the tree of its day.
  - Implementation.
- **files to touch:** This file while it is a draft. At adoption (ordered step 3): `docs/plans/1.0/implementation-plan.md` (§2, §5, §6, §10), `docs/plans/1.0/roadmap.json`, `docs/plans/1.0/README.md`, `docs/plans/1.0/acceptance-game.md`, `docs/plans/1.0/w04-api-freeze.md`, `docs/plans/1.0/workflow.md`, `docs/plans/1.0/release-checklist.md`, `docs/plans/1.0/w13-kit.md` (§14), `docs/plans/1.0/backlog-1.x.md` (the `--genre` note), `docs/plans/phase7-rewrite.md` (superseded and archived), `DECISIONS.md` and `docs/DECISION_INDEX.md` (one entry, §9). H1 then creates `ROADMAP.md` and edits what §4's rows name.
- **ordered steps:**
  1. The owner reads this draft and answers or accepts the open questions (§10). Done 2026-10-23 and 2026-10-25.
  2. M81 (`e01g`) releases. Done, with M82–M85 and 0.107 after it.
  3. The transition session, 2026-10-25: recheck every `@be16369` and `@6773e75` fact and §9's list against the tree; fold in the paper designs; one critique round; write the decision entry; adopt §3's order; archive the Phase 7 rewrite. H1 follows in the same session if it fits, otherwise in the next. Done 2026-10-25 (`D-215`), H1 included, ending with 0.108.
  4. `e01quick2`, `e01tomes` and the later example stops run under H1; the first that draws new art is the first trial of §6's asset sessions.
  5. Phases 7, 8 and 9 in §3's order, re-cut after each game finding (H1's habits), with Sexton between Phases 8 and 9 (`D-352`).
- **done-when:**
  - Every open question in §10 has an owner answer or a stated default.
  - The transition session has rechecked the facts, written the decision entry and adopted, changed or rejected §3's order.
  - H1 is in place before `e01quick2`, and 0.108 is the old pipeline's last release.

## Context digest

- On 2026-10-25, 0.107 is out (M81–M85 landed as 0.102–0.106 under the old flow). Six example stops remain: `e01quick2`, `e01tomes`, `e01foes`, `e01sfx`, `e01hollow` and `e01flask`, the first and the last four from the owner's notes of 2026-10-25 (uncommitted records of that day). Then come the Phase 6 QA pass and the feature gate ([implementation plan](1.0/implementation-plan.md) §4, §2).
- The [paper designs](paper-designs.md) ran on 2026-10-23 (7.6): 37 register rows, folded into §3 by their `P7-` and `P8-` IDs.
- Today's Phase 7 is C1, W4b and the freeze gate, C2, W7b/W9b/W9c, C3 and the 1.0 gate (§5 there). The [Phase 7 rewrite](archive/phase7-rewrite.md) restructures it into performance work before the freeze and a process reset after it. Neither has a game-development pass.
- The feature gate cannot pass as written: it needs the acceptance game to play from a package in its own repository, which was never started. The owner now treats example 01 as the acceptance game.
- 01 is a sandbox on the template (`D-194`); the template's sample is a small top-down game. They are the kit's two consumers.
- Two earlier overhauls already changed the process: the 0.66 project-health pass (2026-10-13) and the Phase 7 rewrite draft (2026-10-16). No Phase 7 stop has started. §2 says what this redo keeps from each.
- §9 lists what adoption supersedes; nothing changes before it.

## 1. Why: what example 01 measured

From the owner's review session's four code sweeps (levels, physics, kit and tagging, assets) at `be16369`, a fresh-context recheck at `6773e75`, and the transition session's recheck at `bb1e4c0` (0.107, 2026-10-25). Figures are `bb1e4c0`'s; a figure that moved carries `@bb1e4c0` and the draft's figure in parentheses. Outside `examples/`, M81–0.107 changed only the kit (M83's animator fix, M84's controller shove and step climb, `D-213`) and one repository check. Everything else grew in 01: its `src/` went from 21,488 to 27,051 lines (`wc -l`; M81 alone added 2,935) and its tests from 14,796 to 18,933.

- **Process.** M32–M85 ran in three weeks (2026-10-04 to 2026-10-25), each with a plan, a decision entry, a changelog section, a register row and a catalog stop; 0.107 shipped a fix with a changelog section only. M78's ten quick fixes touched six record files under `docs/plans/1.0/`, and its release added the changelog, a decision entry, its index row and known issues. M79–M85's releases each touched 4–7 files under `docs/plans/1.0/` and 8–12 record files in all. `D-158` carries seven amendments (`@bb1e4c0`; six). Level C, with its API critique, exists "because the freeze makes API taste expensive to fix later" ([workflow](1.0/workflow.md) §4). A milestone whose code touches benchmark rows shows them not regressed, so 29 of M32–M78 ran capture sittings, and M81 of M79–M85; the rewrite's R10 already proposes counter guards in their place.
- **Kit.** About 17.7k lines of 01's gameplay are its own Rust (`@bb1e4c0`, tokei's lines in `src/features/`; 13.6k at `6773e75` by the same count, the closest to the draft's 13.5k), against about 2.5k of data (`assets/data/`). Element reactions are restated at seven delivery sites (`@bb1e4c0`; six at `be16369`; M81 added `props::heat`). 134 `has::<…>` checks (`@bb1e4c0`; 92) and 18 `(&World, Entity) -> bool` predicates (the draft's seven not reproduced; 13 at `6773e75`) decide interactions, while `TagFilter` appears only in 18 prefabs' data and never in 01's Rust. Statuses exist twice (a timed `Frozen` component and `status.frozen`). 29 backlog rows cite 01, 19 of them waiting for "a second game" or genre to ask (`@bb1e4c0`; 22 and 12), and the kit admits an item on recipes in two genres (`D-172`). `save.rs` is 1,989 lines (`@bb1e4c0`; 1,424) at schema 15; 01 orders 103 systems with 65 edges (`@bb1e4c0`; 84 and 50).
- **Levels.** Map objects take save IDs by order, so two more bats bumped the save schema (M78), and M81's goblins forced schema 12 with every later ID shifted by seven (`save.rs`'s `SHIFT_12`). The tileset is every sprite, sorted (1,949 entries, 513 of them used): 12 crawler frames renumbered 10,056 cells, about 50k lines of diff. Any edit regenerates all 4,815 generated files (`@bb1e4c0`; 4,172). `level.json` is 10,859 lines placing 1,266 props and decorations by number, with 9 crates and 5 kegs (`@bb1e4c0`; 10,220 and 1,194); 74 launch rows in `tests/game/level.rs` hold positions, with copies in the playthrough test; collision comes from three sources.
- **Physics.** Core physics is unchanged since `be16369`: no friction (01 runs its own `iron_friction`, and M81 added wood and rolling friction constants), rotation, joints, one-way platforms or slopes. Contact events carry no speed (01 runs four impact systems), sensors report entry only, and there is no radial impulse (`@bb1e4c0`: three radial copies in 01 and M84's sector push with falloff, `toys/wave.rs`; the draft's five not reproduced). The controller is not pushed by bodies (K7's open half); since M84 it shoves light bodies by handing over its velocity, opt-in (`D-213`). The draft's ten body-centre helpers (`@be16369`) had become `shared::body_centre` by `6773e75`.
- **Assets.** About 13.2k lines of generator code (`@bb1e4c0`, tokei; 10k) own every asset file and refuse any other; M84 emptied the hand-authored sounds list, so there is no exception left. M85 added a placement check that fails the build on floating scenery (`D-214`). One PNG per frame. Tools and generated assets were 2,588 of M76's 2,650 changed files. In-game captures for art review need a scratch crate per session. Large art sessions lose quality: M76's level art took six drafts.
- **Startup.** `resumed` loads every asset synchronously before the first frame (`crates/tungsten/src/app.rs`, `load_all_merged`); 01 loads about 4,105 PNGs and 95 sounds with nothing on screen (`@bb1e4c0`; 3,565 and 81). Not measured.

## 2. Owner answers and earlier work

### Answers, 2026-10-22 and 2026-10-23

Settled. A finding against one is recorded in §10 as a question, not applied.

| Topic | Answer |
| --- | --- |
| Roadmap | Redo it; phases after 6 may be expanded or replaced |
| Workflow | Project health first, before the next large body of work; workflow and high-value work pushed sooner |
| Benchmarks | The suite reworked in two parts, with an expansion pass |
| Phase 6 | Two more passes on 01 (`e01g`, `e01h`), then close. `@bb1e4c0`: both landed (M81, M82), and the owner's notes of 2026-10-24 and 2026-10-25 added (i) to (p) and the second quick fixes, of which six remain (§3) |
| Acceptance game | Example 01, accepted when the owner says it is |
| 1.0 | Promises a fully featured engine, tooling and kit to support game development, for platformer, top-down, story-driven RPG and shooter games with complex enemy AI |
| Breaking changes | Fine now; the API was overvalued and frozen too early |
| Focus | Seams and existing issues in the engine, kit and template before new surface; an analysis pass over 01 |
| Paper designs | Opus designs two games without code, a story-driven RPG and a shooter with movement and complex enemy AI, to find what the engine and kit fail to support |
| Interaction model | Chemistry-style: innate properties extended by data; damage types apply statuses and statuses react with damage types; statuses do much more than damage; statuses on tiles optional; reactions transform things; statuses have intensity; statuses spread to neighbours |
| Levels | Our own level format, easy for agents; slopes in scope |
| Loading | A boot loading screen; loading between areas not now |
| Saves | The work a game does to save is mostly done for it, in a simple format |
| Agents | A pass on each system so Opus and other agents work well with it: levels, assets, prefabs, game code |
| Guides | Unsure: a research and decision step (7.16) |
| Paper designs | Sharpened by §7.2's method, with Lantern Ward and Static Front as the default pitches; `grid` and `shmup` leave the kit's genre claims |
| 01 in Phase 8 | A refresh on Phase 8's systems with a few additions that demo them (8.4) |
| Performance in Phase 7 | Two small passes, one on the CPU and one on the GPU (7.14, 7.15) |
| Assets | Opus generates, shows the owner, takes feedback and repeats until accepted; no owner-side editing tool; small sessions handed to later ones |
| Proof of genres | No vertical-slice games; ultra-basic sketches at most. Reversed on 2026-12-17 (`D-352`, the answers below) |
| Admission rule | 01 or the template uses an item, and a recipe exists in the other genre (§5.3) |
| Process | Move toward agile by a gradient. From H1, the cheap habits (H1's operating rules). The redo's order is intent, re-cut after each game finding. The 1.0 batch is planned properly; after 1.0, fully iterative |

### Answers, 2026-10-28

To the review of the UI, camera and ARPG additions (§10's Q18–Q23).

| Topic | Answer |
| --- | --- |
| 1.0 | Action RPGs are a fifth 1.0 genre (Q18, `D-218`): 7.19's paper design scopes them, and 8.7 builds them |
| The ARPG's home | The kit, as opt-in plugins in its domains (Q19), answered after Q19 was expanded |
| UI keys and named styles | The recommendation: one entry at 7.17 amending `D-125` (Q21) |
| Data-declared screens | Out of the 1.x backlog and into 1.0, as 7.20 (Q22) |
| Camera rigs | The recommendation: a component in prefabs and scenes, and a zone on the kit's `zone` (Q23) |

### Answers, 2026-11-27

To the owner's request for a simulation genre, given in a design conversation while `story-systems` was stopped (`D-316`).

| Topic | Answer |
| --- | --- |
| 1.0 | Simulation games, survival and colony, are a sixth 1.0 genre, kit tag `sim` (`D-316`): 8.8's paper design scopes them (§7.4), and 8.9 builds them |
| Depth | Features 1.0 demonstrates, not a ceiling: needs, mood, health on a body plan, exposure, traits, skills, the world simulation, spaces, needs-driven NPCs, time and scale; researched against Project Zomboid and RimWorld for mechanics only, their names, items, content and art kept out and every example original |
| Time | Both modes: sleep, speeds and skips, and upkeep while an area is unloaded |
| Scale | 3,000–5,000 simulated characters in loaded areas, more if possible; unloaded populations of 100,000 rows or more |
| AI | A hybrid: utility scoring over smart objects (interactables with offers, uses, capacity and reservations) and schedules picks a behaviour; a kit sequence or a game's `StateMachine` runs it; priorities are lines on weight stats; `explain` prints a choice's scores. It settles P8-10 |
| Interiors | Authored spaces now (shapes and places in the level format), behind a provider interface that rooms computed from runtime terrain can fill later; nothing reads a provider directly |
| Colony layer | Priorities as weights and one job type, hauling, demonstrated; construction and a storyteller researched, admitted only by the triage |
| Proof | A sketch and a scale scene in the fixtures crate; no vertical slice |
| Order | 8.8 now; 8.1's second plan with the rows 8.8 sends it; 8.9's first part, the foundations, before 8.1's third plan and 8.2, which build on it; 8.1's third plan; 8.2; 8.9's second part; then 8.7, 8.3, 8.4, 8.5 and 8.6, with 8.6 adding 8.8's weekly tasks |

### Answers, 2026-11-30

To the owner's question of how hard an isometric view would be, like Diablo's or Project Zomboid's, and where it belongs in Phase 8; the owner took the recommended defaults (`D-321`).

| Topic | Answer |
| --- | --- |
| 1.0 | An isometric view is a 1.0 promise, not a genre: action RPGs and simulation games, whose best-known games are drawn isometric, may be drawn so; orthogonal stays the default |
| Floors | In 1.0, as 8.13 after the view (8.12); the first cut, to Later whole, if Phase 8 runs long |
| Order | After 8.7 and before 8.3: 8.2; 8.9's second part; 8.7; 8.12; 8.13; then 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6 |
| Shape | The world a flat ground plane converted to the view at extract; floors as physics layers (§5.12) |
| References | Diablo II and Project Zomboid studied for techniques only; their art, names and content kept out, every example original |
| Proof | Sketches and a benchmark row per step in the fixtures crate, recipes, one asset session at max; no vertical slice |

And to the owner's request, the same day, for a targeted step on NPC AI and movement patterns: player to NPC and NPC to NPC interactions, larger behaviours in a simulation style, with cost a concern; the owner took the recommended defaults (`D-323`).

| Topic | Answer |
| --- | --- |
| Scope | How NPCs move among each other and meet, the player and one another alike, at the scales 8.7 and 8.9 reach; 8.2's and 8.9's rows keep what they hold (what an NPC chooses, squads, cover, the sim's needs and tiers) |
| Shape | 8.14 as two plans: crowds and patterns, then relations and encounters (§5.13) |
| Order | After 8.2 and before 8.9's second part: 8.2; 8.14; 8.9's second part; 8.7; 8.12; 8.13; then 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6 |
| Movement | Context steering composes it; ORCA to Later unless a density test shows context steering with separation jamming |
| Decisions | `D-316`'s utility scoring stays the one decision model; no planner or behaviour trees |
| Interim | 8.2's second plan's squads read hostility by tag filters until 8.14's stance |
| Design | No paper design: each plan's design section researches and prices its rows against the ARPG, simulation and shooter designs' numbers |
| Proof | Recipes in two genres, a sketch and benchmark rows per plan; no vertical slice |

And to the owner's request, the same day, for a health pass on the Claude Code workflow: speed, smaller token contexts and better work, with a research pass on practices and tools not yet used. The session took these defaults (`D-324`):

| Topic | Answer |
| --- | --- |
| Scope | How sessions run: context, speed and checks; no engine or kit code, tiers (`D-237`) or runtime dependency |
| Shape | 8.15, the redo's H3 (§4): one large plan, one critique round at xhigh |
| Order | Next: after 8.2's first plan and before its second, since each later plan pays the cost it cuts: 8.15; 8.2's second and third plans; 8.14; 8.9's second part; 8.7; 8.12; 8.13; then 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6 |
| Research | The survey of 2026-11-30 (§4's H3 notes), checked against the day's Claude Code docs; no further research pass |
| Cost | Within 8 % of the weekly meter, its plan naming the stop line |
| Proof | A transcript baseline before, retaken at the close and on 8.2's third plan, since the second ran first; each change lands with its number or is declined with its reason |

### Answers, 2026-12-05

To the owner's request for better tooling for AI-generated assets, as a wider 8.3 or a step of its own, for both generation speed and the quality of the end results. The session took these defaults (`D-334`):

| Topic | Answer |
| --- | --- |
| Shape | A step of its own, 8.16, as two plans, the loop and then the quality (§5.14), each with one critique round at xhigh; 8.3 keeps hand-made import and the asset contract both paths share, and per-family generation (S-11) moves to 8.16 |
| Scope | Art and sound an agent generates by writing a generator, as §6's sessions do; an image made elsewhere, by hand or by an image model, enters through 8.3's `asset add`; no service called from the tools and no runtime dependency |
| Order | After 8.3 and before 8.10, so 8.4's and 8.5's asset sessions run on it: 8.13; 8.3; 8.16; then 8.10, 8.11, 8.4, 8.5 and 8.6 |
| Tiers | `D-237`'s: the tooling at xhigh, the asset session that proves it at max |
| Cost | Each plan within the share of the weekly meter it states |
| Proof | A transcript baseline before (§5.14), retaken on 8.4's first asset session, and a family in a `tungsten new` copy taken from brief to lock on the shipped tools alone |

### Answers, 2026-12-17

To the owner's request, the day after Phase 8 closed, for another game as proof of the engine, settled in a design dialogue of six rounds whose one-pager is [the concept](sexton/README.md) (`D-352`).

| Topic | Answer |
| --- | --- |
| Proof | One game built on the engine before Phase 9, reversing "no vertical-slice games": 8.6 proved breadth on sketches and copies, and no game runs Phase 8's systems together |
| The game | Sexton, a working title: an isometric action RPG with a simulated town of 30–50 individuals, the player one of them, in an original grimdark gothic sci-fi setting; runs endless, most near 90 minutes; its pillars, scope and cut list settled in the concept |
| Home | `examples/04_sexton`, started from `tungsten new`; its own repository after 1.0 |
| Plan | [Its own roadmap](sexton/roadmap.md), a step at a time as this redo runs, each step with a plan of its own; the grey box and its go/no-go on the concept's riskiest question before any content or art |
| Kit | The game is the kit's third consumer: an item also enters on its need, with recipes in two genres (§5.3) |
| Order | In place of starting Phase 9, which waits with its numbers unchanged and resumes at 9.1 with the game's peak scene among its rows |
| Assets | Through §6, every asset session at max |
| Cost | No cap on the weekly meter |

### Earlier work this builds on

- **The 0.66 project-health pass** (2026-10-13). No owner-approval stops; gates and plans take stated defaults (`D-150`). Opus max only where a session's judgment is final (`D-151`), with a stop's own tier first (`D-195`). Records written at a release's cut hold through its merge (`D-152`). H1 keeps `D-150`'s default rule and `D-151`'s tiers, except their level C clauses, which go with level C; it turns `D-195`'s per-stop tier into a rule, and replaces `D-152`'s owned README fields with `ROADMAP.md`.
- **`D-140`'s planning routes.** Bounded maintenance planned in the session, and a saved handoff plan for multi-session work, both stay ([plans README](README.md#choosing-a-route)). H1 retires only the third route: 1.0 milestone candidates with the milestone skill, the plan critique and level C. §4's plan sizes are the two routes plus a large plan file.
- **The Phase 7 rewrite** (2026-10-16, draft). Its owner answers stand except three: the cutover's timing, a bench suite written only once the kit and every core system are finished, and the roadmap site kept until Phase 7 proper. The review's own answers R-Q5 and R-Q7 (no reset work in Phase 6) yield as well. Its four critique rounds applied 19 findings.
  - **Where its parts go:** its runner work moves to 7.3 and its workloads and budgets to 9.1 (§5.8); its R1, R3, R4 (skills) and R5 move to H1 and H2; R6–R8 stay in Phase 9.
  - **Defaults carried:** R-Q4, `ROADMAP.md` at the root; R-Q9, every operating rule names the failure it prevents; R-Q11, the old records deleted at the end with the tree tagged and `just history`; R-Q13, frame and operation budgets gate; R-Q15, a final tag publishes on push.
  - **Changed:** R-Q14's one candidate becomes the second half only (9.1); O2's formats in the freeze become a version field and a pinned fixture per format that every later release still loads (§5.1, §5.5, 9.4).
  - **Moot:** O5 (the arity-named queries leave in 7.1), O7 and R-Q10 (no freeze), R-Q12 (01 is in the repository).
- **The kit catalogue** (2026-10-16; W13e–W13k landed as M60–M67). The owner's goal that night was to move 01's game-specific components into a generic kit that works across games from the start. The kit now exists; the owner's answer of 2026-10-23 is that parts of it came out generic along the wrong axis. §5.2 keeps the catalogue's structure and replaces its ailment model.
- **W4b's cleanup rows** (`w04-api-freeze.md`; known issues). The deprecated surface leaves in 7.1, since breaking is fine: the eleven arity-named queries, `DeltaTime`, `InspectorState`'s three row functions, and the 32 `#[allow(deprecated)]` sites that keep them alive, with the unused public surface beside them (`LightUbo::byte_size` and `display.scale_mode`, which carry no `#[deprecated]`). `missing_docs` gets a ratchet in H1's release checks so the counts only fall: 1,165 public items without rustdoc at `bb1e4c0` (core 880, render 219, umbrella 66; the kit denies the lint). `@bb1e4c0`: the draft's 3,213 at `12ccd36` summed per-crate clippy runs that each count their workspace dependencies again; distinct items were about 1,207 then. Rustdoc lands per system once it settles, and the rest in 9.4.
- **Workflow proposals carried by the 0.66 pass** (known issues): the archived AI-workflow research plan's proposals 4, 5, 6, 7 and 9, which are still unapproved. They are deny-list bans and a decision-row check; a released-tag consumer check and an early RC-A9 pilot; refreshed client discovery and exact-command permissions; behaviour and visual evidence for feature reviews; `.editorconfig` and `.gitattributes`. H2 decides each. The consumer check is 01 built outside the tree on a tag, and the RC-A9 pilot is §8's first evaluation run.
- **C1's groundwork.** M76 recorded 01's full pit with enemies awake as C1's game row (`w10-closing-phases.md`'s follow-ups, `tests/game/frame_time.rs`), and later stops changed what it measures, so 7.3 ports it and 9.1 retakes it. Known issues propose that new benchmark rows land with the stops that add their features, which §5.8 adopts.

## 3. The roadmap

Ordered by what pays back soonest. The first items in Phase 7 cut the cost of every change after them, so they come before the analysis pass that scopes the rest.

### Phase 6, closing

`@bb1e4c0`: the draft planned `e01g` (M81), then the transition session and H1, then `e01h` (M82) under H1. Instead M81–M85 and 0.107 landed under the old flow (`e01g` props and foes, `e01h` the look, `e01tune`, `e01push`, `e01scene`, and lava biting enemies; `D-210`–`D-214`), and the owner's notes of 2026-10-24 and 2026-10-25 added six stops.

1. The transition session and H1 (§4), 2026-10-25, ending with 0.108, the old pipeline's last release.
2. `e01quick2`, quick fixes from the fourth playtest, under H1. The owner's prompt named `e01tomes` as the next open stop; the notes of 2026-10-25, written to the records the same day, put `e01quick2` before it.
3. `e01tomes` the tomes (M86 in the owner's prompt), then `e01foes`, `e01sfx` (with K29's distance falloff in the kit), `e01hollow` and `e01flask`: `roadmap.json`'s remaining example stops, in its order, which H1 carries into `ROADMAP.md`. Each is re-cut after the owner plays the one before it (H1's habits). The first of them that draws new art is the first trial of §6's asset sessions on today's generator: an art session generates and writes the review sheet, the owner reviews in rounds, then a code session leaves `tools/` art alone.
4. The Phase 6 QA pass's correctness list as small tasks under H1 (Q10).

### Phase 7: Seams

| # | Step | Done when (sketch) |
| --- | --- | --- |
| 7.1 | Quick wins | W4b's deprecated surface removed. Map objects keep authored IDs (P7-9), after one last schema bump and migration, so map edits stop bumping saves (7.9 later changes the format once, with its own migration). The tileset holds only the tiles the map uses, in a stable order, written compactly; this is interim until 7.12's format, which keeps the IDs. Asset families generate on their own; accepted assets are locked; anchors (the lantern's are data since M72), `BODY_OFFSET` and hurtboxes are data beside their sprites. Gamepads read again: M54's step 5 re-landed with its licence files, a radial dead zone and a sensitivity setting (P7-12). One integration-test binary per crate (R7's compile-time item). Small known-issue fixes. Measured: an enemy added to the map needs no schema bump, and a sprite change outside the terrain touches no level file. A terrain change moves only the props `D-214`'s placement sets on it |
| 7.2 | Agent tooling foundations | `tungsten run --script` (inputs at frames, assertions, screenshots, a JSON report); `tungsten render` (a scene, an area or a prefab to PNG with overlays, on the capture path); `tungsten describe`. Asset review sheets and in-game captures come from `render` instead of a scratch crate |
| 7.3 | Benchmarks, part 1: runner and guards (§5.8) | The rewritten runner; CPU counter guards in `just check` and CI, GPU counters local; a minimal row set ported; the old suite and data purged with the carry-overs kept; `tungsten-perf` rewritten with it; per-milestone performance sittings retired |
| 7.4 | H2 (§4) | The release script and its rehearsal, `just status`, the skills rewritten against baselines, the carried workflow proposals decided, agent memory pruned; the overhead remeasured, and lower |
| 7.5 | Analysis pass over 01 and the template (§7.1) | The seam register written and verified; the owner's triage done |
| 7.6 | Paper designs (§7.2) | **Done** 2026-10-23 ([paper designs](paper-designs.md)): two designs with verified build sheets (59 systems: 12 data only, 22 game Rust, 24 gaps, 1 blocked); 37 register rows, folded into this table and Phase 8's by their `P7-` and `P8-` IDs |
| 7.7 | Phase 7 plan from the registers | Every later step's rows assigned, 7.19's among them (Q20), and 7.14's and 7.15's finite lists named (§5.8) |
| 7.8 | Terrain and physics | First the runtime terrain that physics and chemistry stand on (§5.1): per-tile properties (material, health), layers and one-way edges, outline collision from the tile grid, the Rust auto-tiler, and runtime tile changes made in place and re-tiled and re-outlined locally, where today a change clones the map and rescans every collision layer (P7-1). Then §5.6 physics on it: impulses, radial impulses and contact speeds (P7-2), sensor exit (P7-3), with slopes and the controller last |
| 7.9 | Saves and engine seams | §5.5 saves on 7.1's IDs and 7.8's settled physics state, each area's changes under its own level reference (P7-8, G4): `save.rs`'s generic part gone from 01, one-call capture and restore in the template. §5.4 boot loading, with sprite sheets (frames as rectangles in one image) in place of one PNG per frame (P7-15). The feedback plan's small seams (K2 particle depth, K4 animation rate, K5 text outline (P7-14), K9 lit-sprite flash), a tile layer's depth among sprites (P7-10), sound hot reload, and looping cue voices with per-voice pan and bus ducking (P7-13; distance falloff lands earlier as K29, planned for `e01sfx`) |
| 7.10 | Kit pass | §5.2 chemistry, with today's effects merged into statuses (Q17), tile statuses, bands, fuel and `become` (P7-4), and light as a stimulus on a core light-at-a-point query (P7-5). 01's generic code absorbed: blasts (K10's radial payload), cones, conduction, impact damage and bodies as walls by layer (P7-2), the saved chain queue, draining, timers with expiry and saves, named world cues, effect looks, one-shot animator clips (P7-19), hitbox facing (K3, P7-20). Ability fixes: a direction choice, a held trigger, a public refill countdown and K8 (P7-6), after whatever of K25 and K26 `e01tomes` puts in the kit. A hit that carries its angle (P7-7). Motion on 7.8's physics; plugin defaults over hand ordering. The kit's genre tags become `platformer`, `top_down`, `rpg`, `shooter` and `arpg` (`D-218`), with recipe folders from the paper designs, `grid` and `shmup` dropped and one-genre items exempt (P7-18, G1–G3, §5.3). The rows 7.19's triage admits (§7.3) |
| 7.11 | Template updates | Boot splash and loading, with §5.4's logo drawn through §6 (a brief, then an asset session at max, `D-237`), one-call saves, the register's template rows |
| 7.12 | Level format, agent CLI, editor (§5.1) | The authoring format on 7.8's runtime terrain, with named places, routes, links and a file per room (P7-17), and the CLI, first; seeded generation with IDs from the seed, `check` over seeds, saves as the seed plus changes and a registry `remove` (P7-16); `check`'s "props supported" generalizing `D-214`'s floating check; the in-game editor on the same commands last |
| 7.13 | 01 on the new systems | 01's reactions, statuses, saves and level on Phase 7's systems, with M81's props and kegs and the later stops' additions as chemistry data; 01's art-tool rows in one asset session at max (the Phase 7 plan's §2.2, at `baaecc20`); a fresh-agent evaluation run (§8, at xhigh); the owner accepts 01 |
| 7.14 | Performance pass: CPU (§5.8) | With 01 on the new systems as the workload, the measured top CPU costs that Phase 8 will build on: the ECS's `has` and query paths (K12), per-entity kit systems (K13), the spatial index after 7.8, chemistry spread, the save snapshot, the extract. Each is fixed only for a measured cost on a row, with no budgets yet; the whole-frame row and the GPU rows stay not regressed |
| 7.15 | Performance pass: GPU (§5.8) | The same for the GPU, on 7.3's non-stalling timestamps: the lit-sprite path, the light cull past 16 lights by importance, pinning the player's light and skipping dark ones (P7-11), bloom and the post stack, particle quads, sprite batching and upload bytes, tile layers. The CPU frame, the extract included, stays not regressed |
| 7.16 | Agent guidance: research and decision | How engines and repositories guide agents (task guides, `AGENTS.md`, shipped skills) researched against 7.13's evaluation; what the template ships, decided |
| 7.17 | UI pass (§5.9): after 7.9, before 7.20, 7.11 and 8.1 | The template's widgets become the engine's: tree-only builders in core (the screen card, text styles, choice, slider and toggle rows, the tab rail, `Menu`, a layout-only group, a meter), and confirm, toast and a modal screen helper (cancel pops, focus restored on resume, idle during transitions) in the umbrella; the shell, 01's byte copy (`D-197`) and the fixtures delete their copies. Styles edited in place, a typed key per widget carried in `UiEvent`, buttons named by their captions, shrink-to-fit text; named text styles and spacing in the theme file. `UiHarness` gains the template's queries and `assert_fits`, and both games' copied test helpers go. A UI tree dump, a named screen rendered on 7.2's path, `tungsten new screen`. A counter guard: an idle screen lays out no root (`LayoutStats`). Measured: the shell's `tokei` count against `D-199`'s 2,900, and no shell handler finds a widget by its position or caption |
| 7.18 | Camera rigs (§5.10): after 7.10, before 7.13 and 8.1 | `CameraState` is the camera's output alone, so the base inference and its zoom-squared trap go. Rigs as data on prefabs and scenes: follow (an anchor offset, a dead zone, per-axis damping, a capped lead along velocity or aim), fixed and scripted, each with optional bounds, a view height in place of a hand-computed zoom, and a priority; the highest live rig wins, and a switch blends position and view over its time (0 cuts). A camera zone on the kit's `zone`, a cue action and a game state raise and release rigs. `wrap`, `stay_in_view` and `despawn_outside` judge one view. A debug overlay, and `describe` of the live rigs. 01's level and title cameras and the template's camera are data, with recipes for SF29's lead and an interior's zone; a switch never jumps, at 30, 60 or 144 Hz (`D-100`) |
| 7.19 | ARPG paper design (§7.3, `D-218`): on paper, beside `qa6` and 7.1–7.5 in its own worktree; before 7.7, which waits for it | `docs/plans/arpg-design.md` (deleted when 8.7 closed; `git show f1861364:docs/plans/arpg-design.md`), self-contained: architecture, data models, modifier applicability and stacking, order of operations, item generation, worked examples, trade-offs and a minimal implementation scope. With them, a page with numbers, five weekly agent tasks and stress numbers, as §7.2's designs had, and build sheets against the API snapshots with a register in the analysis pass's shape. Citations checked by a fresh-context verifier; one critique round at xhigh; the owner's triage sends each row to 7.10, 8.1, 8.2 or 8.7 |
| 7.20 | Screens as data (§5.11): after 7.17, before 7.11 and 8.1 | A screen as a file in the manifest's `ui_screens`: a tree of 7.17's builders, each node with its key, layout and named style. Bindings the game registers by name (text, a control's value, a meter's fill, visibility, rows repeated from a provider) and a fixed action vocabulary (push a screen, pop, a named action, a setting); no expressions. A file hot reloads into the live screen, keeping focus by key; `tungsten check` validates every screen with field paths, a JSON Schema is exported, and `describe` and `render` show one. The shell's static screens become files, and 01's copy follows (`D-197`). A format entry with a version field. A counter guard: a reloaded screen lays out only its own root |

Every system step from 7.8 on adds its own benchmark row and counter guard as it lands (§5.8); 7.18 adds no row, since it updates one resource a frame.

7.17–7.20 joined on 2026-10-28 (§5.9–§5.11, §7.3); 7.20 took the 1.x backlog's data-defined screens at the owner's answer (Q22). They take the numbers after 7.16 so the cited numbers hold, and each names where it runs.
- **Beside other work:**
  - 7.19 is paper only.
- **Fixed orders:**
  - 7.9, then 7.17, then 7.20, on one track (2026-10-31): 7.9 changes the template's saves, the one file set the UI steps share with it, and a session beside the track would share the CPU with each close's timed rows. Both UI steps come before 7.11, whose boot screen needs the meter and room in the shell's budget, and before 8.1's screens.
  - 7.18 after 7.10 settles the cue vocabulary and zones, and before 8.1's cutscenes.
  - 7.19 before 7.7, which assigns its rows and waits for it (Q20).
- **Not waiting:** no UI or camera step waits for 7.19.

### Phase 8: Genres

| # | Step | Done when (sketch) |
| --- | --- | --- |
| 8.1 | Story systems | A condition vocabulary for data; dialogue with reachability, speaker and reference checks, a dialogue box and a `say` cue action, beside P7-3's `Interactable` (P8-1); quests and a journal on its conditions (P8-2); items, inventory with drag and drop between widgets, and shops, with equipment staying statuses (P8-3, Q17), items with rolled lines, an instance holding its base, level, rarity, seed and lines, its local lines folded into its block and its global ones on its equipment status (PA-12), and ground items labelled in their rarity's style (PA-13), from the ARPG design's §4.6 and §16 (deleted when 8.7 closed; `git show f1861364:docs/plans/arpg-design.md`); an item use aimed at another character (the simulation design's PS-13); the dialogue box, inventory and shops on 7.17's widgets and 7.20's screen files, the inventory's and shops' cells in a grid layout, the first user `D-124` waits for (S-162); cutscenes and timelines on 7.18's rigs and blends (P8-4); text input from the window's characters, IME later (P8-5); a world clock with phase events and schedules resolved by time, so an NPC is placed while its area is unloaded (P8-6; walking between its places waits for 8.2's navigation, P8-8), on 8.9's sim clock (PS-19); loading between areas as spawning and persistence on 7.9's saves of many areas, sliced on the main thread (P8-7), with the hooks a population's demotion, catch-up and promotion take (PS-20); a cone light kind, occlusion optional (P8-17). Recipes for each, sketches where feel matters, a benchmark row each. Art or sound the dialogue box, inventory, shops or sketches need goes through §6, at max |
| 8.2 | Shooter and AI systems | Navigation: grid A\* and flow fields with door links and local repaths on 7.8's terrain (P8-8), and on platforms (jump links and ledges, which 8.4's goblins need; no paper design covers them; the seam register's S-6, a walker's hops, drops and leaps by casts); AI structure, as `D-316` settles it (utility scoring over smart objects and schedules picks a behaviour, which a kit sequence or a game's `StateMachine` runs), with squads and a cover query on the terrain (P8-10): smart objects with adverts and reservations, utility scoring with schedules as a consideration, behaviours and `explain` of a choice (the simulation design's PS-14 to PS-17), and bodiless movers on flow fields for far characters (PS-18); perception with throttled sight, hearing as noise stimuli, memory that decays, sharing within reach, and reading smoke and light (P8-9); hit-stop that leaves game-time windows intact (P8-12); weapons as data: spread, pellets, bursts, recoil, a timed reload, spin-up and charge (P8-11); bullet density with a pattern payload, and waves (P8-13); on that payload and P8-11's bursts, the ARPG design's projectile rows: count and pierce from the skill sheet (PA-14), pierce, then fork, then chain at each hit under a family's bound of 64 (PA-15), and repeats of the whole payload (PA-16), its §16's 8.2 row. Rumble stays out (P8-14, G5) and aim assist stays the game's (P8-16). Recipes, sketches, a benchmark row each |
| 8.3 | Tooling for hand-made content | Aseprite import (tags to animations, slices to anchors and hitboxes); `asset add` for a drawn file or sheet, which Lantern Ward's 66 portraits need (P8-15); the Tiled loader's place beside our own format (Q16); and the seam register's asset rows: each file held to its asset contract by `tungsten check` (S-8), named points mirrored by facing and a body section in prefab data (S-22), a point per animation frame, as slices import (S-61), and normal maps and emissive masks derived from a sprite, drawn or generated (S-69); per-family generation (S-11) is 8.16's (`D-334`). Isometric authoring on 8.12's view (`D-321`): Tiled's isometric orientation imported if Q16's decision keeps the loader growing, the level editor's picking and overlay through the view, and Aseprite sheets of eight facings. A drawn sheet and an Aseprite file each enter a `tungsten new` game with one command |
| 8.4 | 01 refreshed on Phase 8's systems | Not a rewrite: 7.13 already moved 01 onto Phase 7's systems. Its enemies move onto the AI structure, perception and navigation, and it gains hit-stop. A few additions demo Phase 8 in a platformer sandbox: an NPC with a few lines, one choice and a small fetch quest across two areas; a short intro cutscene; a satchel inventory with drag and drop; goblins that path around terrain, take cover and flank as a pack; one or two hand-made sprites through Aseprite import; areas streamed in. Each art or sound need goes through §6, its asset sessions at max. Done when 01's own gameplay Rust shrinks again, each addition is mostly data with any Rust counted, 01's tests pass, and the owner plays it through |
| 8.5 | Template final pass | The template on Phase 8's systems, in a fresh `tungsten new` copy: the agent surface (§8) and the scaffolds (`new feature`, `new enemy`, `new status`) work there; 7.16's shipped guidance is in it; shell polish lands in the template and is carried into 01's byte copy of the shell, any UI art it draws through §6 at max. One sample, no genre demos (the genres' breadth is in recipes, Q6), within `D-181`'s budget. Done when a fresh agent on a `tungsten new` copy completes §8's five evaluation tasks with no engine patches. A starter per genre (`tungsten new --genre`) is a 1.x backlog note |
| 8.6 | Proof | §8's 8.6 evaluation: tasks on 8.4's additions inside the refreshed 01, and the paper designs' ten weekly tasks, 7.19's five, 8.8's five and a task on each of 8.12's, 8.13's and 8.14's sketches on a `tungsten new` copy; the owner accepts each genre's recipes and sketches |
| 8.7 | ARPG systems (§7.3, `D-218`): after 8.9's second part, before 8.12, 8.13, 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6 | 7.19's minimal implementation scope in the kit, as opt-in plugins (Q19), less what 7.10, 8.1 and 8.2 took: the ARPG design's PA-3 and PA-4 (area, projectile speed and use time read from the sheet) and PA-9 (primary stats), moved from 7.10, and PA-17 (supports), PA-18 (the passive tree), PA-19 (item generation), PA-20 (uniques and handlers), PA-21 (monster level and rarity) and PA-22 (`explain` and build saves), its §15 and §16. Modifiers scoped by tag, and skill-local stats, resolved in one documented order. Skills whose properties resolve from those modifiers: area; projectile speed, count, chain, pierce and fork; penetration; crit chance and multiplier; conversion and extra damage; attack and cast speed; repeats; damage over time; with supports, passives and equipment as modifier sources. Item bases, affixes by tag and item level, tiers, rarity and uniques, rolled from saved seeds into 8.1's equipment. One rule set for players and enemies, each exception named. `explain` of a resolved stat or hit; recipes in `arpg` and one other genre; a sketch; a benchmark row (a crowd of monsters resolving modifiers). Measured: a new skill, support, affix or unique is data only |
| 8.8 | Simulation paper design (§7.4, `D-316`): on paper, after `story-systems` and before 8.1's second plan runs | `docs/plans/sim-design.md` (deleted when 8.9 closed; `git show 4578c1a5:docs/plans/sim-design.md`), self-contained, in the ARPG design's shape: architecture, data models, the time model, the scale model, AI, spaces, order of operations, worked examples, trade-offs and the scope by step. With them, a page with numbers, five weekly agent tasks and stress numbers at the owner's scale, and build sheets against the API snapshots with a register of `PS-` rows. Citations checked by a fresh-context verifier; one critique round at xhigh on the time and scale models; the owner's triage sends each row to 8.1's second or third plan, 8.2 or one of 8.9's two parts |
| 8.9 | Simulation systems (§7.4, `D-316`): in two parts, the first after 8.1's second plan and before its third and 8.2, the second after 8.14 and before 8.7 | 8.8's minimal implementation scope in the kit, as opt-in plugins, less what 8.1 and 8.2 take: the simulation design's PS-1 to PS-12 in the first part and PS-21 to PS-27 in the second, its §16 and §17. The first part, the foundations 8.1's third plan and 8.2 build on: characters' needs, mood, health on a body plan, exposure, traits and skills as data on one rule set; the world simulation's calendar, seasons, weather, wind and light, and spaces behind a provider; time that sleeps, speeds and skips. The second: NPCs choosing by utility over smart objects with reservations and schedules, on 8.2's AI structure and navigation and 8.14's level of detail and neighbour index; priorities as weights and hauling; areas that keep living while unloaded, and the tiers that reach the owner's scale; construction and a storyteller, which the owner's triage of 2026-11-28 admitted (PS-26, PS-27). The `sim` genre tag, recipes in `sim` and one other genre, a sketch and a scale scene in the fixtures crate, and the benchmark rows 8.8 names. Measured: 5,000 simulated characters in a loaded area and an unloaded population of 100,000 rows on those rows, and a new need, trait or smart object is data only |
| 8.10 | Kit debug pass (`D-318`): after 8.3 and 8.16 (`D-334`), before 8.11 and 8.4 | A targeted correctness audit of the kit's Phase 8 systems (8.1's, 8.2's, 8.7's, 8.9's, 8.12's, 8.13's and 8.14's) and the older kit code they call, sliced by system, with one slice for the seams between them: worn items under modifiers, the world clock under the sim clock and schedules, reservations at a death, a despawn or an unload, attack tokens and surround slots at a death or a despawn. Its lenses: seeded rolls through a save; a save's round trip against a straight run, across demotion, catch-up and promotion; a skip against the ticks it skips; references and reservations a death or an unload leaves; order within a phase; bounds and caps; the documented resolution order against the code; `explain` against what resolved. Each fix test-first, each finding checked by a fresh-context verifier, and a finding no test reproduces parked in Later. Its differential tests stay for 8.11: a skip against its ticks, a round trip against a straight run, the worker pool against serial, each Phase 8 recipe headless for a fixed run with its digest. Done when every slice is read once and each confirmed finding is fixed or parked, within the share of the weekly meter its plan states |
| 8.11 | Kit perf pass (§5.8, `D-318`): after 8.10, before 8.4 | Capped as 7.14 was, on the Phase 8 rows, sketches and scale scenes, since 01 runs none of Phase 8's systems before 8.4. In stages: a sitting base at 8.10's close, any Phase 8 system missing its row or counter guard given one first; profiles and sweeps over entity counts, favouring costs that grow with a count over one bench's shape; costs shared across rows (condition reads, modifier resolution, the spatial queries behind perception, cover and smart objects), then each system's; `D-311`'s map on pure per-entity systems; a close re-sitting with a guard or pin per fix. Its plan names the finite list, each item with a target share of its row's time. Only digest-equal changes land, checked by 8.10's differential tests; 01's, the template's and the GPU rows stay not regressed; no budgets (9.1's). Done when each item has landed at its target or reverted, and what the list leaves has joined 9.2's levers |
| 8.12 | Isometric view (§5.12, `D-321`): after 8.7, before 8.13 and 8.3 | A game drawn isometric (2:1) from a flat ground plane, opt-in, orthogonal staying the default: positions, physics, navigation, perception, AI, spaces and saves as they are, converted at extract. Core's view setting and its inverse; the room format's orientation, and a `.tmj` that is not orthogonal refused at load (Tiled's isometric import is 8.3's, Q16). The default extracts convert sprites, tiles, lights, particle emitters, world labels, debug draw and culling; camera rigs, the cursor's world point and audio pan follow; the lit shader's reach becomes the ground's ellipse, and the render crate otherwise stays 2D. Draw order: ground layers under the sprites as now; standing layers (walls, props) sorted per cell among the sprites by each tile's foot, art wider than a cell cut per cell; `DepthSort` on the ground's x + y; a height a sprite draws above its ground point, apart from physics. Neighbouring batches that share an atlas and material merged across z runs where no pixel changes, held by the pixel tests. Walls between the camera and a focus fade or swap to a cut variant (a tile property beside `broken`). Movement and facing by screen direction, on `Facing`'s eight. Recipes, a sketch (a flat crypt: click-to-move on 8.2's navigation, walls that fade, a light radius, a pack on 8.7's skills), a benchmark row (standing tiles and actors) and one asset session at max for an isometric tileset and an 8-facing walker (§6). Measured: an orthogonal game's pixels, guard pins and goldens unchanged, and an isometric room is data only |
| 8.13 | Floors (§5.12, `D-321`): after 8.12, before 8.3; the first cut if Phase 8 runs long | Storeys on the ground plane: a floor on bodies and tile layers, each floor its own physics layers, so the physics step, 8.2's grids and perception's casts keep to a floor through their filters, the floors an area holds bounded by the 32 layers a game shares with its own; stairs and ladders as navigation links (8.2's door links) that change a body's floor, saved. Drawn in bands: floors above the focus hidden or cut away, a space's roof hidden while the focus is under it (spaces gaining a floor; 8.9's membership is by position alone), lights per floor. A vision cone drawn from perception's sight if the plan's share holds it, else Later. Recipes, a sketch (a house of two storeys and a basement), the sim's scale scene drawn isometric and a benchmark row (a storeyed block with its residents). Measured: a floor added to a room is data only, and a body on one floor meets nothing on another |
| 8.14 | NPC behaviour: movement patterns and encounters (§5.13, `D-323`): after 8.2, before 8.9's second part | How NPCs move among each other and meet, the player and one another alike, on 8.2's navigation, perception, minds and squads, as two plans, each written when the one before it closes, each with its own critique round at xhigh. **Crowds and patterns:** one neighbour index a step over every agent's `Position`, bodiless movers included, in a fixed order, which avoidance, flocking, surround, perception's sharing and hearing and partner searches read in place of their scans; a level of detail for any game's AI, its think rate and steering detail by distance to the view, with choices, repaths and looks through one queue under a step cap, which 8.9's second part's tiers build on; context steering (interest and danger over a fixed set of directions) as the one way movement composes, its interest from a path, a target, a slot or a flock's heading and its danger from neighbours, walls, hazard cells, telegraphed areas and enemy influence, so a pattern is data: pursue and evade with a lead, wander, keep range, strafe, surround, flee, follow, flock, queue; separation, alignment and cohesion as its contributors; formations as slots about an anchor; surround slots a target keeps and attackers reserve; influence maps on 8.2's grids by faction or layer, decaying under the cap, read by scoring and by steering's danger; each agent's steer computed from the step's snapshot and mapped on `D-311`'s workers. **Relations and encounters:** factions as data with a stance matrix, sparse opinion between characters and the player's reputation by faction (LW7's counters, read at last), behind one hostility query that perception's filters, targets and considerations read; adverts on characters with reservations on both sides (chat, trade, duel, confront, follow), the two meeting at facing spots for a joint step and the target agreeing by its own score, so the player's interactor uses an NPC's advert and an NPC's advert may aim at the player; attack tokens per target and attack kind, stolen by rule, those without one keeping a pressure pattern; threat tables from damage, closeness and taunts, decaying, as a consideration's input; acts witnessed as tagged stimuli that perception records, the reactions chosen by scoring, opinion and reputation moved, and the acts told on by 8.2's sharing. Recipes in two genres for each; a sketch each (a herd, and a pack surrounding the player; a town square where the player steals, a guard reacts and NPCs chat and trade); benchmark rows for a crowd through a choke, 120 attackers on one target (the ARPG design's figure) and a square of 500. Measured: a new pattern, faction, stance or character advert is data only, and a run on the workers equals the serial one bit for bit |
| 8.15 | Workflow health, H3 (§4, `D-324`, `D-326`): landed 2026-12-01, after 8.2's second plan, which ran first at the owner's request | How sessions run, as §4's H3 table: a transcript baseline first; the fixed context cut (connectors and unused skills off, `MEMORY.md` capped); the growing context bounded (a compaction window, a PreCompact hook, subagents for heavy reads); the edit-and-test loop sped up (nextest, the `PATH` `claude` current); fresh-context checks (the rust-analyzer LSP plugin, format and Stop hooks, `/code-review` before a close, skills against a no-skill baseline). Done when each change has landed with its number or been declined with its reason (`D-326`), the first-turn context (a headless first turn 40,842 → 25,184 tokens) and `just check`'s time (83.72 → 75.10 s) are retaken at the close, and the weighted cost per session and the share on turns past 300k of context are retaken on 8.2's third plan |
| 8.16 | Tooling for generated content (§5.14, `D-334`): after 8.3, before 8.10 | §6's loop as shipped tools, so an asset session spends its turns on the art and the owner's first round meets fewer misses, in 01, the fixtures and a `tungsten new` game alike, as two plans, each written when the one before it closes. **The loop:** a family file holding a brief's contract (IDs, sizes, anchors, frames, clips, palette and notes), to which 8.3's check holds the files (S-8), from which placeholders come so code builds before the art, and which generation and review read; per-family generation in `tungsten` (S-11, from 8.3): a builder per family that its file names, changed families run in parallel, changed files only, `D-223`'s locks, `--check` against a fresh build; one review command in place of the scripts each review folder writes: contact sheets at 1x and a whole zoom, clips as animated previews, normal and emissive sheets, in-game stills and loops from scene scripts kept with the family, before and after at 1x against the locked files, sounds with waveforms and loudness, and the owner's page with a notes table a round (Q4), re-shooting only the scenes whose files changed. **The quality:** a generation toolkit a game carries, on Python's standard library as the template's `synth.py` is: PNG and WAV writing, palettes and ramps, compositing in linear light, outlines, dithers, shading, noise, rigs on a proportioned skeleton, the fixtures' 3-D trace that drew 8.12's walker (facings from one model, normal maps and emissive masks baked; 8.3's derivation for flat art, S-69), sheets and clips; the fixtures' generator moved onto it and 01's importing it, every pixel and sample unchanged; checks the review command runs before the owner's round, each from a recorded note or trap: the palette, tile edges that join, props on a surface, anchors through a clip and its facings, a hurtbox against the body's alpha, lit albedo under the game's lights, overlays in linear light, half-pixel seams, a loop's seam, and sizes, frames, timing and loudness against the family file; a fresh-context look at each sheet at 1x and 8x against its brief and a rubric (the owner's recorded verdicts as an engine doc the template's index reaches, `D-312`, beside a game's own direction file), naming what each piece reads as, its misses fixed before round 1; a brief of several families drawn by subagents in parallel, each on its family file, kept only on the retake's numbers. Measured: a transcript baseline first (§5.14), retaken on 8.4's first asset session: time and output to the first review page, review scripts written by hand, and the first round's notes. Done when a family in a `tungsten new` copy goes from brief to placeholder, generator, review page and lock on the shipped tools alone, each plan within the share of the weekly meter it states |

This list was the paper designs' prediction; 7.6's registers (`paper-designs.md` §4) confirmed it: every 8.1 and 8.2 item but navigation on platforms has a row. The rows added the clock and schedules, the cone light, waves, the cover query, the dialogue checks and the `say` action. The `P8-` IDs name them. Since Phase 7's close (2026-11-26) each row also names the register rows it takes by ID, the ARPG design's `PA-` rows (§15 there) and the seam register's `S-` rows among them, carried from the Phase 7 plan's §2.3 (at `baaecc20`), where P8-14 and P8-16 closed; S-6 is navigation on platforms' row. Since 8.8's triage (2026-11-28) they also name the simulation design's `PS-` rows (§16 there).

8.7 joined on 2026-10-28 (`D-218`), numbered after 8.6 so the cited numbers hold. It needs 8.1's items and equipment and 8.2's payloads, and 8.5's template and 8.6's proof need it; it may run beside 8.3 and 8.4.

8.8 and 8.9 joined on 2026-11-27 (`D-316`), numbered after 8.7 so the cited numbers hold. The track's order from then: 8.8; 8.1's second plan, with the rows 8.8 sends it; 8.9's first part, the foundations; 8.1's third plan, then 8.2, both building on them; 8.9's second part; then 8.7, 8.3, 8.4, 8.5 and 8.6, one at a time, so 8.7 no longer runs beside 8.3 and 8.4. 8.6 adds 8.8's weekly tasks, and 9.1 its stress numbers.

8.10 and 8.11 joined on 2026-11-28 (`D-318`), numbered after 8.9 so the cited numbers hold. The track's order from then: 8.9's first part; 8.1's third plan; 8.2; 8.9's second part; then 8.7, 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6. 8.11's plan is written once 8.10 closes, since its list depends on what 8.10 fixed.

8.12 and 8.13 joined on 2026-11-30 (`D-321`), numbered after 8.11 so the cited numbers hold: the isometric view and floors that Diablo-like action RPGs and Project Zomboid-like survival games are drawn with. The track's order from then: 8.2; 8.9's second part; 8.7; 8.12; 8.13; then 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6. They come after 8.7 so their sketches stand on 8.2's navigation, 8.7's skills and 8.9's spaces, and before 8.3 so its tooling, 8.10's audit and 8.11's profiles take them in. 8.13 is the first cut if Phase 8 runs long, to Later whole.

8.14 joined on 2026-11-30 (`D-323`), numbered after 8.13 so the cited numbers hold: how NPCs move among each other and meet, the player and one another alike, at the scales 8.7 and 8.9 reach. The track's order from then: 8.2; 8.14; 8.9's second part; 8.7; 8.12; 8.13; then 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6. It comes after 8.2 so it stands on 8.2's navigation, perception, minds and squads, and before 8.9's second part so the sim's tiers, choices between characters and scale scene, 8.7's packs, 8.12's crypt and 8.4's goblins stand on it.

8.15 joined on 2026-11-30 (`D-324`), numbered after 8.14 so the cited numbers hold: the redo's H3, a health pass on how sessions run. The track's order from then: 8.15; 8.2's second and third plans; 8.14; 8.9's second part; 8.7; 8.12; 8.13; then 8.3, 8.10, 8.11, 8.4, 8.5 and 8.6. It runs between 8.2's first and second plans, since every later plan pays the cost it cuts and the second is the first to retake its baseline.

8.16 joined on 2026-12-05 (`D-334`), numbered after 8.15 so the cited numbers hold: tooling for the art and sound agents generate, for generation speed and for what the owner's first round meets. The track's order from then: 8.13; 8.3; 8.16; then 8.10, 8.11, 8.4, 8.5 and 8.6. It comes after 8.3 so its family files stand on 8.3's contract and derived maps, and before 8.4 and 8.5 so their asset sessions run on it and retake its baseline.

### Sexton: the proof game, before Phase 9

Joined on 2026-12-17 (`D-352`), with no number of its own so the cited numbers hold: one game, [Sexton](sexton/README.md), built in `examples/04_sexton` on [its own roadmap](sexton/roadmap.md), which gives each of the concept's systems a verdict against the engine (55 rows: 10 data only, 26 game Rust, 18 with a gap), puts each gap in an engine or kit step ahead of the game step that needs it, and runs a step at a time: the grey box and the owner's go/no-go, its Must list, its Should list, then the concept's five proof measures. The track's order from then: Sexton's roadmap, then Phase 9 from 9.1. Phase 9 waits whole; when the roadmap closes, the game's peak scene (a night purge in its town) joins 9.1's genre rows, and what the game forced joins 9.4, 9.5 and 9.6.

### Phase 9: Release

| # | Step | Contents |
| --- | --- | --- |
| 9.1 | Benchmarks, part 2: expansion and C1 (§5.8) | The rows Phases 7 and 8 added, filled out with genre, structural-stress and operation rows; the measured frame timeline; budgets by category (R-Q13, criteria Q12); the dated baseline. One candidate (R-Q14, narrowed). The budgets are set in a session at max (`D-237`) |
| 9.2 | Performance passes | Rows over budget, largest gap first, on internals; the rewrite's §2.1 levers as a list without its breaking-later classes, and the [levers for 9.2](../perf/benchmarks.md#levers-for-92) 7.3 collected; the render thread (W2's R4) only if a row over budget needs it (`D-102`) |
| 9.3 | Stability policy | Q8 decided and recorded, in a session at max (`D-237`) |
| 9.4 | Quality | Rustdoc until `missing_docs` is clean, rustdoc examples, a pinned fixture per format (O2 as changed in §2) |
| 9.5 | Docs and platforms | The rewrite's R6 triage, with 7.16's guidance; W9b's final pass on the getting-started guide; W7b's platform tiers in the README (criteria Q3) |
| 9.6 | Tests | The rewrite's R7 crush on the settled API |
| 9.7 | Records | The rewrite's R8: the old records deleted and the tree tagged (R-Q11); done 2026-11-26 ahead of its place, by the QA pass (`D-314`): `docs/plans/1.0/` and `docs/plans/archive/` deleted, their last commit `2f0ffeb0` tagged `old-records` and read by `just history` |
| 9.8 | Release candidates, then 1.0 | On H2's release script (R3): C3, the release checklist (revised at adoption) run on each candidate; W9c's crates.io only if criteria Q2 says so |

Throughout Phases 7 and 8, each system ships its agent surface (§8) in the step that builds it, and each art or sound need runs through §6, at max.

## 4. Health: H1, H2 and H3

Pulls the rewrite's R1, R3, R4 and R5 forward, builds on the 0.66 pass (§2), and drops the freeze's process. It comes in two parts. H1 is what stops the overhead: it runs before `e01quick2`, so the remaining example stops already cost less. H2 is what needs real tasks to get right: it runs after 7.1–7.3 have given it some. The old records stay, no longer growing, until 9.7 (the owner's answer of 2026-10-16). The operating rules live in one doc, each naming the failure it prevents (R-Q9).

**H1: the cutover's essentials**

| Area | Change |
| --- | --- |
| Git | Agents commit at each logical step in Conventional Commits, checked by a `commit-msg` hook, and stage only the paths they changed (never `git add -A`). A second session in parallel works in its own worktree or clone. The owner pushes. Until H2 moves publishing to a tag push (R-Q15), the release branch and pull request stay the publish step, merged without squashing so the commits survive; then the per-version branches retire (supersedes `D-105`'s uncommitted tree, and `D-079`'s commit clauses and its squash) |
| Records | History stops growing per change: no register rows, catalog stops, roadmap-site syncs or decision amendments per milestone, and a release's changelog section comes from its commits. Maintained docs (`DESIGN.md`, the LLM index, `README.md`, `docs/assets.md`, `docs/validation.md`, known issues, the template's docs) are still corrected in the same commit as any change that makes them wrong. Each frozen record gets a one-line banner naming what replaced it |
| Checks and scripts | Everything that reads a record H1 freezes is retargeted or removed in the same change, since CI runs `just repo-check` and `just script-test` (`ci.yml`): the repository check's `check_roadmap` and `check_summary` (the README block's version check fails at the next cut once the block is frozen), their tests and the `main()` test that patches them; its `just checks` mapping for `roadmap.json`; `roadmap.py` and its test; `release-cut`'s summary write in the `justfile`; `tungsten-next`'s `state.sh`, `SKILL.md`, `roadmap.md`, `prompts.md` and `page.html`; `tungsten-milestone`'s register and README steps and its `skeleton.md`; the docs that name the owned fields (`validation.md`, `releases.md`, the 1.0 README, the decision index's prose). A frozen record keeps its `draft` or `in progress` status under its banner, since `check_plans` refuses a finished status outside the archive. `decision_index.rs` stays, since decisions continue |
| Read path | `AGENTS.md` and the LLM index point at `ROADMAP.md` and this file in place of the register, the catalog and the implementation plan |
| Status | `ROADMAP.md` at the root (Now, Next, Later) replaces the register, `roadmap.json`, the roadmap site and the 1.0 README's owned fields (supersedes `D-109`, `D-118`, `D-152`); `tungsten-next` reads it. Stops keep their IDs (`e01tomes`); milestone numbers end with the register at M85 |
| Plans | `D-140`'s routes, with the 1.0 milestone route retired. Small: none, the commit is the record. Medium: in the session. Large: one plan file, deleted when done. Done means the tests pass and a demo works. A large plan or a risky change gets one critique round at xhigh, and a second only when the first changed a mechanism: round 2s have mostly repaired round-1 fixes, and max has shown no lift over xhigh. `tungsten-milestone` trimmed to that |
| Decisions | Only for choices that constrain later work (dependencies, formats, policy), short |
| Freeze process | Removed: the break ledger, level C's API critique (critique stays for risky areas: concurrency, formats, the render seam), the kit's rule that prefab and scene files keep their fields (w13 §14, `D-153`, `D-157`), `#[non_exhaustive]` sweeps. The API snapshot stays as a free diff |
| Releases | Cut when something is worth shipping, not per milestone, on a working path (Q13) |
| Tiers | `D-151` stays but for its level C clause. `D-195`'s per-stop tier leaves `roadmap.json` (which `roadmap.py`'s `tier()` reads, for the roadmap site) for a rule, extending `D-195`'s reason: a session that generates art or sound runs on Opus max, a code session at xhigh |
| Assets | §6's procedure, on today's generator |
| Habits | The owner's agile gradient (§2), as operating rules, each naming its failure. A new idea is parked as one line in `ROADMAP.md`'s Later, not planned (ideas planned on arrival grew the queue: the 2026-10-25 notes added five stops in a day). Now holds one to three items (a long Now is a waterfall again). The owner plays before the next thing is planned (each playtest since 0.97 added or re-cut example stops planned before it). An agent names scope creep when it sees it and proposes the smallest version (`AGENTS.md`'s silent "no scope creep" lets a task grow unseen). §3's order is intent, re-cut after each game finding (a fixed order is how Phase 7 went unrevised while 01 measured the seams) |
| Docs | The `missing_docs` ratchet in the release checks, from 1,165 distinct items (§2) |
| Measured | Before H1, a baseline from M76–M85: record files touched per change, plan lines per change, the share of a session spent on bookkeeping. Retaken after the first example stops under H1 and the first quick wins. **Taken 2026-10-25** (`perf-runs/20261025-overhead-baseline/`, with its scripts and method): a median of 12 record files per release (116 over ten); a median plan file of 312 lines, 450 with the record edits around it; 17 sessions, of whose 8,696 tool calls 22.1 % were bookkeeping (15.9 % with each milestone's own plan file counted as work), and 20.0 % of output tokens. Plan-only sessions ran 19–49 % bookkeeping, run sessions 15–24 %. The share is a floor: intake and prompt sessions (404 calls, 41–75 %) are left out |

**H2: the rest, on real tasks (7.4)**

| Area | Change |
| --- | --- |
| Releases | One `just release <kind>` with its rehearsal; a final tag publishes on push (R-Q15). Its first kind is a 0.x release that may break anything and bumps the minor version, as today, because Phases 7 and 8 keep breaking. The rewrite's R3 kinds (patch and minor refusing breaks, the frozen RC series, `promote`) switch on at 9.8's first candidate, and are rehearsed there |
| Status | `just status`, derived (R5) |
| Skills | Each rewritten against a no-skill baseline on the tasks 7.1–7.3 produced (the rewrite's R4): a lean planning skill in place of `tungsten-milestone`, a lean `tungsten-next`, one release wrapper, `tungsten-decision`; `tungsten-perf` already rewritten at 7.3 |
| Proposals | The five carried workflow proposals (§2), each decided |
| Agent memory | The plan, perf and release note hubs pruned to what still applies |
| Measured | The overhead retaken, and lower than H1's |

**H3: context, speed and quality (8.15, `D-324`)**

H1 and H2 cut bookkeeping; H3 cuts what a session's context costs, at the owner's request of 2026-11-30 (§2). The survey that day, from the transcripts, the tree and the Claude Code binaries:
- Every session opens at about 58k tokens of context before its prompt does anything (the median first turn of the 39 newest sessions).
- Over the last seven days (150 transcripts, subagents included, at API price weights: input 1, cache write 1.25, cache read 0.1, output 5), cache reads were 78.5 % of the weighted cost, output 12.6 % and cache writes 8.9 %; reads on turns past 300k of context were 58.6 %. 19 of the 39 sessions peaked past 300k and 12 past 600k. Long sessions, not the fixed prompt, are most of the cost; the fixed prompt, read on each of the week's 19,338 turns, is at most about an eighth.
- The session prompt carries five research and document connectors (Consensus, Elicit, PubMed, Scite, Claude Docs) and about 25 skills no Tungsten session uses (office files, browsers, computer use, artifacts). `MEMORY.md`, loaded each session, is 16 KB over 268 notes, its three largest hubs 22–27 KB each.
- `just check` and `just test` run `cargo test` though cargo-nextest is installed (`justfile:26`); sccache is commented out in `.cargo/config.toml`, and mold was measured as no gain.
- The `claude` on `PATH` (npm, which the headless chains and `D-291`'s evaluations launch) is 2.1.110; the extension's is 2.1.332. rust-analyzer is installed and not wired in. The only hooks are PreToolUse: `rtk` and the push guard.
- Research, from the Claude Code docs (code.claude.com: costs, prompt caching, hooks, MCP, skills, plugins, best practices) and Rust build write-ups; each setting named below was found in the 2.1.332 binary:
  - `disableClaudeAiConnectors` in a project's settings turns the claude.ai connectors off for the repository; `skillOverrides` sets a skill `off` or `name-only`, and `disableBundledSkills` the bundled ones; `/skill-doctor` reports each skill's context cost and the skills never invoked.
  - `/usage` attributes use by skill, subagent, plugin and MCP server and shows the main thread's cache hit rate and the cause of its last miss; `/insights` writes a friction report over up to 200 sessions.
  - `autoCompactWindow` and `autoCompactThreshold` set when a session compacts; a PreCompact hook's output steers the summary; `idleCompaction` governs compaction after idling. `/rewind` abandons a path on the cached prefix where `/compact` rewrites it.
  - Subagents' prompt cache lives five minutes by default, so a subagent waiting on a long build re-sends its context; `subagentPromptCacheTtl` sets an hour, at a higher write rate.
  - The rust-analyzer LSP plugin gives diagnostics after each edit and definitions and references as a tool, in place of a grep and several reads; a separate target directory keeps it off cargo's lock.
  - Hooks beyond PreToolUse: PostToolUse (format an edited file, return lint output), Stop (exit 2 sends the session back with the reason, capped by `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`), SessionStart and PreCompact; `/goal` checks a done condition each turn in unattended runs.
  - `/code-review` reviews a diff in a fresh context; `claude plugin eval` scores a skill against runs without it (the project's skills packaged as a local plugin), or a manual baseline with `skillOverrides` off.
  - cargo-nextest runs tests 1.4–3.4× faster than `cargo test` in published measurements, builds unchanged, doctests left to `cargo test --doc`; cargo-hakari keeps dependencies from rebuilding when `-p` builds unify features differently; cargo-insta snapshots trees and dumps; cargo-mutants finds code the tests run but do not check.
  - Declined at the survey: sccache (no incremental or link caching), the Cranelift backend and the parallel front end (nightly only), split debug info (no measured gain on Linux), cargo-semver-checks (`cargo-public-api` covers it), hyperfine and bacon (criterion and `just perf` cover timing; bacon serves a person), ccusage (`/usage` replaces it), output styles (no evidence).

| Area | Change |
| --- | --- |
| Baseline | Before any change, from the transcripts, its scripts kept under `perf-runs/`: the first turn's context, the weighted token mix, the share on turns past 300k of context, output per plan and run session, H1's bookkeeping share (the classifier H2 retook); `just check`'s wall time and an edit-to-test loop's; `/usage`'s attribution and `/context`'s breakdown in a fresh session |
| Fixed context | Connectors off for the repository; skills no Tungsten session uses off or by name only; `MEMORY.md` under a byte cap that a check holds, its hubs pruned, `ROADMAP.md`'s Later row on memory outside H2's hubs taken; `AGENTS.md`, the global `CLAUDE.md` and `RTK.md` read for overlap |
| Growing context | A compaction window or threshold set from the baseline and a quality check on a run; a PreCompact hook keeping the plan, the step and the failing tests; heavy reads, test runs and audits in subagents, as an operating rule naming the failure; a status line with the context and the weekly meter; `subagentPromptCacheTtl` tried on a run with long builds |
| Speed | `just check` and `just test` on cargo-nextest with `cargo test --doc` beside it, on a measured win; cargo-hakari measured on back-to-back example builds, adopted only on a measured win; the `PATH` `claude` updated to the extension's version, with a check that names a gap |
| Quality | The rust-analyzer LSP plugin on its own target directory, measured on a run's edit loop; a PostToolUse hook formatting edited Rust files; a Stop hook or `/goal` with a fast check for the headless chains; `/code-review` of each step's diff before its close, beside the plan's critique; the six project skills against a no-skill baseline; cargo-insta and cargo-mutants each tried on one kit module, kept only for a gap found |
| Out | The tiers (`D-237`); engine and kit code; a new runtime dependency; CI beyond informational (`D-070`); the template's shipped guidance (`D-312`, 8.5); the survey's declined tools |
| Measured | The first-turn context and `just check`'s time retaken at the close and lower: a headless first turn 40,842 → 25,184 tokens, `just check` 83.72 → 75.10 s (`D-326`); the weighted cost per session and the share on turns past 300k retaken on 8.2's third plan, the first under 8.15 since the second ran first (2026-12-01, `perf-runs/815-health/retake.json`, machine-local): the shares lower (all costs past 300k 0.686 → 0.643, cache reads 0.5764 → 0.5407), each session's cost not lower (the plan session 11.92M → 15.12M weighted units; the run 31.12M → 43.90M over 575 → 1,454 turns, 54.1k → 30.2k units a turn, its peak 965,288 → 366,901 tokens and its compactions 1 → 8); the critique's findings 12 → 8 and the run's skipped steps 0 → 0, no worse; the next lever a Later line, the compaction window at 300k |

## 5. Designs the steps start from

The shapes agreed in the session; each step's plan owns the mechanisms.

### 5.1 Levels (7.1 interim, 7.8 runtime terrain, 7.12 authoring)

Runtime terrain (7.8) is everything physics and chemistry need at play time: per-tile properties, layers and one-way edges; outline collision; the Rust auto-tiler; runtime tile changes. It works on today's tile grid. Authoring (7.12) is the format, the commands, the CLI and the editor on top of it. The bullets below cover both.

- **Format.** Our own: one file per room, written by one canonical serializer (sorted keys, stable order, fixed number formatting), with a version field from the start.
- **Identity.** Readable authored IDs (`falls.crawler_2`); save IDs derive from them. 7.1 brings them to today's map first.
- **Terrain as shapes.** Rects, polygons and polylines with a style; one-way, material and layer per edge; grid styles auto-tiled by neighbour mask in Rust at load, headless; per-cell overrides for touch-ups; strip styles for freeform art later (Q3).
- **Collision from outlines.** One-sided segment chains traced from the solid region, in the terrain path where tiles live today, so `Shape` stays `Copy`; no seams between joined boxes.
- **Objects.** A prefab ID with overrides, in tile units, optionally anchored to a named surface so it moves with it.
- **Named things.** Areas, markers, routes and links; tests read names, not coordinates.
- **Commands.** `place`, `move`, `set`, `delete`, `duplicate`, `paint`, `erase`, `link`, `rename`: validated, invertible, journaled. Front-ends: the CLI (`tungsten level apply`, `query`, `check`, `render`, `describe`, on 7.2's foundations), the in-game editor and `tungsten run --script`. Live edits arrive through a watched folder and apply on the main thread (the two-thread rule). A room file's hot reload patches the live room rather than only its tiles, which takes the backlog's live-entity patching.
- **Checks.** Structured errors by room, ID and field path; spawns clear of solids, props supported (01's generator already fails on floating scenery, `D-214`), routes reachable with the controller's own numbers, light and entity budgets.
- **Generation.** A generator is a client of the commands or builds a room in memory. Authoring-time output stays editable: generated objects carry their generator, and a hand edit detaches one. Runtime output spawns through the loader with IDs from the seed and saves as the seed plus changes. Such a save also names its generator's version and each room template's, since the same seed under a changed generator yields other entities and voids the saved changes; a generator change either keeps the old version reproducible or ships a migration, and a test loads a save from before a generator and template change. `check` runs over many seeds headless.
- **Slopes.** Fixed angles (45° and 2:1) in the tile art and the auto-tiler; physics in §5.6.

### 5.2 Chemistry (7.10)

- **Properties:** hierarchical tags on prefabs and tiles (`material.wood`, `flammable`, `conductive`); numeric properties as stats.
- **Stimuli:** a damage type is one; contact, heat, wetness, light, a blast and an impact are others; statuses emit them. Light reads a core light-at-a-point query over `Light` components (P7-5).
- **Statuses:** data with an intensity from 0 to a max, decay and stacking. Bands at thresholds grant tags and behaviour: chill slows in proportion and freezes at its top band. Effects scale with intensity through `curves`. A status can change stats, tags, physics and behaviour, emit stimuli on a period, carry a look (tint, particles, light, a sound loop) and run outputs when it ends. No `Health` is needed.
- **Interactions:** a stimulus matched against the receiver's properties and statuses, the most specific rule winning. Outputs: build, apply or remove a status; spawn; blast; emit a stimulus; damage; transform (`become` a prefab or `set_tile`, optionally reverting); consume intensity.
- **Spread:** a status emits a stimulus in a radius on its period, to entities and tiles.
- **Tiles:** statuses optional per layer or style, stored sparsely by cell.
- **Fuel:** a drained stat whose zero runs the status's end outputs; it covers the backlog's draining effect.
- **Guardrails:** the kit names no element. Rules match tags and thresholds, outputs come from a fixed vocabulary, there are no conditions or variables, and anything beyond calls a game's named Rust handler. One fixed phase after damage resolves, on the fixed step, in a stable order, with a per-step cap through a saved queue; the kit's determinism hash moves once, under 7.3's guards. Physics layers stay collision-only.
- **Bounded work:** the cap bounds processing, not growth, so pending work is bounded separately, as 01's cascade already does it: one pending entry per kind and target (`features/elements/cascade.rs:207-211`), a queue bound with a counted drop (`:212-213`), and a chain-depth limit so cyclic rules end. Tests show a two-rule cycle ending and a spread flood at 12,000 bodies staying under the bound.
- **Replaces:** the ailment ladders on `damage_types`, the buckets and `ailment_threshold`, and today's effects, merged into statuses (Q17); in 01, its element state on bodies, the cascade with M81's detonations, the restated reaction sites, `BallBurn`, `Frozen`, M81's `Fuel`, the hazard douse, the lava-frost prefabs and M85's lava front.
- **Needs:** a cheap "properties within r" query, which K14's per-step index rebuild makes costly today; runtime tile changes (7.8's runtime terrain); identity kept through `become` (§5.5); looping cue voices.
- **Naming:** the kit's `react` domain (cues, counters, levels, loot) and its `kit_react` phase already exist, so the rules here need a name that doesn't collide (Q11).

### 5.3 Admission rule (7.10, Phase 8)

Phase 7 items: 01 or the template uses the item, and a recipe exists in the other genre. An item whose job is one genre's (the controllers) needs only 01's or the template's use (G1). Phase 8 items: a paper design or 01's refresh (8.4) needs it, recipes cover it and a sketch exists where feel matters, and the owner accepts; navigation on platforms enters through 8.4's goblins, since neither design covers it, 8.12's and 8.13's view and floors on `D-321`, and 8.14's patterns and encounters on `D-323`. The kit's genre tags are the 1.0 genres, `platformer`, `top_down`, `rpg`, `shooter`, from `D-218` `arpg` and, from `D-316` at 8.9, `sim` (G3; the paper designs' §5 shows their uses bring 21 of the 24 components the drop of `grid` and `shmup` would strand back to two genres). This amends `D-172`'s two-genre recipes with a real user, and re-triggers the backlog rows that wait for "a second game": 01's use is enough. From `D-352` a third user joins 01 and the template: an item also enters when Sexton's roadmap's build sheet names it as a gap and the game uses it, with recipes in two genres.

### 5.4 Boot loading (7.9)

A `boot` asset group (a font, a logo, a bar) shown first, then the rest loaded in time-budgeted slices on the main thread with progress; the template's shell shows a splash. A startup capture comes first, and 7.3's operation rows hold it after. A decode worker thread only if the capture shows decoding dominates, as its own decision under the two-thread rule. Loading between areas waits for 8.1.

### 5.5 Saves (7.1 IDs, 7.9)

A component registers as saved in one line, and kit components register themselves. Map objects keep §5.1's IDs and runtime spawns take IDs from their spawner. A save is plain JSON: per area visited, its level reference with its changed components, despawns and runtime spawns in full (G4: Lantern Ward keeps five areas); then registered resources. Each component carries its own version and migration, so adding enemies to a map never touches a save. The game writes only state that is no component, and the template's capture and restore become one call each. The autosave's main-thread cost has a benchmark row and a budget.

Entity references inside saved components (owners, sources, hit targets, contact history, references held in resources) are saved as stable IDs and remapped in a second pass once every entity exists, as 01 does by hand today (`save.rs`'s `name_targets` and `name_sources`, lines 1904 and 1925). A reference into an area that is not loaded stays a stable ID until that area loads, and resolves then; nothing in a loaded area may require it before. 7.9 designs this with saves of many areas, and 8.1's loading between areas tests it: a restore, then a move into the area a saved reference points to. The acceptance test is a restore into a world whose entity allocations differ from the saved one, with 01's existing save tests passing unchanged. One of them checks that an attack saved mid-hit never hits twice after a load (`tests/game/saves.rs:1157`, `@bb1e4c0`; 1144).

### 5.6 Physics (7.8)

Friction first; contact events with closing speed, begin and end; sensor exit; impulses and radial impulses; one-way edges; outline collision (§5.1); the controller pushed and riding, with M84's opt-in shove (`D-213`, a velocity hand-off inside the controller) moved onto impulses and contacts, and a controller with locked input no longer stopping dead at a body it cannot shove (K30); slopes with floor normals, climb and slide limits and snap-down, in place of M84's step climb, which sets the position where no contact sees it; `Shape` made `#[non_exhaustive]`; a cheaper query index (K14). The physics hashes move with these, under 7.3's guards. Rolling and joints: Q1, Q2.

### 5.7 What 1.0 promises

A fully featured engine, tooling and kit to support game development in six genres: platformer, top-down, story-driven RPG, shooter, from `D-218` action RPG and, from `D-316`, simulation (survival and colony). From `D-321`, action RPGs and simulation games may be drawn isometric, with floors, on a flat ground plane; orthogonal stays the default (§5.12). From `D-334`, the tooling covers the art and sound a game's agents generate: family files, per-family generation, a toolkit, one review command and checks before the owner's round (§5.14). No API stability promise at 1.0; the policy after it is 9.3's decision (Q8).

### 5.8 Benchmarks in two parts (7.3, 9.1)

The rewrite's §2.2 is the starting list; the owner's answer of 2026-10-23 splits it. The runner comes first, so the churn of Phases 7 and 8 is guarded. The workloads are expanded and budgeted once the systems exist.

- **Part 1, runner and guards (7.3):**
  - **The runner:** verdicts against absolute budgets as well as A/B compares; a same-sitting A/A and the one-rerun way out for known drift rows, built in; code-placement noise handled by default; a contamination check at sitting start; RSS compared within a sitting only; GPU timestamps read back without stalling the frame (today's timed frame blocks on `device.poll`); a short guard mode beside the full sitting.
  - **Counter guards:** deterministic counters as noise-free guards. In `just check` and CI, the CPU's: allocations, archetype moves, events, and the extracted instances and batches the headless harness's `FrameDraw` holds. The harness has no renderer (`crates/tungsten/src/testing.rs:2`), so the GPU's draw calls and upload bytes are local checks beside `just smoke` and `just visual`. Time rows stay local too (`D-070`).
  - **Rows:** a minimal set ported, the old suite's core rows that still measure something, plus 01's full pit and the template frame (Q12). No budgets yet; provisional baselines only.
  - **Purge:** the old suite, its tests and data purged, after carrying `benchmarks.md`'s engine findings and open proposals into 9.2's lever list and keeping the machine-level capture facts that stay true.
  - **Retired:** per-milestone performance sittings, replaced by the guards and a sitting per minor or major release (the rewrite's R10).
- **Rows as systems land (7.8 to 8.2):** each system step adds its row and counter guard in the same change: save snapshot cost, boot to first frame, friction and slope piles, interaction spread at 12,000 bodies, navigation and AI crowds, dialogue-heavy UI frames, bullet density.
- **Mid-roadmap passes (7.14 CPU, 7.15 GPU):** after 7.13, with 01 on the new systems as the workload and the rows 7.8–7.13 added.
  - **Capped:** measured structural costs that Phase 8 builds on, each fixed only for a measured cost on a row, with no budgets yet (9.1 sets them). 7.7's plan names each pass's finite list (the largest measured costs among the step's candidates) with a target per item, a share of the row's time to remove; a pass ends when its list is done, and everything else waits for 9.2.
  - **Split by resource, but guarded.** The rewrite argued against splitting its final passes by area, since extract cost moves across the CPU–GPU seam (its §2.4). Here each pass keeps the whole-frame row and the other resource's rows not regressed, which answers that.
  - **The payoff:** 9.2's passes start from a lower floor.
- **The kit pass (8.11, `D-318`):** after 8.10 and before 8.4, on the Phase 8 rows, sketches and scale scenes, since 01 runs none of Phase 8's systems before 8.4. Capped as above, its list named by its own plan; digest-equal changes only, checked by 8.10's differential tests; 01's, the template's and the GPU rows not regressed. What its list leaves joins 9.2's levers.
- **Part 2, expansion and C1 (9.1):**
  - **Expansion:** genre rows from Phase 8's sketches and 8.4's refreshed 01, and the paper designs', 7.19's and 8.8's stress numbers; structural stress rows (entity-count scaling, spawn and despawn churn, event volume, load and hot reload, startup parse); operation rows (boot, a level load, a save, a hot reload). Each row names its budget category and the surfaces it exercises.
  - **C1:** the measured frame timeline, budgets by category (frame, operation, scaling; R-Q13 and criteria Q12) and a dated baseline on every row.
  - **Then:** 9.2.

### 5.9 UI pass (7.17)

From the review of 2026-10-28 at `46fd24f`, whose fresh-context survey read `core/ui/`, the template's shell, 01's copy, the fixtures and the CLI. The retained tree (`D-125`) holds up. The cost sits above it: each consumer hand-builds the same parts, and an agent cannot see a screen without a GPU and a scratch crate.

- **Measured:**
  - The shell is 2,790 of `D-199`'s 2,900 lines (`tokei`), so 7.11's boot screen and 8.5's polish fit only if parts leave it.
  - `shell/widgets.rs` is 339 lines; the fixtures rewrite eight of its helpers (`examples/03_fixtures/src/ui/widgets.rs`).
  - Styles change by read-modify-write at 23 sites, and `set_overrides` replaces the whole set, so `widgets::fill` drops text overrides (`core/ui/tree.rs:1221`).
  - Handlers identify a widget by list position or caption (`keybindings.rs:243-248`, `settings.rs:619`, `shell/mod.rs:906`).
  - Tests walk the tree by hand: the template's `find`, `shown_modal`, `named` and `shows` (`tests/game/main.rs:112`) are copied into 01's tests, and `UiHarness::find` has one caller. `fit.rs`'s fit rules (about 110 lines) are general geometry.
  - Nothing reads the theme's spacing tokens, and 45 constants keep the shell's styling in Rust (`shell/theme.rs`).
- **Framework.** These move into the engine:
  - Core (`tungsten-core::ui`) takes the tree-only builders:
    - the screen card and the heading, note, small, mono and danger text;
    - the choice, slider and toggle rows, the tab rail and `Menu`;
    - a layout-only group, since today's panel paints a surface and border by default;
    - a meter, for 7.11's bar and the HUDs.
  - The umbrella (`tungsten`) takes the parts that need the state stack and `Time`: confirm, toast, and a modal screen helper on `own_root` and `RootCover` (`D-163`).
  - Core also gains:
    - `edit_layout` and `edit_overrides`;
    - a typed key per widget, carried in `UiEvent`, named so it doesn't collide with the kit's `Tags`;
    - buttons named by their captions;
    - shrink-to-fit text, or the wrap fix that `title.rs`'s `one_line` works around;
    - an option to snap layout to whole pixels (01's HUD snaps by hand);
    - named text styles and spacing in the theme file, which `D-148` already reloads.
  - The harness: `UiHarness` queries (the front-most shown modal, by name, by key, focusable only) and `assert_fits`.
- **Application.** These stay the game's: what each screen holds (the settings, the save slots, the binding rows from `BINDABLE_ACTIONS`), HUD bindings that read the world each frame, the title's art, and the game's options. The shell's `ui_*` string literals become core's `UI_*` constants, a fix in the template.
- **Agent surface:**
  - a tree dump as JSON (ID, kind, key, accessible name, text, rect, focus, shown), from the harness and from `tungsten describe`;
  - a named screen rendered to PNG on 7.2's `render` path, reached by `run --script`;
  - `tungsten new screen <name>`;
  - `assert_fits`, which any game's tests can call.
- **Waits:**
  - data-declared screens, which are 7.20's (§5.11), and a schema for theme files, which its schema export covers;
  - tooltips, popups and bars beyond the meter, which 8.1 takes as its inventory and shops need them; text input and drag and drop (8.1);
  - grid layout (`D-124`), localisation and accessibility.
- **Constraints:**
  - `D-125`'s closed kinds and text-only inheritance stand. Named styles are applied, not cascaded, and keys and named styles take one entry amending `D-125` (Q21).
  - Core stays free of `wgpu` (`D-007`), and 01's shell stays a byte copy (`D-197`).
  - The harness measures text at a fixed advance (`testing/ui.rs:1-4`), so `assert_fits` approximates glyph widths; the visual tests remain the local check.

### 5.10 Camera rigs (7.18)

- **Today.** One `CameraController` resource follows one entity with a centred dead zone and one smoothing rate (`D-100`), clamps to one rectangle and adds trauma shake (`D-073`).
  - `CameraState` is both what a game writes and what the camera outputs. The camera tells them apart by comparing against the previous frame's output (`core/camera.rs:136-167`); that is how a shot driver that wrote both the zoom and its multiplier drew at base².
  - Follow tracks the entity's point, which is its sprite's top-left, not its centre.
  - 01 snaps its camera (dead zone 0, smoothing 1, `features/level/mod.rs:121-123`), takes the camera over each frame for its title view (`level/title.rs:208-224`), and computes its zoom from the window by hand, as the template does (`level/systems.rs:32-39`, `sample/mod.rs:254-255`).
  - Static Front's lead is about 40 lines of game Rust (SF29); Lantern Ward's interiors and cutscenes need a scripted camera (LW21, P8-4).
- **Patterns from established engines:**
  - A rendered camera kept apart from the shots that describe it: the highest-priority live shot wins, a switch blends, and a cut is a zero-time blend (Cinemachine's brain and cameras; Godot's Phantom Camera).
  - Follow as a dead zone with per-axis damping and an offset (Cinemachine's Position Composer, Godot's drag margins and smoothing, HaxeFlixel's follow styles), with a lerp per 1/60 s that `D-100` already matches.
  - Confiners per area, smoothed at their edges.
  - Region anchors, forward focus and cue focus in side-scrollers (Keren's "Scroll Back", GDC 2015).
  - The step takes the 2D core of these, not a cinematic toolkit.
- **Shape:**
  - **Output apart from input:** only the camera system writes `CameraState`; a game writes rigs.
  - **A rig** is one of:
    - `follow`: a target, an anchor offset, a dead zone, per-axis damping, and a lead along velocity or aim with a cap and its own damping;
    - `fixed`: a point or a rect;
    - `scripted`: a game, or a later timeline, writes its point.

    Each rig has optional bounds, a view height in world units (the zoom follows the window) and a priority. It is a component in prefabs and scenes (Q23). The `CameraController`'s fields become the base rig, and `camera_target` stays as the follow rig's shorthand.
  - **Selection and blends:** the highest-priority live rig wins, and a tie goes to the latest raised. A switch blends position and view height over the incoming rig's time and ease; a time of 0 cuts. A change of bounds rides the blend instead of snapping.
  - **Triggers:**
    - a `camera_zone` on the kit's `zone` raises its rig while a target is inside;
    - a cue action raises or releases a rig by ID, beside today's `shake`;
    - a game state raises one, as 01's title does.

    Shake stays an additive layer after selection.
  - **One view:** `wrap`, `stay_in_view` and `despawn_outside` judge the same unshaken view (known issues, the kit's motion).
  - **Surface:** a debug overlay of the dead zone, bounds, zones and lead point; `describe` of the live rigs and the winner; inspector rows.
- **Waits:**
  - several targets framed at once;
  - split screen and viewports;
  - cameras that render to textures;
  - rails and paths;
  - pixel snapping of the output, whose fix route is W12b's atlas shimmer (known issues).

### 5.11 Screens as data (7.20)

The owner's answer of 2026-10-28 moved data-defined screens out of the 1.x backlog (`backlog-1.x.md`'s accessibility and docking row) into 1.0 (Q22).
- **Why:** an agent changes a checked file more safely than Rust. A screen file is validated at load, hot reloads, renders on 7.2's path and needs no rebuild. 7.17's builders keep a Rust path for what data cannot say.
- **Format:**
  - One file per screen in the manifest's `ui_screens` section, named by ID (`D-009`), beside `ui_themes`.
  - Written by one canonical serializer (sorted keys, stable order) with a version field from the start, as §5.1's room files are.
  - A tree of 7.17's builders and `D-125`'s closed kinds. Each node has its key, layout and named style, and its text is literal or bound.
- **Bindings:** names the game registers in Rust, each reading the world:
  - text;
  - a toggle's or a slider's value;
  - a meter's fill;
  - visibility;
  - rows repeated from a provider (the save slots, the binding rows).
- **Actions:** a fixed vocabulary: push a screen by ID, pop, send a named action, set a setting. Anything else reaches the game's Rust as the widget's key in `UiEvent`.
- **Guardrails, as §5.2's:** no expressions, conditions or variables. Anything past the bindings and actions is a named Rust handler. A game may build part of a screen in Rust and mount it under a keyed node, and 7.17's screen helper loads a screen by ID.
- **Reload:** a changed file patches the live screen, keeping focus by key. Reloads arrive through the watcher and apply on the main thread (the two-thread rule), on `D-148`'s path.
- **Checks and surface:**
  - `tungsten check` validates every screen with field paths: unknown fields, styles, bindings, keys and screen IDs.
  - A JSON Schema export (§8).
  - `describe` and `render` show a screen.
  - A test runs `assert_fits` over every screen file.
- **The shell:** its static screens become files where that shrinks them (title, pause, game over, confirm, options). The saves and keybindings screens keep Rust parts. 01's copy follows (`D-197`), and the screen files fall outside `D-199`'s code budget.
- **A decision:** one format entry at 7.20, for the sections, the version field and the binding and action vocabularies.
- **Waits:** expressions and scripting, string tables for localisation, and a visual editor.

### 5.12 Isometric view and floors (8.12, 8.13)

The owner's answers of 2026-11-30 (`D-321`): Diablo-like action RPGs and Project Zomboid-like survival games are drawn isometric, and 1.0 promises both genres.
- **Research, 2026-11-30**, from web search summaries (Project Zomboid's blog refuses automated fetches), for techniques only:
  - Diablo II: a 2:1 grid; a floor tile holds 25 subtiles, and wall art is cut into 32 × 32 blocks, so walls sort piece by piece; most walls turn see-through while the character stands behind them.
  - Project Zomboid, Build 42: levels −32 to +32 in place of eight storeys, basements among them; whole chunks cached with a depth buffer until lighting or a cutaway changes them; walls near the player cut to ankle height by shaders combining textures (2018); a vision cone apart from tile lighting; light that bounces and leaks through windows and doors. Its characters are 3D models, which stay out.
  - Engines: Unity's chunk mode sorts a tilemap as one item, so no sprite draws between its tiles, and its individual mode sorts each tile among the sprites at a per-tile cost; Godot sorts each tile by a sort origin set per tile.
  - Depth sorting: an order between arbitrary boxes takes a dependency graph and a topological sort, which cycles and overlaps break; art cut to single cells needs none.
- **Today:**
  - `Transform` holds one `Vec2`, which physics and every extract read.
  - The `.tmj` loader reads no `orientation` (`core/assets/tilemap.rs:54`): an isometric map loads without an error as an orthogonal grid of its tile size.
  - The tile extract places a cell at its origin plus column and row times the tile size (`tungsten/tilemap_extract.rs:271`), and a raised layer sorts as one block at its `z`.
  - The default extract opens a batch for each class in each z run (`tungsten/sprite_extract.rs:1284`), so a sort by y costs about a batch a row; `gpu_depth` orders batches, not instances (`D-297`).
  - The lit shader measures a light's reach in world XY (`assets/shaders/lit_sprite.wgsl:249`).
  - The kit's `DepthSort` sets `z_order` from the drawn y (`present/depth.rs`); `Facing` snaps to eight directions; the grids filter tiles by physics layer (`nav/grid.rs`); spaces hold members by position alone (`sim/spaces.rs`); `CameraState` has `screen_to_world`.
- **Shape:**
  - **A flat ground plane.** Positions, physics, navigation, perception, AI, spaces and saves stay in the plane; the default extracts convert to the view, so the render crate stays 2D but for the lit shader's elliptical reach. Orthogonal is the default and costs nothing; a camera matrix that turned the plane would skew every upright sprite, so the conversion is per point.
  - **Draw order.** Ground layers draw under the sprites as they do now. Standing layers sort per cell among the sprites by each tile's foot; art wider than a cell is cut per cell, as Diablo II's walls are; there is no dependency sort. `DepthSort` reads the ground's x + y, the converted y's order. A height lifts a sprite above its ground point (an arc, a projectile at chest height) and touches no physics.
  - **Batches.** Neighbouring batches that share an atlas and material merge across z runs where no pixel changes, so a sort per row costs batches only where classes interleave; Project Zomboid's chunk cache waits for 9.2, should a row need it.
  - **Occlusion.** Walls between the camera and a focus fade or swap to a cut variant, a tile property beside `broken` (8.12); floors above the focus and a space's roof over it hide (8.13).
  - **Floors.** A floor is a set of physics layers: the step, the grids and perception's casts take the filters that keep to it, and stairs and ladders are navigation links that change it. The 32 layers a game shares with its own bound the floors an area holds.
  - **Controls.** Movement and facing by screen direction; the cursor's world point through the inverse.
  - **Authoring.** The room format names its orientation, and `level apply` and `level render` work through the view from 8.12; Tiled's import, the editor's picking and Aseprite's eight-facing sheets are 8.3's.
- **Waits:** 3D models; staggered and hexagonal maps; height in physics (ledges a body climbs between floors); cached chunks; streaming past 8.1's areas; light stopped by walls (P8-17's optional half).

### 5.13 NPC behaviour (8.14)

The owner's request of 2026-11-30 (`D-323`): a targeted step on NPC AI and movement patterns, player to NPC and NPC to NPC, with larger behaviours in a simulation style and cost a concern.
- **Research, 2026-11-30**, from web search summaries, for techniques only:
  - Context steering (Andrew Fray, Game AI Pro 2, chapter 18, from his GDC 2013 AI Summit talk): a map of scalar slots, one a heading; an interest map and a danger map; danger masks interest and the best slot left steers. Written for games where the player watches single agents closely, where summed steering forces cancel and jitter.
  - ORCA (van den Berg et al., 2011; the RVO2 library): each agent takes half the responsibility for avoiding each pair, a small linear program an agent; thousands of agents in a few milliseconds and the smoothest paths among the velocity-obstacle models compared; heavier an agent than a context map, and its determinism under threads unstated.
  - Attack tokens (Doom (2016), as id's talks are reported): an enemy takes a token from a shared pool before it attacks and returns it after; a token may be stolen, cancelling the other's attack; harder settings hold larger pools; an enemy without one presses by strafing, advancing or taking cover.
  - Level of detail and time slicing: distant agents run a coarser AI, many decisions need running only once or twice a second, and a budget a frame spreads expensive work over frames.
- **Today:**
  - Steering seeks, flees or arrives (`kit/motion/steering.rs:33`); `follow`, `orbit` and `path_follower` place or move an entity on a fixed shape. Nothing pursues with a lead, wanders, keeps range, strafes, surrounds, flocks, queues or holds a formation.
  - Nothing keeps agents apart: a navigator leaves the bodies in its way to its mover's slide, and far movers pass through each other (the simulation design's §6.1).
  - Perception's sharing tests every perceiver against each sharer (`kit/ai/perception.rs:1196`) and hearing every noise against each hearer; physics queries see no bodiless mover and read the last step's index.
  - Throttling by distance is the sim's tiers' alone (PS-23, 8.9's second part); the ARPG design keeps 120 monsters in view and 300 awake in packs of 6–12 (`arpg-design.md:521`, deleted when 8.7 closed; `git show f1861364:docs/plans/arpg-design.md`), which get none.
  - No hostility query: perception, targets and filters read tags, and LW7's trust and faction counters are stored with nothing reading them. Adverts sit on interactables, spaces and ground items (PS-14), not on characters. Nothing limits the attackers on one target or keeps threat, and perception records who it saw, not what they did.
- **Shape:**
  - **One composition.** Context steering over a fixed set of directions; a pattern is a set of contributors in data; the navigator's path, a target, a formation or surround slot and a flock's heading are interest, and neighbours, walls, hazard cells, telegraphed areas and enemy influence are danger.
  - **One neighbour index** a step from `Position`, in the kit's `ai` domain, bodiless movers included, a fixed order within a cell; every scan of agents by distance reads it.
  - **Level of detail for any game.** Think rate and steering detail by distance to the view; choices, repaths and looks through one queue under a step cap. 8.9's second part's tiers build on it rather than owning it.
  - **Exact on the workers.** Each agent's steer is pure given the step's snapshot, so it maps on `D-311`'s workers and is applied in order, equal to the serial run bit for bit.
  - **The player is an agent under the same rules:** the interactor reaches characters' adverts, tokens and slots are kept about the player as about anyone, and perception witnesses the player's acts.
  - **Saved:** opinion and reputation. **Unsaved:** tokens, slots, threat, influence and steering state, found again after a load, as reservations are.
  - **Decisions** stay `D-316`'s: scoring picks, and a sequence or a game's `StateMachine` runs the pick.
- **Waits:** ORCA; a planner (GOAP, HTN) or behaviour trees; navigation meshes; learned behaviour; dialogue trees between NPCs (they bark by `say`); news carried further than one telling.

### 5.14 Generated content (8.16)

The owner's request of 2026-12-05 (`D-334`): better tooling for the assets agents generate, for generation speed and for the quality of what comes out. Every asset in the tree is generator output: an Opus 5.5 session at max writes the Python that draws or synthesizes it (§6).
- **Today:**
  - 01's tools are 14 Python files of 21,905 lines, 11 of them on Pillow, which a scratch venv supplies here; its primitives (`pixels.py`'s `Part`, `shade`, `grade`, `compose` and `outline`, `actors.py`'s `two_bone` and `strand`) are its own, and only its sounds share code, the template's `synth.py`. A full art build takes about 55 s for 2,407 sprites, the sounds 30 s, `generate.py --check` with its tests 9 min and `just level-check` 9–11.5 min (7.13f's art-tools plan and run, 2026-11).
  - The fixtures' generator (1,642 lines, standard library only) wrote its own PNG encoder, noise, ramps, normal encoding and a ray tracer (ellipsoids, capsules, boxes, lathes) that drew 8.12's walker in eight facings from one model with its normal maps baked; the owner accepted that family in round 1.
  - Review tooling is rewritten each time: the 12 review folders since 2026-10-23 (`perf-runs/*-review/`, machine-local) hold 131 hand-written scripts, 4 to 24 a folder (sheets, shots, loops, exports, review and listening pages, prototypes, cleanups), and the three since `tungsten render` landed (`D-225`) still 4 or 5 each.
  - The isometric family's session (2026-12-05), the one asset session on today's tools whose transcript is kept: 1.3 active hours (gaps over 15 minutes cut), 176 model calls and 317k output tokens; its tools ran 8 minutes, so about 88 % was the model's own time, and of the 70k characters of files it wrote, 19 % were review scripts.
  - Rounds: of the 14 art reviews whose rounds are recorded (2026-10-21 to 12-05), 5 were accepted on the first draw, the median 2.5 draws and the most 6; 4 of the 8 since 2026-10-26. The misses recur: a piece that reads as something else (chevrons as a pine tree, dotted arches as barbed wire, a lens as an eye), anatomy off a skeleton, props floating, overlays too strong in linear light, effects that do not read as their names; the owner found each, not a check before the round.
- **Shape:**
  - **The family file** is the brief's contract as data, read by the check, the placeholders, generation and review, so art changes inside it touch no code (§6).
  - **`tungsten` orchestrates; builders stay the game's.** A family's builder is a command its file names. The authored files stay in the game's tree and load as they do now, so nothing is preprocessed at build time (`DESIGN.md`'s non-commitments).
  - **The toolkit is a copy the game owns**, on Python's standard library as the template's tools are, so no venv; 01 keeps Pillow for its own code.
  - **Checks before eyes.** Each mechanical miss the owner's notes record becomes a check the review command runs; what no check can judge, the fresh-context look names before the owner sees it.
  - **Wall time.** With the model's own time near nine tenths of a session, the speed is in what a session writes and redoes: the review command, the toolkit and the checks each remove some; a brief's families drawn in parallel cut wall time only if the retake's notes hold.
  - **The owner's review stays a page and notes.** No owner-side editing tool (§2's answer of 2026-10-23); the page is shareable as an artifact, as `e01flask`'s was.
- **Waits:** image models or other services called from the tools; 3D models as assets; comments taken in the review page.
- **Measured:** the transcript baseline retaken on 8.4's first asset session (2026-12-11, `D-343`), three pieces drawn by three subagents at once, two of them hand-made Aseprite files, against the isometric family's session re-measured from `2cf2daf6`: active hours 1.28 → 1.68 on the main thread; calls 176 → 191 (575 with the subagents); output tokens 316,546 → 158,795 (683,210 with the subagents); the tools' time 8.5 → 3.2 min, the model's share 88.9 → 96.8 %; characters written 70,039 → 116,987 with the subagents, review scripts 13.7 → 0.0 % and other review files 5.5 → 0.0 %, hand-written review scripts 5 → 0; the first review page at 47.7 → 56.5 active minutes, after 128 → 98 main-thread calls (463 with the drawers and the look) and 271,448 → 82,541 output tokens (598,737 with them); rounds 1 → 1, the owner's note "looks good". The parallel trial kept: about 157k output tokens a piece before the look against 271k for one family drawn alone, its cost each drawer's own reading of the direction and the tools.

## 6. Asset sessions

| Stage | Who | Output |
| --- | --- | --- |
| Brief | The planning session, at xhigh | One asset family: IDs, sizes, anchors, frame counts, clip names, palette, art-direction notes |
| Generate | An Opus 5.5 asset session at max (the [operating rules](../operating-rules.md#tiers)), on that brief only | The files and a review sheet: a contact sheet, animated previews, in-game captures |
| Review | The owner | Notes or acceptance; rounds repeat, in a new small session when the context grows |
| Lock | Mechanical | Accepted files' hashes, enforced by the generator's check |
| Build | Code sessions at xhigh | Code and data against the brief's contract, on placeholders until the art is accepted |

The brief's contract (sizes, anchors, frame counts, clips, hitboxes) is what code depends on, so art changes within it touch no code. The procedure starts at H1, and the first example stop under H1 that draws new art is its first trial (the draft named `e01h`, which landed as M82 before H1). Its mechanics land in 7.1 (generation per family, locks, anchors and hitboxes as data) and 7.2 (review sheets from `render`). Sounds and music follow the same loop (Q5).

In-game captures stay lean (the owner, 2026-10-28): loops only of what moves or reads only in play, one to two seconds a beat at 20 fps; static art (tiles, icons, props) takes the contact sheet and a few stills; each round re-shoots only the scenes whose art changed; the close re-captures nothing, since the generator's contract tests and check guard the files. A loop is one run of `tungsten render --loop` (redo 7.2); before it, each frame was a game launch of about 1.4 s, and `e01flask`'s three rounds took about 1,400 frames, some 35 minutes.

From 8.16 (`D-334`, §5.14) the loop's mechanics are `tungsten`'s: the brief is a family file that the check, placeholders, generation and review read; the generate stage draws on the toolkit a game carries; and the review stage is one command's page, with its checks and a fresh-context look run before the owner's round.

## 7. Briefs

### 7.1 Analysis pass

- **Goal:** every place 01 compensates for the engine, kit or template, with evidence, ranked by the code a generic fix would delete and how often the pattern recurs.
- **Scope:** 01's `src/`, `tests/` and `tools/`, and the template. The engine and kit are read only to verify claims. Bugs are noted, not chased. Seams 7.1–7.4 already fixed are marked as done, not re-reported.
- **Readers:** about eight, with small folders grouped (enemies; elements; toys; level and tools; spells, gun and lightning; combat, player, audio and run; `save.rs` and the root files; the template), each reading its share whole and filling one row shape: pattern, `file:line`, lines, what the engine, kit or template lacks, the generic fix, dependencies.
- **Lenses:** helpers copying engine logic; Rust where data belongs; markers where tags belong; hand-ticked timers; per-kind arms; constants restating data; save and ordering boilerplate; performance workarounds; positions copied into tests; duplication in the tools.
- **Seeds:** the feedback plan's K-rows (K1–K31, `example-01-feedback.md` §6; K6, K15–K18 and K24 are fixed), the backlog rows citing 01, known issues, §1's sweeps, and the paper designs' registers (already folded into §3, so not re-reported).
- **Then:** a merge pass, a fresh-context check of each row against the source, the owner's triage.
- **Stop:** every folder read once and every row verified; no second rounds. The 2026-10-14 whole-repo review is the cost lesson.

### 7.2 Paper designs

- **Scope:** each design is a game one developer with agents could ship in a few months; a probe pitched as a large commercial production finds gaps no 1.0 needs. Original, not modelled on an existing game.
- **Coverage first:** the session writes the coverage matrix before the designs: view and movement, world structure, AI, entity counts, chemistry, story and UI, saves, input, pipelines. The two designs split it between them, complementing 01 and each other.
- **Default pitches,** which the session may improve on:
  - **Lantern Ward, a story-driven RPG (top-down).** The new night warden of a fog-bound harbour town. By day: dialogue, trade, quests and the townsfolk's trust. By night: the fog brings things that hunt by sound and fear light, and the lamps are kept lit with oil and fire. It stresses:
    - dialogue with conditions, quests, a journal, NPC schedules and a day-and-night cycle
    - shops, inventory and equipment
    - cutscenes, five streamed areas and a persistent world in the save
    - lighting as gameplay, and chemistry: oil, fire, wet fog, light as a stimulus
  - **Static Front, a tactical twin-stick shooter (top-down).** Clearing a derelict research facility of rogue security units, eight rooms a run built from room templates. It stresses:
    - squads that take cover, flank, suppress and retreat
    - perception by sight and sound, with memory
    - navigation around cover destroyed at runtime
    - dense projectiles meeting moving bodies, and hit-stop
    - weapons as data (recoil, spread, reload) and gamepad aim
    - runtime generation, and destructible terrain through chemistry: explosive canisters, fire, EMP on `conductive` things
- **Per design:**
  - One page with numbers: map sizes, entity counts, statuses and interactions, screens, what a save holds.
  - A production list: sprites, sounds, rooms, dialogue lines and enemy kinds, and how each is made with our tools, so the pipelines are probed as well as the runtime.
  - Five agent tasks a developer would hand an agent every week; these become 7.13's and 8.6's evaluation tasks (§8).
  - Stress numbers (bullets on screen, agents awake, NPCs loaded), which become 9.1's rows.
  - A use of the engine's lighting, post stack and chemistry.
- **Build sheets:** per system, how it would be built today, naming engine and kit items, data kinds and prefabs, with one verdict: data only; game Rust (size and why); gap (what is missing); blocked (a rule or the architecture).
- **Walkthrough:** one minute of play per design, tracing the systems that run, the events, their order and what is saved.
- **Evidence:** every "data only" or "game Rust" verdict cites an item in `api/*.txt` or the components snapshot; every gap names what was searched for. A fresh-context verifier checks the citations; `/critique` on the build sheets is optional.
- **Output:** rows in the analysis pass's shape, tagged by design. Rows on systems Phase 7 rebuilds fold into Phase 7; the rest scope Phase 8. Neither design covers navigation on platforms (jump links and ledges), so it joins 8.2 for 8.4's refresh of 01.
- **Genres:** the kit's descriptions also claim `grid` and `shmup`. Neither design tests grid placement or building, and Static Front covers what a shmup would, so 7.10 drops both tags and the kit claims §5.7's four genres as `platformer`, `top_down`, `rpg` and `shooter` (§5.3). `D-218` later added a fifth, `arpg`.
- **Ran 2026-10-23** ([paper designs](paper-designs.md), against the API snapshots at `3f82795`; two fresh-context verifier rounds). The transition session folded its registers in: the 20 `P7-` rows into 7.1, 7.8, 7.9, 7.10, 7.12 and 7.15, the 17 `P8-` rows into 8.1–8.3, each by ID. At `bb1e4c0` none is fixed; P7-2, P7-4, P7-8, P7-9, P7-15 and P7-19 grew in 01 since. What the designs changed here:
  - **Two new 7.x items:** gamepads (P7-12), into 7.1, since no window reads a pad and a twin-stick shooter cannot ship without one; the light cull by importance (P7-11), into 7.15.
  - **Saves of many areas** (P7-8, G4): §5.5's save holds a level reference per area.
  - **Genre tags** `rpg` and `shooter` beside `platformer` and `top_down`, and one-genre items exempt from §5.3's other-genre recipe (G1, G3).
  - **Phase 8 additions** no sketch listed: the clock and schedules, the cone light, waves, a cover query, dialogue checks and a `say` cue action.
  - **Confirmed:** joints are 1.x (Q2), the two-thread rule stands for loading between areas (P8-7), rumble stays out (G5), aim assist stays the game's (P8-16).

### 7.3 ARPG paper design (7.19)

Added 2026-10-28; action RPGs became a 1.0 genre the same day (`D-218`). This is the brief; the design itself is 7.19's session.

- **Goal:** a self-contained design for a gameplay framework inspired by Path of Exile's systems. It covers:
  - skills with modifiable properties and tag-scoped modifiers;
  - equipment from procedural item generation, on the same modifiers;
  - one rule set for players and enemies.

  It finds what the engine and kit lack and proposes a minimal implementation scope, which 7.10, 8.1, 8.2 and 8.7 build. It implements nothing.
- **Why on paper, and why before 7.7:** 7.10 builds the statuses, stats and ability fixes an ARPG would stand on, 8.1 the items and equipment, and 8.2 the projectile payloads. A register that 7.7 reads can steer those shapes cheaply. The same finding after 7.10 lands is a rework.
  - The kit's survey of 2026-10-28 found:
    - the `Modifier` formula already matches flat, increased and more: `(base + Σflat) × (1 + Σincreased) × Πmore`, removed by source (`foundation/stats.rs:96-123`);
    - modifiers attach to a stat name, never to a tag or a skill;
    - a spawned bolt and a damage-over-time payload take none of the caster's stats;
    - abilities and hits carry no tags beyond damage types;
    - crit is a flag, with no chance or multiplier;
    - there is no cast time, attack or cast speed, repeat, projectile count, chain or fork;
    - the declared `AREA` and `PROJECTILE_SPEED` stats are read by nothing;
    - loot tables hold no item level, affix pool, tier or rarity.
- **Begins on:** nothing in code. These provisional assumptions are stated in the document, and 7.7 rechecks them:
  - §5.2's statuses, and Q17's merge;
  - P8-3's equipment as statuses;
  - the `Modifier` formula, which no step changes;
  - P8-11's and P8-13's payloads;
  - §5.5's saves and P7-16's seeds;
  - Q11's names.

  Q18 is answered (`D-218`), and so is Q19: the kit, as opt-in plugins in its domains.
- **Implementation needs:** 7.10; 8.1's items, equipment, condition vocabulary and inventory on 7.17's widgets; 8.2's payloads; 7.9's saves; 7.12's seeds. The framework itself is 8.7. 7.7 waits for 7.19, and nothing else does (Q20).
- **Coverage:**
  - **Skills:**
    - The modifiable properties and behaviours: area; projectile speed, count, chaining, piercing and forking; resistance penetration; crit chance and multiplier; damage conversion and extra damage; attack and cast speed; repeated casts; damage over time; buffs and debuffs.
    - Tags or applicability rules that choose which modifiers reach a skill.
    - Supports, equipment, passive trees and other sources share one modifier definition and one resolution.
  - **Items:**
    - bases; affixes in pools by tag and item level; tiers; rarity; uniques;
    - rolls seeded and saved;
    - new items as data and composed effects, with named extension points for genuinely new mechanics.
  - **Shared rules:** attributes, skills, damage and modifiers alike for players and enemies, each exception deliberate and justified. 01's player-only crit (`D-200`), its halved blasts on the player and its enemy-only difficulty modifiers (`D-212`) are the cases to test the rule against.
- **Research inside the phase**, kept targeted:
  - the public documentation of Path of Exile's modifier, damage and item rules;
  - one other ARPG's affix and stacking rules, for contrast;
  - the API snapshots (`api/*.txt`) for the engine's side.

  The games are studied for mechanics only: their names, items, content and tree layout stay out, and the worked examples are original. Unlike §7.2's games, this designs systems, not a game.
- **Output:** `docs/plans/arpg-design.md` (deleted when 8.7 closed; `git show f1861364:docs/plans/arpg-design.md`).
  - Its sections: architecture; data models; modifier applicability and stacking; order of operations; item generation; worked examples (a skill with three supports, a rolled rare item and a unique, a monster on the same rules); trade-offs; a minimal implementation scope.
  - As §7.2's designs had:
    - a page with numbers: skills, supports and affixes; modifiers per entity; monsters awake; items on the ground;
    - five weekly agent tasks, which become 8.6's evaluation tasks;
    - stress numbers, which become 9.1's rows.
  - Build sheets and a register as in §7.2, with rows tagged `PA-`. Each verdict cites `api/*.txt` or a search that finds nothing.
  - The agent surface: `explain` of a resolved stat or hit, as §8 gives chemistry.
- **Checks and stop:**
  - a fresh-context verifier on every citation;
  - one `/critique` round at xhigh, on the resolution and the order of operations;
  - the owner's triage;
  - one design, with no second rounds.
- **Triage:** the owner's triage sends each row to the step that builds the system it changes, so each system is built once: 7.10 for stats, statuses, abilities and hits; 8.1 for items and equipment; 8.2 for payloads. The ARPG's own layers (supports, passives, affix generation) go to 8.7.

### 7.4 Simulation paper design (8.8)

Added 2026-11-27; simulation games became a 1.0 genre the same day (`D-316`). This is the brief; the design itself is 8.8's session.

- **Goal:** a self-contained design for a simulation framework, survival and colony, studied against Project Zomboid's and RimWorld's mechanics. It covers:
  - characters, players and NPCs alike, whose needs, mood, health on a body plan, exposure, traits and skills are data on one rule set;
  - a world simulation those rules read: calendar, seasons, weather, wind, light and spaces;
  - NPCs that choose from the same state by utility over smart objects and schedules;
  - time that skips, and areas that keep living while unloaded, at large scale.

  It finds what the engine and kit lack and proposes a minimal implementation scope, which 8.1's second and third plans, 8.2 and 8.9's two parts build. It implements nothing.
- **Why on paper, and why now:** 8.1's second plan builds the items food and medicine would be, its third the clock, schedules and loading between areas, and 8.2 the navigation and AI structure the NPCs choose through. A register those plans read steers their shapes cheaply; the same finding after they land is a rework.
  - The kit's survey of 2026-11-27 found:
    - a status only wears: `decay` is at least 0 and 0 ends it (`damage/effects.rs`); `fuel` drains a stat's base at the status's own rate; `suppressed_by` holds a whole instance, its time, payload and end;
    - bands exist on a status's intensity only; nothing thresholds a stat; conditions read stats only where story items ask (`story/condition.rs`);
    - `Stats::STATUS_EFFECT` is the source's stat, so nothing scales a status on the holder's side (Later's EV-21, beside EV-20, EV-23 and EV-24);
    - world sources re-apply at their revision or an entity's first apply, not at a tag change (`foundation/world_sources.rs`, `stats_apply`), and their `while` lines reach only context reads; effect modifiers take scoped lines in data;
    - chemistry's queue caps 256 entries a run (`D-241`); `build`'s `per` divides by a receiver's stat; the most specific `on` filter wins, so a trait-tagged receiver can take its own rule;
    - the kit's `Zone` sends entries only (`overlap/zone.rs`); core's `SensorExited` exists;
    - the interactor reads `Intent`'s `interact` slot, so an AI can press it; it refocuses on the nearest interactable in reach each fixed step (`overlap/interact.rs`);
    - `Stats` holds a `Vec` sorted by name, searched per read;
    - `workers::map` (`D-311`) moves an owned input in and back; a borrowing fork over World columns is open (`ROADMAP.md`'s Later);
    - time runs at most `max_steps_per_frame` fixed steps a frame (default 2) and drops the rest, so at 60 Hz a speed past 2× loses game time; nothing skips (`crates/tungsten-core/src/time.rs`); core has `light_at` and `light_level`.
- **Hypotheses to test, not settled:**
  - stat rates: a base moved by a rate, or toward a target at an approach rate, each rate a stat; the same rates, signed, on a status's intensity;
  - spans: closed-form steps with inputs held constant, split at the earliest band crossing, for skips, speeds and catch-up; the world's timeline replayed from its seed;
  - stat bands with hysteresis and enter and exit outputs; derived stats (a line's amount from another stat through a curve; capacities from sites);
  - sites: instances keyed by status and site, a body plan kind, the site in a hit's context; holder-side factors on build, decay and duration;
  - spaces: entities with tags, stats and statuses; `space_at`; area statuses on enter and exit;
  - three tiers: near entities with the full kit; far entities without bodies or presentation, moved by flow fields, AI below 1 Hz; unloaded rows in a population table, promoted and demoted at area load;
  - interned stat IDs and dense columns; the sim tick and scoring on `workers::map`, bit-identical.
- **Begins on:** nothing in code. These provisional assumptions are stated in the document, and the step that builds on each rechecks it:
  - 8.1's items and inventory (P8-3, PA-12), in its second plan;
  - 8.1's world clock, schedules and loading between areas (P8-6, P8-7), in its third;
  - 8.2's navigation and perception (P8-8, P8-9);
  - 7.9's saves of many areas and 7.12's level format;
  - `D-311`'s map, bit-identical at every count.
- **Implementation needs:** 8.1's three plans; 8.2's navigation, perception and AI structure; 7.9's saves; 7.12's format. The framework itself is 8.9.
- **Coverage:**
  - **Characters:** needs, mood, health on a body plan (wounds by site, treatment, infection), exposure (temperature, wetness, wind), traits and skills, on one rule set for players and NPCs.
  - **World:** a calendar and seasons, weather, wind and light; spaces authored now as shapes and places in the level format, behind a provider interface that rooms computed from runtime terrain can fill later, with nothing reading a provider directly.
  - **AI:** utility scoring over smart objects (interactables with offers, uses, capacity and reservations) and schedules picks a behaviour; a kit sequence or a game's `StateMachine` runs it; priorities are lines on weight stats; `explain` prints a choice's scores.
  - **Time:** sleep, speeds and skips, and upkeep while an area is unloaded.
  - **Scale:** 3,000–5,000 simulated characters in loaded areas, more if possible; unloaded populations of 100,000 rows or more.
  - **Colony layer:** priorities as weights and one job type, hauling; construction and a storyteller researched, admitted only by the triage.
- **Research inside the phase,** kept targeted:
  - the public documentation of Project Zomboid's and RimWorld's character, health, exposure, world, AI and time rules;
  - utility AI and smart-object practice, for the choice;
  - the API snapshots (`api/*.txt`) for the engine's side.

  The games are studied for mechanics only: their names, items, content and art stay out, and every example is original. As in §7.3, this designs systems, not a game.
- **Output:** `docs/plans/sim-design.md` (deleted when 8.9 closed; `git show 4578c1a5:docs/plans/sim-design.md`), in the ARPG design's shape: header fields, context digest, assumptions, research, architecture, data models, the time model, the scale model, AI, spaces, order of operations, worked examples (a foot laceration bandaged and infected; a cold, wet night; a claustrophobic NPC choosing a fire over a tavern; eight hours asleep in the cold; an area loaded after three days away), a page with numbers, five weekly agent tasks (8.6's), stress numbers at the owner's scale (9.1's rows: the live frame at 5,000, an 8-hour skip, an area's catch-up, a save), build sheets against `api/*.txt` and a register of `PS-` rows, each verdict citing a snapshot item or a search that finds nothing, the scope by step (8.1's second and third plans, 8.2, 8.9's two parts), trade-offs, and questions each with a default.
- **Checks and stop:**
  - a fresh-context verifier on every citation;
  - one `/critique` round at xhigh, on the time and scale models, applying what holds;
  - the owner's triage;
  - one design, with no second rounds.
- **Triage:** the owner's triage sends each row to the step that builds the system it changes, so each system is built once: 8.1's second plan for items, its third for the clock, schedules and areas, 8.2 for navigation and the AI structure; 8.9's first part takes the foundations those build on, and its second the simulation's own layers.

## 8. Agent surface and evaluations

Tools before docs: a command cannot drift. 7.2 builds the foundations every later surface stands on; each system then ships its own surface in the step that builds it.

| System | Surface |
| --- | --- |
| Foundations (7.2) | `run --script` with a JSON report; `render` to PNG with overlays; `describe` |
| Levels | §5.1's CLI and journal |
| Assets | `asset add` per family (8.3); family files, per-family generation, placeholders, one review command with its checks (8.16, `D-334`); contact-sheet renders, generated IDs |
| Prefabs | Variants by `extends`; `describe` with resolved fields; a preview render; `check` with suggestions |
| Game code | Scaffolds (`new feature`, `new enemy`, `new status`), plugin defaults, a resolved-schedule dump |
| Chemistry | `explain <stimulus> on <entity>`: the matched rule and why, on the kit trace |
| Saves | `save dump`, `save diff`, a round trip per registered component, and a restore into a world with different entity allocations (§5.5) |
| AI and story | `explain` for a decision; dialogue and quest checks |
| Schemas | `describe` and a JSON Schema export |
| UI (7.17, 7.20) | A tree dump with keys, names and text; a named screen rendered to PNG; `new screen`; `assert_fits`; screen files checked by `tungsten check`, with a JSON Schema |
| Camera (7.18) | `describe` of the live rigs and the winner; a debug overlay of dead zones, bounds, zones and leads |
| ARPG (8.7) | `explain` of a resolved stat or hit: each modifier, its source and why it applied, designed in 7.19 |
| Simulation (8.9) | `explain` of a choice (each candidate's scores and the winner) and of what moves a need, designed in 8.8 |
| Isometric view and floors (8.12, 8.13) | `render` and `run --script` through the view; `describe` of the view and a body's floor; a debug overlay of feet, sort order and floors |
| NPC behaviour (8.14) | `explain` of a steer (each direction's interest and danger and what put them there); `describe` of an agent's stance, opinions, tokens and slot; a debug overlay of context maps, the neighbour index, surround slots and influence |

**Evaluations** extend the release checklist's RC-A9 (a fresh session in a template copy adds a scripted feature). §8's five tasks are: add an enemy, a room, a sound, a status with an interaction; fix a broken prefab. Each run is a fresh agent, and counts turns, errors, files touched and wrong turns; each friction point is a seam, and the run is repeated after the fixes. Every run, at every checkpoint, is on Opus 5.5 at xhigh, the sound task included, so the counts compare and show what an ordinary session meets (`D-237`).

| Checkpoint | Workspace | Tasks | Passes when |
| --- | --- | --- | --- |
| 7.13 | 01, and a `tungsten new` copy | §8's five in each; the paper designs' weekly tasks (`paper-designs.md` §2 and §3) whose systems Phase 7 built, in the copy | Every friction point is recorded as a seam, and the rerun after the fixes completes them |
| 8.5 | A fresh `tungsten new` copy on Phase 8's systems | §8's five | All five complete with no engine patches |
| 8.6 | The refreshed 01, and a `tungsten new` copy | Tasks on 8.4's additions in 01; the paper designs' ten weekly tasks, 7.19's five, 8.8's five and a task on each of 8.12's, 8.13's and 8.14's sketches in the copy | All complete with no engine patches, and the owner accepts each genre's recipes and sketches |
| Sexton's proof (`D-352`) | `examples/04_sexton` in a whole-repository export, a third workspace kind | §8's five on the game and five of its own (a graft base, an edict, a storylet, a machine, a blessing) | Each `complete` or its seam named and fixed or parked, as its roadmap's Step 28 records |

## 9. Adoption: what it supersedes

One decision entry at the transition session, with its index row in the same change:

- `D-102`'s definition and `D-132`'s feature map as the tier source: 01 is the acceptance game, and 1.0 is §5.7.
- `D-194`'s clause keeping 01 distinct from the acceptance game ("no objective, no win and no boss, so it stays distinct").
- `D-103`'s stability policy, with `D-153`'s amendment of its clause 2, moved to 9.3 (Q8). `D-104`'s API snapshot stays, as a diff.
- `D-105`'s uncommitted tree and its squash clause (release pull requests stay squash-merged), and `D-079`'s commit clauses (`git add -A`, the pre-squash milestone commit) (H1); `D-079`'s merge-publishes clause (H2, R-Q15).
- `D-109`, `D-118` and `D-152` (H1's status row).
- `D-140`'s third route, the 1.0 milestone route (H1's plans row), with `D-150`'s and `D-151`'s level C clauses; `D-150`'s default rule and `D-151`'s tiers otherwise stand.
- `D-195`'s per-stop `tier` field, replaced by H1's tiers rule (`@bb1e4c0`: 14 stops carry it, 19 in the working tree; the draft left it out).
- `D-172`'s admission rule (§5.3, with G1's exemption and G3's tags). w13 §14's field rule (`w13-kit.md:412`, "Prefab and scene files keep their fields", citing `D-153` and `D-157`), as a clause only: `D-153`'s registry and `D-157`'s prefabs stand.
- The owner's answers of 2026-10-16 in the Phase 7 rewrite: the cutover at the freeze, the bench suite written only after the kit and every core system are finished, and the roadmap site kept until Phase 7 proper. Also the review's R-Q5 and R-Q7: no reset work in Phase 6. All are superseded by the answers of 2026-10-23.
- Records: the implementation plan's feature, freeze, RC and 1.0 gate rows (§2) and its §5, §6 and §10 (the register); `roadmap.json`'s gate `gfeat` and Phase 7 stops (`c1`, `w4b`, `gfreeze`, `c2`, `w79`, `grc`, `c3`, `g10`); `w04-api-freeze.md`'s break ledger; workflow §4's level C; the release checklist's RC-A1, RC-B2 and RC-B4, with RC-B1 revised to step 9.3's policy; `acceptance-game.md`, retired or rewritten as 01's acceptance; the Phase 7 rewrite, superseded and archived.

## 10. Open questions, each with a default

The transition session takes the default unless the owner answers first (`D-150`).

- **Q1. Rolling.** Bodies have no angle today, so a ball slides like a puck. Options: none; circles roll (angular velocity on circles only, friction torque at contacts, boxes stay upright); full rotation (oriented boxes and polygons, tumbling crates). *Default: circles roll in 7.8 once friction lands; full rotation 1.x.*
- **Q2. Joints.** *Default: 1.x unless a paper design's register needs them.* Neither register does, so joints are 1.x.
- **Q3. Freeform terrain art (strip styles).** *Default: 1.x; fixed-angle slopes in 1.0.*
- **Q4. Asset review medium.** *Default: image sheets the session writes and shows in the conversation; a review page with comments per asset later, if reviews grow.* Reviews grew into a page a folder, rebuilt by hand each time; 8.16 makes it one command's, with a notes table a round (`D-334`).
- **Q5. Sounds and music.** *Default: the same loop, with a playlist of files and notes for a sheet.*
- **Q6. The template as the second genre.** Its budget (`D-181`) caps the sample. *Default: recipes carry the top-down genre's breadth; the sample grows only within its budget.*
- **Q7. Where sketches live.** *Default: `examples/03_fixtures`, out of the release archives (`D-193`).*
- **Q8. The stability policy after 1.0.** Semver itself is settled by the owner's answer of 2026-10-16 (1.0.0, 1.0.1, 1.1.0, 2.0.0; the rewrite's R2). Open: how much of the surface it binds, now that 1.0 promises capability rather than a frozen API. *Default: a break makes a major, saves are always migrated, and items with one consumer sit behind an experimental feature outside the promise.*
- **Q9. Where story systems live.** *Default: the kit, unless 7.6's register argues for a crate of their own.*
- **Q10. The Phase 6 QA pass.** *Default: its correctness list only (W8b: the shader ID allocator, queued transitions, the remaining P3s), run as small tasks under H1, since a broad audit of kit code Phase 7 rewrites would be paid twice.*
- **Q11. The chemistry rules' name.** The kit's `react` domain already means cues (§5.2). *Default: the data kind is `interactions` and the domain `chemistry`; cues keep `react` for presentation and sound responses.*
- **Q12. 7.3's row set.** *Default: the old suite's core rows that still measure something (ECS, physics, render, UI), 01's full pit and the template frame; everything else waits for its system step or 9.1.*
- **Q13. H1's release path.** *Default: today's `release-cut` and preflight with the register, catalog and roadmap steps removed, and the release pull request merged without squashing, until H2's script and tag-push trigger replace them.*
- **Q14. When the paper designs run.** **Settled: they ran on 2026-10-23** ([paper designs](paper-designs.md)), and the transition session folded their registers into §3. Their own questions G1–G5 take their defaults (`D-150`): one-genre items exempt from §5.3's other-genre recipe, `stay_in_view` and `wrap` kept until 7.10 decides, `rpg` and `shooter` tags, saves across areas in 7.9, and no rumble in 1.0.
- **Q15. H1 before or after the next example stop.** **Answered 2026-10-25: H1 before `e01tomes`**, so it and every later example stop run under H1. `@bb1e4c0`: `e01quick2` now precedes `e01tomes`, so H1 comes before `e01quick2`. (The draft asked about `e01h`, which landed as M82 under the old flow.)
- **Q16. Tiled after our own format.** `D-157`'s Tiled object classes and the `.tmj` loader exist, and 01 leaves them at 7.12. *Default: the loader stays as an import path for games that author in Tiled, gaining no new features; 8.3 decides whether it needs more.* **Kept at 8.3 (2026-12-07, `D-337`): the default.** The loader gains nothing and isometric maps are rooms'; Tiled's isometric import waits in Later.
- **Q17. Effects and statuses.** Today's effects (casting, regeneration, an orb's heal) are timed buffs with periods, damage, granted tags and stat modifiers. A status with intensity is a superset: an effect is a status at a fixed intensity on a timer. *Default: effects merge into statuses in 7.10, so one model serves buffs, ailments and chemistry, and agents have one thing to reach for.*
- **Q18. The ARPG and 1.0.** **Answered 2026-10-28: action RPGs are a fifth 1.0 genre** (`D-218`). 7.19 designs them on paper, and 7.7 waits for it. Its rows go to 7.10, 8.1 and 8.2 where they change a system those steps build, and the rest to 8.7. The default had been a step after 1.0.
- **Q19. Where an ARPG framework lives.** **Answered 2026-10-28: the kit**, as opt-in plugins in its domains, with a domain of its own only for the ARPG's own layers (supports, passives, affix generation). The owner was unsure at first, and these three homes were weighed:
  - **Kit domains.** Each piece joins the domain that holds its kind:
    - scoped modifiers in `foundation`, beside `Stats`;
    - skill properties and supports in `intent`, with abilities;
    - crit, extra damage and source-scaled damage over time in `damage`;
    - count, chain and fork in `overlap`, with the projectiles and 8.2's payloads;
    - bases, affixes and rarity with 8.1's items.

    One stat and damage pipeline serves every genre, and players and enemies already share the kit's components. The kit's descriptions, inspector rows, recipes and admission rule apply as they stand, and opt-in plugins keep a platformer from running any of it.
  - **A crate of its own** (on core and the kit). A clear boundary and compile unit. But its hooks into the kit's stat resolution and damage order are the shared parts, so the boundary would cut through the pipeline. It needs an entry amending `D-006`'s crate split, plus its own API snapshot and docs.
  - **Game code.** Ruled out by `D-218`, since 1.0 promises the kit's support.
- **Q20. What waits for 7.19.** *Default, revised 2026-10-28 for Q18's answer: 7.7 waits for 7.19, since 7.10 builds the stats, statuses and hits an action RPG stands on. 7.19 runs beside `qa6` and 7.1–7.5, so the wait costs nothing unless it slips. No UI or camera step reads it.*
- **Q21. UI keys and named styles.** Both add to `D-125`'s tree. **Answered 2026-10-28: the recommendation.** One entry at 7.17 amends `D-125`; inheritance stays text-only, and named styles are applied, not cascaded.
- **Q22. Data-declared screens.** **Answered 2026-10-28: out of the 1.x backlog and into 1.0**, as 7.20 (§5.11), after 7.17 and before 7.11 and 8.1. The default had kept them in the backlog.
- **Q23. How camera rigs are authored.** **Answered 2026-10-28: the recommendation.** A `camera_rig` component in prefabs and scenes, and a `camera_zone` on the kit's `zone`; a data kind only once two prefabs share a rig.

## 11. Review and critique

**Review pass, 2026-10-23.** A full review against this session's research, with a fresh-context fact-check of every repository claim at `6773e75`.

- **Changes from the review:**
  - H1 retargets the checks and scripts that read the records it freezes, because CI runs the repository check.
  - Agents stage only their own paths, and a parallel session works in its own worktree.
  - The release pull request stays the publish step until H2, merged without squashing.
  - Maintained docs are kept apart from history.
  - The read path moves to `ROADMAP.md`, and `D-195`'s tier becomes a rule.
  - Phase 9 regains W7b, W9b, W9c and C3.
  - 8.3 adds tooling for hand-made content (Aseprite, `asset add`, Tiled's place: Q16).
  - Sprite sheets join 7.9.
  - Room files hot reload into the live room.
  - The analysis pass has about eight readers, and the paper designs may start now (Q14).
  - The critique policy follows the value audit: one round at xhigh by default.
- **Corrections from the fact-check:**
  - §1's figures moved to HEAD, and they grew in a day.
  - `D-158` has six amendments.
  - `Frozen` is a timed component.
  - The backlog's "second game" rows and `D-172`'s recipe rule are told apart.
  - `D-104` is the snapshot, which stays.
  - K14 is the index rebuild.
  - The two meanings of "R4" are disambiguated.
  - R10's sitting is per minor or major release.
  - `LightUbo::byte_size` joins the deprecated list.
  - A fourth superseded 2026-10-16 answer (the roadmap site's timing) is listed in §2 and §9.

**Critique round 1, 2026-10-23.** `--repo` at xhigh, gpt-6-astra: 935,043 tokens in (844,416 cached), 39 commands, 360 s, 5h 50% → 72%. Five medium findings, each checked against its cited lines and accepted:

1. The chemistry cap bounds processing, not queue growth (`elements/cascade.rs:207`, `:213`). **Accepted:** bounded pending work with deduplication, a counted drop and a chain-depth limit, with tests (§5.2).
2. A per-component round trip doesn't prove a restore: 01 re-links hit targets, contact history and effect sources after every entity exists (`save.rs`'s `name_targets` and `name_sources`; `tests/game/saves.rs:1144`). **Accepted:** stable-ID references remapped in a second pass; the acceptance test is a restore into a world with different entity allocations (§5.5, §8).
3. Physics (7.9) and chemistry (7.10) needed terrain work scheduled at 7.12. **Accepted:** runtime terrain (tile properties, layers, one-way edges, outline collision, the auto-tiler, runtime tile changes) moves to the head of 7.9; 7.12 keeps the authoring format, CLI and editor (§3, §5.1). The later physics-first swap put terrain and physics together at 7.8.
4. H2 imported R3's release kinds, which refuse breaks, while Phases 7 and 8 keep breaking (`phase7-rewrite.md:204-205`). **Accepted:** H2's first kind is a breaking 0.x release; R3's kinds switch on and are rehearsed at 9.8 (§4).
5. Draw-call and upload counters can't run in CPU-only CI: the harness has no renderer (`crates/tungsten/src/testing.rs:2`, `:325`). **Accepted:** CPU counters in CI, GPU counters local beside `just smoke` and `just visual` (§5.8, 7.3).

No second round. The value audit found round 2s mostly repair round-1 fixes, and these five fixes are scoped to their sections.

**Transition recheck, 2026-10-25, at `bb1e4c0`.** Three fresh-context read-only checkers covered §1's figures, the records, decisions and readers behind §2, §4 and §9, and the seams M81–0.107 touched; each reproduced the draft's figure before quoting a new one. What moved is marked `@bb1e4c0`.

- **Order overtaken:** M81–M85 and 0.107 landed under the old flow, and `e01quick2` now precedes `e01tomes` (§3's Phase 6, Q15).
- **Fixed since:** M84's opt-in controller shove and step climb (`D-213`) close half of K7 and all of K18; §5.6 narrows to the controller pushed and riding, with the shove and the climb rebuilt on impulses and slopes. M83 fixed K24. Nothing in core, render or the umbrella changed.
- **Not fixed, and working against 7.1:** `D-214`'s floating check is 01's own. It derives prop positions from terrain art and regenerates everything (4,815 files), so 7.1's measure narrows to sprites outside the terrain, and 7.12's `check` generalizes it.
- **Grown:** every 7.10 item in 01 (M81's detonations, `Fuel` and impact damage; M84's sector push; M82's gesture clips; M81's hand-built swing boxes), and five of the paper designs' rows.
- **Corrected:** `missing_docs` is 1,165 distinct items, not 3,213, which counted dependencies again (§2); `LightUbo::byte_size` and `display.scale_mode` are unused rather than `#[deprecated]`; `D-158` has seven amendments; the ten body-centre helpers were already one by `6773e75`; the draft's seven predicates, five radial copies and 13.5k lines were not reproduced, and §1 gives the method used for each new figure; the K-rows live in the feedback plan's §6, not a register.
- **§9 and §4 widened:** `D-195`'s tier field and `D-150`'s and `D-151`'s level C clauses join §9; the field rule is scoped to `w13-kit.md:412`, since superseding `D-153` and `D-157` whole would remove the registry and prefabs; the squash clause is `D-105`'s. H1's checks row gains `prompts.md`, `skeleton.md`, the `main()` test, the `just checks` mapping, the docs naming the owned fields and `check_plans`' status rule.

**Critique round 2, 2026-10-25.** Artifact-only at xhigh with `--force` (72.7k characters, the owner confirming the size) and a focus note naming the never-critiqued edits of 2026-10-23 and 2026-10-25: gpt-6-astra, 31,690 tokens in, 535 s, 5h 36% → 42%. Five medium findings, each checked against the text and accepted:

1. Seed-plus-changes saves had no generator compatibility contract. **Accepted:** such a save names its generator's and room templates' versions; a generator change keeps the old version reproducible or migrates, with a test (§5.1).
2. Saves of many areas had no rule for references into unloaded areas. **Accepted:** such a reference stays a stable ID until its area loads; 7.9 designs it and 8.1 tests a restore followed by a move into that area (§5.5).
3. The evaluations disagreed on workspace and checkpoint (§7.2 still said 8.5; §8 said a template copy where 8.6 said 01). **Accepted:** one table in §8 gives each checkpoint its workspace, tasks and pass condition; §7.2 and 8.6 follow it.
4. §5.3's Phase 8 rule excluded navigation on platforms, which no design covers. **Accepted:** a Phase 8 item enters on a paper design's need or 01's refresh (8.4).
5. The capped performance passes had no stopping rule. **Accepted:** 7.7 names each pass's finite list with a target per item, and the rest waits for 9.2 (§5.8, 7.7).

No further round: these fixes are local to their sections, and none changes a mechanism another section relies on.

## 12. Risks

- 1.0 moves later: Phases 7 and 8 are larger than Phase 6.
- The redo becomes its own waterfall. Health first, plan sizes, stop conditions and the games' metrics answer it.
- H1 before `e01quick2` delays the remaining example stops. H1 is limited to what stops the overhead; the rest waits for H2.
- 7.1's interim tileset work is partly replaced by 7.12's format. It is kept small, and the authored IDs carry over unchanged.
- Chemistry grows into a scripting language. §5.2's guardrails answer it.
- Genre systems have no game behind them. Recipes, sketches, the owner's acceptance and the experimental feature (Q8) answer it.
- Churn breaks 01 or regresses performance repeatedly. 01's tests and 7.3's counter guards are the net, and each step updates 01 in the same change.
- Old and new records overlap until 9.7; the old ones stop growing at H1.
- Parallel sessions in one tree once agents commit: one session's commit could take another's files. H1's rule is that agents stage only their own paths, and a parallel session works in its own worktree.
- `@be16369` facts drift as M81 and M82 land; ordered step 3 rechecks them. Rechecked at `bb1e4c0`: the seams grew by about 5.6k lines of 01's Rust in five stops, all in 01, so each stop before Phase 7 enlarges 7.10 and 7.13.
- Example stops planned ahead of H1 keep the old shape: `e01quick2`–`e01flask` were written to the register and catalog on 2026-10-25. H1 carries them into `ROADMAP.md` as items, re-cut after play, rather than re-planning them.
- 1.0 moves later again: `D-218` adds 7.19 and 8.7 and widens 7.10, 8.1 and 8.2. 7.19's minimal implementation scope and the owner's triage bound it, and §7.3's triage builds each shared system once.
- And again: `D-316` adds 8.8 and 8.9 and widens 8.1 and 8.2. 8.8's minimal implementation scope and the owner's triage bound it, and §7.4's triage builds each shared system once.
- And again: `D-318` adds 8.10 and 8.11. Each plan's share of the weekly meter and stop line bound them, and 8.11's cap leaves the rest to 9.2.
- And again: `D-321` adds 8.12 and 8.13, and 8.12 changes the render seam. Each plan's critique round at xhigh and the pixel tests under the default view bound the seam, and 8.13 goes to Later whole if Phase 8 runs long.
- And again: `D-323` adds 8.14 between 8.2 and 8.9's second part, and its neighbour index and level of detail sit under perception, navigation and the sim's tiers. Each plan's critique round at xhigh, its benchmark rows, 8.2's pins and a run on the workers equal to the serial one bound it; ORCA, a planner and news carried further wait in Later.
- And again: `D-334` adds 8.16 between 8.3 and 8.10. Each plan's share of the weekly meter bounds it, its tools are lifted from the generators and review folders that exist rather than designed fresh, and the retake on 8.4's first asset session shows whether they paid.
- And again: `D-352` puts a game before Phase 9. Its grey box and go/no-go come before any content, its cut list is settled in tiers, the owner re-cuts Should after playing Must, and every kit or engine change it forces is logged with its cause.
- Screen files grow into a scripting language. §5.11's guardrails answer it: fixed bindings and actions, no expressions, and named Rust handlers beyond them.
- The UI pass changes every shell screen at once, so 01's byte copy, the fit tests and the title's goldens break together. The step keeps the shell's tests green, copies the shell into 01 in the same change, and retakes the goldens locally only for intended changes.

## Session log

- **2026-10-22 and 2026-10-23:** the owner's review session: the roadmap, the Phase 7 rewrite, example 01's design and feedback and the backlog read; four code sweeps (levels, physics, kit and tagging, assets) and a web survey; the owner's answers (§2). Drafted on 2026-10-23 at `6773e75`, with M81 in progress in the same tree.
- **2026-10-23, earlier work:** at the owner's prompt, checked whether Phase 7 had already started. No Phase 7 stop had: `roadmap.json`'s stops from `c1` on are untouched, and the first open stop is `e01g`. Folded in: the 0.66 project-health pass (`D-150`–`D-152`), `D-140`'s routes, the Phase 7 rewrite's answers and defaults, W4b's cleanup rows, the AI-workflow proposals in known issues, and C1's recorded game row. The owner's prompts of 2026-10-16 in the Phase 7 rewrite's and the kit catalogue's sessions were read back from the transcripts. They added the catalogue's genericity goal (§2) and semver as already settled (Q8).
- **2026-10-23, reorder:** at the owner's request, workflow and high-value work moved sooner and the benchmark rework split in two. H1 runs before `e01h` and H2 after the quick wins. Phase 7 opens with 7.1 quick wins, 7.2 agent tooling and 7.3 the benchmark runner, ahead of the analysis pass, and the paper designs may start after H1. The benchmark expansion and C1 sit at 9.1 (§5.8).
- **2026-10-23, review and critique:** a full review pass, a fresh-context fact-check and one `--repo` critique round. Every finding was accepted and is recorded in §11.
- **2026-10-23, after the critique** (these changes were not critiqued):
  - Terrain and physics moved before saves (7.8, 7.9), so saves are built against settled physics state and the kit pass follows physics directly.
  - 01's refresh on Phase 8's systems added as 8.4, with proof moved to 8.5.
  - Q17 added: effects merge into statuses.
  - §7.2 gained its method (scope, coverage first, production lists, agent tasks, stress numbers) and the default pitches, Lantern Ward and Static Front.
  - `grid` and `shmup` leave the kit's genre claims.
  - CPU and GPU passes added at 7.14 and 7.15, with guidance moving to 7.16.
- **2026-10-25, the transition session** (Part A, planning edits), at `bb1e4c0` with the owner's uncommitted intake of that day (`e01quick2`, `e01foes`–`e01flask`):
  - Every `@be16369` and `@6773e75` fact, §1's figures and §9's list rechecked by three fresh-context checkers (§11); what moved is marked `@bb1e4c0`.
  - Phase 6's closing replaced with the remaining stops; Q15 answered as H1 before `e01tomes`, and adapted to `e01quick2`, which the intake put first.
  - The paper designs' registers folded into §3 by ID, 7.6 marked done, and G1–G5's defaults taken (§7.2, Q14).
  - 8.5, the template final pass, added; proof moved to 8.6; `tungsten new --genre` noted for the 1.x backlog.
  - The owner's agile gradient of 2026-10-23 added to §2 and as H1's habits.
  - One artifact-only critique round at xhigh on the updated draft; five findings, all accepted (§11).
- **2026-10-28, three additions reviewed** at `46fd24f` (0.111), at the owner's prompt: a UI framework refinement, a small camera step and an ARPG paper-design phase.
  - Evidence:
    - two fresh-context read-only surveys: the UI framework against the template, 01 and the fixtures; the kit against an ARPG checklist;
    - a read of the camera code;
    - targeted research: Cinemachine, Godot's Camera2D and Phantom Camera, HaxeFlixel, and Keren's "Scroll Back".
  - Added:
    - 7.17 (the UI pass), 7.18 (camera rigs) and 7.19 (the ARPG paper design);
    - §5.9, §5.10 and §7.3;
    - Q18–Q23, two risks, and three rows in §8;
    - in 8.1's row, the steps it builds on.

  Not critiqued.
- **2026-10-28, the owner's answers** to Q18–Q23 (§2):
  - Action RPGs became a fifth 1.0 genre (`D-218`, amending `D-215` and `D-172`). Added 8.7; 7.7 waits for 7.19 (Q20 revised); 7.10, 8.6, §5.3, §5.7, §5.8 and §8's tables updated.
  - Data-declared screens moved out of the 1.x backlog into 7.20, with §5.11.
  - Q21 and Q23 took the recommendations.
  - Q19 was expanded, then answered: the kit.
  - Two risks replaced the first ARPG risk.

  Not critiqued.
- **2026-10-31, one track,** at the owner's choice: 7.17 and 7.20 run after 7.9 in the one tree, no longer beside 7.8–7.10 in a worktree (§3's 7.17 row and fixed orders; the Phase 7 plan's §2.8, at `baaecc20`). A session beside the track would share the CPU with each close's timed rows and leave the owner a merge across version branches, and 7.9 changes the template's saves, the one file set they share. One artifact-only critique round on the diff at xhigh: no concerns.
- **2026-11-02, tiers,** at the owner's prompt: a transcript audit of session tiers found 22 code sessions at max since 2026-10-29 against hand-offs that said xhigh, with max plans at 1.9× the output and as many critique findings. Max now marks the remaining art and sound (7.11's logo, 7.13's asset session, 8.1, 8.4, 8.5), 9.1's budgets and 9.3's policy; asset briefs and §8's evaluations run at xhigh (`D-237`; §3, §6, §8). Not critiqued.
- **2026-11-26, Phase 7's close** (the Phase 7 plan's Step 17): §3's Phase 8 rows took the plan's 37 open rows by ID, 21 of them new there (PA-12, PA-13 and S-162 in 8.1; PA-14, PA-15, PA-16 and S-6 in 8.2; S-8, S-11, S-22, S-61 and S-69 in 8.3; PA-3, PA-4, PA-9 and PA-17 to PA-22 in 8.7), and P8-6's wait for 8.2's navigation. The plan was deleted the same day, its last content at `baaecc20`.
- **2026-11-27, a sixth genre,** at the owner's answers of that day (§2, `D-316`): simulation games, survival and colony, join 1.0 as `sim`. Added 8.8 and 8.9 to §3 with the new order, §7.4's brief, the genre lists in §5.3 and §5.7, 8.2's AI structure as `D-316` settles it (P8-10), 8.8's tasks in 8.6 and §8, its stress numbers in §5.8, a §8 surface row and a risk. Not critiqued: 8.8's own round reviews the design.
- **2026-11-28, 8.8's triage:** the simulation design's 27 `PS-` rows into §3's rows by ID: PS-13 to 8.1's second plan, PS-19 and PS-20 to its third, PS-14 to PS-18 to 8.2, PS-1 to PS-12 to 8.9's first part and PS-21 to PS-27 to its second, construction (PS-26) and a storyteller (PS-27) admitted there.

  Not critiqued.
- **2026-11-28, two kit passes,** at the owner's request (`D-318`): 8.10, a targeted debug pass, and 8.11, a capped perf pass, on the kit's Phase 8 systems, after 8.3 and before 8.4. Added to §3 with the new order and 8.7's row, the goal, §5.8 and a risk. Not critiqued: each pass's plan takes its own round.
- **2026-11-30, an isometric view and floors,** at the owner's answers of that day (§2, `D-321`), after a survey of the tile, sprite and light extracts, the `.tmj` loader, the kit's depth sort, facing, grids and spaces, and targeted research (Diablo II's tiles, Project Zomboid's Build 42 floors and cutaways, Unity's and Godot's isometric tilemaps, isometric depth sorting). Added 8.12 and 8.13 to §3 with the new order, §5.12, the goal, §5.3, §5.7, 8.3's, 8.6's, 8.7's and 8.10's rows, §8's surface and 8.6 rows and a risk. Not critiqued: each step's plan takes its own round.
- **2026-11-30, NPC behaviour,** at the owner's request that day (§2, `D-323`), after a survey of 8.2's landed navigation and perception, its later plans' rows, the simulation and ARPG designs' AI and scale numbers and the kit's steering, and targeted research (context steering, ORCA, attack tokens, AI level of detail). Added 8.14 to §3 with the new order, §5.13, the goal, §5.3, 8.6's, 8.9's and 8.10's rows, §8's surface and 8.6 rows and a risk. Not critiqued: each plan takes its own round.
- **2026-12-05, tooling for generated content,** at the owner's request that day (§2, `D-334`), after a survey of 01's, the fixtures' and the template's generators, the 17 review folders and their scripts and the owner's recorded art verdicts, and a transcript measure of the one asset session on today's tools still kept (§5.14). Added 8.16 to §3 with the new order, §5.14, the goal, §5.7, 8.3's and 8.10's rows, §6, §8's surface row, Q4 and a risk. Not critiqued: each plan takes its own round.
- **2026-12-17, a game before Phase 9,** at the owner's answers of that day (§2, `D-352`), after six rounds of design dialogue and five read-only audits of the concept's systems against `api/`, the kit's recipes and the fixtures' sketches. Added Sexton's section to §3 ahead of Phase 9 with no number, the goal, ordered step 5, §2's answers and the reversed row, §5.3, §8's evaluation row and a risk. Its roadmap takes its own critique round.
