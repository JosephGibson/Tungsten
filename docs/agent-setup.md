# Agent setup

How Claude Code and Codex pick up this repo's instructions, skills and search filters, and which controls are deliberately left to each user. Rules themselves live in [`AGENTS.md`](../AGENTS.md).

## Instructions

- `AGENTS.md` is the only instruction body. `CLAUDE.md` contains just `@AGENTS.md`, so both tools read the same text. Keep `@` imports out of `AGENTS.md`: Codex doesn't document expanding them.
- Scoped rules: `crates/tungsten-render/AGENTS.md`, with a matching one-line `CLAUDE.md` import. `templates/basic/AGENTS.md` and its `CLAUDE.md` are the rules of a game made from the template, which `tungsten new` copies; `just ctx` holds them to 13,312 bytes and 100 lines (`D-183`) and checks the paths of their index, and they load when a session works in the template. [Games made from the template](#games-made-from-the-template) covers what a game's agents get.
- **Codex** reads one instruction file per directory from the repo root to the launch directory (`AGENTS.override.md`, then `AGENTS.md`); the combined default budget is 32 KiB. A root launch doesn't preload nested files, so the root `AGENTS.md` tells agents to read the render file before editing there.
- **Claude Code:** the [official guidance](https://code.claude.com/docs/en/memory#agentsmd) documents native `AGENTS.md` support from 2.1.277; with a project `CLAUDE.md` present the default still uses it and its imports, and even the mode that reads both files deduplicates an imported `AGENTS.md` (documented, not probed here). Keep the one-line compatibility imports for older or unsupported sessions.
- **Local probe**, Claude Code 2.1.311 (2026-10-29, [the checks below](#verifying-a-client)):
  - Launched at the repo root, the root body loads once, through `CLAUDE.md`'s import. Whether the render rules then load when a file in `crates/tungsten-render/` is read was not probed (2.1.110 loaded them).
  - Launched inside `crates/tungsten-render/`, the crate's `CLAUDE.md` and `AGENTS.md` load, and the root `CLAUDE.md` without its `@AGENTS.md`, which counts as an external import. It stays out until you approve external imports in the interactive prompt; headless `claude -p` runs there never get the root rules. **Launch Claude from the repo root.**
  - A headless run ignores `.claude/settings.json`'s allow list until the workspace's trust dialog has been accepted once.

## Skills

- Canonical copies (tracked) in `.claude/skills/`, each described by its frontmatter: `tungsten-wgpu/`, `tungsten-perf/`, `tungsten-decision/`, `tungsten-release/`, `tungsten-plan/` (with its skeleton) and `tungsten-next/`. The canonical release procedure is [releases.md](releases.md). Codex finds them through the symlinks `.agents/skills/<name> -> ../../.claude/skills/<name>`. Relative links inside `SKILL.md` resolve through both paths.
- Frontmatter holds only `name` and a description of 300 characters or fewer; bodies stay under 8 KiB. Claude's `paths` field isn't a Codex activation contract, so don't rely on it.
- `.claude/settings.json`'s `skillOverrides` hides the skills no Tungsten session had called by 8.15's survey of every transcript: ones that ship with Claude Code go `user-invocable-only`, so a person can still type `/<name>`, and the rest (user and synced skills) `off`. The six above, `critique`, `code-review` and `workflow-authoring` stay on. Claude Code 2.1.332 applies no override to a plugin outside Anthropic's marketplace, so the codex plugin's five skills stay listed (about 300 tokens); only `enabledPlugins` would drop them, with the plugin's agent and hooks. A skill a session starts to need goes back on by deleting its entry; `disableBundledSkills` stays unset, since it would remove `/code-review`.
- **Windows:** symlinks need Developer Mode (or an elevated shell) and `core.symlinks=true` before cloning (`git clone -c core.symlinks=true …`). Without them Git writes plain text files and Codex won't see the skills; Claude is unaffected.

## Search filters

- `.ignore` hides build and perf outputs and the API snapshots from ripgrep-based tools (rg, fd, Claude Grep/Glob, Codex tools that use those search programs). `.gitignore` covers Git and build noise.
- Claude's Glob ignores `.gitignore` unless `CLAUDE_CODE_GLOB_NO_IGNORE=false`, which `.claude/settings.json` sets. Grep already honors `.gitignore` and `.ignore`.
- `.claudeignore` was removed: 2.1.110's Grep didn't honor it in a controlled test.
- Filters aren't access boundaries; never bypass them with `rg -uu`.

## Permissions, sandbox and trust

- `.claude/settings.json` allows exact shared `just` commands (`just physics-release` bare and with `-- --nocapture`, the form physics gates run; the API, notices, template and level checks), workspace build/test/check commands, the launch commands of examples 01 and 02, and bounded discovery probes (`rg --files crates examples scripts`, `fd --type f . crates examples scripts`, `ast-grep --version`). No execution prefixes or wildcard arguments are granted. Other searches, parameterized perf captures and install commands use normal interactive approval or personal rules. Personal hooks and model choices belong in `.claude/settings.local.json` (ignored) or user settings; shared hooks are standard-library scripts in `scripts/claude/`, wired in `.claude/settings.json` and tested by `scripts/test-claude-hooks.py` in `just script-test`; managed settings override both. Check effective rules with `/permissions` in an interactive session.
- Don't add blanket `cargo`/`just` allows: recipes, build scripts and tests execute repo code.
- Committing and pushing follow the [operating rules](operating-rules.md#git) (`D-215`, `D-216`, `D-227`); history rewrites stay with the owner, as tags, merges and every other push do. See [plan execution](plans/README.md#executing-a-plan) and [release handoff](releases.md#handoff-and-next-branch).
- Codex suggestion for interactive work: `codex --sandbox workspace-write --ask-for-approval on-request`. First builds download crates and may need approval, and so may writes under `.agents/` or `.codex/`. Project `.codex/` config and non-managed hooks only apply once the project is trusted. Exec-policy rules govern commands outside the sandbox and aren't a push ban.
- `.claude/settings.json` sets `disableClaudeAiConnectors: true`: no Tungsten session had called the claude.ai connectors (Consensus, Elicit, PubMed, Scite, Claude Docs), whose tools and instructions every prompt carried. It turns them off in this project only; a true in any settings source wins.
- `just ctx` holds Claude Code's memory index for this checkout (`~/.claude/projects/<slug>/memory/MEMORY.md`, `<slug>` the checkout's path with each character outside `[A-Za-z0-9]` as `-`) to 8,192 bytes, since it loads into every session's first turn; per-run notes live in its hubs. Without the file, as in CI, it prints `memory index: none`.
- Context (8.15): `autoCompactWindow` is 400,000 tokens, the largest window whose modeled saving over the survey's sessions was at least 75 % of 300k's (30.8 % against 34.9 % of their priced cost); the PreCompact hook (`scripts/claude/precompact.py`) asks the summary to keep each in-progress plan's path and step, `git status` and the latest test run's failing tests, read from the main and subagent transcripts, and exits 0 whatever happens, since a blocking PreCompact hook stops the compaction; the status line (`scripts/claude/statusline.py`) prints `ctx <tokens> <used %> · week <percent> (<age>)` from the session's context and `~/.claude.json`'s cached meter alone. `subagentPromptCacheTtl` stays unset: the hour's entries would have cost 21.5M priced units more over the survey's 9,003 subagent turns. Heavy reads go to subagents ([habits](operating-rules.md#habits)).
- Shorter outputs, a trial since 2026-12-25: `bashOutputMaxChars` is 16,000, where Claude Code's default is about 30,000. A command's longer output comes back as a 2 KB preview with the path of the whole, to search or to read in parts; a failed command's is not cut. Such outputs were 27 % of the text that Sexton's later runs read back, about 590 of a call's 2,432 tokens. Two columns of `just session-review` judge the trial at the next session review: `tok/call`, the text a call brings back, which should fall, and `reread`, the later calls that name a cut output, which spend what the cut saved. Without a gain the line comes out.
- Hooks (8.15): after an Edit, Write or MultiEdit of a `.rs` file inside the project, `scripts/claude/format-rust.py` runs `rustfmt --edition 2024` on it (the pinned toolchain's, 10 s at most, silent, exit 0 whatever happens, so a syntax error is left to the compiler), which takes format fixes out of the loop; a headless probe's second Edit after a reformat succeeded. `scripts/claude/stop-check.py` is inert unless `TUNGSTEN_UNATTENDED=1`, which a headless chain run sets with `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP=2`: then a tracked file that differs from HEAD, or a failing `cargo fmt --all -- --check`, sends the session back once with the reason and the restore command. `/goal` is not used: it asks the model on every turn.
- Deferred: custom subagents, blanket execution allows and LSP plugins. 8.15 tried `rust-analyzer-lsp@claude-plugins-official` on two kit tasks (a crate-private rename across five files, a seeded signature change), twice per arm on one warm target: every run passed, no session called the `LSP` tool, and the arms' cost differed by 3.6 % once cache writes were priced as reads, so the plugin stays off. Explicit commands (`just` recipes and the raw `cargo` commands they wrap) are the shared workflow.

## Verifying a client

Run from the repo root, then from `crates/tungsten-render/`:

```bash
claude -p 'Without tools, list the instruction files loaded into your context.'
codex exec --sandbox read-only 'Without tools, list the AGENTS.md files you were given.'
```

Model self-reports can be wrong about duplication. For a firm answer, compare `claude -p --output-format json` usage across directories that contain canary files. Last verified 2026-10-29 with Claude Code 2.1.311 (results under [Instructions](#instructions)) and Codex CLI 0.160.0, which listed the root `AGENTS.md` from the root, and the root and render files from `crates/tungsten-render/`; rerun both checks after a client upgrade.

## Games made from the template

What `tungsten new` gives a game's agents (`D-312`, from 7.13g's evaluation and a survey of how clients and other projects guide agents).

- **What ships:** `AGENTS.md`, the game's rules and the kit's catalogue, always loaded, and `CLAUDE.md`, its one-line import; `README.md` and `tools/README.md` for people and agents alike. No skills, no copied docs, no client configuration: a skill copied into the game goes stale once the game moves to a newer engine, and measured skill use is uneven (a docs skill never invoked in 56 % of one framework's evaluated cases, <https://vercel.com/blog/agents-md-outperforms-skills-in-our-agent-evals>).
- **How each client loads it:** Claude Code loads the game's `CLAUDE.md` and so `AGENTS.md` through its import, and every `CLAUDE.md` in the folders above, so a game lives outside other repositories (<https://code.claude.com/docs/en/memory.md>). Codex reads one `AGENTS.md` a folder from the game's Git root down to its working folder, 32 KiB in all by default (<https://learn.chatgpt.com/docs/agent-configuration/agents-md.md>). Other clients that read `AGENTS.md` are listed at <https://agents.md/>.
- **Budgets:** `just ctx` holds `templates/basic/AGENTS.md` to 13,312 bytes and 100 lines.

### The index of the engine's files

- `AGENTS.md`'s section `## The engine's files` sends agents to the engine's own repository in Cargo's checkout, which `tungsten engine` prints (the `tungsten` package's `manifest_path` in `cargo metadata`, less `crates/tungsten/Cargo.toml`) at the revision `Cargo.lock` pins, so what they read matches the engine the game builds against, offline, and follows the pin when the game upgrades.
- It names the guide and `docs/levels.md` with the way to read them a section at a time, and the kit listing by search, because a whole read past a client's limit arrives cut: Claude Code shows a 2,000-character preview of a shell result past about 30,000 characters (<https://code.claude.com/docs/en/tools-reference.md>), and the evaluation's agents never read the saved rest.
- `just ctx` checks that each engine path the section names exists in this repository, the tree a game's checkout holds.

### Where a fix goes

A guidance fix lands where the agent was looking when it needed the answer, by the kind of answer: a command's message when a command it ran could have printed it; a line in the template's `AGENTS.md` when one line answers every task; the section of the doc it was reading (the guide, `docs/levels.md`, 01's README or tools guide) when the answer belongs to one kind of task; the item's own doc (its rustdoc, a kit field's description) when it was reading that item; and a rewording in place, naming the case that misled, when it had read the line and gone another way. A fix for one workspace's agents lands on that workspace's read path: 01's agents read 01's README, tools guide and rustdoc, and a template copy's agents read `AGENTS.md`, the guide and the `api/` listings. In 7.13g's two passes, fixes held where they landed on the reader's path and recurred where they landed off it or too narrowly worded.

### Verifying a copy

Make a copy with `tungsten new` outside any repository, then, from its folder:

```bash
claude -p 'Without tools, list the instruction files and skills loaded into your context.'
codex exec --sandbox read-only 'Without tools, list the AGENTS.md files and skills you were given.'
```

Both should name the copy's `AGENTS.md` (Claude through `CLAUDE.md`). Then follow the index as it reads: `tungsten engine` prints Cargo's checkout at the pinned revision, whose root holds `docs/getting-started.md`.

## Local check tiers

Run from the repository root with Rust, just, Python 3.12+, Bash, ShellCheck and actionlint installed. The [validation matrix](validation.md#change-to-check-matrix) owns change-to-check rules, targeted edit-loop commands and `just quick`; `just checks` follows [its selector semantics](validation.md#read-only-selector), and [its evidence rules](validation.md#evidence-and-hardware-boundaries) report a pixel test a CPU run skips as **not run**.

`just check` and `just test` run the tests on cargo-nextest when `cargo nextest --version` succeeds (`cargo install --locked cargo-nextest`; `.config/nextest.toml` runs every test and prints only failures), then the doctests on `cargo test --doc`; without it, or with `TUNGSTEN_TEST_RUNNER=cargo`, they run `cargo test` as CI does (8.15 measured `just check` 11.9 % faster on nextest). `just status` names the `claude` on `PATH` against the VS Code extension's, since headless runs use the `PATH` one, with the npm command that closes a gap; from 2.1.332 the package's postinstall script installs its native binary, so npm needs `--allow-scripts=@anthropic-ai/claude-code`.

`just ci` mirrors the informational CPU CI sequence; `just --list` and [justfile](../justfile) describe the recipes, including `level-check`, `physics-release`, API and template checks.

`just repo-check` checks asset coverage, active plan headers, maintained docs and active program documents one folder deep (including their README maps), local inline/reference destinations and Markdown fragments, decision IDs, plan citations, agent configuration, and `ROADMAP.md`'s sections, Now's one to three items and one-line items. Links and citations into the deleted records' folders (`docs/plans/archive/`, `docs/plans/1.0/`, `D-314`) are notes, never probed; fenced Markdown examples and the plan skeleton's future-location links are not active-document navigation. Version/changelog/DESIGN consistency and Rust manifest/index tests run afterward. Other Markdown and external URLs need separate review. In-progress plans are review notes; dates do not establish abandonment. Missing citations fail; historical changelog/decision citations and script-test fixtures remain exempt.

The checker is read-only and standard-library-only; it never follows directory symlinks during enumeration, guesses asset IDs or edits manifests. Asset coverage exceptions are listed in [assets](assets.md#coverage-exceptions); a new one needs a scoped checker review.

API snapshots use the pinned toolchain and `cargo-public-api` 0.52.0 (`cargo install --locked cargo-public-api@0.52.0`, `D-107`). Unused-dependency review uses `cargo shear --locked` (`cargo install --locked cargo-shear`); the test modules included with `#[path]` are listed under its `ignored-paths` in `Cargo.toml`. These tools stay local. Release preflight additionally needs Git, authenticated gh and network; use [the release guide](releases.md#ordinary-release) for its read-only inspection and the owner's block.

The exact-command permission syntax follows [Claude's permission rules](https://code.claude.com/docs/en/permissions); Codex instruction discovery follows [AGENTS.md guidance](https://developers.openai.com/codex/guides/agents-md/). These controls do not make repository code trusted: review recipe changes before executing them.
