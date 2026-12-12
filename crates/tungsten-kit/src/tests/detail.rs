use super::*;
use crate::ai::mind::Mind;
use crate::ai::neighbours::NEIGHBOURS;
use crate::ai::perception::{Perception, PerceptionPlugin};
use crate::foundation::tags::{TagFilter, Tags};
use glam::Vec2;
use tungsten_core::physics::{PhysicsPlugin, Position};
use tungsten_core::{
    CameraState, CommandBuffer, Plugin, Schedule, Stage, TilemapRegistry, Time, WindowSize,
};

/// A World with the index, the queue and a 320 × 240 view at the origin.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Neighbours::default());
    world.insert_resource(AiQueue::default());
    world.insert_resource(CameraState::new());
    world.insert_resource(WindowSize {
        width: 320,
        height: 240,
    });
    world
}

/// The index's build, as its system runs it.
fn build(world: &mut World) {
    crate::ai::neighbours::neighbours(world);
}

fn perceiver(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((Position(at), Perception::new()))
}

fn key(entity: Entity) -> (bool, u64) {
    (true, u64::from(entity.id()))
}

/// Every piece of `work` in its lane's order.
fn lane(world: &World, work: AiWork) -> Vec<Entity> {
    world.resource::<AiQueue>().lanes[work.lane()]
        .iter()
        .filter_map(|piece| match piece.subject {
            Subject::Entity(entity) => Some(entity),
            Subject::Layer(_) => None,
        })
        .collect()
}

#[test]
fn a_band_turns_far_past_its_hold_and_near_within_near() {
    let detail = AiDetail::new();
    assert_eq!(detail.band(160.0, None), AiBand::Near);
    assert_eq!(detail.band(161.0, None), AiBand::Far, "new: far past near");
    assert_eq!(detail.band(200.0, Some(AiBand::Near)), AiBand::Near, "held");
    assert_eq!(detail.band(224.0, Some(AiBand::Near)), AiBand::Near);
    assert_eq!(detail.band(224.5, Some(AiBand::Near)), AiBand::Far);
    assert_eq!(detail.band(200.0, Some(AiBand::Far)), AiBand::Far, "held");
    assert_eq!(detail.band(160.0, Some(AiBand::Far)), AiBand::Near);
}

#[test]
fn members_take_their_bands_by_the_view_and_keep_them_in_the_hold() {
    let mut world = world();
    world.insert_resource(AiDetail::new());
    let inside = perceiver(&mut world, Vec2::new(100.0, 100.0));
    let near = perceiver(&mut world, Vec2::new(-150.0, 100.0));
    let held = perceiver(&mut world, Vec2::new(320.0 + 200.0, 100.0));
    let far = perceiver(&mut world, Vec2::new(100.0, 240.0 + 400.0));
    build(&mut world);
    let bands = |world: &World| [inside, near, held, far].map(|entity| ai_band(world, entity));
    // A new member in the hold takes far.
    assert_eq!(
        bands(&world),
        [AiBand::Near, AiBand::Near, AiBand::Far, AiBand::Far]
    );
    // Into the hold from near: kept near; within near: near.
    world.get_mut::<Position>(near).unwrap().0 = Vec2::new(-200.0, 100.0);
    world.get_mut::<Position>(held).unwrap().0 = Vec2::new(320.0 + 100.0, 100.0);
    build(&mut world);
    assert_eq!(
        bands(&world),
        [AiBand::Near, AiBand::Near, AiBand::Near, AiBand::Far]
    );
    // Past the hold: far; into it from far: kept far.
    world.get_mut::<Position>(near).unwrap().0 = Vec2::new(-300.0, 100.0);
    world.get_mut::<Position>(far).unwrap().0 = Vec2::new(100.0, 240.0 + 200.0);
    build(&mut world);
    assert_eq!(
        bands(&world),
        [AiBand::Near, AiBand::Far, AiBand::Near, AiBand::Far]
    );
    assert_eq!(slowed(&world, near), 4.0);
    assert_eq!(slowed(&world, inside), 1.0);
}

#[test]
fn without_a_view_or_ai_detail_every_member_is_near() {
    let mut world = world();
    let far = perceiver(&mut world, Vec2::new(5_000.0, 5_000.0));
    build(&mut world);
    assert_eq!(ai_band(&world, far), AiBand::Near, "no AiDetail");
    world.insert_resource(AiDetail::new());
    build(&mut world);
    assert_eq!(ai_band(&world, far), AiBand::Far);
    let _ = world.remove_resource::<CameraState>();
    build(&mut world);
    assert_eq!(ai_band(&world, far), AiBand::Near, "no view");
    let stranger = world.spawn_with((Position(Vec2::new(9_000.0, 0.0)),));
    assert_eq!(ai_band(&world, stranger), AiBand::Near, "no member");
    assert_eq!(slowed(&world, stranger), 1.0);
}

#[test]
fn a_pass_reads_each_slow_factor_as_slowed_does() {
    let mut world = world();
    let inside = perceiver(&mut world, Vec2::new(100.0, 100.0));
    let far = perceiver(&mut world, Vec2::new(100.0, 240.0 + 400.0));
    let stranger = world.spawn_with((Position(Vec2::new(9_000.0, 0.0)),));
    let all = [inside, far, stranger];
    let mut slows = vec![7.0];
    build(&mut world);
    slowed_each(&world, &all, &mut slows);
    assert!(slows.is_empty(), "no AiDetail: every factor 1");
    world.insert_resource(AiDetail::new().with_slow(3));
    build(&mut world);
    slowed_each(&world, &all, &mut slows);
    assert_eq!(slows, [1.0, 3.0, 1.0]);
    for (&entity, &slow) in all.iter().zip(&slows) {
        check_slowed(&world, entity, slow);
    }
    let index = world.remove_resource::<Neighbours>().unwrap();
    slowed_each(&world, &all, &mut slows);
    assert!(slows.is_empty(), "no index: every factor 1");
    assert_eq!(all.map(|entity| slowed(&world, entity)), [1.0; 3]);
    world.insert_resource(index);
    slowed_each(&world, &[], &mut slows);
    assert!(slows.is_empty());
}

#[test]
fn a_mover_or_a_mind_is_banded_only_with_ai_detail() {
    let mut world = world();
    let thinker = world.spawn_with((Position(Vec2::new(2_000.0, 0.0)), Mind::new("guard")));
    build(&mut world);
    assert!(
        world.resource::<Neighbours>().is_empty(),
        "nothing reads it"
    );
    world.insert_resource(AiDetail::new());
    build(&mut world);
    assert_eq!(world.resource::<Neighbours>().len(), 1);
    assert_eq!(ai_band(&world, thinker), AiBand::Far);
}

#[test]
fn the_split_is_proportional_and_its_remainder_starts_a_lane_later_each_step() {
    let budgets = [None, Some(32), Some(8), None];
    // 10 waiting against a cap of 5: 2, 1, 1, 0 by floor, one left over.
    assert_eq!(split(5, [4, 2, 3, 1], budgets, 0), [3, 1, 1, 0]);
    assert_eq!(split(5, [4, 2, 3, 1], budgets, 1), [2, 2, 1, 0]);
    assert_eq!(split(5, [4, 2, 3, 1], budgets, 3), [2, 1, 1, 1]);
    // A lane past its budget waits counted at its budget.
    assert_eq!(split(10, [0, 0, 50, 0], budgets, 0), [2, 0, 8, 0]);
    // A cap under the lane count turns over the lanes with work.
    let turns: Vec<[u32; 4]> = (0..4)
        .map(|turn| split(1, [1, 1, 0, 1], budgets, turn))
        .collect();
    assert_eq!(
        turns,
        [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 0, 1], [0, 0, 0, 1]]
    );
}

#[test]
fn the_rest_of_the_cap_goes_in_lane_order_up_to_each_budget() {
    let budgets = [Some(2), Some(32), Some(8), None];
    assert_eq!(split(40, [1, 3, 0, 0], budgets, 2), [2, 32, 6, 0]);
    assert_eq!(split(60, [0, 0, 0, 0], budgets, 0), [2, 32, 8, 18]);
    let unbounded = [None, Some(32), Some(8), None];
    assert_eq!(split(4, [0, 4, 0, 0], unbounded, 0), [0, 4, 0, 0]);
}

#[test]
fn without_a_cap_each_lane_serves_its_budget() {
    let mut world = world();
    ai_queue(&mut world);
    let queue = world.resource::<AiQueue>();
    assert_eq!(queue.step, 1, "the step counted");
    assert_eq!(queue.allowance(AiWork::Choice, Some(32)), Some(32));
    assert_eq!(queue.allowance(AiWork::Search, Some(8)), Some(8));
    assert_eq!(queue.allowance(AiWork::Look, None), None, "unbounded");
    world.insert_resource(AiBudget::new().with_cap(3));
    let thinker = world.spawn();
    world
        .resource_mut::<AiQueue>()
        .push(AiWork::Choice, thinker, key(thinker));
    ai_queue(&mut world);
    let queue = world.resource::<AiQueue>();
    assert_eq!(queue.allowance(AiWork::Choice, Some(32)), Some(1));
    assert_eq!(
        queue.allowance(AiWork::Look, None),
        Some(2),
        "the rest, to the first lane"
    );
}

#[test]
fn a_cap_of_one_under_a_look_due_every_step_serves_a_waiting_choice_within_four_steps() {
    let mut world = world();
    world.insert_resource(AiBudget::new().with_cap(1));
    let eyes: Vec<Entity> = (0..16).map(|_| world.spawn()).collect();
    let thinker = world.spawn();
    // The choice falls due at each turn of the remainder in its own run.
    for start in 0..4 {
        world.insert_resource(AiQueue::default());
        let mut chosen = None;
        for step in 0..8 {
            ai_queue(&mut world);
            let queue = world.resource_mut::<AiQueue>();
            // The look pass: two looks fall due every step, past the cap,
            // so looks always wait at the step's start.
            for eye in &eyes[2 * step..2 * step + 2] {
                queue.push(AiWork::Look, *eye, key(*eye));
            }
            for _ in 0..queue.allowance(AiWork::Look, None).unwrap() {
                queue.pop(AiWork::Look);
            }
            // The choice pass.
            if step == start {
                queue.push(AiWork::Choice, thinker, key(thinker));
            }
            if queue.allowance(AiWork::Choice, Some(32)).unwrap() > 0
                && queue.pop(AiWork::Choice).is_some()
            {
                chosen.get_or_insert(step);
            }
        }
        let chosen = chosen.expect("the choice was served");
        assert!(
            chosen - start <= 4,
            "due at step {start}, served at {chosen}"
        );
        assert!(world.resource::<AiQueue>().waiting(AiWork::Look) > 0);
    }
}

#[test]
fn near_work_is_served_before_far() {
    let mut world = world();
    world.insert_resource(AiDetail::new());
    let far = perceiver(&mut world, Vec2::new(3_000.0, 0.0));
    let near = perceiver(&mut world, Vec2::new(10.0, 10.0));
    build(&mut world);
    let queue = world.resource_mut::<AiQueue>();
    queue.push(AiWork::Choice, far, key(far));
    queue.push(AiWork::Choice, near, key(near));
    order_lane(&mut world, AiWork::Choice);
    assert_eq!(lane(&world, AiWork::Choice), [near, far]);
}

#[test]
fn a_lane_serves_the_oldest_first_then_by_the_worlds_order() {
    let mut world = world();
    let [a, b, c] = [world.spawn(), world.spawn(), world.spawn()];
    let queue = world.resource_mut::<AiQueue>();
    queue.push(AiWork::Search, c, key(c));
    queue.step += 1;
    queue.push(AiWork::Search, b, key(b));
    queue.push(AiWork::Search, a, key(a));
    // Without AiDetail the lane keeps its order of arrival.
    order_lane(&mut world, AiWork::Search);
    assert_eq!(lane(&world, AiWork::Search), [c, b, a]);
    world.insert_resource(AiDetail::new());
    order_lane(&mut world, AiWork::Search);
    assert_eq!(
        lane(&world, AiWork::Search),
        [c, a, b],
        "oldest, then by key"
    );
    let queue = world.resource_mut::<AiQueue>();
    assert_eq!(queue.pop(AiWork::Search), Some(c));
    queue.count(AiWork::Search, 1);
    assert_eq!(
        (queue.waiting(AiWork::Search), queue.served(AiWork::Search)),
        (2, 1)
    );
}

/// Two perceivers looking every step at a target, the look lane's budget
/// one: they take turns, a waiting look running first at the next pass.
#[test]
fn a_waiting_look_runs_first_at_the_next_pass() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(AiBudget::new().with_looks(1));
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let dt = 1.0 / 60.0;
    let sees = TagFilter::new().any(["team.player"]);
    let eye = |world: &mut World, x: f32| {
        world.spawn_with((
            Position(Vec2::new(x, 0.0)),
            Perception::new()
                .with_sight(200.0, sees.clone())
                .with_look_every(dt),
        ))
    };
    let (first, second) = (eye(&mut world, 0.0), eye(&mut world, 10.0));
    world.spawn_with((Position(Vec2::new(50.0, 0.0)), Tags::new(["team.player"])));
    let mut looked = Vec::new();
    for _ in 0..4 {
        world.resource_mut::<Time>().advance_frame(dt);
        schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
        let fresh = |entity| {
            world
                .get::<Perception>(entity)
                .unwrap()
                .freshest()
                .is_some_and(|record| record.age() == 0.0)
        };
        looked.push([fresh(first), fresh(second)]);
    }
    assert_eq!(
        looked,
        [[true, false], [false, true], [true, false], [false, true]]
    );
    let queue = world.resource::<AiQueue>();
    assert_eq!(
        (queue.served(AiWork::Look), queue.waiting(AiWork::Look)),
        (4, 1)
    );
}

#[test]
fn a_restore_empties_the_lanes_and_frees_the_waiting_work() {
    let mut world = world();
    let eye = perceiver(&mut world, Vec2::ZERO);
    world.get_mut::<Perception>(eye).unwrap().waiting = true;
    let thinker = world.spawn_with((Mind::new("guard"),));
    world.get_mut::<Mind>(thinker).unwrap().run.queued = true;
    let queue = world.resource_mut::<AiQueue>();
    queue.push(AiWork::Look, eye, key(eye));
    queue.push(AiWork::Choice, thinker, key(thinker));
    queue.shares = Some([1, 0, 0, 0]);
    restore_queue(&mut world);
    let queue = world.resource::<AiQueue>();
    assert_eq!(AiWork::ALL.map(|work| queue.waiting(work)), [0, 0, 0, 0]);
    assert_eq!(queue.shares, None);
    assert!(!world.get::<Perception>(eye).unwrap().waiting);
    assert!(!world.get::<Mind>(thinker).unwrap().run.queued);
}

#[test]
fn ensure_crowd_orders_the_queue_before_the_index() {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let names: Vec<&str> = schedule.names(Stage::FixedUpdate).collect();
    let at = |name: &str| names.iter().position(|&found| found == name).unwrap();
    assert!(at(AI_QUEUE) < at(NEIGHBOURS), "{names:?}");
    assert!(world.has_resource::<AiQueue>() && world.has_resource::<AiBudget>());
}

/// Three perceivers looking every two steps, the look lane's budget one: the
/// third's first look waits in the lane, and a restore frees it to fall due
/// again at the next pass.
#[test]
#[ignore = "known issue: a look a restore frees does not fall due again"]
fn a_look_freed_by_a_restore_falls_due_at_the_next_pass() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(AiBudget::new().with_looks(1));
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let dt = 1.0 / 60.0;
    let sees = TagFilter::new().any(["team.player"]);
    let eyes: [Entity; 3] = std::array::from_fn(|at| {
        world.spawn_with((
            Position(Vec2::new(at as f32 * 10.0, 0.0)),
            Perception::new()
                .with_sight(200.0, sees.clone())
                .with_look_every(2.0 / 60.0),
        ))
    });
    let quarry = world.spawn_with((Position(Vec2::new(50.0, 0.0)), Tags::new(["team.player"])));
    let mut step = |world: &mut World| {
        world.resource_mut::<Time>().advance_frame(dt);
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    };
    step(&mut world);
    // The first looked, the second's first look is a step off and the
    // third's, due past the room, waits.
    let [first, _, third] = eyes;
    assert!(world.get::<Perception>(first).unwrap().sees(quarry));
    assert!(world.get::<Perception>(third).unwrap().waiting);
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Look), 1);
    restore_queue(&mut world);
    assert!(!world.get::<Perception>(third).unwrap().waiting);
    step(&mut world);
    let perception = world.get::<Perception>(third).unwrap();
    assert!(
        perception.sees(quarry) || perception.waiting,
        "its look falls due again at the pass after the restore: it neither looked nor \
         waits, the lane holding {}",
        world.resource::<AiQueue>().waiting(AiWork::Look)
    );
}
