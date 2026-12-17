use super::*;
use crate::foundation::tags::{TagFilter, Tags};
use crate::motion::platformer::PlatformerControllerPlugin;
use tungsten_core::physics::{PhysicsPlugin, RigidBodyBundle};
use tungsten_core::{Bundle, CommandBuffer, Stage, Time};

const DT: f32 = 1.0 / 60.0;

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    PlatformerControllerPlugin.build(&mut schedule, &mut world);
    WalkerPlugin.build(&mut schedule, &mut world);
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

/// A static box from `x0` to `x1` across, `top` to `bottom` down.
fn block(world: &mut World, x0: f32, x1: f32, top: f32, bottom: f32) -> Entity {
    let half = Vec2::new((x1 - x0) * 0.5, (bottom - top) * 0.5);
    world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(x0 + half.x, top + half.y)),
        Collider::aabb(half),
    ))
}

/// Ground from `x0` to `x1`, its top at `top`.
fn ground(world: &mut World, x0: f32, x1: f32, top: f32) -> Entity {
    block(world, x0, x1, top, top + 20.0)
}

/// A walker, 16 × 24 on a controller running 120 px/s under 1,500 px/s²,
/// its feet at `feet`.
fn walker(world: &mut World, feet: Vec2, walker: Walker) -> Entity {
    walker_running(world, feet, 120.0, walker)
}

fn walker_running(world: &mut World, feet: Vec2, run: f32, walker: Walker) -> Entity {
    world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(feet - Vec2::new(0.0, 12.0)),
            Collider::aabb(Vec2::new(8.0, 12.0)),
        )
        .with((
            PlatformerController::new(run, 300.0).with_gravity(1_500.0),
            walker,
            Intent::default(),
        )),
    )
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

fn heading(world: &World, entity: Entity) -> f32 {
    world.get::<Walker>(entity).unwrap().heading()
}

#[test]
fn a_walker_turns_at_a_wall_and_at_a_ledge() {
    // Right to the wall, which it cannot hop, back left to the ground's
    // end, and right again: never off the ground.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 400.0, 300.0);
    block(&mut world, 300.0, 320.0, 220.0, 300.0);
    let goblin = walker(&mut world, Vec2::new(100.0, 300.0), Walker::new(1.0));
    let mut turns = Vec::new();
    let (mut most, mut least) = (f32::MIN, f32::MAX);
    let mut last = heading(&world, goblin);
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        let now = heading(&world, goblin);
        if now != last {
            turns.push((now, at(&world, goblin).x));
            last = now;
        }
        most = most.max(at(&world, goblin).x);
        least = least.min(at(&world, goblin).x);
        assert!(at(&world, goblin).y < 300.0, "never off the ground");
    }
    assert!(turns.len() >= 2, "{turns:?}");
    assert_eq!(turns[0].0, -1.0, "at the wall");
    assert!(turns[0].1 > 270.0, "{turns:?}");
    assert_eq!(turns[1].0, 1.0, "at the ledge");
    assert!(turns[1].1 < 30.0, "{turns:?}");
    assert!(most <= 292.0 && least >= -8.0, "{least} to {most}");
    assert!(world.get::<Walker>(goblin).unwrap().ahead().is_some());
}

#[test]
fn a_walker_steps_off_a_drop_within_its_reach() {
    // A 40 px drop: with a drop of 64 it walks off it onto the lower
    // ground; with none it turns back at the ledge.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 200.0, 260.0);
    ground(&mut world, 200.0, 600.0, 300.0);
    let stepper = walker(
        &mut world,
        Vec2::new(100.0, 260.0),
        Walker::new(1.0).with_drop(64.0),
    );
    steps(&mut world, &mut schedule, 180);
    assert!(at(&world, stepper).x > 220.0, "{}", at(&world, stepper));
    assert!(
        (at(&world, stepper).y - 288.0).abs() < 1.0,
        "on the lower ground"
    );
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 200.0, 260.0);
    ground(&mut world, 200.0, 600.0, 300.0);
    let keeper = walker(&mut world, Vec2::new(100.0, 260.0), Walker::new(1.0));
    steps(&mut world, &mut schedule, 120);
    assert_eq!(heading(&world, keeper), -1.0, "turned at the ledge");
    assert!((at(&world, keeper).y - 248.0).abs() < 1.0, "still above");
}

#[test]
fn a_walker_hops_a_body_with_room_over_its_head() {
    // A crate, a dynamic body, sits in its way: it hops it and walks on
    // past it.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 600.0, 300.0);
    let crate_ = world.spawn_with(RigidBodyBundle::dynamic(
        Position(Vec2::new(200.0, 292.0)),
        Collider::aabb(Vec2::splat(8.0)),
    ));
    let hopper = walker(
        &mut world,
        Vec2::new(100.0, 300.0),
        Walker::new(1.0).with_hop(500.0, 20.0),
    );
    let mut hopped = false;
    let mut highest = f32::MAX;
    for _ in 0..240 {
        step(&mut world, &mut schedule);
        hopped |= world.get::<Walker>(hopper).unwrap().ahead() == Some(Ahead::Hop);
        highest = highest.min(at(&world, hopper).y);
    }
    assert!(hopped);
    assert!(highest < 260.0, "up over it: {highest}");
    assert!(
        at(&world, hopper).x > at(&world, crate_).x + 20.0,
        "past it"
    );
}

#[test]
fn a_walker_with_no_room_ends_at_the_wall() {
    // A wall taller than the way its hop keeps clear: no room, and a
    // walker that stops at its ends stands there.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 600.0, 300.0);
    block(&mut world, 200.0, 220.0, 200.0, 300.0);
    let stopper = walker(
        &mut world,
        Vec2::new(100.0, 300.0),
        Walker::new(1.0).with_hop(500.0, 20.0).stopping(),
    );
    steps(&mut world, &mut schedule, 120);
    let stood = at(&world, stopper);
    steps(&mut world, &mut schedule, 30);
    assert_eq!(at(&world, stopper), stood, "it stands");
    assert!(stood.x > 180.0 && stood.x <= 192.0, "at the wall: {stood}");
    assert_eq!(
        world.get::<Walker>(stopper).unwrap().ahead(),
        Some(Ahead::End)
    );
    assert_eq!(world.get::<Intent>(stopper).unwrap().movement(), Vec2::ZERO);
}

/// A leaper after a gap of `gap` px past ground ending at x 200, its run
/// `run` px/s at `pace`: where it ends.
fn leap_over(gap: f32, run: f32, pace: f32) -> Vec2 {
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 200.0, 300.0);
    ground(&mut world, 200.0 + gap, 800.0, 300.0);
    let leaper = walker_running(
        &mut world,
        Vec2::new(120.0, 300.0),
        run,
        Walker::new(1.0)
            .with_pace(pace)
            .with_leap(200.0, 500.0, 0.2)
            .stopping(),
    );
    steps(&mut world, &mut schedule, 300);
    at(&world, leaper)
}

#[test]
fn a_walker_leaps_a_gap_its_reach_spans_and_not_a_wider_one() {
    // Its reach at full pace, 200 px/s run: 200 · 0.2 + 200 · (0.667 −
    // 0.2), about 133 px, less 16 of slack: an 80 px gap it leaps, a 160 px
    // one it stops before.
    let over = leap_over(80.0, 200.0, 1.0);
    assert!(over.x > 280.0 && (over.y - 288.0).abs() < 1.0, "{over}");
    let short = leap_over(160.0, 200.0, 1.0);
    assert!(short.x < 200.0 && (short.y - 288.0).abs() < 1.0, "{short}");
}

#[test]
fn a_walker_at_half_pace_refuses_a_gap_only_full_pace_spans() {
    // A 100 px gap: at full pace its reach is about 133 px, at half pace
    // about 87, less 16 either way.
    let full = leap_over(100.0, 200.0, 1.0);
    assert!(full.x > 300.0, "{full}");
    let half = leap_over(100.0, 200.0, 0.5);
    assert!(half.x < 200.0 && (half.y - 288.0).abs() < 1.0, "{half}");
}

#[test]
fn a_walker_toward_a_target_turns_to_its_side() {
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 800.0, 300.0);
    let hero = world.spawn_with((
        Position(Vec2::new(100.0, 288.0)),
        Tags::new(["team.player"]),
    ));
    let stalker = walker(
        &mut world,
        Vec2::new(400.0, 300.0),
        Walker::new(1.0).toward(Target::nearest(TagFilter::new().any(["team.player"]))),
    );
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, stalker), -1.0, "turned to the hero's side");
    // Within 8 px of it, it keeps its heading.
    world.get_mut::<Position>(hero).unwrap().0 = at(&world, stalker) + Vec2::new(6.0, 0.0);
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, stalker), -1.0);
    world.get_mut::<Position>(hero).unwrap().0 = at(&world, stalker) + Vec2::new(40.0, 0.0);
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, stalker), 1.0);
}

#[test]
fn a_walkers_heading_round_trips_through_a_save() {
    // Its heading and settings save; what it judged does not.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 400.0, 300.0);
    block(&mut world, 300.0, 320.0, 220.0, 300.0);
    let goblin = walker(
        &mut world,
        Vec2::new(250.0, 300.0),
        Walker::new(1.0).with_hop(500.0, 20.0).with_drop(32.0),
    );
    steps(&mut world, &mut schedule, 90);
    let saved = serde_json::to_value(world.get::<Walker>(goblin).unwrap()).unwrap();
    assert_eq!(saved["heading"], serde_json::json!("left"));
    assert_eq!(
        saved["hop"],
        serde_json::json!({ "rise": 500.0, "clear": 20.0 })
    );
    let loaded: Walker = serde_json::from_value(saved).unwrap();
    assert_eq!((loaded.heading(), loaded.ahead()), (-1.0, None));
    let mine = world.get::<Walker>(goblin).unwrap();
    assert_eq!(
        (loaded.pace, loaded.drop, loaded.hop),
        (mine.pace, mine.drop, mine.hop)
    );
}

#[test]
fn a_walker_without_a_controller_is_refused() {
    // On a body with no controller, or a dynamic one, it writes nothing.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 400.0, 300.0);
    let bare = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(Vec2::new(100.0, 288.0)),
            Collider::aabb(Vec2::splat(8.0)),
        )
        .with((Walker::new(1.0), Intent::default())),
    );
    let rolling = world.spawn_with(
        RigidBodyBundle::dynamic(
            Position(Vec2::new(200.0, 280.0)),
            Collider::aabb(Vec2::splat(8.0)),
        )
        .with((
            PlatformerController::new(120.0, 300.0),
            Walker::new(1.0),
            Intent::default(),
        )),
    );
    steps(&mut world, &mut schedule, 10);
    for refused in [bare, rolling] {
        assert_eq!(world.get::<Intent>(refused).unwrap().movement(), Vec2::ZERO);
        assert_eq!(world.get::<Walker>(refused).unwrap().ahead(), None);
    }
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
fn another_floor_a_walkers_casts_keep_to_its_floor() {
    use tungsten_core::set_floor;
    // Ground from 0 to 400 on each floor, and a wall at 300 on floor 0
    // alone: floor 0's walker turns at the wall, floor 1's walks past it
    // to its ground's end, neither leaving its ground.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    ground(&mut world, 0.0, 400.0, 300.0);
    let upper = ground(&mut world, 0.0, 400.0, 300.0);
    set_floor(&mut world, upper, 1);
    block(&mut world, 300.0, 320.0, 220.0, 300.0);
    let below = walker(&mut world, Vec2::new(100.0, 300.0), Walker::new(1.0));
    let above = walker(&mut world, Vec2::new(100.0, 300.0), Walker::new(1.0));
    set_floor(&mut world, above, 1);
    let mut turned = [None, None];
    for _ in 0..400 {
        step(&mut world, &mut schedule);
        for (i, goblin) in [below, above].into_iter().enumerate() {
            assert!(at(&world, goblin).y < 300.0, "never off its ground");
            if turned[i].is_none() && heading(&world, goblin) < 0.0 {
                turned[i] = Some(at(&world, goblin).x);
            }
        }
    }
    let [Some(wall), Some(ledge)] = turned else {
        panic!("{turned:?}");
    };
    assert!(wall > 270.0 && wall <= 292.0, "floor 0 at its wall: {wall}");
    assert!(ledge > 330.0, "floor 1 past it, at its ledge: {ledge}");
}

// Redo 8.4 (`D-343`): a goal, run-time settings and a hop's `none`.

/// Steps until `done` holds, at most `count` steps: whether it held.
fn steps_until(
    world: &mut World,
    schedule: &mut Schedule,
    count: usize,
    done: impl Fn(&World) -> bool,
) -> bool {
    for _ in 0..count {
        step(world, schedule);
        if done(world) {
            return true;
        }
    }
    false
}

fn arrived(world: &World, entity: Entity) -> bool {
    world.get::<Walker>(entity).unwrap().arrived()
}

fn hero_at(world: &mut World, x: f32) -> Entity {
    world.spawn_with((Position(Vec2::new(x, 288.0)), Tags::new(["team.player"])))
}

fn to_the_hero() -> Target {
    Target::nearest(TagFilter::new().any(["team.player"]))
}

#[test]
fn a_walker_stands_at_its_goal() {
    // Heading left, sent to a goal 300 px right: it turns, walks there and
    // stands within 12 px of it, its stop written.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 800.0, 300.0);
    let goer = walker(&mut world, Vec2::new(100.0, 300.0), Walker::new(-1.0));
    let goal = Vec2::new(400.0, 288.0);
    world.get_mut::<Walker>(goer).unwrap().set_goal(Some(goal));
    assert!(
        steps_until(&mut world, &mut schedule, 300, |world| arrived(world, goer)),
        "{}",
        at(&world, goer)
    );
    assert_eq!(heading(&world, goer), 1.0, "turned to the goal");
    steps(&mut world, &mut schedule, 30);
    let stood = at(&world, goer);
    assert!((stood.x - goal.x).abs() <= 12.0, "it stands there: {stood}");
    let mine = world.get::<Walker>(goer).unwrap();
    assert!(mine.arrived() && !mine.blocked());
    assert_eq!((mine.goal(), mine.ahead()), (Some(goal), None));
    assert_eq!(world.get::<Intent>(goer).unwrap().movement(), Vec2::ZERO);
    // Off, it has neither arrived nor been blocked.
    world.get_mut::<Walker>(goer).unwrap().set_on(false);
    assert!(!world.get::<Walker>(goer).unwrap().arrived());
}

#[test]
#[should_panic(expected = "Walker::set_goal: the goal must be finite")]
fn a_walkers_goal_off_the_plane_is_refused() {
    Walker::new(1.0).set_goal(Some(Vec2::new(f32::NAN, 0.0)));
}

#[test]
fn a_walker_waits_at_an_end_toward_its_goal() {
    // A wall it cannot hop stands between it and its goal: it waits at the
    // wall, blocked, and never turns back, though it turns at its ends.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 600.0, 300.0);
    block(&mut world, 300.0, 320.0, 220.0, 300.0);
    let goer = walker(&mut world, Vec2::new(100.0, 300.0), Walker::new(1.0));
    world
        .get_mut::<Walker>(goer)
        .unwrap()
        .set_goal(Some(Vec2::new(500.0, 288.0)));
    for _ in 0..240 {
        step(&mut world, &mut schedule);
        assert_eq!(heading(&world, goer), 1.0, "never turned back");
    }
    let mine = world.get::<Walker>(goer).unwrap();
    assert!(mine.blocked() && !mine.arrived());
    assert_eq!(mine.ahead(), Some(Ahead::End));
    let stood = at(&world, goer);
    assert!(stood.x > 270.0 && stood.x <= 292.0, "at the wall: {stood}");
    assert_eq!(world.get::<Intent>(goer).unwrap().movement(), Vec2::ZERO);
}

#[test]
fn a_walkers_goal_overrides_its_target() {
    // Toward the hero on its left but sent to a goal on its right: it heads
    // to the goal and stands there; with the goal cleared it turns to the
    // hero again.
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 800.0, 300.0);
    hero_at(&mut world, 100.0);
    let stalker = walker(
        &mut world,
        Vec2::new(300.0, 300.0),
        Walker::new(-1.0).toward(to_the_hero()),
    );
    world
        .get_mut::<Walker>(stalker)
        .unwrap()
        .set_goal(Some(Vec2::new(500.0, 288.0)));
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, stalker), 1.0, "to the goal's side");
    assert!(steps_until(
        &mut world,
        &mut schedule,
        300,
        |world| arrived(world, stalker)
    ));
    world.get_mut::<Walker>(stalker).unwrap().set_goal(None);
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, stalker), -1.0, "to the hero's side again");
}

#[test]
fn a_walker_with_its_goal_cleared_walks_its_heading_again() {
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 800.0, 300.0);
    let goer = walker(&mut world, Vec2::new(100.0, 300.0), Walker::new(1.0));
    world
        .get_mut::<Walker>(goer)
        .unwrap()
        .set_goal(Some(Vec2::new(250.0, 288.0)));
    assert!(steps_until(
        &mut world,
        &mut schedule,
        300,
        |world| arrived(world, goer)
    ));
    let stood = at(&world, goer).x;
    let mine = world.get_mut::<Walker>(goer).unwrap();
    mine.set_goal(None);
    assert!(mine.goal().is_none() && !mine.arrived() && !mine.blocked());
    steps(&mut world, &mut schedule, 60);
    assert!(
        at(&world, goer).x > stood + 60.0,
        "walks on: {}",
        at(&world, goer)
    );
    assert_eq!(
        world.get::<Intent>(goer).unwrap().movement(),
        Vec2::new(1.0, 0.0)
    );
}

#[test]
fn a_walkers_heading_pace_and_target_change_at_run_time() {
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 800.0, 300.0);
    hero_at(&mut world, 700.0);
    let goer = walker(&mut world, Vec2::new(400.0, 300.0), Walker::new(1.0));
    step(&mut world, &mut schedule);
    world.get_mut::<Walker>(goer).unwrap().set_heading(-3.0);
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, goer), -1.0);
    let movement = |world: &World| world.get::<Intent>(goer).unwrap().movement();
    assert_eq!(movement(&world), Vec2::new(-1.0, 0.0));
    world.get_mut::<Walker>(goer).unwrap().set_pace(0.5);
    step(&mut world, &mut schedule);
    assert_eq!(movement(&world), Vec2::new(-0.5, 0.0), "at half pace");
    world
        .get_mut::<Walker>(goer)
        .unwrap()
        .set_toward(Some(to_the_hero()));
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, goer), 1.0, "turned to the hero");
    let mine = world.get_mut::<Walker>(goer).unwrap();
    mine.set_toward(None);
    mine.set_heading(-1.0);
    step(&mut world, &mut schedule);
    assert_eq!(heading(&world, goer), -1.0, "no target to turn to");
}

#[test]
#[should_panic(expected = "Walker::set_heading: heading must be finite and not 0")]
fn a_walkers_heading_of_0_is_refused() {
    Walker::new(1.0).set_heading(0.0);
}

#[test]
#[should_panic(expected = "Walker::set_pace: pace: must be finite, > 0 and <= 1")]
fn a_walkers_pace_over_1_is_refused() {
    Walker::new(1.0).set_pace(1.5);
}

/// A walker hopping and refusing `keg`, stopping at its ends, after a crate
/// tagged `tags`: where it ends, and whether it judged a hop.
fn past_a_crate(tags: &[&str]) -> (f32, bool) {
    let (mut world, mut schedule) = rig();
    ground(&mut world, 0.0, 600.0, 300.0);
    world.spawn_with(
        RigidBodyBundle::dynamic(
            Position(Vec2::new(200.0, 292.0)),
            Collider::aabb(Vec2::splat(8.0)),
        )
        .with((Tags::new(tags.iter().copied()),)),
    );
    let hopper = walker(
        &mut world,
        Vec2::new(100.0, 300.0),
        Walker::new(1.0)
            .with_hop(500.0, 20.0)
            .not_hopping(["keg"])
            .stopping(),
    );
    let mut hopped = false;
    for _ in 0..240 {
        step(&mut world, &mut schedule);
        hopped |= world.get::<Walker>(hopper).unwrap().ahead() == Some(Ahead::Hop);
    }
    (at(&world, hopper).x, hopped)
}

#[test]
fn a_walkers_hop_ends_at_a_body_tagged_none_and_hops_another() {
    let (keg, hopped) = past_a_crate(&["keg.powder"]);
    assert!(
        !hopped && keg > 160.0 && keg < 192.0,
        "stood at the keg: {keg}"
    );
    let (planks, hopped) = past_a_crate(&["planks"]);
    assert!(hopped && planks > 220.0, "hopped the planks: {planks}");
}

#[test]
fn a_walkers_hop_none_saves_with_its_hop_and_its_goal_does_not() {
    let mut goer = Walker::new(1.0)
        .with_hop(500.0, 20.0)
        .not_hopping(["keg", "bomb"]);
    goer.set_goal(Some(Vec2::new(40.0, 0.0)));
    let saved = serde_json::to_value(&goer).unwrap();
    assert_eq!(
        saved["hop"],
        serde_json::json!({ "rise": 500.0, "clear": 20.0, "none": ["bomb", "keg"] })
    );
    assert!(saved.get("goal").is_none());
    let loaded: Walker = serde_json::from_value(saved).unwrap();
    assert_eq!((loaded.hop, loaded.none()), (goer.hop, goer.none()));
    assert_eq!(loaded.goal(), None);
    // A save written before `none` loads, refusing nothing.
    let older: Walker = serde_json::from_value(serde_json::json!({
        "heading": "left", "pace": 1.0, "hop": { "rise": 500.0, "clear": 20.0 }
    }))
    .unwrap();
    assert_eq!(older.none(), None);
    assert_eq!(
        older.hop.some(),
        Some(Hop {
            rise: 500.0,
            clear: 20.0
        })
    );
}

#[test]
fn a_scenes_hop_none_names_declared_tags() {
    let def: WalkerDef = serde_json::from_value(serde_json::json!({
        "hop": { "rise": 500, "none": ["keg"] }
    }))
    .unwrap();
    let error = check_walker(&def, &World::new()).unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.id.as_str()),
        ("hop.none", "keg")
    );
    assert_eq!(walker_of(def).none(), Some(&Tags::new(["keg"])));
}

#[test]
#[cfg(target_pointer_width = "64")]
fn a_walker_keeps_its_size() {
    // 02's `fray` guard counts its walkers' bytes: a hop's `none` and a
    // goal live boxed apart (redo 8.4).
    assert_eq!(std::mem::size_of::<Walker>(), 128);
}
