use super::*;
use crate::intent::action_input::Intent;
use crate::motion::top_down::{TopDownMover, TopDownMoverPlugin};
use crate::nav::grid::DOOR_BLOCKED;
use crate::nav::navigator::{NavGoal, NavPlugin, Navigator};
use crate::react::counters::Flags;
use crate::{NavGrids, find_path};
use glam::Vec2;
use tungsten_core::physics::{PhysicsPlugin, RigidBodyBundle, SpatialFilter, cast_ray};
use tungsten_core::{
    Bundle, CommandBuffer, LayerKind, Plugin, Schedule, Stage, TilemapData, TilemapInstance,
    TilemapRegistry, Time,
};

const DT: f32 = 1.0 / 60.0;

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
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

/// A door filling cells `(col, row)` and `(col, row + 1)`, open while its
/// flag `open` is set.
fn door(world: &mut World, col: u32, row: u32, open: bool) -> Entity {
    let centre = Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 16.0);
    let flags = if open {
        Flags::new().with("open")
    } else {
        Flags::new()
    };
    world.spawn_with(
        RigidBodyBundle::r#static(Position(centre), Collider::aabb(Vec2::new(8.0, 16.0)))
            .with((Door::new(Condition::flag("open")), flags)),
    )
}

fn set_open(world: &mut World, door: Entity, open: bool) {
    world.get_mut::<Flags>(door).unwrap().set("open", open);
}

/// Cell `(col, row)`'s centre.
fn cell(col: u32, row: u32) -> Vec2 {
    Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0)
}

/// Whether a shut door blocks `(col, row)` in the grid `filter` reads.
fn door_blocks(world: &mut World, filter: &SpatialFilter, col: u32, row: u32) -> bool {
    find_path(world, cell(0, 0), cell(1, 0), Vec2::splat(12.0), filter).unwrap();
    let grids = world.resource::<NavGrids>();
    let sight = crate::nav::grid::Sight::of(filter);
    let grid = grids.grids.iter().find(|grid| grid.sight == sight).unwrap();
    grid.blocked[grid.index(col, row)] & DOOR_BLOCKED != 0
}

fn layers(world: &World, entity: Entity) -> (u32, u32) {
    let body = world.get::<RigidBody>(entity).unwrap();
    (body.layers, body.mask)
}

#[test]
fn a_shut_door_blocks_its_cells_and_an_open_one_frees_them() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"; 6]);
    let vault = door(&mut world, 5, 2, false);
    step(&mut world, &mut schedule);
    let filter = SpatialFilter::new();
    for (col, row, blocked) in [
        (5, 2, true),
        (5, 3, true),
        (5, 1, false),
        (5, 4, false),
        (4, 2, false),
        (6, 3, false),
    ] {
        assert_eq!(
            door_blocks(&mut world, &filter, col, row),
            blocked,
            "({col}, {row})"
        );
    }
    assert!(!world.get::<Door>(vault).unwrap().is_open());
    set_open(&mut world, vault, true);
    step(&mut world, &mut schedule);
    assert!(world.get::<Door>(vault).unwrap().is_open());
    assert!(!door_blocks(&mut world, &filter, 5, 2) && !door_blocks(&mut world, &filter, 5, 3));
    // Shut again, a path from one side to the other goes round it.
    set_open(&mut world, vault, false);
    step(&mut world, &mut schedule);
    assert!(door_blocks(&mut world, &filter, 5, 3));
}

#[test]
fn an_open_door_meets_nothing_and_a_shut_one_its_own_layers() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"; 6]);
    let vault = door(&mut world, 5, 2, false);
    world.get_mut::<RigidBody>(vault).unwrap().layers = 0b100;
    world.get_mut::<RigidBody>(vault).unwrap().mask = 0b011;
    step(&mut world, &mut schedule);
    assert_eq!(layers(&world, vault), (0b100, 0b011));
    let across = |world: &World| {
        cast_ray(world, cell(1, 3), Vec2::X, 160.0, &SpatialFilter::new())
            .and_then(|hit| hit.entity)
    };
    assert_eq!(across(&world), Some(vault), "shut, a cast meets it");
    set_open(&mut world, vault, true);
    step(&mut world, &mut schedule);
    assert_eq!(layers(&world, vault), (0, 0));
    step(&mut world, &mut schedule);
    assert_eq!(across(&world), None, "open, it meets nothing");
}

#[test]
fn a_door_flipping_searches_again_the_paths_through_it() {
    // The only way through the wall is the door: shut, the path through it
    // searches again and ends unreachable; a walker on the near side,
    // whose path does not cross it, does not; open, the standing walker
    // searches again and arrives.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            ".....#......",
            ".....#......",
            "............",
            "............",
            ".....#......",
            ".....#......",
        ],
    );
    let vault = door(&mut world, 5, 2, true);
    let walker = |world: &mut World, at: Vec2, to: Vec2| {
        world.spawn_with(
            RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0))).with((
                TopDownMover::new(120.0),
                Navigator::new(NavGoal::point(to)),
                Intent::default(),
            )),
        )
    };
    let through = walker(&mut world, cell(1, 3), cell(10, 3));
    let near = walker(&mut world, cell(1, 0), cell(3, 5));
    steps(&mut world, &mut schedule, 10);
    let searches = |world: &World| world.resource::<NavGrids>().searches();
    assert_eq!(searches(&world), 2);
    set_open(&mut world, vault, false);
    step(&mut world, &mut schedule);
    assert_eq!(searches(&world), 3, "only the path through the door");
    let end = |world: &World, who: Entity| {
        world
            .get::<Navigator>(who)
            .unwrap()
            .waypoints()
            .last()
            .copied()
    };
    let navigator = world.get::<Navigator>(through).unwrap();
    assert!(!navigator.reachable());
    assert!(end(&world, through).unwrap().x < 5.0 * 16.0);
    steps(&mut world, &mut schedule, 240);
    assert!(!world.get::<Navigator>(through).unwrap().arrived());
    set_open(&mut world, vault, true);
    let before = searches(&world);
    step(&mut world, &mut schedule);
    assert_eq!(
        searches(&world),
        before + 1,
        "standing at its end, it searches again"
    );
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        if world.get::<Navigator>(through).unwrap().arrived() {
            break;
        }
    }
    assert!(world.get::<Navigator>(through).unwrap().arrived());
    assert!(world.get::<Navigator>(near).unwrap().arrived());
}

#[test]
fn a_door_keeps_the_layers_it_was_spawned_with() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"; 6]);
    let vault = door(&mut world, 5, 2, false);
    world.get_mut::<RigidBody>(vault).unwrap().layers = 0b10;
    world.get_mut::<RigidBody>(vault).unwrap().mask = 0b101;
    for open in [false, true, false, true, false] {
        set_open(&mut world, vault, open);
        step(&mut world, &mut schedule);
        let expected = if open { (0, 0) } else { (0b10, 0b101) };
        assert_eq!(layers(&world, vault), expected, "open {open}");
    }
    // Opened, then loaded: physics saves no body, so the body is the
    // prefab's again and the door, fresh, reads its layers at its first
    // pass.
    set_open(&mut world, vault, true);
    step(&mut world, &mut schedule);
    assert_eq!(layers(&world, vault), (0, 0));
    world.get_mut::<RigidBody>(vault).unwrap().layers = 0b10;
    world.get_mut::<RigidBody>(vault).unwrap().mask = 0b101;
    world.insert(vault, Door::new(Condition::flag("open")));
    step(&mut world, &mut schedule);
    assert_eq!(layers(&world, vault), (0, 0), "open again");
    set_open(&mut world, vault, false);
    step(&mut world, &mut schedule);
    assert_eq!(layers(&world, vault), (0b10, 0b101), "its spawned layers");
}

#[test]
fn a_filter_without_bodies_ignores_a_shut_doors_cells() {
    // A mover that sees no bodies, or none in the door's layers, walks
    // through a shut door's cells on its grid; the default's are blocked.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"; 6]);
    let vault = door(&mut world, 5, 2, false);
    world.get_mut::<RigidBody>(vault).unwrap().layers = 0b10;
    step(&mut world, &mut schedule);
    assert!(door_blocks(&mut world, &SpatialFilter::new(), 5, 2));
    assert!(!door_blocks(
        &mut world,
        &SpatialFilter::new().with_bodies(false),
        5,
        2
    ));
    assert!(!door_blocks(
        &mut world,
        &SpatialFilter::new().with_mask(0b01),
        5,
        2
    ));
    assert!(!door_blocks(
        &mut world,
        &SpatialFilter::new().without_layers(0b10),
        5,
        2
    ));
    assert!(door_blocks(
        &mut world,
        &SpatialFilter::new().with_tiles(false),
        5,
        2
    ));
}

#[test]
fn a_door_without_a_static_body_is_refused() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"; 6]);
    let moving = world.spawn_with(
        RigidBodyBundle::kinematic(Position(cell(5, 2)), Collider::aabb(Vec2::splat(8.0))).with((
            Door::new(Condition::flag("open")),
            Flags::new().with("open"),
        )),
    );
    let bare = world.spawn_with((
        Position(cell(8, 2)),
        Door::new(Condition::flag("open")),
        Flags::new().with("open"),
    ));
    let before = layers(&world, moving);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(
        layers(&world, moving),
        before,
        "a refused door writes nothing"
    );
    assert!(!world.get::<Door>(moving).unwrap().is_open());
    assert!(!world.get::<Door>(bare).unwrap().is_open());
    set_open(&mut world, moving, false);
    step(&mut world, &mut schedule);
    assert!(!door_blocks(&mut world, &SpatialFilter::new(), 5, 2));
}

#[test]
fn doors_swap_with_no_navigator_present() {
    let (mut world, mut schedule) = rig();
    let vault = door(&mut world, 5, 2, false);
    let spawned = layers(&world, vault);
    set_open(&mut world, vault, true);
    step(&mut world, &mut schedule);
    assert_eq!(layers(&world, vault), (0, 0));
    set_open(&mut world, vault, false);
    step(&mut world, &mut schedule);
    assert_eq!(layers(&world, vault), spawned);
    assert!(world.resource::<NavGrids>().is_empty());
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
fn another_floor_a_door_on_floor_1_blocks_floor_1s_grid_only() {
    use tungsten_core::set_floor;
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    walls(&mut world, &["............"; 6]);
    let vault = door(&mut world, 5, 2, false);
    set_floor(&mut world, vault, 1);
    step(&mut world, &mut schedule);
    let floors = world.resource::<Floors>().clone();
    let on = |floor| floors.narrow(SpatialFilter::new(), floor);
    let blocks = |world: &mut World| {
        [0, 1].map(|floor| {
            door_blocks(world, &on(floor), 5, 2) && door_blocks(world, &on(floor), 5, 3)
        })
    };
    assert_eq!(blocks(&mut world), [false, true], "shut");
    // Its body on floor 1's copy, the bits it keeps floor 0's.
    assert_eq!(layers(&world, vault), (0b10, !0b1));
    assert_eq!(world.get::<Door>(vault).unwrap().spawned, Some((1, !0b10)));
    set_open(&mut world, vault, true);
    step(&mut world, &mut schedule);
    assert_eq!(blocks(&mut world), [false, false], "open");
    assert_eq!(layers(&world, vault), (0, 0));
    set_open(&mut world, vault, false);
    step(&mut world, &mut schedule);
    assert_eq!(blocks(&mut world), [false, true], "shut again");
    assert_eq!(layers(&world, vault), (0b10, !0b1));
}

#[test]
fn another_floor_a_door_still_blocks_its_floor_after_a_reassigned_copy() {
    use tungsten_core::{Above, PhysicsLayers, insert_floors, set_floor};
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    walls(&mut world, &["............"; 6]);
    let vault = door(&mut world, 5, 2, false);
    set_floor(&mut world, vault, 1);
    step(&mut world, &mut schedule);
    // Floor 1's copy moves from layer 1 to layer 2.
    let physics = PhysicsLayers::new([
        ("world".to_owned(), 0),
        ("world_1".to_owned(), 1),
        ("upper".to_owned(), 2),
    ]);
    let levels: [(i8, &[&str]); 1] = [(1, &["upper"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(&mut world, table));
    step(&mut world, &mut schedule);
    let floors = world.resource::<Floors>().clone();
    let on = |floor| floors.narrow(SpatialFilter::new(), floor);
    // Floor 0's grid now sees layer 1: a box kept in it would block there.
    assert_eq!(on(0).mask() & 0b110, 0b10);
    assert!(door_blocks(&mut world, &on(1), 5, 2));
    assert!(!door_blocks(&mut world, &on(0), 5, 2));
    assert_eq!(layers(&world, vault).0, 0b100);
    let boxes: Vec<u32> = world
        .resource::<NavGrids>()
        .doors
        .iter()
        .map(|door| door.layers)
        .collect();
    assert_eq!(boxes, [0b100], "its shut box in the new copy");
}
