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
