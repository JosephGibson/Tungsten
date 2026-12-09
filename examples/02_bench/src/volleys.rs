//! `volleys`: a skill's rounds forking and chaining through a pack (8.2's
//! third plan, AR9). `targets` targets sit on a lattice 36 px apart, 20
//! columns by 15 rows at the default, their health never running out.
//! `casters` casters west of it each own an inline skill: every 0.33 s a
//! volley of 5 bolts across 40° at the nearest target, each bolt forking
//! once at its first strike and its two children chaining three times, the
//! run's rounds a family that strikes a target once. The casters stand at
//! staggered distances, so their volleys land through the interval. Judged
//! on `projectile_tick`, `ability_tick` and `damage_resolve`. The kit's
//! tags, health, linear motion, hit, projectile and abilities plugins run
//! in the app's own schedule, with their phases; no `KitPlugins::set()`.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::App;
use tungsten::core::{
    CameraState, DataRef, EventQueue, PhysicsPlugin, PluginSet, Position, PrefabData,
    PrefabRegistry, SpawnContext, Stage, World, system,
};
use tungsten::kit::{
    Abilities, AbilitiesPlugin, Ability, AbilityTarget, Health, HealthPlugin, HitPlugin, HitShape,
    Hurtbox, KitRng, LinearMotionPlugin, Payload, Projectile, ProjectilePlugin, Skill, Struck,
    TagFilter, Tags, TagsPlugin, Trigger, Volley,
};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen;
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "volleys",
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
    Knob::int("casters", 8, 1, 512)
        .scaled()
        .note("Casters west of the lattice, each casting a forking, chaining volley every 0.33 s"),
    Knob::int("targets", 300, 1, 100_000)
        .scaled()
        .note("Targets on a lattice 36 px apart, four columns to three rows"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("casters", Value::Int(2)), ("targets", Value::Int(60))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The bolts' prefab and the component that draws them.
const BOLT: &str = "bench_bolt";
const LOOK: &str = "bench_bolt_look";
/// The targets' tag and the skill's damage kind.
const TARGET: &str = "bench.target";
const PHYSICAL: &str = "physical";
/// The skill's interval in seconds, its reach for the nearest target in
/// px, and a bolt's speed in px a second and range in px.
const INTERVAL: f32 = 0.33;
const REACH: f32 = 640.0;
const SPEED: f32 = 480.0;
const RANGE: f32 = 600.0;
/// The kit's bound on a family's rounds alive.
const FAMILY_BOUND: u64 = 64;
/// The lattice: its spacing, its first column's x and its rows' middle.
const SPACING: f32 = 36.0;
const LATTICE_LEFT: f32 = 1_080.0;
/// The casters: the nearest one's gap to the lattice, and the most in a
/// cycle that share the distance a bolt flies in an interval.
const GAP: f32 = 300.0;
const CYCLE: i64 = 8;
const TARGET_RADIUS: f32 = 10.0;
const TARGET_HEALTH: f32 = 1.0e6;

fn row(_cfg: &BenchConfig) -> &'static str {
    "volleys"
}

/// The lattice's columns and rows for `targets`: four columns to three rows.
fn lattice(targets: i64) -> (i64, i64) {
    let columns = ((targets as f64 * 4.0 / 3.0).sqrt().ceil() as i64).max(1);
    (columns, (targets + columns - 1) / columns)
}

/// The families one caster has in flight at most: a family lives at most
/// two flights of `RANGE / SPEED`, its first bolts' and then their
/// children's (a chain turns a bolt without renewing its range), and a cast
/// starts one each interval.
pub(crate) fn families_in_flight() -> u64 {
    (2.0 * RANGE / SPEED / INTERVAL).ceil() as u64 + 1
}

/// The most rounds alive: every caster's families in flight, each within
/// the kit's bound.
pub(crate) fn rounds_bound(cfg: &BenchConfig) -> u64 {
    cfg.int("casters") as u64 * FAMILY_BOUND * families_in_flight()
}

fn derived(cfg: &BenchConfig) -> Json {
    let (columns, rows) = lattice(cfg.int("targets"));
    json!({
        "world": [VIEWPORT.x, VIEWPORT.y],
        "columns": columns,
        "rows": rows,
        "families_in_flight": families_in_flight(),
        "rounds_bound": rounds_bound(cfg),
    })
}

/// The `bench:` counters, read from the frame's final state: the casters,
/// the targets, the rounds alive and the frame's strikes.
#[derive(Debug, Default)]
pub(crate) struct VolleysCounts;

impl FrameCounters for VolleysCounts {
    fn write(&self, world: &World, line: &mut String) {
        let casters = world.query::<&Abilities>().count();
        let targets = world.query::<&Hurtbox>().count();
        let _ = write!(
            line,
            " casters={casters} targets={targets} rounds={} struck={}",
            rounds(world),
            struck(world)
        );
    }

    fn reset(&mut self) {}
}

/// The rounds alive.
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

/// The bolts' look, a component the prefab names, so the lean view draws
/// what the volleys spawn.
fn bolt_look() -> ViewSprite {
    ViewSprite {
        half: Vec2::splat(3.0),
        color: [140, 220, 255, 255],
        texture: ViewTexture::Disc,
    }
}

/// The bolts' prefab and their look, in code.
fn insert_data(world: &mut World) {
    world.register_component_with(LOOK, |_: Json, _: &SpawnContext<'_>| (bolt_look(),));
    let bolt: PrefabData = serde_json::from_value(json!({ "tag": BOLT, "components": {
        "linear_motion": { "velocity": [0, 0] },
        "hitbox": { "shape": { "circle": 4 }, "damage": 0, "filter": { "all": [TARGET] } },
        "projectile": { "range": RANGE },
        LOOK: {}
    } }))
    .expect("the bolt's prefab");
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    world
        .resource_mut::<PrefabRegistry>()
        .insert(BOLT.to_owned(), bolt);
}

/// The casters' skill: its sheet's damage, five bolts across 40° at the
/// nearest target, each forking once and chaining three times.
fn volley_skill() -> Ability {
    Ability::new()
        .with_trigger(Trigger::Interval(INTERVAL))
        .with_target(AbilityTarget::Nearest {
            filter: TagFilter::new().all([TARGET]),
            range: Some(REACH),
        })
        .with_skill(Skill::new().with_damage(PHYSICAL, 4.0, 6.0))
        .with_payload(Payload::Volley(Box::new(
            Volley::new(BOLT)
                .with_speed(SPEED)
                .with_offset(8.0)
                .with_count(5)
                .with_arc(40.0)
                .with_fork(1)
                .with_chain(3),
        )))
}

/// The targets on their lattice, its rows centred on the field.
fn spawn_targets(world: &mut World, cfg: &BenchConfig) {
    let targets = cfg.int("targets");
    let (columns, rows) = lattice(targets);
    let top = VIEWPORT.y * 0.5 - (rows - 1) as f32 * SPACING * 0.5;
    for index in 0..targets {
        let at = Vec2::new(
            LATTICE_LEFT + (index % columns) as f32 * SPACING,
            top + (index / columns) as f32 * SPACING,
        );
        world.spawn_with((
            Position(at),
            Tags::new([TARGET]),
            Hurtbox::new(HitShape::circle(TARGET_RADIUS)),
            Health::new(TARGET_HEALTH),
            ViewSprite {
                half: Vec2::splat(TARGET_RADIUS),
                color: [200, 140, 110, 255],
                texture: ViewTexture::Rect,
            },
        ));
    }
}

/// The casters down the lattice's west side, in cycles of up to eight:
/// each one of a cycle stands further from it than the last by an equal
/// share of the distance a bolt flies in an interval, so the cycle's
/// volleys land through the interval.
fn spawn_casters(world: &mut World, cfg: &BenchConfig) {
    let casters = cfg.int("casters");
    let cycle = casters.clamp(1, CYCLE);
    let stagger = SPEED * INTERVAL / cycle as f32;
    let (_, rows) = lattice(cfg.int("targets"));
    let height = (rows - 1) as f32 * SPACING;
    let top = VIEWPORT.y * 0.5 - height * 0.5;
    for index in 0..casters {
        let at = Vec2::new(
            LATTICE_LEFT - GAP - (index % cycle) as f32 * stagger,
            top + height * (index as f32 + 0.5) / casters as f32,
        );
        world.spawn_with((
            Position(at),
            Abilities::new().with(DataRef::inline(volley_skill())),
            ViewSprite {
                half: Vec2::splat(8.0),
                color: [120, 240, 140, 255],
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
            .with(TagsPlugin::new().with_tags([TARGET, PHYSICAL]))
            .with(HealthPlugin)
            .with(LinearMotionPlugin)
            .with(HitPlugin)
            .with(ProjectilePlugin)
            .with(AbilitiesPlugin),
    );
    {
        let world = app.world_mut();
        world.insert_resource(KitRng::seeded(cfg.seed()));
        insert_data(world);
        spawn_targets(world, cfg);
        spawn_casters(world, cfg);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
        }
        world.insert_resource(BenchCounters::new(VolleysCounts));
    }
    app.on_startup(|world, renderer| r#gen::register_view_textures(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<VolleysCounts>),
    );
    app.set_extract_sprites(view::extract_view);
}
