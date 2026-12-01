//! `squads`: squads in cover (8.2's second plan), Static Front's
//! `sf.squads_awake` and the cover `sf.blast_chain` breaks. A room of
//! 64 × 40 cells of 32 px, built in code at startup, with 2 × 2 cover blocks
//! on an 8-cell lattice; `units` troopers in `squads` squads, each with a
//! perception (sight every 0.2 s, staggered), a path navigator and the
//! trooper mind, whose cover points are adverts of one place; a breacher,
//! a kinematic body tagged `team.player`, walked round a loop by the bench.
//! At frame 30, and every `period` frames after, the bench breaks the block
//! beside the first held cover place in entity order and sets the last
//! broken one back. Morale is off, so the room keeps its numbers. Judged on
//! `think`, `squads`, `behave` and `update`. The kit's physics, tags,
//! mover, navigator, perception, smart object, mind and squad plugins run
//! in the app's schedule with their phases; no `KitPlugins::set()`. The
//! mind's data is staged at startup, after manifest composition, from files
//! in the OS's temp folder.

use std::fmt::Write as _;
use std::path::Path;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::physics::teleport;
use tungsten::core::{
    Bundle, CameraState, Collider, EMPTY_TILE, Entity, FilterMode, LayerKind, Pcg32, PhysicsPlugin,
    Position, RigidBodyBundle, Stage, StagedLoad, TileIndex, TilemapData, TilemapInstance,
    TilemapRegistry, World, splitmix64, system,
};
use tungsten::kit::{
    Intent, InteractPlugin, Mind, MindCounts, MindPlugin, NavGoal, NavPlugin, Navigator,
    Perception, PerceptionPlugin, SmartObjectsPlugin, Squad, SquadPlugin, Squads, TagFilter, Tags,
    TagsPlugin, TopDownMover, TopDownMoverPlugin, reservation_of,
};
use tungsten::{App, extract_tilemaps};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, Cell, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "squads",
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
    Knob::int("units", 24, 1, 512)
        .scaled()
        .note("Troopers, each perceiving, navigating and choosing cover"),
    Knob::int("squads", 6, 1, 128).note("Squads the troopers are dealt into in turn"),
    Knob::int("period", 120, 1, 600).note("Frames between the blasts after the first at frame 30"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("units", Value::Int(8)), ("squads", Value::Int(2))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID, its size in cells and a cell's side in px.
const MAP: &str = "bench_squads";
const COLUMNS: u32 = 64;
const ROWS: u32 = 40;
const TILE_PX: u32 = 32;
/// The map's layers: the drawn walls and the collision walls.
const ART: usize = 0;
const WALLS: usize = 1;
/// The wall tile's sprite and its index in the map's tiles.
const WALL_SPRITE: &str = "bench_squads_wall";
const WALL: TileIndex = 0;
/// The frame of the first blast.
pub(crate) const FIRST_BLAST: u64 = 30;
/// The tags the bench declares.
const PLAYER: &str = "team.player";
const ENEMY: &str = "team.enemy";
const COVER: &str = "advert.cover";
/// The mind's and its behaviour's IDs.
const MIND: &str = "bench_trooper";
/// A trooper's and the breacher's paces in px a second.
const TROOPER_SPEED: f32 = 160.0;
const BREACHER_SPEED: f32 = 96.0;
/// The breacher's loop: a rectangle of cells round the room's middle.
const LOOP: [(u32, u32); 4] = [(22, 14), (42, 14), (42, 26), (22, 26)];
/// The seed's salt for the troopers' starts.
const START_SALT: u64 = 0x7371_7561_645f_7374;
/// The bench's systems: the frame's start, before the steps.
const FRAME: &str = "squads_frame";

fn row(_cfg: &BenchConfig) -> &'static str {
    "squads"
}

fn derived(_cfg: &BenchConfig) -> Json {
    json!({
        "cells": [COLUMNS, ROWS],
        "cell": TILE_PX,
        "first_blast": FIRST_BLAST,
        "loop": LOOP.len(),
    })
}

/// A 2 × 2 cover block's cells: a lattice every 8 cells.
fn cover(col: u32, row: u32) -> bool {
    let lattice = |at: u32| at >= 4 && (at - 4) % 8 < 2;
    lattice(col) && lattice(row) && row < ROWS - 2 && col < COLUMNS - 2
}

/// Cell `(col, row)`'s centre in world px.
fn centre(col: u32, row: u32) -> Vec2 {
    (Vec2::new(col as f32, row as f32) + 0.5) * TILE_PX as f32
}

/// The trooper's mind and its cover behaviour, written and staged.
fn load_data(world: &mut World) -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!(
        "tungsten-bench-squads-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir)?;
    let cover = json!({ "any": [COVER] });
    let files = [
        (
            "minds",
            MIND,
            json!({ "considerations": [
                { "input": "cover", "with": cover },
                { "input": "threat", "curve": [[0, 1], [6, 0]], "with": cover },
                { "input": "range", "curve": [[0, 0.2], [96, 1], [480, 1], [640, 0.5]], "with": cover },
                { "input": "distance", "curve": [[0, 1], [640, 0]] }
            ],
            "hostile": { "any": [PLAYER] },
            "cover": { "advert": { "id": "cover", "tags": [COVER], "behaviour": "bench_take_cover" },
                       "radius": 256, "max": 16 } }),
        ),
        (
            "behaviours",
            "bench_take_cover",
            json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
        ),
    ];
    let staged = stage(world, &dir, files);
    let _ = std::fs::remove_dir_all(&dir);
    staged?
        .commit(world)
        .map_err(|error| anyhow::anyhow!("{error}"))
}

/// `files` written to `dir` and staged, each through its kind's load check.
fn stage<I, S>(world: &World, dir: &Path, files: I) -> anyhow::Result<StagedLoad>
where
    I: IntoIterator<Item = (&'static str, S, Json)>,
    S: Into<String> + std::fmt::Display,
{
    let mut staged = StagedLoad::new();
    for (kind, id, value) in files {
        let path = dir.join(format!("{kind}.{id}.json"));
        std::fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        staged.add_data(world, kind, id, &path)?;
    }
    Ok(staged)
}

/// The room: the cover in both layers, registered after manifest
/// composition, which replaces the registry, and placed at the origin; the
/// wall's art on one page. The mind's data staged.
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink) {
    r#gen::register_view_textures(world, textures);
    let cells = [Cell {
        id: WALL_SPRITE.to_string(),
        rgba: r#gen::tile_rgba(2, TILE_PX),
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
    load_data(world).expect("the squads' data loads");
}

/// The run's state: the frames begun, the choices made before this frame,
/// the blasts and the block the last one broke.
#[derive(Debug, Default)]
pub(crate) struct SquadsState {
    pub(crate) frame: u64,
    pub(crate) choices_before: u64,
    pub(crate) blasts: u64,
    pub(crate) broken: Vec<(u32, u32)>,
    pub(crate) breacher: Option<Entity>,
}

/// The `bench:` counters, read from the frame's final state: the troopers,
/// the squads' boards, the choices this frame and the cover places lost
/// (cumulative).
#[derive(Debug, Default)]
pub(crate) struct SquadsCounts;

impl FrameCounters for SquadsCounts {
    fn write(&self, world: &World, line: &mut String) {
        let units = world.query::<&Mind>().count();
        let squads = world
            .get_resource::<Squads>()
            .map_or(0, |squads| squads.boards().count());
        let counts = world
            .get_resource::<MindCounts>()
            .copied()
            .unwrap_or_default();
        let before = world
            .get_resource::<SquadsState>()
            .map_or(0, |state| state.choices_before);
        let _ = write!(
            line,
            " units={units} squads={squads} choices={} lost={}",
            counts.choices().saturating_sub(before),
            counts.lost()
        );
    }

    fn reset(&mut self) {}
}

/// Whether the map's wall layer holds a wall at `(col, row)`.
fn wall_at(registry: &TilemapRegistry, col: i64, row: i64) -> bool {
    let (Ok(col), Ok(row)) = (u32::try_from(col), u32::try_from(row)) else {
        return false;
    };
    registry
        .get(MAP)
        .and_then(|map| map.tile_at(WALLS, col, row))
        .is_some_and(|tile| tile >= 0)
}

/// The block beside cell `(col, row)`: each wall joined to one beside it.
fn block_beside(registry: &TilemapRegistry, col: i64, row: i64) -> Vec<(u32, u32)> {
    let beside = |(c, r): (i64, i64)| [(c - 1, r), (c + 1, r), (c, r - 1), (c, r + 1)];
    let mut block: Vec<(i64, i64)> = beside((col, row))
        .into_iter()
        .filter(|&(c, r)| wall_at(registry, c, r))
        .collect();
    let mut at = 0;
    while at < block.len() && block.len() < 8 {
        for next in beside(block[at]) {
            if !block.contains(&next) && wall_at(registry, next.0, next.1) {
                block.push(next);
            }
        }
        at += 1;
    }
    block
        .into_iter()
        .map(|(c, r)| (c as u32, r as u32))
        .collect()
}

/// [`FRAME`], once a frame before its steps, after the counters: the
/// choices so far noted, the breacher one frame on round its loop, and at
/// frame 30 and every `period` frames after, the last broken block set
/// back and the block beside the first held cover place broken.
fn frame(period: u64) -> impl FnMut(&mut World) + 'static {
    let mut troopers: Vec<Entity> = Vec::new();
    move |world| {
        let choices = world
            .get_resource::<MindCounts>()
            .map_or(0, MindCounts::choices);
        let Some(state) = world.get_resource_mut::<SquadsState>() else {
            return;
        };
        state.frame += 1;
        state.choices_before = choices;
        let (frame, breacher) = (state.frame, state.breacher);
        if let Some(breacher) = breacher {
            teleport(world, breacher, loop_point(frame));
        }
        let due = frame == FIRST_BLAST
            || (frame > FIRST_BLAST && (frame - FIRST_BLAST).is_multiple_of(period));
        if !due {
            return;
        }
        troopers.clear();
        troopers.extend(world.query::<(Entity, &Mind)>().map(|(entity, _)| entity));
        troopers.sort_by_key(|entity| entity.id());
        let held = troopers.iter().find_map(|&trooper| {
            reservation_of(world, trooper)
                .filter(|held| held.advert() == "cover")
                .map(|held| held.spot())
        });
        let state = world.resource_mut::<SquadsState>();
        let mended = std::mem::take(&mut state.broken);
        state.blasts += 1;
        let registry = world.resource_mut::<TilemapRegistry>();
        for &(col, row) in &mended {
            registry.set_tile(MAP, ART, col, row, WALL);
            registry.set_tile(MAP, WALLS, col, row, WALL);
        }
        let Some(spot) = held else {
            return;
        };
        let cell = (spot / TILE_PX as f32).floor();
        let block = block_beside(registry, cell.x as i64, cell.y as i64);
        for &(col, row) in &block {
            registry.set_tile(MAP, ART, col, row, EMPTY_TILE);
            registry.set_tile(MAP, WALLS, col, row, EMPTY_TILE);
        }
        world.resource_mut::<SquadsState>().broken = block;
    }
}

/// The breacher's point at `frame`: round the loop at its pace.
fn loop_point(frame: u64) -> Vec2 {
    let corners = LOOP.map(|(col, row)| centre(col, row));
    let sides: Vec<f32> = (0..4)
        .map(|k| corners[k].distance(corners[(k + 1) % 4]))
        .collect();
    let length: f32 = sides.iter().sum();
    let mut along = (frame as f32 / 60.0 * BREACHER_SPEED) % length;
    for k in 0..4 {
        if along <= sides[k] {
            return corners[k].lerp(corners[(k + 1) % 4], along / sides[k]);
        }
        along -= sides[k];
    }
    corners[0]
}

/// The troopers at seeded free cells, dealt into the squads in turn.
fn spawn_troopers(world: &mut World, cfg: &BenchConfig) {
    let units = cfg.int("units") as usize;
    let squads = cfg.int("squads") as usize;
    let mut rng = Pcg32::seeded(splitmix64(cfg.seed() ^ START_SALT));
    let mut placed = 0;
    while placed < units {
        let (col, row) = (
            2 + rng.next_u32() % (COLUMNS - 4),
            2 + rng.next_u32() % (ROWS - 4),
        );
        if cover(col, row) {
            continue;
        }
        let at = centre(col, row);
        let squad: Squad = serde_json::from_value(json!({
            "id": format!("s{}", placed % squads),
            "hostile": { "any": [PLAYER] }
        }))
        .expect("a squad");
        let mut navigator = Navigator::new(NavGoal::point(at)).with_arrive(6.0);
        navigator.set_on(false);
        let body = RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(10.0)));
        world.spawn_with(body.with((
            TopDownMover::new(TROOPER_SPEED),
            Intent::default(),
            navigator,
            Perception::new().with_sight(320.0, TagFilter::new().any([PLAYER])),
            Tags::new([ENEMY]),
            squad,
            Mind::new(MIND),
            ViewSprite {
                half: Vec2::splat(6.0),
                color: [220, 120, 90, 255],
                texture: ViewTexture::Disc,
            },
        )));
        placed += 1;
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugin(PhysicsPlugin);
    app.add_plugin(TagsPlugin::new().with_tags([PLAYER, ENEMY, COVER]));
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    app.add_plugin(PerceptionPlugin);
    app.add_plugin(SmartObjectsPlugin);
    // `think` and `behave` run before `interact`, which must be there.
    app.add_plugin(InteractPlugin);
    app.add_plugin(MindPlugin);
    app.add_plugin(SquadPlugin);
    {
        let world = app.world_mut();
        spawn_troopers(world, cfg);
        let start = loop_point(0);
        let body = RigidBodyBundle::kinematic(Position(start), Collider::aabb(Vec2::splat(10.0)));
        let breacher = world.spawn_with(body.with((
            Tags::new([PLAYER]),
            ViewSprite {
                half: Vec2::splat(8.0),
                color: [120, 220, 140, 255],
                texture: ViewTexture::Rect,
            },
        )));
        world.insert_resource(SquadsState {
            breacher: Some(breacher),
            ..SquadsState::default()
        });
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
        world.insert_resource(BenchCounters::new(SquadsCounts));
    }
    app.on_startup(|world, renderer| startup(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<SquadsCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(FRAME, frame(cfg.int("period") as u64)).after("bench_counters"),
    );
    app.set_extract_sprites(|world| {
        let mut batches = extract_tilemaps(world);
        batches.extend(view::extract_view(world));
        batches
    });
}
