//! `navigation`: grids, searches and flow fields (8.2's first plan). A room
//! of 64 × 40 cells of 32 px, built in code at startup, with 2 × 2 cover
//! blocks on a lattice and a line of 120 cells across its middle, eight
//! rows of fifteen columns. `navigators` bodiless path navigators start above the
//! line and walk a loop of three goals, the first below it; `movers`
//! bodiless flowing movers start there too and share one field toward that
//! first goal. The line is open until frame 30, when a blast breaks it into
//! rubble, walls across every path; every `period` frames after it is set
//! back or broken again. A path searches again only when a changed cell
//! lies across it, so every navigator searches again at frame 30, a later
//! break catches the paths searched across the open line, and each change
//! rebuilds the field. The walls draw through the engine's tilemap extract, the walkers
//! through the lean view. Judged on `navigate` and `FixedUpdate`. The
//! kit's navigator and
//! top-down mover plugins run in the app's schedule with their phases; no
//! `KitPlugins::set()`.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::{
    CameraState, EMPTY_TILE, Entity, FilterMode, LayerKind, Pcg32, Position, PrevPosition, Stage,
    TileIndex, TilemapData, TilemapInstance, TilemapRegistry, Velocity, World, splitmix64, system,
};
use tungsten::kit::{
    AiQueue, AiWork, Intent, NAVIGATE, NavGoal, NavGrids, NavPlugin, Navigator, Phase,
    TopDownMover, TopDownMoverPlugin, navigate,
};
use tungsten::{App, extract_tilemaps};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, Cell, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "navigation",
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
    Knob::int("navigators", 24, 1, 256).scaled().note(
        "Bodiless path navigators walking a loop of three goals, each searching its own path",
    ),
    Knob::int("movers", 2_000, 0, 20_000)
        .scaled()
        .note("Bodiless flowing movers after the loop's first goal, on one shared field"),
    Knob::int("period", 120, 1, 600)
        .note("Frames between the line's changes after it first breaks at frame 30"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[
            ("navigators", Value::Int(4)),
            ("movers", Value::Int(200)),
            ("period", Value::Int(40)),
        ],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID, its size in cells and a cell's side in px.
const MAP: &str = "bench_nav";
const COLUMNS: u32 = 64;
const ROWS: u32 = 40;
const TILE_PX: u32 = 32;
/// The map's layers: the drawn walls and the collision walls.
const ART: usize = 0;
const WALLS: usize = 1;
/// The wall tile's sprite and its index in the map's tiles.
const WALL_SPRITE: &str = "bench_nav_wall";
const WALL: TileIndex = 0;
/// The line: rows 16 to 23 from column 25 to column 39, 120 cells.
const LINE_ROWS: std::ops::Range<u32> = 16..24;
const LINE_COLUMNS: std::ops::Range<u32> = 25..40;
/// The frame the line first breaks.
pub(crate) const FIRST_BREAK: u64 = 30;
/// The loop's goals by cell: the first below the line, the others above
/// either end of it.
const GOALS: [(u32, u32); 3] = [(32, 28), (42, 11), (22, 11)];
/// The cells the navigators and movers start in: above the line, so every
/// straight way to the first goal crosses it.
const START_ROWS: std::ops::Range<u32> = 4..16;
const START_COLUMNS: std::ops::Range<u32> = LINE_COLUMNS;
/// Paces in px a second.
const NAVIGATOR_SPEED: f32 = 192.0;
const MOVER_SPEED: f32 = 48.0;
/// The seed's salt for the start cells.
const START_SALT: u64 = 0x6e61_765f_7374_6172;
/// The bench's systems: the line's changes, before the frame's steps, and
/// each arrival's next goal, after the navigators' pass.
const LINE: &str = "navigation_line";
const NEXT_GOAL: &str = "navigation_next_goal";

fn row(_cfg: &BenchConfig) -> &'static str {
    "navigation"
}

fn derived(_cfg: &BenchConfig) -> Json {
    json!({
        "cells": [COLUMNS, ROWS],
        "cell": TILE_PX,
        "line": LINE_ROWS.len() * LINE_COLUMNS.len(),
        "first_break": FIRST_BREAK,
        "goals": GOALS.len(),
    })
}

/// A 2 × 2 cover block's top-left columns and rows: a lattice clear of the
/// line, its neighbours and the goals.
fn cover(col: u32, row: u32) -> bool {
    let lattice = |at: u32, first: u32, every: u32| at >= first && (at - first) % every < 2;
    lattice(col, 5, 8) && [3, 4, 9, 10, 27, 28, 33, 34].contains(&row)
}

/// Cell `(col, row)`'s centre in world px.
fn centre(col: u32, row: u32) -> Vec2 {
    (Vec2::new(col as f32, row as f32) + 0.5) * TILE_PX as f32
}

/// Goal `index`'s point.
fn goal(index: usize) -> Vec2 {
    let (col, row) = GOALS[index % GOALS.len()];
    centre(col, row)
}

/// The room: the cover in both layers and the line open, registered after
/// manifest composition, which replaces the registry, and placed at the
/// origin; the wall's art registered on one page.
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
            if cover(col, row) {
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
}

/// A path navigator's place in the loop: the goal it walks to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lap(pub(crate) usize);

/// The run's state: the frames begun, whether the line is broken, the
/// searches before its first break and the goals the loop has given.
#[derive(Debug, Default)]
pub(crate) struct NavState {
    pub(crate) frame: u64,
    pub(crate) broken: bool,
    pub(crate) changes: u64,
    pub(crate) before_break: Option<u64>,
    pub(crate) laps: u64,
}

impl NavState {
    /// The searches run since the line first broke, cumulative.
    pub(crate) fn repaths(&self, grids: &NavGrids) -> u64 {
        self.before_break
            .map_or(0, |before| grids.searches().saturating_sub(before))
    }
}

/// The `bench:` counters, read from the frame's final state: the path
/// navigators and the flowing movers, the search queue, the fields, the
/// searches (cumulative) and those since the line's first break, the goals
/// given and the movers arrived, and the line's state and changes.
#[derive(Debug, Default)]
pub(crate) struct NavigationCounts;

impl FrameCounters for NavigationCounts {
    fn write(&self, world: &World, line: &mut String) {
        let (mut navigators, mut movers, mut arrived) = (0_u64, 0_u64, 0_u64);
        for navigator in world.query::<&Navigator>() {
            if navigator.is_flowing() {
                movers += 1;
                arrived += u64::from(navigator.arrived());
            } else {
                navigators += 1;
            }
        }
        let queued = world
            .get_resource::<AiQueue>()
            .map_or(0, |queue| queue.waiting(AiWork::Search));
        let (fields, searches) = world
            .get_resource::<NavGrids>()
            .map_or((0, 0), |grids| (grids.fields(), grids.searches()));
        let (repaths, laps, broken, changes) =
            world
                .get_resource::<NavState>()
                .map_or((0, 0, false, 0), |state| {
                    let repaths = world
                        .get_resource::<NavGrids>()
                        .map_or(0, |grids| state.repaths(grids));
                    (repaths, state.laps, state.broken, state.changes)
                });
        let _ = write!(
            line,
            " navigators={navigators} movers={movers} queued={queued} fields={fields} \
             searches={searches} repaths={repaths} laps={laps} arrived={arrived} broken={} \
             changes={changes}",
            u8::from(broken)
        );
    }

    fn reset(&mut self) {}
}

/// [`LINE`], once a frame before its steps: the line broken at frame 30 and
/// set back or broken again every `period` frames after, in both layers.
fn line(period: u64) -> impl FnMut(&mut World) + 'static {
    move |world| {
        let Some(state) = world.get_resource_mut::<NavState>() else {
            return;
        };
        state.frame += 1;
        let frame = state.frame;
        let due = frame == FIRST_BREAK
            || (frame > FIRST_BREAK && (frame - FIRST_BREAK).is_multiple_of(period));
        if !due {
            return;
        }
        state.broken = !state.broken;
        state.changes += 1;
        let (broken, first) = (state.broken, state.before_break.is_none());
        if first {
            let searches = world
                .get_resource::<NavGrids>()
                .map_or(0, NavGrids::searches);
            world.resource_mut::<NavState>().before_break = Some(searches);
        }
        let tile = if broken { WALL } else { EMPTY_TILE };
        let Some(registry) = world.get_resource_mut::<TilemapRegistry>() else {
            return;
        };
        for row in LINE_ROWS {
            for col in LINE_COLUMNS {
                registry.set_tile(MAP, ART, col, row, tile);
                registry.set_tile(MAP, WALLS, col, row, tile);
            }
        }
    }
}

/// [`NEXT_GOAL`], after the navigators' pass: each path navigator that
/// arrived sent after the loop's next goal, at its next step.
fn next_goal() -> impl FnMut(&mut World) + 'static {
    let mut arrived: Vec<(Entity, usize)> = Vec::new();
    move |world| {
        arrived.clear();
        arrived.extend(
            world
                .query::<(Entity, &Navigator, &Lap)>()
                .filter(|(_, navigator, _)| navigator.arrived())
                .map(|(entity, _, lap)| (entity, lap.0 + 1)),
        );
        for &(entity, next) in &arrived {
            if let Some(lap) = world.get_mut::<Lap>(entity) {
                lap.0 = next;
            }
            navigate(world, entity, NavGoal::point(goal(next)));
        }
        if !arrived.is_empty() {
            world.resource_mut::<NavState>().laps += arrived.len() as u64;
        }
    }
}

/// `count` cells above the line clear of the cover, seeded: the starts.
fn starts(count: usize, rng: &mut Pcg32) -> Vec<Vec2> {
    let mut found = Vec::with_capacity(count);
    while found.len() < count {
        let col = START_COLUMNS.start + rng.next_u32() % START_COLUMNS.len() as u32;
        let row = START_ROWS.start + rng.next_u32() % START_ROWS.len() as u32;
        if cover(col, row) {
            continue;
        }
        let jitter = Vec2::new(rng.next_range(-8.0, 8.0), rng.next_range(-8.0, 8.0));
        found.push(centre(col, row) + jitter);
    }
    found
}

/// A bodiless top-down mover at `at` after `navigator`, drawn as a dot.
fn spawn_mover(
    world: &mut World,
    at: Vec2,
    speed: f32,
    navigator: Navigator,
    color: [u8; 4],
) -> Entity {
    world.spawn_with((
        Position(at),
        PrevPosition(at),
        Velocity::default(),
        TopDownMover::new(speed),
        Intent::default(),
        navigator,
        ViewSprite {
            half: Vec2::splat(4.0),
            color,
            texture: ViewTexture::Disc,
        },
    ))
}

/// The path navigators, each after the loop's first goal, and the movers,
/// each flowing after it.
fn spawn_walkers(world: &mut World, cfg: &BenchConfig) {
    let navigators = cfg.int("navigators") as usize;
    let movers = cfg.int("movers") as usize;
    let mut rng = Pcg32::seeded(splitmix64(cfg.seed() ^ START_SALT));
    for at in starts(navigators, &mut rng) {
        let navigator = Navigator::new(NavGoal::point(goal(0))).with_arrive(6.0);
        let entity = spawn_mover(world, at, NAVIGATOR_SPEED, navigator, [240, 208, 96, 255]);
        world.insert(entity, Lap(0));
    }
    for at in starts(movers, &mut rng) {
        let navigator = Navigator::new(NavGoal::point(goal(0)))
            .with_arrive(12.0)
            .with_flow();
        spawn_mover(world, at, MOVER_SPEED, navigator, [120, 200, 240, 255]);
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    {
        let world = app.world_mut();
        spawn_walkers(world, cfg);
        world.insert_resource(NavState::default());
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            let size = Vec2::new(COLUMNS as f32, ROWS as f32) * TILE_PX as f32;
            let zoom = (VIEWPORT.x / size.x).min(VIEWPORT.y / size.y);
            *camera = CameraState {
                position: size * 0.5 - VIEWPORT / zoom * 0.5,
                zoom,
                rotation: 0.0,
                ..CameraState::new()
            };
        }
        world.insert_resource(BenchCounters::new(NavigationCounts));
    }
    app.on_startup(|world, renderer| startup(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<NavigationCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(LINE, line(cfg.int("period") as u64)).after("bench_counters"),
    );
    app.add_system_to(
        Phase::Intent.stage(),
        Phase::Intent.join(system(NEXT_GOAL, next_goal()).after(NAVIGATE)),
    );
    app.set_extract_sprites(|world| {
        let mut batches = extract_tilemaps(world);
        batches.extend(view::extract_view(world));
        batches
    });
}
