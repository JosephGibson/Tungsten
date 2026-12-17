use super::*;
use crate::foundation::tags::{TagFilter, Tags};
use crate::intent::action_input::Intent;
use crate::motion::target::Target;
use crate::motion::top_down::{TopDownMover, TopDownMoverPlugin};
use crate::nav::grid::{NavBudget, Sight};
use crate::nav::navigator::{NavGoal, NavPlugin, Navigator};
use glam::Vec2;
use tungsten_core::physics::{Collider, PhysicsPlugin, Position, RigidBodyBundle, SpatialFilter};
use tungsten_core::{
    Bundle, CommandBuffer, EMPTY_TILE, Entity, LayerKind, Plugin, Schedule, Stage, TilemapData,
    TilemapInstance, TilemapRegistry, Time, World,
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

fn write(world: &mut World, col: u32, row: u32, tile: i32) {
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("walls", 0, col, row, tile)
    );
}

fn cell(col: u32, row: u32) -> Vec2 {
    Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0)
}

/// A bodiless mover at `at`, 120 px/s, flowing after `goal`.
fn mote(world: &mut World, at: Vec2, goal: NavGoal) -> Entity {
    world.spawn_with((
        Position(at),
        TopDownMover::new(120.0),
        Navigator::new(goal).with_flow(),
        Intent::default(),
    ))
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

fn nav(world: &World, entity: Entity) -> &Navigator {
    world.get::<Navigator>(entity).unwrap()
}

fn built(world: &World) -> u64 {
    world.resource::<NavGrids>().flows.built
}

fn fields(world: &World) -> usize {
    world.resource::<NavGrids>().fields()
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
fn a_field_points_every_reached_cell_down_its_cost() {
    // Each reached cell's cost is the least of its moves' costs, as a
    // search the long way gives; walls and a pocket walled off are
    // unreached; from every reached cell the field leads to the goal.
    let rows = [
        "..............",
        "....#.........",
        "....#....###..",
        "....#....#.#..",
        "....#....###..",
        "..............",
    ];
    let mut world = rig().0;
    walls(&mut world, &rows);
    let mut grids = NavGrids::default();
    grids.refresh(&world);
    let index = grids
        .grid_at(&world, cell(0, 0), Sight::of(&SpatialFilter::new()))
        .unwrap();
    let grid = &grids.grids[index];
    let goal = grid.index(2, 3) as u32;
    let key = FieldKey {
        grid: grid.id,
        goal,
        k: 1,
    };
    let mut buckets: [Vec<u32>; BUCKETS] = Default::default();
    let field = Field::build(key, grid, &mut buckets);
    // The long way: relax every move until none improves.
    let width = 14;
    let mut best = vec![u32::MAX; width * 6];
    best[goal as usize] = 0;
    let free = |col: i64, row: i64| {
        (0..14).contains(&col)
            && (0..6).contains(&row)
            && rows[row as usize].as_bytes()[col as usize] != b'#'
    };
    loop {
        let mut moved = false;
        for row in 0..6i64 {
            for col in 0..14i64 {
                let here = best[(row * 14 + col) as usize];
                if here == u32::MAX {
                    continue;
                }
                for (dx, dy) in STEPS {
                    let (c, r) = (col + dx, row + dy);
                    let diagonal = dx != 0 && dy != 0;
                    if !free(c, r) || (diagonal && !(free(c, row) && free(col, r))) {
                        continue;
                    }
                    let cost = here + if diagonal { 14 } else { 10 };
                    let next = &mut best[(r * 14 + c) as usize];
                    if cost < *next {
                        *next = cost;
                        moved = true;
                    }
                }
            }
        }
        if !moved {
            break;
        }
    }
    for (at, &least) in best.iter().enumerate() {
        let expected = if least == u32::MAX {
            UNREACHED
        } else {
            least as u16
        };
        assert_eq!(field.cost(at), expected, "cell {:?}", grid.col_row(at));
    }
    assert_eq!(
        field.cost(grid.index(10, 3)),
        UNREACHED,
        "the walled pocket"
    );
    assert_eq!(field.cost(grid.index(4, 2)), UNREACHED, "a wall");
    // Down the field from every reached cell, each step cheaper, to the goal.
    for start in 0..width * 6 {
        if field.cost(start) == UNREACHED {
            continue;
        }
        let mut at = start;
        let mut hops = 0;
        while at != goal as usize {
            let next = field.next(grid, at).expect("a way down");
            assert!(field.cost(next) < field.cost(at));
            at = next;
            hops += 1;
            assert!(hops < 100);
        }
    }
}

#[test]
fn flowing_navigators_share_one_field_a_goal() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 10]);
    let goal = NavGoal::point(cell(17, 5));
    for row in 0..6 {
        mote(&mut world, cell(1, row), goal.clone());
    }
    steps(&mut world, &mut schedule, 5);
    assert_eq!((fields(&world), built(&world)), (1, 1));
}

#[test]
fn a_field_rebuilds_when_its_goal_moves_cell_or_a_cell_breaks() {
    // A target that moves a cell gives a new field once the repath has
    // passed; a wall broken beside the reached cells rebuilds the field.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            "....................",
            "....................",
            "####################",
            "....................",
        ],
    );
    let hero = world.spawn_with((Position(cell(17, 1)), Tags::new(["team.player"])));
    let after = NavGoal::target(Target::nearest(TagFilter::new().any(["team.player"])));
    let hound = mote(&mut world, cell(1, 0), after);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(built(&world), 1);
    let first = nav(&world, hound).field().unwrap();
    world.get_mut::<Position>(hero).unwrap().0 = cell(12, 0);
    steps(&mut world, &mut schedule, 40);
    assert_eq!(built(&world), 2, "the moved goal's field");
    let second = nav(&world, hound).field().unwrap();
    assert_ne!(second, first);
    write(&mut world, 5, 2, EMPTY_TILE);
    step(&mut world, &mut schedule);
    assert_eq!(built(&world), 3, "a broken wall beside its reached cells");
}

#[test]
fn opening_the_only_passage_rebuilds_the_field() {
    // The mote stands in a room the field cannot reach; the wall's only
    // gap opened, its cell borders the reached ones, the field is built
    // again and the mote flows through to the goal.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            ".........#..........",
            ".........#..........",
            ".........#..........",
            ".........#..........",
        ],
    );
    let walker = mote(&mut world, cell(2, 1), NavGoal::point(cell(16, 1)));
    steps(&mut world, &mut schedule, 30);
    assert_eq!(at(&world, walker), cell(2, 1), "unreached, it stands");
    assert!(!nav(&world, walker).reachable());
    write(&mut world, 9, 3, EMPTY_TILE);
    steps(&mut world, &mut schedule, 2);
    assert_eq!(built(&world), 2);
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        if nav(&world, walker).arrived() {
            break;
        }
    }
    assert!(nav(&world, walker).arrived());
}

#[test]
fn a_change_outside_a_field_and_its_border_keeps_it() {
    // A cell written in a pocket the field never reached, two cells from
    // any it did, leaves it as it was.
    let (mut world, mut schedule) = rig();
    walls(
        &mut world,
        &[
            "..........##########",
            "..........#........#",
            "..........#........#",
            "..........##########",
        ],
    );
    mote(&mut world, cell(1, 1), NavGoal::point(cell(8, 2)));
    steps(&mut world, &mut schedule, 3);
    assert_eq!(built(&world), 1);
    write(&mut world, 15, 2, 0);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(built(&world), 1);
    write(&mut world, 13, 1, 0);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(built(&world), 1);
}

#[test]
fn closing_passages_across_more_fields_than_a_step_builds_stands_their_movers() {
    // One field built a step: a wall closing across three fields' cells,
    // the bottom row left open, makes all three stale at once, and their
    // motes stand, halted, until each is built again; none walks on by a
    // stale field.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 6]);
    world.insert_resource(NavBudget::new().with_fields(1));
    let motes: Vec<Entity> = [cell(18, 0), cell(18, 2), cell(18, 5)]
        .into_iter()
        .map(|goal| mote(&mut world, cell(1, 3), NavGoal::point(goal)))
        .collect();
    steps(&mut world, &mut schedule, 6);
    assert_eq!(fields(&world), 3);
    let rebuilt = built(&world);
    for row in 0..5 {
        write(&mut world, 10, row, 0);
    }
    let before: Vec<Vec2> = motes.iter().map(|&mote| at(&world, mote)).collect();
    step(&mut world, &mut schedule);
    let after: Vec<Vec2> = motes.iter().map(|&mote| at(&world, mote)).collect();
    let moved = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    assert_eq!(moved, 1, "the one rebuilt walks; {before:?} {after:?}");
    assert_eq!(built(&world), rebuilt + 1);
    steps(&mut world, &mut schedule, 2);
    assert_eq!(built(&world), rebuilt + 3);
}

#[test]
fn a_moving_goal_replaces_its_field_with_eight_in_use() {
    // Eight goals fill the cache; the ninth field, the one a moved target
    // asks for, drops the least recently sampled, whose motes stand and ask
    // again: the cache stays at eight, and no mote walks a dropped field.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 10]);
    let hero = world.spawn_with((Position(cell(18, 9)), Tags::new(["team.player"])));
    let hound = mote(
        &mut world,
        cell(1, 9),
        NavGoal::target(Target::nearest(TagFilter::new().any(["team.player"]))),
    );
    for row in 0..7 {
        mote(&mut world, cell(1, row), NavGoal::point(cell(18, row)));
    }
    steps(&mut world, &mut schedule, 10);
    assert_eq!(fields(&world), 8);
    world.get_mut::<Position>(hero).unwrap().0 = cell(10, 9);
    steps(&mut world, &mut schedule, 40);
    assert_eq!(fields(&world), 8);
    let key = nav(&world, hound).field().unwrap();
    let grids = world.resource::<NavGrids>();
    let grid = &grids.grids[0];
    assert_eq!(key.goal as usize, grid.index(10, 9), "on its new field");
    // A mote whose field the cache dropped stands, asking for it again.
    for (navigator, intent) in world.query::<(&Navigator, &Intent)>() {
        if let Some(field) = navigator.field()
            && !grids.flows.ready(field)
        {
            assert_eq!(intent.movement(), Vec2::ZERO);
        }
    }
}

#[test]
fn bodiless_movers_beside_walls_stand_while_their_fields_wait_or_miss_them() {
    // One field a step: the second goal's motes, beside a wall, stand the
    // step their field waits instead of heading straight at it; a mote in
    // a pocket its field misses stands for good.
    let (mut world, mut schedule) = rig();
    let rows = [
        ".....#.......###....",
        ".....#.......#.#....",
        ".....#.......###....",
        "....................",
    ];
    walls(&mut world, &rows);
    world.insert_resource(NavBudget::new().with_fields(1));
    let first = mote(&mut world, cell(4, 0), NavGoal::point(cell(8, 0)));
    let second = mote(&mut world, cell(4, 1), NavGoal::point(cell(8, 1)));
    let pocket = mote(&mut world, cell(14, 1), NavGoal::point(cell(2, 3)));
    step(&mut world, &mut schedule);
    assert_ne!(at(&world, first), cell(4, 0), "its field built, it flows");
    assert_eq!(at(&world, second), cell(4, 1), "its field waits, it stands");
    for _ in 0..240 {
        step(&mut world, &mut schedule);
        for mote in [first, second, pocket] {
            assert!(!in_wall(&rows, at(&world, mote)), "{}", at(&world, mote));
        }
    }
    assert_eq!(at(&world, pocket), cell(14, 1), "missed, it stands");
    assert!(!nav(&world, pocket).reachable());
    assert!(nav(&world, first).arrived() && nav(&world, second).arrived());
}

#[test]
fn a_bodiless_mover_flows_round_walls_with_no_body() {
    let (mut world, mut schedule) = rig();
    let rows = [
        "......#.......",
        "......#.......",
        "......#..#....",
        "......#..#....",
        ".........#....",
    ];
    walls(&mut world, &rows);
    let goal = cell(12, 0);
    let walker = mote(&mut world, cell(1, 0), NavGoal::point(goal));
    let mut lowest: f32 = 0.0;
    for _ in 0..900 {
        step(&mut world, &mut schedule);
        let now = at(&world, walker);
        assert!(!in_wall(&rows, now), "{now}");
        lowest = lowest.max(now.y);
        if nav(&world, walker).arrived() {
            break;
        }
    }
    assert!(nav(&world, walker).arrived());
    assert!(at(&world, walker).distance(goal) <= 4.0);
    assert!(lowest > 64.0, "round the wall's foot: {lowest}");
}

#[test]
fn off_every_grid_a_mover_heads_straight_for_its_goal() {
    let (mut world, mut schedule) = rig();
    let goal = Vec2::new(200.0, 50.0);
    let walker = mote(&mut world, Vec2::new(20.0, 50.0), NavGoal::point(goal));
    step(&mut world, &mut schedule);
    assert_eq!(at(&world, walker).y, 50.0, "straight along");
    for _ in 0..200 {
        step(&mut world, &mut schedule);
        if nav(&world, walker).arrived() {
            break;
        }
    }
    assert!(nav(&world, walker).arrived());
    assert_eq!(fields(&world), 0);
    // A body flowing off every grid heads straight too.
    let boxed = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(Vec2::new(20.0, 150.0)),
            Collider::aabb(Vec2::splat(6.0)),
        )
        .with((
            TopDownMover::new(120.0),
            Navigator::new(NavGoal::point(Vec2::new(200.0, 150.0))).with_flow(),
            Intent::default(),
        )),
    );
    steps(&mut world, &mut schedule, 3);
    assert!(at(&world, boxed).x > 20.0 && at(&world, boxed).y == 150.0);
}

#[test]
fn a_crowd_of_bodiless_movers_reaches_its_goal_round_walls() {
    // Forty motes about the map's left flow round two walls to one goal on
    // one field, none ever in a wall.
    let (mut world, mut schedule) = rig();
    let rows = [
        "......#.............",
        "......#......#......",
        "......#......#......",
        "......#......#......",
        "......#......#......",
        "......#......#......",
        ".............#......",
        ".............#......",
    ];
    walls(&mut world, &rows);
    let goal = cell(18, 1);
    let crowd: Vec<Entity> = (0..40)
        .map(|i| {
            let at = cell(i % 5, i / 5) + Vec2::new((i % 3) as f32, (i % 2) as f32);
            mote(&mut world, at, NavGoal::point(goal))
        })
        .collect();
    for _ in 0..1200 {
        step(&mut world, &mut schedule);
        for &mote in &crowd {
            assert!(!in_wall(&rows, at(&world, mote)), "{}", at(&world, mote));
        }
        if crowd.iter().all(|&mote| nav(&world, mote).arrived()) {
            break;
        }
    }
    assert!(crowd.iter().all(|&mote| nav(&world, mote).arrived()));
    assert!(
        crowd
            .iter()
            .all(|&mote| at(&world, mote).distance(goal) <= 4.0)
    );
    assert_eq!(built(&world), 1);
}

#[test]
#[ignore = "known issue: a flow field built while its goal cell was shut stays valid and empty"]
fn a_goal_cell_walled_and_opened_again_has_its_field_built_again() {
    // The goal's cell is walled while its field stands, long enough for the
    // mote to ask for the cell beside it, then opened again: the goal
    // cell's field is built again and the mote arrives at its goal.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 6]);
    let goal = cell(12, 2);
    let walker = mote(&mut world, cell(2, 2), NavGoal::point(goal));
    steps(&mut world, &mut schedule, 3);
    assert_eq!(built(&world), 1);
    write(&mut world, 12, 2, 0);
    steps(&mut world, &mut schedule, 45);
    write(&mut world, 12, 2, EMPTY_TILE);
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        if nav(&world, walker).arrived() {
            break;
        }
    }
    let navigator = nav(&world, walker);
    let grids = world.resource::<NavGrids>();
    let field = navigator
        .field()
        .and_then(|key| grids.flows.fields.iter().find(|field| field.key == key))
        .map(|field| (field.valid, field.cost(field.key.goal as usize)));
    assert!(
        navigator.arrived() && at(&world, walker).distance(goal) <= 4.0,
        "its goal's cell open again, it arrives: it stands at {} with reachable {}, its \
         field's (valid, goal cost) {field:?}",
        at(&world, walker),
        navigator.reachable()
    );
}

#[test]
#[ignore = "known issue: a flowing navigator on its old field's goal cell heads straight at a goal that moved"]
fn a_bodiless_mover_on_its_old_fields_goal_cell_keeps_out_of_walls() {
    // A wall along row 3, open at its right end; the target moves from cell
    // (5, 2) across the wall to (5, 4) while the hound, asking for a new
    // field every 2 s, flows to the old one's goal cell. There its field is
    // not its present goal's: it stands, and goes round by the gap once the
    // new field is built, never in a wall.
    let (mut world, mut schedule) = rig();
    let rows = [
        "............",
        "............",
        "............",
        "#########...",
        "............",
        "............",
    ];
    walls(&mut world, &rows);
    let hero = world.spawn_with((Position(cell(5, 2)), Tags::new(["team.player"])));
    let after = NavGoal::target(Target::nearest(TagFilter::new().any(["team.player"])));
    let hound = world.spawn_with((
        Position(cell(2, 2)),
        TopDownMover::new(120.0),
        Navigator::new(after).with_flow().with_repath(2.0),
        Intent::default(),
    ));
    steps(&mut world, &mut schedule, 2);
    assert_eq!(built(&world), 1);
    world.get_mut::<Position>(hero).unwrap().0 = cell(5, 4);
    let there =
        |world: &World| nav(world, hound).arrived() && at(world, hound).distance(cell(5, 4)) <= 4.0;
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        let now = at(&world, hound);
        assert!(!in_wall(&rows, now), "in the wall at {now}");
        if there(&world) {
            break;
        }
    }
    assert!(there(&world), "round by the gap to its target");
}

#[test]
#[ignore = "known issue: a flowing navigator on its old field's goal cell arrives though its goal moved"]
fn a_flowing_navigator_whose_goal_left_its_cell_has_not_arrived() {
    use crate::react::cues::{ARRIVED, CueAction, Cues, KitCues};
    // The hound flows to its target's cell; on it, still more than
    // `arrive` from the target and its repath passed, the target moves six
    // cells away. Its new field waits a step: the hound stands on the old
    // one's goal cell and has not arrived.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["...................."; 6]);
    let hero = world.spawn_with((Position(cell(5, 2)), Tags::new(["team.player"])));
    let after = NavGoal::target(Target::nearest(TagFilter::new().any(["team.player"])));
    let hound = mote(&mut world, cell(0, 2), after);
    // Its cues name `arrived`; no cue system drains the list here, so it
    // keeps each one pushed.
    world.insert_resource(KitCues(Vec::new()));
    world.insert(
        hound,
        Cues::new().on(ARRIVED, [CueAction::counter_add("arrivals", 1).for_game()]),
    );
    let mut steps_taken = 0;
    while at(&world, hound).x < 80.0 && steps_taken < 120 {
        step(&mut world, &mut schedule);
        steps_taken += 1;
    }
    let from = at(&world, hound);
    assert!(
        steps_taken > 30 && from.x >= 80.0 && from.distance(cell(5, 2)) > 4.0,
        "on its target's cell, short of it, its repath passed: {from} after {steps_taken} steps"
    );
    assert!(!nav(&world, hound).arrived());
    world.get_mut::<Position>(hero).unwrap().0 = cell(11, 2);
    step(&mut world, &mut schedule);
    let pushed = world.resource::<KitCues>().0.len();
    assert_eq!(
        (nav(&world, hound).arrived(), pushed),
        (false, 0),
        "its goal moved six cells away, {} px from it: (arrived, `arrived` cues)",
        at(&world, hound).distance(cell(11, 2))
    );
}

#[test]
#[ignore = "known issue: a flowing body wider than its map overflows in the flow plan"]
fn a_flowing_body_wider_than_its_map_gets_no_field_and_stands() {
    // A 20 px body on a map one 16 px cell high: no cell holds its
    // footprint, so, as a path search gives it no path, it gets no field
    // and stands.
    let (mut world, mut schedule) = rig();
    walls(&mut world, &["............"]);
    let start = cell(2, 0);
    let boxed = world.spawn_with(
        RigidBodyBundle::kinematic(Position(start), Collider::aabb(Vec2::splat(10.0))).with((
            TopDownMover::new(120.0),
            Navigator::new(NavGoal::point(cell(9, 0))).with_flow(),
            Intent::default(),
        )),
    );
    steps(&mut world, &mut schedule, 3);
    assert_eq!(fields(&world), 0);
    assert_eq!(at(&world, boxed), start, "it stands");
    assert!(!nav(&world, boxed).arrived());
}
