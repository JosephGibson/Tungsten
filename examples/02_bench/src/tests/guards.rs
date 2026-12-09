//! Counter guards (redo 7.3): each ported row at a small configuration of its
//! own, stepped headless through its warm-up and a 60-frame window, its
//! counts pinned in `guards/<row>.json`. Each guard asserts its workload
//! first: the row the configuration names, the populations it spawned and,
//! every frame, as many extracted sprite instances as drawable entities, so
//! a pin is never read or written over a workload the guard has not seen.
//! Its World's end state is pinned too, in `guards/digests.txt` ([`pin`]).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

use glam::Vec2;
use tungsten::core::assets::TextureHandle;
use tungsten::core::save::state_digest;
use tungsten::core::{
    AnimationState, AssetRegistry, CameraState, Config, Entity, FilterMode, Floor, Floors,
    LayerKind, Light, Orientation, ParallaxLayer, ParticleEmitter, Position, Sprite,
    TilemapInstance, TilemapRegistry, Transform, ViewFocus, Visibility, World,
    parallax_world_position,
};
use tungsten::testing::{CounterGuard, Harness, allocations};
use tungsten::{FrameTimings, RenderCounts, WindowSize, view_box};

use crate::areas::{self, Drive};
use crate::blast::{self, BlastCounts};
use crate::boot;
use crate::bullets::{self, BulletsCounts};
use crate::churn::Life;
use crate::counters::{BenchCounters, FrameCounters};
use crate::crowd::{self, CrowdBenchCounts, CrowdState};
use crate::cutscene::{self, Replay};
use crate::encounters::{self, EncountersCounts, EncountersState, Villager};
use crate::floors::{self, FloorsCounts, FloorsState, Resident};
use crate::fray::{self, FrayCounts};
use crate::r#gen::{self, TextureSink};
use crate::generate::{self, GenerateCounts, GenerateState};
use crate::horde::{HordeCounts, HordeTally};
use crate::iso::{self, IsoCounts};
use crate::items::{self, ItemsCounts};
use crate::knobs::{self, BenchConfig};
use crate::loot::{self, LootCounts};
use crate::navigation::{self, NavState};
use crate::perception::{self, PerceptionBenchCounts};
use crate::physics::Ball;
use crate::piles::{self, PileCounts};
use crate::rooms::{self, RoomCounts};
use crate::saves::SaveCounts;
use crate::sim::{self, SimCounts, SimRun};
use crate::spread::{self, SpreadCounts};
use crate::story::{self, StoryCounts};
use crate::surround::{self, SurroundCounts};
use crate::terrain::{self, TerrainCounts};
use crate::view::{self, ViewSprite};
use crate::volleys::{self, VolleysCounts};
use crate::{BENCHES, bench_app, gpu, particles};
use crate::{minds, squads};

/// Frames each guard counts after its row's warm-up.
const WINDOW: u32 = 60;

/// Handles the harness allocates before a startup: more than any row
/// registers.
const HANDLES: u32 = 16;

/// The harness's texture sink: handles the harness allocated, in order, and
/// no upload, since no renderer runs.
struct HeadlessTextures(std::vec::IntoIter<TextureHandle>);

impl TextureSink for HeadlessTextures {
    fn allocate_texture_handle(&mut self) -> TextureHandle {
        self.0.next().expect("the guard allocates enough handles")
    }

    fn upload_texture(&mut self, _: TextureHandle, _: &[u8], _: u32, _: u32, _: FilterMode) {}

    fn upload_lit_texture(
        &mut self,
        _: TextureHandle,
        _: &[u8],
        _: &[u8],
        _: &[u8],
        _: u32,
        _: u32,
        _: FilterMode,
    ) {
    }
}

fn manifest_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// The app `main` builds at `cfg`, its manifest's headless sections loaded
/// for a row that sets one, and its startup hook's World part run on the
/// harness's handles, in the window's order: manifests, startup, frames.
fn harness(cfg: &BenchConfig) -> Harness {
    let config = Config::load(manifest_path("../../tungsten.json")).expect("tungsten.json");
    let mut harness = Harness::new(bench_app(config, cfg).expect("the bench app builds"));
    let handles: Vec<TextureHandle> = (0..HANDLES)
        .map(|_| harness.allocate_texture_handle())
        .collect();
    let mut textures = HeadlessTextures(handles.into_iter());
    match cfg.bench.name {
        "physics" | "ecs" | "churn" | "saves" | "spread" | "story" | "items" | "cutscene"
        | "bullets" | "volleys" | "horde" | "loot" => {
            r#gen::register_view_textures(harness.world_mut(), &mut textures);
        }
        "particles" => {
            let clips = cfg.int("clips") as u32;
            particles::register_textures(harness.world_mut(), &mut textures, clips);
        }
        "gpu" => {
            harness
                .load_manifest(manifest_path("assets/manifest.json"))
                .expect("the bench manifest loads headless");
            gpu::startup(harness.world_mut(), &mut textures, cfg);
        }
        "terrain" => terrain::startup(harness.world_mut(), &mut textures, cfg),
        "piles" => piles::startup(harness.world_mut(), &mut textures, cfg),
        "blast" => blast::startup(harness.world_mut(), &mut textures, cfg),
        "rooms" => rooms::startup(harness.world_mut(), &mut textures, cfg),
        "generate" => generate::startup(harness.world_mut(), &mut textures),
        "areas" => areas::startup(harness.world_mut(), &mut textures, cfg),
        "navigation" => navigation::startup(harness.world_mut(), &mut textures),
        "perception" => perception::startup(harness.world_mut(), &mut textures, cfg),
        "minds" => minds::startup(harness.world_mut(), &mut textures),
        "squads" => squads::startup(harness.world_mut(), &mut textures),
        "surround" => surround::startup(harness.world_mut(), &mut textures),
        "crowd" => crowd::startup(harness.world_mut(), &mut textures, cfg),
        "encounters" => encounters::startup(harness.world_mut(), &mut textures, cfg),
        "sim" => sim::startup(harness.world_mut(), &mut textures, cfg),
        "iso" => iso::startup(harness.world_mut(), &mut textures, cfg),
        "floors" => floors::startup(harness.world_mut(), &mut textures, cfg),
        "fray" => fray::startup(harness.world_mut(), &mut textures),
        other => panic!("no guard startup for bench {other}"),
    }
    harness
}

fn count<T: 'static>(world: &World) -> u64 {
    world.query::<(Entity, &T)>().count() as u64
}

/// The lean view's drawable quads: each `ViewSprite` inside the camera's
/// view, by the view extract's own rule, whether its texture registered or
/// not.
fn view_drawable(world: &World) -> u64 {
    let bounds = view::view_bounds(world);
    world
        .query::<(&Position, &ViewSprite)>()
        .filter(|(position, sprite)| view::in_view(bounds, position.0, sprite.half))
        .count() as u64
}

/// The default extract's drawable sprites: each visible `Sprite` with a
/// `Transform` that the extract's cull keeps (`sprite_extract.rs`'s
/// `outside_view`, at `WindowSize` through the camera). A sprite without its
/// asset counts, so a missing registration shows as a shortfall; a sprite
/// drawn with a material is never culled.
fn sprites_drawable(world: &World) -> u64 {
    let assets = world.resource::<AssetRegistry>();
    let camera = world.resource::<CameraState>();
    let window = world.resource::<WindowSize>();
    let (min, max) = camera.visible_world_aabb(window.width as f32, window.height as f32);
    let rows = world.query::<(&Transform, &Sprite, &Visibility, Option<&ParallaxLayer>)>();
    rows.filter(|&(transform, sprite, visibility, parallax)| {
        if !visibility.visible {
            return false;
        }
        let Some(asset) = assets.sprite(sprite.asset_id) else {
            return true;
        };
        if sprite.material_id.is_some() && asset.lit_atlas.is_none() {
            return true;
        }
        let position = parallax.map_or(transform.position, |layer| {
            parallax_world_position(transform.position, layer.scroll_factor, camera.position)
        });
        let size = Vec2::new(
            asset.width as f32 * transform.scale.x,
            asset.height as f32 * transform.scale.y,
        );
        let (lo, hi) = if transform.rotation == 0.0 {
            (position.min(position + size), position.max(position + size))
        } else {
            let centre = position + size * 0.5;
            let half = Vec2::splat(size.abs().element_sum() * 0.5);
            (centre - half, centre + half)
        };
        !(hi.cmplt(min) | lo.cmpgt(max)).any()
    })
    .count() as u64
}

fn gpu_drawable(world: &World) -> u64 {
    sprites_drawable(world) + u64::from(gpu::visible_tiles(world))
}

/// Steps the warm-up, then counts the window a frame at a time, asserting
/// each frame's extracted instances against `drawable`. The checks run
/// between counted frames, so their allocations stay out of the reading.
fn measure(harness: &mut Harness, warmup: u32, drawable: fn(&World) -> u64) -> CounterGuard {
    measure_checking(harness, warmup, drawable, |_, _| {})
}

/// [`measure`], calling `check` with the World and the window frame's index
/// after each frame.
fn measure_checking(
    harness: &mut Harness,
    warmup: u32,
    drawable: fn(&World) -> u64,
    mut check: impl FnMut(&World, u32),
) -> CounterGuard {
    let mut total = CounterGuard::measure(harness, warmup, 0);
    for frame in 0..WINDOW {
        let one = CounterGuard::measure(harness, 0, 1);
        let expected = drawable(harness.world());
        assert_eq!(
            one.max_sprite_instances, expected,
            "window frame {frame}: the extract drew {} instances of {expected} drawable",
            one.max_sprite_instances
        );
        check(harness.world(), frame);
        total.allocations += one.allocations;
        total.allocated_bytes += one.allocated_bytes;
        total.archetype_moves += one.archetype_moves;
        total.spawned += one.spawned;
        total.despawned += one.despawned;
        total.events_sent += one.events_sent;
        total.max_sprite_batches = total.max_sprite_batches.max(one.max_sprite_batches);
        total.max_sprite_instances = total.max_sprite_instances.max(one.max_sprite_instances);
    }
    total
}

/// One guard: `row` at `bench`'s `preset` and `scale`, its populations
/// checked by `populations` before any frame.
fn guard(
    row: &str,
    (bench, preset, scale): (&str, &str, Option<&str>),
    populations: fn(&World, &BenchConfig),
    drawable: fn(&World) -> u64,
) {
    let bench = knobs::select(BENCHES, Some(bench)).expect("a bench");
    let cfg = knobs::resolve(bench, Some(preset), scale, None).expect("a configuration");
    assert_eq!(cfg.row(), row, "the configuration measures another row");
    let mut harness = harness(&cfg);
    populations(harness.world(), &cfg);
    let reading = measure(&mut harness, cfg.bench.warmup, drawable);
    assert!(
        reading.max_sprite_instances > 0 || cfg.bench.name == "churn",
        "{row}: the guard drew nothing"
    );
    pin(&reading, harness.world(), row);
}

/// The guards' end-state pins (kit perf pass): a line a row, `<row> <16
/// hex>`, sorted, each core's `save::state_digest` of the row's World after
/// its window, so a change that moves a registered value at a guard's
/// counts names the row while its counters may hold. `TUNGSTEN_KIT_DIGESTS`,
/// the recipe pins' variable: unset checks, `write` rewrites the row's line,
/// `off` skips; `TUNGSTEN_GUARDS_WRITE` never touches the file.
const STATE_PINS: &str = "src/tests/guards/digests.txt";

/// The command a moved or missing state pin's message gives.
const STATE_REWRITE: &str =
    "TUNGSTEN_KIT_DIGESTS=write cargo test -p example-02-bench --locked guards_";

/// `row`'s end state in `world`, then its counter pin. The state comes
/// first, so a moved state stops a counter rewrite under
/// `TUNGSTEN_GUARDS_WRITE`: a change meant to move both rewrites the state
/// line first.
fn pin(reading: &CounterGuard, world: &World, row: &str) {
    state_pin(world, row);
    reading.check(manifest_path(&format!("src/tests/guards/{row}.json")));
}

/// Checks `world`'s state digest against `row`'s line of [`STATE_PINS`], or
/// rewrites the line under `TUNGSTEN_KIT_DIGESTS=write`. Pins are Linux's,
/// as the counter pins are: elsewhere the digest is printed.
fn state_pin(world: &World, row: &str) {
    let write = match std::env::var("TUNGSTEN_KIT_DIGESTS")
        .unwrap_or_default()
        .as_str()
    {
        "off" => return,
        "" => false,
        "write" => true,
        other => panic!("TUNGSTEN_KIT_DIGESTS={other}: unset, `write` or `off`"),
    };
    let now = state_digest(world).unwrap_or_else(|err| panic!("{row}: state unread: {err}"));
    if !cfg!(target_os = "linux") {
        println!("state pin {row}: {now:016x}, not compared off Linux");
        return;
    }
    if write {
        write_state_pin(row, now);
        return;
    }
    let text = std::fs::read_to_string(manifest_path(STATE_PINS))
        .unwrap_or_else(|err| panic!("{STATE_PINS}: {err}; write it with `{STATE_REWRITE}`"));
    match parse_state_pins(&text).get(row) {
        Some(&pinned) if pinned == now => {}
        Some(&pinned) => panic!(
            "state pin moved: {row} {pinned:016x} -> {now:016x}\n\
             a registered value differs at the guard's window end. If the change means \
             it, rewrite the line with `{STATE_REWRITE}` and give the reason with the \
             moved rows, which are the file's `git diff`"
        ),
        None => panic!("state pin missing: {row}\nwrite it with `{STATE_REWRITE}`"),
    }
}

/// The state pins in `text`, by row.
fn parse_state_pins(text: &str) -> BTreeMap<String, u64> {
    text.lines()
        .map(|line| {
            let pin = line
                .split_once(' ')
                .filter(|(_, hex)| hex.len() == 16)
                .and_then(|(row, hex)| Some((row, u64::from_str_radix(hex, 16).ok()?)));
            let Some((row, digest)) = pin else {
                panic!(
                    "{STATE_PINS}: `{line}` is not `<row> <16 hex>`; `git show \
                     HEAD:examples/02_bench/{STATE_PINS}` has the file whole"
                );
            };
            (row.to_owned(), digest)
        })
        .collect()
}

/// The state pins' text for `pins`: a line a row, sorted.
fn state_pins_text(pins: &BTreeMap<String, u64>) -> String {
    let mut text = String::new();
    for (row, digest) in pins {
        let _ = writeln!(text, "{row} {digest:016x}");
    }
    text
}

/// Rewrites `row`'s line, the file locked from its read to its write:
/// `cargo test` runs the guards on one process's threads and nextest in
/// many processes, and each must leave whole lines.
fn write_state_pin(row: &str, now: u64) {
    let path = manifest_path(STATE_PINS);
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
    file.lock().expect("the state pins lock");
    let mut text = String::new();
    file.read_to_string(&mut text).expect("the state pins read");
    let mut pins = parse_state_pins(&text);
    pins.insert(row.to_owned(), now);
    let next = state_pins_text(&pins);
    if next != text {
        file.seek(SeekFrom::Start(0))
            .and_then(|_| file.write_all(next.as_bytes()))
            .and_then(|()| file.set_len(next.len() as u64))
            .and_then(|()| file.flush())
            .expect("the state pins write");
    }
    // The lock ends with the file.
}

/// The state pins and the counter pins name the same rows, a line a row.
#[test]
fn state_pins_name_the_guarded_rows() {
    // A rewrite is under way on the other threads: the next run reads it.
    if std::env::var("TUNGSTEN_KIT_DIGESTS").is_ok_and(|mode| mode == "write") {
        return;
    }
    let text = std::fs::read_to_string(manifest_path(STATE_PINS)).expect("the state pins");
    let pins = parse_state_pins(&text);
    assert_eq!(text, state_pins_text(&pins), "a line a row, sorted");
    let folder = manifest_path("src/tests/guards");
    let counted: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|err| panic!("{}: {err}", folder.display()))
        .map(|entry| entry.expect("a folder entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let row = path.file_stem().expect("a file's stem").to_string_lossy();
            row.into_owned()
        })
        .collect();
    let stale: Vec<&String> = pins.keys().filter(|row| !counted.contains(row)).collect();
    assert!(
        stale.is_empty(),
        "state lines of rows with no counter pin, to delete from {STATE_PINS}: {stale:?}"
    );
    let missing: Vec<&String> = counted
        .iter()
        .filter(|row| !pins.contains_key(*row))
        .collect();
    assert!(
        missing.is_empty(),
        "counter pins with no state line, to write with `{STATE_REWRITE}`: {missing:?}"
    );
}

/// The state pin reads what it should: the `sim` guard's World reads one
/// digest twice, another once one holder's stat moves by the least step,
/// and the first again once the stat is put back.
#[test]
fn state_pin_moves_with_one_stat() {
    use tungsten::kit::Stats;
    let bench = knobs::select(BENCHES, Some("sim")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    let mut harness = harness(&cfg);
    assert_eq!(harness.step(3), 3, "three frames");
    let world = harness.world_mut();
    let first = state_digest(world).expect("a digest");
    assert_eq!(
        state_digest(world).expect("a digest"),
        first,
        "one World, one digest"
    );
    let (holder, food) = world
        .query::<(Entity, &Stats)>()
        .find_map(|(entity, stats)| Some((entity, stats.base("food")?)))
        .expect("a holder of food");
    let set = |world: &mut World, value: f32| {
        world
            .get_mut::<Stats>(holder)
            .expect("its stats")
            .set_base("food", value);
    };
    set(world, food.next_up());
    assert_ne!(
        state_digest(world).expect("a digest"),
        first,
        "one stat an ulp apart"
    );
    set(world, food);
    assert_eq!(
        state_digest(world).expect("a digest"),
        first,
        "the stat put back"
    );
}

fn knob(cfg: &BenchConfig, name: &str) -> u64 {
    cfg.int(name) as u64
}

#[test]
fn guards_physics() {
    guard(
        "physics",
        ("physics", "min", None),
        |world, cfg| assert_eq!(count::<Ball>(world), knob(cfg, "balls"), "balls"),
        view_drawable,
    );
}

#[test]
fn guards_physics_sparse() {
    guard(
        "physics-sparse",
        ("physics", "sparse-min", None),
        |world, cfg| assert_eq!(count::<Ball>(world), knob(cfg, "bodies"), "bodies"),
        view_drawable,
    );
}

#[test]
fn guards_ecs() {
    guard(
        "ecs",
        ("ecs", "min", None),
        |world, cfg| {
            let entities = knob(cfg, "entities");
            assert_eq!(u64::from(world.entity_count()), entities, "entities");
            assert!(count::<ViewSprite>(world) > 0, "sampled view sprites");
        },
        view_drawable,
    );
}

#[test]
fn guards_churn() {
    guard(
        "churn",
        ("churn", "min", None),
        |world, cfg| assert_eq!(count::<Life>(world), knob(cfg, "population"), "population"),
        view_drawable,
    );
}

#[test]
fn guards_particles() {
    guard(
        "particles",
        ("particles", "min", None),
        |world, cfg| {
            assert_eq!(
                count::<ParticleEmitter>(world),
                knob(cfg, "emitters"),
                "emitters"
            );
            assert_eq!(
                count::<AnimationState>(world),
                knob(cfg, "animated"),
                "animated"
            );
        },
        sprites_drawable,
    );
}

/// `gpu`'s populations: the sprite field and glow, the point lights beside
/// the directional one, and the tilemap when it has layers.
fn gpu_populations(world: &World, cfg: &BenchConfig) {
    let sprites = knob(cfg, "sprites") + knob(cfg, "glow");
    assert_eq!(count::<Sprite>(world), sprites, "field and glow sprites");
    assert_eq!(count::<Light>(world), knob(cfg, "lights") + 1, "lights");
    let maps = u64::from(knob(cfg, "tile_layers") > 0);
    assert_eq!(count::<TilemapInstance>(world), maps, "tilemaps");
}

#[test]
fn guards_gpu() {
    guard("gpu", ("gpu", "min", None), gpu_populations, gpu_drawable);
}

/// `gpu` at `cones` (8.1's third plan), its scaled knobs at 0.05: the
/// moving lights cones, every one of them turning, before the pin.
#[test]
fn guards_gpu_cones() {
    guard(
        "gpu-cones",
        ("gpu", "cones", Some("0.05")),
        |world, cfg| {
            gpu_populations(world, cfg);
            let cones = world
                .query::<&Light>()
                .filter(|light| matches!(light.kind, tungsten::core::LightKind::Cone { .. }))
                .count() as u64;
            assert_eq!(cones, knob(cfg, "lights"), "every moving light a cone");
        },
        gpu_drawable,
    );
}

#[test]
fn guards_gpu_throughput() {
    guard(
        "gpu-throughput",
        ("gpu", "throughput", Some("0.01")),
        gpu_populations,
        gpu_drawable,
    );
}

/// 7.14's control for the default extract (`docs/perf/benchmarks.md`, the
/// `gpu` section): `gpu-throughput`'s scene, 400,000 sprites in one batch,
/// stepped headless, so no GPU pass shares memory with the extract. It
/// prints the extract's p50, p95 and lowest reading over 300 warmed frames,
/// and checks on the frame before the window and the one after it that the
/// extract drew every sprite. A timing, so no default run takes it: release,
/// alone on a quiet machine, a reading the median of five runs' p50s.
#[test]
#[ignore = "a timing: release, alone on a quiet machine"]
fn the_extract_headless() {
    const WARMUP: u32 = 60;
    const FRAMES: usize = 300;
    let bench = knobs::select(BENCHES, Some("gpu")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("throughput"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "gpu-throughput",
        "the configuration measures another row"
    );
    let sprites = knob(&cfg, "sprites");
    let mut harness = harness(&cfg);
    gpu_populations(harness.world(), &cfg);
    let draws_every_sprite = |harness: &mut Harness, frame: &str| {
        let one = CounterGuard::measure(harness, 0, 1);
        assert_eq!(
            (one.max_sprite_instances, gpu_drawable(harness.world())),
            (sprites, sprites),
            "the frame {frame} the window: instances extracted and sprites drawable"
        );
    };
    assert_eq!(harness.step(WARMUP - 1), WARMUP - 1, "the warm-up");
    draws_every_sprite(&mut harness, "before");
    let mut samples = Vec::with_capacity(FRAMES);
    for _ in 0..FRAMES {
        assert_eq!(harness.step(1), 1, "the run ended in its window");
        samples.push(harness.world().resource::<FrameTimings>().extract_ms);
    }
    draws_every_sprite(&mut harness, "after");
    samples.sort_by(f32::total_cmp);
    eprintln!(
        "the_extract_headless: {sprites} sprites, extract p50 {:.3} ms, p95 {:.3}, lowest {:.3} \
         over {FRAMES} frames",
        samples[FRAMES / 2],
        samples[FRAMES * 95 / 100],
        samples[0]
    );
}

/// `terrain`'s drawable instances: the bodies in view and the art layer's
/// visible tiles.
/// The lean view's drawable quads and the visible tiles of the map's art
/// layer.
fn tiled_drawable(world: &World) -> u64 {
    view_drawable(world) + u64::from(gpu::visible_tiles(world))
}

/// The last frame's edits, refills and chunks traced.
fn terrain_edits(world: &World) -> (u64, u64, u64) {
    let counts = &world.resource::<BenchCounters<TerrainCounts>>().counts;
    (
        u64::from(counts.edits),
        u64::from(counts.refills),
        u64::from(counts.traced),
    )
}

#[test]
fn guards_terrain() {
    let bench = knobs::select(BENCHES, Some("terrain")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "terrain",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let world = harness.world();
    assert_eq!(
        count::<terrain::Body>(world),
        knob(&cfg, "bodies"),
        "bodies"
    );
    assert_eq!(
        count::<terrain::Sensor>(world),
        knob(&cfg, "sensors"),
        "sensors"
    );
    assert_eq!(count::<TilemapInstance>(world), 1, "the map");
    // Past the first refills, the warm-up's last frame and the window's
    // break and refill `edits` cells each and trace at most the 8 × `edits`
    // chunks around them.
    CounterGuard::measure(&mut harness, cfg.bench.warmup, 0);
    let edits = knob(&cfg, "edits");
    let check = |(broken, refilled, traced): (u64, u64, u64), when: &str| {
        assert_eq!((broken, refilled), (edits, edits), "{when}: edits");
        assert!(
            traced > 0 && traced <= 8 * edits,
            "{when}: {traced} chunks traced"
        );
    };
    check(terrain_edits(harness.world()), "warm-up");
    let reading = measure(&mut harness, 0, tiled_drawable);
    check(terrain_edits(harness.world()), "window");
    assert!(
        reading.max_sprite_instances > 0,
        "terrain: the guard drew nothing"
    );
    pin(&reading, harness.world(), "terrain");
}

/// One `piles` guard: `row` at `preset`, its bodies, paddles and map counted
/// first, and `frame` checking each window frame's counters before the pin.
fn guard_piles(row: &str, preset: &str, paddles: u64, frame: fn(&PileCounts, u32)) {
    let bench = knobs::select(BENCHES, Some("piles")).expect("a bench");
    let cfg = knobs::resolve(bench, Some(preset), None, None).expect("a configuration");
    assert_eq!(cfg.row(), row, "the configuration measures another row");
    let mut harness = harness(&cfg);
    let world = harness.world();
    assert_eq!(count::<piles::Body>(world), knob(&cfg, "bodies"), "bodies");
    assert_eq!(count::<piles::Paddle>(world), paddles, "the paddle");
    assert_eq!(count::<TilemapInstance>(world), 1, "the map");
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, at| {
            frame(&world.resource::<BenchCounters<PileCounts>>().counts, at);
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "{row}: the guard drew nothing"
    );
    pin(&reading, harness.world(), row);
}

#[test]
fn guards_friction() {
    // Stirred by the paddle, nothing sleeps and nothing leaves the bin.
    guard_piles("friction", "friction-min", 1, |counts, at| {
        assert_eq!(
            (counts.sleeping, counts.escaped),
            (0, 0),
            "window frame {at}: sleeping and escaped"
        );
        assert!(counts.spinning > 0, "window frame {at}: no circle spins");
    });
}

#[test]
fn guards_slopes() {
    // The stream returns at least 60 bodies a second to the band, and no
    // body's centre is inside a slope cell's polygon.
    guard_piles("slopes", "slopes-min", 0, |counts, at| {
        assert_eq!(counts.inside, 0, "window frame {at}: inside a slope");
        assert!(
            counts.recycled >= 60,
            "window frame {at}: {} returned over the last 60 frames",
            counts.recycled
        );
    });
}

#[test]
fn guards_blast() {
    // The pile sleeps through the warm-up, the window's first blast wakes
    // it whole, and nothing leaves the bin.
    let bench = knobs::select(BENCHES, Some("blast")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "blast", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let world = harness.world();
    assert_eq!(count::<blast::Body>(world), knob(&cfg, "bodies"), "bodies");
    assert_eq!(count::<TilemapInstance>(world), 1, "the map");
    let first = blast::FIRST;
    let period = knob(&cfg, "period") as u32;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        move |world, at| {
            let counts = &world.resource::<BenchCounters<BlastCounts>>().counts;
            assert_eq!(counts.escaped, 0, "window frame {at}: escaped");
            if at < first {
                assert_eq!(
                    (counts.awake, counts.events),
                    (0, 0),
                    "window frame {at}: the pile is not asleep before its first blast"
                );
            } else {
                assert_eq!(
                    counts.blasts,
                    u32::from((at - first).is_multiple_of(period)),
                    "window frame {at}: blasts"
                );
            }
            if at == first {
                assert_eq!(
                    counts.sleeping, 0,
                    "window frame {at}: the blast left sleepers"
                );
                assert!(
                    counts.pushed > 0,
                    "window frame {at}: the blast met no body"
                );
                assert!(counts.events > 0, "window frame {at}: no collision event");
            }
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "blast: the guard drew nothing"
    );
    pin(&reading, harness.world(), "blast");
}

#[test]
fn guards_saves() {
    guard(
        "saves",
        ("saves", "min", None),
        |world, cfg| {
            let records = knob(cfg, "objects") + 1 + knob(cfg, "spawns");
            assert_eq!(
                count::<tungsten::core::save::Saved>(world),
                records,
                "records"
            );
            assert!(
                world.has_resource::<BenchCounters<SaveCounts>>(),
                "the counters"
            );
        },
        view_drawable,
    );
}

/// `rooms` at `min` (redo 7.12): the room's bodies and map spawned, then
/// each window frame's patch spawning `moves` bodies again and writing
/// `paints` cells in place, before the pin.
#[test]
fn guards_rooms() {
    let bench = knobs::select(BENCHES, Some("rooms")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "rooms", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let world = harness.world();
    assert_eq!(
        count::<tungsten::core::RigidBody>(world),
        knob(&cfg, "bodies"),
        "bodies"
    );
    assert_eq!(count::<TilemapInstance>(world), 1, "the room's map");
    let (moves, paints) = (knob(&cfg, "moves"), knob(&cfg, "paints"));
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, at| {
            let counts = &world.resource::<BenchCounters<RoomCounts>>().counts;
            assert_eq!(
                (counts.moved, counts.painted),
                (moves, paints),
                "window frame {at}: bodies spawned again and cells written"
            );
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "rooms: the guard drew nothing"
    );
    pin(&reading, harness.world(), "rooms");
}

/// `generate` at `min` (redo 7.12, P7-16): the template and the generator
/// registered, then each window frame's run of `rooms` rooms, each with
/// `objects` circles, spawned after the last run's `rooms` rooms removed,
/// before the pin.
#[test]
fn guards_generate() {
    let bench = knobs::select(BENCHES, Some("generate")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "generate",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let world = harness.world();
    let rooms: Vec<&str> = world
        .resource::<tungsten::core::RoomRegistry>()
        .ids()
        .collect();
    assert_eq!(rooms, [generate::TEMPLATE], "the template alone");
    let generators: Vec<&str> = world
        .resource::<tungsten::core::RoomGenerators>()
        .ids()
        .collect();
    assert_eq!(generators, [generate::GENERATOR]);
    let (rooms, objects) = (knob(&cfg, "rooms"), knob(&cfg, "objects"));
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, at| {
            let counts = &world.resource::<BenchCounters<GenerateCounts>>().counts;
            assert_eq!(
                (counts.rooms, counts.spawned, counts.removed),
                (rooms, rooms * (objects + 1), rooms),
                "window frame {at}: rooms generated, entities spawned, rooms removed"
            );
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "generate: the guard drew nothing"
    );
    pin(&reading, harness.world(), "generate");
}

/// After the guard's frames, the registries hold the template and the live
/// run's rooms alone, and the save state loads only the live run's areas
/// and keeps none: a removal leaving a run behind is P7-16's leak, which a
/// prefix's next run would meet as `Taken`.
#[test]
fn the_generate_row_keeps_only_the_live_runs_rooms_and_areas() {
    use tungsten::core::save::{SaveId, SaveState};
    let bench = knobs::select(BENCHES, Some("generate")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    let mut harness = harness(&cfg);
    harness.step(cfg.bench.warmup + WINDOW);
    let world = harness.world();
    let live = world.resource::<GenerateState>().live.clone();
    let rooms = knob(&cfg, "rooms") as usize;
    assert_eq!(live.len(), rooms, "the live run");
    let prefix = live[0].split_once("_r").map(|(prefix, _)| prefix).unwrap();
    let other = generate::PREFIXES
        .into_iter()
        .find(|&each| each != prefix)
        .unwrap();
    let mut expected: Vec<String> = live.clone();
    expected.push(generate::TEMPLATE.to_owned());
    expected.sort();
    let held: Vec<String> = world
        .resource::<tungsten::core::RoomRegistry>()
        .ids()
        .map(str::to_owned)
        .collect();
    assert_eq!(held, expected, "the template and the live run's rooms");
    let mut maps: Vec<String> = world
        .resource::<tungsten::core::TilemapRegistry>()
        .ids()
        .map(str::to_owned)
        .collect();
    maps.sort();
    assert_eq!(maps, expected, "their maps alone");
    let saves = world.resource::<SaveState>();
    for room in &live {
        assert!(saves.is_loaded(room), "{room} loaded");
    }
    for at in 0..rooms {
        let gone = format!("{other}_r{at}");
        assert!(
            !saves.is_loaded(&gone) && !saves.is_kept(&gone),
            "{gone}: neither loaded nor kept"
        );
        assert_eq!(
            saves.name_of(SaveId::authored(&format!("{gone}.ball_0"))),
            None,
            "{gone}'s names forgotten"
        );
    }
}

/// `spread` at `min` (redo 7.10b): every receiver tagged and lit, then, each
/// window frame, every one still burning and chemistry's queue under one
/// entry a receiver with nothing dropped.
#[test]
fn guards_spread() {
    let bench = knobs::select(BENCHES, Some("spread")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "spread");
    let mut harness = harness(&cfg);
    let entities = knob(&cfg, "entities");
    let burning = |world: &World| {
        world
            .query::<&tungsten::kit::Effects>()
            .filter(|effects| effects.has(spread::BURNING))
            .count() as u64
    };
    {
        let world = harness.world();
        assert_eq!(count::<tungsten::kit::Tags>(world), entities, "receivers");
        assert_eq!(burning(world), entities, "every one lit");
        assert!(
            world.has_resource::<BenchCounters<SpreadCounts>>(),
            "the counters"
        );
    }
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                burning(world),
                entities,
                "window frame {frame}: the field stays lit"
            );
            let chemistry = world.resource::<tungsten::kit::Chemistry>();
            assert!(
                chemistry.pending() as u64 <= entities,
                "window frame {frame}"
            );
            assert_eq!(chemistry.dropped(), 0, "window frame {frame}");
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "spread: the guard drew nothing"
    );
    pin(&reading, harness.world(), "spread");
}

/// `story` at `min` (8.1's first plan): the walkers, interactables and
/// holders spawned, then, each window frame, every walker focused and the
/// barks within their cap; by the window's end the walkers have barked,
/// talked and completed stages.
#[test]
fn guards_story() {
    use tungsten::kit::{Barks, Counters, Interactable, Interactor, Quests};
    let bench = knobs::select(BENCHES, Some("story")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "story");
    let mut harness = harness(&cfg);
    let walkers = knob(&cfg, "walkers");
    {
        let world = harness.world();
        assert_eq!(count::<Interactor>(world), walkers, "walkers");
        assert_eq!(count::<Interactable>(world), knob(&cfg, "npcs"), "npcs");
        assert_eq!(count::<Quests>(world), knob(&cfg, "holders"), "holders");
        assert!(
            world.has_resource::<BenchCounters<StoryCounts>>(),
            "the counters"
        );
    }
    let barks = |world: &World| world.get_resource::<Barks>().map_or(0, Barks::len);
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                story::focused(world) as u64,
                walkers,
                "window frame {frame}: every walker focused"
            );
            assert!(barks(world) <= 64, "window frame {frame}");
        },
    );
    let world = harness.world();
    assert!(barks(world) > 0, "the walkers barked");
    assert!(
        world.resource::<Counters>().get(story::TALKS) > 0,
        "the walkers talked"
    );
    assert!(story::stages(world) > 0, "stages completed");
    assert!(
        reading.max_sprite_instances > 0,
        "story: the guard drew nothing"
    );
    pin(&reading, harness.world(), "story");
}

/// `items` at `min` (8.1's second plan): the holders wearing every slot,
/// the ground and the counters; each window frame every slot still worn,
/// every unit on the ground or in a collector's bag, and as many labels as
/// ground items left; by the window's end swaps and units taken.
#[test]
fn guards_items() {
    use tungsten::kit::GroundItem;
    let bench = knobs::select(BENCHES, Some("items")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "items");
    let mut harness = harness(&cfg);
    let slots = knob(&cfg, "holders") as usize * 4;
    let ground = knob(&cfg, "ground");
    {
        let world = harness.world();
        assert_eq!(items::worn(world), slots, "every slot worn");
        assert_eq!(count::<GroundItem>(world), ground, "the ground");
        assert!(
            world.has_resource::<BenchCounters<ItemsCounts>>(),
            "the counters"
        );
    }
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                items::worn(world),
                slots,
                "window frame {frame}: every slot worn"
            );
            assert_eq!(
                count::<GroundItem>(world) + u64::from(items::held(world)),
                ground,
                "window frame {frame}: every unit on the ground or in a bag"
            );
            // One taken this frame draws no label and is gone by here.
            assert_eq!(
                items::labels(world) as u64,
                count::<GroundItem>(world),
                "window frame {frame}: every ground item left labelled"
            );
        },
    );
    let world = harness.world();
    assert!(items::swaps(world) > 0, "the holders swapped");
    assert!(items::taken(world) > 0, "the collectors took");
    assert!(
        reading.max_sprite_instances > 0,
        "items: the guard drew nothing"
    );
    pin(&reading, harness.world(), "items");
}

/// `boot` at `min` (redo 7.9): the row's assets written as it writes them,
/// the root manifest merged with theirs and run through the load plan with
/// no renderer (`LoadPlan::run_headless`), once as a warm-up and once
/// counted, the plan and the load's work asserted first. Its reading is the
/// load's: no frame steps.
#[test]
fn guards_boot() {
    let bench = knobs::select(BENCHES, Some("boot")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "boot");
    let generated = boot::write_assets(&cfg).expect("the row's assets write");
    let manifest = boot::merged_manifest(&generated).expect("the row's manifests load");
    let counts = boot::BootCounts::new(&cfg, manifest.clone());
    assert_eq!(
        (counts.sprites, counts.frames, counts.sounds),
        (
            knob(&cfg, "sprites"),
            knob(&cfg, "sheets") * 8,
            knob(&cfg, "sounds")
        )
    );
    // The warm-up: one load first, so the process's one-time setups, which
    // another test may already have paid, stay out of the reading.
    let mut warm = tungsten::App::new(Config::default()).expect("an app");
    tungsten::asset_loader::LoadPlan::new(manifest.clone(), warm.world_mut())
        .run_headless(warm.world_mut())
        .expect("the plan runs headless");
    let mut app = tungsten::App::new(Config::default()).expect("an app");
    let world = app.world_mut();
    let plan = tungsten::asset_loader::LoadPlan::new(manifest, world);
    assert_eq!(plan.units().len() as u64, counts.units, "the plan's units");
    let world_before = world.counters();
    let before = allocations();
    let manifest = plan.run_headless(world).expect("the plan runs headless");
    let after = allocations();
    let world_after = world.counters();
    // Every sound the merged manifests name loaded, and no sprite packed.
    let sounds = world.resource::<tungsten::core::assets::SoundRegistry>();
    for id in manifest.sounds.keys() {
        assert!(sounds.get_by_id(id).is_some(), "sound {id}");
    }
    assert!(
        world
            .resource::<AssetRegistry>()
            .get_sprite("boot_sprite_0")
            .is_none(),
        "a headless load packs nothing"
    );
    // The bytes are not pinned: the manifest canonicalizes each file's path,
    // so the paths the plan keeps carry the checkout's root, and the bytes
    // move with its length (CI's root, 6 bytes longer, read 1,254 more).
    let reading = CounterGuard {
        allocations: after.count - before.count,
        allocated_bytes: 0,
        archetype_moves: world_after.archetype_moves - world_before.archetype_moves,
        spawned: world_after.spawned - world_before.spawned,
        despawned: world_after.despawned - world_before.despawned,
        events_sent: world_after.events_sent - world_before.events_sent,
        max_sprite_batches: 0,
        max_sprite_instances: 0,
    };
    pin(&reading, world, "boot");
}

/// `areas` at `min` (8.1's third plan): the two rooms registered, the
/// first entered at the first frame, then each window frame the residents
/// all accounted for, live or as rows, and a change completing within 120
/// frames of the last, sliced by `slice_objects`, so its frames are the
/// same on every machine; by the window's end changes completed, before
/// the pin.
#[test]
fn guards_areas() {
    use tungsten::core::RoomRegistry;
    let bench = knobs::select(BENCHES, Some("areas")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "areas", "the configuration measures another row");
    assert!(knob(&cfg, "slice_objects") > 0, "the guard slices by count");
    let mut harness = harness(&cfg);
    {
        let rooms = harness.world().resource::<RoomRegistry>();
        assert!(
            rooms.room("east").is_some() && rooms.room("west").is_some(),
            "the rooms"
        );
    }
    let residents = knob(&cfg, "residents");
    let changes = |world: &World| world.resource::<Drive>().changes;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                areas::residents(world) as u64,
                residents,
                "window frame {frame}: every resident live or a row"
            );
            assert!(
                world.resource::<Drive>().since_change <= 120,
                "window frame {frame}: a change completes"
            );
        },
    );
    assert!(changes(harness.world()) >= 2, "changes completed");
    assert!(
        reading.max_sprite_instances > 0,
        "areas: the guard drew nothing"
    );
    pin(&reading, harness.world(), "areas");
}

/// `cutscene` at `min` (8.1's third plan): the actors spawned, then each
/// window frame the loop running, played again in the frame it ends; by
/// the window's end a loop completed, before the pin.
#[test]
fn guards_cutscene() {
    let bench = knobs::select(BENCHES, Some("cutscene")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "cutscene",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let actors = knob(&cfg, "actors");
    assert_eq!(count::<ViewSprite>(harness.world()), actors, "actors");
    let steps = actors * 2 + 7;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                cutscene::running_steps(world) as u64,
                steps,
                "window frame {frame}: the loop runs"
            );
        },
    );
    assert!(
        harness.world().resource::<Replay>().loops >= 2,
        "a loop completed and played again"
    );
    assert!(
        reading.max_sprite_instances > 0,
        "cutscene: the guard drew nothing"
    );
    pin(&reading, harness.world(), "cutscene");
}

/// `navigation` at `min` (8.2's first plan): the line breaks across every
/// path at frame 30, in the warm-up, so every navigator has searched again
/// by the window; the queue holds at most the navigators, the movers share
/// one field, and the line is set back and broken again in the window.
#[test]
fn guards_navigation() {
    use tungsten::kit::{AiQueue, AiWork, NavGrids, Navigator};
    let bench = knobs::select(BENCHES, Some("navigation")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "navigation",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let (navigators, movers) = (knob(&cfg, "navigators"), knob(&cfg, "movers"));
    {
        let world = harness.world();
        let flowing = world
            .query::<&Navigator>()
            .filter(|navigator| navigator.is_flowing())
            .count() as u64;
        assert_eq!(count::<navigation::Lap>(world), navigators, "navigators");
        assert_eq!(flowing, movers, "movers");
        assert_eq!(count::<TilemapInstance>(world), 1, "the room");
    }
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, frame| {
            let grids = world.resource::<NavGrids>();
            let queued = world.resource::<AiQueue>().waiting(AiWork::Search);
            assert!(
                queued as u64 <= navigators,
                "window frame {frame}: {queued} queued",
            );
            assert!(
                (1..=8).contains(&grids.fields()),
                "window frame {frame}: {} fields",
                grids.fields()
            );
            let repaths = world.resource::<NavState>().repaths(grids);
            assert!(
                repaths >= navigators,
                "window frame {frame}: {repaths} searches since the break"
            );
        },
    );
    let world = harness.world();
    assert_eq!(
        world.resource::<NavState>().changes,
        3,
        "broken, set back and broken again"
    );
    // The room is never divided: round the broken line, every path ends at
    // its goal.
    assert!(
        world
            .query::<(&Navigator, &navigation::Lap)>()
            .all(|(navigator, _)| navigator.reachable()),
        "every navigator has a way round"
    );
    assert!(
        reading.max_sprite_instances > 0,
        "navigation: the guard drew nothing"
    );
    pin(&reading, harness.world(), "navigation");
}

/// `perception` at `min` (8.2's first plan): the perceivers look at most
/// four times a frame, two a step, every walker's noise is heard and none
/// is dropped, and the pots keep every carpet cell smoky.
#[test]
fn guards_perception() {
    use tungsten::core::Light;
    use tungsten::kit::{Noises, Perception, PerceptionCounts, TileCell, TileStatuses};
    let bench = knobs::select(BENCHES, Some("perception")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "perception",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    {
        let world = harness.world();
        assert_eq!(
            count::<Perception>(world),
            knob(&cfg, "perceivers"),
            "perceivers"
        );
        assert_eq!(count::<Light>(world), knob(&cfg, "lights"), "lights");
        assert_eq!(count::<TilemapInstance>(world), 1, "the room");
    }
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, frame| {
            let counts = &world
                .resource::<BenchCounters<PerceptionBenchCounts>>()
                .counts;
            assert!(
                counts.looks <= 4,
                "window frame {frame}: {} looks",
                counts.looks
            );
            assert_eq!(
                world.resource::<Noises>().dropped(),
                0,
                "window frame {frame}: dropped"
            );
        },
    );
    let world = harness.world();
    let noises = world
        .resource::<BenchCounters<PerceptionBenchCounts>>()
        .counts
        .noises;
    let heard = world.resource::<PerceptionCounts>().heard();
    assert!(noises > 0 && heard >= noises, "heard {heard} of {noises}");
    let statuses = world.resource::<TileStatuses>();
    let rows = perception::carpet_rows(cfg.int("smoke"));
    let top = perception::CARPET_TOP;
    let smoky = (top..top + rows)
        .flat_map(|row| perception::CARPET_COLUMNS.map(move |col| (col, row)))
        .filter(|&(col, row)| {
            let cell = TileCell {
                map: perception::MAP,
                origin: Vec2::ZERO,
                layer: perception::CARPET_LAYER,
                col,
                row,
            };
            statuses.carries(cell, perception::SMOKE)
        })
        .count() as u64;
    assert_eq!(smoky, knob(&cfg, "smoke"), "every carpet cell smoky");
    assert!(
        reading.max_sprite_instances > 0,
        "perception: the guard drew nothing"
    );
    pin(&reading, harness.world(), "perception");
}

/// `minds` at `min` (8.2's second plan): every mind has started a behaviour
/// before the window, 32 choices a step and two steps a frame at most, and
/// no advert's places held past its capacity.
#[test]
fn guards_minds() {
    use tungsten::kit::{Mind, MindCounts, SmartObject};
    let bench = knobs::select(BENCHES, Some("minds")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "minds", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let (minds_count, objects) = (knob(&cfg, "minds"), knob(&cfg, "objects"));
    {
        let world = harness.world();
        assert_eq!(count::<Mind>(world), minds_count, "minds");
        assert_eq!(count::<SmartObject>(world), objects, "objects");
    }
    let mut last: Option<u64> = None;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, frame| {
            let counts = world.resource::<MindCounts>();
            assert!(
                counts.started() >= minds_count,
                "window frame {frame}: {} behaviours started",
                counts.started()
            );
            if let Some(last) = last {
                assert!(
                    counts.choices() - last <= 64,
                    "window frame {frame}: {} choices",
                    counts.choices() - last
                );
            }
            last = Some(counts.choices());
            assert_eq!(minds::over_capacity(world), 0, "window frame {frame}");
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "minds: the guard drew nothing"
    );
    pin(&reading, harness.world(), "minds");
}

/// `squads` at `min` (8.2's second plan): the troopers in their two squads
/// throughout, 32 choices a step and two steps a frame at most, and frame
/// 30's blast, in the warm-up, having taken a held cover place.
#[test]
fn guards_squads() {
    use tungsten::kit::{Mind, MindCounts, Squads};
    let bench = knobs::select(BENCHES, Some("squads")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "squads",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let (units, squads_count) = (knob(&cfg, "units"), knob(&cfg, "squads"));
    assert_eq!(count::<Mind>(harness.world()), units, "units");
    let mut last: Option<u64> = None;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, frame| {
            let boards = world.resource::<Squads>().boards().count() as u64;
            assert_eq!(boards, squads_count, "window frame {frame}: boards");
            let counts = world.resource::<MindCounts>();
            assert!(
                counts.lost() >= 1,
                "window frame {frame}: no cover lost to frame 30's blast"
            );
            if let Some(last) = last {
                assert!(
                    counts.choices() - last <= 64,
                    "window frame {frame}: {} choices",
                    counts.choices() - last
                );
            }
            last = Some(counts.choices());
        },
    );
    assert!(world_blasts(harness.world()) >= 1, "frame 30's blast");
    assert!(
        reading.max_sprite_instances > 0,
        "squads: the guard drew nothing"
    );
    pin(&reading, harness.world(), "squads");
}

fn world_blasts(world: &World) -> u64 {
    world.resource::<squads::SquadsState>().blasts
}

#[test]
fn guards_bullets() {
    use tungsten::kit::{Abilities, Hurtbox};
    let bench = knobs::select(BENCHES, Some("bullets")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "bullets",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let emitters = knob(&cfg, "emitters");
    let bound = bullets::rounds_bound(&cfg);
    {
        let world = harness.world();
        assert_eq!(count::<Abilities>(world), emitters, "emitters");
        assert_eq!(count::<Hurtbox>(world), bullets::TARGETS, "targets");
        assert!(
            world.has_resource::<BenchCounters<BulletsCounts>>(),
            "the counters"
        );
    }
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                count::<Abilities>(world),
                emitters,
                "window frame {frame}: emitters"
            );
            assert_eq!(
                count::<Hurtbox>(world),
                bullets::TARGETS,
                "window frame {frame}: targets"
            );
            let rounds = bullets::rounds(world);
            assert!(
                (bound / 2..=bound).contains(&rounds),
                "window frame {frame}: {rounds} shards alive, not within half of {bound} and {bound}"
            );
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "bullets: the guard drew nothing"
    );
    pin(&reading, harness.world(), "bullets");
}

#[test]
fn guards_volleys() {
    use tungsten::kit::{Abilities, Health, Hurtbox};
    let bench = knobs::select(BENCHES, Some("volleys")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "volleys",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let (casters, targets) = (knob(&cfg, "casters"), knob(&cfg, "targets"));
    let bound = volleys::rounds_bound(&cfg);
    // A cast lands each 0.33 s, 20 frames: the row's `default` strikes every
    // frame, `min`'s two casters at least once an interval.
    let mut since_strike = 0;
    {
        let world = harness.world();
        assert_eq!(count::<Abilities>(world), casters, "casters");
        assert_eq!(count::<Hurtbox>(world), targets, "targets");
        assert!(
            world.has_resource::<BenchCounters<VolleysCounts>>(),
            "the counters"
        );
    }
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                count::<Abilities>(world),
                casters,
                "window frame {frame}: casters"
            );
            assert_eq!(
                count::<Hurtbox>(world),
                targets,
                "window frame {frame}: targets"
            );
            let rounds = volleys::rounds(world);
            assert!(
                rounds <= bound,
                "window frame {frame}: {rounds} rounds alive, past {bound}"
            );
            since_strike = if volleys::struck(world) > 0 {
                0
            } else {
                since_strike + 1
            };
            assert!(
                since_strike < 20,
                "window frame {frame}: no strike in an interval"
            );
        },
    );
    let hurt = harness
        .world()
        .query::<&Health>()
        .filter(|health| health.current() < health.max())
        .count();
    assert!(hurt > 0, "volleys: no target took damage");
    assert!(
        reading.max_sprite_instances > 0,
        "volleys: the guard drew nothing"
    );
    pin(&reading, harness.world(), "volleys");
}

/// `fray` at `min` (8.11): the turrets kept; over the window waves
/// started and the unique's handler called, and at some window frame
/// walkers walking, stopped by a hit, holding threat and their passive
/// lines, and lamps at their walkers' hands: `waves`, `handlers`,
/// `walker`, the hit stop's four, `threat`, `passives_apply` and
/// `point_follow` each at work.
#[test]
fn guards_fray() {
    let bench = knobs::select(BENCHES, Some("fray")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "fray", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let turrets = knob(&cfg, "turrets");
    let mut first: Option<FrayCounts> = None;
    let mut last = FrayCounts::default();
    let mut most = FrayCounts::default();
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            let now = fray::counts(world);
            assert_eq!(now.turrets, turrets, "window frame {frame}: turrets");
            first.get_or_insert(now);
            last = now;
            most.walkers = most.walkers.max(now.walkers);
            most.bolts = most.bolts.max(now.bolts);
            most.walking = most.walking.max(now.walking);
            most.stopped = most.stopped.max(now.stopped);
            most.threat = most.threat.max(now.threat);
            most.followers = most.followers.max(now.followers);
            most.passive = most.passive.max(now.passive);
        },
    );
    let first = first.expect("the window's frames");
    println!(
        "fray at min: at most {} walkers, {} bolts, {} walking, {} stopped, {} with threat, {} with \
         passives, {} lamps following; waves {} -> {}, marks {} -> {}",
        most.walkers,
        most.bolts,
        most.walking,
        most.stopped,
        most.threat,
        most.passive,
        most.followers,
        first.waves,
        last.waves,
        first.marks,
        last.marks
    );
    assert!(last.waves > first.waves, "no wave started in the window");
    assert!(last.marks > first.marks, "no handler call in the window");
    assert!(most.walking > 0, "no walker judged its way");
    assert!(most.stopped > 0, "no walker under a hit stop");
    assert!(most.threat > 0, "no walker holding threat");
    assert!(most.passive > 0, "no walker holding its passive lines");
    assert!(most.followers > 0, "no lamp at its walker's hand");
    assert!(
        reading.max_sprite_instances > 0,
        "fray: the guard drew nothing"
    );
    pin(&reading, harness.world(), "fray");
}

/// `surround` at `min` (8.14's first plan): the 24 attackers holding 24 of
/// the target's 48 slots from their first steer, every frame steering, as
/// the slots move with the target round its orbit.
#[test]
fn guards_surround() {
    use tungsten::kit::{CrowdCounts, Pattern};
    let bench = knobs::select(BENCHES, Some("surround")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "surround",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let attackers = knob(&cfg, "attackers");
    {
        let world = harness.world();
        assert_eq!(count::<Pattern>(world), attackers, "attackers");
        assert!(
            world.has_resource::<BenchCounters<SurroundCounts>>(),
            "the counters"
        );
    }
    let held = attackers.min(surround::slots());
    let mut last: Option<u64> = None;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, frame| {
            assert_eq!(
                count::<Pattern>(world),
                attackers,
                "window frame {frame}: attackers"
            );
            let counts = world.resource::<CrowdCounts>();
            assert_eq!(counts.slotted(), held, "window frame {frame}: slots held");
            if let Some(last) = last {
                assert!(
                    counts.steered() > last,
                    "window frame {frame}: no attacker moved"
                );
            }
            last = Some(counts.steered());
        },
    );
    assert!(
        reading.max_sprite_instances > 0,
        "surround: the guard drew nothing"
    );
    pin(&reading, harness.world(), "surround");
}

/// `crowd` at `min` (8.14's first plan): the 60 agents kept and some far,
/// every frame, with the camera on the gate; an agent crossed by the
/// window's first frame, another after it and none of its frames more than
/// the row's 120 steps from the last crossing.
#[test]
fn guards_crowd() {
    use tungsten::kit::{CrowdCounts, Pattern};
    let bench = knobs::select(BENCHES, Some("crowd")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "crowd", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let agents = knob(&cfg, "agents");
    {
        let world = harness.world();
        assert_eq!(count::<Pattern>(world), agents, "agents");
        assert!(
            world.has_resource::<BenchCounters<CrowdBenchCounts>>(),
            "the counters"
        );
    }
    let mut most = 0;
    let mut warmed: Option<u64> = None;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, frame| {
            assert_eq!(
                count::<Pattern>(world),
                agents,
                "window frame {frame}: agents"
            );
            assert!(
                world.resource::<CrowdCounts>().far() >= 1,
                "window frame {frame}: no agent far"
            );
            let state = world.resource::<CrowdState>();
            warmed.get_or_insert(state.crossed);
            most = most.max(state.stalled);
        },
    );
    let warmed = warmed.expect("a window frame");
    let state = harness.world().resource::<CrowdState>();
    println!(
        "crowd at min: {warmed} crossed by the window's first frame, {} by its last, at most {most} steps without one",
        state.crossed
    );
    assert!(warmed > 0, "no agent crossed by the window's first frame");
    assert!(
        state.crossed > warmed,
        "no agent crossed after the window's first frame"
    );
    assert!(most <= 120, "{most} steps without a crossing");
    assert!(
        reading.max_sprite_instances > 0,
        "crowd: the guard drew nothing"
    );
    pin(&reading, harness.world(), "crowd");
}

/// `crowd`'s `stalled` guard reads a jam: at `min` with the gate shut, no
/// agent crosses and `stalled` passes the row's 120 within 200 frames.
#[test]
fn the_crowd_row_stalls_with_its_gate_shut() {
    let bench = knobs::select(BENCHES, Some("crowd")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, Some("gate=0")).expect("a configuration");
    let mut harness = harness(&cfg);
    let mut passed = None;
    for frame in 1..=200 {
        assert_eq!(harness.step(1), 1, "frame {frame} ran");
        if harness.world().resource::<CrowdState>().stalled > 120 {
            passed = Some(frame);
            break;
        }
    }
    let state = harness.world().resource::<CrowdState>();
    assert_eq!(state.crossed, 0, "an agent crossed a shut wall");
    assert!(
        passed.is_some(),
        "stalled read {} after 200 frames",
        state.stalled
    );
}

/// `encounters` at `min` (redo 8.14's second plan): the 60 villagers kept
/// every frame; a meeting started and a theft witnessed by another than
/// its victim by the window's first frame, more of each after it, and none
/// of its frames more than the row's 120 steps from the last start or 240
/// from the last witnessed theft.
#[test]
fn guards_encounters() {
    let bench = knobs::select(BENCHES, Some("encounters")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "encounters",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let villagers = knob(&cfg, "villagers");
    {
        let world = harness.world();
        assert_eq!(count::<Villager>(world), villagers, "villagers");
        assert!(
            world.has_resource::<BenchCounters<EncountersCounts>>(),
            "the counters"
        );
    }
    let (mut quiet, mut unseen) = (0, 0);
    let mut warmed: Option<(u64, u64)> = None;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        tiled_drawable,
        |world, frame| {
            assert_eq!(
                count::<Villager>(world),
                villagers,
                "window frame {frame}: villagers"
            );
            let state = world.resource::<EncountersState>();
            warmed.get_or_insert((state.meetings, state.witnessed));
            quiet = quiet.max(state.quiet);
            unseen = unseen.max(state.unseen);
        },
    );
    let (meetings, witnessed) = warmed.expect("a window frame");
    let state = harness.world().resource::<EncountersState>();
    println!(
        "encounters at min: {meetings} meetings and {witnessed} thefts witnessed by the window's first frame, {} and {} by its last, at most {quiet} steps quiet and {unseen} unseen",
        state.meetings, state.witnessed
    );
    assert!(
        meetings > 0,
        "no meeting started by the window's first frame"
    );
    assert!(
        witnessed > 0,
        "no theft witnessed by the window's first frame"
    );
    assert!(
        state.meetings > meetings,
        "no meeting started after the window's first frame"
    );
    assert!(
        state.witnessed > witnessed,
        "no theft witnessed after the window's first frame"
    );
    assert!(quiet <= 120, "{quiet} steps without a meeting started");
    assert!(unseen <= 240, "{unseen} steps without a theft witnessed");
    assert!(
        reading.max_sprite_instances > 0,
        "encounters: the guard drew nothing"
    );
    pin(&reading, harness.world(), "encounters");
}

/// `encounters`' `unseen` guard reads a square without thefts: at `min`
/// with `thefts=0`, none is witnessed and `unseen` passes the row's 240
/// within 300 frames.
#[test]
fn the_encounters_row_goes_unseen_without_thefts() {
    let bench = knobs::select(BENCHES, Some("encounters")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, Some("thefts=0")).expect("a configuration");
    let mut harness = harness(&cfg);
    let mut passed = None;
    for frame in 1..=300 {
        assert_eq!(harness.step(1), 1, "frame {frame} ran");
        if harness.world().resource::<EncountersState>().unseen > 240 {
            passed = Some(frame);
            break;
        }
    }
    let state = harness.world().resource::<EncountersState>();
    assert_eq!(state.witnessed, 0, "a theft witnessed with none made");
    assert!(
        passed.is_some(),
        "unseen read {} after 300 frames",
        state.unseen
    );
}

/// `sim` at `min` with `set`'s mode and speed (redo 8.9's second part,
/// §2.12), asserted to measure `row`.
fn sim_config(row: &str, set: &str) -> BenchConfig {
    let bench = knobs::select(BENCHES, Some("sim")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, Some(set)).expect("a configuration");
    assert_eq!(cfg.row(), row, "the configuration measures another row");
    cfg
}

/// One `sim` row's guard: its populations before any frame (the town's
/// characters, objects and spaces, none with `catchup`, and the rows),
/// then the window, `check` after each frame, and the row's pin. The
/// operation rows warm up 3 frames, as their registry rows do (§2.12): a
/// skip's frame runs a whole world day.
fn sim_guard(cfg: &BenchConfig, check: impl FnMut(&World, u32)) {
    use tungsten::kit::SmartObject;
    use tungsten::kit::sim::{Blueprint, Space, Stockpile, Storyteller};
    let mut harness = harness(cfg);
    {
        let world = harness.world();
        let town = cfg.choice("mode") != "catchup";
        let expected = |name: &str| if town { knob(cfg, name) } else { 0 };
        // `work`'s items are smart objects and its yards spaces.
        let (sites, yards) = sim::work_sites(cfg);
        assert_eq!(sim::characters(world), expected("characters"), "characters");
        assert_eq!(
            count::<SmartObject>(world),
            expected("objects") + sites + 2 * yards,
            "objects"
        );
        assert_eq!(count::<Space>(world), expected("spaces") + yards, "spaces");
        assert_eq!(count::<Blueprint>(world), sites, "blueprints");
        assert_eq!(count::<Stockpile>(world), yards, "stockpiles");
        assert_eq!(
            world.has_resource::<Storyteller>(),
            sites > 0,
            "the storyteller"
        );
        assert_eq!(sim::rows(world), knob(cfg, "rows"), "rows");
        assert!(
            world.has_resource::<BenchCounters<SimCounts>>(),
            "the counters"
        );
    }
    let warmup = match cfg.choice("mode") {
        "skip" | "catchup" | "save" => 3,
        _ => cfg.bench.warmup,
    };
    let reading = measure_checking(&mut harness, warmup, view_drawable, check);
    let row = cfg.row();
    assert!(
        reading.max_sprite_instances > 0,
        "{row}: the guard drew nothing"
    );
    pin(&reading, harness.world(), row);
}

/// The live rows' window frame: the characters and the rows kept, some
/// near on bodies and some far, and world time a step's world second on
/// `speed` times a frame.
fn sim_live_check(cfg: &BenchConfig) -> impl FnMut(&World, u32) {
    use tungsten::kit::sim::SimClock;
    let characters = knob(cfg, "characters");
    let rows = knob(cfg, "rows");
    let speed = knob(cfg, "speed");
    let mut last: Option<u64> = None;
    move |world, frame| {
        assert_eq!(
            sim::characters(world),
            characters,
            "window frame {frame}: characters"
        );
        assert_eq!(sim::rows(world), rows, "window frame {frame}: rows");
        let near = sim::near(world);
        assert!(
            near > 0 && near < characters,
            "window frame {frame}: {near} near of {characters}"
        );
        let now = sim::world_now(world).expect("a started clock");
        let step = world.resource::<SimClock>().step_ms();
        if let Some(last) = last {
            assert_eq!(
                now.checked_sub(last),
                Some(speed * step),
                "window frame {frame}: world time at speed {speed}"
            );
        }
        last = Some(now);
    }
}

/// `sim` at `min` (redo 8.9's second part, §2.12): the town's 120
/// characters and 2,000 rows kept every frame, some near on bodies and
/// some far, world time a world second a frame.
#[test]
fn guards_sim() {
    let cfg = sim_config("sim", "mode=live");
    sim_guard(&cfg, sim_live_check(&cfg));
}

/// `sim-fast` at `min`: as `sim`, world time three world seconds a frame.
#[test]
fn guards_sim_fast() {
    let cfg = sim_config("sim-fast", "mode=live,speed=3");
    sim_guard(&cfg, sim_live_check(&cfg));
}

/// `sim-work` at `min` (8.11): as `sim`, and over the window each job
/// system's work: a stone a haul stored and one the hauling system cleared
/// once moved out of its cell, a blueprint framed by construction, a
/// fainted carrier's cargo laid by `hauling_lay` and a storyteller's check
/// with its story counted.
#[test]
fn guards_sim_work() {
    use tungsten::kit::Counters;
    let cfg = sim_config("sim-work", "mode=work");
    let mut live = sim_live_check(&cfg);
    let mut sums = [0_u64; 4];
    let mut first: Option<(u64, i64)> = None;
    let mut last = (0, 0);
    let stories = |world: &World| world.resource::<Counters>().get("bench_stories");
    sim_guard(&cfg, |world, frame| {
        live(world, frame);
        let counts = &world.resource::<BenchCounters<SimCounts>>().counts;
        for (sum, count) in
            sums.iter_mut()
                .zip([counts.stored, counts.cleared, counts.framed, counts.laid])
        {
            *sum += count;
        }
        let now = (sim::checks(world), stories(world));
        first.get_or_insert(now);
        last = now;
    });
    let [stored, cleared, framed, laid] = sums;
    let (checks, told) = first.map_or((0, 0), |(checks, told)| (last.0 - checks, last.1 - told));
    println!(
        "sim-work at min: stored {stored}, cleared {cleared}, framed {framed}, laid {laid}, \
         checks {checks}, stories {told} over the window"
    );
    assert!(stored > 0, "no stone stored");
    assert!(cleared > 0, "no stone cleared");
    assert!(framed > 0, "no blueprint framed");
    assert!(laid > 0, "no cargo laid");
    assert!(checks > 0 && told > 0, "no storyteller's check");
}

/// `sim-front` at `min`: the characters kept, and a rain period begun
/// inside the window.
#[test]
fn guards_sim_front() {
    let cfg = sim_config("sim-front", "mode=front");
    let characters = knob(&cfg, "characters");
    let mut was: Option<bool> = None;
    let mut began = Vec::new();
    sim_guard(&cfg, |world, frame| {
        assert_eq!(
            sim::characters(world),
            characters,
            "window frame {frame}: characters"
        );
        let raining = sim::raining(world).expect("the front's weather");
        if was == Some(false) && raining {
            began.push(frame);
        }
        was = Some(raining);
    });
    println!("sim-front at min: rain began at window frames {began:?}");
    assert!(!began.is_empty(), "no rain began in the window");
}

/// `sim-sweep` at `min`: the characters kept, swaps both ways over the
/// window and at most 32 each way a step.
#[test]
fn guards_sim_sweep() {
    let cfg = sim_config("sim-sweep", "mode=sweep");
    let characters = knob(&cfg, "characters");
    let (mut promotions, mut demotions, mut most) = (0, 0, 0);
    sim_guard(&cfg, |world, frame| {
        assert_eq!(
            sim::characters(world),
            characters,
            "window frame {frame}: characters"
        );
        let counts = &world.resource::<BenchCounters<SimCounts>>().counts;
        assert!(
            counts.most_promoted <= 32 && counts.most_demoted <= 32,
            "window frame {frame}: {} promoted and {} demoted in a step",
            counts.most_promoted,
            counts.most_demoted
        );
        promotions += counts.promotions;
        demotions += counts.demotions;
        most = most.max(counts.most_promoted.max(counts.most_demoted));
    });
    println!(
        "sim-sweep at min: {promotions} promoted and {demotions} demoted over the window, at most {most} a step"
    );
    assert!(
        promotions > 0 && demotions > 0,
        "{promotions} promoted and {demotions} demoted"
    );
}

/// `sim-skip` at `min`: the characters kept, and each frame's skip from
/// 22:00 covering 8 world hours, a world day after the last.
#[test]
fn guards_sim_skip() {
    let cfg = sim_config("sim-skip", "mode=skip");
    let characters = knob(&cfg, "characters");
    let mut last: Option<u64> = None;
    sim_guard(&cfg, |world, frame| {
        assert_eq!(
            sim::characters(world),
            characters,
            "window frame {frame}: characters"
        );
        let (from, reached) = world.resource::<SimRun>().night.expect("a night skipped");
        assert_eq!(
            reached - from,
            sim::SKIP_HOURS * sim::HOUR_MS,
            "window frame {frame}: the night's skip"
        );
        assert_eq!(
            from % (24 * sim::HOUR_MS) / sim::HOUR_MS,
            sim::SKIP_FROM_HOUR,
            "window frame {frame}: the night began at {from}"
        );
        if let Some(last) = last {
            assert!(
                from.checked_sub(last)
                    .is_some_and(|gap| gap >= 23 * sim::HOUR_MS),
                "window frame {frame}: the night at {from} repeats the last at {last}"
            );
        }
        last = Some(from);
    });
}

/// `sim-catchup` at `min`: each frame's load promoting the area's 16 rows
/// and its catch-up drawing the granary's meals, the area unloaded again
/// by the frame's end.
#[test]
fn guards_sim_catchup() {
    let cfg = sim_config("sim-catchup", "mode=catchup");
    let area_rows = knob(&cfg, "area_rows");
    let rows = knob(&cfg, "rows");
    sim_guard(&cfg, |world, frame| {
        let promoted = world.resource::<BenchCounters<SimCounts>>().counts.promoted;
        assert_eq!(promoted, area_rows, "window frame {frame}: promoted");
        let drawn = world.resource::<SimRun>().drawn;
        assert!(drawn > 0.0, "window frame {frame}: no meals drawn");
        assert_eq!(
            sim::characters(world),
            0,
            "window frame {frame}: the area stands loaded"
        );
        assert_eq!(
            sim::rows(world),
            rows + area_rows,
            "window frame {frame}: rows"
        );
    });
}

/// `sim-save` at `min`: the characters kept and each frame's save above
/// 0 bytes.
#[test]
fn guards_sim_save() {
    let cfg = sim_config("sim-save", "mode=save");
    let characters = knob(&cfg, "characters");
    let mut least = u64::MAX;
    sim_guard(&cfg, |world, frame| {
        assert_eq!(
            sim::characters(world),
            characters,
            "window frame {frame}: characters"
        );
        let bytes = world.resource::<BenchCounters<SimCounts>>().counts.bytes;
        assert!(bytes > 0, "window frame {frame}: an empty save");
        least = least.min(bytes);
    });
    println!("sim-save at min: at least {least} bytes a save");
}

/// `horde` at `min`: the 60 monsters kept, each with its 24 passive lines
/// and two links; each window frame the last second's sheets those of 48 to
/// 60 turns (each monster uses its skill once in 72 steps, and a second's
/// 60 steps meet 48 to 60 of the 60 monsters' turns), every sheet reading
/// at least 29 lines (24 passive, the skill's 1 and the supports' 4), no
/// turn refused, and 20 chills applied and 20 ended, one either way for an
/// expiry's step.
#[test]
fn guards_horde() {
    use tungsten::kit::build::Passives;
    use tungsten::kit::{Abilities, Stats, Tags};
    let bench = knobs::select(BENCHES, Some("horde")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "horde", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let monsters = knob(&cfg, "monsters");
    {
        let world = harness.world();
        assert_eq!(count::<Passives>(world), monsters, "monsters");
        assert!(
            world
                .query::<&Abilities>()
                .all(|abilities| abilities.links("#0").count() == 2),
            "every monster links both supports"
        );
        assert!(
            world.has_resource::<BenchCounters<HordeCounts>>(),
            "the counters"
        );
    }
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            assert_eq!(
                count::<Passives>(world),
                monsters,
                "window frame {frame}: monsters"
            );
            let tally = world.resource::<HordeTally>();
            let sheets = tally.sheets();
            assert!(
                (48..=60).contains(&sheets),
                "window frame {frame}: {sheets} sheets in a second, not 48 to 60"
            );
            let lines = tally.lines();
            assert!(
                lines >= 29,
                "window frame {frame}: {lines} lines a sheet, under 29"
            );
            assert_eq!(tally.refused(), 0, "window frame {frame}: a turn refused");
            let statuses = tally.statuses();
            assert!(
                (39..=41).contains(&statuses),
                "window frame {frame}: {statuses} statuses in a second, not 39 to 41"
            );
        },
    );
    let world = harness.world();
    assert!(
        world.query::<&Stats>().all(|stats| stats
            .lines()
            .filter(|(_, source, _)| source.starts_with("passive:"))
            .count()
            == 24),
        "every monster holds its 24 passive lines"
    );
    assert!(
        world
            .query::<&Tags>()
            .any(|tags| tags.has("status.chilled")),
        "horde: no monster chilled"
    );
    assert!(
        reading.max_sprite_instances > 0,
        "horde: the guard drew nothing"
    );
    pin(&reading, harness.world(), "horde");
}

/// `loot` at `min`: each window frame its 4 drops rolled, none refused,
/// and its one monster, spawned that frame, rolled at its first step; by
/// the window's end affixes drawn.
#[test]
fn guards_loot() {
    use tungsten::kit::build::MonsterRarity;
    let bench = knobs::select(BENCHES, Some("loot")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("min"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "loot", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let (drops, monsters) = (knob(&cfg, "drops"), knob(&cfg, "monsters"));
    assert!(
        harness.world().has_resource::<BenchCounters<LootCounts>>(),
        "the counters"
    );
    let mut affixes = 0;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        view_drawable,
        |world, frame| {
            let counts = &world.resource::<BenchCounters<LootCounts>>().counts;
            assert_eq!(
                (counts.rolls, counts.refused),
                (drops, 0),
                "window frame {frame}: the drops"
            );
            affixes += counts.affixes;
            assert_eq!(
                count::<MonsterRarity>(world),
                monsters,
                "window frame {frame}: the monsters"
            );
            assert_eq!(
                loot::rolled_monsters(world),
                monsters,
                "window frame {frame}: each monster rolled at its first step"
            );
        },
    );
    assert!(affixes > 0, "loot: no affix drawn");
    assert!(
        reading.max_sprite_instances > 0,
        "loot: the guard drew nothing"
    );
    pin(&reading, harness.world(), "loot");
}

/// `iso`'s drawable instances: each visible unturned sprite whose quad the
/// default extract keeps under the World's view, drawn from its ground
/// point's view point with its anchor on it and culled as drawn, plus the
/// standing and ground tiles `iso::tiles_drawn` counts. A sprite without
/// its asset counts, so a missing registration shows as a shortfall.
fn iso_drawable(world: &World) -> u64 {
    let assets = world.resource::<AssetRegistry>();
    let view = view_box(world);
    let orientation = Orientation::of(world);
    let sprites = world
        .query::<(&Transform, &Sprite, &Visibility)>()
        .filter(|&(transform, sprite, visibility)| {
            if !visibility.visible {
                return false;
            }
            let Some(asset) = assets.sprite(sprite.asset_id) else {
                return true;
            };
            let size = Vec2::new(asset.width as f32, asset.height as f32) * transform.scale;
            let anchor = Vec2::from(asset.anchor.unwrap_or_default()) * transform.scale;
            let top_left = orientation.to_view(transform.position) - anchor;
            let far = top_left + size;
            let (lo, hi) = (top_left.min(far), top_left.max(far));
            view.is_none_or(|(min, max)| !(hi.cmplt(min) | lo.cmpgt(max)).any())
        })
        .count() as u64;
    let tiles = iso::tiles_drawn(world);
    sprites + u64::from(tiles.standing + tiles.ground)
}

/// `iso` at `default` (redo 8.12): the isometric view at scale, through the
/// default extracts. Its actors, one map, the view and the counters before
/// the frames; each window frame the actors kept, the same standing and
/// ground tiles drawn, both above 0, the `bench:` line naming the counts
/// the registry's guards read, and at most 4 sprite batches: the merge
/// draws the actors with the standing diagonals among them in one batch
/// over the ground's.
#[test]
fn guards_iso() {
    let bench = knobs::select(BENCHES, Some("iso")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("default"), None, None).expect("a configuration");
    assert_eq!(cfg.row(), "iso", "the configuration measures another row");
    let mut harness = harness(&cfg);
    let actors = knob(&cfg, "actors");
    {
        let world = harness.world();
        assert_eq!(count::<iso::Walk>(world), actors, "actors");
        assert_eq!(count::<TilemapInstance>(world), 1, "the map");
        assert_eq!(Orientation::of(world), Orientation::Isometric, "the view");
        assert!(
            world.has_resource::<BenchCounters<IsoCounts>>(),
            "the counters"
        );
    }
    let mut first: Option<iso::TilesDrawn> = None;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        iso_drawable,
        |world, frame| {
            assert_eq!(
                count::<iso::Walk>(world),
                actors,
                "window frame {frame}: actors"
            );
            let tiles = iso::tiles_drawn(world);
            assert!(
                tiles.standing > 0 && tiles.ground > 0,
                "window frame {frame}: {tiles:?}"
            );
            assert_eq!(
                *first.get_or_insert(tiles),
                tiles,
                "window frame {frame}: the tiles drawn"
            );
            let batches = world.resource::<RenderCounts>().sprite_batches;
            assert!(
                batches <= 4,
                "window frame {frame}: {batches} sprite batches"
            );
            let mut line = String::new();
            IsoCounts.write(world, &mut line);
            let expected = format!(
                " actors={actors} standing={} ground={} batches={batches}",
                tiles.standing, tiles.ground
            );
            assert_eq!(line, expected, "window frame {frame}: the counters");
        },
    );
    let tiles = first.expect("a window frame");
    println!(
        "iso at default: {actors} actors, {} standing and {} ground tiles drawn, at most {} \
         sprite batches and {} instances a frame",
        tiles.standing, tiles.ground, reading.max_sprite_batches, reading.max_sprite_instances
    );
    assert!(
        reading.max_sprite_batches <= 4,
        "iso: {} sprite batches in a frame",
        reading.max_sprite_batches
    );
    assert!(
        reading.max_sprite_instances > 0,
        "iso: the guard drew nothing"
    );
    pin(&reading, harness.world(), "iso");
}

/// `floors`' drawable instances: the camera fits the whole block, so every
/// resident on the view focus's floor or under it and every tile of a
/// render layer on those floors; under `above: hide` the floors over the
/// focus draw nothing.
fn floors_drawable(world: &World) -> u64 {
    let focus = (world.query::<(&ViewFocus, Option<&Floor>)>())
        .map(|(_, floor)| floor.map_or(0, |floor| floor.0))
        .next()
        .unwrap_or(0);
    let residents = (world.query::<(&Resident, Option<&Floor>)>())
        .filter(|(_, floor)| floor.map_or(0, |floor| floor.0) <= focus)
        .count() as u64;
    let maps = world.resource::<TilemapRegistry>();
    let mut tiles = 0;
    for (_, instance) in world.query::<(Entity, &TilemapInstance)>() {
        let Some(map) = maps.get(&instance.id) else {
            continue;
        };
        for (index, layer) in map.layers.iter().enumerate() {
            if layer.kind == LayerKind::Render && map.layer_draw(index).floor <= focus {
                tiles += layer.tiles.iter().filter(|&&tile| tile >= 0).count() as u64;
            }
        }
    }
    residents + tiles
}

/// `floors` at `default` (redo 8.13): storeys at scale through the default
/// extracts. Its residents, one block, the isometric view, the table and
/// the counters before the frames; each window frame the residents kept,
/// every floor holding some, a climb in the last second, the extract
/// drawing every resident and tile on the focus's floor and under it, at
/// most two sprite batches a floor drawn, and the `bench:` line naming the
/// counts the registry's guards read.
#[test]
fn guards_floors() {
    let bench = knobs::select(BENCHES, Some("floors")).expect("a bench");
    let cfg = knobs::resolve(bench, Some("default"), None, None).expect("a configuration");
    assert_eq!(
        cfg.row(),
        "floors",
        "the configuration measures another row"
    );
    let mut harness = harness(&cfg);
    let (residents, storeys) = (knob(&cfg, "residents"), knob(&cfg, "storeys"));
    let drawn = knob(&cfg, "focus") + 1;
    {
        let world = harness.world();
        assert_eq!(count::<Resident>(world), residents, "residents");
        assert_eq!(count::<TilemapInstance>(world), 1, "the block");
        assert_eq!(Orientation::of(world), Orientation::Isometric, "the view");
        let table = world.resource::<Floors>();
        assert_eq!(table.levels().count() as u64 + 1, storeys, "the table");
        assert!(
            world.has_resource::<BenchCounters<FloorsCounts>>(),
            "the counters"
        );
    }
    let mut fewest = u32::MAX;
    let reading = measure_checking(
        &mut harness,
        cfg.bench.warmup,
        floors_drawable,
        |world, frame| {
            assert_eq!(
                count::<Resident>(world),
                residents,
                "window frame {frame}: residents"
            );
            let climbs = world.resource::<FloorsState>().climbs();
            assert!(
                climbs >= 1,
                "window frame {frame}: no climb in the last second"
            );
            fewest = fewest.min(climbs);
            let counts = world.resource::<RenderCounts>();
            let (batches, instances) = (counts.sprite_batches, counts.sprite_instances);
            assert!(
                u64::from(batches) <= 2 * drawn,
                "window frame {frame}: {batches} sprite batches"
            );
            let mut line = String::new();
            FloorsCounts.write(world, &mut line);
            let on: Vec<u64> = (0..storeys)
                .map(|floor| {
                    let key = format!("f{floor}=");
                    (line.split_whitespace())
                        .find_map(|pair| pair.strip_prefix(key.as_str()))
                        .and_then(|value| value.parse().ok())
                        .unwrap_or_else(|| panic!("window frame {frame}: no {key} in {line:?}"))
                })
                .collect();
            assert!(
                on.iter().sum::<u64>() == residents && on.iter().all(|&count| count > 0),
                "window frame {frame}: residents by floor {on:?}"
            );
            assert!(
                line.starts_with(&format!(" residents={residents} climbing="))
                    && line.contains(&format!(" climbs={climbs} "))
                    && line.ends_with(&format!(" batches={batches} instances={instances}")),
                "window frame {frame}: the counters {line:?}"
            );
        },
    );
    println!(
        "floors at default: {residents} residents on {storeys} floors, at least {fewest} climbs \
         a second, at most {} sprite batches and {} instances a frame",
        reading.max_sprite_batches, reading.max_sprite_instances
    );
    assert!(
        reading.max_sprite_batches <= 2 * drawn,
        "floors: {} sprite batches in a frame",
        reading.max_sprite_batches
    );
    assert!(
        reading.max_sprite_instances > 0,
        "floors: the guard drew nothing"
    );
    pin(&reading, harness.world(), "floors");
}
