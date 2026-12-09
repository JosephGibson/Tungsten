use serde_json::{Value, json};
use tungsten_core::save::{SaveId, SaveState, capture_world, name, restore_world};
use tungsten_core::{CommandBuffer, PrefabRegistry, Stage, Time};

use super::*;
use crate::build::BuildPlugins;
use crate::build::itemgen::pool_by;
use crate::damage::effects::Effects;
use crate::damage::health::Health;
use crate::foundation::stats::{Modifier, Stats, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::foundation::trace::KitTrace;
use crate::intent::ability::Ability;
use crate::intent::sheet::SkillLine;
use crate::{KitPlugins, Tags};

const STEP: f32 = 1.0 / 60.0;

/// §2.8's monster affixes and three of the item kind's: `frenzied` and
/// `frost_laced` on any monster, `beastly` on beasts alone, `honed_claws`
/// local, and `searing` on wands alone.
fn affixes() -> Vec<(&'static str, Value)> {
    vec![
        (
            "frenzied",
            json!({ "kind": "prefix", "group": "monster_speed",
                "weights": [{ "tag": "monster", "weight": 600 }],
                "tiers": [
                    { "level": 1, "weight": 1000, "values": [[20, 30]] },
                    { "level": 40, "weight": 500, "values": [[31, 40]] }
                ],
                "lines": [{ "stat": "use_speed", "modifier": { "pct": { "value": 0, "times": 0.01 } },
                    "with": { "any": ["skill.attack", "skill.spell"] } }] }),
        ),
        (
            "frost_laced",
            json!({ "kind": "suffix", "group": "monster_cold",
                "weights": [{ "tag": "monster", "weight": 400 }],
                "tiers": [{ "level": 1, "weight": 1000, "values": [[20, 30]] }],
                "lines": [{ "extra": { "from": "physical", "to": "elemental.cold",
                    "pct": { "value": 0, "times": 0.01 } } }] }),
        ),
        (
            "beastly",
            json!({ "kind": "prefix", "group": "monster_life",
                "weights": [{ "tag": "monster.beast", "weight": 500 }],
                "tiers": [{ "level": 1, "weight": 1000, "values": [[10, 20]] }],
                "lines": [{ "stat": "max_health", "modifier": { "pct": { "value": 0, "times": 0.01 } } }] }),
        ),
        (
            "honed_claws",
            json!({ "kind": "prefix", "group": "monster_claws",
                "weights": [{ "tag": "monster", "weight": 5000 }],
                "tiers": [{ "level": 1, "weight": 1000, "values": [[10, 20]] }],
                "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } }, "local": true }] }),
        ),
        (
            "searing",
            json!({ "kind": "prefix", "group": "fire_damage_pct",
                "weights": [{ "tag": "item.wand", "weight": 1000 }],
                "tiers": [{ "level": 1, "weight": 1000, "values": [[10, 16]] }],
                "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } } }] }),
        ),
    ]
}

/// §2.8's `normal`, `magic` and `rare`, and `champion`, which takes three
/// affixes.
fn rarities() -> Vec<(&'static str, Value)> {
    vec![
        ("normal", json!({ "weight": 80 })),
        (
            "magic",
            json!({ "weight": 12, "counts": [[1, 1]],
                "lines": [{ "stat": "max_health", "modifier": { "mul": 1.5 } }] }),
        ),
        (
            "rare",
            json!({ "weight": 8, "counts": [[2, 1]],
                "lines": [{ "stat": "max_health", "modifier": { "mul": 2.5 } }],
                "grant": ["rarity.rare"] }),
        ),
        ("champion", json!({ "weight": 0, "counts": [[3, 1]] })),
    ]
}

/// A World with the kit's and the build's sets, the tags and types the
/// fixtures name, `use_speed` declared, and the affixes and rarities.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(PrefabRegistry::new());
    let mut schedule = Schedule::new();
    KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags([
            "monster",
            "monster.beast",
            "rarity.rare",
            "skill.attack",
            "skill.spell",
            "physical",
            "elemental.cold",
            "item",
            "item.wand",
        ]))
        .without::<StatsPlugin>()
        .with(StatsPlugin::new().with_stat("use_speed", 0.0, f32::INFINITY))
        .build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "physical": {}, "elemental.cold": {} })).unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("types", types);
    for (id, value) in affixes() {
        data.insert(id, serde_json::from_value::<Affix>(value).unwrap());
    }
    for (id, value) in rarities() {
        data.insert(
            id,
            serde_json::from_value::<MonsterRarityEntry>(value).unwrap(),
        );
    }
    (world, schedule)
}

/// One fixed step, then the frame's command flush.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

/// A monster of `tags` at a fixed `level`, life 100, holding `rarity`.
fn monster(world: &mut World, tags: &[&str], level: u32, rarity: MonsterRarity) -> Entity {
    world.spawn_with((
        Tags::new(tags.iter().copied()),
        Level::fixed(level),
        Stats::new().with("max_health", 100.0),
        Health::new(100.0),
        rarity,
    ))
}

/// The seed a World's stream at `seed` gives a roll: its first two draws.
fn roll_seed(seed: u64) -> u64 {
    let mut rng = KitRng::seeded(seed);
    let high = u64::from(rng.next_u32());
    (high << 32) | u64::from(rng.next_u32())
}

/// The first World seed whose roll of `{}` on a plain monster at 30 draws
/// `rarity`.
fn stream_for(world: &World, rarity: &str) -> u64 {
    let data = world.resource::<DataRegistry>();
    let carries = |tag: &str| Tags::new(["monster"]).has(tag);
    (0..10_000)
        .find(|&seed| {
            rolled(data, None, &carries, 30, roll_seed(seed))
                .0
                .as_deref()
                == Some(rarity)
        })
        .expect("a seed rolls it")
}

fn held(world: &World, entity: Entity) -> &MonsterRarity {
    world.get::<MonsterRarity>(entity).unwrap()
}

fn draws(world: &World) -> u64 {
    world.resource::<KitRng>().draws()
}

/// The entity saved under `name`.
fn found(world: &World, name: &str) -> Entity {
    world
        .resource::<SaveState>()
        .named_entity(SaveId::authored(name))
        .unwrap()
}

#[test]
fn an_empty_rarity_rolls_at_the_first_step() {
    let (mut world, mut schedule) = rig();
    let seed = stream_for(&world, "rare");
    world.insert_resource(KitRng::seeded(seed));
    let brute = monster(&mut world, &["monster"], 30, MonsterRarity::new());
    assert!(!held(&world, brute).is_rolled());
    assert_eq!(
        held(&world, brute).inspect_rows(),
        [("rarity", "rolls at its first step".to_owned())]
    );
    step(&mut world, &mut schedule);
    // Two draws seed it, as an item's roll; its stream draws the rest.
    assert_eq!(draws(&world), 2);
    let rarity = held(&world, brute).clone();
    assert_eq!(rarity.seed(), Some(roll_seed(seed)));
    assert_eq!(rarity.rarity(), Some("rare"));
    // A rare takes two of the pool's two: one of each group, the local
    // one and the wand's never.
    let mut ids: Vec<&str> = rarity.affixes().iter().map(RolledAffix::id).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["frenzied", "frost_laced"]);
    // Its lines, grant and status are on in the step it rolled: life
    // 100 × 2.5, its health following at its share.
    let stats = world.get::<Stats>(brute).unwrap();
    assert_eq!(stats.get("max_health"), Some(250.0));
    let health = world.get::<Health>(brute).unwrap();
    assert_eq!((health.current(), health.max()), (250.0, 250.0));
    assert!(world.get::<Tags>(brute).unwrap().has("rarity.rare"));
    let serial = rarity.status().expect("its effect");
    assert!(
        world
            .get::<Effects>(brute)
            .unwrap()
            .instances()
            .any(|instance| instance.serial() == serial)
    );
    // Its rows: the rarity, the affixes in their draw order, the seed.
    let rows = rarity.inspect_rows();
    assert_eq!(rows[0], ("rarity", "rare".to_owned()));
    assert_eq!(rows[1].0, "affixes");
    assert_eq!(rows[2], ("seed", format!("{:#x}", roll_seed(seed))));
    // Later steps roll nothing more.
    step(&mut world, &mut schedule);
    assert_eq!(draws(&world), 2);
    assert_eq!(held(&world, brute), &rarity);
    // The same stream rolls the same form again.
    let (mut again, mut schedule) = rig();
    again.insert_resource(KitRng::seeded(seed));
    let twin = monster(&mut again, &["monster"], 30, MonsterRarity::new());
    step(&mut again, &mut schedule);
    assert_eq!(held(&again, twin), &rarity);
    // Two holders roll in entity order, each moving the stream by two.
    let (mut pack, mut schedule) = rig();
    pack.insert_resource(KitRng::seeded(seed));
    let first = monster(&mut pack, &["monster"], 30, MonsterRarity::new());
    let second = monster(&mut pack, &["monster"], 30, MonsterRarity::new());
    step(&mut pack, &mut schedule);
    assert_eq!(draws(&pack), 4);
    let mut stream = KitRng::seeded(seed);
    let first_seed = (u64::from(stream.next_u32()) << 32) | u64::from(stream.next_u32());
    let second_seed = (u64::from(stream.next_u32()) << 32) | u64::from(stream.next_u32());
    assert_eq!(held(&pack, first).seed(), Some(first_seed));
    assert_eq!(held(&pack, second).seed(), Some(second_seed));
}

#[test]
fn monster_affixes_follow_the_monsters_tags_and_level() {
    let (world, _) = rig();
    let data = world.resource::<DataRegistry>();
    let plain = |tag: &str| Tags::new(["monster"]).has(tag);
    let beast = |tag: &str| Tags::new(["monster.beast"]).has(tag);
    let pool_ids = |carries: &dyn Fn(&str) -> bool, level: u32| -> Vec<(String, usize, f64)> {
        pool_by(data, carries, false, level, &Taken::unbounded())
            .into_iter()
            .map(|entry| (entry.id.to_owned(), entry.tier, entry.weight))
            .collect()
    };
    // A plain monster at 30: frenzied's first tier and frost_laced's, by
    // their weights; no beast's, local or wand's affix.
    assert_eq!(
        pool_ids(&plain, 30),
        [
            ("frenzied".to_owned(), 0, 600.0),
            ("frost_laced".to_owned(), 0, 400.0)
        ]
    );
    // At 45 frenzied's second tier joins, sharing its weight.
    assert_eq!(
        pool_ids(&plain, 45),
        [
            ("frenzied".to_owned(), 0, 400.0),
            ("frenzied".to_owned(), 1, 200.0),
            ("frost_laced".to_owned(), 0, 400.0)
        ]
    );
    // A beast carries `monster` as its ancestor and adds beastly.
    let ids: Vec<String> = pool_ids(&beast, 30).into_iter().map(|e| e.0).collect();
    assert_eq!(ids, ["beastly", "frenzied", "frost_laced"]);
    // No tags, no pool: a rare rolls no affix.
    let bare = |_: &str| false;
    assert_eq!(rolled(data, Some("rare"), &bare, 30, 7).1, []);
    // A champion's three on a beast: two prefixes and a suffix, which no
    // item's caps would take, each group once; below 40 no second tier.
    for seed in 0..64 {
        let (rarity, affixes) = rolled(data, Some("champion"), &beast, 30, seed);
        assert_eq!(rarity.as_deref(), Some("champion"));
        let mut ids: Vec<&str> = affixes.iter().map(RolledAffix::id).collect();
        ids.sort_unstable();
        assert_eq!(ids, ["beastly", "frenzied", "frost_laced"], "seed {seed}");
        assert!(affixes.iter().all(|affix| affix.tier() == 1), "seed {seed}");
    }
    // At 45 frenzied's second tier rolls, inside its range.
    let tiers: Vec<(u32, f32)> = (0..64)
        .filter_map(|seed| {
            rolled(data, Some("rare"), &plain, 45, seed)
                .1
                .into_iter()
                .find(|affix| affix.id() == "frenzied")
                .map(|affix| (affix.tier(), affix.values()[0]))
        })
        .collect();
    assert!(tiers.iter().any(|&(tier, _)| tier == 2), "{tiers:?}");
    assert!(
        tiers.iter().all(|&(tier, value)| match tier {
            1 => (20.0..=30.0).contains(&value),
            _ => (31.0..=40.0).contains(&value),
        }),
        "{tiers:?}"
    );
    // A holder with no level rolls at level 1.
    let (mut world, mut schedule) = rig();
    let pup = world.spawn_with((Tags::new(["monster"]), MonsterRarity::of("rare")));
    step(&mut world, &mut schedule);
    let seed = held(&world, pup).seed().unwrap();
    let data = world.resource::<DataRegistry>();
    assert_eq!(
        held(&world, pup).affixes(),
        rolled(data, Some("rare"), &plain, 1, seed).1
    );
}

#[test]
fn a_local_affix_never_rolls_on_a_monster() {
    let (world, _) = rig();
    let data = world.resource::<DataRegistry>();
    let plain = |tag: &str| Tags::new(["monster"]).has(tag);
    // `honed_claws` weighs the most for a monster, and never rolls.
    for seed in 0..256 {
        let (_, affixes) = rolled(data, Some("champion"), &plain, 30, seed);
        assert!(
            affixes.iter().all(|affix| affix.id() != "honed_claws"),
            "seed {seed}"
        );
        assert_eq!(affixes.len(), 2, "seed {seed}: the pool's two");
    }
    // A whole form naming it fails its load, as a rarity's local line its
    // parse.
    let def: MonsterRarityDef = serde_json::from_value(json!({
        "rarity": "rare", "seed": "0x1", "affixes": [{ "id": "honed_claws", "tier": 1, "values": [12] }]
    }))
    .unwrap();
    let missing = check_def(&def, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("affixes.0.id", "honed_claws")
    );
    let refused = serde_json::from_value::<MonsterRarityEntry>(json!({
        "weight": 1, "lines": [{ "stat": "damage", "modifier": { "pct": 0.1 }, "local": true }]
    }))
    .unwrap_err()
    .to_string();
    assert!(
        refused.contains("lines.0: a monster has no weapon block"),
        "{refused}"
    );
}

#[test]
fn a_whole_form_rolls_nothing() {
    let (mut world, mut schedule) = rig();
    let whole = MonsterRarity::of("rare")
        .with_seed(0x2a)
        .with_affix(RolledAffix::new("frenzied", 1, [30.0]));
    let brute = monster(&mut world, &["monster"], 30, whole.clone());
    // `{ "rarity": "magic" }` rolls its affixes alone, its rarity kept.
    let shade = monster(&mut world, &["monster"], 30, MonsterRarity::of("magic"));
    step(&mut world, &mut schedule);
    assert_eq!(draws(&world), 2, "the magic shade's roll alone");
    let rolled_whole = held(&world, brute);
    assert_eq!(
        (
            rolled_whole.rarity(),
            rolled_whole.seed(),
            rolled_whole.affixes()
        ),
        (whole.rarity(), whole.seed(), whole.affixes())
    );
    assert_eq!(held(&world, shade).rarity(), Some("magic"));
    assert_eq!(held(&world, shade).affixes().len(), 1);
    // Its lines are on: frenzied's 30 % use speed, kept for a sheet to
    // read in an attack, under its effect.
    let serial = held(&world, brute).status().unwrap();
    let stats = world.get::<Stats>(brute).unwrap();
    let speed: Vec<(&str, &str, Modifier)> = stats
        .lines()
        .map(|(stat, source, line)| (stat, source, line.modifier()))
        .collect();
    assert_eq!(speed.len(), 1, "{speed:?}");
    let (stat, source, modifier) = speed[0];
    assert_eq!(
        (stat, source),
        ("use_speed", format!("effect#{serial}").as_str())
    );
    assert!(
        matches!(modifier, Modifier::Pct(pct) if (pct - 0.3).abs() < 1e-6),
        "{modifier:?}"
    );
    // The forms: whole, or refused.
    let saved = serde_json::to_value(held(&world, brute)).unwrap();
    assert_eq!(
        saved,
        json!({ "rarity": "rare", "seed": "0x2a",
            "affixes": [{ "id": "frenzied", "tier": 1, "values": [30.0] }],
            "status": held(&world, brute).status().unwrap() })
    );
    let def =
        |value: Value| serde_json::from_value::<MonsterRarityDef>(value).map_err(|e| e.to_string());
    assert!(def(json!({})).is_ok() && def(json!({ "rarity": "rare" })).is_ok());
    for (form, why) in [
        (
            json!({ "rarity": "rare", "affixes": [{ "id": "frenzied", "tier": 1, "values": [30] }] }),
            "affixes: a form with affixes is whole, with its `seed`",
        ),
        (
            json!({ "seed": "0x1", "affixes": [{ "id": "frenzied", "tier": 1, "values": [30] }] }),
            "affixes: a form with affixes names its `rarity`",
        ),
        (json!({ "seed": "42" }), "seed: `42` is not a hex u64"),
        (
            json!({ "rarity": "Rare" }),
            "rarity: `Rare` is not a rarity name",
        ),
        (json!({ "status": 3 }), "unknown field `status`"),
    ] {
        let error = def(form.clone()).unwrap_err();
        assert!(error.contains(why), "{form}: {error}");
    }
}

#[test]
fn a_restore_rebuilds_the_rarity_without_a_roll() {
    // A run: the brute rolls at its first step; the whelp, spawned after
    // it, is saved before its own.
    let (mut world, mut schedule) = rig();
    let seed = stream_for(&world, "rare");
    world.insert_resource(KitRng::seeded(seed));
    let brute = monster(&mut world, &["monster"], 30, MonsterRarity::new());
    name(&mut world, brute, None, "brute").unwrap();
    step(&mut world, &mut schedule);
    let whelp = monster(&mut world, &["monster"], 30, MonsterRarity::new());
    name(&mut world, whelp, None, "whelp").unwrap();
    let before = held(&world, brute).clone();
    assert_eq!(before.rarity(), Some("rare"));
    let saved = capture_world(&world).unwrap();
    // A new run on the data of the day, whose rare's line is 3: each named
    // monster spawned as authored, the save restored over them.
    let (mut world, mut schedule) = rig();
    let mut rare = rarities()[2].1.clone();
    rare["lines"][0]["modifier"] = json!({ "mul": 3.0 });
    world.resource_mut::<DataRegistry>().insert(
        "rare",
        serde_json::from_value::<MonsterRarityEntry>(rare).unwrap(),
    );
    for named in ["brute", "whelp"] {
        let fresh = monster(&mut world, &["monster"], 30, MonsterRarity::new());
        name(&mut world, fresh, None, named).unwrap();
    }
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    let brute = found(&world, "brute");
    let whelp = found(&world, "whelp");
    let draws_at_save = 2;
    assert_eq!(draws(&world), draws_at_save, "the stream as saved");
    let after = held(&world, brute);
    assert_eq!(
        (after.rarity(), after.seed(), after.affixes()),
        (before.rarity(), before.seed(), before.affixes()),
        "no roll again"
    );
    // One effect, the data of the day's, its serial the one it saves.
    let effects: Vec<u64> = world
        .get::<Effects>(brute)
        .unwrap()
        .instances()
        .map(crate::damage::effects::EffectInstance::serial)
        .collect();
    assert_eq!(effects, [after.status().unwrap()]);
    assert_eq!(
        world.get::<Stats>(brute).unwrap().get("max_health"),
        Some(300.0)
    );
    assert!(!held(&world, whelp).is_rolled());
    step(&mut world, &mut schedule);
    assert_eq!(draws(&world), draws_at_save + 2, "the whelp's roll alone");
    assert!(held(&world, whelp).is_rolled());
    assert_eq!(world.get::<Effects>(brute).unwrap().instances().count(), 1);
    let health = world.get::<Health>(brute).unwrap();
    assert_eq!(health.max(), 300.0);
}

/// What a restored spawn takes.
#[derive(Debug, Clone, Copy)]
struct Restored;

#[test]
fn a_rarity_puts_its_skill_lines_under_its_source() {
    let (mut world, mut schedule) = rig();
    let whole = MonsterRarity::of("rare")
        .with_seed(0x7)
        .with_affix(RolledAffix::new("frost_laced", 1, [25.0]));
    world.insert_resource(KitTrace::default());
    let brute = monster(&mut world, &["monster"], 30, whole.clone());
    let swing = Ability::new().with_payload(crate::Payload::Hitbox(0.1));
    world.insert(brute, Abilities::new().with(DataRef::inline(swing)));
    name(&mut world, brute, None, "brute").unwrap();
    // A holder without abilities takes its stat lines and skips the rest,
    // traced.
    let bare = monster(&mut world, &["monster"], 30, whole);
    name(&mut world, bare, None, "bare").unwrap();
    step(&mut world, &mut schedule);
    let skipped = |world: &World, entity: Entity| {
        world
            .resource::<KitTrace>()
            .about(entity)
            .filter(
                |entry| matches!(entry.kind, TraceKind::Skipped { why, .. } if why == NO_ABILITIES),
            )
            .count()
    };
    assert_eq!(skipped(&world, bare), 1);
    let lines = |world: &World, entity: Entity| -> Vec<(String, SkillLine)> {
        world
            .get::<Abilities>(entity)
            .map(|abilities| {
                abilities
                    .holder_lines()
                    .map(|(source, line)| (source.to_owned(), line.clone()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let extra = SkillLine::extra("physical", "elemental.cold", 0.25);
    assert_eq!(
        lines(&world, brute),
        [("rarity:rare".to_owned(), extra.clone())]
    );
    assert_eq!(lines(&world, bare), []);
    assert_eq!(
        world.get::<Stats>(bare).unwrap().get("max_health"),
        Some(250.0)
    );
    // A restore takes them off and puts them back once, quietly.
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    let brute = found(&world, "brute");
    assert_eq!(lines(&world, brute), [("rarity:rare".to_owned(), extra)]);
    let bare = found(&world, "bare");
    assert!(held(&world, bare).status().is_some(), "on again");
    assert_eq!(skipped(&world, bare), 1, "no trace at the restore");
}
