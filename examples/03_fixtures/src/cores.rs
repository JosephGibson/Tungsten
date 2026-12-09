//! The `cores` scene (8.2's third plan: P8-12, P8-13): a bullet-pattern
//! room built in code from inline JSON, the fixtures' white square tinted
//! for its shapes, under a fixed camera. In the west a core orbits its
//! spawn point and cycles three patterns, one each [`CYCLE`] seconds: a
//! ring of sixteen shards turning 7° a run, a fan of five aimed at the
//! player, and a fan of five fired away from the lure south of it. In the
//! east a walled vault: its zone, entered, sets the game's flag
//! [`LOCKED`], which shuts its two doors, and starts its three waves of
//! drones at its four pads (`start: cue`); `waves_cleared` clears the flag,
//! the doors open and the zone goes. The player (the root manifest's
//! `walk_0`; WASD or the arrows to move, the mouse to aim, the left button
//! fires the scattergun) stops 0.08 s when a shard strikes it. [`KILL`]
//! (K) kills the living drones, the script's way through the waves.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs go in the World's registry as `squads`' do, and its data (the
//! tags and the abilities) through a staged load of files in the OS's temp
//! folder, so every kind's load check runs as a manifest's would.
//! `tests/integration/cores.rs` walks it.
//!
//! Script hooks: the kit's `place`, and the scene's probe [`CORES`], which
//! a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::text::TextOutline;
use tungsten::core::{
    ActionMap, Binding, Config, Entity, EventCursor, EventQueue, InputState, KeyCode, MouseButton,
    PrefabData, PrefabRegistry, Stage, StagedLoad, Tag, Time, Visibility, World, WorldLabel,
    WorldLabels, system,
};
use tungsten::kit::{
    Door, Flags, Health, KitPlugins, Phase, Projectile, Struck, Tags, Used, Waves, kill, stopped,
    use_ability,
};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The scene's probe.
pub const CORES: &str = "cores";
/// The keys' actions: fire (the left button) and kill (K).
pub const FIRE: &str = "cores_fire";
pub const KILL: &str = "cores_kill";
/// The game's flag the vault sets while its waves run.
pub const LOCKED: &str = "cores.locked";
/// The player's tag, for the kit's `place`, and the drones'.
pub const PLAYER_TAG: &str = "cores.player";
pub const DRONE_TAG: &str = "cores.drone";
/// The core's patterns, its abilities' data IDs, in their cycle's order.
pub const PATTERNS: [&str; 3] = ["cores_ring", "cores_fan", "cores_away"];
/// The seconds between two patterns.
pub const CYCLE: f32 = 0.5;
/// The core's shards' prefab tags, in [`PATTERNS`]' order.
const SHARDS: [&str; 3] = ["ring_shard", "fan_shard", "away_shard"];

/// The player's start, its sprite's top-left: its centre is 12 px in on
/// each axis.
pub const PLAYER_AT: [f32; 2] = [148.0, 348.0];
/// The core's and the lure's centres.
pub const CORE: [f32; 2] = [420.0, 360.0];
pub const LURE: [f32; 2] = [420.0, 600.0];
/// The vault: its inside, its west wall's gap for the doors, the zone's
/// centre and half size, and its four pads' centres.
pub const VAULT_MIN: [f32; 2] = [880.0, 240.0];
pub const VAULT_MAX: [f32; 2] = [1120.0, 480.0];
const GAP: [f32; 2] = [320.0, 400.0];
pub const ZONE: [f32; 2] = [1000.0, 360.0];
const ZONE_HALF: f32 = 100.0;
pub const PADS: [[f32; 2]; 4] = [
    [930.0, 290.0],
    [1070.0, 290.0],
    [930.0, 430.0],
    [1070.0, 430.0],
];
/// The walls' tile and the doors' leaves, in px.
const TILE: f32 = 16.0;
const LEAF: f32 = 40.0;

/// The label's face, size, place and colours.
const FONT: &str = "engine_mono";
const LABEL_SIZE: f32 = 14.0;
const LABEL_AT: Vec2 = Vec2::new(640.0, 40.0);
const LABEL_COLOR: [u8; 4] = [255, 232, 160, 255];
const LABEL_OUTLINE: [u8; 4] = [12, 12, 16, 255];

/// The scene's entities and what it has seen, a World resource [`setup`]
/// inserts.
#[derive(Debug, Clone)]
pub struct CoresScene {
    pub player: Entity,
    pub core: Entity,
    pub vault: Entity,
    pub doors: Vec<Entity>,
    /// Seconds to the core's next pattern, and its index in [`PATTERNS`].
    pub next_in: f32,
    pub next: usize,
    /// The runs of each pattern, in [`PATTERNS`]' order, the last one's
    /// index, and the turns a pattern was refused (a fan with no target in
    /// its reach), skipped for the next.
    pub runs: [u32; 3],
    pub last: Option<usize>,
    pub skipped: u32,
    /// The number of the last wave the vault started and of its waves,
    /// kept once it goes.
    pub wave: usize,
    pub waves: usize,
    /// The strikes on the player.
    pub hits: u32,
}

/// Runs the `cores` scene: the root config and both manifests, the kit
/// ([`configure`]), the room at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — cores (8.2's third plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins and systems: the kit's set, the keys, the core's
/// cycle on the fixed step, the watch over the vault and its label, the
/// doors' look, and the [`CORES`] probe. A test builds the same, then loads
/// the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(Stage::Update, system("cores_keys", keys));
    app.add_system_to(
        Phase::Intent.stage(),
        Phase::Intent.join(system("cores_cycle", cycle)),
    );
    let mut cursor = EventCursor::<Struck>::new();
    app.add_system_to(
        Phase::Present.stage(),
        Phase::Present.join(system("cores_watch", move |world: &mut World| {
            watch(world, &mut cursor);
            door_look(world);
            label(world);
        })),
    );
    let world = app.world_mut();
    world.add_script_probe(
        CORES,
        "The cores: `{pattern, runs, skipped, wave, cleared, locked, doors_open, drones, hits, stopped, shards}`: the core's last pattern, each one's runs (ring, fan, away) and the turns refused, the number of the vault's last wave started, whether its waves have cleared, the game's lock flag, the doors standing open, the drones alive, the strikes on the player, whether it stands stopped now, and the core's shards in the air.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene, once the manifests have loaded: the bindings, the prefabs,
/// the data through its staged load, the camera, the core and its lure, the
/// vault with its walls, doors and pads, and the player.
///
/// # Panics
///
/// When the scene's own data fails its load checks or a prefab does not
/// spawn.
pub fn setup(world: &mut World) {
    crate::story::add_bindings(world);
    add_bindings(world);
    insert_prefabs(world);
    load_data(world).unwrap_or_else(|e| panic!("the cores' data: {e}"));
    let spawn = |world: &mut World, id: &str, at: Vec2| {
        world
            .spawn_prefab(id, at)
            .unwrap_or_else(|e| panic!("the cores' `{id}`: {e}"))
    };
    spawn(world, "cores_view", Vec2::ZERO);
    let core = spawn(world, "cores_core", Vec2::from(CORE) - Vec2::splat(16.0));
    spawn(world, "cores_lure", Vec2::from(LURE) - Vec2::splat(8.0));
    for at in wall_tiles() {
        spawn(world, "cores_wall", at);
    }
    let doors = [GAP[0], GAP[0] + LEAF]
        .into_iter()
        .map(|y| spawn(world, "cores_door", Vec2::new(VAULT_MIN[0] - TILE, y)))
        .collect();
    for centre in PADS {
        spawn(world, "cores_pad", Vec2::from(centre) - Vec2::splat(12.0));
    }
    let vault = spawn(world, "cores_vault", Vec2::from(ZONE));
    let player = spawn(world, "cores_player", Vec2::from(PLAYER_AT));
    world.insert_resource(CoresScene {
        player,
        core,
        vault,
        doors,
        next_in: CYCLE,
        next: 0,
        runs: [0; 3],
        last: None,
        skipped: 0,
        wave: 0,
        waves: 0,
        hits: 0,
    });
}

/// The top-left points of the vault's wall tiles: a ring one tile thick
/// round its inside, the west wall's gap left for the doors.
fn wall_tiles() -> Vec<Vec2> {
    let [left, top] = VAULT_MIN;
    let [right, bottom] = VAULT_MAX;
    let mut tiles = Vec::new();
    let mut x = left - TILE;
    while x < right + TILE {
        tiles.push(Vec2::new(x, top - TILE));
        tiles.push(Vec2::new(x, bottom));
        x += TILE;
    }
    let mut y = top;
    while y < bottom {
        tiles.push(Vec2::new(right, y));
        if !(GAP[0]..GAP[1]).contains(&y) {
            tiles.push(Vec2::new(left - TILE, y));
        }
        y += TILE;
    }
    tiles
}

/// The keys' actions, added to the action map once each.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    let wanted = [
        (
            FIRE,
            Binding::Mouse {
                button: MouseButton::Left,
            },
        ),
        (
            KILL,
            Binding::Key {
                code: KeyCode::KeyK,
            },
        ),
    ];
    for (action, binding) in wanted {
        let mut bindings = map.bindings(action).to_vec();
        if !bindings.contains(&binding) {
            bindings.push(binding);
        }
        map.replace_bindings(action, bindings);
    }
}

/// `cores_keys`: K kills the living drones.
fn keys(world: &mut World) {
    let pressed = world
        .get_resource::<InputState>()
        .zip(world.get_resource::<ActionMap>())
        .is_some_and(|(input, map)| map.just_pressed(input, KILL));
    if pressed {
        for drone in drones(world) {
            kill(world, drone);
        }
    }
}

/// The drones alive.
fn drones(world: &World) -> Vec<Entity> {
    world
        .query::<(Entity, &Tags, &Health)>()
        .filter(|(_, tags, health)| tags.has(DRONE_TAG) && !health.is_dead())
        .map(|(drone, ..)| drone)
        .collect()
}

/// `cores_cycle`, on the fixed step: each [`CYCLE`] seconds the core's
/// next pattern, counted when it runs and skipped when it is refused.
fn cycle(world: &mut World) {
    let dt = world.resource::<Time>().delta();
    let Some(scene) = world.get_resource_mut::<CoresScene>() else {
        return;
    };
    scene.next_in -= dt;
    if scene.next_in > 0.0 {
        return;
    }
    scene.next_in += CYCLE;
    let (core, index) = (scene.core, scene.next);
    scene.next = (index + 1) % PATTERNS.len();
    let used = use_ability(world, core, PATTERNS[index]) == Used::Used;
    let scene = world.resource_mut::<CoresScene>();
    if used {
        scene.runs[index] += 1;
        scene.last = Some(index);
    } else {
        scene.skipped += 1;
    }
}

/// The frame's strikes on the player, and the vault's last wave started
/// and its count.
fn watch(world: &mut World, cursor: &mut EventCursor<Struck>) {
    let Some(scene) = world.get_resource::<CoresScene>() else {
        return;
    };
    let (player, vault) = (scene.player, scene.vault);
    let hits = world
        .get_resource::<EventQueue<Struck>>()
        .map_or(0, |queue| {
            cursor
                .read(queue)
                .filter(|hit| hit.target == player)
                .count()
        });
    let waves = world
        .get::<Waves>(vault)
        .map(|waves| (waves.wave(), waves.wave_count()));
    let scene = world.resource_mut::<CoresScene>();
    scene.hits += hits as u32;
    if let Some((wave, count)) = waves {
        scene.wave = wave;
        scene.waves = count;
    }
}

/// A door stands drawn while it is shut.
fn door_look(world: &mut World) {
    let doors: Vec<(Entity, bool)> = world
        .query::<(Entity, &Door)>()
        .map(|(door, state)| (door, state.is_open()))
        .collect();
    for (door, open) in doors {
        if let Some(visibility) = world.get_mut::<Visibility>(door) {
            visibility.visible = !open;
        }
    }
}

/// Whether the vault's waves have cleared: it started one and is gone.
fn cleared(world: &World, scene: &CoresScene) -> bool {
    scene.wave > 0 && !world.is_alive(scene.vault)
}

/// The doors standing open.
fn doors_open(world: &World, scene: &CoresScene) -> usize {
    scene
        .doors
        .iter()
        .filter(|&&door| world.get::<Door>(door).is_some_and(Door::is_open))
        .count()
}

/// Whether the game's [`LOCKED`] flag is set.
fn locked(world: &World) -> bool {
    world
        .get_resource::<Flags>()
        .is_some_and(|flags| flags.has(LOCKED))
}

/// The label over the room: the core's last pattern, the vault's wave, its
/// lock and the strikes on the player.
fn label(world: &mut World) {
    let Some(scene) = world.get_resource::<CoresScene>() else {
        return;
    };
    if !world.has_resource::<WorldLabels>() {
        return;
    }
    let pattern = scene
        .last
        .map_or("-", |index| PATTERNS[index].trim_start_matches("cores_"));
    let vault = if cleared(world, scene) {
        "cleared".to_owned()
    } else if locked(world) {
        format!(
            "wave {}/{}  drones {}  locked",
            scene.wave,
            scene.waves,
            drones(world).len()
        )
    } else {
        "open".to_owned()
    };
    let text = format!("core {pattern}  vault {vault}  hits {}", scene.hits);
    let label = WorldLabel::new(text, LABEL_AT, FONT.to_owned(), LABEL_SIZE)
        .with_pivot(Vec2::new(0.5, 0.5))
        .with_color(LABEL_COLOR)
        .with_outline(TextOutline::new(LABEL_OUTLINE, 1.0));
    world.resource_mut::<WorldLabels>().push(label);
}

/// The [`CORES`] probe.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<CoresScene>() else {
        return ScriptValue::Null;
    };
    json!({
        "pattern": scene.last.map(|index| PATTERNS[index]),
        "runs": { "ring": scene.runs[0], "fan": scene.runs[1], "away": scene.runs[2] },
        "wave": scene.wave,
        "cleared": cleared(world, scene),
        "locked": locked(world),
        "doors_open": doors_open(world, scene),
        "drones": drones(world).len(),
        "hits": scene.hits,
        "stopped": stopped(world, scene.player),
        "skipped": scene.skipped,
        "shards": world
            .query::<(&Tag, &Projectile)>()
            .filter(|(tag, _)| SHARDS.contains(&tag.name.as_str()))
            .count(),
    })
}

/// The prefabs: the player and its pellets, the core, its lure and its
/// shards, the vault, its walls, doors, pads and drones, and the camera's
/// view.
fn insert_prefabs(world: &mut World) {
    let shard = |tag: &str, tint: [u8; 4]| {
        json!({
            "sprite": { "asset_id": "seams_white", "z_order": 4, "color": tint },
            "scale": [0.25, 0.25],
            "tag": tag,
            "components": {
                "linear_motion": { "velocity": [0, 0] },
                "hitbox": { "shape": { "circle": 4 }, "offset": [4, 4], "damage": 1,
                            "filter": { "all": ["team.player"] } },
                "projectile": { "range": 420 }
            }
        })
    };
    let prefabs = [
        (
            "cores_player",
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.375, 0.375],
                "tag": "player",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [9, 9] }, "offset": [12, 12] },
                    "tags": ["team.player", PLAYER_TAG],
                    "top_down_mover": { "speed": 160 },
                    "knockback": { "seconds": 0.2 },
                    "action_input": {
                        "move": ["move_left", "move_right", "move_up", "move_down"],
                        "slots": { "fire": FIRE }
                    },
                    "aim": { "from": "cursor", "offset": [12, 12] },
                    "hurtbox": { "shape": { "circle": 9 }, "offset": [12, 12] },
                    "health": { "max": 1_000_000 },
                    "cues": { "damaged": [{ "hit_stop": 0.08 }] },
                    "abilities": ["cores_scattergun"]
                }
            }),
        ),
        (
            "cores_pellet",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 4, "color": [255, 200, 150, 255] },
                "scale": [0.125, 0.125],
                "tag": "pellet",
                "components": {
                    "linear_motion": { "velocity": [0, 0] },
                    "hitbox": { "shape": { "circle": 2 }, "offset": [2, 2], "damage": 1,
                                "filter": { "all": ["team.enemy"] } },
                    "projectile": { "range": 600 }
                }
            }),
        ),
        (
            "cores_core",
            json!({
                "sprite": { "asset_id": "green_circle", "z_order": 2, "color": [255, 150, 90, 255] },
                "scale": [0.5, 0.5],
                "tag": "core",
                "components": {
                    "orbit": { "radius": 48, "speed": 1.2 },
                    "abilities": PATTERNS
                }
            }),
        ),
        (
            "cores_lure",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [120, 220, 140, 255] },
                "scale": [0.5, 0.5],
                "tag": "lure",
                "components": { "tags": ["cores.lure"] }
            }),
        ),
        ("cores_ring_shard", shard(SHARDS[0], [255, 214, 110, 255])),
        ("cores_fan_shard", shard(SHARDS[1], [255, 110, 110, 255])),
        ("cores_away_shard", shard(SHARDS[2], [120, 210, 255, 255])),
        (
            "cores_vault",
            json!({
                "tag": "vault",
                "components": {
                    "rigid_body": { "kind": "sensor", "shape": { "kind": "aabb", "half_extents": [ZONE_HALF, ZONE_HALF] } },
                    "zone": { "filter": { "all": ["team.player"] } },
                    "waves": {
                        "start": "cue",
                        "at": { "all": ["spawn.pad"] },
                        "rest": 0.5,
                        "waves": [
                            { "groups": [{ "prefab": "cores_drone", "count": 4 }] },
                            { "groups": [{ "prefab": "cores_drone", "count": 4, "interval": 0.25 }] },
                            { "groups": [{ "prefab": "cores_drone", "count": 4 },
                                         { "prefab": "cores_drone", "count": 4, "delay": 0.5 }] }
                        ]
                    },
                    "cues": {
                        "zone_entered": [{ "waves": "start" }, { "flag": { "name": LOCKED, "target": "game" } }],
                        "waves_cleared": [{ "flag": { "name": LOCKED, "set": false, "target": "game" } }, { "despawn": {} }]
                    }
                }
            }),
        ),
        (
            "cores_wall",
            json!({
                "sprite": { "asset_id": "blue_square", "z_order": 1 },
                "scale": [0.5, 0.5],
                "tag": "wall",
                "components": {
                    "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [8, 8] }, "offset": [8, 8] }
                }
            }),
        ),
        (
            "cores_door",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [230, 150, 70, 255] },
                "scale": [0.5, 1.25],
                "tag": "door",
                "components": {
                    "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [8, 20] }, "offset": [8, 20] },
                    "door": { "open": { "not": { "flag": { "name": LOCKED, "target": "game" } } } }
                }
            }),
        ),
        (
            "cores_pad",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 0, "color": [90, 90, 110, 255] },
                "scale": [0.75, 0.75],
                "tag": "pad",
                "components": { "tags": ["spawn.pad"] }
            }),
        ),
        (
            "cores_drone",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [190, 120, 230, 255] },
                "scale": [0.75, 0.75],
                "tag": "drone",
                "components": {
                    "tags": ["team.enemy", DRONE_TAG],
                    "health": { "max": 10, "despawn_on_death": 0 },
                    "hurtbox": { "shape": { "circle": 10 }, "offset": [12, 12] }
                }
            }),
        ),
        (
            "cores_view",
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [640, 360] }, "view_height": 720 } }
            }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the cores' prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The scene's data, inline, in the order it stages: the tags and the
/// abilities, the core's patterns after the kit recipes' ring and away fan,
/// the scattergun the range's.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    let manual = json!({ "manual": {} });
    vec![
        (
            "tags",
            "cores",
            json!([
                "team.player",
                "team.enemy",
                PLAYER_TAG,
                DRONE_TAG,
                "cores.lure",
                "spawn.pad"
            ]),
        ),
        (
            "abilities",
            PATTERNS[0],
            json!({
                "trigger": manual,
                "payload": [{ "volley": { "prefab": "cores_ring_shard", "speed": 180, "count": 16, "arc": 360, "fixed": 0, "spin": 7 } }]
            }),
        ),
        (
            "abilities",
            PATTERNS[1],
            json!({
                "trigger": manual,
                "target": { "nearest": { "all": ["team.player"], "range": 900 } },
                "payload": [{ "volley": { "prefab": "cores_fan_shard", "speed": 240, "offset": 16, "count": 5, "arc": 40 } }]
            }),
        ),
        (
            "abilities",
            PATTERNS[2],
            json!({
                "trigger": manual,
                "target": { "nearest": { "all": ["cores.lure"], "range": 900 } },
                "direction": "away",
                "payload": [{ "volley": { "prefab": "cores_away_shard", "speed": 240, "offset": 16, "count": 5, "arc": 40 } }]
            }),
        ),
        (
            "abilities",
            "cores_scattergun",
            json!({
                "trigger": { "action": "fire" }, "cooldown": 0.6, "target": { "aim": {} },
                "payload": [{ "volley": { "prefab": "cores_pellet", "speed": 700, "offset": 12, "count": 8, "arc": 20, "spread": 4 } },
                            { "impulse": -120 }]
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
        "tungsten-cores-{}-{:?}",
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
