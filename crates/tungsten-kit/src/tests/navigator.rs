use super::*;
use crate::foundation::tags::TagFilter;
use crate::motion::platformer::PlatformerControllerPlugin;
use crate::motion::steering::SteeringPlugin;
use crate::motion::top_down::TopDownMoverPlugin;
use crate::react::cues::{CUES, CueAction, Cues, CuesPlugin, KitCues};
use serde_json::json;
use tungsten_core::assets::room::{Room, Tileset};
use tungsten_core::physics::{PhysicsPlugin, RigidBodyBundle, Velocity};
use tungsten_core::{Bundle, CommandBuffer, EMPTY_TILE, LayerKind, Stage, TilemapData, Time};

const DT: f32 = 1.0 / 60.0;

/// The `arrived` cues the cue system found, with their subjects and points.
#[derive(Default)]
struct Seen(Vec<(Entity, Vec2)>);

/// A room's spawn marker.
#[derive(Debug, Clone, Copy)]
struct InRoom;

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(Seen::default());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    SteeringPlugin.build(&mut schedule, &mut world);
    PlatformerControllerPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    schedule.add(
        Phase::React.stage(),
        Phase::React
            .join(system("seen", |world: &mut World| {
                let arrived: Vec<(Entity, Vec2)> = world
                    .resource::<KitCues>()
                    .0
                    .iter()
                    .filter(|cue| cue.event == ARRIVED)
                    .map(|cue| (cue.entity, cue.at))
                    .collect();
                world.resource_mut::<Seen>().0.extend(arrived);
            }))
            .before(CUES),
    );
    schedule.resolve().unwrap();
    (world, schedule)
}

/// One fixed step, its commands flushed.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

/// Steps until `done`, at most `limit`: the steps it took.
fn until(
    world: &mut World,
    schedule: &mut Schedule,
    limit: usize,
    mut done: impl FnMut(&World) -> bool,
) -> Option<usize> {
    (1..=limit).find(|_| {
        step(world, schedule);
        done(world)
    })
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

/// Writes `tile` at `(col, row)` of the walls, as a game's blast would.
fn write(world: &mut World, col: u32, row: u32, tile: i32) {
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("walls", 0, col, row, tile)
    );
}

/// A 12 px kinematic mover at `at`, 120 px/s, driven by `navigator`.
fn walker(world: &mut World, at: Vec2, navigator: Navigator) -> Entity {
    walker_with(world, at, TopDownMover::new(120.0), navigator)
}

fn walker_with(world: &mut World, at: Vec2, mover: TopDownMover, navigator: Navigator) -> Entity {
    // Its cues name `arrived`, so the navigator pushes it.
    let cues = Cues::new().on(ARRIVED, [CueAction::counter_add("arrivals", 1).for_game()]);
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0))).with((
            mover,
            navigator,
            Intent::default(),
            cues,
        )),
    )
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

fn nav(world: &World, entity: Entity) -> &Navigator {
    world.get::<Navigator>(entity).unwrap()
}

fn searches(world: &World) -> u64 {
    world.resource::<NavGrids>().searches()
}

fn arrivals(world: &World, entity: Entity) -> Vec<Vec2> {
    world
        .resource::<Seen>()
        .0
        .iter()
        .filter(|(subject, _)| *subject == entity)
        .map(|&(_, at)| at)
        .collect()
}

/// Cell `(col, row)`'s centre.
fn centre_of_cell(col: u32, row: u32) -> Vec2 {
    Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0)
}

fn goal(point: Vec2) -> Navigator {
    Navigator::new(NavGoal::point(point))
}

#[test]
fn a_navigator_walks_its_mover_round_a_wall_to_a_point() {
    // A wall down column 5, open at the bottom row: the walker goes round
    // its foot, through the gap, and arrives at the point beyond.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            ".....#......",
            ".....#......",
            ".....#......",
            ".....#......",
            ".....#......",
            ".....#......",
            ".....#......",
            "............",
        ],
    );
    let target = centre_of_cell(9, 2);
    let walker = walker(&mut world, centre_of_cell(2, 2), goal(target));
    let mut lowest: f32 = 0.0;
    let took = until(&mut world, &mut schedule, 900, |world| {
        lowest = lowest.max(at(world, walker).y);
        nav(world, walker).arrived()
    });
    assert!(took.is_some(), "arrived");
    assert!(at(&world, walker).distance(target) <= 4.0);
    assert!(
        lowest >= 7.0 * 16.0 + 5.0,
        "through the bottom row: {lowest}"
    );
    assert!(nav(&world, walker).reachable());
    assert_eq!(arrivals(&world, walker), [target]);
}

#[test]
fn a_navigator_after_a_moving_target_searches_again() {
    // It searches again once its target has moved more than two cells and
    // half a second has passed, not for a move of one cell.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 12]);
    let hero = world.spawn_with((Position(Vec2::new(200.0, 24.0)), Tags::new(["team.player"])));
    let after = NavGoal::target(Target::nearest(TagFilter::new().any(["team.player"])));
    let walker = walker(&mut world, Vec2::new(24.0, 24.0), Navigator::new(after));
    steps(&mut world, &mut schedule, 2);
    assert_eq!(searches(&world), 1);
    // One cell: no search, however long.
    world.get_mut::<Position>(hero).unwrap().0 = Vec2::new(216.0, 24.0);
    steps(&mut world, &mut schedule, 60);
    assert_eq!(searches(&world), 1);
    // Three cells: a search once half a second has passed since the last.
    world.get_mut::<Position>(hero).unwrap().0 = Vec2::new(216.0, 72.0);
    step(&mut world, &mut schedule);
    assert_eq!(searches(&world), 2);
    assert_eq!(
        nav(&world, walker).goal_point(),
        Some(Vec2::new(216.0, 72.0))
    );
    world.get_mut::<Position>(hero).unwrap().0 = Vec2::new(216.0, 168.0);
    steps(&mut world, &mut schedule, 20);
    assert_eq!(searches(&world), 2, "within its repath");
    steps(&mut world, &mut schedule, 15);
    assert_eq!(searches(&world), 3);
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    assert!(at(&world, walker).distance(Vec2::new(216.0, 168.0)) <= 4.0);
}

/// Room `id` on `world` from `rows` (`#` a wall), its `places`, spawned at
/// `origin`: its instance.
fn room(world: &mut World, id: &str, rows: &[&str], places: &serde_json::Value, origin: Vec2) {
    if !world.has_resource::<RoomRegistry>() {
        let mut rooms = RoomRegistry::new();
        rooms.insert_tileset(
            "stone",
            Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "stone" }] }"#).unwrap(),
        );
        world.insert_resource(rooms);
    }
    let mut cells = serde_json::Map::new();
    for (row, text) in rows.iter().enumerate() {
        for (col, mark) in text.chars().enumerate() {
            if mark == '#' {
                cells.insert(format!("{col},{row}"), json!("stone"));
            }
        }
    }
    let room = Room::from_json(
        &json!({
            "version": 1, "cell": [16, 16], "size": [rows[0].len(), rows.len()], "tileset": "stone",
            "layers": [{ "name": "walls", "kind": "collision", "cells": cells }],
            "places": places
        })
        .to_string(),
    )
    .unwrap();
    world.insert_room(id, room).unwrap();
    world.spawn_room(id, origin, &(InRoom,)).unwrap();
}

#[test]
fn a_route_place_is_walked_stop_by_stop() {
    // A beat of three stops, walked in turn and back to the first, an
    // `arrived` at each; the room placed away from the origin.
    let (mut world, mut schedule) = rig();
    let origin = Vec2::new(40.0, 24.0);
    room(
        &mut world,
        "yard",
        &[
            "..............",
            "..............",
            "......#.......",
            "......#.......",
            "..............",
            "..............",
            "..............",
            "..............",
        ],
        &json!([{ "id": "beat", "route": [[2, 2], [11, 2], [11, 6]] }]),
        origin,
    );
    let walker = walker(
        &mut world,
        origin + Vec2::new(32.0, 80.0),
        Navigator::new(NavGoal::place("yard.beat")),
    );
    until(&mut world, &mut schedule, 2400, |world| {
        arrivals(world, walker).len() == 4
    })
    .unwrap();
    let stops = [(2.0, 2.0), (11.0, 2.0), (11.0, 6.0), (2.0, 2.0)]
        .map(|(col, row)| origin + Vec2::new(col, row) * 16.0);
    assert_eq!(arrivals(&world, walker), stops);
    assert!(!nav(&world, walker).arrived(), "a route walks on");
    // A place in a room it does not stand in does not resolve.
    let stray = walker_with(
        &mut world,
        Vec2::new(600.0, 600.0),
        TopDownMover::new(120.0),
        Navigator::new(NavGoal::place("yard.beat")),
    );
    steps(&mut world, &mut schedule, 3);
    assert_eq!(nav(&world, stray).goal_point(), None);
    assert_eq!(at(&world, stray), Vec2::new(600.0, 600.0));
}

#[test]
fn arrival_pushes_arrived_once_and_stops_the_mover() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"; 6]);
    let target = Vec2::new(150.0, 50.0);
    let walker = walker(&mut world, Vec2::new(20.0, 20.0), goal(target));
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    let stopped = at(&world, walker);
    steps(&mut world, &mut schedule, 60);
    assert_eq!(at(&world, walker), stopped);
    assert_eq!(world.get::<Velocity>(walker).unwrap().0, Vec2::ZERO);
    assert_eq!(world.get::<Intent>(walker).unwrap().movement(), Vec2::ZERO);
    assert_eq!(arrivals(&world, walker), [target]);
    // A new goal clears the arrival; it walks on and arrives once more.
    assert!(navigate(
        &mut world,
        walker,
        NavGoal::point(Vec2::new(40.0, 70.0))
    ));
    assert!(!nav(&world, walker).arrived());
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    assert_eq!(arrivals(&world, walker), [target, Vec2::new(40.0, 70.0)]);
}

#[test]
fn a_bounded_paths_end_is_no_arrival_and_it_searches_on() {
    // A search bound of 24 cells along a 40-cell corridor: the first path
    // ends bounded short of the goal; there it searches on, arriving only
    // at the goal.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["........................................"; 3]);
    world.insert_resource(NavBudget::new().with_nodes(24));
    let target = centre_of_cell(38, 1);
    let walker = walker(&mut world, centre_of_cell(1, 1), goal(target));
    step(&mut world, &mut schedule);
    let first = nav(&world, walker).walk.path.clone().unwrap();
    assert_eq!(first.end(), NavEnd::Bounded);
    let end = *first.points().last().unwrap();
    assert!(end.x < target.x - 64.0, "{end}");
    assert!(!nav(&world, walker).reachable());
    until(&mut world, &mut schedule, 1200, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    assert!(searches(&world) >= 2, "{}", searches(&world));
    assert_eq!(arrivals(&world, walker), [target]);
}

#[test]
fn an_unreachable_goal_stands_without_arriving_until_its_grid_changes() {
    // The goal is walled in: the walker stands at the nearest cell, neither
    // arrived nor reaching, searching no more; a wall broken opens the way.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            "............",
            "......####..",
            "......#..#..",
            "......#..#..",
            "......####..",
            "............",
        ],
    );
    let target = centre_of_cell(7, 2);
    let walker = walker(&mut world, centre_of_cell(1, 2), goal(target));
    steps(&mut world, &mut schedule, 240);
    let navigator = nav(&world, walker);
    assert_eq!(
        navigator.walk.path.as_ref().unwrap().end(),
        NavEnd::Unreachable
    );
    assert!(!navigator.arrived() && !navigator.reachable());
    let stood = at(&world, walker);
    let searched = searches(&world);
    steps(&mut world, &mut schedule, 120);
    assert_eq!((at(&world, walker), searches(&world)), (stood, searched));
    assert!(arrivals(&world, walker).is_empty());
    write(&mut world, 6, 2, EMPTY_TILE);
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    assert_eq!(searches(&world), searched + 1);
    assert!(nav(&world, walker).reachable());
}

#[test]
fn a_broken_wall_searches_again_only_the_paths_through_it() {
    // Two walkers along two corridors: a wall rebuilt across the upper one
    // searches its walker again and not the other; a wall broken away from
    // both paths searches neither.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            "....................",
            "....................",
            "####################",
            "....................",
            "....................",
            "#########.##########",
        ],
    );
    let upper = walker(
        &mut world,
        centre_of_cell(1, 0),
        goal(centre_of_cell(18, 0)),
    );
    let lower = walker(
        &mut world,
        centre_of_cell(1, 3),
        goal(centre_of_cell(18, 3)),
    );
    steps(&mut world, &mut schedule, 20);
    assert_eq!(searches(&world), 2);
    let lower_path = nav(&world, lower).walk.path.clone();
    write(&mut world, 12, 0, 0);
    write(&mut world, 12, 1, 0);
    step(&mut world, &mut schedule);
    assert_eq!(searches(&world), 3);
    assert_eq!(nav(&world, lower).walk.path, lower_path);
    assert_eq!(
        nav(&world, upper).walk.path.as_ref().unwrap().end(),
        NavEnd::Unreachable
    );
    write(&mut world, 9, 2, EMPTY_TILE);
    step(&mut world, &mut schedule);
    assert_eq!(searches(&world), 3, "no path crossed the broken wall");
}

#[test]
fn a_path_through_a_cell_that_closed_stands_until_its_search() {
    // One search a step: both walkers' paths cross the cell that closes,
    // the first is served at once and walks on, the second stands a step
    // until its own search.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 6]);
    world.insert_resource(NavBudget::new().with_searches(1));
    let first = walker(
        &mut world,
        centre_of_cell(1, 1),
        goal(centre_of_cell(18, 1)),
    );
    let second = walker(
        &mut world,
        centre_of_cell(1, 2),
        goal(centre_of_cell(18, 1)),
    );
    steps(&mut world, &mut schedule, 10);
    write(&mut world, 12, 1, 0);
    let (a, b) = (at(&world, first), at(&world, second));
    step(&mut world, &mut schedule);
    assert_ne!(at(&world, first), a, "served, it walks on");
    assert_eq!(at(&world, second), b, "it stands until its search");
    let b = at(&world, second);
    step(&mut world, &mut schedule);
    assert_ne!(at(&world, second), b);
}

#[test]
fn a_mover_halted_for_a_closed_cell_stops_at_once_despite_its_deceleration() {
    // A mover slowing at 60 px/s² would coast on for two seconds; one whose
    // path closed stands still the step its search waits.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 6]);
    world.insert_resource(NavBudget::new().with_searches(1));
    let ahead = walker(
        &mut world,
        centre_of_cell(1, 1),
        goal(centre_of_cell(18, 1)),
    );
    let slow = TopDownMover::new(120.0).with_deceleration(60.0);
    let coasting = walker_with(
        &mut world,
        centre_of_cell(1, 3),
        slow,
        goal(centre_of_cell(18, 1)),
    );
    steps(&mut world, &mut schedule, 30);
    assert!(world.get::<Velocity>(coasting).unwrap().0.length() > 100.0);
    write(&mut world, 14, 1, 0);
    write(&mut world, 14, 2, 0);
    let before = at(&world, coasting);
    step(&mut world, &mut schedule);
    assert!(nav(&world, ahead).walk.searched && !nav(&world, ahead).walk.stale);
    assert!(nav(&world, coasting).walk.stale);
    assert_eq!(at(&world, coasting), before);
    assert_eq!(world.get::<Velocity>(coasting).unwrap().0, Vec2::ZERO);
}

#[test]
fn searches_past_the_step_budget_wait_in_order() {
    // Five navigators, two searches a step: served in the World's order,
    // the rest waiting their turn.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 8]);
    world.insert_resource(NavBudget::new().with_searches(2));
    let walkers: Vec<Entity> = (0..5)
        .map(|row| {
            walker(
                &mut world,
                centre_of_cell(1, row),
                goal(centre_of_cell(18, row)),
            )
        })
        .collect();
    let searched = |world: &World| -> Vec<bool> {
        walkers
            .iter()
            .map(|&walker| nav(world, walker).walk.searched)
            .collect()
    };
    step(&mut world, &mut schedule);
    assert_eq!(searched(&world), [true, true, false, false, false]);
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Search), 3);
    step(&mut world, &mut schedule);
    assert_eq!(searched(&world), [true, true, true, true, false]);
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Search), 1);
    step(&mut world, &mut schedule);
    assert_eq!(searched(&world), [true; 5]);
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Search), 0);
    assert_eq!(searches(&world), 5);
}

#[test]
fn a_navigator_that_makes_no_progress_searches_again() {
    // A crate the grid does not hold stands across the corridor: the walker
    // presses on it, and after a second without progress it searches again.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            "####################",
            "....................",
            "####################",
        ],
    );
    world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(160.0, 24.0)),
        Collider::aabb(Vec2::new(8.0, 8.0)),
    ));
    let walker = walker(
        &mut world,
        centre_of_cell(1, 1),
        goal(centre_of_cell(18, 1)),
    );
    let pressed = until(&mut world, &mut schedule, 300, |world| {
        world.get::<Velocity>(walker).unwrap().0.length() < 1.0 && at(world, walker).x > 100.0
    })
    .unwrap();
    assert_eq!(searches(&world), 1, "after {pressed} steps");
    steps(&mut world, &mut schedule, 50);
    assert_eq!(searches(&world), 1, "within its second");
    steps(&mut world, &mut schedule, 20);
    assert_eq!(searches(&world), 2);
}

#[test]
fn a_navigator_off_or_beside_an_on_steering_writes_no_movement() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 8]);
    // Off: a stop written once, then the game's own movement stands.
    let off = walker(
        &mut world,
        centre_of_cell(2, 2),
        goal(centre_of_cell(18, 2)),
    );
    world.get_mut::<Navigator>(off).unwrap().set_on(false);
    world.get_mut::<Intent>(off).unwrap().set_movement(Vec2::X);
    step(&mut world, &mut schedule);
    assert_eq!(world.get::<Intent>(off).unwrap().movement(), Vec2::ZERO);
    world
        .get_mut::<Intent>(off)
        .unwrap()
        .set_movement(Vec2::new(0.0, 0.5));
    let before = at(&world, off);
    steps(&mut world, &mut schedule, 10);
    assert_eq!(
        world.get::<Intent>(off).unwrap().movement(),
        Vec2::new(0.0, 0.5)
    );
    assert!(at(&world, off).y > before.y && at(&world, off).x == before.x);
    assert_eq!(searches(&world), 0);
    // Beside a steering that is on: the steering drives the mover, left,
    // though the navigator's goal is right; the intent stands as it was.
    let steered = walker(
        &mut world,
        centre_of_cell(10, 5),
        goal(centre_of_cell(18, 5)),
    );
    world.insert(
        steered,
        Steering::seek(Target::point(centre_of_cell(1, 5)), 120.0),
    );
    let from = at(&world, steered);
    steps(&mut world, &mut schedule, 20);
    assert!(at(&world, steered).x < from.x);
    assert_eq!(world.get::<Intent>(steered).unwrap().movement(), Vec2::ZERO);
    assert_eq!(searches(&world), 0);
}

#[test]
fn a_navigator_on_a_platformer_controller_is_refused() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 4]);
    let jumper = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(centre_of_cell(2, 1)),
            Collider::aabb(Vec2::splat(6.0)),
        )
        .with((
            PlatformerController::new(120.0, 300.0),
            goal(centre_of_cell(18, 1)),
            Intent::default(),
        )),
    );
    steps(&mut world, &mut schedule, 10);
    assert_eq!(world.get::<Intent>(jumper).unwrap().movement(), Vec2::ZERO);
    assert_eq!(searches(&world), 0);
    assert!(!nav(&world, jumper).walk.queued);
}

#[test]
fn a_loaded_navigator_keeps_its_goal_and_its_arrival() {
    // Saved and loaded, it keeps its goals, settings, route stop and
    // arrival, not its path: it searches at its first step and, arrived,
    // stays arrived with no cue sent again.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"; 6]);
    let target = Vec2::new(120.0, 40.0);
    let navigator = goal(target)
        .with_goal(NavGoal::place("yard.beat"))
        .with_pace(0.75)
        .with_arrive(3.0)
        .with_repath(0.25);
    let walker = walker(&mut world, Vec2::new(20.0, 40.0), navigator);
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    let saved = serde_json::to_value(nav(&world, walker)).unwrap();
    assert_eq!(
        saved,
        json!({
            "goals": [{ "point": [120.0, 40.0] }, { "place": "yard.beat" }],
            "pace": 0.75, "arrive": 3.0, "repath": 0.25, "arrived": true
        })
    );
    let loaded: Navigator = serde_json::from_value(saved).unwrap();
    assert!(loaded.arrived() && loaded.walk == Walk::default());
    assert_eq!(loaded.goals(), nav(&world, walker).goals());
    let searched = searches(&world);
    world.insert(walker, loaded);
    steps(&mut world, &mut schedule, 5);
    assert_eq!(
        searches(&world),
        searched + 1,
        "it searched at its first step"
    );
    assert!(nav(&world, walker).arrived());
    assert_eq!(arrivals(&world, walker), [target], "no cue sent again");
    // A route's stop is saved too.
    let mut routed = Navigator::new(NavGoal::place("yard.beat"));
    routed.stop = 2;
    let routed = serde_json::to_value(&routed).unwrap();
    assert_eq!(routed["stop"], json!(2));
    assert_eq!(serde_json::from_value::<Navigator>(routed).unwrap().stop, 2);
}

/// The lane and the smithy, apart: the lane's `gate` linked to the
/// smithy's `door` and back, the smithy's `hearth`.
fn lane_and_smithy(world: &mut World, lane: &[&str]) {
    room(
        world,
        "lane",
        lane,
        &json!([
            { "id": "lamp", "point": [2, 2] },
            { "id": "gate", "point": [11, 3], "to": "smithy.door" }
        ]),
        Vec2::ZERO,
    );
    room(
        world,
        "smithy",
        &["........"; 6],
        &json!([
            { "id": "door", "point": [0, 3], "to": "lane.gate" },
            { "id": "hearth", "point": [5, 2] }
        ]),
        Vec2::new(400.0, 0.0),
    );
}

#[test]
fn a_place_in_another_room_walks_to_the_door_that_leads_there() {
    // In the lane, the smithy's hearth resolves to the lane's gate: the
    // walker arrives there, its door the smithy's, and goes no further;
    // set in the smithy, it walks on to the hearth.
    let (mut world, mut schedule) = rig();
    lane_and_smithy(&mut world, &["............"; 6]);
    let walker = walker(
        &mut world,
        Vec2::new(40.0, 40.0),
        Navigator::new(NavGoal::place("smithy.hearth")),
    );
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    let gate = Vec2::new(176.0, 48.0);
    assert!(at(&world, walker).distance(gate) <= 4.0);
    assert_eq!(nav(&world, walker).door(), Some("smithy.door"));
    assert_eq!(arrivals(&world, walker), [gate]);
    let stood = at(&world, walker);
    steps(&mut world, &mut schedule, 60);
    assert_eq!(at(&world, walker), stood, "crossing is the game's");
    // The game crosses it: in the smithy, the hearth itself.
    world.get_mut::<Position>(walker).unwrap().0 = Vec2::new(408.0, 56.0);
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived() && nav(world, walker).door().is_none()
    })
    .unwrap();
    let hearth = Vec2::new(480.0, 32.0);
    assert!(at(&world, walker).distance(hearth) <= 4.0);
    assert_eq!(arrivals(&world, walker), [gate, hearth]);
}

#[test]
fn door_links_route_over_two_rooms() {
    // The keep lies two rooms on, through the yard: the hall's first hop
    // toward it, of its two gates into the yard the lower ID, `back_gate`.
    let (mut world, mut schedule) = rig();
    room(
        &mut world,
        "hall",
        &["............"; 6],
        &json!([
            { "id": "east_gate", "point": [11, 3], "to": "yard.west" },
            { "id": "back_gate", "point": [6, 5], "to": "yard.north" }
        ]),
        Vec2::ZERO,
    );
    room(
        &mut world,
        "yard",
        &["........"; 6],
        &json!([
            { "id": "west", "point": [0, 3], "to": "hall.east_gate" },
            { "id": "north", "point": [4, 0], "to": "hall.back_gate" },
            { "id": "south", "point": [4, 5], "to": "keep.door" }
        ]),
        Vec2::new(400.0, 0.0),
    );
    room(
        &mut world,
        "keep",
        &["........"; 6],
        &json!([
            { "id": "door", "point": [4, 0], "to": "yard.south" },
            { "id": "throne", "point": [4, 4] }
        ]),
        Vec2::new(400.0, 200.0),
    );
    let walker = walker(
        &mut world,
        Vec2::new(40.0, 40.0),
        Navigator::new(NavGoal::place("keep.throne")),
    );
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    assert!(at(&world, walker).distance(Vec2::new(96.0, 80.0)) <= 4.0);
    assert_eq!(nav(&world, walker).door(), Some("yard.north"));
    // With no chain to it, a room's place does not resolve.
    navigate(&mut world, walker, NavGoal::place("cellar.cask"));
    steps(&mut world, &mut schedule, 3);
    assert_eq!(nav(&world, walker).goal_point(), None);
}

#[test]
fn a_shut_door_on_the_door_place_gives_no_door_arrival() {
    // A shut door covers the lane's gate: the path ends beside it, near,
    // with no arrival and no door; opened, the grid's change searches
    // again and it arrives at the gate.
    let (mut world, mut schedule) = rig();
    lane_and_smithy(&mut world, &["............"; 6]);
    let shutter = world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(176.0, 48.0)),
        Collider::aabb(Vec2::splat(16.0)),
    ));
    world.insert(
        shutter,
        crate::nav::door::Door::new(crate::story::condition::Condition::flag("open")),
    );
    let walker = walker(
        &mut world,
        Vec2::new(40.0, 40.0),
        Navigator::new(NavGoal::place("smithy.hearth")),
    );
    steps(&mut world, &mut schedule, 300);
    let navigator = nav(&world, walker);
    assert_eq!(navigator.walk.path.as_ref().unwrap().end(), NavEnd::Near);
    assert!(!navigator.arrived() && !navigator.reachable());
    assert_eq!(navigator.door(), None);
    assert!(arrivals(&world, walker).is_empty());
    let searched = searches(&world);
    world.insert(shutter, crate::react::counters::Flags::new().with("open"));
    steps(&mut world, &mut schedule, 2);
    assert_eq!(searches(&world), searched + 1);
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, walker).arrived()
    })
    .unwrap();
    assert_eq!(nav(&world, walker).door(), Some("smithy.door"));
}

#[test]
fn a_remembered_goal_walks_to_the_freshest_point_then_falls_back() {
    // The prowler's first goal is where it last saw the sneak, its second a
    // post: it walks to the sighting, stands there arrived until the record
    // goes at 1.5 s, then walks to its post.
    use crate::ai::perception::{Perception, PerceptionPlugin, Sense};
    let (mut world, mut schedule) = rig();
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    walls(&mut world, &["...................."; 10]);
    let sneak = world.spawn_with((Position(centre_of_cell(12, 2)), Tags::new(["team.player"])));
    let post = centre_of_cell(18, 8);
    let navigator =
        Navigator::new(NavGoal::remembered(6.0, Some(Sense::Seen))).with_goal(NavGoal::point(post));
    let prowler = walker(&mut world, centre_of_cell(2, 2), navigator);
    world.insert(
        prowler,
        Perception::new()
            .with_sight(400.0, TagFilter::new().any(["team.player"]))
            .with_memory(1.5, 4),
    );
    steps(&mut world, &mut schedule, 3);
    let seen_at = centre_of_cell(12, 2);
    assert_eq!(nav(&world, prowler).goal_point(), Some(seen_at));
    // Gone from sight: the record keeps where it was.
    world.get_mut::<Position>(sneak).unwrap().0 = Vec2::new(4_000.0, 4_000.0);
    until(&mut world, &mut schedule, 600, |world| {
        nav(world, prowler).arrived()
    })
    .unwrap();
    assert!(at(&world, prowler).distance(seen_at) <= 4.0);
    assert_eq!(arrivals(&world, prowler), [seen_at]);
    // It stands until the record goes, then its post resolves.
    let stood = at(&world, prowler);
    let waited = until(&mut world, &mut schedule, 120, |world| {
        nav(world, prowler).goal_point() == Some(post)
    })
    .unwrap();
    assert!(waited > 10, "it stood {waited} steps first");
    assert!(at(&world, prowler).distance(stood) < 2.0);
    until(&mut world, &mut schedule, 900, |world| {
        nav(world, prowler).arrived()
    })
    .unwrap();
    assert!(at(&world, prowler).distance(post) <= 4.0);
}

#[test]
fn a_navigator_beside_a_pattern_records_its_heading_and_writes_no_intent() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["........", "........", "........"]);
    let start = centre_of_cell(1, 1);
    let drover = walker(&mut world, start, goal(centre_of_cell(6, 1)));
    world.insert(drover, crate::ai::pattern::Pattern::new("drive"));
    steps(&mut world, &mut schedule, 5);
    let (heading, pace) = nav(&world, drover).heading().expect("a heading");
    assert!(heading.x > 0.99 && pace > 0.0, "{heading} at {pace}");
    let intent = world.get::<Intent>(drover).unwrap().movement();
    assert_eq!(intent, Vec2::ZERO, "the pattern writes its intent");
    assert!(
        at(&world, drover).distance(start) < 0.01,
        "nothing moves it"
    );
    world.remove_component::<crate::ai::pattern::Pattern>(drover);
    steps(&mut world, &mut schedule, 5);
    assert!(world.get::<Intent>(drover).unwrap().movement().x > 0.0);
    assert!(at(&world, drover).x > start.x, "without it, it walks");
}

#[test]
fn a_navigator_beside_a_refused_pattern_writes_its_intent() {
    // Beside a linear motion the pattern is refused, so the navigator
    // writes as it would without one.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["........", "........", "........"]);
    let drover = walker(&mut world, centre_of_cell(1, 1), goal(centre_of_cell(6, 1)));
    world.insert(drover, crate::ai::pattern::Pattern::new("drive"));
    world.insert(drover, crate::motion::linear::LinearMotion::new(Vec2::Y));
    steps(&mut world, &mut schedule, 5);
    assert_eq!(nav(&world, drover).heading(), None, "no heading recorded");
    assert!(world.get::<Intent>(drover).unwrap().movement().x > 0.0);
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
fn another_floor_a_navigator_plans_on_its_own_floors_grid() {
    use tungsten_core::{LayerPhysics, set_floor};
    // One map: floor 0's wall down column 5, open at the bottom row, and
    // floor 1's down column 8, open at the top row. A walker on each floor,
    // in a World of its own, goes round its own floor's wall alone.
    let run = |floor: i8| {
        let (mut world, mut schedule) = rig();
        floors_table(&mut world);
        let mut map = TilemapData::new(16, 16, 12, 8);
        let solid = map.add_tile("solid");
        let lower = map.add_layer("walls", LayerKind::Collision);
        let upper = map.add_layer("walls_1", LayerKind::Collision);
        map.set_layer_physics(
            upper,
            LayerPhysics {
                layers: 0b10,
                mask: !0b1,
            },
        );
        for row in 0..7 {
            map.set_tile(lower, 5, row, solid);
            map.set_tile(upper, 8, row + 1, solid);
        }
        world
            .resource_mut::<TilemapRegistry>()
            .insert("walls".into(), map);
        let placed = world.spawn();
        world.insert(placed, TilemapInstance::new("walls", Vec2::ZERO));
        let target = centre_of_cell(10, 3);
        let walker = walker(&mut world, centre_of_cell(2, 3), goal(target));
        set_floor(&mut world, walker, floor);
        let (mut top, mut bottom) = (f32::MAX, f32::MIN);
        let took = until(&mut world, &mut schedule, 900, |world| {
            top = top.min(at(world, walker).y);
            bottom = bottom.max(at(world, walker).y);
            nav(world, walker).arrived()
        });
        assert!(took.is_some(), "floor {floor}: arrived");
        assert!(at(&world, walker).distance(target) <= 4.0);
        (top, bottom)
    };
    let (top, bottom) = run(0);
    assert!(
        bottom >= 7.0 * 16.0 + 5.0 && top >= 16.0,
        "floor 0 through the bottom row alone: {top} to {bottom}"
    );
    let (top, bottom) = run(1);
    assert!(
        top <= 16.0 - 5.0 && bottom < 7.0 * 16.0,
        "floor 1 through the top row alone: {top} to {bottom}"
    );
}
