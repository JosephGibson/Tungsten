//! `fray`: waves of walkers on four lanes under turrets' bolts (8.11's kit
//! perf pass, its §2.3). Each lane is a static strip 1,600 px long; two
//! nests a lane send `walkers` walkers a wave across the eight, three
//! waves 0.5 s apart once the last clears, each nest's schedule set again
//! once all three have cleared. A walker is a platformer controller the
//! `walker` system walks, turning at its strip's ends, with a threat table
//! built from the damage it takes, a passive tree of two nodes applied at
//! its first step, a 0.1 s hit stop on each hit and a lamp, its child, at
//! its sprite's `hand` point. `turrets` turrets at the lanes' ends each
//! cast a bolt at the nearest walker of their lane every 0.12 s, each
//! wearing a unique ring whose handler counts its hits. Hosts `waves`,
//! `walker`, `threat`, the four `hit_stop_*` systems, `handlers`,
//! `point_follow` and `passives_apply`. The kit's plugins run in the app's
//! own schedule, with their phases; no `KitPlugins::set()`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::App;
use tungsten::core::{
    AssetRegistry, CameraState, DataRef, DataRegistry, Entity, PhysicsPlugin, PluginSet, Position,
    PrefabData, PrefabRegistry, SpawnContext, Stage, Transform, World, system,
};
use tungsten::kit::build::{BuildPlugins, HandlerCall, Hook, PassiveTree, Unique, add_handler};
use tungsten::kit::{
    Abilities, AbilitiesPlugin, Ability, AbilityTarget, AtPoint, AtPointPlugin, CuesPlugin,
    EffectsPlugin, HealthPlugin, HierarchyPlugin, HitPlugin, HitStopPlugin, Inventory, Item,
    ItemBase, ItemPlace, ItemsPlugin, KitRng, LinearMotionPlugin, LocalOffset, Payload,
    PlatformerControllerPlugin, Projectile, ProjectilePlugin, Skill, SpawnChildrenPlugin, Stats,
    StatsPlugin, TagFilter, TagsPlugin, ThreatPlugin, ThreatTable, Trigger, Volley, Walker,
    WalkerPlugin, Waves, WavesPlugin, move_item, stopped,
};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "fray",
    workload_version: 1,
    warmup: 240,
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
    Knob::int("walkers", 240, 8, 2_048)
        .scaled()
        .note("Walkers a wave across the eight nests, two a lane, three waves to a schedule"),
    Knob::int("turrets", 24, 4, 96).scaled().note(
        "Turrets at the lanes' ends, each casting a bolt at its lane's nearest walker every 0.12 s",
    ),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("walkers", Value::Int(48)), ("turrets", Value::Int(8))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The prefabs: a lane's walker (`bench_fray_walker_<lane>`), its lamp,
/// the turrets' bolt and a lane's ground, and the looks the lean view
/// draws.
const WALKER_PREFAB: &str = "bench_fray_walker";
const LAMP: &str = "bench_fray_lamp";
const BOLT: &str = "bench_fray_bolt";
const GROUND: &str = "bench_fray_ground";
const LOOK: &str = "bench_fray_look";
/// The data: the walkers' passive tree, the turrets' ring and its unique,
/// whose handler counts the hits of its wearer.
const TREE: &str = "bench_fray_tree";
const BAND: &str = "bench_fray_band";
const MARK: &str = "bench_fray_mark";
const RING: &str = "ring";
/// The tags: every walker's, a lane's prefix and the skill's damage kind.
const WALKER: &str = "bench.walker";
const LANE_TAGS: [&str; LANES] = [
    "bench.lane_0",
    "bench.lane_1",
    "bench.lane_2",
    "bench.lane_3",
];
const PHYSICAL: &str = "physical";
/// The sprite point a lamp follows, in the lean view's rect's pixels.
const HAND: &str = "hand";
/// A lamp's offset from its walker as spawned, before it follows the hand.
const LAMP_OFFSET: Vec2 = Vec2::new(0.0, -16.0);

/// The lanes, their strips' tops and ends, and the nests' places on each.
const LANES: usize = 4;
const LANE_TOPS: [f32; LANES] = [216.0, 432.0, 648.0, 864.0];
const STRIP_LEFT: f32 = 160.0;
const STRIP_RIGHT: f32 = 1_760.0;
const STRIP_HALF_HEIGHT: f32 = 10.0;
const NEST_XS: [f32; 2] = [480.0, 1_440.0];
const NESTS: i64 = (LANES * NEST_XS.len()) as i64;
/// A walker's body and the height over its strip a nest sends it from.
const WALKER_HALF: Vec2 = Vec2::new(8.0, 12.0);
const DROP_IN: f32 = 40.0;
/// The waves: three to a schedule, a member each 0.05 s, 0.5 s between.
const WAVES: usize = 3;
const MEMBER_INTERVAL: f32 = 0.05;
const REST: f32 = 0.5;
/// The turrets: their x at each end, their stack's step, the skill's
/// interval in seconds, its reach and a bolt's speed and range in px.
const TURRET_XS: [f32; 2] = [120.0, 1_800.0];
const TURRET_STEP: f32 = 10.0;
const INTERVAL: f32 = 0.12;
const REACH: f32 = 1_800.0;
const SPEED: f32 = 900.0;
const RANGE: f32 = 1_800.0;

fn row(_cfg: &BenchConfig) -> &'static str {
    "fray"
}

/// The members a nest sends a wave: `walkers` across the eight, at least
/// one each.
fn members(cfg: &BenchConfig) -> i64 {
    (cfg.int("walkers") / NESTS).max(1)
}

fn derived(cfg: &BenchConfig) -> Json {
    json!({
        "world": [VIEWPORT.x, VIEWPORT.y],
        "lanes": LANES,
        "nests": NESTS,
        "members_per_nest_wave": members(cfg),
        "waves": WAVES,
    })
}

/// The bench's sums so far: the handler's calls and the schedules set
/// again.
#[derive(Debug, Default)]
pub(crate) struct FrayTally {
    pub(crate) marks: u64,
    pub(crate) rearmed: u64,
}

/// A nest's schedule as it starts, set again once it has cleared.
#[derive(Debug, Clone)]
struct Rearm(Waves);

/// The `bench:` counters, read from the frame's final state.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FrayCounts {
    /// The turrets.
    pub(crate) turrets: u64,
    /// The walkers alive.
    pub(crate) walkers: u64,
    /// The bolts in flight.
    pub(crate) bolts: u64,
    /// The walkers whose last grounded step judged the way ahead.
    pub(crate) walking: u64,
    /// The walkers under a hit stop.
    pub(crate) stopped: u64,
    /// The walkers with a threat in their table.
    pub(crate) threat: u64,
    /// The lamps a follow has put at their walker's hand.
    pub(crate) followers: u64,
    /// The walkers holding their passive nodes' lines.
    pub(crate) passive: u64,
    /// The waves started so far, across the nests.
    pub(crate) waves: u64,
    /// The handler's calls so far.
    pub(crate) marks: u64,
}

/// The counters of `world` as it stands.
pub(crate) fn counts(world: &World) -> FrayCounts {
    let mut counts = FrayCounts {
        turrets: world.query::<&Abilities>().count() as u64,
        bolts: world.query::<&Projectile>().count() as u64,
        ..FrayCounts::default()
    };
    for (entity, walker) in world.query::<(Entity, &Walker)>() {
        counts.walkers += 1;
        counts.walking += u64::from(walker.ahead().is_some());
        counts.stopped += u64::from(stopped(world, entity));
        counts.threat += u64::from(
            world
                .get::<ThreatTable>(entity)
                .is_some_and(|table| table.top().is_some()),
        );
        counts.passive += u64::from(world.get::<Stats>(entity).is_some_and(|stats| {
            stats
                .lines()
                .any(|(_, source, _)| source.starts_with("passive:"))
        }));
    }
    counts.followers = world
        .query::<(&AtPoint, &LocalOffset)>()
        .filter(|(_, local)| local.0 != LAMP_OFFSET)
        .count() as u64;
    let tally = world.get_resource::<FrayTally>();
    let rearmed = tally.map_or(0, |tally| tally.rearmed);
    counts.waves = world
        .query::<&Waves>()
        .map(|waves| waves.wave() as u64)
        .sum::<u64>()
        + rearmed * WAVES as u64;
    counts.marks = tally.map_or(0, |tally| tally.marks);
    counts
}

impl FrameCounters for FrayCounts {
    fn write(&self, world: &World, line: &mut String) {
        let now = counts(world);
        let _ = write!(
            line,
            " turrets={} walkers={} bolts={} walking={} stopped={} threat={} followers={} \
             passive={} waves={} marks={}",
            now.turrets,
            now.walkers,
            now.bolts,
            now.walking,
            now.stopped,
            now.threat,
            now.followers,
            now.passive,
            now.waves,
            now.marks
        );
    }

    fn reset(&mut self) {}
}

/// The unique's handler: its wearer's hit counted.
fn mark(world: &mut World, _call: &HandlerCall) {
    if let Some(tally) = world.get_resource_mut::<FrayTally>() {
        tally.marks += 1;
    }
}

/// The look the lean view draws for `of`, a walker's, a bolt's or a
/// lane's ground.
fn look(of: Option<&str>) -> ViewSprite {
    match of {
        Some("walker") => ViewSprite {
            half: WALKER_HALF,
            color: [220, 120, 90, 255],
            texture: ViewTexture::Rect,
        },
        Some("ground") => ViewSprite {
            half: Vec2::new((STRIP_RIGHT - STRIP_LEFT) * 0.5, STRIP_HALF_HEIGHT),
            color: [90, 90, 110, 255],
            texture: ViewTexture::Rect,
        },
        _ => ViewSprite {
            half: Vec2::splat(3.0),
            color: [140, 220, 255, 255],
            texture: ViewTexture::Disc,
        },
    }
}

fn insert_prefab(world: &mut World, id: &str, prefab: Json) {
    let prefab: PrefabData = serde_json::from_value(prefab).expect("a fray prefab");
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    world
        .resource_mut::<PrefabRegistry>()
        .insert(id.to_owned(), prefab);
}

/// The prefabs and their looks, in code: a walker for each lane, its
/// lamp, the bolt and the ground.
fn insert_prefabs(world: &mut World) {
    world.register_component_with(LOOK, |value: Json, _: &SpawnContext<'_>| {
        (look(value.get("of").and_then(Json::as_str)),)
    });
    for (lane, tag) in LANE_TAGS.iter().enumerate() {
        let heading = if lane % 2 == 0 { "right" } else { "left" };
        insert_prefab(
            world,
            &format!("{WALKER_PREFAB}_{lane}"),
            json!({
                "sprite": { "asset_id": r#gen::RECT, "z_order": 2 },
                "scale": [WALKER_HALF.x * 0.5, WALKER_HALF.y * 0.5],
                "tag": format!("{WALKER_PREFAB}_{lane}"),
                "components": {
                    "rigid_body": { "kind": "kinematic",
                                    "shape": { "kind": "aabb", "half_extents": [WALKER_HALF.x, WALKER_HALF.y] } },
                    "platformer_controller": { "run_speed": 100, "jump_speed": 300, "gravity": 1500 },
                    "walker": { "heading": heading },
                    "tags": [WALKER, tag],
                    "hurtbox": { "shape": { "circle": 12 } },
                    "health": { "max": 8, "despawn_on_death": 0 },
                    "stats": { "max_health": 8 },
                    "passives": { "tree": TREE, "allocated": ["n0", "n1"] },
                    "threat_table": { "half_life": 2, "most": 4 },
                    "cues": { "damaged": [{ "hit_stop": 0.1 }] },
                    "spawn_children": [{ "prefab": LAMP, "offset": [LAMP_OFFSET.x, LAMP_OFFSET.y] }],
                    LOOK: { "of": "walker" }
                }
            }),
        );
    }
    insert_prefab(
        world,
        LAMP,
        json!({ "tag": LAMP, "components": { "at_point": { "point": HAND } } }),
    );
    insert_prefab(
        world,
        BOLT,
        json!({ "tag": BOLT, "components": {
            "linear_motion": { "velocity": [0, 0] },
            "hitbox": { "shape": { "circle": 4 }, "damage": 0, "filter": { "all": [WALKER] } },
            "projectile": { "range": RANGE },
            LOOK: { "of": "bolt" }
        } }),
    );
    insert_prefab(
        world,
        GROUND,
        json!({ "tag": GROUND, "components": {
            "rigid_body": { "kind": "static",
                            "shape": { "kind": "aabb",
                                       "half_extents": [(STRIP_RIGHT - STRIP_LEFT) * 0.5, STRIP_HALF_HEIGHT] } },
            LOOK: { "of": "ground" }
        } }),
    );
}

/// The data: the passive tree, two linked nodes with a line each, the
/// ring's base and its unique, which names the handler.
fn insert_data(world: &mut World) {
    add_handler(world, MARK, Hook::Hit, mark);
    let tree: PassiveTree = serde_json::from_value(json!({
        "start": ["n0"],
        "nodes": {
            "n0": { "lines": [{ "stat": Stats::MAX_HEALTH, "modifier": { "add": 2 } }] },
            "n1": { "links": ["n0"], "lines": [{ "stat": "move_speed", "modifier": { "pct": 0.1 } }] }
        }
    }))
    .expect("the fray's passive tree");
    let band: ItemBase =
        serde_json::from_value(json!({ "name": "Fray band", "icon": RING, "slot": RING }))
            .expect("the fray's ring");
    let unique: Unique = serde_json::from_value(json!({
        "base": BAND, "name": "Fray Mark", "level": 1, "weight": 10,
        "handler": { "name": MARK }
    }))
    .expect("the fray's unique");
    let data = world.resource_mut::<DataRegistry>();
    data.insert(TREE, tree);
    data.insert(BAND, band);
    data.insert(MARK, unique);
}

/// A nest's schedule: three waves of `members` of its lane's walker.
fn schedule(lane: usize, members: i64) -> Waves {
    let wave = json!({ "groups": [{
        "prefab": format!("{WALKER_PREFAB}_{lane}"),
        "count": members,
        "interval": MEMBER_INTERVAL
    }] });
    serde_json::from_value(json!({ "rest": REST, "waves": vec![wave; WAVES] }))
        .expect("a nest's waves")
}

/// The lanes' ground and their nests.
fn spawn_lanes(world: &mut World, cfg: &BenchConfig) {
    let members = members(cfg);
    for (lane, &top) in LANE_TOPS.iter().enumerate() {
        let centre = Vec2::new(
            f32::midpoint(STRIP_LEFT, STRIP_RIGHT),
            top + STRIP_HALF_HEIGHT,
        );
        world
            .spawn_prefab(GROUND, centre)
            .expect("a lane's ground spawns");
        for &x in &NEST_XS {
            let waves = schedule(lane, members);
            world.spawn_with((
                Transform::from_position(Vec2::new(x, top - DROP_IN)),
                waves.clone(),
                Rearm(waves),
            ));
        }
    }
}

/// The turret's skill: a bolt at its lane's nearest walker, each 0.12 s.
fn turret_skill(lane: usize) -> Ability {
    Ability::new()
        .with_trigger(Trigger::Interval(INTERVAL))
        .with_target(AbilityTarget::Nearest {
            filter: TagFilter::new().all([LANE_TAGS[lane]]),
            range: Some(REACH),
        })
        .with_skill(Skill::new().with_damage(PHYSICAL, 4.0, 6.0))
        .with_payload(Payload::Volley(Box::new(
            Volley::new(BOLT).with_speed(SPEED).with_offset(8.0),
        )))
}

/// The turrets in turn over the lanes and their two ends, stacked up from
/// the lane's top, each wearing the unique ring.
fn spawn_turrets(world: &mut World, cfg: &BenchConfig) {
    for k in 0..cfg.int("turrets") as usize {
        let lane = k % LANES;
        let end = (k / LANES) % TURRET_XS.len();
        let stack = k / (LANES * TURRET_XS.len());
        let at = Vec2::new(
            TURRET_XS[end],
            LANE_TOPS[lane] - WALKER_HALF.y - stack as f32 * TURRET_STEP,
        );
        let turret = world.spawn_with((
            Position(at),
            Abilities::new().with(DataRef::inline(turret_skill(lane))),
            Inventory::new(1)
                .with_slot(RING, RING)
                .with_item(Item::new(BAND).with_unique(MARK, [0.0_f32; 0])),
            ViewSprite {
                half: Vec2::splat(6.0),
                color: [120, 240, 140, 255],
                texture: ViewTexture::Disc,
            },
        ));
        move_item(world, turret, ItemPlace::Cell(0), ItemPlace::worn(RING))
            .expect("a turret wears its ring");
    }
}

/// [`FRAY_REARM`]: each nest whose waves have all cleared starts its
/// schedule again.
fn rearm(world: &mut World) {
    let cleared: Vec<Entity> = world
        .query::<(Entity, &Waves, &Rearm)>()
        .filter(|(_, waves, _)| waves.is_cleared())
        .map(|(nest, _, _)| nest)
        .collect();
    for nest in cleared {
        let Some(fresh) = world.get::<Rearm>(nest).map(|rearm| rearm.0.clone()) else {
            continue;
        };
        world.insert(nest, fresh);
        if let Some(tally) = world.get_resource_mut::<FrayTally>() {
            tally.rearmed += 1;
        }
    }
}

const FRAY_REARM: &str = "fray_rearm";

/// Startup: the lean view's textures, and the hand point on its rect that
/// the lamps follow.
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink) {
    r#gen::register_view_textures(world, textures);
    world
        .resource_mut::<AssetRegistry>()
        .set_sprite_points(r#gen::RECT, BTreeMap::from([(HAND.to_owned(), [4.0, 0.0])]));
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    // The physics plugin runs the walkers' bodies over the lanes' ground
    // and snapshots each step's `PrevPosition`, which a bolt's sweep
    // starts from.
    app.add_plugin(PhysicsPlugin);
    let mut tags = vec![WALKER, PHYSICAL];
    tags.extend(LANE_TAGS);
    app.add_plugins(
        PluginSet::new()
            .with(TagsPlugin::new().with_tags(tags))
            .with(HierarchyPlugin)
            .with(HitStopPlugin)
            .with(WavesPlugin)
            .with(HealthPlugin)
            .with(PlatformerControllerPlugin)
            .with(StatsPlugin::new())
            .with(SpawnChildrenPlugin)
            .with(CuesPlugin)
            .with(LinearMotionPlugin)
            .with(AtPointPlugin)
            .with(HitPlugin)
            .with(ProjectilePlugin)
            .with(EffectsPlugin)
            .with(AbilitiesPlugin)
            .with(ItemsPlugin)
            .with(WalkerPlugin)
            .with(ThreatPlugin),
    );
    app.add_plugins(BuildPlugins::set());
    {
        let world = app.world_mut();
        world.insert_resource(KitRng::seeded(cfg.seed()));
        world.insert_resource(FrayTally::default());
        insert_data(world);
        insert_prefabs(world);
        spawn_lanes(world, cfg);
        spawn_turrets(world, cfg);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
        }
        world.insert_resource(BenchCounters::new(FrayCounts::default()));
    }
    app.on_startup(|world, renderer| startup(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<FrayCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(FRAY_REARM, rearm).after("bench_counters"),
    );
    app.set_extract_sprites(view::extract_view);
}
