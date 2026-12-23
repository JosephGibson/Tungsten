# The dark (`sexton` step 8a) — in progress

- **status:** in progress
- **goal:** Make the dark a rule and not a filter (the roadmap's §2.1 and Step 8a). A Brightness setting for every game on the shell, a gamma drawn only off its default, so a night can be near black and still be read on a dim screen. The night near black and the day gloomy but readable, with the six lamps, the engine's fire and the Sexton's lenses as the only lights. One `dark` rule on every sight in the game: the Sexton's, the people's, the Warden's and the foes'. Foes that fight what they sense, search where they last sensed him and forget. A notebook that holds what he saw, felt or was told, and names nobody he could not see. The light's numbers accepted by the owner in rounds on the running game.
- **non-goals:**
  - Light stopped by walls and roofs, and a room darker than the street by day (SX57, Step 14b); the Warden choosing whom to confront by sight and not by distance (Step 12); a foe's warning before it strikes out of the dark (Step 10); a light of his own stronger than his lenses (Step 9's graft).
  - Any art redrawn, a flicker, smoke or a painted glow. No file under `tools/families/` moves, nor a picture, a manifest entry or a lock.
  - An engine change past the gamma, or a kit change past one field of `Witnessed` (§2.4). The other kit gap met here is worked around and logged (§2.3).
  - Any noise but that of the two skills which reach past the dark's range: no footstep, saw or engine is heard.
  - A fog drawn over what he cannot see, and a calibration picture on the settings screen (Q8).
  - A new save schema: it stays 9 (§2.6).
- **files to touch:**
  - Step 1: `crates/tungsten-core/src/post.rs`, `crates/tungsten-core/src/tests/post.rs`, `crates/tungsten-render/src/post/mod.rs`, `crates/tungsten-render/src/tests/post.rs`, `crates/tungsten-render/src/shaders/stock/color_adjust.wgsl`, `assets/shaders/stock/color_adjust.wgsl`, `examples/02_bench/src/gpu/scene.rs`, `examples/03_fixtures/src/post.rs`, `examples/03_fixtures/tests/integration/post_regression.rs`, `api/*.txt`, `docs/plans/sexton/roadmap.md` (row 44), this plan.
  - Step 2: `templates/basic/src/shell/{mod,options,settings,game_over}.rs`, `templates/basic/assets/ui/screens/settings.json`, `templates/basic/tests/game/{settings,shell}.rs`, `templates/basic/README.md`, `examples/01_platformer/src/shell/{mod,options,settings,game_over}.rs`, `examples/01_platformer/assets/ui/screens/settings.json`, `examples/04_sexton/src/shell/{mod,options,settings,game_over}.rs`, `examples/04_sexton/assets/ui/screens/settings.json`, `examples/04_sexton/README.md`, `docs/getting-started.md`, `DESIGN.md` (the shell's paragraph), `docs/plans/sexton/roadmap.md` (row 45), this plan.
  - Step 3: `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/prefabs/engine.json`, `examples/04_sexton/src/features/parish/{components,light}.rs`, `examples/04_sexton/tests/game/engine.rs`, this plan.
  - Step 4: `examples/04_sexton/assets/prefabs/{sexton,person,warden,gaunt,raider}.json`, `examples/04_sexton/assets/data/{minds/gaunt,minds/raider,patterns/stalk,patterns/skirmish,patterns/search,behaviours/hunt,cue_rules/skills,tags}.json`, `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/src/features/{foes/mod,mod}.rs`, `examples/04_sexton/src/game.rs`, `examples/04_sexton/tests/game/{dark,main,skeleton}.rs`, `examples/04_sexton/scripts/sortie.json`, `docs/plans/sexton/roadmap.md` (row 46), this plan.
  - Step 5: `crates/tungsten-kit/src/ai/acts.rs`, `crates/tungsten-kit/src/tests/acts.rs`, `crates/tungsten/src/tests/kit_recipes/{rpg,top_down}.rs`, `docs/getting-started.md` (the `Witnessed` sentence), `api/*.txt`, `docs/plans/sexton/roadmap.md` (row 47), this plan.
  - Step 6: `examples/04_sexton/src/features/notebook/mod.rs`, `examples/04_sexton/src/features/parish/{mod,light}.rs`, `examples/04_sexton/src/features/harm/systems.rs`, `examples/04_sexton/assets/data/parish/parish.json` (one word), `examples/04_sexton/tests/game/dark.rs`, this plan.
  - Step 7: `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/assets/prefabs/{engine,lamp,sexton,person,warden,gaunt,raider}.json`, `examples/04_sexton/tools/direction.md` (the Light paragraph), this plan.
  - Step 8: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md` (the Now line), `docs/known-issues.md` (follow-ups only).
- **ordered steps:** (1) a gamma on the colour-adjust pass; (2) the Brightness row; (3) the day and the engine's fire; (4) sight by light, and foes that look; (5) a witnessing says whether it was seen; (6) what he can still learn; (7) the owner's rounds; (8) close.
- **done-when:** every step's done-when passes, quoted in the evidence log. `cargo test --locked -p example-04-sexton` exits 0 with the roadmap's tests: a raider and a gaunt come for him under a lamp and not in the dark from the same distance; he sees a raider by the same rule; what he could not see makes no entry; what is done to him in the dark is felt and names nobody he could not see; a lamp failing in his sight makes an entry; ten idle days still bring him at least five events. A template test shows Brightness saved, applied and adding no pass at its default; the shell holds at most 2,900 code lines; `bash scripts/template-check.sh`, `cargo test --locked -p example-01-platformer`, `just visual` with no golden retaken and `CLI run --script scripts/ten-days.json` exit 0. The stills of noon, dusk and midnight, in the town and at the site, are linked and the owner's acceptance quoted. The roadmap's evidence row and forced-change rows are written, this plan is deleted with its citations, and `ROADMAP.md`'s Now line is on Step 8b.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 8a of [its roadmap](roadmap.md) (rows SX37, SX49, SX56), from [the concept](README.md) and `D-352`. Written 2026-12-22 at `e1b613af`. The night, the lamps and his lenses landed ahead of it the same day (`b0589ef2`), on the owner's words (the evidence log); §2.2, §2.3, §2.5 and Step 3 follow them. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- Steps 1–8 landed: the town's day and night, the four fuels, a site with two kinds of foe, corruption, one edict and its Warden, the annals and the notebook, the look, and the kit's items for a body. On 2026-12-22 the owner asked for a dark game in which sight follows the light. This step is the first of that; the screens' look (8b), the graft that lights (9), a foe's warning (10), the Warden's sight (12) and walls that stop light (14b) stand on it.
- Today the night is near black and his lenses light the ground at his feet (`b0589ef2`), but the day is full white, no sight in the game reads the light, and a foe comes by distance alone, whatever it could see.
- The kit already has the rule (`perception`'s `dark`), a goal that walks to a memory (`remembered`) and an input that ages with the last sighting (`threat`). Three things are missing: a setting for a screen too dim for a near-black night, a mind that walks to what it remembers, and an event that tells an act's victim from its eyewitness.
- The setting comes first, so the night can be judged on any screen. The owner's rounds come last, on the whole dark in play: nothing stops for approval (`D-150`), and the light can only be judged with the rule under it.
- **Machine-local start.** The whole of Steps 1–6 was built and tested at plan time in a scratch copy, since deleted, and each mechanism broken in turn to see a test fail. The states after Step 3, after Step 4 and with Step 6 but not Step 5 were run on their own too, at the numbers of a brighter night. Its patch against `b0589ef2` is `target/sexton/dark-trial/candidate.patch` (59 files, `patch --dry-run -p1` clean), built and run whole once more at §2.2's numbers, with stills and their scripts beside it; the folder is git-ignored. It is a start, not a source: a step takes its own hunks, reads each against §2, and reviews them. Without it, §2 is enough.

## 1. Audit

Read at `e1b613af`. `04/` is `examples/04_sexton/`, `kit/` is `crates/tungsten-kit/src/`. "Probe" is a run of the scratch copy on 2026-12-22.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | The colour-adjust pass holds hue, saturation and contrast. Its block's fourth float is free, both WGSL mirrors clamp after the contrast, and its section's class is `pixel` | `crates/tungsten-core/src/post.rs:83-97`; `crates/tungsten-render/src/post/mod.rs:1046-1050`; `assets/shaders/stock/color_adjust.wgsl:1-2`, `:43-44`; `crates/tungsten-render/src/tests/compose.rs:391` |
| A2 | One literal names all three fields: 02's `post` workload. 03 builds the pass from its default. The only pixel test of a post pass is 03's `post_regression`, which `just visual` runs; its `codes` quads draw every 8-bit value | `examples/02_bench/src/gpu/scene.rs:408-412`; `examples/03_fixtures/src/post.rs:293-335`; `justfile:59-65` |
| A3 | `PostTail` is drawn after the game's stack and before a fade or a transition: core calls it "a screen's own look over the game's". The shell writes it only while game over shows, clearing whatever is there, and clears it as game over leaves. Screens change in `PreUpdate`; `shell_frame` runs in `Update` of the same frame | `crates/tungsten-core/src/post.rs:524-529`; `templates/basic/src/shell/mod.rs:731-735`; `templates/basic/src/shell/game_over.rs:112-120`; `crates/tungsten/src/plugins.rs:115-122` |
| A4 | The HUD and the screens draw after the post stack, so no pass of it touches them | `crates/tungsten-render/src/graph/frame.rs:1` |
| A5 | The shell's own options are `GameOptions`, private fields behind clamping setters, re-checked at load. Gameplay's Reset replaces the whole struct | `templates/basic/src/shell/options.rs:20-60`, `:115-125`; `templates/basic/src/shell/settings.rs:436-470` |
| A6 | At 1280 × 720, scale 1.75, UI 2 and text 2 the Display column is 388 wide. A slider row captioned "Brightness" at the theme's control width of 170 takes 410, and fails `every_screen_fits_at_the_scale_extremes`; a control 148 wide is the widest that fits | Probe; `templates/basic/tests/game/fit.rs:166`; `templates/basic/assets/ui/themes/shell.json:56` |
| A7 | Budgets: the shell is 2,427 code lines of 2,900 and the template's `src/` 2,791 of 3,400 (`D-199`); with this plan's change 2,465 and 2,829. The template's `AGENTS.md` has 4 bytes left of 13,312 | `tokei`; `scripts/check-agent-context.py:31` |
| A8 | The hour's light: the parish's `light` holds day (1, 1, 1), night (0.02, 0.024, 0.042), eased over 5–7 and 18–20, and a lamp's 0.7. `parish_light` writes the World's one ambient and every lamp each frame, the lamps 0 while the engine is silent. It runs in `Update`, after the frame's fixed steps, so every sight in them is by the light of the frame before. The block refuses unknown fields | `04/assets/data/parish/parish.json:3-9`; `04/src/features/parish/light.rs:31-59`; `04/src/features/parish/mod.rs:62`; `crates/tungsten/src/app.rs:2457-2458`; `04/src/features/parish/components.rs:335-381` |
| A9 | Six lamps, each a point light of radius 160; the Sexton's lenses are one of radius 60, and the engine holds none. The frame packs 16 lights. The blight keeps off the cells within the same 160 px of a lamp, a number of its own | `04/assets/rooms/town.json:70-75`; `04/assets/prefabs/lamp.json:7`, `sexton.json:34`; `crates/tungsten-core/src/config.rs:484-493`; `04/src/features/blight/mod.rs:126-139` |
| A10 | The kit's rule: a target is hidden when the ambient's luma plus the lights' at the target is under `below` and it stands farther than `range`. It reads the target's light alone. `Perception::sees(entity)` is the last look, at most 0.2 s old, and a skip leaves it standing | `kit/ai/perception.rs:145-150`, `:1148-1155`, `:1211-1219`, `:498`, `:1485-1488` |
| A11 | Five prefabs could look: the Sexton, a person and the Warden at 240 px, a raider at 320, none with `dark`. His `see` leaves `team.foe` out. The gaunt has no `perception`, nor has the turned, which has no mind either | `04/assets/prefabs/sexton.json:69-74`, `person.json:27-28`, `warden.json:9`, `raider.json:17`, `gaunt.json`, `turned.json` |
| A12 | Both foes' minds weigh `distance` to the Sexton's fight advert, and both patterns steer at the nearest `team.player` by tag, so a foe comes at 256 or 320 px whatever it could see | `04/assets/data/minds/{gaunt,raider}.json`; `04/assets/data/patterns/{stalk,skirmish}.json` |
| A13 | A mind's `threat` input is the age of its freshest record of a hostile. A `remembered` goal walks to where that record was. A record lasts 6 s by default. A choice is made at each recheck, 0.1 added to the one that runs | `kit/ai/cover.rs:37-40`; `kit/nav/navigator.rs:122-131`; `kit/ai/perception.rs:180`; `kit/ai/mind.rs:348-350`, `:1949-1970`, `:2078-2091` |
| A14 | Gap: a mind whose choice finds nothing turns its holder's navigator off, and only a `go` step or a hold's end turns it on; one behaviour's end and another's start leave it as it is. No step goes to a memory, so a foe set to search stands still, and one that breaks a search off to fight paths through the fight | `kit/ai/mind.rs:2316-2324`, `:2343-2380`; `kit/ai/behaviour.rs:304-347`, `:431-439`, `:613`, `:821`; probe |
| A15 | A holder with a `pattern` steers itself: a navigator beside it writes only the heading that a `path` contributor reads | `kit/ai/pattern.rs:1473-1478`, `:1754`; `kit/nav/navigator.rs:1833-1842` |
| A16 | Nothing in the kit senses being hit. A `noise` cue is made by the rule's subject at its centre, is heard through walls, and only by a perceiver with `hearing` | `api/tungsten-kit-components.txt:989`, `:1488`, `:1556-1558` |
| A17 | Gap: an act's victim is sent its `Witnessed` with no test of sight, anyone else only where their sight's own test passes there and then, whatever their last look held. The event does not say which its witness was, and that test is `pub(crate)`, so no game can tell. The law finds a confrontation's victim by the place the Warden holds at them; the notebook writes every witnessing not told as `seen` | `kit/ai/acts.rs:354-381`, `:173-189`; `kit/ai/perception.rs:1228`; `04/src/features/law/mod.rs:199-206`; `04/src/features/notebook/mod.rs:216-226` |
| A18 | The notebook looks at what still stands (the engine silent, the lamps dark by night, marks, a turned body, a death's body) twice a second through his `Perception`, so the rule reaches those by itself. A lamp's failure is entered only if a lamp is still in his sight once it is dark | `04/src/features/notebook/mod.rs:227-254` |
| A19 | The HUD's last harm names the kind that struck him whether he saw it or not | `04/src/features/harm/systems.rs:105-130` |
| A20 | A restore lays a prefab and then takes off every saved component its record lacks. `Navigator` is saved; `Perception`, `Mind`, `Pattern` and `Light` are not | `crates/tungsten-core/src/save/world.rs:2316-2326`; `kit/nav/navigator.rs:987` |
| A21 | Four families' `lit` checks hold an ambient and a lamp. It is a light of the checks' own: the night and the lamp from before `b0589ef2`. At the night in play every one of them misses: the ground stays under 0.02 luminance over 1.00 of its pixels and the wall over 0.99 (0.75 allowed), the Sexton's clips over up to 0.91 (0.75), the engine over 0.90 (0.65), the lamp over 0.86 (0.6). A share set to pass there would pass anything | Probe, `asset review … --no-scenes`; `04/tools/families/terrain.json:20`, `sexton.json:85`, `engine.json:25`, `lamp.json:18` |
| A22 | A family's rebuild needs numpy, which the system Python lacks. This machine's is `target/py` | `D-354`; probe (`ModuleNotFoundError`) |
| A23 | `sortie.json` fires one shot at frame 642 at a raider that walked straight at him. With this plan's minds the raider stands elsewhere and five asserts fail; moving two cursor points mends it. `day.json`, `walk.json` and `ten-days.json` pass unchanged | Probe; `04/scripts/sortie.json:31-41` |
| A24 | Each step adds the clock's `step_ms` to world time, at any speed, since a speed only runs more steps a frame. A skip adds its own span between two steps, and any span is a skip's | `kit/sim/clock.rs:773-784`, `:822-826`, `:919-942`; `kit/sim/skip.rs:107-116` |
| A25 | Ten idle days with the rule on: 15 events, 11 reached him, the district's discord 0.100 to 0.441, HEAD's own numbers | Probe, `ten_days::ten_idle_days_turn_the_spiral` |

## 2. Design

### 2.1 The Brightness setting (SX56)

- **The pass.** `ColorAdjustParams` gains `pub gamma: f32`, 1 by default: each channel to the power 1/`gamma`, so above 1 lifts the dark and leaves black and white where they are; one not above 0 reads as 1. It packs into `f.w`. In both mirrors the contrast's result is clamped as today and then, only `if (p.f.w > 0.0 && p.f.w != 1.0)`, raised to the power. A pass at the default therefore draws the bytes it draws now, and the section stays `pixel`.
- **The option.** `GameOptions` gains a private `brightness`, 1 by default, with `brightness()`, a `set_brightness` that clamps to `BRIGHTNESS` = [0.5, 1.5] and ignores a value that is not finite, and `pass()`, which is `None` at 1 and else a `ColorAdjust` of that gamma alone. `load` puts it through its setter, as it does the shake.
- **The range.** On the midnight still, 125 % reads well on a dim screen and 150 % already turns the night to plain gloom. 200 % made it an overcast day and drew the first step above black (code 1 of 255) as 36, which bands.
- **Its place in the frame.** The shell keeps to its own share of `PostTail`. `Shell` gains `tail`, the passes it last wrote. Each frame `shell_frame` collects what it wants, game over's passes while that shows and then the brightness while it is off its default, takes each pass in `tail` out of `PostTail` once, from its end, and appends the new ones. A pass that a screen of the game's own keeps there stays, one equal to the shell's included, and the brightness is last. The docs say how a screen uses the tail: it pushes its own passes and takes them out again. `game_over`'s `on_exit` stops clearing the tail: `shell_frame` follows it in the same frame (A3).
- **The row.** A `slider_row`, "Brightness", after Bloom on the Display tab: key `brightness`, 50 to 150 in steps of 5, its readout `brightness_text`, `100%`. Both sliders of the tab take `"layout": { "width": 144 }` (A6). Display's Reset sets it to 1; Gameplay's Reset keeps it. It moves the world alone: the HUD and the screens keep their brightness (A4).

### 2.2 The light (SX49, Q14, Q15)

The night, the lamps and the lenses are in play since `b0589ef2`; Step 3 adds the day and the fire. The parish's `light` gains `fire`, the engine's intensity at any hour while it runs. `parish_light` writes it as it writes the lamps, both 0 while the engine is silent. Step 7 replaces these first numbers with the owner's:

| Light | Today | First numbers |
| --- | --- | --- |
| Day | (1, 1, 1) | (0.62, 0.64, 0.70), luma 0.640 |
| Night | (0.02, 0.024, 0.042), luma 0.024 | the same |
| A lamp | 0.7 within 160 px, blue-white: 0.588 at its foot | the same |
| The engine's fire | none | point, amber (1.0, 0.6, 0.25), `fire` 0.5 within 120 px: 0.330 at its foot |
| His lenses | point, cyan (0.35, 0.9, 1.0), 0.12 within 60 px: 0.095 at his feet | the same |

- **No pool outshines the day.** Until `b0589ef2` a lamp was 1.6 and the night (0.14, 0.16, 0.28): the ground under a lamp was lighter at midnight than at noon, and the owner found the night too bright. In the square the pools of six lamps overlap, so a darker night needs dimmer lamps with it.
- With §2.3's `below` of 0.16 the rule holds from about 19:23 to 05:36. By day everyone sees as they do now.
- His lenses keep under it: 0.024 + 0.095 = 0.119, so he sees the ground at his feet and nobody sees him by it. A lamp 100 px off gives him away (0.171); one at 120 px does not (0.140).
- A lamp's radius stays 160 through the rounds: the blight's safe reach is the same number (A9), so the pool he sees is the ground that stays clean.
- Eight lights of the frame's 16. A room by day is as bright as the street until Step 14b.

### 2.3 Sight by light, and foes that look (SX56)

**One rule.** `"dark": { "below": 0.16, "range": 48 }` in the `sight` of all five prefabs that look. `below` goes with the lamps: at 0.25 a lamp of 0.7 would show him within 72 px alone, well inside the pool the player sees him standing in; at 0.16 it is 106. The Sexton's `see` gains `team.foe`.

**What each foe holds.** The gaunt gains a `perception`, sight 256 of `team.player`; the raider keeps its 320. Both gain `"hearing": { "hear": { "any": ["team.player"] } }`, a navigator `{ "goals": [{ "remembered": { "within": 6 } }] }`, and `search` as their resting pattern.

**What each foe chooses.** Both minds hold the same two considerations, by the age of the last sensing:

```json
{ "input": "threat", "curve": [[0.6, 1], [1.2, 0]], "with": { "all": ["advert.fight"] } },
{ "input": "threat", "curve": [[0.6, 0], [1.2, 0.5], [5.8, 0.5], [6, 0]], "with": { "all": ["advert.hunt"] } }
```

with `"recheck": { "near": 0.5 }`, `"search": 1600` and `"hostile": { "any": ["team.player"] }`. The Sexton offers a fifth advert:

```json
{ "id": "hunted", "tags": ["advert.hunt"], "behaviour": "hunt", "capacity": 16,
  "when": { "tags": { "all": ["team.foe"], "target": "other" } } }
```

- `behaviours/hunt.json` is `{ "steps": [{ "pattern": "search" }, { "wait": 1 }] }`; `patterns/search.json` is `path`, `separation` from `team.foe` at 8 and `walls`. The tag `advert.hunt` joins `tags.json`, the two files the manifest.
- `stalk` and `skirmish` steer at `{ "object": {} }`, the holder of the advert chosen, where they named the nearest player by tag.

| The foe | Does |
| --- | --- |
| never sensed him | stands, as today |
| senses him, or did within about a second and a half | fights: `maul` or `harry`, as today |
| sensed him longer ago, up to 6 s | walks to where it last sensed him, and stands there |
| forgets, after 6 s | stands where it is |

**The gap (A14).** A new feature, `foes`, adds one system, `foes_hunt`, to the intent phase, after the kit's `BEHAVE` and before `NAVIGATE`: a foe's navigator is on while its mind runs `hunt` and off while it runs anything else. Its plugin is registered in `src/game.rs` before `HarmPlugin`. Neither foe's behaviours hold a `go` step, which a navigator held off would stall; one that does needs a line there. Twenty code lines; row 46, `worked around`. Refused: a `path` of low weight beside `surround`, which bends the ring; `maul` ending in a search pattern, which stands at the next recheck; a kit step that goes to a memory, which is a kit change with recipes in two genres of its own.

**What reaches past the dark is heard.** Two cues in `cue_rules/skills.json`, on `ability_used`: `gun` makes a noise of 345 and `wrack`, beside the act it already makes, one of 150, each just past the farthest it strikes: a slug starts 12 px out, flies 320 and is 3 wide, the cone reaches 140, and a foe's body is 8 (Step 4's review; the plan's first 320 and 140 left one struck at that edge deaf). Without them a foe struck from the dark stands and dies, which it does not do today. The saw reaches 34, inside the 48 at which anyone is seen.

### 2.4 What he can still learn (SX37)

- **What stands** needs no rule of its own (A18): marks, a turned body, a dead one, a dark lamp or a silent engine are entered when his look finds them, so in the dark within 48 px or by a light. After a skip the notebook starts its half second again before it looks for them, so a fresh look of his, at most 0.2 s off, comes first: his last one outlives the skip (A10).
- **The light he sees by.** `parish_light` also runs at the start of each step, before the kit's neighbours' index, which every look and witness follows, and the sim's clock. A skip, or a frame of more than one step, is else looked at by the light of before (A8): marks borne 120 px off as he slept from day into night were entered as `seen`. It runs before the clock and not after it, so the step in which the lamps fail is still looked at by their light, which the next rule rests on.
- **A failure in his sight.** The notebook's `reach` keeps the world time of the step before. In a step where no more than the clock's `step_ms` passed (A24), each event of the engine's silence or the lamps' going out, not yet reached and no older than that time, is `seen` if his last look held the engine or a lamp the step before. That look is up to 0.2 s old, so it was taken while they burned; not this step's, since fuel lost outside the sim's pass puts them out ahead of it (Step 6's review). A skip passes this by, however short: what failed while he slept, he finds. For his first fifth of a second awake that look is one from before he slept, and it stands: he wakes where he lay, and a lamp lit until it fails shows by its own light.
- **An act on him.** A witnessing he was told of is `told`, as today. One he saw, by Step 5's `Witnessed::saw`, is `seen`. One neither told nor seen was done to him by someone he could not see: it is `felt`. A felt entry whose subject is not him, by save ID, reads "Someone" for the name and "he could not see" for the causes, the parish's new word `notebook.unseen`: `Someone bears the marks · felt / because: he could not see`. No act in today's game is done to him by someone he cannot see, so its test makes one.
- **The kit's part (A17).** `Witnessed` gains `pub saw: bool`: whether its witness saw the actor, by its sight's own test at the pass; never one told, and a victim only where that test passes. The struct is `#[non_exhaustive]`, so no reader breaks. It is a step of its own ahead of the game step that needs it (`04/AGENTS.md`), asserted in two genres' recipes; row 47, `landed`. Refused: guessing in the game from his last look, which is up to 0.2 s old and wrote a real eyewitness as felt, for good; and a mark on the game's own events, a saved field that no event of today's game would set.
- **The last harm** names the kind that struck him only if his last look held it: "a shot", and "a raider" with it only when he saw the raider. With no sight he names nobody.
- No saved shape changes.

### 2.5 The owner's rounds

A round is stills of the running game on one linked sheet, one row a variant and one column a view, the UI hidden: the engine and the lamps in the town at 12:00, 19:00 and 24:00, the site at the same three. The session ends its turn there.

- **Round 1** shows three directions, all of which keep the rule: A, §2.2's numbers; B, a darker day (0.45, 0.47, 0.54) and a blacker night (0.012, 0.015, 0.026), its lamps at 0.5 and its fire at 0.4; C, a colder day (0.52, 0.60, 0.74) with A's night. No variant's night is lighter than the one in play, since the owner asked for it darker. Their stills from plan time are `target/sexton/dark-trial/r1-*.png`. Beside the sheet it links the Display tab's Brightness row. A variant is a whole set of numbers, as uncommitted edits put back from HEAD after its stills: in round 1 the parish's `light`, in a later one also a prefab's light or the one `below`, where the notes ask for it. The set accepted is one that was shown. Each passes `cargo test --locked -p example-04-sexton --test game -- dark::the_hours_numbers_keep_the_rule` before a still of it is shown, so the owner is never asked to accept numbers the rule cannot hold on. The test reads the data, so a variant needs no rebuild; A, B and C pass.
- **What to judge**, in the reply, with where each is on the sheet: at noon, whether the day is gloomy and all of it still reads; at midnight, whether the night is as dark as the owner wants it and the lamps' pools are where a player would walk; whether the engine's fire and the lenses read as what they are. And in play: `cd examples/04_sexton && cargo run`, a New Game, which is at noon in about a minute and dark in three.
- **The town's stills:** `CLI render -o <png> --after start_run`, five times `--after 'sim_speed={"speed":1}'` (a render's first actions fire before the run is live), `--after 'sim_skip={"until":<ms>}'` with 43200000, 68400000 or 86400000, then `--at 416,360` (the engine) or `--at 528,420` (the lamps), `--zoom 3 --no-ui --frame 60`.
- **The site's stills:** a script that walks there as `scripts/sortie.json` does (`target/sexton/dark-trial/site-midnight.json` is one): `sim_skip` at frame 521, `ui` false and the `capture` at 560.
- **Notes** make the next round. Its prompt is `Use the tungsten-plan skill. Read docs/plans/sexton/dark.md and run its Step 7 from the owner's notes on round <n>: <notes>.`
- **Acceptance** is the owner's own words, quoted with the date and the round. The session that takes it writes the numbers down, runs Step 7's checks and goes on to Step 8.

### 2.6 What can go wrong

- **An older save's foes.** A save from before Step 4 brings them back with no navigator (A20): they fight what they sense and stand where they lose him, until that day's site is gone. The schema stays 9: raising it would refuse every save for one site's foes.
- **A second and a half of knowing too much.** The hunt outscores the fight, which has the 0.1 of the choice that runs, from 1.04 s after the last sensing, and a choice comes each half second. So a foe fights for up to about 1.55 s past its last sensing, and its pattern steers at him where he is.
- **A raider loses him.** It keeps 110 to 160 px off, outside the 48 at which it sees in the dark, so by night it comes in, shoots, backs off and feels its way back. Accepted; Step 10 retunes the raider.
- **The law sees less by night.** A person or the Warden witnesses an act by sight, so a rite in the dark has no witness past 48 px. That is the rule working: the dark hides him as it hides them.
- **A tail written anew.** A screen that replaces the whole tail with passes of its own, one of them equal in every value to the player's brightness, loses that one. No screen in the repository writes the tail, and telling the two apart needs an owner on it, an engine change.
- **The last harm is up to 0.2 s behind.** One who came into his sight less than a look before the blow is not named by it. The line is the HUD's alone; the notebook reads the act's own test.
- **Off the default** the brightness costs one full-screen pass, and a vignette that ends a stack after bloom no longer fuses with bloom's composite (`D-307`). At the default nothing is added and nothing is copied.
- **Test traps**, each met at plan time:
  - The engine burns out over a long skip and takes the lamps with it: set `tallow` to 10 at each skip.
  - He starves over a day's skip and feels events of his own: `keep` him midway.
  - A townsperson walks off unless `Mind`, `Navigator` and `TopDownMover` all come off.
  - `gun` and `wrack` aim at the cursor: set it on the screen, as `use_ability` alone gives no target.
  - An event made by `set_value` is dated at the last step's time, so the failure test is `>=`.
  - A mind runs nothing for one frame between two runs of a behaviour. A foe has forgotten him when its navigator is off as well.
  - A look of his from before a skip shows at 2 of the 30 steps of the notebook's half second, so the skip test starts from each of them.
- **Example 01's guards** count the log's allocations. `RUST_LOG=off` fails two of them; leave it unset.

### 2.7 Where this plan differs from the roadmap

- `src/game.rs` joins the game's files: a feature's plugin is registered there.
- 03's `post` fixture and its test join the setting's, since nothing else in the repository reads a post pass's pixels (A2); so does `DESIGN.md`, whose paragraph on the shell says game over's exit clears the tail.
- The gun and the rite are heard, which the roadmap does not name (Q2).
- The kit gains a field, `Witnessed::saw`, in a step of its own, which the roadmap does not name either: no rule in the game can tell an act's victim from its eyewitness (A17).
- `sortie.json` moves and `ten-days.json` does not: the roadmap expected the second.
- The four families' `lit` checks keep the light their art was judged in, and the direction says so: they show that the art takes light, not how dark the game is (A21).
- The rounds follow the rule instead of sitting beside the first numbers, so the owner judges both at once.
- The night, the lamps and the lenses landed ahead of the steps, as a fix the owner asked for in play.

## 3. Steps

Every code step's done-when also holds `cargo fmt --all -- --check`, `just check` and `just repo-check` → exit 0. `just check` runs alone, with `CARGO_BUILD_JOBS=2` when less than 10 GB is free; `just smoke` runs with no other cargo command going. `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`; `NP;` is `export PATH="$(git rev-parse --show-toplevel)/target/py/bin:$PATH";` at the head of a command (A22). `run --script`, `render`, `just smoke` and `just visual` need the GPU and the display. Before each step `just preflight docs/plans/sexton/dark.md --step N` lists candidate files, and a pin only the step forces joins it with its reason. Each code step runs `/code-review medium` before its long checks. Logs go under `target/sexton/dark/`. A forced-change row's commit column is filled at the close.

### Step 1: A gamma on the colour-adjust pass

- **Files:** as listed for Step 1.
- **Change:** this plan's `status: in progress`. §2.1's pass: the field, its packing and both mirrors, their header comments naming `f.w`; 02's literal takes `..ColorAdjustParams::default()`. Tests:
  - core, `a_colour_adjustment_with_no_gamma_loads_at_one`: JSON without the field loads at 1, and 1.5 makes the round trip.
  - render, `a_colour_adjustment_packs_its_gamma_beside_the_rest`: the four values in the block's first four floats.
  - 03, `a_gamma_lifts_the_dark_and_at_one_changes_nothing`: a stack `gamma` (2, nothing else) over the `codes` quads is within one 8-bit step of `codes_lifted`, the same quads drawn at the square root of their light, and `codes_lifted` is more than 60 steps from `codes`; `pair:color_adjust:color_adjust` draws the bytes of `empty`.
  - Row 44, `landed`: SX56, tungsten-core and tungsten-render.
- **Done-when:** `cargo test --locked -p tungsten-core -p tungsten-render` → exit 0, the two new tests `ok`; `cmp assets/shaders/stock/color_adjust.wgsl crates/tungsten-render/src/shaders/stock/color_adjust.wgsl` → exit 0; `cargo test --locked -p example-02-bench -p example-03-fixtures` → exit 0; `just visual` → exit 0, `a_gamma_lifts_the_dark_and_at_one_changes_nothing ... ok` in its output, and `git status --porcelain -- '*.png'` prints nothing; `just perf counters` → exit 0; `just smoke` → exit 0; `just api` then `just api-check` → exit 0; `rg -q 'ColorAdjustParams::gamma: f32' api/tungsten-core.txt` → exit 0; `rg -q '^\| 44 \| .landed' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(render): a gamma on the colour-adjust pass`
- **Moves:** one public field in `api/`; the stock shader's bytes, in both places; row 44.

### Step 2: The Brightness row

- **Files:** as listed for Step 2.
- **Change:** §2.1's option, place and row in the template, then the four shell files and the screen copied to both games. In `docs/getting-started.md`, the options' paragraph gains Brightness; its `PostStack` paragraph and `DESIGN.md`'s on the shell, which both say game over's exit clears `PostTail`, say what the shell now writes there, that it leaves any other pass alone, and that a screen pushes its own and takes them out again; the two READMEs' list of Display's options gains Brightness. The template's `AGENTS.md` is left alone (A7). Tests in `templates/basic/tests/game/`:
  - `settings.rs`, `brightness_adds_a_pass_only_off_its_default`: at the default the frame draws the game's stack; one step right draws it and one `ColorAdjust` of gamma 1.05 after it, the readout `105%`; Gameplay's Reset keeps it; a restart keeps it; Display's Reset takes it away. `Brightness` joins the file's `KEYS`, and `shell_values_clamp_and_ignore_non_finite_input` and `every_slider_shows_its_value_as_it_moves` take the new value.
  - `shell.rs`, `the_shell_keeps_to_its_share_of_the_tail`: two passes of the game's own in the tail, one of them equal to the brightness's, stay, first, at the default, three frames off it, under game over, after Retry and back at the default; the brightness is last over game over's two.
  - Row 45, `landed`: SX56, the template.
- **Done-when:** `cargo test --locked -p tungsten-template-basic` → exit 0, the two new tests `ok`; `cargo test --locked -p tungsten-cli` → exit 0; `cargo test --locked -p example-04-sexton` → exit 0; `cargo test --locked -p example-01-platformer` → exit 0 with `RUST_LOG` unset; `tokei templates/basic/src/shell -t Rust -o json | jq -e '.Rust.code <= 2900'` and `tokei templates/basic/src -t Rust -o json | jq -e '.Rust.code <= 3400'` → exit 0; `bash scripts/template-check.sh` → exit 0; `just visual` → exit 0 and `git status --porcelain -- '*.png'` prints nothing; `just smoke` and `just ctx` → exit 0; `for f in DESIGN.md docs/getting-started.md templates/basic/README.md examples/04_sexton/README.md; do rg -q Brightness $f || exit 1; done` → exit 0; `rg -q '^\| 45 \| .landed' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(template): a brightness setting after the game's own passes`
- **Moves:** the shell's bytes and the settings screen in three places; the Display tab's two slider widths; row 45.

### Step 3: The day and the engine's fire

- **Files:** as listed for Step 3.
- **Change:** §2.2: `HourLight::fire`, `parish_light` writing it, the parish's `day` and `fire`, the engine's light at intensity 0 in its prefab. The night, the lamps and the lenses stay as they are. `engine::the_engine_unfed_stops_and_the_chapels_lines_change` also reads the engine's fire: the parish's `fire` by day and by night while it runs, 0 once it is silent.
- **Done-when:** `cargo test --locked -p example-04-sexton` → exit 0; `CLI check` → exit 0; `CLI run --script scripts/<name>.json` → exit 0 for `day`, `walk`, `ten-days` and `sortie`, with `git diff --quiet HEAD -- examples/04_sexton/scripts` → exit 0; `CLI render` stills of the engine and the lamps at 12:00 and 24:00 by §2.5's commands, looked at and linked in the evidence row; `just smoke` → exit 0.
- **Commit:** `feat(sexton): a gloomy day and the engine's fire`
- **Moves:** the parish's `light`; one field of its form.

### Step 4: Sight by light, and foes that look

- **Files:** as listed for Step 4.
- **Change:** §2.3. `skeleton.rs`'s ID lists gain `search` and `hunt`. `sortie.json`: the shot's cursor at frame 641 to `[4653, 378]` and the walk's at frame 700 to `[4653, 394]`, no assert and no frame changed. Tests in the new `tests/game/dark.rs`:
  - `the_hours_numbers_keep_the_rule`: the five prefabs hold one `dark`, read from their files; the day's luma is over `below` and the night's, with his lenses, under it; a lamp 60 px off puts him over it. It reads every number from the data, so Step 7 may move them.
  - `a_foe_comes_for_him_under_a_lamp_and_not_in_the_dark`: from 200 px at 23:00, a gaunt and a raider each stay where they are for 300 steps; a lamp by him brings the gaunt within 40 px and the raider within 160 in as many.
  - `he_sees_a_raider_by_the_same_rule`: 200 px off, not in the dark, and by a lamp beside it, while it does not see him.
  - `a_foe_searches_where_it_last_sensed_him_and_forgets`: he is moved 250 px off as each kind comes, from three places in its half second between choices. It runs `hunt` within 105 frames and stands within 12 px of where it last saw him; 330 to 402 frames after losing him it runs nothing with its navigator off, and 120 frames on it has not moved.
  - `a_hunting_foe_that_sees_him_again_fights`: put back in its sight, each kind runs its fight within 60 frames, its navigator off.
  - `a_shot_or_the_rite_in_the_dark_gives_him_away`: the gun at 200 px and the rite at 100, each fired away from a gaunt that has not sensed him. It has heard him; he is moved 200 px to the side of its way, and it runs `hunt`, comes within 12 px of where he stood and stays there.
  - Row 46, `worked around`: A14, tungsten-kit, its line count.
- **Done-when:** `cargo test --locked -p example-04-sexton --test game -- dark::` → `6 passed`; `cargo test --locked -p example-04-sexton` → exit 0, no assert of `tests/game/{foes,law,trip}.rs` changed (`git diff --quiet HEAD -- examples/04_sexton/tests/game/{foes,law,trip}.rs` → exit 0); `CLI check` → exit 0; `CLI run --script scripts/<name>.json` → exit 0 for the four, with `git diff --quiet HEAD -- examples/04_sexton/scripts/{day,walk,ten-days}.json` → exit 0 and `git diff --numstat HEAD -- examples/04_sexton/scripts/sortie.json` → two lines added and two removed, and `cmp <(git show HEAD:examples/04_sexton/scripts/sortie.json | jq -S 'del(.. | objects | .cursor)') <(jq -S 'del(.. | objects | .cursor)' examples/04_sexton/scripts/sortie.json)` → exit 0, so only cursor points moved; `just smoke` → exit 0; `rg -q '^\| 46 \| .worked around' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(sexton): one rule of sight, and foes that look and search`
- **Moves:** `sortie.json`'s two points; two of `skeleton.rs`'s lists; row 46.

### Step 5: A witnessing says whether it was seen

- **Files:** as listed for Step 5.
- **Change:** §2.4's kit part. `keep` takes whether the actor was seen: a telling passes `false`; the pass, for a victim, its own `sees` at the act's point, and for anyone else `true`, since that test chose them. In `docs/getting-started.md`, the sentence on `Witnessed` gains "whether it saw the actor". Tests:
  - kit, `a_victim_saw_its_actor_only_where_its_sight_does`: a victim that looks one way, 150 px far and 40 in the dark, is sent each of five acts on it, `saw` false from behind, unlit at 100 px and at 200 px, true lit at 100 and unlit at 30. The three tests that build a whole `Witnessed` name the field, and the one that calls `keep` passes it.
  - rpg, in `a_seen_theft_sends_one_witnessed_each_seen_or_told`: the stallholder, who has no sight, neither told nor seen; the onlooker and the constable seen; the gossip told and not seen.
  - top-down, in `a_keepers_sight_of_a_poach_is_one_witnessed`: seen. Both are assertions in tests that stand, so no recipe's digest moves.
  - Row 47, `landed`: A17, SX37, tungsten-kit (`ai/acts.rs`).
- **Done-when:** `cargo test --locked -p tungsten-kit` → exit 0, the new test `ok`; `cargo test --locked -p tungsten --lib kit_recipes` → exit 0 and `git diff --quiet HEAD -- crates/tungsten/tests/fixtures/kit` → exit 0; `cargo test --locked -p example-02-bench` → exit 0 and `git diff --quiet HEAD -- examples/02_bench/src/tests/guards` → exit 0; `just api` then `just api-check` → exit 0; `rg -q 'Witnessed::saw: bool' api/tungsten-kit.txt` → exit 0; `just smoke` and `just ctx` → exit 0; `rg -q 'whether it saw the actor' docs/getting-started.md` → exit 0; `rg -q '^\| 47 \| .landed' docs/plans/sexton/roadmap.md` → exit 0.
- **Commit:** `feat(kit): a witnessing says whether its witness saw the actor`
- **Moves:** one public field in `api/`; row 47.

### Step 6: What he can still learn

- **Files:** as listed for Step 6.
- **Change:** the rest of §2.4, the notebook's module doc with it. Tests in `tests/game/dark.rs`, the town's people stilled:
  - `what_the_dark_hides_makes_no_entry_until_a_light_or_a_step_shows_it`: a person 120 px off bears the marks: no entry until a lamp stands beside them, then `seen`; another turns 140 px off: none until he is 40 px away.
  - `marks_borne_between_two_of_his_looks_are_seen_and_named`: a person comes into a lamp's light and bears the marks in the same step, at four places in his fifth of a second between looks: `seen`, with their name, though at one of them at least his last look had not held them.
  - `lamps_that_fail_in_his_sight_make_the_entry`: 100 px from a lit lamp as the engine's tallow ends, `seen` within six steps, from each of the 12 steps between two looks: at the clock's speed 1, at 10, and a step after he wakes.
  - `lamps_that_fail_as_he_sleeps_make_none_until_he_finds_one_dark`: 100 px from a lamp he saw lit, an hour's skip from each of the 30 steps between two looks for what stands, and one of five minutes: none a second later, and `seen` once he stands 36 px from it.
  - `what_is_done_to_him_in_the_dark_is_felt_and_names_nobody`: an act on him by a person 120 px off, unlit: `felt`, its row without their name or its causes; the same beside a lamp: `seen`, with both.
  - `marks_borne_as_he_slept_into_the_dark_make_none`: a person he sees by day 120 px off bears the marks as he sleeps to 23:00: no entry, at speed 1 and at 10.
  - `a_shot_out_of_the_dark_names_nobody`: a raider that sees him by a lamp and stands unlit hits him: the last harm is a shot, with no kind; with a lamp by the raider too, a raider's.
  - `a_death_he_did_not_see_is_told_at_a_meeting`: none until a meeting, then `told by` the teller's name.
- **Done-when:** `cargo test --locked -p example-04-sexton --test game -- dark::` → `14 passed`, or `13 passed` when Step 5 was skipped (§6); `cargo test --locked -p example-04-sexton` → exit 0; `cargo test --locked -p example-04-sexton --test game -- ten_days --nocapture` → exit 0, its printed counts quoted, five or more reached; `CLI run --script scripts/ten-days.json` → exit 0, the file unchanged; `just smoke` → exit 0.
- **Commit:** `feat(sexton): the notebook holds only what he could sense`
- **Moves:** one word of the parish's.

### Step 7: The owner's rounds

- **Files:** as listed for Step 7.
- **Change:** §2.5. Rounds until the owner accepts, each round's link, notes and answer a line of the evidence log, committed alone (`docs(sexton): the dark's round <n>`). On acceptance: the set that was shown, in the parish's `light`, the prefabs' lights and, if it moved, `below` in all five prefabs; the direction's Light paragraph with the accepted night, day, lamp, fire and lenses in place of the night and lamp it names, its sentence on the `lit` checks' own light kept.
- **Done-when:** the owner's acceptance quoted with its date and round; `cargo test --locked -p example-04-sexton` → exit 0; `CLI run --script scripts/<name>.json` → exit 0 for the four; `CLI check` → exit 0; `NP; just sexton-check` → exit 0; `git diff --quiet HEAD -- examples/04_sexton/tools/families examples/04_sexton/tools/locks.json` → exit 0 and `git status --porcelain -- '*.png'` prints nothing; `CLI render` and `run --script` stills of noon, dusk and midnight in the town and at the site at the accepted numbers, linked.
- **Commit:** `feat(sexton): the dark's numbers, accepted in round <n>`
- **Moves:** the parish's `light`, up to three prefabs' lights, `below` where a round moved it, the Light paragraph.

### Step 8: Close

- **Files:** this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `docs/known-issues.md` (follow-ups only)
- **Change:** the roadmap's evidence row for 8a, the commit column of rows 44–47, Step 8a's `Plan:` line as landed, and its follow-ups: the notebook's untested sight taken out, the ten days' script restated (it held), this plan's own moved in. `ROADMAP.md`'s Now line on Step 8b. This plan deleted with its citations.
- **Done-when:** `just check` → exit 0; `just repo-check` → exit 0; `just ctx` → exit 0; `rg -l 'sexton/dark\.md' docs ROADMAP.md; test $? -eq 1` → exit 0; `CLI run --script scripts/ten-days.json` → exit 0, the demo.
- **Commit:** `docs: close dark, sexton step 8a landed`
- **Ends with:** the commits, the evidence, what the owner should try (a night in the town with the lamps lit, then with the engine starved; the site by night, a shot from the dark; Brightness on the Display tab), and Step 8b's prompt, a step of rounds, from the roadmap's §2.7.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | How far Brightness goes | 50 to 150 %, in steps of 5; 100 draws what the game draws today |
| Q2 | Whether a skill is heard | The gun as far as it shoots and the rite as far as it reaches, by foes alone; nothing else makes a noise until Step 10 |
| Q3 | How long a foe remembers | 6 s, the kit's default, then it stands where it is |
| Q4 | The rule's two numbers | `below` 0.16 and `range` 48 px for everyone; the rounds may move `below` with the night and the lamps |
| Q5 | The engine's fire | Amber, at any hour while it runs, out with the lamps |
| Q6 | A save from before | Continues; that day's foes do not search (§2.6) |
| Q7 | What a felt act reads | "Someone", and "he could not see" for the cause; the truth log keeps both |
| Q8 | How a player judges Brightness | By the game: the settings card and its scrim leave little of the world in sight, so a player steps out to look. A swatch by the slider is Step 8b's or 8c's to add |

## 5. Invariants

- **May move:** what each step's **Moves** names; `api/*.txt` by two fields (Steps 1 and 5); the shell's bytes, in the template and both games at once (Step 2); the forced-change log's rows 44 to 47. Each new value goes in its step's evidence row.
- **Must not move:** any golden image; 02's workloads and guard pins, 01's pins; the kit, but for `Witnessed::saw`, and its recipes' digests; `Cargo.lock`; what a game at the default Brightness draws; the save's schema (9); `tools/locks.json`, the families' files and every picture of theirs; the asserts of 04's tests as they stand, but `skeleton.rs`'s two ID lists; the asserts of the four scripts; a lamp's radius; the game's two fixed content lines.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and continue with the steps that don't depend on it. 2 needs 1; 4 needs 3; 5 stands alone; 6 needs 4, and without 5 lands without the felt act: a witnessing not told stays `seen`, the word `notebook.unseen` and `what_is_done_to_him_in_the_dark_is_felt_and_names_nobody` are left out, the commit that marks 5 skipped writes row 47 as `open`, and the close says that part of the goal is not met; 7 needs 3, 4 and 6, and shows no Brightness row without 2; 8 closes what landed.
- `just visual` differs after Step 1 or 2, or a golden would have to be retaken: stop the step. The default draws what it drew.
- The shell passes 2,900 code lines, or the settings screen fails its fit at a scale extreme with both sliders at 144: stop Step 2 with the measured width.
- An assert of `foes.rs`, `law.rs` or `trip.rs` fails in Step 4: the step's data is wrong, not the test. Stop with the frame it failed at.
- A foe set to `hunt` still stands with `foes_hunt` in place: stop Step 4. The gap is then the kit's, and Step 10's plan takes it with the search; `dark` lands on the four other sights and the foes keep today's minds.
- A recipe's digest or a guard of 02's moves in Step 5: stop it. The field is one test a victim and nothing a recipe records.
- Fewer than five events reach him in ten idle days: stop Step 6 with the run's list. The roadmap's test stands on it.
- The owner rejects the direction of the light twice: stop Step 7 for a conversation. The first numbers stay in play.
- Numbers the owner asks for that fail `dark::the_hours_numbers_keep_the_rule` at any `below`: the day under it, the night with his lenses over it, or a lamp 60 px off that leaves him under it. Tell the owner before a round shows them. The rule cannot hold on them.

## 7. Critique

Round 1, 2026-12-22: gpt-6.3-astra through Codex at xhigh, `--repo`, read at `e1b613af` with the working tree, on a focus file of six risks and seven settled points; 10 commands, 221.9 s. Eight findings, all right, all applied. 1.1 to 1.3 were reproduced first, by a test that failed on the draft's candidate.

| # | Finding | Checked against | Verdict | Change |
| --- | --- | --- | --- | --- |
| 1.1 | High. A skip can record a lamp failure he slept through: the look for what stands reads his sight list from before it | `04/src/features/notebook/mod.rs:227-254`, `:306-312`; `kit/ai/perception.rs:498`, `:1485-1488`; reproduced from 2 of the 30 steps of the notebook's half second | Right | After a skip the half second starts again (§2.4); the test starts from each of the 30 |
| 1.2 | High. A real eyewitness can get an anonymous `felt` entry, for good | `kit/ai/acts.rs:354-381`; `kit/ai/perception.rs:1228-1238`; `04/src/features/stages/mod.rs:298-302`; reproduced | Right | `Witnessed::saw`, the kit's own test, in a step of its own (Step 5); `marks_borne_between_two_of_his_looks_are_seen_and_named` |
| 1.3 | Medium. Ten minutes cannot tell a skip from a step | `kit/sim/skip.rs:107-116`; reproduced with a skip of five | Right | The clock's own `step_ms` (A24); a five-minute skip and speed 10 in the tests |
| 1.4 | Medium. A foe tracks him past the 1.2 s §2.6 gave | `kit/ai/mind.rs:2078-2091`, `:2255-2285` | Right | About 1.55 s, with its reason (§2.3, §2.6); the hunt timed from three offsets |
| 1.5 | Medium. A game's pass equal to the shell's goes on the next frame, with nothing changed | the candidate's `shell_frame` | Right | Each of the shell's is taken out once, from the end (§2.1); two equal passes over three frames in the test |
| 1.6 | Medium. The owner could accept numbers that fail Step 4's lamp test | `crates/tungsten-core/src/lighting.rs:100-106`; `04/assets/prefabs/lamp.json:7` | Right | Every variant passes the test before it is shown (§2.5, §6) |
| 1.7 | Medium. The search test does not show that a foe which forgot him stays stopped | The test took the one frame between two runs of `hunt` for forgetting | Right | Rewritten, with a lower bound and 120 frames of standing still; `a_hunting_foe_that_sees_him_again_fights`. It showed A14 wrong: `foes_hunt` now turns the navigator off as well |
| 1.8 | Low. The noise test's foe could follow him and pass | The test moved him along the foe's own way | Right | He is moved to the side; the foe runs `hunt` and stays where he stood |

`critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2500), 221.9 s, tokens in 543238 (cached 501553), out 7686 (reasoning 3275), commands 10, output 55.9 KB (largest 7.2 KB), usage 5h 0% → 7%, week 13% → 14%`

Round 2, 2026-12-22: the same model and effort, `--repo`, on this plan without this section and the log, with a focus file naming round 1's changes and what it reached least; 14 commands, 227.0 s. Seven findings, all right: five applied, two kept as they were with their reasons. None is open, and there is no third round.

| # | Finding | Checked against | Verdict | Change |
| --- | --- | --- | --- | --- |
| 2.1 | High. A witness sees by a lamp already gone out: `parish_light` runs in `Update`, after the frame's steps | `04/src/features/parish/mod.rs:62`; `crates/tungsten/src/app.rs:2457-2458`; `kit/ai/relations.rs:1105`. Reproduced, and it reaches further than that: at ten steps a frame, marks borne as he slept from day into night were `seen` 120 px off from each of 12 offsets | Right | The light is written at each step's start too (§2.4, Step 6); `marks_borne_as_he_slept_into_the_dark_make_none` |
| 2.2 | High. With Step 5 skipped, Step 6's checks cannot pass | Step 6's done-when; the game's suite run in that state | Right | §6 names what is left out; the count is then `13 passed`, as run |
| 2.3 | Medium. On the step after a skip the failure's rule reads a look from before it | The candidate's `reach`; a failure a step after he wakes, run from each of 12 offsets | Right, and kept | He wakes where he lay, and a lamp lit until it fails shows by its own light, so a fresh look would hold it too: `seen` is the right entry. §2.4 says so, and the test now covers it |
| 2.4 | Medium. A screen that writes the whole tail anew, with a pass equal to the brightness, loses that pass | The candidate's `shell_frame`; `rg PostTail`: only the shell writes it | Right, and kept | No screen writes the tail, and an owner on it is an engine change. The docs say how a screen uses it; §2.6 names the case |
| 2.5 | Medium. A later round could not show a changed `below`, fire or lenses | §2.5's variant was the parish's `light` alone | Right | A variant is the whole set, and the set accepted is one that was shown |
| 2.6 | Low. With no sight at all the last harm names the attacker, and no test reads it | The candidate's `harm_note` | Right | Sight is required; `a_shot_out_of_the_dark_names_nobody` |
| 2.7 | Low. Two lines in and two out would also pass a weakened assert in `sortie.json` | Run on a script with one cursor moved and one assert changed: it passed | Right | A second command compares the scripts without their cursor points; it refuses that script |

`critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2500), 227.0 s, tokens in 685537 (cached 630262), out 8735 (reasoning 4035), commands 14, output 99.6 KB (largest 9.7 KB), usage 5h 7% → 13%, week 14% → 15%`

After round 2 the owner's words moved the night, the lamps, `below`, the fire and round 1's variants, and took the families' checks out of Step 7 (A21). The whole candidate was run again at §2.2's numbers: 101 tests, the four scripts and `tungsten check`, exit 0. A, B and C each pass `the_hours_numbers_keep_the_rule`; the lighter night of the first draft, (0.08, 0.10, 0.17), fails it. A third round is not allowed, so the critic has not read these numbers.

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 3, ahead | 2026-12-22 | the night landed first, on the owner's words | "it's still too bright at night. We need to lower the darkness quite a bit further." Night (0.14, 0.16, 0.28) → (0.02, 0.024, 0.042), a lamp 1.6 → 0.7, the lenses' light. The median code value of 255 at 23:00: by the start lamp 21 → 5, in the square 41 → 22, away from the lamps 20 → 3, at the site 41 → 12. The game's 87 tests, the four scripts, `tungsten check`, `just smoke` and `just check` (7,463 tests) → exit 0 | `b0589ef2`; `target/sexton/night-zoom/night-before-after.png` |
| 1 | 2026-12-22 | done | `cargo test --locked -p tungsten-core -p tungsten-render` → exit 0 (core `1990 passed; 0 failed`, its integration tests `33 passed; 0 failed`; render `264 passed`, `11 passed`, `34 passed`), `a_colour_adjustment_with_no_gamma_loads_at_one ... ok`, `a_colour_adjustment_packs_its_gamma_beside_the_rest ... ok`; `cmp` of the two mirrors → exit 0; `cargo test --locked -p example-02-bench -p example-03-fixtures` → exit 0 (`57 passed`, `7 passed`, `3 passed`, `110 passed`); `just visual` → exit 0, `a_gamma_lifts_the_dark_and_at_one_changes_nothing ... ok`, no `*.png` in `git status`; `just perf counters` → exit 0 (its first run was killed by a 6 GB memory cap of this session's; the second, at 12 GB, had Step 2's shell already in the tree, so its template and 01 rows cover both steps); `just smoke`, `just api`, `just api-check`, the two `rg` → exit 0. `api/tungsten-core.txt` gains the field alone, 2 lines. `cargo fmt --all -- --check`, `just check` as its parts run side by side (clippy; nextest `7466 tests run: 7466 passed (3 slow), 73 skipped`; the doc tests) and `just repo-check` → exit 0. `/code-review medium`: no finding | logs `target/sexton/dark/s1-*.log` |
| 2 | 2026-12-22 | done | `cargo test --locked -p tungsten-template-basic` → exit 0 (191 passed), `settings::brightness_adds_a_pass_only_off_its_default ... ok`, `shell::the_shell_keeps_to_its_share_of_the_tail ... ok`; `-p tungsten-cli` (261 and 14 passed), `-p example-04-sexton` (87 passed) and `-p example-01-platformer` with `RUST_LOG` unset (542 passed) → exit 0; the shell 2,465 code lines of 2,900 and `src/` 2,829 of 3,400; `bash scripts/template-check.sh`, `just visual` with no `*.png` in `git status`, `just smoke`, `just ctx`, the two `rg` → exit 0. The four shell files and the screen are byte-equal in the template, 01 and 04 (`cmp`). Past the plan's tests, a `settings.json` edited by hand to 9 loads at the range's 1.5. `cargo fmt --all -- --check`, `just check` as its parts (clippy; nextest `7468 tests run: 7468 passed (3 slow), 73 skipped`; the doc tests) and `just repo-check` → exit 0. `/code-review medium`: no finding | logs `target/sexton/dark/s2-*.log` |
| 3 | 2026-12-22 | done | `cargo test --locked -p example-04-sexton` → exit 0 (87 passed), `engine::the_engine_unfed_stops_and_the_chapels_lines_change ... ok` with the fire's asserts; `CLI check` → exit 0; `CLI run --script` → exit 0 for `day`, `walk`, `ten-days` and `sortie`, the scripts unchanged; the stills of the engine and the lamps at 12:00 and 24:00 looked at: by day every person, lamp and stone reads and the fire is a faint warmth on the engine's plinth, at midnight the engine stands in an amber pool, the lamps in blue-white ones, black between; `just smoke` → exit 0. The day (1, 1, 1) → (0.62, 0.64, 0.70), the engine's fire 0.5 within 120 px at any hour while it runs. `cargo fmt --all -- --check`, `just check` as its parts (clippy; nextest `7468 tests run: 7468 passed (3 slow), 73 skipped`; the doc tests) and `just repo-check` → exit 0. `/code-review medium`: nothing on the step's change; three findings on older code outside it, each read against its code, right and kept in Follow-ups | `target/sexton/dark/step3/{engine,lamps}-{12,24}.png`; logs `target/sexton/dark/s3-*.log` |
| 4 | 2026-12-22 | done | `cargo test --locked -p example-04-sexton --test game -- dark::` → `6 passed`; `cargo test --locked -p example-04-sexton` → exit 0 (93 passed), `foes.rs`, `law.rs` and `trip.rs` unchanged; `CLI check` → exit 0; `CLI run --script` → exit 0 for the four, `day`, `walk` and `ten-days` unchanged, `sortie.json` two lines added and two removed, its `cmp` without the cursors → exit 0; `just smoke`, the `rg` of row 46 → exit 0. `foes_hunt` is 20 code lines with its plugin. `cargo fmt --all -- --check`, `just check` as its parts (clippy; nextest `7474 tests run: 7474 passed (3 slow), 73 skipped`; the doc tests) and `just repo-check` → exit 0. `/code-review medium`: one finding, right and fixed: a foe struck at the gun's or the rite's farthest stood outside the noise and did not react; the noises are 345 and 150 where the plan had 320 and 140, and the sixth test holds a foe at 342 and 147, failing at the old numbers | logs `target/sexton/dark/s4-*.log` |
| 5 | 2026-12-22 | done | `cargo test --locked -p tungsten-kit` → exit 0 (2322, 288 passed), `a_victim_saw_its_actor_only_where_its_sight_does ... ok`; `cargo test --locked -p tungsten --lib kit_recipes` → exit 0 (406 passed) with the fixtures and digests unchanged; `cargo test --locked -p example-02-bench` → exit 0 (57 and 7 passed) with the guard pins unchanged; `just api`, `just api-check`, `just smoke`, `just ctx` and the three `rg` → exit 0. `api/tungsten-kit.txt` gains the field alone, 1 line. `cargo fmt --all -- --check`, `just check` as its parts (clippy; nextest `7475 tests run: 7475 passed (3 slow), 73 skipped`; the doc tests) and `just repo-check` → exit 0. `/code-review medium` ranged over the branch: one finding, on older code outside the step, right and kept in Follow-ups; a second, on the step's diff and Step 3's commit alone: no finding | logs `target/sexton/dark/s5-*.log` |
| 6 | 2026-12-22 | done | `cargo test --locked -p example-04-sexton --test game -- dark::` → `14 passed`; `cargo test --locked -p example-04-sexton` → exit 0 (101 passed); `… -- ten_days --nocapture` → exit 0, its counts: `ten idle days: discord 0.100 to 0.441, 15 events, 11 reached`; `CLI run --script scripts/ten-days.json` → exit 0, the file unchanged; `CLI check` → exit 0; `just smoke` → exit 0. `cargo fmt --all -- --check`, `just check` as its parts (clippy; nextest `7483 tests run: 7483 passed (3 slow), 73 skipped`; the doc tests) and `just repo-check` → exit 0. `/code-review medium`, on the step's diff alone: two findings, both right and fixed: the step's light ran after the looks it is for, so a look could be by the hour before it; a felt row told him apart by name, so an entry of his own kept under a name the parish has since changed read "Someone". The first fix showed a third fault: a failure from outside the sim's pass put the lamps out before the look due that step, so the notebook goes by the look of the step before. Each has an assert among the 14, seen failing with its fix undone. A second review, on the diff as committed: no finding | logs `target/sexton/dark/s6-*.log` |
| 7, round 1 | 2026-12-22 | the owner picked B on 2026-12-23 | Three directions, 27 stills of the running game on one sheet: A, the numbers in play (day 0.62, 0.64, 0.70; night 0.02, 0.024, 0.042; lamp 0.7; fire 0.5); B, a darker day (0.45, 0.47, 0.54) and a blacker night (0.012, 0.015, 0.026), its lamps 0.5 and its fire 0.4; C, a colder day (0.52, 0.60, 0.74) with A's night, lamp and fire. `dark::the_hours_numbers_keep_the_rule` → exit 0 (`1 passed`) on each before its stills; the parish's data put back after, byte-equal to HEAD's. The stills' median code value of 255, by the engine, by the lamps and at the site: at noon A 45, 45, 86, B 38, 38, 73, C 43, 43, 82; at midnight A and C 4, 15, 12, B 3, 11, 7. Looked at: every person, lamp and stone reads at noon, and at midnight the engine stands in amber and the lamps in blue-white, black between. The site's floor is a flat placeholder until Step 18b, far paler than the town's stone, so the site shows the lenses' pool and not how dark its night will be. Notes and answer: Step 7's row | `target/sexton/dark/round1/sheet.png`, its stills in `target/sexton/dark/round1/{A,B,C}/`, the Brightness row in `target/sexton/dark/round1/brightness-row.png`, the numbers in `target/sexton/dark/round1.json` |
| 7 | 2026-12-23 | done, on the owner's word and with no second round | **The owner**, 2026-12-23, on round 1's sheet: "looks good"; asked which row, since the words named none: "B, darker". B then failed one test of the game's 101, `dark::a_shot_out_of_the_dark_names_nobody`. Traced by frame: the raider's strafe takes it out of the pool of the test's second lamp, 56 px at B's 0.5 against 71 at A's 0.7, for 12 frames, and his look, up to 0.2 s behind (§2.6), finds it again one step after the shot lands. The rule held; the test's lamp stood too far for the smaller pool. Its file is outside this step's list, so the owner was asked: move that lamp to (180, -20), which passes at A and at B with every assert as it stands, or lamps at 0.6: "Brighter lamps and don't wait for approval". **Landed:** the day (0.62, 0.64, 0.70) → (0.45, 0.47, 0.54), the night (0.02, 0.024, 0.042) → (0.012, 0.015, 0.026), a lamp 0.7 → 0.6, the fire 0.5 → 0.4; the lenses 0.12, `below` 0.16 and a lamp's radius as they were. By them the rule holds from about 19:15 to 05:45, and one lamp gives him away within about 96 px of it (105 at A) and anyone else within 63 (71 at A). §2.2's "no pool outshines the day" gives a little at 0.6: by a mean over 8 px the ground is lighter at midnight than at noon over 0.48 % of the lamps' still, by 6 % at most, at a lamp's foot; at 0.5 nowhere. `cargo test --locked -p example-04-sexton` → exit 0 (101 passed), its ten days `discord 0.100 to 0.441, 15 events, 11 reached`; `CLI run --script` → exit 0 for `day`, `walk`, `ten-days` and `sortie`, the tests and the scripts unchanged; `CLI check` → exit 0; `NP; just sexton-check` → exit 0 (`no drift: 9 families, 127 files and 90 entries hold`, 56 unittests); `git diff --quiet HEAD -- examples/04_sexton/tools/families examples/04_sexton/tools/locks.json` → exit 0 and `git status --porcelain -- '*.png'` prints nothing; `cargo fmt --all -- --check` and `just repo-check` → exit 0. The stills' median code value of 255, by the engine, by the lamps and at the site: at noon 38, 38, 73, at 19:00 24, 28, 50, at midnight 3, 12, 7. Looked at: at noon every person, lamp and stone reads; at midnight the engine stands in amber and the lamps in blue-white, black between | `target/sexton/dark/accepted/sheet.png`, the landed set under row B, its nine stills beside it; logs `target/sexton/dark/s7-*.log` |

## Follow-ups

- A foe struck past 48 px by something that makes no noise does not turn: the kit has no sense of being hit (A16). Step 10's plan, which adds skills, decides between a noise a skill and a kit sense.
- By night a raider's range is outside its own sight (§2.6). Step 10 retunes it, or gives it a light.
- The Display tab is at its width at the scale extremes (A6): a longer caption there, or a wider control, needs the column widened first.
- The one rule stands in five prefabs, held equal by a test, since a prefab cannot share a block. The people's library (Step 13) multiplies them.
- A save in the quarter second of a trip's fade (the window closed, a pause on lost focus) holds the road's hours and supply as paid, with him still at the gate: on Continue he pays again, or is refused for want of supply (`trip/systems.rs`, `depart`, since `2bbabd38`; Step 3's review).
- A townsperson whose food falls into the starving band and leaves it within one skip pays nothing for the hours between: `harm/systems.rs`'s `starve` reads both crossings at once. Him the band wakes (since `386ce197`; Step 3's review).
- `scripts/perf.py` records what its base folder was built from only once every package is built, so a sitting stopped between two packages leaves one base's binaries under another's record, and the next sitting may reuse them (`record_build`; Step 3's review).
- A save whose site does not generate or whose World does not restore continues as a new run, with a log line alone to say so, and that run's first autosave takes one of the three slots (`town/mod.rs`, `continue_run`, as the template's sample; its comment names the behaviour; Step 5's review).
- The game's README names the near-black night and the six lamps, but not the engine's fire, the gloomy day or the one rule of sight, and no step here lists that file for them. A later step that opens it adds them.
