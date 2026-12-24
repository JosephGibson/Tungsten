# The screens' art (`sexton` step 8d) — in progress

- **status:** in progress
- **goal:** Every screen the game has, drawn (the roadmap's Step 8d). Five families take the place of Step 8c's flat stand-ins, under their names and at their sizes: the iron and its candles (`ui_iron`), the paper (`ui_paper`), the glass and the brass (`ui_glass`), the Sexton and the prints of his six parts (`ui_him`), and the game's own signs (`ui_signs`). The look is the one the owner accepted in the mockup and [`ui.md`](../../../examples/04_sexton/tools/ui.md) holds, so the run ports it, and the signs alone are new. The families are checked, looked at by a fresh context, taken through the owner's rounds in the game itself, and locked. The body's page and his prints wait in their families for Step 9's screen. This plan is the brief (§2); its run is one session on Opus 5.5 at max.
- **non-goals:**
  - Rust, in the game, the engine or the tools' CLI. What a picture cannot do without it is a forced-change row (§2.6).
  - The body's screen, its cords and its caption, and the light that crosses a print (9); a skill's slot that is empty, cooling or locked, and the signs of Step 10's skills; talk, the map and a bark; item icons and a print of each graft base (18).
  - An entry on more than one paper: Rust picks an entry's look (A7), so it waits for Step 17.
  - A screen's layout, words, faces, sizes and moves, which Step 8c built. A round's note on one that a theme or a screen file answers is a round's fix (§2.5); one that needs Rust is a follow-up with the step that takes it.
  - The atlas's size (A14): Step 12d. The toolkit's gaps: Step 8e.
- **files to touch:** `G/` is `examples/04_sexton/`.
  - Step 1: `G/tools/{direction.md,house.py,test_house.py,README.md}`; `G/tools/{screens.py,test_screens.py}` (new).
  - Steps 2–6, each: `G/tools/families/ui.json` and `G/tools/placeholders.py`, which lose the family's names; the family's `G/tools/families/ui_<name>.json`, `G/tools/families/ui_<name>/**` and `G/tools/ui_<name>.py`, new; `G/assets/sprites/ui_*.png`; `G/assets/manifest.json` and `G/tools/outputs.json` (the build's); `G/tools/screens.py`; `G/tools/README.md`.
  - Step 2 also: `G/assets/ui/themes/sexton.json` (one token).
  - Step 3 also: `G/assets/ui/themes/sexton.json` (two looks), `G/assets/ui/screens/{title,pause,game_over}.json`, `G/assets/ui/game/notebook.json`.
  - Step 6 also: `G/tools/families/ui.json` (deleted), `G/tools/ui.md`, `G/README.md`.
  - Step 7: what a round's notes move among the files of Steps 1–6 and `G/assets/ui/**`; `G/tools/locks.json`.
  - Step 8: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`, `G/tools/ui.md`.
- **ordered steps:** (1) the screens' ramps and shapes; (2) the iron; (3) the paper; (4) the glass and the brass; (5) him and his prints; (6) the signs; (7) the review, the owner's rounds and the lock; (8) close.
- **done-when:** every step's done-when passes, quoted in the evidence log; each of the 108 names keeps its path, its size and its slices; the five families' review exits 0, its look is recorded, and the owner's acceptance is quoted over the game and the pairs of §2.5; the families are locked and `asset build --check` exits 0; `cargo test --locked -p example-04-sexton` passes with no test changed; this plan deleted with its citations, the roadmap's Step 8d row written and `ROADMAP.md`'s Now line on Step 8e. A skipped step leaves the plan open (Step 8).

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 8d of [its roadmap](roadmap.md) (row SX52; §2), from [the concept](README.md), `D-352` and [`ui.md`](../../../examples/04_sexton/tools/ui.md). Written 2026-12-24 at `c14b1f9c`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- Step 8b settled the screens' look in rounds and Step 8c built every part of it: the menus, the HUD and the notebook run in the game today, from files and one theme, on 108 flat pictures. This step draws those pictures. The owner has not yet seen the game in this look, and accepts it here.
- The look is written down: `ui.md` says what each part is, in each state, with its colours. The mockup's own builders and its accepted stills are on this machine alone (A2). They are where each builder starts, never a file the game takes: they draw with Pillow, unstable noise and exponentials, which `D-354` refuses, and most of their icons are borrowed.
- What makes this more than a port: the palette check, since 8 to 29 % of a mockup picture's texels lie off its own ramps (A3); the engine's blend, which is in linear light where the mockup's was not (A13); the window larger than a page, where the iron must run on with no edge to see (A5); and 24 signs nobody has drawn.
- Names, sizes and slices are fixed: Rust, the theme and the files hold them (A1). New names are the body's page, the prints, two more papers a slip, the eyelet, the pins and the marks of Steps 9 to 12, 81 in all.
- Decisions cited: `D-352` (the game), `D-354` (numpy's determinism), `D-356` (a game's own menu files), `D-334`, `D-339`, `D-340` (families, reviews, the look), `D-223` (locks), `D-048` (the atlas), `D-070` (CI).

## 1. Audit

Read at `813845cc`, and the roadmap's amendment at `c14b1f9c`, which leaves Step 8d's text as it was. `04/` is `examples/04_sexton/`; `mock/` is `04/target/tungsten/mockup/ui/`, git-ignored and on this machine alone. "Tried" was run at plan time and taken out again.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | The stand-ins are one family, `ui`: 108 sprites, `nearest`, unlit, each with its size, 24 of them nine-sliced, drawn by `placeholders.py`. Their names are held by the game's Rust (him, the flames, the halo, the beads, the lights, every sign), by its tests (`ui_bead*`, `ui_sign_body*`, `ui_sign_notebook*`, the fixture's `ui_print`), by the theme and by the files | `04/tools/families/ui.json`; `04/tools/placeholders.py:307-697`; `04/src/features/look/mod.rs:27-48`; `04/src/features/hud/{mod,marks,windows}.rs`; `04/tests/fixtures/parts.json` |
| A2 | The mockup's builders are `mock/tools/{artlib,cabinet,black3,title4,menus5,bits3,trace3,part3,fig3,own3,relief3}.py`. They rasterise with Pillow at four times the size, draw noise from `np.random` and use `exp`, `**`, `hypot`, `mean` and `@`; `test_house.py` scans every numpy script in `04/tools/` for most of these, and CI's Python has no Pillow. Its stills are `mock/round3/accepted/` and, for the menus, `mock/tools/drive/r5/` (`k-` by the keys, `m-` and `s-` by the mouse, `bg-` without words) | `04/tools/test_house.py:67-79`; `04/tools/test_toolkit.py:426-429` |
| A3 | `ui.md`'s ramps hold 133 colours beside brass. The mockup's pictures leave them: 8 to 29 % of a page's texels are off every ramp, the near-blacks of its lines and the candles' wash, which multiplies the colours under it. Joined where their steps lie close, the ramps come to twelve of 91 colours, within 5 levels a channel of every step but corruption's light, the beads, and the frames and corners of two mark grades (26 at most); the pictures then lie more than 4 levels off for 0.7 to 4.8 % of their texels, as they did off the old ramps (0.9 to 4.8 %) | A script over `mock/round5/img/cab-*.png` |
| A4 | A ramp is a line of `direction.md` with a name of one word, held equal to `house.RAMPS`, whose names a test pins at eleven; a family's palette is whole ramps in the direction's order, each found by its first colour, so no ramp may start on another's step. Four of `ui.md`'s do; none of §2.2's does, against the eleven too | `04/tools/test_house.py:23`, `:49-93` |
| A5 | Past a page's edge the window shows the look `iron`, the token `background` (`#0d1012`), which also paints the fade between screens and nothing else. Tried at `#07090a`: the game's 129 tests, `CLI check` and `just repo-check`'s script pass, and at 1920 × 1080 a page whose edge is another tone stands in the window as a lighter rectangle | `04/assets/ui/themes/sexton.json`; `crates/tungsten/src/screens/mod.rs:193` |
| A6 | The files draw over the pages: the two brass lines, at y 61 and 685, across the whole window, and the notebook's seam and lip at y 107 to 112, x 0 to 608; and each candle's flame, at (x − 9, foot − height − 34), and halo, at (x − 75, foot − height − 89), from the mockup's own tables | `04/assets/ui/screens/*.json`; `04/assets/ui/game/notebook.json` |
| A7 | A paper leans under the pointer by its look's first word, so `menu_b` leans as `menu` does. An entry's look, `entry`, `entry_read` or `entry_open`, is chosen in Rust | `04/src/features/look/mod.rs:31`, `:232`; `04/src/features/notebook/page.rs:217-221` |
| A8 | An image anchored in a button is out of its grid. Tried: an eyelet anchored at `center_start` in the 14 menu slips and the notebook's row, and the look `menu_b` on two slips of the title: the 129 tests, `CLI check` and `just repo-check`'s script (the shell's `reads.rs` among its rules) pass | `crates/tungsten-core/src/ui/layout/taffy.rs:196` |
| A9 | One family makes an entry. A name moves when both families are built in one command, and the nameless `asset build` also drops a family whose file is gone (`ui: no family file; its outputs removed`); a build that names the new family alone is refused in both cases. Tried: the entries moved with no file written. `--check` takes no names and re-traces the Sexton, 3 min 22 s here; a build that names small families takes 6 s | `tools/cli/src/generate.rs:1743`; `tools/cli/src/args.rs:1181-1197` |
| A10 | `sdf.trace` has one view, the iso one, but it reads no more of a model than `distance` and `parts`, so a wrapper that turns the point gives it any. Tried: the six prints by §2.3's table and code, 0.3 to 1.0 s each. In the mockup's frame, 420 × 150, five differ from its own traces in 0.7 to 1.4 % of their texels, all at the outline, and the right arm in the hand it models anew; the ten rows more of §2.3's frame add nothing but the torso's lowest three, a conduit's end the mockup's frame cut off. The left arm is the same bits under numpy 2.5.5 and 1.26.4; the wrapper given the iso axes returns the plain trace. His own frame is right-handed and the world's is not, so the axes are made before his turn | `04/tools/toolkit/sdf.py:298`; `04/tools/sexton.py:796` |
| A11 | His `idle` at `sw`, traced at eight texels a px, fills 200 × 416 with his ground point at (118, 388), about 20 s a frame, every colour on his palette before he is lit again | `04/tools/sexton.py:742`, `:796-868` |
| A12 | A review's scene takes any subject of `render`: a sheet, a screen by its name, a point of the world with the HUD over it, or a scene file in the family's folder, which at 1920 × 1080 shows a page's sprites a texel a pixel. Tried on the stand-ins: each kind of scene §2.3 names, about a second each, exit 0. A sheet shrinks what does not fit in nine tenths of its frame and captions each picture; `--screen hud` is refused; a `--loop` opens on an empty frame before frame 3; a notebook opened alone holds no entry. The look's page holds the family's notes, the rubric and `direction.md`, not `ui.md` | `tools/cli/src/render.rs:239-336`; `crates/tungsten/src/script.rs:280-303`, `:980`; [known issues](../../known-issues.md) (look's follow-ups) |
| A13 | The engine blends in linear light. The halo's alphas of 9, 18, 32 and 54 would come out about four times too strong, and the column's shadow, black over the world, too weak. The stand-ins' `_rest` and `_shut` already allow for it (0.58 and 0.26 for 72 and 42 %) | `04/tools/placeholders.py:655-658`, `:576-579` |
| A14 | The atlas doubled in Step 8c: by the packer's own rule the game's pictures took one page of 8192 × 2048 before it, 256 MiB with its maps, and take 8192 × 4096 now, 512 MiB, since the stand-ins pass 2,048 rows by 99. This step's pictures bring it to 2,347 rows and no further page. Q18's limit is 1 GiB; the roadmap still says 256 MiB | `crates/tungsten-core/src/assets/atlas.rs:75-231`; the load's own line, `Packed 311 Nearest sprites → 1 atlas pages` |
| A15 | Step 8c's scripts photograph every screen into `04/target/tungsten/review/ui/`: `menus` 17 stills, `notebook` one with its causes, `sortie` one of a fight | `04/scripts/{menus,notebook,sortie}.json` |
| A16 | `ui.md` has a slip torn at its left and eyeleted at its right, an entry and a menu slip the other way; the stand-in slip is drawn the entry's way. It says a page's sign is 42 px in the part's row and 38 in "The signs"; the game draws 42 | `04/tools/ui.md`, "On paper", "In the world", "The signs" |
| A17 | A locked family may not gain a file, so a later step's signs need a family of their own, or the owner's unlock. A lock holds the files' hashes alone, so `house.py`, an input of the four locked families, may gain ramps while their bytes stand | `tools/cli/src/generate.rs:1835-1862`; `tools/cli/src/lock.rs:1-10` |
| A18 | The HUD cuts a window's light between y 3, full, and y 71, empty, and the heart's between y 2 and y 40 | `04/src/features/hud/windows.rs:16-19`, `:221`; `04/src/features/hud/mod.rs:69-70`, `:424` |

## 2. Design

### 2.1 How a picture is drawn

- **A builder a family**, `tools/ui_<name>.py`, taking `--out` as `lamp.py` does, listing itself, `tools/screens.py`, `tools/house.py` and `tools/toolkit/*.py` as inputs, and `tools/sexton.py` where it draws from his model. `tools/screens.py` holds what they share: a canvas of texels, shapes, light, noise, a ramp's steps by a field, and relief. The toolkit stays the template's, byte for byte.
- **Port, do not import.** The mockup's code gives the drawing; `D-354`'s rule gives the arithmetic: float64, elementwise `+ − × ÷`, `sqrt`, `abs`, `minimum`, `maximum`, `floor`, `where` and comparisons; noise by `toolkit.ink`'s `noise` and `fbm` on (x, y, 0); a falloff as a quotient, or a table made with `math` and read by whole distance; a rose's petals by their axes from `math`, never an angle a texel; no Pillow, no `np.random`.
- **A texel is a px.** Each picture is drawn at its own size and never scaled; a sign is drawn at 42 and again at 28. Texels are hard: a shape keeps one when at least half of its 4 × 4 samples fall inside.
- **Light picks a ramp; it never multiplies a colour.** Iron takes Cabinet by no light, Candlelit where a candle is the stronger light and Glasslit where a glass is, its step by the light's strength, and the border between two breaks up in a noise three texels wide. The mockup's wash over the shafts, the plinth and the arches goes: near a candle they take Candlelit at their own step.
- **Relief is lit from the top left**, as the world is: a hammer's dimple, a moulding, a sign.
- **The glass's dark rows:** every third row a step darker, in the panes, in a paper gone to glass, in a print and in a window's light, and in nothing that stretches.
- **What stretches at 100 %** is `ui_pane` down, `ui_tile` both ways, `ui_tab_on` across and `ui_focus` both ways. Between their slices they hold nothing that a stretch would smear: no rows down their height, no fringe, no dimple. The papers are shown at their own size there, so they may hold a fold and a stain; over 100 % these stretch, which is the player's choice.
- **A page's edge is the window's iron.** Over the last 32 px at each side (the column's left alone) and at the foot a page's iron and the column's fall to Cabinet's second step, broken by noise and never along a straight line; the outermost two texels are that step, and so is the fringe's ground between its arches. The shadow beside the column thins to nothing over its last 32 px at head and foot, since in a larger window the world goes on past both. So no edge shows in a larger window, and at 1280 × 720 the window darkens at its rim.
- **What the review cannot check, the builder does before it writes,** and it writes nothing when one fails: each picture's size; the colour of each texel that shows, whatever its alpha, on the family's ramps, in the pictures the palette check skips too, but on the `sexton` family's palette for him before he is lit; no alpha but 0 and 255 where §2.3 names no other; a page's edge; a stretch's plain middle; and on paper and tiles each ink the theme writes there at 4.5 to 1 or better over the mean of any 40 × 20 px the words can lie on, 3.7 for red ink and for what he cannot do. On Paper that wants a mean a little over its fifth step (4.6 to 1 in black, 3.6 in red), on Foxed one no lighter than its fifth, on Picked one darker than its fifth. Left out are `_low`, which lasts a press, and a page's faded name on the rail, 2.3 to 1 on any such paper (§2.6).

### 2.2 The ramps

`direction.md` gains a line after its Palette, thirteen ramps in this order, and `house.RAMPS` the same after `cyan`, in lower case. `test_house.py`'s pinned names become the 24, its test `test_the_ramps_and_what_glows`; nothing new glows.

"- **The screens' palette:** thirteen ramps more, darkest first but Relief, three to a tone, for the screens of `ui.md` alone: no figure, prop or tile takes one, and of the eleven a screen takes brass alone, but for the Sexton's own picture. They are the ramps of the look the owner accepted, joined where their steps lay close."

| Ramp | Steps | For |
| --- | --- | --- |
| Cabinet | `#050607` `#07090a` `#0a0c0e` `#0d1012` `#12161a` `#191e23` `#232a31` `#333d47` | black iron by no light; its second step the iron past a page's edge, its last a lit arris; every dark outline |
| Candlelit | `#070504` `#0d0704` `#150c06` `#221308` `#331b0b` `#4a280f` `#643513` | the same iron by tallow |
| Glasslit | `#050705` `#070b08` `#0a110c` `#0e1811` `#142219` `#1d3123` `#28432f` | the same by the glass; the tile of the hour and of a noted mark; a skill's window; a sign's rim |
| Glass | `#040604` `#060906` `#08100b` `#0b1610` `#101f16` `#172c1f` `#203c2a` `#2c5139` `#386648` | the panes, the recess and the nave, the rose windows |
| Paper | `#3c3324` `#574c38` `#6b5f48` `#7a6d54` `#887a5f` `#94866a` `#a09275` | what can be picked |
| Foxed | `#090704` `#130f0a` `#1a150e` `#211b12` `#282117` `#30281c` `#393023` | the same paper, read or refused |
| Picked | `#0c1710` `#12241a` `#193324` `#21442f` `#2b573c` `#376c4a` `#4a8560` | paper turned to glass; a fuel's light; the tile of a mark to mind |
| Print | `#0a110b` `#122015` `#1b2f20` `#2a4a34` `#3f6e4a` `#5c9463` `#86bb82` `#b4dda6` `#dcf6cf` | what his lenses read: a print; the lips and corners of what is picked; corruption's light, in its last four; a bead |
| Worn | `#1a0d04` `#2c1505` `#4a2208` `#7a3a0a` `#a8560e` `#d07a16` `#f0a030` `#ffc460` `#ffe2a0` | a print's worn place; a failing mark's tile |
| Red | `#1c0808` `#330e0c` `#501712` `#6c2218` `#b0452a` `#d8522c` `#f29a72` `#ffc9b0` | an at-once mark's tile; a bead near death; a refused window; a red diamond |
| Tallow | `#1a130c` `#2f2518` `#4d3f2b` `#77664a` `#a8946e` `#d3c094` `#f0e2bd` | the candles; the pointer's bone leaf |
| Flame | `#7a2f08` `#b85a10` `#c86a1c` `#ee9222` `#ffc458` `#fff0c0` | a candle's flame, and in its third step the air round it |
| Relief | `#657664` `#dcf2d2` `#edf9e5` `#2f4f35` `#639b69` `#b7d2b5` `#755c27` `#ffb84a` `#fddfa8` `#75665a` `#ffd0bc` `#fdeadb` `#25402c` `#4d7a55` `#adc3ac` `#75402a` `#ff7a50` `#fdc3aa` `#754733` `#ff8a66` `#fdcab4` `#15281d` `#2a4634` `#9dac9e` `#0a0603` `#1f160b` `#5b4c33` | a sign: the shaded edge, the face and the lit edge of nine tones, which are bright, noted, failing, at once, too dear, the eye that saw an offence, a heart near death, what a heart has lost, and the ink on the rail |

Two lines of `direction.md` change with it. Its second sentence says that the screens' art keeps to `ui.md`, and to this file's ramps, its sign and its Never. Its Light line, by the roadmap's follow-up, says that a face lighter than a level of 180 burns out beside a lamp under the `lit` check's light, 1.6, and keeps its drawing beside the game's, 0.6, so the top steps stay edges and glints.

### 2.3 The five families

Each file holds its `assets` (the stand-ins' entries unchanged, a new one the same shape: `path` `sprites/<id>.png`, `filter` `nearest`, `expect` its size), its `palette`, `checks`, `scenes` and `notes`, no `texels` and no normal map. Its notes are its paragraph below, as one string. A scene is a name and `render`'s arguments. `S1080` is `"--size", "1920x1080"` and `S1440` `"--size", "2560x1440"`, a scene's size being what keeps its texels whole (A12); `RUN` is `"--after", "start_run"`; `IDLE` is five of `"--after", "sim_speed={\"speed\":1}"`; `NIGHT` is `"--after", "sim_skip={\"until\":75600000}"`, by when he is hungry, tired and low at once, so three marks stand in three grades.

Their names are `SET`'s (§3), a brace opening as a shell's does: 12, 39, 25, 17 and 96 entries, of which 1, 21, 2, 12 and 45 are new. New are the body's page, 1280 × 720; the second and third papers of a menu slip and of a slip of his body, each sliced as its first; the eyelet and the two pins, 13 × 13; the prints of his parts, 420 × 160; and the marks' signs, 28 × 28.

**`ui_iron`.** Palette: brass, cabinet, candlelit, glasslit, glass, print, tallow, flame. Checks: `palette` skips `sprites.ui_halo` and `sprites.ui_column`, whose last 22 px and rings are part clear (alphas for a blend in linear light, A13: about 2, 4, 8 and 17 of 255 for the rings, and a shadow from 242, the mockup's 190, to nothing). Scenes: `title`, `settings`, `pause`, `notebook`: `["--screen", <it>]`; `title_wide`, `settings_wide`, `pause_wide`, `notebook_wide`: the same with `S1080`; `body`: `["--sheet", "sprite:ui_page_body", S1080]`; `flames`: a sheet of the six, `"--size", "640x360"`.

Notes: "The cabinet the screens stand in, seen front on, a texel a px: near-black iron that shows only where tallow or green glass lights it, so everything else on a screen is read first. Four pages of 1280 x 720 and the column that stands beside the world. Along the top of each runs a fringe of small pointed bays with a brass finial between each two; under it, on a page with a rail, the rail's band, an interlaced arcade cut in it one step off its ground, felt more than seen; along the foot another band; seams with a lit lip where its plates meet. The plate is hammered, each dimple lit on the lip away from the light. Between its columns stand clustered shafts, black but for their arrises, collared in brass at head, middle and foot. A pane is near black where the words stand, light gathered along its lips and one long reflection across it, in a moulding of iron with a brass bead and four riveted corners, a fringe of lancet heads with brass drops at its head and bright corners at its foot. The title is a nave: under one great arch of iron and brass a rose window as wide as his shoulders are high, two lancets a side, a stone wall in green haze, and the plinth he stands on, its drum pierced with small lit lancets, its top a round of green glass that lights him from below; at the left the bare plate the name and the slips lie on. The menus' page is one wide pane with a rose window etched in it, too faint to read through a word, between two blind arches with the parish's sign beaten into the plate. The notebook's is a plate for the list, the same sign where it ends, and a pane at the right. The body's has the plate for six slips, a recess narrower than the nave with its own rose window and lancets, the same plinth, and a pane. The column is a plate with a shaft down its right edge and a shadow on the world beyond it. Tallow candles stand at the foot of each but the notebook's, in groups of uneven height, their sides run with drips, their feet in one pool, and they warm the iron round them. The wax is the page's; the flame is six frames of a slow lean and a flick that loop, its foot at (9, 32), and the light in the air is a halo of four flat rings broken at their rims, both drawn over the page so that they can stir. Past a page's edge the window is plain iron, and the page falls to that tone before it ends, so no edge shows in a larger window."

Where things stand, in px:

| Page | Its parts |
| --- | --- |
| Each, and the column | the fringe y 0–17; a lit arris at 17 and a dark groove under it; the foot's band from 685 with its groove from 681; plain iron at y 685, the files' line |
| Menus, notebook, body | the rail's band y 17–66, its arcade 24–60, its groove 63–66; plain iron at y 61, the files' line |
| Title | seams x 0–600 at y 242 and 462; shafts at x 616 and 1244; the nave x 638–1222, y 24–681, its arch 232 high; the rose at (930, 250), radius 166, 12 petals; lancets at 930 ± 196, half 25, from y 330, and ± 250, half 21, from y 392; the plinth at (930, 540), radius 124 |
| Menus | seams x 0–226 and 1054–1280 at y 272 and 478; blind arches at x 113 and 1167, half 78, y 96–681, their sign at y 330, 58 px; the pane (260, 86) to (1020, 664), its rose at (640, 404), radius 214; shafts at x 236 and 1044 |
| Notebook | seams x 0–610 at y 272 and 478; the sign at (304, 578), 74 px; the pane (640, 86) to (1252, 664); the shaft at x 618; plain iron at y 107–112, x 0–608 |
| Body | seams x 0–376 at y 272 and 478; the recess x 392–762, y 67–681, its arch 150 high; the rose at (578, 213), radius 112, 10 petals; lancets at 577 ± 118, half 26, from y 335; the plinth at (577, 520), radius 124; the pane (792, 86) to (1252, 664); shafts at x 384 and 770 |
| Column | the plate x 0–504, seams at y 176 and 612; the shaft at x 494; the shadow x 504–526 |

The candles, as x, foot, height, width, which the files' flames and halos already stand on (A6):

- Title: (772, 676, 96, 18) (796, 680, 58, 15) (750, 681, 40, 14) (722, 677, 134, 17) (697, 681, 62, 14) (1088, 676, 78, 18) (1064, 681, 42, 15) (1112, 680, 112, 15) (1138, 677, 58, 17) (1163, 681, 92, 14).
- Menus: (66, 677, 118, 17) (90, 681, 70, 15) (43, 681, 48, 14) (116, 680, 40, 15) (1214, 677, 104, 17) (1190, 681, 60, 15) (1237, 681, 74, 14) (1164, 680, 38, 15).
- Column: (196, 679, 24, 16) (221, 681, 13, 14) (243, 677, 33, 15) (268, 681, 18, 14) (292, 679, 10, 16).
- Body, Step 9's to place: (425, 676, 96, 18) (448, 680, 60, 15) (404, 681, 40, 14) (731, 676, 74, 18) (710, 681, 42, 15) (752, 680, 108, 15).

**`ui_paper`.** Palette: brass, cabinet, paper, foxed, picked, print. Scenes: `menus`, `slips`, `entries`: sheets of each with its states, `S1440`; `title`, `pause`, `settings` by `--screen`.

Notes: "What the player can pick, as slips cut from an old ledger: a menu slip and an entry eyeleted at the left and torn at the right, a slip of his body torn at the left and eyeleted at the right, and the rail's strip, torn at both ends and riveted at x 19 and 640. Laid lines, a chain line now and then, a few fibres, a worn fold and one old stain; a dark, ragged edge, the eyeleted end clipped at its corners. A menu slip and a body's slip come in three papers, so no two neighbours are one sheet; an entry comes in one, which repeats down the list, so nothing on it may catch the eye twice. Each paper has five states: at rest; `_lit`, a step lighter, under the pointer; `_low`, a step darker, pressed; `_on`, gone to green glass, light along its lip, dark rows, bright corners; `_dark`, foxed, read already or refused. An entry has a sixth, `_dark_lit`, the foxed one under the pointer. A state changes the light and never the sheet: its fibres and its tear stay where they are. The eyelet is a brass ring of 13 x 13 with a dark hole, a picture of its own that lies on the paper, so it stays round when the paper stretches with the words. `ui_tab_on` is the chosen name on the rail, glass in the strip."

**`ui_glass`.** Palette: brass, cabinet, glasslit, glass, picked, print, worn, red, tallow. Scenes: `pieces`: a sheet of all but the pane, `S1440`; `pane`: a sheet of it; `question`, `notebook`, `saves` by `--screen`; `night`: `[RUN, IDLE, NIGHT, "--at", "528,420", "--zoom", "3", "--frame", "60"]`.

Notes: "The small things of green glass and brass. A question's pane, 455 x 132, stretched down by its words: the pages' own glass, moulding and fringe, without its dark rows. The tile of the hour, of a notice and of a tooltip: flat dark glass in a hairline with brighter corners, no rows. The marks' tiles in four grades, dim green, green, amber and red, with rows. A skill's window, 62 x 74, a lancet in thin leading with a brass bead at its point and notches at its foot, whole in each state: at rest, its frame brass under the pointer, its frame red when refused. The light in it is a picture of the whole window filled, from y 3 to y 71, which the game cuts to the fuel's height, so it is even from foot to head but for its rows and is brightest down its middle; corruption's is paler. A bead of health, 26 x 18, a cabochon in a brass bezel: green, red near death, and an empty socket. The corners round what the keys stand on: four brass brackets and nothing between them. Brass marks of 13 x 13 in a dark edge: a diamond, a red one, three chevrons, the joint of the tracery, a pin and a pin with a green glint for the chosen part's cord. The pointer, 30 x 36, a lancet's blade over a diamond, one leaf bone and one brass, its tip at (2, 2); and nothing at all, 1 x 1, for when it is gone: while a pad drives, or the keys drive a screen. In the running world it stays while the keys do, since the gun shoots at it."

**`ui_him`.** Palette: print, worn; checks: `palette` skips `sprites.ui_him_*`, whose colours are his own ramps lit again. Scenes: `him`: a sheet of the four, `S1440`; `prints`: a sheet of `ui_print` and the twelve, `S1440`; `title` by `--screen`; `body`: `["--scene", "tools/families/ui_him/body.json", S1080]`, the body's art put together: its page, six slips of three papers, one picked, at (18, 82) and each 99 px on, him at (459, 134), its flames and halos by A6's rule, the rail's strip at (310, 20), and `ui_print` with the left arm over it at (812, 112).

- **Him:** `Figure('sw', *POSES['idle'][k])` for k 0 to 3, traced at eight texels a px, inked by `sexton.py`'s own materials and paint, cropped so that his ground point is at (118, 388). Then lit again by his own normals in five flat steps, as `mock/tools/fig3.py` does it: the plinth's green from below, falling off up his cloak, the candles' amber from both sides, the day's light taken down; a green rim along his boots and hem; his lenses keep their cyan; his ink goes to Cabinet's first step.
- **The prints:** `Figure('s', *POSES['idle'][0])`, its parts by key, seen by a view of their own, one texel a px, in a frame of 420 × 160 that cuts the sleeve and the thigh square; then the box of what was drawn is centred on (210, 78), clear round it. `ui_print` lies under each, clear too but for four corners of 14 px in Print's seventh step and a scale of 5 px ticks every 13 px along its foot, from x 14 to 406. Steps of Print by the light and the rim, what is flesh or cloth dimmer than what is made, a dark seam where parts overlap, a bright edge round iron, his lenses its last step.

| Print | Its parts' keys | px a unit | Centre | Right | Toward the eye | Its worn place |
| --- | --- | --- | --- | --- | --- | --- |
| `head` | the group `face`, and the materials `faceplate`, `rivet` and `lens` | 17.0 | (−0.2, 0.6, 38.3) | (−0.90, −0.44, 0) | (−0.44, 0.90, 0.02) | the plate's jaw and its small lens |
| `torso` | `back`, `back_arm` | 11.6 | (6.0, −0.3, 38.6) | (0.80, 0.60, 0) | (0.60, −0.80, 0.10) | the hinge at the housing |
| `arm_left` | `iron_up`, `iron_fore` | 19.0 | (−7.1, 1.35, 22.9) | (0, −0.16, 1) | (−1, 0.34, 0) | the elbow's hinge and cap |
| `arm_right` | `arm_up`, `arm_fore`, of which `hand` in `mock/tools/trace3.py` keeps the forearm's cone and models the sleeve, its cuff, the hand and the cuts anew | 20.5 | (5.6, 1.2, 23.6) | (0, 0.10, −1) | (1, 0.34, 0) | three old cuts on the forearm |
| `leg_left` | `shin-1`, `foot-1` | 20.5 | (−2.2, 1.35, 6.6) | (0, 0, 1) | (−1, 0.30, 0) | the ankle's hinge and cap, the boot's piston and rod |
| `leg_right` | `shin1`, `foot1`, `thigh1` | 20.5 | (2.2, 1.35, 6.6) | (0, 0, −1) | (1, 0.30, 0) | the boot's shin guard |

The view (A10), which Step 1 puts in `screens.py`, since the prints and the signs from his model both use it:

```python
PX = sdf.GROUND / math.sqrt(2.0)  # model units a px of the iso view
class View:
    """`model` with `right`, `down` and `toward` (in the world's axes) as the picture's."""
    def __init__(self, model, centre, right, down, toward, scale):
        self.model, self.centre, self.scale, self.parts = model, centre, scale, model.parts
        self.rows = [tuple(scale * (right[i] * r + down[i] * d + toward[i] * t)
                           for r, d, t in zip(sdf.RIGHT, sdf.DOWN, sdf.TOWARD)) for i in range(3)]
    def distance(self, p, nearest=False):
        x, y, z = p[..., 0], p[..., 1], p[..., 2]
        q = np.stack([x * m[0] + y * m[1] + z * m[2] + c for m, c in zip(self.rows, self.centre)], -1)
        got = self.model.distance(q, nearest)
        return (got[0] / self.scale, got[1]) if nearest else got / self.scale
def axes(right, toward):  # in his own frame, right-handed: made before his turn
    r = sdf.unit(right); k = sum(a * b for a, b in zip(toward, r))
    t = sdf.unit(tuple(a - k * b for a, b in zip(toward, r)))
    d = (r[1] * t[2] - r[2] * t[1], r[2] * t[0] - r[0] * t[2], r[0] * t[1] - r[1] * t[0])
    return r, d, t
# fig = sexton.Figure('s', *sexton.POSES['idle'][0]); face = fig.face; only = sdf.Model()
# only.parts = [part for part, key in zip(fig.model.parts, fig.keys) if key in keys]
# texels = round(px_a_unit * PX); scale = texels / (px_a_unit * PX)
# view = View(only, face(centre), *(face.turn(v) for v in axes(right, toward)), scale)
# size = (math.ceil(420 / texels), math.ceil(160 / texels))  # the trace's px, each of `texels` texels
# sdf.trace(view, size, (size[0] / 2, size[1] / 2), texels=texels), its middle 420 x 160, then the box centred
```

Notes: "The Sexton as the title and the body's page show him, 200 x 416, standing on the plinth with his ground point at (118, 388): the owner's red design from the `sexton` family's own model at eight texels a px, breathing in four frames, lit green from the glass under him and amber from the candles at both sides, in flat steps. And what his lenses read of himself: a print of each of his six parts in the glass's greens on clear ground, 420 x 160, the made parts brighter than flesh or cloth, dark seams where they overlap, dark rows; a second of each with the place that wears in amber. `ui_print` is what they lie over: four corners and a scale."

**`ui_signs`.** Palette: glasslit, relief; checks: `palette` skips the ten `_rest` and `_shut` by name, the bright sign at alpha 148 and 66. Scenes: `large`: a sheet of the nine at 42; `small`: a sheet of the 20 at 28, the 15 marks' in `_mind` and the five pages' `_rail_on`; `grades`: a sheet of every mark in every grade, `S1440`; `states`: a sheet of the 22 on none of these, which are the `_rest`, `_shut`, `_rail` and `_dim`, the heart's two and the red eye; `night` as `ui_glass`'s.

Each is one function of its size: a shape with depth at 6 × 6 samples a texel, or his own model through the view; its face where it lies flat, its lit edge toward the top left, its shaded edge away from it; a rim a texel wide in Glasslit's first step, on the rail's paper none of the green but the ink's own three tones. `placeholders.py`'s and the mockup's signs are left behind, but for its fist and its shin, which are his. A sign holds three tones, no line under two texels at 28 px, and nothing that needs its colour to be told from another.

| Sign | Drawn as | | Sign | Drawn as |
| --- | --- | --- | --- | --- |
| `saw` | his iron fist, as he strikes (his model) | | `corruption` | one coil winding into a hole |
| `gun` | a heavy sidearm, side on, its magazine before the guard (redrawn at round 2, on the owner's words) | | `eye` | an eye under a heavy lid |
| `litany` | two hands joined, one iron, one flesh | | `sought` | a hand bell, swung |
| `wrack` | a round maw ringed with teeth | | `bleeding` | three drops, one large |
| `body` | a heart with two cut pipes, as high as the span his health lights, y 2 to 40 (A18) | | `head` | the plate over half a face (his model) |
| `skills` | his iron hand open, palm out (his model) | | `torso` | the housing and the arm over it (his model) |
| `notebook` | an open book, a strap across one leaf | | `arm_left`, `arm_right` | the iron arm bent; the sleeved one, its hand open (his model) |
| `map` | a sheet in three folds, a road across it | | `leg_left`, `leg_right` | the two boots, each its own side (his model) |
| `law` | a pair of scales, one pan low | | `supply` | a squat can with a screw cap |
| `food` | a bowl and a spoon | | `heat` | three waves over a riveted plate |
| `rest` | a cot, side on | | `spirit` | a lit candle |

Notes: "The game's own signs, one for one thing everywhere: his four skills, the five pages, and each thing a mark can say of him. Cut in relief in three tones of one colour, lit from the top left, 42 x 42 for a skill and a page and 28 x 28 on a mark, on the rail and over a person, drawn anew at each size. Each is told from every other by its shape alone, since a grade changes its colour. Where the game has the thing itself, his fist, his hand, his plate, his arms, his boots, the sign is that thing from his own model. Nothing here is borrowed and nothing is another world's mark: no cog, no skull in one, no eagle, no star of arrows, no swirl of three arms." The marks' four grades are all drawn, though Steps 9 to 12 may use fewer of some.

### 2.4 What the theme and the files change

- **The iron past a page** (Step 2): the token `background` from `#0d1012` to `#07090a`, Cabinet's second step (A5). The fade between screens goes through the same tone.
- **Papers** (Step 3): the looks `menu_b` and `menu_c`, `menu` with their own pictures; the title's five slips take `menu`, `menu_b`, `menu_c`, `menu`, `menu_b`, pause's six the three twice, game over's three one each. `ui_slip_b` and `_c` wait for Step 9, which names their looks.
- **The eyelet** (Step 3): in each of the 14 menu slips and in the notebook's entry row, one more child, the last: `{ "kind": "image", "sprite": "ui_eyelet", "layout": { "anchor": { "corner": "center_start", "offset": [8, 0] }, "width": 13, "height": 13 } }` (A8). A slip of the body's takes it at `center_end` in Step 9.
- The files keep their form, so a diff shows these nodes alone, and Step 3's script holds the five files to this edit and nothing else.

### 2.5 The review and the owner's rounds

- **All five at once.** The checks run a family at a time, as the roadmap has it; the look, the owner and the lock take the five together, since every screen is made of them.
- **Checks before eyes.** Before a step's commit the session opens each scene's still, beside its pair where the table below has one and against its notes where it has none (the signs, the eyelet, the pins, the wide scenes), and says in the evidence row what it saw. A fault the checks missed is mended there.
- **Every shot from the tree as it stands.** A scene's shot is kept while its own family's files stand, though it shows all five. Each family's folder holds `round.txt`, one line, the number of the page its scenes were last shot for; the session writes the next into all five before a review whose page goes to the look or to the owner, and each family's line then reads `0 kept`.
- **The look.** A fresh subagent given the round's folder and `ui.md`, and nothing else, answers `look.md`; `--look` records it.
- **The pairs.** `CLI run --script` for `menus`, `notebook` and `sortie` gives the stills (A15); a scratch script under `target/` sets each beside the mockup's at its own texels, into `04/target/tungsten/review/ui/pairs/`:

| Ours, in `04/target/tungsten/review/ui/` | The mockup's, in `mock/` |
| --- | --- |
| `title`, `new_game`, `keys`, `waiting`, `swap`, `question`, `pause` | `tools/drive/r5/` `k-title`, `k-pick`, `k-keys`, `k-wait`, `k-swap`, `k-ask`, `k-pause` |
| `display`, `audio`, `saves`, `pointer` | `tools/drive/r5/` `m-display`, `m-audio`, `m-load`, `s-pause` |
| `game_over` | `tools/drive/r5/` `bg-over`, which has no words |
| `notebook_linked`, `fight` | `round3/accepted/` `notebook-night`, `fight-night` |
| the `body` scene | `round3/accepted/` `body-night` |
| a family's sheets | `round5/img/`: `cab-*`, `flame-*`, `halo`; `menu-*`, `tag-*`, `line-*`, `tabs`; `card`, `clock`, `mark-*`, `slot*`, `bead*`, `focus`, `pointer`; `him`, `part-*` |

- **The owner's round.** The session ends its turn with links: the review's page and folder, the pairs, the signs' four sheets; the command to play, `cd examples/04_sexton && cargo run`; and what to judge: whether each screen is the mockup they accepted; the ones they have seen in no still of the game, pause, game over, the saves, a question, a notice, a tooltip and the pointer; whether each sign says its thing at a glance, on its sheet and over a fight; the body's art put together and his six prints; in their own window and full screen, whether a page's end shows, whether the flames are quiet, and whether every word reads.
- **A round's fix** is a commit of its own, `fix(sexton): the screens' art, round <n>`, with its families' checks. The owner's words are recorded with `--notes`. A sign they turn down is redrawn alone. If they turn down the look itself, the run stops for a conversation (the roadmap's §6).
- **Acceptance** is the owner's, quoted with its date and round, and the lock follows it.
- **A later session's round**, when this one's context has grown: `Use the tungsten-plan skill. Read docs/plans/sexton/ui-art.md and run its Step 7 from the owner's notes on round <n>: <notes>.`

### 2.6 Gaps, and what the close hands on

- The forced-change log's rows from 57, `worked around` with their line counts, each naming Step 8e, the next tools step, as the one that pays it (the roadmap's §2.5): a view of the tracer's other than the iso one (`View`); hard-edged flat shapes, light fields and relief on numpy (`screens.py`); a look file of a family's own in the review's page, handed over by hand here.
- Step 8e's lines take what this step adds: its files the six new scripts, its item 6 and §2.5's list the new rows.
- Step 9: the look `page_body`, the slips' looks on `ui_slip_b` and `_c`, the eyelet at `center_end`, the body's candles above, a print as `ui_print` under a part, and the rail's faded name, 2.3 to 1 on its paper where `ui.md` asks 3.7: a colour of the theme no page shows before then. Step 12d: the atlas is 512 MiB, not 256 (A14). Step 13c: the owner unlocks `ui_him` with `sexton`. Step 17: papers for the entries. Steps 10 and 18: their signs in a family of their own (A17).

## 3. Steps

`CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`; a review's scenes, `just visual` and `just smoke` need a GPU and a display. `NP;` is `export PATH="$(git rev-parse --show-toplevel)/target/py/bin:$PATH";` at the head of a command, for every command that builds or tests the tools: this machine's own `python3` has no numpy. `NP126;` is the same with `target/py126`, CI's numpy 1.26.4. `TESTS` is `cargo test --locked -p example-04-sexton` → exit 0, the game suite's line `129 passed; 0 failed`. `TOOLS` is `python3 -B -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'` → `OK`, no test skipped. `FROZEN` is `examples/04_sexton/src examples/04_sexton/tests examples/04_sexton/scripts examples/04_sexton/assets/data examples/04_sexton/assets/prefabs examples/04_sexton/assets/rooms examples/04_sexton/assets/animations examples/04_sexton/assets/sprites/sexton examples/04_sexton/tungsten.json examples/04_sexton/tools/toolkit examples/04_sexton/tools/sexton.py examples/04_sexton/tools/engine.py examples/04_sexton/tools/lamp.py examples/04_sexton/tools/terrain.py examples/04_sexton/tools/contract.py examples/01_platformer examples/02_bench examples/03_fixtures crates templates tools/cli api`, which no step touches; `git diff --quiet HEAD -- FROZEN` → exit 0 is each step's last check before its commit, and `BASE` is the commit the run starts from.

`SET <families>` is this script, saved under `target/`, run from the repo root and given the families that have landed, this step's among them → exit 0, its lines quoted. It holds each family to its names, shapes and owner, each old entry to what it was, and `ui` to what has not landed, or to be gone:

```python
import json, os, re, subprocess, sys
T = 'examples/04_sexton/tools/'
MARKS = '{food,rest,spirit,corruption,eye,sought,bleeding,head,torso,arm_left,arm_right,leg_left,leg_right,supply,heat}'
NAMES = {
    'ui_iron': 'page_{title,menus,notebook,body} column flame_{0,1,2,3,4,5} halo',
    'ui_paper': '{menu,slip}{,_b,_c}{,_lit,_low,_on,_dark} entry{,_lit,_low,_on,_dark,_dark_lit} tabs tab_on eyelet',
    'ui_glass': 'pane tile mark_{noted,mind,failing,once} skill{,_lit,_no} light_{fuel,corruption} bead{,_low,_off}'
                ' focus diamond{,_red} chevron{,_left,_right} joint pin{,_lit} pointer{,_none}',
    'ui_him': 'him_{0,1,2,3} print print_{head,torso,arm_left,arm_right,leg_left,leg_right}{,_worn}',
    'ui_signs': 'sign_{body,skills,notebook,map,law}{,_rest,_shut,_rail,_rail_on} sign_body_{empty,low}'
                ' sign_{saw,gun,litany,wrack}{,_dim} sign_' + MARKS + '_{noted,mind,failing,once} sign_eye_red'}
def names(text):
    for word in text.split():
        heads = ['ui_']
        for bit in re.findall(r'\{[^}]*\}|[^{]+', word):
            heads = [head + tail for head in heads for tail in bit.strip('{}').split(',')]
        yield from heads
old = json.loads(subprocess.check_output(['git', 'show', f'813845cc:{T}families/ui.json']))['assets']['sprites']
def entry(key):  # as it stood, or a new one's: a second paper's as its first's
    size = [1280, 720] if key == 'ui_page_body' else [420, 160] if 'print' in key else [28, 28] if 'sign' in key else [13, 13]
    first = old.get(re.sub('^(ui_menu|ui_slip)_[bc]', r'\1', key), {'filter': 'nearest', 'expect': {'size': size}})
    return old.get(key) or {**first, 'path': f'sprites/{key}.png'}
want = {family: set(names(NAMES[family])) for family in sys.argv[1:]}
left = set(old).difference(*want.values())
want |= {'ui': left} if left else {}
have = {f: json.load(open(f'{T}families/{f}.json'))['assets']['sprites'] for f in ['ui', *NAMES] if os.path.exists(f'{T}families/{f}.json')}
made = json.load(open(T + 'outputs.json'))
assert set(want) == set(have) == {f for f in made if f[:2] == 'ui'}, ['families', sorted(have), 'not', sorted(want)]
for family, held in have.items():
    assert set(held) == want[family], [family, sorted(set(held) ^ want[family])]
    wrong = [key for key in held if held[key] != entry(key)]
    assert not wrong, [family, wrong]
    assert not made[family]['placeholders'] and {f'sprites.{key}' for key in held} == set(made[family]['entries']), family
    print(family, len(held), 'entries,', len(set(held) - set(old)), 'new')
```

`DRAWN <family>` is what each of Steps 2–6 holds: `NP; CLI asset build`, with no name, so that the family's names leave `ui` in the same command (A9) → exit 0; `SET`; `NP; CLI asset build --check` → exit 0, its last line and its time quoted, and `NP126; CLI asset build --check` → exit 0; `NP; CLI asset review <family>` → exit 0, `0 missed`, its page's path quoted; `TESTS`; `NP; TOOLS`; `CLI check` → `no errors`; `just repo-check` → exit 0; the session's read of each scene by §2.5, in the evidence row.

In an edit loop, build the family by its name (6 s and its drawing) and leave `--check` for the step's end. The run draws a family itself or in an Opus 5.5 subagent at max given §2 and its step alone, one at a time, in this tree. `/code-review medium` reads Step 1's and Step 3's diffs before their commits, since other steps and the screens stand on them, and the five builders in one read before Step 6's commit, from Step 1's commit on, in place of five: a builder's faults show in its checks and its stills. What it finds is mended in that commit or recorded in the row.

### Step 1: The screens' ramps and shapes

- **Files:** Step 1's in the header.
- **Change:** §2.2 in `direction.md`, `house.py` and `test_house.py`; `screens.py` with what Step 2 needs, and the later steps add to it: the canvas and its write through `toolkit.ink`, shapes (a rectangle, a frame, a line of a width, a disc, an ellipse, a polygon, a pointed arch's height), light fields, dimples, a ramp's steps by a field, a dark row, relief; §2.3's `View` and `axes` with it, and `test_screens.py`, one test: a model seen through a `View` by the iso axes traces as it does alone, the same hits and parts, its points within 1e-6, skipped where numpy is not, as `test_toolkit.py`'s are; the tools' README: the 24 ramps, `screens.py`.
- **Done-when:** `rg -c '^  - \*\*\w+\*\* ' examples/04_sexton/tools/direction.md` → `25`, the 24 and the shade; `NP; TOOLS`; `NP; CLI asset build --check` → exit 0, the four locked families' bytes standing though `house.py` moved; `just repo-check` and `just ctx` → exit 0; `git diff --quiet HEAD -- FROZEN examples/04_sexton/assets examples/04_sexton/tools/families` → exit 0.
- **Commit:** `feat(sexton): the screens' ramps and shapes`
- **Moves:** the direction's ramps from eleven to 24.

### Step 2: The iron

- **Files:** Step 2's in the header.
- **Change:** `ui_iron` by §2.3, on its table of places, and the token of §2.4.
- **Done-when:** `DRAWN ui_iron`; `jq -r '.tokens.colors.background' examples/04_sexton/assets/ui/themes/sexton.json` → `#07090a`; the edge: on each of the four `_wide` stills the session sees no page's rectangle and no end of the column's shadow, and by a scratch script the mean of the 8 px inside the page's left, right and lower edge (pause: its left and lower) within 2 levels a channel of the 8 px outside it, over the rows and columns no line, light, paper or word crosses; `CLI render --screen title --loop 3..62/3 -o target/tungsten/review/ui/flames` → exit 0, its 20 frames read for a flicker that is quiet.
- **Commit:** `feat(sexton): the screens' iron and its candles`
- **Moves:** the fill past a page, and the fade between screens, to `#07090a`.

### Step 3: The paper

- **Files:** Step 3's in the header.
- **Change:** `ui_paper` by §2.3; the papers and the eyelets of §2.4 in the theme and four files.
- **Done-when:** `DRAWN ui_paper`; the script below, from the repo root → exit 0; the builder's lowest contrast for each ink quoted; `CLI run --script scripts/menus.json` → `17 captures, 1 assert: passed`, its `title`, `pause`, `game_over` and `pointer` read, each eyelet round and on its slip; `CLI run --script scripts/notebook.json` → `1 capture, 2 asserts: passed`, its entries read in place.
- **Commit:** `feat(sexton): the screens' paper`
- **Moves:** two looks in the theme; one child a slip and an entry.

```python
import json, subprocess
UI = 'examples/04_sexton/assets/ui/'
EYELET = {'kind': 'image', 'sprite': 'ui_eyelet', 'layout': {'anchor': {'corner': 'center_start', 'offset': [8, 0]}, 'width': 13, 'height': 13}}
def now(path): return json.load(open(f'{UI}{path}.json'))
def was(path): return json.loads(subprocess.check_output(['git', 'show', f'813845cc:{UI}{path}.json']))
def nodes(n):
    yield n
    for m in n.values() if isinstance(n, dict) else n if isinstance(n, list) else ():
        yield from nodes(m)
for path, looks in (('screens/title', ['menu', 'menu_b', 'menu_c', 'menu', 'menu_b']), ('screens/game_over', ['menu', 'menu_b', 'menu_c']),
                    ('screens/pause', ['menu', 'menu_b', 'menu_c'] * 2), ('game/notebook', [None])):
    want = was(path)
    slips = [n for n in nodes(want) if isinstance(n, dict) and n.get('kind') == 'button' and (n.get('look') == 'menu' or n.get('field') == 'what')]
    for slip, look in zip(slips, looks, strict=True):
        slip.setdefault('children', []).append(EYELET)
        if look: slip['look'] = look
    assert now(path) == want, path
want, theme = was('themes/sexton'), now('themes/sexton')
for look in ('menu_b', 'menu_c'):
    want['looks'][look] = json.loads(json.dumps(want['looks']['menu']).replace('"ui_menu', f'"ui_{look}'))
want['tokens']['colors']['background'] = theme['tokens']['colors']['background']  # Step 2's, held by its own check
assert theme == want, 'theme'
```

### Step 4: The glass and the brass

- **Files:** Step 4's in the header.
- **Change:** `ui_glass` by §2.3.
- **Done-when:** `DRAWN ui_glass`; `CLI run --script scripts/sortie.json` → `1 capture, 32 asserts: passed`, its `fight.png` read: each window's light stands at its fuel, the hairline and the count over it can be read, the lost bead is empty; `CLI run --script scripts/menus.json` → `17 captures, 1 assert: passed`, its `question`, `notice` and `tooltip` read: no row, rivet or arch smeared by a stretch.
- **Commit:** `feat(sexton): the screens' glass and brass`
- **Moves:** none.

### Step 5: Him and his prints

- **Files:** Step 5's in the header, with `tools/families/ui_him/body.json`.
- **Change:** `ui_him` by §2.3; the body's scene file.
- **Done-when:** `DRAWN ui_him`; the session's read of `title` beside `mock/`'s, him standing on the plinth's glass with his iron arm on his left and nothing on him cyan but his lenses; of `prints`, each part named by a fresh subagent from a numbered grid of the pictures, made by a scratch script since a sheet's captions name them, its answers quoted, and the ones it cannot name drawn again or left with the reason; of `body`, every piece in its place with no gap, overlap or edge between them; the four frames in the title's loop read for a breath and no crawl of texels.
- **Commit:** `feat(sexton): him and his prints on the screens`
- **Moves:** none.

### Step 6: The signs

- **Files:** Step 6's in the header.
- **Change:** `ui_signs` by §2.3; the `ui` family, its drawings and what only they used out of `placeholders.py`, and `tools/families/ui.json` deleted; `ui.md`: its opening's words on stand-ins and "Not seen yet"'s two rows of this step out, "The signs" with what each is, 42 px for a page (A16), its ramps' table out for the direction's, its marks' table by the joined ramps, the body's candles under "Spacing"; the READMEs' lines: fourteen families, their scripts, their provenance. With one of Steps 2 to 5 skipped, `ui.json` stays with that family's names, their drawings stay in `placeholders.py`, and `ui.md` and the READMEs say so.
- **Done-when:** `DRAWN ui_signs`, with nothing skipped no line of `SET`'s for `ui` and the check's last line `no drift: 14 families, 316 files and 279 entries hold`; `rg -q -i 'lorc|delapouite|game-icons' examples/04_sexton/tools examples/04_sexton/assets; test $? -eq 1`; a fresh subagent given the 24 signs in a numbered grid, no name on it, says what each is, its answers quoted, and one it takes for another sign of the table, its own other side apart, is drawn again; `just ctx` → exit 0.
- **Commit:** `feat(sexton): the game's own signs`
- **Moves:** the families from ten to fourteen, the entries from 198 to 279.

### Step 7: The review, the owner's rounds and the lock

- **Files:** Step 7's in the header.
- **Change:** §2.5 in order: the five on one page, the look, the fixes, the pairs, the owner's rounds until acceptance, then the lock. With a family skipped the step reviews those that landed and locks none, since a locked family takes no more files.
- **Done-when:** `LANDED` is `ui_iron ui_paper ui_glass ui_him ui_signs`, less a skipped one. `NP; CLI asset review LANDED` → exit 0 after `round.txt`, each line `0 kept`, the page and its folder linked; `NP; CLI asset review LANDED --look <answer.json>` → exit 0, its misses mended or named; `CLI render --screen notebook -o target/tungsten/review/ui/notebook.png` → exit 0; `CLI run --script` → exit 0 for `menus`, `notebook` and `sortie`, and each pair of §2.5 that has landed linked; the owner's acceptance quoted with its date and round; then with all five landed `NP; CLI asset lock LANDED` → exit 0 and `python3 -I -c "import json,sys;l=json.load(open('examples/04_sexton/tools/locks.json'));assert all(f in l for f in sys.argv[1:]),sorted(l)" LANDED` → exit 0; `NP; CLI asset build --check` and `NP126; CLI asset build --check` → exit 0; `SET LANDED`; `TESTS`; `NP; TOOLS`; `git diff --quiet BASE -- FROZEN` → exit 0.
- **Commit:** `feat(sexton): add the screens' art`
- **Moves:** the families' files by each round; `tools/locks.json`.

### Step 8: Close

- **Files:** Step 8's in the header.
- **Change:** the checks and the demo; §2.6's rows, and its lines on Steps 8e, 9, 10, 12d, 13c, 17 and 18, into the roadmap; the roadmap's Step 8d `Plan:` line to `ui-art`, landed, with its date, and its evidence row; its follow-up on the direction's light out; this plan deleted; the Now line on Step 8e.
- **Done-when:** `just check` → exit 0, run alone; `just repo-check`, `just ctx` → exit 0; `NP; just script-test`, `NP; just sexton-check` → exit 0; `just visual` → exit 0, no golden retaken; `just smoke` → exit 0 with `example-04-sexton ... OK`; `CLI run --script` → exit 0 for `menus`, `notebook`, `sortie`, `day` and `walk`; `git diff --quiet BASE -- FROZEN` → exit 0; `rg -q 'plans/sexton/ui-art' ROADMAP.md README.md AGENTS.md docs examples scripts templates tools .claude; test $? -eq 1`; CI's last run read with `gh run list --branch 0.124 --limit 1` and quoted, informational (`D-070`).
- **If a step was skipped:** the plan does not close. Step 8 runs its checks but the one for this plan's citations, keeps the plan with `status: draft` and the skipped step and its reason at the head of the evidence log, leaves the roadmap's Step 8d open, has the Now line name what landed and what remains, and ends with this plan's run prompt.
- **Commit:** `docs: close ui-art, sexton step 8d landed`
- **Ends with:** the commits, the evidence, what the owner should try (`cd examples/04_sexton && cargo run`: the title, New Game, a fight, the notebook, pause), A14's figure, and the next prompt: `Use the tungsten-plan skill. Write the plan for sexton's step 8e (Tools: the sessions and the art loop) from ROADMAP.md: read docs/plans/sexton/roadmap.md's Step 8e, the §1 rows it names and §2, and docs/plans/sexton/README.md; audit only the code it touches; name it docs/plans/sexton/tools.md; critique it last as the skill says; commit it and end with the run prompt.`

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | The mockup's 18 ramps and four marks' tiles, or twelve joined | Joined (§2.2): the steps lie within a few levels of each other but in five small pieces. A piece the owner finds changed takes its old steps back in that round, as a ramp of its own that starts on no other's step |
| Q2 | The iron past a page's edge | `#07090a`, the plate by no light. A page's own iron keeps its lit parts; only its rim falls to it |
| Q3 | How many papers | Three a menu slip and a body's slip, where the mockup had one a row: no two neighbours alike, for two more looks in the theme, not five. One an entry (A7) |
| Q4 | What each sign is | §2.3's table. The owner turns one down at the round by its name, and it is drawn again alone |
| Q5 | A page's sign, 42 px or 38 (A16) | 42, as the game draws it; `ui.md`'s other line follows |
| Q6 | Marks no screen shows yet | Drawn in all four grades with the needs', since Steps 9 to 12 build on them and the owner judges one set |
| Q7 | A print with its corners, or apart | Apart: one frame under any part, now and for Step 18's graft bases, on clear ground so the glass shows |
| Q8 | The atlas at 512 MiB (A14) | Nothing here: it holds this step whole, half of Q18's limit, and Step 12d packs by drawn box. The owner may bring that packing forward |
| Q9 | A note at the round on what Step 8c built | A theme's or a file's line is mended in the round; what needs Rust is a follow-up with its step |
| Q10 | The mockup gone from this machine | §2.3's tables, `ui.md` and the stand-ins' sizes are enough to draw from; the pairs are then the owner's memory, and the row says so |

## 5. Invariants

- **May move:** the files the header names; the direction's and `house.py`'s ramps by the thirteen; the theme by one token and two looks; four screen files by the eyelet and a look a slip; the manifest's 81 new entries; `tools/locks.json` by five families; the roadmap's logs and `ROADMAP.md`'s Now line.
- **Must not move:** `FROZEN` (§3): the game's Rust, tests, scripts, data and `tungsten.json`, the toolkit, the four locked families and their builders, the engine, the template and the other examples; the 108 names with their paths, sizes and slices; the game suite's 129 tests; the goldens; the shell's menu files outside the four; the two fixed content lines and the original-IP list, which every picture and every sign keeps.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and carry on with the steps that do not depend on it. Steps 2 to 6 need Step 1 and not each other: `SET` is given what landed, Step 6 keeps `ui.json` for what did not, `ui_him`'s `body` scene leaves it out, and with the iron skipped his footing on the plinth is read when it lands, since the stand-in's plinth lies 28 px under his feet. Step 7 needs one family landed, and locks only all five.
- A picture cannot be drawn at its name's size or slices, or needs Rust to look right: its family's builder draws it flat at that size, as its stand-in was or, a new one, as the outline of its thing in its own ramps, so `SET` holds; the reason goes in the row, and the owner settles it at the round.
- `SET` or `TESTS` fails on a name, or a file outside the step's list would change: the step is skipped whole.
- `asset build --check` fails under either numpy after its own build: that family stops until it repeats.
- A locked family's file would change: Step 1 stops, and the ramps wait for the owner.
- A piece would cross a fixed content line or the original-IP list: it is not drawn, and another drawing takes its name.
- The owner turns down the look itself: the run stops for a conversation; the families that landed stay unlocked.

## 7. Critique

**Round 1.** gpt-6.3-astra through Codex at xhigh, `--repo`, 2026-12-24, on this plan in the working tree at `c14b1f9c`, under a focus file naming the families' mechanics, the ramps, the theme's and the files' changes, §2.3's numbers, `D-354`, the done-when commands and the roadmap's Step 8d. Nine findings, all right, all applied. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 225.3 s, tokens in 881148 (cached 813707), out 8098 (reasoning 3325), commands 12, output 159.7 KB (largest 19.6 KB), usage 5h 12% → 21%, week 20% → 21%`

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | High. The builder's check held him, before he is lit, to `ui_him`'s two ramps, where his model's paint takes eight: a right drawing would be refused | `04/tools/families/sexton.json:75`, its 48 colours | Right | §2.1: him, before he is lit, on the `sexton` family's palette |
| 1.2 | High. With a family skipped §6 keeps `ui.json`, yet Step 6 wanted it gone and Step 7 all 81 new names | `tools/cli/src/generate.rs:1414` | Right | `SET`, given what landed, in place of the counts; Steps 6 and 7 and §6 say what a skipped family leaves |
| 1.3 | Medium. The checks counted entries, so a misspelt name, or one in the wrong family, passed | `tools/cli/src/generate.rs:1667` | Right | `SET` holds each name, shape and owner. Tried: it passes for no family, two, four and all five, and refuses a misspelt name, a missing slice, a wrong size, a wrong owner and a stand-in left behind |
| 1.4 | Medium. `View` landed in Step 5 and Step 6's signs need it, though §6 has them not need each other | §2.3; Steps 5 and 6 | Right | `View` and `axes` land in Step 1, with a test |
| 1.5 | Medium. The right arm's row left out the forearm's cone, which joins the hand to the sleeve | `mock/tools/trace3.py:32-50`; `04/tools/sexton.py:968` | Right | The row names both keys and what `hand` keeps. The six prints, traced from §2.3's own table and code, take the mockup's shapes (A10) |
| 1.6 | Medium. The palette check reads nothing of a picture it skips, so a part-clear texel could be any colour at any alpha | `tools/cli/src/checks.rs:571`, `:761` | Right | The builder reads each texel that shows and allows the alphas §2.3 names alone. No other picture holds a part-clear one, in the stand-ins or the mockup |
| 1.7 | Medium. Scenes were to be read beside a pair and most have none | §2.5's table; `04/scripts/menus.json` | Right | The sheets' pairs named; a scene with none is read against its notes |
| 1.8 | Low. Step 3's count of eyelets could pass with game over's papers wrong | `04/scripts/menus.json:84` | Right | Step 3's script holds each slip's look, in order, and its one eyelet; its still is read. Tried on both files as they are, refused, and as planned, passed |
| 1.9 | Low. The pointer's notes had it gone while the keys drive; in the running world the game keeps it | `04/src/features/look/mod.rs:115-121`; `04/tools/ui.md:155` | Right | The notes say when it is gone |

**Round 2**, the last. The same critic at xhigh, `--repo --force` (the plan is over the size guard), 2026-12-24, on this plan without §7 and the log, under a focus file naming round 1's changes, none of its findings rejected. Seven findings, all right, all applied; no third round. Footer: `critique: model gpt-6.3-astra, effort xhigh, context 872000, mode repo (output cap 2000), 182.9 s, tokens in 467414 (cached 415627), out 7459 (reasoning 4588), commands 9, output 97.2 KB (largest 24.6 KB), usage 5h 21% → 26%, week 21% → 22%`

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | Medium. With the iron skipped, Step 5's read of him on the plinth's glass cannot pass: the stand-in's plinth starts at y 570 and his feet are at 542 | `04/tools/placeholders.py:333`; `04/assets/ui/screens/title.json:158` | Right | §6: his footing is read when the iron lands |
| 2.2 | Medium. Step 3's script counted the notebook's eyelet anywhere, so one on the groups' row passed | `04/assets/ui/game/notebook.json:334`, `:483` | Right | The script makes §2.4's edit on the five committed files and wants the tree's equal to it. Tried: passes as planned, refuses eight faults, this one and 2.3's among them |
| 2.3 | Medium. The script held the two new looks to the edited `menu`, so a fault in it, copied, passed | `04/assets/ui/themes/sexton.json:124-130` | Right | As 2.2: the whole theme, but Step 2's token |
| 2.4 | Medium. A picture that cannot be drawn fell back on its stand-in, which the 81 new names have not got | `04/tools/placeholders.py:634`, `:644` | Right | §6: a new one is drawn flat, as the outline of its thing |
| 2.5 | Medium. The signs' three sheets held 74 of the 96 | §2.3 | Right | A fourth, `states`, of the other 22, tried on the stand-ins. The review's page also shows each picture, at a texel a px and larger (`tools/cli/src/review_page.rs:18-24`) |
| 2.6 | Low. `SET` read `outputs.json` for the families with a file alone, so a stale `ui` record passed | `04/tools/outputs.json:282`; `tools/cli/src/generate.rs:1570` | Right | It wants the same families in the files, in `outputs.json` and in what landed. Tried: refused |
| 2.7 | Low. The prints' frame is ten rows higher than the mockup's, and nobody had looked at what that adds | `mock/tools/trace3.py:56`; `mock/tools/part3.py:25` | Right, the frame stands | Measured on all six (A10): nothing, but for the 16 texels the mockup's frame had cut off the torso |

## Evidence log

`BASE` is `1c4f161907aad86927e3279f4d582c589ae95fe2`. The stills are machine-local, named from `examples/04_sexton/target/tungsten/`.

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-24 | landed | `rg -c '^  - \*\*\w+\*\* ' examples/04_sexton/tools/direction.md` → `25`; the thirteen ramps compared with §2.2's table by a script: equal, no ramp's first colour on another ramp. `NP; TOOLS` → `Ran 57 tests in 0.632s`, `OK`, none skipped. `NP; CLI asset build --check` → exit 0, `no drift: 10 families, 235 files and 198 entries hold`, 3 min 2 s. `just repo-check` → exit 0, `just ctx` → exit 0. `git diff --quiet HEAD -- FROZEN examples/04_sexton/assets examples/04_sexton/tools/families` → exit 0. `/code-review medium` on the diff: three findings, all right, all mended: `slope` read a cliff past its array's edge (a flat plate now gives 0.0), `arch` ran its jambs six rows past their foot (now cut square at it), and `Sheet.light`'s words had iron keep its eighth step where either light has seven. Beyond the step's text, for Step 2: `screens.py` holds the pane too, its glass, moulding and fringe, since `ui_iron` and `ui_glass` both draw one; and the direction's Flame line lets its first three steps lie on the iron right behind a flame, since Candlelit ends far under the glow the owner accepted | `examples/04_sexton/tools/`: `direction.md`, `house.py`, `test_house.py`, `README.md`, `screens.py`, `test_screens.py` |
| 2 | 2026-12-24 | landed | `NP; CLI asset build` → exit 0, `9 families in 1 waves: wrote 12 files, removed 0, changed 1 entries`, 3 min 9 s; later edits by the family's name. `SET ui_iron` → exit 0: `ui 97 entries, 0 new`, `ui_iron 12 entries, 1 new`. `NP; CLI asset build --check` → exit 0, `no drift: 11 families, 236 files and 199 entries hold`, 3 min 17 s; `NP126; CLI asset build --check` → exit 0, the same line. `NP; CLI asset review ui_iron` → exit 0, `checks: 22 passed, 0 missed`, round 3. `TESTS` → exit 0, `129 passed; 0 failed`. `NP; TOOLS` → `Ran 57 tests`, `OK`. `CLI check` → `no errors`. `just repo-check` → exit 0. `jq -r '.tokens.colors.background'` → `#07090a`. The edge, by a script over the four `_wide` stills: the 8 px inside a page's edge differ from the 8 px outside it by 1.32 levels at most, at the settings' foot, and by 0.27 elsewhere. `CLI render --screen title --loop 3..62/3` → exit 0, `20 captures`: a slow lean, no flick that catches the eye, and once the page has opened (frame 21 on) no texel outside the flames and him moves by more than 3 levels. `git diff --quiet HEAD -- FROZEN` → exit 0. Read: `title`, `settings`, `notebook` and `pause` beside the mockup's, the same places, light and weight, the light by tallow a little less red, since a light picks a step of Candlelit and no longer multiplies; the four `_wide` with no page's rectangle, no end of the column's shadow and the candles' light alone past a page; `body` and `flames` by their notes. Settled in the drawing: behind the column's candles, where the owner accepted a glow far over Candlelit's last step, the brightest lips take Flame's first three; the pages' take none. The moulding round a pane keeps Cabinet, as the mockup kept its pane out of the wash. The parish's sign is the house's own cells with their half ring drawn round. The fringe has 35 bays of 36 px on a page, from x 10, and 14 of 35 on the column, from x 11 | `examples/04_sexton/`: `tools/ui_iron.py`, `tools/families/{ui_iron,ui}.json`, `tools/{placeholders,screens}.py`, `tools/README.md`, `assets/sprites/ui_{page_*,column,flame_*,halo}.png`, `assets/ui/themes/sexton.json`; the review `review/ui_iron/index.html`, the loop `review/ui/flames/` |
| 3 | 2026-12-24 | landed | `NP; CLI asset build` → exit 0. `SET ui_iron ui_paper` → exit 0: `ui 79 entries, 0 new`, `ui_iron 12 entries, 1 new`, `ui_paper 39 entries, 21 new`. `NP; CLI asset build --check` → exit 0, `no drift: 12 families, 257 files and 220 entries hold`, 3 min 35 s; `NP126; CLI asset build --check` → exit 0, the same line. `NP; CLI asset review ui_paper` → exit 0, `checks: 78 passed, 0 missed`. `TESTS` → exit 0, `129 passed; 0 failed`. `NP; TOOLS` → `Ran 57 tests`, `OK`. `CLI check` → `no errors`. `just repo-check` → exit 0. §3's script on the theme and the four files → exit 0. The least contrast of each ink, by the builder: `#120c06` 4.62, `#4d0d07` 3.72, `#927f63` 4.12, `#ff9a78` 7.69, `#9a8a6e` 4.56, `#b29a5a` 5.60, `#cdbd9d` 8.30, `#9ccb95` 6.95, `#ffb84a` 7.68, `#dcf2d2` 10.79. `CLI run --script scripts/menus.json` → `17 captures, 1 assert: passed`; `scripts/notebook.json` → `1 capture, 2 asserts: passed`. `git diff --quiet HEAD -- FROZEN` → exit 0. Read: `title`, `pause`, `game_over` and `pointer`, each eyelet round and on its slip, no two neighbours one sheet, the slip under the pointer lighter and 4 px on; `notebook_linked`, its entries in place, nothing on them that catches the eye twice; the three sheets by their notes. Settled in the drawing: what is picked is the accepted clean-cut pane, one for a kind's three papers, so the notes say so where they had every state keep its tear; the read paper under the pointer goes 27 % up in light with a lit lip along its top, and no further, since past that `#9a8a6e` falls under 4.5; the strip is drawn 648 px wide in the settings, by Step 8c's file, and nothing of it shows. `/code-review medium` on the diff: two findings, both right. The theme joins the family's inputs, since the contrast check reads its inks: mended. In `crates/tungsten/src/sprite_extract.rs`, commit `4a97b8c5`, a parallax layer is offset by the camera's raw position and drawn from the rounded one, so it flickers by a pixel under `render.pixel_snap`: no file of this plan's and no such layer in Sexton, so a follow-up | `examples/04_sexton/`: `tools/ui_paper.py`, `tools/families/{ui_paper,ui}.json`, `tools/{placeholders,screens}.py`, `tools/README.md`, `assets/sprites/ui_{menu,slip,entry,tabs,tab_on,eyelet}*.png`, `assets/ui/themes/sexton.json`, `assets/ui/screens/{title,pause,game_over}.json`, `assets/ui/game/notebook.json`; the review `review/ui_paper/index.html` |
| 4 | 2026-12-24 | landed | `NP; CLI asset build` → exit 0. `SET ui_iron ui_paper ui_glass` → exit 0: `ui 56 entries, 0 new`, `ui_iron 12 entries, 1 new`, `ui_paper 39 entries, 21 new`, `ui_glass 25 entries, 2 new`. `NP; CLI asset build --check` → exit 0, `no drift: 13 families, 259 files and 222 entries hold`, 3 min 48 s; `NP126; CLI asset build --check` → exit 0, the same line. `NP; CLI asset review ui_glass` → exit 0, `checks: 50 passed, 0 missed`. `TESTS` → exit 0, `129 passed; 0 failed`. `NP; TOOLS` → `Ran 57 tests`, `OK`. `CLI check` → `no errors`. `just repo-check` → exit 0. `git diff --quiet HEAD -- FROZEN` → exit 0. `CLI run --script scripts/sortie.json` → `1 capture, 32 asserts: passed`; `scripts/menus.json` → `17 captures, 1 assert: passed`. The least contrast of each ink, by the builder: on the tile `#9ccb95` 10.74 and `#dcf2d2` 16.67, on the pane `#d9c070` 10.64 and `#dcf2d2` 16.04. Read: `fight`, at four times its size too: the gun's light low, the saw's near full, the bell's at its middle, each under its hairline and its count legible in its tab, the forbidden skill's window dark with its notches, four beads lit and the lost one an empty socket; `question`, whose pane is stretched by 72 px and is one row repeated between its slices, its fringe, its rivets and its corners whole; `notice` and `tooltip`, flat tiles with whole corners; `night`, three marks in three grades; `pieces`, `pane`, `notebook` and `saves` against the notes. Settled in the drawing: a light leaves the bead at its window's point clear, so the brass is whole when the fuel is, and the notes say so; the hour's hairline is Print's fourth step, the mockup's own to 2 levels; the theme is an input of the family's, for the inks its check reads | `examples/04_sexton/`: `tools/ui_glass.py`, `tools/families/{ui_glass,ui}.json`, `tools/placeholders.py`, `tools/README.md`, `assets/sprites/ui_{pane,tile,mark_*,skill*,light_*,bead*,focus,diamond*,chevron*,joint,pin*,pointer*}.png`; the review `review/ui_glass/index.html` |
| 5 | 2026-12-24 | landed | `NP; CLI asset build` → exit 0. `SET ui_iron ui_paper ui_glass ui_him` → exit 0: `ui 51 entries, 0 new`, `ui_iron 12 entries, 1 new`, `ui_paper 39 entries, 21 new`, `ui_glass 25 entries, 2 new`, `ui_him 17 entries, 12 new`. `NP; CLI asset build --check` → exit 0, `no drift: 14 families, 271 files and 234 entries hold`, 3 min 58 s; `NP126; CLI asset build --check` → exit 0, the same line. `NP; CLI asset review ui_him` → exit 0, `checks: 30 passed, 0 missed`. `TESTS` → exit 0, `129 passed; 0 failed`. `NP; TOOLS` → `Ran 57 tests`, `OK`. `CLI check` → `no errors`. `just repo-check` → exit 0. `git diff --quiet HEAD -- FROZEN` → exit 0. Read: `title` beside the mockup's: he stands on the plinth's glass, his iron arm on his left, nothing on him cyan but his lenses; his first frame has the mockup's outline to the texel, and 75 of its 44,002 texels lie more than 24 levels off. `body`: every piece in its place, and the print over its card the sprite texel for texel. The six prints, numbered, by a fresh subagent: "A leg laid flat with a mechanical foot" (the right leg), "a factory robot arm … an extra mechanical arm" (the torso), "A flesh arm" with "three slanted marks", "The head", "A lower leg and foot … the other leg" (the left), "A whole mechanical arm"; it could tell no side, which the card's title does. The torso's stays: it is the arm on his back, which is what wears there and what §2.3's table asks for. The four frames: hood, mantle, arms and buckle rise and fall two texels, the second and the fourth one outline, boots and hem still. Settled in the drawing: 19 to 31 lone texels of the still cloth changed from frame to frame, up to 12 of them by more than 24 levels, so from row 312 down, under his iron hand, all four are the first frame and none does; the torso's print is 149 rows high, so the four corners stand at rows 2 and 154 and the scale under them; of the arm on his back only the housing's hinge is lit as worn; `screens.py` has `seen`, one call for a part from a side of its own, for this step and the next | `examples/04_sexton/`: `tools/ui_him.py`, `tools/families/{ui_him,ui}.json`, `tools/families/ui_him/body.json`, `tools/{placeholders,screens}.py`, `tools/README.md`, `assets/sprites/ui_{him,print}*.png`; the review `review/ui_him/index.html` |
| 6 | 2026-12-24 | landed | `NP; CLI asset build` → exit 0, `ui: no family file; its outputs removed`. `SET ui_iron ui_paper ui_glass ui_him ui_signs` → exit 0, no line for `ui`: `ui_iron 12 entries, 1 new`, `ui_paper 39 entries, 21 new`, `ui_glass 25 entries, 2 new`, `ui_him 17 entries, 12 new`, `ui_signs 96 entries, 45 new`. `NP; CLI asset build --check` → exit 0, `no drift: 14 families, 316 files and 279 entries hold`, 4 min 4 s; `NP126; CLI asset build --check` → exit 0, the same line, 4 min 15 s. `NP; CLI asset review ui_signs` → exit 0, `checks: 182 passed, 0 missed`, round 3. `TESTS` → exit 0, `129 passed; 0 failed`. `NP; TOOLS` → `Ran 57 tests`, `OK`. `CLI check` → `no errors`. `just repo-check` → exit 0. `just ctx` → exit 0. `git diff --quiet HEAD -- FROZEN` → exit 0. The search for borrowed names → no match. `CLI run --script` for `sortie`, `menus`, `notebook` → `32 asserts`, `17 captures, 1 assert`, `2 asserts: passed`. The 24 in a numbered grid, no name on it, by a fresh subagent, five times, each after a redraw; the last, on the signs as they land: "Head split down the middle, two unlike halves. 70"; "Open hand with a cuff. 95"; "Hand bell, ringing. 96"; "Lit candle on a saucer. 97"; "Old pistol. 95"; "Bent arm, fist up, bolted elbow. 80"; "Bent arm, open hand up. 85"; "Headless torso with something clawed curling over one shoulder. 50. I am sure of the torso"; "Heart with cut vessels. 93"; "Clenched fist, punching up and right. 85"; "Eye with a brow. 97"; "Spiral. 95"; "Fuel or oil can. 95"; "Heat or steam rising from a burner. 70"; "Praying hands. 93"; "Lower leg and foot, bolted ankle, toes left. 83", and "toes right. 83"; "Drops, one large and two small. 96"; "Bowl of food with a spoon. 88"; "Round mouth full of teeth on a worm's body. 70"; "Folded map with a route and a marker. 87"; "Open book with a buckled strap. 85"; "Bed, perhaps with someone in it. 95"; "Tipped scales. 97". None was taken for another of the table; the likeliest to be mixed are the two boots and the two arms, each other's other side. Read: `large`, `small`: every sign sharp, its light from the top left; `grades`: four colours of one shape; `states`: rest and shut stand back, the ink's three tones hold on the rail; `night`: heart, hand, book, map and scales down the edge, bowl, cot and candle on their tiles; in `sortie`'s still each skill's sign in its window over its light. `/code-review medium` on the five builders: three findings, all in `ui_him.py`. Two, that the picture's edge cuts the sleeve's and the thigh's prints, are §2.3's square cuts, as the mockup has them; the third is right, its check could see no cut: it now names the two and refuses any other, the 17 pictures unmoved. Settled in the drawing: the torso's sign is his trunk with the arm on his back over it, not the housing, since the arm alone reads as a crane; his arms and hands are built on his model's bones at sizes 28 px can hold, his face and his boots are the model's; each run also refuses a sign that leaves its rim no room, a heart off the rows y 2 to 40, more than 8 % of a sign in lines under two texels, and two signs of a size that share over 60 % of what they fill; `placeholders.py` is byte for byte what it was before Step 8c's stand-ins; `ui.md`'s words on a skill's frame take the joined ramps too | `examples/04_sexton/`: `tools/{ui_signs,ui_him,placeholders}.py`, `tools/families/ui_signs.json`, `tools/ui.md`, `tools/README.md`, `README.md`, `assets/sprites/ui_sign_*.png`; the review `review/ui_signs/index.html` |
| 7 | 2026-12-24 | landed: accepted by the owner on round 5, the five families locked | `NP; CLI asset review LANDED` → exit 0 for pages 1 to 5, each line `0 kept`: `ui_iron` 12 items, 10 shot, `22 passed, 0 missed`; `ui_paper` 39, 6, `78 passed, 0 missed`; `ui_glass` 25, 6, `50 passed, 0 missed`; `ui_him` 17, 4, `30 passed, 0 missed`; `ui_signs` 96, 5, `182 passed, 0 missed`. The look, a fresh subagent on page 1: `NP; CLI asset review LANDED --look target/ui-art/look1.json` → exit 0, 189 read, 13 missed: `ui_iron` 4, `ui_him` 8, `ui_signs` 1. Mended before it, from the pairs: the light by tallow was duller than the mockup's, so Candlelit's steps go redder at the same weight (red less blue round the candles, as a share of the mockup's: 0.88 to 0.99 where it was 0.73 to 0.86, the body's page 1.09 and 1.15), the wall in the recess takes more of it, the column's stubs light the plate behind them wider, and in weak tallow a lit edge keeps the day's ramp. Mended after it: each group of candles stands in one pool of tallow where each had a square foot; the column's last finial is whole, its fringe from x 10; a rail's sign in ink leaves the lines inside it to the paper, so the map and the notebook read; no light comes through the maw's throat, which corruption's full light had filled; and the words that said other than the accepted drawing: `direction.md`'s Flame line, `ui.md`'s rule 12 and its line on a sign, the notes of `ui_iron`, `ui_glass`, `ui_him` and `ui_signs`. Named to the owner, since the accepted mockup has each: his right hand is a smooth knob at this size (the locked `sexton` model's, Step 13c); the torso's print is the arm on his back alone; the left leg's ends under the knee; the menus' plate lies in facets a cold eye takes for rock; the plate behind the column's stubs glows as a hearth does. Named, since here we differ: the diamond on a name's line is 13 px where the mockup's was 17; the plinth's outer windows and the lancets' feet stay green beside the candles. Page 2's edge, by the script over the four `_wide` stills → exit 0, 1.32 levels at most, at the settings' foot. `CLI run --script` → exit 0: `menus` `17 captures, 1 assert`, `notebook` `1 capture, 2 asserts`, `sortie` `1 capture, 32 asserts`; `CLI render --screen notebook -o target/tungsten/review/ui/notebook.png` → exit 0; the pairs → exit 0. The owner on round 2, 2026-12-24: "Alll look good but UI_Sign_Gun looks really bad. Redo it compleletly and give it more of a 40k gun look ." So that sign is drawn again alone, nothing of the old one kept, and the words are on round 2 by `--notes`: a deep casing over a riveted plate, a thick barrel to a round muzzle turned enough to show its bore, a ribbed grip raked back, an upright box magazine; its weight and its build are what was asked for, and it wears no emblem and no other world's mark. Its long edges lie on whole texels, where the old one's nine degrees made steps of them. The 24 signs in a numbered grid and the four skills in their windows, by a fresh subagent on each of four redraws: "Chunky sci-fi gun. 94" of a hundred; "Stubby heavy gun. 93"; "Bulky sci-fi gun: 90"; and of the one that stands "Chunky sci-fi gun, 92", which points right and holds up at its true size, its upper half with a hint of a camcorder. None took it for another of the 24; the likeliest to be mixed are the two boots, then the two arms. The folder names its files, so no read was wholly cold. `sortie`'s still showed what no sheet could, the count's tab over the end of a slanted magazine, so the magazine stands upright and clear of it. Page 5 against page 2, by the files' SHA-256: `ui_sign_gun` and `ui_sign_gun_dim` changed, the other 187 pictures not. The builder's own checks: 9 of the gun's 862 texels in lines under two texels, and no sign of 42 px shares more than 51 % of its texels with it (the maw). The same scripts, stills and pairs again → exit 0. `SET LANDED` → exit 0: 12, 39, 25, 17 and 96 entries. `TESTS` → exit 0, `129 passed; 0 failed`. `NP; TOOLS` → `Ran 57 tests`, `OK`. `CLI check` → `no errors`. `just repo-check` → exit 0. `NP; CLI asset build --check` → exit 0, `no drift: 14 families, 316 files and 279 entries hold`, 4 min 13 s; `NP126; CLI asset build --check` → exit 0, the same line, 4 min 9 s. `git diff --quiet BASE -- FROZEN` → exit 0. **The owner's acceptance**, on round 5, 2026-12-24: "accepted." It takes the gun's sign, the one thing they had turned down on round 2, with the rest. The 189 files of page 5 by its own SHA-256 against the tree → none differs, so what they accepted is what is locked. `NP; CLI asset review LANDED --notes target/ui-art/notes_round5.json` → exit 0: their word on round 5, and a page 6 to carry it, `0 changed since round 5` for each family, every shot kept, `362 passed, 0 missed` over the five. **The lock:** `NP; CLI asset lock LANDED` → exit 0 in 27 s, 12, 39, 25, 17 and 96 files; the check of `locks.json` → exit 0. After the lock, at once: `NP; CLI asset build --check` → exit 0, `no drift: 14 families, 316 files and 279 entries hold`, 7 min 51 s; `NP126; CLI asset build --check`, in a copy of the tree equal to it by the hash of each tracked file, since a game's folder takes one asset command at a time, → exit 0, the same line, 8 min 3 s; `SET LANDED` → exit 0, the same five lines; `TESTS` → exit 0, `129 passed; 0 failed`; `NP; TOOLS` → `Ran 57 tests`, `OK`; `CLI check` → `no errors`; `just repo-check` → exit 0; `git diff --quiet BASE -- FROZEN` → exit 0. The look is page 1's: the pages after it changed what it and the owner found, and no second one was asked | `examples/04_sexton/`: `tools/{ui_iron,ui_signs,screens,house}.py`, `tools/{direction,ui}.md`, `tools/families/ui_{iron,glass,him,signs}.json`, `tools/families/ui_{iron,paper,glass,him,signs}/round.txt`, `assets/sprites/ui_{page_title,page_menus,page_body,column,flame_*}.png`, `assets/sprites/ui_sign_{gun,gun_dim,wrack,wrack_dim,*_rail}.png`, `tools/locks.json`; the review `review/ui_glass+ui_him+ui_iron+ui_paper+ui_signs/index.html`, the accepted round's folder `round-5/` beside it, the pairs `review/ui/pairs/index.html` |

## Follow-ups

- §2.6's, into the roadmap at the close.
- Parallax layers flicker by a pixel under `render.pixel_snap`: `extract_into` and `extract_backdrops` in `crates/tungsten/src/sprite_extract.rs` offset them by `camera.position` where the view draws from `drawn_position()` (Step 3's review). An engine fix of its own with a test; into the known issues at the close, unless a session has taken it.
