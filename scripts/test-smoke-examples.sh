#!/usr/bin/env bash
# Regression tests for scripts/smoke-examples.sh with a stubbed `cargo` on
# PATH: example discovery failures, child failure, timeout, the exact fixture
# matrix, the template row's folder and font check, and the frame-cap row's
# minimum run time, timed without date. Needs no GPU; real jq/timeout are used.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SMOKE="$SCRIPT_DIR/smoke-examples.sh"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin" "$work/tmp"

cat >"$work/bin/cargo" <<'EOF'
#!/usr/bin/env bash
# Stub cargo. STUB_METADATA: ok | fail | badjson | none.
# STUB_FAIL_PKG / STUB_HANG_PKG pick an example that panics / hangs;
# STUB_FAIL_MSAA makes matrix rows with that TUNGSTEN_RENDER_MSAA fail.
# A run with TUNGSTEN_DISPLAY_FRAME_RATE_CAP takes 1 s, as a capped run
# would, unless STUB_UNCAPPED is set. A run from templates/basic or
# examples/01_platformer is marked with its folder; STUB_UNKNOWN_FONT makes
# the template's log an unknown font ID, and STUB_POST_LOG is a line the
# `game_tint` post row's log holds.
case "$1" in
  metadata)
    case "${STUB_METADATA:-ok}" in
      fail) echo "error: stub metadata failure" >&2; exit 101 ;;
      badjson) echo '{"packages": [' ;;
      none) echo '{"packages":[{"name":"tungsten-core"},{"name":"tungsten"}]}' ;;
      *) echo "{\"packages\":[{\"name\":\"tungsten\"},{\"name\":\"example-01-platformer\",\"manifest_path\":\"$PWD/examples/01_platformer/Cargo.toml\"},{\"name\":\"example-03-fixtures\",\"manifest_path\":\"$PWD/examples/03_fixtures/Cargo.toml\"},{\"name\":\"example-02-bench\",\"manifest_path\":\"$PWD/examples/02_bench/Cargo.toml\"}]}" ;;
    esac
    ;;
  build) exit 0 ;;
  run)
    pkg="$3"
    where=""
    case "$PWD" in
      */templates/basic) where=" dir=templates/basic" ;;
      */examples/01_platformer) where=" dir=examples/01_platformer" ;;
    esac
    echo "$pkg msaa=${TUNGSTEN_RENDER_MSAA:-} sort=${TUNGSTEN_RENDER_DEPTH_SORT:-} post=${TUNGSTEN_POST_STACK_FIXTURE:-} aa=${TUNGSTEN_POST_AA_FIXTURE:-} bloom=${TUNGSTEN_BLOOM_FIXTURE:-} feel=${TUNGSTEN_GAME_FEEL_FIXTURE:-} frames=${TUNGSTEN_SMOKE_FRAMES:-} timing=${TUNGSTEN_GPU_TIMING:-} bench=${TUNGSTEN_BENCH:-} preset=${TUNGSTEN_BENCH_PRESET:-}${TUNGSTEN_FIXTURE:+ scene=$TUNGSTEN_FIXTURE}${TUNGSTEN_TRANSITION_FIXTURE:+ transition=$TUNGSTEN_TRANSITION_FIXTURE}${TUNGSTEN_UI_LAB_FIXTURE:+ ui=$TUNGSTEN_UI_LAB_FIXTURE}${TUNGSTEN_DISPLAY_FRAME_RATE_CAP:+ cap=$TUNGSTEN_DISPLAY_FRAME_RATE_CAP}${TUNGSTEN_RENDER_HDR:+ hdr=$TUNGSTEN_RENDER_HDR}${TUNGSTEN_LIGHTING_FIXTURE:+ lighting=$TUNGSTEN_LIGHTING_FIXTURE}${TUNGSTEN_RENDER_LIGHT_CAP:+ light_cap=$TUNGSTEN_RENDER_LIGHT_CAP}$where" >>"$STUB_RUNS"
    if [ "$where" = " dir=templates/basic" ] && [ -n "${STUB_UNKNOWN_FONT:-}" ]; then echo "WARN Unknown font ID 'mono', falling back"; fi
    if [ "${TUNGSTEN_POST_STACK_FIXTURE:-}" = "game_tint" ] && [ -n "${STUB_POST_LOG:-}" ]; then echo "$STUB_POST_LOG"; fi
    if [ -n "${TUNGSTEN_DISPLAY_FRAME_RATE_CAP:-}" ] && [ -z "${STUB_UNCAPPED:-}" ]; then sleep 1; fi
    if [ "$pkg" = "${STUB_HANG_PKG:-}" ]; then exec sleep 30; fi
    if [ "$pkg" = "${STUB_FAIL_PKG:-}" ]; then echo "thread 'main' panicked at stub"; exit 101; fi
    if [ -n "${STUB_FAIL_MSAA:-}" ] && [ "${TUNGSTEN_RENDER_MSAA:-}" = "$STUB_FAIL_MSAA" ]; then exit 3; fi
    exit 0
    ;;
  *) echo "stub cargo: unexpected command $*" >&2; exit 99 ;;
esac
EOF
chmod +x "$work/bin/cargo"

# The script times its rows with bash's EPOCHREALTIME alone: uutils' date
# (Ubuntu 26.04) misreads `+%s%3N`, which failed CI's rows at random. A
# stub date that refuses fails every case if the script calls date again.
cat >"$work/bin/date" <<'EOF'
#!/usr/bin/env bash
echo "stub date: smoke-examples.sh must not call date (uutils misreads %3N)" >&2
exit 99
EOF
chmod +x "$work/bin/date"

failures=0
out="$work/out.txt"

# run_case <name> <expected exit: 0|nonzero> [VAR=value ...]
run_case() {
  local name="$1" expect="$2"
  shift 2
  : >"$work/runs.txt"
  local code=0
  env PATH="$work/bin:$PATH" TMPDIR="$work/tmp" STUB_RUNS="$work/runs.txt" \
    TUNGSTEN_SMOKE_TIMEOUT=2 "$@" bash "$SMOKE" >"$out" 2>&1 || code=$?
  if grep -qF "stub date:" "$out"; then
    echo "FAIL $name: the script called date"
    failures=$((failures + 1))
    return 1
  fi
  if { [ "$expect" = 0 ] && [ "$code" -ne 0 ]; } || { [ "$expect" = nonzero ] && [ "$code" -eq 0 ]; }; then
    echo "FAIL $name: exit $code, expected $expect"
    sed 's/^/    /' "$out"
    failures=$((failures + 1))
    return 1
  fi
}

# expect_output <name> <fixed string>
expect_output() {
  if ! grep -qF -- "$2" "$out"; then
    echo "FAIL $1: output lacks '$2'"
    sed 's/^/    /' "$out"
    failures=$((failures + 1))
  fi
}

if run_case "all pass" 0; then
  for line in "Passed: 3/3" "Template passed: 1/1" "Matrix passed: 4/4" "Post-stack passed: 4/4" \
    "Post-AA passed: 1/1" "Bloom passed: 1/1" "HDR passed: 5/5" "Lighting passed: 2/2" "Seams passed: 1/1" \
    "Game-feel passed: 1/1" "Mesh/transition passed: 5/5" "UI screens passed: 1/1" \
    "Debug views passed: 1/1" "Story passed: 1/1" "Items passed: 1/1" "Harbour passed: 1/1" "Watch passed: 1/1" "Ledges passed: 1/1" \
    "Square passed: 1/1" "Squads passed: 1/1" "Range passed: 1/1" "Cores passed: 1/1" "Herd passed: 1/1" "Market passed: 1/1" \
    "Colony passed: 1/1" "Town passed: 1/1" "Town iso passed: 1/1" "Sanctum passed: 1/1" "Barrow passed: 1/1" \
    "Crypt passed: 1/1" "House passed: 1/1" \
    "Benchmarks passed: 65/65" \
    "Frame cap passed: 1/1"; do
    expect_output "all pass" "$line"
  done
  expected_runs="$work/expected-runs.txt"
  cat >"$expected_runs" <<'EOF'
example-01-platformer msaa= sort= post= aa= bloom= feel= frames=3 timing= bench= preset= dir=examples/01_platformer
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench= preset=
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=3 timing= bench= preset=
tungsten-template-basic msaa= sort= post= aa= bloom= feel= frames=3 timing= bench= preset= dir=templates/basic
example-02-bench msaa=1 sort=cpu_stable post= aa= bloom= feel= frames=3 timing= bench=gpu preset=min
example-02-bench msaa=1 sort=gpu_depth post= aa= bloom= feel= frames=3 timing= bench=gpu preset=min
example-02-bench msaa=4 sort=cpu_stable post= aa= bloom= feel= frames=3 timing= bench=gpu preset=min
example-02-bench msaa=4 sort=gpu_depth post= aa= bloom= feel= frames=3 timing= bench=gpu preset=min
example-03-fixtures msaa= sort= post=empty aa= bloom= feel= frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa= sort= post=all aa= bloom= feel= frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa= sort= post=game_tint aa= bloom= feel= frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa= sort= post=game_wave aa= bloom= feel= frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa= sort= post=empty aa=smaa_high bloom= feel= frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa= sort= post=bloom_only aa= bloom=on feel= frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa= sort= post=all aa= bloom= feel= frames=3 timing= bench= preset= scene=post hdr=rg11b10
example-03-fixtures msaa=4 sort= post=empty aa=smaa_high bloom= feel= frames=3 timing= bench= preset= scene=post hdr=rg11b10
example-03-fixtures msaa= sort= post=all aa= bloom= feel= frames=3 timing= bench= preset= scene=post hdr=rgba16f
example-03-fixtures msaa=4 sort= post=empty aa=smaa_high bloom= feel= frames=3 timing= bench= preset= scene=post hdr=rgba16f
example-03-fixtures msaa= sort=gpu_depth post= aa= bloom= feel= frames=3 timing= bench= preset= scene=seams hdr=rg11b10
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=3 timing= bench= preset= scene=lighting
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=3 timing= bench= preset= scene=lighting lighting=lamps light_cap=64
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=3 timing= bench= preset= scene=seams
example-03-fixtures msaa= sort= post= aa= bloom= feel=on frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa=4 sort=gpu_depth post= aa= bloom= feel= frames=3 timing= bench= preset= scene=post
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=16 timing= bench= preset= scene=transition transition=fade
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=16 timing= bench= preset= scene=transition transition=wipe_radial
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=16 timing= bench= preset= scene=transition transition=dissolve
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=16 timing= bench= preset= scene=transition transition=pixelate
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=150 timing= bench= preset= scene=ui ui=menus
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=120 timing= bench= preset= scene=ui ui=debug
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=story
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=items
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=sim_night
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=harbour
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=watch
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=ledges
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=square
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=squads
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=range
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=cores
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=herd
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=market
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=colony
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=town
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=town_iso
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=sanctum
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=barrow
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=crypt
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=30 timing= bench= preset= scene=house
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=physics preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=physics preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=physics preset=sparse-min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=physics preset=sparse
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=ecs preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=ecs preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=churn preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=churn preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=gpu preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing=1 bench=gpu preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=gpu preset=throughput
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=particles preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=particles preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=piles preset=friction-min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=piles preset=friction
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=piles preset=slopes-min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=piles preset=slopes
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=saves preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=saves preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=boot preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=boot preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=spread preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=spread preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=blast preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=blast preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=story preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=story preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=items preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=items preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=areas preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=areas preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=cutscene preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=cutscene preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=navigation preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=navigation preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=perception preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=perception preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=minds preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=minds preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=squads preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=squads preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=bullets preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=bullets preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=volleys preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=volleys preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=surround preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=surround preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=crowd preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=crowd preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=encounters preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=encounters preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=sim preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=sim preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=sim preset=work
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=horde preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=horde preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=loot preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=loot preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=gpu preset=cones
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=iso preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=iso preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=floors preset=default
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=floors preset=stress
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=fray preset=min
example-02-bench msaa= sort= post= aa= bloom= feel= frames=3 timing= bench=fray preset=default
example-03-fixtures msaa= sort= post= aa= bloom= feel= frames=20 timing= bench= preset= scene=transition cap=20
EOF
  if ! diff -u "$expected_runs" "$work/runs.txt"; then
    echo "FAIL all pass: run matrix changed"
    failures=$((failures + 1))
  fi
fi

run_case "metadata failure" nonzero STUB_METADATA=fail && expect_output "metadata failure" "cargo metadata exited non-zero"
run_case "unparseable metadata" nonzero STUB_METADATA=badjson && expect_output "unparseable metadata" "could not parse cargo metadata"
run_case "zero examples" nonzero STUB_METADATA=none && expect_output "zero examples" "no example-* packages"

if run_case "child failure" nonzero STUB_FAIL_PKG=example-03-fixtures; then
  expect_output "child failure" "FAIL (exit 101)"
  expect_output "child failure" "Passed: 2/3"
  expect_output "child failure" "panicked at stub"
fi

if run_case "timeout" nonzero STUB_HANG_PKG=example-01-platformer; then
  expect_output "timeout" "TIMEOUT (2s)"
  expect_output "timeout" "Passed: 2/3"
fi

if run_case "template unknown font" nonzero STUB_UNKNOWN_FONT=1; then
  expect_output "template unknown font" "FAIL (log has 'Unknown font')"
  expect_output "template unknown font" "Template passed: 0/1"
fi

# A row may forbid several strings, one a line: the game-effect rows forbid
# an effect left out and a fused pass that did not build.
if run_case "game effect left out" nonzero STUB_POST_LOG="ERROR post effect 'tint' has no pipeline"; then
  expect_output "game effect left out" "FAIL (log has 'post effect '')"
  expect_output "game effect left out" "Post-stack passed: 3/4"
fi

if run_case "fused pass not built" nonzero STUB_POST_LOG="WARN post: the fused pass vignette_tint failed to build"; then
  expect_output "fused pass not built" "FAIL (log has 'failed to build')"
  expect_output "fused pass not built" "Post-stack passed: 3/4"
fi

if run_case "matrix failure" nonzero STUB_FAIL_MSAA=4; then
  expect_output "matrix failure" "Matrix passed: 2/4"
  expect_output "matrix failure" "Matrix failures:"
fi

if run_case "frame cap ignored" nonzero STUB_UNCAPPED=1; then
  expect_output "frame cap ignored" "expected at least 900 ms"
  expect_output "frame cap ignored" "Benchmarks passed: 65/65"
  expect_output "frame cap ignored" "Frame cap passed: 0/1"
fi

if [ "$failures" -gt 0 ]; then
  echo "smoke-examples regression tests: $failures failure(s)"
  exit 1
fi
echo "smoke-examples regression tests: OK"
