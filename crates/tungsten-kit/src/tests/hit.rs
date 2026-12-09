use super::*;
use serde_json::json;
use tungsten_core::{ComponentRegistry, Stage, Transform};

use crate::foundation::tags::TagsPlugin;
use crate::{DespawnOutsidePlugin, StayInViewPlugin, WrapPlugin};

/// A World with hit shapes and the tags `team.enemy` and `damage.fire`.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy", "damage.fire"])
        .build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn check(world: &World, name: &str, value: &serde_json::Value) -> Result<(), String> {
    world
        .resource::<ComponentRegistry>()
        .check_in(name, value, world)
        .map_err(|e| e.to_string())
}

/// A World with hit shapes, health and the damage types `physical.slash`
/// and `elemental.fire` declared.
fn typed_rig() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy", "physical.slash", "elemental.fire"])
        .build(&mut schedule, &mut world);
    crate::HealthPlugin.build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "physical.slash": {}, "elemental.fire": {} })).unwrap();
    world
        .resource_mut::<tungsten_core::DataRegistry>()
        .insert("game", types);
    world
}

#[test]
fn damage_takes_a_number_or_a_map_and_names_the_field_in_errors() {
    let world = typed_rig();
    let shape = json!({ "circle": 4 });
    let hitbox = |extra: serde_json::Value| {
        let mut value = json!({ "shape": shape });
        value
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        check(&world, HITBOX, &value)
    };
    assert!(hitbox(json!({ "damage": 2 })).is_ok());
    let typed = json!({
        "damage": { "physical.slash": 8, "elemental.fire": 4 },
        "pen": { "elemental": 0.25 },
        "convert": [{ "from": "physical", "to": "elemental.fire", "pct": 0.5 }]
    });
    assert!(hitbox(typed.clone()).is_ok());
    for (extra, error) in [
        (
            json!({ "damage": -1 }),
            "component `hitbox`, field `damage`: must be finite and >= 0 (got -1)",
        ),
        (
            json!({ "damage": { "physical.slash": -1 } }),
            "component `hitbox`, field `damage.physical.slash`: must be finite and >= 0 (got -1)",
        ),
        (
            json!({ "damage": { "physical.blunt": 2 } }),
            "component `hitbox`, field `damage.physical.blunt`: unknown damage type `physical.blunt`",
        ),
        (
            json!({ "damage": 1, "pen": { "chaos": 0.5 } }),
            "component `hitbox`, field `pen.chaos`: unknown damage type `chaos`",
        ),
        (
            json!({ "damage": 1, "convert": [{ "from": "physical.slash", "to": "physical", "pct": 0.5 }] }),
            "component `hitbox`, field `convert.0.to`: unknown damage type `physical`",
        ),
        (
            json!({ "damage": 1, "pen": { "elemental": 2 } }),
            "component `hitbox`, field `pen`: elemental: points must be in [0, 1] (got 2)",
        ),
    ] {
        assert_eq!(hitbox(extra).unwrap_err(), error);
    }
    assert!(hitbox(json!({ "damage": "lots" })).is_err());
    assert!(hitbox(json!({ "damage": { "Physical": 1 } })).is_err());

    // A map's parts come in type-name order, its sum the damage.
    let mut value = typed;
    value["shape"] = shape.clone();
    let def: HitboxDef = serde_json::from_value(value).unwrap();
    let spellblade = def.build(&SpawnContext::new(&World::new(), Transform::default()));
    assert_eq!(spellblade.damage(), 12.0);
    let parts: Vec<(f32, Vec<&str>)> = spellblade
        .parts()
        .iter()
        .map(|part| (part.amount(), part.tags().iter().collect()))
        .collect();
    assert_eq!(
        parts,
        [(4.0, vec!["elemental.fire"]), (8.0, vec!["physical.slash"])]
    );
    assert_eq!(
        spellblade.penetration(),
        Some(&Penetration::new().with_points("elemental", 0.25))
    );
    assert_eq!(
        spellblade.conversion(),
        Some(&Conversion::new().with_rule("physical", "elemental.fire", 0.5))
    );
    assert_eq!(
        spellblade.inspect_rows()[1].1,
        "12 of elemental.fire 4, physical.slash 8"
    );

    // A save keeps the damage and the parts, and reads back whole.
    let saved = serde_json::to_value(&spellblade).unwrap();
    assert_eq!(saved["damage"], json!(12.0));
    assert_eq!(
        saved["parts"],
        json!([
            { "tags": ["elemental.fire"], "amount": 4.0 },
            { "tags": ["physical.slash"], "amount": 8.0 }
        ])
    );
    assert_eq!(serde_json::from_value::<Hitbox>(saved).unwrap(), spellblade);
    assert!(
        serde_json::from_value::<Hitbox>(
            json!({ "shape": shape, "damage": 1, "parts": [{ "amount": 0 }] })
        )
        .is_err(),
        "a save's parts hold one above 0"
    );
}

#[test]
fn a_map_beside_tags_or_an_all_zero_map_fails() {
    let world = typed_rig();
    let refused = [
        json!({ "shape": { "circle": 4 }, "damage": { "physical.slash": 2 }, "tags": ["elemental.fire"] }),
        json!({ "shape": { "circle": 4 }, "damage": { "physical.slash": 0, "elemental.fire": 0 } }),
        json!({ "shape": { "circle": 4 }, "damage": {} }),
    ];
    for value in &refused {
        assert!(check(&world, HITBOX, value).is_err(), "{value}");
    }
    let beside = check(&world, HITBOX, &refused[0]).unwrap_err();
    assert!(beside.contains("may not sit beside it"), "{beside}");
    assert!(
        check(
            &world,
            HITBOX,
            &json!({ "shape": { "circle": 4 }, "damage": { "physical.slash": 2, "elemental.fire": 0 }, "tags": [] })
        )
        .is_ok(),
        "an empty `tags` and a part of 0 beside one above 0"
    );
    let panics = |f: fn()| std::panic::catch_unwind(f).is_err();
    assert!(panics(|| {
        let _ = Hitbox::new(HitShape::circle(1.0), 1.0).with_parts([]);
    }));
    assert!(panics(|| {
        let _ = Hitbox::new(HitShape::circle(1.0), 1.0).with_parts([DamagePart::new(0.0)]);
    }));
}

#[test]
fn a_hit_shape_reads_one_form_within_its_bounds() {
    assert_eq!(
        serde_json::from_value::<HitShape>(json!({ "aabb": [6, 3] })).unwrap(),
        HitShape::aabb(Vec2::new(6.0, 3.0))
    );
    assert_eq!(
        serde_json::to_value(HitShape::circle(MAX_EXTENT)).unwrap(),
        json!({ "circle": 16384.0 })
    );
    for bad in [
        json!({}),
        json!({ "circle": 0 }),
        json!({ "circle": 16385 }),
        json!({ "aabb": [6, -1] }),
        json!({ "circle": 2, "aabb": [1, 1] }),
        json!({ "kind": "circle", "radius": 2 }),
    ] {
        assert!(
            serde_json::from_value::<HitShape>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    assert_eq!(HitShape::circle(8.0).summary(), "circle 8");
    assert_eq!(HitShape::aabb(Vec2::new(6.0, 3.0)).summary(), "box 6 x 3");
}

#[test]
fn a_hitbox_saves_its_fields_but_not_its_targets() {
    let mut world = World::new();
    let target = world.spawn();
    let mut sword = Hitbox::new(HitShape::circle(4.0), 2.0)
        .with_tags(Tags::new(["damage.fire"]))
        .with_knockback(100.0);
    sword.hit.push(target);
    assert!(sword.has_hit(target));
    let saved = serde_json::to_value(&sword).unwrap();
    assert_eq!(
        saved,
        json!({
            "shape": { "circle": 4.0 }, "offset": [0.0, 0.0], "damage": 2.0,
            "tags": ["damage.fire"], "filter": {}, "knockback": 100.0
        })
    );
    let loaded: Hitbox = serde_json::from_value(saved).unwrap();
    assert!(!loaded.has_hit(target), "a fresh activation");
    sword.rearm();
    assert_eq!(loaded, sword);
    for bad in [
        json!({ "shape": { "circle": 4 }, "damage": -1 }),
        json!({ "shape": { "circle": 4 }, "damage": 1, "knockback": -5 }),
        json!({ "shape": { "circle": 4 }, "damage": 1, "offset": [20000, 0] }),
        json!({ "shape": { "circle": 4 }, "damage": 1, "spin": true }),
    ] {
        assert!(
            serde_json::from_value::<Hitbox>(bad.clone()).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn the_damage_stat_writes_only_a_valid_damage() {
    let mut hitbox = Hitbox::new(HitShape::circle(4.0), 2.0);
    hitbox.set_damage(5.0);
    assert_eq!(hitbox.damage(), 5.0);
    hitbox.set_damage(-1.0);
    hitbox.set_damage(f32::NAN);
    assert_eq!(hitbox.damage(), 5.0);
}

#[test]
fn the_scene_forms_check_their_fields_and_tags() {
    let (world, _) = rig();
    assert!(
        check(
            &world,
            HITBOX,
            &json!({ "shape": { "aabb": [6, 3] }, "offset": [8, 0], "damage": 2, "tags": ["damage.fire"], "filter": { "all": ["team.enemy"] }, "knockback": 300 })
        )
        .is_ok()
    );
    assert_eq!(
        check(
            &world,
            HITBOX,
            &json!({ "shape": { "circle": 4 }, "damage": 1, "tags": ["damage.acid"] })
        )
        .unwrap_err(),
        "component `hitbox`, field `tags.0`: unknown tag `damage.acid`"
    );
    assert_eq!(
        check(
            &world,
            HITBOX,
            &json!({ "shape": { "circle": 4 }, "damage": 1, "filter": { "all": ["team.foe"] } })
        )
        .unwrap_err(),
        "component `hitbox`, field `filter.all.0`: unknown tag `team.foe`"
    );
    for bad in [
        json!({ "damage": 1 }),
        json!({ "shape": { "circle": 4 } }),
        json!({ "shape": { "circle": 4 }, "damage": 1, "tags": ["Fire"] }),
        json!({ "shape": { "circle": -4 }, "damage": 1 }),
    ] {
        assert!(check(&world, HITBOX, &bad).is_err(), "{bad}");
    }
    assert!(
        check(
            &world,
            HURTBOX,
            &json!({ "shape": { "circle": 8 }, "offset": [0, -4] })
        )
        .is_ok()
    );
    assert!(
        check(
            &world,
            HURTBOX,
            &json!({ "shape": { "circle": 8 }, "radius": 3 })
        )
        .is_err()
    );
}

#[test]
fn the_plugin_registers_the_queue_the_grid_and_the_tick_before_the_corrections() {
    let (world, schedule) = rig();
    assert!(world.has_event::<Struck>());
    assert_eq!(schedule.stage_of(HIT_GRID), Some(Stage::FixedUpdate));
    assert_eq!(
        schedule.len(),
        9,
        "the seven anchors, the grid and the tick"
    );
    let mut world = World::new();
    let mut schedule = Schedule::new();
    DespawnOutsidePlugin.build(&mut schedule, &mut world);
    WrapPlugin.build(&mut schedule, &mut world);
    StayInViewPlugin.build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let order: Vec<&str> = schedule.names(Stage::FixedUpdate).collect();
    let at = |name: &str| order.iter().position(|n| *n == name).unwrap();
    for later in ["despawn_outside", "wrap", "stay_in_view"] {
        assert!(
            at(HIT_GRID) < at(HITBOX_TICK) && at(HITBOX_TICK) < at(later),
            "{order:?}"
        );
    }
}

#[test]
fn a_hurtbox_and_a_struck_read_back_what_they_were_built_with() {
    let mut world = World::new();
    let (hitter, target) = (world.spawn(), world.spawn());
    let body = Hurtbox::new(HitShape::circle(8.0)).with_offset(Vec2::new(0.0, -4.0));
    assert_eq!(
        (body.shape(), body.offset()),
        (HitShape::circle(8.0), Vec2::new(0.0, -4.0))
    );
    let struck = Struck::new(hitter, target, Vec2::ONE, 2.0);
    assert_eq!(
        (struck.entity, struck.target, struck.position, struck.amount),
        (hitter, target, Vec2::ONE, 2.0)
    );
}

#[test]
#[should_panic(expected = "radius must be finite and in (0, 16384]")]
fn a_zero_circle_panics() {
    let _ = HitShape::circle(0.0);
}

#[test]
#[should_panic(expected = "each half extent must be finite and in (0, 16384]")]
fn a_huge_box_panics() {
    let _ = HitShape::aabb(Vec2::new(1.0, 20_000.0));
}

#[test]
#[should_panic(expected = "offset must be finite and within ±16384")]
fn a_far_offset_panics() {
    let _ = Hurtbox::new(HitShape::circle(1.0)).with_offset(Vec2::new(16_385.0, 0.0));
}

#[test]
#[should_panic(expected = "damage must be finite and >= 0")]
fn a_negative_hitbox_damage_panics() {
    let _ = Hitbox::new(HitShape::circle(1.0), -1.0);
}

#[test]
#[should_panic(expected = "speed must be finite and >= 0")]
fn a_nan_hitbox_knockback_panics() {
    let _ = Hitbox::new(HitShape::circle(1.0), 1.0).with_knockback(f32::NAN);
}

/// A World running hitboxes, stats and the damage pipeline at 1/60 s steps,
/// with `types` declared as tags and as damage types.
fn hit_rig(types: &[&str]) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(tungsten_core::Time::new());
    world.insert_resource(tungsten_core::CommandBuffer::new());
    let mut schedule = Schedule::new();
    crate::TagsPlugin::new()
        .with_tags(types.iter().copied())
        .build(&mut schedule, &mut world);
    crate::HealthPlugin.build(&mut schedule, &mut world);
    crate::StatsPlugin::new().build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let entry: serde_json::Map<String, serde_json::Value> = types
        .iter()
        .map(|name| ((*name).to_owned(), serde_json::json!({})))
        .collect();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(serde_json::Value::Object(entry)).unwrap();
    world
        .resource_mut::<tungsten_core::DataRegistry>()
        .insert("game", types);
    (world, schedule)
}

/// One fixed step of 1/60 s.
fn fixed_step(world: &mut World, schedule: &mut Schedule) {
    world
        .resource_mut::<tungsten_core::Time>()
        .advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
}

/// Each part sent so far: its amount and its kinds by name.
fn parts_sent(world: &World) -> Vec<(f32, Vec<&str>)> {
    world
        .resource::<tungsten_core::EventQueue<crate::DamagedPart>>()
        .iter()
        .map(|part| (part.amount, part.kinds.names(world)))
        .collect()
}

fn typed(amount: f32, name: &str) -> DamagePart {
    DamagePart::new(amount).with_tags(Tags::new([name]))
}

/// A target at the origin: a hurtbox of radius 8 and plenty of health.
fn target(world: &mut World) -> Entity {
    world.spawn_with((
        tungsten_core::Transform::from_position(Vec2::ZERO),
        Hurtbox::new(HitShape::circle(8.0)),
        crate::Health::new(1000.0),
    ))
}

#[test]
fn a_typed_hitbox_queues_its_parts_split_to_its_damage() {
    let (mut world, mut schedule) = hit_rig(&["fire", "slash"]);
    target(&mut world);
    let blade = world.spawn_with((
        tungsten_core::Transform::from_position(Vec2::ZERO),
        Hitbox::new(HitShape::circle(4.0), 0.0)
            .with_parts([typed(4.0, "fire"), typed(8.0, "slash")]),
    ));
    fixed_step(&mut world, &mut schedule);
    assert_eq!(
        parts_sent(&world),
        [(4.0, vec!["fire"]), (8.0, vec!["slash"])],
        "the parts as they are at their sum"
    );
    world.insert(blade, crate::Stats::new().with(crate::Stats::DAMAGE, 6.0));
    world.get_mut::<Hitbox>(blade).unwrap().rearm();
    // Both of the queue's windows, so only the next hit's parts are read.
    world.flush_events();
    world.flush_events();
    fixed_step(&mut world, &mut schedule);
    assert_eq!(world.get::<Hitbox>(blade).unwrap().damage(), 6.0);
    assert_eq!(
        parts_sent(&world),
        [(2.0, vec!["fire"]), (4.0, vec!["slash"])],
        "split to the stat's 6 by their proportions"
    );
    assert_eq!(
        world.get::<Hitbox>(blade).unwrap().parts()[1].amount(),
        8.0,
        "the base parts stay"
    );
}

#[test]
fn a_zero_damage_stat_makes_a_typed_hitbox_a_trigger_and_its_return_restores_the_parts() {
    let (mut world, mut schedule) = hit_rig(&["fire", "slash"]);
    target(&mut world);
    let mut stats = crate::Stats::new().with(crate::Stats::DAMAGE, 12.0);
    stats.add_modifier(crate::Stats::DAMAGE, "dull", crate::Modifier::Mul(0.0));
    let blade = world.spawn_with((
        tungsten_core::Transform::from_position(Vec2::ZERO),
        Hitbox::new(HitShape::circle(4.0), 0.0)
            .with_parts([typed(4.0, "fire"), typed(8.0, "slash")]),
        stats,
    ));
    fixed_step(&mut world, &mut schedule);
    let struck: Vec<f32> = world
        .resource::<tungsten_core::EventQueue<Struck>>()
        .iter()
        .map(|hit| hit.amount)
        .collect();
    assert_eq!(struck, [0.0], "a trigger: the hit lands");
    assert!(parts_sent(&world).is_empty(), "and nothing is hurt");
    world
        .get_mut::<crate::Stats>(blade)
        .unwrap()
        .remove_modifiers("dull");
    world.get_mut::<Hitbox>(blade).unwrap().rearm();
    // Both of the queue's windows, so only the next hit's parts are read.
    world.flush_events();
    world.flush_events();
    fixed_step(&mut world, &mut schedule);
    assert_eq!(
        parts_sent(&world),
        [(4.0, vec!["fire"]), (8.0, vec!["slash"])],
        "the stat's return restores the parts"
    );
}

/// A World with hit shapes, health, time and the tag `team.enemy`.
fn windowed_rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy"])
        .build(&mut schedule, &mut world);
    crate::HealthPlugin.build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

#[test]
fn a_windowed_hitbox_hits_only_while_armed() {
    use tungsten_core::physics::{Position, PrevPosition};

    for (dt, steps) in [(1.0 / 60.0, 6), (1.0 / 30.0, 3)] {
        let (mut world, mut schedule) = windowed_rig();
        // Three steps' window at 1/60, which is 0.05 s; the same at 1/30
        // is a step and a half, so two steps land.
        let window = 3.0 / 60.0;
        let placed = |world: &mut World, rest: Box<dyn FnOnce(&mut World) -> Entity>| rest(world);
        let turret = placed(
            &mut world,
            Box::new(move |world| {
                world.spawn_with((
                    Position(Vec2::ZERO),
                    PrevPosition(Vec2::ZERO),
                    Hitbox::new(HitShape::circle(40.0), 1.0).with_window(window),
                ))
            }),
        );
        let target = world.spawn_with((
            Position(Vec2::new(10.0, 0.0)),
            PrevPosition(Vec2::new(10.0, 0.0)),
            Hurtbox::new(HitShape::circle(4.0)),
            crate::Health::new(100.0),
        ));
        let run = |world: &mut World, schedule: &mut Schedule| {
            world.resource_mut::<Time>().advance_frame(dt);
            schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
            world.flush_events();
        };
        for _ in 0..3 {
            run(&mut world, &mut schedule);
        }
        assert_eq!(
            world.get::<crate::Health>(target).unwrap().current(),
            100.0,
            "disarmed, nothing lands"
        );
        assert!(!world.get::<Hitbox>(turret).unwrap().is_armed());
        world.get_mut::<Hitbox>(turret).unwrap().arm();
        let mut hits = Vec::new();
        for _ in 0..steps {
            run(&mut world, &mut schedule);
            hits.push(world.get::<crate::Health>(target).unwrap().current());
            // Each step a fresh target may be hit: the activation is one
            // hit per target, so rearm without opening the window.
            world.get_mut::<Hitbox>(turret).unwrap().rearm();
        }
        let expected: Vec<f32> = match dt {
            dt if dt < 1.0 / 50.0 => vec![99.0, 98.0, 97.0, 97.0, 97.0, 97.0],
            _ => vec![99.0, 98.0, 98.0],
        };
        assert_eq!(hits, expected, "at dt {dt}");
        assert!(
            !world.get::<Hitbox>(turret).unwrap().is_armed(),
            "closed again"
        );
        // `rearm` alone opens no window; `arm` does, and the save carries both.
        world.get_mut::<Hitbox>(turret).unwrap().rearm();
        assert!(!world.get::<Hitbox>(turret).unwrap().is_armed());
        world.get_mut::<Hitbox>(turret).unwrap().arm();
        let saved = serde_json::to_value(world.get::<Hitbox>(turret).unwrap()).unwrap();
        assert_eq!(saved["window"].as_f64().unwrap() as f32, window);
        assert_eq!(saved["armed_left"].as_f64().unwrap() as f32, window);
        let read: Hitbox = serde_json::from_value(saved).unwrap();
        assert!(read.is_armed());
        assert_eq!(read.window(), Some(window));
    }
    // An unwindowed hitbox saves neither field and is always armed.
    let plain = Hitbox::new(HitShape::circle(4.0), 1.0);
    let saved = serde_json::to_value(&plain).unwrap();
    assert!(saved.get("window").is_none() && saved.get("armed_left").is_none());
    assert!(plain.is_armed());
    assert!(
        serde_json::from_value::<Hitbox>(
            json!({ "shape": { "circle": 4 }, "damage": 1, "window": 0 })
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<Hitbox>(
            json!({ "shape": { "circle": 4 }, "damage": 1, "armed_left": -1 })
        )
        .is_err()
    );
    let (world, _) = windowed_rig();
    assert!(
        check(
            &world,
            HITBOX,
            &json!({ "shape": { "circle": 4 }, "damage": 1, "window": 0.2 })
        )
        .is_ok()
    );
    assert!(
        check(
            &world,
            HITBOX,
            &json!({ "shape": { "circle": 4 }, "damage": 1, "window": -1 })
        )
        .is_err()
    );
    let rows = Hitbox::new(HitShape::circle(4.0), 1.0)
        .with_window(0.2)
        .inspect_rows();
    assert_eq!(rows[2].1, "0 targets, disarmed (0.20 s window)");
}

#[test]
fn a_loaded_hitbox_given_its_targets_hits_none_again() {
    use tungsten_core::physics::{Position, PrevPosition};

    // A sword's swing over two targets in its reach, then a third.
    let run = |named_again: bool| -> Vec<f32> {
        let (mut world, mut schedule) = windowed_rig();
        let sword = world.spawn_with((
            Position(Vec2::ZERO),
            PrevPosition(Vec2::ZERO),
            Hitbox::new(HitShape::circle(30.0), 1.0).with_window(0.5),
        ));
        let mut targets: Vec<Entity> = [10.0, -10.0]
            .into_iter()
            .map(|x| {
                world.spawn_with((
                    Position(Vec2::new(x, 0.0)),
                    PrevPosition(Vec2::new(x, 0.0)),
                    Hurtbox::new(HitShape::circle(4.0)),
                    crate::Health::new(100.0),
                ))
            })
            .collect();
        world.get_mut::<Hitbox>(sword).unwrap().arm();
        fixed_step(&mut world, &mut schedule);
        let hitbox = world.get::<Hitbox>(sword).unwrap();
        assert_eq!(hitbox.hit_targets(), targets.as_slice(), "in the order hit");
        // The game's save: the hitbox, and its targets by the game's IDs.
        let ids: Vec<usize> = hitbox
            .hit_targets()
            .iter()
            .map(|hit| targets.iter().position(|target| target == hit).unwrap())
            .collect();
        let mut loaded: Hitbox =
            serde_json::from_value(serde_json::to_value(hitbox).unwrap()).unwrap();
        assert!(loaded.hit_targets().is_empty() && loaded.is_armed());
        if named_again {
            // Named twice, kept once.
            loaded.set_hit_targets(ids.iter().chain(&ids).map(|&id| targets[id]));
            assert_eq!(loaded.hit_targets(), targets.as_slice());
        }
        world.insert(sword, loaded);
        // A third steps into the reach while the window runs.
        targets.push(world.spawn_with((
            Position(Vec2::new(0.0, 20.0)),
            PrevPosition(Vec2::new(0.0, 20.0)),
            Hurtbox::new(HitShape::circle(4.0)),
            crate::Health::new(100.0),
        )));
        for _ in 0..10 {
            fixed_step(&mut world, &mut schedule);
        }
        targets
            .iter()
            .map(|&target| world.get::<crate::Health>(target).unwrap().current())
            .collect()
    };
    assert_eq!(run(true), [99.0, 99.0, 99.0], "each once in the activation");
    assert_eq!(
        run(false),
        [98.0, 98.0, 99.0],
        "unnamed: a fresh activation"
    );
}

#[test]
fn a_hitbox_a_skill_arms_strikes_from_its_delivery_for_that_activation_alone() {
    use tungsten_core::{CommandBuffer, DataRef, Time, Transform};

    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    crate::KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(["fire"]))
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "fire": {} })).unwrap();
    world
        .resource_mut::<tungsten_core::DataRegistry>()
        .insert("types", types);
    let swing = crate::Ability::new()
        .with_payload(crate::Payload::Hitbox(0.05))
        .with_skill(crate::Skill::new().with_damage("fire", 7.0, 7.0));
    let knight = world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Hitbox::new(HitShape::circle(4.0), 1.0).with_window(0.05),
        crate::Abilities::new().with(DataRef::inline(swing)),
    ));
    let dummy = world.spawn_with((
        Transform::from_position(Vec2::new(2.0, 0.0)),
        Hurtbox::new(HitShape::circle(4.0)),
        crate::Health::new(100.0),
    ));
    let step = |world: &mut World, schedule: &mut Schedule| {
        world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
        let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
        world.flush_reusing(&mut commands);
        world.insert_resource(commands);
    };
    let health = |world: &World| world.get::<crate::Health>(dummy).unwrap().current();
    assert_eq!(
        crate::use_ability(&mut world, knight, "#0"),
        crate::Used::Used
    );
    step(&mut world, &mut schedule);
    assert_eq!(health(&world), 93.0, "the skill's 7, not the hitbox's 1");
    for _ in 0..6 {
        step(&mut world, &mut schedule);
    }
    world.get_mut::<Hitbox>(knight).unwrap().arm_for(0.05);
    step(&mut world, &mut schedule);
    assert_eq!(
        health(&world),
        92.0,
        "a later activation the skill did not arm: its own 1"
    );
}

/// `entity`'s hitbox's shape and offset as the runner places them.
fn placed_on(world: &World, entity: Entity) -> (tungsten_core::physics::Shape, Vec2) {
    placed(world, entity, world.get::<Hitbox>(entity).unwrap())
}

fn facing_to(direction: Vec2) -> crate::Facing {
    let mut facing = crate::Facing::new();
    facing.face(direction);
    facing
}

fn near(a: Vec2, b: Vec2) -> bool {
    (a - b).length() < 1e-4
}

#[test]
fn a_hitbox_mirrors_and_turns_with_its_facing() {
    use tungsten_core::physics::Shape;
    use tungsten_core::{EventQueue, Transform};
    let (mut world, mut schedule) = hit_rig(&["fire"]);
    let swing =
        Hitbox::new(HitShape::aabb(Vec2::new(10.0, 4.0)), 1.0).with_offset(Vec2::new(16.0, -2.0));
    let wide = Shape::Aabb {
        half_extents: Vec2::new(10.0, 4.0),
    };
    let tall = Shape::Aabb {
        half_extents: Vec2::new(4.0, 10.0),
    };
    let knight = world.spawn_with((
        Transform::from_position(Vec2::new(100.0, 0.0)),
        swing.clone().mirrored(),
        facing_to(Vec2::X),
    ));
    assert_eq!(placed_on(&world, knight), (wide, Vec2::new(16.0, -2.0)));
    world
        .get_mut::<crate::Facing>(knight)
        .unwrap()
        .face(Vec2::NEG_X);
    assert_eq!(placed_on(&world, knight), (wide, Vec2::new(-16.0, -2.0)));
    let warden = world.spawn_with((
        Transform::from_position(Vec2::new(500.0, 0.0)),
        swing.turned(),
        facing_to(Vec2::X),
    ));
    for (direction, shape, offset) in [
        (Vec2::X, wide, Vec2::new(16.0, -2.0)),
        (Vec2::Y, tall, Vec2::new(2.0, 16.0)),
        (Vec2::NEG_X, wide, Vec2::new(-16.0, 2.0)),
        (Vec2::NEG_Y, tall, Vec2::new(-2.0, -16.0)),
    ] {
        world
            .get_mut::<crate::Facing>(warden)
            .unwrap()
            .face(direction);
        let (got_shape, got_offset) = placed_on(&world, warden);
        assert_eq!(got_shape, shape, "{direction}");
        assert!(near(got_offset, offset), "{direction}: {got_offset}");
    }
    // The runner swings by the side faced: a target on the knight's left is
    // missed facing right and hit facing left.
    let target = world.spawn_with((
        Transform::from_position(Vec2::new(84.0, 0.0)),
        Hurtbox::new(HitShape::circle(4.0)),
        crate::Health::new(10.0),
    ));
    world
        .get_mut::<crate::Facing>(knight)
        .unwrap()
        .face(Vec2::X);
    fixed_step(&mut world, &mut schedule);
    let struck = |world: &World| {
        world
            .resource::<EventQueue<Struck>>()
            .iter()
            .filter(|hit| hit.entity == knight && hit.target == target)
            .count()
    };
    assert_eq!(struck(&world), 0, "facing right, its swing is on the right");
    world
        .get_mut::<crate::Facing>(knight)
        .unwrap()
        .face(Vec2::NEG_X);
    fixed_step(&mut world, &mut schedule);
    assert_eq!(struck(&world), 1, "facing left, mirrored onto the target");
}

#[test]
fn a_hitbox_without_facing_keeps_its_offset() {
    use tungsten_core::Transform;
    let (mut world, _) = rig();
    let swing = Hitbox::new(HitShape::circle(4.0), 1.0).with_offset(Vec2::new(16.0, -2.0));
    // A mirrored hitbox on an entity without a Facing, and a plain one on an
    // entity facing left: each as written.
    let bare = world.spawn_with((Transform::default(), swing.clone().mirrored()));
    let plain = world.spawn_with((Transform::default(), swing.clone(), facing_to(Vec2::NEG_X)));
    for entity in [bare, plain] {
        assert_eq!(placed_on(&world, entity).1, Vec2::new(16.0, -2.0));
    }
    // A save writes `facing` only when set; the scene names it or refuses.
    let saved = serde_json::to_value(&swing).unwrap();
    assert!(
        saved.get("facing").is_none(),
        "a plain hitbox keeps its bytes"
    );
    let turned = swing.turned();
    let saved = serde_json::to_value(&turned).unwrap();
    assert_eq!(saved["facing"], "turn");
    assert_eq!(serde_json::from_value::<Hitbox>(saved).unwrap(), turned);
    let scene = |facing: &str| json!({ "shape": { "circle": 4 }, "damage": 1, "facing": facing });
    assert!(check(&world, HITBOX, &scene("mirror")).is_ok());
    assert!(check(&world, HITBOX, &scene("turn")).is_ok());
    assert!(check(&world, HITBOX, &scene("flip")).is_err());
}

/// `rig`'s World with prefabs and the sprite `knight` noted: anchored at
/// its feet `(16, 32)`, its `hurt` box `[8, 4, 16, 28]` and its `blade`
/// box `[24, 12, 12, 6]`.
fn boxed_rig() -> World {
    let (mut world, _) = rig();
    let mut assets = tungsten_core::AssetRegistry::new();
    assets.note_sprite_shape(
        "knight",
        Some([16.0, 32.0]),
        std::collections::BTreeMap::new(),
        std::collections::BTreeMap::from([
            ("hurt".to_owned(), [8.0, 4.0, 16.0, 28.0]),
            ("blade".to_owned(), [24.0, 12.0, 12.0, 6.0]),
        ]),
    );
    world.insert_resource(assets);
    world.insert_resource(tungsten_core::PrefabRegistry::new());
    world
}

fn boxed_prefab(world: &mut World, id: &str, value: serde_json::Value) {
    let data: tungsten_core::PrefabData = serde_json::from_value(value).unwrap();
    world
        .resource_mut::<tungsten_core::PrefabRegistry>()
        .insert(id.to_owned(), data);
}

#[test]
fn a_hurtbox_and_a_hitbox_take_their_sprites_boxes() {
    use tungsten_core::physics::Shape;
    let mut world = boxed_rig();
    let knight = json!({
        "sprite": { "asset_id": "knight" },
        "components": {
            "hurtbox": { "box": "hurt" },
            "hitbox": { "box": "blade", "damage": 2, "facing": "mirror" }
        }
    });
    boxed_prefab(&mut world, "knight", knight.clone());
    let mut giant = knight;
    giant["scale"] = json!([2.0, 2.0]);
    boxed_prefab(&mut world, "giant", giant);

    // Half each box's size, at its centre less the anchor.
    let knight = world.spawn_prefab("knight", [100.0, 0.0]).unwrap();
    let hurtbox = world.get::<Hurtbox>(knight).unwrap();
    assert_eq!(
        (hurtbox.shape, hurtbox.offset),
        (HitShape::aabb(Vec2::new(8.0, 14.0)), Vec2::new(0.0, -14.0))
    );
    let blade = Shape::Aabb {
        half_extents: Vec2::new(6.0, 3.0),
    };
    assert_eq!(placed_on(&world, knight), (blade, Vec2::new(14.0, -17.0)));
    // `facing: mirror` mirrors the box's offset while it faces left.
    world.insert(knight, facing_to(Vec2::NEG_X));
    assert_eq!(placed_on(&world, knight), (blade, Vec2::new(-14.0, -17.0)));

    // Both times the spawn's scale.
    let giant = world.spawn_prefab("giant", [0.0, 0.0]).unwrap();
    let hurtbox = world.get::<Hurtbox>(giant).unwrap();
    assert_eq!(
        (hurtbox.shape, hurtbox.offset),
        (HitShape::aabb(Vec2::new(16.0, 28.0)), Vec2::new(0.0, -28.0))
    );
    let blade = Shape::Aabb {
        half_extents: Vec2::new(12.0, 6.0),
    };
    assert_eq!(placed_on(&world, giant), (blade, Vec2::new(28.0, -34.0)));
}

#[test]
fn a_box_takes_the_place_of_shape_and_offset_and_names_its_sprites_box() {
    let mut world = boxed_rig();
    for (value, error) in [
        (
            json!({ "box": "hurt", "shape": { "circle": 4 } }),
            "`box` takes the place of `shape`: give one of them",
        ),
        (
            json!({ "box": "hurt", "offset": [1, 0] }),
            "`offset` is a `shape`'s: a `box` sits where its sprite draws it",
        ),
        (json!({}), "missing field `shape`, or `box` in its place"),
    ] {
        let got = check(&world, HURTBOX, &value).unwrap_err();
        assert!(got.contains(error), "{value}: {got}");
    }
    // A scene entry's has no sprite to read.
    let got = check(&world, HURTBOX, &json!({ "box": "hurt" })).unwrap_err();
    assert!(
        got.ends_with("unknown box `hurt` (no sprite to read it from)"),
        "{got}"
    );
    // A prefab's names the box, the sprite and the nearest box.
    boxed_prefab(
        &mut world,
        "squire",
        json!({
            "sprite": { "asset_id": "knight" },
            "components": { "hitbox": { "box": "blad", "damage": 1 } }
        }),
    );
    let got = world
        .spawn_prefab("squire", [0.0, 0.0])
        .unwrap_err()
        .to_string();
    assert!(
        got.contains("unknown box `blad` of sprite `knight`; did you mean `blade`?"),
        "{got}"
    );
}

#[test]
fn an_off_hitbox_hits_nothing() {
    use tungsten_core::{EventQueue, Transform};
    let (mut world, mut schedule) = hit_rig(&["fire"]);
    target(&mut world);
    let mut swing = Hitbox::new(HitShape::circle(4.0), 2.0).with_window(0.1);
    swing.set_on(false);
    let blade = world.spawn_with((Transform::from_position(Vec2::ZERO), swing));
    world.get_mut::<Hitbox>(blade).unwrap().arm();
    let struck = |world: &World| world.resource::<EventQueue<Struck>>().iter().count();
    for _ in 0..12 {
        fixed_step(&mut world, &mut schedule);
    }
    assert_eq!(struck(&world), 0, "off: armed, it hits nothing");
    let hitbox = world.get::<Hitbox>(blade).unwrap();
    assert!(!hitbox.is_on() && hitbox.is_armed(), "its window kept");
    world.get_mut::<Hitbox>(blade).unwrap().set_on(true);
    fixed_step(&mut world, &mut schedule);
    assert_eq!(struck(&world), 1, "on again, its kept window hits");
    // An always-armed one off hits nothing either.
    let mut aura = Hitbox::new(HitShape::circle(4.0), 2.0);
    aura.set_on(false);
    world.spawn_with((Transform::from_position(Vec2::ZERO), aura.clone()));
    world.flush_events();
    world.flush_events();
    fixed_step(&mut world, &mut schedule);
    assert_eq!(struck(&world), 0);
    // A save writes `on` only when off; the scene names it.
    let saved = serde_json::to_value(&aura).unwrap();
    assert_eq!(saved["on"], false);
    assert_eq!(serde_json::from_value::<Hitbox>(saved).unwrap(), aura);
    let plain = serde_json::to_value(Hitbox::new(HitShape::circle(4.0), 2.0)).unwrap();
    assert!(plain.get("on").is_none(), "an on hitbox keeps its bytes");
    let (world, _) = rig();
    let scene = json!({ "shape": { "circle": 4 }, "damage": 1, "on": false });
    assert!(check(&world, HITBOX, &scene).is_ok());
}

#[test]
fn a_live_credit_credits_a_live_source_alone() {
    // Each case's blade, of 3 damage, on a target: whom its hit credits,
    // its caster's case and whether its credit is live.
    let credit = |caster: &str, live: bool| -> (Option<Entity>, Entity, Entity) {
        let (mut world, mut schedule) = hit_rig(&[]);
        let victim = target(&mut world);
        let mage = world.spawn_with((crate::Health::new(10.0),));
        let mut hitbox = Hitbox::new(HitShape::circle(4.0), 3.0);
        if live {
            hitbox = hitbox.with_live_credit();
        }
        assert_eq!(hitbox.credits_live(), live);
        let blade = world.spawn_with((tungsten_core::Transform::from_position(Vec2::ZERO), hitbox));
        if caster != "none" {
            world.insert(blade, crate::Source::new(mage));
        }
        match caster {
            "dead" => assert_eq!(crate::kill(&mut world, mage), crate::Hit::Killed),
            "despawned" => world.despawn(mage),
            _ => {}
        }
        fixed_step(&mut world, &mut schedule);
        let sources: Vec<Option<Entity>> = world
            .resource::<tungsten_core::EventQueue<crate::DamagedPart>>()
            .iter()
            .filter(|part| part.entity == victim)
            .map(|part| part.source)
            .collect();
        assert_eq!(sources.len(), 1, "{caster}, live {live}: one hit");
        (sources[0], mage, blade)
    };
    let (got, mage, _) = credit("live", true);
    assert_eq!(got, Some(mage), "a live source credited");
    for caster in ["dead", "despawned", "none"] {
        let (got, _, blade) = credit(caster, true);
        assert_eq!(got, None, "{caster}: nobody");
        assert_ne!(got, Some(blade), "{caster}: never the hitbox");
    }
    // The default credit as before: its source, dead or alive, else itself.
    let (got, mage, _) = credit("dead", false);
    assert_eq!(got, Some(mage));
    let (got, _, blade) = credit("none", false);
    assert_eq!(got, Some(blade));
    // Saved and read as data: `credit` left out at its default.
    let plain = Hitbox::new(HitShape::circle(4.0), 3.0);
    assert!(
        serde_json::to_value(&plain)
            .unwrap()
            .get("credit")
            .is_none()
    );
    let live = plain.clone().with_live_credit();
    let saved = serde_json::to_value(&live).unwrap();
    assert_eq!(saved["credit"], json!("live"));
    assert_eq!(serde_json::from_value::<Hitbox>(saved).unwrap(), live);
    let (world, _) = rig();
    let components = world.resource::<ComponentRegistry>();
    let scene = |credit: serde_json::Value| {
        let def = json!({ "shape": { "circle": 4 }, "damage": 1, "credit": credit });
        components.check_in("hitbox", &def, &world)
    };
    assert!(scene(json!("live")).is_ok() && scene(json!("source")).is_ok());
    assert!(scene(json!("anyone")).is_err());
}

/// A `Floors` table: layer `world` (0) the base, `world_1` (1) floor 1's
/// copy of it.
fn floors_table(world: &mut World) {
    use tungsten_core::{Above, Floors, PhysicsLayers, insert_floors};
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(world, table));
}

#[test]
fn two_floors_a_hitbox_misses_a_hurtbox_one_floor_down() {
    use tungsten_core::set_floor;
    // A blade on floor 1 over a target on each floor: under a table it
    // strikes floor 1's alone; without one, both.
    for table in [false, true] {
        let (mut world, mut schedule) = hit_rig(&[]);
        if table {
            floors_table(&mut world);
        }
        let below = target(&mut world);
        let above = target(&mut world);
        set_floor(&mut world, above, 1);
        let blade = world.spawn_with((
            tungsten_core::Transform::from_position(Vec2::ZERO),
            Hitbox::new(HitShape::circle(4.0), 2.0),
        ));
        set_floor(&mut world, blade, 1);
        fixed_step(&mut world, &mut schedule);
        let mut struck: Vec<Entity> = world
            .resource::<tungsten_core::EventQueue<Struck>>()
            .iter()
            .map(|struck| struck.target)
            .collect();
        struck.sort_by_key(|entity| entity.id());
        let want = if table {
            vec![above]
        } else {
            vec![below, above]
        };
        assert_eq!(struck, want, "table {table}");
    }
}
