//! The `market` scene (8.14's second plan): meetings, a theft and its
//! witnesses in one sketch, there for their feel. A market square built in
//! code, 40 × 24 cells of 16 px over the root manifest's squares, walled
//! round. A merchant of the faction `merchants` offers a `trade` meeting to
//! whoever it is not hostile toward; the fruit stall beside it offers
//! "Take", whose cue makes a `theft` act by its taker; a guard of the
//! `watch` sees within 240 px and its mind chooses a seen thief's
//! `confront` advert, walks to it and barks by `say`; eight villagers
//! stroll to the fountain and meet each other to chat. The player (WASD or
//! the arrows, E to use; the faction `folk`, rated) trades with the
//! merchant, takes from the stall where the merchant and the guard see it,
//! and finds the merchant hostile and the guard at its side.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and room go in the World's registries as `herd`'s do, and its
//! data (the tags, the factions, the act, the behaviours and the minds)
//! through a staged load of files in the OS's temp folder, so every kind's
//! load check runs as a manifest's would. `tests/integration/market.rs`
//! walks it.
//!
//! Script hooks: the kit's `agent` and `place`, and the scene's probe
//! [`MARKET`], which a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::assets::room::{Room, RoomRegistry, Tileset};
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::{Config, Entity, PrefabData, PrefabRegistry, StagedLoad, World, system};
use tungsten::kit::{
    KitPlugins, Meeting, Phase, centre_of, describe_agent, meeting_of, reservation_of, stance,
};

pub use crate::story::INTERACT;

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The square's ID, a cell's side in px and its size in cells.
pub const ROOM: &str = "market";
pub const CELL: f32 = 16.0;
pub const COLUMNS: u32 = 40;
pub const ROWS: u32 = 24;

/// The scene's probe.
pub const MARKET: &str = "market";
/// The tally's system.
const TALLY: &str = "market_tally";

/// The characters' and the objects' centres in px: the merchant, its
/// stall 64 px east, the player 24 px south of the merchant, so the
/// merchant is its first focus and the stall its focus 64 px east, the
/// guard within its sight of both, and the fountain among the villagers.
/// The merchant and the stall are static bodies, so their centres are
/// their shapes', art loaded or not, and the walk past them is clear.
pub const MERCHANT_AT: Vec2 = Vec2::new(224.0, 112.0);
pub const STALL_AT: Vec2 = Vec2::new(288.0, 112.0);
pub const PLAYER_AT: Vec2 = Vec2::new(224.0, 136.0);
pub const GUARD_AT: Vec2 = Vec2::new(480.0, 160.0);
pub const FOUNTAIN_AT: Vec2 = Vec2::new(160.0, 288.0);
const VILLAGERS: [Vec2; 8] = [
    Vec2::new(64.0, 240.0),
    Vec2::new(112.0, 336.0),
    Vec2::new(208.0, 336.0),
    Vec2::new(272.0, 256.0),
    Vec2::new(336.0, 336.0),
    Vec2::new(64.0, 320.0),
    Vec2::new(384.0, 272.0),
    Vec2::new(240.0, 224.0),
];

/// The room spawn's marker.
#[derive(Debug, Clone, Copy)]
pub struct InMarket;

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone)]
pub struct MarketScene {
    pub player: Entity,
    pub merchant: Entity,
    pub stall: Entity,
    pub guard: Entity,
    pub fountain: Entity,
    pub villagers: Vec<Entity>,
}

/// The meetings started so far, as the tally sees them, and the pairs, host
/// then user, in a started meeting at its last pass: a World resource
/// [`setup`] inserts. A pair that parts and meets again between two passes
/// counts once.
#[derive(Debug, Clone, Default)]
pub struct MarketTally {
    pub started: u32,
    standing: Vec<(Entity, Entity)>,
}

/// Runs the `market` scene: the root config and both manifests, the kit
/// ([`configure`]), the square, its stalls and its people at startup
/// ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — market (8.14's second plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins, tally and probe: the kit's set, [`TALLY`] once a
/// step in the react phase, after the minds' and the meetings' work in the
/// intent phase, and [`MARKET`]. A test builds the same, then loads the
/// manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(
        Phase::React.stage(),
        Phase::React.join(system(TALLY, tally)),
    );
    let world = app.world_mut();
    world.add_script_probe(
        MARKET,
        "The market: `{meetings, talking, trading, stance, guard, guard_near, records, seen}`: the meetings started so far as the tally sees them, the villagers in a started one, whether the player trades with the merchant, the merchant's stance toward the player, the advert the guard holds on the player, the px between the guard's and the player's centres, the records the guard keeps and whether the merchant keeps one of the player's.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene, once the manifests have loaded: the bindings, the prefabs
/// and the square, the data through its staged load, the square spawned,
/// the merchant, its stall, the fountain, the villagers, the guard and the
/// player.
///
/// # Panics
///
/// When the scene's own data fails its load checks or the square does not
/// compile or spawn.
pub fn setup(world: &mut World) {
    crate::story::add_bindings(world);
    insert_prefabs(world);
    insert_room(world);
    load_data(world).unwrap_or_else(|e| panic!("the market's data: {e}"));
    world
        .spawn_room(ROOM, Vec2::ZERO, &(InMarket,))
        .unwrap_or_else(|e| panic!("the market's square: {e}"));
    // A prefab's point is its sprite's top-left: each is placed by its
    // centre less its half size.
    let spawn = |world: &mut World, id: &str, centre: Vec2, half: Vec2| {
        world
            .spawn_prefab(id, centre - half)
            .unwrap_or_else(|e| panic!("the market's `{id}`: {e}"))
    };
    let merchant = spawn(world, "market_merchant", MERCHANT_AT, Vec2::splat(8.0));
    let stall = spawn(world, "market_stall", STALL_AT, Vec2::new(16.0, 8.0));
    let fountain = spawn(world, "market_fountain", FOUNTAIN_AT, Vec2::splat(12.0));
    let villagers = VILLAGERS
        .iter()
        .map(|&at| spawn(world, "market_villager", at, Vec2::splat(6.0)))
        .collect();
    let guard = spawn(world, "market_guard", GUARD_AT, Vec2::splat(8.0));
    let player = spawn(world, "market_player", PLAYER_AT, Vec2::splat(12.0));
    world.insert_resource(MarketScene {
        player,
        merchant,
        stall,
        guard,
        fountain,
        villagers,
    });
    world.insert_resource(MarketTally::default());
}

/// [`TALLY`], once a step in the react phase: each pair in a started
/// meeting that was not at the last pass counts a start.
fn tally(world: &mut World) {
    let Some(scene) = world.get_resource::<MarketScene>() else {
        return;
    };
    let mut standing: Vec<(Entity, Entity)> = scene
        .villagers
        .iter()
        .chain([&scene.merchant, &scene.player])
        .filter_map(|&entity| meeting_of(world, entity))
        .filter(Meeting::started)
        .map(|meeting| (meeting.host(), meeting.user()))
        .collect();
    standing.sort_unstable_by_key(|&(host, user)| (host.id(), user.id()));
    standing.dedup();
    let Some(tally) = world.get_resource_mut::<MarketTally>() else {
        return;
    };
    let new = standing
        .iter()
        .filter(|pair| !tally.standing.contains(pair))
        .count();
    tally.started += new as u32;
    tally.standing = standing;
}

/// The [`MARKET`] probe.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<MarketScene>() else {
        return ScriptValue::Null;
    };
    let trading = meeting_of(world, scene.player)
        .is_some_and(|meeting| meeting.started() && meeting.host() == scene.merchant);
    let talking = scene
        .villagers
        .iter()
        .filter(|&&villager| meeting_of(world, villager).is_some_and(|meeting| meeting.started()))
        .count();
    let guard = reservation_of(world, scene.guard)
        .filter(|held| held.object() == scene.player)
        .map(|held| held.advert().to_owned());
    let guard_near = centre_of(world, scene.guard)
        .zip(centre_of(world, scene.player))
        .map(|(guard, player)| guard.distance(player));
    let seen = describe_agent(world, scene.merchant)
        .records
        .iter()
        .any(|act| act.actor == scene.player);
    json!({
        "meetings": world.get_resource::<MarketTally>().map_or(0, |tally| tally.started),
        "talking": talking,
        "trading": trading,
        "stance": stance(world, scene.merchant, scene.player).name(),
        "guard": guard,
        "guard_near": guard_near,
        "records": describe_agent(world, scene.guard).records.len(),
        "seen": seen,
    })
}

/// The prefabs: the villager, the merchant, the stall, the guard, the
/// fountain, the player and the camera's view. The guard arrives 20 px
/// off its place, the player's centre, as their bodies meet at 16.
fn insert_prefabs(world: &mut World) {
    let ring = |radius: f32, count: u32| {
        (0..count)
            .map(|k| {
                let angle = std::f32::consts::TAU * k as f32 / count as f32;
                json!([angle.cos() * radius, angle.sin() * radius])
            })
            .collect::<Vec<_>>()
    };
    let prefabs = [
        (
            "market_villager",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [150, 220, 160, 255] },
                "scale": [0.375, 0.375],
                "tag": "villager",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [5, 5] }, "offset": [6, 6] },
                    "top_down_mover": { "speed": 70 },
                    "tags": ["market.villager"],
                    "navigator": { "goals": [{ "point": [0, 0] }], "on": false, "arrive": 3 },
                    "mind": { "mind": "market_villager" },
                    "smart_object": { "adverts": [{
                        "id": "chat", "behaviour": "market_chat", "tags": ["advert.chat"],
                        "meet": { "host": "market_host_chat" }
                    }] }
                }
            }),
        ),
        (
            "market_merchant",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [235, 185, 60, 255] },
                "scale": [0.5, 0.5],
                "tag": "merchant",
                "components": {
                    "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [8, 8] }, "offset": [8, 8] },
                    "tags": ["market.merchant"],
                    "relations": { "faction": "merchants" },
                    "perception": { "sight": { "range": 160, "see": { "any": ["team.player"] } } },
                    "interactable": { "verb": "Trade" },
                    "smart_object": { "adverts": [{
                        "id": "trade", "behaviour": "market_trade",
                        "meet": { "host": "market_host_trade", "distance": 24 },
                        "when": { "not": { "stance": { "is": "hostile" } } }
                    }] }
                }
            }),
        ),
        (
            "market_stall",
            json!({
                "sprite": { "asset_id": "red_square", "z_order": 1, "color": [240, 150, 70, 255] },
                "scale": [1.0, 0.5],
                "tag": "stall",
                "components": {
                    "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [16, 8] }, "offset": [16, 8] },
                    "tags": ["market.stall"],
                    "interactable": { "verb": "Take" },
                    "cues": { "interacted": [{ "act": { "name": "theft", "actor": "other" } }] }
                }
            }),
        ),
        (
            "market_guard",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [90, 110, 215, 255] },
                "scale": [0.5, 0.5],
                "tag": "guard",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [7, 7] }, "offset": [8, 8] },
                    "top_down_mover": { "speed": 80 },
                    "tags": ["market.guard"],
                    "navigator": { "goals": [{ "point": [0, 0] }], "on": false, "arrive": 20 },
                    "relations": { "faction": "watch" },
                    "perception": { "sight": { "range": 240, "see": { "any": ["team.player"] } } },
                    "mind": { "mind": "market_guard" }
                }
            }),
        ),
        (
            "market_fountain",
            json!({
                "sprite": { "asset_id": "blue_square", "z_order": 1 },
                "scale": [0.75, 0.75],
                "tag": "fountain",
                "components": {
                    "tags": ["market.fountain"],
                    "smart_object": { "adverts": [{
                        "id": "stroll", "behaviour": "market_stroll", "tags": ["advert.stroll"],
                        "capacity": 8, "spot": ring(30.0, 8)
                    }] }
                }
            }),
        ),
        (
            "market_player",
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.375, 0.375],
                "tag": "player",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [9, 9] }, "offset": [12, 12] },
                    "tags": ["team.player"],
                    "top_down_mover": { "speed": 96 },
                    "action_input": {
                        "move": ["move_left", "move_right", "move_up", "move_down"],
                        "slots": { "interact": INTERACT }
                    },
                    "interactor": { "reach": 32 },
                    "relations": { "faction": "folk" },
                    "smart_object": { "adverts": [{
                        "id": "confront", "behaviour": "market_confront", "tags": ["advert.confront"]
                    }] }
                }
            }),
        ),
        (
            "market_view",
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
            .unwrap_or_else(|e| panic!("the market's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The square: its four walls, each its own shape.
fn insert_room(world: &mut World) {
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    let tileset = Tileset::from_json(
        &json!({ "version": 1, "tiles": [{ "sprite": "blue_square" }] }).to_string(),
    )
    .expect("the market's tileset");
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset(ROOM, tileset);
    let wall = |id: &str, rect: [u32; 4]| json!({ "id": id, "rect": rect, "tile": "blue_square", "layers": ["walls", "wall_art"] });
    let room = json!({
        "version": 1, "cell": [16, 16], "size": [COLUMNS, ROWS], "tileset": ROOM,
        "layers": [
            { "name": "walls", "kind": "collision" },
            { "name": "wall_art", "kind": "render", "z": 0 }
        ],
        "shapes": [
            wall("north", [0, 0, COLUMNS, 1]),
            wall("south", [0, ROWS - 1, COLUMNS, 1]),
            wall("west", [0, 0, 1, ROWS]),
            wall("east", [COLUMNS - 1, 0, 1, ROWS])
        ],
        "objects": [{ "id": "view", "prefab": "market_view", "at": [0, 0] }],
        "places": []
    });
    let room =
        Room::from_json(&room.to_string()).unwrap_or_else(|e| panic!("the market's square: {e:?}"));
    world
        .insert_room(ROOM, room)
        .unwrap_or_else(|e| panic!("the market's square: {e}"));
}

/// The scene's data, inline, in the order it stages: the tags, the
/// factions, the act, the behaviours and the minds. The villagers' mind
/// chooses a `chat` or a `stroll` and leaves the merchant's `trade` to the
/// player; the guard's chooses a `confront` by `witnessed`.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "tags",
            "market",
            json!([
                "team.player",
                "market.villager",
                "market.merchant",
                "market.stall",
                "market.guard",
                "market.fountain",
                "advert.chat",
                "advert.stroll",
                "advert.confront"
            ]),
        ),
        ("factions", "folk", json!({ "rated": true })),
        ("factions", "merchants", json!({})),
        ("factions", "watch", json!({})),
        (
            "acts",
            "theft",
            json!({ "tags": ["act.theft"], "opinion": -30, "forget": 60 }),
        ),
        (
            "behaviours",
            "market_chat",
            json!({ "steps": [{ "go": "spot" }, { "meet": {} }, { "wait": 2 }] }),
        ),
        (
            "behaviours",
            "market_host_chat",
            json!({ "steps": [{ "wait": "rethink" }] }),
        ),
        (
            "behaviours",
            "market_trade",
            json!({ "steps": [{ "go": "spot" }, { "meet": {} }, { "wait": 3 }] }),
        ),
        (
            "behaviours",
            "market_host_trade",
            json!({ "steps": [{ "wait": "rethink" }] }),
        ),
        (
            "behaviours",
            "market_stroll",
            json!({ "steps": [{ "go": "spot" }, { "wait": 3 }] }),
        ),
        (
            "behaviours",
            "market_confront",
            json!({ "steps": [{ "go": "spot" }, { "cue": [{ "say": "Stop, thief!" }] }, { "wait": 3 }] }),
        ),
        (
            "minds",
            "market_villager",
            json!({ "considerations": [
                { "input": "distance", "curve": [[0, 1], [320, 0]], "with": { "any": ["advert.chat"] } },
                { "input": "distance", "curve": [[0, 0.5], [640, 0.3]], "with": { "any": ["advert.stroll"] } }
            ], "search": 320 }),
        ),
        (
            "minds",
            "market_guard",
            json!({ "considerations": [
                { "input": { "witnessed": { "any": ["act.theft"] } }, "with": { "any": ["advert.confront"] } }
            ], "search": 480 }),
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
        "tungsten-market-{}-{:?}",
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
