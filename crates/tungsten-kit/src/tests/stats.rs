use super::*;
use serde_json::json;
use tungsten_core::{ComponentRegistry, PrefabData, PrefabRegistry, Stage, Time};

use crate::{TagFilter, TagSet};

/// A World with the stats plugin built, declaring `armor` in `[0, 10]`.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    StatsPlugin::new()
        .with_stat("armor", 0.0, 10.0)
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
}

#[test]
fn modifiers_apply_in_the_catalogues_order_and_the_last_override_wins() {
    let mut stats = Stats::new().with("power", 10.0);
    stats.add_modifier("power", "a", Modifier::Mul(2.0));
    stats.add_modifier("power", "b", Modifier::Pct(0.5));
    stats.add_modifier("power", "c", Modifier::Add(2.0));
    stats.add_modifier("power", "d", Modifier::Pct(0.5));
    assert_eq!(stats.get("power"), Some(48.0), "(10 + 2) × (1 + 1) × 2");
    stats.add_modifier("power", "e", Modifier::Override(5.0));
    stats.add_modifier("power", "f", Modifier::Override(7.0));
    assert_eq!(stats.get("power"), Some(7.0));
    assert_eq!(stats.remove_modifiers("f"), 1);
    assert_eq!(stats.get("power"), Some(5.0));
    assert_eq!(stats.remove_modifiers("e"), 1);
    assert_eq!(stats.remove_modifiers("nobody"), 0);
    assert_eq!(stats.get("power"), Some(48.0));
    assert_eq!(stats.base("power"), Some(10.0));
}

#[test]
fn overflowing_sums_and_products_stay_finite_and_clamped() {
    let mut stats = Stats::new().with("mass", 3e38);
    stats.add_modifier("mass", "double", Modifier::Mul(2.0));
    assert_eq!(stats.get("mass"), Some(f32::MAX), "6e38 clamps to f32::MAX");
    for i in 0..9 {
        stats.add_modifier("mass", &format!("huge{i}"), Modifier::Mul(1e38));
    }
    assert_eq!(
        stats.get("mass"),
        Some(f32::MAX),
        "an f64 infinity clamps too"
    );
    stats.add_modifier("mass", "zero", Modifier::Mul(0.0));
    assert_eq!(
        stats.get("mass"),
        Some(0.0),
        "a zero factor makes the product 0"
    );
    stats.remove_modifiers("zero");
    stats.set_base("mass", -3e38);
    assert_eq!(stats.get("mass"), Some(-f32::MAX));
    stats.add_modifier("mass", "flip", Modifier::Pct(-1.0));
    assert_eq!(stats.get("mass"), Some(0.0), "a zero percentage factor");
    assert!(stats.iter().all(|(_, value)| value.is_finite()));
}

#[test]
fn the_well_known_stats_clamp_to_their_floors() {
    let mut stats = Stats::new()
        .with(Stats::MOVE_SPEED, 100.0)
        .with(Stats::MAX_HEALTH, 5.0);
    stats.add_modifier(Stats::MOVE_SPEED, "glue", Modifier::Add(-500.0));
    stats.add_modifier(Stats::MAX_HEALTH, "curse", Modifier::Mul(0.0));
    assert_eq!(stats.get(Stats::MOVE_SPEED), Some(0.0));
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(1.0), "no modifier kills");
    assert_eq!(Stats::WELL_KNOWN.len(), 16);
    let names: Vec<&str> = stats.iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["max_health", "move_speed"]);
}

#[test]
fn the_crit_and_damage_taken_stats_take_their_bounds() {
    let mut stats = Stats::new()
        .with(Stats::CRIT_CHANCE, 0.5)
        .with(Stats::CRIT_MULTIPLIER, 2.0)
        .with(Stats::DAMAGE_TAKEN, 1.0);
    stats.add_modifier(Stats::CRIT_CHANCE, "luck", Modifier::Add(2.0));
    stats.add_modifier(Stats::CRIT_MULTIPLIER, "dull", Modifier::Mul(0.1));
    stats.add_modifier(Stats::DAMAGE_TAKEN, "stone", Modifier::Add(-5.0));
    assert_eq!(stats.get(Stats::CRIT_CHANCE), Some(1.0));
    assert_eq!(stats.get(Stats::CRIT_MULTIPLIER), Some(1.0));
    assert_eq!(stats.get(Stats::DAMAGE_TAKEN), Some(0.0));
    let saved = serde_json::to_value(&stats).unwrap();
    assert_eq!(saved["crit_chance"]["max"], json!(1.0));
    assert_eq!(saved["crit_multiplier"]["min"], json!(1.0));
    let (world, _) = rig();
    let components = world.resource::<ComponentRegistry>();
    assert!(
        components
            .check_in("stats", &json!({ "crit_chance": 1.5 }), &world)
            .is_err()
    );
    assert!(
        components
            .check_in("stats", &json!({ "crit_multiplier": 0.5 }), &world)
            .is_err()
    );
    assert!(
        components
            .check_in(
                "stats",
                &json!({ "crit_chance": 0.05, "crit_multiplier": 2, "damage_taken": 1 }),
                &world
            )
            .is_ok()
    );
}

#[test]
fn an_older_save_loads_unchanged_and_kept_lines_round_trip() {
    // A save from before lines: every value as it was, the same bytes back.
    let older = json!({
        "armor": { "base": 2.0, "min": 0.0, "max": 10.0 },
        "move_speed": { "base": 80.0, "min": 0.0, "max": null, "modifiers": [["haste", { "pct": 0.25 }], ["difficulty", { "mul": 1.5 }]] }
    });
    let stats: Stats = serde_json::from_value(older.clone()).unwrap();
    assert_eq!(stats.get(Stats::MOVE_SPEED), Some(150.0));
    assert_eq!(stats.get("armor"), Some(2.0));
    assert_eq!(stats.lines().count(), 0);
    assert_eq!(serde_json::to_value(&stats).unwrap(), older);

    // A scoped line on a stat it has, and a line on a stat it lacks.
    let mut stats = stats;
    let blasts = TagFilter::new().all(["hit.blast"]);
    stats.add_line(
        Stats::MOVE_SPEED,
        "base",
        Line::new(Modifier::Mul(0.5)).with(blasts),
    );
    stats.add_line("cost", "passive:frugal", Line::new(Modifier::Pct(-0.25)));
    let saved = serde_json::to_value(&stats).unwrap();
    assert_eq!(
        saved["move_speed"]["lines"],
        json!([["base", { "modifier": { "mul": 0.5 }, "with": { "all": ["hit.blast"] } }]])
    );
    assert_eq!(
        saved["cost"],
        json!({ "min": null, "max": null, "lines": [["passive:frugal", { "modifier": { "pct": -0.25 } }]] })
    );
    let back: Stats = serde_json::from_value(saved.clone()).unwrap();
    assert_eq!(back, stats);
    assert_eq!(serde_json::to_value(&back).unwrap(), saved);
    assert_eq!(back.get("cost"), None, "a stat it lacks");
    for bad in [
        json!({ "cost": { "min": null, "max": null } }),
        json!({ "cost": { "min": 0, "lines": [["a", { "modifier": { "add": 1 } }]] } }),
        json!({ "cost": { "modifiers": [["a", { "add": 1 }]], "lines": [["a", { "modifier": { "add": 1 } }]] } }),
    ] {
        assert!(
            serde_json::from_value::<Stats>(bad.clone()).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn a_line_on_a_stat_it_lacks_becomes_a_modifier_when_the_stat_comes() {
    let mut stats = Stats::new();
    stats.add_line("luck", "charm", Line::new(Modifier::Add(1.0)));
    let sevens = TagFilter::new().all(["dice.seven"]);
    stats.add_line(
        "luck",
        "lucky_seven",
        Line::new(Modifier::Mul(2.0)).with(sevens),
    );
    assert_eq!(stats.get("luck"), None);
    stats.set_base("luck", 2.0);
    assert_eq!(
        stats.get("luck"),
        Some(3.0),
        "the unscoped line is a modifier now"
    );
    let lines: Vec<&str> = stats.lines().map(|(_, source, _)| source).collect();
    assert_eq!(lines, ["lucky_seven"], "the scoped one stays kept");
    let seven = [TagSet::Name("dice.seven")];
    assert_eq!(stats.read("luck", &Read::new(&seven)), Some(6.0));
    assert_eq!(stats.remove_modifiers("lucky_seven"), 1);
    assert_eq!(stats.remove_modifiers("charm"), 1);
    assert_eq!(stats.lines().count(), 0);
    assert_eq!(stats.get("luck"), Some(2.0));
}

#[test]
fn the_scene_form_takes_a_base_or_a_base_with_lines() {
    let (mut world, mut schedule) = rig();
    let components = world.resource::<ComponentRegistry>();
    let form = json!({
        "armor": 2,
        "damage_taken": { "base": 1, "lines": [{ "modifier": { "mul": 0.5 }, "with": { "all": ["hit.blast"] } }] }
    });
    let error = components.check_in("stats", &form, &world).unwrap_err();
    assert!(
        error.to_string().contains("hit.blast"),
        "the tag is checked: {error}"
    );
    crate::foundation::tags::TagsPlugin::new()
        .with_tags(["hit.blast"])
        .build(&mut schedule, &mut world);
    let components = world.resource::<ComponentRegistry>();
    components.check_in("stats", &form, &world).unwrap();
    for bad in [
        json!({ "damage_taken": { "base": 1, "lines": [{ "modifier": { "override": 0 }, "with": { "all": ["hit.blast"] } }] } }),
        json!({ "damage_taken": { "lines": [] } }),
        json!({ "damage_taken": { "base": 1, "spare": 0 } }),
        json!({ "damage_taken": { "base": -1 } }),
    ] {
        assert!(components.check_in("stats", &bad, &world).is_err(), "{bad}");
    }
    let mut prefabs = PrefabRegistry::new();
    prefabs.insert(
        "knight".to_string(),
        serde_json::from_value::<PrefabData>(json!({ "components": { "stats": form } })).unwrap(),
    );
    world.insert_resource(prefabs);
    let knight = world.spawn_prefab("knight", [0.0, 0.0]).unwrap();
    let stats = world.get::<Stats>(knight).unwrap();
    assert_eq!(stats.get(Stats::DAMAGE_TAKEN), Some(1.0));
    let blast = [TagSet::Name("hit.blast")];
    assert_eq!(
        stats.read(Stats::DAMAGE_TAKEN, &Read::new(&blast)),
        Some(0.5)
    );
    let lines: Vec<(&str, &str)> = stats
        .lines()
        .map(|(stat, source, _)| (stat, source))
        .collect();
    assert_eq!(lines, [("damage_taken", "base")]);
}

#[test]
fn a_modifier_on_a_stat_it_lacks_changes_nothing() {
    let mut stats = Stats::new();
    assert!(!stats.add_modifier("luck", "charm", Modifier::Add(1.0)));
    assert_eq!(stats.get("luck"), None);
}

#[test]
fn the_save_form_round_trips_bases_bounds_and_modifiers() {
    let mut stats = Stats::new()
        .with("armor", 2.0)
        .with_bounds("armor", 0.0, 10.0)
        .with(Stats::MOVE_SPEED, 80.0);
    stats.add_modifier(Stats::MOVE_SPEED, "haste", Modifier::Pct(0.25));
    let saved = serde_json::to_value(&stats).unwrap();
    assert_eq!(
        saved,
        json!({
            "armor": { "base": 2.0, "min": 0.0, "max": 10.0 },
            "move_speed": { "base": 80.0, "min": 0.0, "max": null, "modifiers": [["haste", { "pct": 0.25 }]] }
        })
    );
    let back: Stats = serde_json::from_value(saved).unwrap();
    assert_eq!(back, stats);
    assert_eq!(back.get(Stats::MOVE_SPEED), Some(100.0));
}

#[test]
fn the_save_form_refuses_what_the_constructors_refuse() {
    for bad in [
        json!({ "Armor": { "base": 1 } }),
        json!({ "armor": { "base": 1, "min": 5, "max": 1 } }),
        json!({ "armor": { "base": 1, "spare": 0 } }),
    ] {
        assert!(
            serde_json::from_value::<Stats>(bad.clone()).is_err(),
            "{bad}"
        );
    }
}

#[test]
#[should_panic(expected = "is not a stat name")]
fn a_bad_stat_name_panics() {
    let _ = Stats::new().with("Move Speed", 1.0);
}

#[test]
#[should_panic(expected = "must be finite")]
fn a_non_finite_base_panics() {
    let _ = Stats::new().with("armor", f32::NAN);
}

#[test]
#[should_panic(expected = "no stat `armor`")]
fn bounds_on_a_missing_stat_panic() {
    let _ = Stats::new().with_bounds("armor", 0.0, 1.0);
}

#[test]
#[should_panic(expected = "the modifier must be finite")]
fn a_non_finite_modifier_panics() {
    let mut stats = Stats::new().with("armor", 1.0);
    stats.add_modifier("armor", "x", Modifier::Mul(f32::INFINITY));
}

#[test]
#[should_panic(expected = "is a well-known stat")]
fn declaring_a_well_known_stat_panics() {
    let _ = StatsPlugin::new().with_stat(Stats::MOVE_SPEED, 0.0, 1.0);
}

#[test]
fn the_load_checks_each_name_and_base_against_its_bounds() {
    let (world, _) = rig();
    let components = world.resource::<ComponentRegistry>();
    let check = |value| components.check_in(STATS, &value, &world);
    assert!(check(json!({ "move_speed": 160, "armor": 10 })).is_ok());
    let unknown = check(json!({ "luck": 1 })).unwrap_err().to_string();
    assert_eq!(
        unknown,
        "component `stats`, field `luck`: unknown stat `luck`"
    );
    let outside = check(json!({ "armor": 11 })).unwrap_err().to_string();
    assert!(outside.contains("armor = 11"), "{outside}");
    assert!(check(json!({ "move_speed": -1 })).is_err());
    assert!(check(json!({ "armor": "two" })).is_err());
}

#[test]
fn a_stats_data_entry_declares_a_game_stat() {
    let (mut world, _) = rig();
    let entry: StatBoundsList =
        serde_json::from_value(json!({ "luck": { "min": -1, "max": 1 }, "fame": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("game", entry);
    let components = world.resource::<ComponentRegistry>();
    assert!(
        components
            .check_in(STATS, &json!({ "luck": 1, "fame": 1e6 }), &world)
            .is_ok()
    );
    assert!(
        components
            .check_in(STATS, &json!({ "luck": 2 }), &world)
            .is_err()
    );
    for bad in [
        json!({ "move_speed": {} }),
        json!({ "luck": { "min": 2, "max": 1 } }),
        json!({ "luck": { "low": 0 } }),
    ] {
        assert!(
            serde_json::from_value::<StatBoundsList>(bad.clone()).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn a_spawned_game_stat_takes_its_declared_bounds() {
    let (mut world, _) = rig();
    let knight: PrefabData = serde_json::from_value(
        json!({ "components": { "stats": { "armor": 4, "move_speed": 90 } } }),
    )
    .unwrap();
    let mut prefabs = PrefabRegistry::new();
    prefabs.insert("knight".to_string(), knight);
    world.insert_resource(prefabs);
    let entity = world.spawn_prefab("knight", [0.0, 0.0]).unwrap();
    let stats = world.get_mut::<Stats>(entity).unwrap();
    assert_eq!(stats.get(Stats::MOVE_SPEED), Some(90.0));
    stats.add_modifier("armor", "stone", Modifier::Add(100.0));
    assert_eq!(stats.get("armor"), Some(10.0), "the declared clamp");
}

#[test]
fn bounds_reads_a_stats_two_ends_an_open_one_and_none() {
    let (mut world, _) = rig();
    let knight: PrefabData = serde_json::from_value(
        json!({ "components": { "stats": { "armor": 4, "move_speed": 90 } } }),
    )
    .unwrap();
    let mut prefabs = PrefabRegistry::new();
    prefabs.insert("knight".to_string(), knight);
    world.insert_resource(prefabs);
    let entity = world.spawn_prefab("knight", [0.0, 0.0]).unwrap();
    let stats = world.get::<Stats>(entity).unwrap();
    assert_eq!(stats.bounds("armor"), Some((0.0, 10.0)), "as declared");
    let open = Some((0.0, f32::INFINITY));
    assert_eq!(stats.bounds(Stats::MOVE_SPEED), open, "the kit's own floor");
    assert_eq!(stats.bounds("luck"), None, "a stat it lacks");
    // A game's stat made in code has neither end until it is given one.
    let stats = Stats::new().with("luck", 12.0);
    let none = (f32::NEG_INFINITY, f32::INFINITY);
    assert_eq!(stats.bounds("luck"), Some(none));
    let stats = stats.with_bounds("luck", f32::NEG_INFINITY, 7.0);
    assert_eq!(stats.bounds("luck"), Some((f32::NEG_INFINITY, 7.0)));
    assert_eq!(stats.get("luck"), Some(7.0), "the value it stops at");
}

#[test]
fn stats_apply_writes_the_movers_health_and_cooldowns() {
    let (mut world, mut schedule) = rig();
    let runner = world.spawn_with((
        TopDownMover::new(100.0),
        PlatformerController::new(200.0, 600.0),
        Health::new(5.0),
        Cooldown::new(1.0),
        Stats::new()
            .with(Stats::MOVE_SPEED, 0.0)
            .with(Stats::MAX_HEALTH, 8.0)
            .with(Stats::COOLDOWN_RATE, 2.0),
    ));
    let plain = world.spawn_with((TopDownMover::new(100.0), Health::new(5.0)));
    step(&mut world, &mut schedule);
    let health = world.get::<Health>(runner).unwrap();
    assert_eq!((health.current(), health.max()), (8.0, 8.0));
    assert_eq!(world.get::<Cooldown>(runner).unwrap().rate(), 2.0);
    assert_eq!(world.get::<Health>(plain).unwrap().max(), 5.0);

    // A max halved keeps the fraction; the dead stay dead.
    crate::damage(&mut world, runner, 2.0);
    world
        .get_mut::<Stats>(runner)
        .unwrap()
        .set_base(Stats::MAX_HEALTH, 4.0);
    step(&mut world, &mut schedule);
    let health = world.get::<Health>(runner).unwrap();
    assert_eq!((health.current(), health.max()), (3.0, 4.0));
}

#[test]
fn a_damage_stat_sets_a_hitboxs_and_a_contact_damages_damage() {
    let (mut world, mut schedule) = rig();
    let shape = crate::HitShape::circle(4.0);
    let brute = world.spawn_with((
        Hitbox::new(shape, 1.0),
        ContactDamage::new(1.0),
        Stats::new().with(Stats::DAMAGE, 3.0),
    ));
    let plain = world.spawn_with((Hitbox::new(shape, 1.0),));
    step(&mut world, &mut schedule);
    assert_eq!(world.get::<Hitbox>(brute).unwrap().damage(), 3.0);
    assert_eq!(world.get::<ContactDamage>(brute).unwrap().damage(), 3.0);
    assert_eq!(
        world.get::<Hitbox>(plain).unwrap().damage(),
        1.0,
        "its own field"
    );
    world.get_mut::<Stats>(brute).unwrap().add_modifier(
        Stats::DAMAGE,
        "curse",
        Modifier::Add(-10.0),
    );
    step(&mut world, &mut schedule);
    assert_eq!(
        world.get::<Hitbox>(brute).unwrap().damage(),
        0.0,
        "the well-known floor"
    );
}

#[test]
fn a_move_speed_stat_sets_a_steerings_top_speed_and_zero_stops_it() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    StatsPlugin::new().build(&mut schedule, &mut world);
    crate::SteeringPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let chaser = world.spawn_with((
        Steering::seek(crate::Target::point(glam::Vec2::new(500.0, 0.0)), 90.0),
        Stats::new().with(Stats::MOVE_SPEED, 40.0),
        tungsten_core::physics::Position(glam::Vec2::ZERO),
    ));
    step(&mut world, &mut schedule);
    let velocity = world.get::<Steering>(chaser).unwrap().velocity();
    assert_eq!(
        velocity,
        glam::Vec2::new(40.0, 0.0),
        "its top speed from the stat"
    );
    world
        .get_mut::<Stats>(chaser)
        .unwrap()
        .set_base(Stats::MOVE_SPEED, 0.0);
    step(&mut world, &mut schedule);
    assert_eq!(
        world.get::<Steering>(chaser).unwrap().velocity(),
        glam::Vec2::ZERO
    );
}

/// Two stat names with one FNV-1a 64 hash, `0x507a_66ec_2fe7_6f00`, found
/// by a collision search for the kind's check.
const COLLIDING: [&str; 2] = ["sq5wgdfynjwrum", "sk0gme3exxrmzm"];

#[test]
fn a_stat_id_is_the_fnv_hash_of_its_name() {
    // FNV-1a 64's own test vectors, then two stat names.
    assert_eq!(StatId::of("").get(), 0xcbf2_9ce4_8422_2325);
    assert_eq!(StatId::of("a").get(), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(StatId::of("foobar").get(), 0x8594_4171_f739_67e8);
    assert_eq!(StatId::of("move_speed").get(), 0x7115_ad4b_e86b_66cc);
    assert_eq!(StatId::of("armor").get(), 0xd199_88b6_7e69_9194);
    const AT_COMPILE_TIME: StatId = StatId::of("armor");
    assert_eq!(AT_COMPILE_TIME, StatId::of(&String::from("armor")));
    // Each well-known constant is its name's ID, and no two share one.
    let constants = [
        StatId::MOVE_SPEED,
        StatId::MAX_HEALTH,
        StatId::DAMAGE,
        StatId::COOLDOWN_RATE,
        StatId::AREA,
        StatId::PICKUP_RADIUS,
        StatId::PROJECTILE_SPEED,
        StatId::CRIT_CHANCE,
        StatId::CRIT_MULTIPLIER,
        StatId::DAMAGE_TAKEN,
        StatId::DAMAGE_DEALT,
        StatId::STATUS_EFFECT,
        StatId::STATUS_BUILD,
        StatId::STATUS_RATE,
        StatId::STATUS_DURATION,
        StatId::STATUS_STRENGTH,
    ];
    assert_eq!(constants.len(), Stats::WELL_KNOWN.len());
    for (name, id) in Stats::WELL_KNOWN.iter().zip(constants) {
        assert_eq!(StatId::of(name), id, "{name}");
    }
    let mut ids: Vec<u64> = constants.iter().map(|id| id.get()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), constants.len());
    // The pair the collision test names.
    assert_eq!(StatId::of(COLLIDING[0]), StatId::of(COLLIDING[1]));
    assert_eq!(StatId::of(COLLIDING[0]).get(), 0x507a_66ec_2fe7_6f00);
}

#[test]
fn reads_by_id_match_reads_by_name() {
    let mut stats = Stats::new()
        .with("armor", 2.0)
        .with(Stats::MOVE_SPEED, 80.0)
        .with_bounds("armor", 0.0, 10.0);
    stats.add_modifier(Stats::MOVE_SPEED, "haste", Modifier::Pct(0.25));
    stats.add_modifier("armor", "stone", Modifier::Add(20.0));
    let blasts = TagFilter::new().all(["hit.blast"]);
    stats.add_line(
        Stats::MOVE_SPEED,
        "base",
        Line::new(Modifier::Mul(0.5)).with(blasts.clone()),
    );
    stats.add_line("cost", "passive:frugal", Line::new(Modifier::Pct(-0.25)));
    stats.add_line("cost", "aura", Line::new(Modifier::Add(1.0)).with(blasts));
    let blast_context = [TagSet::Name("hit.blast")];
    let empty = Read::new(&[]);
    let blast = Read::new(&blast_context);
    for name in [Stats::MOVE_SPEED, "armor", "cost", "luck"] {
        let id = StatId::of(name);
        assert_eq!(stats.get_id(id), stats.get(name), "{name}");
        assert_eq!(stats.base_id(id), stats.base(name), "{name}");
        for read in [&empty, &blast] {
            let (by_id, by_name) = (stats.sums_id(id, read), stats.sums(name, read));
            assert_eq!(
                by_id.value(f32::NEG_INFINITY, f32::INFINITY).to_bits(),
                by_name.value(f32::NEG_INFINITY, f32::INFINITY).to_bits(),
                "{name}"
            );
        }
        assert_eq!(
            stats.has_lines_id(id),
            stats.lines().any(|(stat, ..)| stat == name),
            "{name}"
        );
    }
    assert_eq!(stats.get_id(StatId::MOVE_SPEED), Some(100.0));
    assert_eq!(stats.get_id(StatId::of("armor")), Some(10.0), "its clamp");
    assert!(stats.has_lines_id(StatId::of("cost")));
    assert!(!stats.has_lines_id(StatId::of("armor")));
    assert_eq!(stats.get_id(StatId::of("luck")), None);
}

#[test]
fn the_stats_kind_refuses_names_whose_ids_collide() {
    let [first, second] = COLLIDING;
    // Within one entry.
    let one = serde_json::from_value::<StatBoundsList>(json!({ first: {}, second: {} }));
    let error = one.err().expect("two names with one ID").to_string();
    assert!(error.contains("has the stat ID of"), "{error}");
    // Across two entries of one load.
    let dir = std::env::temp_dir().join(format!("tungsten_stat_ids_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("a.json"), dir.join("b.json"));
    std::fs::write(&a, json!({ first: {} }).to_string()).unwrap();
    std::fs::write(&b, json!({ second: { "min": 0 } }).to_string()).unwrap();
    let (mut world, _) = rig();
    let mut staged = tungsten_core::StagedLoad::new();
    staged.add_data(&world, STATS, "a", &a).unwrap();
    staged.add_data(&world, STATS, "b", &b).unwrap();
    let error = staged.commit(&mut world).unwrap_err().to_string();
    assert!(
        error.contains("stat whose ID no other declared stat has"),
        "{error}"
    );
    // Against a stat declared at build.
    let mut world = World::new();
    let mut schedule = Schedule::new();
    StatsPlugin::new()
        .with_stat(first, 0.0, 1.0)
        .build(&mut schedule, &mut world);
    let mut staged = tungsten_core::StagedLoad::new();
    staged.add_data(&world, STATS, "b", &b).unwrap();
    assert!(staged.commit(&mut world).is_err());
    // One name in two entries, and names apart, still load.
    std::fs::write(&b, json!({ first: { "min": 0 }, "luck": {} }).to_string()).unwrap();
    let (mut world, _) = rig();
    let mut staged = tungsten_core::StagedLoad::new();
    staged.add_data(&world, STATS, "a", &a).unwrap();
    staged.add_data(&world, STATS, "b", &b).unwrap();
    assert!(staged.commit(&mut world).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
    // And the build refuses its own.
    let both = std::panic::catch_unwind(|| {
        StatsPlugin::new()
            .with_stat(first, 0.0, 1.0)
            .with_stat(second, 0.0, 1.0)
    });
    assert!(both.is_err());
}

#[test]
fn stats_keep_their_order_saves_and_sizes_with_ids() {
    assert_eq!(std::mem::size_of::<Stat>(), 64);
    assert_eq!(std::mem::size_of::<KeptLine>(), 272);
    let mut stats = Stats::new()
        .with("armor", 2.0)
        .with(Stats::MOVE_SPEED, 80.0)
        .with("luck", 1.5)
        .with_bounds("armor", 0.0, 10.0);
    stats.add_modifier(Stats::MOVE_SPEED, "haste", Modifier::Pct(0.25));
    let blasts = TagFilter::new().all(["hit.blast"]);
    stats.add_line(
        Stats::MOVE_SPEED,
        "base",
        Line::new(Modifier::Mul(0.5)).with(blasts.clone()),
    );
    stats.add_line("cost", "passive:frugal", Line::new(Modifier::Pct(-0.25)));
    stats.add_line("armor", "aura", Line::new(Modifier::Add(1.0)).with(blasts));
    let names: Vec<&str> = stats.iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["armor", "luck", "move_speed"], "by name, not by ID");
    let lines: Vec<&str> = stats.lines().map(|(stat, ..)| stat).collect();
    assert_eq!(lines, ["armor", "cost", "move_speed"]);
    // The bytes the save wrote before stats carried IDs (at `5f95bf21`).
    let head = r#"{"armor":{"base":2.0,"min":0.0,"max":10.0,"lines":[["aura",{"modifier":{"add":1.0},"with":{"all":["hit.blast"]}}]]},"cost":{"min":null,"max":null,"lines":[["passive:frugal",{"modifier":{"pct":-0.25}}]]},"luck":{"base":1.5,"min":null,"max":null},"move_speed":{"base":80.0,"min":0.0,"max":null,"modifiers":[["haste",{"pct":0.25}]],"lines":[["base",{"modifier":{"mul":0.5},"with":{"all":["hit.blast"]}}]]}}"#;
    assert_eq!(serde_json::to_string(&stats).unwrap(), head);
    let back: Stats = serde_json::from_str(head).unwrap();
    assert_eq!(back, stats);
    assert_eq!(back.get_id(StatId::of("luck")), Some(1.5));
}

#[test]
fn the_stats_kind_takes_one_dynamic_and_refuses_a_dynamic_input() {
    // One of `rate`, `toward` and `approach`, each per world hour.
    let list: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate" },
        "food_rate": { "min": -10, "max": 10 },
        "mood": { "min": 0, "max": 1, "toward": { "target": "mood_target", "up": 0.12, "down": "mood_fall" } },
        "mood_target": {},
        "mood_fall": {},
        "body_temp": { "min": 25, "max": 45, "approach": { "target": "body_target", "rate": 0.8 } },
        "body_target": {}
    }))
    .unwrap();
    assert_eq!(
        list.0["food"].dynamic,
        Some(Dynamic::Rate("food_rate".to_string()))
    );
    assert!(matches!(
        &list.0["mood"].dynamic,
        Some(Dynamic::Toward { target, up: Amount::Number(up), down: Amount::Stat(down) })
            if target == "mood_target" && *up == 0.12 && down == "mood_fall"
    ));
    let inputs: Vec<&str> = list.0["mood"].dynamic.as_ref().unwrap().inputs().collect();
    assert_eq!(inputs, ["mood_target", "mood_fall"]);
    assert_eq!(list.0["food_rate"].dynamic, None);
    // Refused as read: two dynamics, a dynamic input in the entry, a rate
    // below 0, a field it does not know.
    for (bad, why) in [
        (
            json!({ "x": { "rate": "y", "approach": { "target": "y", "rate": 1 } }, "y": {} }),
            "one dynamic",
        ),
        (
            json!({ "a": { "rate": "b" }, "b": { "rate": "c" }, "c": {} }),
            "is a dynamic stat",
        ),
        (
            json!({ "a": { "toward": { "target": "b", "up": -1, "down": 1 } }, "b": {} }),
            "at least 0",
        ),
        (json!({ "a": { "rate": "B" } }), "not a stat name"),
        (json!({ "a": { "decay": 1 } }), "unknown field"),
    ] {
        let error = serde_json::from_value::<StatBoundsList>(bad.clone())
            .err()
            .unwrap_or_else(|| panic!("{bad} loaded"))
            .to_string();
        assert!(error.contains(why), "{bad}: {error}");
    }
    // Refused at the load's commit: an undeclared input, and an input
    // another entry makes dynamic.
    let dir = std::env::temp_dir().join(format!("tungsten_stat_dynamics_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let load = |files: &[(&str, serde_json::Value)]| {
        let (mut world, _) = rig();
        let mut staged = tungsten_core::StagedLoad::new();
        for (id, value) in files {
            let path = dir.join(format!("{id}.json"));
            std::fs::write(&path, value.to_string()).unwrap();
            staged.add_data(&world, STATS, *id, &path).unwrap();
        }
        staged.commit(&mut world).map_err(|e| e.to_string())
    };
    let missing = load(&[("a", json!({ "food": { "rate": "hunger" } }))]).unwrap_err();
    assert!(missing.contains("hunger"), "{missing}");
    let chained = load(&[
        ("a", json!({ "food": { "rate": "hunger" } })),
        ("b", json!({ "hunger": { "rate": "armor" } })),
    ])
    .unwrap_err();
    assert!(
        chained.contains("input stat that is not dynamic"),
        "{chained}"
    );
    assert!(
        load(&[
            ("a", json!({ "food": { "rate": "hunger" } })),
            ("b", json!({ "hunger": {} })),
        ])
        .is_ok()
    );
    let _ = std::fs::remove_dir_all(&dir);
    // A declared dynamic stat is one, a declared static or unknown one not.
    let (mut world, _) = rig();
    world.resource_mut::<DataRegistry>().insert("sim", list);
    assert!(is_dynamic(&world, "food") && is_dynamic(&world, "body_temp"));
    assert!(!is_dynamic(&world, "food_rate") && !is_dynamic(&world, "armor"));
    assert_eq!(bounds_of(&world, "food"), Some((0.0, 1.0)));
}

#[test]
fn the_stats_kind_takes_from_lines_and_bands_and_refuses_overlapping_gaps() {
    let list: StatBoundsList = serde_json::from_value(json!({
        "warm": { "min": 0, "max": 1, "rate": "warm_rate", "bands": [
            { "below": 0.3, "gap": 0.05, "grant": ["status.cold"] },
            { "below": 0.1, "gap": 0.05 },
            { "above": 0.8, "gap": 0.1, "interrupt": "wake" }
        ] },
        "warm_rate": {},
        "felt": { "from": { "stat": "warm", "curve": "feel" } },
        "limp": { "lines": [{ "modifier": { "mul": { "from": "warm" } }, "while": { "all": ["status.cold"] } }] }
    }))
    .unwrap();
    let warm = &list.0["warm"];
    assert_eq!(warm.bands.len(), 3);
    assert!(warm.bands[0].below && warm.bands[2].interrupt == Some(Interrupt::Wake));
    assert_eq!(warm.bands[0].exit_level(), 0.3_f32 + 0.05_f32);
    assert_eq!(warm.bands[2].exit_level(), 0.8_f32 - 0.1_f32);
    assert!(matches!(
        &list.0["felt"].from,
        Some(Source::Stat { stat, curve: Some(_) }) if stat == "warm"
    ));
    let line = &list.0["limp"].lines[0];
    assert_eq!(line.kind, LineKind::Mul);
    assert!(matches!(&line.amount, LineAmount::From { stat, curve: None } if stat == "warm"));
    for (bad, why) in [
        (
            json!({ "x": { "rate": "y", "bands": [{ "below": 0.3, "gap": 0.05 }, { "below": 0.25, "gap": 0.1 }] }, "y": {} }),
            "gap",
        ),
        (
            json!({ "x": { "rate": "y", "bands": [{ "below": 0.1 }, { "below": 0.3 }] }, "y": {} }),
            "lies below",
        ),
        (
            json!({ "x": { "rate": "y", "bands": [{ "above": 0.5 }, { "above": 0.4 }] }, "y": {} }),
            "lies above",
        ),
        (
            json!({ "x": { "rate": "y", "bands": (0..9).map(|i| json!({ "below": 9 - i })).collect::<Vec<_>>() }, "y": {} }),
            "at most 8",
        ),
        (
            json!({ "x": { "bands": [{ "below": 0.3 }] } }),
            "dynamic or a derived",
        ),
        (
            json!({ "x": { "rate": "y", "from": { "stat": "y" } }, "y": {} }),
            "one of `from`",
        ),
        (
            json!({ "x": { "rate": "y", "bands": [{ "below": 0.3, "above": 0.5 }] }, "y": {} }),
            "one of `below` and `above`",
        ),
        (
            json!({ "x": { "rate": "y", "bands": [{ "below": 0.3, "gap": -0.1 }] }, "y": {} }),
            "gap",
        ),
        (
            json!({ "x": { "rate": "y", "bands": [{ "below": 0.3, "interrupt": "doze" }] }, "y": {} }),
            "unknown variant",
        ),
        (json!({ "x": { "from": {} } }), "names the `stat`"),
        (
            json!({ "x": { "lines": [{ "modifier": { "override": 1 } }] } }),
            "unknown variant",
        ),
    ] {
        let error = serde_json::from_value::<StatBoundsList>(bad.clone())
            .err()
            .unwrap_or_else(|| panic!("{bad} loaded"))
            .to_string();
        assert!(error.contains(why), "{bad}: {error}");
    }
    // At the load's commit: a source that does not exist, a cycle, a band's
    // list outside the sim's contract.
    let dir = std::env::temp_dir().join(format!("tungsten_stat_bands_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let load = |value: serde_json::Value| {
        let (mut world, _) = rig();
        let path = dir.join("bands.json");
        std::fs::write(&path, value.to_string()).unwrap();
        let mut staged = tungsten_core::StagedLoad::new();
        staged.add_data(&world, STATS, "bands", &path).unwrap();
        staged.commit(&mut world).map_err(|e| e.to_string())
    };
    let missing = load(json!({ "felt": { "from": { "stat": "warmth" } } })).unwrap_err();
    assert!(missing.contains("warmth"), "{missing}");
    let cycle = load(json!({ "a": { "from": { "stat": "b" } }, "b": { "from": { "stat": "a" } } }))
        .unwrap_err();
    assert!(cycle.contains("does not lead back"), "{cycle}");
    let unsafe_list = load(json!({
        "x": { "rate": "y", "bands": [{ "below": 0.3, "enter": [{ "damage": 2 }] }] }, "y": {}
    }))
    .unwrap_err();
    assert!(unsafe_list.contains("sim output"), "{unsafe_list}");
    assert!(
        load(json!({ "x": { "rate": "y", "bands": [{ "below": 0.3, "exit": [] }] }, "y": {} }))
            .is_ok()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_well_known_stat_takes_declared_lines_and_no_bounds() {
    let list: StatBoundsList = serde_json::from_value(json!({
        "move_speed": { "lines": [{ "modifier": { "pct": { "from": "moving", "curve": "moving_speed" } } }] },
        "moving": {}
    }))
    .unwrap();
    let speed = &list.0["move_speed"];
    assert_eq!(
        (speed.min, speed.max),
        (0.0, f32::INFINITY),
        "the kit's bounds"
    );
    assert_eq!(speed.lines.len(), 1);
    assert!(speed.dynamic.is_none() && speed.from.is_none() && speed.bands.is_empty());
    for bad in [
        json!({ "move_speed": { "min": 0, "lines": [{ "modifier": { "add": 1 } }] } }),
        json!({ "move_speed": {} }),
        json!({ "move_speed": { "rate": "moving" }, "moving": {} }),
        json!({ "move_speed": { "from": { "stat": "moving" } }, "moving": {} }),
    ] {
        let error = serde_json::from_value::<StatBoundsList>(bad.clone())
            .err()
            .unwrap_or_else(|| panic!("{bad} loaded"))
            .to_string();
        assert!(error.contains("well-known"), "{bad}: {error}");
    }
    // Declared, it reads as any declaration: its bounds the kit's, no
    // dynamic.
    let (mut world, _) = rig();
    world.resource_mut::<DataRegistry>().insert("speeds", list);
    assert_eq!(bounds_of(&world, "move_speed"), Some((0.0, f32::INFINITY)));
    assert!(!is_dynamic(&world, "move_speed"));
    assert_eq!(
        declaration(&world, "move_speed").map(|decl| decl.lines.len()),
        Some(1)
    );
}

/// A World with the stats plugin, declaring `vigour` and `might` primaries
/// and `grit`, a game stat that is none, in a `stats` entry.
fn primaries() -> (World, Schedule) {
    let (mut world, schedule) = rig();
    let entry: StatBoundsList = serde_json::from_value(json!({
        "vigour": { "min": 0, "primary": true },
        "might": { "min": 0, "primary": true },
        "grit": {}
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("primaries", entry);
    (world, schedule)
}

#[test]
fn a_per_line_adds_its_value_per_step_of_a_primary() {
    let mut stats = Stats::new()
        .with("vigour", 20.0)
        .with(Stats::MAX_HEALTH, 100.0);
    stats.add_line_per(
        Stats::MAX_HEALTH,
        "base",
        Line::new(Modifier::Add(2.0)),
        Per::new("vigour", 1.0),
    );
    assert_eq!(
        stats.get(Stats::MAX_HEALTH),
        Some(140.0),
        "2 per vigour at 20"
    );
    // Step 10 at 25: two whole steps.
    let mut stats = Stats::new().with("might", 25.0).with("grit", 1.0);
    stats.add_line_per(
        "grit",
        "base",
        Line::new(Modifier::Add(3.0)),
        Per::new("might", 10.0),
    );
    assert_eq!(stats.get("grit"), Some(7.0), "1 + 3 × 2");
    stats.add_line_per(
        "grit",
        "talent",
        Line::new(Modifier::Pct(0.5)),
        Per::new("might", 10.0),
    );
    assert_eq!(stats.get("grit"), Some(14.0), "7 × (1 + 0.5 × 2)");
    // A holder without the primary reads 0.
    let mut stats = Stats::new().with("grit", 1.0);
    stats.add_line_per(
        "grit",
        "base",
        Line::new(Modifier::Add(3.0)),
        Per::new("might", 1.0),
    );
    assert_eq!(stats.get("grit"), Some(1.0));
    // A whole number of steps an `f32` divides to just below counts, and
    // a count stays finite.
    assert_eq!(Per::new("might", 0.1).coefficient(0.7), 7.0);
    let huge = Per::new("might", 1e-30).scale(Modifier::Add(1e30), 1e30);
    assert!(
        matches!(huge, Modifier::Add(v) if v == f32::MAX),
        "{huge:?}"
    );
    // A line on a stat the holder lacks waits for it.
    let mut stats = Stats::new().with("vigour", 5.0);
    stats.add_line_per(
        Stats::MAX_HEALTH,
        "base",
        Line::new(Modifier::Add(2.0)),
        Per::new("vigour", 1.0),
    );
    stats.set_base(Stats::MAX_HEALTH, 10.0);
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(20.0));
}

#[test]
fn a_primary_change_recomputes_its_per_lines() {
    let mut stats = Stats::new()
        .with("vigour", 20.0)
        .with(Stats::MAX_HEALTH, 100.0);
    stats.add_line_per(
        Stats::MAX_HEALTH,
        "base",
        Line::new(Modifier::Add(2.0)),
        Per::new("vigour", 1.0),
    );
    stats.check_known();
    stats.set_base("vigour", 25.0);
    stats.check_known();
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(150.0), "a new base");
    stats.add_modifier("vigour", "ring", Modifier::Add(5.0));
    stats.check_known();
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(160.0), "a modifier");
    stats.add_line("vigour", "node", Line::new(Modifier::Pct(1.0)));
    stats.check_known();
    assert_eq!(
        stats.get(Stats::MAX_HEALTH),
        Some(220.0),
        "an unscoped line: 60 vigour"
    );
    assert_eq!(stats.remove_modifiers("node"), 1);
    stats.check_known();
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(160.0), "its removal");
    let stats = stats.with_bounds("vigour", 0.0, 10.0);
    stats.check_known();
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(120.0), "a clamp");
    let mut stats = stats;
    assert!(stats.set_base_id(StatId::of("vigour"), 0.0));
    stats.check_known();
    assert_eq!(
        stats.get(Stats::MAX_HEALTH),
        Some(110.0),
        "the sim's mirror: 5 vigour from the ring"
    );
    // Removing the line itself recomputes its stat.
    assert_eq!(stats.remove_modifiers("base"), 1);
    stats.check_known();
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(100.0));
    assert!(stats.lines().next().is_none());
}

#[test]
fn a_scoped_per_line_reads_at_its_read() {
    let mut stats = Stats::new().with("might", 20.0).with(Stats::DAMAGE, 10.0);
    let spells = TagFilter::new().all(["skill.spell"]);
    stats.add_line_per(
        Stats::DAMAGE,
        "base",
        Line::new(Modifier::Pct(0.05)).with(spells),
        Per::new("might", 2.0),
    );
    assert_eq!(stats.get(Stats::DAMAGE), Some(10.0), "an entity-level read");
    let spell = [TagSet::Name("skill.spell")];
    assert_eq!(
        stats.read(Stats::DAMAGE, &Read::new(&spell)),
        Some(15.0),
        "10 × (1 + 0.05 × 10)"
    );
    let melee = [TagSet::Name("skill.melee")];
    assert_eq!(stats.read(Stats::DAMAGE, &Read::new(&melee)), Some(10.0));
    // A read at use leaves an `against` line for the hit, its count frozen.
    let chilled = TagFilter::new().all(["status.chilled"]);
    stats.add_line_per(
        Stats::DAMAGE,
        "passive:cold_snap",
        Line::new(Modifier::Add(1.0)).against(chilled),
        Per::new("might", 5.0),
    );
    let sums = stats.sums(Stats::DAMAGE, &Read::new(&spell).at_use());
    let deferred: Vec<(&str, Modifier)> = sums
        .deferred()
        .map(|(source, line)| (source, line.modifier()))
        .collect();
    assert_eq!(deferred, [("passive:cold_snap", Modifier::Add(4.0))]);
    stats.set_base("might", 0.0);
    assert_eq!(
        sums.deferred().next().unwrap().1.modifier(),
        Modifier::Add(4.0),
        "the copy holds"
    );
    assert_eq!(stats.read(Stats::DAMAGE, &Read::new(&spell)), Some(10.0));
}

#[test]
fn per_refuses_a_non_primary_a_primarys_line_a_bad_step_and_a_mul() {
    let (world, _) = primaries();
    let components = world.resource::<ComponentRegistry>();
    let check = |value| components.check_in(STATS, &value, &world);
    let line = |per: serde_json::Value| json!({ "max_health": { "base": 100, "lines": [{ "modifier": { "add": 2 }, "per": per }] }, "vigour": 20 });
    assert!(check(line(json!({ "stat": "vigour" }))).is_ok());
    let not_primary = check(line(json!({ "stat": "grit" })))
        .unwrap_err()
        .to_string();
    assert!(
        not_primary.contains("max_health.lines.0.per.stat") && not_primary.contains("grit"),
        "{not_primary}"
    );
    let on_primary = check(json!({
        "might": { "base": 1, "lines": [{ "modifier": { "add": 2 }, "per": { "stat": "vigour" } }] }
    }))
    .unwrap_err()
    .to_string();
    assert!(on_primary.contains("might.lines.0.per"), "{on_primary}");
    let own = check(json!({
        "vigour": { "base": 1, "lines": [{ "modifier": { "add": 2 }, "per": { "stat": "vigour" } }] }
    }));
    assert!(own.is_err(), "a primary's line on itself");
    for bad in [
        json!({ "stat": "vigour", "step": 0 }),
        json!({ "stat": "vigour", "step": -1 }),
        json!({ "stat": "Vigour" }),
    ] {
        assert!(check(line(bad.clone())).is_err(), "{bad}");
    }
    for modifier in [json!({ "mul": 2 }), json!({ "override": 2 })] {
        let value = json!({ "max_health": { "base": 100, "lines": [{ "modifier": modifier, "per": { "stat": "vigour" } }] } });
        let error = check(value).unwrap_err().to_string();
        assert!(error.contains("`add` or `pct`"), "{error}");
    }
    // A status's line keeps `Line`'s form, which refuses it.
    assert!(
        serde_json::from_value::<Line>(
            json!({ "modifier": { "add": 1 }, "per": { "stat": "vigour" } })
        )
        .is_err()
    );
    // The calls refuse what they can see.
    let mul = std::panic::catch_unwind(|| {
        Stats::new().add_line_per(
            "grit",
            "x",
            Line::new(Modifier::Mul(2.0)),
            Per::new("vigour", 1.0),
        );
    });
    assert!(mul.is_err());
    assert!(std::panic::catch_unwind(|| Per::new("vigour", 0.0)).is_err());
    // No chain: no line counts per a stat that has one, and none sits on a
    // stat another counts per, by a call or a save.
    let add = |stats: &mut Stats, stat: &str, per: &str| {
        stats.add_line_per(stat, "x", Line::new(Modifier::Add(1.0)), Per::new(per, 1.0));
    };
    let per_a_per = std::panic::catch_unwind(|| {
        let mut stats = Stats::new();
        add(&mut stats, "grit", "vigour");
        add(&mut stats, "luck", "grit");
    });
    assert!(per_a_per.is_err());
    let onto_a_primary = std::panic::catch_unwind(|| {
        let mut stats = Stats::new();
        add(&mut stats, "grit", "vigour");
        add(&mut stats, "vigour", "might");
    });
    assert!(onto_a_primary.is_err());
    let line = json!({ "modifier": { "add": 1 }, "per": { "stat": "vigour" } });
    let chained = json!({
        "grit": { "lines": [["x", line]] },
        "luck": { "lines": [["x", { "modifier": { "add": 1 }, "per": { "stat": "grit" } }]] }
    });
    assert!(serde_json::from_value::<Stats>(chained).is_err());
}

#[test]
fn stats_without_per_lines_keep_kept_empty() {
    let mut stats = Stats::new().with("vigour", 1.0).with("armor", 2.0);
    stats.add_modifier("armor", "plate", Modifier::Add(1.0));
    stats.add_line("armor", "base", Line::new(Modifier::Pct(0.5)));
    stats.set_base("vigour", 4.0);
    stats.check_known();
    assert!(stats.kept.is_none(), "unscoped lines on its stats");
    assert_eq!(stats.get("armor"), Some(4.5));
    stats.add_line_per(
        "armor",
        "base",
        Line::new(Modifier::Add(1.0)),
        Per::new("vigour", 2.0),
    );
    stats.check_known();
    assert!(stats.kept.as_ref().is_some_and(|kept| kept.has_per()));
    assert_eq!(stats.get("armor"), Some(7.5), "(3 + 2) × 1.5");
    assert_eq!(stats.remove_modifiers("base"), 2);
    stats.check_known();
    assert!(stats.kept.is_none(), "the box drops with its last line");
    assert_eq!(stats.get("armor"), Some(3.0));
}

#[test]
fn per_lines_round_trip_their_saved_form() {
    let mut stats = Stats::new()
        .with("vigour", 20.0)
        .with(Stats::MAX_HEALTH, 100.0);
    stats.add_line_per(
        Stats::MAX_HEALTH,
        "passive:stout",
        Line::new(Modifier::Add(2.0)),
        Per::new("vigour", 1.0),
    );
    stats.add_line("crit_chance", "base", Line::new(Modifier::Add(0.5)));
    let saved = serde_json::to_value(&stats).unwrap();
    assert_eq!(
        saved["max_health"]["lines"],
        json!([["passive:stout", { "modifier": { "add": 2.0 }, "per": { "stat": "vigour", "step": 1.0 } }]])
    );
    let back: Stats = serde_json::from_value(saved).unwrap();
    assert_eq!(back, stats);
    assert_eq!(
        back.get(Stats::MAX_HEALTH),
        Some(140.0),
        "read again after the primary"
    );
    // A save without `per` keeps its bytes.
    let plain = Stats::new().with("armor", 2.0);
    let mut plain = plain;
    plain.add_line("luck", "base", Line::new(Modifier::Add(1.0)));
    assert_eq!(
        serde_json::to_string(&plain).unwrap(),
        r#"{"armor":{"base":2.0,"min":null,"max":null},"luck":{"min":null,"max":null,"lines":[["base",{"modifier":{"add":1.0}}]]}}"#
    );
}

#[test]
fn kept_entries_and_skill_lines_keep_their_size() {
    assert_eq!(std::mem::size_of::<Stat>(), 64);
    assert_eq!(std::mem::size_of::<KeptLine>(), 272);
    assert_eq!(std::mem::size_of::<KeptEntry>(), 272);
    assert_eq!(
        std::mem::size_of::<PerLine>(),
        std::mem::size_of::<Line>(),
        "a list of plain lines takes the room it did"
    );
    assert_eq!(std::mem::size_of::<crate::SkillLine>(), 272);
}

// Redo 8.7's first plan, Step 2: `area` and `projectile_speed` are spent at
// the use.

#[test]
fn area_and_projectile_speed_refuse_a_line_that_waits_for_the_hit() {
    let (mut world, mut schedule) = rig();
    crate::foundation::tags::TagsPlugin::new()
        .with_tags(["team.enemy", "delivery.chained", "status.burning"])
        .build(&mut schedule, &mut world);
    let components = world.resource::<ComponentRegistry>();
    for stat in [Stats::AREA, Stats::PROJECTILE_SPEED] {
        for (field, filter) in [("against", "team.enemy"), ("with", "delivery.chained")] {
            let scope = json!({ field: { "all": [filter] } });
            // The `stats` component.
            let mut line = json!({ "modifier": { "pct": 0.2 } });
            line.as_object_mut()
                .unwrap()
                .extend(scope.as_object().unwrap().clone());
            let stats = json!({ stat: { "base": 1, "lines": [line] } });
            let loaded = components.check_in("stats", &stats, &world);
            assert!(
                loaded
                    .as_ref()
                    .is_err_and(|error| error.to_string().contains("may not wait for the hit")),
                "{stat} {field}: {loaded:?}"
            );
            // A status's line.
            let mut modifier = json!({ "stat": stat, "modifier": { "pct": 0.2 } });
            modifier
                .as_object_mut()
                .unwrap()
                .extend(scope.as_object().unwrap().clone());
            let effect =
                serde_json::from_value::<crate::Effect>(json!({ "modifiers": [modifier] }));
            assert!(
                effect
                    .as_ref()
                    .is_err_and(|error| error.to_string().contains("may not wait for the hit")),
                "{stat} {field} on a status: {effect:?}"
            );
        }
        // `add_line`.
        for line in [
            Line::new(Modifier::Pct(0.2)).against(TagFilter::new().all(["team.enemy"])),
            Line::new(Modifier::Pct(0.2)).with(TagFilter::new().all(["delivery.chained"])),
        ] {
            let refused = std::panic::catch_unwind(move || {
                Stats::new().add_line(stat, "passive:x", line);
            });
            assert!(refused.is_err(), "{stat} by `add_line`");
        }
        // A line on the holder alone loads.
        let holder = json!({ stat: { "base": 1, "lines": [{ "modifier": { "pct": 0.2 }, "while": { "all": ["status.burning"] } }] } });
        let loaded = components.check_in("stats", &holder, &world);
        assert!(loaded.is_ok(), "{stat}: {loaded:?}");
    }
}

// Redo 8.7's first plan, Step 3: `use_speed` is spent at the use.

#[test]
fn use_speed_refuses_a_line_that_waits_for_the_hit() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    StatsPlugin::new()
        .with_stat("use_speed", 0.0, f32::INFINITY)
        .build(&mut schedule, &mut world);
    crate::foundation::tags::TagsPlugin::new()
        .with_tags(["team.enemy", "delivery.chained", "skill.spell"])
        .build(&mut schedule, &mut world);
    let components = world.resource::<ComponentRegistry>();
    for (field, filter) in [("against", "team.enemy"), ("with", "delivery.chained")] {
        let stats = json!({ "use_speed": { "base": 1, "lines": [
            { "modifier": { "pct": 0.11 }, field: { "all": [filter] } }
        ] } });
        let loaded = components.check_in("stats", &stats, &world);
        assert!(
            loaded
                .as_ref()
                .is_err_and(|error| error.to_string().contains("may not wait for the hit")),
            "{field}: {loaded:?}"
        );
        let effect = serde_json::from_value::<crate::Effect>(json!({ "modifiers": [
            { "stat": "use_speed", "modifier": { "pct": 0.11 }, field: { "all": [filter] } }
        ] }));
        assert!(effect.is_err(), "{field} on a status: {effect:?}");
    }
    let refused = std::panic::catch_unwind(|| {
        Stats::new().add_line(
            "use_speed",
            "item:x",
            Line::new(Modifier::Pct(0.11)).against(TagFilter::new().all(["team.enemy"])),
        );
    });
    assert!(refused.is_err(), "by `add_line`");
    // The wand's `quickened`, scoped to spells, loads.
    let quickened = json!({ "use_speed": { "base": 1, "lines": [
        { "modifier": { "pct": 0.11 }, "with": { "all": ["skill.spell"] } }
    ] } });
    let loaded = components.check_in("stats", &quickened, &world);
    assert!(loaded.is_ok(), "{loaded:?}");
}

// Redo 8.7's second plan, Step 5: a base read from a curve at its holder's
// level.

/// A World with the stats and level plugins, a command buffer, a named
/// source, §2.7's curve `monster_life` and three prefabs with its
/// `max_health` from the curve and `crit_multiplier` 1.5: `brute` at a
/// fixed level 38, `whelp` at 12, and `pup` with no level.
fn curved_rig() -> (World, Schedule, Entity) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(tungsten_core::CommandBuffer::new());
    let mut schedule = Schedule::new();
    StatsPlugin::new()
        .with_stat("armor", 0.0, 10.0)
        .build(&mut schedule, &mut world);
    crate::react::level::LevelPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.resource_mut::<DataRegistry>().insert(
        "monster_life",
        Curve::new([(1.0, 40.0), (38.0, 410.0), (100.0, 2000.0)]),
    );
    let stats = json!({ "max_health": { "curve": "monster_life" }, "crit_multiplier": 1.5 });
    let mut prefabs = PrefabRegistry::new();
    for (name, components) in [
        ("brute", json!({ "level": { "level": 38 }, "stats": stats })),
        ("whelp", json!({ "level": { "level": 12 }, "stats": stats })),
        ("pup", json!({ "stats": stats })),
    ] {
        prefabs.insert(
            name.to_owned(),
            serde_json::from_value::<PrefabData>(json!({ "components": components })).unwrap(),
        );
    }
    world.insert_resource(prefabs);
    let source = world.spawn_with((tungsten_core::Transform::default(),));
    tungsten_core::save::name(&mut world, source, None, "source").unwrap();
    (world, schedule, source)
}

/// `prefab` spawned from `source` through the command buffer, as a run
/// spawns, so a save holds it.
fn spawn_from(world: &mut World, source: Entity, prefab: &str) -> Entity {
    let before: Vec<Entity> = world.query::<(Entity, &Stats)>().map(|(e, _)| e).collect();
    let prepared = world.prepare_prefab(prefab, [0.0, 0.0]).unwrap();
    world
        .resource_mut::<tungsten_core::CommandBuffer>()
        .spawn_prefab_from(source, prepared);
    let mut commands = world
        .remove_resource::<tungsten_core::CommandBuffer>()
        .unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world
        .query::<(Entity, &Stats)>()
        .map(|(e, _)| e)
        .find(|e| !before.contains(e))
        .unwrap()
}

fn max_health(world: &World, entity: Entity) -> Option<f32> {
    world.get::<Stats>(entity).unwrap().get(Stats::MAX_HEALTH)
}

/// A restore's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

#[test]
fn a_curve_base_reads_its_holders_level() {
    let (mut world, mut schedule, _) = curved_rig();
    let brute = world.spawn_prefab("brute", [0.0, 0.0]).unwrap();
    let whelp = world.spawn_prefab("whelp", [0.0, 0.0]).unwrap();
    let pup = world.spawn_prefab("pup", [0.0, 0.0]).unwrap();
    assert_eq!(max_health(&world, brute), Some(40.0), "level 1's at spawn");
    world.insert(brute, Health::new(25.0));
    for entity in [brute, whelp, pup] {
        let stats = world.get::<Stats>(entity).unwrap();
        stats.check_known();
        assert!(stats.known.curved, "the spawn kept its curve");
    }
    step(&mut world, &mut schedule);
    assert_eq!(
        [brute, whelp, pup].map(|entity| max_health(&world, entity)),
        [Some(410.0), Some(150.0), Some(40.0)],
        "its first step reads 38's, 12's, and 1's without a level"
    );
    for entity in [brute, whelp, pup] {
        world.get::<Stats>(entity).unwrap().check_known();
    }
    let stats = world.get::<Stats>(brute).unwrap();
    assert_eq!(stats.base(Stats::MAX_HEALTH), Some(410.0));
    assert_eq!(stats.get(Stats::CRIT_MULTIPLIER), Some(1.5));
    assert_eq!(
        stats.inspect_rows().last().unwrap(),
        &("curves", "max_health from monster_life at 38".to_string())
    );
    let health = world.get::<Health>(brute).unwrap();
    assert_eq!((health.current(), health.max()), (410.0, 410.0));
    // A base set by hand is the number from now: its curve is dropped.
    world
        .get_mut::<Stats>(brute)
        .unwrap()
        .set_base(Stats::MAX_HEALTH, 7.0);
    step(&mut world, &mut schedule);
    let stats = world.get::<Stats>(brute).unwrap();
    stats.check_known();
    assert!(!stats.known.curved, "the curve went");
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(7.0));
    assert!(stats.kept.is_none(), "the box went with its one curve");
    assert_eq!(
        serde_json::to_value(stats).unwrap()["max_health"]["base"],
        json!(7.0)
    );
    // A curve in place needs no data, and lines ride beside it.
    let form = json!({ "max_health": { "curve": [[1, 5], [11, 55]], "lines": [{ "modifier": { "add": 1 } }] } });
    world
        .resource::<ComponentRegistry>()
        .check_in("stats", &form, &world)
        .unwrap();
    let mut prefabs = world.remove_resource::<PrefabRegistry>().unwrap();
    prefabs.insert(
        "imp".to_owned(),
        serde_json::from_value::<PrefabData>(
            json!({ "components": { "stats": form, "level": { "level": 6 } } }),
        )
        .unwrap(),
    );
    world.insert_resource(prefabs);
    let imp = world.spawn_prefab("imp", [0.0, 0.0]).unwrap();
    step(&mut world, &mut schedule);
    assert_eq!(max_health(&world, imp), Some(31.0), "30 at 6, and its 1");
}

#[test]
fn a_level_change_moves_a_curve_base_and_keeps_healths_fraction() {
    let (mut world, mut schedule, _) = curved_rig();
    world.resource_mut::<DataRegistry>().insert(
        "veteran_xp",
        Curve::new([(1.0, 0.0), (2.0, 10.0), (3.0, 30.0)]),
    );
    let mut prefabs = world.remove_resource::<PrefabRegistry>().unwrap();
    prefabs.insert(
        "veteran".to_owned(),
        serde_json::from_value::<PrefabData>(json!({ "components": {
            "level": { "counter": "xp", "curve": "veteran_xp" },
            "stats": { "max_health": { "curve": "monster_life" } }
        } }))
        .unwrap(),
    );
    world.insert_resource(prefabs);
    let veteran = world.spawn_prefab("veteran", [0.0, 0.0]).unwrap();
    world.insert(veteran, Health::new(40.0));
    world.insert(veteran, crate::Counters::new());
    step(&mut world, &mut schedule);
    crate::damage(&mut world, veteran, 20.0);
    world.get_mut::<Stats>(veteran).unwrap().add_modifier(
        Stats::MAX_HEALTH,
        "rare",
        Modifier::Pct(1.0),
    );
    step(&mut world, &mut schedule);
    let health = world.get::<Health>(veteran).unwrap();
    assert_eq!(
        (health.current(), health.max()),
        (40.0, 80.0),
        "half of 40 × 2"
    );
    // Level 3 at 30: the base moves at the step after the climb, the
    // modifier and the fraction kept.
    world
        .get_mut::<crate::Counters>(veteran)
        .unwrap()
        .set("xp", 30);
    step(&mut world, &mut schedule);
    assert_eq!(world.get::<Level>(veteran).unwrap().level(), 3);
    step(&mut world, &mut schedule);
    let stats = world.get::<Stats>(veteran).unwrap();
    assert_eq!(stats.base(Stats::MAX_HEALTH), Some(60.0), "40 + 370 × 2/37");
    let health = world.get::<Health>(veteran).unwrap();
    assert_eq!((health.current(), health.max()), (60.0, 120.0));
}

#[test]
fn a_curve_stat_saves_its_curve_and_a_plain_save_its_bytes() {
    // What a save builds per stat, and the kept box, hold their sizes.
    assert_eq!(std::mem::size_of::<StatFields>(), 48);
    assert_eq!(std::mem::size_of::<Kept>(), 24);
    let (mut world, mut schedule, source) = curved_rig();
    let brute = spawn_from(&mut world, source, "brute");
    world.get_mut::<Stats>(brute).unwrap().add_modifier(
        Stats::MAX_HEALTH,
        "rare",
        Modifier::Pct(2.75),
    );
    step(&mut world, &mut schedule);
    let stats = world.get::<Stats>(brute).unwrap().clone();
    assert_eq!(stats.get(Stats::MAX_HEALTH), Some(1537.5), "410 × 3.75");
    assert_eq!(
        serde_json::to_string(&stats).unwrap(),
        r#"{"crit_multiplier":{"base":1.5,"min":1.0,"max":null},"max_health":{"curve":"monster_life","min":1.0,"max":null,"modifiers":[["rare",{"pct":2.75}]]}}"#,
        "its curve in its base's place"
    );
    let saved = tungsten_core::save::capture_world(&world).unwrap();
    let restored = |life: Curve| {
        let (mut fresh, ..) = curved_rig();
        fresh
            .resource_mut::<DataRegistry>()
            .insert("monster_life", life);
        tungsten_core::save::restore_world(&mut fresh, &saved, &(Restored,)).unwrap();
        let held: Vec<Stats> = fresh
            .query::<(&Stats, &Level)>()
            .map(|(stats, _)| stats.clone())
            .collect();
        assert_eq!(held.len(), 1, "the brute came back");
        held.into_iter().next().unwrap()
    };
    // Read at once at the saved level, so the restore reads as the save.
    let same = restored(Curve::new([(1.0, 40.0), (38.0, 410.0), (100.0, 2000.0)]));
    assert_eq!(same, stats);
    same.check_known();
    // The curve of the day.
    let today = restored(Curve::new([(1.0, 50.0), (38.0, 500.0)]));
    today.check_known();
    assert_eq!(today.base(Stats::MAX_HEALTH), Some(500.0));
    assert_eq!(today.get(Stats::MAX_HEALTH), Some(1875.0));
    // A save without a curve keeps its bytes: lines, modifiers and bounds.
    let mut plain = Stats::new()
        .with("armor", 2.0)
        .with_bounds("armor", 0.0, 10.0);
    plain.add_modifier("armor", "plate", Modifier::Add(1.0));
    plain.add_line("luck", "base", Line::new(Modifier::Add(1.0)));
    assert_eq!(
        serde_json::to_string(&plain).unwrap(),
        r#"{"armor":{"base":2.0,"min":0.0,"max":10.0,"modifiers":[["plate",{"add":1.0}]]},"luck":{"min":null,"max":null,"lines":[["base",{"modifier":{"add":1.0}}]]}}"#
    );
    let back: Stats = serde_json::from_str(&serde_json::to_string(&plain).unwrap()).unwrap();
    assert_eq!(back, plain);
    assert!(
        back.kept
            .as_deref()
            .is_some_and(|kept| kept.curves().is_empty())
    );
    // A record no restore hook read, as an area's: its first step reads
    // the curve before any item takes the stand-in, so the health it
    // holds keeps its share exactly.
    let record: Stats = serde_json::from_str(&serde_json::to_string(&stats).unwrap()).unwrap();
    record.check_known();
    assert!(record.known.curved, "the load kept its curve");
    assert_eq!(record.base(Stats::MAX_HEALTH), Some(0.0), "a stand-in");
    let entered = world.spawn_with((record, Level::fixed(38), Health::new(1537.5)));
    crate::damage(&mut world, entered, 537.5);
    step(&mut world, &mut schedule);
    let health = world.get::<Health>(entered).unwrap();
    assert_eq!((health.current(), health.max()), (1000.0, 1537.5));
}

#[test]
fn base_and_curve_together_are_refused() {
    let (world, ..) = curved_rig();
    let components = world.resource::<ComponentRegistry>();
    let check = |value: serde_json::Value| {
        components
            .check_in("stats", &value, &world)
            .map_err(|e| e.to_string())
    };
    for (bad, why) in [
        (
            json!({ "max_health": { "base": 10, "curve": "monster_life" } }),
            "`base` and `curve` together",
        ),
        (
            json!({ "max_health": { "lines": [] } }),
            "missing field `base`",
        ),
        (
            json!({ "max_health": { "curve": "monster_life", "spare": 0 } }),
            "unknown field `spare`",
        ),
    ] {
        let error = check(bad.clone()).unwrap_err();
        assert!(error.contains(why), "{bad}: {error}");
    }
    assert_eq!(
        check(json!({ "max_health": { "curve": "nowhere" } })).unwrap_err(),
        "component `stats`, field `max_health.curve`: unknown curves `nowhere`"
    );
    assert!(check(json!({ "max_health": { "curve": "monster_life" } })).is_ok());
    // A curve's values lie within its stat's bounds, as a base does.
    assert_eq!(
        check(json!({ "crit_multiplier": { "curve": [[1, 1.5], [20, 0.5]] } })).unwrap_err(),
        "component `stats`, field `crit_multiplier.curve`: unknown curve whose values its stat's bounds hold `crit_multiplier = 0.5 at 20`"
    );
    // A save refuses both together too.
    let error = serde_json::from_value::<Stats>(
        json!({ "max_health": { "base": 10.0, "curve": "monster_life", "min": 1.0 } }),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("`base` and `curve` together"), "{error}");
}

/// The four stats `stats_apply` writes, each by a search by name: the
/// reference `Applied::of` replaced (redo 8.11, `D-342`'s KP3).
fn four_gets(stats: &Stats) -> Applied {
    Applied {
        move_speed: stats.get(Stats::MOVE_SPEED),
        max_health: stats.get(Stats::MAX_HEALTH),
        cooldown_rate: stats.get(Stats::COOLDOWN_RATE),
        damage: stats.get(Stats::DAMAGE),
    }
}

#[test]
fn well_known_scan_reads_what_four_gets_read_for_every_subset() {
    let four = [
        Stats::MOVE_SPEED,
        Stats::MAX_HEALTH,
        Stats::COOLDOWN_RATE,
        Stats::DAMAGE,
    ];
    let bases = [2.0_f32, 3.0, 4.0, 5.0];
    // Names that sort before, among and after the four.
    let others = ["armor", "food", "luck", "rest", "zeal"];
    for mask in 0..16_u32 {
        for count in 0..=others.len() {
            let mut stats = Stats::new();
            for (bit, name) in four.iter().enumerate() {
                if mask & (1 << bit) != 0 {
                    stats = stats.with(name, bases[bit]);
                }
            }
            for name in &others[..count] {
                stats = stats.with(name, 0.5);
            }
            // A modifier on each held one, so a value is not its base.
            for name in four {
                stats.add_modifier(name, "ring", Modifier::Add(1.5));
                stats.check_known();
            }
            let read = Applied::of(&stats);
            assert_eq!(read, four_gets(&stats), "mask {mask:04b}, {count} others");
            assert_eq!(Applied::from_known(&stats.known), read, "kept");
            for (bit, value) in [
                read.move_speed,
                read.max_health,
                read.cooldown_rate,
                read.damage,
            ]
            .into_iter()
            .enumerate()
            {
                let held = mask & (1 << bit) != 0;
                assert_eq!(
                    value,
                    held.then_some(bases[bit] + 1.5),
                    "mask {mask:04b}, {count} others, stat {bit}"
                );
            }
        }
    }
}

#[test]
fn well_known_scan_an_id_under_another_name_reads_by_name() {
    // FNV-1a 64 meets no collision among short names, so the test gives a
    // stat a well-known ID by hand: `armor` under `damage`'s, with and
    // without the real one beside it.
    for real in [false, true] {
        let mut stats = Stats::new()
            .with("armor", 7.0)
            .with(Stats::MOVE_SPEED, 30.0);
        if real {
            stats = stats.with(Stats::DAMAGE, 3.0);
        }
        let at = stats.search("armor").unwrap();
        stats.stats[at].id = StatId::DAMAGE;
        let read = Applied::of(&stats);
        assert_eq!(read, four_gets(&stats), "real: {real}");
        assert_eq!(read.damage, real.then_some(3.0), "never armor's 7");
        assert_eq!(read.move_speed, Some(30.0));
        // The kept read takes the same fallback.
        stats.refresh_known();
        assert_eq!(Applied::from_known(&stats.known), read, "real: {real}");
    }
}

#[test]
fn well_known_scan_stats_apply_writes_what_get_reads_through_each_writer() {
    let (mut world, mut schedule) = rig();
    let shape = crate::HitShape::circle(4.0);
    let full = world.spawn_with((
        PlatformerController::new(200.0, 600.0),
        Health::new(5.0),
        Cooldown::new(1.0),
        Hitbox::new(shape, 1.0),
        Stats::new()
            .with("armor", 1.0)
            .with(Stats::COOLDOWN_RATE, 2.0)
            .with(Stats::DAMAGE, 3.0)
            .with(Stats::MAX_HEALTH, 8.0)
            .with(Stats::MOVE_SPEED, 40.0)
            .with("zeal", 1.0),
    ));
    let some = world.spawn_with((
        PlatformerController::new(200.0, 600.0),
        Health::new(5.0),
        Cooldown::new(1.0),
        Hitbox::new(shape, 1.0),
        Stats::new().with("food", 0.5).with(Stats::DAMAGE, 2.0),
    ));
    let none = world.spawn_with((
        PlatformerController::new(200.0, 600.0),
        Health::new(5.0),
        Cooldown::new(1.0),
        Hitbox::new(shape, 1.0),
        Stats::new().with("food", 0.5).with("rest", 0.8),
    ));
    let check = |world: &World, at: &str| {
        for entity in [full, some, none] {
            let stats = world.get::<Stats>(entity).unwrap();
            assert_eq!(Applied::of(stats), four_gets(stats), "{at}");
            stats.check_known();
            assert_eq!(Applied::from_known(&stats.known), four_gets(stats), "{at}");
            let run = world.get::<PlatformerController>(entity).unwrap();
            assert_eq!(
                run.run_speed(),
                stats.get(Stats::MOVE_SPEED).unwrap_or(200.0),
                "{at}: run speed"
            );
            let health = world.get::<Health>(entity).unwrap();
            assert_eq!(
                health.max(),
                stats.get(Stats::MAX_HEALTH).unwrap_or(5.0),
                "{at}: max health"
            );
            let cooldown = world.get::<Cooldown>(entity).unwrap();
            assert_eq!(
                cooldown.rate(),
                stats.get(Stats::COOLDOWN_RATE).unwrap_or(1.0),
                "{at}: cooldown rate"
            );
            let hitbox = world.get::<Hitbox>(entity).unwrap();
            assert_eq!(
                hitbox.damage(),
                stats.get(Stats::DAMAGE).unwrap_or(1.0),
                "{at}: damage"
            );
        }
    };
    step(&mut world, &mut schedule);
    check(&world, "spawned");

    let stats = world.get_mut::<Stats>(full).unwrap();
    stats.set_base(Stats::MOVE_SPEED, 55.0);
    stats.add_modifier(Stats::MAX_HEALTH, "ring", Modifier::Pct(0.5));
    step(&mut world, &mut schedule);
    check(&world, "a base and a modifier");

    world
        .get_mut::<Stats>(some)
        .unwrap()
        .set_base(Stats::COOLDOWN_RATE, 0.5);
    let stats = world.get_mut::<Stats>(none).unwrap();
    stats.add_line(Stats::DAMAGE, "blade", Line::new(Modifier::Add(4.0)));
    step(&mut world, &mut schedule);
    check(&world, "a stat added and a line kept for a missing one");

    world
        .get_mut::<Stats>(none)
        .unwrap()
        .set_base(Stats::DAMAGE, 1.0);
    step(&mut world, &mut schedule);
    check(&world, "the missing one added, taking its line");

    assert_eq!(
        world
            .get_mut::<Stats>(full)
            .unwrap()
            .remove_modifiers("ring"),
        1
    );
    world.get_mut::<Stats>(some).unwrap().add_modifier(
        Stats::DAMAGE,
        "curse",
        Modifier::Override(0.0),
    );
    step(&mut world, &mut schedule);
    check(&world, "a modifier removed and an override");
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "stats_apply's one-pass read differs")]
fn well_known_scan_a_well_known_name_under_another_id_fails_the_check() {
    // The control: the pass takes an ID it misses for a name the holder
    // lacks, which holds because a stat's ID is its name's. A `damage`
    // under `armor`'s ID breaks that, and the check against the four
    // searches by name fails.
    let mut stats = Stats::new().with(Stats::DAMAGE, 3.0);
    let at = stats.search(Stats::DAMAGE).unwrap();
    stats.stats[at].id = StatId::of("armor");
    let _ = Applied::of(&stats);
}

/// A named change, boxed for [`known_changes`]' table.
type Change = (&'static str, Box<dyn Fn(&mut Stats)>);

fn named(what: &'static str, change: impl Fn(&mut Stats) + 'static) -> Change {
    (what, Box::new(change))
}

/// Each change a holder's stats take, as the kit makes them: every
/// mutator, the sim's mirror, the curve paths and the load.
fn known_changes() -> Vec<Change> {
    let blasts = TagFilter::new().all(["hit.blast"]);
    let aura = blasts.clone();
    let life = DataRef::inline(Curve::new([(1.0, 40.0), (38.0, 410.0)]));
    let speed = DataRef::inline(Curve::new([(1.0, 50.0), (10.0, 95.0)]));
    vec![
        named("a well-known stat comes", |s| {
            s.set_base(Stats::MAX_HEALTH, 100.0);
        }),
        named("a base replaced", |s| s.set_base(Stats::MOVE_SPEED, 90.0)),
        named("a modifier", |s| {
            assert!(s.add_modifier(Stats::MOVE_SPEED, "haste", Modifier::Pct(0.5)));
        }),
        named("a modifier on a stat it lacks", |s| {
            assert!(!s.add_modifier(Stats::DAMAGE, "blade", Modifier::Add(1.0)));
        }),
        named("a line kept for a stat it lacks", |s| {
            s.add_line(Stats::DAMAGE, "blade", Line::new(Modifier::Add(4.0)));
        }),
        named("the stat comes and takes its line", |s| {
            s.set_base(Stats::DAMAGE, 1.0);
        }),
        named("an unscoped line on a held stat", |s| {
            s.add_line(
                Stats::DAMAGE,
                "passive:edge",
                Line::new(Modifier::Pct(0.25)),
            );
        }),
        named("a scoped line", move |s| {
            s.add_line(
                Stats::MOVE_SPEED,
                "base",
                Line::new(Modifier::Mul(0.5)).with(blasts.clone()),
            );
        }),
        named("a line counted per a primary", |s| {
            s.add_line_per(
                Stats::MAX_HEALTH,
                "base",
                Line::new(Modifier::Add(2.0)),
                Per::new("vigour", 1.0),
            );
        }),
        named("the primary moves", |s| s.set_base("vigour", 25.0)),
        named("a modifier on the primary", |s| {
            assert!(s.add_modifier("vigour", "passive:ring", Modifier::Add(5.0)));
        }),
        named("the sim's mirror of the primary", |s| {
            assert!(s.set_base_id(StatId::of("vigour"), 30.0));
        }),
        named("the sim's mirror, unchanged", |s| {
            assert!(s.set_base_id(StatId::of("vigour"), 30.0));
        }),
        named("the sim's mirror of a well-known stat", |s| {
            assert!(s.set_base_id(StatId::MOVE_SPEED, 70.0));
        }),
        named("the sim's mirror of a stat it lacks", |s| {
            assert!(!s.set_base_id(StatId::COOLDOWN_RATE, 2.0));
        }),
        named("a clamp", |s| {
            *s = std::mem::take(s).with_bounds("vigour", 0.0, 20.0);
        }),
        named("a curve base", move |s| {
            s.keep_curve(Stats::MAX_HEALTH, life.clone(), 0);
        }),
        named("the curve read", |s| s.set_curve_base(0, Some(410.0), 38)),
        named("the curve met without a read", |s| {
            s.set_curve_base(0, None, 39);
        }),
        named("a second curve", move |s| {
            s.keep_curve(Stats::MOVE_SPEED, speed.clone(), 1);
        }),
        named("the sim's mirror drops a curve", |s| {
            assert!(s.set_base_id(StatId::MOVE_SPEED, 60.0));
        }),
        named("a base by hand drops the last", |s| {
            s.set_base(Stats::MAX_HEALTH, 7.0);
        }),
        named("the sources under a prefix go", |s| {
            assert_eq!(s.remove_modifiers_under("passive:"), 2);
        }),
        named("a source goes", |s| {
            assert_eq!(s.remove_modifiers("haste"), 1);
        }),
        named("the lines from base go", |s| {
            assert_eq!(s.remove_modifiers("base"), 2);
        }),
        named("a source it lacks", |s| {
            assert_eq!(s.remove_modifiers("none"), 0);
        }),
        named("a scoped line alone", move |s| {
            s.add_line(
                Stats::MOVE_SPEED,
                "aura",
                Line::new(Modifier::Add(3.0)).with(aura.clone()),
            );
        }),
        named("the scoped line goes alone", |s| {
            assert_eq!(s.remove_modifiers("aura"), 1);
        }),
        named("a source given its line again takes its old place", |s| {
            for (source, to) in [("worn", 70.0), ("later", 65.0)] {
                assert!(s.add_modifier(Stats::MOVE_SPEED, source, Modifier::Override(to)));
            }
            let places = s.places_of("worn");
            assert_eq!(s.remove_modifiers("worn"), 1);
            assert!(s.add_modifier(Stats::MOVE_SPEED, "worn", Modifier::Override(75.0)));
            assert_eq!(s.get(Stats::MOVE_SPEED), Some(75.0));
            s.put_back("worn", &places);
            assert_eq!(s.get(Stats::MOVE_SPEED), Some(65.0));
        }),
        named("both of them go", |s| {
            assert_eq!(s.remove_modifiers("worn"), 1);
            assert_eq!(s.remove_modifiers("later"), 1);
        }),
        // No per line and no curve from here: a game stat's change alone
        // leaves `known` as it was.
        named("the sim's mirror of a game stat alone", |s| {
            assert!(s.set_base_id(StatId::of("vigour"), 12.0));
        }),
        named("a modifier on a game stat alone", |s| {
            assert!(s.add_modifier("vigour", "plate", Modifier::Add(1.0)));
        }),
        named("an unscoped line on a game stat alone", |s| {
            s.add_line("vigour", "plate", Line::new(Modifier::Pct(0.5)));
        }),
        named("a game stat's modifiers go alone", |s| {
            assert_eq!(s.remove_modifiers("plate"), 2);
        }),
        named("a game stat comes alone", |s| s.set_base("luck", 1.0)),
        named("a stat loaded with a curve", |s| {
            *s = serde_json::from_value(json!({
                "max_health": { "curve": [[1, 5], [11, 55]] },
                "damage": { "base": 2.0 }
            }))
            .unwrap();
        }),
        named("its stand-in read", |s| s.set_curve_base(0, Some(30.0), 6)),
    ]
}

#[test]
fn known_follows_every_change() {
    // A `Vec` and a `Box` take half the bytes on a 32-bit target.
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        std::mem::size_of::<Stats>(),
        64,
        "the kept reads fill the line the stats left"
    );
    let empty = Stats::new();
    empty.check_known();
    assert_eq!(Applied::from_known(&empty.known), Applied::default());
    let mut stats = Stats::new()
        .with("vigour", 20.0)
        .with(Stats::MOVE_SPEED, 80.0)
        .with("armor", 2.0)
        .with_bounds("armor", 0.0, 10.0);
    stats.check_known();
    for (what, change) in known_changes() {
        change(&mut stats);
        stats.check_known();
        assert_eq!(
            Applied::from_known(&stats.known),
            four_gets(&stats),
            "{what}"
        );
        assert_eq!(stats.known.curved, stats.has_curves(), "{what}");
        stats.clone().check_known();
        let back: Stats = serde_json::from_value(serde_json::to_value(&stats).unwrap()).unwrap();
        back.check_known();
        if !stats.has_curves() {
            // A curve base saves its curve and loads a stand-in.
            assert_eq!(back, stats, "{what}");
        }
    }
    assert_eq!(
        stats.get(Stats::MAX_HEALTH),
        Some(30.0),
        "the stand-in read"
    );
    assert!(stats.known.curved);
}

#[test]
fn every_stats_mutator_has_a_known_case() {
    // Release builds never check `known` against the stats: each public and
    // crate mutator of `Stats` meets `known_follows_every_change`, so one
    // that skips `refresh_known` fails there. `known` reads no revision.
    let source = include_str!("../foundation/stats.rs");
    let tests = include_str!("stats.rs");
    let from = tests.find("fn known_changes()").unwrap();
    let to = tests
        .find("fn stats_apply_writes_through_every_change()")
        .unwrap();
    let cases = &tests[from..to];
    let mut inside = false;
    let mut seen = Vec::new();
    for line in source.lines() {
        if line == "impl Stats {" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line == "}" {
            break;
        }
        let line = line.trim_start();
        let Some(rest) = line
            .strip_prefix("pub fn ")
            .or_else(|| line.strip_prefix("pub(crate) fn "))
        else {
            continue;
        };
        let Some((name, args)) = rest.split_once('(') else {
            continue;
        };
        if !(args.starts_with("&mut self") || args.starts_with("mut self"))
            || name == "set_revision"
        {
            continue;
        }
        assert!(
            cases.contains(&format!(".{name}(")),
            "`Stats::{name}` changes the stats with no case in `known_changes`"
        );
        seen.push(name);
    }
    // The scan itself still finds them: nine when this test was written.
    assert!(seen.len() >= 9, "the scan found {seen:?}");
}

#[test]
fn stats_apply_writes_through_every_change() {
    // Each change met by a step, so the write's check reads the kept
    // reads against `get` on every one.
    let (mut world, mut schedule) = rig();
    let shape = crate::HitShape::circle(4.0);
    let holder = world.spawn_with((
        PlatformerController::new(200.0, 600.0),
        Health::new(5.0),
        Cooldown::new(1.0),
        Hitbox::new(shape, 1.0),
        Stats::new()
            .with("vigour", 20.0)
            .with(Stats::MOVE_SPEED, 80.0),
    ));
    step(&mut world, &mut schedule);
    for (what, change) in known_changes() {
        change(world.get_mut::<Stats>(holder).unwrap());
        step(&mut world, &mut schedule);
        let stats = world.get::<Stats>(holder).unwrap();
        stats.check_known();
        // An item keeps its last speed once the stat is gone.
        if let Some(speed) = stats.get(Stats::MOVE_SPEED) {
            let run = world.get::<PlatformerController>(holder).unwrap();
            assert_eq!(run.run_speed(), speed, "{what}");
        }
    }
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "stats_apply's kept read differs")]
fn a_stale_kept_read_fails_stats_applys_check() {
    // A change that missed `refresh_known`, made by hand.
    let (mut world, mut schedule) = rig();
    let mut stats = Stats::new().with(Stats::DAMAGE, 3.0);
    stats.known.values[3] = 4.0;
    world.spawn_with((stats,));
    step(&mut world, &mut schedule);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "stats_apply's kept curve flag differs")]
fn a_stale_curve_flag_fails_stats_applys_check() {
    let (mut world, mut schedule) = rig();
    let mut stats = Stats::new().with(Stats::DAMAGE, 3.0);
    stats.known.curved = true;
    world.spawn_with((stats,));
    step(&mut world, &mut schedule);
}
