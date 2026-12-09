//! `perception`: sight, hearing and sharing (8.2's first plan). A room of
//! 64 × 40 cells of 16 px, built in code at startup, with 2 × 2 pillars on
//! a lattice and a carpet 50 cells wide; pots over the carpet emit `smoke`
//! every 0.25 s, which settles on its cells as the status `smoke`, granting
//! `tile.smoke`, so `smoke` cells stay smoky, built from inline data as
//! `spread` builds its chemistry. `perceivers` bodiless perceivers on a
//! lattice look every 0.2 s, staggered, past pillars, smoke and the dark
//! (`lights` point lights over a dim ambient), hear noises and tell what
//! they sense to the others within 200 px; `walkers` players on seeded
//! closed paths each make `noises` noises a second. Judged on `perceive`
//! and `FixedUpdate`. The kit's tags, health, effects, chemistry and
//! perception plugins and the physics, which casts the sight rays, run in
//! the app's schedule with their phases; no `KitPlugins::set()`.

use std::fmt::Write as _;

use glam::{Vec2, Vec3};
use serde_json::{Value as Json, json};
use tungsten::core::{
    AmbientLight, CameraState, DataRef, DataRegistry, Entity, FilterMode, LayerKind, Light, Pcg32,
    PhysicsPlugin, Position, Stage, TileIndex, TileProps, TilemapData, TilemapInstance,
    TilemapRegistry, Transform, World, splitmix64, system,
};
use tungsten::kit::{
    ChemistryPlugin, Effect, EffectRequest, EffectsPlugin, HealthPlugin, Interaction, Noises,
    PERCEIVE, Perception, PerceptionCounts, PerceptionPlugin, Phase, Sense, TagFilter, Tags,
    TagsPlugin, make_noise,
};
use tungsten::{App, extract_tilemaps};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, Cell, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "perception",
    workload_version: 1,
    warmup: 60,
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
    Knob::int("perceivers", 24, 1, 256)
        .scaled()
        .note("Perceivers on a lattice, each looking every 0.2 s, hearing and sharing"),
    Knob::int("walkers", 4, 1, 64)
        .scaled()
        .note("Players on seeded closed paths, each making noises"),
    Knob::int("noises", 10, 1, 60).note("Noises a second each walker makes"),
    Knob::int("smoke", 1_500, 50, 1_500).note("Carpet cells the pots keep smoky, 50 a row"),
    Knob::int("lights", 28, 0, 256)
        .scaled()
        .note("Point lights over a dim ambient, on a lattice"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[
            ("perceivers", Value::Int(6)),
            ("walkers", Value::Int(2)),
            ("smoke", Value::Int(100)),
            ("lights", Value::Int(4)),
        ],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID, its size in cells and a cell's side in px.
pub(crate) const MAP: &str = "bench_sight";
const COLUMNS: u32 = 64;
const ROWS: u32 = 40;
const TILE_PX: u32 = 16;
/// The map's layers: the carpet, the pillars' art and their collision.
pub(crate) const CARPET_LAYER: usize = 0;
const ART: usize = 1;
const WALLS: usize = 2;
/// The tiles' sprites and indices.
const CARPET_SPRITE: &str = "bench_sight_carpet";
const PILLAR_SPRITE: &str = "bench_sight_pillar";
const CARPET: TileIndex = 0;
const PILLAR: TileIndex = 1;
/// The carpet: 50 columns from column 7, rows from row 5.
pub(crate) const CARPET_COLUMNS: std::ops::Range<u32> = 7..57;
pub(crate) const CARPET_TOP: u32 = 5;
/// The pots' lattice over the carpet, in cells, and their reach in px:
/// every carpet cell's centre lies within 46 px of a pot.
const POT_EVERY: u32 = 5;
const POT_REACH: f32 = 60.0;
/// The tags, the stimulus and the statuses.
const PLAYER: &str = "team.player";
const ENEMY: &str = "team.enemy";
const CARPET_TAG: &str = "carpet";
pub(crate) const SMOKE: &str = "smoke";
const SMOKE_TAG: &str = "tile.smoke";
const SMOULDERING: &str = "smouldering";
/// A noise's reach and a telling's, in px.
const NOISE_REACH: f32 = 320.0;
const SHARE_REACH: f32 = 200.0;
/// The ambient light, below the sight's dark threshold of 0.2, and a
/// light's reach.
const AMBIENT: f32 = 0.08;
const LIGHT_REACH: f32 = 120.0;
/// The seed's salt for the walkers' paths.
const PATH_SALT: u64 = 0x7065_7263_6570_7400;
/// The bench's systems: the walkers' steps and noises, before the looks,
/// and the frame's looks tallied after its steps.
const WALK: &str = "perception_walk";
const TALLY: &str = "perception_tally";

fn row(_cfg: &BenchConfig) -> &'static str {
    "perception"
}

/// The carpet's rows for `smoke` cells.
pub(crate) fn carpet_rows(smoke: i64) -> u32 {
    (smoke as u32).div_ceil(CARPET_COLUMNS.len() as u32)
}

fn derived(cfg: &BenchConfig) -> Json {
    let rows = carpet_rows(cfg.int("smoke"));
    json!({
        "cells": [COLUMNS, ROWS],
        "cell": TILE_PX,
        "carpet": [CARPET_COLUMNS.len(), rows],
        "pots": pots(rows).len(),
        "noises_a_second": cfg.int("walkers") * cfg.int("noises"),
    })
}

/// A 2 × 2 pillar's cells: a lattice over the room.
fn pillar(col: u32, row: u32) -> bool {
    let lattice = |at: u32, first: u32, every: u32| at >= first && (at - first) % every < 2;
    lattice(col, 4, 10) && lattice(row, 3, 9)
}

/// Cell `(col, row)`'s centre in world px.
fn centre(col: u32, row: u32) -> Vec2 {
    (Vec2::new(col as f32, row as f32) + 0.5) * TILE_PX as f32
}

/// The room's size in px.
fn room() -> Vec2 {
    Vec2::new(COLUMNS as f32, ROWS as f32) * TILE_PX as f32
}

/// The pots' points over a carpet of `rows` rows.
fn pots(rows: u32) -> Vec<Vec2> {
    let mut points = Vec::new();
    for block_row in 0..rows.div_ceil(POT_EVERY) {
        for col in CARPET_COLUMNS.step_by(POT_EVERY as usize) {
            points.push(centre(col + 2, CARPET_TOP + block_row * POT_EVERY + 2));
        }
    }
    points
}

/// The startup hook's World part at `cfg`, for the counter guard, which
/// runs no renderer: the lean view's textures, then the room's.
#[cfg(test)]
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink, cfg: &BenchConfig) {
    r#gen::register_view_textures(world, textures);
    place_room(world, textures, carpet_rows(cfg.int("smoke")));
}

/// The room: the carpet, `rows` rows of it, and the pillars, registered
/// after manifest composition, which replaces the registry, and placed at
/// the origin; the tiles' art registered on one page.
fn place_room(world: &mut World, textures: &mut dyn TextureSink, rows: u32) {
    let cells = [
        Cell {
            id: CARPET_SPRITE.to_string(),
            rgba: r#gen::tile_rgba(0, TILE_PX),
        },
        Cell {
            id: PILLAR_SPRITE.to_string(),
            rgba: r#gen::tile_rgba(1, TILE_PX),
        },
    ];
    r#gen::register_atlas(world, textures, FilterMode::Nearest, TILE_PX, &cells);
    let mut map = TilemapData::new(TILE_PX, TILE_PX, COLUMNS, ROWS);
    let carpet = map.add_tile(CARPET_SPRITE.to_string());
    let pillar_tile = map.add_tile(PILLAR_SPRITE.to_string());
    debug_assert_eq!((carpet, pillar_tile), (CARPET, PILLAR));
    let mut props = TileProps::default();
    props.material = Some(CARPET_TAG.to_owned());
    map.set_tile_props(CARPET, props);
    let layers = (
        map.add_layer("carpet", LayerKind::Render),
        map.add_layer("art", LayerKind::Render),
        map.add_layer("walls", LayerKind::Collision),
    );
    debug_assert_eq!(layers, (CARPET_LAYER, ART, WALLS));
    for row in CARPET_TOP..CARPET_TOP + rows {
        for col in CARPET_COLUMNS {
            map.set_tile(CARPET_LAYER, col, row, CARPET);
        }
    }
    for row in 0..ROWS {
        for col in 0..COLUMNS {
            if pillar(col, row) {
                map.set_tile(ART, col, row, PILLAR);
                map.set_tile(WALLS, col, row, PILLAR);
            }
        }
    }
    world
        .get_resource_mut::<TilemapRegistry>()
        .expect("TilemapRegistry resource missing")
        .insert(MAP.to_string(), map);
    let entity = world.spawn();
    world.insert(entity, TilemapInstance::new(MAP, Vec2::ZERO));
}

/// The `bench:` counters, read from the frame's final state: the
/// perceivers, the looks this frame, the noises made and heard
/// (cumulative) and dropped, and the perceivers holding a sighting younger
/// than a look's interval and holding a telling.
#[derive(Debug, Default)]
pub(crate) struct PerceptionBenchCounts {
    pub(crate) looks: u64,
    before: u64,
    pub(crate) noises: u64,
}

impl FrameCounters for PerceptionBenchCounts {
    fn write(&self, world: &World, line: &mut String) {
        let (mut perceivers, mut seeing, mut told) = (0_u32, 0_u32, 0_u32);
        for perception in world.query::<&Perception>() {
            perceivers += 1;
            let memory = perception.memory();
            seeing += u32::from(
                memory
                    .iter()
                    .any(|record| record.sense() == Sense::Seen && record.age() < 0.2),
            );
            told += u32::from(memory.iter().any(|record| record.sense() == Sense::Told));
        }
        let heard = world
            .get_resource::<PerceptionCounts>()
            .map_or(0, PerceptionCounts::heard);
        let dropped = world.get_resource::<Noises>().map_or(0, Noises::dropped);
        let _ = write!(
            line,
            " perceivers={perceivers} looks={} noises={} heard={heard} dropped={dropped} \
             seeing={seeing} told={told}",
            self.looks, self.noises
        );
    }

    fn reset(&mut self) {}
}

/// [`TALLY`], after the frame's steps: the looks it ran.
fn tally(world: &mut World) {
    let looks = world
        .get_resource::<PerceptionCounts>()
        .map_or(0, PerceptionCounts::looks);
    let counts = &mut world
        .resource_mut::<BenchCounters<PerceptionBenchCounts>>()
        .counts;
    counts.looks = looks - counts.before;
    counts.before = looks;
}

/// A walker: its entity, its path's phase and frequencies, and its noises'
/// offset in steps.
struct Walker {
    entity: Entity,
    phase: Vec2,
    omega: Vec2,
    offset: u64,
}

/// The walkers' system state: each walker, the steps between a walker's
/// noises and the step count.
struct Walk {
    walkers: Vec<Walker>,
    every: u64,
    step: u64,
}

impl Walk {
    /// Where a walker of `phase` and `omega` stands at the current step:
    /// over the whole room, through the smoke, the light and the dark.
    fn at(&self, phase: Vec2, omega: Vec2) -> Vec2 {
        let t = self.step as f32 / 60.0;
        let angle = omega * t + phase;
        let half = room() * 0.5 - Vec2::splat(TILE_PX as f32);
        room() * 0.5 + half * Vec2::new(angle.x.sin(), angle.y.sin())
    }

    /// Moves each walker along its path and makes its noise on its steps.
    fn run(&mut self, world: &mut World) {
        let mut made = 0;
        for i in 0..self.walkers.len() {
            let at = self.at(self.walkers[i].phase, self.walkers[i].omega);
            let walker = &self.walkers[i];
            if let Some(position) = world.get_mut::<Position>(walker.entity) {
                position.0 = at;
            }
            if (self.step + walker.offset).is_multiple_of(self.every) {
                make_noise(world, at, NOISE_REACH, Some(walker.entity));
                made += 1;
            }
        }
        if made > 0
            && let Some(state) = world.get_resource_mut::<BenchCounters<PerceptionBenchCounts>>()
        {
            state.counts.noises += made;
        }
        self.step += 1;
    }
}

/// The walkers on their seeded paths, their noises staggered.
fn spawn_walkers(world: &mut World, cfg: &BenchConfig) -> Walk {
    let walkers = cfg.int("walkers") as u64;
    let every = (60 / cfg.int("noises")).max(1) as u64;
    let mut rng = Pcg32::seeded(splitmix64(cfg.seed() ^ PATH_SALT));
    let mut walk = Walk {
        walkers: Vec::with_capacity(walkers as usize),
        every,
        step: 0,
    };
    for w in 0..walkers {
        let phase = Vec2::new(
            rng.next_range(0.0, std::f32::consts::TAU),
            rng.next_range(0.0, std::f32::consts::TAU),
        );
        let omega = Vec2::new(rng.next_range(0.5, 1.0), rng.next_range(0.5, 1.0));
        let entity = world.spawn_with((
            Position(walk.at(phase, omega)),
            Tags::new([PLAYER]),
            ViewSprite {
                half: Vec2::splat(5.0),
                color: [240, 208, 96, 255],
                texture: ViewTexture::Disc,
            },
        ));
        walk.walkers.push(Walker {
            entity,
            phase,
            omega,
            offset: w * every / walkers,
        });
    }
    walk
}

/// `count` points on a lattice of about the room's aspect, each at a
/// lattice cell's centre: 24 fill six columns of four rows, so every point
/// of the room lies within 120 px of one.
fn lattice(count: i64) -> impl Iterator<Item = Vec2> {
    let size = room();
    let columns = ((count as f32 * size.x / size.y).sqrt().round() as i64).max(1);
    let rows = (count + columns - 1) / columns;
    let pitch = Vec2::new(size.x / columns as f32, size.y / rows as f32);
    (0..count).map(move |index| {
        Vec2::new(
            (index % columns) as f32 + 0.5,
            (index / columns) as f32 + 0.5,
        ) * pitch
    })
}

/// The perceivers, the lights and the pots, each pot smouldering.
fn spawn_field(world: &mut World, cfg: &BenchConfig) {
    let players = TagFilter::new().any([PLAYER]);
    for at in lattice(cfg.int("perceivers")) {
        let perception = Perception::new()
            .with_sight(320.0, players.clone())
            .with_smoke(TagFilter::new().any([SMOKE_TAG]))
            .with_dark(0.2, 48.0)
            .with_hearing(Some(players.clone()), 1.0)
            .with_share(SHARE_REACH, TagFilter::new().any([ENEMY]));
        world.spawn_with((
            Position(at),
            Tags::new([ENEMY]),
            perception,
            ViewSprite {
                half: Vec2::splat(5.0),
                color: [240, 96, 96, 255],
                texture: ViewTexture::Disc,
            },
        ));
    }
    for at in lattice(cfg.int("lights")) {
        world.spawn_with((
            Transform::from_position(at),
            Light::point(Vec3::new(1.0, 0.85, 0.6), LIGHT_REACH),
        ));
    }
    for at in pots(carpet_rows(cfg.int("smoke"))) {
        let pot = world.spawn_with((Position(at),));
        EffectRequest::new(pot, DataRef::by_id(SMOULDERING)).apply(world);
    }
}

/// The statuses and the rule, in code: `smouldering` sending `smoke` 1
/// within the pots' reach every 0.25 s, `smoke` lasting 4 s and granting
/// `tile.smoke`, and `smoke` on a `carpet` cell applying it.
fn insert_data(world: &mut World) {
    let rule: Interaction = serde_json::from_value(json!({
        "stimulus": SMOKE, "on": { "all": [CARPET_TAG] },
        "outputs": [{ "apply": { "status": SMOKE } }]
    }))
    .expect("the smoke rule");
    let data = world.resource_mut::<DataRegistry>();
    data.insert(
        SMOULDERING,
        Effect::new().with_emit(SMOKE, 1.0, POT_REACH, 0.25),
    );
    data.insert(
        SMOKE,
        Effect::new().with_duration(4.0).with_grant([SMOKE_TAG]),
    );
    data.insert("smoke_settles", rule);
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugin(PhysicsPlugin);
    app.add_plugin(TagsPlugin::new().with_tags([PLAYER, ENEMY, CARPET_TAG, SMOKE, SMOKE_TAG]));
    app.add_plugin(HealthPlugin);
    app.add_plugin(EffectsPlugin);
    app.add_plugin(ChemistryPlugin::new());
    app.add_plugin(PerceptionPlugin);
    let mut walk = {
        let world = app.world_mut();
        insert_data(world);
        spawn_field(world, cfg);
        let walk = spawn_walkers(world, cfg);
        world.insert_resource(AmbientLight(Vec3::splat(AMBIENT)));
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            let size = room();
            let zoom = (VIEWPORT.x / size.x).min(VIEWPORT.y / size.y);
            *camera = CameraState {
                position: size * 0.5 - VIEWPORT / zoom * 0.5,
                zoom,
                rotation: 0.0,
                ..CameraState::new()
            };
        }
        world.insert_resource(BenchCounters::new(PerceptionBenchCounts::default()));
        walk
    };
    let rows = carpet_rows(cfg.int("smoke"));
    app.on_startup(move |world, renderer| {
        r#gen::register_view_textures(world, renderer);
        place_room(world, renderer, rows);
    });
    app.add_system_to(
        Stage::PreUpdate,
        system(
            "bench_counters",
            bench_counters_system::<PerceptionBenchCounts>,
        ),
    );
    app.add_system_to(
        Phase::Tick.stage(),
        Phase::Tick.join(system(WALK, move |world: &mut World| walk.run(world)).before(PERCEIVE)),
    );
    app.add_system_to(Stage::Update, system(TALLY, tally));
    app.set_extract_sprites(|world| {
        let mut batches = extract_tilemaps(world);
        batches.extend(view::extract_view(world));
        batches
    });
}
