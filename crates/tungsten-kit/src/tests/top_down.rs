use super::*;
use crate::{KIT_INTENT, KIT_MOVE, KIT_OVERLAP, KIT_REACT, KIT_RESOLVE, KIT_TICK};
use serde_json::json;
use tungsten_core::Stage;
use tungsten_core::physics::{
    Collider, PHYSICS_PREV_SNAPSHOT, PHYSICS_STEP, PhysicsPlugin, Position, RigidBodyBundle,
};
use tungsten_core::{Bundle, ComponentRegistry, PrefabData, PrefabRegistry, Time};

const DT: f32 = 1.0 / 60.0;

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        world.resource_mut::<Time>().advance_frame(DT);
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    }
}

fn position(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

fn mover_at(world: &mut World, at: Vec2, direction: Vec2) -> Entity {
    let mut mover = TopDownMover::new(120.0);
    mover.set_direction(direction);
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(10.0))).with((mover,)),
    )
}

#[test]
fn the_plugin_runs_between_the_snapshot_and_the_step() {
    let (_, schedule) = rig();
    assert_eq!(
        schedule.names(Stage::FixedUpdate).collect::<Vec<_>>(),
        [
            PHYSICS_PREV_SNAPSHOT,
            KIT_TICK,
            KIT_INTENT,
            KIT_MOVE,
            TOP_DOWN_MOVER,
            PHYSICS_STEP,
            KIT_OVERLAP,
            KIT_RESOLVE,
            KIT_REACT
        ]
    );
}

#[test]
fn a_speed_set_to_zero_stands_it_still_and_a_bad_one_is_ignored() {
    let (mut world, mut schedule) = rig();
    let mover = mover_at(&mut world, Vec2::ZERO, Vec2::X);
    world.get_mut::<TopDownMover>(mover).unwrap().set_speed(0.0);
    steps(&mut world, &mut schedule, 10);
    assert_eq!(position(&world, mover), Vec2::ZERO);
    let state = world.get_mut::<TopDownMover>(mover).unwrap();
    state.set_speed(f32::NAN);
    state.set_speed(-5.0);
    assert_eq!(state.speed, 0.0);
    state.set_speed(60.0);
    steps(&mut world, &mut schedule, 2);
    assert!(position(&world, mover).x > 0.0);
}

#[test]
fn spawned_against_a_wall_it_never_enters_it_and_slides_along() {
    let (mut world, mut schedule) = rig();
    world.spawn_with(RigidBodyBundle::r#static(
        Position::new(110.0, 0.0),
        Collider::aabb(Vec2::new(10.0, 500.0)),
    ));
    let entity = mover_at(&mut world, Vec2::new(90.0, 0.0), Vec2::new(1.0, -1.0));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(position(&world, entity), Vec2::new(90.0, 0.0));
    for _ in 0..30 {
        steps(&mut world, &mut schedule, 1);
        assert!(position(&world, entity).x <= 90.0);
    }
    let up = 120.0 * std::f32::consts::FRAC_1_SQRT_2 * 30.0 * DT;
    assert!((position(&world, entity).y + up).abs() < 0.01);
}

#[test]
fn it_stops_short_of_a_box_in_its_way() {
    let (mut world, mut schedule) = rig();
    world.spawn_with(RigidBodyBundle::r#static(
        Position::new(0.0, 100.0),
        Collider::aabb(Vec2::splat(20.0)),
    ));
    let entity = mover_at(&mut world, Vec2::ZERO, Vec2::Y);
    steps(&mut world, &mut schedule, 60);
    let at = position(&world, entity);
    assert_eq!(at.x, 0.0);
    assert!(at.y <= 70.0 && at.y > 69.9, "{at}");
    assert!(world.get::<Velocity>(entity).unwrap().0.length() < 0.01);
}

#[test]
fn it_moves_freely_at_its_speed() {
    let (mut world, mut schedule) = rig();
    let entity = mover_at(&mut world, Vec2::ZERO, Vec2::new(-0.5, 0.0));
    steps(&mut world, &mut schedule, 11);
    let at = position(&world, entity);
    assert!((at.x + 60.0 * 10.0 * DT).abs() < 0.01, "{at}");
    assert_eq!(world.get::<Velocity>(entity).unwrap().0.y, 0.0);
}

#[test]
fn the_direction_is_normalized_past_one_and_stops_when_not_finite() {
    let mut mover = TopDownMover::new(50.0);
    mover.set_direction(Vec2::new(3.0, 4.0));
    assert!((mover.direction() - Vec2::new(0.6, 0.8)).length() < 1e-6);
    mover.set_direction(Vec2::new(0.3, 0.0));
    assert_eq!(mover.direction(), Vec2::new(0.3, 0.0));
    mover.set_direction(Vec2::new(f32::NAN, 1.0));
    assert_eq!(mover.direction(), Vec2::ZERO);
}

#[test]
fn a_body_that_is_not_kinematic_is_skipped() {
    let (mut world, mut schedule) = rig();
    let mut mover = TopDownMover::new(120.0);
    mover.set_direction(Vec2::X);
    let entity = world.spawn_with(
        RigidBodyBundle::r#static(Position::new(0.0, 0.0), Collider::aabb(Vec2::splat(10.0)))
            .with((mover,)),
    );
    steps(&mut world, &mut schedule, 3);
    assert!(!world.get::<TopDownMover>(entity).unwrap().started);
    assert_eq!(position(&world, entity), Vec2::ZERO);
}

#[test]
#[should_panic(expected = "speed must be finite and > 0")]
fn a_negative_speed_panics() {
    let _ = TopDownMover::new(-1.0);
}

/// A bodiless mover at 120 px/s with `rates` (acceleration, deceleration)
/// heading along `direction`.
fn bodiless(world: &mut World, rates: (Option<f32>, Option<f32>), direction: Vec2) -> Entity {
    let mut mover = TopDownMover::new(120.0);
    if let Some(rate) = rates.0 {
        mover = mover.with_acceleration(rate);
    }
    if let Some(rate) = rates.1 {
        mover = mover.with_deceleration(rate);
    }
    mover.set_direction(direction);
    world.spawn_with((
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
        Velocity(Vec2::ZERO),
        mover,
    ))
}

fn velocity(world: &World, entity: Entity) -> Vec2 {
    world.get::<Velocity>(entity).unwrap().0
}

fn steer(world: &mut World, entity: Entity, direction: Vec2) {
    world
        .get_mut::<TopDownMover>(entity)
        .unwrap()
        .set_direction(direction);
}

fn close(a: Vec2, b: Vec2) -> bool {
    (a - b).length() < 1e-3
}

#[test]
fn acceleration_ramps_to_speed() {
    let (mut world, mut schedule) = rig();
    // 1,800 px/s² gains 30 px/s a step at 1/60 s.
    let mut mover = TopDownMover::new(120.0).with_acceleration(1800.0);
    mover.set_direction(Vec2::X);
    let entity = world.spawn_with(
        RigidBodyBundle::kinematic(Position(Vec2::ZERO), Collider::aabb(Vec2::splat(10.0)))
            .with((mover,)),
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(
        velocity(&world, entity),
        Vec2::ZERO,
        "the first step is still"
    );
    for expected in [30.0, 60.0, 90.0, 120.0, 120.0, 120.0] {
        steps(&mut world, &mut schedule, 1);
        assert!(
            close(velocity(&world, entity), Vec2::new(expected, 0.0)),
            "{} for {expected}",
            velocity(&world, entity)
        );
    }
    let rows = world.get::<TopDownMover>(entity).unwrap().inspect_rows();
    let names: Vec<_> = rows.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        [
            "speed",
            "direction",
            "acceleration",
            "deceleration",
            "velocity"
        ]
    );
    assert_eq!(rows[2].1, "1800.0");
    assert_eq!(rows[3].1, "none");
}

#[test]
fn deceleration_ramps_to_rest() {
    let (mut world, mut schedule) = rig();
    // 2,400 px/s² sheds 40 px/s a step.
    let entity = bodiless(&mut world, (None, Some(2400.0)), Vec2::X);
    steps(&mut world, &mut schedule, 2);
    assert!(close(velocity(&world, entity), Vec2::new(120.0, 0.0)));
    steer(&mut world, entity, Vec2::ZERO);
    let mut at = position(&world, entity).x;
    for expected in [80.0, 40.0, 0.0, 0.0] {
        steps(&mut world, &mut schedule, 1);
        assert!(
            close(velocity(&world, entity), Vec2::new(expected, 0.0)),
            "{} for {expected}",
            velocity(&world, entity)
        );
        let now = position(&world, entity).x;
        assert!(
            (now - at - expected * DT).abs() < 1e-3,
            "it slides by its velocity"
        );
        at = now;
    }
}

#[test]
fn an_unset_rate_is_instant() {
    let (mut world, mut schedule) = rig();
    // Only a deceleration: it starts at full speed at once.
    let decelerating = bodiless(&mut world, (None, Some(600.0)), Vec2::Y);
    // Only an acceleration: it stops at once.
    let accelerating = bodiless(&mut world, (Some(600.0), None), Vec2::Y);
    // Neither: as before the rates, with the rows it had.
    let plain = bodiless(&mut world, (None, None), Vec2::Y);
    steps(&mut world, &mut schedule, 1);
    assert!(close(velocity(&world, decelerating), Vec2::new(0.0, 120.0)));
    assert!(close(velocity(&world, accelerating), Vec2::new(0.0, 10.0)));
    assert!(close(velocity(&world, plain), Vec2::new(0.0, 120.0)));
    steps(&mut world, &mut schedule, 20);
    for entity in [decelerating, accelerating, plain] {
        steer(&mut world, entity, Vec2::ZERO);
    }
    steps(&mut world, &mut schedule, 1);
    assert!(close(velocity(&world, decelerating), Vec2::new(0.0, 110.0)));
    assert_eq!(velocity(&world, accelerating), Vec2::ZERO);
    assert_eq!(velocity(&world, plain), Vec2::ZERO);
    let rows = world.get::<TopDownMover>(plain).unwrap().inspect_rows();
    assert_eq!(rows.len(), 2, "no rate, no new rows: {rows:?}");
}

#[test]
fn a_turn_accelerates_through_the_new_direction() {
    let (mut world, mut schedule) = rig();
    let entity = bodiless(&mut world, (Some(1800.0), None), Vec2::X);
    steps(&mut world, &mut schedule, 4);
    assert!(close(velocity(&world, entity), Vec2::new(120.0, 0.0)));
    // A reversal passes through rest at 30 px/s a step.
    steer(&mut world, entity, -Vec2::X);
    for expected in [90.0, 60.0, 30.0, 0.0, -30.0, -60.0, -90.0, -120.0, -120.0] {
        steps(&mut world, &mut schedule, 1);
        assert!(
            close(velocity(&world, entity), Vec2::new(expected, 0.0)),
            "{} for {expected}",
            velocity(&world, entity)
        );
    }
    // A right angle cuts the corner: slower mid-turn, then full speed.
    steer(&mut world, entity, Vec2::Y);
    let mut slowest = f32::MAX;
    for _ in 0..6 {
        let before = velocity(&world, entity);
        steps(&mut world, &mut schedule, 1);
        let now = velocity(&world, entity);
        assert!(
            now.x >= before.x - 1e-3 && now.y >= before.y - 1e-3,
            "{before} → {now}"
        );
        assert!((now - before).length() <= 30.0 + 1e-3);
        slowest = slowest.min(now.length());
    }
    assert!(close(velocity(&world, entity), Vec2::new(0.0, 120.0)));
    assert!(slowest < 100.0, "{slowest}");
}

#[test]
fn a_lower_speed_stat_is_approached_at_the_acceleration() {
    let (mut world, mut schedule) = rig();
    let entity = bodiless(&mut world, (Some(1800.0), Some(2400.0)), Vec2::X);
    steps(&mut world, &mut schedule, 4);
    assert!(close(velocity(&world, entity), Vec2::new(120.0, 0.0)));
    // What a `move_speed` stat writes: half the speed.
    world
        .get_mut::<TopDownMover>(entity)
        .unwrap()
        .set_speed(60.0);
    for expected in [90.0, 60.0, 60.0] {
        steps(&mut world, &mut schedule, 1);
        assert!(
            close(velocity(&world, entity), Vec2::new(expected, 0.0)),
            "{} for {expected}",
            velocity(&world, entity)
        );
    }
}

#[test]
fn a_wall_absorbs_the_kept_velocity() {
    let (mut world, mut schedule) = rig();
    // The wall's left face is at x 100; the mover's right face starts at 70.
    world.spawn_with(RigidBodyBundle::r#static(
        Position::new(110.0, 0.0),
        Collider::aabb(Vec2::new(10.0, 500.0)),
    ));
    let mut mover = TopDownMover::new(120.0).with_acceleration(1800.0);
    mover.set_direction(Vec2::X);
    let entity = world.spawn_with(
        RigidBodyBundle::kinematic(Position::new(60.0, 0.0), Collider::aabb(Vec2::splat(10.0)))
            .with((mover,)),
    );
    steps(&mut world, &mut schedule, 60);
    assert!(position(&world, entity).x <= 90.0 && position(&world, entity).x > 89.9);
    assert!(velocity(&world, entity).length() < 0.01);
    assert!(
        world.get::<TopDownMover>(entity).unwrap().velocity.length() < 0.01,
        "the slid velocity is kept, not the 120 px/s it pushed with"
    );
    // So it leaves the wall from rest.
    steer(&mut world, entity, -Vec2::X);
    steps(&mut world, &mut schedule, 1);
    assert!(close(velocity(&world, entity), Vec2::new(-30.0, 0.0)));
}

#[test]
fn rates_refuse_zero_negative_and_non_finite() {
    for bad in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(
            std::panic::catch_unwind(|| TopDownMover::new(1.0).with_acceleration(bad)).is_err(),
            "acceleration {bad}"
        );
        assert!(
            std::panic::catch_unwind(|| TopDownMover::new(1.0).with_deceleration(bad)).is_err(),
            "deceleration {bad}"
        );
    }
    let (mut world, _) = rig();
    let components = world.resource::<ComponentRegistry>();
    for refused in [
        json!({ "speed": 240, "acceleration": 0 }),
        json!({ "speed": 240, "deceleration": -5 }),
        json!({ "speed": 240, "acceleration": "fast" }),
        json!({ "speed": 240, "friction": 3 }),
    ] {
        assert!(
            components.check("top_down_mover", &refused).is_err(),
            "{refused}"
        );
    }
    let accepted = json!({ "speed": 240, "acceleration": 1800, "deceleration": 2400 });
    assert!(components.check("top_down_mover", &accepted).is_ok());
    let player: PrefabData =
        serde_json::from_value(json!({ "components": { "top_down_mover": accepted } })).unwrap();
    let mut prefabs = PrefabRegistry::new();
    prefabs.insert("player".to_string(), player);
    world.insert_resource(prefabs);
    let entity = world
        .prepare_prefab("player", [0.0, 0.0])
        .unwrap()
        .spawn(&mut world);
    let mover = world.get::<TopDownMover>(entity).unwrap();
    assert_eq!(
        (mover.acceleration, mover.deceleration),
        (Some(1800.0), Some(2400.0))
    );
    let plain: TopDownMoverDef = serde_json::from_value(json!({ "speed": 240 })).unwrap();
    assert_eq!((plain.acceleration, plain.deceleration), (None, None));
    assert_eq!(
        serde_json::to_value(&plain).unwrap(),
        json!({ "speed": 240.0 })
    );
}

#[test]
fn a_loaded_top_down_mover_resumes_from_its_kept_velocity_after_its_still_step() {
    // Mid-turn under an acceleration, mid-stop under a deceleration, and a
    // reversal under both.
    for (rates, turn) in [
        ((Some(600.0), None), Vec2::Y),
        ((None, Some(600.0)), Vec2::ZERO),
        ((Some(600.0), Some(900.0)), -Vec2::X),
    ] {
        let (mut world, mut schedule) = rig();
        let mut mover = TopDownMover::new(120.0);
        if let Some(rate) = rates.0 {
            mover = mover.with_acceleration(rate);
        }
        if let Some(rate) = rates.1 {
            mover = mover.with_deceleration(rate);
        }
        mover.set_direction(Vec2::X);
        let half = Vec2::splat(10.0);
        let entity = world.spawn_with(
            RigidBodyBundle::kinematic(Position(Vec2::ZERO), Collider::aabb(half)).with((mover,)),
        );
        steps(&mut world, &mut schedule, 20);
        steer(&mut world, entity, turn);
        steps(&mut world, &mut schedule, 3);
        let saved = serde_json::to_value(world.get::<TopDownMover>(entity).unwrap()).unwrap();
        assert!(saved.get("filter").is_none() && saved.get("started").is_none());
        let loaded: TopDownMover = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(&loaded).unwrap(),
            saved,
            "the save forms"
        );
        let kept = loaded.velocity;
        assert!(
            kept != Vec2::ZERO && kept != turn * 120.0,
            "mid-turn: {kept}"
        );

        let (mut twin, mut twin_schedule) = rig();
        let at = position(&world, entity);
        let copy = twin.spawn_with(
            RigidBodyBundle::kinematic(Position(at), Collider::aabb(half)).with((loaded,)),
        );
        steps(&mut twin, &mut twin_schedule, 1);
        assert_eq!(position(&twin, copy), at, "its still first step");
        assert_eq!(velocity(&twin, copy), Vec2::ZERO);
        assert_eq!(
            twin.get::<TopDownMover>(copy).unwrap().velocity,
            kept,
            "kept through it"
        );
        for n in 0..12 {
            steps(&mut world, &mut schedule, 1);
            steps(&mut twin, &mut twin_schedule, 1);
            assert_eq!(
                twin.get::<TopDownMover>(copy),
                world.get::<TopDownMover>(entity),
                "{rates:?} step {n}"
            );
            assert_eq!(position(&twin, copy), position(&world, entity), "step {n}");
        }
    }
}

#[test]
fn a_top_down_mover_save_refuses_a_bad_speed_or_rate() {
    let saved = serde_json::to_value(TopDownMover::new(120.0).with_acceleration(1800.0)).unwrap();
    assert_eq!(
        saved,
        json!({
            "speed": 120.0, "direction": [0.0, 0.0], "acceleration": 1800.0,
            "deceleration": null, "velocity": [0.0, 0.0]
        })
    );
    let with = |field: &str, value: serde_json::Value| {
        let mut save = saved.clone();
        save[field] = value;
        serde_json::from_value::<TopDownMover>(save)
    };
    assert!(with("speed", json!(0.0)).is_ok(), "a stat's 0");
    let long = with("direction", json!([3.0, 4.0])).unwrap();
    assert!(
        (long.direction() - Vec2::new(0.6, 0.8)).length() < 1e-6,
        "normalized, as set_direction does"
    );
    for (field, value) in [
        ("speed", json!(-1.0)),
        // Past f32's range: read as infinity.
        ("speed", json!(1e39)),
        ("acceleration", json!(0.0)),
        ("acceleration", json!(1e39)),
        ("deceleration", json!(-5.0)),
        ("direction", json!([1.0])),
        ("velocity", json!([1e39, 0.0])),
        ("friction", json!(3)),
    ] {
        assert!(with(field, value.clone()).is_err(), "{field} = {value}");
    }
    let mut missing = saved.clone();
    missing.as_object_mut().unwrap().remove("velocity");
    assert!(serde_json::from_value::<TopDownMover>(missing).is_err());
}

#[test]
fn a_push_moves_a_mover_by_its_walls() {
    // A wall whose left face is at x 100 and a still mover beside it: a push
    // into the wall stops; along it, it slides; without a rate it lasts one
    // step.
    let (mut world, mut schedule) = rig();
    world.spawn_with(RigidBodyBundle::r#static(
        Position::new(110.0, 0.0),
        Collider::aabb(Vec2::new(10.0, 500.0)),
    ));
    let entity = mover_at(&mut world, Vec2::new(90.0, 0.0), Vec2::ZERO);
    steps(&mut world, &mut schedule, 2);
    world
        .get_mut::<TopDownMover>(entity)
        .unwrap()
        .push(Vec2::new(300.0, 0.0));
    steps(&mut world, &mut schedule, 1);
    let held = position(&world, entity);
    assert!(held.x <= 90.0 && held.y == 0.0, "into the wall: {held}");
    world
        .get_mut::<TopDownMover>(entity)
        .unwrap()
        .push(Vec2::new(300.0, 300.0));
    steps(&mut world, &mut schedule, 1);
    let slid = position(&world, entity);
    assert!(
        slid.x <= 90.0 && (slid.y - held.y - 300.0 * DT).abs() < 1e-3,
        "along the wall: {held} to {slid}"
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(position(&world, entity), slid, "one step without a rate");

    // With a deceleration the push joins the kept velocity, which the rate
    // moves back to rest: 600 px/s² takes 10 px/s a step.
    let (mut world, mut schedule) = rig();
    let mover = TopDownMover::new(120.0).with_deceleration(600.0);
    let entity = world.spawn_with(
        RigidBodyBundle::kinematic(Position::new(0.0, 0.0), Collider::aabb(Vec2::splat(10.0)))
            .with((mover,)),
    );
    steps(&mut world, &mut schedule, 2);
    world
        .get_mut::<TopDownMover>(entity)
        .unwrap()
        .push(Vec2::new(300.0, 0.0));
    for k in 0..5 {
        steps(&mut world, &mut schedule, 1);
        let velocity = world.get::<TopDownMover>(entity).unwrap().velocity();
        let expected = 300.0 - 10.0 * k as f32;
        assert!(
            (velocity.x - expected).abs() < 1e-3 && velocity.y == 0.0,
            "step {k}: {velocity}"
        );
    }

    // A pending push survives a save; an older save loads without one.
    let mut mover = TopDownMover::new(120.0).with_acceleration(400.0);
    mover.push(Vec2::new(-50.0, 25.0));
    let saved = serde_json::to_value(&mover).unwrap();
    assert_eq!(saved["push"], json!([-50.0, 25.0]));
    let loaded: TopDownMover = serde_json::from_value(saved.clone()).unwrap();
    assert_eq!(loaded, mover);
    let mut old = saved;
    old.as_object_mut().unwrap().remove("push");
    let loaded: TopDownMover = serde_json::from_value(old).unwrap();
    assert_eq!(loaded.push, Vec2::ZERO);
    let plain = serde_json::to_value(TopDownMover::new(120.0)).unwrap();
    assert!(plain.get("push").is_none(), "no push written at rest");
}

/// Floors over the physics layers `world`, 0, and its floor-1 copy
/// `world_1`, 1 (redo 8.13), made the World's.
fn floors_table(world: &mut World) {
    use tungsten_core::{Above, Floors, PhysicsLayers, insert_floors};
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(world, table));
}

#[test]
fn another_floor_a_top_down_mover_walks_through_a_floor_0_wall_on_floor_1() {
    use tungsten_core::set_floor;
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    // A floor-0 box whose top is at y 80 and a floor-1 one whose top is at
    // y 180, both in the way down; a mover on each floor at the origin.
    world.spawn_with(RigidBodyBundle::r#static(
        Position::new(0.0, 100.0),
        Collider::aabb(Vec2::splat(20.0)),
    ));
    let upper = world.spawn_with(RigidBodyBundle::r#static(
        Position::new(0.0, 200.0),
        Collider::aabb(Vec2::splat(20.0)),
    ));
    set_floor(&mut world, upper, 1);
    let below = mover_at(&mut world, Vec2::ZERO, Vec2::Y);
    let above = mover_at(&mut world, Vec2::ZERO, Vec2::Y);
    set_floor(&mut world, above, 1);
    steps(&mut world, &mut schedule, 120);
    let (below, above) = (position(&world, below), position(&world, above));
    assert!(
        below.x.abs() < 1e-6 && below.y <= 70.0 && below.y > 69.9,
        "floor 0's box stops floor 0's: {below}"
    );
    assert!(
        above.x.abs() < 1e-6 && above.y <= 170.0 && above.y > 169.9,
        "floor 1's passes it and stops at its own floor's: {above}"
    );
}
