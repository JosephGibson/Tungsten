# Tools: the sessions and the art loop (`sexton` step 8e) — in progress

- **status:** in progress (run from 2026-12-25; step 1 landed 2026-12-24, ahead of it)
- **goal:** Make the sessions and the art loop cheaper before the asset steps ahead (the roadmap's Step 8e). First a command that runs a build under a memory cap, one that prints what a phase's sessions cost, and a trial of shorter outputs. Then, in the tools themselves, the checks this game holds by hand today and the parts its ten builders each wrote, with every picture as it is.
- **non-goals:**
  - A texel moved. Every locked family keeps its files and its lock, and no `asset unlock` runs.
  - Anything a running game reads: `expect` is the checks' alone, and no crate draws differently.
  - The next session review (Step 12a), the answers in §2.8's table, and any other setting of Claude Code.
  - The template's, 01's and 03's generators on the new parts, and `tools/placeholders.py`, the town's own stand-ins, which go as their families land.
  - Two of the log's suggested changes, which would move locked pictures: a `jump` a material and a period on `fbm` (A14). Their rows are paid another way (§2.7).
- **files to touch:** by step.
  - Each step: this plan, and `docs/plans/sexton/roadmap.md` (the rows the step pays, or what it names).
  - Step 1: `scripts/capped.py`, `scripts/test-capped.py` (new), `justfile`, `AGENTS.md`, `docs/validation.md`.
  - Step 2: `scripts/session-review.py`, `scripts/test-session-review.py` (new), `justfile`.
  - Step 3: `.claude/settings.json`, `docs/agent-setup.md`.
  - Step 4: `crates/tungsten-core/src/assets/{contract,manifest,mod}.rs`, `crates/tungsten-core/src/tests/assets/{contract,manifest}.rs`, `crates/tungsten/src/asset_loader/check.rs`, `crates/tungsten/src/tests/check.rs`, `tools/cli/src/{checks,generate,placeholder}.rs`, `tools/cli/src/tests/**`, `examples/04_sexton/tools/families/{engine,lamp,sexton}.json`, `examples/04_sexton/assets/manifest.json`, `examples/04_sexton/tools/{contract.py,README.md}`, `docs/assets.md`, `api/tungsten-core.txt`.
  - Step 5: `tools/cli/src/{args,review,look,family,checks}.rs`, `tools/cli/src/checks/light.rs`, `tools/cli/src/tests/**`, `api/tungsten-cli.txt`, `examples/04_sexton/tools/families/{engine,lamp,sexton,terrain,ui_glass,ui_him,ui_iron,ui_paper,ui_signs}.json` and the `round.txt` in each of their nine folders (deleted), `examples/04_sexton/tools/{contract.py,README.md}`, `docs/{assets,getting-started}.md`.
  - Step 6: `tools/cli/src/{placeholder,generate}.rs`, `tools/cli/src/tests/{placeholder,generate}.rs`, `docs/assets.md`.
  - Step 7: `templates/basic/tools/toolkit/{__init__,ink,sdf,sheet}.py`, `templates/basic/tools/toolkit/{flat,vec}.py` (new), `templates/basic/tools/{test_toolkit.py,README.md}`; the same files under `examples/04_sexton/tools/`; `examples/04_sexton/tools/test_house.py`; `docs/getting-started.md`; `.github/workflows/ci.yml` (one comment); `DECISIONS.md`, `docs/DECISION_INDEX.md`.
  - Step 8: `examples/04_sexton/tools/{engine,lamp,terrain}.py`, `examples/04_sexton/tools/README.md`.
  - Step 9: `examples/04_sexton/tools/{sexton,screens,ui_glass,ui_him,ui_iron,ui_paper,ui_signs}.py`, `examples/04_sexton/tools/test_screens.py` (deleted), `examples/04_sexton/tools/README.md`.
  - Step 10: `ROADMAP.md`; `docs/known-issues.md` (follow-ups only); outside the repository and at the owner's word, `~/.claude/hooks/git-push-guard.sh`; `DECISIONS.md` and `docs/DECISION_INDEX.md` only if Step 7 was skipped.
- **ordered steps:** (1) `just capped`; (2) `just session-review`; (3) the trial of shorter outputs; (4) `expect` holds an anchor's point and a clip's sprites; (5) the review: every scene again, the view's light, a family's look file; (6) placeholders flat and tinted; (7) the toolkit's new parts, in the template and the game; (8) the engine, the lamp and the ground on them; (9) the Sexton and the screens on them; (10) the push guard, asked, and the close.
- **done-when:** every step's done-when passes, quoted in the evidence log. Together they are the roadmap's: `scripts/test-capped.py`, `scripts/test-session-review.py`, `just session-review --since 2026-12-17`, `cargo test --locked -p tungsten-cli`, `just sexton-check`, `contract.py` on its four families and on faulty copies, and `bash scripts/template-check.sh` exit 0; no `round.txt` is left; every locked family is unchanged; and `ROADMAP.md` no longer lists what landed.

Item `sexton` in [ROADMAP.md](../../../ROADMAP.md), Step 8e of [its roadmap](roadmap.md) (§2.5's rows 24–33, 35–37 and 57–59; §2.8; EV-145). Written 2026-12-24 at `bd03577d`. Runs under the [tungsten-plan skill](../../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../../operating-rules.md); this plan records only where it differs.

`T/` is `templates/basic/tools/`, `G/` `examples/04_sexton/`, and `P/` `perf-runs/20261224-tools-probe/`: this plan's prototypes, git-ignored and on this machine alone. `CLI` is `cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli --`. A command "under `PY`" runs with the repository's `target/py/bin` first on `PATH` (Python 3.14, numpy 2.5.5), and "under `PY126`" with `target/py126/bin` (Python 3.12, numpy 1.26.4, CI's); the system's Python has no numpy.

## Context digest

- Steps 1 to 8d landed: the grey box, the look, the dark, the screens' parts and their art, nine locked families of generated pictures. Step 8f, the engine's and the kit's gaps, comes next, and Step 12c draws the people on the toolkit this step widens.
- The first session review (§2.8, 2026-12-24) found art the cost to watch: 11 of the 40 steps left draw. It also found a scope with a memory cap typed out by hand some 300 times, long outputs read back whole, and good pushes refused for a `-q`.
- The forced-change log holds 32 gaps the game worked around. This step pays 16 of them: ten in the toolkit's tracer and ink (24–33), three in the review's checks (35–37), two in the screens' drawing (57, 58) and one in its brief (59).
- Most of it is built. `P/` holds the two scripts with their tests, the toolkit and the ten builders on it, whose 297 files equal the committed ones byte for byte under both numpys, the three family files' new blocks, `contract.py`, and two checks of the steps' own, `frozen.py` and `contract-faults.py`. A run copies them, writes the tests and texts they lack, and reviews them as its own. The Rust of Steps 4 to 6 is read, not built.
- The roadmap's file list lacks what this one adds: `AGENTS.md`, core's manifest and exports, the game's manifest, `test_house.py`, `docs/getting-started.md`, a comment in `ci.yml` and the decision.

## 1. Audit

Read at `bd03577d`.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | Since 2026-12-17 the sessions typed some 315 commands into a scope: caps of 10 GB about half the time, 6 GB, 8 GB and 9 GB for most of the rest. Two in three ran `cargo` or `just`, about 85 of them with a job count, mostly 2; some 45 waited for free memory first, and some 150 wrote a log | The transcripts, counted at plan time |
| A2 | Past `MemoryMax` the kernel ends the scope's largest process and nothing outside it. Under `OOMPolicy=stop` systemd then ends the rest and fails the scope for memory, which KDE shows its user as the whole machine running short: seven such popups on 2026-12-24 were this plan's own probes. Under `continue` the scope never fails, and its `memory.events` holds the count. `systemd-run` fills in the command's own `$NAME`s unless told not to, and exits 1 for a missing command. `just` hands on a recipe's exit code and quoted arguments | Tried; the journal; `P/test-capped.py`; `justfile:5-6` |
| A3 | `scripts/asset-session.py` already reads the transcripts: their folder, times, blocks, subagents and token weights. `just script-test` names each script's test, and CI runs it | `scripts/asset-session.py`; `justfile:80-98` |
| A4 | §2.8's numbers read again by `P/session-review.py` hold in the main and differ in five places: text a call is 794 tokens in Steps 1–5 and 2,432 in 8, 8a and 8c, not 960 and 4,430, which counted a second record of each result; outputs over 16,000 characters 34 %, not 35 %; compactions 0.96 to 2.64 an active hour, not 0.9 to 2.2, with a pause held to five minutes; scopes typed 317, not 550, whose count took repeated records and every mention; 36 sessions and 139 subagents, not 31 and 137, which were picked by hand | Its run of 2026-12-24 |
| A5 | `bashOutputMaxChars` in a project's settings is in force: a longer output comes back as a 2 KB preview with the path of the whole. The default is about 30,000 characters. A failed command's output is not cut. Outputs of Bash over 16,000 are 27 % of the later text, so the trial can save up to about 590 of the 2,432 tokens a call | Tried with Claude Code 2.1.355 in a scratch project |
| A6 | The push guard refused 18 pushes of the right branch: 12 for a closing `2>&1`, 3 for `-q`, 2 for both, 1 for a quoted text | `~/.claude/hooks/git-push-guard.sh`, its `allowed` pattern; the transcripts |
| A7 | `expect`'s `anchor` is a flag, and a clip's block holds its count, timing and looping. The loader's check reads the flag; the review's never reads `anchor` at all | `crates/tungsten-core/src/assets/contract.rs:54-90`, `:165`, `:199`; `crates/tungsten/src/asset_loader/check.rs:677-682`, `:739`; `tools/cli/src/checks.rs:628-735` |
| A8 | `contract.py` holds the 35 points and the 34 clips' sprites as tables of its own. The rest of it stays: sizes, counts, filters, glows, scenes, ramps, normal maps, which checks are on, the third scale | `G/tools/contract.py` (68 lines) |
| A9 | A scene's shot is kept while the hash of its arguments, its family's files and those of the families it uses stands, so a room or another family that moved is not seen. Nine families carry a one-line `round.txt` only to change that hash | `tools/cli/src/review.rs:730-738`, `:840-895` |
| A10 | `lit` measures plain distance. The view lights a fragment by its offset with the y doubled, against a radius √2 as long, and gives `l` that length in the offset's own direction. Read so on the committed frames, the worst `dark` goes: engine 0.614 → 0.584, lamp 0.518 → 0.557, sexton 0.717 → 0.623, terrain 0.373 → 0.259. The worst `clip` is the Sexton's 0.001. Set today, `clip` and `dark`: engine 0.05 and 0.65, lamp 0.3 and 0.6, sexton 0.05 and 0.75, terrain 0.02 and 0.75 | `tools/cli/src/checks/light.rs:202-243`; `assets/shaders/lit_sprite.wgsl:304-317`; `crates/tungsten-render/src/lighting.rs:189-216`; `P/lit.py` |
| A11 | A round copies `docs/art-rubric.md` and the game's `tools/direction.md`, and `look.md` names the two. The five screens' families are judged by `tools/ui.md`, which nothing copies | `tools/cli/src/look.rs:20-32`, `:222-275`; `tools/cli/src/review.rs:488-490`; `tools/cli/src/family.rs:84` |
| A12 | A placeholder is a magenta and black checker of 4 px in a white frame, two pixels in three changing as a camera moves. No game's inventory lists one now | `tools/cli/src/placeholder.rs:56-65`, `:288-310`; `G/tools/outputs.json` |
| A13 | The two toolkits, and their `test_toolkit.py`, are equal byte for byte, and nothing holds them so. Two modules need numpy, and their test names them, as do `test_house.py`, the package's docstring, both READMEs, `docs/getting-started.md` and `D-354` | `diff -r`; `T/test_toolkit.py:467-473`; `G/tools/test_house.py:32-46` |
| A14 | The prototype's builders draw the committed bytes, all 297 files, under both numpys. Row 26's suggested `jump` a material and row 32's period on `fbm` would not: the committed lines and noise are not theirs | `P/run.sh`, `P/run126.sh`, `P/cmp.py` |
| A15 | Today's builders, unchanged, draw the same bytes on the prototype's toolkit: 201 files of eight families and 12 frames of the Sexton's, every clip and facing among them. So the toolkit can land ahead of them, and a game that copied it keeps its art | The same scripts, side `mixed`; `P/sample.py` |
| A16 | `ui_him.py` and `ui_signs.py` take `neighbour`, `cross`, `unit`, `plus`, `minus`, `times` and `Figure.texture` from `sexton.py`, which the new one lacks, and shapes from `screens.py`. `engine.py`, `lamp.py` and `terrain.py` import none of the others | `G/tools/ui_him.py:45-50`, `:120`; `G/tools/ui_signs.py:42-46` |
| A17 | A lock holds a family's files, so a builder, an `expect` block or a check's setting may change under it. `asset build` writes a changed block into the manifest | `D-223`, `D-339` |
| A18 | `AGENTS.md` has 10 bytes left and `docs/LLM_INDEX.md` 14 | `scripts/check-agent-context.py:25-32` |
| A19 | Since 2026-12-13 nine capped builds were killed, under caps of 4 to 9 GB, and none under 10 or more. `just check` peaked at 11.0 GB at most, and 0.123's pre-checks passed at four jobs under 12 GB. Another session's plan, `memory-kills`, read the same and asks four changes of `just capped`: `continue`, no pass for a command that lost a process, 12 GB with four jobs, and a list of what runs through it. §2.1 holds all four | The journal's `memory peak` lines, each beside its command |

## 2. Design

### 2.1 `just capped <command>`

`just capped [--mem GB] [--free GB] [--wait MINUTES] [--tail LINES] <command>`, from `P/capped.py`, standard library only.

- **Its scope.** A systemd user scope of its own, `MemoryMax` at `--mem` (12 GB), a tenth of that in swap, and `CARGO_BUILD_JOBS=4` unless the caller sets it (A19). Past the cap the kernel ends one of its processes and nothing outside it. The last line then says "past its cap", and the exit code is 137 where the command's own would be 0.
- **No popup.** The scope runs under `OOMPolicy=continue`, so it never fails for memory (A2). A shell around the command reads the scope's own count of kills as it ends, by itself, so that no new process has to fit under the cap. A count that can't be read is no pass.
- **Its turn.** It starts once `--free` GB (5) are free and the caps running, with its own, leave 5 GB of the machine's memory; alone, it starts whatever its cap. So two builds take turns. The turns are counted in the user's runtime folder: one count for every checkout, and out of `cargo clean`'s reach. One waits at a time, so a large one is never passed for ever. A wait past `--wait` (30) gives up with 75 and runs nothing, though room comes as it ends.
- **Its end.** Whatever the command started and left running is stopped with it, and so is all of it when `just capped` is stopped or its terminal closes. The command and all it starts inherit the lock on its turn, so its cap stays promised for as long as any of them runs, even if `just capped` itself is killed.
- **Its log.** The whole output goes to `target/capped/<time>-<pid>-<command>.log`. The newest 100 are kept, and any written to in the last day. The last 30 lines, the exit code, the time and the path are printed; a missing command is 127.
- **Where no scope holds a cap**, and inside another capped command, it runs as it is, logged alike.

`docs/validation.md` says what goes through it: workspace builds, `just check`, the kit's tests, release builds and `scripts/template-check.sh` as they are; and with `--mem 3`, so that they run beside one of those, the CLI's tests, `just script-test`, `just level-check` and a game's asset builds, which seldom pass 3 GB.

### 2.2 `just session-review --since <date>`

From `P/session-review.py`, on `asset-session.py`'s readers. A row a step: sessions and subagents, weighted cost and its share, text a call, the share of it in outputs over 16,000 characters, compactions an active hour, scopes typed and capped, pushes refused, outputs cut and later calls that read one; then the forced-change log by status. A command counts as often as a shell would run it: a search, a note, a quoted text or a script it writes that names one counts for nothing. `--until` closes the range and `--sessions` adds a row a session. A session belongs to the step whose plan its first prompt names. It prints numbers and the first 60 characters of a prompt, and writes nothing. Its test writes its own transcript, so nothing of a real one enters the repository.

§2.8's table keeps its answers and takes A4's numbers, each changed one with its reason in a few words. "Made twice" and "Played" stay the reviewer's to read.

### 2.3 The trial and the push guard

`"bashOutputMaxChars": 16000` in `.claude/settings.json`, in a commit of its own that Step 12a's review can revert. `docs/agent-setup.md` says what it does, that it is a trial, and which two columns of `just session-review` judge it: text a call, and later calls that read a cut output.

The guard is the owner's file, outside the repository. The change is one pattern and its comment, in `P/guard-new.sh`: `-q` beside or in place of `-u`, and a closing `2>&1`. `P/guard-table.py` runs 39 forms, each taken or refused as it should be: today's guard passes the table as it stands today, and the new one passes with those few added. Step 10 asks before it edits (Q1).

### 2.4 `expect` holds an anchor's point and a clip's sprites

- **An anchor.** `"anchor"` takes `true`, `false` or `[x, y]`, every frame's anchor at that point exactly, both read as the manifest reads an anchor. In core it is `AnchorExpect { Held(bool), At([f32; 2]) }`, `#[non_exhaustive]`, as `Durations` beside it holds a field of two forms; `Expect.anchor` becomes `Option<AnchorExpect>`.
- **A clip's sprites.** `"sprites"`, in an animation's block or an Aseprite tag's: the sprites it plays, by ID, in order, one at least, repeats allowed. `ClipExpect.sprites: Vec<String>`, empty unless given. A block may hold it alone.
- **The loader's check** gives a miss of each in its own form: `sheets.walk.expect.anchor: expected [2, 3], got [2, 4] on walk_1 in …` (`got none` where it has none) and `animations.walk.expect.sprites: expected ["walk_1", "walk_0"], got ["walk_0", "walk_1"] in …`. `clip_misses` needs the `AssetRegistry` for the names (`sprite_name`).
- **The review's `expect`** holds both too, the flag's two values included, which it leaves out today: a line that names the first frame off and how many more, and the first place of a clip that plays another sprite. `clip_held` learns `sprites`, so a block of them alone is judged.
- **A placeholder clip** plays its expected sprites, and only without them its family's, whose lack is an error then alone, so a family of clips on another's sprites takes one. Its count is `frames`, else its expected sprites', else its durations', else 4. `generate.rs`'s docs of what a clip plays say so.
- **The game.** `P/expect.py` writes the 35 points and the 34 clips' sprites into the three family files and nothing else, and `asset build` carries them to the manifest. `contract.py` becomes `P/tools/contract.py`, but for its last line, which is Step 5's: its tables of points and sprites go, and an entry whose `anchor` its `expect` does not hold, or a clip whose `expect` names no `sprites`, is refused; so is a sprite or sheet of the three without an anchor at all, since the tables that asked for one are gone. 01's two and the manifest's other `"anchor": true` stay valid.

### 2.5 The review

- **`--reshoot`** shoots every scene again whatever its hash, and records the new shot. It is refused beside `--no-scenes` and `--look`. The nine `round.txt` go.
- **`lit` takes `"orientation"`**, a room's two values: `"orthogonal"`, the default, today's measure bit for bit, and `"isometric"`, the view's. For the offset `(dx, dy)` to the light: the radius times √2; the reach `hypot(dx, 2·dy)`, against which the falloff runs; and `l` the unit of `(dx, dy)` at the reach's length, raised half the radius. The CLI reads it as core's `Orientation`. The four families of the world set `"isometric"`, with their thresholds a step of 0.05 over A10's worst: `dark` engine 0.60, lamp 0.60, sexton 0.65, terrain 0.30, and `clip` 0.02 each. `contract.py` asks for `"isometric"` beside the four settings it asks for now, `P/tools/contract.py`'s last line.
- **A family's `look`**: a string, the game's path of a look file of its own, a twelfth field (`"look": "tools/ui.md"` in the five screens' families). A round copies each such file under its own name, once however many families name it, before the stamp is taken, so an answer to an older text is stale. `look.md` names it in its family's section and beside `rubric.md` and `direction.md` in the rule on what may be cited. Refused by name before anything is written: a missing file, a path outside the game's folder, a file name the stamp leaves out (`look.rs`'s `clutter`: a dotfile, `Thumbs.db`, `desktop.ini`), and one that another path or the round's own files (`look.md`, `rubric.md`, `direction.md`, `round.html`) take, whatever its case. A family without the field gets the `look.md` it gets today.

### 2.6 Placeholders

The body is one colour, from the SHA-256 of the entry's `<section>.<id>`: a hue from its first two bytes, one of four middle values from the third, the darkest channel two fifths of it. Its frame is one pixel of the same colour a third of the way to white, in place of white. The number, the anchor's cross, the points and the boxes keep their colours and places. `sprite` and `sheet` take the key, which their caller has. So two stand-ins side by side differ, and a camera's move changes edges, not surfaces.

### 2.7 The toolkit

From `P/tools/toolkit/`, the same bytes in the template and the game. Every new array function keeps `D-354`'s rule: float64, elementwise, no transcendental, matrix product or `**`, and no reduction but the ones that round nothing, `min`, `max`, `any` and `all`. `flat`'s `dimples` takes a grid's bounds by the first two; today's `sdf` and `ink` already steer by the others. The decision says so (§2.9).

| Module | New | Row |
| --- | --- | --- |
| `vec` (new, numpy) | `plus`, `minus`, `times`, `inner`, `cross`, `size`, `unit` and `mix` on 3-vectors; `wave`, `bearing`, `heading`, `turns` and `power`: sines, angles and powers in the rule's arithmetic | 31 |
| `sdf` | `octagon`, `frustum`, `spire`, a pointed window's hole `lancet` with `without`, `studs` (many spheres as one solid, with the bound that holds them), and `point`, public | 30 |
| `sdf` | `Model.add(…, rest=None)`, a posed part's way back to where it was made, and `Frame.rest`, each texel's point there, which `ink`'s grain reads; with no such part it is `Frame.point`, as today | 25 |
| `sdf` | `trace(…, inside=None)`, a tile's outline; `Frame.ground` and `ground_normal`, a texel's place and normal on the ground's plane; `ground_at`, `texel`, `Frame.crop` | 32 |
| `sdf` | `Side(right, toward, centre, scale)`, a side to see a model from, `trace(…, side=None)`, and `look`, a model from its side in a picture of a given size | 57 |
| `ink` | A `Material`'s `lo` and `hi` take fractions, with `held`, the whole steps a texel may take, the nearest two by default; `places`, each texel's place on its ramp | 24 |
| `ink` | `beside`, a texel's neighbour, public; `overlaps(frame, by, parts=None)`, where a nearer part stands in front by more than `by`, for a line the builder draws itself | 26 |
| `ink` | `lay`, texels painted over an inked frame; `normals`, a hook beside `paint` that gives the map's; `shade`, a tone on the clear texels of a shape on the ground | 27, 28, 29 |
| `ink` | `wrapped`, `lattice` and `tiled`, the values of `noise`'s own tiling noise, on arrays | 32 |
| `sheet` | `clip_of(sprites, ms, looping)`, a clip from sprites' names | 33 |
| `flat` (new, numpy) | `Ramps` and `Sheet`, a picture whose every texel is a step of a named ramp; `cover` with `disc`, `ellipse`, `ring`, `polygon`, `stroke`, `pointed` and `arch`; the fields `texels`, `noise`, `grain`, `glow`, `fall`, `dimples`, `shifted`, `slope`, `steps` and `rows` | 58 |

What a builder draws stays its own: the vapour's texels, the glass's lean, the window's plate, each flag's tone, the black iron's two lights.

### 2.8 The builders

From `P/tools/`. Code lines in `G/tools` go from 9,016 to about 8,890 with the toolkit's own growth inside them: the ten builders from 5,837 to 5,183, the toolkit from 1,714 to about 2,240. The next builder starts from the second number and writes none of the 650. They land in two steps by what imports what (A16): the engine, the lamp and the ground, then the Sexton with the screens.

### 2.9 The decision

One entry, short, in Step 7, which needs it: `D-354` allows numpy in two modules by name. It says the toolkit's numpy modules are `vec`, `sdf`, `ink` and `flat`, under the same rule, which now names the reductions it lets through: `min`, `max`, `any` and `all`, exact on any machine. And it records what Steps 4 to 6 landed: `expect`'s two new forms, a family's `look`, `lit`'s `orientation`, `--reshoot`, and flat placeholders. It amends `D-337`, `D-339`, `D-340` and `D-354`, with their marker lines and index rows, as the tungsten-decision skill says. If Step 7 is skipped, the close writes it for what landed.

## 3. Steps

**Every code step** (1, 2, 4 to 9) also passes `cargo fmt --all -- --check`, `just check` and `just repo-check` → exit 0; with a public item or the CLI's help changed, `just api`, then `just api-check` → exit 0; and `/code-review medium` on its diff. From Step 1 on, heavy commands run through `just capped` (§2.1). Steps 4 to 9 also pass:

- `FROZEN`: `python3 -B P/frozen.py` → exit 0 before the commit: every file under the game's `assets/`, `locks.json` and `outputs.json` are as committed, and no file is added there. Step 4's is `P/frozen.py 69`: the manifest differs in 69 `expect` blocks and in nothing else.
- `just sexton-check`, under `PY` → exit 0: every family built again and equal.

A test's name below is the step's to keep or better; what it proves is not. What has cost earlier plans a run, for this one's ground:

- The CLI embeds the template from the git index: stage a new or deleted template file before its tests run.
- `python3 -B` for every script that imports one of the repository's, or a `__pycache__` lands in a folder a stamp or the CLI reads.
- `rtk` rewrites what `diff`, `cat`, `wc` and `jq` print. Read exit codes, or use `cmp`; write a copy with Python, never with redirected `jq`.
- The push guard refuses any command whose text names a push, a heredoc included: write such a file with the editing tools.
- Under Python 3.14 a pool starts fresh processes: a script needs its `__main__` guard, and a pool cannot take a function of a module loaded by path.
- One `tungsten asset` command runs at a time. A Sexton build takes about 210 s, `just script-test` 290 s, `just level-check` 180 s.
- `cargo test` takes one filter before `--`, and one that matches nothing exits 0: read the count.

### Step 1: `just capped`

- **Files:** Step 1's list in the header.
- **Change:** §2.1. `P/capped.py` and `P/test-capped.py` to `scripts/`; the recipe `capped *args`; the test in `just script-test`; a paragraph in `docs/validation.md` under "Edit loop and handoff"; and in `AGENTS.md`'s Commands, "Run from the repo root, heavy builds by `just capped`; `just --list` lists all;" in place of the sentence up to that semicolon (6,139 bytes of 6,144). **Landed on 2026-12-24** by the session of `memory-kills`, whose Step 3 this is (A19). The run leaves both alone and starts at Step 2; `scripts/capped.py` and its test, not `P/`'s, are the ones to read.
- **Done-when:** `python3 -B scripts/test-capped.py` → exit 0, no case skipped here: a command past its cap ends alone, and no unit fails for memory, so no popup; one that goes on past a killed child, or whose count of kills can't be read, is no pass; nothing it started outlives it, done, stopped, or stopped as it starts; what does run on keeps its cap promised; its exit code, its log and the log's end come back; a log still written to is not pruned; cargo gets four jobs unless told; it runs where there is no systemd; arguments pass as they are, and a missing command is 127; alone it starts whatever its cap, and beside another it waits its turn, gives up after its wait and takes no room that comes later. `just capped false; test $? -eq 1` → exit 0. `just capped just check` → exit 0, this step's own. `just ctx` → exit 0.
- **Commit:** `feat(scripts): add just capped, a command under a memory cap`
- **Moves:** none.

### Step 2: `just session-review`

- **Files:** Step 2's list; the roadmap's §2.8.
- **Change:** §2.2. `P/session-review.py` and `P/test-session-review.py` to `scripts/`; the recipe; the test in `just script-test`; §2.8's table.
- **Done-when:** `python3 -B scripts/test-session-review.py` → exit 0, on its own fixture: a step's sessions, cost and counts; a search, a quoted text, a heredoc and a written file that only name a command or a cut output count for nothing, and two commands in one call count twice; the dates; no more of a prompt than its start. `just session-review --since 2026-12-17 --until 2026-12-24` → exit 0, its numbers beside §2.8's, each that differs explained in the table. `just session-review --since 2026-12-17` → exit 0.
- **Commit:** `feat(scripts): add just session-review, what a phase's sessions cost`
- **Moves:** §2.8's five numbers (A4).

### Step 3: The trial

- **Files:** Step 3's list.
- **Change:** §2.3's first paragraph.
- **Done-when:** `jq -e '.bashOutputMaxChars == 16000' .claude/settings.json` → exit 0; `just repo-check` and `just ctx` → exit 0.
- **Commit:** `chore(claude): try a shorter limit on a command's output`
- **Moves:** none.

### Step 4: `expect` holds an anchor's point and a clip's sprites

- **Files:** Step 4's list; row 35.
- **Change:** §2.4: core, the loader's check, the review's, the placeholder clip, then `python3 -B P/expect.py`, `CLI asset build engine lamp sexton` under `PY` (all three builders import numpy), `contract.py`, and the texts: `docs/assets.md`'s Contracts and Checks tables, the README's paragraph on `contract.py`, the docs of `AnimationEntry`'s `expect`.
- **Done-when:**
  - `cargo test --locked -p tungsten-core -- contract` → exit 0: `anchor` parses as `true`, `false` and a point, and refuses one number, three and a word; `sprites` parses alone, and refuses an empty list and a number; each refusal names its path.
  - `cargo test --locked -p tungsten --lib -- asset_loader::check` → exit 0: a point wrong on one frame of a sheet, and a clip with two sprites swapped, on a block that names `sprites` alone, are each one error in §2.4's form; so is an Aseprite tag's; right ones give none.
  - `cargo test --locked -p tungsten-cli` → exit 0: the same two faults each miss in the review, as do an anchor that `true` asks for and a frame lacks, and one that `false` refuses; a placeholder clip plays its expected sprites, in a family with no sprite of its own too.
  - `python3 -B P/contract-faults.py scenes expect` → exit 0: `contract.py` passes the four families, and refuses each with a scene left out, and the three that have one with a point out of its `expect`, a point gone from both, or a clip's `sprites` out of its `expect`.
  - `python3 -B P/frozen.py 69` → exit 0: the build wrote the 69 blocks into the manifest and nothing else.
- **Commit:** `feat(assets): expect holds an anchor's point and a clip's sprites`
- **Moves:** `api/tungsten-core.txt` (`Expect.anchor`'s type, `AnchorExpect`, `ClipExpect.sprites`); the `expect` blocks of 69 entries of the game's manifest.

### Step 5: The review

- **Files:** Step 5's list; rows 36, 37 and 59.
- **Change:** §2.5, in its order. `docs/assets.md` (the fields, the Checks table, what a round copies), `docs/getting-started.md`'s two paragraphs on a review, and the README's paragraph on `ui.md`, which the five families now name. `docs/art-rubric.md` stays as it is: the CLI embeds it and every stamp covers it, so a word changed there would make each recorded look stale.
- **Done-when:**
  - `cargo test --locked -p tungsten-cli` → exit 0: `--reshoot` shoots a scene whose hash stands, and is refused beside each of the two; under `"isometric"` a flat texel straight above the light takes what one twice as far beside it takes, one off both axes with a tilted normal takes the light worked out by hand from the offset's own direction, one at the light's very centre takes it from above, and a small frame has the shares worked out by hand; without the field every lit pixel equals today's; another word is refused by name; two families that name one look file get one copy, which the stamp covers and `look.md` names in both sections and in its rule; each refusal of §2.5; and a review without the field writes the `look.md` it writes today.
  - `CLI asset review engine lamp sexton terrain --no-scenes -o ../../target/tools8e/world` → exit 0, which a miss would make 1, its four lines counting 170 passed, as today.
  - `CLI asset review ui_glass ui_paper --no-scenes -o ../../target/tools8e/screens` → exit 0, and `cmp examples/04_sexton/tools/ui.md target/tools8e/screens/round-1/ui.md` → exit 0. Each `-o` folder is new to the run.
  - `CLI asset review lamp --reshoot -o ../../target/tools8e/lamp`, twice → exit 0, the lamp's line ending `scenes: 4 shot, 0 kept` both times.
  - `test -z "$(fd round.txt examples/04_sexton/tools/families)"` → exit 0. `python3 -B P/contract-faults.py` → exit 0: beside Step 4's faults, each of the four is refused without its `orientation` and with `"orthogonal"`.
- **Commit:** `feat(cli): reshoot scenes, the view's light and a family's look file`
- **Moves:** `api/tungsten-cli.txt`; the four families' `lit` settings; the hashes of the nine families' scenes, whose next review shoots them again.

### Step 6: Placeholders

- **Files:** Step 6's list.
- **Change:** §2.6; `docs/assets.md`'s line on what a placeholder looks like; `placeholder.rs`'s docs.
- **Done-when:** `cargo test --locked -p tungsten-cli -- placeholder` → exit 0, its count over 0: an entry's bytes repeat; two IDs, and one ID in two sections, give two bodies; inside its frame and off its marks a body is one opaque colour, the tint of its key; feet, number and marks stand where they stood. `bash scripts/template-check.sh` → exit 0. `rg -qi 'magenta' tools/cli/src/placeholder.rs docs/assets.md; test $? -eq 1` → exit 0.
- **Commit:** `feat(cli): a placeholder is flat and tinted by its id`
- **Moves:** every placeholder's bytes; no game holds one.

### Step 7: The toolkit's parts

- **Files:** Step 7's list.
- **Change:** §2.7 and §2.9. `P/tools/toolkit/`'s `__init__`, `flat`, `ink`, `sdf`, `sheet` and `vec` to both copies; the new parts' docstrings read, and the package's; tests for every new name in `T/test_toolkit.py`, copied to the game; the determinism test over all four numpy modules, `UNRULY` as it is and its comment naming the exact reductions it lets through; `test_house.py`'s `on_numpy` learns `vec` and `flat`; both READMEs' module lists, `docs/getting-started.md` and CI's comment say four modules; the decision.
- **Done-when:**
  - `diff -r -x __pycache__ templates/basic/tools/toolkit examples/04_sexton/tools/toolkit` and `cmp templates/basic/tools/test_toolkit.py examples/04_sexton/tools/test_toolkit.py` → exit 0.
  - `target/py/bin/python3 -B -m unittest discover -s templates/basic/tools -p 'test_*.py'` and the same under `target/py126` → exit 0 with none skipped. Among the new tests: a `Side` by the iso view's own axes gives the plain trace's hits, and its depths, points and normals to 1e-6; a part moved by whole texels has at `Frame.rest` the points it had unmoved, and so its grain; a model with no `rest` inks as before, the pinned digest unmoved; `tiled` gives `noise.tiled_fbm`'s values to the bit; each new solid's distance by hand at a point in, on and off it, its bound holding it; `cover` keeps a texel at half; a fractional span lands on the nearest step, within `held`.
  - `FROZEN` and `just sexton-check` → exit 0 with the ten builders unchanged (A15).
  - `just script-test` and `just level-check`, each under `PY` → exit 0: the template's, 03's and 01's generators draw what they drew.
  - `rg -q 'for .sdf. and .ink.|[Tt]wo of its modules|.sdf..s and .ink..s tests' templates/basic/tools examples/04_sexton/tools docs/getting-started.md; test $? -eq 1` → exit 0: no text says two modules.
- **Commit:** `feat(tools): sides, grounds, flat shapes and sums in the toolkit`
- **Moves:** the toolkit's bytes in the template and the game.

### Step 8: The engine, the lamp and the ground

- **Files:** Step 8's list; rows 27, 28, 30, 32 and 33, and its part of 24, 26, 29 and 31.
- **Change:** `P/tools/{engine,lamp,terrain}.py`, and the README's paragraphs on them.
- **Done-when:** `FROZEN` and `just sexton-check` → exit 0; `CLI asset build --check` under `PY126` → exit 0, on CI's numpy; `rg -q 'def (span|places|shade_under|shifted|octagon|frustum|spire|studs|bounding|point|wave|bearing|rise|project|hashed|still_clip|wrap|corners|lattice|tiled|cut_to|ground_map)\b' examples/04_sexton/tools/{engine,lamp,terrain}.py; test $? -eq 1` → exit 0.
- **Commit:** `refactor(sexton): the engine, lamp and ground on the toolkit's parts`
- **Moves:** none.

### Step 9: The Sexton and the screens

- **Files:** Step 9's list; rows 25, 57 and 58, and the rest of 24, 26, 29 and 31.
- **Change:** `P/tools/{sexton,screens,ui_glass,ui_him,ui_iron,ui_paper,ui_signs}.py`, and the README's paragraphs on them; `test_screens.py` goes, its one test the toolkit's since Step 7.
- **Done-when:** as Step 8's first two; `rg -q 'def (span|proud_edges|neighbour|shade_under|texture|wave|bearing|turns|heading|swell|soft|flare|disc|ellipse|polygon|stroke|dimples|axes)\b|^class View' examples/04_sexton/tools/{sexton,screens,ui_glass,ui_him,ui_iron,ui_paper,ui_signs}.py; test $? -eq 1` → exit 0; `bash scripts/template-check.sh` → exit 0; `tokei examples/04_sexton/tools -t Python -o json`'s `code`, 9,016 before Step 4, quoted.
- **Commit:** `refactor(sexton): the sexton and the screens on the toolkit's parts`
- **Moves:** none.

### Step 10: The push guard and the close

- **Files:** Step 10's list; this plan (deleted).
- **Change:** first the guard, once Step 9 is pushed: unless the run's prompt answered it, ask the owner by its one line and what it takes (Q1). On a yes, write `P/guard-new.sh` over it, the old one kept beside it as `git-push-guard.sh.bak`. Then the close as the roadmap's §2.7 says, for the steps that landed (§6): the evidence row; the sixteen rows `landed` with their commits; `ROADMAP.md` without its lines on EV-145, on the toolkit's next parts (rows 24–33, 57 and 58) and on the review's checks (rows 35–37 and 59), and with Now moved to step 8f; the step's Plan line; this plan deleted with its citations.
- **Done-when:**
  - On a yes: `python3 -B P/guard-table.py ~/.claude/hooks/git-push-guard.sh` → exit 0. On a no, or no answer: the same with `old` → exit 0, and the owner handed the line.
  - The roadmap's list once more on the closing tree: `python3 -B scripts/test-capped.py`, `python3 -B scripts/test-session-review.py`, `just session-review --since 2026-12-17`, `cargo test --locked -p tungsten-cli`, `just sexton-check` under `PY`, `python3 -B examples/04_sexton/tools/contract.py <family>` for the four, `python3 -B P/contract-faults.py`, `bash scripts/template-check.sh`, `just check`, `just api-check` → exit 0.
  - `rg -q 'EV-145|forced-change rows 24–33|forced-change rows 35–37' ROADMAP.md; test $? -eq 1` → exit 0. `rg -q '^\| (2[4-9]|3[0-3]|3[5-7]|5[789]) \| .worked around' docs/plans/sexton/roadmap.md; test $? -eq 1` → exit 0. `just repo-check` and `just ctx` → exit 0. With a step skipped, §6 says which of these drop out.
- **Commit:** `docs: close tools, sexton step 8e landed`
- **Ends with:** the commits, the evidence, what the owner should try (a build through `just capped`; `just session-review --since 2026-12-17`; the engine's review page, its frames lit as the town lights them) and the prompt that writes Step 8f's plan.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | May the run edit the owner's push guard, by the one pattern of §2.3? | Not edited until the owner says so. The run asks at its end, when all else is pushed, and with no answer hands them the line. A sentence added to the run's prompt answers ahead. For `-q` without a prompt their own settings also need `Bash(git push -q origin 0.*)`, which the run names and does not add |
| Q2 | A family that one of the new checks fails on the committed art | Its threshold is A10's; a miss past it means the measure is wrong, not the art. Step 5 stops there |
| Q3 | Should anything hold the two toolkits equal from now on? | No. A game's copy is its own to change; Step 7's check holds them for this step, as earlier ones did |
| Q4 | The trial's number | 16,000, the roadmap's. Step 12a keeps it, takes it out or names another |
| Q5 | A finding of `/code-review` on a prototype file | Fixed in the step, and `FROZEN` and `just sexton-check` run again; a change of style alone is left |

## 5. Invariants

- **May move:** the files the header names; `api/tungsten-core.txt` (Step 4) and `api/tungsten-cli.txt` (Step 5); the `expect` blocks of the game's manifest; the four families' `lit` settings; the toolkit's bytes in the template and the game; a placeholder's look; the roadmap's rows and §2.8.
- **Must not move:** `docs/art-rubric.md`; every file under `G/assets/` but the manifest; `G/tools/locks.json` and `G/tools/outputs.json`; the toolkit's pinned digest; the files of the template's, 01's and 03's generators; a review of a family that sets none of the new fields; the counter guards, the goldens and the game's tests; `AGENTS.md` and `docs/LLM_INDEX.md` within their budgets.

## 6. Stop conditions

- A done-when check fails: restore the step's files from the last commit, mark the step skipped, and carry on with the steps that do not depend on it. Steps 8 and 9 need Step 7 and not each other. Every other step stands alone, but for two checks: without Step 4, Step 5 adds that line to today's `contract.py`, and it and the close run `P/contract-faults.py scenes light`; without Step 5, the close runs `P/contract-faults.py scenes expect`.
- The close with a step skipped: its rows stay `worked around` with the reason beside them; its line stays in `ROADMAP.md`, cut to what is left; its scripts and tests are marked not run in the evidence; the two absence checks of Step 10 leave its rows and words out; and the closing message names it first. The rows: Step 4's is 35; Step 5's 36, 37 and 59; Step 8's 27, 28, 30, 32 and 33; Step 9's 25, 57 and 58; and 24, 26, 29 and 31 need both, since each names lines in builders of the two. EV-145 is Step 6's.
- `FROZEN` fails, or a build asks for an unlock: the step stops. No picture is redrawn to fit a tool.
- `just capped` is skipped: later steps type their scopes as before, under `-p OOMPolicy=continue`, and `AGENTS.md` keeps its line.
- A public item's change breaks a crate outside the step's list: the step stops, and its shape is read again.
- `P/` is gone from this machine: Steps 1, 2 and 4 are written from §2, `P/frozen.py` from §3's line on it; Steps 7 to 9 stop, since their proof is in it.

## 7. Critique

**Round 1**, 2026-12-24: gpt-6.3-astra through Codex at xhigh, `--repo`, on the plan in the working tree at `bd03577d`, under a focus file naming the done-when checks, `expect`, the review, the builders' order, the two scripts and the roadmap's Step 8e. Ten findings: nine right, one (1.4) right of the text alone. 250.5 s, tokens in 1,432,487 (cached 1,346,304), out 9,439, 21 commands, usage 5h 0% → 13%, week 22% → 24%.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1.1 | Step 4 builds three families without numpy | `tools/cli/src/generate.rs:868`, `:1373`; the builders' imports | Right | The build runs under `PY` |
| 1.2 | The skip policy breaks later checks and the close | `P/contract-faults.py` on today's blocks: a `KeyError`; Step 10's list | Right | §6 names what a skipped step takes out of the checks and the close; `contract-faults.py` takes its faults by group |
| 1.3 | `contract.py` passes a sprite whose anchor is gone from both places | `P/tools/contract.py`: two absent values are equal | Right | It asks the three families' sprites and sheets for an anchor; a fault of its own in `contract-faults.py` |
| 1.4 | The first capped command may take the whole reserve | `P/capped.py`, `blocked` | Meant, and unsaid | §2.1 says a command alone starts whatever its cap; the test holds it, its waits bounded |
| 1.5 | A stopped build's workers outlive it, outside the count | `P/capped.py`, `run` | Right | The scope is stopped before its turn is given up; tested with a grandchild |
| 1.6 | The log is read whole, and a running command's may be pruned | `P/capped.py`, `main` | Right | Read line by line into its last ones; a log written to in the last day stays |
| 1.7 | A look file the stamp leaves out keeps an old answer valid | `tools/cli/src/look.rs:177`, `:190` | Right | Refused by name (§2.5) |
| 1.8 | The session review counts mentions as runs and reads | The real transcripts: 9 of 324 scopes, and the one `just capped`, were mentions | Right, and small | Counted where a shell would run it; negatives in the fixture; A4's number |
| 1.9 | `FROZEN` misses most of §5's invariants | Its paths; `git diff HEAD` on an untracked file | Right | `P/frozen.py`, tried on six faults |
| 1.10 | `flat.py` uses reductions `D-354` forbids | `D-354`; `P/tools/toolkit/flat.py:268`; `any` and `all` in today's `sdf.py:260`, `:352` and `ink.py:146`, `:295` | Right of the words | The decision names the exact ones. Without them `dimples` draws the same bytes 17 times slower |

After round 1, and not from it: `just capped`'s popups, default cap and jobs (A2, A19).

**Round 2**, 2026-12-24: the same reviewer at xhigh, `--repo`, on the plan without this section and the log, under a focus file naming round 1's changes, the two points kept, and what round 1 read least. Ten findings, all right. 257.0 s, tokens in 1,161,200 (cached 1,084,049), out 9,753, 18 commands, usage 5h 13% → 28%, week 24% → 26%. No third round, and none left open.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | A count of kills that can't be read passes a killed child | `P/capped.py`: an empty report read as none | Right | No pass, and the shell reads the count itself; tested |
| 2.2 | A stop as it starts, or a stop that fails, frees the turn while processes live | `P/capped.py`: handlers set after the start; a stop at 60 moments left nothing, but a dead unit listed as failed | Right | Handlers first, the scope stopped in a `finally`, `--collect`, and a lock the command inherits; tested |
| 2.3 | An edit to the rubric changes every stamp, against Step 5's own check | `tools/cli/src/look.rs:27`, `:173-184`; `docs/art-rubric.md:5` stays true unedited | Right | The rubric is left alone, and listed in §5 |
| 2.4 | Rows 24, 26, 29 and 31 also name lines in Step 8's builders | The roadmap's `:903`, `:905`, `:908`, `:910` | Right | §6: those four need both steps |
| 2.5 | A wait past its end can still start | `P/capped.py`, `take`: a look after the last pause | Right | The deadline is read first; tested |
| 2.6 | The session review still counts quoted text, and misses a pipe's end and a second command | The transcripts: of 403 calls read as typed, 20 were heredocs or quotes, and 383 held 413 commands | Right | Quotes and heredocs aside, every command counted; four fixtures more |
| 2.7 | A placeholder clip of another family's sprites is refused | `tools/cli/src/placeholder.rs:206-208`; `generate.rs:1010-1022` | Right | Its expected sprites come first; `generate.rs` joins Step 4 |
| 2.8 | The light's test can't tell two directions apart | `assets/shaders/lit_sprite.wgsl:304-313` | Right | An off-axis texel with a tilted normal, and one at the centre |
| 2.9 | Nothing tests that `contract.py` asks for the orientation | `P/contract-faults.py`'s faults | Right | Two faults more, in groups by step |
| 2.10 | `FROZEN` passes an ignored file, a rewritten manifest and `true` for `1` | `P/frozen.py`; `.gitignore:28` | Right | Every untracked file, the manifest's bytes, and its parts compared as text |

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 0 (plan time) | 2026-12-24 | Prototypes | The nine families built by the prototype: 297 files equal, 0 differ, under numpy 2.5.5 and again under 1.26.4. Today's builders on the prototype's toolkit: 201 equal, 0 differ, and the Sexton's 12 sample frames equal. `test-capped.py` 13 cases, eight runs of it at once, none failing and no unit left or failed for memory; eight faults put into `capped.py`, each caught by its case; a stop at 60 moments of its first 260 ms leaves nothing running; `test-session-review.py` 3; `test_toolkit.py` 52 under both numpys; all passing. Both guards 39 forms. `contract-faults.py` on the prototype's blocks, on Step 4's state (`scenes expect`) and on today's tree (`scenes`): exit 0. `frozen.py` passes today's tree and refuses ten kinds of change, an ignored file and a `1` made `true` among them. Reviews of the world's four families (170 checks passed) and of two screens' families (128), `--no-scenes`: exit 0. `api/`, `just check`: not run | `P/`, `target/tools8e/` |
| 1 | 2026-12-24 | done, by the session of `memory-kills` | `P/`'s two files, and `[no-cd]` on the recipe, so a command runs where it is typed. `test-capped.py`: 15 cases in 7.6 s, two of them real kills, no popup and no unit failed. The case that says so read `systemctl show` of a scope already gone, which is `success` whatever became of it; it reads the journal now. `/code-review medium`: four findings. Three in `capped.py`, each fixed with a case that fails without the fix: the log, the turns and the count of kills lay in `cargo clean`'s reach; a console without one of the log's characters lost the exit code; a closed terminal left the scope running and its cap promised. The fourth, in `tools/cli/src/scaffold.rs`, is older than the step and in known issues. `just capped just check` with 22 crates to build: exit 0 after 234 s, 7,589 passed, nothing killed, 7.6 GB of the machine free at the least | `scripts/capped.py`, `target/capped/` |
| 2 | 2026-12-25 | done | `P/`'s two files, reviewed and widened. `python3 -B scripts/test-session-review.py` → exit 0, 5 tests; 23 faults put into the script, each caught. `just session-review --since 2026-12-17 --until 2026-12-24` → exit 0: 36 sessions, 139 subagents, 317 scopes typed, 18 commands refused, 32 rows worked around; §2.8 takes its rows, each number that differs with its reason. `just session-review --since 2026-12-17` → exit 0. `/code-review medium`: six findings, all right and all fixed. A4's 794 and 2,432 left out two short runs, so the table gives the steps' own rows, which the command prints, and those two beside them; a slash at the end of `--phase` put every session under `other`; a refused note was listed as a push; a comment's apostrophe, a joined line, `if` or `env` hid a command that ran; a script under `<<\EOF` counted as run. Before it: another plan's `step 4` counted as this phase's. `just check`'s parts at once: fmt, clippy, 7,589 tests and the doctests → exit 0; `just repo-check`, `just ctx`, `just script-test` → exit 0 | `scripts/session-review.py`, `target/capped/` |
| 3 | 2026-12-25 | done | `jq -e '.bashOutputMaxChars == 16000' .claude/settings.json` → `true`, exit 0; `just repo-check` and `just ctx` → exit 0. Docs and a setting only, so no code review | `.claude/settings.json`, `docs/agent-setup.md` |
| 4 | 2026-12-25 | done | §2.4 as written. `cargo test --locked -p tungsten-core -- contract` → exit 0, 9 tests; `cargo test --locked -p tungsten --lib -- asset_loader::check` → exit 0, 22; `cargo test --locked -p tungsten-cli` → exit 0, 264 and 14. A sheet's entry gives one anchor for all its frames, so the frame that is wrong alone is an Aseprite file's, whose slice moves it. `python3 -B P/contract-faults.py scenes expect` → exit 0; `python3 -B P/frozen.py 69` → exit 0, "as committed, 69 `expect` blocks changed". `CLI asset build engine lamp sexton` wrote no file and changed 69 entries; the check it runs last was then killed under a cap of 3 GB, for it had the game to compile, and by itself under 12 GB `CLI check` → exit 0, no errors. `just sexton-check`'s three parts, run apart → exit 0: every family built again, "no drift: 14 families, 316 files and 279 entries hold"; the game's check, no errors; its toolkit's 57 tests. `just check`'s parts at once: fmt, clippy, 7,594 tests and the doctests → exit 0; `just api`, `just api-check`, `just repo-check` → exit 0. `/code-review medium` on the step's diff: no important finding. A first run of it read the whole branch and named one in `areas.rs`, the driver's `current` outliving a run: row 1 of the forced changes, Step 8f's | `tools/cli/src/checks.rs`, `target/capped/` |
| 5 | 2026-12-25 | done | §2.5 as written. `cargo test --locked -p tungsten-cli` → exit 0, 271 and 14 tests; seven faults put into the code, each caught by the test meant for it. `CLI asset review engine lamp sexton terrain --no-scenes -o ../../target/tools8e/world` → exit 0: 9, 3, 152 and 6 passed, 170, none missed. `CLI asset review ui_glass ui_paper --no-scenes -o ../../target/tools8e/screens` → exit 0, 50 and 78 passed, and `cmp` of its `round-1/ui.md` with the game's → exit 0. `CLI asset review lamp --reshoot -o ../../target/tools8e/lamp`, twice → exit 0, `scenes: 4 shot, 0 kept` both times. No `round.txt` is left → exit 0. `python3 -B P/contract-faults.py` → exit 0. The CLI of Step 4's commit and this one's, run on two families before their files changed, wrote the same 117 files, `look.md` among them. `FROZEN` → exit 0. `just sexton-check`'s three parts → exit 0: "no drift: 14 families, 316 files and 279 entries hold", built before the review's fix below, which no build reads; the game's check; 57 tests. `just check`'s parts at once: fmt, clippy, 7,601 tests and the doctests → exit 0; `just api`, `just api-check`, `just repo-check`, `just ctx` → exit 0. `/code-review medium`: one finding, right and fixed. A scene that failed under `--reshoot` left no record, so the next plain review kept the shot it was to replace; the record now says it failed, and that scene is shot again. Clippy takes no fourth flag on `ReviewArgs`, so `--no-scenes` and `--reshoot`, which exclude each other, are one field of three values | `tools/cli/src/review.rs`, `target/tools8e/` |
| 6 | 2026-12-25 | done | §2.6 as written, and one thing more, from the review: a brief's stamp covers how its placeholders are drawn. `cargo test --locked -p tungsten-cli -- placeholder` → exit 0, 12 tests: an entry's bytes repeat; two IDs, and one ID in two sections, give two bodies; inside its frame and off its marks a body is one opaque colour, the tint of its key, one key's two colours worked out apart in Python; feet, number and marks stand where they stood. `bash scripts/template-check.sh` → exit 0. `rg -qi 'magenta' tools/cli/src/placeholder.rs docs/assets.md; test $? -eq 1` → exit 0. `cargo test --locked -p tungsten-cli` → exit 0, 273 and 14 tests. A sheet of 14 placeholders looked at: flat, each its own colour, its number and marks clear. `FROZEN` → exit 0. `just sexton-check`'s three parts → exit 0: "no drift: 14 families, 316 files and 279 entries hold"; the game's check; 57 tests. `just check`'s parts at once: fmt, clippy, 7,603 tests and the doctests → exit 0; `just api-check`, `just repo-check`, `just ctx` → exit 0. `/code-review medium`: one finding, right and fixed. A brief that an older CLI built kept its checkered placeholders, since nothing it is stamped by had changed; the stamp of a family with no builder now holds `DRAWING`, and a built family's is what it was | `tools/cli/src/placeholder.rs`, `target/capped/` |
| 7 | 2026-12-25 | done | §2.7 and §2.9, the decision being `D-357`. `diff -r -x __pycache__` of the two toolkits and `cmp` of the two `test_toolkit.py` → exit 0. The toolkit's tests under `PY` and `PY126` → exit 0, none skipped: 78 in the template, 83 in the game. `FROZEN` → exit 0. `just sexton-check`'s parts with the ten builders unchanged → exit 0: "no drift: 14 families, 316 files and 279 entries hold"; the game's check; its 83 tests. `just script-test` (the 14 families built once more, no drift) and `just level-check` (44 tests), each under `PY` → exit 0. The absence check → exit 0. `cargo test --locked -p tungsten-cli` → exit 0, 273 and 14 tests. `just check`'s parts at once, before the review's fixes, which no crate but the CLI embeds: fmt, clippy, 7,603 tests and the doctests → exit 0; `just api-check`, `just repo-check`, `just ctx` → exit 0. `/code-review medium`: ten findings, all right, all fixed, with tests that fail on the code before the fixes (7 failures, 1 error): `look` cut a tall picture off at its foot, `Sheet.shape` stepped a texel of its own and not the picture's, a `ring` wider than its ellipse had a hole, `tiled` miscounted cells of a fraction, `lancet` took a direction of length 1 alone and drew two small or low windows wrong, `turns` of 0 was 1, `studs`' bound rounded otherwise from Python 3.12, `overlaps` took no set. The builders of Steps 8 and 9, run on the reviewed toolkit, draw all their 297 committed files pixel for pixel. Left as it is: `noise.tiled_fbm` has `tiled`'s old fault, and `noise.py` is outside the step's list | `templates/basic/tools/toolkit/`, `target/capped/` |
| 8 | 2026-12-25 | done | `P/`'s three builders, their docstrings set right where the code had moved on, two long lines wrapped and an unread import gone. `FROZEN` → exit 0. `just sexton-check`'s parts → exit 0: "no drift: 14 families, 316 files and 279 entries hold"; the game's check; its toolkit's 83 tests, and again under `PY126`. `CLI asset build --check` under `PY126` → exit 0: the same line. The absence check → exit 0. The three builders go from 2,028 code lines to 1,740, all of `G/tools` from 9,956 to 9,668. `just check`'s parts at once: fmt, clippy, 7,603 tests and the doctests → exit 0; `just repo-check`, `just ctx` → exit 0. `/code-review medium`: no important finding | `examples/04_sexton/tools/{engine,lamp,terrain}.py`, `target/capped/` |
| 9 | 2026-12-25 | done | `P/`'s seven builders, their docstrings set right where the code had moved on and two unread imports gone; `test_screens.py` went, its one test the toolkit's since Step 7. `FROZEN` → exit 0. `just sexton-check`'s parts → exit 0: "no drift: 14 families, 316 files and 279 entries hold"; the game's check; its toolkit's 82 tests, and again under `PY126`. The absence check → exit 0. `bash scripts/template-check.sh` → exit 0, "Template check passed". `tokei`'s `code` for `G/tools`: 9,016 before Step 4, 9,267 now. The ten builders went from 5,837 to 5,174 and the toolkit from 1,714 to 2,285; its tests, which §2.8's 8,890 did not count, from 509 to 877. `just check`'s parts at once: fmt, clippy, 7,603 tests and the doctests → exit 0; `just repo-check`, `just ctx` → exit 0. `/code-review medium` read the whole branch: nothing in the step's diff, and two findings outside it, both right. One is Step 6's: a family whose builder draws only some of its entries kept its old placeholders, since a brief's stamp alone held how they are drawn. It is mended next, in a commit of its own. The other, `scripts/perf.py`'s record after a stopped sitting, is in known issues already | `examples/04_sexton/tools/{sexton,screens,ui_*}.py`, `target/capped/` |
| 6, mended | 2026-12-25 | done | From Step 9's review, checked against `add_placeholders`: a family whose builder draws only some of its entries has placeholders too, and its stamp did not hold how they are drawn, so a plain build kept an older CLI's while `--check` found them changed. A stamp now holds `DRAWING` for each family the inventory gives placeholders, a builder or not; a family with none keeps the stamp it had. The test, widened to such a family, failed on Step 6's code and passes: `cargo test --locked -p tungsten-cli` → exit 0, 273 and 14 tests. `cargo fmt --all -- --check`, clippy on the crate, `just repo-check`, `just ctx`, `FROZEN` → exit 0; the whole workspace again at the close. `/code-review medium` on the diff: no important finding | `tools/cli/src/generate.rs` |

## Follow-ups
