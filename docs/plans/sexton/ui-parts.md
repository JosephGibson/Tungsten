# The screens' parts (`sexton` step 8c) — in progress

- **status:** in progress
- **goal:** Give the game the parts its screens are made of (the roadmap's Step 8c). First, in the engine, what a screen file cannot hold today: a list that scrolls, a picture that follows a control's state, an opening that leaves the ground still. Then, in the template, the key bindings and the saves from files, and menu files a game may make its own. Then every screen and element [`ui.md`](../../../examples/04_sexton/tools/ui.md) gives to 8c, from files and one theme of the game's own, in its four faces, on flat stand-ins at the size and place Step 8d's art will have, so that 8d changes pictures, the theme and the files, and no Rust.
- **non-goals:**
  - Art: torn paper, relief, tallow, signs drawn from the models (8d). The stand-ins are flat colours and plain shapes.
  - The body's page, a graft's card and the cords (9), a skill's slot that is empty, cooling or locked, a foe's health and pad buttons for the skills (10), the law's mark and the eye (12), talk, map and bark. The theme holds the looks their parts need where `ui.md` gives them; the fixture of Step 8 shows a slip, a gauge, a print, a line and a deed.
  - Entries by place, the other account's data and "told already" across the window's branches (Step 17). A cause keeps the words the annals give it today, shortened by data.
  - A new look for the template or for 01: their stills stay equal byte for byte (Step 6).
  - An include in a screen file, a sideways scroll, a scroll by the keys where nothing can take focus, an animated image, a sweep of light over the print (its art's step).
  - A new save schema: it stays 9.
- **files to touch:** by step. "Core" is `crates/tungsten-core/src/`, "umbrella" `crates/tungsten/src/`, their tests in `tests/` there.
  - Each step: this plan, `docs/plans/sexton/roadmap.md` (a row of the forced-change log where the step names one; at the close, its evidence).
  - Step 1: core `ui/**`, core tests `ui/**`; umbrella tests `{screens,ui_route,check}.rs`; `docs/assets.md` (the screen's row), `docs/getting-started.md`, `DESIGN.md` (Screens as Data, directional focus), `examples/03_fixtures/src/ui/inventory/grid.rs` (its header comment), `api/*.txt`; `{examples/02_bench/src/tests,crates/tungsten/src/tests,examples/01_platformer/tests/game}/guards/*.json` only if the step forces a pin (its reason in the evidence).
  - Step 2: Step 1's list, umbrella `screens/**`.
  - Step 3: Step 2's list; umbrella `{describe,asset_loader/check}.rs`, umbrella tests `{describe,popup}.rs`.
  - Step 4: Step 3's list.
  - Step 5: Step 3's list; core `{config,display,settings}.rs`, core tests `{config,display}.rs`; umbrella `{app,settings}.rs`, umbrella tests `{app,settings,debug_views,testing_ui}.rs`.
  - Step 6: the template's `src/shell/**`, `assets/manifest.json`, `assets/ui/**`, `tests/game/**`, `README.md`; 01's `src/shell/**`, `assets/manifest.json`, `assets/ui/**`, `tools/{generate.py,outputs.json,test_generate.py}`, `tests/game/**`; 04's `src/shell/**`, `assets/manifest.json`, `assets/ui/**`, `tests/game/{screens,fit}.rs`; `docs/getting-started.md`, `DESIGN.md`.
  - Step 7: the template's `src/shell/**`, `tests/game/screens.rs`, `AGENTS.md`; 01's `src/shell/**`; 04's `src/shell/**`, `AGENTS.md`; `scripts/{check-repo,test-check-repo}.py`; `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/{validation,getting-started,assets}.md`, `DESIGN.md`.
  - Step 8: 04's `assets/manifest.json`, `assets/fonts/**`, `assets/sprites/ui_*.png` (new), `assets/ui/**`, `tools/{placeholders.py,outputs.json,README.md,ui.md}`, `tools/families/ui.json` (new), `tungsten.json`, `README.md`, `tests/fixtures/parts.json` (new), `tests/game/parts.rs` (new), `tests/game/{main,fit,screens}.rs`.
  - Step 9: 04's `assets/manifest.json`, `assets/ui/**`, `assets/sprites/ui_*.png` (a stand-in a screen turns out to need), `tools/{placeholders.py,outputs.json,ui.md}`, `tools/families/ui.json`, `src/{game,lib}.rs`, `src/features/mod.rs`, `src/features/look/**` (new), `tests/game/**`, `scripts/**`, `tungsten.json`, `input.json`, `README.md`.
  - Step 10: Step 9's list.
  - Step 11: Step 9's list; 04's `src/features/**`, `assets/data/parish/parish.json`, `assets/prefabs/{board,sexton}.json`.
  - Step 12: Step 11's list; 04's `src/save.rs`.
  - Step 13: `ROADMAP.md` (the Now line), 04's `tools/ui.md`, `docs/known-issues.md` (follow-ups only); `DECISIONS.md` and `docs/DECISION_INDEX.md` only if Step 7 was skipped.
- **ordered steps:** (1) a `scroll` node; (2) rows refreshed in place; (3) looks in a theme; (4) openings, and the question's file; (5) the page's scale, one device at a time; (6) the template's key bindings and saves from files; (7) a game's own menu files; (8) faces, theme, stand-ins, the parts' fixture; (9) pause, game over, saves, question, notice, tooltip, pointer, and the first stills; (10) title, New Game, settings, key bindings; (11) the HUD; (12) the notebook; (13) close.
- **done-when:** every step's done-when passes, quoted in the evidence log. Together they are the roadmap's: `cargo test --locked -p tungsten-core`, `-p example-04-sexton` and `-p example-01-platformer`, `python3 -B scripts/test-check-repo.py`, `bash scripts/template-check.sh`, `CLI check` and `CLI render --screen notebook -o target/tungsten/review/ui/notebook.png` exit 0 with the tests the roadmap names; the shell holds at most 2,900 code lines; the notebook's still is linked with one of the HUD in a fight and one of each menu. The owner accepts the look with its art, at Step 8d.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 8c of [its roadmap](roadmap.md) (rows SX37, SX52; §2), from [the concept](README.md), `D-352` and [`ui.md`](../../../examples/04_sexton/tools/ui.md), the look the owner accepted. Written 2026-12-23 at `12dfbf01`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

## Context digest

- Steps 1–8b landed: the grey box, the look of the world, the kit's items for a body, a dark where sight follows the light, and on 2026-12-23 the screens' look: `ui.md`, which gives every screen, part, state, size, colour and move, and what the mockup did not show, each with a default.
- Today the game wears the template's menus, a HUD of eight text rows and a notebook that is one Rust-built scroll of joined lines.
- A screen can be a file since `D-236`. Three things it cannot hold stand in the way (SX52): a list that scrolls, a picture that follows a control's state, and an opening that does not carry the ground along. The template also builds two of its screens in Rust, and `just repo-check` refuses a game a menu of its own.
- The engine comes first, five steps, each with its own tests and nothing changed for the template or 01. Then the template, whose look must not move. Then the game: parts, the menus the owner has not seen, the ones they have, the HUD, the notebook.
- The roadmap's file list for this step lacks core's config and display, the umbrella's app, settings and check, and `DESIGN.md`; this plan adds them, for the page's scale (§2.2) and the looks' check (§2.5).
- Nothing was built at plan time: the mechanisms below are read, not run. The mockup (`04/target/tungsten/mockup/ui/round5/`, git-ignored, on this machine alone) is the drawn reference; without it `ui.md` is enough.

## 1. Audit

Read at `12dfbf01`. `core/` is `crates/tungsten-core/src/`, `umb/` `crates/tungsten/src/`, `tb/` `templates/basic/`, `01/` and `04/` the examples' folders.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | One UI unit is `max(OS scale, height / reference) × UI scale` pixels, capped by a floor. The OS scale enters, so on the owner's desktop (1.75) a 1280 × 720 window is 731 × 411 units, and no setting gives a whole texel a whole pixel at 1280 × 720, 1920 × 1080 and 2560 × 1440 alike | `core/display.rs:280-299`; `core/config.rs:878-895`; `umb/app.rs:670-706`; `umb/settings.rs:50-60` |
| A2 | Paint puts boxes on whole pixels only under a root marked `pixel_snap`, which the debug windows alone set. There an image takes the largest whole multiple of its size, at least one, so in a smaller box it overflows, and a nine-sliced one does not stretch | `core/ui/paint.rs:254-262`, `:988`, `:1018-1030`; `umb/debug_views.rs:666` |
| A3 | A file has 22 kinds and no scroll; only a `screen`'s card scrolls. A thumb is painted and cannot be dragged, which `D-165` lists as open. The wheel moves the innermost panel that can | `core/ui/screen_file.rs:169-194`, `:270-291`; `core/ui/widgets.rs:47-69`; `core/ui/scroll.rs:92-113`; `DECISIONS.md:2343`; `core/ui/route.rs:1047-1073` |
| A4 | A direction goes to the nearest centre (along, plus twice across) over layout rects that ignore every scroll offset and clip: a control outside a list can win over the list's next hidden row, and a hidden row of another list can win over what is in view. A focus set before a panel's first layout never scrolls it | `core/ui/focus.rs:71-89`, `:268-293`; `core/ui/scroll.rs:170-213`; `core/tests/ui/scroll.rs:423-430` |
| A5 | One changed field rebuilds all of a repeat's rows: focus goes, and a key capture on a row ends. Rows write text, a sprite and a text style; whether a row is enabled or shown, and its accessible name, are Rust's | `core/ui/screen_build.rs:498-530`, `:739-830`, `:1088-1200`; `core/ui/route.rs:1297-1306` |
| A6 | A theme styles six kinds in five states with colours, a border and text. Only an `image` node draws a sprite. The focus mark is a border inside the box. `push_images` needs a sprite and a box and no node, and paint holds the asset registry, so any kind could draw one | `core/ui/theme.rs:90-99`, `:443-458`, `:611-650`; `core/ui/paint.rs:661-730`, `:863-868`, `:998-1040` |
| A7 | A state restyles its own node; what is under it follows only through inherited text. A slip whose name and small words are two inks cannot turn from paper to glass by focus | `core/ui/tree.rs:1697-1711`, `:1750-1828` |
| A8 | A screen opens by its root fading in and rising 6 units, scrim and all, and goes the same way. Tracks have no delay, but a chain's first link can hold | `umb/screens/mod.rs:35-39`, `:150-172`, `:302-320`; `core/ui/anim.rs:384-425` |
| A9 | A question, a notice and a tooltip are built in Rust from the theme's `panel` and `small` | `umb/screens/confirm.rs:112-131`; `umb/screens/toast.rs:43-79`; `umb/screens/popup.rs:222-240` |
| A10 | A move of the pointer does not change the last device: after a key press the focus mark stays while the mouse moves, until a click. A pointer sprite can be swapped, but hiding it brings the system's back | `core/ui/route.rs:702`, `:730-739`, `:957-958`; `umb/app.rs:782-794`, `:2411-2416` |
| A11 | The template's key bindings are one grid of five columns, two of them as wide as their widest cell, and a capture that writes its countdown into its cell; its saves are rows whose state, colours and names Rust sets | `tb/src/shell/keybindings.rs:38-44`, `:167-207`, `:222-250`; `tb/src/shell/saves.rs:71-152`, `:181-206`, `:294-316` |
| A12 | The shell finds nodes by key and does nothing, silently, where one is missing. Game over finds its band as the root's first child and its buttons as the card's children | `tb/src/shell/title.rs:33-39`; `tb/src/shell/pause.rs:17-21`; `tb/src/shell/game_over.rs:25-29`, `:59-80` |
| A13 | `just repo-check` holds each copy's Rust and screen files to the template's bytes and its theme to the template's structure, and refuses a file more. 01's generator writes its copies, the theme through a map of colours; its own screens live in `assets/ui/game/` | `scripts/check-repo.py:180-225`; `scripts/test-check-repo.py:153-192`; `01/tools/generate.py:20-55`, `:885-908` |
| A14 | Budgets: the shell is 2,465 code lines of 2,900 and the template's `src/` 2,829 of 3,400; `tb/AGENTS.md` has 4 bytes left and `docs/LLM_INDEX.md` 14 | `tokei`; `scripts/check-agent-context.py:25-32` |
| A15 | `tungsten check` holds a file's names to the bindings and to every loaded theme, and its literal sprites to the manifest | `umb/asset_loader/check.rs:297-387` |
| A16 | The HUD: eight rows of label, meter and line; a refusal's reason for 2 s and the last harm for 4 s as text. Uses left, the bands' times, the calendar and the last refusal can all be read; nothing shows the hour, the pages or what was just learned. Three test files read the rows' text, and two more and the annals read `systems::line` | `04/src/features/hud/{mod,systems}.rs`; `04/tests/game/{hud,fuels,skills,blight,stages}.rs`; `04/src/features/annals/mod.rs:31` |
| A17 | An entry holds its event, when and how he learned it and from whom. There is no read mark, place, second account, or time of a cause; two kinds of event name another as their cause. The `notebook` probe reads the joined line | `04/src/features/notebook/components.rs`; `04/src/features/notebook/mod.rs:445-493`, `:575-607` |
| A18 | The kit's prompt is one label in the engine's mono with an opaque outline and no way off. Nothing takes the focus while its `when` fails, so an empty board says nothing. Nothing else in the game pushes a world label, and the debug overlays push theirs at the extract | `crates/tungsten-kit/src/overlap/interact.rs:40`, `:690-701`, `:708-789`; `04/assets/prefabs/board.json`; `umb/view_overlay.rs:80-111` |
| A19 | LB and RB are the engine's `ui_prev` and `ui_next`; the pad's North opens the notebook; Q fires the gun and E uses | `core/input/action_map.rs:241-242`; `04/input.json` |
| A20 | The fit matrix holds six windows and scales against the 720 reference and the 731 × 411 floor, and never opens the notebook; it fails a box outside its parent, but down inside a scroll. One test opens every listed screen file as a modal screen. The harness measures a glyph at half its size, so only a still judges a real face | `04/tests/game/fit.rs:125-132`, `:184-216`; `04/tests/game/screens.rs:18-42` |
| A21 | The faces, fetched and read: Grenze Medium, SemiBold and Italic at `Omnibus-Type/Grenze` `2af38b2f`, Grenze Gotisch Medium at `Omnibus-Type/Grenze-Gotisch` `7b5eac16`, both under `fonts/ttf/` with `OFL.txt` at the root; Jacquard 24 and 12 at `google/fonts` `ofl/jacquard24` and `ofl/jacquard12`, each with its `OFL.txt`. One family holds several weights and an italic. None has arrows; `×`, `·`, `…`, `–` and `—` are there | Evidence log, row 0; `crates/tungsten-render/src/text/fonts.rs:99-107` |
| A22 | `tools/placeholders.py` is the builder of three families of flat stand-ins, under `asset build`'s drift check | `04/tools/placeholders.py:1-32`, `:178-203`; `04/tools/families/town.json` |
| A23 | `UiTree` is 3,568 bytes and `Node` 736, pinned; a theme's names sit behind one pointer for that reason | `core/tests/ui/reveal.rs:115-127`; `core/ui/theme.rs:20-24` |

## 2. Design

### 2.1 What `ui.md` left open for 8c, settled first

| Line of "Not seen yet" | Settled as |
| --- | --- |
| The scale the game opens at | 100 %: `ui.scale`, 0.75 today, goes, and the page's scale (§2.2) comes |
| Other windows | §2.2. A page is 1280 × 720 units in the middle; a full-window panel of iron lies under it, and the rail's and the foot's lines are panels as wide as the window. The HUD hangs on the window's own corners |
| The player's UI and text scales | §2.2: they multiply the words alone. A slip, an entry and a deed have a least height and grow by their lines; lists and what a glass holds scroll; gothic names `shrink` to their line |
| Pause, game over, saves, question, notice, tooltip, pointer | As round 5 drew them, shown to the owner first (Step 9) |
| When the skills' row comes and goes | As its default says (§2.12) |
| The pointer over the HUD | As its default says: a sign is a button; a mark and a skill are read against the pointer in Rust, so a click goes through |

Three things the lines miss, each a default this plan adds to `ui.md`: a refusal's reason and the last harm stand as one outlined line over the beads, since what is wrong is never shown without saying what; corruption has its mark now, since its bands exist; the pages' keys are not on the key-bindings screen until Step 10 settles the fight's.

### 2.2 The page's scale

- `tungsten.json`'s `ui.page`, `[1280, 720]` here, is the size in units a page is drawn for: `UiConfig::page`, `ScaleFactor::set_page`. With one, n = min(window ÷ page) over both sides, and a unit is `floor(n)` pixels, or `n` when under 1: 1 at 1280 × 720 and 1920 × 1080, 2 at 2560 × 1440, 3 at 3840 × 2160, 0.8 at 1024 × 576. The OS scale, a reference height, a floor and `ui.scale` have no part, and the config refuses `page` beside any of the last three.
- So a file's number is a pixel of the window `ui.md` was accepted in; its `u` sizes are written × 1.75 (22u is 38.5). `ui.md`'s sentence on units changes with it (Step 8).
- The words' scale is the player's UI scale times their text scale, held to 0.5–2, through one helper at both call sites (A1). Without a page it is the text scale, as today.
- Under a page every root but a debug one is painted on whole pixels: `UiTree::set_snap`. Two rules of A2 change with it: an image in a box under its own size fills the box, and a nine-sliced image keeps its box and is cut on whole pixels.
- A game without `page` is unchanged. The debug views keep their OS size, since they divide by the factor.

### 2.3 `scroll`

- A new kind, `scroll`, takes `children` and makes a bare `scroll_panel`: it clips, and scrolls by the wheel as a card does.
- **The thumb is dragged:** a press within 12 units of a panel's inner right edge, on the thumb's length, captures it, and the pointer's move scrolls in the track's proportion, a new drag beside the router's `Drag`. Cards get it too.
- **The keys and the pad** scroll by moving the focus. `focus_direction` changes in three ways. It reads each box with the scroll offsets above it applied, a translation still left out, so no opening changes an order; and it skips one that a panel the focus is not in has clipped away. Up and down look first among the controls of the innermost panel the focus is in, then of each panel around it, then of the scope; a panel's own clipped rows count. A search that wraps starts at the scope's edge, or behind the farthest box where one lies past it, so rows one under another wrap to the end row, scrolled or not; up and down, a panel around the focus is one box first, so a control under a list comes before a row the list hides (Step 1's review).
- The order of the template's, 01's and 04's screens stands: a card is one panel that holds every control and moves them by one offset, and no screen wraps (only core's tests do). One screen's changes, 03's inventory, whose grid of six rows is a panel of its own that shows three beside its buttons: down from its last row goes on to what lies under it, and left from a button finds a slot in view. No test, script or still of 03 presses a direction there.
- From a deed under a list, up goes to the last row in view, which is the last row once the list was walked to its end. `ui.md` says "the last save"; Step 9 changes the line.
- A focus set on a control that has no box yet is scrolled to at the layout that gives it one: in a panel's first, or on a row a repeat or a reload has just rebuilt. That also ends the notebook's trick with an infinite offset.

### 2.4 Rows in place

- A `repeat` whose rows keep their keys and order writes only the fields that changed into the nodes it has; focus, a capture and a slider's drag stand. Any other change rebuilds, and focus returns to the control with the same key. A row that holds a mount rebuilds, as today.
- Row fields a node may take beside `field` and `style_field`: `enabled_field` and `visible_field` (off for `false`), `name_field` (the accessible name) and, from Step 3, `look_field` (§2.5). `UiRow::flag` writes a flag. A control that a field hides or disables loses its focus, its capture (`CaptureCancelled`) and its drag, as any control does.
- `cells: true` lays a row's children in the repeat's own grid, so columns align over all rows; the row's node is then a `group` with children and nothing else. A repeat's `children` are built once, before the rows: a grid's head.

### 2.5 Looks

- A theme's `looks`, by name. A look is the fields a kind's state has, for the state at rest and, under `focused`, `hovered`, `pressed` and `disabled`, for what each changes, layered in the order `D-149` fixes, between the kind's style and the node's own overrides. Each level may also hold:
  - `picture`: a sprite in the node's box in place of its fill and border, sliced by its own insets.
  - `frame` and `outset`: a sprite over the box, that far outside it: the corners where the keys stand.
  - `inks`: colours by text style. A label under the node whose text style is named takes that colour, before its own overrides.
  - `track`: a scroll panel's track and thumb: `width`, `color`, `thumb`. At rest only.
- As JSON: `"menu": {"picture": "ui_menu", "inks": {"menu_name": "#120c06"}, "focused": {"picture": "ui_menu_on", "frame": "ui_focus", "outset": 6, "inks": {"menu_name": "#dcf2d2"}}, "disabled": {"picture": "ui_menu_dark"}}`.
- A node takes `look`, `bind.look` (a new map of `UiBindings`; an empty name restores its own) or, in a row, `look_field`; `tab_rail` takes `look` and `chosen`, the open tab's. In Rust, `UiTree::set_look`. What is chosen, read or failing is a look the game binds, not a new state of the engine's.
- Looks live behind `Theme::names` and name their sprites, resolved at paint. A node's text style and look share one box, so neither pinned size grows (A23).
- `resolve_subtree` carries the nearest look above that has inks, and re-resolves what is under a node whose look changed state.
- The engine asks a theme for two looks by name: `notice`, for a toast, with the text style `notice` and the size `notice_offset`; `tooltip`, with the text style `tooltip` and the size `tooltip_width`. A theme without them draws both as today.
- A look a binding or a row names and the theme lacks leaves the node its own style, warned once.
- `tungsten check` holds every look a file names to every loaded theme, and every sprite a look names to the manifest.

### 2.6 Openings, and the question's file

- `enter` on any node but a root: `{"from": [-14, 0], "fade": true, "secs": 0.2, "delay": 0.022, "stagger": 0.022}`. It runs once, as the screen is built, eased out, never at a refresh or a reload; `stagger` adds to each of a repeat's rows up to the tenth. `screen_build::enter(world, node)` plays it again under a node: for a glass whose thing changed, and for game over's buttons, which the shell hides until its entrance ends, so an opening from the build would be over unseen.
- A screen whose file has an `enter` takes neither `adopt`'s rise nor `pop`'s fall: its ground is there at once and gone at once. One without keeps both, so the template's motion stands. The game's question has none: it rises and fades as a whole, 6 units, which under a page are 6 px and not 6u.
- When the manifest lists a screen `question`, `Confirm` builds from it: labels `question` and `count`, buttons `yes` and `no`, found by key, the focus on `no`. A file without one of the four is refused by `tungsten check`; at run time the built-in question opens and a warning says why.

### 2.7 One device at a time

`UiRouteSettings::pointer_drives`, off by default. While it is on, a move of the pointer past `drag_threshold` since the last key or pad press makes it the last device, so the corners go; and while the keys or a pad drive, nothing is hovered. The game turns it on, and swaps `ui.cursor`'s sprite for a clear one by the last device.

### 2.8 The template's two screens

- `keybindings.json`: a `screen` of width 760; a `repeat` with `cells`, its head the columns' notes, a row an action: its label, three cells and a Reset, keyed `keys/<action>/<column>`. `saves.json`: a heading, the note, and two repeats, `autosaves` and `slots`, a row a slot: a button with its name and details, and its Delete.
- The states keep what they do; their rows come from providers over a resource the screen owns while it is open (the slots as read, the mode, the cell that waits and its seconds). A provider reads no file.
- Each save row also gives, apart, what a game's own file may lay out: the slot, where he was (`save::summary`), how long ago, how long played, and its state, whose look is `save_<state>`: `ready`, `noted` (an older version's, which asks before it loads), `older`, `newer`, `damaged`, `empty`, `off`. The template's theme holds all seven, since today Rust clears an empty row's fill, quiets its name, and dims a row's details with it; and `delete` and `delete_hot`, muted and in danger, which the provider picks by the row that has the focus, as Rust does each frame.
- Two bindings more on the title: why Continue cannot be pressed (`No save yet`, `Saving is off`), and the newest save's summary. The template's file shows neither.
- Settings turns its tabs on the actions `page_prev` and `page_next` where a game's `input.json` has them; the template's and 01's have not.
- Game over finds its band by the key `band` and its first button in tree order, its gap is the file's, and `reveal` plays the buttons' openings as it shows them, which are none in the template's file.

### 2.9 A game's own menu files

- `READS`, a table in the shell: for each screen file, the keys its Rust looks up, a repeat's row key as `<repeat>/<key>`; and the sizes, the text styles and the looks it asks the theme for, those its row providers name among them. A key the shell's own mount can build is written with it, `normal|difficulty_cards`: the file holds the button or the mount. The template's title has the mount, the game's the three buttons.
- `just repo-check`: the shell's Rust stays the template's, byte for byte. Each of the template's screen files is in the game, either byte for byte or the game's own, which must hold every key of its row in `READS`. The theme is either `shell.json` with the template's structure, or the one the game's `ui.theme` names, which must hold `READS`' sizes, styles and looks. So that the table cannot fall behind, every `UiKey::new("…")` in the shell is in it, and a template test opens each of these screens and holds its row to its tree both ways: each key is there, and each control with a key is in the row. That catches the settings', which the Rust matches as strings (`"master"`), and those in arrays (`PICKS`, `TAB_KEYS`, the bindings' columns).
- `D-35[6]` records it, amending `D-194`, `D-211` and `D-236`, and with it the two clauses the engine's steps change: `D-149`'s, that directional focus reads the layout rects (Step 1), and `D-184`'s UI scale, beside which a page's now stands (Step 5). A game's further screens stay in `assets/ui/game/`, as 01's do. 01 changes nothing.

### 2.10 Stand-ins: the contract with Step 8d

One family, `ui`, in `tools/placeholders.py`: each picture flat, in the middle step of its part's ramp in `ui.md`, with its line a pixel wide, and a shape of its own for each sign. A sign is cut in three tones of its colour, so each colour is a picture and nothing is tinted. The names and sizes are fixed here, since the game's Rust and data hold those of the signs, the beads, the lights, him and the flames; 8d draws over them, and may add a paper a row by adding looks.

| Sprites (`nearest`) | Size in px |
| --- | --- |
| `ui_page_title`, `_menus`, `_notebook`: the iron, its shaft and its glass | 1280 × 720 |
| `ui_column`: the iron beside the world | 526 × 720 |
| `ui_tabs`; `ui_tab_on` (sliced) | 660 × 38; 46 × 32 |
| `ui_menu`, `ui_menu_lit`, `_low`, `_on`, `_dark` (sliced, as the next two) | 424 × 60 |
| `ui_entry` and the same four, and `_dark_lit` | 572 × 58 |
| `ui_slip` and the same four | 346 × 74 |
| `ui_focus` (sliced at 16) | 48 × 48 |
| `ui_pane` (a question's), `ui_tile` (the hour, a notice, a tooltip), `ui_mark_noted`, `_mind`, `_failing`, `_once` (sliced) | 455 × 132; 46 × 46 |
| `ui_skill`, `ui_skill_lit`, `_no`, `ui_light_fuel`, `ui_light_corruption` | 62 × 74 |
| `ui_bead`, `_low`, `_off` | 26 × 18 |
| `ui_sign_<page>`, bright, `_rest` and `_shut` (at 72 and 42 %), `_rail` and `_rail_on`, for `body`, `skills`, `notebook`, `map`, `law`; `ui_sign_body_empty`, the heart where he is hurt | 42 × 42; on the rail 28 × 28 |
| `ui_sign_<skill>` and `_dim`, for `saw`, `gun`, `litany`, `wrack` | 42 × 42 |
| `ui_sign_<need>_<grade>`, for `food`, `rest`, `spirit`, `corruption` in `noted`, `mind`, `failing`, `once` | 28 × 28 |
| `ui_him_0`–`3`; `ui_flame_0`–`5`; `ui_halo` | 200 × 416; 18 × 34; 150 × 150 |
| `ui_print` (the fixture's); `ui_diamond`, `ui_chevron`, `ui_joint` | 420 × 160; 13 × 13 |
| `ui_pointer`, its tip at (2, 2); `ui_pointer_none` | 30 × 36; 1 × 1 |

### 2.11 The menus

- `sexton.json`, the theme: `ui.md`'s colours as tokens, each row of its table of faces a text style, a look a part, the sizes `READS` names, and until Step 10 every size and text style the template's files ask for. The faces' families: `grenze` (three files), `gotisch`, `jacquard24`, `jacquard12`; `grenze` is the fallback. Inter and Source Serif 4 leave with the template's theme.
- Each menu is a `root` on the popup layer: the ground, then its page in the middle. Its slips lie in a `scroll`, since five of them do not fit 720 px at 200 % words. A relief name is stacked labels of one text, a pixel or two apart; the game's name comes from `game_title`.
- A slip's reason is a label of its own, shown by the binding that rules the slip out. A setting's row is a `group` with `bind.enabled`, so its caption and number dim with its control.
- New Game's three difficulties are buttons keyed `easy`, `normal` and `hard` in the file, each with three pips and its health, bound to the game's own number; the shell's mount stays the template's.
- Keys: `page_prev` (Q, LB), `page_next` (E, RB) and `page_sort` (T, North) join `input.json`, without a label; LB and RB leave `ui_prev` and `ui_next`.
- A new feature, `look`, holds what is no file's: the pointer's swap, his four frames and the flames', and the shift of paper under the pointer.

### 2.12 The HUD

- `hud.json`, a `root` on the game layer that is not modal: the signs, the hour, the marks (a repeat), the beads (a repeat), the line over them, the news, the skills (a repeat of four). `prompt.json`, a root of its own that `anchor_to_world` hangs over what he can use.
- It refreshes ten times a game second and at once on `hud::refresh`; a skill's light, which is a clipped picture as high as its fuel, and its hairline move each frame, in Rust.
- A skill's count is its fuel over its cost, rounded down. Corruption's has none, and a notch at each band. The row comes with a foe his own `Perception` sees, a blow, a skill's action or the pointer over its place, and goes four game seconds after the last.
- Marks: food, rest and spirit once a band holds or its time is within six hours, their words the band and its time; corruption by its stage. A mark's words show for 3.6 s when it comes or worsens, and under the pointer.
- Signs are buttons that take no focus, so no key of the game's goes to them. Only the notebook's opens; the others are dim. The heart shows his health.
- The prompt: the key, the deed, and the price from the advert a press would run (its hours, its stock); or why not, in red: no place, no stock, an empty board. For the last, the board's `when` leaves its `interactable`, and its advert's stock refuses the press as it does now. The kit's own label is taken back by one line after `INTERACT_PROMPT`, logged as worked around.

### 2.13 The notebook

- `notebook.json` is the notebook's page: the rail with five names, of which only his own page opens; the groups, a repeat, by day or by person, `page_sort` between them; the list, a `scroll` of entries, newest first; the glass, with the title, who and how, and a mount for the causes. The other account's frame is in the fixture alone.
- `Entry` gains `read`, defaulting to false on an older save; the schema stays 9. An entry is read once it has stood on the glass.
- To stand on an entry or a group is to pick it. Right goes to the glass's nearest cause that opens, left back to what is chosen, as explicit neighbours set after each pick; accept on what is chosen does the same. Back goes from a followed cause to where it was followed from, then to the list, then closes. North opens the notebook, then sorts; N closes it.
- The causes are a mount: the mockup's `pack` and `tracery` (`cabinet.js:50-93`) in Rust, the lines and joints one mesh, each cause that has an entry a button with the look `cause`. The tree measures the panes: they are built hidden, and placed and shown on the frame after, from their laid-out sizes. Its short words are the parish's data, by kind of event. A cause of an event he has not entered, or of none, is words.
- The game registers `notebook` as a screen by name (`tungsten::screens::register`), so a script's `screen` step and `render --screen notebook` open its state and not the bare file.
- `Row.line` and `Row.because` stay, for the probe and its scripts.

### 2.14 What stays Rust, for `ui.md`'s last paragraph

The tracery, a light cut at its fuel's height, neighbours that are not the nearest, moves that answer play (a shake, a flash, a slide of words), frames that turn by a clock, and what hangs over a thing in the world. Lists, pictures, the menus' rows, the corners and the opening moves are the file's from here on.

## 3. Steps

`CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`. **Every code step** also passes `just check` (format, clippy and the tests of every crate, example and the template) and `just repo-check` → exit 0; with a public item changed, `just api`, then `just api-check` → exit 0; and `/code-review medium` on its diff. **Steps 1–7** also: `bash scripts/template-check.sh`, and `just visual` with no golden retaken → exit 0. **Steps 8–12** also: `just sexton-check` → exit 0. Heavy builds run capped, one at a time (`systemd-run --user --scope -p MemoryMax=10G`, `CARGO_BUILD_JOBS=2` for `just check`). A test's name below is the step's to keep or better; what it proves is not.

What has cost earlier plans a run, for this one's ground:

- The schedule gains no system in the engine: the router's work goes into `ui_route`, the openings into the build. A new system moves every counter guard. So does a larger `UiTree` (the app boxes it again each frame it paints), `Theme` or `PaintCommand`: a flag of the tree takes its padding, what a theme names goes behind `Theme::names`, and a picture is an image command like any other.
- The CLI embeds the template from the git index: stage a new or deleted template file before its tests run. Its tests also hold the template's and 01's screen files to `ScreenFile::to_canonical`.
- 01's copies are its generator's: run it, never edit them. It refuses a colour of the template's theme that its `THEME_COLORS` lacks. An empty save's fill is `#00000000`, since the template's `an_empty_row_reads_quieter` holds `[0; 4]`, so `#000000` joins that map. It also needs Pillow, which this machine's Python lacks: a venv in the scratchpad from `examples/01_platformer/tools/requirements.txt`, first on `PATH`.
- The first key after a click is the game's (`D-149`), so a test of the keys starts with one press more, or with the pad.
- The harness settles an opening only by steps (`super::settle`); `UiHarness::find` sees shown nodes alone; a script run in the harness lays out no UI.
- `screens::open` refuses while a request waits.
- UI colours blend in linear light: a dark over a screen at 72 % reads lighter than in the browser the mockup ran in. The still decides, and `ui.md` keeps the number that was accepted by eye.

### Step 1: A `scroll` node

- **Files:** Step 1's list in the header; row 48 of the forced-change log.
- **Change:** §2.3. `status: in progress` lands here.
- **Done-when:** the tests hold that a file's `scroll` clips its rows, moves by the wheel, by a drag of its thumb, by Down and by the D-pad, and shows the focused row (`a_scroll_node_clips_scrolls_by_each_input_and_follows_the_focus`); that Down in a list reaches its hidden next row before a nearer control outside, that a hidden row of another list is never the target, that in nested lists the inner one is left for the outer before the scope, and that a wrap in a scrolled list of rows one under another reaches its end row; that a focus set on a control with no box yet is in view after the layout that gives it one, in a panel laid out before too. `rg -n '"scroll"' docs/assets.md` finds the kind.
- **Commit:** `feat(ui): a scroll node in screen files, with a thumb that drags`
- **Moves:** `api/tungsten-core.txt`; one line of `focus_scrolls_into_view_from_focus_next_and_from_a_games_focus` (core's `scroll.rs`), "nor at the layout", which becomes the new rule; its line before a layout stands. Every other focus and scroll test passes unedited.

### Step 2: Rows refreshed in place

- **Files:** Step 2's list; row 49.
- **Change:** §2.4.
- **Done-when:** the tests hold that a changed field keeps every node's ID, the focus and a running capture; that an added row rebuilds and the focus returns by key, in view once laid out; that each of its three row fields writes at build and in place; that a row disabled or hidden in the middle of a capture or a slider's drag ends it, with no activation after; that `cells` puts two rows' cells in one grid under a head built once, and that a row node with any other field is refused with its path.
- **Commit:** `feat(ui): repeat rows refresh in place and take their state by field`
- **Moves:** `api/tungsten-core.txt`.

### Step 3: Looks in a theme

- **Files:** Step 3's list; row 50.
- **Change:** §2.5.
- **Done-when:** the tests hold, on the paint list, that a picture replaces the fill and changes with each state, that a frame is drawn outside the box only while focus shows, and that a disabled look applies alone; that a label's ink follows its slip's state and its own override wins; that a row's `look_field` writes at build and in place; that a theme without looks paints the same commands as before; that a toast and a tooltip take their looks where the theme has them; that `tungsten check` names an unknown look and a look's unknown sprite. `Node` and `UiTree` are at most their pinned sizes.
- **Commit:** `feat(ui): looks in a theme: pictures, frames and inks by state`
- **Moves:** `api/tungsten-core.txt`; a pinned size, only downward.

### Step 4: Openings, and the question's file

- **Files:** Step 4's list; row 51.
- **Change:** §2.6.
- **Done-when:** the tests hold that a node with `enter` starts at its offset, waits its delay and ends in place, and that a refresh and a reload start nothing; that a screen with one keeps its root still from its first frame and is gone the frame it is popped, and that one without rises as before; that a question built from a file asks, counts down and focuses `no`, and that a file short of a key is refused by `tungsten check`.
- **Commit:** `feat(ui): opening moves in screen files, and a question from one`
- **Moves:** `api/tungsten{,-core}.txt`.

### Step 5: The page's scale, and one device at a time

- **Files:** Step 5's list; row 52.
- **Change:** §2.2, §2.7.
- **Done-when:** the tests hold the five windows of §2.2 at an OS scale of 1 and 1.75 alike; the words' scale at UI 2 × text 2 and at 0.5 × 0.5, and as today without a page; that `page` beside `scale` is refused; that under a page a box at a half pixel is painted on a whole one, an image in a smaller box fills it, and a sliced one keeps its box with every cut on a whole pixel, at 0.8 and while its node moves; that with `pointer_drives` a move hides the focus mark and a key ends the hover, and that without it neither happens.
- **Commit:** `feat(ui): a page scale in whole texels, and one device at a time`
- **Moves:** `api/tungsten{,-core}.txt`.

### Step 6: The template's key bindings and saves from files

- **Files:** Step 6's list; row 53.
- **Change:** §2.8. First, at the parent commit, the stills: one script, kept in `target/sexton/ui-parts/`, walks the title, New Game, the five settings tabs, the key bindings at rest and with a cell waiting, the saves in both modes with one save made, a question, pause and game over, in `examples/01_platformer` and in `examples/04_sexton`, whose theme is still the template's, at 1280 × 720 and at 1920 × 1080. It runs twice there, each time on an empty `TUNGSTEN_USER_DIR`, and a still that does not repeat is taken at another frame until it does: a script pins every clock but the wall's, which a save's age reads ("just now" for a minute). The same script after.
- **Done-when:** `cmp` on each pair of stills → exit 0. A template test holds that both screens are built from their files (`the_key_bindings_and_the_saves_are_built_from_their_files`); one gives each of the seven save states and finds its look on the row and in the theme, `delete` and `delete_hot` too, which one save's stills cannot; and the template's tests of a capture, a swap, a Reset, a delete, an overwrite and the accessible names pass unedited but for the keys. `just level-check` → exit 0. `tokei templates/basic/src/shell -t Rust -o json | jq .Rust.code` ≤ 2900.
- **Commit:** `feat(template): the key bindings and the saves from screen files`
- **Moves:** the shell's bytes in three places; the template's files and theme in two.

### Step 7: A game's own menu files

- **Files:** Step 7's list; row 54.
- **Change:** §2.9. The decision through the tungsten-decision skill. `04/AGENTS.md`'s line on the shell says what is the template's (the Rust) and what is the game's (its menu files and theme, holding `READS`' names). `tb/AGENTS.md` gives up as many bytes as it takes.
- **Done-when:** `python3 -B scripts/test-check-repo.py` → exit 0, with cases that a game's own menu file passes, that one without a key of `READS` fails naming the file and the key, that a game's own theme passes and one without a size or a look of `READS` fails, that a changed byte of the shell's Rust still fails, and that a key the shell reads outside `READS` fails. A template test holds each of these screens' rows to its tree both ways (§2.9). `just ctx` and `just script-test` → exit 0; the shell ≤ 2,900.
- **Commit:** `feat(template): menu files and a theme that a game may make its own`
- **Moves:** the shell's bytes in three places.

### Step 8: Faces, theme, stand-ins, the parts' fixture

- **Files:** Step 8's list; a row for the fonts only if the engine forces one.
- **Change:** §2.10, §2.11's first point, `ui.page`. The six font files from the commits of A21, each checked against its SHA-256 in the evidence log's row 0, each folder with its licence. `ui.theme` becomes `sexton` and the template's theme file goes; the menus not yet redone wear the new theme until their step. `fit.rs`'s matrix takes the page's viewports, with 1024 × 576 and 2560 × 1440 added; `screens.rs` and `fit.rs`'s `assert_fits` set their scales as the matrix does, through `Settings` and `apply_settings`, since under a page `ScaleFactor` alone moves no word; `shipped_ui_scale` goes with `ui.scale`. `the_keybindings_card_scrolls_only_when_it_must`, which wants a scroll at the OS scale 1.75 and none at 1, now holds one range at both and a longer one at words of 200 %. `tests/fixtures/parts.json`: one screen, every text literal, of each part a file can hold: the ground, the rail, groups, a list with its track, entries new and read, a slip, the print, a title, a gauge, a band, lines, two deeds, the other account, a difficulty, a setting of each control, a save row, a mark, the hour, a skill, beads.
- **Done-when:** a test loads the fixture into a World with no binding, builds it with no warning, fits it at words of 50, 100 and 200 %, and reaches each control that can take focus by the D-pad alone (`a_screen_made_of_the_parts_needs_no_rust`). Each row of the fit matrix asserts the words' scale it gives, UI 2 × text 0.5 among them. `CLI check` → exit 0. `CLI render --screen settings -o target/tungsten/review/ui/settings-interim.png` → exit 0, the new faces in it.
- **Commit:** `feat(sexton): the parts' theme, faces and flat stand-ins`

### Step 9: The menus the owner has not seen

- **Files:** Step 9's list.
- **Change:** `pause.json`, `game_over.json` and `saves.json` of the game's own, `question.json`, the looks `notice` and `tooltip` (pause's Save gets one, which says what its slots are), `ui.cursor` with its swap, and `scripts/menus.json`, which walks to each and captures it. From here on `fit.rs` finds what it checks by key and not as a root's first child, which is the ground now: `one_liners`' names here and in Step 10, the bindings' list in Step 10; and it fails on a screen that has one and gives none. Then the first stills go to the owner, linked: these seven at 1280 × 720, and pause and the saves at 1920 × 1080. Nothing waits for an answer (`D-150`): a default they turn down later is changed in `ui.md`, the theme and the file by whichever step is open.
- **Done-when:** the tests hold that each of the three opens from the game's own file; that pause's Save, with saving off, cannot be pressed and says why; that a question opens on its safe answer, by keys and by pad; that every control of each is reached by the D-pad from where it opens, and that up from the saves' deed is the last save in view; that game over's slips slide as they appear and not before; that each fits the matrix. `CLI run --script scripts/menus.json` → exit 0, its stills linked in the evidence log.
- **Commit:** `feat(sexton): pause, game over, saves and questions in its own look`

### Step 10: The menus the owner accepted

- **Files:** Step 10's list.
- **Change:** `title.json`, `settings.json` and `keybindings.json` of the game's own, §2.11's keys, him and the flames, and a tooltip on each setting whose name is not enough; `scripts/menus.json` goes on through them.
- **Done-when:** the tests hold that each opens from the game's own file; that Continue without a save, and with saving off, says why; that Q, E, LB and RB turn the settings' tabs; that a binding still waits, swaps after a question and resets; that every control of each is reached by the D-pad; that each fits the matrix. `CLI run --script scripts/menus.json` → exit 0, a still of each linked beside round 5's.
- **Commit:** `feat(sexton): title, new game, settings and key bindings in its look`

### Step 11: The HUD

- **Files:** Step 11's list; a row for the kit's prompt, worked around.
- **Change:** §2.12. `Hud`, its `Row` and the parish's `hud.rows` go with the grid they were; `systems::line` and its words stay, since the annals and two tests read them. `every_screen_file_fits` opens each listed file as a modal screen, which `hud` and `prompt` are not: it takes only those a data screen opens, and the fit matrix holds these two in play.
- **Done-when:** the tests hold a count and a light for each fuel, and a refusal's reason; a bead lost at a blow and red at two; a need's mark at its band with its time, and none while all is well; the row that comes with a foe in sight and goes after four seconds; a click over a mark and a skill that still walks him, and one on the notebook's sign that opens it; a prompt with its price, and the empty board's reason; news for a new entry; that what struck him unseen is still not named; that the HUD fits the matrix. `CLI run --script scripts/sortie.json` → exit 0 with a capture in its fight, linked.
- **Commit:** `feat(sexton): the hud on the screens' parts`

### Step 12: The notebook

- **Files:** Step 12's list.
- **Change:** §2.13.
- **Done-when:** the tests hold that it opens, by N and by its name alike (`screens::open`), on the newest entry, in view, marked read; that a save from before `read` loads; that a sort by person groups by whom the event names; that a cause with an entry opens it and back returns; that a cause he has no entry for is words; that every control is reached by the D-pad; that it fits the matrix. No Rust-built scroll is left: `rg -n 'scroll_panel|widgets::screen\(' examples/04_sexton/src/features; test $? -eq 1` → exit 0. `CLI render --screen notebook -o target/tungsten/review/ui/notebook.png` → exit 0, and a still of a run with two linked events through `CLI run --script`, both linked.
- **Commit:** `feat(sexton): the notebook on the screens' parts`

### Step 13: Close

- **Files:** Step 13's list.
- **Change:** `ui.md`: each line of "Not seen yet" this plan settled moves to its place in the file, and its last paragraph becomes §2.14. The roadmap's evidence row for 8c with each still, its Plan line in the form of 8a's, and its log checked for a row a change; the Now line on Step 8d; follow-ups to known issues; this plan deleted. If Step 7 was skipped, its decision is written here for what did land.
- **Done-when:** `just ctx`, `just repo-check`, `just status` → exit 0, no document naming the plan's file.
- **Commit:** `docs: close ui-parts, sexton step 8c landed`

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Under a page the UI scale and the text scale both move the words. Keep two sliders? | Keep both, as `ui.md`'s line says; the owner sees them in Step 10's still |
| Q2 | The notebook by place, and the other account? | Step 17, which the roadmap gives both; sorting has day and person until then |
| Q3 | How near is "about to turn" for a need's mark? | Six world hours before its band; a number in the parish's data |
| Q4 | May a player rebind the pages' keys? | Not before Step 10, which settles the fight's keys: Q and E already mean two things |
| Q5 | Does a mark's or a skill's name show under the pointer, as a tooltip? | A mark's words do; a skill's sign and key are enough |

## 5. Invariants

**May move:** `api/tungsten.txt`, `api/tungsten-core.txt`; the shell's Rust in three places; the template's screen files, manifest and theme and 01's copies of them; `UiTree`'s and `Node`'s pinned sizes, downward; a counter guard of 02 or of the views, by the step that forces it with its reason; `04/`'s HUD, notebook and menu tests, as their screens go; 03's inventory's moves between its grid and its buttons (§2.3); `ui.md`, its settled lines alone.

**Must not move:** a pixel of the template's or 01's screens, but for a card that left its focus out of view as it opened or as its rows were rebuilt, and now shows it; the focus order of either; a golden; `ui_screens`' version, 1; a file, theme or config of a game that uses none of the new fields; save schema 9 and the saves it loads; the shell's Rust between its three copies; the `notebook` probe; any world system's result; the kit.

## 6. Stop conditions

- A still of Step 6 differs and the difference is not a mistake to fix in the step: stop it.
- A mechanism of §2.2–2.7 needs a second one that is not here, or a gap turns out a size larger than its row of SX52: the step stops, and the game's Rust takes the gap, logged as worked around, if it can.
- The shell passes 2,900 code lines.
- A test of the template's behaviour (a capture, a swap, a delete) needs its expectation changed and not its key.
- What stands on what: 6 on 2 and 3; 7 on 6; 8 on 1, 3, 5 and 7; 9 to 12 on 8. Without 4 no file has an `enter` and no Rust plays one (6's `reveal`, 12's glass), 9 leaves out the question's file and the test of game over's slips, the screens open with the template's rise, and the rest goes on.

## 7. Critique

gpt-6.3-astra at xhigh with the repository (output cap 2500, a focus file, 20 commands), 2026-12-23, on the plan at `12dfbf01` before its commit: 199.9 s, tokens in 980,586 (cached 916,725), out 6,445; the 5-hour window 0 → 6 %, the week 15 → 16 %.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | `READS` asks the template's title for the three difficulty buttons its Rust builds in a mount, and the literal check misses keys in arrays | `title.json:152`; `tb/src/shell/title.rs:77-92`, `:234`; `settings.rs:39`, `:548` | Confirmed | §2.9: a key a mount can build is written with it, either passes; a template test holds the arrays' keys |
| 2 | Step 2 tests `look_field` before looks exist, and Step 6 is said to stand on 1 and 2 though its rows need looks | §2.4, §2.8, §6 | Confirmed | `look_field` and its test in Step 3; 6 on 2 and 3 |
| 3 | Up from the saves' deed skips the last save when the list has it out of view | `ui.md:265`; `core/ui/focus.rs:268-293` | Confirmed; not an explicit neighbour, which the shell's Rust would have to set for one game | §2.3 and Step 9: up goes to the last save in view, as every press goes to the nearest; `ui.md`'s line says so |
| 4 | A shared card proves nothing of a wrap, whose start moves; nested panels have no order | `core/ui/focus.rs:52-60`, `:284-293`; no caller of `set_focus_wrap` outside core's tests | In part: no screen wraps, so no order of today's moves | §2.3: the start is the scope's edge or behind the farthest box past it; the search goes panel by panel outward; a nested test in Step 1 |
| 5 | An existing test holds the offset at 0 after a first layout with the focus set | `core/tests/ui/scroll.rs:423-430` | Confirmed (A4 cites it) | Step 1's Moves names the one line that changes |
| 6 | A row kept in place may be disabled or hidden in the middle of a capture or a drag | `core/ui/focus.rs:95-99`; `core/ui/route.rs:1298-1322` | Confirmed | §2.4: it loses them, as any control; a test in Step 2 |
| 7 | A sliced image's cuts fall between pixels at 0.8 | `core/ui/paint.rs:661-706` | Confirmed | §2.2 and Step 5: the cuts on whole pixels too |
| 8 | Step 6 compares stills that clocks move | `saves.rs:265-275`; `core/ui/route.rs:373-420`; `core/script.rs:2433` | In part: the countdown and the entrance run on the script's pinned dt, a save's age on the wall clock | Step 6: two runs at the parent, each on an empty user folder, and only a still that repeats is compared |
| 9 | Game over's openings end before its buttons show | `tb/src/shell/mod.rs:767-771`; `game_over.rs:60-82` | Confirmed | §2.6, §2.8: `reveal` plays them; a test in Step 9 |
| 10 | Under a page the fit tests that set `ScaleFactor` alone hold one text size under two names | `04/tests/game/screens.rs:35-38`, `fit.rs:26-28`, `main.rs:83-90` | Confirmed | Step 8: both through `Settings`, and each row asserts the words' scale |

Found by the author meanwhile, and changed: a save an older version wrote and this one still loads is a state of its own (`noted`), a Delete's colour follows its row's focus, a sign at rest and one not yet his are pictures (§2.8, §2.10); the notebook is registered as a screen by name, and `every_screen_file_fits` takes only what a data screen opens (§2.12, §2.13).

Round 2, the same model and effort (output cap 2500, a focus file, 14 commands), 2026-12-23, on the plan with round 1's changes and without this section: 202.9 s, tokens in 631,273 (cached 581,392), out 6,749; the 5-hour window 6 → 12 %, the week 16 → 17 %.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | The test of the key bindings' card wants a scroll at the OS scale 1.75 and none at 1, which a page makes one case | `04/tests/game/fit.rs:222-248` | Confirmed | Step 8: one range at both, a longer one at words of 200 % |
| 2.2 | §6 lets Step 6 run without Step 4, whose `screen_build::enter` its `reveal` calls | §2.8; `tb/src/shell/game_over.rs:71-79` | Confirmed | §6 says what goes without Step 4, step by step |
| 2.3 | The settings match their keys as strings, which neither check of `READS` sees | `tb/src/shell/settings.rs:349-430`, `:551` | Confirmed | §2.9, Step 7: a template test opens each screen and holds its row and its tree to each other both ways, which takes the arrays' test in |
| 2.4 | The one-line check finds a name as the first child of the root's first child, which is the ground in the game's files, and then checks nothing | `04/tests/game/fit.rs:154-162` | Confirmed; the bindings' card is found the same way | Step 9: found by key, and a screen that has one and gives none fails |
| 2.5 | One save's stills show two of the seven states, and an unknown look only warns | `tb/src/shell/saves.rs:209-223`; §2.5 | Confirmed | Step 6: a test gives each state its look; `READS` holds a game's theme to the looks too |
| 2.6 | A render of `notebook` passes with the bare file as well | `umb/screens/mod.rs:217-233`; `tools/cli/src/render.rs:212-215` | Confirmed | Step 12: opened by its name, it marks the newest entry read |
| 2.7 | A wrap from behind the farthest box misses an end row that stands far to the side | `core/ui/focus.rs:71-89` | Confirmed; that is `D-149`'s score, which stays | §2.3, Step 1: promised for rows one under another alone |

Found by the author beside it, and changed: a row just rebuilt has no box when focus comes back to it, so its list would not follow (§2.3, Steps 1 and 2); the focus order does change in one screen, 03's inventory (§2.3); the template's test of an empty save holds a fill of `[0; 4]`, so `THEME_COLORS` gains `#000000` (§3's traps); `D-149` and `D-184` have a clause each that Steps 1 and 5 change (§2.9). No finding is open.

## Evidence log

| Step | Date | Status | Evidence |
| --- | --- | --- | --- |
| 0 | 2026-12-23 | read | The six faces, fetched and parsed at plan time. SHA-256: `Grenze-Medium.ttf` `cf136aefa6f99dafccd73e8efb39326f3b9e81655ffbf3e6361f3509ba466d92`; `Grenze-SemiBold.ttf` `7223d6be037bcaa62ea5db260940f5e3517b2f78cdb94823a496d83b1fc9b0f0`; `Grenze-Italic.ttf` `88f34fc1373bdb4b57b7aab33e920d7785b6900efca0852d6c543363e952d223`; `GrenzeGotisch-Medium.ttf` `54d41a991d67a081c35d51bdaf2df31a080116a2864fcccdb4a4933fbc91b861`; Jacquard 24 `8e5b1bdb8b6087d6175f1d9edd2634e38b10fb109c0955c24ad55272a866ed49`; Jacquard 12 `b1560583565a37f3d3a25cf2572df3efd2d773ecdcbb459dcd7ea0398cb840d1` |
| 1 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings`, `7496 tests run: 7496 passed (5 slow), 73 skipped`, the doc tests, `just ctx`, `just repo-check`, `just api-check` (`Public API snapshots current: 4 crates, the kit's components and the command line`; `api/tungsten-core.txt` alone moved), `just visual` (no golden retaken), `bash scripts/template-check.sh` (`Run --script (30 frames, one capture, one assert): OK`). The clauses: clip, wheel, thumb, Down, D-pad and the focused row in `a_scroll_node_clips_scrolls_by_each_input_and_follows_the_focus`; the list's order in `down_in_a_list_reaches_its_hidden_next_row_before_a_nearer_control_outside`, `a_hidden_row_of_another_list_is_never_the_target`, `nested_lists_leave_the_inner_one_for_the_outer_before_the_scope` and `a_wrap_in_a_scrolled_list_of_rows_reaches_its_end_row`; a focus with no box in `a_focus_with_no_box_comes_into_view_at_the_layout_that_gives_it_one`; `rg -n '"scroll"' docs/assets.md` → line 27. `/code-review medium`: six findings, all right, all fixed, each with a test: a wrap past a list went to a hidden row (panels now stand as one box, from the outside in); a tooltip could open while a thumb is held (`captured()` gives the panel); a click that ended in the thumb's strip was lost (the thumb is asked only with nothing captured); Down on a list's end row stepped sideways (a list holds the search only while it has a control past the focused box); a list jumped under a held thumb after the wheel or a new row (the drag is relative); an offset set before the first layout lost to an earlier focus (the later call wins). The first full run failed one of the step's own tests, `210 for 206.83673`: a thumb's overshoot outlived a list that shrank and grew back; fixed, and the run above is after it, the API's and the pixels' before it, since the fix touches private items and a held thumb alone. Forced: the kinds' count in core's `screen_file` test, 20 → 21. The one line the step's Moves names moved, no other old test |
| 2 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings` (its first run failed on one lint in a new test, fixed), `7508 tests run: 7508 passed (3 slow), 73 skipped`, the doc tests, `just ctx`, `just repo-check`, `just api` with its check (`api/tungsten-core.txt` alone moved), `just visual` (no golden retaken), `bash scripts/template-check.sh` (`Template check passed`). The first full run was stopped: three builds went over their own memory caps (`exit -15`), not over the code; the run above has fewer jobs. The clauses: a changed field keeps every node, the focus, a press and a capture in `a_changed_field_keeps_the_nodes_the_focus_and_what_the_router_holds`; the focus back by key, in view, in `rebuilt_rows_take_the_focus_back_by_key_in_view` and `rebuilt_rows_leave_the_way_back_out_of_their_screen`; the fields at build and in place in `a_rows_fields_write_at_build_and_in_place`; a disabled or hidden row's press and capture in `a_row_disabled_or_hidden_ends_what_the_router_holds_on_it`; the grid under its head in `cells_lie_in_one_grid_under_a_head_built_once`; the refusals in `a_repeat_of_cells_fills_whole_lines_of_its_grid` and `a_repeats_row_takes_its_state_by_field`. `/code-review medium`: six findings, five fixed, each with a test or a case: a button with a `field` had no accessible name (it is now the text written); a row's image with an unknown sprite and a `visible_field` was shown; an item's drag outlived the item its slot showed (a change of the row it carries now ends it); an anchored cell passed the check (refused at `layout.anchor`); `visible_field` on a setting row left its caption. One stands: a dialogue node whose choices follow another's with no line between keeps the focus on the same row, since §2.4 gives it back by key, the rows are keyed by index in `crates/tungsten/src/story.rs`, outside the step's files, and no shipped dialogue has such a node (Follow-ups). One old assertion moved that the step's Moves do not name: the end of `a_repeat_rebuilds_only_when_its_rows_change` now holds that a changed field keeps the nodes and that a row added, removed or moved builds them anew, which is §2.4's own rule |
| 3 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings`, `7528 tests run: 7528 passed (5 slow), 73 skipped`, the doc tests, `just ctx`, `just repo-check`, `just api` with its check (`api/tungsten-core.txt` alone moved), `just visual` (no golden retaken; its six runs 7, 12, 1, 6, 15 and 1 passed, none failed), `bash scripts/template-check.sh` (`Template check passed`). A first set was stopped by hand at its build, to put the review's fixes in; all of the above ran after them but `just ctx`, which reads no code. The clauses: a picture for the fill, by state, in `a_picture_replaces_the_fill_and_changes_with_each_state`; a frame outside the box while focus shows in `a_frame_lies_outset_from_the_box_only_while_focus_shows`; `disabled` alone in `a_disabled_look_applies_alone`; the inks, and a label's own colour over them, in `an_ink_follows_the_state_of_the_look_over_it_and_a_labels_own_colour_wins`; the binding and the row's field in `a_look_binding_or_row_field_names_the_look`; the rail in `a_tab_rails_open_tab_wears_its_chosen_look`; the toast in `a_toast_takes_the_themes_notice`; the tooltip in `a_text_tooltip_takes_the_themes_look_style_and_width`; the check in `an_unknown_look_and_a_looks_unknown_sprite_fail_the_check`. `/code-review medium`: three findings, all right. Two fixed, each with a test: a reload left a look and a style its file no longer names on the kept root, and took what `bind.look` had written for the root's own; a `look` on a `screen` lay under its scrim, unseen, and is refused, the binding too. One stands, older than this plan (`68ea5a2a`) and outside the step's files: `scripts/perf.py`'s build record (Follow-ups). Moves: `Node`'s pin 736 → 728; `tungsten describe`'s version 3 → 4 with its test's name; `api/tungsten-core.txt`; no other old test |
| 4 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings`, `7539 tests run: 7539 passed (3 slow), 73 skipped`, the doc tests, `just ctx`, `just repo-check`, `just api` with its check (`api/tungsten.txt` and `api/tungsten-core.txt` moved), `just visual` (its six runs 7, 12, 1, 6, 15 and 1 passed, no golden retaken), `bash scripts/template-check.sh` on its second run. Its first ended in exit 1 at its last stage, `error: the copy's tests list no 'test burning::burning_grants_its_tag_for_three_seconds ... ok'`, over a `cargo test` that had exited 0: a log line had split the listed one, a flake of the script's own (Follow-ups); the whole check ran again on the same files. A first set was stopped by hand at its build, to put the review's fix in; all of the above ran after it. The clauses: an `enter` starts at its offset, waits its delay, ends in place in `an_enter_starts_at_its_offset_waits_its_delay_and_ends_in_place`, its delay's remainder in `a_delay_holds_the_start_and_carries_its_remainder`; a refresh and a reload start none in `a_refresh_and_a_reload_start_no_opening`; the rows' stagger in `a_repeats_rows_come_in_one_after_another_up_to_the_tenth`; `screen_build::enter` in `enter_plays_again_what_lies_under_a_node`; a screen with one keeps its root still and is gone the frame it is popped, and one without rises as before, in `a_screen_with_an_enter_stands_still_and_goes_at_once`; the game's own question asks, counts down and stands on `no` in `a_question_is_asked_on_the_games_file`; one short of a part fails the check in `a_question_file_short_of_a_part_fails_the_check` and falls back to the built-in card in `a_question_file_short_of_a_part_asks_on_the_built_in_card`. `/code-review medium`: one finding, right and fixed with its test: a question file's `on` was taken and never run, so the check now refuses one. Moves: `api/tungsten{,-core}.txt`; no old test |
| 5 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings`, `7557 tests run: 7557 passed (3 slow), 73 skipped`, the doc tests, `just ctx`, `just repo-check`, `just api` with its check (`api/tungsten-core.txt` alone moved), `just visual` (its six runs 7, 12, 1, 6, 15 and 1 passed, no golden retaken), `bash scripts/template-check.sh` (`Template check passed`). Three sets came before it: one stopped by hand at its build, to put the review's fixes in; one that ran whole but for its template check, clippy at exit 101 on `UiTree`'s fourth bool (`more than 3 bools in a struct`, now under the repo's usual `allow`) and the rest passing; and one stopped at its start, for the second review's fix. All of the above ran after every fix. The clauses: §2.2's five windows, alike at the OS scales 1 and 1.75, in `a_page_gives_a_unit_whole_pixels_whatever_the_scales`, and in the running app in `the_configured_page_reaches_the_scale_factor_and_the_tree` and `ui_harness_lays_out_a_page_in_whole_pixels`; the words' scale, the UI scale times the text scale held to 0.5–2, in `a_pages_words_take_the_ui_scale_times_the_text_scale` and `under_a_page_the_ui_scale_multiplies_the_words_alone`; a page beside a reference height, a floor or a scale refused in `a_page_stands_without_what_it_replaces`; whole pixels at 0.8 in `a_page_paints_every_root_but_a_debug_one_on_whole_pixels`, `an_image_under_a_page_fills_a_box_under_its_size` and `a_sliced_image_under_a_page_keeps_its_box_and_cuts_on_whole_pixels`; the debug views' size in `debug_views_keep_their_size_under_a_page`; one device at a time in `a_pointer_that_drives_hides_the_focus_by_a_move_and_a_key_ends_its_hover` and `a_pointer_that_comes_from_nowhere_counts_its_move_from_where_it_came`. Beside the step's words, for §2.1's names that shrink to their line and for words of 200 % in boxes that do not grow, all in files the step lists: a shrinking label keeps to a height that holds it (`a_shrinking_label_keeps_to_a_height_that_holds_it`); a label with a text style of its own takes no `shrink` from its button (`a_label_with_a_style_of_its_own_takes_no_shrink_from_its_button`); a box that took its line's width is measured as that one line, an older bug of the engine's (`a_box_as_wide_as_its_line_is_one_line_high`); a rail with `chosen` takes its bars out of the layout, and a rail's `style` and `look` are each tab's (`a_tab_rails_text_style_is_each_tabs_under_what_the_rail_overrides`). 60,000 random trees lay out the same before the three layout changes and with them. `/code-review medium`: five findings, all right. Four fixed, each with a test or a case: a one-line measure of a text cut to `lines` was kept as its whole line (`a_line_cut_short_where_it_was_narrow_is_whole_where_it_is_wide`); a repeat row's image whose name goes empty was shown again by `bind.visible`, from Step 2 (`an_image_whose_name_goes_empty_is_shown_by_no_binding`); a slice's edge of under half a pixel vanished under a page; a shrinking label's height did not hold to the smaller of `height` and `max_height`. One stands, older than this plan: `scripts/perf.py`'s build record (Follow-ups). A second review, of `screen_build.rs` alone after the rail's change: one finding, right and fixed with its test, a rail's own text overrides, `mono` and `danger` lost to the style on its tabs. Moves: `api/tungsten-core.txt`; `UiTree` stays at 3,568 bytes and `Node` at 728; one old assertion, the closed tabs' bars in `a_tab_rails_open_tab_wears_its_chosen_look`, now out of the layout |
| 6 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings`, `7561 tests run: 7561 passed (3 slow), 73 skipped`, the doc tests, `just ctx`, `just repo-check`, `just visual` (its six runs 7, 12, 1, 6, 15 and 1 passed, no golden retaken), `bash scripts/template-check.sh` (`Template check passed`), `just level-check` (`no drift: 24 families, 5492 files and 3123 entries hold`, `tungsten check: no errors`, its 44 tests). `just api`: not run, no public item changed. The stills, `target/sexton/ui-parts/stills.py` in 01 and 04 at 1280 × 720 and 1920 × 1080, twice, each run on an empty user folder: 37 a walk, the listed screens with the capture asked, waited out, moved and scrolled, and a real death. Before, at the parent commit, run against run: `148 the same, 0 not`; after against before by `cmp`: `148 the same, 0 not` in each run, exit 0. The first walk had opened 04's `game_over.json` bare, as a data screen, which skipped the Rust that set its gap of 32 (the file's own now), so that one still differed at both sizes: the walk's fault, not the screen's, and it was changed to die in both games and taken again before and after. Tests: `the_key_bindings_and_the_saves_are_built_from_their_files`, each reloading its open file, in the template and in 04; `each_state_of_a_save_has_its_look`, the seven states in both modes, with `delete` and `delete_hot`. No other test of a capture, a swap, a Reset, a delete, an overwrite or a name was edited. `tokei templates/basic/src/shell -t Rust -o json | jq .Rust.code` → 2406; the shell's ten files are byte-equal in the three places. `/code-review medium`: one finding, right: after an autosave's Delete its row sorts last, the rows are now rebuilt and not rewritten in place, and the focus fell on the first save's Load, where a second press would load what it had been about to ask of. Fixed: the screen keeps the place it stood at, not the widget (`a_deleted_autosave_leaves_the_focus_on_the_next_ones_delete`); all of the above ran after it. Beside §2.8's words: `newest_summary` gives the slot and its age, as `ui.md` has it on Continue. Forced: 01's `THEME_COLORS` in its `generate.py` takes `#000000`, an empty save's clear ground, which its generator refuses unnamed. Moves: the shell's bytes in three places; the files and the theme of the template and of its copies in 01 and 04 |
| 7 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings`, `7562 tests run: 7562 passed (3 slow), 73 skipped`, the doc tests, `just ctx` (the decision index with it), `just script-test`, `just repo-check`, `just visual` (its six runs 7, 12, 1, 6, 15 and 1 passed, no golden retaken), `bash scripts/template-check.sh` (`Template check passed`). `python3 -B scripts/test-check-repo.py` → `Ran 50 tests`, `OK`, exit 0. `just api`: not run, no public item changed. `just level-check`: not run, nothing of 01's generator moved. `tokei templates/basic/src/shell -t Rust -o json | jq .Rust.code` → 2509; the shell's eleven files are byte-equal in the three places; `templates/basic/AGENTS.md` is one byte shorter. The clauses: `test_a_games_own_menu_files_hold_what_the_shell_reads` holds that a game's own menu file passes, with the shell's mount, with the buttons themselves and with them over its card; that one without a key fails by the file's and the key's name; that a game's own theme passes and one without a size or a look fails; that a changed byte of the shell's Rust fails; and that a key outside `READS` does. `the_table_of_what_the_shell_reads_is_what_its_screens_hold` opens the six screens and holds each row to its tree both ways. `/code-review medium`: six findings, all right and all fixed, each with its case. The check did not walk a screen's `over`, where the template's own title has nodes; it took a key on a repeat's row node, which the build passes over for its provider's; a theme no manifest lists was read as the shell's; and a screen that the manifest gives another path passed on the file beside it. The template's test, which goes out with every new game, read the theme from `shell.json` and not from the tree, and failed a game for a control of its own: it asks the tree now, and a game lists such keys in the test's `OWN`. All of the above ran after them. `D-356` amends `D-149`, `D-184`, `D-194`, `D-211` and `D-236`, a marker line under each. Moves: the shell's bytes in three places |
| 8 | 2026-12-23 | landed | The set, each → exit 0: `cargo fmt --check`, clippy `-D warnings`, `7563 tests run: 7563 passed (5 slow), 73 skipped`, the doc tests, `just ctx`, `just repo-check`, `just sexton-check` (`no drift: 10 families, 231 files and 194 entries hold`, `tungsten check: no errors`, `Ran 56 tests`, `OK`). `CLI render --screen settings -o target/tungsten/review/ui/settings-interim.png` → exit 0, the new faces in it ([still](../../../examples/04_sexton/target/tungsten/review/ui/settings-interim.png)). `just api`, `just visual`, the template check: not run, no crate and no template file changed. `a_screen_made_of_the_parts_needs_no_rust` loads `tests/fixtures/parts.json` into a World with no binding, builds it with no warning, fits it at words of 50, 100 and 200 % and reaches every control by the D-pad alone. Each row of the fit matrix asserts its words' scale, UI 2 × text 0.5 among them. The six fonts' SHA-256 are row 0's, 6 of 6. 104 pictures, made by `placeholders.py`. `/code-review medium`: four findings, all in the theme. Two fixed: a control with the focus and the pointer on it at once kept the glass's pale words on paper, since `hovered` and `pressed` of five looks set no inks; and a disabled slip's words were dark on dark paper. Two stand until the step that brings their screen, as the plan has the menus wear the theme until then: a focused slider of the template's `settings.json` shows no mark (Step 10), and the save states and Delete keep the template's colours (Step 9). After the two fixes ran again: Sexton's own tests (`103 passed`), fmt, ctx, repo-check, sexton-check and the render; the other crates' tests, clippy and the doc tests did not, the fix being thirteen lines of the theme file. Outside the step's list: `tests/game/notebook.rs`, forced by `ui.page`: its in-view check read boxes without the scroll's offset. The theme keeps the template's text sizes until Step 10. Paper stands on its ramp's fifth step, `#887a5f`, for the contrast |

## Follow-ups

- A dialogue's choices keep the focus on the same row when a node of choices follows another with no line between: `choice_rows` (`crates/tungsten/src/story.rs`) keys its rows by index, and rebuilt rows give the focus back by key (Step 2). The smallest change keys them by node and index, with the action that reads the row back. To known issues at the close.
- `just perf sitting` (`cmd_sitting`, `scripts/perf.py`) writes the base's build record, `tungsten-built.json`, only once every package is built: a sitting stopped during its builds leaves the old commit's record beside another base's outputs, and a later sitting on the recorded commit runs the wrong binary (found by Step 3's review; `68ea5a2a`). The smallest fix deletes the record before a fresh base's first build. To known issues at the close.
- `scripts/template-check.sh` (its scaffolds' stage, `grep -qxF "test $test ... ok"`) matches whole lines of a `cargo test` whose stderr goes to the same file, and libtest writes a line in pieces: a log line from another test's thread can split it, and the check then fails over passing tests. Step 4's first run did; of 79 runs of the template's own test binary, all exit 0, 30 had split lines, up to 13 of 191. The smallest fix keeps stderr in a file of its own there. To known issues at the close.
