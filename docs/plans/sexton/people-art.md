# Assets: the people's library (`sexton` step 13) — in progress

- **status:** in progress
- **goal:** The library [`people.md`](../../../examples/04_sexton/tools/people.md) describes is the game's: about 84,800 pictures of five bodies and the champion, their clothes, limbs, heads and weapons, drawn from the accepted people with nothing redesigned, and the data that puts them together in play as the owner accepted them.
- **non-goals:**
  - The paths of blows, flashes and dust, the champion's own-size ones among them: Step 13b's. The clips of the skills and powers the roadmap's Step 10 gave the Sexton: Step 13c's.
  - Anyone in the town or the Sexton wearing it: Steps 13c, 13d and 15. Until then the game draws what it draws today.
  - A new piece, body, colour or hold. A blow or a shot from a crouch, which nothing asks for yet.
  - The roll of who wears what in the game's data: `kinds.json` comes along as it is (Steps 13d and 15 read it).
- **files to touch:** by step. Each step: this plan.
  - Step 1: `crates/tungsten-core/src/assets/manifest.rs`, `crates/tungsten-core/src/tests/assets/manifest.rs`; `tools/cli/src/placeholder.rs`; `docs/assets.md`; `api/tungsten-core.txt`; `docs/plans/sexton/roadmap.md` (forced-change row 88).
  - Step 2: `crates/tungsten-kit/src/present/pieces.rs`, `crates/tungsten-kit/src/tests/{pieces,describe}.rs`; `crates/tungsten/src/tests/kit_recipes/{arpg,rpg}.rs`; `crates/tungsten/tests/fixtures/kit/{arpg,rpg}/data/{pieces,piece_orders}/*.json`, `crates/tungsten/tests/fixtures/kit/{arpg,rpg}/prefabs/*.json`, `crates/tungsten/tests/fixtures/kit/{arpg,rpg}/manifest.json`, `crates/tungsten/tests/fixtures/kit/digests.txt`; `docs/getting-started.md`; `api/tungsten-kit-components.txt`; `docs/plans/sexton/roadmap.md` (forced-change row 89).
  - Step 3: `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/tools/{families/*.json,outputs.json}` and a builder there that writes its own entries; `examples/04_sexton/tests/game/art_limit.rs`.
  - Steps 4 to 6: `examples/04_sexton/tools/people/**` (new), `examples/04_sexton/tools/{test_people.py (new),test_house.py,people.md,README.md}`; `examples/04_sexton/tests/game/people_cases.json` (new).
  - Steps 7 to 9: `examples/04_sexton/tools/**`, `examples/04_sexton/assets/**`; `examples/04_sexton/tests/game/{main.rs,pieces.rs (new),people_cases.json}`; `examples/04_sexton/AGENTS.md` and `docs/plans/sexton/README.md`, the Original IP line of each.
  - Step 10: `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/known-issues.md` if a follow-up lands there; this plan deleted.
- **ordered steps:** (1) a sheet's anchor, one a frame; (2) a picture's place while another shows; (3) today's art packed by its drawn box; (4) the painter in the tree; (5) the ten clips nobody has seen; (6) what covers what, as places; (7) one body through the game; (8) the library, a family at a time; (9) the owner's round and the locks; (10) the close.
- **done-when:** every step's done-when passes, quoted in the evidence log; the roadmap's Step 13 done-when holds; the game's tests pass and the sheet of sixteen people, put together by the game, stands beside the accepted pictures with the owner's acceptance quoted; this plan is deleted with its citations and `ROADMAP.md`'s Now line is on Step 13b (`foes-art`).

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 13 of [its roadmap](roadmap.md), from its rows SX54 and SX58. Written 2027-01-01 at `38546c3c`. This is the brief; its run is an asset session at max. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

Step 12e's rounds settled the people: five bodies and the Wardens' champion, clothes dyed in play, 15 graft bases, weapons, 21 clips. `people.md` holds the rules, and a machine-local folder holds the 29,088 pictures the owner saw with the 19,000 lines of Python that drew them. What no page showed is not drawn: two thirds of the library, and ten of the clips.

The engine is nearly ready. Step 12d (`D-361`) draws a stack of pieces by data: a picture's place, a point that picks the picture, limbs with poses, a table for what goes under what. Step 13f (`D-362`) holds them at four bytes a texel. Two small gaps come first, one in core and one in the kit (Steps 1 and 2).

Three things are hard. The painter breaks the rule that a picture is the same on every machine (`D-354`, `D-357`). The accepted order of a person's pieces comes from a program, where the engine has one number a picture and a table that only lowers it. And drawing it all takes 2.6 hours, where every check draws every family again. §2 answers each, from probes.

Later steps read the pieces by their IDs: 13b hangs its effects on them, 13c puts grafts and the habit on the Sexton, 13d and 15 dress people.

## 1. Audit

Read at `38546c3c`. `core/` is `crates/tungsten-core/src/`, `kit/` `crates/tungsten-kit/src/`, `umb/` `crates/tungsten/src/`, `cli/` `tools/cli/src/`, `game/` `examples/04_sexton/`, `accepted/` `examples/04_sexton/target/tungsten/mockup/people-pass/accepted/`. The probes ran on copies under `target/`, over the accepted pictures.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | A sheet has one `anchor` for all its frames, where `points`, `boxes` and `place` may be one a frame. The kit puts a picture's anchor on its point and rounds the gap to a whole texel. The accepted pieces hang by points that are not whole texels, each picture by its own. With one whole-texel anchor a sheet, 27.5 % of 799,316 hung pieces on 68,535 random people stand a texel from their accepted place, and 31 % of the pairs on one point part by a texel, a neck from its face among them | `core/assets/manifest.rs:871`, `:707`, `:718`; `kit/present/pieces.rs:708` |
| A2 | A scene file's entity may carry `pieces`, so a review can shoot a dressed person with no prefab. Four accepted people, written as sprites, pieces and a scene, came out of `render --scene` as the painter's own composer puts them together, by eye. The component wants an animation whose name starts with its `frames` | `cli/render.rs:180`; `kit/present/pieces.rs:246`; the probe |
| A3 | Drawn again as it stands, the painter gives 58 of 60 accepted pictures texel for texel. The other two, of `pack` and `habit`, were drawn before a shared file changed: 12 and 16 texels of colour, and 341 normals. With the rule's arithmetic in place of numpy's sines, norms, `exp` and `hypot`: 55 of 60, and 17 colours and 3 normals more, of 104,825 | `accepted/README.md`; the probe |
| A4 | The painter's tracer is its own. With the toolkit's `sdf.trace` in its place 1 picture of 60 is the same, 1,399 colours and 8,152 normals apart of 104,906, and it is no faster | `accepted/code/kit/fast.py`; the probe |
| A5 | The painter is 128 files and 18,937 lines without its debug scripts. 1,191 places break the rule (257 `@`, 193 `hypot`, about 230 `**`, 112 `arctan2`, 104 `sin`, 75 `cos`, 74 `.sum(`, 47 `exp`, 44 `linalg`), with 108 `np.interp` and two random generators beside them | `game/tools/test_toolkit.py:436` |
| A6 | The rule's test reads the scripts of `tools/` alone, and no folder in it. It also finds a family's ramps by each one's first colour, which several of the people's ramps share | `game/tools/test_house.py:75`, `:87` |
| A7 | A picture takes 0.11 s on four workers, so the 84,800 take 2.6 hours. `asset build --check` builds every family of the game anew and takes no names; `asset lock` builds the ones it is given anew | `cli/args.rs:1185`; `cli/generate.rs:69`, `:1407` |
| A8 | A builder runs in the game's folder, may read any file of it, writes its entries as a fragment beside its files, and may own a file anywhere but under `target/`, `tools/families/`, and the two the command writes | `cli/generate.rs:743`; `docs/getting-started.md:93` |
| A9 | `people.order_of` lists a person's pictures from back to front, by some twenty fixed steps and three tables. One place a picture, as the manifest has it, gives 5.8 % of 330,000 people, each in one frame and facing, more than ten texels of plainly another colour (60 or more of 765 apart), mostly a blade put away under a smock, conduits over a sleeve, and a Warden's shoulder plate on the wrong side of their hair or hood. `piece_orders` can't mend that: a row only lowers a picture, and each row that settled one pair broke others, 7.5 % of people wrong at first, 17 % after one round and 81 % after four. What settles it is another place for a picture while one of a few others shows: conduits over a rig, a beard under a mask on someone lying down. With 976 such rows on 546 pictures, 1,803 names in them, and the first that fits, worked out from 197,000 lean men in 45 s, 0.37 % of 390,000 new ones are wrong by the same measure, and 1.2 % have any pair the other way; from 299,000, 1.0 %. Taking the lowest row that fits in place of the first made plate three times worse. The other bodies and the champion go the same way at the numbers tried | `accepted/code/kit/people.py:294`; `kit/present/pieces.rs:221`, `:663`; the probe |
| A10 | A glow by a colour recipe does not fit every sheet: of 27 glowing colours 11 are also painted unlit, and 196 pictures hold one colour both ways | `docs/assets.md`, *Derived maps*; the probe |
| A11 | 301 accepted pictures are wholly clear, where the body hides a layer. A piece without its picture is a warning, once a name | `kit/present/pieces.rs:56-92` |
| A12 | The accepted art has 436 colours. 139 are in `people.md`'s ramps, 52 in `direction.md`'s, 45 in `places.md`'s, and 217 in none of them | `game/tools/{people,direction,places}.md`; the probe |
| A13 | Of today's art nothing asks for `"pack": "drawn"`, though all may but the 45 sprites with insets: 384.0 MiB as it stands, 65.1 once it does. No sprite of the game's is drawn by a material. A lock holds files and no entry, so a locked family's entry may change | `game/tests/game/art_limit.rs`; `cli/lock.rs:1` |
| A14 | A stand-in of 87,264 pictures in 12,462 sheets over today's art packs to 702.9 MiB, its manifest is 5 MB, and a headless test of the game takes 0.41 s in place of 0.07 to 0.13 | the probe |
| A15 | A sheet of a whole piece on a body, its pictures sorted by size and split where more than half of it would be clear, gives 2,035 sheets for the accepted pictures and 87 M texels to read, 52 M of them drawn; split by facing too, 4,158 and 77 M | the probe |
| A16 | The system's `python3` has no numpy; the repository's, `target/py/bin/python3`, has it with Pillow. A builder is called as `python3` | `game/tools/families/lamp.json` |
| A17 | A review page holds an item a sheet: 88 sheets of 1,603 frames took 1.6 s and 65 MB a round | the probe |

## 2. Design

### 2.1 The owner's answers, 2027-01-01

- **All the grafts are drawn here**, with the three looks that are no base yet (`jaw`, `wires`, `conduits`) and the red habit (`habit`, `mantle`, `hood_down`, `habit_hood`). Every Censer's outfit has two iron arms, and what covers what is then worked out once, over everything. Step 13c binds the bases to the pieces and draws its skills' clips alone. The roadmap's Steps 13 and 13c say so since this plan's commit.
- **The art is in the repository**, about 135 MB of PNG, the pictures exactly as accepted with normals at 8 bits a channel. No large-file store.

### 2.2 The painter

`game/tools/people/` takes over the modules of `accepted/code/` that draw: `kit/`'s skeleton, bodies, holds, materials, tracer and composer, `redraw/`'s models, `plateorder.py`, `padfit.py`, `gate.py` and its tables. What made pages, measured or tried something stays behind, and so do the paths and flashes (Step 13b).

- **Arithmetic.** One module, `exact.py`, holds on the toolkit's `vec` every function the rule bars: sine, cosine, angle, exponential, length, product, power, sum and interpolation. A script rewrites the 1,191 places, and its diff is read. The two random generators' numbers are written out. The tracer stays the painter's own (A4).
- **Pictures are judged against the accepted ones.** A picture passes when its outline is the same and at most 1 % of its drawn texels differ in colour and at most 1 % in a normal by more than 4 of 255. One that fails is traced to its cause and mended. One that can't be, since its shared file changed after it was drawn, goes on the owner's sheet, old beside new, and the new one stands unless they say otherwise (Q3).
- **Keys in place of drawing again.** `tools/people/keys/<family>.json` holds, for a sheet, the SHA-256 of what it is drawn from (each module its pieces' code imports, comments left out, the jobs and the split) and that of the PNGs it made. The builder takes a sheet from the game when both hold and draws it otherwise, so a check takes a minute, and a changed sheet is still drift. No family owns the keys or has them as an input. `keys.py` writes them from what the last build drew, so a lock holds the pictures alone, and code that changes and draws the same needs no unlocking. A picture drawn is also kept under `target/tungsten/people/`, by its own key, so a sheet split otherwise draws nothing again. `PEOPLE_FRESH=1` reads neither the keys nor what is kept, and each builder's log, in `target/tungsten/logs/`, ends with how many pictures it drew.
- **What is still drawn on every check:** twelve fixed pictures, one of each kind of layer. `people_body`'s builder draws them first, by one worker and by four, whatever the keys say, and fails where one has not the SHA-256 it should, so `just script-test` and CI, which build the game's families and run none of its scripts' tests, draw them too.
- **PNG.** Pictures go out indexed, normals as RGB, by a writer of the painter's own: the toolkit's writes RGBA alone. The loader reads both.

### 2.3 Names and sheets

| What | Its name |
| --- | --- |
| A body's frame | `p_<body>_<clip>_<facing>_<n>`; the clip `p_<body>_<clip>_<facing>`; a shield-bearer's three west facings `<clip>_west`, in both |
| A piece that goes along with the body | `p_<piece>_<build>_<clip>_<facing>_<n>`, or without the build where all share it |
| A piece on a point | `p_<piece>_<facing>_<turn>`, the build as above; the body's point `<point>_<facing>_<turn>` |
| A limb, and what is in the hand | `p_<piece>_<pose>_<facing>`, the pose the painter's in lower case, its marks spelled out |
| What moves by itself: a censer, a lung, an arc gun, a claw, a storm hammer | its name and `_<n>`, everywhere, since the kit's `loop` asks for a number in every hold. Where the painter has one picture for a hold, as in 385 of those weapons', three names have it, for 11 MiB |
| A `pieces` entry | `people.md`'s name for it, without the `p_` |

- The `p_` keeps them off today's names. The map from the painter's names is one function, tested to be one to one over the whole library.
- A clip that borrows its body (`carry`, `throw`, `talk`, `eat`, `strike`, `shoot` and the blows) lists the lender's frames, so clothes need nothing for it. Its arms come from its rows.
- **A sheet** is a piece on a body, and for a body itself a facing too, so its points stay short lists. Each picture lies in the top-left corner of its cell, with its own anchor (Step 1). A sheet is split where more than half would be clear (A15). The glow is a recipe of the sheet's glowing colours, and a mask of its own where one of them is also painted unlit there (A10).
- A picture with nothing on it is kept as a frame, so a missing name is always a fault.

### 2.4 The data

All of it is written by the builders, none by hand, and nothing in the game's Rust changes.

- **Clips:** the 21 of `people.md`, the two guards, and a light and a heavy blow or the shot for each kind of weapon, in its times: about 1,700 small files, one a clip and facing. The ten new ones' times are Step 5's.
- **Poses:** the composer is asked, and not `compose.plan` alone: before it plans, `order_of` puts away what is held by someone who sits, kneels or lies, readies it for someone who creeps or crouches, and slings a sack, and after it changes the hold for plate (`bake.worn_hold`). One function taken out of `order_of`, `hands_of`, does all of that for both. It is asked for every pair a right and a left hand may hold, empty ones among them, in every state, act, clip and frame, in plate and out of it, and equal rows are joined. What the right arm does hangs on the left hand too: the slug pistol alone is held in both, a blade beside a shield is guarded over the shoulder. So the rows tell cases apart by tags, added to `tags.json`: `arms.ready` and `arms.away`, held having none; `arms.shield` and `arms.pair`, for a shield or another thing in the left hand; and one for plate. Whoever dresses someone sets them, the state as the composer settles it (Steps 13c, 13d and 15); here the tests do.
- **Places:** §2.5. **Dyes** keep `people.md`'s names and numbers, rounded to the engine's 256 steps.
- **A lung's breath** is eight names over four pictures, 280 ms each (Q2).
- `kinds.json`, and the sixteen looks of the owner's sheet, which `roll.js` rolled once, stay in `tools/people/`.

### 2.5 What covers what

The painter's `order_of` is the judge. `places.py` makes what the engine reads from it, by the way A9's probe proved:

1. **People.** About 200,000 a body, half rolled from `kinds.json` and half from everything that may be worn, in every stance, hold and facing. `order_of` puts each together, and each pair of pictures that share three texels is noted, which is under. Fewer leave pairs nobody saw: at 10,000 a body, one new person in twenty in cloth and one in seven in plate had a pair the other way. They are kept as arrays, since as Python's lists they would fill the memory.
2. **Classes.** Pictures that no one person shows two of, and that lie over the same things, share one place: what hangs on a chest however that is bent, an arm in one pose whatever it is made of. So 82,699 pictures are 11,523 classes, and what is learned from one of them holds for all.
3. **The search**, which took the place of one order split at its rings: with these 200,000 people that left one new person in nine with a pair the other way after six rounds. All classes start on the ladder of `order_of`'s own steps. Then each in turn goes where the fewest people have it the wrong way about, and gets a row where that pays: another place while one of a few others shows, by class, by turn or by picture, the first row that fits. A name in a row has a price, and more for each name the game is told for it. Six rounds, and what no longer pays is taken out again.
4. **What it writes:** `places.json`, each picture's place and its rows; one shown under several names, as a lung is, has them under each. It is a source in the tree: no family owns it, every family has it among its inputs, and a unit test fails once its own key is stale, so a clean checkout builds every sheet by it and a change of it builds them all again. The builders put the places in their sheets, and `people_orders` puts the rows in one `piece_orders` entry. The band of a forked beard, which the composer draws a second time over a hood's roll, gets a second name.

It then plays the engine's rule over people rolled by another seed, puts the pictures together both ways, and counts the texels that differ.

The engine is held to the same judge: `people_cases.json` has 200 people, 40 of them lean men in what Step 7 draws, with the list `order_of` gives for each, every picture's name, place on the texels and colour, and the pairs that overlap. Beside them stands what each arm does: the two poses `hands_of` gives in each case §2.4 names. The 200 go into the work first, and a pair of theirs that can't be held is named in the file: the probe held all 200 in one trial and 199 in another. Game tests dress each and compare. Since a picture lies in its cell's corner, the place the engine gives it is that of its drawn box, and the list needs nothing of the sheets.

### 2.6 Families

One a layer, each with its own model files among its inputs, so a change draws one again. The counts are `library.py`'s.

| Family | What it holds | Pictures |
| --- | --- | --- |
| `people_body` | trunks and necks; the clips, points and tags | 1,620 |
| `people_legs` | boots | 1,800 |
| `people_leg_grafts` | `piston`, `stilt`, `braced`, `shin` | 7,200 |
| `people_cloth` | `smock`, `overall`, `apron`, `coat` | 6,420 |
| `people_habit` | the red habit, its mantle and hoods | 1,770 |
| `people_plate` | `plate`, `mail`, `pad` | 4,343 |
| `people_rolled`, `people_sleeves` | upper arms, in rolled and in long sleeves | 6,015 each |
| `people_hands` | bare forearms and hands, cuffs | 11,212 |
| `people_iron`, `_hook`, `_breech`, `_grave`, `_quick` | an arm graft each, either side | 5,606 each |
| `people_head` | faces, eyes, hair, beards, scars, ink, hats, masks, the head's grafts | 1,080 |
| `people_worn` | chest, back and belt, the torso's grafts among them | 2,150 |
| `people_held` | what is in a hand, and the same put away | 1,547 |
| `people_champion` | all that is the champion's own | 5,607 |
| `people_orders` | no picture: the `piece_orders` entry, after all the others | – |

Each has the `palette` of its ramps, `lit` as the other families set it, and one to three scenes: its layer on dressed people, by day and by a lamp. A check that means nothing for a layer, such as the feet of a hat, is off with its reason in `notes`.

### 2.7 The direction's lines

As `people.md`'s *What it changes in `direction.md`* had them, in the commit of the first family that draws from them, which took that section out (Step 7). Beside its 28 ramps come the painter's others (A12), each under the name of its material, in a list of their own, *the people's palette*. Of the leather, the linen and the red wax that `places.md` has too, the people's stay, since their pictures are accepted texel by texel, and `places.md` names them (Q1).

The Original IP line, in both files:

> Original IP: grimdark gothic sci-fi in tone only. No Warhammer 40,000 names, factions, symbols or renamed stand-ins: no machine god, no warp or daemons, no servitors, flagellant cyborgs or penitent walkers, no two-headed eagle or skull in a cog, and no corpse-god on a throne. The Wardens' full plate and a clergy that is part machine are this game's own, at the owner's word, drawn from `tools/people.md` and nobody else's designs. Every horror comes from rendering.

## 3. Steps

Commands run from the repository's root, but for `CLI` and every `PY tools/…`, which run from `examples/04_sexton`. `CLI` is `cargo run --quiet --locked -p tungsten-cli --`; `PY` is the repository's `target/py/bin/python3 -B`, by its full path. Any command that builds a family has `target/py/bin` first on its `PATH`, by its full path too (A16), and goes through `just capped`; `asset build` takes `--jobs 2`, since a builder has four workers of its own. `asset build --check` always builds every family, today's too (A7). A draw over ten minutes runs in the background, a body or a family at a time.

Nothing under `accepted/` is ever written to. The painter's own `bake.py` writes where its `cache/` points, so it runs in `tools/people/` alone.

### Step 1: A sheet's anchor, one a frame

- **Files:** as listed above.
- **Change:** `SheetEntry::anchor` takes what `points` take: `[x, y]` for every frame, or a list, one a frame, `null` or past its end for none. Each resolved frame gets its own; nothing past the manifest changes. A placeholder marks each frame's. `docs/assets.md`'s Sheet row says so, and row 88 joins the forced-change log: SX58, core, this commit.
- **Done-when:** `cargo test --locked -p tungsten-core --lib manifest` → exit 0, with new tests that a list gives each frame its own anchor, `null` and a short list none, and that a wrong shape fails the load naming the field; `cargo test --locked -p tungsten-cli` → exit 0, with one that a placeholder marks each frame's; `just api`, then `just api-check` → exit 0, `SheetEntry::anchor` the one change; `just capped just check` → exit 0, no digest or guard moved; `just smoke` → exit 0; `just repo-check` and `just ctx` → exit 0.
- **Commit:** `feat(assets): a sheet's anchor may be one a frame`
- **Moves:** `api/tungsten-core.txt`.

### Step 2: A picture's place while another shows

- **Files:** as listed above.
- **Change:** A `piece_orders` entry takes `places`, for a picture a list of rows: `{ "places": { "pad_left_up_s": [{ "with": ["mail_left_low_s"], "place": 26100 }] } }`. While one of `with` shows too, the picture stands there in place of its own, up or down, by the first row that fits, a second entry's rows after the first's, by their IDs. A row asks what shows and never where it stands, so no row waits for another. `dress` takes two passes: every entry's `places` first, which set the place and the own place alike, then every entry's `under`, whose `from` is asked of the place so given. `from` is 0 and `under` empty where left out, each by itself. The row is a shape of its own, which `describe.rs` lists among those a map's values name. `docs/getting-started.md`'s line on `piece_orders` says so, and row 89 joins the forced-change log: SX58, kit, this commit.
- **Done-when:** `cargo test --locked -p tungsten-kit --lib` → exit 0, with new tests: a row raises a picture and another lowers it; of two that fit in two entries the first entry's is taken; an `under` of an earlier entry still holds over a row of a later one; a row that carries a picture over `from` puts it under that rule, and one that carries it below takes it out. `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, with one each for the porter (rpg) and the hireling (arpg), a piece on the shoulder that lies under the hat but over it while that arm is raised; `just api`, then `just api-check` → exit 0, the shape `piece_orders` and its new row's the one change; `just capped just check` → exit 0, no digest moved but those of the recipes this step adds or extends; `just repo-check` and `just ctx` → exit 0.
- **Commit:** `feat(kit): a picture stands elsewhere while another shows`
- **Moves:** `api/tungsten-kit-components.txt`; `digests.txt`, the new recipes' lines.

### Step 3: Today's art packed by its drawn box

- **Files:** as listed above.
- **Change:** `"pack": "drawn"` on every sprite and sheet of the game's manifest but the 45 with insets, in the family file or the builder that writes the entry. `art_limit` weighs the art once, as the manifest packs it, and a new test names any sprite packed whole that has no insets.
- **Done-when:** `cargo test --locked -p example-04-sexton --test game art_limit` → exit 0, its total about 65 MiB, quoted; `CLI asset build --check` → exit 0, every locked family unchanged; `CLI check` → exit 0; four stills before and after (the square by day and by lamplight, the notebook, the body's page) compared by a script: at most 500 pixels apart in one, none by more than 8 of 255, which is rounding, quoted.
- **Commit:** `perf(sexton): pack today's art by its drawn box`
- **Moves:** what the art takes, 384.0 to about 65 MiB; the pages' count and sizes.

### Step 4: The painter in the tree

- **Files:** `examples/04_sexton/tools/people/**`, `examples/04_sexton/tools/{test_people.py,test_house.py,README.md}`.
- **Change:** §2.2, in this order: the modules copied and made to run from the game's folder with the game's toolkit; 60 pictures drawn as they come, as the probe did; `exact.py` and the rewrite; the names (§2.3); the keys, `keys.py` and the writer. `test_house.py` reads `tools/people/**` too. `tools/README.md` gains the folder.
- **Done-when:**
  - `PY -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → exit 0, none skipped, with tests that no file of `tools/people/` breaks the rule, that the names map one to one, that the twelve pictures have their SHA-256 by one worker and by four, that a key changes with a module's code, a job or a PNG and not with a comment, and that every key in the tree is current.
  - `PY tools/people/redraw.py target/tungsten/mockup/people-pass/accepted`, a body at a time → exit 0: every accepted picture but the paths and flashes drawn again, how many are the same, within the line and past it, each past it named with its cause.
- **Commit:** `feat(sexton): bring the people's painter into the tree`
- **Moves:** none.

### Step 5: The ten clips nobody has seen

- **Files:** `examples/04_sexton/tools/people/**`, `examples/04_sexton/tools/people.md`.
- **Change:** `run`, `throw`, `stoop`, `reach`, `shovel`, `haul`, `eat`, `talk`, `hurt` and `fall` are posed by `people.md`'s clip table: 23 frames of the body and 34 of the arms, on the joints every body shares, with a shovel that digs and a hammer that strikes. Then they are shown: each clip as a loop of one to two seconds at 20 frames a second, on a lean man in a smock and a heavy woman in a coat, in `se` and `n`, with `run`, `hurt` and `fall` on the champion too, put together by the painter. The sheet and its folder are linked, and the owner's notes make the next round. The run does not wait for them: Steps 6 and 7 need no answer, and Step 8 puts the ten clips in last, once they are accepted.
- **Done-when:** `PY tools/people/reach.py` → exit 0: no clip and no hold asks a limb to be longer than it is, on any body; the loops linked; `people.md` has each clip's times, and its *What nobody has seen yet* no longer names them.
- **Commit:** `feat(sexton): pose the people's ten other clips`
- **Moves:** none.

### Step 6: What covers what, as places

- **Files:** `examples/04_sexton/tools/people/**`, `examples/04_sexton/tools/test_people.py`, `examples/04_sexton/tests/game/people_cases.json`.
- **Change:** What is not drawn yet of the lean man and of what all bodies share, about 20,000 pictures, is drawn into the store in the background, some 40 minutes. Then §2.5, over him and over what Step 4 drew of the others. The scripts of A9's probe are kept on this machine, in the repository's `target/people-art/probe/`, with a README that says how they run: `places.py` may start from them, and §2.5 is enough if they are gone. Step 8 does it again over everything, and so does any later change of a picture or a clip: ten minutes or so, not hours.
- **Done-when:** `PY tools/people/places.py --check 50000 --seed 20270101` → exit 0: over the bodies whose pictures are all drawn, here the lean man, and 50,000 people rolled by a seed the work never used, each in one frame, at most one in 100 has more than ten texels of plainly another colour than the painter gives (the probe: one in 270), and of the 200 in `people_cases.json` at most two have a pair the other way, which the file names; quoted with it, how many rows it took and how many of those rolled from `kinds.json` were wrong, the twelve worst linked beside the painter's; the unit tests → exit 0, with one that `places.json` is what its sources make, by its key.
- **Commit:** `feat(sexton): work out what covers what on the people`
- **Moves:** none.

### Step 7: One body through the game

- **Files:** `examples/04_sexton/tools/**`, `examples/04_sexton/assets/**`, `examples/04_sexton/tests/game/{main.rs,pieces.rs}`, `examples/04_sexton/AGENTS.md`, `docs/plans/sexton/README.md`.
- **Change:** everything between a picture and the screen, on the lean man alone before the long draw: `direction.md`, `house.py`, its test and `places.md` (§2.7), the builder `tools/people/build.py`, and every family of §2.6 but `people_champion`, its bodies' list set to him: the 29,000 pictures Step 6 has in the store, so he can wear and hold all there is. `test_house.py` finds a family's ramps by their whole list, and a colour two ramps share is listed once (A6). `people.md` gains *In the game*: the names, the order things are worn in, and the tags whoever dresses someone sets, which Steps 13b to 15 read once this plan is gone. Then `tests/game/pieces.rs`, whose harness calls `register_sprites` once after the load, which by itself registers none:
  - `every_piece_has_its_picture`: for each `pieces` entry, each body that may wear it, and each frame, facing and pose that can show it, the picture the kit would ask for is registered. What can never be is a short table in the test, each line with the sentence of `people.md` that says so: a Warden does not work, shovel or haul; the champion shares nothing.
  - `every_hold_is_the_painters`: in each case of §2.5's list, on each frame, both arms show, each in the pose the list has, and what is in a hand shows with its arm. A row that fits any clip, or one a frame short, fails here where the painter holds otherwise; a second test takes one row out and must be told which arm is gone. Named in it: a sword on someone who sits, a long gun on someone who crouches, a sack carried, and on one walking clip the slug pistol alone, beside another and beside a shield.
  - `people_stack_as_the_painter_stacks_them`: the 200 people of §2.5, dressed on the headless harness: each picture, its place on the texels and its colour as the list says, and each overlapping pair in its order but those the file names. Until Step 8 all of these read the lean man alone, 40 of the 200 in this one, and say what they left out.
- **Done-when:** `CLI asset build` → exit 0, every family of the game since `house.py` is an input of most, then `PY tools/people/keys.py`; `CLI asset build` → exit 0, `nothing to build`; `CLI asset build --check` → exit 0, every locked family unchanged; `CLI check` → exit 0; `cargo test --locked -p example-04-sexton --test game pieces` → exit 0, the four tests `ok`, the last over its 40 people; `PY -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → exit 0, none skipped; `CLI render --scene tools/families/people_body/lean.json --no-ui -o target/tungsten/review/people/lean.png` → exit 0, four people in it beside the painter's own composite, linked.
- **Commit:** `feat(sexton): add the lean man and what he wears`
- **Moves:** the count of pictures and what the art takes, quoted.

### Step 8: The library

- **Files:** `examples/04_sexton/tools/**`, `examples/04_sexton/assets/**`, `examples/04_sexton/tests/game/{pieces.rs,people_cases.json}`.
- **Change:** First everything else is drawn into the store, a body at a time in the background, about an hour, and §2.5 is worked out again over all six bodies. That changes an input of every family, so all are built again with their new places, no picture of them changed, and it is a commit of its own. Then the families of §2.6 in its order, each with its other bodies, and the champion's: built from the store, reviewed and committed by itself. Last come the ten clips of Step 5, once the owner has accepted them, the places made again with them. After each family: `CLI asset review <family>`, its page looked through at 1x and zoomed, and a fresh-context look on its scenes, its findings settled and recorded with `--look`. A fault in a drawing that the accepted one has too is the owner's to change, and goes on the sheet.
- **Done-when:**
  - `PY tools/people/places.py --check 50000 --seed 20270102` → exit 0, Step 6's measure over every body and the champion, before the first family is built and again with the ten clips.
  - After that, and for each family: `CLI asset build` → exit 0; `PY tools/people/keys.py`; `CLI asset build` → exit 0, `nothing to build`. For each family: `CLI asset review <family>` → exit 0; the look recorded → exit 0; its contact sheet and folder linked.
  - After the last one: `CLI asset review` of every `people_*` family with `--reshoot` → exit 0, since a scene is kept while its own family stands, whatever else it shows has changed; each scene that came out otherwise than its last look saw is looked at again in a fresh context, and that is recorded.
  - The owner's acceptance of the ten clips, quoted.
  - `CLI asset build --check` → exit 0, in about the time it took before the library; then `PEOPLE_FRESH=1 CLI asset build --check`, in the background → exit 0: every sheet the same, and the builders' logs add up to every picture of the library drawn again, quoted.
  - `cargo test --locked -p example-04-sexton` → exit 0, `people_stack_as_the_painter_stacks_them` over all 200, no test left out of the coverage, `art_limit`'s total quoted and under 2 GiB; about 540 MiB is expected, and the stand-in, which was larger, took 703.
  - `PY tools/people/redraw.py`, as Step 4, against the sheets the game now has → exit 0, the same counts.
- **Commit:** `feat(sexton): work out what covers what over every body`; one a family, `feat(sexton): add the people's <layer>`; the last `feat(sexton): add the people's library`
- **Moves:** the count of pictures, what the art takes and how long a game test takes, quoted; the repository's size, about 135 MB more.

### Step 9: The owner's round and the locks

- **Files:** `examples/04_sexton/tools/**`; where a note changes a picture, `examples/04_sexton/assets/**` and `examples/04_sexton/tests/game/people_cases.json`.
- **Change:** one sheet for the owner: twelve townsfolk of `kinds.json`, a Warden, the champion, a Censer and a raider, put together by the game from a scene file, by day and by a lamp, each beside the accepted picture of the same person; then a loop of the same sixteen walking; then what Steps 4 and 8 left for them to judge, old beside new. Their notes make the next round, and only the sheets a note touches are drawn again; the places and the cases are made again after each.
- **Done-when:** `CLI render --scene tools/families/people_body/sixteen.json --no-ui -o target/tungsten/review/people/sixteen.png` → exit 0, linked beside the accepted ones with its folder; the owner's acceptance quoted; then, before any lock, Step 8's `places.py --check` and `cargo test --locked -p example-04-sexton --test game pieces` → exit 0, over all 200; `CLI asset lock` with every `people_*` family → exit 0; `CLI asset build --check` → exit 0, and again with a line of code that draws nothing added to a module of `people_head` alone, which is then taken out: its pictures drawn anew, no lock broken; `PATH="$PWD/target/py/bin:$PATH" just capped just sexton-check` → exit 0.
- **Commit:** `feat(sexton): lock the people's library`
- **Moves:** `locks.json`, the new families' lines.

### Step 10: Close

- **Files:** this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/known-issues.md` if needed.
- **Change:** one decision, short: a sheet's anchor one a frame, and a picture's place by what else shows, which amend `D-361`; a family's builder may take a sheet from the tree by its key, and what draws in its place on every check; the library's art is in the repository. The step's evidence row, at most 1,500 characters. Follow-ups to the roadmap's, where *The packing* goes, paid by Step 3, and *What is left of the art's limit* is counted again. This plan and its citations deleted, the probe's folder of Step 6 with them, and `ROADMAP.md`'s Now line on Step 13b.
- **Done-when:** `just capped just check` → exit 0; `just repo-check` and `just ctx` → exit 0; `git diff --check` → exit 0.
- **Commit:** `docs: close people-art, sexton step 13 landed`
- **Ends with:** the commits, the evidence, the sheet to look at and the next prompt.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Which of the two leathers, linens and red waxes stays | The people's: their pictures are accepted texel by texel, and the places' are drawn from Step 14e on |
| Q2 | How a lung breathes, since a piece's `loop` has one time for all its pictures | Four pictures under eight names, 280 ms each: within 90 ms of each accepted step, a third of a MiB more, no change to the kit |
| Q3 | An accepted picture the painter no longer draws the same, its shared file having changed since | The new one stands when its outline is the same; each is on the owner's sheet, old beside new |
| Q4 | The left-hand `breech`, `grave` and `quick`, which nobody in `kinds.json` wears | Drawn: a graft's site is either arm (`people.md`), and the Sexton may have it |
| Q5 | A game test at 0.4 s in place of 0.1, for the longer manifest and, unmeasured, the clips' 1,700 files | Accepted: about 100 s of one core over the suite, ten of the clock here. Past 0.6 s it becomes a follow-up, not a smaller library |
| Q6 | One frame in some 270 may show more than ten texels in the wrong order, where the painter shows none | Accepted: it is a few px of the screen for a tenth of a second. The sixteen of the owner's sheet are among the 200 |

## 5. Invariants

- **May move:** `api/tungsten-core.txt` (Step 1); `api/tungsten-kit-components.txt` and the kit's digests of the recipes Step 2 adds or extends; what the art takes, the pictures' count, the game tests' time and the repository's size (Steps 3, 7, 8); `locks.json`, by lines added (Step 9); today's stills by rounding (Step 3). Each new value goes in the evidence log.
- **Must not move:** the accepted folder, and the look of an accepted picture past §2.2's line; the files of a locked family; every other kit digest, 01's and 02's guard pins, every golden; any other game's pixels; the shell's bytes; the toolkit, here and in the template; the two fixed content lines. No tint, body or piece that is not in `people.md`.

## 6. Stop conditions

- A done-when check fails: as the skill says. Step 3 stops alone. Steps 5 to 9 stand on Step 4, and Steps 7 to 9 on Steps 1, 2 and 6 too, so with one of those skipped the run ends where the next needs it, and says so.
- Step 4: more than 2 % of the accepted pictures past the line once the causes that can be mended are. The painter in the tree is then not the accepted one: show the owner, and wait.
- Steps 6 and 8: still more than one in 100 wrong by Step 6's measure once twice the people have gone in. Name the pairs and stop: the kit's rule is then too small for the order.
- Step 8: the art past 1,024 MiB, or its PNG past 200 MB: stop, and ask the owner what gives.
- The owner turns the clips down twice: the library goes on without those, their rows left out and named as open, and the step closes without them only at the owner's word.
- A build killed for memory: one family at a time and two workers, not a higher cap.

## 7. Critique

Round 1, 2027-01-01, the draft over `38546c3c`, `critique --repo` with a focus file; each finding was checked at the code it cites.

critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 248.9 s, tokens in 1120068 (cached 1052560), out 8483 (reasoning 2258), commands 20, output 199.8 KB (largest 13.5 KB), usage 5h 0% → 7%, week 2% → 3%

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. Step 2 misses the kit's description tests: a shape reached through a map, and `from` and `under` left out only together | `kit/tests/describe.rs:104`, `:258`, `:536` | Right | `describe.rs` joins the files; each of the two has its own default |
| 1.2 | High. A named build always builds, so it never says `nothing to build`; and Step 7 only checks | `cli/generate.rs:1386`, `:1438`, `:1645` | Right | An unnamed build says it, in Steps 7 and 8; Step 7 builds first |
| 1.3 | High. `places.json` has no owner, and no family's output may be another's input | `cli/generate.rs:546`, `:604`; `cli/family.rs:659` | Right that the plan did not say | It is a source in the tree, an input of every family, held by a test of its key (§2.5) |
| 1.4 | High. `PEOPLE_FRESH=1` could take the kept pictures and call them drawn | `cli/generate.rs:879` | Right | It reads neither, and the logs' counts are quoted (§2.2, Step 8) |
| 1.5 | High. The game's harness registers no sprite, so nobody in it can be dressed | `game/tests/game/main.rs:149`; `umb/testing.rs:237` | Right | The tests call `register_sprites` after the load (Step 7) |
| 1.6 | Medium. Rows and `under` in one pass would let a later entry undo an earlier one | `kit/present/pieces.rs:620`, `:680` | Right | Two passes, with a test for each way it could go wrong (Step 2) |
| 1.7 | Medium. The work learns from what is worn, the kit asks what shows | `kit/present/pieces.rs:538`, `:603`, `:666` | Right in the words; the probe learnt from `order_of`'s list, clear pictures in it | §2.5 says what shows, by the game's names, and gives every name of one picture its rows |
| 1.8 | Medium. With the keys a family's file, a change of code alone breaks its lock | `cli/lock.rs:121`; `cli/generate.rs:1852` | Right | No family owns the keys; Step 9 tries such a change on a locked family |
| 1.9 | Medium. A review keeps a scene while its own family stands, whatever else it shows has changed | `cli/review.rs:750`, `:874` | Right | All are shot again after the last family (Step 8) |
| 1.10 | Medium. "Both limbs have a row" passes on a row for any clip, or a list too short | `kit/present/pieces.rs:169`, `:186` | Right | The test compares each pose with the painter's (Step 7) |

Round 2, 2027-01-01, the plan as round 1 left it, without this section and the log; a focus file named round 1's changes. All ten of round 1 had been taken, so none was rejected.

critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 178.9 s, tokens in 629102 (cached 578106), out 5721 (reasoning 1616), commands 14, output 123.7 KB (largest 13 KB), usage 5h 7% → 12%, week 3% → 4%

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | High. New places are a changed input of every family, so a build by name leaves the others stale and `nothing to build` fails | `cli/generate.rs:593`, `:1386`, `:1825` | Right | Step 8 builds them all once after the places, in a commit of its own, and uses unnamed builds throughout |
| 2.2 | High. Step 7 asks for the poses of things and plate it does not build | `kit/present/pieces.rs:641` | Right | Step 7 builds every family but the champion's for the lean man; Step 6 has his pictures in the store |
| 2.3 | High. The composer changes the state and the sack before `plan`, so rows and answers taken from `plan` would agree and both be wrong | `accepted/code/kit/people.py:244`, `:298` | Right | `hands_of`, taken out of `order_of`, gives both; the cases named are in the test (§2.4, Step 7) |
| 2.4 | High. Three weapons have three pictures in some holds and one in others, and a `loop` numbers every hold | `accepted/code/kit/bake.py:156`; `kit/present/pieces.rs:585` | Right | Their still holds have three names each, 385 of them, 11 MiB (§2.3) |
| 2.5 | Medium. The right arm's pose hangs on what the left hand has, and nothing told the rows | `accepted/code/kit/compose.py:55`, `:84` | Right | Pairs are asked for, and two tags tell them apart (§2.4) |
| 2.6 | Medium. "Each arm that shows" passes when a missing row takes an arm away | `kit/present/pieces.rs:579` | Right | Both arms must show, and a test takes a row out (Step 7) |
| 2.7 | Medium. The owner's corrections change the cases, which Step 9 neither lists nor runs | This plan's Steps 6 and 9 | Right | Both, before any lock |
| 2.8 | Medium. `just script-test` builds the game's families and runs none of its scripts' tests, so it would draw nothing | `justfile:99`, `:126` | Right | The builder draws the twelve itself (§2.2) |
| 2.9 | Medium. The last reshoot comes after the looks | `cli/args.rs:243` | Right | What came out otherwise is looked at again (Step 8) |
| 2.10 | Low. `keys.py` is called from the wrong folder | This plan's §3 | Right | `CLI` and `PY tools/…` run from the game's folder, said once |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2027-01-01 | Pass | `cargo test --locked -p tungsten-core --lib manifest` → exit 0, 106 passed, `a_sheets_anchor_is_one_or_one_a_frame` among them (a list, `null`, a short list, a wrong shape by its field's name). `cargo test --locked -p tungsten-cli` → exit 0, 277 and 14 passed, `a_placeholder_sheet_meets_its_expect` now with an anchor a frame. `just api`, then `just api-check` → exit 0, `SheetEntry::anchor` the one line changed. `just check` by its parts, each in a scope of its own: `fmt-check` 0; `lint` 0; `cargo nextest run --workspace --locked` 0, "8022 tests run: 8022 passed (4 slow), 70 skipped"; the doctests 0. No digest or guard moved. `just smoke` → exit 0 (199 s); `just repo-check` and `just ctx` → exit 0; `cargo test --locked -p example-02-bench` → exit 0. `/code-review medium`: no finding | Step 1's, and `tools/cli/src/tests/placeholder.rs`, which the done-when's placeholder test forces |
| 2 | 2027-01-01 | Pass | `cargo test --locked -p tungsten-kit --lib` → exit 0, 2440 passed, 43 ignored: `a_picture_stands_elsewhere_while_another_shows` (up, down, the first entry's row of two that fit) and `an_under_asks_for_the_place_a_row_has_given` (an earlier entry's `under` over a later one's row, a row that carries over `from` and one that carries below). `cargo test --locked -p tungsten --lib kit_recipes` → exit 0, 449 passed, the hireling's spaulder and the porter's pad among them. `just api`, then `just api-check` → exit 0: the shapes `piece_orders` and `piece_place` and the kind's line, nothing else. `just check` by its parts: `fmt-check` 0; `lint` 0; `cargo nextest run --workspace --locked` 0, "8026 tests run: 8026 passed (4 slow), 70 skipped"; the doctests 0. Four new lines in `digests.txt`, none moved. `just repo-check` and `just ctx` → exit 0; `cargo test --locked -p example-02-bench` → exit 0. `/code-review medium`: no finding | Step 2's |
| 3 | 2027-01-01 | Pass | `"pack": "drawn"` on 202 sprites and 33 sheets, each in its family's file, and none on the 45 with insets. `cargo test --locked -p example-04-sexton --test game art_limit` → exit 0, "the art: 65.1 MiB" (384.0 before; four pages, one of them a palette page of 8192 x 653), `a_picture_packs_whole_for_its_insets_alone` among its 3. `CLI asset build` wrote no file and 235 entries; `CLI asset build --check` → exit 0, "no drift: 15 families, 367 files and 330 entries hold", so every locked family is unchanged; `CLI check` → exit 0. Stills before and after, two runs of one build being equal: the square by day 1 pixel apart, by lamplight 42, the notebook 0, the body's page 0, none by more than 1 of 255; 42 frames of `fight.json` 309 apart, by 1. All 390 pictures at 2x: 387 the same to the texel, the other three (420 and 416 texels long) with one row or column a texel over, where the atlas's half-texel inset (known issues, P2) puts a sample exactly between two. The game's suite → exit 0, 296 passed; `just fmt-check`, clippy, `just repo-check` and `just ctx` → exit 0. `/code-review medium`: no finding | Step 3's, and row 89's hash in the roadmap |
| 4 | 2027-01-02 | Pass | `PY -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → exit 0, "Ran 101 tests … OK", none skipped: the rule scan over every file of the painter, 57,406 pictures' names one to one, every hold the composer asks for, the keys, the sheets, and the twelve by one worker and by four (no sheet of these is in the tree yet, so no key either). `PY tools/people/redraw.py …/accepted` → exit 0: 28,977 pictures, 26,170 the same in every byte, 2,288 within the line, 519 past it (1.79 %), 0 not drawn, 0 by the painter's own fault; `target/tungsten/people/redrawn.json` names each with its cause. 496 were kept from before a file of theirs last changed, which the accepted code no longer gives either: the women's boots and leg grafts (169, a mix of two cuts), hands (110), the habit (66), the champion's arms in blows (52), the rest in groups under 20 and mostly one to ten texels. 23 are ties, a rope's strand or a stitch right between two texels, that numpy's own arithmetic settles the other way. **Mended on the way:** two models' parts had another's name (`pk_band` the peaked cap's and the packs', `hb_skull` the halberd's and the habit's), so the habit and the packs were painted by the wrong one (339 past the line, 273 back); the lean man's boots keep the older cut in what he does quietly (`models/boot.py`), 116 back; the champion's mail keeps what it was before the rule for an arm sunk in a stout body, in what he does quietly and low or on guard (`bake.as_it_was`), 117 back. In `walk` 2 and 4 and `sneak` 0 and 1 his near arm is cut away by his hip, as accepted: Step 9's sheet has it beside the mended one. **The composer** against the accepted one: 0 holds asked for and not drawn of 94,804 a body and 118,030 the champion's; of 14,000 people 981 come out otherwise, each the other hand's thing put away where a hold takes both hands; 160 put together whole, 2 apart by one belt piece and one texel. Of 60,825 hung pictures 75 stand within half a thousandth of a texel of a tie, and go the way the game's 32 bits do. `gate.py` on six bodies → exit 0, no picture with half a texel or a colour off its ramps. Sheets for the accepted pictures: 1,043, about 125 MB of PNG for the library. `/code-review medium` found three, all mended: the champion's own slug pistol and shotgun lacked the holds of firing them, `gate.py` fell over on a store half full, and a two-handed weapon beside another thing asked for a picture that is not. The whole test run found a fourth: the painter set the toolkit's `sdf.box` to its own, so a test of the toolkit in the same process drew other bits; it has `cornered` now. `just repo-check` and `git diff --check` → exit 0 | `tools/people/**`, `tools/{test_people.py,test_house.py,README.md}` |
| 5 | 2027-01-02 | Pass; the clips await the owner | `PY tools/people/reach.py` → exit 0: 318 poses on each of five bodies and 313 on the champion, "0 past a limb's length" on all six, the farthest the accepted `M.slam3-` by .507. The sheet, `target/tungsten/mockup/people-pass/clips1/index.html` in the game's folder with its `loops/`: 23 loops and `sheet.png`, 30 of 30 checks in Chromium and in Firefox, by `file://`. `people.md` has each clip's times, and *What nobody has seen yet* names none of them. Every hold the composer asks for is drawn: 0 lacking of 346,622 asked on each body and of 396,406 on the champion. `PY -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → exit 0, "Ran 101 tests … OK", none skipped. `redraw.py` again → exit 0, Step 4's counts to a picture: no accepted one has changed. `order.json` 2,169 → 2,318 entries and `over.json` 1,625 → 1,995 and 1,745 → 2,183, none of the old ones changed. `/code-review medium`: five findings, all right and mended: a hand held out from a weapon at the ready was not seen (`reach` and `talk` have it low now); a pole put away went into the ground in `stoop` and `fall`, and a scabbard at the hip in `fall` (lifts by frame, and on the seat what hung at the hip lies beside them); a claw vanished in busy hands, where it is worn (`throw`, `stoop`, `reach` and `eat` have it, 315 pictures more); the habit's sign was drawn on someone fallen; the lantern hung on through a fall. With it go two changes that Step 6 needs: the rings of a forked beard over a hood are a picture of their own (`bound_hung`), and what of a beard hangs over a hood is clear from behind, so nobody has one picture twice | Step 5's, and `tools/README.md` and `tools/test_people.py`, which the new clips force: the count, and the holds asked for |
| 6 | 2027-01-02 | Pass | `PY tools/people/places.py --check 50000 --seed 20270101` → exit 0, over all six bodies, whose pictures are all drawn by now and not the lean man's alone: with more than ten texels of plainly another colour, 252 of 50,000 lean men (0.50 %), 279 lean women (0.56 %), 293 heavy men (0.59 %), 310 heavy women (0.62 %), 275 gaunt (0.55 %) and 113 champions (0.23 %); of the half rolled from `kinds.json` 26, 24, 15, 21, 7 and 5 of 25,000. It took 2,447 rows for 1,296 of 11,523 classes, which the game is told as 13,240 rows for 9,404 pictures. Of the 200 cases one has a pair the other way, named in `people_cases.json` (54, the gaunt body's: a pad under a face in a coil). The twelve worst, 1,359 texels to 629, beside the painter's: `target/tungsten/review/people/places.png` in the game's folder, each a shield, an organ or a great book on a back with a cape or a hood. **The method is not §2.5's of before**: one order split at its rings left 11.2 % of new people in cloth, and more in plate, with a pair the other way after six rounds, so pictures stand by classes and each row has a price. An error weighed by its area was tried and is no better (0.62 % for 0.54 % over 300,000 people, as many texels wrong in all). The same places again, to the byte, from a second run of eight minutes. `PY -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → exit 0, "Ran 110 tests … OK", none skipped, `places.json` and `people_cases.json` held to their sources by their keys; `test_people` on CI's Python 3.12 and numpy 1.26 → exit 0, 25 tests. 3,000 people of each body dressed by the kit's rules, written once more in `dress.py`: 0 otherwise than the painter's. With it go three mends: an arm in a fall is drawn in the roomier frame, a picture with nothing on it has no box in its frame's corner, and the gaunt faces are `hollow` in the game, where `p_face_man_gaunt` would be the plain face of the gaunt body. `/code-review medium`: five findings, all right and mended: `places.py` stops where a body is not drawn whole, which also keeps `cases.py` and the check from a partial file; its key has `sheets.py` and what can be on one person (`dress.py`); it runs where processes can't fork, proved by the same people rolled and judged both ways | Step 6's, and this plan's §2.5 |
| 7 | 2027-01-02 | Pass; the clips still await the owner | The lean man and all he may wear and hold: 29,374 pictures, the ten new clips among them as §2.5's count has them, under 30,042 names on 553 sheets; 1,117 PNG, 34.7 MB; 369 `pieces` entries, 267 clips and the one `piece_orders`, by 18 families. `CLI asset build` → exit 0 (the people's 18 in 41 s from what is kept, all 33 in 6 minutes); `PY tools/people/keys.py` → exit 0; `CLI asset build` → exit 0, "nothing to build: each family's stamp holds and its files are there"; `CLI asset build --check` → exit 0, "no drift: 33 families, 2121 files and 1520 entries hold", so every locked family is unchanged though `house.py` has 76 ramps more; `CLI check` → exit 0. `cargo test --locked -p example-04-sexton --test game pieces` → exit 0, the four `ok`: 31,076 pictures of the 369 pieces there, one line in the table of what is never seen (a Warden in `work`, `shovel` and `haul`); both hands as the painter has them on 46,677 frames of every two things; a row taken out is told; 40 people stacked as he stacks them, 160 of other bodies left out. `PY -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → exit 0, "Ran 115 tests … OK", none skipped, and the same on CI's Python 3.12 and numpy 1.26. `CLI render --scene tools/families/people_body/lean.json --no-ui` → exit 0: `target/tungsten/review/people/lean.png` in the game's folder, and beside the painter's own composite `lean_beside.png`; of the two men at full height 4 texels of some 5,000 each are plainly other, the lung at the breath the game shows. The game's suite → exit 0, 300 passed in 181 s (296 in 169 before); `just repo-check`, `just ctx`, `git diff --check`, `cargo fmt --check` and clippy on the game → exit 0. What the art takes: 65.1 to 195.7 MiB. **Found on the way:** a sack has no piece of its own, since over the shoulder it is `slung`; the tags are seven, two more than §2.4 names (`arms.right_away`, `arms.champion`); 168 of these pictures nothing asks for. `/code-review medium`: two findings, both right and mended: `people_orders` read every piece's index while the others may be drawing (it is built after them now, by `uses`), and a stopped `PEOPLE_FRESH` run left pictures the next took for drawn (emptied at the start and whatever happens; the boots' 642 drawn afresh in 33 s, each file the same in every byte) | Step 7's, and `tests/game/skeleton.rs`, which lists the data's kinds, `tests/game/people_cases.json`, whose key has `dress.py`, and the game's `README.md`, which said what draws its sprites |

## Follow-ups

- A blow or a shot from a crouch, which nothing asks for yet (`people.md`).
- A game test that loads only the art it needs, if the longer manifest is felt (Q5).
- The CLI writes every number of a list on a line of its own: with the lean man in, `manifest.json` is 3.6 MB and 222,000 lines, where lists on one line would make it 1.7 MB and 14,000.
- 168 of the lean man's pictures nothing asks for, a few MiB: what is on the back of someone who lies on it, and a Warden's arms in holds that have a twin clear of the shoulders.
