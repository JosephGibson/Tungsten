# Tungsten task runner (https://just.systems). Recipes wrap the raw commands
# listed in AGENTS.md; those commands stay valid without just. Arguments are
# passed as positional shell arguments ("$@"), never spliced into the script.

set shell := ["bash", "-uc"]
set positional-arguments := true

# List recipes.
default:
    @just --list

# Format every crate.
fmt:
    cargo fmt --all

# Check formatting without writing.
fmt-check:
    cargo fmt --all -- --check

# Strict clippy over every target.
lint:
    cargo clippy --workspace --all-targets --locked -- -D warnings

# Workspace tests, no GPU needed: cargo-nextest when installed, then the doctests; `TUNGSTEN_TEST_RUNNER=cargo` (or no nextest) runs cargo test alone. Extra arguments go to the runner.
test *args:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "${TUNGSTEN_TEST_RUNNER:-}" != cargo ] && cargo nextest --version >/dev/null 2>&1; then
        cargo nextest run --workspace --locked "$@"
        cargo test --workspace --doc --locked -q "$@"
    else
        cargo test --workspace --locked "$@"
    fi

# CPU gate: format check, strict clippy, then every test including doctests (cargo-nextest when installed; `TUNGSTEN_TEST_RUNNER=cargo` or no nextest runs cargo test).
check: fmt-check lint
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "${TUNGSTEN_TEST_RUNNER:-}" != cargo ] && cargo nextest --version >/dev/null 2>&1; then
        cargo nextest run --workspace --locked
        cargo test --workspace --doc --locked -q
    else
        cargo test --workspace --locked -q
    fi

# Release physics tests: determinism and containment (ignored in debug, so not in `check`) plus tunneling, with the perf runner's build flags.
physics-release *args:
    RUSTFLAGS="${TUNGSTEN_PERF_RUSTFLAGS--C force-frame-pointers=yes}" cargo test --release -p tungsten-core --locked --test integration physics_ "$@"

# Compile every benchmark without running it.
bench-build:
    cargo bench --workspace --no-run --locked

# GPU smoke run of every example plus the render fixture matrices.
smoke:
    ./scripts/smoke-examples.sh

# Pixel tests: the reference PNGs (reference machine only), then the post-stack, transition, UI overlay and drawing-seam regressions.
visual:
    TUNGSTEN_VISUAL_REGRESSION=1 cargo test -p example-02-bench --test visual_regression --locked -- --nocapture
    TUNGSTEN_VISUAL_REGRESSION=1 cargo test -p example-03-fixtures --test integration --locked post_regression:: -- --nocapture
    TUNGSTEN_VISUAL_REGRESSION=1 cargo test -p example-03-fixtures --test integration --locked transition_regression:: -- --nocapture
    TUNGSTEN_VISUAL_REGRESSION=1 cargo test -p example-03-fixtures --test integration --locked ui_regression:: -- --nocapture
    TUNGSTEN_VISUAL_REGRESSION=1 cargo test -p example-03-fixtures --test integration --locked seams_regression:: -- --nocapture
    TUNGSTEN_VISUAL_REGRESSION=1 cargo test -p tungsten-template-basic --test game --locked -- visual:: --nocapture

# Benchmark runner (redo 7.3); arguments go to scripts/perf.py, e.g. `just perf list`, `just perf run ecs`, `just perf sitting --quick`, `just perf counters`.
perf *args:
    python3 -B scripts/perf.py "$@"

# Benchmark-runner regression tests.
perf-test:
    python3 -B scripts/test-perf.py

# Report stale build artifacts in target/debug (hashes cargo left behind; newest 2 per crate stay); `just clean-target --apply` deletes, --keep N and --profile release adjust.
clean-target *args:
    python3 -B scripts/clean-target.py "$@"

# Shell, hook and workflow lint plus smoke-script, perf-helper, repo-checker, commit-hook, release-script, status, preflight, capped-command, session-review and Claude-hook tests (no GPU).
script-test: perf-test
    shellcheck scripts/*.sh .githooks/commit-msg
    actionlint
    bash scripts/test-smoke-examples.sh
    python3 -B scripts/test-clean-target.py
    python3 -B scripts/test-check-repo.py
    python3 -B scripts/test-commit-msg.py
    python3 -B scripts/test-release.py
    python3 -B scripts/test-crash-report.py
    python3 -B scripts/test-release-preflight.py
    python3 -B scripts/test-status.py
    python3 -B scripts/test-preflight.py
    python3 -B scripts/test-capped.py
    python3 -B scripts/test-claude-hooks.py
    python3 -B scripts/test-asset-session.py
    python3 -B scripts/test-session-review.py
    python3 -B -m unittest discover -s templates/basic/tools -p 'test_*.py'
    python3 -B examples/03_fixtures/tools/generate.py --check
    cd templates/basic && cargo run --quiet --locked -p tungsten-cli -- asset build --check
    cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli -- asset build --check
    python3 -B templates/basic/tools/icon.py --check

# Dependency policy: advisories, licenses, bans, sources.
deps:
    cargo deny --locked check

# Public API snapshots in api/ (D-104, D-107; `cargo install --locked cargo-public-api@0.52.0`). Not in CI.
api:
    bash scripts/public-api.sh

# Fails when an api/ snapshot is stale; a release check.
api-check:
    bash scripts/public-api.sh --check

# Unused dependencies (cargo-shear; `cargo install --locked cargo-shear`). Not in CI.
udeps:
    cargo shear --locked

# Platformer generator: its families' `asset build --check`, then `tungsten check` on the game, then its unittests (examples/01_platformer/tools/README.md). They need Pillow, so not in CI or the standard-library-only recipes.
level-check:
    cd examples/01_platformer && cargo run --quiet --locked -p tungsten-cli -- asset build --check
    cd examples/01_platformer && cargo run --quiet --locked -p tungsten-cli -- check
    python3 -B -m unittest discover -s examples/01_platformer/tools -p 'test_*.py'

# Sexton (D-352): its families' `asset build --check`, then `tungsten check` on the game, then its toolkit's
# unittests, as level-check does 01's.
sexton-check:
    cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli -- asset build --check
    cd examples/04_sexton && cargo run --quiet --locked -p tungsten-cli -- check
    python3 -B -m unittest discover -s examples/04_sexton/tools -p 'test_*.py'

# One heavy command in a scope of its own under a memory cap (12 GB, `--mem GB`) with four cargo jobs, once there is room beside the others, e.g. `just capped just check`; it runs where it is typed, its log goes to target/capped/, and its end and exit code come back.
[no-cd]
capped *args:
    python3 -B "{{ justfile_directory() }}/scripts/capped.py" "$@"

# What a phase's sessions cost, a row a step, from the transcripts on this machine: weighted tokens, the share of them that writing its plan took, the text a call brought back, compactions, scopes typed and capped, refused pushes, cut outputs, then the forced-change log by status, e.g. `just session-review --since 2026-12-17`; `--until DATE` closes the range, `--sessions` adds a row a session. It writes nothing.
session-review *args:
    python3 -B scripts/session-review.py "$@"

# Agent instruction budgets, links, skill symlinks and repo-byte totals.
ctx:
    python3 -B scripts/check-agent-context.py
    python3 -B scripts/check-agent-context.py --self-test

# File coverage, docs, active plans, version/changelog agreement, manifest/index tests.
repo-check:
    python3 -B scripts/check-repo.py
    python3 -B scripts/release.py check
    cargo test -p tungsten-core --test integration --locked -q -- manifests:: decision_index::

# Recommend checks without running them; explicit paths or Git changes, including untracked (--base REF for committed work).
checks *args:
    python3 -B scripts/check-repo.py --select-checks "$@"

# Before a step runs, the files outside a plan's files to touch that name what it changes, hold a value it derives (the pin table) or that a rule ties to it, guard pins first; read-only, --step N, --json.
preflight plan *args:
    python3 -B scripts/preflight.py "$@"

# Where the tree stands, read-only and offline: git and the newest tag, the tree, other sessions, ROADMAP.md's Now and Next, active plans.
status:
    python3 -B scripts/status.py

# A deleted record (the plans archive, the frozen 1.0 records) at its last commit, which the owner tags old-records (D-314).
history path:
    git show "old-records:$1"

# `tungsten new`'s game outside the repository: checked, built, tested, smoke-run and packaged there, then seeded errors (D-123, D-183); a release check. GPU; free-space floor first.
template-check:
    bash scripts/template-check.sh

# Third-party license notices for both release targets into target/notices/<target>/ (D-122); a release check. Its cargo fetch may need the network.
notices:
    for target in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do \
        python3 -B scripts/release.py licenses "$target" --out "target/notices/$target/licenses.json" && \
        python3 -B scripts/release.py notices "target/notices/$target/licenses.json" --out "target/notices/$target" || exit 1; \
    done

# Version/changelog agreement (D-071); a tag argument (v0.27.0) is checked too.
release-check *args:
    python3 -B scripts/release.py check "$@"

# Read-only Git/GitHub inspection that prints the agent's push and the owner's block; VERSION, --repo, optional --branch/--ref/--no-pr/--rehearsal.
release-preflight version *args:
    python3 -B scripts/release-preflight.py "$@"

# The release (D-227): `minor 'summary'` waits for CI to pass on HEAD (D-232), cuts the next minor after the docs ratchet, runs the checks in order, commits the cut and runs the preflight, resuming at the checks after a failure; `rehearsal` checks a fresh rehearsal tag; --dry-run prints the chain.
release kind *args:
    python3 -B scripts/release.py run "$@"

# missing_docs only falls (D-215): public items without rustdoc per crate against scripts/missing-docs.json; `--write` lowers the baseline, `--list CRATE` names the items.
docs-ratchet *args:
    python3 -B scripts/missing-docs.py "$@"

# Use the repository's Git hooks (.githooks/): commit-msg checks Conventional Commits, one line (docs/operating-rules.md#git).
hooks:
    git config core.hooksPath .githooks

# Fast iteration: format check, agent/repo QA, type-check; `just check` still runs clippy and tests.
quick: fmt-check ctx repo-check
    cargo check --workspace --all-targets --locked

# What CI runs, in its order, in one local command (`D-070`): `check`, the dev-profile bench build (`D-112`), then the recipes after `&&`; GPU smoke, `just visual` and perf stay separate.
ci: check && deps ctx repo-check script-test
    cargo bench --workspace --no-run --profile dev --locked
