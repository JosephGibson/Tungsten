//! Floors as physics layers (redo 8.13): the table and its refusals, the
//! remap, and bodies, sensors, casts and bodiless colliders keeping to a
//! floor.

use super::*;
use crate::assets::{LayerKind, TilemapData, TilemapInstance, TilemapRegistry};
use crate::ecs::EventQueue;
use crate::physics::{
    Collider, CollisionEvent, PhysicsConfig, PhysicsPlugin, Position, RigidBodyBundle,
    SensorEntered, cast_ray, physics_step,
};
use crate::schedule::{Plugin, Schedule};
use crate::time::Time;

const WORLD: u32 = 1 << 0;
const SOLID: u32 = 1 << 1;
const WORLD_1: u32 = 1 << 2;
const SOLID_1: u32 = 1 << 3;
const WORLD_B1: u32 = 1 << 4;
const SOLID_B1: u32 = 1 << 5;
const ATTIC: u32 = 1 << 6;
const ATTIC_SOLID: u32 = 1 << 7;
const GLASS: u32 = 1 << 9;

/// The base `world` and `solid`, floor 1's and floor −1's copies, two
/// spare layers and the game's own `glass`, which no level copies.
fn layers() -> PhysicsLayers {
    PhysicsLayers::new(
        [
            ("world", 0),
            ("solid", 1),
            ("world_1", 2),
            ("solid_1", 3),
            ("world_b1", 4),
            ("solid_b1", 5),
            ("attic", 6),
            ("attic_solid", 7),
            ("glass", 9),
        ]
        .map(|(name, layer)| (name.to_owned(), layer)),
    )
}

/// Floors −1, 0 and 1 over the base `world` and `solid`.
fn table() -> Floors {
    Floors::new(
        64.0,
        Above::Hide,
        &["world", "solid"],
        &[
            (1, &["world_1", "solid_1"]),
            (-1, &["world_b1", "solid_b1"]),
        ],
        &layers(),
    )
    .unwrap()
}

fn refusal(base: &[&str], levels: &[(i8, &[&str])]) -> FloorsError {
    Floors::new(64.0, Above::Hide, base, levels, &layers()).unwrap_err()
}

/// A stepping World with the physics plugin's queues, `layers()` and the
/// floors table.
fn world() -> World {
    let mut world = World::new();
    PhysicsPlugin.build(&mut Schedule::new(), &mut world);
    let mut time = Time::new();
    time.advance_frame(1.0 / 60.0);
    world.insert_resource(time);
    world.insert_resource(PhysicsConfig::default());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(layers());
    assert!(insert_floors(&mut world, table()));
    world
}

/// A 16 × 16 dynamic box centred on `at`.
fn crate_at(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with(RigidBodyBundle::dynamic(
        Position(at),
        Collider::aabb(Vec2::splat(8.0)),
    ))
}

fn position(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

fn body(world: &World, entity: Entity) -> RigidBody {
    *world.get::<RigidBody>(entity).unwrap()
}

#[test]
fn storeys_refuse_a_negative_or_unfinite_storey() {
    for storey in [-1.0, f32::NAN, f32::INFINITY] {
        let error = Floors::new(storey, Above::Hide, &["world"], &[], &layers()).unwrap_err();
        assert!(matches!(error, FloorsError::Storey(_)), "{error:?}");
        assert!(error.to_string().contains("`storey`"), "{error}");
    }
}

#[test]
fn storeys_refuse_a_zero_level() {
    let error = refusal(&["world"], &[(0, &["world_1"])]);
    assert_eq!(error, FloorsError::ZeroLevel);
    assert!(error.to_string().contains("floor 0"), "{error}");
}

#[test]
fn storeys_refuse_a_repeated_level() {
    let error = refusal(&["world"], &[(1, &["world_1"]), (1, &["world_b1"])]);
    assert_eq!(error, FloorsError::Repeated(1));
    assert_eq!(error.to_string(), "floor 1 is given twice");
}

#[test]
fn storeys_refuse_a_level_out_of_range() {
    for floor in [17, -17, i8::MAX, i8::MIN] {
        let error = refusal(&["world"], &[(floor, &["world_1"])]);
        assert_eq!(error, FloorsError::OutOfRange(floor));
        assert!(error.to_string().contains(&format!("floor {floor}")));
    }
    assert!(
        Floors::new(
            64.0,
            Above::Hide,
            &["world"],
            &[(16, &["world_1"])],
            &layers()
        )
        .is_ok()
    );
    assert!(
        Floors::new(
            64.0,
            Above::Hide,
            &["world"],
            &[(-16, &["world_1"])],
            &layers()
        )
        .is_ok()
    );
}

#[test]
fn storeys_refuse_unequal_copies() {
    let error = refusal(&["world", "solid"], &[(1, &["world_1"])]);
    assert_eq!(
        error,
        FloorsError::Unequal {
            floor: 1,
            copies: 1,
            base: 2
        }
    );
    assert_eq!(
        error.to_string(),
        "floor 1 copies 1 layers where the base names 2"
    );
}

#[test]
fn storeys_refuse_a_base_without_layer_0() {
    let error = refusal(&["solid"], &[(1, &["solid_1"])]);
    assert_eq!(error, FloorsError::NoWorldLayer(Some("world".into())));
    assert_eq!(error.to_string(), "the base must hold layer 0, `world`");
}

#[test]
fn storeys_refuse_an_unknown_name() {
    let error = refusal(&["world", "cellar"], &[]);
    assert_eq!(
        error,
        FloorsError::Unknown {
            floor: 0,
            name: "cellar".into()
        }
    );
    let error = refusal(&["world"], &[(-1, &["crypt"])]);
    assert_eq!(error.to_string(), "floor -1: unknown physics layer `crypt`");
}

#[test]
fn storeys_refuse_a_shared_layer() {
    let error = refusal(&["world", "solid"], &[(1, &["world_1", "solid"])]);
    assert_eq!(
        error,
        FloorsError::Shared {
            floor: 1,
            name: "solid".into(),
            layer: 1,
            other: "solid".into()
        }
    );
    let error = refusal(&["world"], &[(1, &["world_1"]), (2, &["world_1"])]);
    assert_eq!(
        error.to_string(),
        "floor 2: `world_1` is layer 2, which `world_1` already holds"
    );
    let error = refusal(&["world", "world"], &[]);
    assert!(
        matches!(error, FloorsError::Shared { floor: 0, .. }),
        "{error:?}"
    );
}

#[test]
fn storeys_bits_on_puts_every_level_both_ways() {
    let floors = table();
    assert_eq!(floors.bits_on(WORLD | SOLID, 1), WORLD_1 | SOLID_1);
    assert_eq!(floors.bits_on(WORLD | SOLID, -1), WORLD_B1 | SOLID_B1);
    assert_eq!(floors.bits_on(WORLD_1 | SOLID_1, 0), WORLD | SOLID);
    assert_eq!(floors.bits_on(WORLD_1, -1), WORLD_B1);
    assert_eq!(floors.bits_on(SOLID_B1, 1), SOLID_1);
    assert_eq!(
        floors.bits_on(WORLD_B1 | SOLID_1, 1),
        WORLD_1 | SOLID_1,
        "copies of two levels go to one"
    );
    assert_eq!(
        floors.bits_on(GLASS | SOLID, 1),
        GLASS | SOLID_1,
        "other bits stay"
    );
    assert_eq!(floors.bits_on(ATTIC, -1), ATTIC);
    for floor in [-1, 0, 1, 5] {
        assert_eq!(floors.bits_on(0, floor), 0, "0 stays 0");
    }
    assert_eq!(
        floors.bits_on(RigidBody::ALL_LAYERS, 1),
        !(WORLD | SOLID | WORLD_B1 | SOLID_B1),
        "every layer: floor 1's copies and the shared layers"
    );
    assert_eq!(
        floors.bits_on(RigidBody::ALL_LAYERS, 0),
        !(WORLD_1 | SOLID_1 | WORLD_B1 | SOLID_B1)
    );
    for bits in [
        WORLD,
        RigidBody::ALL_LAYERS,
        GLASS | WORLD_1 | SOLID_B1,
        0xAAAA_AAAA,
    ] {
        for floor in [-1, 0, 1] {
            let once = floors.bits_on(bits, floor);
            assert_eq!(floors.bits_on(once, floor), once, "idempotent");
        }
    }
    assert_eq!(
        floors.bits_on(WORLD_1, 3),
        WORLD,
        "a floor it lacks reads as 0"
    );
    let narrowed = floors.narrow(SpatialFilter::new().without_layers(SOLID), 1);
    assert_eq!(narrowed.mask(), !(WORLD | SOLID | WORLD_B1 | SOLID_B1));
    assert_eq!(narrowed.without(), SOLID_1);
    assert_eq!(floors.lift(1), 64.0);
    assert_eq!(floors.lift(-1), -64.0);
    assert_eq!((floors.lowest(), floors.highest()), (-1, 1));
    assert_eq!(floors.levels().collect::<Vec<_>>(), [-1, 1]);
}

#[test]
fn storeys_two_bodies_on_two_floors_neither_touch_nor_push() {
    let mut world = world();
    let low = crate_at(&mut world, Vec2::new(100.0, 100.0));
    let high = crate_at(&mut world, Vec2::new(104.0, 100.0));
    set_floor(&mut world, high, 1);
    physics_step(&mut world);
    assert_eq!(
        world
            .resource::<EventQueue<CollisionEvent>>()
            .iter()
            .count(),
        0
    );
    assert_eq!(position(&world, low), Vec2::new(100.0, 100.0));
    assert_eq!(position(&world, high), Vec2::new(104.0, 100.0));

    set_floor(&mut world, low, 1);
    physics_step(&mut world);
    assert!(
        world
            .resource::<EventQueue<CollisionEvent>>()
            .iter()
            .any(|event| event.b == Some(high) || event.b == Some(low)),
        "both on floor 1: a contact"
    );
    assert!(position(&world, low).x < 100.0 && position(&world, high).x > 104.0);
}

#[test]
fn storeys_a_sensor_on_floor_0_sees_no_floor_1_body() {
    let mut world = world();
    let sensor = world.spawn_with(RigidBodyBundle::sensor(
        Position(Vec2::new(100.0, 100.0)),
        Collider::aabb(Vec2::splat(20.0)),
    ));
    let high = crate_at(&mut world, Vec2::new(104.0, 100.0));
    set_floor(&mut world, high, 1);
    physics_step(&mut world);
    assert_eq!(
        world.resource::<EventQueue<SensorEntered>>().iter().count(),
        0
    );

    set_floor(&mut world, sensor, 1);
    physics_step(&mut world);
    let seen: Vec<_> = world
        .resource::<EventQueue<SensorEntered>>()
        .iter()
        .map(|event| (event.sensor, event.other))
        .collect();
    assert_eq!(seen, [(sensor, Some(high))]);
}

/// A 32 × 8 map of 16 px cells at the origin, its collision layer holding
/// column 3 (x 48 to 64) in the default layers: the base's layer 0.
fn with_wall(world: &mut World) {
    let mut map = TilemapData::new(16, 16, 32, 8);
    let rock = map.add_tile("rock");
    let walls = map.add_layer("walls", LayerKind::Collision);
    for row in 0..8 {
        map.set_tile(walls, 3, row, rock);
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert("room".into(), map);
    world.spawn_with((TilemapInstance::new("room", Vec2::ZERO),));
}

#[test]
fn storeys_a_cast_from_floor_1_misses_floor_0s_body_and_tiles() {
    let mut world = world();
    with_wall(&mut world);
    let caster = world.spawn_with(RigidBodyBundle::kinematic(
        Position(Vec2::new(8.0, 64.0)),
        Collider::aabb(Vec2::splat(4.0)),
    ));
    set_floor(&mut world, caster, 1);
    let low = world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(120.0, 64.0)),
        Collider::aabb(Vec2::splat(8.0)),
    ));
    let high = world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(200.0, 64.0)),
        Collider::aabb(Vec2::splat(8.0)),
    ));
    set_floor(&mut world, high, 1);
    physics_step(&mut world);

    let upstairs = floor_filter(&world, caster, SpatialFilter::new().excluding(caster));
    let hit = cast_ray(&world, Vec2::new(8.0, 64.0), Vec2::X, 500.0, &upstairs).unwrap();
    assert_eq!(hit.entity, Some(high), "past the floor-0 wall and body");
    assert_eq!(hit.point.x, 192.0);

    let downstairs = floor_filter(&world, low, SpatialFilter::new().excluding(caster));
    let hit = cast_ray(&world, Vec2::new(8.0, 64.0), Vec2::X, 500.0, &downstairs).unwrap();
    assert_eq!(hit.entity, None, "floor 0 meets its wall first");
    assert_eq!(hit.point.x, 48.0);
    let unchanged = SpatialFilter::new().excluding(caster);
    assert_eq!(
        floor_filter(&World::new(), caster, unchanged),
        unchanged,
        "no table, no change"
    );
}

#[test]
fn storeys_a_bodiless_collider_on_floor_1_meets_floor_1_bodies_only() {
    let mut world = world();
    world.spawn_with((
        Position(Vec2::new(100.0, 100.0)),
        Collider::aabb(Vec2::splat(16.0)),
        Floor(1),
    ));
    let low = crate_at(&mut world, Vec2::new(120.0, 100.0));
    let high = crate_at(&mut world, Vec2::new(120.0, 140.0));
    set_floor(&mut world, high, 1);
    world.get_mut::<Position>(high).unwrap().0 = Vec2::new(120.0, 100.0);
    for _ in 0..30 {
        physics_step(&mut world);
    }
    assert_eq!(
        position(&world, low),
        Vec2::new(120.0, 100.0),
        "floor 0 passes it"
    );
    assert!(
        position(&world, high).x >= 123.0,
        "floor 1 is pushed out: {:?}",
        position(&world, high)
    );
}

#[test]
fn storeys_set_floor_remaps_at_once_and_the_pass_takes_an_inserted_floor() {
    let mut world = world();
    let crate_1 = crate_at(&mut world, Vec2::new(100.0, 100.0));
    set_floor(&mut world, crate_1, 1);
    assert_eq!(body(&world, crate_1).layers, WORLD_1);
    assert_eq!(body(&world, crate_1).mask, table().bits_on(u32::MAX, 1));
    set_floor(&mut world, crate_1, 0);
    assert_eq!(world.get::<Floor>(crate_1), Some(&Floor(0)), "kept at 0");
    assert_eq!(body(&world, crate_1).layers, WORLD);
    assert_eq!(floor_of(&world, crate_1), 0);

    let crate_2 = crate_at(&mut world, Vec2::new(200.0, 100.0));
    world.insert(crate_2, Floor(-1));
    assert_eq!(body(&world, crate_2).layers, WORLD, "not yet");
    physics_step(&mut world);
    assert_eq!(body(&world, crate_2).layers, WORLD_B1);
    assert_eq!(floor_of(&world, crate_2), -1);
    assert_eq!(
        body(&world, crate_1).mask,
        table().bits_on(u32::MAX, 0),
        "a floor-0 body's every-layer mask is narrowed too"
    );

    let dead = crate_at(&mut world, Vec2::ZERO);
    world.despawn(dead);
    set_floor(&mut world, dead, 1);
    assert!(!world.is_alive(dead));
}

#[test]
fn storeys_a_replaced_table_moves_its_surviving_bodies() {
    let mut world = world();
    let up = crate_at(&mut world, Vec2::new(100.0, 100.0));
    let down = crate_at(&mut world, Vec2::new(200.0, 100.0));
    set_floor(&mut world, up, 1);
    set_floor(&mut world, down, -1);
    world.get_mut::<RigidBody>(up).unwrap().mask = WORLD_1 | GLASS;

    let attic = Floors::new(
        48.0,
        Above::Cut,
        &["world", "solid"],
        &[(1, &["attic", "attic_solid"])],
        &layers(),
    )
    .unwrap();
    assert!(insert_floors(&mut world, attic.clone()));
    assert_eq!(world.resource::<Floors>(), &attic);
    assert_eq!(attic.bits_on(SOLID, 1), ATTIC_SOLID);
    assert_eq!(attic.bits_on(SOLID_1, 1), SOLID_1, "no longer a copy");
    assert_eq!(body(&world, up).layers, ATTIC, "floor 1's copy moved");
    assert_eq!(body(&world, up).mask, ATTIC | GLASS);
    assert_eq!(floor_of(&world, down), 0, "its level is gone");
    assert_eq!(body(&world, down).layers, WORLD);
}

#[test]
fn storeys_a_table_with_another_base_is_refused() {
    let mut world = world();
    let up = crate_at(&mut world, Vec2::new(100.0, 100.0));
    set_floor(&mut world, up, 1);
    let other = Floors::new(
        64.0,
        Above::Hide,
        &["world"],
        &[(1, &["world_1"])],
        &layers(),
    )
    .unwrap();
    assert!(!insert_floors(&mut world, other));
    assert_eq!(world.resource::<Floors>(), &table(), "the old table stays");
    assert_eq!(body(&world, up).layers, WORLD_1);
    assert!(insert_floors(&mut world, table()), "an equal table is kept");
}

#[test]
fn storeys_a_floor_past_the_range_reads_as_0() {
    let ends = Floors::new(
        64.0,
        Above::Hide,
        &["world"],
        &[(16, &["world_1"]), (-16, &["world_b1"])],
        &layers(),
    )
    .unwrap();
    assert_eq!(ends.bits_on(WORLD, 16), WORLD_1);
    for floor in [17, 20, i8::MAX, -17, -100, i8::MIN] {
        assert_eq!(ends.bits_on(WORLD | WORLD_1, floor), WORLD, "floor {floor}");
    }
}

/// A game's own saved component that holds the name `floor`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Tiles(u32);

#[test]
fn storeys_leave_a_games_own_floor_component_its_name() {
    use crate::save::{SaveRegistry, capture_world, name, restore_world};

    let mut world = World::new();
    world.register_saved::<Tiles>("floor");
    world.insert_resource(layers());
    let tiled = world.spawn_with((Tiles(3),));
    name(&mut world, tiled, None, "tiled").unwrap();
    assert!(insert_floors(&mut world, table()));
    let registry = world.resource::<SaveRegistry>();
    assert_eq!(registry.component_name::<Tiles>(), Some("floor"));
    assert_eq!(registry.component_name::<Floor>(), None);
    assert_eq!(registry.component_name::<Climb>(), Some("climb"));

    world.get_mut::<Tiles>(tiled).unwrap().0 = 5;
    let saved = capture_world(&world).unwrap();
    let mut fresh = World::new();
    fresh.register_saved::<Tiles>("floor");
    let tiled = fresh.spawn_with((Tiles(3),));
    name(&mut fresh, tiled, None, "tiled").unwrap();
    let report = restore_world(&mut fresh, &saved, &(Tiles(0),)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(fresh.get::<Tiles>(tiled), Some(&Tiles(5)));
}
