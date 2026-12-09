//! The `watch` scene (8.2's first plan: P8-8, P8-9, PS-18): navigation and
//! perception in one sketch, there for their feel. One room built in code,
//! the `vault`, 40 × 24 cells of 16 px on a tileset over the root
//! manifest's squares: a wall down its middle with a gap at rows 10 and 11,
//! the vault in its north-east corner behind a door its lever opens, a pen
//! in its south-east whose only way out is a stretch of the middle wall the
//! scene's key breaks ([`BREAK`], B) by `set_tile`, a lamp's cone over a
//! dim ambient, and a smoke pot over a carpet in the west. The sneak (WASD
//! or the arrows, the player) tosses a pebble toward the cursor ([`FIRE`],
//! Space or the left button) that makes a noise where it lands, and pulls
//! the lever ([`INTERACT`], E). Two prowlers walk the east's beat, after
//! what they last sensed when they remember it (`remembered`), seeing past
//! walls, smoke and the dark, hearing noises and telling each other; three
//! hounds in the pen and 300 bodiless motes in the north-east flow after
//! the sneak (PS-18), the hounds' field through the broken wall.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and room go in the World's registries as `harbour`'s do, and
//! its data (the tags, the toss, the smoke's statuses and rule) through a
//! staged load of files in the OS's temp folder, so every kind's load check
//! runs as a manifest's would. `tests/integration/watch.rs` walks it.
//!
//! Script hooks: the kit's `place`, `tagged`, `navigator` and `perception`,
//! and the scene's probe [`WATCH`], which a demo drives.

use std::path::Path;
use std::path::PathBuf;

use glam::{Vec2, Vec3};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::{
    ActionMap, AmbientLight, Binding, Config, EMPTY_TILE, Entity, InputState, KeyCode, MouseButton,
    Pcg32, PrefabData, PrefabRegistry, Room, RoomRegistry, Stage, StagedLoad, TilemapRegistry,
    Tileset, Visibility, World, system,
};
use tungsten::kit::{Door, Flags, KitPlugins, Tags};

pub use crate::story::INTERACT;

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The room.
pub const VAULT: &str = "vault";
/// The toss's action and the wall's key.
pub const FIRE: &str = "fire";
pub const BREAK: &str = "watch_break";
/// The scene's probe.
pub const WATCH: &str = "watch";
/// A room cell's side in px.
pub const CELL: f32 = 16.0;
/// The middle wall's column, its gap's rows and the stretch the key breaks.
pub const WALL_COLUMN: u32 = 20;
pub const GAP_ROWS: [u32; 2] = [10, 11];
pub const BREAK_ROWS: std::ops::Range<u32> = 16..20;
/// The room map's collision layer and the walls' drawn layer.
const WALLS: usize = 0;
const WALL_ART: usize = 2;
/// The motes' count and the seed of their cells.
pub const MOTES: usize = 300;
const MOTE_SEED: u64 = 0x6d6f_7465;
/// Where the sneak starts, in world px: west of the middle wall, out of
/// the prowlers' sight.
pub const SNEAK_AT: Vec2 = Vec2::new(17.0 * CELL, 7.0 * CELL);
/// The prowlers' starts, on their beat.
pub const PROWLER_A_AT: Vec2 = Vec2::new(23.0 * CELL, 3.0 * CELL);
pub const PROWLER_B_AT: Vec2 = Vec2::new(34.0 * CELL, 11.0 * CELL);
/// The hounds' starts, in the pen.
pub const HOUNDS_AT: [Vec2; 3] = [
    Vec2::new(30.0 * CELL, 17.0 * CELL),
    Vec2::new(33.0 * CELL, 19.0 * CELL),
    Vec2::new(36.0 * CELL, 17.0 * CELL),
];
/// The lever, in world px.
pub const LEVER_AT: Vec2 = Vec2::new(25.0 * CELL, 7.0 * CELL);
/// The smoke pot's cell, the carpet's middle.
pub const POT_AT: Vec2 = Vec2::new(8.0 * CELL, 17.0 * CELL);
/// The game flag the lever sets, which opens the vault's door.
pub const VAULT_OPEN: &str = "vault_open";

/// What the room's instance and objects carry.
#[derive(Debug, Clone, Copy)]
pub struct InWatch;

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone)]
pub struct WatchScene {
    pub sneak: Entity,
    pub prowlers: [Entity; 2],
    pub hounds: Vec<Entity>,
    /// Whether the key broke the middle wall's stretch.
    pub broken: bool,
}

/// Runs the `watch` scene: the root config and both manifests, the kit
/// ([`configure`]), the room and its walkers at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — watch (8.2's first plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins and systems: the kit's set, the key that breaks the
/// wall, the vault door's look, and the [`WATCH`] probe. A test builds the
/// same, then loads the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(Stage::Update, system("watch_keys", keys));
    app.add_system_to(Stage::Update, system("watch_door_look", door_look));
    let world = app.world_mut();
    world.add_script_probe(
        WATCH,
        "The watch scene: `{broken, vault_open, sneak: [x, y], hounds_west, motes_near}`: whether the wall is broken and the vault's door open, the sneak's point, the hounds west of the middle wall and the motes within 64 px of the sneak.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene, once the manifests have loaded: the bindings, the prefabs
/// and the room, the data through its staged load, the room spawned with
/// a dim ambient, the walkers and the motes.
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
    load_data(world).unwrap_or_else(|e| panic!("the watch's data: {e}"));
    world
        .spawn_room(VAULT, Vec2::ZERO, &(InWatch,))
        .unwrap_or_else(|e| panic!("the watch's vault: {e}"));
    world.insert_resource(AmbientLight(Vec3::splat(0.12)));
    let spawn = |world: &mut World, id: &str, at: Vec2| {
        world
            .spawn_prefab(id, at)
            .unwrap_or_else(|e| panic!("the watch's `{id}`: {e}"))
    };
    // The lit floor, past the room on every side, so the marker down its
    // texture's right lies outside the view.
    spawn(world, "watch_floor", Vec2::new(-3.0 * CELL, -CELL));
    let sneak = spawn(world, "watch_sneak", SNEAK_AT);
    let prowlers = [
        spawn(world, "watch_prowler_a", PROWLER_A_AT),
        spawn(world, "watch_prowler_b", PROWLER_B_AT),
    ];
    let hounds = HOUNDS_AT
        .iter()
        .map(|&at| spawn(world, "watch_hound", at))
        .collect();
    let mut rng = Pcg32::seeded(MOTE_SEED);
    for _ in 0..MOTES {
        // The north-east, clear of the vault: columns 22 to 29, rows 1 to
        // 12, and columns 30 to 37, rows 9 to 12.
        let (col, row) = if rng.next_u32().is_multiple_of(2) {
            (22 + rng.next_u32() % 8, 1 + rng.next_u32() % 12)
        } else {
            (30 + rng.next_u32() % 8, 9 + rng.next_u32() % 4)
        };
        let at = Vec2::new(col as f32, row as f32) * CELL + Vec2::splat(6.0);
        spawn(world, "watch_mote", at);
    }
    world.insert_resource(WatchScene {
        sneak,
        prowlers,
        hounds,
        broken: false,
    });
}

/// The toss's and the key's actions, added to the action map once each:
/// [`FIRE`] on Space and the left button, [`BREAK`] on B.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    for (action, wanted) in [
        (
            FIRE,
            vec![
                Binding::Key {
                    code: KeyCode::Space,
                },
                Binding::Mouse {
                    button: MouseButton::Left,
                },
            ],
        ),
        (
            BREAK,
            vec![Binding::Key {
                code: KeyCode::KeyB,
            }],
        ),
    ] {
        let mut bindings = map.bindings(action).to_vec();
        for binding in wanted {
            if !bindings.contains(&binding) {
                bindings.push(binding);
            }
        }
        map.replace_bindings(action, bindings);
    }
}

/// `watch_keys`: [`BREAK`] breaks the middle wall's stretch, once.
fn keys(world: &mut World) {
    let pressed = world
        .get_resource::<InputState>()
        .zip(world.get_resource::<ActionMap>())
        .is_some_and(|(input, map)| map.just_pressed(input, BREAK));
    if pressed {
        break_wall(world);
    }
}

/// Breaks the middle wall's stretch at [`BREAK_ROWS`] by `set_tile`: the
/// pen opens to the west. Nothing once broken.
pub fn break_wall(world: &mut World) {
    let Some(scene) = world.get_resource_mut::<WatchScene>() else {
        return;
    };
    if scene.broken {
        return;
    }
    scene.broken = true;
    let Some(registry) = world.get_resource_mut::<TilemapRegistry>() else {
        return;
    };
    for row in BREAK_ROWS {
        for layer in [WALLS, WALL_ART] {
            registry.set_tile(VAULT, layer, WALL_COLUMN, row, EMPTY_TILE);
        }
    }
}

/// `watch_door_look`: the vault's door drawn while it is shut.
fn door_look(world: &mut World) {
    let doors: Vec<(Entity, bool)> = world
        .query::<(Entity, &Door)>()
        .map(|(entity, door)| (entity, door.is_open()))
        .collect();
    for (entity, open) in doors {
        if let Some(visibility) = world.get_mut::<Visibility>(entity) {
            visibility.visible = !open;
        }
    }
}

/// The [`WATCH`] probe's value.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<WatchScene>() else {
        return ScriptValue::Null;
    };
    let point = |entity| tungsten::kit::centre_of(world, entity).unwrap_or(Vec2::NAN);
    let sneak = point(scene.sneak);
    let hounds_west = scene
        .hounds
        .iter()
        .filter(|&&hound| point(hound).x < WALL_COLUMN as f32 * CELL)
        .count();
    let motes_near = world
        .query::<(Entity, &Tags)>()
        .filter(|(_, tags)| tags.has("watch.mote"))
        .filter(|&(entity, _)| point(entity).distance(sneak) <= 64.0)
        .count();
    let vault_open = world
        .get_resource::<Flags>()
        .is_some_and(|flags| flags.has(VAULT_OPEN));
    json!({
        "broken": scene.broken,
        "vault_open": vault_open,
        "sneak": [sneak.x, sneak.y],
        "hounds_west": hounds_west,
        "motes_near": motes_near,
    })
}

/// The prefabs: the sneak, the two prowlers, a hound, a mote, the pebble,
/// the view's fixed camera rig over the whole vault, the lit floor, the
/// lamp, the smoke pot, the lever and the vault's door.
/// Sprites draw from their top-left, so each body's box sits under its
/// sprite by an offset of half its side.
fn insert_prefabs(world: &mut World) {
    let prowler = |tag: &str| {
        json!({
            "sprite": { "asset_id": "red_square", "z_order": 2 },
            "scale": [0.375, 0.375],
            "tag": "prowler",
            "components": {
                "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] }, "offset": [6, 6] },
                "top_down_mover": { "speed": 100 },
                "tags": ["team.enemy", tag],
                "navigator": {
                    "goals": [{ "remembered": { "within": 5 } }, { "place": "vault.beat" }],
                    "arrive": 6
                },
                "perception": {
                    "sight": { "range": 260, "see": { "any": ["team.player"] },
                               "smoke": { "any": ["tile.smoke"] }, "dark": { "below": 0.2, "range": 40 } },
                    "hearing": { "hear": { "any": ["team.player", "noise"] } },
                    "share": { "radius": 400, "with": { "any": ["team.enemy"] } },
                    "memory": { "forget": 5, "slots": 4 }
                }
            }
        })
    };
    let prefabs = [
        (
            "watch_sneak",
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.25, 0.25],
                "tag": "sneak",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] }, "offset": [8, 8] },
                    "tags": ["team.player", "watch.sneak"],
                    "top_down_mover": { "speed": 90 },
                    "action_input": {
                        "move": ["move_left", "move_right", "move_up", "move_down"],
                        "slots": { "fire": FIRE, "interact": INTERACT }
                    },
                    "aim": { "from": "cursor", "offset": [8, 8] },
                    "abilities": ["watch_toss"],
                    "interactor": { "reach": 24 }
                }
            }),
        ),
        ("watch_prowler_a", prowler("watch.prowler_a")),
        ("watch_prowler_b", prowler("watch.prowler_b")),
        (
            "watch_hound",
            json!({
                "sprite": { "asset_id": "blue_square", "z_order": 2 },
                "scale": [0.375, 0.375],
                "tag": "hound",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] }, "offset": [6, 6] },
                    "top_down_mover": { "speed": 110 },
                    "tags": ["team.enemy", "watch.hound"],
                    "navigator": {
                        "goals": [{ "target": { "nearest": { "any": ["team.player"] } } }],
                        "mode": "flow", "arrive": 20
                    }
                }
            }),
        ),
        (
            "watch_mote",
            json!({
                "sprite": { "asset_id": "green_circle", "z_order": 1 },
                "scale": [0.0625, 0.0625],
                "tag": "mote",
                "components": {
                    "top_down_mover": { "speed": 60 },
                    "tags": ["watch.mote"],
                    "navigator": {
                        "goals": [{ "target": { "nearest": { "any": ["team.player"] } } }],
                        "mode": "flow", "arrive": 24
                    }
                }
            }),
        ),
        (
            "watch_pebble",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 3 },
                "scale": [0.125, 0.125],
                "tag": "pebble",
                "components": {
                    "linear_motion": { "velocity": [240, 0] },
                    "projectile": { "range": 96, "shape": { "circle": 2 } },
                    "tags": ["noise"],
                    "cues": { "expired": [{ "noise": { "radius": 240 } }] }
                }
            }),
        ),
        (
            "watch_view",
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [320, 192] }, "view_height": 400 } }
            }),
        ),
        (
            "watch_floor",
            json!({ "sprite": { "asset_id": "seams_lit", "z_order": -1 }, "scale": [26, 13.5], "tag": "floor" }),
        ),
        (
            "watch_lamp",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1 },
                "scale": [0.375, 0.375],
                "tag": "lamp",
                "components": {
                    "light": { "kind": "cone", "radius": 300, "facing": 0.35, "spread": 0.55,
                               "color": [1.0, 0.9, 0.65], "intensity": 2.0, "priority": 2 }
                }
            }),
        ),
        (
            "watch_smoke_pot",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1 },
                "scale": [0.25, 0.25],
                "tag": "smoke_pot",
                "components": { "effects": ["watch_smouldering"] }
            }),
        ),
        (
            "watch_lever",
            json!({
                "sprite": { "asset_id": "green_circle", "z_order": 1 },
                "scale": [0.25, 0.25],
                "tag": "lever",
                "components": {
                    "interactable": { "verb": "Pull", "radius": 12, "who": { "all": ["team.player"] } },
                    "cues": { "interacted": [{ "flag": { "name": VAULT_OPEN, "set": true, "target": "game" } }] }
                }
            }),
        ),
        (
            "watch_vault_door",
            json!({
                "sprite": { "asset_id": "red_square", "z_order": 1 },
                "scale": [0.5, 1.0],
                "tag": "vault_door",
                "components": {
                    "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [8, 16] }, "offset": [8, 16] },
                    "door": { "open": { "flag": { "name": VAULT_OPEN, "target": "game" } } }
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
            .unwrap_or_else(|e| panic!("the watch's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The tileset over the root manifest's squares, its carpet a `carpet`
/// material, and the vault, in cells of [`CELL`] px.
fn insert_room(world: &mut World) {
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    let tileset = Tileset::from_json(
        &json!({ "version": 1, "tiles": [
            { "sprite": "blue_square" },
            { "sprite": "red_square", "material": "carpet" }
        ] })
        .to_string(),
    )
    .expect("the watch's tileset");
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset("watch", tileset);
    let wall = |id: &str, rect: [u32; 4]| json!({ "id": id, "rect": rect, "tile": "blue_square", "layers": ["walls", "wall_art"] });
    let vault = json!({
        "version": 1, "cell": [16, 16], "size": [40, 24], "tileset": "watch",
        "layers": [
            { "name": "walls", "kind": "collision" },
            { "name": "floor", "kind": "render", "z": 0 },
            { "name": "wall_art", "kind": "render", "z": 0 }
        ],
        "shapes": [
            wall("north", [0, 0, 40, 1]),
            wall("south", [0, 23, 40, 1]),
            wall("west", [0, 0, 1, 24]),
            wall("east", [39, 0, 1, 24]),
            // The middle wall: its gap at rows 10 and 11.
            wall("middle_north", [WALL_COLUMN, 1, 1, 9]),
            wall("middle_south", [WALL_COLUMN, 12, 1, 11]),
            // The vault: its door's cells, column 30 rows 3 and 4, open.
            wall("vault_west_north", [30, 1, 1, 2]),
            wall("vault_west_south", [30, 5, 1, 3]),
            wall("vault_south", [30, 8, 9, 1]),
            // The pen: its top; its west is the middle wall's stretch.
            wall("pen_north", [21, 13, 18, 1]),
            { "id": "carpet", "rect": [3, 14, 10, 6], "tile": "red_square", "layers": ["floor"] }
        ],
        "objects": [
            { "id": "view", "prefab": "watch_view", "at": [0, 0] },
            { "id": "lamp", "prefab": "watch_lamp", "at": [1, 4] },
            { "id": "smoke_pot", "prefab": "watch_smoke_pot", "at": [8, 17] },
            { "id": "lever", "prefab": "watch_lever", "at": [25, 7] },
            { "id": "vault_door", "prefab": "watch_vault_door", "at": [30, 3] }
        ],
        "places": [
            { "id": "beat", "route": [[23, 3], [23, 11], [34, 11], [27, 6]] },
            { "id": "hoard", "point": [35, 4] }
        ]
    });
    let room =
        Room::from_json(&vault.to_string()).unwrap_or_else(|e| panic!("the watch's room: {e:?}"));
    world
        .insert_room(VAULT, room)
        .unwrap_or_else(|e| panic!("the watch's room: {e}"));
}

/// The scene's data, inline, in the order it stages: the tags, the toss,
/// the smoke's two statuses and its rule.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "tags",
            "watch",
            json!([
                "team.player",
                "team.enemy",
                "noise",
                "carpet",
                "smoke",
                "tile.smoke",
                "watch.sneak",
                "watch.prowler_a",
                "watch.prowler_b",
                "watch.hound",
                "watch.mote"
            ]),
        ),
        (
            "abilities",
            "watch_toss",
            json!({
                "trigger": { "action": FIRE },
                "cooldown": 0.5,
                "target": { "aim": {} },
                "payload": [{ "spawn": { "prefab": "watch_pebble", "speed": 240, "offset": 8 } }]
            }),
        ),
        (
            "effects",
            "watch_smouldering",
            json!({ "emit": { "stimulus": "smoke", "amount": 1, "radius": 40, "period": 0.25 } }),
        ),
        (
            "effects",
            "smoke",
            json!({ "duration": 4, "grant": ["tile.smoke"] }),
        ),
        (
            "interactions",
            "watch_smoke_settles",
            json!({ "stimulus": "smoke", "on": { "all": ["carpet"] }, "outputs": [{ "apply": { "status": "smoke" } }] }),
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
        "tungsten-watch-{}-{:?}",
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
