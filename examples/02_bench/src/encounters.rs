//! `encounters`: villagers and guards in one square (redo 8.14's second
//! plan). An open square of 32 px cells, two cells a character a side and
//! 16 at the least, built in code at startup and walled round its border;
//! `villagers` bodiless movers of the faction `villagers` and `guards` of
//! the faction `watch`, on seeded cells, and a well for every 20 villagers
//! (3 at the least). A villager sees the villagers within 160 px all round,
//! shares with its friends within 120 px and offers a `chat` meeting and a
//! `confront` advert; its mind chooses another's `chat` by distance or a
//! `stroll` to a well, which it walks by the pattern `bench_wander` before
//! it waits by `bench_amble`. A guard sees the villagers within 240 px and
//! its mind chooses a thief's `confront` advert by `witnessed`. Every
//! `thefts` frames a seeded villager makes a `theft` act on its nearest
//! neighbour. `AiDetail` inserted and the camera on the square's centre.
//! Judged on `relations`, `perceive`, `think` and `neighbours`. The kit's
//! mover, navigation, pattern, perception, relations, smart object and
//! mind plugins run in the app's schedule with their phases; no
//! `KitPlugins::set()`. The data is staged at startup, after manifest
//! composition, from files in the OS's temp folder.

use std::fmt::Write as _;
use std::path::Path;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::{
    Bundle, CameraState, Entity, LayerKind, Pcg32, Position, PrevPosition, Stage, StagedLoad,
    TilemapData, TilemapInstance, TilemapRegistry, Time, Velocity, World, splitmix64, system,
};
use tungsten::kit::{
    Acts, Advert, AiDetail, Intent, InteractPlugin, Meet, Mind, MindPlugin, NavGoal, NavPlugin,
    Navigator, Pattern, PatternPlugin, Perception, PerceptionPlugin, Phase, Relations,
    RelationsPlugin, SmartObject, SmartObjectsPlugin, Stance, TagFilter, Tags, TagsPlugin,
    TopDownMover, TopDownMoverPlugin, describe_agent, make_act,
};
use tungsten::{App, WindowSize, extract_tilemaps};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "encounters",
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
    Knob::int("villagers", 500, 2, 5_000)
        .scaled()
        .note("Villagers, each meeting another to chat or strolling to a well"),
    Knob::int("guards", 20, 0, 500)
        .scaled()
        .note("Guards of the watch, each confronting a thief it saw"),
    // At most the `unseen` guard's 240, so a row with thefts can hold it.
    Knob::int("thefts", 60, 0, 240).note(
        "Frames between thefts, each a seeded villager's on its nearest neighbour; 0 for none",
    ),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("villagers", Value::Int(60)), ("guards", Value::Int(4))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID, a cell's side in px and the least cells a side.
const MAP: &str = "bench_encounters";
const TILE_PX: u32 = 32;
const LEAST_CELLS: u32 = 16;
/// The villagers a well, and the least wells.
const WELL_EVERY: i64 = 20;
const LEAST_WELLS: i64 = 3;
/// The tags the bench declares: its characters' and its adverts'.
const VILLAGER: &str = "bench.villager";
const GUARD: &str = "bench.guard";
const CHAT_TAG: &str = "advert.chat";
const STROLL_TAG: &str = "advert.stroll";
const CONFRONT_TAG: &str = "advert.confront";
/// The factions, the act, the minds, the behaviours and the patterns.
const VILLAGERS: &str = "villagers";
const WATCH: &str = "watch";
const THEFT: &str = "theft";
const VILLAGER_MIND: &str = "bench_villager";
const GUARD_MIND: &str = "bench_guard";
const CHAT: &str = "bench_chat";
const HOST_CHAT: &str = "bench_host_chat";
const STROLL: &str = "bench_stroll";
const CONFRONT: &str = "bench_confront";
const AMBLE: &str = "bench_amble";
const WANDER: &str = "bench_wander";
/// The paces in px a second, the sights' ranges and sharing's radius in px.
const VILLAGER_SPEED: f32 = 48.0;
const GUARD_SPEED: f32 = 64.0;
const VILLAGER_SIGHT: f32 = 160.0;
const GUARD_SIGHT: f32 = 240.0;
const SHARE: f32 = 120.0;
/// The witnesses' search past the guards' sight: the step's motion since
/// the witness pass, with room to spare.
const SLACK: f32 = TILE_PX as f32;
/// The seed's salts: the starts and the thefts.
const START_SALT: u64 = 0x656e_636f_5f73_7461;
const THEFT_SALT: u64 = 0x656e_636f_5f74_6866;
/// The bench's systems: the frame's start, before the steps, and the
/// tally, once a step after the AI's.
const FRAME: &str = "encounters_frame";
const TALLY: &str = "encounters_tally";

fn row(_cfg: &BenchConfig) -> &'static str {
    "encounters"
}

/// The square's cells a side: two a character, [`LEAST_CELLS`] at the least.
fn cells(cfg: &BenchConfig) -> u32 {
    let characters = (cfg.int("villagers") + cfg.int("guards")) as f32;
    ((characters.sqrt() * 2.0).ceil() as u32).max(LEAST_CELLS)
}

fn wells(cfg: &BenchConfig) -> i64 {
    (cfg.int("villagers") / WELL_EVERY).max(LEAST_WELLS)
}

fn derived(cfg: &BenchConfig) -> Json {
    json!({
        "cells": [cells(cfg), cells(cfg)],
        "cell": TILE_PX,
        "wells": wells(cfg),
    })
}

/// Whether `(col, row)` of a square `cells` a side is a wall: its border.
fn border(col: u32, row: u32, cells: u32) -> bool {
    col == 0 || row == 0 || col == cells - 1 || row == cells - 1
}

/// Cell `(col, row)`'s centre in world px.
fn centre(col: u32, row: u32) -> Vec2 {
    (Vec2::new(col as f32, row as f32) + 0.5) * TILE_PX as f32
}

/// The data, written and staged: the factions, the act, the patterns, the
/// minds and the behaviours.
fn load_data(world: &mut World) -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!(
        "tungsten-bench-encounters-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir)?;
    let files = [
        ("factions", VILLAGERS, json!({})),
        ("factions", WATCH, json!({})),
        (
            "acts",
            THEFT,
            json!({ "tags": ["act.theft"], "opinion": -20, "forget": 30 }),
        ),
        (
            "patterns",
            AMBLE,
            json!({ "contributors": [
                { "path": {} },
                { "separation": { "radius": 10 } },
                { "walls": {} }
            ] }),
        ),
        (
            "patterns",
            WANDER,
            json!({ "contributors": [
                { "path": {} },
                { "wander": { "every": 2, "weight": 0.3 } },
                { "separation": { "radius": 10 } },
                { "walls": {} }
            ] }),
        ),
        (
            "minds",
            VILLAGER_MIND,
            json!({ "considerations": [
                { "input": "distance", "curve": [[0, 1], [320, 0]], "with": { "any": [CHAT_TAG] } },
                { "input": "distance", "curve": [[0, 0.4], [1600, 0.2]], "with": { "any": [STROLL_TAG] } }
            ], "search": 480 }),
        ),
        (
            "minds",
            GUARD_MIND,
            json!({ "considerations": [
                { "input": { "witnessed": { "any": ["act.theft"] } }, "with": { "any": [CONFRONT_TAG] } }
            ], "search": 480 }),
        ),
        (
            "behaviours",
            CHAT,
            json!({ "steps": [{ "pattern": AMBLE }, { "go": "spot" }, { "meet": {} }, { "wait": 2 }] }),
        ),
        (
            "behaviours",
            HOST_CHAT,
            json!({ "steps": [{ "pattern": AMBLE }, { "wait": "rethink" }] }),
        ),
        (
            "behaviours",
            STROLL,
            json!({ "steps": [{ "pattern": WANDER }, { "go": "spot" }, { "pattern": AMBLE }, { "wait": 2 }] }),
        ),
        (
            "behaviours",
            CONFRONT,
            json!({ "steps": [{ "pattern": AMBLE }, { "go": "spot" }, { "wait": 1 }] }),
        ),
    ];
    let staged = stage(world, &dir, files);
    let _ = std::fs::remove_dir_all(&dir);
    staged?
        .commit(world)
        .map_err(|error| anyhow::anyhow!("{error}"))
}

/// `files` written to `dir` and staged, each through its kind's load check.
fn stage<I>(world: &World, dir: &Path, files: I) -> anyhow::Result<StagedLoad>
where
    I: IntoIterator<Item = (&'static str, &'static str, Json)>,
{
    let mut staged = StagedLoad::new();
    for (kind, id, value) in files {
        let path = dir.join(format!("{kind}.{id}.json"));
        std::fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        staged.add_data(world, kind, id, &path)?;
    }
    Ok(staged)
}

/// The startup hook's World part at `cfg`, for the counter guard, which
/// runs no renderer.
#[cfg(test)]
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink, cfg: &BenchConfig) {
    place_square(world, textures, cells(cfg));
}

/// The square, `cells` a side: walls round its border in a collision
/// layer, so the navigators search paths inside it; registered after
/// manifest composition, which replaces the registry, and placed at the
/// origin. The data staged.
fn place_square(world: &mut World, textures: &mut dyn TextureSink, cells: u32) {
    r#gen::register_view_textures(world, textures);
    let mut map = TilemapData::new(TILE_PX, TILE_PX, cells, cells);
    let wall = map.add_tile("bench_encounters_wall".to_string());
    let walls = map.add_layer("walls", LayerKind::Collision);
    for row in 0..cells {
        for col in 0..cells {
            if border(col, row, cells) {
                map.set_tile(walls, col, row, wall);
            }
        }
    }
    world
        .get_resource_mut::<TilemapRegistry>()
        .expect("TilemapRegistry resource missing")
        .insert(MAP.to_string(), map);
    let entity = world.spawn();
    world.insert(entity, TilemapInstance::new(MAP, Vec2::ZERO));
    load_data(world).expect("the encounters' data loads");
}

/// A villager, and whether it hosted a started meeting at the last tally.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Villager {
    hosting: bool,
}

/// The run's state: the frames begun, the meetings started and the steps
/// since the last start, the thefts witnessed by another than their victim
/// and the steps since the last, and the thefts made this frame, read at
/// the tally after the witness pass.
#[derive(Debug, Default)]
pub(crate) struct EncountersState {
    pub(crate) frame: u64,
    pub(crate) meetings: u64,
    pub(crate) quiet: u64,
    pub(crate) witnessed: u64,
    pub(crate) unseen: u64,
    pending: Vec<Theft>,
}

/// A theft made: its thief, its victim and its game second.
#[derive(Debug, Clone, Copy)]
struct Theft {
    thief: Entity,
    victim: Entity,
    at: f64,
}

/// The `bench:` counters, read from the frame's final state: the
/// villagers, the meetings started, the steps since the last, the thefts
/// witnessed and the steps since the last.
#[derive(Debug, Default)]
pub(crate) struct EncountersCounts;

impl FrameCounters for EncountersCounts {
    fn write(&self, world: &World, line: &mut String) {
        let villagers = world.query::<&Villager>().count();
        let (meetings, quiet, witnessed, unseen) = world
            .get_resource::<EncountersState>()
            .map_or((0, 0, 0, 0), |state| {
                (state.meetings, state.quiet, state.witnessed, state.unseen)
            });
        let _ = write!(
            line,
            " villagers={villagers} meetings={meetings} quiet={quiet} witnessed={witnessed} unseen={unseen}"
        );
    }

    fn reset(&mut self) {}
}

/// [`FRAME`], once a frame before its steps, after the counters: every
/// `thefts` frames a seeded villager's theft on its nearest neighbour,
/// kept for the tally.
fn frame(seed: u64, thefts: u64) -> impl FnMut(&mut World) + 'static {
    let mut rng = Pcg32::seeded(splitmix64(seed ^ THEFT_SALT));
    let mut villagers: Vec<(Entity, Vec2)> = Vec::new();
    move |world| {
        let Some(state) = world.get_resource_mut::<EncountersState>() else {
            return;
        };
        state.frame += 1;
        if thefts == 0 || !state.frame.is_multiple_of(thefts) {
            return;
        }
        villagers.clear();
        villagers.extend(
            world
                .query::<(Entity, &Position, &Villager)>()
                .map(|(entity, position, _)| (entity, position.0)),
        );
        if villagers.len() < 2 {
            return;
        }
        let (thief, from) = villagers[rng.next_u32() as usize % villagers.len()];
        let Some(&(victim, _)) = villagers
            .iter()
            .filter(|&&(other, _)| other != thief)
            .min_by(|a, b| from.distance(a.1).total_cmp(&from.distance(b.1)))
        else {
            return;
        };
        let at = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
        if make_act(world, THEFT, thief, Some(victim))
            && let Some(state) = world.get_resource_mut::<EncountersState>()
        {
            state.pending.push(Theft { thief, victim, at });
        }
    }
}

/// Whether a character with relations within the guards' sight of
/// `theft`'s thief, and [`SLACK`] for the step's motion since the pass,
/// not its victim, keeps a record of it as a witness.
fn witnessed(world: &World, theft: Theft) -> bool {
    let Some(point) = world
        .get::<Position>(theft.thief)
        .map(|position| position.0)
    else {
        return false;
    };
    world
        .query::<(Entity, &Position, &Relations)>()
        .filter(|&(entity, position, _)| {
            entity != theft.thief
                && entity != theft.victim
                && position.0.distance(point) <= GUARD_SIGHT + SLACK
        })
        .any(|(entity, _, _)| {
            describe_agent(world, entity)
                .records
                .iter()
                .any(|act| act.actor == theft.thief && act.at >= theft.at && !act.told)
        })
}

/// [`TALLY`], once a step after the AI's: each villager now hosting a
/// started meeting that was not at the last tally counted a start; once
/// the witness pass has run, each theft made witnessed by another than its
/// victim counted; the steps since the last of each kept.
fn tally(world: &mut World) {
    let mut started = 0;
    for (mind, villager) in world.query_mut::<(&Mind, &mut Villager)>() {
        let hosting = mind.behaviour() == Some(HOST_CHAT);
        if hosting && !villager.hosting {
            started += 1;
        }
        villager.hosting = hosting;
    }
    // The thefts read once the pass has run: none waits.
    let passed = world.get_resource::<Acts>().is_none_or(Acts::is_empty);
    let Some(state) = world.get_resource_mut::<EncountersState>() else {
        return;
    };
    let mut pending = if passed {
        std::mem::take(&mut state.pending)
    } else {
        Vec::new()
    };
    let seen = pending
        .iter()
        .filter(|&&theft| witnessed(world, theft))
        .count() as u64;
    pending.clear();
    let state = world.resource_mut::<EncountersState>();
    state.meetings += started;
    state.quiet = if started > 0 { 0 } else { state.quiet + 1 };
    state.witnessed += seen;
    state.unseen = if seen > 0 { 0 } else { state.unseen + 1 };
    if passed {
        // The list's room kept for the next thefts.
        state.pending = pending;
    }
}

/// The wells on seeded cells inside the border, each a `stroll` advert of
/// 32 places.
fn spawn_wells(world: &mut World, cfg: &BenchConfig, rng: &mut Pcg32) {
    let cells = cells(cfg);
    for _ in 0..wells(cfg) {
        let at = centre(
            2 + rng.next_u32() % (cells - 4),
            2 + rng.next_u32() % (cells - 4),
        );
        let stroll = Advert::new("stroll", STROLL)
            .with_tags([STROLL_TAG])
            .with_capacity(32);
        world.spawn_with((
            Position(at),
            SmartObject::new([stroll]),
            ViewSprite {
                half: Vec2::splat(8.0),
                color: [90, 140, 200, 255],
                texture: ViewTexture::Rect,
            },
        ));
    }
}

/// The villagers and then the guards on seeded cells inside the border,
/// each standing until its mind chooses.
fn spawn_characters(world: &mut World, cfg: &BenchConfig, rng: &mut Pcg32) {
    let cells = cells(cfg);
    let villagers = cfg.int("villagers") as usize;
    let guards = cfg.int("guards") as usize;
    let villager = TagFilter::new().any([VILLAGER]);
    for k in 0..villagers + guards {
        let at = centre(
            1 + rng.next_u32() % (cells - 2),
            1 + rng.next_u32() % (cells - 2),
        );
        let mut navigator = Navigator::new(NavGoal::point(at)).with_arrive(6.0);
        navigator.set_on(false);
        let moving = (
            Position(at),
            PrevPosition(at),
            Velocity::default(),
            Intent::default(),
            navigator,
            Pattern::new(AMBLE),
        );
        if k < villagers {
            let chat = Advert::new("chat", CHAT)
                .with_tags([CHAT_TAG])
                .with_meet(Meet::new(HOST_CHAT));
            let confront = Advert::new("confront", CONFRONT).with_tags([CONFRONT_TAG]);
            world.spawn_with(
                moving.with((
                    TopDownMover::new(VILLAGER_SPEED),
                    Perception::new()
                        .with_sight(VILLAGER_SIGHT, villager.clone())
                        .with_share(SHARE, villager.clone())
                        .with_share_stance(Stance::Friendly),
                    Relations::new(VILLAGERS),
                    Mind::new(VILLAGER_MIND),
                    SmartObject::new([chat, confront]),
                    Tags::new([VILLAGER]),
                    Villager::default(),
                    ViewSprite {
                        half: Vec2::splat(4.0),
                        color: [220, 190, 120, 255],
                        texture: ViewTexture::Disc,
                    },
                )),
            );
        } else {
            world.spawn_with(moving.with((
                TopDownMover::new(GUARD_SPEED),
                Perception::new().with_sight(GUARD_SIGHT, villager.clone()),
                Relations::new(WATCH),
                Mind::new(GUARD_MIND),
                Tags::new([GUARD]),
                ViewSprite {
                    half: Vec2::splat(5.0),
                    color: [200, 80, 80, 255],
                    texture: ViewTexture::Disc,
                },
            )));
        }
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugin(TagsPlugin::new().with_tags([
        VILLAGER,
        GUARD,
        CHAT_TAG,
        STROLL_TAG,
        CONFRONT_TAG,
    ]));
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    app.add_plugin(PatternPlugin);
    app.add_plugin(PerceptionPlugin);
    app.add_plugin(RelationsPlugin);
    app.add_plugin(SmartObjectsPlugin);
    // `think` and `behave` run before `interact`, which must be there.
    app.add_plugin(InteractPlugin);
    app.add_plugin(MindPlugin);
    let cells = cells(cfg);
    {
        let world = app.world_mut();
        let mut rng = Pcg32::seeded(splitmix64(cfg.seed() ^ START_SALT));
        spawn_wells(world, cfg, &mut rng);
        spawn_characters(world, cfg, &mut rng);
        world.insert_resource(AiDetail::new());
        world.insert_resource(EncountersState::default());
        let side = Vec2::splat((cells * TILE_PX) as f32);
        let middle = side * 0.5;
        let window = world.get_resource::<WindowSize>().map_or(side, |size| {
            Vec2::new(size.width as f32, size.height as f32)
        });
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
            camera.position = middle - window * 0.5;
        }
        world.insert_resource(BenchCounters::new(EncountersCounts));
    }
    app.on_startup(move |world, renderer| place_square(world, renderer, cells));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<EncountersCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(FRAME, frame(cfg.seed(), cfg.int("thefts") as u64)).after("bench_counters"),
    );
    app.add_system_to(
        Phase::Overlap.stage(),
        Phase::Overlap.join(system(TALLY, tally)),
    );
    app.set_extract_sprites(|world| {
        let mut batches = extract_tilemaps(world);
        batches.extend(view::extract_view(world));
        batches
    });
}
