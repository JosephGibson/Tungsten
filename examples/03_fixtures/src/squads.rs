//! The `squads` scene (8.2's second plan: P8-10): squads in cover, there
//! for their feel, after Static Front's room. One room built in code, 40 ×
//! 24 cells of 32 px over the root manifest's squares: 2 × 2 cover blocks
//! on a lattice, each breakable, and a rally post a squad behind the line.
//! Squad A, three troopers and a flanker, and squad B, two troopers and a
//! bulwark, hold the east; the breacher (WASD or the arrows, the player)
//! comes from the west. Each trooper's mind offers it its cover points from
//! the breacher, adverts of one place; the flanker weighs only points past
//! 60° off the line from the breacher to its squad. Keys: [`BREAK`] (B)
//! breaks the cover block nearest the cursor by `set_tile`, [`KILL`] (K)
//! kills squad B's member nearest the breacher, [`JAM`] (J) jams squad A
//! for 3 s, its minds held. Squad B breaks at two losses (morale 0.2,
//! under 0.3) and its survivor, routed, falls back to its rally post.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and room go in the World's registries as `watch`'s do, and its
//! data (the tags, the minds, the behaviours and the effects) through a
//! staged load of files in the OS's temp folder, so every kind's load check
//! runs as a manifest's would. `tests/integration/squads.rs` walks it.
//!
//! Script hooks: the kit's `mind`, `squad` and `place`, and the scene's
//! probe [`SQUADS`], which a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::assets::room::{Room, RoomRegistry, Tileset};
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::{
    ActionMap, Binding, Config, DataRef, EMPTY_TILE, Entity, InputState, KeyCode, PrefabData,
    PrefabRegistry, Stage, StagedLoad, TilemapRegistry, World, system,
};
use tungsten::kit::{
    EffectRequest, Health, KitPlugins, Mind, MindCounts, SquadBoard, Squads, centre_of,
    cover_points, cursor_to_world, kill, reservation_of,
};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The room's ID, a cell's side in px and its size in cells.
pub const ROOM: &str = "front";
pub const CELL: f32 = 32.0;
pub const COLUMNS: u32 = 40;
pub const ROWS: u32 = 24;
/// The map's layers: the collision walls and their art.
const WALLS: usize = 0;
const WALL_ART: usize = 1;
/// The scene's probe.
pub const SQUADS: &str = "squads";
/// The keys' actions: break (B), kill (K) and jam (J).
pub const BREAK: &str = "squads_break";
pub const KILL: &str = "squads_kill";
pub const JAM: &str = "squads_jam";

/// The cover blocks' top-left cells.
pub const BLOCKS: [[u32; 2]; 10] = [
    [10, 4],
    [10, 10],
    [10, 16],
    [16, 7],
    [16, 13],
    [22, 4],
    [22, 10],
    [22, 16],
    [28, 7],
    [28, 13],
];

/// Squad A's starts (three troopers, then the flanker) and squad B's (two
/// troopers, then the bulwark), in cells.
pub const SQUAD_A: [[u32; 2]; 4] = [[30, 5], [30, 9], [31, 11], [32, 7]];
pub const SQUAD_B: [[u32; 2]; 3] = [[30, 15], [30, 18], [32, 17]];
/// The breacher's start and the rally posts, in cells.
pub const BREACHER_AT: [u32; 2] = [4, 11];
pub const RALLY_A: [u32; 2] = [37, 3];
pub const RALLY_B: [u32; 2] = [37, 20];

/// A cell's top-left in world px.
#[must_use]
pub fn at(cell: [u32; 2]) -> Vec2 {
    Vec2::new(cell[0] as f32, cell[1] as f32) * CELL
}

/// The room spawn's marker.
#[derive(Debug, Clone, Copy)]
pub struct InFront;

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone)]
pub struct SquadsScene {
    pub breacher: Entity,
    /// Squad A: three troopers, then the flanker.
    pub squad_a: Vec<Entity>,
    /// Squad B: two troopers, then the bulwark.
    pub squad_b: Vec<Entity>,
    pub rally_b: Entity,
}

/// Runs the `squads` scene: the root config and both manifests, the kit
/// ([`configure`]), the room and its squads at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — squads (8.2's second plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins and systems: the kit's set, the keys and the
/// [`SQUADS`] probe. A test builds the same, then loads the manifest and
/// calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(Stage::Update, system("squads_keys", keys));
    let world = app.world_mut();
    world.add_script_probe(
        SQUADS,
        "The squads: `{a_cover: [[x, y], ..], a_held, a_distinct, a_covered, a_jammed, flank, lost, b_broken, b_losses, b_rallied}`: squad A's troopers' held cover spots, how many, how many distinct and how many covered from its threat, its minds held, the flanker's angle in degrees at the threat off its squad's centre, the cover places lost, and squad B's break, losses and members holding their rally post's place.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene, once the manifests have loaded: the bindings, the prefabs
/// and the room, the data through its staged load, the room spawned, the
/// squads and the breacher.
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
    load_data(world).unwrap_or_else(|e| panic!("the squads' data: {e}"));
    world
        .spawn_room(ROOM, Vec2::ZERO, &(InFront,))
        .unwrap_or_else(|e| panic!("the squads' room: {e}"));
    let spawn = |world: &mut World, id: &str, cell: [u32; 2]| {
        world
            .spawn_prefab(id, at(cell))
            .unwrap_or_else(|e| panic!("the squads' `{id}`: {e}"))
    };
    let squad_a = SQUAD_A
        .iter()
        .enumerate()
        .map(|(k, &cell)| {
            spawn(
                world,
                if k == 3 {
                    "front_flanker"
                } else {
                    "front_trooper_a"
                },
                cell,
            )
        })
        .collect();
    let squad_b = SQUAD_B
        .iter()
        .enumerate()
        .map(|(k, &cell)| {
            spawn(
                world,
                if k == 2 {
                    "front_bulwark"
                } else {
                    "front_trooper_b"
                },
                cell,
            )
        })
        .collect();
    spawn(world, "front_rally_a", RALLY_A);
    let rally_b = spawn(world, "front_rally_b", RALLY_B);
    let breacher = spawn(world, "front_breacher", BREACHER_AT);
    world.insert_resource(SquadsScene {
        breacher,
        squad_a,
        squad_b,
        rally_b,
    });
}

/// The keys' actions, added to the action map once each.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    for (action, code) in [
        (BREAK, KeyCode::KeyB),
        (KILL, KeyCode::KeyK),
        (JAM, KeyCode::KeyJ),
    ] {
        let binding = Binding::Key { code };
        let mut bindings = map.bindings(action).to_vec();
        if !bindings.contains(&binding) {
            bindings.push(binding);
        }
        map.replace_bindings(action, bindings);
    }
}

/// `squads_keys`: the three keys.
fn keys(world: &mut World) {
    let pressed = |world: &World, action: &str| {
        world
            .get_resource::<InputState>()
            .zip(world.get_resource::<ActionMap>())
            .is_some_and(|(input, map)| map.just_pressed(input, action))
    };
    if pressed(world, BREAK)
        && let Some(point) = cursor_to_world(world)
    {
        break_block_near(world, point);
    }
    if pressed(world, KILL) {
        kill_nearest_b(world);
    }
    if pressed(world, JAM) {
        jam_a(world);
    }
}

/// Breaks the cover block whose centre lies nearest `point`, both its
/// layers, by `set_tile`.
pub fn break_block_near(world: &mut World, point: Vec2) {
    let Some(&[col, row]) = BLOCKS.iter().min_by(|a, b| {
        let centre = |cell: &[u32; 2]| at(*cell) + Vec2::splat(CELL);
        centre(a)
            .distance(point)
            .total_cmp(&centre(b).distance(point))
    }) else {
        return;
    };
    let Some(registry) = world.get_resource_mut::<TilemapRegistry>() else {
        return;
    };
    for (dc, dr) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        for layer in [WALLS, WALL_ART] {
            registry.set_tile(ROOM, layer, col + dc, row + dr, EMPTY_TILE);
        }
    }
}

/// Kills squad B's living member nearest the breacher.
pub fn kill_nearest_b(world: &mut World) {
    let Some(scene) = world.get_resource::<SquadsScene>().cloned() else {
        return;
    };
    let Some(from) = centre_of(world, scene.breacher) else {
        return;
    };
    let target = scene
        .squad_b
        .iter()
        .filter(|&&member| world.is_alive(member))
        .filter(|&&member| {
            world
                .get::<Health>(member)
                .is_some_and(|health| !health.is_dead())
        })
        .filter_map(|&member| Some((member, centre_of(world, member)?.distance(from))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(member, _)| member);
    if let Some(target) = target {
        let _ = kill(world, target);
    }
}

/// Jams squad A for 3 s: `jammed` on each living member, which grants
/// `status.jammed`, its minds' hold.
pub fn jam_a(world: &mut World) {
    let Some(scene) = world.get_resource::<SquadsScene>().cloned() else {
        return;
    };
    for member in scene.squad_a {
        if world.is_alive(member) {
            EffectRequest::new(member, DataRef::by_id("front_jammed")).queue(world);
        }
    }
}

/// The angle in degrees at `at` between the lines to `from` and `to`.
#[must_use]
pub fn angle_at(at: Vec2, from: Vec2, to: Vec2) -> f32 {
    (from - at).angle_to(to - at).abs().to_degrees()
}

/// The [`SQUADS`] probe.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<SquadsScene>() else {
        return ScriptValue::Null;
    };
    let cover = |member: Entity| {
        reservation_of(world, member)
            .filter(|held| held.advert() == "cover")
            .map(|held| held.spot())
    };
    let squads = world.get_resource::<Squads>();
    let a = squads.and_then(|squads| squads.board("a"));
    let threat = a.and_then(SquadBoard::threat).map(|threat| threat.point());
    let held: Vec<(Entity, Vec2)> = scene.squad_a[..3]
        .iter()
        .filter_map(|&member| Some((member, cover(member)?)))
        .collect();
    let mut distinct: Vec<[i32; 2]> = held
        .iter()
        .map(|(_, spot)| [spot.x.round() as i32, spot.y.round() as i32])
        .collect();
    distinct.sort_unstable();
    distinct.dedup();
    let covered = held
        .iter()
        .filter(|&&(member, spot)| {
            let reach = centre_of(world, member).map_or(0.0, |centre| centre.distance(spot));
            threat.is_some_and(|threat| {
                cover_points(world, member, threat, reach + CELL)
                    .iter()
                    .any(|point| point.distance(spot) < 1.0)
            })
        })
        .count();
    let flank = a.zip(cover(scene.squad_a[3])).and_then(|(board, spot)| {
        let threat = board.threat()?.point();
        Some(angle_at(threat, board.centre(), spot))
    });
    let b = squads.and_then(|squads| squads.board("b"));
    let rallied = scene
        .squad_b
        .iter()
        .filter(|&&member| {
            reservation_of(world, member).is_some_and(|held| held.object() == scene.rally_b)
        })
        .count();
    json!({
        "a_cover": held.iter().map(|(_, spot)| [spot.x, spot.y]).collect::<Vec<_>>(),
        "a_held": held.len(),
        "a_distinct": distinct.len(),
        "a_covered": covered,
        "a_jammed": scene.squad_a.iter().filter(|&&member| world.get::<Mind>(member).is_some_and(Mind::is_held)).count(),
        "flank": flank,
        "lost": world.get_resource::<MindCounts>().map_or(0, MindCounts::lost),
        "b_broken": b.is_some_and(SquadBoard::broken),
        "b_losses": b.map_or(0, SquadBoard::losses),
        "b_rallied": rallied,
    })
}

/// The prefabs: the troopers, the flanker, the bulwark, the breacher, the
/// rally posts and the camera's view.
fn insert_prefabs(world: &mut World) {
    let squad = |id: &str| {
        json!({ "id": id, "hostile": { "any": ["team.player"] },
                "morale": { "loss": 0.4, "below": 0.3, "effect": "front_routed" } })
    };
    let member = |id: &str, mind: &str, tint: [u8; 4], health: f32| {
        json!({
            "sprite": { "asset_id": "seams_white", "z_order": 2, "color": tint },
            "scale": [0.625, 0.625],
            "tag": "member",
            "components": {
                "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [9, 9] }, "offset": [10, 10] },
                "top_down_mover": { "speed": 140 },
                "tags": ["team.enemy", format!("front.squad_{id}")],
                "navigator": { "goals": [{ "point": [0, 0] }], "on": false, "arrive": 4 },
                "perception": { "sight": { "range": 640, "see": { "any": ["team.player"] } } },
                "health": { "max": health },
                "stats": {},
                "mind": { "mind": mind },
                "squad": squad(id)
            }
        })
    };
    let rally = |tag: &str| {
        json!({
            "sprite": { "asset_id": "green_circle", "z_order": 1 },
            "scale": [0.5, 0.5],
            "tag": tag,
            "components": {
                "smart_object": { "adverts": [{
                    "id": "fall_back", "tags": ["advert.rally"], "behaviour": "front_fall_back", "capacity": 4,
                    "spot": [[0, 24], [24, 24], [-24, 24], [0, 48]],
                    "when": { "tags": { "all": ["squad.routed"], "target": "other" } }
                }] }
            }
        })
    };
    let prefabs = [
        (
            "front_trooper_a",
            member("a", "front_trooper", [235, 90, 70, 255], 10.0),
        ),
        (
            "front_flanker",
            member("a", "front_flanker", [250, 200, 60, 255], 10.0),
        ),
        (
            "front_trooper_b",
            member("b", "front_trooper", [150, 110, 240, 255], 10.0),
        ),
        (
            "front_bulwark",
            member("b", "front_trooper", [100, 70, 180, 255], 30.0),
        ),
        ("front_rally_a", rally("rally_a")),
        ("front_rally_b", rally("rally_b")),
        (
            "front_breacher",
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.375, 0.375],
                "tag": "breacher",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [9, 9] }, "offset": [12, 12] },
                    "tags": ["team.player", "front.breacher"],
                    "top_down_mover": { "speed": 120 },
                    "action_input": { "move": ["move_left", "move_right", "move_up", "move_down"] }
                }
            }),
        ),
        (
            "front_view",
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
            .unwrap_or_else(|e| panic!("the squads' prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The room: its walls and the cover blocks, each its own shape.
fn insert_room(world: &mut World) {
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    let tileset = Tileset::from_json(
        &json!({ "version": 1, "tiles": [{ "sprite": "blue_square" }] }).to_string(),
    )
    .expect("the squads' tileset");
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset(ROOM, tileset);
    let wall = |id: String, rect: [u32; 4]| json!({ "id": id, "rect": rect, "tile": "blue_square", "layers": ["walls", "wall_art"] });
    let mut shapes = vec![
        wall("north".into(), [0, 0, COLUMNS, 1]),
        wall("south".into(), [0, ROWS - 1, COLUMNS, 1]),
        wall("west".into(), [0, 0, 1, ROWS]),
        wall("east".into(), [COLUMNS - 1, 0, 1, ROWS]),
    ];
    for (k, &[col, row]) in BLOCKS.iter().enumerate() {
        shapes.push(wall(format!("cover_{k}"), [col, row, 2, 2]));
    }
    let room = json!({
        "version": 1, "cell": [32, 32], "size": [COLUMNS, ROWS], "tileset": ROOM,
        "layers": [
            { "name": "walls", "kind": "collision" },
            { "name": "wall_art", "kind": "render", "z": 0 }
        ],
        "shapes": shapes,
        "objects": [{ "id": "view", "prefab": "front_view", "at": [0, 0] }],
        "places": []
    });
    let room =
        Room::from_json(&room.to_string()).unwrap_or_else(|e| panic!("the squads' room: {e:?}"));
    world
        .insert_room(ROOM, room)
        .unwrap_or_else(|e| panic!("the squads' room: {e}"));
}

/// The scene's data, inline, in the order it stages: the tags, the effects,
/// the behaviours and the minds.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    let cover = json!({ "any": ["advert.cover"] });
    let trooper = |flank: bool| {
        let mut considerations = vec![
            json!({ "input": "cover", "with": cover }),
            json!({ "input": "threat", "curve": [[0, 1], [8, 0]], "with": cover }),
            json!({ "input": "range", "curve": [[0, 0.2], [128, 1], [700, 1], [900, 0.4]], "with": cover }),
            json!({ "input": "distance", "curve": [[0, 1], [900, 0]] }),
        ];
        if flank {
            considerations
                .push(json!({ "input": "flank", "curve": [[59.9, 0], [60, 1]], "with": cover }));
        }
        json!({
            "considerations": considerations,
            "hostile": { "any": ["team.player"] },
            "hold": { "any": ["status.jammed"] },
            "search": 1200,
            "cover": { "advert": { "id": "cover", "tags": ["advert.cover"], "behaviour": "front_take_cover" },
                       "radius": if flank { 640 } else { 320 }, "max": if flank { 48 } else { 16 } }
        })
    };
    vec![
        (
            "tags",
            "front",
            json!([
                "team.player",
                "team.enemy",
                "advert.cover",
                "advert.rally",
                "squad.routed",
                "status.jammed",
                "front.squad_a",
                "front.squad_b",
                "front.breacher"
            ]),
        ),
        (
            "effects",
            "front_routed",
            json!({ "duration": 120, "grant": ["squad.routed"],
                    "modifiers": [{ "stat": "weight", "modifier": { "mul": 0.1 }, "with": { "all": ["advert.cover"] } }] }),
        ),
        (
            "effects",
            "front_jammed",
            json!({ "duration": 3, "grant": ["status.jammed"] }),
        ),
        (
            "behaviours",
            "front_take_cover",
            json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
        ),
        (
            "behaviours",
            "front_fall_back",
            json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
        ),
        ("minds", "front_trooper", trooper(false)),
        ("minds", "front_flanker", trooper(true)),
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
        "tungsten-squads-{}-{:?}",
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
