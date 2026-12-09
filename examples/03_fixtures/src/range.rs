//! The `range` scene (8.2's third plan: P8-11, P8-12, PA-14 to PA-16): a
//! top-down firing range, there for the weapons' feel. One field built in
//! code from inline JSON, the fixtures' white square tinted for its targets
//! and rounds, under a fixed camera: the player (the root manifest's
//! `walk_0`) in the west (WASD or the arrows to move, the mouse to aim, the left
//! button to fire, [`RELOAD`] (R) to reload), a lane of five dummies 296
//! px east of it that bob and stop 0.06 s when struck, and a pack of twelve
//! still brutes in the south-east for the wand. [`PICK`] (1 to 5) swaps the
//! player's one weapon, its `Abilities` replaced by the weapon's one entry
//! (the kit names an entry by its data ID): the pulse carbine (three-round bursts from a
//! magazine of 24, a manual reload of 1.6 s), the scattergun (eight pellets
//! across 20°), the minigun (its rounds after a spin-up of 0.6 s), the
//! charge bow (a level a hold, three arrows at the top) and the cinder wand
//! (§9.1's volley of the ARPG design, its supports as skill-local lines,
//! its three embers chaining twice through the pack). [`BAND`] (T) toggles
//! the band's `chain` line on the player's sheet, a third chain each. A
//! label over the lane counts the strikes since the last pick or toggle.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs go in the World's registry as `squads`' do, and its data (the
//! tags, the stats, the damage types and the weapons) through a staged
//! load of files in the OS's temp folder, so every kind's load check runs
//! as a manifest's would. `tests/integration/range.rs` walks it.
//!
//! Script hooks: the kit's `place`, and the scene's probe [`RANGE`], which
//! a demo drives.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::save::Value as ScriptValue;
use tungsten::core::text::TextOutline;
use tungsten::core::{
    ActionMap, Binding, Config, DataRef, Entity, EventCursor, EventQueue, InputState, KeyCode,
    MouseButton, PrefabData, PrefabRegistry, Stage, StagedLoad, World, WorldLabel, WorldLabels,
    system,
};
use tungsten::kit::{
    Abilities, KitPlugins, Line, Modifier, Phase, Projectile, SkillLine, Stats, Struck, TagFilter,
    stopped,
};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The scene's probe.
pub const RANGE: &str = "range";
/// The keys' actions: fire (the left button), reload (R), the weapons (1
/// to 5) and the band (T).
pub const FIRE: &str = "range_fire";
pub const RELOAD: &str = "range_reload";
pub const PICK: [&str; 5] = [
    "range_weapon_1",
    "range_weapon_2",
    "range_weapon_3",
    "range_weapon_4",
    "range_weapon_5",
];
pub const BAND: &str = "range_band";
/// The weapons' data IDs, in the keys' order, and their labels.
pub const WEAPONS: [(&str, &str); 5] = [
    ("range_carbine", "pulse carbine"),
    ("range_scattergun", "scattergun"),
    ("range_minigun", "minigun"),
    ("range_bow", "charge bow"),
    ("range_wand", "cinder wand"),
];
/// The wand's entry and the band's line's source.
pub const WAND: &str = "range_wand";
const BAND_SOURCE: &str = "item:band";
/// The player's tag, for the kit's `place`.
pub const PLAYER_TAG: &str = "range.player";

/// The player's start and the point it takes for the wand, its sprite's
/// top-left: its centre is 12 px in on each axis.
pub const PLAYER_AT: [f32; 2] = [148.0, 188.0];
pub const WAND_AT: [f32; 2] = [388.0, 508.0];
/// The lane's dummies' centres, 28 px squares bobbing 6 px, 48 px apart:
/// near enough that the carbine's bloom of a burst's third round still
/// lands on the one it aims at.
pub const LANE: [[f32; 2]; 5] = [
    [456.0, 104.0],
    [456.0, 152.0],
    [456.0, 200.0],
    [456.0, 248.0],
    [456.0, 296.0],
];
/// The pack's columns and rows of centres: twelve brutes 50 px apart, the
/// nearest 240 px east of the wand's spot, as the ARPG design's §9.1 has
/// them.
pub const PACK_X: [f32; 4] = [640.0, 690.0, 740.0, 790.0];
pub const PACK_Y: [f32; 3] = [470.0, 520.0, 570.0];

/// The counter's label: its face, size, place over the lane and colours.
const FONT: &str = "engine_mono";
const LABEL_SIZE: f32 = 14.0;
const LABEL_AT: Vec2 = Vec2::new(456.0, 56.0);
const LABEL_COLOR: [u8; 4] = [255, 232, 160, 255];
const LABEL_OUTLINE: [u8; 4] = [12, 12, 16, 255];

/// The scene's entities and its counter, a World resource [`setup`]
/// inserts.
#[derive(Debug, Clone)]
pub struct RangeScene {
    pub player: Entity,
    pub lane: Vec<Entity>,
    pub pack: Vec<Entity>,
    /// The weapon in hand, an index into [`WEAPONS`].
    pub weapon: usize,
    /// Whether the band's line is on the player's sheet.
    pub band: bool,
    /// The strikes on the lane and the pack since the last pick or toggle,
    /// every one, and the targets they struck, each once.
    pub strikes: u32,
    pub struck: Vec<Entity>,
    /// The rounds in the air at the last pick or toggle, whose strikes
    /// count for neither.
    pub stale: Vec<Entity>,
}

impl RangeScene {
    /// The counter starts over, the rounds in the air now `stale`.
    fn start_over(&mut self, stale: Vec<Entity>) {
        self.strikes = 0;
        self.struck.clear();
        self.stale = stale;
    }
}

/// Runs the `range` scene: the root config and both manifests, the kit
/// ([`configure`]), the field at startup ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = "Fixtures — range (8.2's third plan)".to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(|world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins and systems: the kit's set, the keys, the counter
/// and its label, and the [`RANGE`] probe. A test builds the same, then
/// loads the manifest and calls [`setup`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_system_to(Stage::Update, system("range_keys", keys));
    let mut cursor = EventCursor::<Struck>::new();
    app.add_system_to(
        Phase::Present.stage(),
        Phase::Present.join(system("range_counter", move |world: &mut World| {
            count(world, &mut cursor);
            label(world);
        })),
    );
    let world = app.world_mut();
    world.add_script_probe(
        RANGE,
        "The range: `{weapon, strikes, struck, magazine, hold, band, stopped, rounds}`: the weapon in hand's data ID, the strikes on the lane and the pack since the last pick or toggle and the targets they struck, its charges and the seconds its trigger is held (null without them), the band's line on, the dummies stopped now and the rounds alive.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene, once the manifests have loaded: the bindings, the prefabs,
/// the data through its staged load, the camera, the lane, the pack and the
/// player with the carbine.
///
/// # Panics
///
/// When the scene's own data fails its load checks or a prefab does not
/// spawn.
pub fn setup(world: &mut World) {
    crate::story::add_bindings(world);
    add_bindings(world);
    insert_prefabs(world);
    load_data(world).unwrap_or_else(|e| panic!("the range's data: {e}"));
    let spawn = |world: &mut World, id: &str, at: Vec2| {
        world
            .spawn_prefab(id, at)
            .unwrap_or_else(|e| panic!("the range's `{id}`: {e}"))
    };
    spawn(world, "range_view", Vec2::ZERO);
    let lane = LANE
        .iter()
        .map(|&centre| spawn(world, "range_dummy", Vec2::from(centre) - Vec2::splat(14.0)))
        .collect();
    let mut pack = Vec::new();
    for x in PACK_X {
        for y in PACK_Y {
            pack.push(spawn(
                world,
                "range_brute",
                Vec2::new(x, y) - Vec2::splat(16.0),
            ));
        }
    }
    let player = spawn(world, "range_player", Vec2::from(PLAYER_AT));
    world.insert_resource(RangeScene {
        player,
        lane,
        pack,
        weapon: 0,
        band: false,
        strikes: 0,
        struck: Vec::new(),
        stale: Vec::new(),
    });
}

/// The keys' actions, added to the action map once each.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    let key = |code| Binding::Key { code };
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ];
    let mut wanted = vec![
        (
            FIRE,
            Binding::Mouse {
                button: MouseButton::Left,
            },
        ),
        (RELOAD, key(KeyCode::KeyR)),
        (BAND, key(KeyCode::KeyT)),
    ];
    wanted.extend(
        PICK.iter()
            .zip(digits)
            .map(|(&action, code)| (action, key(code))),
    );
    for (action, binding) in wanted {
        let mut bindings = map.bindings(action).to_vec();
        if !bindings.contains(&binding) {
            bindings.push(binding);
        }
        map.replace_bindings(action, bindings);
    }
}

/// `range_keys`: the weapons and the band.
fn keys(world: &mut World) {
    let pressed = |world: &World, action: &str| {
        world
            .get_resource::<InputState>()
            .zip(world.get_resource::<ActionMap>())
            .is_some_and(|(input, map)| map.just_pressed(input, action))
    };
    for (index, action) in PICK.iter().enumerate() {
        if pressed(world, action) {
            pick(world, index);
        }
    }
    if pressed(world, BAND) {
        toggle_band(world);
    }
}

/// Puts [`WEAPONS`]' `index` in the player's hand, the only ability it
/// holds, the wand with its supports' lines; the weapon in hand stays as it
/// is, its magazine and reload with it. Either way the counter starts over.
pub fn pick(world: &mut World, index: usize) {
    let Some(&(id, _)) = WEAPONS.get(index) else {
        return;
    };
    let stale = rounds(world);
    let Some(scene) = world.get_resource_mut::<RangeScene>() else {
        return;
    };
    scene.start_over(stale);
    if scene.weapon == index {
        return;
    }
    scene.weapon = index;
    let player = scene.player;
    let mut abilities = Abilities::new().with(DataRef::by_id(id));
    if id == WAND {
        add_supports(&mut abilities);
    }
    world.insert(player, abilities);
}

/// The wand's three supports as skill-local lines, §9.1's stand-ins:
/// threefold's two more projectiles, ricochet's two chains and its less
/// damage on a chained hit, and rimecraft's half of fire to cold, each with
/// its cost.
fn add_supports(abilities: &mut Abilities) {
    let stat = |stat: &str, modifier| SkillLine::stat(stat, Line::new(modifier));
    abilities.add_skill_lines(
        WAND,
        "support:threefold",
        [
            stat(Stats::PROJECTILE_COUNT, Modifier::Add(2.0)),
            stat(Stats::DAMAGE, Modifier::Mul(0.8)),
            stat(Stats::COST, Modifier::Mul(1.3)),
        ],
    );
    abilities.add_skill_lines(
        WAND,
        "support:ricochet",
        [
            stat(Stats::CHAIN, Modifier::Add(2.0)),
            SkillLine::stat(
                Stats::DAMAGE,
                Line::new(Modifier::Mul(0.85)).with(TagFilter::new().all(["delivery.chained"])),
            ),
            stat(Stats::COST, Modifier::Mul(1.2)),
        ],
    );
    abilities.add_skill_lines(
        WAND,
        "support:rimecraft",
        [
            SkillLine::convert("elemental.fire", "elemental.cold", 0.5),
            stat(Stats::COST, Modifier::Mul(1.1)),
        ],
    );
}

/// Puts the band's `chain` line on the player's sheet, or takes it off;
/// the counter starts over. A player without a sheet keeps it off.
pub fn toggle_band(world: &mut World) {
    let stale = rounds(world);
    let Some(scene) = world.get_resource::<RangeScene>() else {
        return;
    };
    let (player, on) = (scene.player, !scene.band);
    let Some(stats) = world.get_mut::<Stats>(player) else {
        return;
    };
    if on {
        stats.add_line(
            Stats::CHAIN,
            BAND_SOURCE,
            Line::new(Modifier::Add(1.0)).with(TagFilter::new().all(["skill.projectile"])),
        );
    } else {
        stats.remove_modifiers(BAND_SOURCE);
    }
    let scene = world.resource_mut::<RangeScene>();
    scene.band = on;
    scene.start_over(stale);
}

/// The rounds in the air.
fn rounds(world: &World) -> Vec<Entity> {
    world
        .query::<(Entity, &Projectile)>()
        .map(|(round, _)| round)
        .collect()
}

/// Counts the frame's strikes on the lane and the pack, every one, and the
/// targets they struck, each once; a stale round's count for neither.
fn count(world: &mut World, cursor: &mut EventCursor<Struck>) {
    let Some(queue) = world.get_resource::<EventQueue<Struck>>() else {
        return;
    };
    let hits: Vec<(Entity, Entity)> = cursor
        .read(queue)
        .map(|hit| (hit.entity, hit.target))
        .collect();
    let Some(scene) = world.get_resource_mut::<RangeScene>() else {
        return;
    };
    for (round, target) in hits {
        if scene.stale.contains(&round)
            || (!scene.lane.contains(&target) && !scene.pack.contains(&target))
        {
            continue;
        }
        scene.strikes += 1;
        if !scene.struck.contains(&target) {
            scene.struck.push(target);
        }
    }
}

/// The counter's label over the lane: the weapon, its strikes, and the
/// carbine's magazine.
fn label(world: &mut World) {
    let Some(scene) = world.get_resource::<RangeScene>() else {
        return;
    };
    if !world.has_resource::<WorldLabels>() {
        return;
    }
    let (id, name) = WEAPONS[scene.weapon];
    let mut text = format!("{name}  strikes {}", scene.strikes);
    if let Some(charges) = world
        .get::<Abilities>(scene.player)
        .and_then(|abilities| abilities.charges(id))
    {
        let _ = write!(text, "  magazine {charges}");
    }
    if scene.band {
        text.push_str("  band");
    }
    let label = WorldLabel::new(text, LABEL_AT, FONT.to_owned(), LABEL_SIZE)
        .with_pivot(Vec2::new(0.5, 0.5))
        .with_color(LABEL_COLOR)
        .with_outline(TextOutline::new(LABEL_OUTLINE, 1.0));
    world.resource_mut::<WorldLabels>().push(label);
}

/// The [`RANGE`] probe.
fn probe(world: &World) -> ScriptValue {
    let Some(scene) = world.get_resource::<RangeScene>() else {
        return ScriptValue::Null;
    };
    let id = WEAPONS[scene.weapon].0;
    let abilities = world.get::<Abilities>(scene.player);
    json!({
        "weapon": id,
        "strikes": scene.strikes,
        "struck": scene.struck.len(),
        "magazine": abilities.and_then(|abilities| abilities.charges(id)),
        "hold": abilities.and_then(|abilities| abilities.held_for(id)),
        "band": scene.band,
        "stopped": scene.lane.iter().filter(|&&dummy| stopped(world, dummy)).count(),
        "rounds": world.query::<&Projectile>().count(),
    })
}

/// The prefabs: the player, the dummies, the brutes, the rounds and the
/// camera's view.
fn insert_prefabs(world: &mut World) {
    let round = |tag: &str, tint: [u8; 4], scale: f32, radius: f32, damage: f32, range: f32| {
        let half = 16.0 * scale;
        json!({
            "sprite": { "asset_id": "seams_white", "z_order": 4, "color": tint },
            "scale": [scale, scale],
            "tag": tag,
            "components": {
                "linear_motion": { "velocity": [0, 0] },
                "hitbox": { "shape": { "circle": radius }, "offset": [half, half], "damage": damage,
                            "filter": { "any": ["team.enemy", "range.dummy"] } },
                "projectile": { "range": range }
            }
        })
    };
    let prefabs = [
        (
            "range_player",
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
                        "slots": { "fire": FIRE, "reload": RELOAD }
                    },
                    "aim": { "from": "cursor", "offset": [12, 12] },
                    // Nothing refills mana: a pool for about 4,800 of the
                    // wand's casts at 20.6 each.
                    "stats": { "mana": 100_000 },
                    "abilities": [WEAPONS[0].0]
                }
            }),
        ),
        (
            "range_dummy",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [235, 200, 120, 255] },
                "scale": [0.875, 0.875],
                "tag": "dummy",
                "components": {
                    "tags": ["range.dummy"],
                    "hurtbox": { "shape": { "circle": 14 }, "offset": [14, 14] },
                    "health": { "max": 1_000_000 },
                    "oscillator": { "position": { "amplitude": [0, 6], "period": 0.8 } },
                    "cues": { "damaged": [{ "hit_stop": 0.06 }] }
                }
            }),
        ),
        (
            "range_brute",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 2, "color": [200, 90, 80, 255] },
                "tag": "brute",
                "components": {
                    "tags": ["team.enemy"],
                    "hurtbox": { "shape": { "circle": 16 }, "offset": [16, 16] },
                    "health": { "max": 100_000 }
                }
            }),
        ),
        (
            "range_round",
            round("round", [255, 230, 120, 255], 0.1875, 3.0, 1.0, 700.0),
        ),
        (
            "range_pellet",
            round("pellet", [255, 200, 150, 255], 0.125, 2.0, 1.0, 600.0),
        ),
        (
            "range_arrow",
            round("arrow", [200, 240, 255, 255], 0.25, 3.0, 2.0, 900.0),
        ),
        (
            "range_ember",
            json!({
                "sprite": { "asset_id": "seams_white", "z_order": 4, "color": [255, 140, 60, 255] },
                "scale": [0.25, 0.25],
                "tag": "ember",
                "components": {
                    "linear_motion": { "velocity": [0, 0] },
                    "hitbox": { "shape": { "circle": 4 }, "offset": [4, 4], "damage": 0,
                                "filter": { "all": ["team.enemy"] } },
                    "projectile": { "range": 480 }
                }
            }),
        ),
        (
            "range_view",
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
            .unwrap_or_else(|e| panic!("the range's prefab `{id}`: {e}"));
        registry.insert(id.to_owned(), prefab);
    }
}

/// The scene's data, inline, in the order it stages: the tags, the stats,
/// the damage types and the weapons, copied from the kit recipes' fixtures
/// with the range's rounds.
fn data() -> Vec<(&'static str, &'static str, Value)> {
    let aimed = json!({ "aim": {} });
    vec![
        (
            "tags",
            "range",
            json!([
                "team.player",
                "team.enemy",
                PLAYER_TAG,
                "range.dummy",
                "skill.spell",
                "skill.projectile",
                "skill.fire",
                "elemental.fire",
                "elemental.cold"
            ]),
        ),
        ("stats", "range", json!({ "mana": { "min": 0 } })),
        (
            "damage_types",
            "range",
            json!({ "elemental.fire": {}, "elemental.cold": {} }),
        ),
        (
            "abilities",
            WEAPONS[0].0,
            json!({
                "trigger": { "held": "fire" }, "cooldown": 0.3, "target": aimed,
                "charges": { "max": 24, "refill": 1.6, "all": true, "reload": "reload" },
                "payload": [{ "volley": { "prefab": "range_round", "speed": 900, "offset": 10 } }, { "impulse": -40 }],
                "weapon": { "bloom": { "add": 1.5, "max": 9, "recover": 12 }, "burst": { "count": 3, "interval": 0.08 } }
            }),
        ),
        (
            "abilities",
            WEAPONS[1].0,
            json!({
                "trigger": { "action": "fire" }, "cooldown": 0.6, "target": aimed,
                "payload": [{ "volley": { "prefab": "range_pellet", "speed": 700, "offset": 12, "count": 8, "arc": 20, "spread": 4 } },
                            { "impulse": -120 }]
            }),
        ),
        (
            "abilities",
            WEAPONS[2].0,
            json!({
                "trigger": { "held": "fire" }, "cooldown": 0.05, "target": aimed,
                "payload": [{ "volley": { "prefab": "range_round", "speed": 1000, "offset": 14, "spread": 3 } }],
                "weapon": { "spin_up": 0.6 }
            }),
        ),
        (
            "abilities",
            WEAPONS[3].0,
            json!({
                "trigger": { "held": "fire" }, "target": aimed,
                "weapon": { "charge": [
                    { "after": 0.2, "payload": [{ "volley": { "prefab": "range_arrow", "speed": 300, "offset": 8 } }] },
                    { "after": 0.6, "payload": [{ "volley": { "prefab": "range_arrow", "speed": 500, "offset": 8 } }] },
                    { "after": 1.2, "payload": [{ "volley": { "prefab": "range_arrow", "speed": 700, "offset": 8, "count": 3, "arc": 12 } }] }
                ] }
            }),
        ),
        (
            "abilities",
            WAND,
            json!({
                "trigger": { "action": "fire" },
                "cost": { "stat": "mana", "amount": 1 },
                "target": { "nearest": { "all": ["team.enemy"], "range": 640 } },
                "tags": ["skill.spell", "skill.projectile", "skill.fire"],
                "skill": { "bases": { "damage": { "elemental.fire": [16, 24] }, "crit_chance": 0.06, "cost": 12 } },
                "payload": [{ "volley": { "prefab": "range_ember", "speed": 600, "offset": 8, "arc": 20 } }]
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
        "tungsten-range-{}-{:?}",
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
