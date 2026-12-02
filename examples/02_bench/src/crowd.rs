//! `crowd`: two crowds crossing through one gate (8.14's first plan). A
//! field of 240 × 135 cells of 16 px, built in code at startup, walled round
//! its border and down its middle two cells thick, with a gate of `gate`
//! cells at its middle rows; `agents` kinematic circles (radius 5) at 60 px/s,
//! half each side: each side's first eight in a column at the gate's mouth,
//! the rest on seeded points over its half. Each follows a flow navigator
//! toward a point on the far side and steers by the pattern `bench_crowd`:
//! its path, separation at 12 px, the walls, a queue, a passing side and the
//! layer `crowding` (from every agent, 48 px) as danger at half weight, at
//! tolerance 0.25: at full weight the layer, which counts each agent's own
//! disc, fills at the gate's mouth and the columns stand there.
//! A bench system turns an agent back 320 px past the middle, so the gate
//! carries traffic both ways all run. `AiDetail` inserted and the camera on
//! the gate, so agents away from it are far. Judged on `steer`,
//! `neighbours`, `influence` and `navigate`. The kit's physics, tags, mover,
//! navigation, pattern and influence plugins run in the app's schedule with
//! their phases; no `KitPlugins::set()`. The layer's and the pattern's data
//! are staged at startup, after manifest composition, from files in the
//! OS's temp folder.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::{
    Bundle, CameraState, Collider, Entity, FilterMode, LayerKind, Pcg32, PhysicsPlugin, Position,
    RigidBodyBundle, Stage, StagedLoad, TileIndex, TilemapData, TilemapInstance, TilemapRegistry,
    World, splitmix64, system,
};
use tungsten::kit::{
    AiDetail, CrowdCounts, InfluencePlugin, Intent, NavGoal, NavPlugin, Navigator, Pattern,
    PatternPlugin, Phase, Tags, TagsPlugin, TopDownMover, TopDownMoverPlugin, navigate,
};
use tungsten::{App, WindowSize, extract_tilemaps};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, Cell, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "crowd",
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
    Knob::int("agents", 400, 2, 5_000)
        .scaled()
        .note("Agents, half each side of the wall, each crossing to the far side and back"),
    Knob::int("gate", 6, 0, 20).note("The gate's cells in the wall; 0 shuts it"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("agents", Value::Int(60)), ("gate", Value::Int(4))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID, its size in cells and a cell's side in px.
const MAP: &str = "bench_crowd";
const COLUMNS: u32 = 240;
const ROWS: u32 = 135;
const TILE_PX: u32 = 16;
/// The middle wall's two columns, either side of [`MIDDLE`].
const WALL_COLUMNS: [u32; 2] = [119, 120];
/// The field's middle line in px: an agent crosses it through the gate.
const MIDDLE: f32 = 1_920.0;
/// The middle wall's half thickness in px.
const WALL_HALF: f32 = 16.0;
/// From the middle line, the px an agent's centre is past once its disc is
/// clear of the wall: it has crossed when it clears the far face.
const CLEAR: f32 = WALL_HALF + AGENT_RADIUS;
/// The field's size in px.
const FIELD: Vec2 = Vec2::new(3_840.0, 2_160.0);
/// The map's layers: the drawn walls and the collision walls.
const ART: usize = 0;
const WALLS: usize = 1;
/// The wall tile's sprite and its index in the map's tiles.
const WALL_SPRITE: &str = "bench_crowd_wall";
const WALL: TileIndex = 0;
/// The tag the bench declares, its agents'.
const AGENT: &str = "bench.agent";
/// The agents' pattern and the layer it reads.
const CROWD: &str = "bench_crowd";
const CROWDING: &str = "crowding";
/// The navigators' goals, a quarter of the field in from either end.
const WEST_GOAL: Vec2 = Vec2::new(960.0, 1_080.0);
const EAST_GOAL: Vec2 = Vec2::new(2_880.0, 1_080.0);
/// Past the middle by this many px an agent turns back.
const TURN: f32 = 320.0;
/// An agent's pace in px a second and its radius in px.
const AGENT_SPEED: f32 = 60.0;
const AGENT_RADIUS: f32 = 5.0;
/// The agents a side in a column at the gate's mouth, and their spacing.
const COLUMN: usize = 8;
const COLUMN_STEP: f32 = 12.0;
/// The seed's salt for the agents' starts.
const START_SALT: u64 = 0x6372_6f77_645f_7374;
/// The bench's systems: the frame's start, before the steps, and the
/// crossings, once a step after its motion.
const FRAME: &str = "crowd_frame";
const CROSS: &str = "crowd_cross";

fn row(_cfg: &BenchConfig) -> &'static str {
    "crowd"
}

fn gate(cfg: &BenchConfig) -> u32 {
    cfg.int("gate") as u32
}

fn derived(cfg: &BenchConfig) -> Json {
    json!({
        "cells": [COLUMNS, ROWS],
        "cell": TILE_PX,
        "gate_px": gate(cfg) * TILE_PX,
        "turn": TURN,
    })
}

/// The gate's first row: `gate` rows at the field's middle, half a cell
/// above its middle row's centre when `gate` is even.
fn gate_start(gate: u32) -> u32 {
    (ROWS - gate) / 2
}

/// The gate's centre in px: its rows' middle on the middle line.
fn gate_centre(gate: u32) -> Vec2 {
    let start = gate_start(gate) as f32 * TILE_PX as f32;
    Vec2::new(MIDDLE, start + gate as f32 * TILE_PX as f32 * 0.5)
}

/// Whether `(col, row)` is a wall cell: the border, or the middle wall
/// outside the gate's rows.
fn wall(col: u32, row: u32, gate: u32) -> bool {
    let start = gate_start(gate);
    col == 0
        || row == 0
        || col == COLUMNS - 1
        || row == ROWS - 1
        || (WALL_COLUMNS.contains(&col) && !(start..start + gate).contains(&row))
}

/// The layer's and the pattern's data, written and staged.
fn load_data(world: &mut World) -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!(
        "tungsten-bench-crowd-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir)?;
    let layer = json!({ "from": { "any": [AGENT] }, "radius": 48 });
    let crowd = json!({ "tolerance": 0.25, "contributors": [
        { "path": {} },
        { "separation": { "radius": 12 } },
        { "walls": {} },
        { "queue": {} },
        { "pass": {} },
        { "influence": { "layer": CROWDING, "weight": 0.5 } }
    ] });
    let layer_path = dir.join(format!("influence.{CROWDING}.json"));
    let crowd_path = dir.join(format!("patterns.{CROWD}.json"));
    let staged = std::fs::write(&layer_path, serde_json::to_string_pretty(&layer)?)
        .and_then(|()| std::fs::write(&crowd_path, serde_json::to_string_pretty(&crowd)?))
        .map_err(anyhow::Error::from)
        .and_then(|()| {
            let mut staged = StagedLoad::new();
            staged.add_data(world, "influence", CROWDING, &layer_path)?;
            staged.add_data(world, "patterns", CROWD, &crowd_path)?;
            Ok(staged)
        });
    let _ = std::fs::remove_dir_all(&dir);
    staged?
        .commit(world)
        .map_err(|error| anyhow::anyhow!("{error}"))
}

/// The startup hook's World part at `cfg`, for the counter guard, which
/// runs no renderer.
#[cfg(test)]
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink, cfg: &BenchConfig) {
    place_field(world, textures, gate(cfg));
}

/// The field: the walls in both layers, registered after manifest
/// composition, which replaces the registry, and placed at the origin; the
/// wall's art on one page. The data staged.
fn place_field(world: &mut World, textures: &mut dyn TextureSink, gate: u32) {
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
            if wall(col, row, gate) {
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
    load_data(world).expect("the crowd's data loads");
}

/// An agent's way: whether it heads east, and which side of the wall it
/// last stood clear of.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Crosser {
    east: bool,
    west_of: bool,
}

/// The run's state: the crossings so far, the steps since the last one (or
/// since the start) and the steers before this frame.
#[derive(Debug, Default)]
pub(crate) struct CrowdState {
    pub(crate) crossed: u64,
    pub(crate) stalled: u64,
    pub(crate) steered_before: u64,
}

/// The `bench:` counters, read from the frame's final state: the agents,
/// the far ones at the index's last build, the crossings so far, the steps
/// since the last and the steers this frame.
#[derive(Debug, Default)]
pub(crate) struct CrowdBenchCounts;

impl FrameCounters for CrowdBenchCounts {
    fn write(&self, world: &World, line: &mut String) {
        let agents = world.query::<&Pattern>().count();
        let counts = world
            .get_resource::<CrowdCounts>()
            .copied()
            .unwrap_or_default();
        let (crossed, stalled, before) = world
            .get_resource::<CrowdState>()
            .map_or((0, 0, 0), |state| {
                (state.crossed, state.stalled, state.steered_before)
            });
        let _ = write!(
            line,
            " agents={agents} far={} crossed={crossed} stalled={stalled} steered={}",
            counts.far(),
            counts.steered().saturating_sub(before)
        );
    }

    fn reset(&mut self) {}
}

/// [`FRAME`], once a frame before its steps, after the counters: the
/// steers so far noted.
fn frame(world: &mut World) {
    let steered = world
        .get_resource::<CrowdCounts>()
        .map_or(0, CrowdCounts::steered);
    if let Some(state) = world.get_resource_mut::<CrowdState>() {
        state.steered_before = steered;
    }
}

/// [`CROSS`], once a step after its motion: each agent clear of the wall on
/// the other side from where it last stood clear counted, so one wavering
/// in the gate counts nothing; the steps since the last crossing kept; and
/// each agent [`TURN`] px past the middle sent back the other way.
fn cross() -> impl FnMut(&mut World) + 'static {
    let mut turned: Vec<(Entity, Vec2)> = Vec::new();
    move |world| {
        turned.clear();
        let mut crossings = 0;
        for (entity, position, crosser) in world.query_mut::<(Entity, &Position, &mut Crosser)>() {
            let x = position.0.x;
            let clear = if x < MIDDLE - CLEAR {
                Some(true)
            } else if x > MIDDLE + CLEAR {
                Some(false)
            } else {
                None
            };
            if clear.is_some_and(|west_of| west_of != crosser.west_of) {
                crosser.west_of = !crosser.west_of;
                crossings += 1;
            }
            let past = if crosser.east {
                position.0.x > MIDDLE + TURN
            } else {
                position.0.x < MIDDLE - TURN
            };
            if past {
                crosser.east = !crosser.east;
                turned.push((entity, if crosser.east { EAST_GOAL } else { WEST_GOAL }));
            }
        }
        for &(entity, goal) in &turned {
            navigate(world, entity, NavGoal::point(goal));
        }
        if let Some(state) = world.get_resource_mut::<CrowdState>() {
            state.crossed += crossings;
            state.stalled = if crossings > 0 { 0 } else { state.stalled + 1 };
        }
    }
}

/// The agents: alternately west and east, each side's first [`COLUMN`] in
/// a column at the gate's mouth, the rest at seeded points over its half
/// inside the walls, each after the far side's goal.
fn spawn_agents(world: &mut World, cfg: &BenchConfig) {
    let agents = cfg.int("agents") as usize;
    let mut rng = Pcg32::seeded(splitmix64(cfg.seed() ^ START_SALT));
    let mouth = gate_centre(gate(cfg));
    let edge = TILE_PX as f32 + AGENT_RADIUS;
    let half = MIDDLE - WALL_HALF - AGENT_RADIUS - edge;
    for i in 0..agents {
        let east = i % 2 == 0;
        let toward = if east { 1.0 } else { -1.0 };
        let k = i / 2;
        let at = if k < COLUMN {
            let back = WALL_HALF + AGENT_RADIUS + 2.0 + k as f32 * COLUMN_STEP;
            Vec2::new(MIDDLE - toward * back, mouth.y)
        } else {
            let x = edge + rng.next_f32_unit() * half;
            let y = edge + rng.next_f32_unit() * (FIELD.y - 2.0 * edge);
            Vec2::new(if east { x } else { FIELD.x - x }, y)
        };
        let goal = if east { EAST_GOAL } else { WEST_GOAL };
        let body = RigidBodyBundle::kinematic(Position(at), Collider::circle(AGENT_RADIUS));
        world.spawn_with(
            body.with((
                TopDownMover::new(AGENT_SPEED),
                Intent::default(),
                Navigator::new(NavGoal::point(goal))
                    .with_flow()
                    .with_arrive(24.0),
                Pattern::new(CROWD),
                Tags::new([AGENT]),
                Crosser {
                    east,
                    west_of: east,
                },
                ViewSprite {
                    half: Vec2::splat(AGENT_RADIUS),
                    color: if east {
                        [220, 120, 90, 255]
                    } else {
                        [90, 160, 220, 255]
                    },
                    texture: ViewTexture::Disc,
                },
            )),
        );
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    let gate = gate(cfg);
    app.add_plugin(PhysicsPlugin);
    app.add_plugin(TagsPlugin::new().with_tags([AGENT]));
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    app.add_plugin(PatternPlugin);
    app.add_plugin(InfluencePlugin);
    {
        let world = app.world_mut();
        spawn_agents(world, cfg);
        world.insert_resource(AiDetail::new());
        world.insert_resource(CrowdState::default());
        let window = world
            .get_resource::<WindowSize>()
            .map_or(FIELD * 0.5, |size| {
                Vec2::new(size.width as f32, size.height as f32)
            });
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
            camera.position = gate_centre(gate) - window * 0.5;
        }
        world.insert_resource(BenchCounters::new(CrowdBenchCounts));
    }
    app.on_startup(move |world, renderer| place_field(world, renderer, gate));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<CrowdBenchCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(FRAME, frame).after("bench_counters"),
    );
    app.add_system_to(
        Phase::Overlap.stage(),
        Phase::Overlap.join(system(CROSS, cross())),
    );
    app.set_extract_sprites(|world| {
        let mut batches = extract_tilemaps(world);
        batches.extend(view::extract_view(world));
        batches
    });
}
