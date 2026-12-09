//! The `barrow` scene (redo 8.7's second plan, §2.12): item generation and
//! monsters in one sketch, there for their feel. The exile wears the
//! Cinderwake Band and an ashwood wand; Space casts its Cinder Volley,
//! linked to `ricochet`, which chains three times with the band's line, and
//! J its `lash`, a main-hand attack. A pack of six fen brutes at fixed
//! levels from 12 to 38 rolls its rarities from `{}` at its first step, a
//! rare one tinted gold and a magic one blue, and each brute's `killed` cue
//! rolls its drop with `roll_item`. The band's `burning_wake`, the scene's
//! Rust, lays a 32 px patch for a second where a chained hit lands.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs go in the World's registry as `sanctum`'s do, and its data (the
//! tags, stats, damage types, curve, item bases, affixes, rarities, unique,
//! monster rarities, support and skills) through a staged load of files in
//! the OS's temp folder, so every kind's load check runs as a manifest's
//! would. Its Rust seeds the World's stream at [`SEED`], spawns the cast,
//! puts the exile's gear on, registers the handler and the hooks, and lays
//! the patch. `tests/integration/barrow.rs` walks it.
//!
//! Script hooks: the action [`KILL`] and the probes [`EXPLAIN_ITEM`],
//! [`MONSTER_RARITY`], [`PATCHES`] and [`EXPLAIN_HIT`], which a demo script
//! drives through `TUNGSTEN_SCRIPT`; the integration tests run its steps
//! headless.

use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::{
    ActionMap, Binding, Config, Entity, KeyCode, PrefabData, PrefabRegistry, StagedLoad, Transform,
    World,
};
use tungsten::kit::build::{
    BuildPlugins, HandlerCall, Hook, ItemExplain, ItemFound, MonsterRarity, add_handler,
    explain_hit, explain_item,
};
use tungsten::kit::{
    GroundItem, Health, Hit, HitRecord, ItemPlace, KitExplain, KitPlugins, KitRng, Level, Lifetime,
    Stats, kill, move_item,
};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The scene's script action and probes.
pub const KILL: &str = "kill";
pub const EXPLAIN_ITEM: &str = "explain_item";
pub const MONSTER_RARITY: &str = "monster_rarity";
pub const PATCHES: &str = "patches";
pub const EXPLAIN_HIT: &str = "explain_hit";

/// The input actions that cast the volley and lash, through the exile's
/// `cast` and `lash` slots: Space and J.
pub const CAST: &str = "jump";
pub const LASH: &str = "barrow_lash";

/// The handler the band's data names.
pub const BURNING_WAKE: &str = "burning_wake";

/// The World's stream at setup, chosen among the first 400 for the demo:
/// its first twelve draws seed the pack's rarities in entity order, brute
/// 2 magic and brute 5 rare, and after the volley's four hits brute 5's
/// kill rolls a rare wand.
pub const SEED: u64 = 308;

/// The exile's centre: brute 0 stands within its lash's reach.
pub const EXILE_AT: Vec2 = Vec2::new(120.0, 240.0);

/// The pack, the volley's first target first: each brute's centre and its
/// fixed level, staggered so each chain takes the next brute east.
pub const PACK: [(Vec2, u32); 6] = [
    (Vec2::new(154.0, 240.0), 12),
    (Vec2::new(220.0, 206.0), 17),
    (Vec2::new(286.0, 248.0), 22),
    (Vec2::new(352.0, 210.0), 28),
    (Vec2::new(418.0, 252.0), 33),
    (Vec2::new(484.0, 214.0), 38),
];

/// The hits and sheets the explain ring keeps.
const HITS: usize = 128;

/// The patch's prefab, `seams_white`'s 32 px square scaled to its radius.
const PATCH: &str = "barrow_patch";
const PATCH_SIDE: f32 = 32.0;

/// The scene's entities, as [`setup`] spawned them.
#[derive(Debug, Clone)]
pub struct BarrowScene {
    pub exile: Entity,
    pub brutes: Vec<Entity>,
}

/// A patch `burning_wake` laid: the brute its chained hit struck, and its
/// centre.
#[derive(Debug, Clone, Copy)]
struct Laid {
    on: Option<usize>,
    at: Vec2,
}

/// Every patch laid so far, in order.
#[derive(Debug, Default)]
struct Patches(Vec<Laid>);

/// The marker on a live patch.
#[derive(Debug, Clone, Copy)]
struct Patch;

/// Runs the scene in its own window: the kit's set and the build's, the
/// handler and hooks ([`configure`]), the data and the cast at startup
/// ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — barrow (redo 8.7's second plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins, explain ring, handler and hooks: the kit's set, the
/// build's after it, `burning_wake` on chain, the `kill` action and the
/// four probes. A test builds the same, then loads the manifest and calls
/// [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_plugins(BuildPlugins::set());
    let world = app.world_mut();
    world.insert_resource(KitExplain::with_capacity(HITS));
    add_handler(world, BURNING_WAKE, Hook::Chain, burning_wake);
    world.add_script_action(
        KILL,
        "Kills brute `{brute}` (an index) as `kit::kill` does, its `killed` cue rolling its drop; a brute gone or dead fails the step.",
        |world, args| {
            let at = index(args, "brute")?.ok_or("args: `brute` must be a whole number")?;
            let brute = living(world, at)?;
            match kill(world, brute) {
                Hit::Killed => Ok(()),
                other => Err(format!("kill: brute {at} took {other:?}")),
            }
        },
    );
    world.add_script_probe(
        EXPLAIN_ITEM,
        "`explain item`: `{uid?}`, the newest drop on the ground when absent, reads `{uid, found, name, base, rarity, level, affixes: [{id, tier, values}], unique: {id, values, handler} or null, lines, listing}`, `found` `ground`, `cell <n>` or `worn <slot>`.",
        |world, args| {
            let uid = match index(args, "uid")? {
                Some(uid) => u32::try_from(uid).map_err(|_| format!("explain_item: no uid {uid}"))?,
                None => last_drop(world).ok_or("explain_item: no drop on the ground")?,
            };
            explain_item(world, uid)
                .map(|why| item_json(&why))
                .ok_or_else(|| format!("explain_item: no item of uid {uid}"))
        },
    );
    world.add_script_probe(
        MONSTER_RARITY,
        "Brute `{brute}`'s rarity: `{brute, level, rarity, affixes: [{id, tier, values}], base_life, life, health}`, `base_life` its curve's `max_health`, `life` the stat with its rarity on.",
        |world, args| {
            let at = index(args, "brute")?.ok_or("args: `brute` must be a whole number")?;
            let brute = living(world, at)?;
            let rarity = world
                .get::<MonsterRarity>(brute)
                .ok_or_else(|| format!("monster_rarity: brute {at} has none"))?;
            let stats = world.get::<Stats>(brute);
            Ok(json!({
                "brute": at,
                "level": world.get::<Level>(brute).map(Level::level),
                "rarity": rarity.rarity(),
                "affixes": rarity.affixes().iter().map(|affix| json!({
                    "id": affix.id(), "tier": affix.tier(), "values": affix.values()
                })).collect::<Vec<_>>(),
                "base_life": stats.and_then(|stats| stats.base(Stats::MAX_HEALTH)),
                "life": stats.and_then(|stats| stats.get(Stats::MAX_HEALTH)),
                "health": world.get::<Health>(brute).map(Health::current),
            }))
        },
    );
    world.add_script_probe(
        PATCHES,
        "The patches `burning_wake` laid: `{laid, live, on, at}`, `on` each one's brute index and `at` its centre, in order.",
        |world, _| {
            let laid = world
                .get_resource::<Patches>()
                .map_or(&[][..], |patches| &patches.0[..]);
            Ok(json!({
                "laid": laid.len(),
                "live": world.query::<(Entity, &Patch)>().count(),
                "on": laid.iter().map(|patch| patch.on).collect::<Vec<_>>(),
                "at": laid.iter().map(|patch| [patch.at.x, patch.at.y]).collect::<Vec<_>>(),
            }))
        },
    );
    world.add_script_probe(
        EXPLAIN_HIT,
        "`explain hit` on a brute: `{brute?, back?}` reads the `back`-th latest hit on brute `brute` (both 0 when absent) as `{amount, parts: [{kind, range, base, origins: [{kind, range, source}]}], listing}`, `range` its sheet's, or null when it took none.",
        |world, args| {
            let back = index(args, "back")?.unwrap_or(0);
            let at = index(args, "brute")?.unwrap_or(0);
            let brute = brute(&scene(world)?, at)?;
            Ok(explain_hit(world, brute, back).map_or(Value::Null, |hit| hit_json(&hit)))
        },
    );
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

fn scene(world: &World) -> Result<BarrowScene, String> {
    world
        .get_resource::<BarrowScene>()
        .cloned()
        .ok_or_else(|| "the barrow is not set up".to_owned())
}

fn brute(scene: &BarrowScene, at: usize) -> Result<Entity, String> {
    scene
        .brutes
        .get(at)
        .copied()
        .ok_or_else(|| format!("no brute {at} of {}", scene.brutes.len()))
}

/// Brute `at`, while it is not despawned.
fn living(world: &World, at: usize) -> Result<Entity, String> {
    let brute = brute(&scene(world)?, at)?;
    if world.is_alive(brute) {
        Ok(brute)
    } else {
        Err(format!("brute {at} is gone"))
    }
}

/// The newest drop still on the ground: the highest uid a ground item
/// holds, as uids only grow. A drop picked up leaves the one before it.
fn last_drop(world: &World) -> Option<u32> {
    world
        .query::<(Entity, &GroundItem)>()
        .map(|(_, ground)| ground.item().uid())
        .max()
}

/// `explain item`'s record as the probe reads it.
fn item_json(why: &ItemExplain) -> Value {
    let found = match &why.found {
        ItemFound::Ground(_) => "ground".to_owned(),
        ItemFound::Held(_, ItemPlace::Cell(cell)) => format!("cell {cell}"),
        ItemFound::Held(_, ItemPlace::Worn(slot)) => format!("worn {slot}"),
        other => format!("{other:?}"),
    };
    json!({
        "uid": why.uid,
        "found": found,
        "name": why.name,
        "base": why.base,
        "rarity": why.rarity,
        "level": why.level,
        "affixes": why.affixes.iter().map(|affix| json!({
            "id": affix.id, "tier": affix.tier, "values": affix.values
        })).collect::<Vec<_>>(),
        "unique": why.unique.as_ref().map(|unique| json!({
            "id": unique.id,
            "values": unique.values,
            "handler": unique.handler.as_ref().map(|(name, _)| name),
        })),
        "lines": why.lines,
        "listing": why.to_string().lines().collect::<Vec<_>>(),
    })
}

/// `explain hit`'s record as the probe reads it: each part with its
/// sheet's range and its origins' sources.
fn hit_json(hit: &HitRecord) -> Value {
    let parts: Vec<Value> = hit
        .parts
        .iter()
        .map(|part| {
            // A delivery's part holds its one type (the kit's listing reads
            // it so); its sheet part has that type and the same history.
            let kind = part.tags.first().map_or("untyped", String::as_str);
            let range = hit
                .sheet
                .as_ref()
                .and_then(|sheet| {
                    sheet
                        .parts
                        .iter()
                        .find(|sheet| sheet.kind == kind && sheet.history == part.history)
                })
                .map(|sheet| sheet.range);
            json!({
                "kind": kind,
                "range": range,
                "base": part.base,
                "origins": part.origins.iter().map(|origin| json!({
                    "kind": origin.kind, "range": origin.range, "source": origin.added
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "amount": hit.amount,
        "parts": parts,
        "listing": hit.to_string().lines().collect::<Vec<_>>(),
    })
}

/// The band's `burning_wake`, on chain: a patch of its `radius` (32 px)
/// for its `seconds` (1) at the chained strike, under the brutes, noted
/// with the brute it struck.
fn burning_wake(world: &mut World, call: &HandlerCall) {
    let param = |name: &str, default: f32| {
        call.params
            .get(name)
            .and_then(Value::as_f64)
            .map_or(default, |value| value as f32)
    };
    let (seconds, radius) = (param("seconds", 1.0), param("radius", 32.0));
    let on = world.get_resource::<BarrowScene>().and_then(|scene| {
        let struck = call.other?;
        scene.brutes.iter().position(|&brute| brute == struck)
    });
    // A prefab's point is its sprite's top-left.
    let patch = match world.spawn_prefab(PATCH, call.at - Vec2::splat(radius)) {
        Ok(patch) => patch,
        Err(e) => {
            log::warn!("burning_wake: `{PATCH}` did not spawn: {e}");
            return;
        }
    };
    if let Some(transform) = world.get_mut::<Transform>(patch) {
        transform.scale = Vec2::splat(2.0 * radius / PATCH_SIDE);
    }
    world.insert(patch, Lifetime::new(seconds));
    world.insert(patch, Patch);
    if !world.has_resource::<Patches>() {
        world.insert_resource(Patches::default());
    }
    world
        .resource_mut::<Patches>()
        .0
        .push(Laid { on, at: call.at });
}

/// The scene, once the manifests have loaded: Space on [`CAST`] and J on
/// [`LASH`], the prefabs, the data through its staged load, the World's
/// stream at [`SEED`], the view, the exile with its band and wand on, and
/// the pack.
///
/// # Panics
///
/// When the scene's own data fails its load checks, a prefab does not spawn
/// or the exile's gear does not go on.
pub fn setup(world: &mut World) {
    add_bindings(world);
    insert_prefabs(world);
    load_data(world).unwrap_or_else(|e| panic!("the barrow's data: {e}"));
    world.insert_resource(KitRng::seeded(SEED));
    // A prefab's point is its sprite's top-left: each is placed by its
    // centre less its half size.
    let spawn = |world: &mut World, id: &str, centre: Vec2, half: f32| {
        world
            .spawn_prefab(id, centre - Vec2::splat(half))
            .unwrap_or_else(|e| panic!("the barrow's `{id}`: {e}"))
    };
    spawn(world, "barrow_view", Vec2::ZERO, 0.0);
    let exile = spawn(world, "barrow_exile", EXILE_AT, 12.0);
    for (from, slot) in [(0, "ring"), (1, "main_hand")] {
        move_item(world, exile, ItemPlace::Cell(from), ItemPlace::worn(slot))
            .unwrap_or_else(|e| panic!("the exile's {slot}: {e:?}"));
    }
    let brutes = PACK
        .iter()
        .map(|&(at, level)| spawn(world, &format!("barrow_brute_{level}"), at, 16.0))
        .collect();
    world.insert_resource(BarrowScene { exile, brutes });
}

/// Space on [`CAST`] and J on [`LASH`], each added once.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    for (action, code) in [(CAST, KeyCode::Space), (LASH, KeyCode::KeyJ)] {
        let binding = Binding::Key { code };
        let mut bindings = map.bindings(action).to_vec();
        if !bindings.contains(&binding) {
            bindings.push(binding);
            map.replace_bindings(action, bindings);
        }
    }
}

/// The prefabs: the exile with the band and the wand in its bag, its ember,
/// a brute at each of the pack's levels, the patch, a ground prefab for
/// each base and the camera's view.
fn insert_prefabs(world: &mut World) {
    let brute = |level: u32| {
        // A pale fen green, a little darker at 38, light enough that a
        // rarity's tint, which multiplies it, reads gold or blue.
        let shade = 232u32.saturating_sub(level.saturating_sub(12) * 3 / 2);
        json!({
            "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [shade * 9 / 10, shade, shade * 4 / 5, 255] },
            "tag": "fen_brute",
            "components": {
                "tags": ["team.enemy", "monster"],
                "level": { "level": level },
                "health": { "max": 40, "despawn_on_death": 0.1 },
                "stats": { "max_health": { "curve": "monster_life" }, "crit_multiplier": 1.5 },
                "monster_rarity": {},
                "hurtbox": { "shape": { "circle": 16 }, "offset": [16, 16] },
                "looks": [
                    { "when": { "all": ["rarity.rare"] }, "look": { "tint": [1.0, 0.7, 0.15, 1.0] } },
                    { "when": { "all": ["rarity.magic"] }, "look": { "tint": [0.35, 0.55, 1.0, 1.0] } }
                ],
                "cues": { "killed": [{ "roll_item": {} }] }
            }
        })
    };
    let ground = |sprite: &str, base: &str| {
        json!({
            "sprite": { "asset_id": sprite, "z_order": 1 },
            "tag": "drop",
            "components": {
                "pickup": { "shape": { "circle": 10 }, "offset": [16, 16], "filter": { "all": ["team.player"] } },
                "ground_item": { "item": base, "offset": [16, -6] }
            }
        })
    };
    let mut prefabs = vec![
        (
            "barrow_exile".to_owned(),
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 3, "color": [170, 120, 235, 255] },
                "scale": [0.75, 0.75],
                "tag": "exile",
                "components": {
                    "tags": ["team.player"],
                    "stats": {
                        "mana": 100,
                        "use_speed": 1,
                        "crit_multiplier": 1.5,
                        "damage": { "base": 0, "lines": [
                            { "modifier": { "pct": 0.1 }, "with": { "all": ["item.wand"] } }
                        ] }
                    },
                    "resist": {},
                    "action_input": {
                        "move": ["move_left", "move_right"],
                        "slots": { "cast": CAST, "lash": LASH }
                    },
                    "abilities": [{ "id": "cinder_volley", "supports": ["ricochet"] }, "lash"],
                    "hitbox": {
                        "shape": { "circle": 24 }, "offset": [12, 12], "damage": 0,
                        "filter": { "all": ["team.enemy"] }, "window": 0.1
                    },
                    "inventory": {
                        "cells": 8,
                        "slots": { "ring": "ring", "main_hand": "main_hand" },
                        "items": [
                            { "base": "iron_band", "unique": "cinderwake_band", "level": 51,
                              "rarity": "unique", "seed": "0x51", "values": [18] },
                            "ashwood_wand"
                        ]
                    }
                }
            }),
        ),
        (
            "barrow_ember".to_owned(),
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 4, "color": [255, 150, 60, 255] },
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
            PATCH.to_owned(),
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 1, "color": [255, 96, 32, 150] },
                "tag": "burning_wake"
            }),
        ),
        (
            "barrow_wand_drop".to_owned(),
            ground("ex05_item_bow", "ashwood_wand"),
        ),
        (
            "barrow_band_drop".to_owned(),
            ground("ex05_item_moonstone", "iron_band"),
        ),
        (
            "barrow_view".to_owned(),
            json!({
                "tag": "view",
                "components": { "camera_rig": { "fixed": { "at": [302, 232] }, "view_height": 300 } }
            }),
        ),
    ];
    prefabs.extend(
        PACK.iter()
            .map(|&(_, level)| (format!("barrow_brute_{level}"), brute(level))),
    );
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let registry = world.resource_mut::<PrefabRegistry>();
    for (id, value) in prefabs {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the barrow's prefab `{id}`: {e}"));
        registry.insert(id, prefab);
    }
}

/// The data, in the kit's kinds: `arpg`'s wand and band with a ground
/// prefab each, its item affixes and the two monster ones, its item and
/// monster rarities (the magic one granting `rarity.magic` for its tint),
/// the Cinderwake Band, `monster_life`, `ricochet`, the volley and the lash.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    let pct = |stat: &str, with: Value| json!({ "stat": stat, "modifier": { "pct": { "value": 0, "times": 0.01 } }, "with": with });
    let tiers = |tiers: &[(u32, u32, [u32; 2])]| -> Value {
        tiers
            .iter()
            .map(|&(level, weight, range)| json!({ "level": level, "weight": weight, "values": [range] }))
            .collect()
    };
    vec![
        (
            "tags",
            "barrow",
            json!([
                "team.player",
                "team.enemy",
                "monster",
                "rarity.magic",
                "rarity.rare",
                "skill.spell",
                "skill.projectile",
                "skill.fire",
                "skill.attack",
                "skill.melee",
                "elemental.fire",
                "elemental.cold",
                "physical",
                "item",
                "item.weapon",
                "item.wand",
                "item.one_hand",
                "item.ring"
            ]),
        ),
        (
            "stats",
            "barrow",
            json!({ "chain": { "min": 0 }, "mana": { "min": 0 }, "use_speed": { "min": 0 } }),
        ),
        (
            "damage_types",
            "barrow",
            json!({ "elemental.fire": {}, "elemental.cold": {}, "physical": {} }),
        ),
        (
            "curves",
            "monster_life",
            json!([[1, 40], [38, 410], [100, 2000]]),
        ),
        (
            "item_bases",
            "ashwood_wand",
            json!({
                "name": "Ashwood Wand", "icon": "ex05_item_bow",
                "tags": ["item", "item.weapon", "item.wand", "item.one_hand"],
                "slot": "main_hand", "price": 40, "ground": "barrow_wand_drop",
                "drop_level": 1, "weight": 100,
                "implicit": [{ "stat": "damage", "modifier": { "pct": 0.08 }, "with": { "all": ["skill.spell"] } }],
                "weapon": { "damage": { "elemental.fire": [3, 7] }, "use_time": 0.8, "crit_chance": 0.07 }
            }),
        ),
        (
            "item_bases",
            "iron_band",
            json!({
                "name": "Iron Band", "icon": "ex05_item_moonstone", "tags": ["item", "item.ring"],
                "slot": "ring", "price": 25, "ground": "barrow_band_drop",
                "drop_level": 1, "weight": 100,
                "implicit": [{ "resist": "elemental.cold", "modifier": { "add": -0.05 } }]
            }),
        ),
        (
            "affixes",
            "searing",
            json!({
                "kind": "prefix", "group": "fire_damage_pct", "name": "Searing",
                "weights": [{ "tag": "item.wand", "weight": 1000 }, { "tag": "item.ring", "weight": 500 }],
                "tiers": tiers(&[(1, 1000, [10, 16]), (20, 600, [17, 24]), (46, 300, [25, 32])]),
                "lines": [pct("damage", json!({ "any": ["elemental.fire"] }))]
            }),
        ),
        (
            "affixes",
            "spellwoven",
            json!({
                "kind": "prefix", "group": "spell_damage_pct", "name": "Spellwoven",
                "weights": [{ "tag": "item.wand", "weight": 1000 }],
                "tiers": tiers(&[(1, 1000, [10, 19]), (24, 600, [20, 29]), (50, 300, [30, 39])]),
                "lines": [pct("damage", json!({ "all": ["skill.spell"] }))]
            }),
        ),
        (
            "affixes",
            "quickened",
            json!({
                "kind": "suffix", "group": "cast_speed_pct", "name": "of Quickening",
                "weights": [{ "tag": "item.wand", "weight": 800 }],
                "tiers": tiers(&[(1, 1000, [5, 9]), (25, 600, [10, 14]), (55, 300, [15, 19])]),
                "lines": [pct("use_speed", json!({ "all": ["skill.spell"] }))]
            }),
        ),
        (
            "affixes",
            "keen",
            json!({
                "kind": "suffix", "group": "crit_chance_pct",
                "weights": [{ "tag": "item.weapon", "weight": 600 }],
                "tiers": tiers(&[(1, 1000, [10, 19]), (30, 600, [20, 29]), (60, 300, [30, 39])]),
                "lines": [{ "stat": "crit_chance", "modifier": { "pct": { "value": 0, "times": 0.01 } }, "local": true }]
            }),
        ),
        (
            "affixes",
            "warded_fire",
            json!({
                "kind": "suffix", "group": "fire_resist", "name": "of Warding",
                "weights": [{ "tag": "item", "weight": 1000 }],
                "tiers": tiers(&[(1, 1000, [6, 11]), (18, 800, [12, 17]), (36, 500, [18, 23])]),
                "lines": [{ "resist": "elemental.fire", "modifier": { "add": { "value": 0, "times": -0.01 } },
                            "text": "+{0}% fire resistance" }]
            }),
        ),
        (
            "affixes",
            "frenzied",
            json!({
                "kind": "prefix", "group": "monster_speed", "name": "Frenzied",
                "weights": [{ "tag": "monster", "weight": 600 }],
                "tiers": tiers(&[(1, 1000, [20, 30]), (45, 600, [31, 40])]),
                "lines": [pct("use_speed", json!({ "any": ["skill.attack", "skill.spell"] }))]
            }),
        ),
        (
            "affixes",
            "frost_laced",
            json!({
                "kind": "suffix", "group": "monster_cold", "name": "of Rime",
                "weights": [{ "tag": "monster", "weight": 400 }],
                "tiers": tiers(&[(1, 1000, [20, 30])]),
                "lines": [{ "extra": { "from": "physical", "to": "elemental.cold", "pct": { "value": 0, "times": 0.01 } } }]
            }),
        ),
        ("rarities", "normal", json!({ "weight": 700 })),
        (
            "rarities",
            "magic",
            json!({ "weight": 250, "counts": [[1, 60], [2, 40]], "prefixes": 1, "suffixes": 1 }),
        ),
        (
            "rarities",
            "rare",
            json!({
                "weight": 45, "counts": [[3, 40], [4, 30], [5, 20], [6, 10]], "prefixes": 3, "suffixes": 3,
                "names": [["Ember", "Gloom", "Ash"], ["Coil", "Brand", "Spire"]]
            }),
        ),
        (
            "rarities",
            "unique",
            json!({ "weight": 5, "unique": true, "fallback": "rare" }),
        ),
        (
            "uniques",
            "cinderwake_band",
            json!({
                "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10,
                "values": [[15, 20]],
                "lines": [
                    { "stat": "chain", "modifier": { "add": 1 }, "with": { "all": ["skill.projectile"] } },
                    { "extra": { "from": "elemental.cold", "to": "elemental.fire", "pct": { "value": 0, "times": 0.01 } } },
                    { "resist": "elemental.cold", "modifier": { "add": 0.1 } }
                ],
                "handler": { "name": BURNING_WAKE, "seconds": 1, "radius": 32 }
            }),
        ),
        ("monster_rarities", "normal", json!({ "weight": 80 })),
        (
            "monster_rarities",
            "magic",
            json!({
                "weight": 12, "counts": [[1, 1]],
                "lines": [{ "stat": "max_health", "modifier": { "mul": 1.5 } }],
                "grant": ["rarity.magic"]
            }),
        ),
        (
            "monster_rarities",
            "rare",
            json!({
                "weight": 8, "counts": [[2, 1]],
                "lines": [{ "stat": "max_health", "modifier": { "mul": 2.5 } }],
                "grant": ["rarity.rare"]
            }),
        ),
        (
            "supports",
            "ricochet",
            json!({ "supports": { "all": ["skill.projectile"] }, "lines": [
                { "stat": "chain", "modifier": { "add": 2 } },
                { "stat": "damage", "modifier": { "mul": 0.85 }, "with": { "all": ["delivery.chained"] } },
                { "stat": "cost", "modifier": { "mul": 1.2 } }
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
                "payload": [{ "volley": { "prefab": "barrow_ember", "speed": 600, "offset": 8, "arc": 20 } }]
            }),
        ),
        (
            "abilities",
            "lash",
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
        "tungsten-barrow-{}-{:?}",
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
