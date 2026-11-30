//! `areas`: room changes behind the areas driver (8.1's third plan). Two
//! rooms built in code, `east` and `west`, hold `objects` objects each, a
//! static body drawn by the lean view, and `residents` residents keep
//! schedules across them, half in each room by day. A traveller, global
//! and unsaved, travels to the other room's door `period` frames after
//! each change completes, with fades of 0, so each change unloads the room
//! it leaves into kept records (its residents taken out whole as rows),
//! spawns the other in slices of `slice_ms` wall-clock milliseconds, or
//! `slice_objects` objects when set, and enters it (its residents put back).
//! Judged on `areas_travel` and `PreUpdate`'s p99, where a change's frames
//! sit. The kit's sim set runs the clock and the residents; the driver is
//! `tungsten::areas`; the physics plugin builds into a schedule the app
//! never runs, so the bodies' components register and no step runs.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Map, Value as Json, json};
use tungsten::App;
use tungsten::areas::{AreaChanged, Areas, AreasPlugin, start, travel};
use tungsten::core::physics::PhysicsPlugin;
use tungsten::core::{
    CameraState, DataRegistry, Entity, EventQueue, Plugin, Position, PrefabData, PrefabRegistry,
    Room, RoomRegistry, Schedule, Stage, World, system,
};
use tungsten::kit::sim::{Calendar, DaySchedule, Resident, ResidentList, Residents, SimPlugins};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen;
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "areas",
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
    Knob::int("objects", 1_000, 1, 20_000)
        .scaled()
        .note("Objects in each room, a static body each"),
    Knob::int("residents", 12, 0, 64).note("Residents on schedules across the two rooms"),
    Knob::int("period", 30, 1, 600).note("Frames from a change's end to the next travel"),
    Knob::float("slice_ms", 4.0, 0.1, 100.0)
        .note("Wall-clock ms of whole objects a change's frame spawns"),
    Knob::int("slice_objects", 0, 0, 100_000).note(
        "Objects a change's frame spawns, the same frames on every machine; 0 slices by `slice_ms`",
    ),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[
            ("objects", Value::Int(100)),
            ("slice_objects", Value::Int(25)),
        ],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The two rooms.
const ROOMS: [&str; 2] = ["east", "west"];
/// The objects' prefab.
const CRATE: &str = "bench_crate";
/// The residents' prefab.
const WALKER: &str = "bench_walker";
/// Objects a room's row holds.
const COLUMNS: i64 = 40;
/// The objects' spacing in px.
const SPACING: f32 = 24.0;
/// A cell's side in px.
const CELL: f32 = 16.0;
/// The bench's system, in `Update`.
const DRIVE: &str = "areas_drive";

fn row(_cfg: &BenchConfig) -> &'static str {
    "areas"
}

/// A room's size in px for `objects` objects: its grid and a cell's margin.
fn room_px(objects: i64) -> Vec2 {
    let rows = (objects + COLUMNS - 1) / COLUMNS;
    Vec2::new(COLUMNS as f32, rows as f32) * SPACING + Vec2::splat(CELL * 2.0)
}

fn derived(cfg: &BenchConfig) -> Json {
    let size = room_px(cfg.int("objects"));
    json!({
        "rooms": ROOMS,
        "room_px": [size.x, size.y],
        "slice": if cfg.int("slice_objects") > 0 { "objects" } else { "ms" },
    })
}

/// The `bench:` counters, read from the frame's final state: the frames
/// since the last change completed, the residents live and as rows, the
/// changes completed and whether one is in flight.
#[derive(Debug, Default)]
pub(crate) struct AreaCounts;

impl FrameCounters for AreaCounts {
    fn write(&self, world: &World, line: &mut String) {
        let drive = world.get_resource::<Drive>();
        let since = drive.map_or(0, |drive| drive.since_change);
        let changes = drive.map_or(0, |drive| drive.changes);
        let changing = u8::from(tungsten::areas::changing(world));
        let residents = residents(world);
        let _ = write!(
            line,
            " since_change={since} residents={residents} changes={changes} changing={changing}"
        );
    }

    fn reset(&mut self) {}
}

/// The residents: those live and those out of a loaded room as rows.
pub(crate) fn residents(world: &World) -> usize {
    let live = world.query::<&Resident>().count();
    let rows = world
        .get_resource::<Residents>()
        .map_or(0, |residents| residents.rows().count());
    live + rows
}

/// The bench's own state, a World resource: the traveller, the frames since
/// the last change completed, the changes so far and the room the next
/// travel goes to.
#[derive(Debug)]
pub(crate) struct Drive {
    traveller: Option<Entity>,
    period: u64,
    pub(crate) since_change: u64,
    pub(crate) changes: u64,
    started: bool,
}

/// [`DRIVE`]: the first frame enters `east` and spawns the traveller, once
/// the clock has started; each frame counts the frames since the last
/// change completed, and `period` of them after one, the traveller goes to
/// the other room's door.
fn drive(world: &mut World) {
    let Some(mut drive) = world.remove_resource::<Drive>() else {
        return;
    };
    if !drive.started {
        drive.started = true;
        start(world, ROOMS[0]).expect("the bench's first room");
        drive.traveller = Some(world.spawn_with((
            Position(Vec2::splat(CELL * 2.0)),
            ViewSprite {
                half: Vec2::splat(8.0),
                color: [240, 208, 96, 255],
                texture: ViewTexture::Disc,
            },
        )));
    }
    let completed = world
        .get_resource::<EventQueue<AreaChanged>>()
        .is_some_and(|queue| queue.iter_current().next().is_some());
    if completed {
        drive.changes += 1;
        drive.since_change = 0;
    } else {
        drive.since_change += 1;
    }
    let idle = !tungsten::areas::changing(world);
    if idle
        && drive.since_change >= drive.period
        && let Some(traveller) = drive.traveller
    {
        let here = world.get_resource::<Areas>().and_then(Areas::current);
        let to = if here == Some(ROOMS[0]) {
            ROOMS[1]
        } else {
            ROOMS[0]
        };
        let door = format!("{to}.door");
        if let Err(err) = travel(world, traveller, &door) {
            log::warn!(target: "bench", "areas: travel to {door}: {err}");
        }
    }
    world.insert_resource(drive);
}

/// A room: `objects` crates on a grid, its `door` and its `square`, in
/// cells of 16 px.
fn room(objects: i64) -> Room {
    let size = room_px(objects);
    let cells = (size / CELL).ceil().as_uvec2();
    let step = SPACING / CELL;
    let objects: Vec<Json> = (0..objects)
        .map(|index| {
            let at =
                Vec2::ONE + Vec2::new((index % COLUMNS) as f32, (index / COLUMNS) as f32) * step;
            json!({ "id": format!("crate_{index}"), "prefab": CRATE, "at": [at.x, at.y] })
        })
        .collect();
    let square = cells.as_vec2() * 0.5;
    Room::from_json(
        &json!({
            "version": 1, "cell": [CELL as u32, CELL as u32], "size": [cells.x, cells.y],
            "objects": objects,
            "places": [
                { "id": "door", "point": [1, 1] },
                { "id": "square", "point": [square.x, square.y] }
            ],
        })
        .to_string(),
    )
    .expect("the bench's room")
}

/// The prefabs, the two rooms, the calendar, the two day schedules and the
/// residents, half keeping each room by day, after manifest composition,
/// which replaces the rooms and the data.
fn place_rooms(world: &mut World, (objects, residents): (i64, i64)) {
    let prefab =
        |value: Json| -> PrefabData { serde_json::from_value(value).expect("the bench's prefab") };
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let prefabs = world.resource_mut::<PrefabRegistry>();
    prefabs.insert(
        CRATE.into(),
        prefab(json!({ "components": { "rigid_body": {
            "kind": "static", "shape": { "kind": "aabb", "half_extents": [6, 6] } } } })),
    );
    prefabs.insert(WALKER.into(), prefab(json!({ "tag": "walker" })));
    world.insert_resource(RoomRegistry::new());
    for id in ROOMS {
        world
            .insert_room(id, room(objects))
            .expect("the bench's room compiles");
    }
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 1, "start": { "hour": 10 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .expect("the bench's calendar");
    let day = |by_day: &str, by_night: &str| -> DaySchedule {
        serde_json::from_value(json!({ "blocks": [
            { "from": 6, "to": 18, "at": format!("{by_day}.square"), "activity": "work" },
            { "from": 18, "to": 6, "at": format!("{by_night}.square"), "activity": "sleep" }
        ] }))
        .expect("the bench's schedule")
    };
    let residents: Map<String, Json> = (0..residents)
        .map(|k| {
            let schedule = if k % 2 == 0 { "east_day" } else { "west_day" };
            (
                format!("r{k}"),
                json!({ "prefab": WALKER, "schedule": schedule }),
            )
        })
        .collect();
    let residents: ResidentList =
        serde_json::from_value(Json::Object(residents)).expect("the bench's residents");
    let data = world.resource_mut::<DataRegistry>();
    data.insert("bench_days", calendar);
    data.insert("east_day", day("east", "west"));
    data.insert("west_day", day("west", "east"));
    data.insert("bench_residents", residents);
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    let crate_look = ViewSprite {
        half: Vec2::splat(6.0),
        color: [150, 120, 90, 255],
        texture: ViewTexture::Rect,
    };
    let driver = AreasPlugin::new((crate_look,)).fade(0.0, 0.0, [0.0, 0.0, 0.0, 1.0]);
    let slice = cfg.int("slice_objects");
    let driver = if slice > 0 {
        driver.slice_objects(slice as usize)
    } else {
        driver.slice_ms(cfg.float("slice_ms") as f32)
    };
    app.add_plugins(SimPlugins::set());
    app.add_plugin(driver);
    {
        let world = app.world_mut();
        PhysicsPlugin.build(&mut Schedule::new(), world);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            let size = room_px(cfg.int("objects"));
            let zoom = (VIEWPORT.x / size.x).min(VIEWPORT.y / size.y);
            *camera = CameraState {
                position: size * 0.5 - VIEWPORT / zoom * 0.5,
                zoom,
                rotation: 0.0,
                ..CameraState::new()
            };
        }
        world.insert_resource(Drive {
            traveller: None,
            period: cfg.int("period") as u64,
            since_change: 0,
            changes: 0,
            started: false,
        });
        world.insert_resource(BenchCounters::new(AreaCounts));
    }
    let counts = (cfg.int("objects"), cfg.int("residents"));
    app.on_startup(move |world, renderer| {
        r#gen::register_view_textures(world, renderer);
        place_rooms(world, counts);
    });
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<AreaCounts>),
    );
    app.add_system_to(Stage::Update, system(DRIVE, drive));
    app.set_extract_sprites(view::extract_view);
}

/// The startup hook's World part at `cfg`, for the counter guard, which
/// runs no renderer.
#[cfg(test)]
pub(crate) fn startup(
    world: &mut World,
    textures: &mut dyn crate::r#gen::TextureSink,
    cfg: &BenchConfig,
) {
    r#gen::register_view_textures(world, textures);
    place_rooms(world, (cfg.int("objects"), cfg.int("residents")));
}
