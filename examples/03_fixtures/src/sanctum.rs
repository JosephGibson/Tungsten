//! The `sanctum` scene (redo 8.7's first plan, §2.10): skills, supports
//! and passives in one sketch, there for their feel. The magus stands on
//! the design's §9.1 build: Cinder Volley at level 10 linked to three
//! supports, a melee `strike` linked to a melee-only one, and nine nodes of
//! the `arcana` tree allocated. Space casts the volley at a pack of four
//! chilled training dummies east of it, which never die.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs go in the World's registry as `market`'s do, and its data (the
//! tags, the stats, the damage types, the tree, the supports and the
//! skills) through a staged load of files in the OS's temp folder, so every
//! kind's load check runs as a manifest's would. Its Rust spawns the cast
//! and registers its hooks; the build is all data.
//! `tests/integration/sanctum.rs` walks it.
//!
//! Script hooks: the actions [`ALLOCATE`], [`REFUND`], [`LINK`] and
//! [`UNLINK`] and the probes [`EXPLAIN_STAT`] and [`EXPLAIN_HIT`], which a
//! demo script drives through `TUNGSTEN_SCRIPT`; the integration tests run
//! its steps headless.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::{
    ActionMap, Binding, Config, Entity, KeyCode, PrefabData, PrefabRegistry, StagedLoad, World,
};
use tungsten::kit::build::{BuildPlugins, allocate, explain_hit, explain_stat, refund};
use tungsten::kit::{Abilities, InertReason, KitExplain, KitPlugins};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The scene's script actions and probes.
pub const ALLOCATE: &str = "allocate";
pub const REFUND: &str = "refund";
pub const LINK: &str = "link";
pub const UNLINK: &str = "unlink";
pub const EXPLAIN_STAT: &str = "explain_stat";
pub const EXPLAIN_HIT: &str = "explain_hit";

/// The input action that casts the volley, through the magus's `cast`
/// slot.
pub const CAST: &str = "jump";

/// The magus's centre, the first dummy's, and the gap to each next one.
pub const MAGUS_AT: Vec2 = Vec2::new(160.0, 200.0);
pub const DUMMY_AT: Vec2 = Vec2::new(360.0, 200.0);
pub const DUMMY_GAP: f32 = 60.0;
/// The dummies, the first the volley meets and three behind it for its
/// chains.
pub const DUMMIES: usize = 4;

/// The hits the explain ring keeps.
const HITS: usize = 64;

/// The scene's entities, as [`setup`] spawned them.
#[derive(Debug, Clone)]
pub struct SanctumScene {
    pub magus: Entity,
    pub dummies: Vec<Entity>,
}

/// Runs the scene in its own window: the kit's set and the build's, the
/// hooks ([`configure`]), the data and the cast at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — sanctum (redo 8.7's first plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins, explain ring and hooks: the kit's set, the build's
/// after it, and the four actions and two probes on the magus. A test
/// builds the same, then loads the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_plugins(BuildPlugins::set());
    let world = app.world_mut();
    world.insert_resource(KitExplain::with_capacity(HITS));
    world.add_script_action(
        ALLOCATE,
        "Allocates `{node}` on the magus's tree, as `build::allocate` does; a refusal fails the step.",
        |world, args| {
            let node = text(args, "node")?;
            let magus = scene(world)?.magus;
            allocate(world, magus, &node).map_err(|why| format!("allocate {node}: {why:?}"))
        },
    );
    world.add_script_action(
        REFUND,
        "Refunds `{node}` from the magus's tree, as `build::refund` does; a refusal fails the step.",
        |world, args| {
            let node = text(args, "node")?;
            let magus = scene(world)?.magus;
            refund(world, magus, &node).map_err(|why| format!("refund {node}: {why:?}"))
        },
    );
    world.add_script_action(
        LINK,
        "Links `{support}` to the magus's `{skill}` after its links; a skill it lacks or a support already linked fails the step, and a support the data lacks links inert, `unknown`.",
        |world, args| {
            let (skill, support) = (text(args, "skill")?, text(args, "support")?);
            let abilities = magus_abilities(world)?;
            if !abilities.names().any(|name| name == skill) {
                return Err(format!("link: the magus has no skill `{skill}`"));
            }
            if abilities.links(&skill).any(|linked| linked == support) {
                return Err(format!("link: {support} is already linked to {skill}"));
            }
            abilities.link(&skill, &support);
            Ok(())
        },
    );
    world.add_script_action(
        UNLINK,
        "Unlinks `{support}` from the magus's `{skill}`; one not linked fails the step.",
        |world, args| {
            let (skill, support) = (text(args, "skill")?, text(args, "support")?);
            if magus_abilities(world)?.unlink(&skill, &support) {
                Ok(())
            } else {
                Err(format!("unlink: {support} is not linked to {skill}"))
            }
        },
    );
    world.add_script_probe(
        EXPLAIN_STAT,
        "`explain stat` on the magus: `{stat, skill?, against?}`, `against` a dummy's index, reads `{value, base, supports: [{id, applied, reason}], listing}`, the listing its lines.",
        |world, args| {
            let stat = text(args, "stat")?;
            let skill = args.get("skill").and_then(Value::as_str);
            let against = index(args, "against")?;
            let scene = scene(world)?;
            let against = against.map(|index| dummy(&scene, index)).transpose()?;
            if let Some(skill) = skill
                && !world
                    .get::<Abilities>(scene.magus)
                    .is_some_and(|abilities| abilities.names().any(|name| name == skill))
            {
                return Err(format!("explain_stat: the magus has no skill `{skill}`"));
            }
            let why = explain_stat(world, scene.magus, &stat, skill, against)
                .ok_or_else(|| format!("explain_stat: no `{stat}` to explain"))?;
            let supports: Vec<Value> = why
                .supports
                .iter()
                .map(|support| {
                    json!({
                        "id": support.id,
                        "applied": support.applied,
                        "reason": support.reason.as_ref().map(reason),
                    })
                })
                .collect();
            Ok(json!({
                "value": why.stat.value,
                "base": why.stat.base,
                "supports": supports,
                "listing": why.to_string().lines().collect::<Vec<_>>(),
            }))
        },
    );
    world.add_script_probe(
        EXPLAIN_HIT,
        "`explain hit` on a dummy: `{dummy?, back?}` reads the `back`-th latest hit on dummy `dummy` (both 0 when absent) as `{amount, listing}`, or null when it took none.",
        |world, args| {
            let back = index(args, "back")?.unwrap_or(0);
            let scene = scene(world)?;
            let target = dummy(&scene, index(args, "dummy")?.unwrap_or(0))?;
            Ok(explain_hit(world, target, back).map_or(Value::Null, |hit| {
                json!({
                    "amount": hit.amount,
                    "listing": hit.to_string().lines().collect::<Vec<_>>(),
                })
            }))
        },
    );
}

/// The string `name` of a hook's arguments.
fn text(args: &Value, name: &str) -> Result<String, String> {
    args.get(name)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("args: `{name}` must be a string"))
}

/// The index `name` of a hook's arguments, `None` when absent.
fn index(args: &Value, name: &str) -> Result<Option<usize>, String> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| format!("args: `{name}` must be a whole number")),
    }
}

fn scene(world: &World) -> Result<SanctumScene, String> {
    world
        .get_resource::<SanctumScene>()
        .cloned()
        .ok_or_else(|| "the sanctum is not set up".to_owned())
}

fn dummy(scene: &SanctumScene, index: usize) -> Result<Entity, String> {
    scene
        .dummies
        .get(index)
        .copied()
        .ok_or_else(|| format!("no dummy {index} of {}", scene.dummies.len()))
}

fn magus_abilities(world: &mut World) -> Result<&mut Abilities, String> {
    let magus = scene(world)?.magus;
    world
        .get_mut::<Abilities>(magus)
        .ok_or_else(|| "the magus has no abilities".to_owned())
}

/// An inert support's reason, as its listing line names it.
fn reason(reason: &InertReason) -> String {
    match reason {
        InertReason::Filter(names) => format!("filter, {}", names.join(", ")),
        InertReason::Group(earlier) => format!("group, after {earlier}"),
        InertReason::Unknown => "unknown".to_owned(),
        other => format!("{other:?}"),
    }
}

/// The scene, once the manifests have loaded: Space on [`CAST`], the
/// prefabs, the data through its staged load, the view, the magus and the
/// dummies.
///
/// # Panics
///
/// When the scene's own data fails its load checks or a prefab does not
/// spawn.
pub fn setup(world: &mut World) {
    if let Some(map) = world.get_resource_mut::<ActionMap>() {
        let space = Binding::Key {
            code: KeyCode::Space,
        };
        let mut bindings = map.bindings(CAST).to_vec();
        if !bindings.contains(&space) {
            bindings.push(space);
            map.replace_bindings(CAST, bindings);
        }
    }
    insert_prefabs(world);
    load_data(world).unwrap_or_else(|e| panic!("the sanctum's data: {e}"));
    // A prefab's point is its sprite's top-left: each is placed by its
    // centre less its half size.
    let spawn = |world: &mut World, id: &str, centre: Vec2, half: f32| {
        world
            .spawn_prefab(id, centre - Vec2::splat(half))
            .unwrap_or_else(|e| panic!("the sanctum's `{id}`: {e}"))
    };
    spawn(world, "sanctum_view", Vec2::ZERO, 0.0);
    let magus = spawn(world, "sanctum_magus", MAGUS_AT, 12.0);
    let dummies = (0..DUMMIES)
        .map(|index| {
            let at = DUMMY_AT + Vec2::X * DUMMY_GAP * index as f32;
            spawn(world, "sanctum_dummy", at, 16.0)
        })
        .collect();
    world.insert_resource(SanctumScene { magus, dummies });
}

/// The prefabs: the magus on §9.1's build, its ember, the chilled dummy
/// and the camera's view.
fn insert_prefabs(world: &mut World) {
    let prefabs = [
        (
            "sanctum_magus",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [170, 120, 235, 255] },
                "scale": [0.75, 0.75],
                "tag": "magus",
                "components": {
                    "tags": ["team.player"],
                    "stats": {
                        "mana": 1000,
                        "damage": { "base": 0, "lines": [
                            { "modifier": { "pct": 0.08 }, "with": { "all": ["skill.spell"] } },
                            { "modifier": { "pct": 0.26 }, "with": { "all": ["skill.spell"] } },
                            { "modifier": { "pct": 0.22 }, "with": { "any": ["elemental.fire"] } },
                            { "modifier": { "mul": 1.1 }, "with": { "any": ["elemental.fire"] } }
                        ] },
                        "crit_chance": 0,
                        "crit_multiplier": 1.5,
                        "use_speed": { "base": 1, "lines": [
                            { "modifier": { "pct": 0.11 }, "with": { "all": ["skill.spell"] } }
                        ] }
                    },
                    "action_input": { "move": ["move_left", "move_right"], "slots": { "cast": CAST } },
                    "abilities": [
                        { "id": "cinder_volley", "level": 10, "supports": ["threefold", "ricochet", "rimecraft"] },
                        { "id": "strike", "supports": ["brutal"] }
                    ],
                    "passives": { "tree": "arcana", "allocated": [
                        "root", "spellcraft", "frostcraft", "marksman", "brawler",
                        "cold_snap", "precision", "deadeye", "fletcher"
                    ] }
                }
            }),
        ),
        (
            "sanctum_ember",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 3, "color": [255, 150, 60, 255] },
                "scale": [0.25, 0.25],
                "tag": "ember",
                "components": {
                    "linear_motion": { "velocity": [0, 0] },
                    "hitbox": { "shape": { "circle": 4 }, "offset": [4, 4], "damage": 0, "filter": { "all": ["team.enemy"] } },
                    "projectile": { "range": 480 }
                }
            }),
        ),
        (
            "sanctum_dummy",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [140, 200, 240, 255] },
                "tag": "dummy",
                "components": {
                    "tags": ["team.enemy", "status.chilled"],
                    "health": { "max": 100_000 },
                    "resist": { "elemental.fire": 0.6, "elemental.cold": 0.75 },
                    "hurtbox": { "shape": { "circle": 16 }, "offset": [16, 16] }
                }
            }),
        ),
        (
            "sanctum_view",
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [330, 200] }, "view_height": 300 } }
            }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the sanctum's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The data, in the kit's kinds: §9.1's tree, supports and skills, and a
/// melee-only support, `brutal`, for the strike.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    let spell = |any_or_all: &str, tag: &str, stat: &str, modifier: Value| json!({ "stat": stat, "modifier": modifier, "with": { any_or_all: [tag] } });
    vec![
        (
            "tags",
            "sanctum",
            json!([
                "team.player",
                "team.enemy",
                "skill.spell",
                "skill.projectile",
                "skill.fire",
                "skill.melee",
                "status.chilled",
                "elemental.fire",
                "elemental.cold"
            ]),
        ),
        (
            "stats",
            "sanctum",
            json!({ "mana": { "min": 0 }, "use_speed": { "min": 0 } }),
        ),
        (
            "damage_types",
            "sanctum",
            json!({ "elemental.fire": {}, "elemental.cold": {} }),
        ),
        (
            "passive_trees",
            "arcana",
            json!({ "start": ["root"], "nodes": {
                "root": { "links": ["spellcraft", "marksman", "brawler"] },
                "spellcraft": { "lines": [spell("all", "skill.spell", "damage", json!({ "pct": 0.4 }))] },
                "frostcraft": { "links": ["spellcraft"], "lines": [
                    spell("any", "elemental.cold", "damage", json!({ "pct": 0.2 }))
                ] },
                "cold_snap": { "links": ["frostcraft"], "lines": [
                    { "stat": "damage", "modifier": { "pct": 0.2 }, "against": { "all": ["status.chilled"] } }
                ] },
                "precision": { "links": ["spellcraft"], "lines": [
                    { "stat": "crit_chance", "modifier": { "pct": 0.5 } }
                ] },
                "deadeye": { "links": ["precision"], "lines": [
                    { "stat": "crit_multiplier", "modifier": { "add": 0.4 } }
                ] },
                "marksman": { "lines": [
                    spell("all", "skill.projectile", "damage", json!({ "pct": 0.25 }))
                ] },
                "fletcher": { "links": ["marksman"], "lines": [
                    spell("all", "skill.projectile", "projectile_speed", json!({ "pct": 0.15 }))
                ] },
                "brawler": { "lines": [
                    spell("all", "skill.melee", "damage", json!({ "pct": 0.3 }))
                ] }
            } }),
        ),
        (
            "supports",
            "threefold",
            json!({ "supports": { "all": ["skill.projectile"] }, "group": "volley", "lines": [
                { "stat": "projectile_count", "modifier": { "add": 2 } },
                { "stat": "damage", "modifier": { "mul": 0.8 } },
                { "stat": "cost", "modifier": { "mul": 1.3 } }
            ] }),
        ),
        (
            "supports",
            "ricochet",
            json!({ "supports": { "all": ["skill.projectile"] }, "lines": [
                { "stat": "chain", "modifier": { "add": 2 } },
                spell("all", "delivery.chained", "damage", json!({ "mul": 0.85 })),
                { "stat": "cost", "modifier": { "mul": 1.2 } }
            ] }),
        ),
        (
            "supports",
            "rimecraft",
            json!({ "supports": { "all": ["skill.fire"] }, "lines": [
                { "convert": { "from": "elemental.fire", "to": "elemental.cold", "pct": 0.5 } },
                { "stat": "cost", "modifier": { "mul": 1.1 } }
            ] }),
        ),
        (
            "supports",
            "brutal",
            json!({ "supports": { "all": ["skill.melee"] }, "lines": [
                { "stat": "damage", "modifier": { "mul": 1.25 } }
            ] }),
        ),
        (
            "abilities",
            "cinder_volley",
            json!({
                "trigger": { "action": "cast" },
                "cost": { "stat": "mana", "amount": 1 },
                "target": { "nearest": { "all": ["team.enemy"], "range": 640 } },
                "tags": ["skill.spell", "skill.projectile", "skill.fire"],
                "skill": { "bases": {
                    "damage": { "elemental.fire": [16, 24] },
                    "crit_chance": 0.06,
                    "cost": 12,
                    "use_time": 0.8,
                    "windup": 0.5
                } },
                "payload": [{ "volley": { "prefab": "sanctum_ember", "speed": 600, "offset": 8, "arc": 20 } }]
            }),
        ),
        (
            "abilities",
            "strike",
            json!({ "cooldown": 0.2, "tags": ["skill.melee"], "skill": {}, "payload": [{ "hitbox": 0.1 }] }),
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
        "tungsten-sanctum-{}-{:?}",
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
