# Sexton's play fixes (`sexton`, Step 12a) — in progress

- **status:** in progress
- **goal:** What the owner's play check and the second session review settled on 2026-12-28: the Prior serves the law in the notebook and under an eye, and the tools and the plan skill take the review's changes.
- **non-goals:**
  - The town after thirty days: the owner keeps it as it is.
  - Any other change to the dark, the screens, the body, the fight or the law, each of which the owner keeps.
  - The Prior as a person with a home, a night and a post, which is Step 15's.
- **files to touch:**
  - Step 1: `examples/04_sexton/src/features/law/{prior,report,eye}.rs`, `examples/04_sexton/assets/data/parish/parish.json`, `examples/04_sexton/tests/game/{report,eye,law_page,fit}.rs`, `examples/04_sexton/README.md`, `examples/04_sexton/tools/ui.md`.
  - Step 2: `scripts/session-review.py`, `scripts/test-session-review.py`, `justfile` (the recipe's comment), `docs/agent-setup.md`, `.claude/skills/tungsten-plan/SKILL.md`.
  - Step 3: this plan (deleted), `docs/plans/sexton/roadmap.md`, `ROADMAP.md`.
- **ordered steps:** (1) the Prior serves the law; (2) the review's changes; (3) close.
- **done-when:** each step's done-when passes, quoted in the close's evidence row; this plan deleted with its citations, and `ROADMAP.md`'s Now line names Step 12b.

Medium work, written down because Step 12a names the file and another session runs it, so it has no critique round. It runs before Step 12b, from [the roadmap](roadmap.md)'s Step 12a and §2.8, written at `d4baa9f8`.

## Context digest

- The owner played on 2026-12-28 and keeps all five things built since the go/no-go. Of the two gaps Step 12 left at their word they said "Fix both": he cannot tell the Prior of a neighbour, and no eye hangs over the Prior who watches him.
- What the Prior is told already goes the rest of the way. `prior::learn` keeps it, `prior::carry` tells the next Warden near him, and `judge` pays the favour to whoever told of the act first, whoever carried it last. So a report to him needs a way in and nothing after it.
- The Sexton's sight already takes in `team.prior`, and the Prior has the `perception`, the `relations` and the `Known` that `eye::note` and `eye::saw` read. So an eye over him needs his team among the watchers and nothing else.
- The review found that the plan sessions of Steps 9, 10 and 11 took 63 to 77 % of their steps' cost, where the code steps before Step 8d took 21 to 49 %. The sessions of 9 and 10 each built the whole step in a scratch copy first, and Step 9's was reworked for a third of its session's cost when the owner's answers came after it. Step 12's tried only what was at risk and took 20 %.

## Steps

### Step 1: The Prior serves the law

- **Change:**
  1. `report::deed` asks `law::near`, the nearest Warden and else the Prior, in place of its own `near`, which stays as the Warden's half of it.
  2. `prior.rs` names his team, `team.prior`, in a constant, and `eye::WATCHERS` takes it as a third.
  3. The word `deed.no_law`, "only with a Warden by", becomes "only with the law by": a licence has been sold with the Prior by since Step 12, and now a report is taken too. The asserts on that word change with it, in `report.rs`, `law_page.rs` and `fit.rs`, and the README's and `ui.md`'s lines that say a Warden must be by.
- **Traps:** by day he stands beside the engine, so a test that has the Sexton there with no Warden by now finds the law by. Such a test moves the Sexton or the hour and keeps what it asserts. An act the Sexton confessed is sealed (`confession::sealed`); one of a neighbour's that he tells is not, and the new test shows it.
- **Done-when:**
  - `cargo test --locked -p example-04-sexton` → exit 0, with two new tests, each seen to fail with its own line out: `a_neighbour_told_on_to_the_prior_is_judged_by_the_next_warden` (told by day with no Warden by; nothing judged until one comes near the Prior; then one offence and one favour), and `an_eye_stands_over_the_prior_who_sees_him` (plain, then red once he saw the rite, and gone at 20:00 with him).
  - From `examples/04_sexton`: `tungsten check` → exit 0; `tungsten run --script scripts/purge.json` → exit 0, its confession's still looked at for the eye.
  - `/code-review medium` on the diff, each finding fixed or recorded.
- **Commit:** `fix(sexton): the prior takes a report and has an eye`

### Step 2: The review's changes

- **Change:**
  1. `just session-review` prints a column `plan`: the share of a step's cost in the sessions whose first prompt says "Write the plan", their subagents with them.
  2. The tungsten-plan skill's Writing section gains a rule. A question whose answer would change a mechanism goes to the owner once the audit is done, before any scratch copy is built; every other question keeps its default. A scratch copy tries only what the audit leaves open: a number, a rule, a part the design leans on. The steps' code is written in their run.
  3. `bashOutputMaxChars` stays at 16,000 and is no longer a trial: `docs/agent-setup.md`'s line says what it does and what the review read, and `session-review.py`'s comment drops the word.
- **The number each should move**, read again at Step 22's review: the plan's share of a code step's cost, to under 35 %, for the first two. The third is settled.
- **Done-when:** `python3 -B scripts/test-session-review.py` → exit 0, with a case that a plan session and its subagent count to `plan` and a run does not; `just session-review --since 2026-12-24 --until 2026-12-28` → exit 0, its `plan` at 74, 77 and 63 % for Steps 9, 10 and 11, a difference explained; `rg -q trial docs/agent-setup.md; test $? -eq 1`; `just script-test` → exit 0; `just ctx` → exit 0.
- **Commit:** `chore(tools): plans ask first, and the review prints their share`

### Step 3: Close

- **Change:** the evidence log's row for this plan, at most 1,500 characters (§2.7); the follow-up on the Prior taken out; this plan and its citations deleted; the Now line to Step 12b.
- **Done-when:** `just check` → exit 0; `just repo-check` → exit 0; `cargo build --release --locked -p example-04-sexton` → exit 0; `rg -q 'play-fixes\.md' docs ROADMAP.md; test $? -eq 1`.
- **Commit:** `docs: close play-fixes, sexton step 12a's changes landed`
- **Ends with:** what the owner should try (tell the Prior of a neighbour by day, and look for his eye) and Step 12b's prompt, in the shape of the roadmap's §2.7 for a step of rounds.

## Stop conditions

- A report to the Prior is judged by nobody, or pays no favour, with the one-line change in: the digest's second point is wrong. Stop and tell the owner what it would take, since more than that is Step 15's.
- A done-when fails: restore the step's files, record it in the evidence log and go on with the other step, which does not depend on it.
