//! The `house` scene (redo 8.13, the floors' sketch, §2.14): a house of
//! three storeys on the isometric view, stacked by its room's data alone. A
//! cellar on floor -1, the hall on 0 and an upper storey on 1, with a roof
//! drawn on floor 2 above the top one. The room's `floors` table, each
//! layer's floor and tint, a stair and a ladder as its places' links, and
//! three cutaway areas, the storeys' footprint, over which the floors above
//! draw cut away while the player stands in one (`above: cut`): the room's
//! spawn sets the World's table, the kit's navigators climb the links and
//! the view takes the focus's floor. The scene names no floor call.
//!
//! The player, the `iso` family's walker, starts in the yard and walks where
//! the left button clicks ([`MOVE_TO`]), on the plane of the floor the view
//! shows ([`cursor_floor`]); a click on a stair's or the ladder's end sends
//! it to the other end, so it climbs there. A lamp burns on each storey, at
//! the room's `lamp_*` places and on their floors: the view lights the
//! focus's floor alone, and its lamp also reaches what draws near it on the
//! screen below (the plan's Q6). A resident, tinted green, walks from the
//! hall up the stair to its bed and sleeps there. The camera follows the
//! player up and down.
//!
//! As `crypt` does, the scene puts its prefabs in the World's registry and
//! finds its config and manifests from the crate's folder. Its actors are
//! spawned rather than the room's objects, since a room's objects meet the
//! prefabs while the shared manifest loads, before any scene's own are in:
//! the yard and the hall are on floor 0, so they need no floor of their
//! own. `tests/integration/house.rs` walks it.
//!
//! Script hooks: the review actions [`UPSTAIRS`], [`CELLAR`] and
//! [`OUTSIDE`] walk the player to the landing by the stairwell, into the
//! cellar and out to the yard, and the probe [`PROBE`] reads the player and
//! the resident; their floors read through core's `floors` probe with
//! `{ "of": "player" }` or `{ "of": "resident" }`.

use std::path::Path;

use glam::{Vec2, Vec3};
use serde_json::{Map, Value, json};
use tungsten::App;
use tungsten::core::assets::room::PlaceShape;
use tungsten::core::save::name;
use tungsten::core::{
    ActionMap, Binding, Config, Entity, Floor, InputState, Light, MouseButton, PrefabData,
    PrefabRegistry, RoomRegistry, Stage, Transform, World, floor_of, system,
};
use tungsten::kit::{
    KitPlugins, NavGoal, Navigator, centre_of, cursor_floor, cursor_to_world, navigate,
};

/// The fixtures crate's folder, as `crypt` reads it.
const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The room, a `rooms` entry of 03's manifest, spawned at the origin, and
/// its cell's side in px.
pub const HOUSE: &str = "house";
pub const CELL: f32 = 32.0;

/// The room's places the scene reads: the player's start, the resident's,
/// the review actions' goals and the resident's bed.
pub const YARD: &str = "yard";
pub const HALL: &str = "hall";
pub const LANDING: &str = "landing";
pub const VAULT: &str = "vault";
pub const BED: &str = "bed";

/// The places a lamp burns at, one a storey.
const LAMPS: [&str; 3] = ["lamp_cellar", "lamp_hall", "lamp_attic"];

/// A lamp's light: warm, reaching 150 ground px.
const LAMP_COLOR: Vec3 = Vec3::new(1.0, 0.74, 0.42);
const LAMP_REACH: f32 = 150.0;
const LAMP_INTENSITY: f32 = 1.5;

/// Click-to-move's input action, on the left button.
pub const MOVE_TO: &str = "move_to";

/// The review actions and the scene's probe.
pub const UPSTAIRS: &str = "house_upstairs";
pub const CELLAR: &str = "house_cellar";
pub const OUTSIDE: &str = "house_outside";
pub const PROBE: &str = "house";

/// The World names of the player and the resident, which core's `floors`
/// probe reads with `of`.
pub const PLAYER: &str = "player";
pub const RESIDENT: &str = "resident";

/// How near its bed, in ground px, the resident sleeps: twice the 4 px
/// within which its navigator arrives.
pub const ASLEEP: f32 = 8.0;

/// Where the house's room spawns: the registry's places are room-local, this
/// far from the world's points.
const ORIGIN: Vec2 = Vec2::ZERO;

/// The screen directions the walker's clips face, `s` toward the viewer.
const FACINGS: [&str; 8] = ["e", "se", "s", "sw", "w", "nw", "n", "ne"];

/// What the room's instance carries.
#[derive(Debug, Clone, Copy)]
pub struct InHouse;

/// The scene's actors, a World resource [`setup`] inserts.
#[derive(Debug, Clone)]
pub struct HouseScene {
    pub player: Entity,
    pub resident: Entity,
}

/// Runs the scene in its own window: the kit's set, the scene's system and
/// hooks ([`configure`]), the house and its actors at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let here = Path::new(CRATE_DIR);
    let root = here.join("../..");
    let mut config = Config::load(root.join("tungsten.json"))?;
    config.window.title = "Fixtures — house (redo 8.13's sketch)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        root.join("assets/manifest.json"),
        here.join("assets/manifest.json"),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins, system and hooks: the kit's set, click-to-move, the
/// review actions and the [`PROBE`] probe. A test builds the same, then
/// loads the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(Stage::Update, system("house_click", click));
    let world = app.world_mut();
    world.add_script_action(
        UPSTAIRS,
        "Walks the player to the landing by the stairwell upstairs, up the stair from wherever it is.",
        |world, _| walk(world, NavGoal::place(format!("{HOUSE}.{LANDING}"))),
    );
    world.add_script_action(
        CELLAR,
        "Walks the player down the ladder into the cellar.",
        |world, _| walk(world, NavGoal::place(format!("{HOUSE}.{VAULT}"))),
    );
    world.add_script_action(
        OUTSIDE,
        "Walks the player out to the yard, from any floor.",
        |world, _| walk(world, NavGoal::place(format!("{HOUSE}.{YARD}"))),
    );
    world.add_script_probe(
        PROBE,
        "The player and the resident: `{player: {at: [x, y], arrived}, resident: {at, arrived, asleep}}`, their ground points, whether their navigators have arrived and whether the resident sleeps in its bed. Their floors read through `floors` with `of`.",
        |world, _| house_probe(world),
    );
}

fn scene(world: &World) -> Result<HouseScene, String> {
    world
        .get_resource::<HouseScene>()
        .cloned()
        .ok_or_else(|| "the house is not set up".to_owned())
}

/// Sends the player after `goal` by its navigator.
fn walk(world: &mut World, goal: NavGoal) -> Result<(), String> {
    let player = scene(world)?.player;
    if navigate(world, player, goal) {
        Ok(())
    } else {
        Err("the player has no navigator".to_owned())
    }
}

/// `house_click`: a press of [`MOVE_TO`] sends the player to the ground
/// point under the cursor on the floor the view shows, or across the stair
/// or the ladder whose end it clicks ([`far_end`]).
fn click(world: &mut World) {
    let pressed = world
        .get_resource::<InputState>()
        .zip(world.get_resource::<ActionMap>())
        .is_some_and(|(input, map)| map.just_pressed(input, MOVE_TO));
    let Some(at) = pressed.then(|| cursor_to_world(world)).flatten() else {
        return;
    };
    let floor = cursor_floor(world);
    let goal = far_end(world, at, floor).unwrap_or_else(|| NavGoal::point(at).on_floor(floor));
    if let Err(e) = walk(world, goal) {
        log::warn!("house_click: {e}");
    }
}

/// A click at ground point `at` on `floor` in the cell of a link's end, a
/// place of the house on that floor whose `to` names another: the place it
/// names, so the player walks to the clicked end and climbs to the other.
fn far_end(world: &World, at: Vec2, floor: i8) -> Option<NavGoal> {
    let room = world.get_resource::<RoomRegistry>()?.compiled(HOUSE)?;
    let cell = ((at - ORIGIN) / CELL).floor();
    room.places.values().find_map(|place| {
        let PlaceShape::Point(point) = place.shape else {
            return None;
        };
        let to = place.to.as_deref()?;
        (place.floor == floor && (point / CELL).floor() == cell).then(|| NavGoal::place(to))
    })
}

/// The [`PROBE`] probe's value.
fn house_probe(world: &World) -> Result<Value, String> {
    let scene = scene(world)?;
    let actor = |entity: Entity| -> Result<Value, String> {
        let at = centre_of(world, entity).ok_or("an actor has no point")?;
        Ok(json!({
            "at": [at.x, at.y],
            "arrived": world.get::<Navigator>(entity).is_some_and(Navigator::arrived),
        }))
    };
    let mut resident = actor(scene.resident)?;
    resident["asleep"] = json!(asleep(world, scene.resident));
    Ok(json!({ "player": actor(scene.player)?, "resident": resident }))
}

/// Whether `resident` sleeps: its navigator arrived within [`ASLEEP`] of
/// the bed, on the bed's floor.
fn asleep(world: &World, resident: Entity) -> bool {
    let Some(bed) =
        (world.get_resource::<RoomRegistry>()).and_then(|rooms| rooms.place(HOUSE, BED))
    else {
        return false;
    };
    let PlaceShape::Point(point) = bed.shape else {
        return false;
    };
    world
        .get::<Navigator>(resident)
        .is_some_and(Navigator::arrived)
        && floor_of(world, resident) == bed.floor
        && centre_of(world, resident).is_some_and(|at| at.distance(ORIGIN + point) <= ASLEEP)
}

/// The scene, once the manifests have loaded: the left button on
/// [`MOVE_TO`], the prefabs, the house, whose spawn sets the view, the
/// World's floors and the evening's ambient, a lamp at each `lamp_*` place
/// on its floor, the player in the yard and the resident in the hall, both
/// named for the `floors` probe.
///
/// # Panics
///
/// When the room is missing or does not spawn, a place is missing, or a
/// prefab does not spawn.
pub fn setup(world: &mut World) {
    add_bindings(world);
    insert_prefabs(world);
    let room = world
        .spawn_room(HOUSE, ORIGIN, &(InHouse,))
        .unwrap_or_else(|e| panic!("the house's room: {e}"));
    let spot = |id: &str| {
        let place = room
            .place(id)
            .unwrap_or_else(|| panic!("the house's room has no `{id}` place"));
        (place.shape.anchor(), place.floor)
    };
    for id in LAMPS {
        let (at, floor) = spot(id);
        let mut light = Light::point(LAMP_COLOR, LAMP_REACH);
        light.intensity = LAMP_INTENSITY;
        world.spawn_with((Transform::from_position(at), light, Floor(floor)));
    }
    // A walker's anchor is its feet: its spawn point is its ground point.
    let spawn = |world: &mut World, id: &str, at: Vec2, called: &str| {
        let entity = world
            .spawn_prefab(id, at)
            .unwrap_or_else(|e| panic!("the house's `{id}`: {e}"));
        name(world, entity, None, called).unwrap_or_else(|e| panic!("the house's `{called}`: {e}"));
        entity
    };
    let player = spawn(world, "house_player", spot(YARD).0, PLAYER);
    let resident = spawn(world, "house_resident", spot(HALL).0, RESIDENT);
    world.insert_resource(HouseScene { player, resident });
}

/// The left button on [`MOVE_TO`], added once.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        log::warn!("house: the World holds no ActionMap, so `{MOVE_TO}` stays unbound");
        return;
    };
    let binding = Binding::Mouse {
        button: MouseButton::Left,
    };
    let mut bindings = map.bindings(MOVE_TO).to_vec();
    if !bindings.contains(&binding) {
        bindings.push(binding);
        map.replace_bindings(MOVE_TO, bindings);
    }
}

/// The walker's eight-way set of `clip`, `idle` or `walk`.
fn eight(clip: &str) -> Value {
    let set: Map<String, Value> = FACINGS
        .iter()
        .map(|&facing| {
            (
                facing.to_owned(),
                json!(format!("iso_walker_{clip}_{facing}")),
            )
        })
        .collect();
    json!({ "eight": set })
}

/// The prefabs: the player and the resident, both the `iso` family's walker
/// on a kinematic body, sorted by depth, facing eight ways from their
/// motion. The player carries the view's focus and the camera's follow, its
/// navigator holding the yard until sent; the resident, tinted green and
/// slower, goes to its bed.
fn insert_prefabs(world: &mut World) {
    let body = json!({ "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [8, 8] } });
    let clips = json!({ "idle": eight("idle"), "move": eight("walk") });
    let prefabs = [
        (
            "house_player",
            json!({
                "sprite": { "asset_id": "iso_walker_idle_se_0" },
                "tag": "player",
                "components": {
                    "rigid_body": body,
                    "top_down_mover": { "speed": 120 },
                    "navigator": { "goals": [{ "place": format!("{HOUSE}.{YARD}") }] },
                    "facing": { "from": "motion", "snap": "eight" },
                    "character_animator": clips,
                    "depth_sort": {},
                    "view_focus": {},
                    "camera_rig": { "follow": {}, "view_height": 400 }
                }
            }),
        ),
        (
            "house_resident",
            json!({
                "sprite": { "asset_id": "iso_walker_idle_sw_0", "color": [120, 200, 140, 255] },
                "tag": "resident",
                "components": {
                    "rigid_body": body,
                    "top_down_mover": { "speed": 72 },
                    "navigator": { "goals": [{ "place": format!("{HOUSE}.{BED}") }] },
                    "facing": { "from": "motion", "snap": "eight" },
                    "character_animator": clips,
                    "depth_sort": {}
                }
            }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the house's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}
