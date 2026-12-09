//! The `square` scene (8.2's second plan: PS-14–PS-17): smart objects,
//! minds and `explain` of a choice in one sketch, there for their feel. A
//! village square built in code, 48 × 30 cells of 16 px over the root
//! manifest's squares, with the sim's set as `sim_night` builds it, its
//! clock at 19:10 in a leisure block: a tavern and a home as rect spaces
//! tagged `space.enclosed`, the tavern's hearth (4 places) and stool, the
//! home's stove and bed (6 places); a fire pit outdoors with six spots in a
//! ring; a well bench (1 place). Six villagers with needs, a day (leisure
//! from 18:00, sleep from 22:00) and the `square_villager` mind; Tobin,
//! tinted, claustrophobic (`weight` ×0.4 `with` `space.enclosed`). The
//! player (WASD or the arrows) sits on the bench (E). Keys: [`TRAIT`] (T)
//! toggles Tobin's trait line, [`NIGHT`] (N) skips the world to 22:00.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and room go in the World's registries as `watch`'s do, and its
//! data (the tags, the needs, the calendar, the day, the mind, its
//! behaviours and its curve) through a staged load of files in the OS's
//! temp folder, so every kind's load check runs as a manifest's would.
//! `tests/integration/square.rs` walks it.
//!
//! Script hooks: the kit's `mind`, `explain_choice` and `place`, the sim's
//! `sim_time`, the scene's probe [`SQUARE`] and its action [`TIRE`], which
//! a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::assets::room::{Room, RoomRegistry, Tileset};
use tungsten::core::physics::Position;
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::{
    ActionMap, Binding, Config, Entity, InputState, KeyCode, PrefabData, PrefabRegistry, Stage,
    StagedLoad, World, system,
};
use tungsten::kit::sim::{SimClock, SimPlugins, SimState, skip, space_at};
use tungsten::kit::{
    KitExplain, KitPlugins, Line, Mind, Modifier, Stats, TagFilter, Tags, reserved, rethink,
};

pub use crate::story::INTERACT;

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The room's ID and a cell's side in px.
pub const ROOM: &str = "square";
pub const CELL: f32 = 16.0;
/// The scene's probe and its action.
pub const SQUARE: &str = "square";
pub const TIRE: &str = "square_tire";
/// The keys' actions: Tobin's trait (T) and the night (N).
pub const TRAIT: &str = "square_trait";
pub const NIGHT: &str = "square_night";
/// Tobin's trait line's source.
pub const CLAUSTROPHOBIC: &str = "trait:claustrophobic";
/// World milliseconds of 22:00 on the first day.
pub const NIGHT_AT: u64 = 22 * 3_600_000;

/// The villagers: their names, starts in cells, and needs (food, social,
/// warmth, rest).
pub const VILLAGERS: [(&str, [u32; 2], [f32; 4]); 6] = [
    ("tobin", [24, 26], [0.2, 0.3, 0.6, 0.9]),
    ("mara", [21, 26], [0.2, 0.3, 0.6, 0.9]),
    ("odo", [27, 26], [0.25, 0.35, 0.6, 0.9]),
    ("pell", [22, 27], [1.0, 0.3, 0.55, 0.9]),
    ("bram", [26, 27], [1.0, 0.35, 0.6, 0.9]),
    ("wren", [24, 28], [1.0, 0.3, 0.6, 0.95]),
];

/// The player's start in cells.
pub const PLAYER_AT: [u32; 2] = [33, 24];

/// A cell's top-left in world px.
#[must_use]
pub fn at(cell: [u32; 2]) -> Vec2 {
    Vec2::new(cell[0] as f32, cell[1] as f32) * CELL
}

/// The room spawn's marker.
#[derive(Debug, Clone, Copy)]
pub struct InSquare;

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone)]
pub struct SquareScene {
    pub villagers: Vec<Entity>,
    pub tobin: Entity,
    pub player: Entity,
    pub bench: Entity,
    /// Whether Tobin's trait line is on.
    pub claustrophobic: bool,
}

/// Runs the `square` scene: the root config and both manifests, the kit and
/// the sim ([`configure`]), the room and its villagers at startup
/// ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — square (8.2's second plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins and systems: the kit's set and the sim's, the keys,
/// the [`SQUARE`] probe and the [`TIRE`] action. A test builds the same,
/// then loads the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_plugins(SimPlugins::set());
    app.add_system_to(Stage::Update, system("square_keys", keys));
    app.add_system_to(Stage::Update, system("square_arrive", arrive));
    let world = app.world_mut();
    world.add_script_probe(
        SQUARE,
        "The square: `{tobin, pit, hearth, home, bench, claustrophobic, time}`: Tobin's advert, the villagers at the fire pit, at the hearth and abed, the bench's places held, Tobin's trait, and the world's time as `hh:mm`.",
        |world, _args| Ok(probe(world)),
    );
    world.add_script_action(
        TIRE,
        "Tires `{\"tag\": t}`'s villager: its `rest` at 0.05, and it chooses again.",
        |world, args| {
            let tag = args["tag"].as_str().ok_or("`tag`: a villager's tag")?;
            tire(world, tag).ok_or_else(|| format!("no villager holds `{tag}`"))
        },
    );
}

/// The scene, once the manifests have loaded: the bindings, the prefabs
/// and the room, the data through its staged load, [`KitExplain`] for the
/// choices' records, the room spawned, a sim holder and the player; the
/// villagers arrive at the first frame the spaces' index stands.
///
/// # Panics
///
/// When the scene's own data fails its load checks or the room does not
/// compile or spawn.
pub fn setup(world: &mut World) {
    crate::story::add_bindings(world);
    add_bindings(world);
    insert_prefabs(world);
    insert_room(world);
    load_data(world).unwrap_or_else(|e| panic!("the square's data: {e}"));
    if !world.has_resource::<KitExplain>() {
        world.insert_resource(KitExplain::new());
    }
    world
        .spawn_room(ROOM, Vec2::ZERO, &(InSquare,))
        .unwrap_or_else(|e| panic!("the square's room: {e}"));
    // The sim's holder on the green: the spaces' index is built at the
    // first pass that finds one, before any villager chooses.
    world.spawn_with((Position(at([24, 25])), SimState::new()));
    let player = world
        .spawn_prefab("square_player", at(PLAYER_AT))
        .unwrap_or_else(|e| panic!("the square's player: {e}"));
    let bench = world
        .query::<(Entity, &Tags)>()
        .find(|(_, tags)| tags.has("square.bench"))
        .map(|(entity, _)| entity)
        .expect("the room's bench");
    world.insert_resource(SquareScene {
        villagers: Vec::new(),
        tobin: Entity::PLACEHOLDER,
        player,
        bench,
        claustrophobic: false,
    });
}

/// `square_arrive`: once the spaces' index stands, the villagers spawned,
/// their needs set and Tobin's trait on, so each first choice reads the
/// spaces.
fn arrive(world: &mut World) {
    let waiting = world
        .get_resource::<SquareScene>()
        .is_some_and(|scene| scene.villagers.is_empty());
    if !waiting || space_at(world, Vec2::ZERO).is_none() {
        return;
    }
    let villagers: Vec<Entity> = VILLAGERS
        .iter()
        .map(|&(name, cell, needs)| {
            let entity = world
                .spawn_prefab(&format!("square_{name}"), at(cell))
                .unwrap_or_else(|e| panic!("the square's `{name}`: {e}"));
            if let Some(stats) = world.get_mut::<Stats>(entity) {
                for (need, level) in ["food", "social", "warmth", "rest"].into_iter().zip(needs) {
                    stats.set_base(need, level);
                }
            }
            entity
        })
        .collect();
    let scene = world.resource_mut::<SquareScene>();
    scene.tobin = villagers[0];
    scene.villagers = villagers;
    set_trait(world, true);
}

/// Tobin's trait line on or off: `weight` ×0.4 `with` `space.enclosed`.
pub fn set_trait(world: &mut World, on: bool) {
    let Some(tobin) = world.get_resource::<SquareScene>().map(|scene| scene.tobin) else {
        return;
    };
    if let Some(stats) = world.get_mut::<Stats>(tobin) {
        stats.remove_modifiers(CLAUSTROPHOBIC);
        if on {
            stats.add_line(
                "weight",
                CLAUSTROPHOBIC,
                Line::new(Modifier::Mul(0.4)).with(TagFilter::new().all(["space.enclosed"])),
            );
        }
    }
    world.resource_mut::<SquareScene>().claustrophobic = on;
}

/// The keys' actions, added to the action map once each: [`TRAIT`] on T,
/// [`NIGHT`] on N.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    for (action, code) in [(TRAIT, KeyCode::KeyT), (NIGHT, KeyCode::KeyN)] {
        let binding = Binding::Key { code };
        let mut bindings = map.bindings(action).to_vec();
        if !bindings.contains(&binding) {
            bindings.push(binding);
        }
        map.replace_bindings(action, bindings);
    }
}

/// `square_keys`: [`TRAIT`] toggles Tobin's trait line, [`NIGHT`] skips the
/// world to 22:00.
fn keys(world: &mut World) {
    let pressed = |world: &World, action: &str| {
        world
            .get_resource::<InputState>()
            .zip(world.get_resource::<ActionMap>())
            .is_some_and(|(input, map)| map.just_pressed(input, action))
    };
    if pressed(world, TRAIT) {
        let on = world
            .get_resource::<SquareScene>()
            .is_some_and(|scene| !scene.claustrophobic);
        set_trait(world, on);
    }
    if pressed(world, NIGHT) {
        night(world);
    }
}

/// Skips the world to 22:00, when the day's sleep block begins.
pub fn night(world: &mut World) {
    let before = world
        .get_resource::<SimClock>()
        .is_some_and(|clock| clock.now() < NIGHT_AT);
    if before && let Err(error) = skip(world, NIGHT_AT, &[]) {
        log::warn!("square: the night's skip: {error}");
    }
}

/// [`TIRE`]: `tag`'s villager's `rest` at 0.05, and it chooses again.
fn tire(world: &mut World, tag: &str) -> Option<()> {
    let villager = world
        .query::<(Entity, &Tags, &Mind)>()
        .find(|(_, tags, _)| tags.has(tag))
        .map(|(entity, ..)| entity)?;
    world.get_mut::<Stats>(villager)?.set_base("rest", 0.05);
    rethink(world, villager);
    Some(())
}

/// The [`SQUARE`] probe.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<SquareScene>() else {
        return ScriptValue::Null;
    };
    let advert = |entity: Entity| -> Option<String> {
        tungsten::kit::reservation_of(world, entity).map(|held| held.advert().to_owned())
    };
    let count = |id: &str| {
        scene
            .villagers
            .iter()
            .filter(|&&villager| advert(villager).as_deref() == Some(id))
            .count()
    };
    let time = world.get_resource::<SimClock>().map(|clock| {
        let calendar = clock.calendar();
        format!("{:02}:{:02}", calendar.whole_hour(), calendar.minute())
    });
    json!({
        "tobin": advert(scene.tobin),
        "pit": count("sit_by_fire"),
        "hearth": count("drink"),
        "home": count("sleep"),
        "bench": reserved(world, scene.bench, "rest"),
        "claustrophobic": scene.claustrophobic,
        "time": time,
    })
}

/// The prefabs: the villagers, the player, the objects, the spaces and the
/// camera's view.
fn insert_prefabs(world: &mut World) {
    let leisure = |id: &str, satisfies: Value, capacity: u32, spot: Value| {
        json!({ "id": id, "tags": ["activity.leisure"], "satisfies": satisfies,
                "behaviour": "square_sit", "capacity": capacity, "spot": spot })
    };
    let ring = |radius: f32, count: u32| {
        (0..count)
            .map(|k| {
                let angle = std::f32::consts::TAU * k as f32 / count as f32;
                json!([angle.cos() * radius, angle.sin() * radius])
            })
            .collect::<Vec<_>>()
    };
    let villager = |name: &str, tint: [u8; 4]| {
        json!({
            "sprite": { "asset_id": "seams_white", "z_order": 2, "color": tint },
            "scale": [0.375, 0.375],
            "tag": "villager",
            "components": {
                "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [5, 5] }, "offset": [6, 6] },
                "top_down_mover": { "speed": 80 },
                "tags": ["square.villager", format!("square.{name}")],
                "navigator": { "goals": [{ "point": [0, 0] }], "on": false, "arrive": 3 },
                "stats": { "food": 0.5, "social": 0.5, "warmth": 0.5, "rest": 0.5 },
                "mind": { "mind": "square_villager", "schedule": "square_day" }
            }
        })
    };
    let space = |rect: [f32; 4]| json!({ "tag": "space", "components": { "space": { "shape": { "rect": rect } }, "tags": ["space.enclosed"] } });
    let mut prefabs: Vec<(String, Value)> = VILLAGERS
        .iter()
        .map(|&(name, ..)| {
            let tint = if name == "tobin" {
                [255, 140, 50, 255]
            } else {
                [150, 220, 160, 255]
            };
            (format!("square_{name}"), villager(name, tint))
        })
        .collect();
    prefabs.extend([
        (
            "square_player".to_owned(),
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.25, 0.25],
                "tag": "player",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] }, "offset": [8, 8] },
                    "tags": ["team.player", "square.player"],
                    "top_down_mover": { "speed": 90 },
                    "action_input": {
                        "move": ["move_left", "move_right", "move_up", "move_down"],
                        "slots": { "interact": INTERACT }
                    },
                    "interactor": { "reach": 20 }
                }
            }),
        ),
        (
            "square_bench".to_owned(),
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [150, 115, 75, 255] },
                "scale": [0.5, 0.25],
                "tag": "bench",
                "components": {
                    "tags": ["square.bench"],
                    "interactable": { "verb": "Sit", "radius": 8, "offset": [0, -16] },
                    "smart_object": { "adverts": [leisure("rest", json!({ "rest": 0.9, "social": 0.1 }), 1, json!([8, 4]))] }
                }
            }),
        ),
        (
            "square_fire_pit".to_owned(),
            json!({
                "sprite": { "asset_id": "red_square", "z_order": 1 },
                "scale": [0.5, 0.5],
                "tag": "fire_pit",
                "components": {
                    "smart_object": { "adverts": [leisure("sit_by_fire", json!({ "warmth": 0.6, "social": 0.3 }), 6, json!(ring(22.0, 6)))] }
                }
            }),
        ),
        (
            "square_hearth".to_owned(),
            json!({
                "sprite": { "asset_id": "red_square", "z_order": 1, "color": [255, 180, 80, 255] },
                "scale": [0.5, 0.5],
                "tag": "hearth",
                "components": {
                    "smart_object": { "adverts": [leisure("drink", json!({ "warmth": 0.8, "social": 0.5, "food": 0.6 }), 4, json!(ring(20.0, 4)))] }
                }
            }),
        ),
        (
            "square_stool".to_owned(),
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [150, 115, 75, 255] },
                "scale": [0.25, 0.25],
                "tag": "stool",
                "components": {
                    "smart_object": { "adverts": [leisure("doze", json!({ "rest": 0.9 }), 2, json!([[4, 12], [-4, 12]]))] }
                }
            }),
        ),
        (
            "square_stove".to_owned(),
            json!({
                "sprite": { "asset_id": "red_square", "z_order": 1, "color": [200, 80, 50, 255] },
                "scale": [0.375, 0.375],
                "tag": "stove",
                "components": {
                    "smart_object": { "adverts": [leisure("cook", json!({ "warmth": 0.7, "food": 0.4 }), 1, json!([6, 14]))] }
                }
            }),
        ),
        (
            "square_bed".to_owned(),
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [100, 130, 200, 255] },
                "scale": [1.5, 0.75],
                "tag": "bed",
                "components": {
                    "smart_object": { "adverts": [{
                        "id": "sleep", "tags": ["activity.sleep"], "behaviour": "square_sleep",
                        "satisfies": { "rest": 0.9, "warmth": 0.9 }, "capacity": 6,
                        "spot": [[0, 4], [12, 4], [24, 4], [0, 16], [12, 16], [24, 16]]
                    }] }
                }
            }),
        ),
        ("square_tavern".to_owned(), space([32.0, 32.0, 224.0, 160.0])),
        ("square_home".to_owned(), space([528.0, 32.0, 224.0, 160.0])),
        (
            "square_view".to_owned(),
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [384, 240] }, "view_height": 500 } }
            }),
        ),
    ]);
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the square's prefab `{id}`: {e}"));
        registry.insert(id, prefab);
    }
}

/// The room: its walls, the tavern's and the home's with a door each, the
/// objects and the spaces, and its places, the green and the home.
fn insert_room(world: &mut World) {
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    let tileset = Tileset::from_json(
        &json!({ "version": 1, "tiles": [{ "sprite": "blue_square" }] }).to_string(),
    )
    .expect("the square's tileset");
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset(ROOM, tileset);
    let wall = |id: &str, rect: [u32; 4]| json!({ "id": id, "rect": rect, "tile": "blue_square", "layers": ["walls", "wall_art"] });
    let object =
        |id: &str, prefab: &str, cell: [u32; 2]| json!({ "id": id, "prefab": prefab, "at": cell });
    let room = json!({
        "version": 1, "cell": [16, 16], "size": [48, 30], "tileset": ROOM,
        "layers": [
            { "name": "walls", "kind": "collision" },
            { "name": "wall_art", "kind": "render", "z": 0 }
        ],
        "shapes": [
            wall("north", [0, 0, 48, 1]),
            wall("south", [0, 29, 48, 1]),
            wall("west", [0, 0, 1, 30]),
            wall("east", [47, 0, 1, 30]),
            // The tavern: cells 2 to 15 by 2 to 11, its door at column 8.
            wall("tavern_north", [2, 2, 14, 1]),
            wall("tavern_west", [2, 2, 1, 10]),
            wall("tavern_east", [15, 2, 1, 10]),
            wall("tavern_south_west", [2, 11, 6, 1]),
            wall("tavern_south_east", [10, 11, 6, 1]),
            // The home: cells 33 to 46 by 2 to 11, its door at column 39.
            wall("home_north", [33, 2, 14, 1]),
            wall("home_west", [33, 2, 1, 10]),
            wall("home_east", [46, 2, 1, 10]),
            wall("home_south_west", [33, 11, 6, 1]),
            wall("home_south_east", [41, 11, 5, 1])
        ],
        "objects": [
            object("view", "square_view", [0, 0]),
            object("tavern_space", "square_tavern", [0, 0]),
            object("home_space", "square_home", [0, 0]),
            object("hearth", "square_hearth", [6, 5]),
            object("stool", "square_stool", [12, 8]),
            object("stove", "square_stove", [37, 5]),
            object("bed", "square_bed", [41, 6]),
            object("fire_pit", "square_fire_pit", [24, 22]),
            object("bench", "square_bench", [31, 20])
        ],
        "places": [
            { "id": "green", "point": [24, 25] },
            { "id": "home", "point": [40, 8] }
        ]
    });
    let room =
        Room::from_json(&room.to_string()).unwrap_or_else(|e| panic!("the square's room: {e:?}"));
    world
        .insert_room(ROOM, room)
        .unwrap_or_else(|e| panic!("the square's room: {e}"));
}

/// The scene's data, inline, in the order it stages: the tags, the needs,
/// the calendar, the day, the curve, the behaviours and the mind.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "tags",
            "square",
            json!([
                "team.player",
                "space.enclosed",
                "activity.leisure",
                "activity.sleep",
                "square.villager",
                "square.player",
                "square.bench",
                "square.tobin",
                "square.mara",
                "square.odo",
                "square.pell",
                "square.bram",
                "square.wren"
            ]),
        ),
        (
            "stats",
            "square_needs",
            json!({
                "food": { "min": 0, "max": 1, "urgency": [[0, 1], [1, 0]] },
                "social": { "min": 0, "max": 1, "urgency": [[0.30, 0.43], [1, 0]] },
                "warmth": { "min": 0, "max": 1, "urgency": [[0.6, 0.48], [1, 0]] },
                "rest": { "min": 0, "max": 1, "urgency": [[0.05, 0.9], [0.9, 0.075], [1, 0]] }
            }),
        ),
        (
            "calendar",
            "square_days",
            json!({ "ratio": 60, "start": { "hour": 19.1667 }, "seasons": [{ "name": "year", "days": 360 }] }),
        ),
        (
            "schedules",
            "square_day",
            json!({ "blocks": [
                { "from": 6, "to": 18, "at": "square.green", "activity": "work" },
                { "from": 18, "to": 22, "at": "square.green", "activity": "leisure", "factor": 0.25 },
                { "from": 22, "to": 6, "at": "square.home", "activity": "sleep", "factor": 0.01 }
            ] }),
        ),
        ("curves", "dist_falloff", json!([[0, 1], [1000, 0]])),
        (
            "behaviours",
            "square_sit",
            json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
        ),
        (
            "behaviours",
            "square_sleep",
            json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
        ),
        (
            "minds",
            "square_villager",
            json!({ "considerations": [
                { "input": "available" },
                { "input": "schedule" },
                { "input": "benefit" },
                { "input": "distance", "curve": "dist_falloff" }
            ], "search": 1000 }),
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
        "tungsten-square-{}-{:?}",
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
