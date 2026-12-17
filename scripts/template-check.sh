#!/usr/bin/env bash
# The outside-copy check (D-123, D-183), behind `just template-check`, one of
# the release checks: `tungsten new` makes a game in a fresh folder outside
# the repository, as a game starts out, and the command line checks it and
# names its engine, this checkout, through `tungsten engine` (8.5); it
# builds, tests, smoke-runs, describes itself and runs a script there against
# that engine, and `tungsten package` archives it; the archive's
# binary smoke-runs too. Then two entries that leave their manifest's folder
# must fail, a room must be made, applied to, queried, mapped, described,
# checked, undone and redone through `tungsten level` (redo 7.12), a drawn
# sheet and an Aseprite file must enter it through `tungsten asset add` and
# draw through `tungsten render` (redo 8.3), a family must go from a brief to
# placeholders, a builder, a review page, a lock and an unlock through
# `tungsten asset` (redo 8.16), `tungsten new feature`, `new enemy` and
# `new status` must each write a part whose test passes in a game that still
# lints, formats and checks clean (8.5), and two seeded room errors and seven
# seeded errors must fail as they should (RC-A7).
#
# The copy builds into this checkout's target folder with the workspace's
# profiles (which `new` writes) and .cargo/config.toml, offline, so most
# artifacts are shared; the package's portable release build keeps a folder
# of its own, target/package-check, so target/release (`just perf`) is never
# rebuilt with other flags. A free-space floor on that folder's filesystem
# runs first (workflow §6.5). Needs a GPU and display for the smoke runs.
#
# Env vars:
#   TUNGSTEN_TEMPLATE_MIN_FREE_GB  Free-space floor in GiB (default: 6)
#   TUNGSTEN_SMOKE_TIMEOUT         Smoke-run timeout in seconds (default: 90)
#   TMPDIR                         Where mktemp puts the copy

set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
min_free_gb="${TUNGSTEN_TEMPLATE_MIN_FREE_GB:-6}"
timeout_secs="${TUNGSTEN_SMOKE_TIMEOUT:-90}"
version="$(python3 -B "$repo/scripts/release.py" version)"

mkdir -p "$repo/target"
free_kb="$(df -Pk "$repo/target" | awk 'NR == 2 { print $4 }')"
free_gib="$(awk -v kb="$free_kb" 'BEGIN { printf "%.1f", kb / 1048576 }')"
echo "Free space for $repo/target: $free_gib GiB (floor $min_free_gb GiB)"
if [ "$free_kb" -lt $((min_free_gb * 1048576)) ]; then
  echo "error: $free_gib GiB free is under the $min_free_gb GiB floor; delete target/debug/incremental or free space first" >&2
  exit 1
fi

# The command line, built from this checkout, and the folders its cargo
# runs share: this checkout's target folder, offline.
export CARGO_TARGET_DIR="$repo/target"
export CARGO_NET_OFFLINE=true
(cd "$repo" && cargo build --quiet --locked -p tungsten-cli)
tungsten="$repo/target/debug/tungsten"

copy_root="$(mktemp -d)"
trap 'rm -rf "$copy_root"' EXIT
name="outside-game"
copy="$copy_root/$name"
"$tungsten" new "$copy" >/dev/null

# A game reads its files from its own folder: nothing it reads may sit in a
# folder above the copy, where a path that escapes the copy would find it.
dir="$copy_root"
while :; do
  for file in tungsten.json input.json assets; do
    if [ -e "$dir/$file" ]; then
      echo "error: $dir/$file sits above the copy; point TMPDIR at a folder outside any game" >&2
      exit 1
    fi
  done
  [ "$dir" = / ] && break
  dir="$(dirname "$dir")"
done
echo "Copy (tungsten new, nothing above it): OK $copy"

# `new` pins the engine to this version's tag; the check points both pins
# at this checkout, which the tag does not exist for until it is pushed.
manifest="$copy/Cargo.toml"
pins="$(grep -cF "tag = \"v$version\"" "$manifest" || true)"
if [ "$pins" != 2 ]; then
  echo "error: the copy's Cargo.toml pins tag v$version $pins times, not twice:" >&2
  grep -n 'tungsten = ' "$manifest" >&2 || true
  exit 1
fi
sed "s|git = \"https://github.com/JosephGibson/Tungsten\", tag = \"v$version\"|path = \"$repo/crates/tungsten\"|" \
  "$manifest" >"$manifest.new"
mv "$manifest.new" "$manifest"
if left="$(grep -n 'git = ' "$manifest")"; then
  echo "error: the copy's Cargo.toml keeps a git dependency:" >&2
  echo "$left" >&2
  exit 1
fi
mkdir -p "$copy/.cargo"
cp "$repo/.cargo/config.toml" "$copy/.cargo/config.toml"
echo "Pin (tag v$version, twice): OK"

in_copy() {
  (cd "$copy" && "$@")
}
# Every package run, failing ones too: no shell flags, its own folder.
package() {
  in_copy env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS \
    CARGO_TARGET_DIR="$repo/target/package-check" "$tungsten" package
}
# Runs a JSON edit (python on stdin) with the copy, then this call's
# arguments, as its arguments.
edit() {
  python3 -I - "$copy" "$@"
}

out="$copy_root/out.txt"
if ! in_copy "$tungsten" check >"$out" 2>&1 || [ "$(tail -1 "$out")" != "tungsten check: no errors" ]; then
  echo "error: tungsten check on the clean copy failed:" >&2
  tail -20 "$out" >&2
  exit 1
fi
echo "Clean check: OK"

# `tungsten engine` (8.5) prints where the engine's files are: with the pins
# at this checkout, the checkout, whose guide a game's reader opens.
if ! engine_root="$(in_copy "$tungsten" engine)" || [ ! "$engine_root" -ef "$repo" ] ||
  [ ! -f "$engine_root/docs/getting-started.md" ]; then
  echo "error: tungsten engine in the copy printed '${engine_root:-}', not $repo with its guide" >&2
  exit 1
fi
echo "Engine (tungsten engine: $engine_root, with docs/getting-started.md): OK"

if ! in_copy cargo build --quiet; then
  echo "error: the copy does not build" >&2
  exit 1
fi
echo "Build: OK"
if ! in_copy cargo test --quiet; then
  echo "error: the copy's tests fail" >&2
  exit 1
fi
echo "Test: OK"
log="$copy_root/smoke.log"
if ! in_copy env TUNGSTEN_SMOKE_FRAMES=3 timeout --kill-after=10 "$timeout_secs" \
  cargo run --quiet >"$log" 2>&1; then
  echo "error: the copy's smoke run failed (timeout ${timeout_secs}s); the end of its log:" >&2
  tail -20 "$log" >&2
  exit 1
fi
if grep -qF 'Unknown font ID' "$log"; then
  echo "error: the copy's smoke run logged an unknown font ID:" >&2
  grep -F 'Unknown font ID' "$log" >&2
  exit 1
fi
echo "Smoke (TUNGSTEN_SMOKE_FRAMES=3): OK"

# `describe` and `run --script` (redo 7.2) on the copy: the description
# names the engine's probes, and a 30-frame script captures one frame and
# passes one assert, its report written beside the copy.
describe="$copy_root/describe.json"
if ! in_copy "$tungsten" describe --json >"$describe" 2>"$out" \
  || ! python3 -I -c 'import json, sys; d = json.load(open(sys.argv[1])); sys.exit(0 if d["components"] and any(p["name"] == "entities" for p in d["script"]["probes"]) else 1)' "$describe"; then
  echo "error: tungsten describe on the copy failed or named no components or probes:" >&2
  tail -20 "$out" >&2
  exit 1
fi
echo "Describe (components, the entities probe): OK"
script="$copy_root/script.json"
shot="$copy_root/script-shot.png"
report="$copy_root/script-report.json"
cat >"$script" <<JSON
{ "version": 1, "frames": 30, "steps": [
  { "frame": 20, "capture": "$shot" },
  { "frame": 30, "assert": { "probe": "frame", "op": "==", "value": 30 } }
] }
JSON
if ! in_copy timeout --kill-after=10 "$timeout_secs" "$tungsten" run --script "$script" --report "$report" >"$out" 2>&1 \
  || [ "$(tail -1 "$out")" != "tungsten run: 30 frames, 1 capture, 1 assert: passed" ] || [ ! -s "$shot" ]; then
  echo "error: tungsten run --script on the copy failed:" >&2
  tail -20 "$out" >&2
  exit 1
fi
echo "Run --script (30 frames, one capture, one assert): OK"

if ! package >"$out" 2>&1; then
  echo "error: tungsten package on the copy failed:" >&2
  tail -20 "$out" >&2
  exit 1
fi
top="$name-0.1.0-x86_64-unknown-linux-gnu"
archive="$copy/dist/$top.tar.gz"
debug_archive="$copy/dist/$top-debug.tar.gz"
listing="$(tar -tzf "$archive")"
for file in "$name" tungsten.json input.json assets/manifest.json THIRD-PARTY-NOTICES.txt \
  THIRD-PARTY-NOTICES-rust-std.html; do
  if ! grep -qxF "$top/$file" <<<"$listing"; then
    echo "error: the player archive lacks $top/$file" >&2
    exit 1
  fi
done
if grep -q '\.debug$' <<<"$listing"; then
  echo "error: the player archive holds a .debug file" >&2
  exit 1
fi
if [ "$(tar -tzf "$debug_archive" | grep -v '/$')" != "$top/$name.debug" ]; then
  echo "error: the debug archive does not hold $top/$name.debug alone:" >&2
  tar -tzf "$debug_archive" >&2
  exit 1
fi
extract="$copy_root/extract"
mkdir -p "$extract"
tar -xzf "$archive" -C "$extract"
tar -xzf "$debug_archive" -C "$extract"
notices="$extract/$top/THIRD-PARTY-NOTICES.txt"
if ! grep -qx "tungsten $version" "$notices" || ! grep -qF 'JetBrains Mono' "$notices"; then
  echo "error: the notices list neither tungsten $version nor JetBrains Mono" >&2
  exit 1
fi
echo "Package (both archives, the notices): OK"
log="$copy_root/archive-smoke.log"
if ! (cd "$extract/$top" && TUNGSTEN_SMOKE_FRAMES=3 timeout --kill-after=10 "$timeout_secs" \
  "./$name" >"$log" 2>&1); then
  echo "error: the archive's binary failed its smoke run; the end of its log:" >&2
  tail -20 "$log" >&2
  exit 1
fi
echo "Archive smoke (TUNGSTEN_SMOKE_FRAMES=3): OK"

# Two entries that leave their manifest's folder, one climbing out with `..`
# and one absolute, to files inside the game's folder: check and package
# each refuse them, naming the manifest (D-224).
# Runs a step (its name, the entry, then the command), which must fail
# naming the entry; the report writes paths from the game's folder, so an
# absolute entry reads relative.
refused() {
  local step=$1 entry=$2
  shift 2
  if "$@" >"$out" 2>&1; then
    echo "error: tungsten $step passed a sprite at $entry, outside its manifest's folder" >&2
    exit 1
  fi
  if ! grep -q "^assets/manifest\.json: sprites\.stray names '[^']*', which is absolute or leaves its manifest's folder" "$out"; then
    echo "error: tungsten $step did not name assets/manifest.json for $entry:" >&2
    tail -20 "$out" >&2
    exit 1
  fi
}
cp "$copy/assets/sprites/player.png" "$copy/outside.png"
for entry in "../outside.png" "$copy/assets/sprites/player.png"; do
  edit "$entry" <<'EOF'
import json, sys, pathlib
manifest = pathlib.Path(sys.argv[1]) / "assets/manifest.json"
data = json.loads(manifest.read_text())
data["sprites"]["stray"] = {"path": sys.argv[2]}
manifest.write_text(json.dumps(data, indent=2))
EOF
  refused check "$entry" in_copy "$tungsten" check
  refused package "$entry" package
  edit <<'EOF'
import json, sys, pathlib
manifest = pathlib.Path(sys.argv[1]) / "assets/manifest.json"
data = json.loads(manifest.read_text())
del data["sprites"]["stray"]
manifest.write_text(json.dumps(data, indent=2))
EOF
done
rm "$copy/outside.png"
echo "Paths leaving the manifest's folder (../outside.png, an absolute path): OK"

# The room flow (redo 7.12): `tungsten level new` makes a room `yard` and
# a tileset on the game's own `gem` sprite and lists both in its manifest.
# `tungsten level` then applies a batch from a file and one from stdin,
# queries the room, maps it, describes it and checks it clean, and `apply
# --undo` puts the file back byte for byte, `--redo` and a second `--undo`
# after it; then two seeded room errors each fail `level check` with its
# finding. The room, its tileset and the prefab's edit leave before the
# seeded content errors.
room="$copy/assets/rooms/yard.json"
# Runs `tungsten level` in the copy, its output in $out.
level() {
  in_copy "$tungsten" level "$@" >"$out" 2>&1
}
# Writes stdin to the batch file `level apply` reads.
batch="$copy_root/batch.json"
write_batch() {
  cat >"$batch"
}
if ! level new yard --size 20x12 --tile gem \
  || ! grep -qxF 'wrote assets/tilesets/tiles.json: 1 tile (gem)' "$out" \
  || ! grep -qxF "listed room \`yard\` and tileset \`tiles\` in assets/manifest.json" "$out" \
  || [ ! -f "$room" ] || [ ! -f "$copy/assets/tilesets/tiles.json" ]; then
  echo "error: tungsten level new did not make the room and its tileset:" >&2
  cat "$out" >&2
  exit 1
fi
if level new yard; then
  echo "error: tungsten level new made a room that is listed already" >&2
  exit 1
fi
write_batch <<<'[{ "place": { "shapes": { "id": "floor", "rect": [0, 10, 20, 2], "tile": "gem", "layers": ["art", "solid"] } } },
  { "place": { "places": { "id": "start", "point": [2, 9] } } }]'
if ! level apply yard "$batch" \
  || [ "$(sed -n 1p "$out")" != "applied 2 commands to assets/rooms/yard.json:" ]; then
  echo "error: tungsten level apply did not build the new room's floor:" >&2
  cat "$out" >&2
  exit 1
fi
write_batch <<<'[{ "place": { "objects": { "id": "dummy_1", "prefab": "dummy", "at": [4, 8] } } }]'
if ! level apply yard "$batch" \
  || [ "$(sed -n 1p "$out")" != "applied 1 command to assets/rooms/yard.json:" ] \
  || [ "$(sed -n 2p "$out")" != "  place object \`dummy_1\` (\`dummy\`) at 4, 8" ] \
  || [ "$(sed -n 3p "$out")" != "undo: tungsten level apply yard --undo" ]; then
  echo "error: tungsten level apply did not place the dummy:" >&2
  cat "$out" >&2
  exit 1
fi
placed="$copy_root/yard-placed.json"
cp "$room" "$placed"
# The second batch on stdin, as `apply <room> -` reads it.
if ! level apply yard - <<<'[{ "move": { "id": "dummy_1", "by": [3, 0] } },
  { "paint": { "layer": "art", "cells": [[8, 4]], "tile": "gem" } }]' \
  || [ "$(sed -n 1p "$out")" != "applied 2 commands to assets/rooms/yard.json:" ]; then
  echo "error: tungsten level apply did not move the dummy and paint a cell from stdin:" >&2
  cat "$out" >&2
  exit 1
fi
applied="$copy_root/yard-applied.json"
cp "$room" "$applied"
if ! level query yard dummy_1 || [ "$(head -1 "$out")" != "object dummy_1 (objects[0]):" ]; then
  echo "error: tungsten level query did not print the dummy:" >&2
  cat "$out" >&2
  exit 1
fi
if ! level query yard dummy_1 --json || ! python3 -I -c 'import json, sys; sys.exit(0 if json.load(open(sys.argv[1]))["entry"]["at"] == [7, 8] else 1)' "$out"; then
  echo "error: tungsten level query --json did not put the dummy at [7, 8]:" >&2
  cat "$out" >&2
  exit 1
fi
if ! level query yard --at 8,4 || ! grep -qxF '  art: gem' "$out"; then
  echo "error: tungsten level query did not find the painted cell:" >&2
  cat "$out" >&2
  exit 1
fi
# The map shows the dummy at (7, 8), the painted cell and the floor.
if ! level map yard || ! grep -qxF ' 8 .......a............' "$out" \
  || ! grep -qxF ' 4 ........+...........' "$out" \
  || ! grep -qxF '10 ####################' "$out" \
  || ! grep -qxF '  a dummy_1 (dummy) at 7, 8' "$out"; then
  echo "error: tungsten level map did not draw the room:" >&2
  cat "$out" >&2
  exit 1
fi
if ! level query yard || ! grep -qF 'dummy_1  dummy  at 7, 8' "$out"; then
  echo "error: tungsten level query did not list the room's entries:" >&2
  cat "$out" >&2
  exit 1
fi
if ! level describe yard --json || ! python3 -I -c 'import json, sys; room = json.load(open(sys.argv[1]))["rooms"][0]; sys.exit(0 if room["id"] == "yard" and [o["id"] for o in room["objects"]] == ["dummy_1"] else 1)' "$out"; then
  echo "error: tungsten level describe --json did not list the room and its dummy:" >&2
  cat "$out" >&2
  exit 1
fi
if ! level check yard || [ "$(tail -1 "$out")" != "tungsten level check: no room findings" ]; then
  echo "error: tungsten level check on the clean room failed:" >&2
  tail -20 "$out" >&2
  exit 1
fi
if ! level apply yard --undo \
  || [ "$(sed -n 1p "$out")" != "undid 2 commands on assets/rooms/yard.json:" ] \
  || ! cmp -s "$room" "$placed"; then
  echo "error: tungsten level apply --undo did not restore the room byte for byte:" >&2
  cat "$out" >&2
  exit 1
fi
if ! level apply yard --redo \
  || [ "$(sed -n 1p "$out")" != "redid 2 commands on assets/rooms/yard.json:" ] \
  || ! cmp -s "$room" "$applied"; then
  echo "error: tungsten level apply --redo did not apply the undone batch again:" >&2
  cat "$out" >&2
  exit 1
fi
if ! level apply yard --undo || ! cmp -s "$room" "$placed"; then
  echo "error: tungsten level apply --undo did not undo the redone batch:" >&2
  cat "$out" >&2
  exit 1
fi
echo "Room flow (level new, apply from a file and stdin, query, map, describe, check, apply --undo, --redo): OK"

# A seeded room error: the batch ($2) places an object `level check` must
# fail naming ($3); then the batch is undone. $1 names it.
seeded_room() {
  local what=$1 finding=$3
  write_batch <<<"$2"
  if ! level apply yard "$batch"; then
    echo "error: tungsten level apply did not place $what:" >&2
    cat "$out" >&2
    exit 1
  fi
  if level check yard; then
    echo "error: tungsten level check passed $what" >&2
    exit 1
  fi
  if ! grep -q "^assets/rooms/yard.json: yard: $finding" "$out" \
    || [ "$(tail -1 "$out")" != "tungsten level check: 1 room finding" ]; then
    echo "error: tungsten level check did not name $what:" >&2
    tail -20 "$out" >&2
    exit 1
  fi
  if ! level apply yard --undo; then
    echo "error: tungsten level apply --undo failed after $what:" >&2
    cat "$out" >&2
    exit 1
  fi
  echo "Seeded room error ($what): OK"
}
seeded_room "a player inside the floor" \
  '[{ "place": { "objects": { "id": "player_1", "prefab": "player", "at": [10, 10] } } }]' \
  'player_1: objects\[1\]: spawns inside the terrain: its collider overlaps cell '
edit <<'EOF'
import json, sys, pathlib
prefab = pathlib.Path(sys.argv[1]) / "assets/prefabs/gem.json"
data = json.loads(prefab.read_text())
data["support"] = "ground"
prefab.write_text(json.dumps(data, indent=2))
EOF
seeded_room "a ground prop in the air" \
  '[{ "place": { "objects": { "id": "gem_1", "prefab": "gem", "at": [12, 3] } } }]' \
  'gem_1: objects\[1\]: floats: 0 of [0-9]* bottom columns have ground within 2 px$'
edit <<'EOF'
import json, sys, pathlib
assets = pathlib.Path(sys.argv[1]) / "assets"
prefab = assets / "prefabs/gem.json"
data = json.loads(prefab.read_text())
del data["support"]
prefab.write_text(json.dumps(data, indent=2))
manifest = assets / "manifest.json"
data = json.loads(manifest.read_text())
del data["tilesets"], data["rooms"]
manifest.write_text(json.dumps(data, indent=2))
for name in ["rooms/yard.json", "tilesets/tiles.json"]:
    (assets / name).unlink()
for folder in ["rooms", "tilesets"]:
    (assets / folder).rmdir()
EOF

# Hand-made art (redo 8.3): `tungsten asset add` brings in a drawn sheet,
# 03's walker strip cut at 48 x 64, and 03's walker as an Aseprite file,
# each in one command that copies it, lists it, prints its IDs and checks
# the game; `tungsten render` then draws a frame of the sheet and two of the
# file's clips, into target/template-check, where the image outlives the
# copy. The manifest and the game's files go back as they were for the
# sections after it.
fixtures="$repo/examples/03_fixtures/assets/sprites"
listed="$copy_root/manifest-before-art.json"
cp "$copy/assets/manifest.json" "$listed"
render="$repo/target/template-check/hand-made.png"
mkdir -p "$(dirname "$render")"
rm -f "$render"
# Runs `tungsten asset add` in the copy with these arguments, which must
# exit 0, then prints what it printed.
add_art() {
  if ! in_copy "$tungsten" asset add "$@" >"$out" 2>&1; then
    echo "error: tungsten asset add $* failed:" >&2
    cat "$out" >&2
    exit 1
  fi
  cat "$out"
}
add_art "$fixtures/iso/walker_walk_e.png" --frame 48x64 --id drawn_walk
add_art "$fixtures/hand/walker.aseprite"
if ! python3 -I -c 'import json, sys; m = json.load(open(sys.argv[1])); sys.exit(0 if "drawn_walk" in m.get("sheets", {}) and "walker" in m.get("aseprite", {}) else 1)' "$copy/assets/manifest.json"; then
  echo "error: the manifest does not list the sheet drawn_walk and the Aseprite file walker:" >&2
  cat "$copy/assets/manifest.json" >&2
  exit 1
fi
if ! in_copy timeout --kill-after=10 "$timeout_secs" "$tungsten" render \
  --sheet sprite:drawn_walk_0,animation:walker_walk_e,animation:walker_idle_s \
  -o "$render" >"$out" 2>&1 || [ ! -s "$render" ]; then
  echo "error: tungsten render did not draw the added art:" >&2
  tail -20 "$out" >&2
  exit 1
fi
cp "$listed" "$copy/assets/manifest.json"
rm "$copy/assets/sprites/drawn_walk.png" "$copy/assets/sprites/walker.aseprite"
echo "Hand-made art (asset add of a sheet and an Aseprite file, each checked; render): OK $render"

# The generated content loop (redo 8.16): a family `crate` goes from a brief,
# a family file with no builder, to placeholders; to a builder on the
# standard library and the template's own PNG and WAV writers; to a review
# page with its sheet scene and its checks, copied to
# target/template-check/review, where it outlives the copy; to a pixel set off
# the palette, which the review's `palette` check names, and the file
# restored; to a lock, a build the lock refuses with the tree left as it was,
# and the owner's unlock. Each stage's lines are quoted. The game's files go
# back as they were for the sections after it.
crate_saved="$copy_root/before-crate"
review_copy="$repo/target/template-check/review"
rm -rf "$review_copy"
mkdir -p "$crate_saved"
cp "$copy/assets/manifest.json" "$copy/tools/outputs.json" "$crate_saved/"
# Runs `tungsten asset` in the copy with the arguments after the status it
# must exit with, then prints what it printed.
asset() {
  local want=$1 status=0
  shift
  in_copy timeout --kill-after=10 "$timeout_secs" "$tungsten" asset "$@" >"$out" 2>&1 || status=$?
  cat "$out"
  if [ "$status" != "$want" ]; then
    echo "error: tungsten asset $* exited $status, not $want" >&2
    exit 1
  fi
}
# Fails unless the last run printed the line $1; $2 says what it shows.
printed() {
  if ! grep -qxF "$1" "$out"; then
    echo "error: $2: no line '$1'" >&2
    exit 1
  fi
}
# The number of crate's placeholders the inventory lists.
placeholders() {
  python3 -I -c 'import json, sys; print(len(json.load(open(sys.argv[1]))["crate"]["placeholders"]))' \
    "$copy/tools/outputs.json"
}
# One SHA-256 of every file under the copy's assets/ and tools/.
tree_digest() {
  python3 -I - "$copy" <<'EOF'
import hashlib, pathlib, sys
root = pathlib.Path(sys.argv[1])
digest = hashlib.sha256()
for path in sorted(p for d in ("assets", "tools") for p in (root / d).rglob("*") if p.is_file()):
    digest.update(path.relative_to(root).as_posix().encode() + b"\0" + path.read_bytes())
print(digest.hexdigest())
EOF
}

mkdir -p "$copy/tools/families"
cat >"$copy/tools/families/crate.json" <<'EOF'
{
  "inputs": ["tools/crate.py", "tools/toolkit/*.py"],
  "assets": {
    "sprites": { "crate": { "path": "sprites/crate.png", "filter": "nearest", "expect": { "size": [24, 24], "feet": 23 } } },
    "sheets": { "crate_open": { "path": "sprites/crate_open.png", "frame": [24, 24], "expect": { "count": 4 } } },
    "sounds": { "crate_hit": { "path": "sounds/crate_hit.wav", "expect": { "length": [0.1, 0.4] } } }
  },
  "palette": ["#2b2118", "#5a4128", "#9c7a4b", "#c9b48a"],
  "notes": "Oak planks with iron corners; reads as a crate at 1x.",
  "scenes": [{ "name": "sheet", "render": ["--sheet", "sprite:crate,sprite:crate_open_0,sprite:crate_open_3"] }],
  "checks": { "stand": { "ids": ["sprites.crate"] }, "expect": { "loudness": { "peak": [-3, -1] } } }
}
EOF
asset 0 build crate
printed "crate: wrote 3 of 3 files, 3 placeholders; changed 3 of 3 entries" "the brief's build"
printed "tungsten check: no errors" "the brief's build"
if [ "$(placeholders)" != 3 ]; then
  echo "error: the inventory does not list the brief's 3 placeholders:" >&2
  cat "$copy/tools/outputs.json" >&2
  exit 1
fi
echo "Brief (asset build: 3 placeholders, listed in the inventory; the check passed): OK"

cat >"$copy/tools/crate.py" <<'EOF'
"""The template check's crate family: a 24 x 24 crate, its lid opening over a
sheet of four frames, and the sound of a hit, on the standard library and
the toolkit's PNG and WAV writers.

    python3 -B tools/crate.py --out DIR  # writes DIR/assets/...
"""

import argparse
import math
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from toolkit.png import encode as png  # noqa: E402
from toolkit.synth import RATE, encode as wav  # noqa: E402

CLEAR = (0, 0, 0, 0)
IRON = (0x2b, 0x21, 0x18, 255)
SEAM = (0x5a, 0x41, 0x28, 255)
PLANK = (0x9c, 0x7a, 0x4b, 255)
SHINE = (0xc9, 0xb4, 0x8a, 255)
# Where the crate's shine sits; the template check moves it a pixel.
SHINE_AT = (5, 10)


def crate(lift, shine):
    """24 rows of 24 RGBA pixels: a body of planks with iron corners, its lid
    `lift` rows above it, and the shine when `shine`."""
    rows = []
    for y in range(24):
        row = bytearray()
        for x in range(24):
            colour = CLEAR
            if 8 <= y and 1 <= x <= 22:
                corner = (x < 4 or x > 19) and (y < 11 or y > 20)
                if x in (1, 22) or y == 23 or corner:
                    colour = IRON
                elif (y - 8) % 5 == 4:
                    colour = SEAM
                else:
                    colour = PLANK
            top = 4 - lift
            if top <= y < top + 4:
                colour = IRON if y in (top, top + 3) or x in (0, 23) else PLANK
            if shine and (x, y) == SHINE_AT:
                colour = SHINE
            row += bytes(colour)
        rows.append(bytes(row))
    return rows


def opening():
    """The sheet: four frames side by side, the lid 0, 1, 2 and 4 rows up."""
    frames = [crate(lift, False) for lift in (0, 1, 2, 4)]
    return [b''.join(frame[y] for frame in frames) for y in range(24)]


def hit():
    """0.2 s: a low thud under a short rattle of noise."""
    noise = random.Random(7)
    samples = []
    for n in range(int(RATE * 0.2)):
        t = n / RATE
        thud = math.sin(2 * math.pi * 90 * t) * math.exp(-t * 18)
        rattle = (noise.random() * 2 - 1) * math.exp(-t * 60) * 0.5
        samples.append(thud + rattle)
    return samples


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--out', type=pathlib.Path, required=True)
    out = parser.parse_args().out / 'assets'
    (out / 'sprites').mkdir(parents=True, exist_ok=True)
    (out / 'sounds').mkdir(parents=True, exist_ok=True)
    (out / 'sprites' / 'crate.png').write_bytes(png(24, 24, crate(0, True)))
    (out / 'sprites' / 'crate_open.png').write_bytes(png(96, 24, opening()))
    (out / 'sounds' / 'crate_hit.wav').write_bytes(wav(hit()))


if __name__ == '__main__':
    main()
EOF
edit <<'EOF'
import json, pathlib, sys
path = pathlib.Path(sys.argv[1]) / "tools/families/crate.json"
family = json.loads(path.read_text())
builder = ["python3", "-B", "tools/crate.py", "--out", "{out}"]
path.write_text(json.dumps({"builder": builder, **family}, indent=2) + "\n")
EOF
asset 0 build crate
printed "crate: wrote 3 of 3 files; changed 0 of 3 entries" "the builder's build"
printed "tungsten check: no errors" "the builder's build"
if [ "$(placeholders)" != 0 ]; then
  echo "error: the inventory still lists placeholders once the builder made the files:" >&2
  cat "$copy/tools/outputs.json" >&2
  exit 1
fi
echo "Builder (tools/crate.py: asset build wrote its 3 files in the placeholders' place, none left; the check passed): OK"

asset 0 review crate
printed "crate: 3 items, 3 files; nothing to compare with; scenes: 1 shot, 0 kept" "the review"
printed "crate: checks: 6 passed, 0 missed" "the review"
mkdir -p "$(dirname "$review_copy")"
cp -R "$copy/target/tungsten/review/crate" "$review_copy"
if [ ! -s "$review_copy/index.html" ] || [ ! -s "$review_copy/round-1/scenes/crate/sheet.png" ]; then
  echo "error: the review wrote no page or no sheet scene" >&2
  exit 1
fi
echo "Review (asset review: the page and its sheet scene; its checks passed): OK $review_copy/index.html"

# One pixel of the crate set off the palette in place: the review redraws
# its round, names `palette` and the pixel, and exits 1 once its page is
# written; with the file restored it passes again. The round holds the
# look's brief and the rubric.
cp "$copy/assets/sprites/crate.png" "$crate_saved/crate.png"
edit <<'EOF'
import pathlib, sys
root = pathlib.Path(sys.argv[1])
sys.dont_write_bytecode = True
sys.path.insert(0, str(root / "tools"))
from toolkit.png import decode, encode
path = root / "assets/sprites/crate.png"
width, height, rows = decode(path.read_bytes())
rows = [bytearray(row) for row in rows]
rows[12][12 * 4:13 * 4] = bytes((255, 0, 255, 255))
path.write_bytes(encode(width, height, [bytes(row) for row in rows]))
EOF
asset 1 review crate --no-round
printed "crate: checks: 5 passed, 1 missed" "the review of a pixel off the palette"
printed "  palette sprites.crate: 1 pixel off the palette, the first #ff00ffff at (12, 12) of crate" \
  "the review of a pixel off the palette"
cp "$crate_saved/crate.png" "$copy/assets/sprites/crate.png"
asset 0 review crate --no-round
printed "crate: checks: 6 passed, 0 missed" "the review once the pixel was restored"
for file in look.md rubric.md; do
  if [ ! -s "$copy/target/tungsten/review/crate/round-1/$file" ]; then
    echo "error: the review's round holds no $file" >&2
    exit 1
  fi
done
echo "Checks (a pixel off the palette: asset review exited 1 naming palette and the pixel; restored, 0 missed; the round's look.md and rubric.md): OK"

asset 0 lock crate
if ! grep -qxE 'crate: locked 3 files \([0-9]{4}-[0-9]{2}-[0-9]{2}\)' "$out"; then
  echo "error: asset lock did not lock crate's 3 files" >&2
  exit 1
fi
asset 0 build --check
echo "Lock (asset lock wrote tools/locks.json; asset build --check found no drift): OK"

edit <<'EOF'
import pathlib, sys
path = pathlib.Path(sys.argv[1]) / "tools/crate.py"
text = path.read_text()
if "SHINE_AT = (5, 10)" not in text:
    sys.exit("error: tools/crate.py has no SHINE_AT = (5, 10) to move")
path.write_text(text.replace("SHINE_AT = (5, 10)", "SHINE_AT = (6, 10)"))
EOF
tree_before="$(tree_digest)"
asset 1 build crate
if ! grep -qxE 'tungsten asset build: crate is locked \([0-9]{4}-[0-9]{2}-[0-9]{2}\): would change assets/sprites/crate\.png' "$out"; then
  echo "error: the refused build did not name crate and its one moved file" >&2
  exit 1
fi
if [ "$(tree_digest)" != "$tree_before" ]; then
  echo "error: the build the lock refused changed the game's files" >&2
  exit 1
fi
echo "Locked build (a pixel moved: asset build refused, naming crate and its file; the files as they were): OK"

asset 0 unlock crate
if ! python3 -I -c 'import json, sys; sys.exit("crate" in json.load(open(sys.argv[1])))' "$copy/tools/locks.json" ||
  [ ! -s "$copy/target/tungsten/locked/crate/assets/sprites/crate.png" ]; then
  echo "error: asset unlock kept the lock or no copy of the locked files" >&2
  exit 1
fi
asset 0 build crate
printed "crate: wrote 1 of 3 files; changed 0 of 3 entries" "the build after the unlock"
echo "Unlock (asset unlock dropped the lock and kept the copy; asset build wrote the moved pixel): OK"
cp "$crate_saved/manifest.json" "$copy/assets/manifest.json"
cp "$crate_saved/outputs.json" "$copy/tools/outputs.json"
rm "$copy/tools/families/crate.json" "$copy/tools/crate.py" "$copy/tools/locks.json" \
  "$copy/assets/sprites/crate.png" "$copy/assets/sprites/crate_open.png" "$copy/assets/sounds/crate_hit.wav"
rm -rf "$copy/target/tungsten"

# The three scaffolds (8.5): a feature, an enemy and a status in the copy,
# then its tests, with each scaffold's own listed `ok`, its lint, its format
# and its check. `new`'s rename of the crate moves imports in the copy's
# files, so the copy is formatted first: the format check reads what the
# scaffolds wrote. The game's files go back as they were afterwards.
in_copy cargo fmt
scaffold_saved="$copy_root/before-scaffolds"
scaffold_edits=(src/lib.rs src/game.rs tests/game/main.rs tests/game/sample.rs
  assets/manifest.json assets/data/tags.json tools/outputs.json)
for file in "${scaffold_edits[@]}"; do
  mkdir -p "$scaffold_saved/$(dirname "$file")"
  cp "$copy/$file" "$scaffold_saved/$file"
done
for part in "feature beacon" "enemy grunt" "status burning"; do
  # shellcheck disable=SC2086 # the part's word and its name
  if ! in_copy "$tungsten" new $part >"$out" 2>&1; then
    echo "error: tungsten new $part failed:" >&2
    cat "$out" >&2
    exit 1
  fi
  cat "$out"
done
if ! in_copy cargo test >"$out" 2>&1; then
  echo "error: the copy's tests failed after the scaffolds:" >&2
  grep -E '^test .* FAILED$|panicked|^error' "$out" >&2 || tail -40 "$out" >&2
  exit 1
fi
for test in beacon::beacon_counts_the_game_clock grunt::grunt_takes_three_hits \
  burning::burning_grants_its_tag_for_three_seconds; do
  if ! grep -qxF "test $test ... ok" "$out"; then
    echo "error: the copy's tests list no 'test $test ... ok'" >&2
    exit 1
  fi
  echo "test $test ... ok"
done
if ! in_copy cargo clippy --quiet --all-targets -- -D warnings; then
  echo "error: clippy failed on the copy after the scaffolds" >&2
  exit 1
fi
if ! in_copy cargo fmt --check; then
  echo "error: the scaffolds left the copy unformatted" >&2
  exit 1
fi
if ! in_copy "$tungsten" check >"$out" 2>&1 || [ "$(tail -1 "$out")" != "tungsten check: no errors" ]; then
  echo "error: tungsten check failed after the scaffolds:" >&2
  tail -20 "$out" >&2
  exit 1
fi
echo "Scaffolds (new feature beacon, new enemy grunt, new status burning: their three tests ok; clippy, fmt and check clean): OK"
for file in "${scaffold_edits[@]}"; do
  cp "$scaffold_saved/$file" "$copy/$file"
done
rm -rf "$copy/src/features" "$copy/target/tungsten"
rm "$copy/tests/game/beacon.rs" "$copy/tests/game/grunt.rs" "$copy/tests/game/burning.rs" \
  "$copy/assets/prefabs/grunt.json" "$copy/tools/families/grunt.json" \
  "$copy/assets/sprites/grunt.png" "$copy/assets/data/effects/burning.json"

# Five content errors, one file each.
edit <<'EOF'
import json, sys, pathlib
root = pathlib.Path(sys.argv[1])
def change(rel, update):
    path = root / rel
    data = json.loads(path.read_text())
    update(data)
    path.write_text(json.dumps(data, indent=2))
change("assets/manifest.json", lambda m: m["sprites"].update(ghost={"path": "sprites/ghost.png"}))
change("assets/prefabs/gem.json", lambda p: p["components"].update(no_such_component={}))
change("assets/prefabs/hazard.json", lambda p: p["sprite"].update(asset_id="nobody"))
(root / "assets/data/cue_rules/labels.json").write_text("not json\n")
(root / "assets/broken_scene.json").write_text(json.dumps(
    {"entities": [{"transform": {"position": [0, 0]}, "components": {"no_such_component": {}}}]}))
EOF
if in_copy "$tungsten" check >"$out" 2>&1; then
  echo "error: tungsten check passed five seeded content errors" >&2
  exit 1
fi
for file in assets/manifest.json assets/prefabs/gem.json assets/prefabs/hazard.json \
  assets/data/cue_rules/labels.json assets/broken_scene.json; do
  if ! grep -q "^$file: " "$out"; then
    echo "error: tungsten check named no error in $file:" >&2
    cat "$out" >&2
    exit 1
  fi
done
if [ "$(tail -1 "$out")" != "tungsten check: 5 errors in 5 files" ]; then
  echo "error: tungsten check's summary is not '5 errors in 5 files':" >&2
  cat "$out" >&2
  exit 1
fi
echo "Five seeded content errors: OK"

# Two config errors: the content stage is skipped.
edit <<'EOF'
import json, sys, pathlib
root = pathlib.Path(sys.argv[1])
config = json.loads((root / "tungsten.json").read_text())
config.setdefault("render", {})["msaa"] = 3
(root / "tungsten.json").write_text(json.dumps(config, indent=2))
(root / "input.json").write_text("not json\n")
EOF
if in_copy "$tungsten" check >"$out" 2>&1; then
  echo "error: tungsten check passed two seeded config errors" >&2
  exit 1
fi
if [ "$(grep -c '^tungsten.json: \|^input.json: ' "$out")" != 2 ] ||
  [ "$(tail -1 "$out")" != "tungsten check: 2 errors; the game's assets are checked once tungsten.json and input.json load" ]; then
  echo "error: tungsten check did not name both config files and skip the assets:" >&2
  cat "$out" >&2
  exit 1
fi
echo "Two seeded config errors: OK"
echo "Template check passed: tungsten new's game checks, names its engine through tungsten engine, builds, tests, smoke-runs and packages outside the repository, edits and checks a room with tungsten level, takes drawn art through tungsten asset add, takes a family from brief to lock through tungsten asset, takes a feature, an enemy and a status through tungsten new's scaffolds, and check, level check and package fail where they should."
