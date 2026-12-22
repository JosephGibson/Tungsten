# Sexton's body kit: an item's origin, its wear, its lock and its site (`sexton` step 8) — in progress

- **status:** in progress
- **goal:** Land the roadmap's Step 8 in `tungsten-kit`, each item test-first with kit tests and recipes in `arpg` and one other genre, so Step 9's grafts stand on kit parts: (1) a roll that carries tags beside its base's, and a public affix pool (SX4, EV-99); (2) a saved `data` map on an item instance (SX5); (3) an item `condition` from 0 to 1 that scales its lines (SX7); (4) `blocked_by` on an ability, a refusal with its reason (SX7); (5) the struck site on `DamagedPart` and `HitRecord` (SX9); (6) a worn slot's `site`, its item's grants joining rule matching there alone (SX9).
- **non-goals:**
  - Game code: `examples/04_sexton` does not move. Step 9 uses these parts; its plan says how.
  - Anything in the kit that lowers a condition. The game calls `set_item_condition` on its own event or hour (Q5).
  - A shop's price, a base's own block numbers, its grants, its handlers and its `use` list by condition (Q4).
  - Sited grants in any read but rule matching: resistances, `damage_taken`, an effect's or an ability's `blocked_by`, filters and lines' `while` read the wearer's own tags, as today. Nor do a plan's own site `tags` join rule matching.
  - The neighbours these items touch, whose Later lines stand: EV-83 (delivery state in the records), EV-98 (a public site on `EffectRequest`), EV-107 (`use_if`), a refused use as an event (`ROADMAP.md:190`).
  - Perf sittings: no row's workload changes (`D-226`); the counter guards are the perf checks.
- **files to touch:**
  - Step 1: `crates/tungsten-kit/src/build/{itemgen.rs,mod.rs}`, `crates/tungsten-kit/src/react/cues.rs`, `crates/tungsten-kit/src/items/mod.rs`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/{build_itemgen.rs,cues.rs}`; `crates/tungsten/src/tests/kit_recipes/{arpg.rs,rpg.rs}`; `crates/tungsten/tests/fixtures/kit/arpg/{manifest.json,data/tags.json,data/item_bases/brass_arm.json}`, `crates/tungsten/tests/fixtures/kit/rpg/{manifest.json,prefabs/bramble_hoarder.json}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; `docs/getting-started.md`; `ROADMAP.md` (EV-99's line out); this plan.
  - Step 2: `crates/tungsten-kit/src/items/{item.rs,inventory.rs,ground.rs,mod.rs}`, `crates/tungsten-kit/src/sim/hauling.rs`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/{item.rs,inventory.rs,sim_hauling.rs,describe.rs}`; `crates/tungsten/src/tests/kit_recipes/{arpg.rs,rpg.rs}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/02_bench/src/tests/guards/{items,loot,fray,sim-work}.json` and `examples/01_platformer/tests/game/guards/{pit,play}.json` (`allocated_bytes` alone, only where the wider item moves it); `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; `docs/getting-started.md`; this plan.
  - Step 3: `crates/tungsten-kit/src/items/{item.rs,base.rs,inventory.rs,mod.rs}`, `crates/tungsten-kit/src/intent/{sheet.rs,ability.rs}`, `crates/tungsten-kit/src/damage/{effects.rs,defense.rs}`, `crates/tungsten-kit/src/foundation/stats.rs`, `crates/tungsten-kit/src/build/explain.rs`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/{item.rs,inventory.rs,build_explain.rs,describe.rs}`; `crates/tungsten/src/items.rs`, `crates/tungsten/src/tests/items.rs`, `crates/tungsten/tests/fixtures/items/ui/screens/item_tooltip.json`; `crates/tungsten/src/tests/kit_recipes/{arpg.rs,rpg.rs}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; `docs/getting-started.md`, `docs/known-issues.md` (`:40`'s row); this plan.
  - Step 4: `crates/tungsten-kit/src/intent/ability.rs`, `crates/tungsten-kit/src/react/cues.rs`, `crates/tungsten-kit/src/tests/{ability.rs,cues.rs}`; `crates/tungsten/src/tests/kit_recipes/{arpg.rs,shooter.rs}`; `crates/tungsten/tests/fixtures/kit/arpg/{manifest.json,data/tags.json,data/abilities/piston_blow.json,data/effects/overheated.json}`, `crates/tungsten/tests/fixtures/kit/shooter/data/abilities/pulse_carbine.json`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; `docs/getting-started.md`; this plan.
  - Step 5: `crates/tungsten-kit/src/damage/{health.rs,pipeline.rs}`, `crates/tungsten-kit/src/foundation/explain.rs`, `crates/tungsten-kit/src/sim/body.rs`, `crates/tungsten-kit/src/tests/sim_body.rs`; `crates/tungsten/src/tests/kit_recipes/{arpg.rs,rpg.rs}`; `crates/tungsten/tests/fixtures/kit/arpg/{manifest.json,data/tags.json,data/body_plans/trunk.json,prefabs/dockhand.json,prefabs/ember_brand.json}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; `docs/getting-started.md`; this plan.
  - Step 6: `crates/tungsten-kit/src/items/{inventory.rs,mod.rs}`, `crates/tungsten-kit/src/chemistry/mod.rs`, `crates/tungsten-kit/src/lib.rs`, `crates/tungsten-kit/src/tests/{inventory.rs,chemistry.rs}`; `crates/tungsten/src/tests/kit_recipes/{arpg.rs,rpg.rs}`; `crates/tungsten/tests/fixtures/kit/arpg/{manifest.json,prefabs/grafted_dockhand.json,data/effects/seared.json}`, `crates/tungsten/tests/fixtures/kit/rpg/{manifest.json,data/tags.json,data/item_bases/brass_hand.json,prefabs/grafted_pilgrim.json,data/interactions/snare_cuts_flesh.json}`; `crates/tungsten/tests/fixtures/kit/digests.txt`; `examples/02_bench/src/tests/guards/{items,fray}.json` (`allocated_bytes` alone, as Step 2's); `api/tungsten-kit.txt`, `api/tungsten-kit-components.txt`; `docs/getting-started.md`; this plan.
  - Step 7: this plan (deleted); `docs/plans/sexton/roadmap.md` (Step 8's plan line, the evidence row, the forced-change rows); `DECISIONS.md`, `docs/DECISION_INDEX.md`; `ROADMAP.md` (the Now line); `docs/known-issues.md` (only for a follow-up).
- **ordered steps:** (1) carried tags and the pool; (2) item data; (3) condition; (4) an ability's `blocked_by`; (5) the struck site; (6) a slot's site; (7) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; `just check` passes and the twelve new recipes print `ok`; `just smoke` runs all four examples; one decision records the six contracts; the roadmap's evidence and forced-change rows are written; this plan is deleted with its citations and `ROADMAP.md`'s Now line is on Step 8a's plan.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 8 of [its roadmap](roadmap.md), from [the concept](README.md) and `D-352`. Written 2026-12-22 at `ce0fdeb3`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- The next game step, `body`, makes the body the build: six worn slots on body sites, 15 graft bases, a corpse rendered into a graft whose roll carries its donor's traits and which remembers its donor, upkeep that wears a graft down, heat that locks it, and a brass arm that fire heats where flesh burns. Six gaps stand in its way, each confirmed by this plan's audit at `ce0fdeb3`.
- A roll weighs affixes by its base's tags alone (A1–A5). An item holds nothing of its own past its roll (A6–A12). An ability's only refusals are its cooldown, charge, cost and target (A13–A15). The struck site is a crate-private index (A16–A18). A worn item's grants reach its whole wearer, so no rule tells a grafted site from flesh (A19–A24).
- Each change is additive but for a restore, which now keeps the order of a worn item's lines and a dead wearer's worn statuses (A28, A29); no existing recipe's digest line and no 02 end state moves. An item grows 8 bytes and a slot 24, which may raise `allocated_bytes` in the guards that build bags (§5). The kit admits each item with recipes in two genres (`D-172` as `D-352` amends it).
- Decisions it stands on: `D-317` (items, a worn item as one status), `D-332` (rolls, `explain_item`), `D-244` (abilities, `ability_refused`), `D-319` (bodies and sites), `D-241` (chemistry's one winning rule). One new decision, `D-35[5]`, amends them at the close (Q9).
- Step 3 needs Step 2 (one box holds both fields). Step 6 needs Step 5 (its recipes read the struck site, and Step 5 gives `arpg` its body plan) and Step 3's re-wear (§2.3), which it takes over, files and tests with it, if Step 3 was skipped. The rest are independent but for fixtures: Steps 2 and 6 use Step 1's `brass_arm` and Step 6 Step 4's `overheated`, which the later step adds itself if the earlier was skipped.

## 1. Audit

Read at `ce0fdeb3` by four fresh-context audits (an item's own state, ability gates, sites and rules, pins and fixtures), each span then opened in the tree. Paths under `crates/tungsten-kit/src/` drop that prefix; `REC/` is `crates/tungsten/src/tests/kit_recipes/`, `FX/` is `crates/tungsten/tests/fixtures/kit/`.

**A roll and its pool (SX4)**

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | An affix weighs by its first `weights` entry whose tag the base carries, exactly or by a dotted ancestor, else 0; `ItemRoll::with_tags` filters which bases are drawn, not what an affix sees | `build/itemgen.rs:70-76`, `:438-450`, `:249` |
| A2 | The pool, `pool_by` (each eligible tier's weight for the room and groups left), is crate-private; an item's roll and a monster's share it through `roll_affixes` and a `carries` closure | `build/itemgen.rs:292-321`, `:405-434`; `build/monsters.rs:605` |
| A3 | A roll takes two World draws whatever it rolls, then its own seeded stream: base, rarity, a unique (with none to draw, the rarity's `fallback` rolls on), the count, the affixes, the name's words. A wider `carries` changes the affixes and, by the draws they take, the words after them | `build/itemgen.rs:156-167`, `:181-270` |
| A4 | The `roll_item` action is boxed (`CueAction` is pinned at 56 bytes), checks its filter's tags at load and builds an `ItemRoll` | `react/cues.rs:440`, `:2636-2771`; `tests/cues.rs:235` |
| A5 | `arpg` already has two affixes only a carried `monster` weighs (`frenzied` 600, `frost_laced` 400), `rpg` one (`hardy`); `arpg`'s affix list and `rpg`'s rarities are compared exactly, so neither gains one | `FX/arpg/data/affixes/`, `FX/rpg/data/affixes/`; `REC/arpg.rs:216-231`, `REC/rpg.rs:1600-1602` |

**An item instance (SX5, SX7)**

| # | Finding | Evidence |
| --- | --- | --- |
| A6 | `Item` is 120 bytes (pinned); its saved form denies unknown fields and writes `count` and `made` only past their defaults | `items/item.rs:171-213`; `tests/item.rs:652-654` |
| A7 | Three saved names hold items, each at version 1: `inventory`, `ground_item` and `hauling` (its cargo). A version step that passes its value through is `tile_statuses`' pattern. A digest hashes no version but the ones a resident's row keeps of its own components, and no fixture's or bench's resident carries one of the three | `items/inventory.rs:1123`, `items/ground.rs:473`, `sim/hauling.rs:886`; `chemistry/tiles.rs:1515-1519`; `crates/tungsten-core/src/save/state.rs:111-131`, `save/world.rs:188-191` |
| A8 | Items stack by `stacks_with`: the same base, level and rarity, no affix, name or unique. Every merge asks it, a haul's pile among them, and every split clones the item, so what an instance holds follows it | `items/item.rs:603-613`; `items/inventory.rs:407`, `:481`, `:496`, `:605`; `sim/hauling.rs:426`, `:553-554` |
| A9 | `built` reads each line at its rolled values by `ItemLine::build`, or `local_term` for one folded into the weapon block; a monster's affix lines use the same `build` | `items/item.rs:946-1030`, `items/base.rs:652-757`; `build/monsters.rs:657`, `:683` |
| A10 | A worn item is one infinite status of its lines and grants, with its skill lines on `Abilities`. A restore rebuilds each quietly: the wearer settled, the item taken off and put on again under its serial and in its place, no event, cue or handler | `items/inventory.rs:810-923`; `damage/effects.rs:3548-3576` |
| A11 | A count stat (`projectile_count`, `pierce`, `repeats`, `chain`, `fork`) is floored after its lines, so a `+1` scaled to 0.9 is lost | `intent/sheet.rs:1813-1838`, `:2628` |
| A12 | Texts come from `built`, for a tooltip's `item.lines` and for `explain_item`, whose listing two recipes compare exactly | `build/explain.rs:416-527`, `:607`; `crates/tungsten/src/items.rs:73-87`; `REC/arpg.rs:2317`, `REC/rpg.rs:3841` |
| A28 | `Stats`, `Resist` and `Abilities` each add a source's lines last, and of two `override`s the last added wins. A status placed again keeps its serial and index (A10) but not its lines' places, so a restore already lets a worn item's `override` win over a later status's. The shipped `override`s are three statuses' (`frozen`, `bat_diving`, `corroded`), no item's | `foundation/stats.rs:200-203`, `:1191-1204`; `damage/defense.rs:303-322`; `intent/ability.rs:2370-2376`; `damage/effects.rs:5407`, `:5421-5424` |
| A29 | A dead or despawning holder keeps the statuses it has; only a new request asks whether it is gone. So a restore ends a dead wearer's worn statuses and is refused as it puts them back. The in-place path has one caller, `items/inventory.rs` | `damage/effects.rs:5213-5219`, `:3561-3576`; `items/inventory.rs:842`, `:903-918` |

**An ability's gates (SX7)**

| # | Finding | Evidence |
| --- | --- | --- |
| A13 | `try_use` refuses in order: cooldown, burst or busy, charge level, charges, cost, target, points; then it spends. `use_with` cues `ability_refused` with a reason code in three bits, 1 to 6 taken. A burst's later runs never pass through it | `intent/ability.rs:3932-4075`; `react/cues.rs:3482-3499` |
| A14 | An effect has the lock already: `blocked_by`, a list of tags any of which on the target refuses it, read after the target settles | `damage/effects.rs:359`, `:5224-5231` |
| A15 | `Ability` keeps its icon and clip behind one `Arc`, since a ticker's and a use's clones copy it; a field beside them there leaves its size alone. No match on `Used` in the crate is exhaustive | `intent/ability.rs:703-733`, `:3976`; `ai/tokens.rs:713`, `react/cues.rs:3489-3499`, `:6254-6258` |

**Sites and rules (SX9)**

| # | Finding | Evidence |
| --- | --- | --- |
| A16 | A part's event carries its site as a crate-private index. The site is drawn once a hit, after the hit's own draws, only for a target with a body, a request with no site and a hit that is not periodic; the hit's explain record is kept before that draw | `damage/health.rs:514-516`, `:543`; `damage/pipeline.rs:2117-2134` |
| A17 | The index is the site's place in its plan's sorted names, which a plan's change moves, so what outlives a step keeps the name | `sim/body.rs:357-371`, `:405-411` |
| A18 | `body` and `hit_site` claim `top_down` and `rpg`, and a test holds each claim to the genres whose prefabs name the component. Data kinds carry no claim | `sim/body.rs:625-642`; `REC/coverage.rs:96-122` |
| A19 | A worn item's base `grant` goes on its whole wearer through its status; a rule reads the receiver's `Tags` whatever the entry's site | `items/inventory.rs:821-824`; `chemistry/mod.rs:735-741` |
| A20 | One rule wins: the deepest stimulus, then the most segments in its filter's `all`, then the lowest ID; `none` decides only whether it passes | `chemistry/rules.rs:87-95`, `:208-225` |
| A21 | Only a damage part's entry carries a site; an emission, an impact, light, a blast and `stimulate` enter unsited | `chemistry/queue.rs:397`, `:438`; `chemistry/stimuli.rs:333`, `:416` |
| A22 | A slot is `name → kind` in a scene and `{ kind, item, status }` in a save, which a test compares exactly; the load sees the World's data, never the sibling `body` | `items/inventory.rs:89-96`, `:963-1000`, `:1040`; `tests/inventory.rs:858-862` |
| A23 | A move between two worn slots swaps item and status, wearing nothing again | `items/inventory.rs:686-713` |
| A24 | `arpg`'s manifest lists no `interactions`. One rule there would make chemistry run each step and advance its saved queue's run count, moving all 99 `arpg` digest lines and `KIT_RECIPES_HASH`, so an `arpg` rule goes in at run time, as three recipes put data in | `chemistry/mod.rs:403-408`; `REC/determinism.rs:44`, `REC/arpg.rs:1668`, `REC/rpg.rs:1681` |

**Pins**

| # | Finding | Evidence |
| --- | --- | --- |
| A25 | Each recipe build checks its World's digest against its line: a test over both `DTS` writes two, one that builds two Worlds a dt four | `FX/digests.txt` (885 lines); `REC/digests.rs:134-146` |
| A26 | The describe census pins 439 numeric fields, 81 components, 237 shapes and 36 kinds. A slot's object form is said in its field's text, as a resistance's is, so no shape is added | `tests/describe.rs:582`, `:598-600`; `damage/defense.rs:1168` |
| A27 | A guard compares `allocated_bytes` exactly, so a wider `Item` or `WornSlot` moves it where a window builds bags | `crates/tungsten/src/testing/guard.rs:268-298`; the precedent `b47c9cdc` |

## 2. Design

### 2.1 Carried tags and the pool (SX4, EV-99)

- **`ItemRoll::with_carried(tags)`**: tags the item takes its affixes by beside its base's own, a donor's traits or a place's mark. They join the base's in the affix weights alone, read the same way (exactly or by a dotted ancestor, the first `weights` entry winning); the base's filter, the rarity, a unique, the count and the two World draws are as without them, and a name's words, drawn after the affixes, may differ. It panics on a name that is no tag name. The item does not save them: what it drew is its record, and `data` (§2.2) holds what a game wants told.
- **The `roll_item` action's `carried`**: a list of tag names, default none, each checked against the declared tags at load; `CueAction::with_item_carried(tags)` builds it.
- **`build::affix_pool(world, &ItemRoll) -> Option<Vec<AffixChance>>`**: the pool the roll's first affix is drawn from, in the roll's own order. `AffixChance` (`#[non_exhaustive]`) is `affix`, `tier` (from 1), `weight` and `chance`, its share of that draw. `None` unless the roll names a base and a rarity and such a roll gives an item. A unique rarity is read as the roll reads it: empty when the base has a unique to draw at that level, else its `fallback`'s pool. Empty too when nothing is eligible. It is `pool_by` under the roll's own `carries`, so a tooltip or a test never copies the eligibility rules. The pool after a first affix is taken is not offered (Q2).

### 2.2 Item data (SX5)

- **`data`**, a map on the instance: at most 16 names (`[a-z][a-z0-9_]*`), each value a string (to 200 characters), a number, a bool or a list of at most 32 of those. Never `null`, since a missing name says that, nor an object, whose own keys could be the `-` a save's patch reads as its list of removed ones. A game keeps a donor's name, a seed or an entity's save name there; the kit reads none of it.
- **API:** `Item::with_data(name, impl Into<Value>)` (panics as the other builders do), `Item::data(name) -> Option<&Value>`, `Item::data_entries()`, and `set_item_data(world, holder, &ItemPlace, name, Option<Value>) -> bool`, `None` removing one; `false`, changing nothing, for no bag, an empty or missing place, or a name or value the form refuses. Nothing is worn again: data changes no line.
- **Kept with the item:** items stack only when their data and condition are equal; a stack laid over several cells carries both in each; the ground, a haul and a save carry them.
- **Where it lives:** one `Option<Box<_>>` holding data and condition, `None` while both are default, so an item takes 8 bytes (120 → 128) and allocates nothing until used. Step 2 makes the box, Step 3 adds the condition to it.
- **Saved form:** `data` is written only when not empty, so an existing save's text and digests hold. `inventory`, `ground_item` and `hauling` go to version 2 with a step that passes version 1 through, so an older build refuses such a save as newer rather than failing on a field. Step 3's `condition` and Step 6's `site` land under the same version: one release holds all three.
- **Numbers:** integers and short decimals return as written; a long fraction may return one bit off, since the build's `serde_json` lacks `float_roundtrip`. The rustdoc says to keep such a number as text.

### 2.3 Condition (SX7)

- **`condition`**, 0 to 1, 1 by default and then unwritten. `Item::with_condition(c)` panics outside the range; `Item::condition()` reads it.
- **`set_item_condition(world, holder, &ItemPlace, c) -> bool`** clamps to the range. `false`, changing nothing, for no bag, an empty or missing place or a NaN. An item in a cell just takes the number. A worn one is worn again by the restore's own path (A10), its loop body factored out: the wearer settled first, so a rate a line gives a dynamic stat holds to that instant; the same serial and place; no event, cue or equip handler. An equal condition is `true` and wears nothing again. Its rustdoc says to call it on an event or an hour, not each frame.
- **Its lines keep their places.** The path puts each line back where the item's first stood on its stat, resistance, floor or skill list, where today it goes last (A28). So a change of wear never changes which `override` wins, and a restore keeps the one the save had. A line back from 0, where the item gave none, goes last.
- **A dead wearer's too.** The status the path puts back was there already, so a dead or despawning wearer takes it, where it is refused a new one (A29). The restore gains by it: today a load strips a dead wearer's worn lines and tags.
- **What scales,** after a line resolves at its rolled values, `c` the condition:

  | Line | At `c` |
  | --- | --- |
  | `add`, `pct`, `added`, `pen`, a `convert`'s or an `extra`'s share, a resistance's `add` or `pct`, a floor's | × `c` |
  | `mul` | 1 + (v − 1) × `c` |
  | `override` | whole |
  | `add` on a count stat (A11) | × `c`, rounded away from 0 to a whole number, never past the full value: a lone `+1` stands until 0 |

  At 1 each path is today's to the bit. At 0 the item gives no line, implicit ones included, and its weapon block is the base's own. Local lines scale before they fold. `build(values)` stays the full form, which monsters use.
- **What stands at any condition:** the base's block numbers, its grants, its handlers and its `use` list (Q4).
- **Texts.** A line's own text shows, for `{i}`, the number the line gives at that condition in the value's own units: the scaled number of the first amount that reads the value, over its `times`. A value no amount reads, or one read at `times` 0, shows × `c`. A generic text reads the scaled line. A number an author typed into a text stays, and the rustdoc says so.
- **Shown.** `ItemExplain.condition`; the listing adds `, condition 40%` after the seed only below 1. Affixes keep their rolled ranges, values and texts, and `a wearer gains` shows the scaled lines, so the two together say why. The umbrella binds text `item.condition`: `40%` below 1, else empty.
- **Limits, documented:** a change reads the wearer's `status_strength` again, as a restore does (and as §2.6's moves do), which joins the known issue at `docs/known-issues.md:40`; a hit in flight keeps the sheet its use made.

### 2.4 An ability's `blocked_by` (SX7)

- **`"blocked_by": ["status.overheated"]`**: while its user carries any of these tags, a use is refused. Builder `Ability::with_blocked_by`, accessor `Ability::blocked_by()`, the names checked at load, the form skipped when empty. It is the effect's own shape and word (A14).
- **Where it is read:** in `try_use`, once the definition is known and before the cooldown, so the lock is the reason a player sees; the user settles first when the list is not empty, so a sim status's band tag is read at the hour of the use. Nothing is spent and no cooldown starts.
- **`Used::Blocked`**, cue reason `blocked` (code 7, the last the three bits hold), and the `ability` action's skip text names it.
- **What runs on:** a burst or wind-up already begun. A charge released under the lock is dropped, as at any refusal. `Abilities::ready` does not see the lock, having no World; its rustdoc says so.
- **Size:** the list joins the icon and clip behind their `Arc` (A15), renamed for what it now holds.

### 2.5 The struck site (SX9)

- **`DamagedPart::site(&self, &World) -> Option<&str>`**: the site's name on the target's plan; `None` for a target with no body or gone. The event keeps its byte and its 56 bytes.
- **`HitRecord.site: Option<String>`**, a name, since a record outlives a plan's reload (A17). The listing reads `hit on e5 at arm.left from e2` only when it is set. The record is kept after the site's draw, which stays under its present conditions; only the flash stands between, so no draw is added or moved. A hit that draws none (periodic, all-immune, or in a World with no `DamagedPart` queue) names a site only when its request gave one.
- **Claims:** `body` and `hit_site` gain `arpg` (A18).

### 2.6 A slot's site (SX9)

- **Form.** A slot is its kind, or `{ "kind": "graft_arm", "site": "arm.left" }`; `Inventory::with_slot_at(name, kind, site)` and `WornSlot::site()` in Rust. The load refuses a site that no `body_plans` entry has, at `slots.<name>.site`; a slot without one writes its string and its saved form as today.
- **The grant moves.** In a sited slot the item's base `grant` stays off the wearer and joins rule matching at that site alone. On a wearer with no body, or whose plan lacks the site, the slot is as an unsited one and the grant goes on the wearer: the kit's rule for a sited hit or use on such a target.
- **The read.** In chemistry's `react`, an entity entry with a site matches rules against the receiver's tags joined by the grants of what it wears there with its status applied. The joined set is built only when such an item grants something, so an unsited entry, a bare site and a World with no sited slot take today's path and allocate nothing.
- **Authoring.** The arm's rule names `body.metal` in `all`; flesh's rule names it in `none`. Two rules of equal depth otherwise tie to the lowest ID (A20). The guide shows the pair.
- **When the place is asked.** Each time an item is worn, worn again at a new condition, moved between worn slots or rebuilt by a restore. A move where either slot has a site wears both items again, quietly, in their places (§2.3), so each grant goes where its new slot puts it on this wearer, whether or not its plan has the site. Two unsited slots swap as today. A dead wearer's are worn again like any other's (§2.3), since chemistry still reads its tags.
- **A plan reloaded, or a `body` changed, under a worn item** moves no grant until the next of these, as a reloaded base leaves a worn item's lines (`crates/tungsten/src/asset_loader/prefab.rs:63-66`). Taking the item off gives back what its wear granted, whatever the plan has by then.
- **Unsited stimuli** (A21) match the wearer's own tags: a brazier's heat reaches the person, a brand's hit the arm (Q6).

### 2.7 Where this plan differs from the roadmap

- **Files added:** `react/cues.rs` (the action's `carried`, the refusal's reason), `foundation/explain.rs` (`HitRecord`), `sim/body.rs` (the claims), `sim/hauling.rs` (its cargo's version), `intent/sheet.rs` (the count stats, read by items), `foundation/stats.rs` (a worn line's place), `lib.rs`, 01's two guard pins, `DECISIONS.md` with its index and `docs/known-issues.md`.
- **Genres:** the lock's second genre is `shooter`, which has a status to lock by; the other five take `rpg`.
- **One version for three fields:** the roadmap's "an item's saved form, with its migration" is Step 2's bump of three saved names; Steps 3 and 6 add under it.
- **A sited slot on a wearer without the site** keeps the grant on the whole wearer (§2.6), which the row does not say.
- **The restore changes too:** a change of condition takes its path, so a load also stops moving a worn item's lines last (A28) and stripping a dead wearer's (A29).

## 3. Steps

**Every code step** is test-first, its tests failing before the change with the failure quoted in its evidence row, and its done-when also holds: `cargo fmt --all -- --check`, `just check`, `just repo-check`, and `just api` then `just api-check`, each → exit 0. `/code-review medium` reads its diff before the commit.

**The digest checks (DC).** With `P` = `crates/tungsten/tests/fixtures/kit/digests.txt` and `N1`, `N2` the step's two recipes as `<genre>::<test>`, their lines written by `TUNGSTEN_KIT_DIGESTS=write` on those two alone: `git show HEAD:P | rg -qvxFf P; test $? -eq 1` (every pinned line kept), `rg -vxFf <(git show HEAD:P) P | rg -qv '^(N1|N2)#'; test $? -eq 1` (each added line a new recipe's) and `rg -q '^N1#' P && rg -q '^N2#' P`, each → exit 0.

**The guard checks (GC).** A step that may move no pin: `git diff --quiet HEAD -- examples/02_bench/src/tests/guards examples/01_platformer/tests/game/guards` → exit 0 after its guards pass. A step that may raise bytes rewrites the named pins with `TUNGSTEN_GUARDS_WRITE=1` on those guards alone, then `git diff --quiet HEAD -- examples/02_bench/src/tests/guards/digests.txt` → exit 0, and the byte check → exit 0:

```sh
python3 -B -c "
import glob,json,subprocess
for p in glob.glob('examples/0[12]_*/**/guards/*.json', recursive=True):
    old=json.loads(subprocess.check_output(['git','show','HEAD:'+p])); new=json.load(open(p))
    up=new.pop('allocated_bytes')-old.pop('allocated_bytes'); assert old==new and up>=0 and up%8==0, p"
```

Each rise is attributed in the evidence row, in items or slots built in the window times their bytes. `KIT` is `cargo test --locked -p tungsten-kit --lib --`, `REC` is `cargo test --locked -p tungsten --lib --`, `GRD` is `cargo test --locked -p example-02-bench -- --exact`.

### Step 1: Carried tags and the pool

- **Files:** as listed for Step 1.
- **Change:**
  1. Tests first, in `tests/build_itemgen.rs`: `a_roll_with_carried_tags_draws_only_what_they_weigh`, `carried_tags_leave_the_base_rarity_and_unique_draws_alone` (one seed with and without, a rare's words free to differ), `a_carried_tag_reads_as_the_bases_own_and_the_first_weight_wins`, `affix_pool_lists_each_eligible_tier_with_its_chance` (the chances sum to 1 and carry the carried tags' affixes), `affix_pool_needs_a_base_and_a_rarity_the_data_holds`, `affix_pool_follows_a_unique_rarity_to_its_fallback` (a base below its unique's level and at it); in `tests/cues.rs`: `a_roll_item_action_carries_its_tags_into_the_roll`, `a_roll_item_actions_carried_tags_are_declared`.
  2. `with_carried`, the `carries` closure over both lists, `affix_pool` and `AffixChance`; the action's `carried`, its check, builder and description (§2.1); `items/mod.rs`'s `affix_weight` text says the tag may be carried.
  3. Recipes. `arpg`: a new base `brass_arm` (slot `graft_arm`, no tags, weight 0 so nothing else draws it, grant `body.metal`, `ground` `wand_drop`, one implicit line) in `a_brass_arm_rolls_what_its_donor_carried`: magic rolls carrying `monster` draw `frenzied` and `frost_laced` alone, in the pool's 0.6 and 0.4, and without it no affix. `rpg`: a new prefab `bramble_hoarder` whose `killed` list rolls charms with `carried: ["monster"]` in `a_bramble_hoarders_charms_may_be_hardy`: `hardy` falls among them, and none from the same action without it.
  4. `docs/getting-started.md`: `carried` and the pool in the build's sentence. `ROADMAP.md`: EV-99's line out.
- **Done-when:** `KIT a_roll_with_carried_tags_draws_only_what_they_weigh carried_tags_leave_the_base_rarity_and_unique_draws_alone a_carried_tag_reads_as_the_bases_own_and_the_first_weight_wins affix_pool_lists_each_eligible_tier_with_its_chance affix_pool_needs_a_base_and_a_rarity_the_data_holds affix_pool_follows_a_unique_rarity_to_its_fallback a_roll_item_action_carries_its_tags_into_the_roll a_roll_item_actions_carried_tags_are_declared` → `8 passed`; `REC kit_recipes::arpg::a_brass_arm_rolls_what_its_donor_carried kit_recipes::rpg::a_bramble_hoarders_charms_may_be_hardy` → `2 passed`; DC on the two; `GRD tests::guards::guards_loot` → `1 passed`, GC with no pin moved (the guard rolls with nothing carried); `rg -q 'EV-99' ROADMAP.md; test $? -eq 1`.
- **Commit:** `feat(kit): a roll carries tags beside its base's, and its pool is public`; it also sets this plan's `status: in progress`.
- **Moves:** the recipes' digest lines; both `api/` files.

### Step 2: An item's own data

- **Files:** as listed for Step 2.
- **Change:**
  1. Tests first. In `tests/item.rs`: `item_data_round_trips_and_is_unwritten_when_empty`, `item_data_refuses_a_bad_name_a_null_an_object_and_past_its_bounds`, `items_stack_only_with_equal_data`, and `an_item_is_120_bytes` renamed `an_item_is_128_bytes`. In `tests/inventory.rs`: `a_stack_laid_over_cells_keeps_its_data_in_each`, `set_item_data_writes_or_removes_a_held_items_value`, `a_version_1_bag_and_ground_item_load_and_version_3_is_refused`. In `tests/sim_hauling.rs`: `a_version_1_cargo_loads_and_version_3_is_refused`.
  2. The box, the field, the builder and reads, `set_item_data`, `stacks_with`; the three saved names at version 2 with their steps (§2.2); the `item` shape's `data` field and `item_round_trip`'s fill.
  3. Recipes. `arpg`: `a_brass_arm_keeps_its_donor_on_the_ground_and_through_a_save`: a `brass_arm` with a donor's name, seed and a list of traits, worn by an `exile` whose bag the recipe makes with a `graft_arm` slot, saved and loaded, then taken off and dropped by `drop_item`, saved and loaded again: its data equal at each. `rpg`: `a_labelled_flask_keeps_to_its_own_stack`: one of the `satchel_warden`'s `oil_flask`s labelled by `set_item_data`; flasks given after go to another cell until the label is removed.
  4. `docs/getting-started.md`: a sentence on an item's `data` beside the build's.
  5. A guard pin the wider item moves, rewritten once and attributed.
- **Done-when:** `KIT item_data_round_trips_and_is_unwritten_when_empty item_data_refuses_a_bad_name_a_null_an_object_and_past_its_bounds items_stack_only_with_equal_data an_item_is_128_bytes a_stack_laid_over_cells_keeps_its_data_in_each set_item_data_writes_or_removes_a_held_items_value a_version_1_bag_and_ground_item_load_and_version_3_is_refused a_version_1_cargo_loads_and_version_3_is_refused` → `8 passed`; `REC kit_recipes::arpg::a_brass_arm_keeps_its_donor_on_the_ground_and_through_a_save kit_recipes::rpg::a_labelled_flask_keeps_to_its_own_stack` → `2 passed`; DC on the two; `GRD tests::guards::guards_items tests::guards::guards_loot tests::guards::guards_fray tests::guards::guards_sim_work` → `4 passed`, `cargo test --locked -p example-01-platformer --test game guards` → exit 0, GC's byte check, the pins moved among the six the step lists.
- **Commit:** `feat(kit): an item instance keeps data of its own`.
- **Moves:** `inventory`, `ground_item` and `hauling` to saved version 2; `Item`'s size pin; `allocated_bytes` in the listed guards; the recipes' digest lines; both `api/` files.

### Step 3: Condition

- **Files:** as listed for Step 3.
- **Change:**
  1. Tests first. In `tests/item.rs`: `each_kind_of_line_scales_by_its_items_condition` (every row of §2.3's table, a local line in the block), `an_item_at_condition_0_gives_no_line_and_its_bases_block`, `a_count_line_rounds_away_from_0_and_never_past_its_value`, `a_lines_own_text_shows_its_scaled_number` (a `mul`'s, a count's, a value read at `times` 0 and one two amounts read), `condition_round_trips_refuses_out_of_range_and_parts_stacks`. In `tests/inventory.rs`: `set_item_condition_wears_the_item_again_in_its_place_unheard` (serial and index kept; no event, cue or handler), `set_item_condition_refuses_an_empty_place_and_a_nan`, `a_worn_rate_line_settles_at_the_change_of_condition`, `a_worn_items_lines_keep_their_places_through_a_change_and_a_restore` (an `override` on a stat, a factor and a floor, each under a later source's; scoped lines on two stats and two tags among another source's and one counted `per` a primary; two items' skill lines), `a_dead_wearers_item_is_worn_again_and_kept_through_a_restore`. In `tests/build_explain.rs`: `explain_item_shows_a_condition_below_1_beside_the_scaled_lines`. In the umbrella's `tests/items.rs`: `a_worn_down_items_tooltip_shows_its_condition`.
  2. The field and its reads; the scaled `build` and `local_term`, `built` passing the condition; `COUNT_STATS`' names crate-visible; the re-wear factored from `rebuild_worn`'s loop, each line back in its place in `Stats`, `Resist` and `Abilities`, a dead wearer's status put back too, and called by `set_item_condition`; `ItemExplain.condition`; the binding, its rustdoc line and the fixture tooltip's label (§2.3).
  3. The census: 439 to 440, `condition` named in its message.
  4. Recipes. `arpg`: `the_worn_wand_weakens_with_its_condition_and_saves`: `rare_wand` worn by the `exile` at 0.5: the four reads `wand_reads` takes and its texts with each line at half, its block the base's own, since none of its lines is local; the same after a save round trip; the bare reads at 0. A `honed` wand's block at 0.5: 2–3.5 cold beside the base's 3–7 fire. `rpg`: `a_charm_wears_down_to_nothing_and_is_mended`: the `satchel_warden`'s magic charm worn at 1, 0.5, 0 and 1 again, its implicit `+8 pickup_radius` and its `+7% move_speed` reading 8 and 7, 4 and 3.5, none, then 8 and 7.
  5. `docs/getting-started.md`: condition, what stands at 0, who lowers it; `docs/known-issues.md:40`: a change of condition reads `status_strength` again too.
- **Done-when:** `KIT each_kind_of_line_scales_by_its_items_condition an_item_at_condition_0_gives_no_line_and_its_bases_block a_count_line_rounds_away_from_0_and_never_past_its_value a_lines_own_text_shows_its_scaled_number condition_round_trips_refuses_out_of_range_and_parts_stacks set_item_condition_wears_the_item_again_in_its_place_unheard set_item_condition_refuses_an_empty_place_and_a_nan a_worn_rate_line_settles_at_the_change_of_condition a_worn_items_lines_keep_their_places_through_a_change_and_a_restore a_dead_wearers_item_is_worn_again_and_kept_through_a_restore explain_item_shows_a_condition_below_1_beside_the_scaled_lines` → `11 passed`; `REC a_worn_down_items_tooltip_shows_its_condition` → `1 passed`; `REC kit_recipes::arpg::the_worn_wand_weakens_with_its_condition_and_saves kit_recipes::rpg::a_charm_wears_down_to_nothing_and_is_mended` → `2 passed`; DC on the two; `GRD tests::guards::guards_items tests::guards::guards_fray` → `2 passed`, GC with no pin moved (every item there is at 1).
- **Commit:** `feat(kit): an item's condition scales its lines`.
- **Moves:** the census's 439 to 440; after a restore, a worn item's lines in their saved places and a dead wearer's kept (no pin holds either); the recipes' digest lines; both `api/` files.

### Step 4: An ability's `blocked_by`

- **Files:** as listed for Step 4.
- **Change:**
  1. Tests first. In `tests/ability.rs`: `a_carried_tag_blocks_a_use_before_its_cooldown_and_spends_nothing` (and lifts with the tag), `a_burst_already_begun_runs_on_under_a_block`, `a_charge_released_under_a_block_is_dropped`, `a_block_reads_a_sim_bands_tag_at_the_hour_of_the_use`, `blocked_by_round_trips_and_its_tags_are_declared`, `an_ability_keeps_its_size_with_a_block`. In `tests/cues.rs`: `a_blocked_use_cues_its_reason`.
  2. The list behind the `Arc`, the builder, accessor, form, check and description; the gate in `try_use`; `Used::Blocked`; the reason's code, `ReasonDef`, texts and rustdoc (§2.4).
  3. Recipes. `arpg`: a new ability `piston_blow` (a mana cost, `blocked_by: ["status.overheated"]`, its payload `overheated` on its user) and effect `overheated` (two seconds, granting the tag) in `an_overheated_arm_locks_its_blow_and_spares_the_mana`: the second use refused `Blocked` with the mana whole, the third used once the heat is gone. `shooter`: `blocked_by: ["status.jammed"]` on `pulse_carbine` in `a_jammed_carbine_refuses_its_trigger_until_it_clears`: `jammed` applied, the held trigger fires nothing and keeps its 24 charges, then fires.
  4. `docs/getting-started.md`: the field and its reason in the abilities' paragraph.
- **Done-when:** `KIT a_carried_tag_blocks_a_use_before_its_cooldown_and_spends_nothing a_burst_already_begun_runs_on_under_a_block a_charge_released_under_a_block_is_dropped a_block_reads_a_sim_bands_tag_at_the_hour_of_the_use blocked_by_round_trips_and_its_tags_are_declared an_ability_keeps_its_size_with_a_block a_blocked_use_cues_its_reason` → `7 passed`; `REC kit_recipes::arpg::an_overheated_arm_locks_its_blow_and_spares_the_mana kit_recipes::shooter::a_jammed_carbine_refuses_its_trigger_until_it_clears` → `2 passed`; DC on the two; `GRD tests::guards::guards_volleys tests::guards::guards_horde tests::guards::guards_fray tests::guards::guards_bullets` → `4 passed`, GC with no pin moved (no bench ability has a block).
- **Commit:** `feat(kit): a tag on its user blocks an ability, with its reason`.
- **Moves:** the recipes' digest lines; both `api/` files.

### Step 5: The struck site

- **Files:** as listed for Step 5.
- **Change:**
  1. Tests first, in `tests/sim_body.rs`: `a_struck_part_names_its_site_given_or_drawn`, `a_hits_record_names_the_site_its_parts_carry` (its listing too), `a_hit_on_no_body_periodic_or_all_immune_names_no_site_of_its_own` (the last two name one their request gave), `naming_the_site_moves_no_draw` (the kit's stream after a hit equal with and without a `KitExplain`, one draw past the same hit on a target with no body, and level with that one in a World with no `DamagedPart` queue).
  2. `DamagedPart::site`; `HitRecord.site` and its listing; the record kept after the draw; the two claims (§2.5).
  3. Recipes. `arpg`: a new plan `trunk` (`arm.left`, `arm.right`, `torso`), a prefab `dockhand` (health, hurtbox, body, `body.flesh`) and a hitter `ember_brand` (a fire hitbox with `hit_site` `arm.left`) in `a_brand_names_the_arm_it_struck`: the part and the record name `arm.left`, and with the hitter's `HitSite` removed both name one site of the plan. `rpg`: `a_snares_cut_sits_where_its_hit_landed`: the `bramble_snare`'s hit on a `pilgrim` names `arm.left`, and an unsited thorn hit names the site its `snare_cut` sits at.
  4. `docs/getting-started.md`: the site in the health paragraph.
- **Done-when:** `KIT a_struck_part_names_its_site_given_or_drawn a_hits_record_names_the_site_its_parts_carry a_hit_on_no_body_periodic_or_all_immune_names_no_site_of_its_own naming_the_site_moves_no_draw` → `4 passed`; `rg -q 'size_of::<DamagedPart>\(\), 56' crates/tungsten-kit/src/tests/sim_body.rs` → exit 0; `REC kit_recipes::arpg::a_brand_names_the_arm_it_struck kit_recipes::rpg::a_snares_cut_sits_where_its_hit_landed kit_recipes::coverage` → exit 0, the two recipes `ok`; DC on the two; `GRD tests::guards::guards_fray tests::guards::guards_volleys tests::guards::guards_bullets tests::guards::guards_saves tests::guards::guards_spread tests::guards::guards_perception` → `6 passed`, GC with no pin moved (no bench has a body or a `KitExplain`).
- **Commit:** `feat(kit): a hit names the site it struck`.
- **Moves:** `body`'s and `hit_site`'s claims; the recipes' digest lines; both `api/` files.

### Step 6: A slot's site

- **Files:** as listed for Step 6.
- **Change:**
  1. Tests first. In `tests/chemistry.rs`: `a_sited_items_grant_joins_rule_matching_at_its_site_alone` (its own site, another site, an unsited entry, the slot emptied), `a_rule_naming_the_grant_under_none_passes_the_bare_site_alone`. In `tests/inventory.rs`: `a_sited_slots_grant_stays_off_its_wearer`, `a_wearer_without_the_site_takes_the_grant_whole`, `a_move_between_worn_slots_puts_each_grant_where_its_slot_says` (between a sited slot and an unsited one, and one whose site the plan lacks, each way; serials and places kept, nothing heard), `a_dead_wearers_worn_swap_moves_its_grants_too` (its statuses and skill lines kept), `a_plan_reloaded_under_a_worn_item_moves_its_grant_at_the_next_wear` (gaining the site and losing it, no tag left once taken off), `a_restore_keeps_a_sited_grant_at_its_site`, `a_slot_round_trips_as_its_kind_or_with_its_site`, `a_slot_refuses_a_bad_site_and_one_no_plan_has`.
  2. The slot's two scene forms, its saved `site`, `with_slot_at`, `WornSlot::site`, the load's check and the description's text; the grant's place in wearing, moving and rebuilding; the joined read in `react` through one crate-private function of `items/inventory.rs` (§2.6).
  3. Recipes. `arpg`: a prefab `grafted_dockhand` (the `dockhand` with a slot `arm_left` at `arm.left` and a `brass_arm` in its bag) and an effect `seared` in `fire_heats_the_brass_arm_and_sears_the_flesh_one`: two rules put in at run time (A24), `elemental.fire` on `body.metal` applying `overheated`, on `body.flesh` without `body.metal` applying `seared`; the brand on the brass arm heats it, on the torso sears it, on the arm with the graft taken off sears it, each status at the site the hit names. `rpg`: a base `brass_hand` granting `body.metal`, a prefab `grafted_pilgrim` and `"none": ["body.metal"]` on `snare_cuts_flesh` in `a_brass_hand_takes_no_cut_where_a_bare_one_does`.
  4. `docs/getting-started.md`: a sited slot and the pair of rules.
  5. A guard pin the wider slot moves, rewritten once and attributed.
- **Done-when:** `KIT a_sited_items_grant_joins_rule_matching_at_its_site_alone a_rule_naming_the_grant_under_none_passes_the_bare_site_alone a_sited_slots_grant_stays_off_its_wearer a_wearer_without_the_site_takes_the_grant_whole a_move_between_worn_slots_puts_each_grant_where_its_slot_says a_dead_wearers_worn_swap_moves_its_grants_too a_plan_reloaded_under_a_worn_item_moves_its_grant_at_the_next_wear a_restore_keeps_a_sited_grant_at_its_site a_slot_round_trips_as_its_kind_or_with_its_site a_slot_refuses_a_bad_site_and_one_no_plan_has` → `10 passed`; `REC kit_recipes::arpg::fire_heats_the_brass_arm_and_sears_the_flesh_one kit_recipes::rpg::a_brass_hand_takes_no_cut_where_a_bare_one_does kit_recipes::rpg::a_linen_wrap_used_on_a_companions_arm_eases_its_cut` → `3 passed`; DC on the two new ones; `rg -q '"interactions"' crates/tungsten/tests/fixtures/kit/arpg/manifest.json; test $? -eq 1`; `GRD tests::guards::guards_items tests::guards::guards_fray tests::guards::guards_spread tests::guards::guards_perception` → `4 passed`, GC's byte check, the pins moved among `items` and `fray`.
- **Commit:** `feat(kit): a worn slot's site gives its item's tags to rules there`.
- **Moves:** `allocated_bytes` in the two listed guards; the recipes' digest lines; both `api/` files.

### Step 7: Close

- **Files:** as listed for Step 7.
- **Change:**
  1. The decision under the tungsten-decision skill, in a commit of its own: `D-35[5]`, the six contracts of §2, amending `D-317` (item data, condition, what a re-wear and a restore keep, a sited slot, version 2), `D-332` (carried tags, the pool, `explain_item`'s condition), `D-244` (`blocked_by`), `D-319` (the struck site) and `D-241` (a sited entry's joined tags), each old entry's marker line and the index rows in the same change.
  2. The roadmap: Step 8's plan line to `body-kit`, landed, with its date; the evidence row; forced-change rows 38 to 43, one an item, each with its commit; the Now line to Step 8a's plan (`dark`), which the amendment of 2026-12-22 put before Step 9.
  3. The checks and the demo; follow-ups to known issues or Later; this plan deleted.
- **Done-when:** `cargo fmt --all -- --check`, `just check`, `just repo-check` and `just ctx` → exit 0; `just smoke` → exit 0, four of four examples (the demo: the kit's change under every game, Sexton's among them); `REC kit_recipes` → exit 0, the twelve new recipes `ok` in its output; `git diff --quiet ce0fdeb3 -- examples/04_sexton crates/tungsten-core crates/tungsten-render templates tools` → exit 0; `rg -q 'plans/sexton/body-kit' ROADMAP.md docs crates examples; test $? -eq 1`; `rg -q 'body-kit' crates examples; test $? -eq 1`.
- **Commit:** `docs(decisions): …` for the decision, then `docs: close body-kit, sexton step 8 landed`.
- **Ends with:** the commits, the evidence, what the owner should try (the new recipes and the calls Step 9 will make), the next prompt (Step 8a's, the roadmap's §2.7 shape).

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Whether `roll_item`'s `carried` may name the subject's own tags | No: a list. Step 9 renders a graft in Rust from its donor's traits; a form that reads the subject waits for a use |
| Q2 | Whether `affix_pool` takes what a roll has already drawn | No: the first draw's pool. A game that simulates later draws rolls many items |
| Q3 | Whether a line that costs its wearer (`-5% move_speed`) scales too | Yes, every line: one rule, and a broken graft is inert both ways |
| Q4 | Whether a base's block, grants, handlers and `use` list answer to condition | No: a broken brass arm is still brass. A game that wants it inert takes it off, or gates a line by `while` |
| Q5 | Who lowers a condition | The game, on its event or its hour. A kit system that wears items by time waits for a second game's need |
| Q6 | What an unsited stimulus sees of a sited graft | Nothing: the wearer's own tags. No form for tags a sited item puts on its whole wearer; a game that wants one puts it on the wearer |
| Q7 | A held trigger under a lock cues its refusal each step | As `not_ready` does today: a rule's `reason`, `min_interval` or `cap` thins it |
| Q8 | Fixture and test names the run finds wrong for what they hold | Kept as written; a rename is a plan edit in the step's commit, quoted in its evidence row |
| Q9 | A decision for the six contracts | One, `D-35[5]`, at the close: a saved form moves and Step 9 builds on each |

## 5. Invariants

- **May move:** the new recipes' digest lines (added, none removed); `api/tungsten-kit.txt` and `api/tungsten-kit-components.txt` (each step); `inventory`, `ground_item` and `hauling`'s saved version, 1 to 2, and `Item`'s size, 120 to 128 (Step 2); `allocated_bytes` alone, upward by whole 8s, in `items`, `loot`, `fray`, `sim-work`, `pit` and `play` (Step 2) and `items` and `fray` (Step 6); the census's 439 to 440 (Step 3); the claims of `body` and `hit_site` (Step 5); after a restore, a worn item's lines in the saved order and a dead wearer's kept (Step 3; no pin holds either). Each new value is in its step's evidence row.
- **Must not move:** every existing line of the kit's `digests.txt` and all of 02's; every other counter of every guard; `KIT_RECIPES_HASH` and `SIM_RECIPES_HASH`; `CueAction` and `DamagedPart` at 56 bytes and `Ability`'s size; the counts of components (81), kinds (36) and shapes (237), `KIT_EVENTS` (32) and `KIT_TAGS`; the physics hashes and the goldens; `examples/04_sexton`, `crates/tungsten-core`, `crates/tungsten-render`, `templates` and `tools`.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and continue with steps that don't depend on it (3 needs 2; 6 needs 5, and Step 3's re-wear, which goes to it with `damage/{effects,defense}.rs`, `foundation/stats.rs`, `intent/ability.rs` and its tests when 3 was skipped; a skipped step's fixture goes to the first step that uses it; the close names what it lacks).
- An existing recipe's digest line or a must-not-move pin moves: the step stops; the move is a behaviour change this plan did not name.
- An item proves larger than its row's size (S to M, M to L), or needs a core or template change: the step stops with the finding, Step 9 runs on the row's fallback in the game's Rust and the forced-change log records it (the roadmap's §6).
- A forced pin outside the step's files (a census count, a pinned list) is admitted with its reason; functional code outside the list stops the step.

## 7. Critique

**Round 1.** gpt-6.3-astra through Codex at xhigh, `--repo`, frugal (output cap 2000, a focus file naming six risks and three settled points, asking at most 14 commands; it ran 14), 2026-12-22, read at `ce0fdeb3` with the working tree. Seven findings, all right, all applied; checking 1.1 found the restore doing the same today. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 196.7 s, tokens in 683789 (cached 627985), out 7034 (reasoning 2220), commands 14, output 111.8 KB (largest 11.8 KB), usage 5h 0% → 6%, week 10% → 11%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. A re-wear adds an item's lines last, so a change of condition can make its `override` win over a later one | `foundation/stats.rs:1191-1204`, `:1902`; `damage/defense.rs:303-322`; `damage/effects.rs:5407`, `:5421-5424`; `items/inventory.rs:903-918` | Right, and a restore does it today | §2.3 keeps each line's place, in the restore too; A28; four files join Step 3, with `a_worn_items_lines_keep_their_places_through_a_change_and_a_restore` |
| 1.2 | High. Two sited slots never wore again, yet a site the wearer's plan lacks puts the grant on the whole wearer, so a move from it left the grant there | `sim/body.rs:348-361`; `items/inventory.rs:686-714` | Right | §2.6: a move where either slot has a site wears both again; Step 6's `a_move_between_worn_slots_puts_each_grant_where_its_slot_says` |
| 1.3 | Medium. A plan reloaded under a worn item leaves its grant where the old plan put it, which the plan did not define | `sim/body.rs:348-361`; `damage/effects.rs:5021-5048`; `crates/tungsten/src/asset_loader/prefab.rs:63-66` | Right | §2.6 treats it as a reloaded base's lines: nothing moves until the next wear, move or restore, and a take-off gives back what its wear granted; Step 6's `a_plan_reloaded_under_a_worn_item_moves_its_grant_at_the_next_wear` |
| 1.4 | Medium. A quiet move on a wearer that refuses a status takes both off and puts neither on, but for its skill lines | `damage/effects.rs:5213-5219`; `items/inventory.rs:846-856` | Right; only a dead or despawning wearer refuses an item's status | §2.6 had such a wearer's slots swap as today, until 2.2 |
| 1.5 | Medium. A text's scaled number is divided by `times`, which may be 0 | `items/base.rs:56-63`, `:83-88`, `:855-861` | Right | §2.3 shows such a value × `c` and says which of two amounts counts; both cases in `a_lines_own_text_shows_its_scaled_number` |
| 1.6 | Medium. `rare_wand` has no local line, so its block does not move at 0.5, and the charm has two lines, not one | `REC/arpg.rs:544-556`, `:257-268`; `REC/rpg.rs:1581-1584` | Right | Step 3's recipes: a `honed` wand for the block, and both of the charm's lines |
| 1.7 | Low. The site's draw also waits on the `DamagedPart` queue, and an all-immune hit keeps its record before it; no test covered either | `damage/pipeline.rs:2097-2101`, `:2125-2134` | Right | §2.5 says both; both cases in Step 5's tests |

**Round 2**, the last. The same critic at xhigh, `--repo`, frugal (output cap 2000, a focus file naming round 1's changes, none rejected, and the parts it reached least, asking at most 10 commands; it ran 10), 2026-12-22, on this plan without §7 and the log. Five findings, all right, all applied; no third round. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 191.2 s, tokens in 436791 (cached 393808), out 6376 (reasoning 2967), commands 10, output 59.1 KB (largest 7.3 KB), usage 5h 6% → 10%, week 11% → 12%`.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High. The pool was empty for any unique rarity, yet a roll with no unique to draw rolls its `fallback`'s affixes | `build/itemgen.rs:209-236`; `tests/build_itemgen.rs:475-482` | Right | §2.1 reads the rarity as the roll does; A3; Step 1's `affix_pool_follows_a_unique_rarity_to_its_fallback` |
| 2.2 | Medium. A dead wearer's swap, kept as today, leaves both grants where they were, and chemistry still reads its tags | `items/inventory.rs:686-714`; `chemistry/mod.rs:192-193`, `:735-741` | Right; checking it found that a restore strips a dead wearer's worn items (A29) | §2.3: a status put back in its place is not refused, so the dead need no rule of their own; Step 3's `a_dead_wearers_item_is_worn_again_and_kept_through_a_restore`, Step 6's `a_dead_wearers_worn_swap_moves_its_grants_too` |
| 2.3 | Medium. Step 6 also stands on Step 3's re-wear, which the stop conditions did not say | `items/inventory.rs:903-918`; §6 | Right | The digest and §6: the re-wear goes to Step 6, its files and tests with it, when Step 3 was skipped |
| 2.4 | Medium. Carried tags may change a rolled name, whose words are drawn after the affixes | `build/itemgen.rs:246-264`; `FX/arpg/data/rarities/rare.json:6` | Right | A3 and §2.1 say so; Step 1's seed test leaves a rare's words free |
| 2.5 | Low. The test of kept places covered no list that several stats or tags share, where a removal shifts what follows | `foundation/stats.rs:1348-1353`; `damage/defense.rs:394-404` | Right | Step 3's test gains scoped lines on two stats and two tags and a line counted `per` a primary |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-22 | Done | Red first: `cargo test --locked -p tungsten-kit --lib --no-run` → exit 101, 28 errors, among them ``cannot find function `affix_pool` ``, ``no method named `with_carried` found for struct `itemgen::ItemRoll` `` and ``no method named `with_item_carried` found for struct `cues::CueAction` ``. `KIT` on the eight → `ok. 8 passed; 0 failed; 0 ignored; 0 measured; 2334 filtered out`. `REC` on the two → `ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1515 filtered out`; its first run failed (`1 passed; 1 failed`, `seed 0: RolledAffix { id: "frenzied", tier: 1, values: [26.0] }`) on the recipe's own assertion, which held a second affix to the ones drawn before it: it now checks each against the pool. Over 4,000 seeds `frenzied` comes first in 0.5927 (the pool says 0.6000) and `frost_laced` in 0.4073 (0.4000); the affixes on the hoarder's 12 charms, at each `dt`: 4 `fine`, 6 `hardy`, 5 `sturdy`. DC → exit 0, 0, 0; added `arpg::a_brass_arm_rolls_what_its_donor_carried#0 35f36a2fa8ec85bb`, `rpg::a_bramble_hoarders_charms_may_be_hardy#0 ef871d49ff29e8a9` and `#1 8762f2da9dec32b4`. `GRD guards_loot` → `ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out`; GC → exit 0, no pin moved; EV-99 absent → exit 0. `cargo fmt --all -- --check`, `just repo-check`, `just api`, `just api-check` → exit 0. `just check` ran as its parts side by side (here and in later steps, for time): fmt, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo nextest run --workspace --locked` (`7432 tests run: 7432 passed (3 slow), 73 skipped`) and the doc tests → each exit 0. `/code-review medium`: its first run, given no target, read the whole branch and found nothing in the step, only the follow-up below; its second, on the step's diff, found nothing. My own reading before it found a plain rarity given a pool where its roll draws nothing: fixed, with a case in `affix_pool_needs_…`. One test beyond the plan's list: `a_carried_name_that_is_no_tag_panics` | `build/itemgen.rs`, `react/cues.rs`, `REC/{arpg,rpg}.rs`, `FX/{arpg,rpg}/`, `FX/digests.txt`, `api/` |
| 2 | 2026-12-22 | Skipped | Stopped by §5 and §6's second condition: a guard moved that the plan holds still. `just check`'s `cargo nextest run --workspace --locked` → exit 100, `7442 tests run: 7440 passed (3 slow), 2 failed, 73 skipped`: `guards_areas` (`allocations: 23049 -> 23063`, `allocated_bytes: 3306010 -> 3308026`) and `guards_sim_catchup` (`allocations: 2499237 -> 2499297`, `allocated_bytes: 160399740 -> 160408380`). Each rise is one allocation of 144 bytes: §2.2's version 2 needs a step from version 1, core holds a step as a one-entry `BTreeMap<u32, MigrationStep>`, and every area restore clones the save registry whole (`crates/tungsten-core/src/save/registry.rs:406-412`, `save/world.rs:1893-1897`); a debugger's trace of `areas` counts 14 such in the registry's `clone`, one a restore. No file of the step avoids it: core takes a step no other way, and §5 holds core still. Nor could the pins be rewritten: the byte check allows a rise in `allocated_bytes` alone. Read before the stop, on the whole step: `KIT` on the eight → `ok. 8 passed; 0 failed`; `REC` on the two → `ok. 2 passed; 0 failed`; DC → exit 0, 0, 0; `GRD` on the four → `ok. 4 passed; 0 failed` once `items` (+184) and `sim-work` (+960) were rewritten; 01's guards, fmt, clippy, the doc tests, `just repo-check`, `just api-check` → exit 0. Its 17 files are restored. The finished step is kept, git-ignored, as `perf-runs/body-kit/step-2.patch` (`git apply --check` → exit 0 at `532b9d17`); it lands once the owner admits the two pins' rise, or core shares its steps between clones | none |
| 3 | 2026-12-22 | Skipped | Needs Step 2, whose box holds both fields. Its tests and recipes are drafts, never run: `perf-runs/body-kit/step-3-drafts/`. Its re-wear, with those files and tests, goes to Step 6 (§6) | none |
| 4 | 2026-12-22 | Done | Red first: `cargo test --locked -p tungsten-kit --lib --no-run` → exit 101, 18 errors (one the test's own, a method the World lacks), among them ``no method named `with_blocked_by` found for struct `ability::Ability` in the current scope``, ``no variant, associated function, or constant named `Blocked` found for enum `ability::Used` in the current scope`` and ``cannot find type `AbilityShared` in this scope``. `KIT` on the seven → `ok. 7 passed; 0 failed; 0 ignored; 0 measured; 2342 filtered out`. `REC` on the two → `ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1517 filtered out`. DC → exit 0, 0, 0; added `arpg::an_overheated_arm_locks_its_blow_and_spares_the_mana#0 cb9d9f8b91abf5e8` and `#1 0817ed2c8c206f5a`, `shooter::a_jammed_carbine_refuses_its_trigger_until_it_clears#0 6435841c96826c78` and `#1 1a93497e0653b82d`. `GRD` on the four: the first version → exit 101, `0 passed; 4 failed`, since its `try_use` no longer cloned the entry's definition and `allocations` fell (`horde` 4944 → 4368, `fray` 8364 → 7860, `volleys` 7679 → 7625, `bullets` 8249 → 8233); the plan holds each counter still, so the clone is back (a follow-up below) → `ok. 4 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out`, and all of 02's → `ok. 48 passed; 0 failed; 1 ignored; 0 measured; 9 filtered out`; GC → exit 0, no pin moved. `just check`'s parts: fmt, clippy, `cargo nextest run --workspace --locked` (`7441 tests run: 7441 passed (3 slow), 73 skipped`) and the doc tests → each exit 0; `just repo-check`, `just api`, `just api-check` → exit 0. `/code-review medium` on the final diff found nothing | `intent/ability.rs`, `react/cues.rs`, `REC/{arpg,shooter}.rs`, `FX/{arpg,shooter}/`, `FX/digests.txt`, `api/` |
| 5 | 2026-12-22 | Done | Red first: `cargo test --locked -p tungsten-kit --lib --no-run` → exit 101, 11 errors, among them ``no method named `site` found for struct `health::DamagedPart` in the current scope`` and ``no field `site` on type `foundation::explain::HitRecord` ``. `KIT` on the four → `ok. 4 passed; 0 failed; 0 ignored; 0 measured; 2349 filtered out`; `DamagedPart` still 56 bytes (the `rg`) → exit 0. `REC` on the two: the first run → exit 101, three errors of the `rpg` recipe's own (a map keyed by `Entity`, which has no order), now a list → `ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1519 filtered out`; with `kit_recipes::coverage` → `ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1515 filtered out`, both `ok`. At each `dt` the brand held to `arm.left` strikes it, loosed it strikes the torso, and the snare and four thorns strike `arm.left`, torso, `arm.right`, torso, torso, each cut at the site its hit names. DC → exit 0, 0, 0; added `arpg::a_brand_names_the_arm_it_struck#0 cde411bd0626e4ed` and `#1 cc39ffbad6c4458a`, `rpg::a_snares_cut_sits_where_its_hit_landed#0 bf5738c622d418c8` and `#1 a1f5b41ab8ea901b`. `GRD` on the six → `ok. 6 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out`, and all of 02's → `ok. 48 passed; 0 failed; 1 ignored; 0 measured; 9 filtered out`; GC → exit 0, no pin moved. `just check`'s parts: fmt, clippy, `cargo nextest run --workspace --locked` (`7447 tests run: 7447 passed (3 slow), 73 skipped`) and the doc tests → each exit 0; `just repo-check`, `just api`, `just api-check` → exit 0. `/code-review medium` found one thing, the two recipes' digest lines missing: it read the file while the recipe job was writing them, and DC's third check has them | `damage/{health,pipeline}.rs`, `foundation/explain.rs`, `sim/body.rs`, `REC/{arpg,rpg}.rs`, `FX/arpg/`, `FX/digests.txt`, `api/` |

## Follow-ups

- Under `render.pixel_snap` (`4a97b8c5`, the look's), a backdrop and a parallax layer may judder by a screen pixel in a slow pan: both are placed from the camera's `position` (`crates/tungsten/src/sprite_extract.rs:470`, `:1074`), where the view draws from its rounded `drawn_position()`. Read, not run; checked at the close, then to `docs/known-issues.md`.
- `try_use` clones its entry's `DataRef<Ability>` at each try (`crates/tungsten-kit/src/intent/ability.rs`, `let ability_ref = entry.ability.clone();`), one allocation for an ID the read does not need: without it `horde` allocates 4368 times for 4944 and `fray` 7860 for 8364. Step 4 left it, since a pin may not move here; a change of its own rewrites the four pins. At the close, to `ROADMAP.md`'s Later.
