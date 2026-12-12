use super::*;
use crate::ai::perception::PerceptionPlugin;
use tungsten_core::physics::{Position, Velocity};
use tungsten_core::{Plugin, Stage, Transform};

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Neighbours::default());
    world
}

/// A bodiless perceiver at `at`, the index's reader.
fn perceiver(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((Position(at), Perception::new()))
}

/// A bodiless top-down mover at `at`.
fn mover(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((Position(at), TopDownMover::new(60.0)))
}

fn members(world: &World) -> Vec<Entity> {
    world
        .resource::<Neighbours>()
        .members
        .iter()
        .map(|member| member.entity)
        .collect()
}

fn within(world: &World, point: Vec2, radius: f32) -> Vec<Entity> {
    let mut out = Vec::new();
    neighbours_within(world, point, radius, &mut out);
    out
}

#[test]
fn members_go_by_row_then_column_then_the_worlds_order() {
    let mut world = world();
    // Spawned so that a cell's order by key is not its order by point.
    let low = perceiver(&mut world, Vec2::new(40.0, 40.0));
    let high = perceiver(&mut world, Vec2::new(30.0, 30.0));
    let below = perceiver(&mut world, Vec2::new(100.0, 100.0));
    let left = perceiver(&mut world, Vec2::new(-10.0, 30.0));
    let above = perceiver(&mut world, Vec2::new(30.0, -10.0));
    neighbours(&mut world);
    let expected = [above, left, low, high, below];
    assert_eq!(members(&world), expected);
    assert_eq!(within(&world, Vec2::new(40.0, 40.0), 500.0), expected);
    // A query's order is the index's whatever its point.
    assert_eq!(within(&world, Vec2::new(100.0, 100.0), 500.0), expected);
}

#[test]
fn a_radius_reaching_a_cells_corner_finds_the_member_there() {
    let mut world = world();
    let corner = perceiver(&mut world, Vec2::new(64.0, 64.0));
    let past = perceiver(&mut world, Vec2::new(64.5, 64.5));
    neighbours(&mut world);
    let from = Vec2::new(32.0, 32.0);
    let reach = from.distance(Vec2::new(64.0, 64.0));
    assert_eq!(within(&world, from, reach), [corner]);
    assert_eq!(within(&world, from, reach - 0.01), []);
    // A radius ending on cells' edges reaches the members on them.
    let edge = perceiver(&mut world, Vec2::new(128.0, 0.0));
    neighbours(&mut world);
    assert_eq!(within(&world, Vec2::new(64.0, 0.0), 64.0), [edge, corner]);
    assert_eq!(
        within(&world, Vec2::new(64.0, 64.0), 1.0),
        [corner, past],
        "both within a pixel"
    );
}

#[test]
fn a_member_holding_several_roles_is_listed_once() {
    let mut world = world();
    let all = world.spawn_with((
        Position(Vec2::new(10.0, 10.0)),
        TopDownMover::new(60.0),
        Perception::new(),
        Mind::new("guard"),
    ));
    let thinker = world.spawn_with((Position(Vec2::new(20.0, 10.0)), Mind::new("guard")));
    let walker = mover(&mut world, Vec2::new(30.0, 10.0));
    neighbours(&mut world);
    assert_eq!(members(&world), [all, thinker, walker]);
    assert_eq!(world.resource::<Neighbours>().len(), 3);
}

#[test]
fn a_bodiless_mover_is_a_member_with_no_radius() {
    let mut world = world();
    let eye = perceiver(&mut world, Vec2::ZERO);
    let ghost = mover(&mut world, Vec2::new(20.0, 0.0));
    neighbours(&mut world);
    let index = world.resource::<Neighbours>();
    let member = index.members.iter().find(|m| m.entity == ghost).unwrap();
    assert_eq!(
        (member.centre, member.radius, member.velocity, member.flags),
        (Vec2::new(20.0, 0.0), 0.0, Vec2::ZERO, 0)
    );
    assert_eq!(within(&world, Vec2::ZERO, 20.0), [eye, ghost]);
}

#[test]
fn a_perceiver_with_a_transform_and_no_position_is_a_member() {
    let mut world = world();
    let drawn = world.spawn_with((
        Transform::from_position(Vec2::new(5.0, 7.0)),
        Perception::new().with_hearing(None, 1.0),
    ));
    let pointless = world.spawn_with((Perception::new(),));
    neighbours(&mut world);
    let index = world.resource::<Neighbours>();
    assert_eq!(index.len(), 1, "{pointless:?} has no point");
    let member = &index.members[0];
    assert_eq!(
        (member.entity, member.centre, member.flags),
        (drawn, Vec2::new(5.0, 7.0), PERCEIVER | HEARER)
    );
}

#[test]
fn a_body_is_read_at_its_colliders_centre_with_its_largest_half_extent() {
    let mut world = world();
    let body = world.spawn_with((
        Position(Vec2::new(100.0, 50.0)),
        Collider::aabb(Vec2::new(8.0, 4.0)).with_offset(Vec2::new(0.0, -8.0)),
        Velocity(Vec2::new(3.0, 4.0)),
        Perception::new(),
    ));
    neighbours(&mut world);
    let member = world.resource::<Neighbours>().members[0];
    assert_eq!(
        (
            member.entity,
            member.centre,
            member.radius,
            member.velocity,
            member.flags
        ),
        (
            body,
            Vec2::new(100.0, 42.0),
            8.0,
            Vec2::new(3.0, 4.0),
            PERCEIVER
        )
    );
}

#[test]
fn a_query_fills_its_list_afresh_with_members_within_its_radius() {
    let mut world = world();
    let near = perceiver(&mut world, Vec2::new(0.0, 30.0));
    let far = perceiver(&mut world, Vec2::new(0.0, 31.0));
    neighbours(&mut world);
    let mut out = vec![far];
    neighbours_within(&world, Vec2::ZERO, 30.0, &mut out);
    assert_eq!(out, [near], "cleared first, then the exact distance");
    neighbours_within(&world, Vec2::ZERO, f32::NAN, &mut out);
    assert_eq!(out, []);
    neighbours_within(&world, Vec2::ZERO, f32::INFINITY, &mut out);
    assert_eq!(out, [near, far], "every member once");
    let mut bare = World::new();
    perceiver(&mut bare, Vec2::ZERO);
    neighbours_within(&bare, Vec2::ZERO, 10.0, &mut out);
    assert_eq!(out, [], "no index");
}

#[test]
fn a_steady_step_reuses_the_index_storage() {
    let mut world = world();
    perceiver(&mut world, Vec2::ZERO);
    let movers: Vec<Entity> = (0..40)
        .map(|at| mover(&mut world, Vec2::new(at as f32 * 13.0, at as f32 * 7.0)))
        .collect();
    neighbours(&mut world);
    let storage = |world: &World| {
        let index = world.resource::<Neighbours>();
        (
            index.members.as_ptr(),
            index.members.capacity(),
            index.gathered.as_ptr(),
            index.gathered.capacity(),
            index.slots.as_ptr(),
            index.slots.capacity(),
        )
    };
    let first = storage(&world);
    for step in 1..=30 {
        for (at, &entity) in movers.iter().enumerate() {
            // Across cells and back, in another order each step.
            let turn = (step * 37 + at * 11) % 97;
            world.get_mut::<Position>(entity).unwrap().0 =
                Vec2::new(turn as f32 * 9.0 - 300.0, (at * step % 53) as f32 * 11.0);
        }
        neighbours(&mut world);
        assert_eq!(world.resource::<Neighbours>().len(), 41);
        assert_eq!(storage(&world), first, "step {step}");
    }
}

#[test]
fn the_index_idles_without_a_reader() {
    let mut world = world();
    mover(&mut world, Vec2::ZERO);
    world.spawn_with((Position(Vec2::ONE), Mind::new("guard")));
    neighbours(&mut world);
    assert!(world.resource::<Neighbours>().is_empty(), "no perceiver");
    let eye = perceiver(&mut world, Vec2::new(10.0, 0.0));
    neighbours(&mut world);
    assert_eq!(world.resource::<Neighbours>().len(), 3);
    world.despawn(eye);
    neighbours(&mut world);
    assert!(
        world.resource::<Neighbours>().is_empty(),
        "emptied once no one reads it"
    );
    assert_eq!(within(&world, Vec2::ZERO, 100.0), []);
}

#[test]
fn the_index_reads_for_adverts_on_members() {
    let mut world = world();
    let walker = mover(&mut world, Vec2::ZERO);
    let guard = world.spawn_with((Position(Vec2::ONE), Mind::new("guard")));
    neighbours(&mut world);
    assert!(!world.resource::<Neighbours>().built(), "no reader");
    // `think` flags a smart object on a member: the next build reads.
    world.resource_mut::<Neighbours>().adverts = true;
    neighbours(&mut world);
    let index = world.resource::<Neighbours>();
    assert!(index.built());
    assert_eq!(index.len(), 2);
    world.resource_mut::<Neighbours>().adverts = false;
    neighbours(&mut world);
    let index = world.resource::<Neighbours>();
    assert!(index.is_empty() && !index.built(), "idle again");
    // Members as the build takes them: a holder with a point.
    let stone = world.spawn_with((Position(Vec2::ZERO),));
    let pointless = world.spawn_with((Mind::new("guard"),));
    assert!(is_member(&world, walker) && is_member(&world, guard));
    assert!(!is_member(&world, stone) && !is_member(&world, pointless));
}

#[test]
fn ensure_crowd_adds_the_index_and_its_system_once_before_perception() {
    let mut world = World::new();
    world.insert_resource(Neighbours::with_cell(32.0));
    let mut schedule = Schedule::new();
    ensure_crowd(&mut schedule, &mut world);
    PerceptionPlugin.build(&mut schedule, &mut world);
    ensure_crowd(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let names: Vec<&str> = schedule.names(Stage::FixedUpdate).collect();
    let at = |name: &str| names.iter().position(|&found| found == name).unwrap();
    assert_eq!(names.iter().filter(|&&name| name == NEIGHBOURS).count(), 1);
    assert!(at(NEIGHBOURS) < at(PERCEIVE), "{names:?}");
    assert_eq!(
        world.resource::<Neighbours>().cell(),
        32.0,
        "a game's own index is kept"
    );
}

#[test]
#[should_panic(expected = "a cell of 0 px")]
fn a_cell_must_be_positive() {
    let _ = Neighbours::with_cell(0.0);
}

#[test]
fn a_structural_change_gathers_the_holders_again() {
    let mut world = world();
    let eye = perceiver(&mut world, Vec2::ZERO);
    let plain = world.spawn_with((Position(Vec2::new(10.0, 0.0)),));
    let walker = mover(&mut world, Vec2::new(20.0, 0.0));
    neighbours(&mut world);
    assert_eq!(members(&world), [eye, walker]);
    // An insert moves `plain` to a mind's archetype; a removal takes the
    // walker's mover; a despawn and a spawn reuse no stale entry.
    world.insert(plain, Mind::new("guard"));
    neighbours(&mut world);
    assert_eq!(members(&world), [eye, plain, walker]);
    world.remove_component::<TopDownMover>(walker);
    neighbours(&mut world);
    assert_eq!(members(&world), [eye, plain]);
    world.despawn(plain);
    let late = mover(&mut world, Vec2::new(30.0, 0.0));
    neighbours(&mut world);
    assert_eq!(members(&world), [eye, late]);
    // With nothing structural, the gathered holders stand, read anew.
    world.get_mut::<Position>(late).unwrap().0 = Vec2::new(-200.0, 0.0);
    neighbours(&mut world);
    assert_eq!(members(&world), [late, eye]);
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
fn across_floors_within_visits_a_floors_members_given_one() {
    use tungsten_core::set_floor;
    // A member on each floor 10 px off: a floor's query visits its own
    // alone, no floor's both. Without a table every member is on floor 0,
    // its `Floor` unread.
    for table in [false, true] {
        let mut world = world();
        if table {
            floors_table(&mut world);
        }
        let below = perceiver(&mut world, Vec2::new(0.0, 10.0));
        let above = perceiver(&mut world, Vec2::new(10.0, 0.0));
        set_floor(&mut world, above, 1);
        neighbours(&mut world);
        let index = world.resource::<Neighbours>();
        let visit = |floor: Option<i8>| {
            let mut seen = Vec::new();
            index.within(Vec2::ZERO, 20.0, floor, |member| seen.push(member.entity));
            let mut at = Vec::new();
            index.within_at(Vec2::ZERO, 20.0, floor, |_, member| at.push(member.entity));
            assert_eq!(seen, at, "within_at visits the same");
            seen.sort_by_key(|entity| entity.id());
            seen
        };
        assert_eq!(visit(None), [below, above], "table {table}");
        let (on_0, on_1) = if table {
            (vec![below], vec![above])
        } else {
            (vec![below, above], vec![])
        };
        assert_eq!(visit(Some(0)), on_0, "table {table}");
        assert_eq!(visit(Some(1)), on_1, "table {table}");
        assert_eq!(
            within(&world, Vec2::ZERO, 20.0).len(),
            2,
            "`neighbours_within` reads every floor"
        );
    }
}

#[test]
fn across_floors_a_member_a_record_and_a_perception_keep_their_sizes() {
    // A member's floor and a record's sit in their padding.
    assert_eq!(std::mem::size_of::<Member>(), 56);
    assert_eq!(std::mem::size_of::<crate::Recall>(), 28);
    assert_eq!(std::mem::size_of::<Perception>(), 480);
}

/// A World with the index, `AiDetail` and a 320 × 240 view at the origin.
fn detailed() -> World {
    let mut world = world();
    world.insert_resource(AiDetail::new());
    world.insert_resource(tungsten_core::CameraState::new());
    world.insert_resource(tungsten_core::WindowSize {
        width: 320,
        height: 240,
    });
    world
}

/// `entity`'s membership and band, each read from the band slots and
/// checked against the bands' search (`D-342`).
fn read_slots(world: &World, entity: Entity) -> (bool, AiBand) {
    let index = world.resource::<Neighbours>();
    (index.holds(entity), index.band_of(entity))
}

#[test]
fn the_band_slots_follow_the_bands_through_a_reused_slot_and_an_idle_step() {
    let mut world = detailed();
    let near = perceiver(&mut world, Vec2::new(100.0, 100.0));
    let far = mover(&mut world, Vec2::new(100.0, 1_000.0));
    let stranger = world.spawn_with((Position(Vec2::new(100.0, 2_000.0)),));
    neighbours(&mut world);
    assert_eq!(read_slots(&world, near), (true, AiBand::Near));
    assert_eq!(read_slots(&world, far), (true, AiBand::Far));
    assert_eq!(read_slots(&world, stranger), (false, AiBand::Near));
    // The far one gone and its slot taken by a stranger: neither a member
    // until the new one moves.
    world.despawn(far);
    let reused = world.spawn_with((Position(Vec2::new(100.0, 3_000.0)),));
    assert_eq!(reused.id(), far.id(), "the slot reused");
    neighbours(&mut world);
    assert_eq!(read_slots(&world, far), (false, AiBand::Near));
    assert_eq!(read_slots(&world, reused), (false, AiBand::Near));
    world.insert(reused, TopDownMover::new(60.0));
    neighbours(&mut world);
    assert_eq!(read_slots(&world, reused), (true, AiBand::Far));
    assert_eq!(read_slots(&world, far), (false, AiBand::Near));
    // A member past the last build's highest slot.
    let late = mover(&mut world, Vec2::new(100.0, 4_000.0));
    assert_eq!(read_slots(&world, late), (false, AiBand::Near));
    neighbours(&mut world);
    assert_eq!(read_slots(&world, late), (true, AiBand::Far));
    // Nothing reads it: emptied, its slots with it, and a far member
    // still alive reads near.
    world.despawn(near);
    let _ = world.remove_resource::<AiDetail>();
    neighbours(&mut world);
    assert!(world.resource::<Neighbours>().is_empty());
    for entity in [reused, late, stranger] {
        assert_eq!(read_slots(&world, entity), (false, AiBand::Near));
    }
    // Read again: built again, its bands new.
    world.insert_resource(AiDetail::new());
    neighbours(&mut world);
    assert_eq!(read_slots(&world, reused), (true, AiBand::Far));
    assert_eq!(read_slots(&world, late), (true, AiBand::Far));
}

/// The negative control: the bands emptied alone, their slots left as
/// they were, fail the reads' comparison.
#[test]
#[should_panic(expected = "the band slots differ from the bands")]
fn band_slots_left_behind_by_their_bands_fail_the_comparison() {
    let mut world = detailed();
    let far = mover(&mut world, Vec2::new(100.0, 1_000.0));
    neighbours(&mut world);
    assert_eq!(read_slots(&world, far), (true, AiBand::Far));
    world.resource_mut::<Neighbours>().bands.clear();
    let _ = world.resource::<Neighbours>().band_of(far);
}
