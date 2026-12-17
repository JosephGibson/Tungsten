#!/usr/bin/env bash
# Runs every example in smoke-test mode (renders a few frames, then exits),
# one whose folder holds tungsten.json from that folder, as a game on the
# template runs, then the template from its own folder, the render fixture matrices, the
# fixtures crate's UI rows, the benchmark rows and a frame-cap timing row, and
# reports panics, failures and timeouts.
#
# Requires a real GPU and display — not for CI. Use as a pre-commit check
# when touching engine code, asset manifests, or example wiring. Regression
# tests with a stubbed cargo: scripts/test-smoke-examples.sh.
#
# Env vars:
#   TUNGSTEN_SMOKE_FRAMES   Frames each example renders before exit (default: 3)
#   TUNGSTEN_SMOKE_TIMEOUT  Per-run wall-clock timeout in seconds (default: 90)
#   WGPU_BACKEND            Override wgpu backend if auto-detection picks wrong

set -u -o pipefail

cd "$(dirname "$0")/.." || exit 1

SMOKE_FRAMES="${TUNGSTEN_SMOKE_FRAMES:-3}"
TIMEOUT_SECS="${TUNGSTEN_SMOKE_TIMEOUT:-90}"
# Grace period before SIGKILL when a timed-out run ignores SIGTERM.
KILL_AFTER_SECS=10

if ! metadata="$(cargo metadata --no-deps --format-version 1)"; then
  echo "Example discovery failed: cargo metadata exited non-zero." >&2
  exit 1
fi
# Each example as "name<TAB>folder/", its folder from its manifest path.
if ! names="$(jq -r '.packages[] | select(.name | test("^example-"))
    | [.name, ((.manifest_path // "") | rtrimstr("Cargo.toml"))] | @tsv' <<<"$metadata")"; then
  echo "Example discovery failed: could not parse cargo metadata output." >&2
  exit 1
fi
mapfile -t EXAMPLES < <(sed '/^$/d' <<<"$names" | sort)
if [ "${#EXAMPLES[@]}" -eq 0 ]; then
  echo "Example discovery failed: no example-* packages in the workspace." >&2
  exit 1
fi

echo "Pre-building all examples..."
if ! cargo build --workspace --quiet 2>&1; then
  echo "Workspace build failed; aborting smoke run."
  exit 1
fi

log_dir="$(mktemp -d)"
echo "Per-example logs: $log_dir"
echo

# Shortest wall time in milliseconds a passing run may take; 0 means no
# minimum. Set around a row whose run must not finish early.
min_run_ms=0
# The folder a run starts in, and the fixed strings a passing run's log must
# not hold, one a line. Set around a row that runs as a game outside the root
# does, or whose failure the run survives.
run_in=.
log_forbids=""

# Wall time in milliseconds, from bash's EPOCHREALTIME (bash 5.0+), seconds
# and six digits of microseconds whatever the locale's decimal separator.
# Never `date +%s%3N`: uutils' date (Ubuntu 26.04's coreutils) misreads the
# width on %N, so a 10 ms run read as up to a second negative.
now_ms() {
  local t="${EPOCHREALTIME/[^0-9]/}"
  echo $((t / 1000))
}

# run_row <label> <log file> <package> [VAR=value ...]
# Runs one example under the timeout, from run_in, prints OK / TIMEOUT / FAIL
# and returns the run's exit status. Without --preserve-status, `timeout`
# reports 124 when the limit is hit (137 if the SIGKILL grace period also
# expired). A run that exits 0 in less than min_run_ms, or whose log holds
# one of log_forbids' strings, fails with status 1.
run_row() {
  local label="$1" log_file="$2" pkg="$3"
  shift 3
  printf "  %-28s ... " "$label"
  local code=0 start_ms elapsed_ms
  start_ms="$(now_ms)"
  (cd "$run_in" && env TUNGSTEN_SMOKE_FRAMES="$SMOKE_FRAMES" "$@" \
    timeout --kill-after="$KILL_AFTER_SECS" "$TIMEOUT_SECS" \
    cargo run -p "$pkg" --quiet) >"$log_file" 2>&1 || code=$?
  elapsed_ms=$(($(now_ms) - start_ms))
  if [ "$code" -eq 0 ] && [ "$min_run_ms" -gt 0 ] && [ "$elapsed_ms" -lt "$min_run_ms" ]; then
    echo "FAIL (${elapsed_ms} ms, expected at least ${min_run_ms} ms)"
    return 1
  fi
  if [ "$code" -eq 0 ] && [ -n "$log_forbids" ]; then
    local found
    found="$(grep -oF -m1 -- "$log_forbids" "$log_file" | head -n1 || true)"
    if [ -n "$found" ]; then
      echo "FAIL (log has '$found')"
      return 1
    fi
  fi
  case "$code" in
    0) echo "OK" ;;
    124) echo "TIMEOUT (${TIMEOUT_SECS}s)" ;;
    137) echo "TIMEOUT (${TIMEOUT_SECS}s, killed after ${KILL_AFTER_SECS}s grace)" ;;
    *) echo "FAIL (exit $code)" ;;
  esac
  return "$code"
}

pass=()
fail=()
for entry in "${EXAMPLES[@]}"; do
  IFS=$'\t' read -r pkg dir <<<"$entry"
  # An example whose folder holds tungsten.json is a game on the template:
  # it reads its own config and assets, so it runs from there.
  run_in=.
  if [ -n "$dir" ] && [ -f "${dir}tungsten.json" ]; then
    run_in="${dir#"$PWD"/}"
    run_in="${run_in%/}"
  fi
  if run_row "$pkg" "$log_dir/$pkg.log" "$pkg"; then
    pass+=("$pkg")
  else
    fail+=("$pkg")
  fi
done
run_in=.

echo
echo "Passed: ${#pass[@]}/${#EXAMPLES[@]}"
if [ ${#fail[@]} -gt 0 ]; then
  echo "Failed:"
  for p in "${fail[@]}"; do
    echo "  - $p   (tail of $log_dir/$p.log):"
    tail -15 "$log_dir/$p.log" | sed 's/^/      /'
  done
  exit 1
fi

# Fixture matrices: each row honors TUNGSTEN_SMOKE_FRAMES and the timeout, and
# uses env overrides so no tracked config edits are needed.
section_ok=0
section_fail=()

begin_section() {
  echo
  echo "$1"
  section_ok=0
  section_fail=()
}

# row <label> <log file> <package> [VAR=value ...]
row() {
  if run_row "$@"; then
    section_ok=$((section_ok + 1))
  else
    section_fail+=("$1 ($2)")
  fi
}

# end_section <summary prefix> <failure heading> <expected rows>
end_section() {
  echo "$1: ${section_ok}/$3"
  if [ "${#section_fail[@]}" -gt 0 ]; then
    echo "$2:"
    printf '  - %s\n' "${section_fail[@]}"
    exit 1
  fi
}

# W12a: the template, run from its own folder as a copied game is, with its
# own tungsten.json, input.json and assets/ (D-123). Its HUD draws with the
# engine font family (M57) and its text with its own, so an unknown font ID
# or family fails the row.
template_pkg="tungsten-template-basic"
begin_section "Template row (pkg: $template_pkg, from templates/basic)"
run_in=templates/basic
log_forbids="Unknown font"
row "templates/basic" "$log_dir/${template_pkg}.log" "$template_pkg"
run_in=.
log_forbids=""
end_section "Template passed" "Template failures" 1

# M25: msaa × depth_sort matrix over the gpu benchmark at `min` (lit, material,
# glow, tile and text batches). TUNGSTEN_RENDER_MSAA wins over the preset's
# `aa=off`, and the benchmark never sets depth_sort.
matrix_pkg="example-02-bench"
begin_section "M25 MSAA × depth_sort matrix (pkg: $matrix_pkg, gpu preset=min)"
for msaa in 1 4; do
  for sort in cpu_stable gpu_depth; do
    row "msaa=${msaa} depth_sort=${sort}" "$log_dir/${matrix_pkg}-msaa${msaa}-${sort}.log" "$matrix_pkg" \
      TUNGSTEN_BENCH=gpu TUNGSTEN_BENCH_PRESET=min TUNGSTEN_RENDER_MSAA="$msaa" TUNGSTEN_RENDER_DEPTH_SORT="$sort"
  done
done
end_section "Matrix passed" "Matrix failures" 4

# The fixtures crate (D-193): one binary whose TUNGSTEN_FIXTURE picks the
# scene. Its plain run above is the `ui` scene's interactive run.
fixtures_pkg="example-03-fixtures"

# M26: post-stack fixture matrix over the `post` scene. Keeps the
# byte-identity gate separate from the 17-effect walk so a per-effect failure
# surfaces without pulling the empty-stack row down.
begin_section "M26 post-stack fixture matrix (pkg: $fixtures_pkg, scene=post)"
for fixture in empty all; do
  row "fixture=${fixture}" "$log_dir/${fixtures_pkg}-post-${fixture}.log" "$fixtures_pkg" \
    TUNGSTEN_FIXTURE=post TUNGSTEN_POST_STACK_FIXTURE="$fixture"
done
# The fixtures' own post effects (`D-308`): one with an `@fx` section behind a
# vignette, one without. An effect the manifest lacks, one whose module does
# not build as a post effect, and a fused pass that does not build each fail
# the row.
log_forbids="post effect '"$'\n'"failed to build"
for fixture in game_tint game_wave; do
  row "fixture=${fixture}" "$log_dir/${fixtures_pkg}-post-${fixture}.log" "$fixtures_pkg" \
    TUNGSTEN_FIXTURE=post TUNGSTEN_POST_STACK_FIXTURE="$fixture"
done
log_forbids=""
end_section "Post-stack passed" "Post-stack failures" 4

# M27: post-AA fixture row. Pins TUNGSTEN_POST_STACK_FIXTURE=empty so the SMAA
# tail is the only added work, then runs once with the High preset.
begin_section "M27 post-AA fixture matrix (pkg: $fixtures_pkg, scene=post)"
row "post_stack=empty post_aa=smaa_high" "$log_dir/${fixtures_pkg}-post-aa-smaa_high.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=post TUNGSTEN_POST_STACK_FIXTURE=empty TUNGSTEN_POST_AA_FIXTURE=smaa_high
end_section "Post-AA passed" "Post-AA failures" 1

# M28: bloom fixture row. Locks the post stack to bloom-only and turns the
# bloom env hint on so the scene spawns the emissive quad and pushes the
# tuned BloomParams. Verifies the multi-subpass slot path runs cleanly.
begin_section "M28 bloom fixture matrix (pkg: $fixtures_pkg, scene=post)"
row "post_stack=bloom_only bloom_fixture=on" "$log_dir/${fixtures_pkg}-bloom.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=post TUNGSTEN_POST_STACK_FIXTURE=bloom_only TUNGSTEN_BLOOM_FIXTURE=on
end_section "Bloom passed" "Bloom failures" 1

# `render.hdr` (`D-309`): the scene in each float format, under the stack's
# every effect, and with MSAA's resolve ahead of the frame's tail and SMAA
# behind it.
begin_section "HDR scene matrix (pkg: $fixtures_pkg, scenes post and seams)"
for hdr in rg11b10 rgba16f; do
  row "hdr=${hdr} post_stack=all" "$log_dir/${fixtures_pkg}-hdr-${hdr}-all.log" "$fixtures_pkg" \
    TUNGSTEN_FIXTURE=post TUNGSTEN_POST_STACK_FIXTURE=all TUNGSTEN_RENDER_HDR="$hdr"
  row "hdr=${hdr} post_stack=empty msaa=4 post_aa=smaa_high" "$log_dir/${fixtures_pkg}-hdr-${hdr}-msaa-smaa.log" "$fixtures_pkg" \
    TUNGSTEN_FIXTURE=post TUNGSTEN_POST_STACK_FIXTURE=empty TUNGSTEN_RENDER_HDR="$hdr" \
    TUNGSTEN_RENDER_MSAA=4 TUNGSTEN_POST_AA_FIXTURE=smaa_high
done
# The seams scene under a float scene and the depth sort: lit sprites, the
# flash block, a material, tile layers and UI labels over the tail.
row "hdr=rg11b10 scene=seams depth_sort=gpu_depth" "$log_dir/${fixtures_pkg}-hdr-seams.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=seams TUNGSTEN_RENDER_HDR=rg11b10 TUNGSTEN_RENDER_DEPTH_SORT=gpu_depth
end_section "HDR passed" "HDR failures" 5

# M29: lighting row over the `lighting` scene. Five lit sprites beside an
# unlit quad, under warm and cool point lights and a directional fill, take
# the lit pipeline, the LightUbo upload and the lit/unlit batch keying.
begin_section "M29 lighting fixture matrix (pkg: $fixtures_pkg, scene=lighting)"
row "lighting" "$log_dir/${fixtures_pkg}-lighting.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=lighting
# The lights' tiles (`D-310`): the lamp grid under a cap of 64, 41 lights
# through the binning pass and the buffer of the lights past the block's 16.
row "lighting=lamps light_cap=64" "$log_dir/${fixtures_pkg}-lighting-lamps.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=lighting TUNGSTEN_LIGHTING_FIXTURE=lamps TUNGSTEN_RENDER_LIGHT_CAP=64
end_section "Lighting passed" "Lighting failures" 2

# Redo 7.9: seams row over the `seams` scene. A lit sprite and its flipped
# twin, a flashing lit sprite and an unlit one take the lit pipeline's flash
# block and mirrored normals; `just visual` checks their pixels.
begin_section "Redo 7.9 seams fixture matrix (pkg: $fixtures_pkg, scene=seams)"
row "seams" "$log_dir/${fixtures_pkg}-seams.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=seams
end_section "Seams passed" "Seams failures" 1

# M30: game-feel rows. The `post` row pins the fixture env so trauma and
# every squash envelope are armed at startup — a three-frame run would not
# otherwise reach a collision. The default example discovery row already
# exercises the platformer's unconditional parallax backdrop and landing squash.
begin_section "M30 game-feel fixture row (pkg: $fixtures_pkg, scene=post)"
row "game_feel_fixture=on" "$log_dir/${fixtures_pkg}-game-feel.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=post TUNGSTEN_GAME_FEEL_FIXTURE=on
end_section "Game-feel passed" "Game-feel failures" 1

# M31: mesh particle and screen transition rows. The `post` scene's plain
# path draws the bullet trail's mesh pipeline under MSAA with a depth
# attachment. Each `transition` row requests menu -> gameplay behind one
# effect at startup; 16 frames cross the boundary frame and finish the `In`
# phase.
begin_section "M31 mesh particle and transition matrix (pkg: $fixtures_pkg, scenes=post, transition)"
row "mesh trail msaa=4 depth_sort=gpu_depth" "$log_dir/${fixtures_pkg}-mesh-trail.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=post TUNGSTEN_RENDER_MSAA=4 TUNGSTEN_RENDER_DEPTH_SORT=gpu_depth
for effect in fade wipe_radial dissolve pixelate; do
  row "transition=${effect}" "$log_dir/${fixtures_pkg}-transition-${effect}.log" "$fixtures_pkg" \
    TUNGSTEN_FIXTURE=transition TUNGSTEN_SMOKE_FRAMES=16 TUNGSTEN_TRANSITION_FIXTURE="$effect"
done
end_section "Mesh/transition passed" "Mesh/transition failures" 5

# M56: the `ui` scene's gameplay screens. The `menus` fixture scripts the
# play state through the pause menu, the settings screen, a cancelled capture
# and back, each behind a fade, within its 150 frames.
begin_section "M56 UI screens row (pkg: $fixtures_pkg, scene=ui)"
row "fixture=menus" "$log_dir/${fixtures_pkg}-menus.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=ui TUNGSTEN_SMOKE_FRAMES=150 TUNGSTEN_UI_LAB_FIXTURE=menus
end_section "UI screens passed" "UI screens failures" 1

# M57: the engine's debug views as windows over the `ui` scene. The `debug`
# fixture opens every view docked at its corner (M58): the HUD with its
# frame-time graph and a 120-character row, the timing overlay, the
# inspector over a selected entity, the log console over an ERROR, a WARN
# and an INFO record, and the UI inspector; it scrolls the overlay at frame
# 30. The views draw with the engine font family and its SemiBold face, so
# an unknown font ID or family fails the row.
begin_section "M57 Debug views row (pkg: $fixtures_pkg, scene=ui)"
log_forbids="Unknown font"
row "fixture=debug" "$log_dir/${fixtures_pkg}-debug.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=ui TUNGSTEN_SMOKE_FRAMES=120 TUNGSTEN_UI_LAB_FIXTURE=debug
log_forbids=""
end_section "Debug views passed" "Debug views failures" 1

# Redo 8.1: the `story` scene, the sketch of the kit's story systems, a
# fixtures scene on the kit. Its 30 frames load the composed manifests
# beside the kit, build the room from the scene's inline JSON and open the
# name card over play.
begin_section "Redo 8.1 story row (pkg: $fixtures_pkg, scene=story)"
row "story" "$log_dir/${fixtures_pkg}-story.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=story TUNGSTEN_SMOKE_FRAMES=30
end_section "Story passed" "Story failures" 1

# Redo 8.1's second plan: the `items` scene, the sketch of the kit's items
# and the item screens, on the kit as `story` is. Its 30 frames load the
# composed manifests beside the kit, build the room from the scene's inline
# JSON and label its ground items in the rarities' styles.
begin_section "Redo 8.1 items row (pkg: $fixtures_pkg, scene=items)"
row "items" "$log_dir/${fixtures_pkg}-items.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=items TUNGSTEN_SMOKE_FRAMES=30
end_section "Items passed" "Items failures" 1

# Redo 8.9's first part: the `sim_night` scene, §10.4's night, on the kit
# and the sim's set. Its 30 frames load the composed manifests, stage the
# scene's inline data through every kind's load check, and start its
# holders at 21:50 with the room lit by the calendar's ambient.
begin_section "Redo 8.9 sim night row (pkg: $fixtures_pkg, scene=sim_night)"
row "sim_night" "$log_dir/${fixtures_pkg}-sim_night.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=sim_night TUNGSTEN_SMOKE_FRAMES=30
end_section "Sim night passed" "Sim night failures" 1

# 8.1's third plan: the `harbour` scene, the cutscene, the clock and areas
# on the kit, the sim's set and the areas driver. Its 30 frames load the
# composed manifests, stage the scene's inline data through every kind's
# load check, enter the quay and draw the warden's and the lamp's cones.
begin_section "8.1 harbour row (pkg: $fixtures_pkg, scene=harbour)"
row "harbour" "$log_dir/${fixtures_pkg}-harbour.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=harbour TUNGSTEN_SMOKE_FRAMES=30
end_section "Harbour passed" "Harbour failures" 1

# 8.2's first plan: the `watch` scene, navigation and perception on the
# kit. Its 30 frames load the composed manifests, stage the scene's inline
# data through every kind's load check, spawn the vault and start the
# prowlers' beat, the hounds' and the motes' fields and the smoke.
begin_section "8.2 watch row (pkg: $fixtures_pkg, scene=watch)"
row "watch" "$log_dir/${fixtures_pkg}-watch.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=watch TUNGSTEN_SMOKE_FRAMES=30
end_section "Watch passed" "Watch failures" 1

# 8.2's first plan: the `ledges` scene, the platform walker on the kit. Its
# 30 frames load the composed manifests, stage the scene's tags, spawn its
# static blocks and start the pacer's and the stalker's walks.
begin_section "8.2 ledges row (pkg: $fixtures_pkg, scene=ledges)"
row "ledges" "$log_dir/${fixtures_pkg}-ledges.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=ledges TUNGSTEN_SMOKE_FRAMES=30
end_section "Ledges passed" "Ledges failures" 1

# 8.2's second plan: the `square` scene, minds choosing adverts on the
# kit. Its 30 frames load the composed manifests, stage the scene's inline
# data through every kind's load check, spawn the square and its sim
# holder, and the villagers' first choices at dusk.
begin_section "8.2 square row (pkg: $fixtures_pkg, scene=square)"
row "square" "$log_dir/${fixtures_pkg}-square.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=square TUNGSTEN_SMOKE_FRAMES=30
end_section "Square passed" "Square failures" 1

# 8.2's second plan: the `squads` scene, cover and squads on the kit. Its
# 30 frames load the composed manifests, stage the scene's inline data
# through every kind's load check, spawn the room's cover blocks, both
# squads, their rally posts and the breacher.
begin_section "8.2 squads row (pkg: $fixtures_pkg, scene=squads)"
row "squads" "$log_dir/${fixtures_pkg}-squads.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=squads TUNGSTEN_SMOKE_FRAMES=30
end_section "Squads passed" "Squads failures" 1

# 8.2's third plan: the `range` scene, weapons and hit-stop on the kit. Its
# 30 frames load the composed manifests, stage the scene's inline data
# through every kind's load check, spawn the lane's dummies, the pack and
# the player with the carbine.
begin_section "8.2 range row (pkg: $fixtures_pkg, scene=range)"
row "range" "$log_dir/${fixtures_pkg}-range.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=range TUNGSTEN_SMOKE_FRAMES=30
end_section "Range passed" "Range failures" 1

# 8.2's third plan: the `cores` scene, patterns and waves on the kit. Its 30
# frames load the composed manifests, stage the scene's inline data through
# every kind's load check, spawn the core and its lure, the vault with its
# walls, doors and pads, and the player; the core's first pattern comes at
# 0.5 s, about the row's end.
begin_section "8.2 cores row (pkg: $fixtures_pkg, scene=cores)"
row "cores" "$log_dir/${fixtures_pkg}-cores.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=cores TUNGSTEN_SMOKE_FRAMES=30
end_section "Cores passed" "Cores failures" 1

# 8.14's first plan: the `herd` scene, flocks and a surrounding pack on the
# kit. Its 30 frames load the composed manifests, stage the scene's inline
# data through every kind's load check, spawn the meadow with its fence and
# gate, the herd, the player and the six wolves taking its ring's slots.
begin_section "8.14 herd row (pkg: $fixtures_pkg, scene=herd)"
row "herd" "$log_dir/${fixtures_pkg}-herd.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=herd TUNGSTEN_SMOKE_FRAMES=30
end_section "Herd passed" "Herd failures" 1

# 8.14's second plan: the `market` scene, meetings, a theft and its
# witnesses on the kit. Its 30 frames load the composed manifests, stage
# the scene's inline data through every kind's load check, spawn the square
# with the merchant, its stall, the fountain, the villagers, the guard and
# the player.
begin_section "8.14 market row (pkg: $fixtures_pkg, scene=market)"
row "market" "$log_dir/${fixtures_pkg}-market.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=market TUNGSTEN_SMOKE_FRAMES=30
end_section "Market passed" "Market failures" 1

# Redo 8.9's §2.13: the `colony` scene, hauling, a build and a skip on the
# sim's set. Its 30 frames load the composed manifests, stage the scene's
# inline data through every kind's load check, spawn the yard with its
# colonists, logs, blueprint, larder and cots, and play the clock at 6x.
begin_section "Redo 8.9 colony row (pkg: $fixtures_pkg, scene=colony)"
row "colony" "$log_dir/${fixtures_pkg}-colony.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=colony TUNGSTEN_SMOKE_FRAMES=30
end_section "Colony passed" "Colony failures" 1

# Redo 8.9's §2.13: the `town` scene, the `sim` bench's world at `default`
# drawn on the sim's set. Its 30 frames load the composed manifests, stage
# the scene's inline data through every kind's load check, spawn 5,000
# characters, 2,500 objects and 600 spaces beside 100,000 rows, and bring
# the view's characters their bodies.
begin_section "Redo 8.9 town row (pkg: $fixtures_pkg, scene=town)"
row "town" "$log_dir/${fixtures_pkg}-town.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=town TUNGSTEN_SMOKE_FRAMES=30
end_section "Town passed" "Town failures" 1

# Redo 8.13's §2.15: the `town_iso` scene, `town` drawn through the
# isometric view with no floors. Its 30 frames load the composed
# manifests, spawn the town on a ground room of `iso` floor tiles, and
# bring the characters on the view's ground rect their bodies.
begin_section "Redo 8.13 town_iso row (pkg: $fixtures_pkg, scene=town_iso)"
row "town_iso" "$log_dir/${fixtures_pkg}-town_iso.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=town_iso TUNGSTEN_SMOKE_FRAMES=30
end_section "Town iso passed" "Town iso failures" 1

# Redo 8.7's first plan: the `sanctum` scene, skills, supports and passives
# on the kit and the build's set. Its 30 frames load the composed
# manifests, stage the scene's inline data through every kind's load
# check, spawn the magus on its build, the four chilled dummies and the
# view, and register the scene's actions and probes.
begin_section "Redo 8.7 sanctum row (pkg: $fixtures_pkg, scene=sanctum)"
row "sanctum" "$log_dir/${fixtures_pkg}-sanctum.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=sanctum TUNGSTEN_SMOKE_FRAMES=30
end_section "Sanctum passed" "Sanctum failures" 1

# Redo 8.7's second plan: the `barrow` scene, item generation and monsters
# on the kit and the build's set. Its 30 frames load the composed
# manifests, stage the scene's inline data through every kind's load
# check, spawn the exile in its band and wand, the six brutes and the view,
# roll the brutes' rarities, and register the scene's handler, action and
# probes.
begin_section "Redo 8.7 barrow row (pkg: $fixtures_pkg, scene=barrow)"
row "barrow" "$log_dir/${fixtures_pkg}-barrow.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=barrow TUNGSTEN_SMOKE_FRAMES=30
end_section "Barrow passed" "Barrow failures" 1

# Redo 8.12: the `crypt` scene, the isometric view's sketch on the kit. Its
# 30 frames load the composed manifests, stage the scene's inline data
# through every kind's load check, spawn the crypt, whose room sets the
# view, the player and the pack, and register the scene's actions and
# probe.
begin_section "Redo 8.12 crypt row (pkg: $fixtures_pkg, scene=crypt)"
row "crypt" "$log_dir/${fixtures_pkg}-crypt.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=crypt TUNGSTEN_SMOKE_FRAMES=30
end_section "Crypt passed" "Crypt failures" 1

# Redo 8.13: the `house` scene, the floors' sketch on the kit. Its 30
# frames load the composed manifests, spawn the house, whose room sets the
# view and the World's floors, its lamps on their floors, the player and
# the resident, and register the scene's actions and probe.
begin_section "Redo 8.13 house row (pkg: $fixtures_pkg, scene=house)"
row "house" "$log_dir/${fixtures_pkg}-house.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=house TUNGSTEN_SMOKE_FRAMES=30
end_section "House passed" "House failures" 1

# Benchmarks: each example-02-bench row at smoke length. Default-scale rows
# run at dev opt-level 0; the slowest, ecs at default, takes about 12 s. The
# gpu default row also runs the per-pass timestamp queries (materials, lit
# atlases, tiles, text, bloom, vignette, SMAA).
bench_pkg="example-02-bench"
begin_section "Benchmarks (pkg: $bench_pkg)"
for bench_row in physics:min physics:default physics:sparse-min physics:sparse \
  ecs:min ecs:default churn:min churn:default gpu:min gpu:default gpu:throughput \
  particles:min particles:default piles:friction-min piles:friction piles:slopes-min \
  piles:slopes saves:min saves:default boot:min boot:default spread:min spread:default \
  blast:min blast:default story:min story:default items:min items:default \
  areas:min areas:default cutscene:min cutscene:default navigation:min navigation:default \
  perception:min perception:default minds:min minds:default squads:min squads:default \
  bullets:min bullets:default volleys:min volleys:default surround:min surround:default \
  crowd:min crowd:default encounters:min encounters:default sim:min sim:default sim:work \
  horde:min horde:default loot:min loot:default gpu:cones iso:min iso:default floors:default \
  floors:stress fray:min fray:default; do
  bench="${bench_row%%:*}"
  preset="${bench_row#*:}"
  timing=()
  if [ "$bench_row" = gpu:default ]; then
    timing=(TUNGSTEN_GPU_TIMING=1)
  fi
  row "${bench} preset=${preset}${timing:+ timing=on}" "$log_dir/${bench_pkg}-${bench}-${preset}.log" "$bench_pkg" \
    TUNGSTEN_BENCH="$bench" TUNGSTEN_BENCH_PRESET="$preset" "${timing[@]}"
done
end_section "Benchmarks passed" "Benchmark failures" 65

# Frame cap: 20 frames at display.frame_rate_cap = 20 must take at least 90%
# of frames / cap (0.9 s). Uncapped, the `transition` scene's plain run takes
# about 0.5 s, so a cap that stops limiting the frame rate fails the row.
# Last, so a slow machine cannot hide the rows above.
cap_frames=20
cap_fps=20
begin_section "Frame-cap row (pkg: $fixtures_pkg, scene=transition)"
min_run_ms=$((cap_frames * 900 / cap_fps))
row "frames=${cap_frames} frame_rate_cap=${cap_fps}" "$log_dir/${fixtures_pkg}-frame-cap.log" "$fixtures_pkg" \
  TUNGSTEN_FIXTURE=transition TUNGSTEN_SMOKE_FRAMES="$cap_frames" TUNGSTEN_DISPLAY_FRAME_RATE_CAP="$cap_fps"
min_run_ms=0
end_section "Frame cap passed" "Frame-cap failures" 1
