//! `minds`: smart objects, minds and behaviours (8.2's second plan), the
//! simulation's live choices on bodiless movers. An open field of 100 × 100
//! cells of 32 px, built in code at startup; `minds` bodiless path
//! navigators with minds, and `objects` smart objects on a seeded lattice:
//! meals (eat ×4, chat ×2), beds (sleep ×1), benches (rest ×2, chat ×2) and
//! wells (drink ×6), 450 adverts at the default. Each mind's `food`, `rest`
//! and `social` fall every 60 frames by seeded draws; its mind scores the
//! adverts of the whole field (Q13's scan, 4,600 px, its diagonal) by their
//! needs' urgency and their distance and runs
//! a `go` then a `wait` of 2 to 5 s, 32 choices a step at most. Judged on
//! `think`, `behave` and `update`. The kit's mover, navigator, stats, smart
//! object and mind plugins run in the app's schedule with their phases; no
//! `KitPlugins::set()`. The minds' data is staged at startup, after
//! manifest composition, from files in the OS's temp folder.

use std::fmt::Write as _;
use std::path::Path;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::{
    CameraState, Entity, LayerKind, Pcg32, Position, PrevPosition, Stage, StagedLoad, TilemapData,
    TilemapInstance, TilemapRegistry, Velocity, World, splitmix64, system,
};
use tungsten::kit::{
    Advert, Intent, InteractPlugin, Mind, MindCounts, MindPlugin, NavGoal, NavPlugin, Navigator,
    SmartObject, SmartObjectsPlugin, Stats, StatsPlugin, TopDownMover, TopDownMoverPlugin,
    reserved,
};
use tungsten::{App, extract_tilemaps};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "minds",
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
    Knob::int("minds", 600, 1, 5_000)
        .scaled()
        .note("Bodiless minds on path navigators, each choosing among the adverts near it"),
    Knob::int("objects", 300, 4, 2_000)
        .scaled()
        .note("Smart objects: meals, beds, benches and wells in turn, 1.5 adverts each"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("minds", Value::Int(60)), ("objects", Value::Int(30))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID, its size in cells and a cell's side in px.
const MAP: &str = "bench_minds";
const CELLS: u32 = 100;
const TILE_PX: u32 = 32;
/// A mind's pace in px a second.
const SPEED: f32 = 96.0;
/// The frames between the needs' falls.
const FALL_EVERY: u64 = 60;
/// The seeds' salts: the starts, the objects and the falls.
const START_SALT: u64 = 0x6d69_6e64_5f73_7461;
const OBJECT_SALT: u64 = 0x6d69_6e64_5f6f_626a;
const FALL_SALT: u64 = 0x6d69_6e64_5f66_616c;
/// The bench's systems: the frame's start, before the steps.
const FRAME: &str = "minds_frame";
/// The mind, its stats entry and its behaviours, by ID.
const MIND: &str = "bench_villager";
const NEEDS: [&str; 3] = ["food", "rest", "social"];

fn row(_cfg: &BenchConfig) -> &'static str {
    "minds"
}

fn derived(cfg: &BenchConfig) -> Json {
    json!({
        "cells": [CELLS, CELLS],
        "cell": TILE_PX,
        "adverts": adverts(cfg.int("objects") as usize),
        "fall_every": FALL_EVERY,
    })
}

/// The kinds of object in turn: each advert's ID, behaviour, capacity and
/// the needs it satisfies.
/// One advert of a kind: its ID, capacity and the needs it satisfies.
type AdvertKind = (&'static str, u16, &'static [(&'static str, f32)]);

const KINDS: [&[AdvertKind]; 4] = [
    &[
        ("eat", 4, &[("food", 0.8)]),
        ("chat", 2, &[("social", 0.5)]),
    ],
    &[("sleep", 1, &[("rest", 0.9)])],
    &[
        ("rest", 2, &[("rest", 0.4)]),
        ("chat", 2, &[("social", 0.4)]),
    ],
    &[("drink", 6, &[("food", 0.3), ("social", 0.2)])],
];

/// The behaviours by advert: a `go` then a `wait` of game seconds.
const WAITS: [(&str, f32); 5] = [
    ("eat", 3.0),
    ("chat", 4.0),
    ("sleep", 5.0),
    ("rest", 2.0),
    ("drink", 2.0),
];

/// The adverts `objects` objects hold.
fn adverts(objects: usize) -> usize {
    (0..objects).map(|k| KINDS[k % KINDS.len()].len()).sum()
}

/// The minds' data, written and staged: the needs with their urgency, the
/// mind and the behaviours.
fn load_data(world: &mut World) -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!(
        "tungsten-bench-minds-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir)?;
    let urgent = json!([[0.0, 1.0], [1.0, 0.0]]);
    let needs: serde_json::Map<String, Json> = NEEDS
        .iter()
        .map(|need| {
            (
                (*need).to_owned(),
                json!({ "min": 0, "max": 1, "urgency": urgent }),
            )
        })
        .collect();
    let mut files = vec![
        ("stats", "bench_needs".to_owned(), Json::Object(needs)),
        (
            "minds",
            MIND.to_owned(),
            json!({ "considerations": [
                { "input": "benefit" },
                { "input": "distance", "curve": [[0, 1], [4600, 0]] }
            ], "search": 4600 }),
        ),
    ];
    for (advert, wait) in WAITS {
        files.push((
            "behaviours",
            format!("bench_{advert}"),
            json!({ "steps": [{ "go": "spot" }, { "wait": wait }] }),
        ));
    }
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

/// The field: a map of free cells, so the navigators search paths on its
/// grid; registered after manifest composition, which replaces the
/// registry, and placed at the origin. The minds' data staged.
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink) {
    r#gen::register_view_textures(world, textures);
    let mut map = TilemapData::new(TILE_PX, TILE_PX, CELLS, CELLS);
    map.add_tile("bench_minds_floor".to_string());
    map.add_layer("walls", LayerKind::Collision);
    world
        .get_resource_mut::<TilemapRegistry>()
        .expect("TilemapRegistry resource missing")
        .insert(MAP.to_string(), map);
    let entity = world.spawn();
    world.insert(entity, TilemapInstance::new(MAP, Vec2::ZERO));
    load_data(world).expect("the minds' data loads");
}

/// The run's state: the frames begun and the choices made before this
/// frame.
#[derive(Debug, Default)]
pub(crate) struct MindsState {
    pub(crate) frame: u64,
    pub(crate) choices_before: u64,
}

/// Places held past their advert's capacity: none, as reservations refuse
/// them.
pub(crate) fn over_capacity(world: &World) -> u64 {
    world
        .query::<(Entity, &SmartObject)>()
        .map(|(object, smart)| {
            smart
                .adverts()
                .iter()
                .map(|advert| {
                    (reserved(world, object, advert.id()) as u64)
                        .saturating_sub(u64::from(advert.capacity()))
                })
                .sum::<u64>()
        })
        .sum()
}

/// The `bench:` counters, read from the frame's final state: the minds and
/// the adverts, the choices this frame, the places held past capacity and
/// the behaviours started (cumulative).
#[derive(Debug, Default)]
pub(crate) struct MindsCounts;

impl FrameCounters for MindsCounts {
    fn write(&self, world: &World, line: &mut String) {
        let minds = world.query::<&Mind>().count();
        let adverts: usize = world
            .query::<&SmartObject>()
            .map(|smart| smart.adverts().len())
            .sum();
        let counts = world
            .get_resource::<MindCounts>()
            .copied()
            .unwrap_or_default();
        let before = world
            .get_resource::<MindsState>()
            .map_or(0, |state| state.choices_before);
        let _ = write!(
            line,
            " minds={minds} adverts={adverts} choices={} over={} started={}",
            counts.choices().saturating_sub(before),
            over_capacity(world),
            counts.started()
        );
    }

    fn reset(&mut self) {}
}

/// [`FRAME`], once a frame before its steps, after the counters: the
/// choices so far noted, and every 60 frames each mind's needs lowered by
/// seeded draws, a need past 0 met again.
fn frame(seed: u64) -> impl FnMut(&mut World) + 'static {
    let mut rng = Pcg32::seeded(splitmix64(seed ^ FALL_SALT));
    let mut minds: Vec<Entity> = Vec::new();
    move |world| {
        let choices = world
            .get_resource::<MindCounts>()
            .map_or(0, MindCounts::choices);
        let Some(state) = world.get_resource_mut::<MindsState>() else {
            return;
        };
        state.frame += 1;
        state.choices_before = choices;
        if !state.frame.is_multiple_of(FALL_EVERY) {
            return;
        }
        minds.clear();
        minds.extend(world.query::<(Entity, &Mind)>().map(|(entity, _)| entity));
        for &entity in &minds {
            let Some(stats) = world.get_mut::<Stats>(entity) else {
                continue;
            };
            for need in NEEDS {
                let level = stats.base(need).unwrap_or(1.0) - rng.next_range(0.0, 0.2);
                stats.set_base(need, if level < 0.0 { level + 1.0 } else { level });
            }
        }
    }
}

/// The objects on a seeded lattice, each kind in turn.
fn spawn_objects(world: &mut World, count: usize, seed: u64) {
    let mut rng = Pcg32::seeded(splitmix64(seed ^ OBJECT_SALT));
    for k in 0..count {
        let col = 2 + rng.next_u32() % (CELLS - 4);
        let row = 2 + rng.next_u32() % (CELLS - 4);
        let at = centre(col, row);
        let adverts: Vec<Advert> = KINDS[k % KINDS.len()]
            .iter()
            .map(|&(id, capacity, satisfies)| {
                satisfies.iter().fold(
                    Advert::new(id, format!("bench_{id}"))
                        .with_capacity(capacity)
                        .with_spot(Vec2::new(0.0, 12.0)),
                    |advert, &(need, amount)| advert.satisfying(need, amount),
                )
            })
            .collect();
        world.spawn_with((
            Position(at),
            SmartObject::new(adverts),
            ViewSprite {
                half: Vec2::splat(6.0),
                color: [200, 140, 80, 255],
                texture: ViewTexture::Rect,
            },
        ));
    }
}

/// Cell `(col, row)`'s centre in world px.
fn centre(col: u32, row: u32) -> Vec2 {
    (Vec2::new(col as f32, row as f32) + 0.5) * TILE_PX as f32
}

/// The minds at seeded cells, their needs drawn.
fn spawn_minds(world: &mut World, count: usize, seed: u64) {
    let mut rng = Pcg32::seeded(splitmix64(seed ^ START_SALT));
    for _ in 0..count {
        let at = centre(rng.next_u32() % CELLS, rng.next_u32() % CELLS);
        let mut stats = Stats::new();
        for need in NEEDS {
            stats = stats
                .with(need, rng.next_range(0.2, 1.0))
                .with_bounds(need, 0.0, 1.0);
        }
        let mut navigator = Navigator::new(NavGoal::point(at)).with_arrive(6.0);
        navigator.set_on(false);
        world.spawn_with((
            Position(at),
            PrevPosition(at),
            Velocity::default(),
            TopDownMover::new(SPEED),
            Intent::default(),
            navigator,
            stats,
            Mind::new(MIND),
            ViewSprite {
                half: Vec2::splat(4.0),
                color: [120, 200, 240, 255],
                texture: ViewTexture::Disc,
            },
        ));
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    app.add_plugin(StatsPlugin::new());
    app.add_plugin(SmartObjectsPlugin);
    // `think` and `behave` run before `interact`, which must be there.
    app.add_plugin(InteractPlugin);
    app.add_plugin(MindPlugin);
    {
        let world = app.world_mut();
        spawn_objects(world, cfg.int("objects") as usize, cfg.seed());
        spawn_minds(world, cfg.int("minds") as usize, cfg.seed());
        world.insert_resource(MindsState::default());
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            let size = Vec2::splat((CELLS * TILE_PX) as f32);
            let zoom = (VIEWPORT.x / size.x).min(VIEWPORT.y / size.y);
            *camera = CameraState {
                position: size * 0.5 - VIEWPORT / zoom * 0.5,
                zoom,
                rotation: 0.0,
                ..CameraState::new()
            };
        }
        world.insert_resource(BenchCounters::new(MindsCounts));
    }
    app.on_startup(|world, renderer| startup(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<MindsCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(FRAME, frame(cfg.seed())).after("bench_counters"),
    );
    app.set_extract_sprites(|world| {
        let mut batches = extract_tilemaps(world);
        batches.extend(view::extract_view(world));
        batches
    });
}
