# Workflow health (8.15, the redo's H3, `workflow-health`) — in progress

- **status:** in progress
- **goal:** Land 8.15 from the [roadmap redo](roadmap-redo.md)'s 8.15 row and §4's H3 notes and table (`D-324`): a transcript baseline first; a smaller fixed context (the claude.ai connectors and unused skills off, `MEMORY.md` under a byte cap that `just ctx` holds, its hubs pruned, the always-loaded files read for overlap); a bounded growing context (a compaction window set from the baseline, a PreCompact hook that keeps the plan, the step and the failing tests, heavy reads in subagents as an operating rule, a status line, the subagent cache TTL decided); a faster loop (`just check` and `just test` on cargo-nextest on a measured win, cargo-hakari probed, the `PATH` `claude` current with `just status` naming a gap); and fresh-context checks (a format hook, a Stop hook for headless chains, the rust-analyzer LSP plugin on its own target directory, `/code-review` before each code step's commit, the six project skills against a no-skill baseline, cargo-mutants and cargo-insta tried on one kit module). Each change lands with its number or is declined with its reason, within 8 % of the weekly meter.
- **non-goals:**
  - Engine, kit, example, template and tool code: nothing under `crates/`, `examples/`, `templates/`, `tools/`, `assets/` or `api/` changes (§5). A gap a trial finds goes to Later for 8.10, unfixed. The tiers (`D-237`), a runtime dependency, the template's shipped guidance (`D-312`, 8.5).
  - CI: no workflow change (Q2). CI stays informational (`D-070`) and keeps `cargo test` through `just check`'s fallback.
  - The survey's declined tools (sccache, the Cranelift backend, the parallel front end, split debug info, cargo-semver-checks, hyperfine, bacon, ccusage, output styles), `/goal` (Q9), `/insights`, and `disableBundledSkills`, which would remove `/code-review` (§2.3).
  - MCP servers other than the five claude.ai connectors (context7, easel, the IDE's): the baseline counts their calls, and one that costs context and that no session calls gets a Later line at Step 8.
  - The retake of the weighted cost per session and the share past 300k: 8.2's third plan takes it (§2.8).
- **files to touch:** paths from the repository root; `~` is `/home/joker`. "Local" marks a path Git ignores or one outside the repository. Before each step, every local file the step lists is copied to `perf-runs/815-health/backup/step<N>/`, and the ones that don't exist yet are named in its `absent.txt` (§6). `h3.py` is Step 1's and stays as Step 1 left it; later steps add their own scripts beside it.
  - Step 1: `perf-runs/815-health/` (new, local: `h3.py`, `README.md`, `baseline.json`); this plan.
  - Step 2: `.claude/settings.json`, `scripts/check-agent-context.py`, `docs/agent-setup.md`, `AGENTS.md` (overlap cuts only), `ROADMAP.md` (its Later row on agent memory); local: `~/.claude/projects/-home-joker-Projects-Tungsten/memory/` (`MEMORY.md`, `critique_cost_levers.md`, `plan_run_traps_hub.md`, `plan_writing_lessons.md`, `git_fetch_denied.md`, `agent_tooling_run_traps.md`, `milestone_step_refactor_outside_list.md`), `~/.claude/CLAUDE.md`, `~/.claude/RTK.md`, `perf-runs/815-health/`; this plan.
  - Step 3: `justfile`, `.config/nextest.toml` (new), `docs/validation.md`, `docs/agent-setup.md`, `scripts/status.py`, `scripts/test-status.py`; local: npm's `claude` (`~/.npm-global/`), `perf-runs/815-health/` (`speed.py`, new; `step3.json`), `target/h3-unify/` (deleted after); this plan.
  - Step 4: `.claude/settings.json`, `scripts/claude/precompact.py` (new), `scripts/claude/statusline.py` (new), `scripts/test-claude-hooks.py` (new), `justfile` (`script-test`'s list), `.gitignore` (the comment at line 49 only), `docs/operating-rules.md`, `docs/agent-setup.md`, `AGENTS.md` (one line, within its budget); local: `perf-runs/815-health/` (`context.py`, new; `step4.json`), `target/h3-demo/` (deleted after); this plan.
  - Step 5: `.claude/settings.json`, `scripts/claude/format-rust.py` (new), `scripts/claude/stop-check.py` (new), `scripts/test-claude-hooks.py` (new when Step 4 was skipped), `justfile` (`script-test`'s list, only when Step 4 was skipped), `rust-analyzer.toml` (new, only with the plugin kept), `docs/agent-setup.md`; local: `perf-runs/713-chain/spawn.sh`, the toolchain's rust-analyzer component, the plugin's install, `perf-runs/815-health/` (`quality.py`, new; `step5.json`), `target/h3-lsp/` (deleted after); this plan.
  - Step 6: `.claude/skills/<the six>/SKILL.md`, `.claude/skills/tungsten-plan/skeleton.md` and `.claude/skills/tungsten-next/prompts.md` (a revision only for a miss), `.claude/skills/tungsten-plan/SKILL.md` (the `/code-review` line), `docs/operating-rules.md` (Plans); local: `perf-runs/815-health/skills/`; this plan.
  - Step 7: `ROADMAP.md` (Later lines only), `docs/agent-setup.md` (a kept tool only); local: the cargo-mutants and cargo-insta installs, `target/h3-trials/` (deleted after); this plan.
  - Step 8: `DECISIONS.md`, `docs/DECISION_INDEX.md`, `docs/plans/roadmap-redo.md` (8.15's row, §4's H3 Measured row, the 2026-11-30 answers' Proof line), `docs/known-issues.md` and `ROADMAP.md` (Later lines only, for follow-ups); local: `perf-runs/815-health/` (`close.json`), `target/h3-demo/` (deleted after); this plan.
  - Step 9: this plan (deleted), `ROADMAP.md`, `perf-runs/815-health/README.md` (local); any file that cites this plan.
- **ordered steps:** (1) The baseline. (2) The fixed context. (3) Speed. (4) The growing context. (5) Hooks, the LSP plugin and a `/code-review` trial. (6) The skills against a no-skill baseline. (7) cargo-mutants and cargo-insta. (8) The retake, the decision and the records. (9) Close.
- **done-when:** every step's done-when passes, quoted in the evidence log, or its change is declined or the step skipped with its reason; `just check` passes; the probe's first-turn context and `just check`'s warm time retaken before the decision (Step 8), the first lower than Step 1's when Step 2 landed and the second lower when nextest landed; the compaction demo works on the final settings when Step 4 landed; nothing under `crates/`, `examples/`, `templates/`, `tools/`, `assets/`, `api/` or `.github/`, nor the root `Cargo.toml` or `Cargo.lock`, moved since `d398e6dc`; the spend under 8 % of the week, or its overrun stated in the decision (§2.7); the plan deleted with its citations, `workflow-health` out of Now and the `phase-8` line naming 8.2's third plan next with the retake.

Item `workflow-health` in [ROADMAP.md](../../ROADMAP.md) (from the `phase-8` line: 8.15 runs before 8.2's third plan), from the [roadmap redo](roadmap-redo.md)'s 8.15 row, its §4 H3 notes and table and its 2026-11-30 answers (`D-324`). Written 2026-11-30 at `d398e6dc` (0.122's branch, after `minds-and-squads` closed). Runs under the [tungsten-plan skill](../../.claude/skills/tungsten-plan/SKILL.md) and the [operating rules](../operating-rules.md), and differs in three ways:
- Most of its measurements are local: `perf-runs/` is git-ignored (`.gitignore:31`), as H1's and H2's measurements were, so each evidence row quotes its numbers and names its files.
- It edits files outside Git (the memory folder, `~/.claude/CLAUDE.md`, `~/.claude/RTK.md`, the `PATH` `claude`, local tools, `perf-runs/713-chain/spawn.sh`): a stop restores them from the step's checkpoint under `perf-runs/815-health/backup/`, not from `HEAD`.
- A spend line (§2.7) sheds trials in a stated order and keeps a reserve for the retake and the close under the 8 % cap.

## Context digest

- H1 and H2 (the redo's §4) cut bookkeeping; nothing measured what a session's context costs until the owner's survey of 2026-11-30 (`D-324`): a ~58k first turn (this session's was 57,590), cache reads 78.5 % of the week's weighted cost and 58.6 % on turns past 300k of context, 19 of 39 sessions past 300k and 12 past 600k; five research connectors and ~25 unused skills in every prompt; a 16 KB `MEMORY.md`; `just check` on `cargo test`; the `PATH` `claude` at 2.1.110 against the extension's 2.1.332; no LSP, and only PreToolUse hooks.
- `D-324` sets the scope, the 8 % cap and the rule that each change lands measured or declined. It put 8.15 before 8.2's second plan so that plan would retake the baseline; the owner then ran `minds-and-squads` first (A20), so its plan and run sessions become the "before" pair and 8.2's third plan the retake (§2.8, Q10).
- Reused, local: `perf-runs/713-chain/spend.py` (spend in % of the week), `perf-runs/20261031-overhead-7.8/classify.py` (H1's bookkeeping classifier, which H2 retook), `perf-runs/20261029-h2-skills/` (H2's skill evaluations, with the traps its memory note records).
- The settings, hook fields and limits cited here were read from the 2.1.332 binary (§1); a later extension may rename one, which that change's done-when catches.

## 1. Audit

Read at `d398e6dc`, and on this machine on 2026-11-30.

| # | Finding | Evidence |
| --- | --- | --- |
| A1 | `just test` runs `cargo test --workspace --locked "$@"`; `just check` runs `fmt-check`, `lint`, then `cargo test --workspace --locked -q`; `just ci` runs `check` first | `justfile:25-30`, `:168` |
| A2 | CI's Linux job runs `just check`, installs `just` and `cargo-deny` by `cargo install` and ShellCheck and actionlint by SHA-256; the Windows job runs `cargo test` itself; `just release minor` waits for CI on HEAD (`D-232`) | `.github/workflows/ci.yml:72-99`, `:148` |
| A3 | cargo-nextest 0.9.133 is installed; cargo-hakari, cargo-insta and cargo-mutants are not. Every `harness = false` target is a criterion bench, so nextest runs every test `cargo test` runs but the doctests | `cargo nextest --version`; `crates/tungsten-core/Cargo.toml:23-45`, `crates/tungsten-kit/Cargo.toml:19-21`, `crates/tungsten/Cargo.toml:41-43`, `crates/tungsten-render/Cargo.toml:25-27` |
| A4 | The tracked `.claude/settings.json` holds one env variable and an exact allow list; the PreToolUse guard sits in the untracked `.claude/settings.local.json`; user settings hold `rtk`, the push guard and `modelSettings`' effort, no status line | `.claude/settings.json`; `~/.claude/settings.json` (keys projected) |
| A5 | `.claude/*` is ignored but `settings.json` and the six skills ("personal settings, hooks and state stay local"); agent-setup sends hooks to local or user settings and defers hooks, custom subagents and LSP plugins | `.gitignore:49-61`; `docs/agent-setup.md:31`, `:35` |
| A6 | 2.1.332's settings: `disableClaudeAiConnectors` (true in any source wins); `skillOverrides`, per skill `on`, `name-only`, `user-invocable-only` or `off`; `disableBundledSkills` removes the bundled skills and workflows; `autoCompactWindow` in tokens, also per model in `modelSettings` and as `CLAUDE_CODE_AUTO_COMPACT_WINDOW`; no `autoCompactThreshold` setting, the threshold being `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`; `idleCompaction`; `subagentPromptCacheTtl`, `5m` or `1h`, for everything outside the main conversation | the extension's binary, `rg -a` on each name |
| A7 | PreCompact's input carries `trigger` and `custom_instructions`; a succeeding hook's stdout, cut to 10,000 characters, joins the summary's instructions; a blocking hook stops the compaction ("Compaction blocked by PreCompact hook") | binary |
| A8 | The status line's input carries the context's `total_input_tokens`, `context_window_size`, `used_percentage` and `remaining_percentage`; Stop's input carries `stop_hook_active` | binary |
| A9 | The main thread writes 1-hour cache entries (`ephemeral_1h_input_tokens`; this session's first turn wrote 28,835 and read 28,753), which cost 2× input at API prices, not `D-324`'s 1.25 | this session's transcript |
| A10 | `MEMORY.md` is 16,347 B, 105 index lines over 268 notes; the three largest hubs are `critique_cost_levers.md` 27,396 B, `plan_run_traps_hub.md` 27,023 B and `plan_writing_lessons.md` 22,219 B; `ROADMAP.md`'s Later row names three stale notes | the memory folder; `ROADMAP.md:94` |
| A11 | `just ctx` budgets `AGENTS.md` (6,144 B; 6,022 used), the LLM index (12,288 B; 12,280 used), the render and template rules and the skills (bodies 8 KiB, descriptions 300 characters); it leaves memory out | `scripts/check-agent-context.py:5-7`, `:23-30`, `:51-52` |
| A12 | Always loaded beside the client's prompt: `CLAUDE.md` → `AGENTS.md` (6,022 B), `~/.claude/CLAUDE.md` (3,218 B) with its `@RTK.md` (964 B), and `MEMORY.md` | `wc -c` |
| A13 | The `PATH` `claude` is npm's 2.1.110 (`~/.npm-global/bin/claude`); the extension's binary is 2.1.332 (`$CLAUDE_CODE_EXECPATH`); `just status` prints no client versions | `claude --version`; `scripts/status.py:5`, `:129-169` |
| A14 | `/usr/lib/rustup/bin/rust-analyzer` is rustup's proxy; no toolchain has the component ("Unknown binary 'rust-analyzer' in official toolchain '1.98.1-x86_64-unknown-linux-gnu'"); `rust-toolchain.toml` calls it optional editor setup; `rust-analyzer-lsp` is in the known `claude-plugins-official` marketplace | `rust-toolchain.toml:1-7`; `~/.claude/plugins/known_marketplaces.json` |
| A15 | `status.py` parses each plan's ordered steps and evidence rows; its tests load it by path, patch its functions and pin five sections in order | `scripts/status.py:197-255`; `scripts/test-status.py:12`, `:89` |
| A16 | `just script-test`, which CI runs, lists each script test by name | `justfile:66-81` |
| A17 | The weekly meter's cache was fetched 2026-11-28 22:26Z at 91 %, before the 2026-11-30 08:00Z reset; the last exchange rate is 8.8M weighted units per 1 % (2026-11-16) | `~/.claude.json` (`.cachedUsageUtilization` only); `perf-runs/713-chain/spend.py` |
| A18 | H2 evaluated four skills on tasks D, P, R and X, three arms, blind graders, 6.74M tokens; answers leaked from the live tree, and copies had to meet each task's premise | `perf-runs/20261029-h2-skills/` |
| A19 | 107 GB free on the repository's disk; `target/` holds 149 GB | `df -h`, `du -sh target` |
| A20 | `minds-and-squads` ran before 8.15 at the owner's request, so 8.2's third plan is the first under 8.15 | `ROADMAP.md:7` |
| A21 | `docs/validation.md` calls `just check` "formatting, strict workspace clippy, tests and doctests" and puts the edit loop on `cargo test -p` | `docs/validation.md:7`, `:9` |

## 2. Design

### 2.1 Measures

Step 1's `perf-runs/815-health/h3.py` takes these, standard library only, run `python3 -I -B`; each subcommand writes its keys into the JSON `--out` names. Later steps' scripts (`speed.py`, `context.py`, `quality.py`) load its readers by path and leave it unchanged.
- **Transcripts:** `~/.claude/projects/-home-joker-Projects-Tungsten/*.jsonl` are main threads and `<session>/subagents/**/*.jsonl` subagents and workflow agents, deduped by `message.id`. A turn is one assistant message; its context is `input_tokens + cache_creation_input_tokens + cache_read_input_tokens`.
- **Weighted cost:** `D-324`'s weights (input 1, cache write 1.25, cache read 0.1, output 5), for comparison with the survey; and a priced variant, 1-hour writes at 2 and 5-minute writes at 1.25 (A9), for the TTL and the replay.
- **`survey`**, over the 7 days before Step 1 starts: the first-turn context (the median of the 39 newest main sessions); the weighted mix; the share of the weighted cost that is cache reads on turns past 300k; sessions peaking past 300k and past 600k; the weighted cost per session (a main thread with its subagents), median. For the minds-and-squads pair (its plan session and its run sessions, found by `rg -l -F 'minds-and-squads.md'` over the main transcripts and told apart by their first prompts): weighted cost, output, peak context and compactions each, and the bookkeeping share by `classify.py` with `SESSIONS` set to the pair. Over every Tungsten transcript: Skill calls by name and typed `<command-name>`s; MCP calls by server. Per run session: `cargo fmt` and `just fmt` calls and format failures (`Diff in` in a check's output); failed Edits (`String to replace not found`, `modified since read`); test-runner output bytes. Every turn outside the main conversation (subagents, workflow agents), with its gap from the same agent's previous turn and its cache reads and writes by TTL, for the TTL replay (§2.4).
- **`probe`:** `claude -p 'Reply with the single word ok.' --output-format json` from the repository root, by the extension's binary (`$CLAUDE_CODE_EXECPATH`, else the newest `~/.vscode/extensions/anthropic.claude-code-*/resources/native-binary/claude`) with every `CLAUDE*` variable scrubbed; the first-turn context from its usage; the median of `--runs`; the binary's version. Step 1 also runs `-p '/context'`, `-p '/usage'` and `-p '/skill-doctor'` once each and keeps the text, or "not run: <its first line>".
- **`timing`:** one untimed `just check`, then `--runs` timed ones (`time.monotonic()`), each exiting 0, with output bytes; the edit loop: `touch crates/tungsten-kit/src/lib.rs`, then `cargo test -p tungsten-kit --lib --locked -q choice`, `--runs` times, each asserting a nonzero test count, since a filter matching nothing exits 0. `--runner both` alternates `TUNGSTEN_TEST_RUNNER=cargo` with the nextest path.
- **`spend`:** spend.py's sum from `--since`, as % of the week at §2.7's rate.

### 2.2 Where things live

- Shared settings go in the tracked `.claude/settings.json`: the connectors, the skill overrides, the compaction window, the hooks, the status line, the cache TTL and the LSP plugin. Its `permissions` block does not move (§5).
- Shared hook scripts go in `scripts/claude/` (tracked; `.claude/hooks/` stays ignored as `.gitignore:49` says, the comment naming the new home), standard-library Python run as `python3 -I -B "$CLAUDE_PROJECT_DIR"/scripts/claude/<name>.py`, each exiting 0 on any internal error, since a PreCompact hook that blocks stops the compaction (A7). `scripts/test-claude-hooks.py` tests them and joins `just script-test`. Personal hooks (`guard.sh`, `rtk`, the push guard) stay where they are.
- `docs/agent-setup.md` replaces its deferral (`:35`) and its hooks line (`:31`) with what lands; the decision (Step 8) records the policy.

### 2.3 The fixed context (Step 2)

- `disableClaudeAiConnectors: true`, once the survey's MCP counts show no Tungsten call to Consensus, Elicit, PubMed, Scite or Claude Docs.
- `skillOverrides`: a skill with no Skill call and no typed command in any Tungsten transcript goes `user-invocable-only` when it ships with Claude Code (a person may still type it) and `off` otherwise; the six project skills, `critique`, `code-review` and every skill a transcript used stay on. Keys are the names the session lists; the probe checks the drop, and a no-tools probe that names the skills it sees checks the keys. `disableBundledSkills` stays unset.
- `MEMORY.md` at or under 8,192 B (Q4): the per-run trap lines move into `plan_run_traps_hub.md`; the three notes the Later row names are pruned (`git_fetch_denied`'s quote of `roadmap.py`'s fetch, `agent_tooling_run_traps`' perf-gate bullet, `milestone_step_refactor_outside_list`); feedback and reference lines stay. The three hubs at or under 12,288 B each, pruned to what still applies (critique costs to a table of recent rounds and the levers). `check-agent-context.py` checks the index when `~/.claude/projects/<slug>/memory/MEMORY.md` exists (`<slug>` the repository's resolved path with each character outside `[A-Za-z0-9]` replaced by `-`), printing its bytes and failing over the cap; when it is absent, as in CI, it prints `memory index: none` and passes. Its self-test gains both fixtures.
- Overlap: `AGENTS.md`, `~/.claude/CLAUDE.md`, `RTK.md` and `MEMORY.md` read together; a rule stated twice stays where its scope fits (Tungsten's in `AGENTS.md`, cross-project in the global files) and the copy goes; the global files keep every cross-project rule (Q11).

### 2.4 The growing context (Step 4)

- **Window.** `context.py replay` models each main session in the survey under a window W of 200k, 300k, 400k, 500k or 600k against none. At the first turn whose context reaches W, a compaction costs a read of that context (0.1) and a summary's output (5 per token; the median summary of the transcripts' own compactions, else 8k); later turns carry the session's first-turn context, the summary and a 50k re-read allowance in place of what was dropped, written once at 2; it compacts again on reaching W. The pick is the largest W whose modeled saving is at least 75 % of the 300k window's, or 400k when the model cannot run (Q3). It is set as `autoCompactWindow`.
- **PreCompact hook** (`scripts/claude/precompact.py`): prints at most 10,000 characters asking the summary to keep, verbatim, each in-progress plan's path and its step in progress (the first `### Step` heading without an evidence row, by `status.py`'s parsers loaded by path), `git status --porcelain` (20 lines at most), and the failing tests of the session's latest test run, wherever it ran: the main transcript (`transcript_path`) and the session's subagent transcripts (`<transcript_path without .jsonl>/subagents/**/*.jsonl`) are scanned and the newest run by timestamp wins; cargo's `test … FAILED` and `---- … stdout ----` lines and nextest's `FAIL [` lines name its failures, and "none" stands when that run passed.
- **Heavy work in subagents.** A rule in `docs/operating-rules.md`'s Habits, naming its failure from the survey: a dump read in the main thread is read again on every later turn (a 30k-token log costs 3,000 weighted units a turn), and long sessions, not the fixed prompt, are most of the cost. Heavy reads (over about 300 lines), full test runs and audits go to a subagent that returns the conclusion; a subagent that runs tests quotes each failing test's line as the runner printed it (`test … FAILED`, `FAIL [`), so the main thread and the hook both see it; edits and the evidence stay in the main thread. `AGENTS.md` gains one line pointing at it only within its budget.
- **Status line** (`scripts/claude/statusline.py`): `ctx <tokens> <used %> · week <percent> (<age>)`, from the input's context fields (A8) and `~/.claude.json`'s `.cachedUsageUtilization` alone; it prints nothing else from that file. The extension may not draw it, so the owner tries it in a terminal session (Q8).
- **Subagent cache TTL.** `context.py ttl` prices each agent outside the main conversation twice. The 5-minute side is its observed cost (writes 1.25, reads 0.1). The hour's side keeps every turn's observed reads, a first turn's shared-prefix reads included, and turns into reads the part of a turn's writes that rewrote the agent's previous context (at most that context less the turn's reads) when the turn's gap from the agent's previous turn is over 300 s and at most 3,600 s; every write is priced 2. A shared prefix that another agent's longer-lived entry would have kept is not credited, which leans against the hour. `subagentPromptCacheTtl: "1h"` lands only when the hour's side costs at least 0.1 % of the week less.

### 2.5 Speed (Step 3)

- **nextest.** `.config/nextest.toml`'s default profile sets `fail-fast = false` (a stopped run proves nothing past its first failure), `status-level = "fail"`, `final-status-level = "fail"` and `failure-output = "final"`, so the output a session reads stays near `cargo test -q`'s. `just test` and `just check` run `cargo nextest run --workspace --locked`, then `cargo test --workspace --doc --locked -q`, when `cargo nextest --version` succeeds and `TUNGSTEN_TEST_RUNNER` is not `cargo`; otherwise `cargo test --workspace --locked -q` as today, which keeps CI's run unchanged (Q2). It lands when `just check`'s warm median falls by at least 10 %, the test names match (`speed.py same-tests`: nextest's list against `cargo test -- --list`'s outside its doc-test sections) and three full `just check` runs pass in a row. A test that fails only under nextest goes in a test group with `max-threads = 1` (`[[profile.default.overrides]]`), never a code change (§6). `docs/validation.md`'s edit loop changes only on its own measured win.
- **hakari.** `speed.py unify` builds `-p example-01-platformer`, `-p example-02-bench`, `-p tungsten-kit --tests` and `-p tungsten-cli` back to back in a fresh `CARGO_TARGET_DIR=target/h3-unify` with `--message-format json`, listing each third-party package built more than once with different features and its seconds. Under 10 % of a back-to-back build's time, hakari is declined without installing. Otherwise it is measured in an export with its workspace-hack crate, and a win of 10 % or more becomes a Later line with its number (written at Step 8), not an adoption here: the hack crate edits the workspace's member list (`Cargo.toml:9`), every member's manifest and `Cargo.lock`, which this plan leaves alone (§5, Q5).
- **The `PATH` `claude`.** `npm install -g @anthropic-ai/claude-code@<the extension's version>`. `status.py`'s sessions section gains one line, `claude: PATH <v>, extension <v>`, adding `gap: npm install -g @anthropic-ai/claude-code@<v>` when they differ and reading `unavailable` when either is missing; its tests patch the two version reads.

### 2.6 Quality (Steps 5 to 7)

- **Format hook** (`scripts/claude/format-rust.py`, PostToolUse on `Edit|Write|MultiEdit`): a `.rs` path inside the project runs `rustfmt --edition 2024` (the repository's `rustfmt.toml`), a 10 s timeout, silent and exiting 0 whatever happens. rustfmt follows `mod` declarations into child files, which every commit leaves formatted. It lands when `quality.py edit-probe` shows a second Edit after a reformat succeeding.
- **Stop hook** (`scripts/claude/stop-check.py`): inert unless `TUNGSTEN_UNATTENDED=1`; then a modified tracked file or a failing `cargo fmt --all -- --check` exits 2 with the reason and the restore command, once (`stop_hook_active` passes). `perf-runs/713-chain/spawn.sh` sets the variable and `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP=2`. `/goal` is declined: it asks the model on each turn (Q9).
- **LSP.** `rustup component add rust-analyzer --toolchain 1.98.1`; `rust-analyzer.toml` with `[cargo]` `targetDir = true`, its own `target/rust-analyzer` off cargo's lock; the plugin `rust-analyzer-lsp@claude-plugins-official`. `quality.py lsp` runs two Rust tasks in an export of HEAD (a crate-private kit function renamed across files; a seeded signature error fixed; each ending in the kit's tests) twice per arm, the plugin on and off by `--settings`, on one warm target; per run it records the pass, tool calls, `cargo` calls, weighted tokens, wall time and whether rust-analyzer used its own directory. The plugin is kept, at project scope, when its arm passes as often and its median weighted tokens fall by 10 % or its median `cargo` calls by one; it is declined otherwise.
- **`/code-review`.** Step 5 runs `/code-review medium` on its own diff before its commit; the review's spend (its subagents' transcripts) and its findings, each checked against the code, go in the evidence. Step 6 writes the rule into the plan skill's Running section and the operating rules' Plans: each code step's diff is reviewed before its commit, at `medium`, or `low` when the trial cost more than 0.3 % of the week (Q6).
- **Skills.** `claude plugin eval` when its help shows runs with and without a skill from a local plugin directory, else H2's harness. Tasks: H2's D, P, R and X where a copy at today's tree still meets their premises, one for `tungsten-perf` (a speed-up claim's done-when) and one for `tungsten-wgpu` (an instance-layout change). Copies sit outside any repository at `d398e6dc`, so neither this plan nor `perf-runs/` is readable. Arm S's copy keeps the skills, or takes them from a plugin directory under `plugin eval`; arm N's copy holds neither `.claude/skills/` nor `.agents/skills/`, its prompt forbids reading skill files, and the six are off by `skillOverrides`. Under either harness, a run is void and rerun when, in arm N, a tool call opens a skill file (`SKILL.md`, `skeleton.md`, `prompts.md`) or calls the Skill tool, or a result quotes a line unique to a skill's body (H2's scan, A18), or when, in either arm, a call opens this plan; an index row that only names a skill's path voids nothing, since `AGENTS.md:11` sends every agent to that index. Each arm runs each task once; scripted checks come first, then one blind grader a skill. A skill that misses an item N passes gets one revision and a rerun (H2's rule); one that gains nothing over N is kept and named in a Later line (written at Step 8), not cut here.
- **mutants and insta** (Step 7: local installs, an export under `target/h3-trials/`): `cargo mutants` on `crates/tungsten-kit/src/ai/cover.rs` with the workspace's tests, 90 minutes at most; a missed mutant in code a test runs is a gap. One insta snapshot of `cover_points`' output beside the existing test; a gap is a derived structure no test pins. A tool is kept, as a local tier in `docs/agent-setup.md`, only for a gap, each gap a Later line for 8.10.

### 2.7 Spend line

The line is read at each step's start and never voids a step's finished measurements; it gates no done-when but Step 8's statement of it. The spend is every transcript's weighted units since this plan session's start (`2026-12-01T01:39:40Z`), by `h3.py spend`, in % of the week at the cached meter's rate when `.cachedUsageUtilization.fetchedAtMs` falls after the week's start, else at 8.8M units per 1 % (A17). Other sessions in the window count too, which only makes the line conservative. Each evidence row quotes it.
- At 6 %: shed, in order, Step 7, Step 6's skill runs not yet started, then Step 5's LSP runs, each declined "not measured: the spend line".
- At 7 %: no new trial; Steps 8 and 9 only. The last 1 % is their reserve: Step 8's probes, timing and demo cost about 0.05 % by Step 1's probe costs, the rest their turns.
- Past 8 % at Step 8: Steps 8 and 9 still run; the decision states the overrun and its cause, and Step 9's evidence row the final spend.

### 2.8 The retake

8.2's third plan, the first under 8.15 (A20), retakes with `h3.py survey --pair <its topic>` against the minds-and-squads pair: the weighted cost per session and the share past 300k lower; its critique findings and its run's skipped steps no worse; compactions per session and format churn recorded. `perf-runs/815-health/README.md` keeps the method, the decision cites it, and the `phase-8` line names the retake (Step 9).

## 3. Steps

### Step 1: The baseline

- **Files:** `perf-runs/815-health/` (new, local: `h3.py`, `README.md`, `baseline.json`); this plan (`status: in progress`, the evidence row).
- **Change:** `h3.py`'s `survey`, `probe`, `timing` and `spend` (§2.1), taken before any setting moves; `README.md` names the method and the windows.
- **Done-when:**
  - `python3 -I -B perf-runs/815-health/h3.py survey --out perf-runs/815-health/baseline.json` → exit 0.
  - `python3 -I -B perf-runs/815-health/h3.py probe --runs 3 --out perf-runs/815-health/baseline.json` → exit 0, three first-turn sums and their median printed.
  - `python3 -I -B perf-runs/815-health/h3.py timing --runs 3 --out perf-runs/815-health/baseline.json` → exit 0, each `just check` exiting 0 and the loop's filter running a nonzero count.
  - `jq -e '[.first_turn, .mix, .past_300k, .peaks, .sessions, .pair, .bookkeeping, .skills, .mcp, .fmt, .edits, .subagent_turns, .check, .loop, .probe, .commands] | all(. != null)' perf-runs/815-health/baseline.json` → exit 0 (a value, or a string starting `not run:`).
  - `python3 -I -B perf-runs/815-health/h3.py spend --since 2026-12-01T01:39:40Z` → printed; it gates none of the step's finished measurements (§2.7).
- **Commit:** `docs(plans): start workflow-health with its baseline`
- **Moves:** none.

### Step 2: The fixed context

- **Files:** as the header lists.
- **Change:** backups first; the connectors and skill overrides (§2.3); the memory index and hubs pruned and the Later row's notes fixed; the index check in `check-agent-context.py` with its self-test fixtures; the overlap cut; agent-setup's Skills and Permissions sections name the settings and the cap; the Later row removed.
- **Done-when:**
  - `jq -c '{c: .disableClaudeAiConnectors, s: (.skillOverrides | length)}' .claude/settings.json` → `c` true, `s` the evidence row's count.
  - `python3 -B scripts/check-agent-context.py --self-test` → `self-test: OK`, an index over the cap failing and a missing one passing among its fixtures.
  - `just ctx` → exit 0, printing the memory index at or under its cap (8,192 B, or Q4's fallback).
  - `wc -c` on the three hubs → each at or under 12,288.
  - `rg -q 'Agent memory outside H2' ROADMAP.md; test $? -eq 1` → exit 0.
  - `python3 -I -B perf-runs/815-health/h3.py probe --runs 3 --out perf-runs/815-health/step2.json` → median below Step 1's; the delta and the bytes cut from each always-loaded file in the evidence.
  - `just repo-check` → exit 0.
- **Commit:** `chore(agents): turn off connectors and unused skills, cap memory`
- **Moves:** the tracked settings' new keys; the memory folder and the global files (backed up).

### Step 3: Speed

- **Files:** as the header lists.
- **Change:** `timing --runner both` with `.config/nextest.toml` in place; on the §2.5 win, the recipes and `docs/validation.md`'s `just check` line, else the recipes unchanged and nextest declined with its numbers; `speed.py unify`; npm's `claude` updated; `status.py`'s client line and its tests; agent-setup's Local check tiers name nextest and the client line.
- **Done-when:**
  - `python3 -I -B perf-runs/815-health/h3.py timing --runner both --runs 3 --out perf-runs/815-health/step3.json` → exit 0, both medians and output bytes printed.
  - With nextest landed: `python3 -I -B perf-runs/815-health/speed.py same-tests` → exit 0; `for i in 1 2 3; do just check || exit 1; done` → exit 0; `TUNGSTEN_TEST_RUNNER=cargo just check` → exit 0.
  - `python3 -I -B perf-runs/815-health/speed.py unify --out perf-runs/815-health/step3.json` → exit 0, the packages built twice and their seconds printed (or none); `test ! -e target/h3-unify` → exit 0 after its deletion.
  - `claude --version` → the extension's version; `just status` → a `claude:` line without `gap`; `python3 -B scripts/test-status.py` → OK, a gap case among its tests; `just script-test` → exit 0.
- **Commit:** `build(just): run tests on cargo-nextest, status names a claude gap` (`docs(plans): …` with nextest declined)
- **Moves:** `just check`'s and `just test`'s runner and output, on the win; `just status`'s sessions section, one line.

### Step 4: The growing context

- **Files:** as the header lists.
- **Change:** `context.py replay` and the window (§2.4); the PreCompact hook and the status line with their tests in `script-test`; the subagent rule in the operating rules (and one `AGENTS.md` line within budget); the TTL from `context.py ttl`; agent-setup's hook and settings lines; the `.gitignore` comment.
- **Done-when:**
  - `python3 -I -B perf-runs/815-health/context.py replay --out perf-runs/815-health/step4.json` → exit 0, the modeled cost at each W and the pick printed; `jq '.autoCompactWindow' .claude/settings.json` → the pick.
  - `python3 -B scripts/test-claude-hooks.py` → OK: an in-progress fixture plan's path and step named; a cargo failure in the main transcript and a nextest failure in a subagent transcript each found, the newer winning; the output at most 10,000 characters; exit 0 on broken input; the status line's fixture line.
  - `python3 -I -B perf-runs/815-health/context.py compact-demo` → exit 0: in a scratch repository (`target/h3-demo/`: a seeded in-progress plan, `scripts/status.py`, `scripts/claude/`, the settings and a one-test crate whose test fails), a headless session that runs the failing test through a subagent and is then compacted (by `/compact` on resume, else under the smallest window the binary accepts) has a summary naming the plan's path, its step and the failing test, and its next answer names all three; `test ! -e target/h3-demo` after.
  - `python3 -I -B perf-runs/815-health/context.py ttl --out perf-runs/815-health/step4.json` → exit 0, both replays' costs printed; `jq '.subagentPromptCacheTtl' .claude/settings.json` → `"1h"` only at a net saving of 0.1 % of the week, else `null`.
  - `rg -n 'subagent' docs/operating-rules.md` → the rule; `just ctx` → exit 0; `just script-test` → exit 0.
- **Commit:** `chore(agents): compaction window, precompact hook and status line`
- **Moves:** the tracked settings' hooks, window, status line and TTL; `script-test`'s list.

### Step 5: Hooks, the LSP plugin and a `/code-review` trial

- **Files:** as the header lists.
- **Change:** the format and Stop hooks with their tests; `spawn.sh`'s two variables; the rust-analyzer component, `quality.py lsp` and, on a kept win, the plugin at project scope and `rust-analyzer.toml`; agent-setup's LSP and hook lines; `/code-review medium` on the step's diff before the commit, its findings checked and fixed or recorded.
- **Done-when:**
  - `python3 -B scripts/test-claude-hooks.py` → OK: a misformatted temporary `.rs` file formatted, a non-Rust path and a path outside the project untouched, a syntax error left as it is with exit 0; the Stop hook inert without the variable, blocking on a modified tracked file in a temporary repository and passing on a clean one.
  - `python3 -I -B perf-runs/815-health/quality.py edit-probe` → exit 0: in a scratch copy, a headless session's two Edits of one `.rs` file, the first misformatted, both succeed and the file ends formatted.
  - `python3 -I -B perf-runs/815-health/quality.py stop-probe` → exit 0: in a scratch repository with `TUNGSTEN_UNATTENDED=1`, a session asked to stop with a modified tracked file is sent back once and ends with a clean tree.
  - `rustup run 1.98.1 rust-analyzer --version` → a version; `python3 -I -B perf-runs/815-health/quality.py lsp --runs 2` → exit 0, each arm's passes, tool calls, `cargo` calls, weighted tokens and wall time printed; `test ! -e target/h3-lsp` after.
  - The `/code-review` trial's spend and findings in the evidence; `just script-test` → exit 0.
- **Commit:** `chore(agents): format and stop hooks, rust-analyzer plugin`
- **Moves:** the tracked settings' hooks and plugin.

### Step 6: The skills against a no-skill baseline

- **Files:** as the header lists.
- **Change:** the method (§2.6) chosen by `claude plugin eval --help`; the tasks' copies checked against their premises before launch; the runs, the grades and one revision a miss; then the `/code-review` rule at Step 5's level.
- **Done-when:**
  - Each skill's S and N item counts, scripted and graded, in `perf-runs/815-health/skills/summary.md` and the evidence; each revision's rerun passing the item it missed.
  - `rg -n 'code-review' .claude/skills/tungsten-plan/SKILL.md docs/operating-rules.md` → one line in each; `just ctx` → exit 0.
- **Commit:** `docs(skills): code-review before each code step, evaluation fixes`
- **Moves:** the skills' text, only for a miss.

### Step 7: cargo-mutants and cargo-insta

- **Files:** as the header lists.
- **Change:** both installed with `cargo install --locked`; the export under `target/h3-trials/`; the mutants run and the insta trial (§2.6); a Later line per gap and a local tier in agent-setup for a kept tool; the export deleted.
- **Done-when:**
  - `cargo mutants --version` and `cargo insta --version` → versions; the mutants run's counts by outcome (caught, missed, timeout, unviable) and its minutes in the evidence, at most 90; the insta trial's verdict.
  - `test ! -e target/h3-trials` → exit 0; `just repo-check` → exit 0.
- **Commit:** `docs(plans): record the mutants and insta trials`
- **Moves:** none in the tree but Later lines.

### Step 8: The retake, the decision and the records

- **Files:** as the header lists.
- **Change:** first the retake, on the tree the earlier steps left: the probe, the timing, the compaction demo and the spend. Then `D-32[6]` (the next free ID, rechecked before the commit) by the tungsten-decision skill, with those numbers: what landed with its number and what was declined with its reason, the spend (an overrun with its cause, §2.7), the shared hooks' home, the memory cap (amending `D-068`'s budgets), the nextest fallback and the retake on 8.2's third plan. Then the redo's 8.15 row, §4's Measured row and the 2026-11-30 Proof line, retaking on 8.2's third plan since the second ran first; follow-ups to known issues or Later.
- **Done-when:**
  - `python3 -I -B perf-runs/815-health/h3.py probe --runs 3 --out perf-runs/815-health/close.json` → median below Step 1's when Step 2 landed, recorded otherwise.
  - `python3 -I -B perf-runs/815-health/h3.py timing --runs 3 --out perf-runs/815-health/close.json` → `just check`'s median below Step 1's when nextest landed, within 5 % of it otherwise.
  - `python3 -I -B perf-runs/815-health/context.py compact-demo` → exit 0 on the final settings (not run when Step 4 was skipped); `test ! -e target/h3-demo` after.
  - `python3 -I -B perf-runs/815-health/h3.py spend --since 2026-12-01T01:39:40Z` → printed, and the decision states it.
  - `rg -n '^## D-32[6] ' DECISIONS.md` → one line; `rg -c 'D-32[6]' docs/DECISION_INDEX.md` → 1; `just repo-check` → exit 0.
- **Commit:** `docs(decisions): workflow health for 8.15`
- **Moves:** none.

### Step 9: Close

- **Files:** this plan (deleted), `ROADMAP.md`, `perf-runs/815-health/README.md` (local); any file that cites this plan.
- **Change:** the final checks; the README's retake section; the last evidence row quoting the checks, Step 8's demo and the final spend; the plan and its citations deleted; `workflow-health` out of Now; the `phase-8` line names 8.15 landed and 8.2's third plan next with the retake.
- **Done-when:**
  - `just check` → exit 0; `git diff --check` → exit 0; `just ctx`, `just repo-check` and `just script-test` → exit 0.
  - `git diff --stat d398e6dc..HEAD -- crates examples templates tools assets api .github Cargo.toml Cargo.lock` → empty.
  - `python3 -I -B perf-runs/815-health/h3.py spend --since 2026-12-01T01:39:40Z` → printed in the last evidence row, the close's turns after the decision included.
- **Ends with:** the commits, the evidence, what the owner should try (a terminal session's status line; `/context` in a fresh session against Step 1's; `just check`'s speed), and the next prompt, 8.2's third plan with its retake.

## 4. Open questions

| # | Question | Default |
| --- | --- | --- |
| Q1 | Where do shared hooks live? | `scripts/claude/`, wired in the tracked `.claude/settings.json`; personal hooks stay local (§2.2) |
| Q2 | Does CI install nextest? | No: `just check` falls back to `cargo test` without it, so CI's Linux job keeps its run and a shared-process failure still shows there; a CI install is a Later line if the two diverge |
| Q3 | Which compaction window? | The replay's pick (§2.4); 400k when it cannot run |
| Q4 | The memory index's cap? | 8,192 B; if the feedback and reference lines alone exceed it, the smallest multiple of 1,024 B above the pruned index, recorded |
| Q5 | hakari without a probe, or adopted here? | Neither: probed first, installed in an export only past the probe's 10 %, and a measured win is a Later line, since adoption edits the manifests and `Cargo.lock` §5 freezes |
| Q6 | `/code-review`'s level and scope? | Each code step's diff before its commit at `medium`; `low` past 0.3 % of the week a review; docs-only steps skip it |
| Q7 | The LSP plugin's scope? | Project scope on a kept win, so headless runs get it; local otherwise |
| Q8 | The status line in the extension? | Configured in project settings and checked by its fixture; the decision calls it fixture-checked, and the owner tries it in a terminal after the close, a no-show becoming a known issue then |
| Q9 | A Stop hook or `/goal`? | The Stop hook: deterministic and free per turn |
| Q10 | Which plan retakes? | 8.2's third plan, against minds-and-squads' pair (A20) |
| Q11 | Edits to the owner's global files? | Overlap cuts only, cross-project rules kept, backups first |
| Q12 | `claude plugin eval` or H2's harness? | `plugin eval` when it compares runs with and without a skill; H2's harness otherwise |

## 5. Invariants

- **May move:** `just check`'s and `just test`'s runner and output (Step 3, on its win); `just status`'s sessions section (one line); `.claude/settings.json` beyond `permissions`; `.gitignore`'s line-49 comment; `script-test`'s list; the operating rules, agent-setup, validation and the skills as the steps say; the memory folder, the global files, the `PATH` `claude` and local tools, each backed up first.
- **Must not move:** everything under `crates/`, `examples/`, `templates/`, `tools/`, `assets/`, `api/` and `.github/`, and the root `Cargo.toml` and `Cargo.lock` (`git diff --stat d398e6dc..HEAD -- crates examples templates tools assets api .github Cargo.toml Cargo.lock` empty), and with them every pin, hash, golden and guard; `.claude/settings.json`'s `permissions` (`jq -S .permissions` equal to `d398e6dc`'s); the set of tests `just check` runs (`same-tests`); the tiers.

## 6. Stop conditions

- A done-when check fails: restore the step's tracked files from the last commit and its local files from `perf-runs/815-health/backup/step<N>/`, delete each file its `absent.txt` names, mark the step skipped, and continue with the steps that don't depend on it. A step's changes are separable (`D-324`: each lands or is declined): a failed check that belongs to one change (the `PATH` `claude`'s update, one hook, one setting) restores that change's files alone and declines it with the check's output, and the step keeps the rest; a failure the step cannot pin on one change restores the whole step.
- Dependencies: every later step reads Step 1's harness or numbers, so a skipped Step 1 stops the run: its evidence row names the failure, the plan stays in progress, and the session ends with the `resume` prompt. Otherwise Steps 2 to 7 stand alone, except that Step 5 registers the hooks' tests in `script-test` itself when Step 4 was skipped, and Step 6's `/code-review` line takes Step 5's level (`medium` when Step 5 is skipped). Step 8's demo needs Step 4's hook (not run when Step 4 was skipped) and its first-turn check Step 2 (recorded, not gated, when Step 2 was skipped); Steps 8 and 9 record whatever landed.
- A setting the binary rejects (a startup warning naming it): that change declined with the warning, the rest of the step kept.
- A hook that breaks a session (a blocked compaction, a format loop, an Edit failing after a reformat): its settings entry removed, the change declined.
- A test that fails only under nextest and passes in a `max-threads = 1` group stays grouped; one that fails even there declines nextest. No test or engine code changes.
- Free disk under 40 GB: the running trial stops and its scratch target is deleted (`python3 -c "import shutil; shutil.rmtree('<dir>')"`).
- The extension's version changing between Step 1 and Step 8: Step 8's probe also runs with `--setting-sources user` on the new version, and the evidence names both versions.
- The spend line (§2.7).

## 7. Critique

Round 1: gpt-6-astra through the `critique` skill (`--raw --repo --model gpt-6-astra`), xhigh, 2026-11-30, reading this draft over the tree at `d398e6dc`; footer: 355.5 s, tokens in 564,841 (cached 498,560), out 10,799, 19 commands, 277.9 KB of output (largest 98.6 KB), 5h 10 % → 27 %, week 19 % → 22 %. Seven MEDIUM findings, all accepted; each changed a mechanism, so a second round ran.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 1 | The 8 % rule lets Steps 8 and 9 run past 8 %, yet Step 9 requires the spend under 8 % and runs new probes and a demo | §2.7; Step 9's done-when | True | Trials shed at 6 %, no new trial at 7 %, the last 1 % reserved for the close's probes, timing and demo; past 8 % the close records the overrun and its cause (§2.7, Step 9) |
| 2 | Full test runs go to subagents, but the hook read only the main transcript, and the demo seeded its failure in the main session | §2.4; the subagent transcripts' layout (`<session>/subagents/`) | True | The hook scans the main and the subagent transcripts, the newest run winning; a subagent quotes each failing test's runner line; the hooks' tests and the demo take the failure through a subagent |
| 3 | §6 called Steps 2 and 3 independent of Step 1, yet both use its harness and numbers, and a skipped Step 1 deletes the harness | Steps 2 and 3; `.claude/skills/tungsten-plan/SKILL.md:21` | True | A skipped Step 1 stops the run with the plan in progress and the `resume` prompt; §6 names the other dependencies (Step 6 on Step 5's level, the close's demo on Step 4) |
| 4 | First-edit backups cannot roll back one step: `h3.py` grew across steps, and a new file has no backup | the header's backup rule; §6 | True | Per-step checkpoints under `backup/step<N>/` with an `absent.txt`; `h3.py` stays as Step 1 left it, later subcommands in `speed.py`, `context.py` and `quality.py` |
| 5 | The TTL formula counted gaps past an hour as savings and charged the premium on writes the hour would avoid | §2.1; §2.4 | True | `context.py ttl` replays each agent outside the main conversation under both TTLs, each charged only the writes it makes |
| 6 | hakari's adoption needs the workspace's member list, every member's manifest and `Cargo.lock`, which Step 3 and §5 leave alone | `Cargo.toml:9`; `crates/tungsten-kit/Cargo.toml:9`; §5 | True | hakari is a probe, and a measured win a Later line with its number (§2.5, Q5); the root `Cargo.toml` and `Cargo.lock` join §5's frozen set and the close's diff check |
| 7 | `skillOverrides` alone leaves arm N able to read the skills through the LLM index's routes | `docs/LLM_INDEX.md:90`, `:94`; `perf-runs/20261029-h2-skills/D2/prompt-N.md:3`, `:8` | True | Arm N's copy drops `.claude/skills/` and `.agents/skills/`, its prompt forbids skill reads, and a run naming a skill file in arm N, or this plan in either arm, is void and rerun under either harness |


Round 2: the same reviewer at xhigh, 2026-11-30, reading the plan without §7 and the log (`--from "sed '/^## 7\./,/^## Fol/{/^## Fol/!d}' …"`) with a focus note naming round 1's seven changes and the sweep that moved three Later lines to Step 8; footer: 367.5 s, tokens in 571,406 (cached 519,936), out 11,421, 19 commands, 134 KB of output (largest 17.9 KB), 5h 27 % → 44 %, week 22 % → 24 %. Six MEDIUM findings, all accepted, four of them gaps round 1's fixes opened (2.2, 2.3, 2.4, 2.6); no third round, as the skill says.

| # | Finding | Checked against | Verdict | Change or reason |
| --- | --- | --- | --- | --- |
| 2.1 | Voiding a run whose results name `SKILL.md` voids ordinary reads of the LLM index, which `AGENTS.md` sends every agent to | `AGENTS.md:11`; `docs/LLM_INDEX.md:90` | True | A run is void only when arm N opens a skill file, calls the Skill tool or quotes a line unique to a skill's body, or either arm opens this plan; an index row naming a path voids nothing (§2.6) |
| 2.2 | Step 1's "under 6 %" can fail on a spend no retry lowers, looping on resume and blocking Steps 8 and 9 | Step 1's done-when; `perf-runs/713-chain/spend.py:63` | True | The line is read at each step's start and never voids finished measurements; Step 1 prints the spend without gating on it (§2.7) |
| 2.3 | An overrun found at the close cannot reach a decision Step 8 already committed, and Step 9 lists no decision file | Steps 8 and 9; `docs/operating-rules.md:50`; `.claude/skills/tungsten-plan/SKILL.md:21` | True | Step 8 takes the retake (probe, timing, demo, spend) before writing the decision, which states the spend; Step 9 keeps the final checks and puts the final spend in the last evidence row |
| 2.4 | The close required a lower first turn even when Step 2, allowed to be skipped, was rolled back | Step 9's done-when; §6 | True | Step 8's first-turn check gates only when Step 2 landed, recorded otherwise, as the timing check already depended on nextest; the header's done-when says so |
| 2.5 | Only Step 4 registers the hooks' test file in `script-test`, so a skipped Step 4 leaves Step 5's hook tests out of later runs | `justfile:66-81`; Step 5's files | True | Step 5 lists `scripts/test-claude-hooks.py` (new) and `justfile` for the registration when Step 4 was skipped; §6 names it |
| 2.6 | The TTL replay charged a first turn's shared-prefix reads as fresh writes, penalising the hour | a subagent transcript's first turn (4,585 cached tokens read, `2da1abc6…/subagents/agent-a42fb82b1fc345340.jsonl:16`) | True | The 5-minute side is the observed cost; the hour's side keeps every observed read and only turns a 300 s–3,600 s gap's rewrite of the agent's own previous context into reads; uncredited cross-agent reuse leans against the hour (§2.4) |

Sweep after round 2, no third round: Step 2's cap check takes Q4's fallback; §6 makes a step's changes separable, so a check that fails for one change (an npm update, one hook) declines that change rather than rolling back the step's others; the status line prints only the meter from `~/.claude.json`; Step 1's key `subagent_turns` names the TTL replay's data.

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-01 | Landed | Done-when: `survey` exit 0 (12.5 s); window 2026-11-24T02:21:28Z..2026-12-01T02:21:28Z, 49 main sessions; first turn median 57,774 over the 39 newest (57,240–60,899); mix input 0.0 %, write 9.0 %, read 78.3 %, output 12.7 % of 845.9M units; cache reads on turns past 300k 57.6 % of the weighted cost (73.6 % of all reads); 27 of 49 sessions past 300k, 16 past 600k, 7 compacted (11 compactions, median post 23,685); cost per session median 3.93M units, mean 17.20M; the pair: plan `2da1abc6` 11.92M units, output 421,250, peak 538,018, 0 compactions; run `c950528e` 31.12M, 700,823, 965,288, 1; bookkeeping plan 74/177 calls (41.8 %; 15.9 % with subagents), run 63/595 (10.6 %); Skill calls tungsten-plan 135, tungsten-decision 51, tungsten-perf 31, tungsten-next 23, tungsten-release 9, workflow-authoring 6, tungsten-wgpu 5, critique 2; typed clear 4, tungsten-next 2, model 2; MCP easel 1, no connector call; run sessions: 275 `cargo fmt`, 184 checks, 12 `Diff in` failures; 875 edits, 0 not found, 1 modified since read; 1,007 test runs, 839,903 B; 9,003 subagent turns over 89 agents. `probe --runs 3` exit 0: 40,882, 40,842, 40,842, median 40,842 (2.1.332, headless; an IDE session's is ~57.5k); `/context`, `/usage`, `/skill-doctor` kept. `timing --runs 3` exit 0: `just check` 83.63 s untimed, then 83.72, 84.10, 83.48 s, median 83.72 s (output 16,737 B, 2,092,525 B in two of four runs); edit loop 10.20, 10.05, 12.52 s, median 10.20 s, 13 tests each. `jq -e` → `true`, exit 0. `spend` → 5.68M units = 1.56 % of the week at 3.65M units per 1 %: the probe's `/usage` refreshed the meter (30 % at 2026-12-01T02:29:40Z), so §2.7 now takes the meter's rate, not 8.8M (last week's was 7.5M) | `perf-runs/815-health/` (`h3.py`, `README.md`, `baseline.json`, `timing-step1.log`) |
| 2 | 2026-12-01 | Landed | Done-when: `jq -c` → `{"c":true,"s":32}`; `--self-test` → `self-test: OK` (`oversize memory index: 1 error(s)`, `no memory index: 0 error(s)`); `just ctx` exit 0, `memory index: 6027 B (max 8192 B)`; hubs `plan_run_traps_hub.md` 12,150, `plan_writing_lessons.md` 9,171, `critique_cost_levers.md` 4,100 B; the Later row's `rg` exit 0; `probe --runs 3` exit 0: 25,175 ×3, median 25,175 against Step 1's 40,842 (−15,667, −38 %); `/context`: memory 10.9k → 6.5k, skills 6.6k → 1.4k, MCP instructions 3.3k → 235, MCP tools 662 → 0; `just repo-check` exit 0. Bytes cut: `MEMORY.md` 16,341 → 6,027 (54 lines; 50 per-run lines into the hub), `~/.claude/CLAUDE.md` 3,218 → 3,084 (Tungsten's plan convention), `RTK.md` 964 → 746 (its hook section, which CLAUDE.md states), `AGENTS.md` 6,022 unchanged (no overlap). Skill overrides: 18 bundled `user-invocable-only`, 14 user and synced `off`; a Skill-only headless probe then listed only the six, `critique`, `code-review`, `workflow-authoring` and codex's five: 2.1.332 applies no override to a plugin outside Anthropic's marketplace (its `j(e)` returns `[]`), so the five codex entries were dropped as no-ops (about 300 tokens stay; only `enabledPlugins` would hide them). Spend 2.62 % (9.67M units at 3.69M per 1 %) | `.claude/settings.json`, `scripts/check-agent-context.py`, `docs/agent-setup.md`, `ROADMAP.md`; local: the memory folder, `~/.claude/CLAUDE.md`, `~/.claude/RTK.md`, `perf-runs/815-health/step2.json`, `backup/step2/` |
| 3 | 2026-12-01 | Landed: nextest; declined: hakari, the `PATH` update | Done-when: `timing --runner both --runs 3` exit 0, interleaved: `just check` on cargo 121.84, 116.18, 110.59 s (untimed 96.14), median 116.18 s, output median 2,248,635 B (132,000,349 B in one run: tests' INFO prefab-load logs escape cargo's capture); on nextest 102.55, 101.78, 102.33 s (untimed 101.59), median 102.33 s (−11.9 %), 1,709 B; edit loop cargo 13.27 s, nextest 13.67 s, so `validation.md`'s loop stays. `speed.py same-tests` exit 0: 23 binaries, 5,852 tests each (doc-tests apart); three `just check` in a row exit 0 (100.6, 102.8, 102.6 s); `TUNGSTEN_TEST_RUNNER=cargo just check` exit 0 (114.8 s). Cargo's warm median drifted from Step 1's 83.72 s with no rebuilds between runners (`--no-run` compiled nothing) under NoMachine's codec (~45 % of a core, load 8–17); Step 8 compares with Step 1 as written. `speed.py unify` exit 0 (its first pass counted workspace and same-build units; rerun with the fix): builds 211.4, 10.7, 204.8, 55.0 s; rebuilt third-party units 126.7 of 1,827.0 unit-s (6.9 %), so hakari is declined without installing; `test ! -e target/h3-unify` exit 0. `npm install -g @anthropic-ai/claude-code@2.1.332` installed no binary (npm skipped its postinstall: "claude native binary not installed"), so it was restored to 2.1.110 (`claude --version` → `2.1.110 (Claude Code)`) and declined: I would not lift npm's install-script guard; `just status` → `claude: PATH 2.1.110, extension 2.1.332 · gap: npm install -g --allow-scripts=@anthropic-ai/claude-code @anthropic-ai/claude-code@2.1.332` (the gap command names the flag the package now needs); `test-status.py` OK (12 tests, the gap case among them); `just script-test` exit 0. Spend 3.01 % (11.10M units) | `justfile`, `.config/nextest.toml`, `docs/validation.md`, `docs/agent-setup.md`, `scripts/status.py`, `scripts/test-status.py`; local: `perf-runs/815-health/` (`speed.py`, `step3.json`, `timing-step3.log`, `unify-step3.log`, `unify/`) |
| 4 | 2026-12-01 | Landed; TTL left unset | Done-when: `context.py replay` exit 0 over the survey's 49 main sessions (summary 23,685 tokens, the median post-compaction size; allowance 50k), observed 574.9M priced units: W 200k saves 30.1 % (280 compactions), 300k 34.9 % (100), 400k 30.8 % (58), 500k 26.1 % (39), 600k 20.8 % (24); pick 400,000 (500k's 149.8M misses 75 % of 300k's 200.6M); `jq '.autoCompactWindow'` → `400000`. `test-claude-hooks.py` OK, 9 tests (the plan and its step named; a cargo failure in the main transcript and a newer nextest failure in a subagent's, each found, the newer winning; a passing latest run reads none; output ≤ 10,000 characters; exit 0 on broken input; the status line's fixture `ctx 182k 18% · week 31% (2h)`). `context.py compact-demo` exit 0: a subagent ran the failing test (`test tests::adds_two_numbers ... FAILED`), `/compact` on resume, the 4,909-character summary names `docs/plans/demo-plan.md`, `Step 2` and `adds_two_numbers`, and the next answer names all three ("this came from the pre-compact hook"); `test ! -e target/h3-demo` exit 0. `context.py ttl` exit 0 over 9,003 subagent turns: 5-minute 290.35M, 1-hour 311.87M priced units (0.54M written tokens become reads), a −5.83 % of the week saving, so `jq '.subagentPromptCacheTtl'` → `null`. `rg -n 'subagent' docs/operating-rules.md` → line 21, the rule; `AGENTS.md` 6,134 B with its line; `just ctx` exit 0; `just script-test` exit 0. No startup warning with the new settings (empty stderr). Spend 3.18 % (11.75M units) | `.claude/settings.json`, `scripts/claude/precompact.py`, `scripts/claude/statusline.py`, `scripts/test-claude-hooks.py`, `justfile`, `.gitignore`, `docs/operating-rules.md`, `docs/agent-setup.md`, `AGENTS.md`; local: `perf-runs/815-health/` (`context.py`, `step4.json`, `demo-step4.log`) |

## Follow-ups
