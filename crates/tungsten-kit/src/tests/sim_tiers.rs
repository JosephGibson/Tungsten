//! Near and far tiers (redo 8.9's second part, §2.11): a far character
//! drops its body, sensor and interactor and walks bodiless; near again
//! they return where it stands; swaps follow the bands, 32 each way a step.

use super::*;
use glam::Vec2;
use serde_json::{Value, json};
use tungsten_core::physics::{
    BodyKind, Collider, ContactBegan, ContactEnded, PhysicsBuffers, PhysicsConfig, PhysicsPlugin,
    Position, PrevPosition, RigidBody, RigidBodyBundle, Spin, Velocity,
};
use tungsten_core::save::{self, capture_world, restore_world};
use tungsten_core::{
    Bundle, CameraState, CommandBuffer, ComponentRegistry, EventQueue, LayerKind, PrefabRegistry,
    Schedule, Sprite, SpriteAssetId, Stage, TilemapData, TilemapInstance, TilemapRegistry, Time,
    Transform, WindowSize, World,
};

use crate::ai::detail::{AiDetail, ai_band};
use crate::ai::perception::PerceptionPlugin;
use crate::intent::action_input::Intent;
use crate::motion::top_down::TopDownMoverPlugin;
use crate::nav::navigator::{NavGoal, NavPlugin, Navigator};
use crate::overlap::interact::InteractPlugin;

const DT: f32 = 1.0 / 60.0;

/// The near prefab's body: a kinematic 12 px box.
fn body() -> Value {
    json!({ "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] } })
}

fn prefab(world: &mut World, id: &str, value: Value) {
    world
        .resource_mut::<PrefabRegistry>()
        .insert(id.to_owned(), serde_json::from_value(value).unwrap());
}

/// The physics, the mover, the navigator (and with it the neighbour
/// index), perception, interaction and the tiers; a 320 × 240 view at the
/// origin with `AiDetail` on; and `walker_near`: a body, a sensor and an
/// interactor.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(PrefabRegistry::new());
    world.insert_resource(CameraState::new());
    world.insert_resource(WindowSize {
        width: 320,
        height: 240,
    });
    world.insert_resource(AiDetail::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    PerceptionPlugin.build(&mut schedule, &mut world);
    InteractPlugin.build(&mut schedule, &mut world);
    TiersPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    prefab(
        &mut world,
        "walker_near",
        json!({ "components": { "rigid_body": body(), "perception": {}, "interactor": {} } }),
    );
    (world, schedule)
}

/// One fixed step, its commands flushed and its events rotated.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

/// A walker at `at`: a kinematic 12 px box, a sensor, an interactor, a
/// sprite, a mover at 120 px/s with no intent, and its tier.
fn walker(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0))).with((
            TopDownMover::new(120.0),
            Intent::default(),
            Perception::new(),
            Interactor::new(),
            Sprite::new(SpriteAssetId::new(0)),
            Tier::new("walker_near"),
        )),
    )
}

/// Whether `entity` holds its near parts.
fn whole(world: &World, entity: Entity) -> bool {
    world.has::<RigidBody>(entity)
        && world.has::<Collider>(entity)
        && world.has::<Perception>(entity)
        && world.has::<Interactor>(entity)
}

/// Whether `entity` holds none of them.
fn bare(world: &World, entity: Entity) -> bool {
    !world.has::<RigidBody>(entity)
        && !world.has::<Collider>(entity)
        && !world.has::<Spin>(entity)
        && !world.has::<Perception>(entity)
        && !world.has::<Interactor>(entity)
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

/// Writes `entity`'s `Position` and `PrevPosition` to `point`.
fn put(world: &mut World, entity: Entity, point: Vec2) {
    world.get_mut::<Position>(entity).unwrap().0 = point;
    world.get_mut::<PrevPosition>(entity).unwrap().0 = point;
}

/// The view's top-left corner at `corner`.
fn view_at(world: &mut World, corner: Vec2) {
    world.resource_mut::<CameraState>().position = corner;
}

/// The places in `list` of the entities that hold their near parts.
fn whole_of(world: &World, list: &[Entity]) -> Vec<usize> {
    (0..list.len()).filter(|&n| whole(world, list[n])).collect()
}

#[test]
fn a_far_character_drops_its_body_sensor_and_interactor_and_keeps_its_place() {
    let (mut world, mut schedule) = rig();
    let near = walker(&mut world, Vec2::new(100.0, 100.0));
    let far = walker(&mut world, Vec2::new(1_000.0, 100.0));
    step(&mut world, &mut schedule);
    assert!(whole(&world, near));
    assert_eq!(ai_band(&world, far), AiBand::Far);
    assert!(
        bare(&world, far),
        "its body's own parts, sensor and interactor"
    );
    assert_eq!(at(&world, far), Vec2::new(1_000.0, 100.0));
    assert!(
        world.has::<PrevPosition>(far)
            && world.has::<Velocity>(far)
            && world.has::<Sprite>(far)
            && world.has::<TopDownMover>(far)
            && world.has::<Tier>(far),
        "its place, motion, sprite, mover and tier stay"
    );
}

/// `rows` as a map of 16 px cells, `#` a wall, placed at the origin.
fn walls(world: &mut World, rows: &[&str]) {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut map = TilemapData::new(16, 16, width, height);
    let solid = map.add_tile("solid");
    let layer = map.add_layer("walls", LayerKind::Collision);
    for (row, text) in rows.iter().enumerate() {
        for (col, mark) in text.chars().enumerate() {
            if mark == '#' {
                map.set_tile(layer, col as u32, row as u32, solid);
            }
        }
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert("walls".into(), map);
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new("walls", Vec2::ZERO));
}

fn cell(col: u32, row: u32) -> Vec2 {
    Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0)
}

/// Whether `point` lies in a wall cell of `rows`.
fn in_wall(rows: &[&str], point: Vec2) -> bool {
    let (col, row) = ((point.x / 16.0).floor(), (point.y / 16.0).floor());
    col >= 0.0
        && row >= 0.0
        && rows
            .get(row as usize)
            .and_then(|text| text.as_bytes().get(col as usize))
            .is_some_and(|&mark| mark == b'#')
}

#[test]
fn a_far_character_walks_bodiless_and_stays_out_of_walls() {
    let (mut world, mut schedule) = rig();
    view_at(&mut world, Vec2::new(5_000.0, 5_000.0));
    let rows = [
        "......#.......",
        "......#.......",
        "......#..#....",
        "......#..#....",
        ".........#....",
    ];
    walls(&mut world, &rows);
    let goal = cell(12, 0);
    let walker = walker(&mut world, cell(1, 0));
    world.insert(walker, Navigator::new(NavGoal::point(goal)).with_flow());
    let mut lowest: f32 = 0.0;
    let mut arrived = false;
    for _ in 0..900 {
        step(&mut world, &mut schedule);
        assert!(bare(&world, walker), "it walks bodiless");
        let now = at(&world, walker);
        assert!(!in_wall(&rows, now), "{now}");
        lowest = lowest.max(now.y);
        arrived = world.get::<Navigator>(walker).unwrap().arrived();
        if arrived {
            break;
        }
    }
    assert!(arrived);
    assert!(at(&world, walker).distance(goal) <= 4.0);
    assert!(lowest > 64.0, "round the wall's foot: {lowest}");
}

#[test]
fn near_again_its_body_returns_where_it_stands() {
    let (mut world, mut schedule) = rig();
    let walker = walker(&mut world, Vec2::new(1_000.0, 100.0));
    step(&mut world, &mut schedule);
    assert!(bare(&world, walker));
    // Moved while far, then the view comes over it.
    let stands = Vec2::new(900.0, 120.0);
    put(&mut world, walker, stands);
    view_at(&mut world, Vec2::new(700.0, 0.0));
    step(&mut world, &mut schedule);
    assert!(whole(&world, walker));
    assert_eq!(at(&world, walker), stands, "where it stands");
    assert_eq!(
        centre_of(&world, walker),
        Some(stands),
        "its body there too"
    );
    let body = world.get::<RigidBody>(walker).unwrap();
    assert_eq!(body.kind, BodyKind::Kinematic, "the prefab's body");
    assert_eq!(
        world.get::<Collider>(walker).unwrap().shape.half_extents(),
        Vec2::splat(6.0)
    );
    // A step on, it stays near and whole.
    step(&mut world, &mut schedule);
    assert!(whole(&world, walker));
}

#[test]
fn a_near_prefab_naming_another_component_is_refused() {
    let (mut world, _) = rig();
    prefab(
        &mut world,
        "mover_near",
        json!({ "components": { "rigid_body": body(), "top_down_mover": { "speed": 80 } } }),
    );
    prefab(
        &mut world,
        "based_near",
        json!({ "extends": "mover_near", "components": { "rigid_body": body() } }),
    );
    let check = |world: &World, near: &str| {
        world
            .resource::<ComponentRegistry>()
            .check_in("tier", &json!({ "near": near }), world)
            .map_err(|err| err.to_string())
    };
    assert_eq!(check(&world, "walker_near"), Ok(()));
    let named = check(&world, "mover_near").unwrap_err();
    assert!(
        named.contains("near") && named.contains("`top_down_mover`"),
        "{named}"
    );
    let based = check(&world, "based_near").unwrap_err();
    assert!(based.contains("`top_down_mover`"), "its base's: {based}");
    let missing = check(&world, "ghost").unwrap_err();
    assert!(missing.contains("ghost"), "{missing}");
    prefab(&mut world, "empty_near", json!({ "tag": "empty" }));
    let empty = check(&world, "empty_near").unwrap_err();
    assert!(empty.contains("names none"), "no part: {empty}");
}

#[test]
fn at_most_thirty_two_swap_each_way_a_step_nearest_and_farthest_first() {
    let (mut world, mut schedule) = rig();
    // Forty past the view's right edge, the n-th 680 + 4n px out; forty
    // in it.
    let right: Vec<Entity> = (0..40)
        .map(|n| walker(&mut world, Vec2::new(1_000.0 + 4.0 * n as f32, 100.0)))
        .collect();
    let left: Vec<Entity> = (0..40)
        .map(|n| walker(&mut world, Vec2::new(100.0 + 4.0 * n as f32, 100.0)))
        .collect();
    step(&mut world, &mut schedule);
    assert_eq!(
        whole_of(&world, &right),
        (0..8).collect::<Vec<_>>(),
        "the farthest 32 first"
    );
    assert_eq!(whole_of(&world, &left).len(), 40);
    step(&mut world, &mut schedule);
    assert!(whole_of(&world, &right).is_empty(), "the last 8");
    // The view over the right forty, the n-th 4n px past its edge; the
    // left forty 580 − 4n px before it.
    view_at(&mut world, Vec2::new(680.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(
        whole_of(&world, &right),
        (0..32).collect::<Vec<_>>(),
        "the nearest 32 first"
    );
    assert_eq!(
        whole_of(&world, &left),
        (32..40).collect::<Vec<_>>(),
        "and the farthest 32"
    );
    step(&mut world, &mut schedule);
    assert_eq!(whole_of(&world, &right).len(), 40);
    assert!(whole_of(&world, &left).is_empty());
}

#[test]
fn the_hold_keeps_each_tier_at_the_edge() {
    let (mut world, mut schedule) = rig();
    // The view's right edge at 320: near within 160 past it, far past 224.
    let walker = walker(&mut world, Vec2::new(320.0 + 100.0, 100.0));
    let out = |world: &mut World, schedule: &mut Schedule, by: f32| {
        put(world, walker, Vec2::new(320.0 + by, 100.0));
        step(world, schedule);
        whole(world, walker)
    };
    assert!(out(&mut world, &mut schedule, 100.0));
    assert!(out(&mut world, &mut schedule, 200.0), "held near");
    assert!(!out(&mut world, &mut schedule, 230.0), "past the hold");
    assert!(bare(&world, walker));
    assert!(!out(&mut world, &mut schedule, 200.0), "held far");
    assert!(out(&mut world, &mut schedule, 160.0), "within near");
}

#[test]
fn without_ai_detail_nothing_swaps() {
    let (mut world, mut schedule) = rig();
    world.remove_resource::<AiDetail>();
    let far = walker(&mut world, Vec2::new(5_000.0, 5_000.0));
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    assert!(whole(&world, far), "every band near");
    world.insert_resource(AiDetail::new());
    step(&mut world, &mut schedule);
    assert!(bare(&world, far));
    // Taken away again, the far come back: the tiers keep the index built.
    world.remove_resource::<AiDetail>();
    step(&mut world, &mut schedule);
    assert!(whole(&world, far));
}

#[test]
fn only_a_mover_goes_far() {
    let (mut world, mut schedule) = rig();
    // A body and a sensor, no mover: far, nothing would walk it, and
    // without its sensor it would leave the index.
    let watcher = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(Vec2::new(1_000.0, 100.0)),
            Collider::aabb(Vec2::splat(6.0)),
        )
        .with((Perception::new(), Tier::new("walker_near"))),
    );
    step(&mut world, &mut schedule);
    assert_eq!(ai_band(&world, watcher), AiBand::Far);
    assert!(world.has::<RigidBody>(watcher) && world.has::<Perception>(watcher));
}

#[test]
fn a_far_holder_that_leaves_the_index_comes_back_near() {
    let (mut world, mut schedule) = rig();
    let walker = walker(&mut world, Vec2::new(1_000.0, 100.0));
    step(&mut world, &mut schedule);
    assert!(bare(&world, walker));
    // It settles: no mover, no sensor, so the index lets it go.
    world.remove_component::<TopDownMover>(walker);
    step(&mut world, &mut schedule);
    assert!(whole(&world, walker), "a non-member reads near");
    step(&mut world, &mut schedule);
    assert!(whole(&world, walker), "a member again, far, it stays near");
}

#[test]
fn a_rolling_body_comes_back_turned_as_it_was_left() {
    let (mut world, mut schedule) = rig();
    prefab(
        &mut world,
        "roller_near",
        json!({ "components": { "rigid_body": {
            "kind": "dynamic", "shape": { "kind": "circle", "radius": 6 }, "rolls": true
        } } }),
    );
    let mut turned = Transform::from_position(Vec2::new(1_000.0, 100.0));
    turned.rotation = 2.0;
    let roller = world.spawn_with(
        RigidBodyBundle::dynamic(Position(turned.position), Collider::circle(6.0))
            .with_spin()
            .with((turned, TopDownMover::new(60.0), Tier::new("roller_near"))),
    );
    world.get_mut::<Spin>(roller).unwrap().angle = 2.0;
    step(&mut world, &mut schedule);
    assert!(!world.has::<RigidBody>(roller) && !world.has::<Spin>(roller));
    view_at(&mut world, Vec2::new(800.0, 0.0));
    step(&mut world, &mut schedule);
    let spin = world.get::<Spin>(roller).copied().unwrap();
    assert_eq!(
        (spin.angle, spin.prev_angle, spin.angular_velocity),
        (2.0, 2.0, 0.0),
        "turned as it was left, at rest"
    );
}

#[test]
fn a_missing_near_prefab_holds_its_holders_until_it_returns() {
    let (mut world, mut schedule) = rig();
    let walker = walker(&mut world, Vec2::new(1_000.0, 100.0));
    step(&mut world, &mut schedule);
    assert!(bare(&world, walker));
    let prefabs = world.remove_resource::<PrefabRegistry>().unwrap();
    view_at(&mut world, Vec2::new(800.0, 0.0));
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert!(bare(&world, walker), "it waits for its prefab");
    world.insert_resource(prefabs);
    step(&mut world, &mut schedule);
    assert!(whole(&world, walker), "and comes back with it");
}

#[test]
fn a_restore_re_reads_the_bands_within_the_budget() {
    #[derive(Debug, Clone, Copy)]
    struct Restored;
    // Forty named walkers in the view, at their spawns.
    let level = |world: &mut World| -> Vec<Entity> {
        (0..40)
            .map(|n| {
                let walker = walker(world, Vec2::new(100.0 + 4.0 * n as f32, 100.0));
                save::name(world, walker, None, &format!("walker.{n}")).unwrap();
                walker
            })
            .collect()
    };
    let far = |n: usize| Vec2::new(1_000.0 + 4.0 * n as f32, 100.0);
    let (mut a, mut schedule) = rig();
    let walkers = level(&mut a);
    step(&mut a, &mut schedule);
    for (n, &walker) in walkers.iter().enumerate() {
        put(&mut a, walker, far(n));
    }
    step(&mut a, &mut schedule);
    step(&mut a, &mut schedule);
    assert!(walkers.iter().all(|&walker| bare(&a, walker)));
    let saved = capture_world(&a).unwrap();

    let (mut b, mut schedule) = rig();
    let walkers = level(&mut b);
    step(&mut b, &mut schedule);
    assert_eq!(whole_of(&b, &walkers).len(), 40);
    restore_world(&mut b, &saved, &(Restored,)).unwrap();
    for (n, &walker) in walkers.iter().enumerate() {
        assert_eq!(at(&b, walker), far(n), "as saved");
    }
    step(&mut b, &mut schedule);
    assert_eq!(
        whole_of(&b, &walkers),
        (0..8).collect::<Vec<_>>(),
        "the farthest 32 first"
    );
    step(&mut b, &mut schedule);
    assert!(whole_of(&b, &walkers).is_empty());
}

/// One physics step: the contacts it began and ended.
fn contacts(world: &mut World, schedule: &mut Schedule) -> (Vec<ContactBegan>, Vec<ContactEnded>) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let began = world
        .resource::<EventQueue<ContactBegan>>()
        .iter_current()
        .copied()
        .collect();
    let ended = world
        .resource::<EventQueue<ContactEnded>>()
        .iter_current()
        .copied()
        .collect();
    world.flush_events();
    (began, ended)
}

#[test]
fn physics_keeps_no_contact_or_sleep_of_a_removed_body() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(PhysicsConfig {
        gravity: Vec2::new(0.0, 600.0),
        ..PhysicsConfig::default()
    });
    world.register_event::<ContactBegan>();
    world.register_event::<ContactEnded>();
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    // A box on a floor and a second on it, asleep.
    world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(100.0, 110.0)),
        Collider::aabb(Vec2::new(200.0, 10.0)),
    ));
    let box_ = |at: Vec2| RigidBodyBundle::dynamic(Position(at), Collider::aabb(Vec2::splat(6.0)));
    let low = world.spawn_with(box_(Vec2::new(100.0, 94.0)));
    let high = world.spawn_with(box_(Vec2::new(100.0, 82.0)));
    let mut touching = false;
    for _ in 0..120 {
        let (began, _) = contacts(&mut world, &mut schedule);
        touching |= began
            .iter()
            .any(|c| (c.a, c.b) == (high, Some(low)) || (c.a, c.b) == (low, Some(high)));
    }
    let buffers = world.resource::<PhysicsBuffers>();
    assert!(touching, "the two touched");
    assert!(buffers.is_sleeping(low) && buffers.is_sleeping(high));
    // The low one far: its body's parts off by type.
    let stood = at(&world, low);
    let mut commands = CommandBuffer::new();
    queue_far(&mut commands, low, Parts(Parts::BODY));
    world.flush(commands);
    let names = |a: Entity, b: Option<Entity>| a == low || b == Some(low);
    let (_, ended) = contacts(&mut world, &mut schedule);
    assert_eq!(
        ended.iter().filter(|c| names(c.a, c.b)).count(),
        2,
        "its pairs with the floor and the box end: {ended:?}"
    );
    let buffers = world.resource::<PhysicsBuffers>();
    assert!(!buffers.is_sleeping(low), "no sleep entry");
    assert!(!buffers.is_sleeping(high), "its island woke");
    let before = at(&world, high);
    for _ in 0..60 {
        let (began, ended) = contacts(&mut world, &mut schedule);
        assert!(
            began.iter().all(|c| !names(c.a, c.b)) && ended.iter().all(|c| !names(c.a, c.b)),
            "no contact names it"
        );
    }
    assert!(
        at(&world, high).y > before.y + 6.0,
        "the box falls through where it stood: {}",
        at(&world, high)
    );
    assert_eq!(at(&world, low), stood, "it stays where it stood");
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
fn floored_space_a_far_holder_keeps_its_floor_and_comes_back_near_on_it() {
    use tungsten_core::{Floor, set_floor};
    // A walker upstairs goes far, bodiless, keeping its floor; near again
    // its body returns there, the floors pass putting its layers on floor
    // 1 before the next step's pairs.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    let walker = walker(&mut world, Vec2::new(1_000.0, 100.0));
    set_floor(&mut world, walker, 1);
    step(&mut world, &mut schedule);
    assert!(bare(&world, walker));
    assert_eq!(
        world.get::<Floor>(walker).map(|floor| floor.0),
        Some(1),
        "kept while far"
    );
    view_at(&mut world, Vec2::new(700.0, 0.0));
    step(&mut world, &mut schedule);
    assert!(whole(&world, walker));
    step(&mut world, &mut schedule);
    assert_eq!(world.get::<RigidBody>(walker).unwrap().layers, 0b10);
}
