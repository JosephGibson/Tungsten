//! The `harbour` scene (8.1's third plan: P8-4, P8-6, P8-7, P8-17): the
//! cutscene, the clock and areas in one sketch, there for their feel. Two
//! rooms built in code, the `quay` (the lamp tower, the keeper, a zone and
//! a door) and the `office` (a desk and a door back), on a tileset over the
//! root manifest's squares. The warden, global, walks (the arrows or WASD)
//! carrying a cone lantern its facing turns; the harbourmaster, a resident,
//! keeps the quay's pier from 06:00 to 18:00 and the office's desk after,
//! placed while his room is unloaded. A calendar of phases rings a bell and
//! sets the game's `night` flag at 20:00. Stepping into the quay's zone
//! starts the cutscene [`LAMP_FAILS`]: a pan to the lamp, the keeper's two
//! lines in the box, the lamp's beam out, a fade, the clock to 20:00, a
//! fade in; Cancel (Escape, the pad's East) skips it, the exit unbound
//! from Escape. The door ([`INTERACT`], E) travels between the rooms behind
//! the areas driver's fade.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and rooms go in the World's registries as `story`'s and
//! `sim_night`'s do, and its data (the tags, the speaker, the conversation,
//! the calendar, the bell, the schedule, the residents and the cutscene)
//! through a staged load of files in the OS's temp folder, so every kind's
//! load check runs as a manifest's would; the manifest lists no file of
//! its own, the `dialogue` box being `story`'s. `tests/integration/harbour.rs`
//! walks it.
//!
//! Script hooks: the kit's `cutscene`, `cutscene_skip`, `place`, `tagged`,
//! `sim_time` and `residents`, and the areas driver's `areas` and `travel`,
//! which a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::areas::{AreasPlugin, start};
use tungsten::core::{
    Config, Entity, PrefabData, PrefabRegistry, Room, RoomRegistry, StagedLoad, Tileset, World,
};
use tungsten::kit::KitPlugins;
use tungsten::kit::sim::SimPlugins;
use tungsten::screens::ScreensPlugin;
use tungsten::story::StoryUiPlugin;

pub use crate::story::INTERACT;

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The rooms: the one the scene starts in, and the other.
pub const QUAY: &str = "quay";
pub const OFFICE: &str = "office";
/// The cutscene the quay's zone starts.
pub const LAMP_FAILS: &str = "lamp_fails";
/// A room cell's side in px.
pub const CELL: f32 = 16.0;
/// Where the warden starts, on the quay's planks, in world px.
pub const WARDEN_AT: Vec2 = Vec2::new(6.0 * CELL, 15.0 * CELL);
/// The quay's zone, in world px: the warden placed here starts the cutscene.
pub const ZONE_AT: Vec2 = Vec2::new(20.0 * CELL, 15.0 * CELL);
/// The lamp tower, in world px.
pub const LAMP_AT: Vec2 = Vec2::new(34.0 * CELL, 9.0 * CELL);
/// The quay's door, in world px.
pub const DOOR_AT: Vec2 = Vec2::new(3.0 * CELL, 15.0 * CELL);

/// What each room's instance and objects carry.
#[derive(Debug, Clone, Copy)]
pub struct InHarbour;

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone, Copy)]
pub struct HarbourScene {
    pub warden: Entity,
}

/// Runs the `harbour` scene: the root config and both manifests, the kit,
/// the sim, the screens and the box, the areas driver ([`configure`]), the
/// rooms and the warden at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — harbour (8.1's third plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins: the kit's set and the sim's, the screens and the
/// story's box, the areas driver with a quarter second's fade each way,
/// and Escape freed from the exit, so Cancel skips the cutscene (A11). A
/// test builds the same, then loads the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_plugins(SimPlugins::set());
    app.add_plugin(ScreensPlugin);
    app.add_plugin(StoryUiPlugin);
    app.add_plugin(AreasPlugin::new((InHarbour,)).fade(0.25, 0.25, [0.02, 0.03, 0.08, 1.0]));
    app.set_exit_on_escape(false);
}

/// The scene, once the manifests have loaded: the moves and [`INTERACT`],
/// the prefabs and the rooms, the data through its staged load, the quay
/// entered and the warden on its planks.
///
/// # Panics
///
/// When the scene's own data fails its load checks or a room does not
/// compile or enter.
pub fn setup(world: &mut World) {
    crate::story::add_bindings(world);
    insert_prefabs(world);
    insert_rooms(world);
    load_data(world).unwrap_or_else(|e| panic!("the harbour's data: {e}"));
    start(world, QUAY).unwrap_or_else(|e| panic!("the harbour's quay: {e}"));
    let warden = world
        .spawn_prefab("harbour_warden", WARDEN_AT)
        .unwrap_or_else(|e| panic!("the harbour's warden: {e}"));
    world.insert_resource(HarbourScene { warden });
}

/// The prefabs: the warden, the quay's planks and the office's floor (lit,
/// so the cones show on them), the keeper, the lamp tower, the zone, the
/// two doors and the harbourmaster.
fn insert_prefabs(world: &mut World) {
    let prefabs = [
        (
            "harbour_warden",
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 2 },
                "tag": "warden",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] } },
                    "tags": ["team.player"],
                    "top_down_mover": { "speed": 96 },
                    "action_input": {
                        "move": ["move_left", "move_right", "move_up", "move_down"],
                        "slots": { "interact": INTERACT }
                    },
                    "facing": { "from": "intent", "snap": "four", "turn": true },
                    "interactor": { "reach": 32 },
                    "light": { "kind": "cone", "radius": 150, "facing": 0, "spread": 0.9,
                               "color": [1.0, 0.85, 0.6], "intensity": 1.4, "priority": 1 },
                    "camera_rig": { "follow": {}, "view_height": 300, "blend": 0.4 }
                }
            }),
        ),
        (
            "harbour_planks",
            json!({ "sprite": { "asset_id": "seams_lit", "z_order": -1 }, "scale": [20, 4], "tag": "planks" }),
        ),
        (
            "harbour_floor",
            json!({ "sprite": { "asset_id": "seams_lit", "z_order": -1 }, "scale": [10, 6], "tag": "floor" }),
        ),
        (
            "harbour_keeper",
            json!({ "sprite": { "asset_id": "red_square", "z_order": 1 }, "tag": "keeper" }),
        ),
        (
            "harbour_lamp",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1 },
                "scale": [1, 3],
                "tag": "lamp",
                "components": {
                    "light": { "kind": "cone", "radius": 260, "facing": 2.2, "spread": 1.0,
                               "color": [1.0, 0.92, 0.7], "intensity": 2.5 }
                }
            }),
        ),
        (
            "harbour_zone",
            json!({
                "tag": "lamp_zone",
                "components": {
                    "rigid_body": { "kind": "sensor", "shape": { "kind": "aabb", "half_extents": [16, 16] } },
                    "zone": { "filter": { "all": ["team.player"] } },
                    "cues": { "zone_entered": [{ "cutscene": LAMP_FAILS }] }
                }
            }),
        ),
        (
            "harbour_door",
            json!({
                "sprite": { "asset_id": "blue_square", "z_order": 1 },
                "tag": "quay_door",
                "components": {
                    "interactable": { "verb": "Enter", "radius": 12, "who": { "all": ["team.player"] } },
                    "cues": { "interacted": [{ "travel": "office.entry" }] }
                }
            }),
        ),
        (
            "harbour_office_door",
            json!({
                "sprite": { "asset_id": "blue_square", "z_order": 1 },
                "tag": "office_door",
                "components": {
                    "interactable": { "verb": "Leave", "radius": 12, "who": { "all": ["team.player"] } },
                    "cues": { "interacted": [{ "travel": "quay.entry" }] }
                }
            }),
        ),
        (
            "harbour_master",
            json!({ "sprite": { "asset_id": "green_circle", "z_order": 1 }, "tag": "harbourmaster" }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab = serde_json::from_value::<PrefabData>(value)
            .unwrap_or_else(|e| panic!("the harbour's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The tileset over the root manifest's squares and the two rooms, in
/// cells of [`CELL`] px.
fn insert_rooms(world: &mut World) {
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    let tileset = Tileset::from_json(
        &json!({ "version": 1, "tiles": [{ "sprite": "blue_square" }, { "sprite": "red_square" }] })
            .to_string(),
    )
    .expect("the harbour's tileset");
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset("harbour", tileset);
    let quay = json!({
        "version": 1, "cell": [16, 16], "size": [40, 20], "tileset": "harbour",
        "layers": [{ "name": "ground" }],
        "shapes": [
            { "id": "sea", "rect": [0, 0, 40, 12], "tile": "blue_square", "layers": ["ground"] },
            { "id": "deck", "rect": [0, 12, 40, 8], "tile": "red_square", "layers": ["ground"] }
        ],
        "objects": [
            { "id": "planks", "prefab": "harbour_planks", "at": [0, 12] },
            { "id": "keeper", "prefab": "harbour_keeper", "at": [30, 13] },
            { "id": "lamp", "prefab": "harbour_lamp", "at": [34, 9] },
            { "id": "zone", "prefab": "harbour_zone", "at": [20, 15] },
            { "id": "door", "prefab": "harbour_door", "at": [3, 15] }
        ],
        "places": [
            { "id": "entry", "point": [5, 15] },
            { "id": "pier", "point": [26, 14] }
        ]
    });
    let office = json!({
        "version": 1, "cell": [16, 16], "size": [20, 12], "tileset": "harbour",
        "layers": [{ "name": "ground" }],
        "shapes": [{ "id": "boards", "rect": [0, 0, 20, 12], "tile": "red_square", "layers": ["ground"] }],
        "objects": [
            { "id": "floor", "prefab": "harbour_floor", "at": [0, 0] },
            { "id": "door", "prefab": "harbour_office_door", "at": [2, 6] }
        ],
        "places": [
            { "id": "entry", "point": [4, 6] },
            { "id": "desk", "point": [14, 4] }
        ]
    });
    for (id, room) in [(QUAY, quay), (OFFICE, office)] {
        let room = Room::from_json(&room.to_string())
            .unwrap_or_else(|e| panic!("the harbour's room `{id}`: {e:?}"));
        world
            .insert_room(id, room)
            .unwrap_or_else(|e| panic!("the harbour's room `{id}`: {e}"));
    }
}

/// The scene's data, inline, in the order it stages: the tags, the
/// keeper's speaker and two lines, the calendar and its bell, the
/// harbourmaster's day and the residents, and the cutscene.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        ("tags", "harbour", json!(["team.player"])),
        (
            "speakers",
            "keeper",
            json!({ "name": "Old Tamsin", "pace": 40 }),
        ),
        (
            "dialogue",
            "keeper.lamp_fails",
            json!({
                "speaker": "keeper", "start": "out",
                "nodes": { "out": { "lines": ["The lamp's guttering, warden.", "There. Night's on us."] } }
            }),
        ),
        (
            "world_cues",
            "harbour_bell",
            json!([
                { "sound": { "id": "sfx_blip" } },
                { "flag": { "name": "night", "target": "game" } }
            ]),
        ),
        (
            "calendar",
            "harbour",
            json!({
                "ratio": 300, "start": { "hour": 17.75 },
                "seasons": [{ "name": "autumn", "days": 30, "daylight": [6, 19] }],
                "ambient": { "day": [0.72, 0.7, 0.68], "night": [0.3, 0.32, 0.45] },
                "phases": [
                    { "name": "day", "at": 6 },
                    { "name": "dusk", "at": 18 },
                    { "name": "night", "at": 20, "cue": "harbour_bell" }
                ]
            }),
        ),
        (
            "schedules",
            "harbourmaster",
            json!({ "blocks": [
                { "from": 6, "to": 18, "at": "quay.pier", "activity": "work" },
                { "from": 18, "to": 6, "at": "office.desk", "activity": "ledger" }
            ] }),
        ),
        (
            "residents",
            "harbour",
            json!({ "harbourmaster": { "prefab": "harbour_master", "schedule": "harbourmaster" } }),
        ),
        (
            "cutscenes",
            LAMP_FAILS,
            json!({ "steps": [
                { "camera": { "at": [LAMP_AT.x, LAMP_AT.y], "time": 1.2, "blend": 0.3 } },
                { "wait": "all" },
                { "talk": { "dialogue": "keeper.lamp_fails", "speaker": { "tag": "keeper" }, "listener": "other" } },
                { "light": { "who": { "tag": "lamp" }, "intensity": 0, "time": 0.8 } },
                { "wait": "all" },
                { "fade": { "to": 1, "time": 0.5, "color": [0.02, 0.03, 0.08, 1.0] } },
                { "clock": { "to": 20 } },
                { "fade": { "to": 0, "time": 0.5, "color": [0.02, 0.03, 0.08, 1.0] } }
            ] }),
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
        "tungsten-harbour-{}-{:?}",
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
