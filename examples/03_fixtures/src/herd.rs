//! The `herd` scene (8.14's first plan): flocks and a surrounding pack, there
//! for their feel. One meadow built in code, 40 × 24 cells of 32 px over the
//! root manifest's squares, walled round, with a fence down it at column
//! [`FENCE`] and a gate of three cells in it. Twenty-four grazers steer by
//! the pattern `graze`: they wander, keep together and align, keep apart,
//! flee the player and the wolves, queue, read the layer `wolves` as danger
//! and keep off the walls. Six wolves steer by `hunt`: each takes a slot of
//! the player's ring of six at 64 px, keeping apart and off the walls. The
//! player (WASD or the arrows) walks the pack at the herd, which flees it
//! through the gate; [`DRIVE`] (P), held, walks the player there: to a
//! point behind the herd, opposite the gate, then on at the gate.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and room go in the World's registries as `squads`' do, and its
//! data (the tags, the layer and the patterns) through a staged load of
//! files in the OS's temp folder, so every kind's load check runs as a
//! manifest's would. `tests/integration/herd.rs` walks it.
//!
//! Script hooks: the kit's `place`, the scene's key [`DRIVE`] and its probe
//! [`HERD`], which a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::assets::room::{Room, RoomRegistry, Tileset};
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::{
    ActionMap, Binding, Config, Entity, InputState, KeyCode, PrefabData, PrefabRegistry,
    StagedLoad, World, system,
};
use tungsten::kit::{ACTION_INPUT, CrowdCounts, Intent, KitPlugins, Phase, centre_of, slot_of};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The meadow's ID, a cell's side in px and its size in cells.
pub const ROOM: &str = "meadow";
pub const CELL: f32 = 32.0;
pub const COLUMNS: u32 = 40;
pub const ROWS: u32 = 24;
/// The fence's column and the gate's first row and rows.
pub const FENCE: u32 = 26;
pub const GATE_ROW: u32 = 11;
pub const GATE_ROWS: u32 = 3;
/// The scene's probe.
pub const HERD: &str = "herd";
/// The drive's action (P): while held, the player walks to [`STANDOFF`] px
/// behind the grazers short of the fence, opposite the gate, then at the
/// gate, so the pack before it pushes the herd through.
pub const DRIVE: &str = "herd_drive";
const STANDOFF: f32 = 160.0;

/// The herd's block: its columns and rows, the gap between grazers in px
/// and the block's centre.
const HERD_COLUMNS: usize = 6;
const HERD_ROWS: usize = 4;
const HERD_GAP: f32 = 28.0;
const HERD_AT: Vec2 = Vec2::new(480.0, 400.0);
/// The player's start, the wolves' ring about it and its radius in px.
const PLAYER_AT: Vec2 = Vec2::new(112.0, 400.0);
const WOLVES: usize = 6;
const RING: f32 = 64.0;

/// The fence's east face in px: a grazer whose centre is past it has
/// crossed.
#[must_use]
pub fn past_fence() -> f32 {
    (FENCE + 1) as f32 * CELL
}

/// The room spawn's marker.
#[derive(Debug, Clone, Copy)]
pub struct InMeadow;

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone)]
pub struct HerdScene {
    pub player: Entity,
    pub grazers: Vec<Entity>,
    pub wolves: Vec<Entity>,
}

/// Runs the `herd` scene: the root config and both manifests, the kit
/// ([`configure`]), the meadow, its herd, its pack and the player at
/// startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — herd (8.14's first plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins and probe: the kit's set and [`HERD`]. A test
/// builds the same, then loads the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(
        Phase::Intent.stage(),
        Phase::Intent.join(system("herd_drive", drive).after(ACTION_INPUT)),
    );
    let world = app.world_mut();
    world.add_script_probe(
        HERD,
        "The herd: `{held, spread, past, steered, player: [x, y]}`: the slots of the player's ring the wolves hold, the herd's mean distance in px from its centre, the grazers whose centres are past the fence, the steers so far and the player's centre.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene, once the manifests have loaded: the bindings, the prefabs
/// and the meadow, the data through its staged load, the meadow spawned,
/// the herd, the player and the pack about it.
///
/// # Panics
///
/// When the scene's own data fails its load checks or the meadow does not
/// compile or spawn.
pub fn setup(world: &mut World) {
    crate::story::add_bindings(world);
    add_bindings(world);
    insert_prefabs(world);
    insert_room(world);
    load_data(world).unwrap_or_else(|e| panic!("the herd's data: {e}"));
    world
        .spawn_room(ROOM, Vec2::ZERO, &(InMeadow,))
        .unwrap_or_else(|e| panic!("the herd's meadow: {e}"));
    // A prefab's point is its sprite's top-left: each is placed by its
    // centre less its half size.
    let spawn = |world: &mut World, id: &str, centre: Vec2, half: f32| {
        world
            .spawn_prefab(id, centre - Vec2::splat(half))
            .unwrap_or_else(|e| panic!("the herd's `{id}`: {e}"))
    };
    let corner = HERD_AT
        - Vec2::new(
            (HERD_COLUMNS - 1) as f32 * HERD_GAP * 0.5,
            (HERD_ROWS - 1) as f32 * HERD_GAP * 0.5,
        );
    let grazers = (0..HERD_COLUMNS * HERD_ROWS)
        .map(|k| {
            let cell = Vec2::new((k % HERD_COLUMNS) as f32, (k / HERD_COLUMNS) as f32);
            spawn(world, "herd_grazer", corner + cell * HERD_GAP, 6.0)
        })
        .collect();
    let player = spawn(world, "herd_player", PLAYER_AT, 12.0);
    let wolves = (0..WOLVES)
        .map(|k| {
            let angle = k as f32 * std::f32::consts::TAU / WOLVES as f32;
            spawn(
                world,
                "herd_wolf",
                PLAYER_AT + Vec2::from_angle(angle) * RING,
                8.0,
            )
        })
        .collect();
    world.insert_resource(HerdScene {
        player,
        grazers,
        wolves,
    });
}

/// The drive's key, added to the action map once.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    let binding = Binding::Key {
        code: KeyCode::KeyP,
    };
    let mut bindings = map.bindings(DRIVE).to_vec();
    if !bindings.contains(&binding) {
        bindings.push(binding);
    }
    map.replace_bindings(DRIVE, bindings);
}

/// The gate's centre in px.
#[must_use]
pub fn gate_centre() -> Vec2 {
    Vec2::new(
        (FENCE as f32 + 0.5) * CELL,
        (GATE_ROW as f32 + GATE_ROWS as f32 * 0.5) * CELL,
    )
}

/// `herd_drive`, after the action input: while [`DRIVE`] is held and a
/// grazer is not yet past the fence (the probe's `past`), the player's
/// movement toward the point [`STANDOFF`] px behind those grazers, on the
/// line from the gate through their centre, and at the gate once within
/// 8 px of it. Once every grazer is past, the keys' movement stands.
fn drive(world: &mut World) {
    let held = world
        .get_resource::<InputState>()
        .zip(world.get_resource::<ActionMap>())
        .is_some_and(|(input, map)| map.is_pressed(input, DRIVE));
    let Some(scene) = world.get_resource::<HerdScene>().filter(|_| held) else {
        return;
    };
    let short: Vec<Vec2> = scene
        .grazers
        .iter()
        .filter_map(|&grazer| centre_of(world, grazer))
        .filter(|centre| centre.x <= past_fence())
        .collect();
    let player = scene.player;
    let Some(at) = centre_of(world, player).filter(|_| !short.is_empty()) else {
        return;
    };
    let centre = short.iter().copied().sum::<Vec2>() / short.len() as f32;
    let toward = (gate_centre() - centre).normalize_or_zero();
    let behind = centre - toward * STANDOFF;
    let off = behind - at;
    let movement = if off.length() > 8.0 {
        off.normalize()
    } else {
        toward
    };
    if let Some(intent) = world.get_mut::<Intent>(player) {
        intent.set_movement(movement);
    }
}

/// The herd's centre and its spread: the mean distance from that centre.
#[must_use]
pub fn spread_of(world: &World, grazers: &[Entity]) -> (Vec2, f32) {
    let centres: Vec<Vec2> = grazers
        .iter()
        .filter_map(|&grazer| centre_of(world, grazer))
        .collect();
    if centres.is_empty() {
        return (Vec2::ZERO, 0.0);
    }
    let centre = centres.iter().copied().sum::<Vec2>() / centres.len() as f32;
    let spread = centres
        .iter()
        .map(|point| point.distance(centre))
        .sum::<f32>()
        / centres.len() as f32;
    (centre, spread)
}

/// The [`HERD`] probe.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<HerdScene>() else {
        return ScriptValue::Null;
    };
    let held = scene
        .wolves
        .iter()
        .filter(|&&wolf| slot_of(world, wolf).is_some_and(|slot| slot.anchor() == scene.player))
        .count();
    let (_, spread) = spread_of(world, &scene.grazers);
    let past = scene
        .grazers
        .iter()
        .filter(|&&grazer| centre_of(world, grazer).is_some_and(|centre| centre.x > past_fence()))
        .count();
    let player = centre_of(world, scene.player).map(|centre| [centre.x, centre.y]);
    json!({
        "held": held,
        "spread": spread,
        "past": past,
        "steered": world.get_resource::<CrowdCounts>().map_or(0, CrowdCounts::steered),
        "player": player,
    })
}

/// The prefabs: the grazer, the wolf, the player and the camera's view.
fn insert_prefabs(world: &mut World) {
    let prefabs = [
        (
            "herd_grazer",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [236, 226, 196, 255] },
                "scale": [0.375, 0.375],
                "tag": "grazer",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] }, "offset": [6, 6] },
                    "top_down_mover": { "speed": 70 },
                    "tags": ["herd.grazer"],
                    "pattern": { "pattern": "graze" }
                }
            }),
        ),
        (
            "herd_wolf",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [120, 120, 136, 255] },
                "scale": [0.5, 0.5],
                "tag": "wolf",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [8, 8] }, "offset": [8, 8] },
                    "top_down_mover": { "speed": 150 },
                    "tags": ["herd.wolf"],
                    "pattern": { "pattern": "hunt" }
                }
            }),
        ),
        (
            "herd_player",
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.375, 0.375],
                "tag": "herder",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [9, 9] }, "offset": [12, 12] },
                    "tags": ["team.player"],
                    "top_down_mover": { "speed": 120 },
                    "action_input": { "move": ["move_left", "move_right", "move_up", "move_down"] },
                    "surround": { "rings": [{ "slots": WOLVES, "radius": RING }] }
                }
            }),
        ),
        (
            "herd_view",
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [640, 384] }, "view_height": 800 } }
            }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the herd's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The meadow: its walls and the fence either side of the gate, each its
/// own shape.
fn insert_room(world: &mut World) {
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    let tileset = Tileset::from_json(
        &json!({ "version": 1, "tiles": [{ "sprite": "blue_square" }] }).to_string(),
    )
    .expect("the herd's tileset");
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset(ROOM, tileset);
    let wall = |id: &str, rect: [u32; 4]| json!({ "id": id, "rect": rect, "tile": "blue_square", "layers": ["walls", "wall_art"] });
    let gate_end = GATE_ROW + GATE_ROWS;
    let shapes = vec![
        wall("north", [0, 0, COLUMNS, 1]),
        wall("south", [0, ROWS - 1, COLUMNS, 1]),
        wall("west", [0, 0, 1, ROWS]),
        wall("east", [COLUMNS - 1, 0, 1, ROWS]),
        wall("fence_north", [FENCE, 1, 1, GATE_ROW - 1]),
        wall("fence_south", [FENCE, gate_end, 1, ROWS - 1 - gate_end]),
    ];
    let room = json!({
        "version": 1, "cell": [32, 32], "size": [COLUMNS, ROWS], "tileset": ROOM,
        "layers": [
            { "name": "walls", "kind": "collision" },
            { "name": "wall_art", "kind": "render", "z": 0 }
        ],
        "shapes": shapes,
        "objects": [{ "id": "view", "prefab": "herd_view", "at": [0, 0] }],
        "places": []
    });
    let room =
        Room::from_json(&room.to_string()).unwrap_or_else(|e| panic!("the herd's meadow: {e:?}"));
    world
        .insert_room(ROOM, room)
        .unwrap_or_else(|e| panic!("the herd's meadow: {e}"));
}

/// The scene's data, inline, in the order it stages: the tags, the layer
/// and the patterns.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    let herd = json!({ "any": ["herd.grazer"] });
    vec![
        (
            "tags",
            "herd",
            json!(["team.player", "herd.grazer", "herd.wolf"]),
        ),
        (
            "influence",
            "wolves",
            json!({ "from": { "any": ["herd.wolf"] }, "radius": 96 }),
        ),
        (
            "patterns",
            "graze",
            json!({ "contributors": [
                { "wander": { "every": 2, "weight": 0.3 } },
                { "alignment": { "with": herd, "radius": 64, "weight": 0.6 } },
                { "cohesion": { "with": herd, "radius": 128, "weight": 0.8 } },
                { "separation": { "with": herd, "radius": 10 } },
                { "flee": { "of": { "nearest": { "any": ["team.player"], "range": 200 } }, "range": 140, "weight": 2 } },
                { "flee": { "of": { "nearest": { "any": ["herd.wolf"], "range": 160 } }, "range": 120, "weight": 2 } },
                { "queue": { "with": herd } },
                { "influence": { "layer": "wolves" } },
                { "walls": {} }
            ] }),
        ),
        (
            "patterns",
            "hunt",
            json!({ "contributors": [
                { "surround": { "of": { "nearest": { "any": ["team.player"], "range": 1600 } }, "wait": 160 } },
                { "separation": { "with": { "any": ["herd.wolf"] }, "radius": 8 } },
                { "walls": {} }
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
        "tungsten-herd-{}-{:?}",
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
