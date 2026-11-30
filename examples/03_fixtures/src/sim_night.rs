//! The `sim_night` scene (redo 8.9's first part): §10.4's eight hours
//! asleep in the cold, there for its look. Pell lies in the shack's bed at
//! 21:50 beside the stove, outdoors −1 °C and falling; the night starts at
//! 22:00 ([`NIGHT_START`], [`sleep`]): the stove lit with three hours of
//! fuel, the shack exchanging heat at 0.5 an hour, Pell asleep, her body
//! temperature, rest and food moving; then a skip to 06:00 ends at her
//! `rested` band's `wake`, 05:54. The calendar's `ambient` dims the room
//! at 22:00 and lights it at 06:00: Pell's lit sprite by the lit path, the
//! unlit walls, floor and bed by [`NIGHT_DIM`]; the stove glows until its
//! fire is out.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! data and prefabs are inline JSON: the prefabs go in the World's registry
//! as `story`'s do, and the data (the `stats` declarations, whose type is
//! the kit's own, the calendar, the effect and the curves) through a staged
//! load of files in the OS's temp folder, so every kind's load check runs
//! as a manifest's would. `tests/integration/sim_night.rs` walks it.
//!
//! Script hooks: the kit's sim probes and actions (`sim_time`, `sim_value`,
//! `explain_rate`, `explain_skip`, `sim_skip`, `sim_speed`), which a demo
//! drives: frames at 6× to 22:00, a skip to 06:00 watching Pell.

use std::path::{Path, PathBuf};

use glam::{Vec2, Vec3};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::{
    AmbientLight, CameraController, Config, DataRef, Entity, FixedRig, PrefabData, PrefabRegistry,
    RigKind, Sprite, StagedLoad, World, system,
};
use tungsten::kit::sim::{SIM_PASS, SimClock, SimPlugins, changed, settle};
use tungsten::kit::{EffectRequest, KitExplain, KitPlugins, Phase, Stats, Tags};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The scene's system, in the tick phase after the sim's pass: it starts
/// the night at the first step at 22:00 or past it.
pub const NIGHT_START: &str = "night_start";
/// The scene's system after [`NIGHT_START`]: each unlit room sprite's
/// colour by day times the World's ambient light, as the lit path lights
/// Pell, and the stove's once its fire is out.
pub const NIGHT_DIM: &str = "night_dim";
/// Pell's kit tag, which the script hooks name her by.
pub const PELL: &str = "night.pell";
/// The calendar's world time at the scene's start, 21:50, and the
/// night's, 22:00, in world milliseconds.
pub const START: u64 = (21 * 60 + 50) * 60_000;
pub const NIGHT: u64 = 22 * 3_600_000;

/// The shack's rect in world pixels, centred on the origin, where the
/// camera holds: its walls stand inside its edge, its floor within them.
const SHACK: [f32; 4] = [-192.0, -128.0, 384.0, 256.0];
const TILE: f32 = 32.0;
/// The room's colours by day, linear: the walls, the floor's two shades and
/// the bed.
const WALL: [u8; 4] = [62, 46, 36, 255];
const FLOOR: [[u8; 4]; 2] = [[150, 124, 92, 255], [136, 110, 80, 255]];
const BED: [u8; 4] = [128, 48, 40, 255];
/// The stove's cold iron, once `fire.out` holds.
const STOVE_OUT: [u8; 4] = [40, 36, 34, 255];
const STOVE_AT: Vec2 = Vec2::new(112.0, -64.0);
const BED_AT: Vec2 = Vec2::new(-112.0, 32.0);
const PELL_AT: Vec2 = Vec2::new(-112.0, 32.0);

/// Runs the scene in a window.
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — sim night (redo 8.9)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins and systems: the kit's set and the sim's,
/// [`NIGHT_START`] and [`NIGHT_DIM`]. A test builds the same, then loads
/// the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_plugins(SimPlugins::set());
    app.add_system_to(
        Phase::Tick.stage(),
        Phase::Tick
            .join(system(NIGHT_START, night_start))
            .after(SIM_PASS),
    );
    app.add_system_to(
        Phase::Tick.stage(),
        Phase::Tick
            .join(system(NIGHT_DIM, night_dim))
            .after(NIGHT_START),
    );
}

/// A room sprite's colour by day, which [`NIGHT_DIM`] multiplies by the
/// ambient.
#[derive(Debug, Clone, Copy)]
struct ByDay([u8; 4]);

/// [`NIGHT_DIM`]: each room sprite's colour by day times the ambient, and
/// the stove's cold iron once its fire is out.
fn night_dim(world: &mut World) {
    let ambient = world
        .get_resource::<AmbientLight>()
        .map_or(Vec3::ONE, |light| light.0);
    for (ByDay(colour), sprite) in world.query_mut::<(&ByDay, &mut Sprite)>() {
        sprite.color = dimmed(*colour, ambient);
    }
    let Some(scene) = world.get_resource::<NightScene>().copied() else {
        return;
    };
    let out = world
        .get::<Tags>(scene.stove)
        .is_some_and(|tags| tags.has("fire.out"));
    if out && let Some(sprite) = world.get_mut::<Sprite>(scene.stove) {
        sprite.color = dimmed(STOVE_OUT, ambient);
    }
}

/// `colour` under `ambient`, both linear.
fn dimmed(colour: [u8; 4], ambient: Vec3) -> [u8; 4] {
    let lit = |channel: usize| (f32::from(colour[channel]) * ambient[channel]).round() as u8;
    [lit(0), lit(1), lit(2), colour[3]]
}

/// [`NIGHT_START`]: the night once, at the first step at 22:00 or past it.
fn night_start(world: &mut World) {
    let due = world
        .get_resource::<SimClock>()
        .is_some_and(|clock| clock.started() && clock.now() >= NIGHT);
    let slept = world
        .get_resource::<NightScene>()
        .is_none_or(|scene| scene.slept);
    if due && !slept {
        sleep(world);
        world.resource_mut::<NightScene>().slept = true;
    }
}

/// The room, once the manifests have loaded: the scene's data and prefabs,
/// [`KitExplain`] for the why-records, the shack, its walls and floor, the
/// stove, the bed and Pell, the camera held on them.
///
/// # Panics
///
/// When the scene's own data fails its load checks.
pub fn setup(world: &mut World) {
    load_data(world).unwrap_or_else(|e| panic!("the sim night's data: {e}"));
    // The why-records `explain_rate` and `explain_skip` read.
    if !world.has_resource::<KitExplain>() {
        world.insert_resource(KitExplain::new());
    }
    insert_prefabs(world);
    let [x, y, width, height] = SHACK;
    let (columns, rows) = ((width / TILE) as i32 - 1, (height / TILE) as i32 - 1);
    for column in 0..=columns {
        for row in 0..=rows {
            let at = Vec2::new(x, y) + Vec2::new(column as f32, row as f32) * TILE;
            let edge = column == 0 || row == 0 || column == columns || row == rows;
            let (id, colour) = if edge {
                ("night_wall", WALL)
            } else {
                ("night_floor", FLOOR[((column + row) % 2) as usize])
            };
            let tile = spawn(world, id, at);
            dim(world, tile, colour);
        }
    }
    let scene = NightScene {
        shack: spawn(world, "night_shack", Vec2::new(x, y)),
        stove: spawn(world, "night_stove", STOVE_AT),
        bed: spawn(world, "night_bed", BED_AT),
        pell: spawn(world, "night_pell", PELL_AT),
        slept: false,
    };
    dim(world, scene.bed, BED);
    world.insert_resource(scene);
    if let Some(controller) = world.get_resource_mut::<CameraController>() {
        controller.rig.kind = RigKind::Fixed(FixedRig::At(Vec2::ZERO));
        controller.rig.view_height = Some(360.0);
    }
}

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone, Copy)]
pub struct NightScene {
    pub shack: Entity,
    pub stove: Entity,
    pub bed: Entity,
    pub pell: Entity,
    /// Whether the night has started.
    pub slept: bool,
}

/// The night's start: each change at world time now, its holder settled
/// first and marked after, so the night from here is §10.4's: the stove's
/// burn, the shack's exchange, Pell's body rate and food's fall, and
/// `asleep` on her.
pub fn sleep(world: &mut World) {
    let Some(scene) = world.get_resource::<NightScene>().copied() else {
        return;
    };
    for (entity, stat, value) in [
        (scene.stove, "burn", -1.0),
        (scene.shack, "exchange", 0.5),
        (scene.pell, "body_rate", 0.8),
        (scene.pell, "food_rate", -1.6 / 24.0),
    ] {
        settle(world, entity);
        if let Some(stats) = world.get_mut::<Stats>(entity) {
            stats.set_base(stat, value);
        }
        changed(world, entity);
    }
    EffectRequest::new(scene.pell, DataRef::by_id("asleep")).apply(world);
}

/// The scene's data, inline: the calendar, the `stats` declarations, the
/// `asleep` effect and the curves.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "calendar",
            "night",
            json!({
                "ratio": 60, "start": { "hour": 21.833_334 },
                "seasons": [{ "name": "winter", "days": 30, "swing": 1, "day": "night_cold",
                              "daylight": [6, 22] }],
                "ambient": { "day": [1, 1, 1], "night": [0.32, 0.34, 0.5] }
            }),
        ),
        (
            "stats",
            "night",
            json!({
                "temperature": { "min": -50, "max": 80, "approach": { "target": "temperature_target", "rate": "exchange" } },
                "temperature_target": { "min": -50, "max": 80, "from": { "space": "temperature" } },
                "exchange": { "min": 0, "max": 10 },
                "fuel": { "min": 0, "max": 10, "rate": "burn", "bands": [{ "below": 0, "grant": ["fire.out"] }] },
                "burn": { "min": -10, "max": 10 },
                "felt": { "min": -50, "max": 80, "from": { "space": "temperature" },
                          "lines": [{ "modifier": { "add": { "from": "insulation" } } }] },
                "insulation": { "min": 0, "max": 50 },
                "body": { "min": 25, "max": 45, "approach": { "target": "body_target", "rate": "body_rate" }, "bands": [
                    { "below": 36, "gap": 0.1, "grant": ["cold.chilled"] },
                    { "below": 35, "gap": 0.1, "grant": ["cold.hypothermic"], "interrupt": "wake" }
                ] },
                "body_target": { "min": 25, "max": 45, "from": { "stat": "felt", "curve": "night_thermo" } },
                "body_rate": { "min": 0, "max": 10 },
                "rest": { "min": 0, "max": 1, "rate": "rest_rate", "bands": [{ "above": 1, "grant": ["rested"], "interrupt": "wake" }] },
                "rest_rate": { "min": -5, "max": 5 },
                "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [{ "below": 0.25, "gap": 0.02, "grant": ["need.food.hungry"] }] },
                "food_rate": { "min": -5, "max": 5 }
            }),
        ),
        (
            "effects",
            "asleep",
            json!({
                "grant": ["status.asleep"],
                "modifiers": [
                    { "stat": "rest_rate", "modifier": { "add": 0.095 } },
                    { "stat": "food_rate", "modifier": { "pct": -0.5 } }
                ]
            }),
        ),
        (
            "curves",
            "night_cold",
            json!([
                [0, -3],
                [1, -4],
                [2, -5],
                [3, -5],
                [4, -6],
                [5, -6],
                [6, -5],
                [21, -1],
                [22, -1],
                [23, -2]
            ]),
        ),
        (
            "curves",
            "night_thermo",
            json!([
                [-10, 33.2],
                [0, 34.6],
                [5, 35.4],
                [10, 36.2],
                [15, 36.8],
                [20, 37.0]
            ]),
        ),
        (
            "tags",
            "night",
            json!([
                "fire.out",
                "status.asleep",
                "cold.chilled",
                "cold.hypothermic",
                "rested",
                "need.food.hungry",
                "night.pell"
            ]),
        ),
    ]
}

/// Stages `data()` through files in the OS's temp folder and commits it:
/// every kind's load check runs, as a manifest's load runs them.
///
/// # Errors
///
/// A file that does not write, or an entry that fails to stage or check.
pub fn load_data(world: &mut World) -> anyhow::Result<()> {
    let folder = std::env::temp_dir().join(format!(
        "tungsten-sim-night-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&folder)?;
    let staged = stage(world, &folder);
    let _ = std::fs::remove_dir_all(&folder);
    staged?.commit(world).map_err(|e| anyhow::anyhow!("{e}"))
}

fn stage(world: &World, folder: &Path) -> anyhow::Result<StagedLoad> {
    let mut staged = StagedLoad::new();
    // Tags first, so the stats and the effect name declared ones.
    let mut entries = data();
    entries.sort_by_key(|&(kind, ..)| kind != "tags");
    for (kind, id, value) in entries {
        let path = folder.join(format!("{kind}.{id}.json"));
        std::fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        staged.add_data(world, kind, id, &path)?;
    }
    Ok(staged)
}

/// The prefabs: the walls and floor, the shack's space, the stove, the bed
/// and Pell.
fn insert_prefabs(world: &mut World) {
    let [x, y, width, height] = SHACK;
    let prefabs = [
        (
            "night_wall",
            json!({ "sprite": { "asset_id": "seams_white" } }),
        ),
        (
            "night_floor",
            json!({ "sprite": { "asset_id": "seams_white", "z_order": -2 } }),
        ),
        (
            "night_shack",
            json!({
                "tag": "shack",
                "components": {
                    "space": {
                        "shape": { "rect": [x, y, width, height] },
                        "stats": { "temperature": 15, "temperature_target": 0, "exchange": 0 }
                    }
                }
            }),
        ),
        (
            "night_stove",
            json!({
                "sprite": { "asset_id": "red_square" },
                "tag": "stove",
                "components": {
                    "contributes": { "lines": [{ "stat": "temperature_target", "modifier": { "add": 14 },
                                                 "while": { "none": ["fire.out"] } }] },
                    "stats": { "fuel": 3, "burn": 0 },
                    "tags": [],
                    "sim": { "phase": 0 }
                }
            }),
        ),
        (
            "night_bed",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": -1 },
                "scale": [3, 2], "tag": "bed"
            }),
        ),
        (
            "night_pell",
            json!({
                "sprite": { "asset_id": "walk_0" },
                "tag": "pell",
                "components": {
                    "stats": {
                        "felt": 0, "insulation": 10, "body": 36.8, "body_target": 36, "body_rate": 0,
                        "rest": 0.25, "rest_rate": 0, "food": 0.6, "food_rate": 0
                    },
                    "tags": [PELL],
                    "sim": { "phase": 0 }
                }
            }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab = serde_json::from_value::<PrefabData>(value)
            .unwrap_or_else(|e| panic!("the sim night's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// `entity`'s sprite in `colour` by day, dimmed by [`NIGHT_DIM`] after.
fn dim(world: &mut World, entity: Entity, colour: [u8; 4]) {
    if let Some(sprite) = world.get_mut::<Sprite>(entity) {
        sprite.color = colour;
    }
    world.insert(entity, ByDay(colour));
}

fn spawn(world: &mut World, id: &str, at: Vec2) -> Entity {
    world
        .spawn_prefab(id, at)
        .unwrap_or_else(|e| panic!("the sim night's prefab `{id}`: {e}"))
}
