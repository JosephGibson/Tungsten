//! The `colony` scene (redo 8.9's §2.13): the sim's colony in one sketch,
//! there for its feel. A yard built in code, 20 × 12 cells of 32 px walled
//! round, its clock at 08:00 on day 1 and playing at 6× ([`SPEED`]): three
//! colonists with food and rest whose minds choose by need (Ada starts
//! hungry and eats at the larder, Bram tired and sleeps on a cot, Cole
//! hauls), four logs on the ground, a yard stockpile, a wall blueprint
//! needing two logs, a larder of [`MEALS`] meals and three cots. The kit's
//! hauls deliver the first two logs to the blueprint, a blueprint short of
//! an item taking it before any cell, and lay the other two in the yard's
//! cells; a colonist builds the frame into a wall tile at [`WALL_CELL`] on
//! the collision layer, which the scene draws on a layer of its own.
//!
//! [`SKIP`] (K) starts the storyteller of three events from [`SEED`] and
//! skips [`DAYS`] world days a check at a time: one skip a frame, to the
//! storyteller's next check, so each firing's world cue plays at the next
//! step, before the next check reads the counters it moved. The colonists
//! live the days in abstract mode, eating from the larder and sleeping on
//! the cots; the storyteller's log then equals [`PINNED`], whenever K is
//! pressed.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and room go in the World's registries as `market`'s do, and its
//! data (the tags, the curves, the calendar, the needs, the effects, the
//! behaviours, the mind, the log's base, the world cues and the
//! storyteller) through a staged load of files in the OS's temp folder, so
//! every kind's load check runs as a manifest's would.
//! `tests/integration/colony.rs` walks it.
//!
//! Script hooks: the sim's probes and actions (`sim_time`, `sim_speed`,
//! `sim_value`), and the scene's probe [`COLONY`], which a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::assets::room::{Room, RoomRegistry, Tileset};
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::text::TextOutline;
use tungsten::core::{
    ActionMap, Binding, Config, Entity, InputState, KeyCode, PrefabData, PrefabRegistry, Sprite,
    Stage, StagedLoad, TileIndex, TilemapRegistry, Transform, Visibility, World, WorldLabel,
    WorldLabels, system,
};
use tungsten::kit::sim::{
    Blueprint, Hauling, SimClock, SimPlugins, Storyteller, start_storyteller,
};
use tungsten::kit::{GroundItem, KitPlugins, Mind, Phase, Stats, Tags};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The room's ID, a cell's side in px and its size in cells.
pub const ROOM: &str = "colony";
pub const CELL: f32 = 32.0;
pub const COLUMNS: u32 = 20;
pub const ROWS: u32 = 12;
/// The scene's probe and the skip's key action (K).
pub const COLONY: &str = "colony";
pub const SKIP: &str = "colony_skip";
/// The clock's speed, the storyteller's entry, its seed and the days the
/// skip runs.
pub const SPEED: f32 = 6.0;
pub const STORYTELLER: &str = "colony";
pub const SEED: u64 = 1203;
pub const DAYS: u64 = 60;
/// A world day in world milliseconds.
pub const DAY: u64 = 24 * 3_600_000;
/// The cell the blueprint stands on and the wall tile takes, and the
/// tile: the tileset's second, `seams_white`.
pub const WALL_CELL: [u32; 2] = [10, 3];
pub const WALL_TILE: TileIndex = 1;
/// The larder's meals at the start.
pub const MEALS: f32 = 400.0;
/// The storyteller's log over the skip's days from [`SEED`]: each firing's
/// day from its start and its event.
pub const PINNED: &[(u64, &str)] = &[
    (3, "cold_snap"),
    (6, "trader"),
    (10, "cold_snap"),
    (13, "trader"),
    (16, "raid"),
    (19, "cold_snap"),
    (22, "trader"),
    (26, "raid"),
    (29, "cold_snap"),
    (32, "trader"),
    (36, "cold_snap"),
    (39, "trader"),
    (42, "raid"),
    (45, "cold_snap"),
    (48, "trader"),
    (52, "raid"),
    (55, "trader"),
    (58, "cold_snap"),
];

/// The skip's work and the wall's art, once a frame after the steps.
const TURN: &str = "colony_turn";
/// The labels, the carried logs and the blueprint's look.
const PRESENT: &str = "colony_present";

/// The centres of the larder, the cots and the logs, and the yard's rect.
const LARDER_AT: Vec2 = Vec2::new(112.0, 96.0);
const COTS: [Vec2; 3] = [
    Vec2::new(464.0, 288.0),
    Vec2::new(512.0, 288.0),
    Vec2::new(560.0, 288.0),
];
const LOGS: [Vec2; 4] = [
    Vec2::new(96.0, 256.0),
    Vec2::new(176.0, 304.0),
    Vec2::new(240.0, 224.0),
    Vec2::new(288.0, 312.0),
];
/// The colonists: their names, centres, food and rest, and tints (linear).
pub const NAMES: [&str; 3] = ["Ada", "Bram", "Cole"];
const COLONISTS: [Vec2; 3] = [
    Vec2::new(272.0, 160.0),
    Vec2::new(304.0, 192.0),
    Vec2::new(336.0, 224.0),
];
const NEEDS: [[f32; 2]; 3] = [[0.25, 0.9], [0.8, 0.25], [0.8, 0.9]];
const TINTS: [[u8; 4]; 3] = [
    [255, 190, 150, 255],
    [150, 190, 255, 255],
    [170, 255, 160, 255],
];
const YARD: [f32; 4] = [416.0, 64.0, 128.0, 64.0];

/// The blueprint's tint before its logs and as a frame (sprite tints are
/// linear), and the labels' face, sizes, places and colours (sRGB).
const PLAN_TINT: [u8; 4] = [90, 150, 235, 110];
const FRAME_TINT: [u8; 4] = [190, 130, 70, 210];
const FONT: &str = "engine_mono";
const LABEL_SIZE: f32 = 12.0;
const DOING_SIZE: f32 = 9.0;
const SIGN_SIZE: f32 = 8.0;
const SIGN_COLOR: [u8; 4] = [176, 186, 208, 255];
const TOP_AT: Vec2 = Vec2::new(320.0, 16.0);
const FOOT_AT: Vec2 = Vec2::new(320.0, 368.0);
const LABEL_COLOR: [u8; 4] = [255, 232, 160, 255];
const LABEL_OUTLINE: [u8; 4] = [12, 12, 16, 255];

/// The room spawn's marker.
#[derive(Debug, Clone, Copy)]
pub struct InColony;

/// The scene's entities and its skip, a World resource [`setup`] inserts.
#[derive(Debug, Clone, Copy)]
pub struct ColonyScene {
    /// Ada, Bram and Cole, and the log each carries when hauling.
    pub colonists: [Entity; 3],
    pub carried: [Entity; 3],
    pub larder: Entity,
    pub cots: [Entity; 3],
    pub plan: Entity,
    pub skip: Option<SkipRun>,
}

/// The skip K started: the storyteller's start and the skip's end, world
/// milliseconds; the skips run, one a check; the world time the last one
/// reached; and whether a refused skip has warned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkipRun {
    pub start: u64,
    pub end: u64,
    pub skips: u32,
    pub at: u64,
    pub warned: bool,
}

impl SkipRun {
    /// Whether the skip reached its end at world time `now`.
    #[must_use]
    pub fn done(&self, now: u64) -> bool {
        now >= self.end
    }
}

/// Runs the `colony` scene: the root config and both manifests, the kit and
/// the sim ([`configure`]), the yard and its colonists at startup
/// ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — colony (redo 8.9's §2.13)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins, systems and probe: the kit's set and the sim's,
/// [`TURN`] once a frame after the steps, [`PRESENT`] in the present
/// phase, and [`COLONY`]. A test builds the same, then loads the manifest
/// and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_plugins(SimPlugins::set());
    app.add_system_to(Stage::Update, system(TURN, turn));
    app.add_system_to(
        Phase::Present.stage(),
        Phase::Present.join(system(PRESENT, present)),
    );
    app.world_mut().add_script_probe(
        COLONY,
        "The colony: `{logs: {lying, stored, carried}, delivered, plan, wall, meals, draws, skip: {started, done, skips, checks}, log, pinned}`: the ground logs not yet tagged stored, those stored in the yard's cells and those carried, the logs the blueprint holds while it stands, the wall cell's tile on `walls` (null while empty), the larder's meals and the meals drawn, the skip's state, the storyteller's log over the skip's days as `[day, event]` pairs and whether it equals the pinned log.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene, once the manifests have loaded: the key, the prefabs and the
/// room, the data through its staged load, the room spawned, the yard, the
/// blueprint, the larder, the cots, the logs and the colonists, the clock
/// at 6×.
///
/// # Panics
///
/// When the scene's own data fails its load checks or the room does not
/// compile or spawn.
pub fn setup(world: &mut World) {
    add_bindings(world);
    insert_prefabs(world);
    insert_room(world);
    load_data(world).unwrap_or_else(|e| panic!("the colony's data: {e}"));
    world
        .spawn_room(ROOM, Vec2::ZERO, &(InColony,))
        .unwrap_or_else(|e| panic!("the colony's room: {e}"));
    // A prefab's point is its sprite's top-left: each goes at its centre
    // less its half size.
    spawn(world, "colony_yard", Vec2::new(YARD[0], YARD[1]));
    let plan = spawn(world, "colony_plan", wall_centre() - Vec2::splat(14.0));
    let larder = spawn(world, "colony_larder", LARDER_AT - Vec2::new(16.0, 12.0));
    let cots = COTS.map(|at| spawn(world, "colony_cot", at - Vec2::new(8.0, 14.0)));
    for at in LOGS {
        spawn(world, "colony_log", at - Vec2::new(8.0, 4.0));
    }
    let colonists = [0, 1, 2].map(|i| {
        let colonist = spawn(world, "colony_colonist", COLONISTS[i] - Vec2::splat(12.0));
        let [food, rest] = NEEDS[i];
        if let Some(stats) = world.get_mut::<Stats>(colonist) {
            stats.set_base("food", food);
            stats.set_base("rest", rest);
        }
        if let Some(sprite) = world.get_mut::<Sprite>(colonist) {
            sprite.color = TINTS[i];
        }
        colonist
    });
    let carried = colonists.map(|_| {
        let log = spawn(world, "colony_carried", Vec2::ZERO);
        world.insert(log, Visibility { visible: false });
        log
    });
    world.insert_resource(ColonyScene {
        colonists,
        carried,
        larder,
        cots,
        plan,
        skip: None,
    });
    SimClock::set_speed(world, SPEED);
}

fn spawn(world: &mut World, id: &str, at: Vec2) -> Entity {
    world
        .spawn_prefab(id, at)
        .unwrap_or_else(|e| panic!("the colony's `{id}`: {e}"))
}

/// The wall cell's centre in px.
#[must_use]
pub fn wall_centre() -> Vec2 {
    (Vec2::new(WALL_CELL[0] as f32, WALL_CELL[1] as f32) + 0.5) * CELL
}

/// [`SKIP`] on K, added to the action map once.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    let binding = Binding::Key {
        code: KeyCode::KeyK,
    };
    let mut bindings = map.bindings(SKIP).to_vec();
    if !bindings.contains(&binding) {
        bindings.push(binding);
    }
    map.replace_bindings(SKIP, bindings);
}

/// [`TURN`]: K starts the skip, a running skip takes its next check, and
/// the wall tile the blueprint wrote on `walls` is drawn on `built`.
fn turn(world: &mut World) {
    let pressed = world
        .get_resource::<InputState>()
        .zip(world.get_resource::<ActionMap>())
        .is_some_and(|(input, map)| map.just_pressed(input, SKIP));
    if pressed {
        begin_skip(world);
    }
    skip_a_check(world);
    raise_wall(world);
}

/// Starts the storyteller from [`SEED`] at world time now and the skip of
/// [`DAYS`] days from there; false, changing nothing, once a skip started.
pub fn begin_skip(world: &mut World) -> bool {
    if world
        .get_resource::<ColonyScene>()
        .is_none_or(|scene| scene.skip.is_some())
    {
        return false;
    }
    if !start_storyteller(world, STORYTELLER, SEED) {
        log::warn!("colony: no storyteller `{STORYTELLER}` to start");
        return false;
    }
    let start = world.resource::<Storyteller>().start();
    world.resource_mut::<ColonyScene>().skip = Some(SkipRun {
        start,
        end: start + DAYS * DAY,
        skips: 0,
        at: start,
        warned: false,
    });
    true
}

/// One skip of a running skip: world time to the storyteller's next check
/// or the skip's end, the first; the check runs at the skip's end, and a
/// firing's world cue plays at the next fixed step. The next check waits
/// for the clock to pass the last skip's time, so a frame without a fixed
/// step takes none and a check never reads counters a cue has yet to move.
/// A refused skip is tried again each frame, warned of once a run.
fn skip_a_check(world: &mut World) {
    let Some(run) = world
        .get_resource::<ColonyScene>()
        .and_then(|scene| scene.skip)
    else {
        return;
    };
    let now = world
        .get_resource::<SimClock>()
        .map_or(run.end, SimClock::now);
    if run.done(now) || (run.skips > 0 && now <= run.at) {
        return;
    }
    let next = world
        .get_resource::<Storyteller>()
        .map_or(run.end, Storyteller::next_check);
    let result = tungsten::sim::skip(world, next.min(run.end), &[]);
    let reached = world
        .get_resource::<SimClock>()
        .map_or(run.end, SimClock::now);
    let Some(run) = &mut world.resource_mut::<ColonyScene>().skip else {
        return;
    };
    match result {
        Ok(_) => {
            run.skips += 1;
            run.at = reached;
        }
        Err(error) => {
            if !run.warned {
                run.warned = true;
                log::warn!("colony: the skip: {error}; trying again each frame");
            }
        }
    }
}

/// The wall tile on `walls` at [`WALL_CELL`], drawn on `built` once.
fn raise_wall(world: &mut World) {
    let [col, row] = WALL_CELL;
    let Some(registry) = world.get_resource::<TilemapRegistry>() else {
        return;
    };
    let Some(map) = registry.get(ROOM) else {
        return;
    };
    let layer = |name: &str| map.layers.iter().position(|layer| layer.name == name);
    let (Some(walls), Some(built)) = (layer("walls"), layer("built")) else {
        return;
    };
    let wall = map.tile_at(walls, col, row).filter(|&tile| tile >= 0);
    if let Some(tile) = wall
        && map.tile_at(built, col, row) != Some(tile)
    {
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile(ROOM, built, col, row, tile);
    }
}

/// The wall cell's tile on `walls`, `None` while it is empty.
#[must_use]
pub fn wall_tile(world: &World) -> Option<TileIndex> {
    let map = world.get_resource::<TilemapRegistry>()?.get(ROOM)?;
    let walls = map.layers.iter().position(|layer| layer.name == "walls")?;
    let [col, row] = WALL_CELL;
    map.tile_at(walls, col, row).filter(|&tile| tile >= 0)
}

/// The larder's meals now.
#[must_use]
pub fn meals(world: &World) -> f32 {
    world
        .get_resource::<ColonyScene>()
        .and_then(|scene| world.get::<Stats>(scene.larder))
        .and_then(|stats| stats.base("meals"))
        .unwrap_or(0.0)
}

/// The storyteller's log over the skip's days: each firing's day from its
/// start and its event.
#[must_use]
pub fn story(world: &World) -> Vec<(u64, String)> {
    let Some(run) = world
        .get_resource::<ColonyScene>()
        .and_then(|scene| scene.skip)
    else {
        return Vec::new();
    };
    let Some(teller) = world.get_resource::<Storyteller>() else {
        return Vec::new();
    };
    teller
        .log()
        .filter(|firing| (run.start..=run.end).contains(&firing.at()))
        .map(|firing| ((firing.at() - run.start) / DAY, firing.event().to_owned()))
        .collect()
}

/// Whether `log` equals [`PINNED`].
#[must_use]
pub fn is_pinned(log: &[(u64, String)]) -> bool {
    log.len() == PINNED.len()
        && log
            .iter()
            .zip(PINNED)
            .all(|((day, event), (pinned_day, pinned))| day == pinned_day && event == pinned)
}

fn tagged(world: &World, entity: Entity, tag: &str) -> bool {
    world.get::<Tags>(entity).is_some_and(|tags| tags.has(tag))
}

/// The [`COLONY`] probe.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<ColonyScene>().copied() else {
        return ScriptValue::Null;
    };
    let (mut lying, mut stored) = (0, 0);
    for (entity, _) in world.query::<(Entity, &GroundItem)>() {
        if tagged(world, entity, "hauling.stored") {
            stored += 1;
        } else {
            lying += 1;
        }
    }
    let carried = scene
        .colonists
        .iter()
        .filter(|&&colonist| world.has::<Hauling>(colonist))
        .count();
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let log = story(world);
    let meals = meals(world);
    json!({
        "logs": { "lying": lying, "stored": stored, "carried": carried },
        "delivered": world.get::<Blueprint>(scene.plan).map(|plan| plan.delivered(0)),
        "plan": world.is_alive(scene.plan),
        "wall": wall_tile(world),
        "meals": meals,
        "draws": (MEALS - meals).round() as i64,
        "skip": {
            "started": scene.skip.is_some(),
            "done": scene.skip.is_some_and(|run| run.done(now)),
            "skips": scene.skip.map_or(0, |run| run.skips),
            "checks": world.get_resource::<Storyteller>().map_or(0, Storyteller::checks),
        },
        "log": log.iter().map(|(day, event)| json!([day, event])).collect::<Vec<_>>(),
        "pinned": is_pinned(&log),
    })
}

/// [`PRESENT`]: each carried log over its hauler, the blueprint's tint by
/// its state, the fixed objects' signs, each colonist's name and what it
/// does over it, and the two lines of the label.
fn present(world: &mut World) {
    let Some(scene) = world.get_resource::<ColonyScene>().copied() else {
        return;
    };
    for (colonist, log) in scene.colonists.into_iter().zip(scene.carried) {
        let at = world.get::<Transform>(colonist).map(|drawn| drawn.position);
        let hauling = world.has::<Hauling>(colonist);
        if let (Some(at), Some(drawn)) = (at, world.get_mut::<Transform>(log)) {
            drawn.position = at + Vec2::new(4.0, -6.0);
        }
        if let Some(visibility) = world.get_mut::<Visibility>(log) {
            visibility.visible = hauling;
        }
    }
    let frame = tagged(world, scene.plan, "construction.frame");
    if let Some(sprite) = world.get_mut::<Sprite>(scene.plan) {
        sprite.color = if frame { FRAME_TINT } else { PLAN_TINT };
    }
    if !world.has_resource::<WorldLabels>() {
        return;
    }
    let [x, y, width, _] = YARD;
    let mut labels: Vec<_> = [
        ("larder", LARDER_AT - Vec2::new(0.0, 22.0)),
        ("cots", COTS[1] + Vec2::new(0.0, 24.0)),
        ("yard", Vec2::new(x + width / 2.0, y - 8.0)),
        ("wall", wall_centre() - Vec2::new(0.0, 24.0)),
    ]
    .map(|(sign, at)| (sign.to_owned(), at, SIGN_SIZE, SIGN_COLOR))
    .into();
    // Each name over what its colonist does, narrow enough that two side by
    // side at the larder stay apart.
    for (colonist, name) in scene.colonists.into_iter().zip(NAMES) {
        let doing = world
            .get::<Mind>(colonist)
            .and_then(Mind::behaviour)
            .map_or("idle", |behaviour| {
                behaviour.strip_prefix("colony_").unwrap_or(behaviour)
            });
        if let Some(drawn) = world.get::<Transform>(colonist) {
            let at = drawn.position + Vec2::new(12.0, -12.0);
            let name_at = at - Vec2::new(0.0, 10.0);
            labels.push((name.to_owned(), name_at, DOING_SIZE, LABEL_COLOR));
            labels.push((doing.to_owned(), at, DOING_SIZE, LABEL_COLOR));
        }
    }
    labels.push((top_line(world), TOP_AT, LABEL_SIZE, LABEL_COLOR));
    labels.push((foot_line(world, &scene), FOOT_AT, LABEL_SIZE, LABEL_COLOR));
    let pile = world.resource_mut::<WorldLabels>();
    for (text, at, size, color) in labels {
        pile.push(
            WorldLabel::new(text, at, FONT.to_owned(), size)
                .with_pivot(Vec2::new(0.5, 0.5))
                .with_color(color)
                .with_outline(TextOutline::new(LABEL_OUTLINE, 1.0)),
        );
    }
}

/// The clock, the larder and the key.
fn top_line(world: &World) -> String {
    let time = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map_or_else(String::new, |clock| {
            let at = clock.calendar();
            let minutes = (at.hour * 60.0) as u32;
            format!("day {} {:02}:{:02}", at.day, minutes / 60, minutes % 60)
        });
    let meals = meals(world);
    format!(
        "{time}  {SPEED}x  larder {meals} meals, {} drawn  K: skip {DAYS} days",
        (MEALS - meals).round()
    )
}

/// The storyteller: waiting for K, its days so far and its last firings,
/// or its log against the pinned one.
fn foot_line(world: &World, scene: &ColonyScene) -> String {
    let Some(run) = scene.skip else {
        return "storyteller: starts with the skip".to_owned();
    };
    let now = world
        .get_resource::<SimClock>()
        .map_or(run.end, SimClock::now);
    let log = story(world);
    if run.done(now) {
        let matches = if is_pinned(&log) {
            "equals"
        } else {
            "differs from"
        };
        return format!(
            "{DAYS} days in {} skips: {} firings, the log {matches} the pinned log",
            run.skips,
            log.len()
        );
    }
    let day = now.saturating_sub(run.start) / DAY;
    let last: Vec<String> = log
        .iter()
        .rev()
        .take(4)
        .rev()
        .map(|(day, event)| format!("d{day} {event}"))
        .collect();
    format!("storyteller day {day}/{DAYS}: {}", last.join(", "))
}

/// The prefabs: the colonist, a log on the ground and one carried, the
/// yard, the blueprint, the larder, a cot and the camera's view.
fn insert_prefabs(world: &mut World) {
    let [x, y, width, height] = YARD;
    let prefabs = [
        (
            "colony_colonist",
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.375, 0.375],
                "tag": "colonist",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] }, "offset": [12, 12] },
                    "tags": ["colony.colonist"],
                    "top_down_mover": { "speed": 80 },
                    "navigator": { "goals": [{ "point": [0, 0] }], "on": false },
                    "stats": {
                        "food": 0.8, "food_rate": -0.05, "rest": 0.9, "rest_rate": -0.04,
                        "diligence": 0.6, "satisfaction": 1
                    },
                    "mind": { "mind": "colony_colonist" },
                    "sim": {}
                }
            }),
        ),
        (
            "colony_log",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [111, 41, 10, 255] },
                "scale": [0.5, 0.25],
                "tag": "log",
                "components": {
                    "pickup": { "shape": { "circle": 6 }, "offset": [8, 4] },
                    "ground_item": { "item": "colony_log", "label": false },
                    "smart_object": { "adverts": [{
                        "id": "haul", "tags": ["advert.work", "advert.haul", "job.haul"],
                        "behaviour": "colony_haul",
                        "when": { "tags": { "none": ["hauling.stored"] } }
                    }] }
                }
            }),
        ),
        (
            "colony_carried",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 4, "color": [111, 41, 10, 255] },
                "scale": [0.5, 0.25],
                "tag": "carried"
            }),
        ),
        (
            "colony_yard",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": -1, "color": [27, 17, 9, 255] },
                "scale": [width / 32.0, height / 32.0],
                "tag": "yard",
                "components": {
                    "space": { "shape": { "rect": [x, y, width, height] } },
                    "stockpile": { "accepts": { "all": ["item.log"] }, "cell": 32 }
                }
            }),
        ),
        (
            "colony_plan",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": PLAN_TINT },
                "scale": [0.875, 0.875],
                "tag": "wall_plan",
                "components": {
                    "blueprint": {
                        "tile": { "layer": "walls", "tile": "seams_white" },
                        "needs": [{ "tags": { "all": ["item.log"] }, "count": 2 }]
                    },
                    "sim": {},
                    "stats": { "progress": 0, "build_rate": 0 },
                    "smart_object": { "adverts": [{
                        "id": "build", "tags": ["advert.work", "advert.build", "job.build"],
                        "behaviour": "colony_build", "spot": [0, 28],
                        "when": { "tags": { "all": ["construction.frame"] } },
                        "work": { "stat": "progress", "rate": 0.5 }
                    }] }
                }
            }),
        ),
        (
            "colony_larder",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [147, 78, 8, 255] },
                "scale": [1.0, 0.75],
                "tag": "larder",
                "components": {
                    "stats": { "meals": MEALS },
                    "smart_object": { "adverts": [{
                        "id": "eat", "tags": ["advert.eat"], "satisfies": { "food": 0.8 },
                        "behaviour": "colony_eat", "capacity": 2, "hours": 1,
                        "using": "colony_eating", "stock": { "stat": "meals" },
                        "spot": [[-16, 22], [16, 22]]
                    }] }
                }
            }),
        ),
        (
            "colony_cot",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [90, 8, 8, 255] },
                "scale": [0.5, 0.875],
                "tag": "cot",
                "components": {
                    "smart_object": { "adverts": [{
                        "id": "sleep", "tags": ["advert.sleep"], "satisfies": { "rest": 1 },
                        "behaviour": "colony_sleep", "hours": 8, "using": "colony_sleeping"
                    }] }
                }
            }),
        ),
        (
            "colony_view",
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [320, 192] }, "view_height": 420 } }
            }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the colony's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The room: its four walls, each its own shape on `walls` and `wall_art`,
/// and `built`, the layer the wall tile is drawn on.
fn insert_room(world: &mut World) {
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    let tileset = Tileset::from_json(
        &json!({ "version": 1, "tiles": [{ "sprite": "blue_square" }, { "sprite": "seams_white" }] })
            .to_string(),
    )
    .expect("the colony's tileset");
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset(ROOM, tileset);
    let wall = |id: &str, rect: [u32; 4]| json!({ "id": id, "rect": rect, "tile": "blue_square", "layers": ["walls", "wall_art"] });
    let room = json!({
        "version": 1, "cell": [32, 32], "size": [COLUMNS, ROWS], "tileset": ROOM,
        "layers": [
            { "name": "walls", "kind": "collision" },
            { "name": "wall_art", "kind": "render", "z": 0 },
            { "name": "built", "kind": "render", "z": 0, "tint": [67, 26, 8, 255] }
        ],
        "shapes": [
            wall("north", [0, 0, COLUMNS, 1]),
            wall("south", [0, ROWS - 1, COLUMNS, 1]),
            wall("west", [0, 0, 1, ROWS]),
            wall("east", [COLUMNS - 1, 0, 1, ROWS])
        ],
        "objects": [{ "id": "view", "prefab": "colony_view", "at": [0, 0] }],
        "places": []
    });
    let room =
        Room::from_json(&room.to_string()).unwrap_or_else(|e| panic!("the colony's room: {e:?}"));
    world
        .insert_room(ROOM, room)
        .unwrap_or_else(|e| panic!("the colony's room: {e}"));
}

/// The scene's data, inline, in the order it stages: the tags, the curves,
/// the calendar, the needs and the build's progress, the effects, the
/// behaviours, the mind, the log's base, the world cues and the
/// storyteller. The mind scores a need's advert by its benefit, which the
/// need's urgency curve takes to 0 from 0.45 up, so the fed and the rested
/// leave the larder and the cots alone, and work by diligence; a need's
/// band below 0.3 breaks the work for it. The storyteller's events cost
/// alike and wait out cooldowns, so its seed's draws pick among them.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "tags",
            "colony",
            json!([
                "colony.colonist",
                "need.hungry",
                "need.tired",
                "status.eating",
                "status.sleeping",
                "advert.eat",
                "advert.sleep",
                "advert.work",
                "advert.haul",
                "advert.build",
                "item.log",
                "job.haul",
                "job.build",
                "construction.built"
            ]),
        ),
        (
            "curves",
            "colony_hunger",
            json!([[0, 1], [0.3, 0.9], [0.45, 0], [1, 0]]),
        ),
        (
            "curves",
            "colony_weariness",
            json!([[0, 1], [0.3, 0.8], [0.45, 0], [1, 0]]),
        ),
        (
            "calendar",
            "colony",
            json!({ "ratio": 600, "start": { "hour": 8 }, "seasons": [{ "name": "summer", "days": 90 }] }),
        ),
        (
            "stats",
            "colony",
            json!({
                "food": { "min": 0, "max": 1, "rate": "food_rate", "urgency": "colony_hunger",
                          "bands": [{ "below": 0.3, "gap": 0.05, "grant": ["need.hungry"], "interrupt": "choose" }] },
                "food_rate": { "min": -5, "max": 5 },
                "rest": { "min": 0, "max": 1, "rate": "rest_rate", "urgency": "colony_weariness",
                          "bands": [{ "below": 0.3, "gap": 0.05, "grant": ["need.tired"], "interrupt": "choose" }] },
                "rest_rate": { "min": -5, "max": 5 },
                "meals": { "min": 0, "max": 500 },
                "diligence": { "min": 0, "max": 1 },
                "satisfaction": {},
                "progress": { "min": 0, "max": 1, "rate": "build_rate",
                              "bands": [{ "above": 1, "grant": ["construction.built"] }] },
                "build_rate": { "min": 0, "max": 100 }
            }),
        ),
        (
            "effects",
            "colony_eating",
            json!({
                "intensity": { "max": 1, "rate": 0 },
                "grant": ["status.eating"],
                "modifiers": [{ "stat": "food_rate", "modifier": { "add": 0.9 } }]
            }),
        ),
        (
            "effects",
            "colony_sleeping",
            json!({
                "intensity": { "max": 1, "rate": 0 },
                "grant": ["status.sleeping"],
                "modifiers": [
                    { "stat": "rest_rate", "modifier": { "add": 0.2 } },
                    { "stat": "food_rate", "modifier": { "pct": -0.5 } }
                ]
            }),
        ),
        (
            "behaviours",
            "colony_eat",
            json!({ "steps": [{ "go": "spot" }, { "use": {} }, { "wait": "hours" }] }),
        ),
        (
            "behaviours",
            "colony_sleep",
            json!({ "steps": [{ "go": "spot" }, { "use": {} }, { "wait": "hours" }] }),
        ),
        (
            "behaviours",
            "colony_haul",
            json!({ "steps": [{ "go": "spot" }, { "pick_up": {} }, { "go": "drop" }, { "drop": {} }] }),
        ),
        (
            "behaviours",
            "colony_build",
            json!({ "steps": [{ "go": "spot" }, { "use": {} }, { "wait": "rethink" }] }),
        ),
        (
            "minds",
            "colony_colonist",
            json!({
                "considerations": [
                    { "input": "benefit", "with": { "none": ["advert.work"] } },
                    { "input": { "stat": "diligence" }, "with": { "all": ["advert.work"] } },
                    { "input": "distance", "curve": [[0, 1], [800, 0.5]] }
                ],
                "recheck": { "near": 30, "far": 30 },
                "search": 800,
                "satisfaction": "satisfaction"
            }),
        ),
        (
            "item_bases",
            "colony_log",
            json!({ "name": "Log", "icon": "seams_white", "tags": ["item.log"], "ground": "colony_log" }),
        ),
        (
            "world_cues",
            "colony_trader",
            json!([{ "counter": { "name": "traders", "add": 1, "target": "game" } }]),
        ),
        (
            "world_cues",
            "colony_cold_snap",
            json!([{ "counter": { "name": "cold_snaps", "add": 1, "target": "game" } }]),
        ),
        (
            "world_cues",
            "colony_raid",
            json!([{ "counter": { "name": "raids", "add": 1, "target": "game" } }]),
        ),
        (
            "storytellers",
            STORYTELLER,
            json!({
                "every": 24,
                "points": { "per_day": 2 },
                "events": [
                    { "id": "trader", "cost": 6, "weight": 3, "after": 1, "cooldown": 7, "cue": "colony_trader" },
                    { "id": "cold_snap", "cost": 6, "weight": 2, "after": 3, "cooldown": 7, "cue": "colony_cold_snap" },
                    { "id": "raid", "cost": 8, "weight": 2, "after": 8, "cooldown": 8,
                      "when": { "counter": { "name": "traders", "min": 2, "target": "game" } },
                      "cue": "colony_raid" }
                ]
            }),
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
        "tungsten-colony-{}-{:?}",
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
    for (kind, id, value) in data() {
        let path = folder.join(format!("{kind}.{id}.json"));
        std::fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        staged.add_data(world, kind, id, &path)?;
    }
    Ok(staged)
}
