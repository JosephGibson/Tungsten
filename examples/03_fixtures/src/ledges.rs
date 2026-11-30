//! The `ledges` scene (8.2's first plan: S-6): the platform walker in one
//! sketch, there for its feel. A side view built in code of static bodies,
//! y down: ground from x 0 to 400 with a wall at its left and a 20 px crate
//! on it, a 40 px drop to ground from 400 to 600, an 80 px gap the
//! stalker's leap spans to ground from 680 to 900, and a 200 px gap past
//! its reach to the far ground, raised from 1,100 to 1,300 and 40 px lower
//! from there to a wall at 1,500. The stalker, a walker toward the runner
//! with a hop and a leap, hops the crate, steps down, leaps the narrow gap
//! and stops at the wide one; the pacer, on the far ground where the
//! stalker never comes, a walker heading left with a 64 px drop and no hop,
//! turns at the wide gap's ledge, steps down and turns at the wall; the
//! runner (the arrows, Space to jump) is the player. The scene's prefabs go in the World's registry and
//! its tags through a staged load, as `watch`'s do; `tests/integration/
//! ledges.rs` walks it.
//!
//! Script hooks: the kit's `place` and `tagged`, which a demo drives.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::{Config, Entity, PrefabData, PrefabRegistry, StagedLoad, World};
use tungsten::kit::KitPlugins;

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The ground's tops: the first stretch's, and the three past the drop.
pub const HIGH: f32 = 400.0;
pub const LOW: f32 = 440.0;
/// The edges: the drop, the narrow gap's and the wide gap's, and the far
/// ground's step and wall.
pub const DROP_X: f32 = 400.0;
pub const NARROW: [f32; 2] = [600.0, 680.0];
pub const WIDE: [f32; 2] = [900.0, 1_100.0];
pub const FAR_STEP_X: f32 = 1_300.0;
pub const FAR_WALL_X: f32 = 1_500.0;
/// The crate's middle.
pub const CRATE_X: f32 = 200.0;
/// The walkers' and the runner's starts, their bodies' tops-left.
pub const PACER_AT: Vec2 = Vec2::new(1_260.0, HIGH - 24.0);
pub const STALKER_AT: Vec2 = Vec2::new(60.0, HIGH - 24.0);
pub const RUNNER_AT: Vec2 = Vec2::new(320.0, HIGH - 40.0);

/// The scene's entities, a World resource [`setup`] inserts.
#[derive(Debug, Clone, Copy)]
pub struct LedgesScene {
    pub pacer: Entity,
    pub stalker: Entity,
    pub runner: Entity,
}

/// Runs the `ledges` scene: the root config and both manifests, the kit
/// ([`configure`]), the blocks and the walkers at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — ledges (8.2's first plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins: the kit's set. A test builds the same, then loads
/// the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
}

/// The scene, once the manifests have loaded: the moves and the jump, the
/// prefabs, the tags through their staged load, the blocks, the view and
/// the three characters.
///
/// # Panics
///
/// When the scene's own data fails its load checks or a prefab does not
/// spawn.
pub fn setup(world: &mut World) {
    crate::story::add_bindings(world);
    insert_prefabs(world);
    load_data(world).unwrap_or_else(|e| panic!("the ledges' data: {e}"));
    let spawn = |world: &mut World, id: &str, at: Vec2| {
        world
            .spawn_prefab(id, at)
            .unwrap_or_else(|e| panic!("the ledges' `{id}`: {e}"))
    };
    for (id, at) in blocks() {
        spawn(world, &id, at);
    }
    spawn(world, "ledges_view", Vec2::ZERO);
    let pacer = spawn(world, "ledges_pacer", PACER_AT);
    let stalker = spawn(world, "ledges_stalker", STALKER_AT);
    let runner = spawn(world, "ledges_runner", RUNNER_AT);
    world.insert_resource(LedgesScene {
        pacer,
        stalker,
        runner,
    });
}

/// The static blocks, each its own prefab's ID with its top-left: the
/// two walls, the five grounds and the crate.
fn blocks() -> Vec<(String, Vec2)> {
    block_sizes()
        .into_iter()
        .map(|(id, at, _)| (id, at))
        .collect()
}

/// Each block: its ID, its top-left and its size.
fn block_sizes() -> Vec<(String, Vec2, Vec2)> {
    let ground = |x0: f32, x1: f32, top: f32| (Vec2::new(x0, top), Vec2::new(x1 - x0, 20.0));
    [
        (
            "wall",
            (Vec2::new(-20.0, HIGH - 100.0), Vec2::new(20.0, 120.0)),
        ),
        ("high", ground(0.0, DROP_X, HIGH)),
        ("step", ground(DROP_X, NARROW[0], LOW)),
        ("middle", ground(NARROW[1], WIDE[0], LOW)),
        ("far_high", ground(WIDE[1], FAR_STEP_X, HIGH)),
        ("far_low", ground(FAR_STEP_X, FAR_WALL_X, LOW)),
        (
            "far_wall",
            (Vec2::new(FAR_WALL_X, HIGH - 100.0), Vec2::new(20.0, 160.0)),
        ),
        (
            "crate",
            (Vec2::new(CRATE_X - 10.0, HIGH - 20.0), Vec2::splat(20.0)),
        ),
    ]
    .into_iter()
    .map(|(name, (at, size))| (format!("ledges_{name}"), at, size))
    .collect()
}

/// The prefabs: a static block for each of [`block_sizes`], drawn as a
/// square stretched over it (the crate white), the view's fixed rig, the
/// pacer, the stalker and the runner. Sprites draw from their top-left,
/// so each body's box sits under its sprite by an offset of half its size.
fn insert_prefabs(world: &mut World) {
    let mut prefabs: Vec<(String, Value)> = block_sizes()
        .into_iter()
        .map(|(id, _, size)| {
            let sprite = if id == "ledges_crate" {
                "seams_white"
            } else {
                "blue_square"
            };
            let half = size * 0.5;
            let value = json!({
                "sprite": { "asset_id": sprite, "z_order": 0 },
                "scale": [size.x / 32.0, size.y / 32.0],
                "tag": "block",
                "components": {
                    "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [half.x, half.y] },
                                    "offset": [half.x, half.y] }
                }
            });
            (id, value)
        })
        .collect();
    let walker = |sprite: &str, scale: [f32; 2], tags: &[&str], walker: Value| {
        json!({
            "sprite": { "asset_id": sprite, "z_order": 2 },
            "scale": scale,
            "components": {
                "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [8, 12] }, "offset": [8, 12] },
                "platformer_controller": { "run_speed": 120, "jump_speed": 300, "gravity": 1500 },
                "tags": tags,
                "walker": walker
            }
        })
    };
    prefabs.extend([
        (
            "ledges_view".to_owned(),
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [760, 330] }, "view_height": 860 } }
            }),
        ),
        (
            "ledges_pacer".to_owned(),
            walker(
                "red_square",
                [0.5, 0.75],
                &["ledges.pacer"],
                json!({ "heading": "left", "drop": 64 }),
            ),
        ),
        (
            "ledges_stalker".to_owned(),
            walker(
                "green_circle",
                [0.25, 0.375],
                &["team.enemy", "ledges.stalker"],
                json!({
                    "drop": 64,
                    "hop": { "rise": 500, "clear": 20 },
                    "leap": { "across": 300, "lift": 500, "lock": 0.3 },
                    "toward": { "nearest": { "any": ["team.player"], "range": 800 } }
                }),
            ),
        ),
        (
            "ledges_runner".to_owned(),
            json!({
                "sprite": { "asset_id": "walk_0", "z_order": 3 },
                "scale": [0.3125, 0.625],
                "tag": "runner",
                "components": {
                    "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [10, 20] }, "offset": [10, 20] },
                    "platformer_controller": { "run_speed": 200, "jump_speed": 600, "gravity": 2000 },
                    "action_input": { "move": ["move_left", "move_right"], "slots": { "jump": "jump" } },
                    "tags": ["team.player", "ledges.runner"]
                }
            }),
        ),
    ]);
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab = serde_json::from_value::<PrefabData>(value)
            .unwrap_or_else(|e| panic!("the ledges' prefab `{id}`: {e}"));
        registry.insert(id, prefab);
    }
}

/// The scene's data, inline: its tags.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    vec![(
        "tags",
        "ledges",
        json!([
            "team.player",
            "team.enemy",
            "ledges.pacer",
            "ledges.stalker",
            "ledges.runner"
        ]),
    )]
}

/// Stages `data()` through files in the OS's temp folder and commits it:
/// every kind's load check runs, as a manifest's load runs them.
///
/// # Errors
///
/// A file that does not write, or an entry that fails to stage or check.
pub fn load_data(world: &mut World) -> anyhow::Result<()> {
    let folder = std::env::temp_dir().join(format!(
        "tungsten-ledges-{}-{:?}",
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
