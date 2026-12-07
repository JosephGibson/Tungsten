use glam::Vec2;

use super::*;
use crate::ecs::Entity;
use crate::physics::{BodyKind, PhysicsMaterial};

const DT: f32 = 1.0 / 60.0;

/// A body at `cur` whose last step started at `prev`, drawn at the origin.
fn body_with_history(world: &mut World, prev: Vec2, cur: Vec2) -> Entity {
    world.spawn_with((
        Position(cur),
        PrevPosition(prev),
        Transform::from_position(Vec2::ZERO),
    ))
}

fn body_without_history(world: &mut World, cur: Vec2) -> Entity {
    world.spawn_with((Position(cur), Transform::from_position(Vec2::ZERO)))
}

/// A world whose clock sits `alpha` of a step past its last step.
fn world_at_alpha(alpha: f32) -> World {
    let mut world = World::new();
    let mut time = Time::new();
    time.advance_frame(DT * alpha);
    assert_eq!(time.alpha(), alpha);
    world.insert_resource(time);
    world
}

fn drawn(world: &World, entity: Entity) -> Vec2 {
    world.get::<Transform>(entity).unwrap().position
}

#[test]
fn the_snapshot_copies_position_into_prev_position() {
    let mut world = World::new();
    let body = body_with_history(&mut world, Vec2::ZERO, Vec2::new(3.0, 4.0));
    let bare = body_without_history(&mut world, Vec2::new(5.0, 6.0));
    physics_prev_snapshot(&mut world);
    assert_eq!(
        world.get::<PrevPosition>(body),
        Some(&PrevPosition(Vec2::new(3.0, 4.0)))
    );
    assert_eq!(world.get::<Position>(body), Some(&Position::new(3.0, 4.0)));
    assert!(!world.has::<PrevPosition>(bare));
    assert_eq!(world.get::<Position>(bare), Some(&Position::new(5.0, 6.0)));
}

#[test]
fn the_sync_lerps_a_body_with_history_and_copies_one_without() {
    let mut world = world_at_alpha(0.25);
    let body = body_with_history(&mut world, Vec2::new(0.0, 8.0), Vec2::new(4.0, 0.0));
    let bare = body_without_history(&mut world, Vec2::new(5.0, 6.0));
    physics_sync(&mut world);
    assert_eq!(drawn(&world, body), Vec2::new(1.0, 6.0));
    assert_eq!(drawn(&world, bare), Vec2::new(5.0, 6.0));
    assert_eq!(world.get::<Position>(body), Some(&Position::new(4.0, 0.0)));
    assert_eq!(world.get::<Position>(bare), Some(&Position::new(5.0, 6.0)));
    assert_eq!(
        world.get::<PrevPosition>(body),
        Some(&PrevPosition(Vec2::new(0.0, 8.0)))
    );
}

#[test]
fn at_alpha_zero_the_sync_draws_the_previous_position() {
    let mut world = world_at_alpha(0.0);
    let body = body_with_history(&mut world, Vec2::new(1.5, -2.5), Vec2::new(9.0, 9.0));
    physics_sync(&mut world);
    assert_eq!(drawn(&world, body), Vec2::new(1.5, -2.5));
}

#[test]
fn with_interpolation_off_or_without_time_the_sync_copies() {
    let mut off = world_at_alpha(0.25);
    off.get_resource_mut::<Time>()
        .unwrap()
        .set_interpolate(false);
    let mut timeless = World::new();
    for world in [&mut off, &mut timeless] {
        let body = body_with_history(world, Vec2::ZERO, Vec2::new(4.0, 2.0));
        physics_sync(world);
        assert_eq!(drawn(world, body), Vec2::new(4.0, 2.0));
        assert_eq!(world.get::<Position>(body), Some(&Position::new(4.0, 2.0)));
    }
}

#[test]
fn physics_plugin_alone_resolves_to_the_snapshot_the_step_and_the_sync() {
    let mut schedule = Schedule::new();
    let mut world = World::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    assert_eq!(
        schedule.resolved_text(),
        "startup: -\npre_update: -\nfixed_update: physics_prev_snapshot, physics_step\n\
         update: -\npost_update: physics_sync\n"
    );
}

fn physics_world() -> World {
    let mut world = World::new();
    PhysicsPlugin.build(&mut Schedule::new(), &mut world);
    world
}

/// Spawns `rigid_body: value` at `at` and returns the entity.
fn spawn_body(world: &mut World, at: Vec2, value: &serde_json::Value) -> Entity {
    use crate::component_registry::ComponentRegistry;
    use crate::ecs::CommandBuffer;

    let context = SpawnContext::new(world, Transform::from_position(at));
    let prepared = world
        .resource::<ComponentRegistry>()
        .prepare("rigid_body", value, &context)
        .unwrap();
    let mut buffer = CommandBuffer::new();
    let pending = buffer.spawn();
    prepared.insert_pending(&mut buffer, pending);
    let before: Vec<Entity> = world.query::<Entity>().collect();
    world.flush(buffer);
    world
        .query::<Entity>()
        .find(|entity| !before.contains(entity))
        .unwrap()
}

fn check_error(world: &World, value: &serde_json::Value) -> String {
    world
        .resource::<crate::component_registry::ComponentRegistry>()
        .check("rigid_body", value)
        .expect_err("must fail")
        .to_string()
}

#[test]
fn physics_plugin_registers_the_sensor_event_queue() {
    let world = physics_world();
    assert!(world.has_event::<SensorEntered>());
    assert!(world.has_event::<CollisionEvent>());
}

#[test]
fn the_physics_plugin_registers_position_velocity_and_spin() {
    use crate::save::SaveRegistry;

    let mut world = physics_world();
    let registry = world.resource::<SaveRegistry>().clone();
    assert_eq!(
        registry.component_names().collect::<Vec<_>>(),
        ["position", "spin", "velocity"]
    );
    assert_eq!(registry.component_name::<Position>(), Some("position"));
    assert_eq!(registry.component_name::<Velocity>(), Some("velocity"));
    assert_eq!(registry.component_name::<Spin>(), Some("spin"));

    let body = world.spawn_with((
        Position::new(1.5, -2.0),
        Velocity::new(30.0, 0.25),
        Spin {
            angle: 0.5,
            angular_velocity: -1.0,
            prev_angle: 0.25,
        },
    ));
    let at = crate::save::registry::Holder::Entity(body);
    let value = |world: &World, name: &str| {
        registry.components.entries[name]
            .saved
            .to_value(world, at)
            .unwrap()
            .unwrap()
    };
    assert_eq!(value(&world, "position"), serde_json::json!([1.5, -2.0]));
    assert_eq!(value(&world, "velocity"), serde_json::json!([30.0, 0.25]));
    let spin = value(&world, "spin");
    assert_eq!(
        spin,
        serde_json::json!({ "angle": 0.5, "angular_velocity": -1.0, "prev_angle": 0.25 })
    );

    let copy = world.spawn();
    for name in ["position", "velocity", "spin"] {
        let saved = value(&world, name);
        registry.components.entries[name]
            .saved
            .put(
                &mut world,
                crate::save::registry::Holder::Entity(copy),
                saved,
            )
            .unwrap();
    }
    assert_eq!(world.get::<Position>(copy), world.get::<Position>(body));
    assert_eq!(world.get::<Velocity>(copy), world.get::<Velocity>(body));
    assert_eq!(world.get::<Spin>(copy), world.get::<Spin>(body));
}

#[test]
fn physics_plugin_registers_rigid_body_on_a_bare_world() {
    let world = physics_world();
    let registry = world.resource::<crate::component_registry::ComponentRegistry>();
    assert_eq!(registry.names().collect::<Vec<_>>(), ["rigid_body"]);
}

#[test]
fn a_dynamic_rigid_body_spawns_at_the_transform() {
    let mut world = physics_world();
    let body = spawn_body(
        &mut world,
        Vec2::new(10.0, -20.0),
        &serde_json::json!({
            "kind": "dynamic",
            "shape": { "kind": "circle", "radius": 6.0 },
            "offset": [1.0, 2.0],
            "mass": 2.0,
            "restitution": 0.25
        }),
    );
    assert_eq!(
        world.get::<Position>(body),
        Some(&Position::new(10.0, -20.0))
    );
    assert_eq!(
        world.get::<PrevPosition>(body),
        Some(&PrevPosition(Vec2::new(10.0, -20.0)))
    );
    assert_eq!(world.get::<Velocity>(body), Some(&Velocity::new(0.0, 0.0)));
    assert_eq!(
        world.get::<Collider>(body),
        Some(&Collider::circle(6.0).with_offset(Vec2::new(1.0, 2.0)))
    );
    let rigid = world.get::<RigidBody>(body).unwrap();
    assert_eq!(rigid.kind, crate::physics::BodyKind::Dynamic);
    assert_eq!(rigid.inv_mass, 0.5);
    assert_eq!(rigid.restitution, 0.25);
}

#[test]
fn a_static_rigid_body_has_no_velocity_unless_one_is_given() {
    let mut world = physics_world();
    let still = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({
            "kind": "static",
            "shape": { "kind": "aabb", "half_extents": [8.0, 4.0] }
        }),
    );
    assert!(!world.has::<Velocity>(still));
    assert_eq!(
        world.get::<Collider>(still),
        Some(&Collider::aabb(Vec2::new(8.0, 4.0)))
    );
    assert_eq!(world.get::<RigidBody>(still), Some(&RigidBody::r#static()));
    let moving = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({
            "kind": "static",
            "shape": { "kind": "aabb", "half_extents": [8.0, 4.0] },
            "velocity": [3.0, 0.0]
        }),
    );
    assert_eq!(
        world.get::<Velocity>(moving),
        Some(&Velocity::new(3.0, 0.0))
    );
}

#[test]
fn a_kinematic_rigid_body_spawns_with_a_zero_velocity_unless_one_is_given() {
    let mut world = physics_world();
    let shape = serde_json::json!({ "kind": "aabb", "half_extents": [8.0, 4.0] });
    let still = spawn_body(
        &mut world,
        Vec2::new(3.0, 4.0),
        &serde_json::json!({ "kind": "kinematic", "shape": shape }),
    );
    assert_eq!(world.get::<Velocity>(still), Some(&Velocity::new(0.0, 0.0)));
    assert_eq!(world.get::<RigidBody>(still), Some(&RigidBody::kinematic()));
    assert_eq!(world.get::<Position>(still), Some(&Position::new(3.0, 4.0)));
    assert_eq!(
        world.get::<PrevPosition>(still),
        Some(&PrevPosition(Vec2::new(3.0, 4.0)))
    );
    let moving = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "kinematic", "shape": shape, "velocity": [-5.0, 2.0] }),
    );
    assert_eq!(
        world.get::<Velocity>(moving),
        Some(&Velocity::new(-5.0, 2.0))
    );
}

#[test]
fn a_sensor_rigid_body_spawns_with_a_zero_velocity_and_accepts_restitution() {
    let mut world = physics_world();
    let sensor = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({
            "kind": "sensor",
            "shape": { "kind": "circle", "radius": 6.0 },
            "restitution": 0.5
        }),
    );
    assert_eq!(
        world.get::<Velocity>(sensor),
        Some(&Velocity::new(0.0, 0.0))
    );
    assert_eq!(
        world.get::<RigidBody>(sensor),
        Some(&RigidBody::sensor().with_restitution(0.5))
    );
    assert_eq!(world.get::<Collider>(sensor), Some(&Collider::circle(6.0)));
}

#[test]
fn a_kinematic_body_takes_a_mass() {
    // A kinematic body's `mass` is its reaction mass, which keeps its push;
    // without one it has none. A static body and a sensor refuse one.
    let mut world = physics_world();
    let shape = serde_json::json!({ "kind": "aabb", "half_extents": [8.0, 4.0] });
    let heavy = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "kinematic", "shape": shape, "mass": 4.0 }),
    );
    assert_eq!(
        world.get::<RigidBody>(heavy),
        Some(&RigidBody::kinematic().with_mass(4.0))
    );
    assert_eq!(world.get::<RigidBody>(heavy).unwrap().inv_mass, 0.25);
    let bare = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "kinematic", "shape": shape }),
    );
    assert_eq!(world.get::<RigidBody>(bare).unwrap().inv_mass, 0.0);
    for kind in ["static", "sensor"] {
        let message = check_error(
            &world,
            &serde_json::json!({
                "kind": kind,
                "shape": { "kind": "circle", "radius": 4.0 },
                "mass": 1.0
            }),
        );
        assert!(
            message.contains("`mass` is for dynamic and kinematic bodies only"),
            "{kind}: {message}"
        );
    }
}

#[test]
fn with_mass_refuses_a_mass_without_a_finite_positive_inverse() {
    // A mass of 0, below 0, NaN or infinite once gave a dynamic body an
    // inverse of 0, which fell through statics and tiles, and a subnormal
    // one an infinite inverse; `with_mass` panics on them, as the
    // `rigid_body` loader refuses them.
    for mass in [0.0, -1.0, f32::NAN, f32::INFINITY, 1.0e-39] {
        let made = std::panic::catch_unwind(|| RigidBody::dynamic().with_mass(mass));
        assert!(made.is_err(), "mass {mass} accepted");
    }
    assert_eq!(RigidBody::dynamic().with_mass(4.0).inv_mass, 0.25);
}

#[test]
fn with_restitution_refuses_a_value_that_is_not_finite() {
    // A NaN restitution once passed the clamp and kept two NaN bodies from
    // settling; `with_restitution` panics on it and on an infinite one, as
    // `with_friction` does, and clamps the rest to 0 to 1.
    for restitution in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let made = std::panic::catch_unwind(|| RigidBody::dynamic().with_restitution(restitution));
        assert!(made.is_err(), "restitution {restitution} accepted");
    }
    assert_eq!(RigidBody::dynamic().with_restitution(2.0).restitution, 1.0);
    assert_eq!(RigidBody::dynamic().with_restitution(-1.0).restitution, 0.0);
}

#[test]
fn rigid_body_rejects_bad_values_naming_the_field_or_value() {
    let world = physics_world();
    let circle = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    let cases = [
        (
            serde_json::json!({ "kind": "static", "shape": circle, "mass": 2.0 }),
            "`mass` is for dynamic and kinematic bodies only",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "mass": 0.0 }),
            "`mass` must be finite and > 0 with a finite inverse (got 0)",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "mass": -1.0 }),
            "`mass` must be finite and > 0 with a finite inverse (got -1)",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "mass": 1e-40 }),
            "`mass` must be finite and > 0 with a finite inverse",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": { "kind": "circle", "radius": 0.0 } }),
            "`shape.radius` must be in (0, 16384] (got 0)",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": { "kind": "circle", "radius": 1e12 } }),
            "`shape.radius` must be in (0, 16384]",
        ),
        (
            serde_json::json!({ "kind": "dynamic",
                "shape": { "kind": "aabb", "half_extents": [4.0, -1.0] } }),
            "`shape.half_extents` must be in (0, 16384] (got [4, -1])",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "offset": [16385.0, 0.0] }),
            "`offset` must be within ±16384 (got [16385, 0])",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "restitution": 1.5 }),
            "`restitution` must be in 0..=1 (got 1.5)",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "velocity": [1e40, 0.0] }),
            "`velocity` must be finite (got [inf, 0])",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "bounce": 0.5 }),
            "unknown field `bounce`",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "friction": -0.5 }),
            "`friction` must be finite and at least 0 (got -0.5)",
        ),
        (
            serde_json::json!({ "kind": "static", "shape": circle, "rolling": 1e40 }),
            "`rolling` must be finite and at least 0 (got inf)",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "material": 3 }),
            "invalid type: integer `3`, expected a string",
        ),
        (
            serde_json::json!({ "kind": "dynamic",
                "shape": { "kind": "circle", "radius": 4.0, "sides": 6 } }),
            "unknown field `sides`",
        ),
        (
            serde_json::json!({ "kind": "kinematic", "shape": circle, "mass": 0.0 }),
            "`mass` must be finite and > 0 with a finite inverse (got 0)",
        ),
        (
            serde_json::json!({ "kind": "sensor", "shape": circle, "mass": 2.0 }),
            "`mass` is for dynamic and kinematic bodies only",
        ),
        (
            serde_json::json!({ "kind": "ghost", "shape": circle }),
            "unknown variant `ghost`",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": { "kind": "capsule", "radius": 4.0 } }),
            "unknown variant `capsule`",
        ),
        (
            serde_json::json!({ "kind": "dynamic" }),
            "missing field `shape`",
        ),
    ];
    for (value, expected) in cases {
        let message = check_error(&world, &value);
        assert!(
            message.starts_with("component `rigid_body`") && message.contains(expected),
            "{value}: {message}"
        );
    }
}

#[test]
fn layers_rigid_body_spawns_its_lists_bits_and_takes_the_defaults_without_them() {
    let mut world = physics_world();
    let shape = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    let listed = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "sensor", "shape": shape, "layers": [3], "mask": [2, 0, 2] }),
    );
    let body = world.get::<RigidBody>(listed).unwrap();
    assert_eq!((body.layers, body.mask), (1 << 3, 0b101));
    assert_eq!(body.kind, crate::physics::BodyKind::Sensor);
    let plain = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": shape }),
    );
    assert_eq!(world.get::<RigidBody>(plain), Some(&RigidBody::dynamic()));
    let blind = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "static", "shape": shape, "layers": [0, 31], "mask": [] }),
    );
    let body = world.get::<RigidBody>(blind).unwrap();
    assert_eq!((body.layers, body.mask), (1 | 1 << 31, 0));
    assert!(!body.meets(&RigidBody::dynamic()) && !RigidBody::dynamic().meets(body));
    let unplaced = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "kinematic", "shape": shape, "layers": [] }),
    );
    let body = world.get::<RigidBody>(unplaced).unwrap();
    assert_eq!((body.layers, body.mask), (0, RigidBody::ALL_LAYERS));
}

#[test]
fn layers_rigid_body_fails_on_layer_32_and_a_non_integer_at_the_fields_path() {
    let world = physics_world();
    let circle = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    let cases = [
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "layers": [32] }),
            "layers[0]",
            "a layer must be 0 to 31 (got 32)",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "mask": [1, 40] }),
            "mask[1]",
            "a layer must be 0 to 31 (got 40)",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "layers": [1.5] }),
            "layers[0]",
            "invalid type: floating point `1.5`",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "mask": [-1] }),
            "mask[0]",
            "invalid value: integer `-1`",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "mask": [true] }),
            "mask[0]",
            "invalid type: boolean `true`, expected a layer number 0 to 31 or a physics layer name",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": circle, "layers": 3 }),
            "layers",
            "invalid type: integer `3`, expected a sequence",
        ),
    ];
    for (value, field, expected) in cases {
        let message = check_error(&world, &value);
        assert!(
            message.starts_with(&format!("component `rigid_body`, field `{field}`: "))
                && message.contains(expected),
            "{value}: {message}"
        );
    }
}

#[test]
fn rigid_body_reads_its_gravity_scale() {
    for body in [
        RigidBody::dynamic(),
        RigidBody::r#static(),
        RigidBody::kinematic(),
        RigidBody::sensor(),
    ] {
        assert_eq!(body.gravity_scale, 1.0, "{:?}", body.kind);
    }
    let mut world = physics_world();
    let shape = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    let light = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": shape, "gravity_scale": -0.25 }),
    );
    assert_eq!(
        world.get::<RigidBody>(light),
        Some(&RigidBody::dynamic().with_gravity_scale(-0.25))
    );
    let plain = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": shape }),
    );
    assert_eq!(world.get::<RigidBody>(plain).unwrap().gravity_scale, 1.0);
    for (value, expected) in [
        (
            serde_json::json!({ "kind": "static", "shape": shape, "gravity_scale": 2.0 }),
            "`gravity_scale` is for dynamic bodies only",
        ),
        (
            serde_json::json!({ "kind": "kinematic", "shape": shape, "gravity_scale": 0.0 }),
            "`gravity_scale` is for dynamic bodies only",
        ),
        (
            serde_json::json!({ "kind": "sensor", "shape": shape, "gravity_scale": 1.0 }),
            "`gravity_scale` is for dynamic bodies only",
        ),
        (
            serde_json::json!({ "kind": "dynamic", "shape": shape, "gravity_scale": 1e40 }),
            "`gravity_scale` must be finite (got inf)",
        ),
    ] {
        let message = check_error(&world, &value);
        assert!(message.contains(expected), "{value}: {message}");
    }
}

/// A World with the plugin's components and the layers `walls` (3) and
/// `water` (5) and the material `ice`.
fn named_world() -> World {
    let mut world = physics_world();
    world.insert_resource(PhysicsLayers::new([
        ("walls".to_owned(), 3),
        ("water".to_owned(), 5),
    ]));
    world.insert_resource(PhysicsMaterials::new([("ice".to_owned(), ICE)]));
    world
}

const ICE: PhysicsMaterial = PhysicsMaterial {
    friction: 0.05,
    restitution: 0.25,
    rolling: 0.01,
};

#[test]
fn rigid_body_takes_layer_names_and_a_material() {
    let mut world = named_world();
    let shape = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    // A name's bit joins the numbers'.
    let named = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": shape,
            "layers": ["walls", 1], "mask": ["water"] }),
    );
    let body = world.get::<RigidBody>(named).unwrap();
    assert_eq!((body.layers, body.mask), (1 << 3 | 1 << 1, 1 << 5));
    // A material's coefficients, the entry's own over them.
    let icy = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "static", "shape": shape, "material": "ice" }),
    );
    assert_eq!(
        world.get::<RigidBody>(icy),
        Some(&RigidBody::r#static().with_material(ICE))
    );
    let rough = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": shape, "material": "ice",
            "friction": 0.9, "restitution": 0.0 }),
    );
    let body = world.get::<RigidBody>(rough).unwrap();
    assert_eq!(
        (body.friction, body.restitution, body.rolling),
        (0.9, 0.0, 0.01)
    );
    // Without a material, the entry's own; without either, 0.
    let own = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": shape,
            "friction": 0.4, "rolling": 0.2, "restitution": 0.5 }),
    );
    assert_eq!(
        world.get::<RigidBody>(own),
        Some(
            &RigidBody::dynamic()
                .with_friction(0.4)
                .with_rolling(0.2)
                .with_restitution(0.5)
        )
    );
    let plain = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": shape }),
    );
    assert_eq!(world.get::<RigidBody>(plain), Some(&RigidBody::dynamic()));
    // Game code reads the same bits.
    let layers = world.resource::<PhysicsLayers>();
    assert_eq!(layers.bit("walls"), Some(1 << 3));
    assert_eq!(layers.layer("water"), Some(5));
    assert_eq!(layers.bits(["walls", "water"]), Ok(1 << 3 | 1 << 5));
    assert_eq!(
        layers.bits(["walls", "lava"]),
        Err(crate::physics::UnknownLayer("lava".to_owned()))
    );
    assert_eq!(world.resource::<PhysicsMaterials>().get("ice"), Some(ICE));
}

#[test]
fn an_unknown_layer_or_material_fails_the_load_at_its_field() {
    use crate::component_registry::ComponentRegistry;

    let shape = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    let cases = [
        (
            serde_json::json!({ "kind": "dynamic", "shape": shape, "layers": ["walls", "lava"] }),
            "component `rigid_body`, field `layers[1]`: unknown physics layer `lava`",
        ),
        (
            serde_json::json!({ "kind": "sensor", "shape": shape, "mask": [2, "Walls"] }),
            "component `rigid_body`, field `mask[1]`: unknown physics layer `Walls`",
        ),
        (
            serde_json::json!({ "kind": "static", "shape": shape, "material": "mud" }),
            "component `rigid_body`, field `material`: unknown physics material `mud`",
        ),
    ];
    let world = named_world();
    let registry = world.resource::<ComponentRegistry>();
    for (value, expected) in &cases {
        // The shape alone checks out: the names wait for the World.
        assert!(registry.check("rigid_body", value).is_ok(), "{value}");
        let message = registry
            .check_in("rigid_body", value, &world)
            .expect_err("must fail")
            .to_string();
        assert_eq!(message, *expected, "{value}");
        // A spawn checks against its World before it builds.
        let context = SpawnContext::new(&world, Transform::default());
        let Err(error) = registry.prepare("rigid_body", value, &context) else {
            panic!("{value} prepared");
        };
        assert_eq!(error.to_string(), *expected, "{value}");
    }
    // A World without the resources knows no name.
    let bare = physics_world();
    let message = bare
        .resource::<ComponentRegistry>()
        .check_in(
            "rigid_body",
            &serde_json::json!({ "kind": "dynamic", "shape": shape, "layers": ["walls"],
                "material": "ice" }),
            &bare,
        )
        .expect_err("must fail")
        .to_string();
    assert_eq!(
        message,
        "component `rigid_body`, field `layers[0]`: unknown physics layer `walls`"
    );
}

#[test]
fn spin_draws_interpolated() {
    use crate::ecs::Bundle;

    let mut world = physics_world();
    let mut time = Time::new();
    time.advance_frame(DT);
    world.insert_resource(time);
    world.insert_resource(crate::physics::PhysicsConfig::default());
    let ball = world.spawn_with((Transform::default(),).with(
        RigidBodyBundle::dynamic(Position::new(0.0, 0.0), Collider::circle(4.0)).with_spin(),
    ));
    // A step turns the spinner; the snapshot then keeps its angle's history.
    world.get_mut::<Spin>(ball).unwrap().angular_velocity = 6.0;
    physics_prev_snapshot(&mut world);
    physics_step(&mut world);
    let spin = *world.get::<Spin>(ball).unwrap();
    assert_eq!(spin.prev_angle, 0.0);
    assert!((spin.angle - 0.1).abs() < 1e-5, "{spin:?}");
    // Drawn a quarter of the way from the last angle to this one.
    let mut quarter = Time::new();
    quarter.advance_frame(DT * 0.25);
    world.insert_resource(quarter);
    physics_sync(&mut world);
    let drawn = world.get::<Transform>(ball).unwrap().rotation;
    assert!((drawn - 0.25 * spin.angle).abs() < 1e-6, "drawn at {drawn}");
    // Without interpolation, at its angle; the next snapshot moves the
    // history on.
    world.resource_mut::<Time>().set_interpolate(false);
    physics_sync(&mut world);
    assert_eq!(world.get::<Transform>(ball).unwrap().rotation, spin.angle);
    physics_prev_snapshot(&mut world);
    assert_eq!(world.get::<Spin>(ball).unwrap().prev_angle, spin.angle);
}

#[test]
fn rolls_is_for_circles() {
    let mut world = physics_world();
    let circle = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    let box_shape = serde_json::json!({ "kind": "aabb", "half_extents": [4.0, 4.0] });
    let roller = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": circle, "rolls": true }),
    );
    assert!(world.get::<RigidBody>(roller).unwrap().rolls);
    assert_eq!(world.get::<Spin>(roller), Some(&Spin::default()));
    let plain = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "dynamic", "shape": circle }),
    );
    assert!(!world.has::<Spin>(plain));
    for value in [
        serde_json::json!({ "kind": "dynamic", "shape": box_shape, "rolls": true }),
        serde_json::json!({ "kind": "static", "shape": circle, "rolls": true }),
        serde_json::json!({ "kind": "kinematic", "shape": circle, "rolls": true }),
    ] {
        let message = check_error(&world, &value);
        assert!(
            message.contains("`rolls` is for dynamic circles only"),
            "{value}: {message}"
        );
    }
    let boxed = std::panic::catch_unwind(|| {
        RigidBodyBundle::dynamic(Position::new(0.0, 0.0), Collider::aabb(Vec2::splat(4.0)))
            .with_spin()
    });
    assert!(boxed.is_err(), "a box's bundle refuses a spin");
}

#[test]
fn the_plugin_leaves_the_contact_queues_to_the_game() {
    use crate::ecs::EventQueue;
    use crate::physics::{ContactBegan, ContactEnded};

    let world = physics_world();
    assert!(!world.has_resource::<EventQueue<ContactBegan>>());
    assert!(!world.has_resource::<EventQueue<ContactEnded>>());
    assert!(world.has_resource::<EventQueue<CollisionEvent>>());
    assert!(world.has_resource::<EventQueue<SensorEntered>>());
    assert!(world.has_resource::<EventQueue<SensorExited>>());
}

#[test]
fn swept_is_for_sensors() {
    let mut world = physics_world();
    let shape = serde_json::json!({ "kind": "circle", "radius": 4.0 });
    let sweeper = spawn_body(
        &mut world,
        Vec2::ZERO,
        &serde_json::json!({ "kind": "sensor", "shape": shape, "swept": true }),
    );
    assert!(world.get::<RigidBody>(sweeper).unwrap().swept);
    assert_eq!(RigidBody::sensor().with_swept().kind, BodyKind::Sensor);
    for kind in ["dynamic", "static", "kinematic"] {
        let message = check_error(
            &world,
            &serde_json::json!({ "kind": kind, "shape": shape, "swept": true }),
        );
        assert!(
            message.contains("`swept` is for sensors only"),
            "{kind}: {message}"
        );
    }
    assert!(std::panic::catch_unwind(|| RigidBody::dynamic().with_swept()).is_err());
}

#[test]
fn a_huge_mass_is_refused_at_both_doors_or_stays_finite() {
    // Physics review a3-5: a mass both doors took (finite, above 0, with a
    // finite inverse) overflowed the solver's `normal_mass · (vn + bias)`
    // against a floor, and the body went NaN within 13 steps: 1e36 at
    // 1,000 px/s, 1e38 at 100. Each door refuses it, or its body stays
    // finite.
    let mut failures = Vec::new();
    for (mass, speed) in [(1.0e36_f32, 1_000.0_f32), (1.0e38, 100.0)] {
        for door in ["rigid_body", "with_mass"] {
            let mut world = physics_world();
            let mut time = Time::new();
            time.advance_frame(DT);
            world.insert_resource(time);
            world.insert_resource(crate::physics::PhysicsConfig::default());
            let floor = serde_json::json!({ "kind": "static",
                "shape": { "kind": "aabb", "half_extents": [200.0, 10.0] } });
            spawn_body(&mut world, Vec2::new(0.0, 100.0), &floor);
            let value = serde_json::json!({ "kind": "dynamic",
                "shape": { "kind": "aabb", "half_extents": [8.0, 8.0] },
                "mass": mass, "velocity": [0.0, speed] });
            let body = if door == "rigid_body" {
                let registry = world.resource::<crate::component_registry::ComponentRegistry>();
                if registry.check("rigid_body", &value).is_err() {
                    continue;
                }
                spawn_body(&mut world, Vec2::new(0.0, 60.0), &value)
            } else {
                let Ok(body) = std::panic::catch_unwind(|| RigidBody::dynamic().with_mass(mass))
                else {
                    continue;
                };
                let at = Position::new(0.0, 60.0);
                world.spawn_with(
                    RigidBodyBundle::dynamic(at, Collider::aabb(Vec2::splat(8.0)))
                        .with_body(body)
                        .with_velocity(Velocity::new(0.0, speed)),
                )
            };
            for step in 0..30 {
                physics_step(&mut world);
                let at = world.get::<Position>(body).unwrap().0;
                let v = world.get::<Velocity>(body).unwrap().0;
                if !(at.is_finite() && v.is_finite()) {
                    failures.push(format!(
                        "{door}: mass {mass:e} at {speed} px/s: {at}, {v} at step {step}"
                    ));
                    break;
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// `physics_world` with `prefabs` and two sprites noted: `hero`, anchored
/// at its feet `(16, 32)`, its boxes `body` `[8, 8, 16, 24]` and `hurt`
/// `[10, 4, 12, 20]`; and `crate`, unanchored, its `body` `[0, 0, 16, 16]`.
fn boxed_world(prefabs: &[(&str, serde_json::Value)]) -> World {
    use std::collections::BTreeMap;

    use crate::assets::{AssetRegistry, PrefabData, PrefabRegistry};

    let mut world = physics_world();
    let mut assets = AssetRegistry::new();
    assets.note_sprite_shape(
        "hero",
        Some([16.0, 32.0]),
        BTreeMap::new(),
        BTreeMap::from([
            ("body".to_owned(), [8.0, 8.0, 16.0, 24.0]),
            ("hurt".to_owned(), [10.0, 4.0, 12.0, 20.0]),
        ]),
    );
    assets.note_sprite_shape(
        "crate",
        None,
        BTreeMap::new(),
        BTreeMap::from([("body".to_owned(), [0.0, 0.0, 16.0, 16.0])]),
    );
    world.insert_resource(assets);
    let mut registry = PrefabRegistry::new();
    for (id, value) in prefabs {
        let data: PrefabData = serde_json::from_value(value.clone()).unwrap();
        registry.insert((*id).to_owned(), data);
    }
    world.insert_resource(registry);
    world
}

#[test]
fn a_box_body_is_its_sprites_box_from_the_anchor_times_the_scale() {
    let body = |sprite: &str, scale: [f32; 2]| {
        serde_json::json!({
            "sprite": { "asset_id": sprite },
            "scale": scale,
            "components": { "rigid_body": { "kind": "dynamic", "box": "body" } }
        })
    };
    let mut world = boxed_world(&[
        ("hero", body("hero", [1.0, 1.0])),
        ("giant", body("hero", [2.0, 2.0])),
        ("crate", body("crate", [1.0, 1.0])),
    ]);
    // Half the box, its centre 12 above the feet it stands on.
    let hero = world.spawn_prefab("hero", [100.0, 50.0]).unwrap();
    assert_eq!(
        world.get::<Position>(hero),
        Some(&Position::new(100.0, 50.0))
    );
    assert_eq!(
        world.get::<Collider>(hero),
        Some(&Collider::aabb(Vec2::new(8.0, 12.0)).with_offset(Vec2::new(0.0, -12.0)))
    );
    // Doubled at scale 2.
    let giant = world.spawn_prefab("giant", [0.0, 0.0]).unwrap();
    assert_eq!(
        world.get::<Collider>(giant),
        Some(&Collider::aabb(Vec2::new(16.0, 24.0)).with_offset(Vec2::new(0.0, -24.0)))
    );
    // Without an anchor, from the sprite's top-left.
    let crate_ = world.spawn_prefab("crate", [0.0, 0.0]).unwrap();
    assert_eq!(
        world.get::<Collider>(crate_),
        Some(&Collider::aabb(Vec2::splat(8.0)).with_offset(Vec2::splat(8.0)))
    );
}

#[test]
fn a_box_takes_the_place_of_shape_and_offset() {
    let world = physics_world();
    for (value, error) in [
        (
            serde_json::json!({ "kind": "static", "box": "body", "shape": { "kind": "circle", "radius": 4.0 } }),
            "`box` takes the place of `shape`: give one of them",
        ),
        (
            serde_json::json!({ "kind": "static", "box": "body", "offset": [1.0, 0.0] }),
            "`offset` is a `shape`'s: a `box` sits where its sprite draws it",
        ),
        (
            serde_json::json!({ "kind": "static" }),
            "missing field `shape`, or `box` in its place",
        ),
    ] {
        let got = check_error(&world, &value);
        assert!(got.contains(error), "{value}: {got}");
    }
}
