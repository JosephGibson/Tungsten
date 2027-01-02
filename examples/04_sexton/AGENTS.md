# Sexton

Rules over the root `AGENTS.md` for this folder, which `CLAUDE.md` imports.

## The game

- Sexton is the engine's second proof game (`D-352`): an isometric action RPG with a simulated town, started from `tungsten new`, built here a step at a time and extracted to its own repository after 1.0. Its concept, its roadmap (the build sheet, the evidence log, the forced-change log) and each step's plan are in [`docs/plans/sexton/`](../../docs/plans/sexton/).
- Two content lines are fixed, whatever the tone: no sexual violence, and children, wherever they appear, are never harmed, rendered or corrupted. By default the seminaries keep the town adult.
- Original IP: grimdark gothic sci-fi in tone only. No Warhammer 40,000 names, factions, symbols or renamed stand-ins: no machine god, no warp or daemons, no servitors, flagellant cyborgs or penitent walkers, no two-headed eagle or skull in a cog, and no corpse-god on a throne. The Wardens' full plate and a clergy that is part machine are this game's own, at the owner's word, drawn from `tools/people.md` and nobody else's designs. Every horror comes from rendering.
- Every name is a working name held in data (speakers, items, the window's title in `tungsten.json`), so a rename is a data edit.

## Where code goes

- The game's systems stay here: edicts, kinship, the notebook, storylets, rendering the dead. One a second genre would use is a `ROADMAP.md` Later line, not a kit item.
- A kit or engine gap is a step of its own, ahead of the game step that needs it: a kit change lands with recipes in two genres and the game as its user (`D-172` as `D-352` amends it), an engine change in core, render or the umbrella with its own test. While it waits, the game step runs on the gap's game-Rust fallback.
- Every engine, kit, template or tool change the game forces is a row in the roadmap's forced-change log, added by the commit that lands it; a gap worked around in the game's Rust is a row too, `worked around`, with its line count.
- `src/shell/` is the template's, byte for byte: change it only in the template, copied to every game at once. Its menu files (`assets/ui/screens/`) and its theme may be the game's own, each holding what `src/shell/reads.rs` lists for it (`D-356`); one that is not stays the template's. `just repo-check` holds both.

## Clocks

- Combat statuses move by the game second; dynamic stats and sim statuses by the world hour.
- A game system that changes a sim-owned stat calls the sim's delta, never the `Stats` base, which is the sim's mirror.

## Layout

- This folder is the game's working directory (`tungsten.json`, `input.json`, `assets/`): run `cargo run` and `tungsten check` from here.
- The template's rules hold for the game's code ([`templates/basic/AGENTS.md`](../../templates/basic/AGENTS.md)): the seam in `src/game.rs` and `src/save.rs`, a feature per `src/features/<name>/`, prefabs and data by registry ID, systems in the kit's phases, tests on the headless harness. Its budgets and its engine checkout do not apply here: the engine is this repository.
- Placeholders come from the families in `tools/families/` through `tungsten asset build`; art and sound are the asset steps', and code steps leave `tools/` art alone.

## Tests and checks

- `cargo test -p example-04-sexton --locked` runs `tests/game/`; `just sexton-check` runs the families' `asset build --check` and `tungsten check`.
- The game's tests are those its step's plan names in a done-when.
- A demo is a `tungsten run --script` report from this folder, its scripts in `scripts/`, with a `tungsten render` when the step changes what is drawn.
