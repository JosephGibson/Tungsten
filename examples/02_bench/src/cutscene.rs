//! `cutscene`: a cutscene on the game clock (8.1's third plan). `actors`
//! puppets stand on a grid, each tagged by its index; the cutscene `loop`
//! pans its scripted rig across them, moves every actor out on an eased
//! move, fades the screen half way, runs a talk the bench advances every
//! `advance` frames, waits for every move, moves them back and fades in,
//! and the bench plays it again in the frame it ends, so one always runs.
//! Judged on `cutscene_tick` and `FixedUpdate`; `cutscene_move` writes the
//! moves' points. The kit's dialogue and cutscene plugins run in the app's
//! schedule with their phases; no `KitPlugins::set()`.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::App;
use tungsten::core::{CameraState, DataRegistry, Position, Stage, Tag, Transform, World, system};
use tungsten::kit::{
    CUTSCENE_TICK, Conversation, Cutscene, CutscenePlugin, Cutscenes, Dialogue, DialoguePlugin,
    Phase, Speaker, cutscene,
};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen;
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "cutscene",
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
    Knob::int("actors", 64, 1, 120)
        .scaled()
        .note("Puppets the cutscene moves, each on an eased move out and back"),
    Knob::float("move", 1.0, 0.1, 10.0).note("Game seconds a move takes"),
    Knob::int("advance", 20, 1, 600).note("Frames between the bench's advances of the talk"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[
            ("actors", Value::Int(8)),
            ("move", Value::Float(0.25)),
            ("advance", Value::Int(10)),
        ],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The cutscene's ID.
pub(crate) const LOOP: &str = "loop";
/// The grid's columns.
const COLUMNS: usize = 16;
/// The grid's spacing in px.
const SPACING: f32 = 64.0;
/// How far a move goes, in px.
const REACH: Vec2 = Vec2::new(24.0, 16.0);
/// The bench's system after the tick: it plays the cutscene again.
const REPLAY: &str = "cutscene_replay";
/// The bench's system in `Update`: it advances the talk.
const ADVANCE: &str = "cutscene_advance";

fn row(_cfg: &BenchConfig) -> &'static str {
    "cutscene"
}

/// Actor `index`'s point.
fn spot(index: usize) -> Vec2 {
    Vec2::splat(SPACING) + Vec2::new((index % COLUMNS) as f32, (index / COLUMNS) as f32) * SPACING
}

/// The steps a loop of `actors` holds.
fn steps(actors: usize) -> usize {
    actors * 2 + 7
}

fn derived(cfg: &BenchConfig) -> Json {
    json!({ "steps": steps(cfg.int("actors") as usize) })
}

/// The `bench:` counters, read from the frame's final state: the actors,
/// the running cutscene's steps, the loops played and whether a talk runs.
#[derive(Debug, Default)]
pub(crate) struct CutsceneCounts;

impl FrameCounters for CutsceneCounts {
    fn write(&self, world: &World, line: &mut String) {
        let actors = world.query::<(&Tag, &ViewSprite)>().count();
        let steps = running_steps(world);
        let loops = world
            .get_resource::<Replay>()
            .map_or(0, |replay| replay.loops);
        let talking = u8::from(
            world
                .get_resource::<Dialogue>()
                .is_some_and(|dialogue| dialogue.current().is_some()),
        );
        let _ = write!(
            line,
            " actors={actors} steps={steps} loops={loops} talking={talking}"
        );
    }

    fn reset(&mut self) {}
}

/// The running cutscene's steps, 0 with none.
pub(crate) fn running_steps(world: &World) -> usize {
    world
        .get_resource::<Cutscenes>()
        .and_then(Cutscenes::running)
        .and_then(|id| world.get_resource::<DataRegistry>()?.get::<Cutscene>(id))
        .map_or(0, Cutscene::len)
}

/// The loops played, a World resource.
#[derive(Debug, Default)]
pub(crate) struct Replay {
    pub(crate) loops: u64,
}

/// [`REPLAY`], after the tick: plays the loop again in the frame it ends.
fn replay(world: &mut World) {
    if cutscene::running(world).is_none() && cutscene::play(world, LOOP, None, None) {
        world.resource_mut::<Replay>().loops += 1;
    }
}

/// The loop for `actors` actors over `seconds` a move: a pan, every actor
/// out, a half fade, a talk, the moves waited for, every actor back and
/// the fade cleared.
fn the_loop(actors: usize, seconds: f64) -> Cutscene {
    let mut steps = vec![json!({ "camera": {
        "at": [spot(COLUMNS - 1).x, spot(actors - 1).y * 0.5], "time": seconds, "ease": "sine_in_out" } })];
    let moves = |by: Vec2| -> Vec<Json> {
        (0..actors)
            .map(|index| {
                json!({ "move": { "who": { "tag": format!("actor_{index}") }, "by": [by.x, by.y],
                    "time": seconds, "ease": "sine_in_out" } })
            })
            .collect()
    };
    steps.extend(moves(REACH));
    steps.push(json!({ "fade": { "to": 0.5, "time": seconds * 0.5, "wait": false } }));
    steps.push(json!({ "talk": { "dialogue": "bench_chat",
        "speaker": { "tag": "actor_0" }, "listener": { "tag": format!("actor_{}", actors.min(2) - 1) } } }));
    steps.push(json!({ "wait": "all" }));
    steps.extend(moves(-REACH));
    steps.push(json!({ "fade": { "to": 0.0, "time": seconds * 0.5 } }));
    steps.push(json!({ "camera": { "at": [spot(0).x, spot(0).y] } }));
    steps.push(json!({ "wait": "all" }));
    serde_json::from_value(json!({ "steps": steps, "lock": false })).expect("the bench's loop")
}

/// The speaker, the two-line talk and the loop.
fn insert_data(world: &mut World, actors: usize, seconds: f64) {
    let chat: Conversation = serde_json::from_value(json!({
        "speaker": "bench_keeper", "start": "hi",
        "nodes": { "hi": { "lines": ["Hold the line.", "Now back."] } }
    }))
    .expect("the bench's talk");
    let data = world.resource_mut::<DataRegistry>();
    data.insert("bench_keeper", Speaker::new("Keeper"));
    data.insert("bench_chat", chat);
    data.insert(LOOP, the_loop(actors, seconds));
}

/// The actors on their grid, each a puppet tagged `actor_<index>`.
fn spawn_actors(world: &mut World, actors: usize) {
    for index in 0..actors {
        let at = spot(index);
        world.spawn_with((
            Position(at),
            Transform::from_position(at),
            Tag::new(format!("actor_{index}")),
            ViewSprite {
                half: Vec2::splat(8.0),
                color: [120, 200, 240, 255],
                texture: ViewTexture::Disc,
            },
        ));
    }
}

/// [`ADVANCE`]: every `every` frames, the running talk's next line.
fn advancer(every: u64) -> impl FnMut(&mut World) + 'static {
    let mut frame = 0_u64;
    move |world| {
        frame += 1;
        let talking = world
            .get_resource::<Dialogue>()
            .is_some_and(|dialogue| dialogue.current().is_some());
        if talking && frame.is_multiple_of(every) {
            Dialogue::advance(world);
        }
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    let actors = cfg.int("actors") as usize;
    app.add_plugin(DialoguePlugin);
    app.add_plugin(CutscenePlugin);
    {
        let world = app.world_mut();
        insert_data(world, actors, cfg.float("move"));
        spawn_actors(world, actors);
        world.insert_resource(Replay::default());
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            let rows = actors.div_ceil(COLUMNS) as f32;
            let size = Vec2::new(COLUMNS as f32 + 1.0, rows + 1.0) * SPACING;
            let zoom = (VIEWPORT.x / size.x).min(VIEWPORT.y / size.y);
            *camera = CameraState {
                zoom,
                ..CameraState::new()
            };
        }
        world.insert_resource(BenchCounters::new(CutsceneCounts));
    }
    app.on_startup(|world, renderer| r#gen::register_view_textures(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<CutsceneCounts>),
    );
    app.add_system_to(
        Phase::React.stage(),
        Phase::React.join(system(REPLAY, replay).after(CUTSCENE_TICK)),
    );
    app.add_system_to(
        Stage::Update,
        system(ADVANCE, advancer(cfg.int("advance") as u64)),
    );
    app.set_extract_sprites(view::extract_view);
}
