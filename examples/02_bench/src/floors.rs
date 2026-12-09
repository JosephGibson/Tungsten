//! `floors`: storeys at scale (redo 8.13), through the engine's default
//! extracts under the isometric view. One block of 40 × 24 cells of 32
//! ground units, built in code at startup through a room and its compile,
//! with the bench's own `PhysicsLayers`: `storeys` floors, each on its own
//! copy of `world` and holding the same plan, a ground layer, a standing
//! layer of walls (`z` 0) and their collision layer, the walls cutting it
//! into four rooms joined by doorways, and a stair at either end of the
//! block between each floor and the next, held 0.5 s. `residents`
//! kinematic top-down navigators start on seeded open cells on seeded
//! floors, each sent at arrival to a seeded open cell on a seeded floor, so
//! they cross the stairs. A watcher on floor `focus` at the block's centre
//! holds the `ViewFocus`, so under `above: hide` the floors over it draw
//! nothing. Ground, walls and residents share one atlas page, unlit, and
//! the camera fits the whole block, every floor lifted, so nothing is
//! culled. Judged on `navigate`, the physics step and the extract.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::{
    AssetRegistry, Bundle, CameraState, Climb, Collider, Entity, FilterMode, Floor, Orientation,
    Pcg32, PhysicsLayers, PhysicsPlugin, Position, RigidBodyBundle, Room, RoomRegistry,
    SpatialFilter, Sprite, SpriteAlpha, Stage, Tileset, Transform, ViewFocus, Visibility, World,
    set_floor, splitmix64, system,
};
use tungsten::kit::{
    DepthSort, DepthSortPlugin, Intent, NAVIGATE, NavGoal, NavPlugin, Navigator, Phase,
    TopDownMover, TopDownMoverPlugin, navigate,
};
use tungsten::{App, RenderCounts};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, Cell, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::VIEWPORT;

pub(crate) static BENCH: Bench = Bench {
    name: "floors",
    workload_version: 1,
    warmup: 120,
    gpu_timing: false,
    knobs: KNOBS,
    presets: PRESETS,
    row,
    validate,
    derived,
    engine_config: knobs::keep_engine_config,
    configure,
};

const KNOBS: &[Knob] = &[
    Knob::int("storeys", 4, 2, MAX_STOREYS as i64)
        .note("Floors in the block from 0 up, joined by a stair at either end"),
    Knob::int("residents", 400, 1, 4_000)
        .scaled()
        .note("Kinematic top-down navigators sent to seeded cells on seeded floors"),
    Knob::int("focus", 1, 0, MAX_STOREYS as i64 - 1)
        .note("The view focus's floor: the floors over it draw nothing"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "default",
        set: &[],
    },
    Preset {
        name: "stress",
        set: &[
            ("storeys", Value::Int(8)),
            ("residents", Value::Int(2_000)),
            ("focus", Value::Int(4)),
        ],
    },
];

/// The most storeys: floor 0 and a copy of `world` for each level above,
/// at physics layers 24 to 30.
const MAX_STOREYS: usize = 8;
/// The physics layer of floor 1's copy of `world`; floor `f`'s is
/// `COPIES + f - 1`.
const COPIES: u32 = 24;
/// The room's and its tileset's ID.
const ROOM: &str = "bench_floors";
/// The block's size in cells and a cell's side in ground units.
const COLUMNS: u32 = 40;
const ROWS: u32 = 24;
const CELL: u32 = 32;
/// How far each floor draws above the one below: the isometric room's
/// default, twice the cell.
const STOREY: f32 = 2.0 * CELL as f32;
/// A generated sprite's side in px: a floor's diamond fills its lower half,
/// a wall stands on it, a resident's feet are at its anchor.
const SPRITE_PX: u32 = 64;
const FEET: [f32; 2] = [32.0, 60.0];
/// The sprites: two grounds, alternating by floor, the wall and the
/// resident.
const GROUNDS: [&str; 2] = ["bench_floors_ground_a", "bench_floors_ground_b"];
const WALL: &str = "bench_floors_wall";
const RESIDENT: &str = "bench_floors_resident";
/// The walls of every floor, `[col, row, width, height]` in cells: the
/// block's edge, and a wall across its middle each way, each broken by two
/// doorways two cells wide, so each floor holds four rooms.
const WALLS: [[u32; 4]; 10] = [
    [0, 0, 40, 1],
    [0, 23, 40, 1],
    [0, 1, 1, 22],
    [39, 1, 1, 22],
    [20, 1, 1, 4],
    [20, 7, 1, 10],
    [20, 19, 1, 4],
    [1, 12, 8, 1],
    [11, 12, 18, 1],
    [31, 12, 8, 1],
];
/// The stairs, each from its foot on a floor to its landing on the floor
/// above, in cells: one in the north-west room, one in the south-east.
const STAIRS: [(&str, [f32; 2], [f32; 2]); 2] = [
    ("w", [3.5, 3.5], [3.5, 5.5]),
    ("e", [36.5, 20.5], [36.5, 18.5]),
];
/// A stair's crossing in seconds.
const CLIMB: f32 = 0.5;
/// A resident's pace in ground units a second, its body's half side and
/// how near a goal it arrives.
const SPEED: f32 = 96.0;
const HALF: f32 = 6.0;
const ARRIVE: f32 = 6.0;
/// Fixed steps in the climbs' window: a second at the pinned dt, which
/// steps once a frame.
const SECOND: usize = 60;
/// The seed's salt for the starts and the goals.
const SALT: u64 = 0x666c_6f6f_7273_5f31;
/// The bench's system: the climbs counted and each arrival's next goal,
/// after the navigators' pass.
const NEXT_GOAL: &str = "floors_next_goal";

/// The resolved knobs the startup reads.
#[derive(Debug, Clone, Copy)]
struct Params {
    storeys: u32,
    residents: u32,
    focus: i8,
}

impl Params {
    fn new(cfg: &BenchConfig) -> Self {
        Self {
            storeys: cfg.int("storeys") as u32,
            residents: cfg.int("residents") as u32,
            focus: cfg.int("focus") as i8,
        }
    }
}

fn row(_cfg: &BenchConfig) -> &'static str {
    "floors"
}

fn validate(cfg: &BenchConfig) -> anyhow::Result<()> {
    anyhow::ensure!(
        cfg.int("focus") < cfg.int("storeys"),
        "floors: `focus` ({}) stands on one of the {} storeys",
        cfg.int("focus"),
        cfg.int("storeys")
    );
    Ok(())
}

fn derived(cfg: &BenchConfig) -> Json {
    let storeys = cfg.int("storeys") as u32;
    let (camera, zoom) = fit(storeys);
    json!({
        "cells": [COLUMNS, ROWS],
        "cell": CELL,
        "storey": STOREY,
        "stairs": STAIRS.len() as u32 * (storeys - 1),
        "climb": CLIMB,
        "camera": [camera.x, camera.y],
        "zoom": zoom,
    })
}

/// Whether cell `(col, row)` holds a wall on every floor.
fn wall(col: u32, row: u32) -> bool {
    WALLS.iter().any(|&[c, r, width, height]| {
        (c..c + width).contains(&col) && (r..r + height).contains(&row)
    })
}

/// The camera that fits the block, every floor lifted: its top-left and
/// zoom, with a cell's margin. The block's ground spans the view from its
/// south-west corner to its north-east one across, and from its north
/// corner's tiles, a sprite's height above their cells' bottom vertex and
/// the top floor's lift higher, to its south corner down.
fn fit(storeys: u32) -> (Vec2, f32) {
    let iso = Orientation::Isometric;
    let size = Vec2::new((COLUMNS * CELL) as f32, (ROWS * CELL) as f32);
    let lift = (storeys - 1) as f32 * STOREY;
    let top = iso.to_view(Vec2::splat(CELL as f32)).y - SPRITE_PX as f32 - lift;
    let margin = Vec2::splat(CELL as f32);
    let min = Vec2::new(iso.to_view(Vec2::new(0.0, size.y)).x, top) - margin;
    let max = Vec2::new(iso.to_view(Vec2::new(size.x, 0.0)).x, iso.to_view(size).y) + margin;
    let span = max - min;
    let zoom = (VIEWPORT.x / span.x).min(VIEWPORT.y / span.y);
    ((min + max) * 0.5 - VIEWPORT / zoom * 0.5, zoom)
}

/// The physics layers' names: `world` at 0 and floor `f`'s copy,
/// `world_<f>`, at `COPIES + f - 1`.
fn physics_layers(storeys: u32) -> PhysicsLayers {
    let copies = (1..storeys).map(|floor| (format!("world_{floor}"), COPIES + floor - 1));
    PhysicsLayers::new(std::iter::once(("world".to_owned(), 0)).chain(copies))
}

/// The block: every floor's ground, walls and their collision, and the
/// stairs between each floor and the next, each way.
fn room(storeys: u32) -> Room {
    let levels: Vec<Json> = (1..storeys)
        .map(|floor| json!({ "floor": floor, "layers": [format!("world_{floor}")] }))
        .collect();
    let (mut layers, mut shapes, mut places) = (Vec::new(), Vec::new(), Vec::new());
    for floor in 0..storeys {
        let (ground, walls, solid) = (
            format!("ground_{floor}"),
            format!("walls_{floor}"),
            format!("solid_{floor}"),
        );
        layers.push(json!({ "name": ground, "floor": floor }));
        layers.push(json!({ "name": walls, "z": 0, "floor": floor }));
        layers.push(json!({ "name": solid, "kind": "collision", "floor": floor }));
        shapes.push(json!({
            "id": format!("g{floor}"), "rect": [0, 0, COLUMNS, ROWS],
            "tile": GROUNDS[floor as usize % GROUNDS.len()], "layers": [ground],
        }));
        for (index, rect) in WALLS.iter().enumerate() {
            shapes.push(json!({
                "id": format!("w{floor}_{index}"), "rect": rect, "tile": WALL,
                "layers": [walls, solid],
            }));
        }
        if floor + 1 < storeys {
            let above = floor + 1;
            for (side, foot, landing) in STAIRS {
                places.push(json!({
                    "id": format!("{side}{floor}_up"), "point": foot, "floor": floor,
                    "to": format!("{ROOM}.{side}{above}_down"), "climb": CLIMB,
                }));
                places.push(json!({
                    "id": format!("{side}{above}_down"), "point": landing, "floor": above,
                    "to": format!("{ROOM}.{side}{floor}_up"), "climb": CLIMB,
                }));
            }
        }
    }
    Room::from_json(
        &json!({
            "version": 1, "cell": [CELL, CELL], "size": [COLUMNS, ROWS],
            "orientation": "isometric", "tileset": ROOM,
            "floors": { "base": ["world"], "levels": levels },
            "layers": layers, "shapes": shapes, "places": places,
        })
        .to_string(),
    )
    .expect("the bench's block")
}

/// `size` px square RGBA, each pixel from `pixel` at its centre.
fn paint(size: u32, mut pixel: impl FnMut(f32, f32) -> [f32; 4]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let [r, g, b, a] = pixel(x as f32 + 0.5, y as f32 + 0.5);
            rgba.extend([r, g, b, a].map(|value| (value.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    rgba
}

/// The half height of a cell's diamond at `x`, 16 at its middle.
fn diamond_half(x: f32) -> f32 {
    let mid = SPRITE_PX as f32 * 0.5;
    mid * 0.5 * (1.0 - (x - mid).abs() / mid)
}

/// A ground: the cell's diamond in the sprite's lower half, a darker rim.
fn ground_rgba(tone: [f32; 3]) -> Vec<u8> {
    paint(SPRITE_PX, |x, y| {
        let half = diamond_half(x);
        let middle = SPRITE_PX as f32 * 0.75;
        let off = (y - middle).abs();
        if off > half {
            return [0.0; 4];
        }
        let shade = if half - off < 1.5 { 0.8 } else { 1.0 };
        [tone[0] * shade, tone[1] * shade, tone[2] * shade, 1.0]
    })
}

/// A wall: a block standing half a sprite high on its cell's diamond, its
/// top face lightest and its right side darkest.
fn wall_rgba() -> Vec<u8> {
    const STONE: [f32; 3] = [0.62, 0.58, 0.52];
    paint(SPRITE_PX, |x, y| {
        let (half, mid) = (diamond_half(x), SPRITE_PX as f32 * 0.5);
        let top_face = (mid * 0.5 - half)..=(mid * 0.5 + half);
        if y < mid * 0.5 - half || y > mid * 1.5 + half {
            return [0.0; 4];
        }
        let shade = if top_face.contains(&y) {
            1.1
        } else if x < mid {
            0.85
        } else {
            0.65
        };
        [STONE[0] * shade, STONE[1] * shade, STONE[2] * shade, 1.0]
    })
}

/// A resident: an upright oval on its feet at the sprite's bottom centre.
fn resident_rgba() -> Vec<u8> {
    paint(SPRITE_PX, |x, y| {
        let d = Vec2::new((x - FEET[0]) / 8.0, (y - (FEET[1] - 14.0)) / 14.0);
        if d.length_squared() > 1.0 {
            return [0.0; 4];
        }
        let shade = 1.0 - 0.3 * d.x.max(0.0);
        [0.92 * shade, 0.78 * shade, 0.36 * shade, 1.0]
    })
}

/// The row's sprites on one page, so ground, walls and residents share a
/// batch key: measured as the loader measures a file's pixels, so the
/// cutouts batch solid, and the resident anchored at its feet.
fn register_sprites(world: &mut World, textures: &mut dyn TextureSink) {
    let cells = [
        Cell {
            id: GROUNDS[0].to_owned(),
            rgba: ground_rgba([0.42, 0.40, 0.36]),
        },
        Cell {
            id: GROUNDS[1].to_owned(),
            rgba: ground_rgba([0.36, 0.42, 0.40]),
        },
        Cell {
            id: WALL.to_owned(),
            rgba: wall_rgba(),
        },
        Cell {
            id: RESIDENT.to_owned(),
            rgba: resident_rgba(),
        },
    ];
    r#gen::register_atlas(world, textures, FilterMode::Nearest, SPRITE_PX, &cells);
    let registry = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    for cell in &cells {
        registry.set_sprite_alpha(&cell.id, SpriteAlpha::measure(&cell.rgba));
    }
    registry.set_sprite_frame(RESIDENT, None, Some(FEET));
}

/// A resident: its index among the residents, which keeps the floor it
/// last stood on in [`FloorsState`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Resident(u32);

/// What the block's spawn gives its instance.
#[derive(Debug, Clone, Copy)]
struct InBlock;

/// The run's state: the storeys, the goals' generator, each resident's
/// last floor, the climbs of the last 60 fixed steps by step and the
/// arrivals' scratch list.
#[derive(Debug)]
pub(crate) struct FloorsState {
    storeys: u32,
    rng: Pcg32,
    floors: Vec<i8>,
    window: [u32; SECOND],
    frame: usize,
    arrived: Vec<Entity>,
}

impl FloorsState {
    /// The floors climbed to in the last 60 fixed steps, a second at the
    /// pinned dt, every resident's.
    pub(crate) fn climbs(&self) -> u32 {
        self.window.iter().sum()
    }

    /// A seeded open cell's centre on a seeded floor.
    fn spot(&mut self) -> (Vec2, i8) {
        let floor = (self.rng.next_u32() % self.storeys) as i8;
        loop {
            let col = self.rng.next_u32() % COLUMNS;
            let row = self.rng.next_u32() % ROWS;
            if !wall(col, row) {
                let centre = (Vec2::new(col as f32, row as f32) + 0.5) * CELL as f32;
                return (centre, floor);
            }
        }
    }

    /// A seeded goal: [`spot`](Self::spot) as a point on its floor.
    fn goal(&mut self) -> NavGoal {
        let (at, floor) = self.spot();
        NavGoal::point(at).on_floor(floor)
    }
}

/// The `bench:` counters, read from the frame's final state: the
/// residents, those climbing, the climbs of the last 60 fixed steps, the
/// residents on each floor from 0 up, and the frame's sprite batches and
/// instances.
#[derive(Debug, Default)]
pub(crate) struct FloorsCounts;

impl FrameCounters for FloorsCounts {
    fn write(&self, world: &World, line: &mut String) {
        let Some(state) = world.get_resource::<FloorsState>() else {
            return;
        };
        let (mut residents, mut climbing, mut on) = (0_u32, 0_u32, [0_u32; MAX_STOREYS]);
        for (_, floor, climb) in world.query::<(&Resident, Option<&Floor>, Option<&Climb>)>() {
            residents += 1;
            climbing += u32::from(climb.is_some());
            let floor = floor.map_or(0, |floor| floor.0);
            on[usize::try_from(floor).unwrap_or(0).min(MAX_STOREYS - 1)] += 1;
        }
        let (batches, instances) = world
            .get_resource::<RenderCounts>()
            .map_or((0, 0), |counts| {
                (counts.sprite_batches, counts.sprite_instances)
            });
        let _ = write!(
            line,
            " residents={residents} climbing={climbing} climbs={}",
            state.climbs()
        );
        for (floor, count) in on.iter().take(state.storeys as usize).enumerate() {
            let _ = write!(line, " f{floor}={count}");
        }
        let _ = write!(line, " batches={batches} instances={instances}");
    }

    fn reset(&mut self) {}
}

/// [`NEXT_GOAL`], after the navigators' pass: each resident on another
/// floor than at the last pass counted as a climb, and each that arrived
/// sent to a seeded open cell on a seeded floor.
fn next_goal(world: &mut World) {
    let Some(mut state) = world.remove_resource::<FloorsState>() else {
        return;
    };
    let FloorsState {
        floors, arrived, ..
    } = &mut state;
    arrived.clear();
    let mut climbs = 0;
    for (entity, resident, navigator, floor) in
        world.query::<(Entity, &Resident, &Navigator, Option<&Floor>)>()
    {
        let floor = floor.map_or(0, |floor| floor.0);
        let last = &mut floors[resident.0 as usize];
        if *last != floor {
            *last = floor;
            climbs += 1;
        }
        if navigator.arrived() {
            arrived.push(entity);
        }
    }
    for index in 0..state.arrived.len() {
        let goal = state.goal();
        navigate(world, state.arrived[index], goal);
    }
    state.window[state.frame % SECOND] = climbs;
    state.frame += 1;
    world.insert_resource(state);
}

/// The block's sprites, its physics layers and the room, compiled and
/// registered after manifest composition, which replaces the registries,
/// and spawned at the origin, setting the view and the floors; then the
/// watcher on floor `focus` at the block's centre and the residents.
fn build(world: &mut World, textures: &mut dyn TextureSink, params: Params) {
    let storeys = params.storeys;
    register_sprites(world, textures);
    world.insert_resource(physics_layers(storeys));
    let mut rooms = RoomRegistry::new();
    let tiles = GROUNDS.iter().chain([&WALL]);
    let tiles: Vec<Json> = tiles.map(|sprite| json!({ "sprite": sprite })).collect();
    rooms.insert_tileset(
        ROOM,
        Tileset::from_json(&json!({ "version": 1, "tiles": tiles }).to_string())
            .expect("the bench's tileset"),
    );
    world.insert_resource(rooms);
    world
        .insert_room(ROOM, room(storeys))
        .expect("the bench's block compiles");
    world
        .spawn_room(ROOM, Vec2::ZERO, &(InBlock,))
        .expect("the bench's block spawns");
    let centre = Vec2::new(COLUMNS as f32, ROWS as f32) * CELL as f32 * 0.5;
    let watcher = world.spawn_with((Transform::from_position(centre), ViewFocus::default()));
    set_floor(world, watcher, params.focus);
    spawn_residents(world, params.residents);
}

/// `residents` residents, each a kinematic body on a seeded open cell of a
/// seeded floor, its casts seeing walls alone, after a seeded goal.
fn spawn_residents(world: &mut World, residents: u32) {
    let mut state = world
        .remove_resource::<FloorsState>()
        .expect("the bench's state");
    let sprite = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing")
        .intern_sprite(RESIDENT);
    let walls_only = SpatialFilter::new().with_bodies(false);
    for index in 0..residents {
        let (centre, floor) = state.spot();
        let at = centre
            + Vec2::new(
                state.rng.next_range(-8.0, 8.0),
                state.rng.next_range(-8.0, 8.0),
            );
        let goal = state.goal();
        let body = RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(HALF)));
        let entity = world.spawn_with(body.with((
            Transform::from_position(at),
            Sprite::new(sprite),
            Visibility::default(),
            DepthSort::new(),
            TopDownMover::new(SPEED).with_filter(walls_only),
            Intent::default(),
            Navigator::new(goal).with_arrive(ARRIVE),
            Resident(index),
        )));
        set_floor(world, entity, floor);
        state.floors.push(floor);
    }
    world.insert_resource(state);
}

/// The startup hook's World part at `cfg`, for the counter guard, which
/// runs no renderer.
#[cfg(test)]
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink, cfg: &BenchConfig) {
    build(world, textures, Params::new(cfg));
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    let params = Params::new(cfg);
    app.add_plugin(PhysicsPlugin);
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    app.add_plugin(DepthSortPlugin);
    {
        let world = app.world_mut();
        let storeys = params.storeys;
        let (position, zoom) = fit(storeys);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState {
                position,
                zoom,
                rotation: 0.0,
                ..CameraState::new()
            };
        }
        world.insert_resource(FloorsState {
            storeys,
            rng: Pcg32::seeded(splitmix64(cfg.seed() ^ SALT)),
            floors: Vec::with_capacity(params.residents as usize),
            window: [0; SECOND],
            frame: 0,
            arrived: Vec::with_capacity(params.residents as usize),
        });
        world.insert_resource(BenchCounters::new(FloorsCounts));
    }
    app.on_startup(move |world, renderer| build(world, renderer, params));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<FloorsCounts>),
    );
    app.add_system_to(
        Phase::Intent.stage(),
        Phase::Intent.join(system(NEXT_GOAL, next_goal).after(NAVIGATE)),
    );
}
