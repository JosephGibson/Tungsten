//! `loot`: a boss's drop (redo 8.7's second plan, the design's §13
//! `arpg.boss_drop`), an operation row. Its data, generated at start to
//! the design's §11: 48 item bases, 24 of them weapons with blocks, over 11
//! slots; 90 affixes, 45 prefixes and 45 suffixes of 4 to 6 tiers, 440
//! tier entries; 30 uniques with no handler; 20 monster affixes; four item
//! and four monster rarities. Each frame `loot_roll`, in `pre_update`,
//! despawns the last frame's monsters and spawns `monsters` with a bare
//! `monster_rarity` at `level`, which roll at their first step, then rolls
//! `drops` items at `level` through `roll_item` and discards them. Judged
//! on `loot_roll` and `monster_rarity_apply`. The kit's tags, stats,
//! effects and items plugins and the build's set run in the app's own
//! schedule with their phases; no `KitPlugins::set()`.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::App;
use tungsten::core::{
    CameraState, DataRegistry, Entity, PluginSet, Position, Stage, World, system,
};
use tungsten::kit::build::{
    BuildPlugins, ItemRoll, MonsterRarity, MonsterRarityEntry, Rarity, Unique, roll_item,
};
use tungsten::kit::{
    Affix, Effects, EffectsPlugin, ItemBase, ItemsPlugin, KitRng, Level, Stats, StatsPlugin, Tags,
    TagsPlugin,
};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen;
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "loot",
    workload_version: 1,
    warmup: 60,
    gpu_timing: false,
    knobs: KNOBS,
    presets: PRESETS,
    row,
    validate: knobs::no_cross_checks,
    derived,
    engine_config: knobs::keep_engine_config,
    configure,
};

const KNOBS: &[Knob] = &[
    Knob::int("drops", 40, 1, 10_000)
        .scaled()
        .note("Items rolled a frame through `roll_item` and discarded"),
    Knob::int("monsters", 9, 0, 1_000)
        .scaled()
        .note("Monsters spawned a frame with a bare `monster_rarity`, the last frame's despawned"),
    Knob::int("level", 80, 1, 100).note("The items' and the monsters' level"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("drops", Value::Int(4)), ("monsters", Value::Int(1))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// `loot_roll`'s name, which its owned metrics read.
pub(crate) const LOOT_ROLL: &str = "loot_roll";
/// The monsters' tag and the tags their rarities grant.
const MONSTER: &str = "monster";
const RARE: &str = "rarity.rare";
const UNIQUE: &str = "rarity.unique";
/// The weapons' twelve kinds, two bases each.
const WEAPONS: [&str; 12] = [
    "sword", "axe", "mace", "dagger", "claw", "wand", "sceptre", "staff", "bow", "spear", "flail",
    "glaive",
];
/// The armour's and jewellery's bases: a slot, its class and its count.
const WORN: [(&str, &str, u32); 10] = [
    ("off_hand", "item.armour", 3),
    ("head", "item.armour", 3),
    ("body", "item.armour", 3),
    ("hands", "item.armour", 3),
    ("feet", "item.armour", 3),
    ("belt", "item.armour", 2),
    ("quiver", "item.armour", 1),
    ("amulet", "item.jewellery", 2),
    ("ring", "item.jewellery", 2),
    ("charm", "item.jewellery", 2),
];
/// The classes an item affix weighs on, in turn.
const CLASSES: [&str; 4] = ["item", "item.weapon", "item.armour", "item.jewellery"];
/// The stats an item affix's line raises, in turn.
const ITEM_STATS: [&str; 6] = [
    Stats::DAMAGE,
    Stats::CRIT_CHANCE,
    Stats::MAX_HEALTH,
    Stats::MOVE_SPEED,
    Stats::AREA,
    Stats::PROJECTILE_SPEED,
];
/// The stats a monster affix's line raises, in turn.
const MONSTER_STATS: [&str; 4] = [
    Stats::MAX_HEALTH,
    Stats::MOVE_SPEED,
    Stats::DAMAGE,
    Stats::DAMAGE_TAKEN,
];
const ITEM_AFFIXES: usize = 90;
const MONSTER_AFFIXES: usize = 20;
const UNIQUES: usize = 30;
/// A tier's weight by its index: each tier 0.7 of the last's.
const TIER_WEIGHTS: [u32; 6] = [1000, 700, 490, 343, 240, 168];
/// The monsters' grid: its spacing and a marker's half size.
const SPACING: f32 = 40.0;
const HALF: f32 = 8.0;

fn row(_cfg: &BenchConfig) -> &'static str {
    "loot"
}

/// Item affix `index`'s tiers: 4, 5 or 6 in a cycle of nine, 30 affixes of
/// 4, 40 of 5 and 20 of 6, 440 in all.
fn tiers_of(index: usize) -> usize {
    match index % 9 {
        0..=2 => 4,
        3..=6 => 5,
        _ => 6,
    }
}

/// Every item base's ID, the weapons' first: `<kind>_<n>`.
fn base_ids() -> Vec<String> {
    let weapons = WEAPONS
        .iter()
        .flat_map(|kind| (0..2).map(move |n| format!("{kind}_{n}")));
    let worn = WORN
        .iter()
        .flat_map(|&(slot, _, count)| (0..count).map(move |n| format!("{slot}_{n}")));
    weapons.chain(worn).collect()
}

fn derived(_cfg: &BenchConfig) -> Json {
    json!({
        "bases": base_ids().len(),
        "weapons": WEAPONS.len() * 2,
        "slots": 1 + WORN.len(),
        "affixes": ITEM_AFFIXES,
        "tier_entries": (0..ITEM_AFFIXES).map(tiers_of).sum::<usize>(),
        "uniques": UNIQUES,
        "monster_affixes": MONSTER_AFFIXES,
    })
}

/// The `bench:` counters of the frame that just ended: the items rolled,
/// their affixes and uniques, the rolls that came back with none, and the
/// monsters standing rolled.
#[derive(Debug, Default)]
pub(crate) struct LootCounts {
    pub(crate) rolls: u64,
    pub(crate) affixes: u64,
    pub(crate) uniques: u64,
    pub(crate) refused: u64,
}

impl FrameCounters for LootCounts {
    fn write(&self, world: &World, line: &mut String) {
        let _ = write!(
            line,
            " rolls={} affixes={} uniques={} monsters={} refused={}",
            self.rolls,
            self.affixes,
            self.uniques,
            rolled_monsters(world),
            self.refused
        );
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// The monsters whose rarity has rolled.
pub(crate) fn rolled_monsters(world: &World) -> u64 {
    world
        .query::<&MonsterRarity>()
        .filter(|rarity| rarity.is_rolled())
        .count() as u64
}

/// The item bases: each weapon kind's two with a block of `physical`
/// damage, the second from level 31; the armour and jewellery by slot. Each
/// holds one implicit line.
fn insert_bases(data: &mut DataRegistry) {
    for (k, kind) in WEAPONS.iter().enumerate() {
        for n in 0..2_u32 {
            let k = k as u32;
            let base: ItemBase = serde_json::from_value(json!({
                "name": format!("{kind} {n}"),
                "icon": kind,
                "tags": ["item", "item.weapon", format!("item.{kind}")],
                "slot": "main_hand",
                "drop_level": 1 + 30 * n,
                "weight": 100,
                "implicit": [{ "stat": Stats::DAMAGE, "modifier": { "pct": 0.04 * f64::from(n + 1) } }],
                "weapon": {
                    "damage": { "physical": [2 + 4 * n + k, 6 + 8 * n + 2 * k] },
                    "use_time": 0.6 + 0.05 * f64::from(k),
                    "crit_chance": 0.05 + 0.01 * f64::from(n)
                }
            }))
            .expect("a weapon base");
            data.insert(format!("{kind}_{n}"), base);
        }
    }
    for &(slot, class, count) in &WORN {
        for n in 0..count {
            let base: ItemBase = serde_json::from_value(json!({
                "name": format!("{slot} {n}"),
                "icon": slot,
                "tags": ["item", class, format!("item.{slot}")],
                "slot": slot,
                "drop_level": 1 + 20 * n,
                "weight": 100,
                "implicit": [{ "stat": Stats::MAX_HEALTH, "modifier": { "add": 10 + 5 * n } }]
            }))
            .expect("a worn base");
            data.insert(format!("{slot}_{n}"), base);
        }
    }
}

/// An affix of `tiers` tiers from level 1 to at most 67, its weight on
/// `tag`, one line raising `stat` by its value in percent.
fn affix(kind: &str, group: &str, tag: &str, weight: u32, tiers: usize, stat: &str) -> Affix {
    let tiers: Vec<Json> = (0..tiers)
        .map(|t| {
            json!({
                "level": 1 + t * 80 / tiers,
                "weight": TIER_WEIGHTS[t],
                "values": [[5 + 10 * t, 14 + 10 * t]]
            })
        })
        .collect();
    serde_json::from_value(json!({
        "kind": kind,
        "group": group,
        "weights": [{ "tag": tag, "weight": weight }],
        "tiers": tiers,
        "lines": [{ "stat": stat, "modifier": { "pct": { "value": 0, "times": 0.01 } } }]
    }))
    .expect("an affix")
}

/// The 90 item affixes, `loot_<i>`, prefixes then suffixes, each weighing
/// on a class in turn, and the 20 monster affixes, `monster_<j>`, on the
/// monsters' tag with three tiers.
fn insert_affixes(data: &mut DataRegistry) {
    for i in 0..ITEM_AFFIXES {
        let kind = if i < ITEM_AFFIXES / 2 {
            "prefix"
        } else {
            "suffix"
        };
        let weight = 1000 - (i as u32 % 5) * 100;
        let id = format!("loot_{i}");
        let stat = ITEM_STATS[i % ITEM_STATS.len()];
        let made = affix(
            kind,
            &id,
            CLASSES[i % CLASSES.len()],
            weight,
            tiers_of(i),
            stat,
        );
        data.insert(id, made);
    }
    for j in 0..MONSTER_AFFIXES {
        let kind = if j < MONSTER_AFFIXES / 2 {
            "prefix"
        } else {
            "suffix"
        };
        let id = format!("monster_{j}");
        let stat = MONSTER_STATS[j % MONSTER_STATS.len()];
        let made = affix(kind, &id, MONSTER, 1000, 3, stat);
        data.insert(id, made);
    }
}

/// The 30 uniques, on 30 of the 48 bases, from levels 1 to 64, with no
/// handler.
fn insert_uniques(data: &mut DataRegistry) {
    let bases = base_ids();
    for u in 0..UNIQUES {
        let unique: Unique = serde_json::from_value(json!({
            "base": bases[u * bases.len() / UNIQUES],
            "name": format!("Relic {u}"),
            "level": 1 + (u * 7) % 64,
            "weight": 10,
            "values": [[10, 20]],
            "lines": [
                { "stat": ITEM_STATS[u % ITEM_STATS.len()], "modifier": { "pct": { "value": 0, "times": 0.01 } } },
                { "stat": Stats::MAX_HEALTH, "modifier": { "add": 25 } }
            ]
        }))
        .expect("a unique");
        data.insert(format!("relic_{u}"), unique);
    }
}

/// The item rarities as a boss's drop weighs them: normal 100, magic 400
/// (1 or 2 affixes, a prefix and a suffix at most), rare 450 (3 to 6, three
/// of each at most, named from two word lists) and unique 50, falling back
/// to rare; the monster rarities: normal 80, magic 12 (1 affix), rare 7 (2)
/// and unique 1 (3), each but normal with a life line, rare and unique a
/// tag.
fn insert_rarities(data: &mut DataRegistry) {
    let rarities = [
        ("normal", json!({ "weight": 100 })),
        (
            "magic",
            json!({ "weight": 400, "counts": [[1, 60], [2, 40]], "prefixes": 1, "suffixes": 1 }),
        ),
        (
            "rare",
            json!({ "weight": 450, "counts": [[3, 40], [4, 30], [5, 20], [6, 10]],
                "prefixes": 3, "suffixes": 3,
                "names": [["Grim", "Storm", "Bone", "Ash"], ["Bane", "Song", "Grip", "Brand"]] }),
        ),
        (
            "unique",
            json!({ "weight": 50, "unique": true, "fallback": "rare" }),
        ),
    ];
    for (id, value) in rarities {
        let rarity: Rarity = serde_json::from_value(value).expect("a rarity");
        data.insert(id, rarity);
    }
    let life = |mul: f64| json!([{ "stat": Stats::MAX_HEALTH, "modifier": { "mul": mul } }]);
    let monsters = [
        ("normal", json!({ "weight": 80 })),
        (
            "magic",
            json!({ "weight": 12, "counts": [[1, 1]], "lines": life(1.5) }),
        ),
        (
            "rare",
            json!({ "weight": 7, "counts": [[2, 1]], "lines": life(2.5), "grant": [RARE] }),
        ),
        (
            "unique",
            json!({ "weight": 1, "counts": [[3, 1]], "lines": life(4.0), "grant": [UNIQUE] }),
        ),
    ];
    for (id, value) in monsters {
        let entry: MonsterRarityEntry = serde_json::from_value(value).expect("a monster rarity");
        data.insert(id, entry);
    }
}

/// The monsters' grid: sixteen columns to nine rows.
fn grid(monsters: i64) -> (i64, i64) {
    let columns = ((monsters as f64 * 16.0 / 9.0).sqrt().ceil() as i64).max(1);
    (columns, (monsters + columns - 1) / columns)
}

/// [`LOOT_ROLL`]'s state: the roll, the counts and the monsters standing.
struct Loot {
    roll: ItemRoll,
    drops: i64,
    level: u32,
    places: Vec<Vec2>,
    standing: Vec<Entity>,
}

impl Loot {
    fn new(cfg: &BenchConfig) -> Self {
        let monsters = cfg.int("monsters");
        let (columns, rows) = grid(monsters);
        let spacing = SPACING
            .min(VIEWPORT.x / columns as f32)
            .min(VIEWPORT.y / rows as f32);
        let left = VIEWPORT.x * 0.5 - (columns - 1) as f32 * spacing * 0.5;
        let top = VIEWPORT.y * 0.5 - (rows - 1) as f32 * spacing * 0.5;
        let level = cfg.int("level") as u32;
        Self {
            roll: ItemRoll::new(level),
            drops: cfg.int("drops"),
            level,
            places: (0..monsters)
                .map(|index| {
                    Vec2::new(
                        left + (index % columns) as f32 * spacing,
                        top + (index / columns) as f32 * spacing,
                    )
                })
                .collect(),
            standing: Vec::with_capacity(monsters as usize),
        }
    }

    /// The last frame's monsters despawned and this frame's spawned, then
    /// the drops rolled and discarded, counted.
    fn run(&mut self, world: &mut World) {
        for monster in self.standing.drain(..) {
            world.despawn(monster);
        }
        for &at in &self.places {
            self.standing.push(world.spawn_with((
                Position(at),
                Tags::new([MONSTER]),
                Level::fixed(self.level),
                Stats::new(),
                Effects::new(),
                MonsterRarity::default(),
                ViewSprite {
                    half: Vec2::splat(HALF),
                    color: [220, 150, 90, 255],
                    texture: ViewTexture::Rect,
                },
            )));
        }
        let mut counts = LootCounts::default();
        for _ in 0..self.drops {
            match roll_item(world, &self.roll) {
                Some(item) => {
                    counts.rolls += 1;
                    counts.affixes += item.affixes().len() as u64;
                    counts.uniques += u64::from(item.unique().is_some());
                }
                None => counts.refused += 1,
            }
        }
        world.resource_mut::<BenchCounters<LootCounts>>().counts = counts;
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugins(
        PluginSet::new()
            .with(TagsPlugin::new().with_tags([MONSTER, RARE, UNIQUE]))
            .with(StatsPlugin::new())
            .with(EffectsPlugin)
            .with(ItemsPlugin),
    );
    app.add_plugins(BuildPlugins::set());
    {
        let world = app.world_mut();
        world.insert_resource(KitRng::seeded(cfg.seed()));
        let data = world.resource_mut::<DataRegistry>();
        insert_bases(data);
        insert_affixes(data);
        insert_uniques(data);
        insert_rarities(data);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
        }
        world.insert_resource(BenchCounters::new(LootCounts::default()));
    }
    let mut loot = Loot::new(cfg);
    app.on_startup(|world, renderer| r#gen::register_view_textures(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<LootCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(LOOT_ROLL, move |world: &mut World| loot.run(world)).after("bench_counters"),
    );
    app.set_extract_sprites(view::extract_view);
}
