//! `bullets`: a bullet field's density (8.2's third plan, SF23). On a
//! 1,920 × 1,080 field built in code, `emitters` emitters orbit its centre,
//! each owning the ability `bench_ring`: every 0.25 s a fixed volley of
//! `count` shards ringing it, the ring turned 7° a run, each shard flying
//! 240 px a second to its range of 360 px with a hitbox and linear motion.
//! 128 targets with hurtboxes sit on a seeded lattice, their health never
//! running out, so a shard ends at its first hit or its range. Judged on
//! `projectile_tick` and `ability_tick`. The kit's tags, health, orbit,
//! linear motion, hit, projectile and abilities plugins run in the app's own
//! schedule, with their phases; no `KitPlugins::set()`.

use std::f32::consts::TAU;
use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::App;
use tungsten::core::{
    CameraState, DataRef, DataRegistry, EventQueue, Pcg32, PhysicsPlugin, PluginSet, Position,
    PrefabData, PrefabRegistry, PrevPosition, SpawnContext, Stage, World, splitmix64, system,
};
use tungsten::kit::{
    Abilities, AbilitiesPlugin, Ability, Health, HealthPlugin, HitPlugin, HitShape, Hurtbox,
    LinearMotionPlugin, Orbit, OrbitPlugin, Payload, Projectile, ProjectilePlugin, Struck, Tags,
    TagsPlugin, Trigger, Volley,
};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen;
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "bullets",
    workload_version: 1,
    warmup: 120,
    gpu_timing: false,
    knobs: KNOBS,
    presets: PRESETS,
    row,
    validate: knobs::no_cross_checks,
    derived,
    engine_config: knobs::keep_engine_config,
    configure,
};

const KNOBS: &[Knob] = &[
    Knob::int("emitters", 12, 1, 512)
        .scaled()
        .note("Emitters orbiting the field's centre, each ringing a volley every 0.25 s"),
    Knob::int("count", 24, 1, 256).note("Shards a volley rings"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("emitters", Value::Int(4)), ("count", Value::Int(12))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The ability, the shards' prefab and the component that draws them.
const RING: &str = "bench_ring";
const SHARD: &str = "bench_shard";
const LOOK: &str = "bench_look";
/// The targets' tag.
const TARGET: &str = "bench.target";
/// A volley's interval in seconds, its turn a run in degrees, and a shard's
/// speed in px a second and range in px.
const INTERVAL: f32 = 0.25;
const SPIN: f32 = 7.0;
const SPEED: f32 = 240.0;
const RANGE: f32 = 360.0;
/// The runs alive at once: a shard's flight of `RANGE / SPEED` = 1.5 s spans
/// six intervals, and it ends at the step its range runs out or, under the
/// f32 drift of its steps' lengths, the step after, so the oldest run can
/// still fly as a new one lands (a field without hits holds up to 1,943 at
/// `default`).
pub(crate) const RUNS_ALIVE: u64 = 7;
/// The emitters' orbit: its radius in px and its speed in radians a second.
const ORBIT_RADIUS: f32 = 240.0;
const ORBIT_SPEED: f32 = 0.5;
/// The targets: a 16 × 8 lattice over the field, each moved by up to
/// `JITTER` px on each axis from its cell's centre.
pub(crate) const TARGETS: u64 = 128;
const COLUMNS: u64 = 16;
const JITTER: f32 = 24.0;
const TARGET_RADIUS: f32 = 8.0;
const TARGET_HEALTH: f32 = 1.0e6;
const LAYOUT_SALT: u64 = 0x6275_6c6c_6574_7301;

fn row(_cfg: &BenchConfig) -> &'static str {
    "bullets"
}

/// The most shards alive: every emitter's `count` a run, for the runs alive
/// at once; a shard that hits ends sooner.
pub(crate) fn rounds_bound(cfg: &BenchConfig) -> u64 {
    cfg.int("emitters") as u64 * cfg.int("count") as u64 * RUNS_ALIVE
}

fn derived(cfg: &BenchConfig) -> Json {
    json!({
        "world": [VIEWPORT.x, VIEWPORT.y],
        "targets": TARGETS,
        "rounds_bound": rounds_bound(cfg),
    })
}

/// The `bench:` counters, read from the frame's final state: the emitters,
/// the targets, the shards alive and the frame's strikes.
#[derive(Debug, Default)]
pub(crate) struct BulletsCounts;

impl FrameCounters for BulletsCounts {
    fn write(&self, world: &World, line: &mut String) {
        let emitters = world.query::<&Abilities>().count();
        let targets = world.query::<&Hurtbox>().count();
        let _ = write!(
            line,
            " emitters={emitters} targets={targets} rounds={} struck={}",
            rounds(world),
            struck(world)
        );
    }

    fn reset(&mut self) {}
}

/// The shards alive.
pub(crate) fn rounds(world: &World) -> u64 {
    world.query::<&Projectile>().count() as u64
}

/// The strikes of the frame that just ended: the frame's flush moved them
/// to the queue's earlier window, and its next frame has sent none yet.
pub(crate) fn struck(world: &World) -> u64 {
    world
        .get_resource::<EventQueue<Struck>>()
        .map_or(0, |queue| queue.iter().count() as u64)
}

/// The shards' look, a component the prefab names, so the lean view draws
/// what the volleys spawn.
fn shard_look() -> ViewSprite {
    ViewSprite {
        half: Vec2::splat(3.0),
        color: [255, 196, 96, 255],
        texture: ViewTexture::Disc,
    }
}

/// The ring, the shards' prefab and their look, in code.
fn insert_data(world: &mut World, cfg: &BenchConfig) {
    world.register_component_with(LOOK, |_: Json, _: &SpawnContext<'_>| (shard_look(),));
    let shard: PrefabData = serde_json::from_value(json!({ "tag": SHARD, "components": {
        "linear_motion": { "velocity": [0, 0] },
        "hitbox": { "shape": { "circle": 3 }, "damage": 1, "filter": { "all": [TARGET] } },
        "projectile": { "range": RANGE },
        LOOK: {}
    } }))
    .expect("the shard's prefab");
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    world
        .resource_mut::<PrefabRegistry>()
        .insert(SHARD.to_owned(), shard);
    let ring = Ability::new()
        .with_trigger(Trigger::Interval(INTERVAL))
        .with_payload(Payload::Volley(Box::new(
            Volley::new(SHARD)
                .with_speed(SPEED)
                .with_count(cfg.int("count") as u32)
                .with_arc(360.0)
                .fixed_at(0.0)
                .with_spin(SPIN),
        )));
    world.resource_mut::<DataRegistry>().insert(RING, ring);
}

/// The targets on their lattice, each cell's centre moved by a seeded draw.
fn spawn_targets(world: &mut World, cfg: &BenchConfig) {
    let mut rng = Pcg32::seeded(splitmix64(cfg.seed() ^ LAYOUT_SALT));
    let rows = TARGETS.div_ceil(COLUMNS);
    let cell = Vec2::new(VIEWPORT.x / COLUMNS as f32, VIEWPORT.y / rows as f32);
    for index in 0..TARGETS {
        let centre = Vec2::new(
            ((index % COLUMNS) as f32 + 0.5) * cell.x,
            ((index / COLUMNS) as f32 + 0.5) * cell.y,
        );
        let jitter = Vec2::new(rng.next_f32_unit(), rng.next_f32_unit()) * 2.0 - Vec2::ONE;
        world.spawn_with((
            Position(centre + jitter * JITTER),
            Tags::new([TARGET]),
            Hurtbox::new(HitShape::circle(TARGET_RADIUS)),
            Health::new(TARGET_HEALTH),
            ViewSprite {
                half: Vec2::splat(TARGET_RADIUS),
                color: [120, 150, 200, 255],
                texture: ViewTexture::Rect,
            },
        ));
    }
}

/// The emitters, spawned at the centre their orbits circle, evenly round it.
fn spawn_emitters(world: &mut World, cfg: &BenchConfig) {
    let emitters = cfg.int("emitters");
    let centre = VIEWPORT * 0.5;
    for index in 0..emitters {
        let angle = TAU * index as f32 / emitters as f32;
        world.spawn_with((
            Position(centre),
            PrevPosition(centre),
            Orbit::new(ORBIT_RADIUS, ORBIT_SPEED).with_angle(angle),
            Abilities::new().with(DataRef::by_id(RING)),
            ViewSprite {
                half: Vec2::splat(8.0),
                color: [240, 96, 96, 255],
                texture: ViewTexture::Disc,
            },
        ));
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    // The physics plugin snapshots each step's `PrevPosition`, which a
    // projectile's sweep starts from.
    app.add_plugin(PhysicsPlugin);
    app.add_plugins(
        PluginSet::new()
            .with(TagsPlugin::new().with_tags([TARGET]))
            .with(HealthPlugin)
            .with(OrbitPlugin)
            .with(LinearMotionPlugin)
            .with(HitPlugin)
            .with(ProjectilePlugin)
            .with(AbilitiesPlugin),
    );
    {
        let world = app.world_mut();
        insert_data(world, cfg);
        spawn_targets(world, cfg);
        spawn_emitters(world, cfg);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
        }
        world.insert_resource(BenchCounters::new(BulletsCounts));
    }
    app.on_startup(|world, renderer| r#gen::register_view_textures(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<BulletsCounts>),
    );
    app.set_extract_sprites(view::extract_view);
}
