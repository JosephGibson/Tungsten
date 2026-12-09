//! `surround`: a pack of attackers surrounding one target (8.14's first
//! plan, A25). A field of 80 × 45 cells of 24 px, built in code at startup,
//! with a border wall; a bodiless target orbiting the field's centre at
//! 160 px and 0.4 rad/s, with a `surround` of rings of 8 at 40 px, 16 at
//! 80 px and 24 at 120 px; `attackers` kinematic circles (radius 6) at
//! 90 px/s on seeded points, each steering by the pattern `bench_pack`: its
//! `surround` of the target, waiting 200 px off with no free slot,
//! separation at 14 px and the walls. No `AiDetail`: every attacker near, as
//! the ARPG's in view. Judged on `steer`, `neighbours` and
//! `top_down_mover`. The kit's physics, tags, mover, navigation and pattern
//! plugins run in the app's schedule with their phases; no
//! `KitPlugins::set()`. The pattern's data is staged at startup, after
//! manifest composition, from a file in the OS's temp folder.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::{
    Bundle, CameraState, Collider, Entity, FilterMode, LayerKind, Pcg32, PhysicsPlugin, Position,
    RigidBodyBundle, Stage, StagedLoad, TileIndex, TilemapData, TilemapInstance, TilemapRegistry,
    World, splitmix64, system,
};
use tungsten::kit::{
    CrowdCounts, Intent, NavPlugin, Pattern, PatternPlugin, Surround, SurroundRing, Tags,
    TagsPlugin, TopDownMover, TopDownMoverPlugin,
};
use tungsten::{App, extract_tilemaps};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, Cell, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "surround",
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
    Knob::int("attackers", 120, 1, 1_000)
        .scaled()
        .note("Attackers on seeded points, each taking a slot about the target or waiting"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("attackers", Value::Int(24))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID, its size in cells and a cell's side in px: the viewport
/// exactly.
const MAP: &str = "bench_surround";
const COLUMNS: u32 = 80;
const ROWS: u32 = 45;
const TILE_PX: u32 = 24;
/// The map's layers: the drawn walls and the collision walls.
const ART: usize = 0;
const WALLS: usize = 1;
/// The wall tile's sprite and its index in the map's tiles.
const WALL_SPRITE: &str = "bench_surround_wall";
const WALL: TileIndex = 0;
/// The tags the bench declares.
const TARGET: &str = "bench.target";
const ATTACKER: &str = "bench.attacker";
/// The attackers' pattern.
const PACK: &str = "bench_pack";
/// The target's orbit about the field's centre: its radius in px and its
/// rate in radians a second.
const ORBIT: f32 = 160.0;
const RATE: f32 = 0.4;
/// The target's rings: slots and radius in px each.
const RINGS: [(u16, f32); 3] = [(8, 40.0), (16, 80.0), (24, 120.0)];
/// An attacker's pace in px a second and its radius in px.
const ATTACKER_SPEED: f32 = 90.0;
const ATTACKER_RADIUS: f32 = 6.0;
/// The seed's salt for the attackers' starts.
const START_SALT: u64 = 0x7375_7272_6f75_6e64;
/// The bench's systems: the frame's start, before the steps.
const FRAME: &str = "surround_frame";

fn row(_cfg: &BenchConfig) -> &'static str {
    "surround"
}

/// The slots the target's rings hold.
pub(crate) fn slots() -> u64 {
    RINGS.iter().map(|&(slots, _)| u64::from(slots)).sum()
}

fn derived(_cfg: &BenchConfig) -> Json {
    json!({
        "cells": [COLUMNS, ROWS],
        "cell": TILE_PX,
        "orbit": ORBIT,
        "slots": slots(),
    })
}

/// Whether `(col, row)` is a border cell: the wall.
fn border(col: u32, row: u32) -> bool {
    col == 0 || row == 0 || col == COLUMNS - 1 || row == ROWS - 1
}

/// The target's point at `frame`: round its orbit at its rate.
fn orbit_point(frame: u64) -> Vec2 {
    let angle = frame as f32 / 60.0 * RATE;
    VIEWPORT * 0.5 + Vec2::new(angle.cos(), angle.sin()) * ORBIT
}

/// The attackers' pattern, written and staged.
fn load_data(world: &mut World) -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!(
        "tungsten-bench-surround-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir)?;
    let pack = json!({ "contributors": [
        { "surround": { "of": { "nearest": { "any": [TARGET] } }, "wait": 200 } },
        { "separation": { "radius": 14 } },
        { "walls": {} }
    ] });
    let path = dir.join(format!("patterns.{PACK}.json"));
    let staged = std::fs::write(&path, serde_json::to_string_pretty(&pack)?)
        .map_err(anyhow::Error::from)
        .and_then(|()| {
            let mut staged = StagedLoad::new();
            staged.add_data(world, "patterns", PACK, &path)?;
            Ok(staged)
        });
    let _ = std::fs::remove_dir_all(&dir);
    staged?
        .commit(world)
        .map_err(|error| anyhow::anyhow!("{error}"))
}

/// The field: the border wall in both layers, registered after manifest
/// composition, which replaces the registry, and placed at the origin; the
/// wall's art on one page. The pattern staged.
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink) {
    r#gen::register_view_textures(world, textures);
    let cells = [Cell {
        id: WALL_SPRITE.to_string(),
        rgba: r#gen::tile_rgba(1, TILE_PX),
    }];
    r#gen::register_atlas(world, textures, FilterMode::Nearest, TILE_PX, &cells);
    let mut map = TilemapData::new(TILE_PX, TILE_PX, COLUMNS, ROWS);
    let tile = map.add_tile(WALL_SPRITE.to_string());
    debug_assert_eq!(tile, WALL);
    let art = map.add_layer("art", LayerKind::Render);
    let walls = map.add_layer("walls", LayerKind::Collision);
    debug_assert_eq!((art, walls), (ART, WALLS));
    for row in 0..ROWS {
        for col in 0..COLUMNS {
            if border(col, row) {
                map.set_tile(ART, col, row, WALL);
                map.set_tile(WALLS, col, row, WALL);
            }
        }
    }
    world
        .get_resource_mut::<TilemapRegistry>()
        .expect("TilemapRegistry resource missing")
        .insert(MAP.to_string(), map);
    let entity = world.spawn();
    world.insert(entity, TilemapInstance::new(MAP, Vec2::ZERO));
    load_data(world).expect("the surround's data loads");
}

/// The run's state: the frames begun and the steers before this frame.
#[derive(Debug, Default)]
pub(crate) struct SurroundState {
    pub(crate) frame: u64,
    pub(crate) steered_before: u64,
}

/// The `bench:` counters, read from the frame's final state: the
/// attackers, the slots held and the steers this frame.
#[derive(Debug, Default)]
pub(crate) struct SurroundCounts;

impl FrameCounters for SurroundCounts {
    fn write(&self, world: &World, line: &mut String) {
        let attackers = world.query::<&Pattern>().count();
        let counts = world
            .get_resource::<CrowdCounts>()
            .copied()
            .unwrap_or_default();
        let before = world
            .get_resource::<SurroundState>()
            .map_or(0, |state| state.steered_before);
        let _ = write!(
            line,
            " attackers={attackers} slotted={} steered={}",
            counts.slotted(),
            counts.steered().saturating_sub(before)
        );
    }

    fn reset(&mut self) {}
}

/// [`FRAME`], once a frame before its steps, after the counters: the
/// steers so far noted and the target one frame on round its orbit.
fn frame(world: &mut World) {
    let steered = world
        .get_resource::<CrowdCounts>()
        .map_or(0, CrowdCounts::steered);
    let Some(state) = world.get_resource_mut::<SurroundState>() else {
        return;
    };
    state.frame += 1;
    state.steered_before = steered;
    let at = orbit_point(state.frame);
    let targets: Vec<_> = world
        .query::<(Entity, &Surround)>()
        .map(|(entity, _)| entity)
        .collect();
    for target in targets {
        if let Some(position) = world.get_mut::<Position>(target) {
            position.0 = at;
        }
    }
}

/// The attackers at seeded points inside the wall, clear of the target's
/// outer ring at its start.
fn spawn_attackers(world: &mut World, cfg: &BenchConfig) {
    let attackers = cfg.int("attackers") as usize;
    let mut rng = Pcg32::seeded(splitmix64(cfg.seed() ^ START_SALT));
    let inner = VIEWPORT - 2.0 * (TILE_PX as f32 + ATTACKER_RADIUS);
    let start = orbit_point(0);
    let mut placed = 0;
    while placed < attackers {
        let at = Vec2::new(
            TILE_PX as f32 + ATTACKER_RADIUS + rng.next_f32_unit() * inner.x,
            TILE_PX as f32 + ATTACKER_RADIUS + rng.next_f32_unit() * inner.y,
        );
        if at.distance(start) < RINGS[2].1 + 2.0 * ATTACKER_RADIUS {
            continue;
        }
        let body = RigidBodyBundle::kinematic(Position(at), Collider::circle(ATTACKER_RADIUS));
        world.spawn_with(body.with((
            TopDownMover::new(ATTACKER_SPEED),
            Intent::default(),
            Pattern::new(PACK),
            Tags::new([ATTACKER]),
            ViewSprite {
                half: Vec2::splat(ATTACKER_RADIUS),
                color: [220, 120, 90, 255],
                texture: ViewTexture::Disc,
            },
        )));
        placed += 1;
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugin(PhysicsPlugin);
    app.add_plugin(TagsPlugin::new().with_tags([TARGET, ATTACKER]));
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    app.add_plugin(PatternPlugin);
    {
        let world = app.world_mut();
        world.spawn_with((
            Position(orbit_point(0)),
            Tags::new([TARGET]),
            Surround::new(RINGS.map(|(slots, radius)| SurroundRing::new(slots, radius))),
            ViewSprite {
                half: Vec2::splat(8.0),
                color: [120, 220, 140, 255],
                texture: ViewTexture::Rect,
            },
        ));
        spawn_attackers(world, cfg);
        world.insert_resource(SurroundState::default());
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
        }
        world.insert_resource(BenchCounters::new(SurroundCounts));
    }
    app.on_startup(|world, renderer| startup(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<SurroundCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(FRAME, frame).after("bench_counters"),
    );
    app.set_extract_sprites(|world| {
        let mut batches = extract_tilemaps(world);
        batches.extend(view::extract_view(world));
        batches
    });
}
