//! The `crypt` scene (redo 8.12, the isometric view's sketch, §2.13):
//! click-to-move on the kit's navigation, walls that cut, pillars that fade,
//! a light's reach and a pack on one of 8.7's skills, there for their feel.
//! The crypt is a room of 03's manifest, 20 × 20 cells of 32 px whose own
//! `orientation` draws it isometric: the scene spawns it and never sets the
//! view. Its floor is a ground layer, its walls, pillars and braziers stand
//! in `walls` at `z` 0 over a collision layer, each wall with its `cut` and
//! each pillar without one, and its ambient is dark. The player, the hooded
//! walker of the `iso` family, stands on the room's `player` place under
//! its own light, faces eight ways from its motion, shows the clip of the
//! screen direction it faces and walks where the left button clicks
//! ([`MOVE_TO`]); the camera follows it. Three walkers tinted red keep to
//! the `pack` place until the player comes within 192 px, then close in and
//! lash it with `barrow`'s `lash`, an 8.7 attack skill, within [`REACH`].
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs go in the World's registry as `barrow`'s do, and its data (the
//! tags, the damage type and the lash, as `barrow`'s data writes it)
//! through a staged load of files in the OS's temp folder, so every kind's
//! load check runs as a manifest's would. `tests/integration/crypt.rs`
//! walks it.
//!
//! Script hooks: the review actions [`WALK`] and [`CIRCLE`], which drive the
//! player as `tungsten render --after` runs them (a script run drops window
//! input), and the probe [`PLAYER`], beside core's `view`. Unlike the other
//! scenes, it finds its config and manifests from the crate's folder, so
//! `tungsten render` runs it from 03's folder as well as from the root;
//! there the engine's default input map stands in for the root's
//! `input.json`, which `App::new` reads from the working folder, and the
//! scene binds [`MOVE_TO`] itself.

use std::f32::consts::FRAC_PI_4;
use std::path::Path;

use glam::{Mat2, Vec2};
use serde_json::{Map, Value, json};
use tungsten::App;
use tungsten::core::assets::room::PlaceShape;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{
    ActionMap, AnimationState, Binding, Config, Entity, InputState, MouseButton, PrefabData,
    PrefabRegistry, Stage, StagedLoad, World, system,
};
use tungsten::kit::{
    Facing, Health, KitExplain, KitPlugins, NavGoal, Navigator, centre_of, cursor_to_world,
    navigate, use_ability,
};

/// The fixtures crate's folder. The scene finds the root's config and
/// manifest and its own manifest from it, as `02_bench`'s boot row finds
/// the root manifest, so it runs from the repository's root, as 03's
/// scenes do, and from 03's folder, where `tungsten render` runs a game.
const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");

/// The room, a `rooms` entry of 03's manifest, and its two places: the
/// player's point and the pack's area.
pub const CRYPT: &str = "crypt";
pub const PLAYER_PLACE: &str = "player";
pub const PACK_PLACE: &str = "pack";

/// Click-to-move's input action, on the left button.
pub const MOVE_TO: &str = "move_to";

/// The review actions and the scene's probe.
pub const WALK: &str = "crypt_walk";
pub const CIRCLE: &str = "crypt_circle";
pub const PLAYER: &str = "player";

/// The pack's skill, `barrow`'s melee attack.
pub const LASH: &str = "lash";

/// How near the player, in ground px, a pack walker lashes: inside its
/// hitbox's 24 px and the player's hurtbox's 10.
pub const REACH: f32 = 30.0;

/// The player's light's reach, in ground px.
pub const LIGHT_RADIUS: f32 = 160.0;

/// How near the player, in ground px, the pack closes in.
pub const PACK_RANGE: f32 = 192.0;

/// The player's health: a pack's lashes take 1 to 2 each.
pub const PLAYER_HEALTH: f32 = 500.0;

/// The screen directions the walker's clips face, `s` toward the viewer.
const FACINGS: [&str; 8] = ["e", "se", "s", "sw", "w", "nw", "n", "ne"];

/// Core's probe of the World's view.
const VIEW_PROBE: &str = "view";

/// The hits the explain ring keeps.
const HITS: usize = 16;

/// The frames a [`CIRCLE`] waits for the player at a corner before the next
/// goes out, so a corner in or past a wall costs 4 s rather than the rest.
const CORNER_FRAMES: u32 = 240;

/// What the room's instance carries.
#[derive(Debug, Clone, Copy)]
pub struct InCrypt;

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone)]
pub struct CryptScene {
    pub player: Entity,
    pub pack: [Entity; 3],
}

/// A [`CIRCLE`] under way: the octagon's corners in ground px, how many of
/// the nine goals (the eight corners, then the first again) went out, and
/// the frames since the last went out with the player not there.
#[derive(Debug, Clone)]
struct Circle {
    corners: [Vec2; 8],
    sent: usize,
    waited: u32,
}

/// Runs the scene in its own window: the kit's set, the scene's systems and
/// hooks ([`configure`]), the room and its walkers at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let here = Path::new(CRATE_DIR);
    let root = here.join("../..");
    let mut config = Config::load(root.join("tungsten.json"))?;
    config.window.title = "Fixtures — crypt (redo 8.12's sketch)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        root.join("assets/manifest.json"),
        here.join("assets/manifest.json"),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins, systems and hooks: the kit's set, click-to-move,
/// the circle's corners and the pack's lash, the explain ring, the review
/// actions and the [`PLAYER`] probe. A test builds the same, then loads the
/// manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(Stage::Update, system("crypt_click", click));
    app.add_system_to(Stage::Update, system("crypt_corners", corners));
    app.add_system_to(Stage::Update, system("crypt_pack", pack));
    let world = app.world_mut();
    world.insert_resource(KitExplain::with_capacity(HITS));
    world.add_script_action(
        WALK,
        "Sends the player to the ground point `{to: [x, y]}` by its navigator, as a click does; a circle under way stops.",
        |world, args| {
            let to = point(args, "to")?.ok_or("args: `to` must be [x, y]")?;
            walk_to(world, to)
        },
    );
    world.add_script_action(
        CIRCLE,
        "Walks the player round a screen octagon of `{radius}` view px (64 when absent) about its point: its eight corners, 22.5° off the screen's headings, as goals in turn, then the first again, so each edge walks one of the eight.",
        |world, args| {
            let radius = match args.get("radius") {
                None | Some(Value::Null) => 64.0,
                Some(value) => value
                    .as_f64()
                    .map(|radius| radius as f32)
                    .filter(|radius| radius.is_finite() && *radius > 0.0)
                    .ok_or("args: `radius` must be a number above 0")?,
            };
            start_circle(world, radius)
        },
    );
    world.add_script_probe(
        PLAYER,
        "The player: `{at: [x, y], facing: [x, y], clip, arrived, health}`, its ground point, its facing's ground direction, its animation, whether its navigator has arrived and its health.",
        |world, _| player_probe(world),
    );
}

/// The point `name` of a hook's arguments, `None` when absent.
fn point(args: &Value, name: &str) -> Result<Option<Vec2>, String> {
    let Some(value) = args.get(name).filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let pair: Option<Vec<f32>> = value
        .as_array()
        .filter(|pair| pair.len() == 2)
        .and_then(|pair| {
            pair.iter()
                .map(|n| n.as_f64().map(|n| n as f32).filter(|n| n.is_finite()))
                .collect()
        });
    pair.map(|pair| Some(Vec2::new(pair[0], pair[1])))
        .ok_or_else(|| format!("args: `{name}` must be [x, y]"))
}

fn scene(world: &World) -> Result<CryptScene, String> {
    world
        .get_resource::<CryptScene>()
        .cloned()
        .ok_or_else(|| "the crypt is not set up".to_owned())
}

/// Sends the player after `to`, a circle under way stopped.
fn walk_to(world: &mut World, to: Vec2) -> Result<(), String> {
    let player = scene(world)?.player;
    world.remove_resource::<Circle>();
    if navigate(world, player, NavGoal::point(to)) {
        Ok(())
    } else {
        Err("the player has no navigator".to_owned())
    }
}

/// The ground direction of each view direction: the inverse of where the
/// view draws the ground's two axes, read through core's `view` probe as a
/// script reads it. The room's data set the view; the scene only reads it.
fn ground_of_view(world: &World) -> Result<Mat2, String> {
    let drawn = |x: f32, y: f32| -> Result<Vec2, String> {
        let read = ScriptHooks::read_probe(world, VIEW_PROBE, &json!({ "at": [x, y] }))?;
        let at = |i: usize| read["view"][i].as_f64().map(|n| n as f32);
        at(0)
            .zip(at(1))
            .map(|(x, y)| Vec2::new(x, y))
            .ok_or_else(|| format!("the `{VIEW_PROBE}` probe read no view point: {read}"))
    };
    let origin = drawn(0.0, 0.0)?;
    let axes = Mat2::from_cols(drawn(1.0, 0.0)? - origin, drawn(0.0, 1.0)? - origin);
    if axes.determinant().abs() < 1e-6 {
        return Err("the view flattens the ground".to_owned());
    }
    Ok(axes.inverse())
}

/// Starts [`CIRCLE`]: the octagon of `radius` view px about the player's
/// point, its first corner 22.5° below the screen's right, the corners
/// going round as the screen's angles grow, and the player sent to it.
fn start_circle(world: &mut World, radius: f32) -> Result<(), String> {
    let player = scene(world)?.player;
    let centre = centre_of(world, player).ok_or("the player has no point")?;
    let to_ground = ground_of_view(world)?;
    let corners = std::array::from_fn(|k| {
        let angle = FRAC_PI_4 * (k as f32 + 0.5);
        centre + to_ground * (Vec2::from_angle(angle) * radius)
    });
    walk_to(world, corners[0])?;
    world.insert_resource(Circle {
        corners,
        sent: 1,
        waited: 0,
    });
    Ok(())
}

/// `crypt_click`: a press of [`MOVE_TO`] sends the player to the ground
/// point under the cursor.
fn click(world: &mut World) {
    let pressed = world
        .get_resource::<InputState>()
        .zip(world.get_resource::<ActionMap>())
        .is_some_and(|(input, map)| map.just_pressed(input, MOVE_TO));
    if let Some(at) = pressed.then(|| cursor_to_world(world)).flatten()
        && let Err(e) = walk_to(world, at)
    {
        log::warn!("crypt_click: {e}");
    }
}

/// `crypt_corners`: once the player arrives at a circle's corner, or has
/// walked toward it for [`CORNER_FRAMES`], the next corner, and after the
/// first again, the circle's end.
fn corners(world: &mut World) {
    let (Some(circle), Some(scene)) = (
        world.get_resource::<Circle>().cloned(),
        world.get_resource::<CryptScene>(),
    ) else {
        return;
    };
    let player = scene.player;
    let arrived = world
        .get::<Navigator>(player)
        .is_some_and(Navigator::arrived);
    if !arrived && circle.waited < CORNER_FRAMES {
        world.resource_mut::<Circle>().waited += 1;
        return;
    }
    if circle.sent > circle.corners.len() {
        world.remove_resource::<Circle>();
        return;
    }
    navigate(
        world,
        player,
        NavGoal::point(circle.corners[circle.sent % circle.corners.len()]),
    );
    let circle = world.resource_mut::<Circle>();
    circle.sent += 1;
    circle.waited = 0;
}

/// `crypt_pack`: each pack walker within [`REACH`] of the player lashes it;
/// the lash's use time holds the next a second.
fn pack(world: &mut World) {
    let Some(scene) = world.get_resource::<CryptScene>().cloned() else {
        return;
    };
    let Some(at) = centre_of(world, scene.player) else {
        return;
    };
    for walker in scene.pack {
        let near = world.is_alive(walker)
            && centre_of(world, walker).is_some_and(|point| point.distance(at) <= REACH);
        if near {
            use_ability(world, walker, LASH);
        }
    }
}

/// The [`PLAYER`] probe's value.
fn player_probe(world: &World) -> Result<Value, String> {
    let player = scene(world)?.player;
    let at = centre_of(world, player).ok_or("the player has no point")?;
    let facing = world
        .get::<Facing>(player)
        .map_or(Vec2::ZERO, Facing::direction);
    Ok(json!({
        "at": [at.x, at.y],
        "facing": [facing.x, facing.y],
        "clip": world.get::<AnimationState>(player).map(|state| state.animation_id.clone()),
        "arrived": world.get::<Navigator>(player).is_some_and(Navigator::arrived),
        "health": world.get::<Health>(player).map(Health::current),
    }))
}

/// The scene, once the manifests have loaded: the left button on
/// [`MOVE_TO`], the prefabs, the data through its staged load, the room,
/// whose spawn sets the view and the dark ambient, the player on its
/// place, and the pack at its area's centre and the two corner cells of
/// its other diagonal.
///
/// # Panics
///
/// When the scene's own data fails its load checks, the room is missing
/// or does not spawn, or a prefab does not spawn.
pub fn setup(world: &mut World) {
    add_bindings(world);
    insert_prefabs(world);
    load_data(world).unwrap_or_else(|e| panic!("the crypt's data: {e}"));
    let room = world
        .spawn_room(CRYPT, Vec2::ZERO, &(InCrypt,))
        .unwrap_or_else(|e| panic!("the crypt's room: {e}"));
    let place = |id: &str| {
        let place = room.place(id);
        place
            .unwrap_or_else(|| panic!("the crypt's room has no `{id}` place"))
            .shape
            .clone()
    };
    let player_at = place(PLAYER_PLACE).anchor();
    let (min, size) = match place(PACK_PLACE) {
        PlaceShape::Rect { min, size } => (min, size),
        other => panic!("the crypt's `{PACK_PLACE}` is an area, not {other:?}"),
    };
    // A walker's anchor is its feet: its spawn point is its ground point.
    let spawn = |world: &mut World, id: &str, at: Vec2| {
        world
            .spawn_prefab(id, at)
            .unwrap_or_else(|e| panic!("the crypt's `{id}`: {e}"))
    };
    let player = spawn(world, "crypt_player", player_at);
    let pack = [(0.5, 0.5), (5.0 / 6.0, 1.0 / 6.0), (1.0 / 6.0, 5.0 / 6.0)]
        .map(|(x, y)| spawn(world, "crypt_walker", min + size * Vec2::new(x, y)));
    world.insert_resource(CryptScene { player, pack });
}

/// The left button on [`MOVE_TO`], added once.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        log::warn!("crypt: the World holds no ActionMap, so `{MOVE_TO}` stays unbound");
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

/// The walker's eight-way set of `clip`, `idle` or `walk`: an animation for
/// each screen direction.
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

/// The prefabs: the player and a pack walker, both the `iso` family's
/// walker on a kinematic body, sorted by depth, facing eight ways from
/// their motion and showing the clip of the screen direction they face.
/// The player carries the view's focus, its light, the camera's follow, a
/// hurtbox and its health, and its navigator holds its place until sent;
/// a walker, tinted red, closes in on the player within [`PACK_RANGE`] and
/// owns the lash, its hitbox the lash's window.
fn insert_prefabs(world: &mut World) {
    let body = json!({ "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [8, 8] } });
    let clips = json!({ "idle": eight("idle"), "move": eight("walk") });
    let prefabs = [
        (
            "crypt_player",
            json!({
                "sprite": { "asset_id": "iso_walker_idle_se_0" },
                "tag": "player",
                "components": {
                    "tags": ["team.player"],
                    "rigid_body": body,
                    "top_down_mover": { "speed": 120 },
                    "navigator": { "goals": [{ "place": format!("{CRYPT}.{PLAYER_PLACE}") }] },
                    "facing": { "from": "motion", "snap": "eight" },
                    "character_animator": clips,
                    "depth_sort": {},
                    "view_focus": {},
                    "light": { "kind": "point", "radius": LIGHT_RADIUS, "color": [1.0, 0.78, 0.5], "intensity": 1.6 },
                    "health": { "max": PLAYER_HEALTH },
                    "hurtbox": { "shape": { "circle": 10 } },
                    "camera_rig": { "follow": {}, "view_height": 400 }
                }
            }),
        ),
        (
            "crypt_walker",
            json!({
                "sprite": { "asset_id": "iso_walker_idle_sw_0", "color": [230, 60, 48, 255] },
                "tag": "walker",
                "components": {
                    "tags": ["team.enemy"],
                    "rigid_body": body,
                    "top_down_mover": { "speed": 84 },
                    "navigator": {
                        "goals": [{ "target": { "nearest": { "any": ["team.player"], "range": PACK_RANGE } } }],
                        "arrive": 20
                    },
                    "facing": { "from": "motion", "snap": "eight" },
                    "character_animator": clips,
                    "depth_sort": {},
                    "abilities": [LASH],
                    "hitbox": {
                        "shape": { "circle": 24 }, "damage": 0,
                        "filter": { "all": ["team.player"] }, "window": 0.1
                    }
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
            .unwrap_or_else(|e| panic!("the crypt's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The scene's data, in the order it stages: the tags, the fire damage
/// type and `barrow`'s lash, as its data writes it.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "tags",
            "crypt",
            json!([
                "team.player",
                "team.enemy",
                "skill.attack",
                "skill.melee",
                "elemental.fire"
            ]),
        ),
        ("damage_types", "crypt", json!({ "elemental.fire": {} })),
        (
            "abilities",
            LASH,
            json!({
                "trigger": { "action": "lash" },
                "tags": ["skill.attack", "skill.melee"],
                "skill": { "bases": {
                    "damage": { "elemental.fire": [1, 2] },
                    "crit_chance": 0.05,
                    "use_time": 1.0,
                    "weapon_share": 1.2
                } },
                "payload": [{ "hitbox": 0.1 }]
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
        "tungsten-crypt-{}-{:?}",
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
