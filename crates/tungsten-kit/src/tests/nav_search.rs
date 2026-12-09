use super::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeSet;
use tungsten_core::physics::{PhysicsConfig, Shape, cast_shape, overlap, physics_step};
use tungsten_core::{LayerKind, TilemapData, TilemapInstance, TilemapRegistry, Time};

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

/// The kit test binary's allocator: `System`'s, counting each thread's
/// allocations in a thread-local cell that never allocates, so
/// `a_search_allocates_only_its_path` reads its own thread's count.
struct Counting;

// SAFETY: every call forwards to `System` unchanged; counting touches only a
// const-initialized thread-local cell, which does not allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller's contract is `System.alloc`'s.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: the caller's contract is `System.alloc_zeroed`'s.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract is `System.dealloc`'s.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count();
        // SAFETY: the caller's contract is `System.realloc`'s.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

/// Counts one allocation; a thread past its teardown counts nothing.
fn count() {
    let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
}

/// The calling thread's allocations so far; other modules' tests read it
/// too (redo 8.14's second plan).
pub(crate) fn allocations() -> u64 {
    ALLOCATIONS.with(Cell::get)
}

/// A World with a tile registry, a physics config and a clock.
fn world() -> World {
    let mut world = World::new();
    let mut time = Time::new();
    time.advance_frame(1.0 / 60.0);
    world.insert_resource(time);
    world.insert_resource(PhysicsConfig::default());
    world.insert_resource(TilemapRegistry::new());
    world
}

/// `rows` as a map of 16 px cells, `#` a wall, placed at the origin.
fn placed(rows: &[&str]) -> World {
    let mut world = world();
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
        .insert("map".into(), map);
    let instance = world.spawn();
    world.insert(instance, TilemapInstance::new("map", Vec2::ZERO));
    world
}

/// Cell `(col, row)`'s centre.
fn centre(col: u32, row: u32) -> Vec2 {
    Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0)
}

/// A path for a box of `side` px between two points.
fn path(world: &mut World, from: Vec2, to: Vec2, side: f32) -> NavPath {
    find_path(world, from, to, Vec2::splat(side), &SpatialFilter::new()).unwrap()
}

/// The last search's cells, start first, as `(col, row)`.
fn raw(world: &World) -> Vec<(u32, u32)> {
    let grid = &world.resource::<NavGrids>().grids[0];
    grid.scratch
        .nodes
        .iter()
        .map(|&at| grid.col_row(at as usize))
        .collect()
}

/// The cost of walking `cells` step by step.
fn cost(cells: &[(u32, u32)]) -> u32 {
    cells
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (a.0.abs_diff(b.0), a.1.abs_diff(b.1));
            assert!(dx <= 1 && dy <= 1 && dx + dy > 0, "{a:?} to {b:?}");
            if dx + dy == 2 { DIAGONAL } else { STRAIGHT }
        })
        .sum()
}

/// Whether the `k` × `k` square from `(col, row)` lies inside `rows` on
/// free cells.
fn fits(rows: &[&str], col: i64, row: i64, k: i64) -> bool {
    let (width, height) = (rows[0].len() as i64, rows.len() as i64);
    col >= 0
        && row >= 0
        && col + k <= width
        && row + k <= height
        && (row..row + k)
            .all(|r| (col..col + k).all(|c| rows[r as usize].as_bytes()[c as usize] != b'#'))
}

/// The least cost from `start` to `goal` for a `k` footprint, worked out
/// the long way: every move tried until none improves.
fn least_cost(rows: &[&str], start: (u32, u32), goal: (u32, u32), k: i64) -> Option<u32> {
    let (width, height) = (rows[0].len(), rows.len());
    let mut best = vec![u32::MAX; width * height];
    best[start.1 as usize * width + start.0 as usize] = 0;
    loop {
        let mut moved = false;
        for row in 0..height as i64 {
            for col in 0..width as i64 {
                let here = best[row as usize * width + col as usize];
                if here == u32::MAX {
                    continue;
                }
                for (dx, dy) in STEPS {
                    let (c, r) = (col + dx, row + dy);
                    let diagonal = dx != 0 && dy != 0;
                    if !fits(rows, c, r, k)
                        || (diagonal && !(fits(rows, c, row, k) && fits(rows, col, r, k)))
                    {
                        continue;
                    }
                    let step = if diagonal { DIAGONAL } else { STRAIGHT };
                    let next = &mut best[r as usize * width + c as usize];
                    if here + step < *next {
                        *next = here + step;
                        moved = true;
                    }
                }
            }
        }
        if !moved {
            break;
        }
    }
    let at = best[goal.1 as usize * width + goal.0 as usize];
    (at != u32::MAX).then_some(at)
}

#[test]
fn a_path_goes_round_a_wall_by_the_fewest_steps() {
    let rows = [
        "............",
        "............",
        ".....#......",
        ".....#......",
        ".....#......",
        ".....#......",
        ".....#......",
        "............",
    ];
    let mut world = placed(&rows);
    let (from, to) = (centre(2, 4), Vec2::new(150.0, 70.0));
    let found = path(&mut world, from, to, 12.0);
    assert_eq!(found.end(), NavEnd::Complete);
    let cells = raw(&world);
    assert_eq!((cells[0], *cells.last().unwrap()), ((2, 4), (9, 4)));
    assert_eq!(Some(cost(&cells)), least_cost(&rows, (2, 4), (9, 4), 1));
    // Pulled straight: fewer waypoints than cells, ending at the goal
    // itself.
    assert!(
        found.points().len() < cells.len() - 1,
        "{:?}",
        found.points()
    );
    assert_eq!(*found.points().last().unwrap(), to);
}

#[test]
fn a_path_never_cuts_a_corner() {
    // (2, 2) to (3, 1) is a diagonal past two walls' corners: refused, the
    // path goes round. Across a crowded map no diagonal step has a wall on
    // either side.
    let rows = ["........", "..#.....", "...#....", "........"];
    let mut world = placed(&rows);
    path(&mut world, centre(2, 2), centre(3, 1), 12.0);
    let cells = raw(&world);
    assert!(cells.len() > 2, "{cells:?}");
    assert_eq!(Some(cost(&cells)), least_cost(&rows, (2, 2), (3, 1), 1));
    let crowded = [
        "..#....#..",
        ".#..#.#...",
        "...#...#.#",
        "#.#..#....",
        "...#..#.#.",
        ".#...#....",
    ];
    let mut world = placed(&crowded);
    for (start, goal) in [
        ((0, 0), (9, 5)),
        ((9, 0), (0, 5)),
        ((2, 2), (7, 4)),
        ((0, 4), (9, 3)),
    ] {
        let found = path(
            &mut world,
            centre(start.0, start.1),
            centre(goal.0, goal.1),
            12.0,
        );
        let cells = raw(&world);
        if found.end() == NavEnd::Complete {
            assert_eq!(Some(cost(&cells)), least_cost(&crowded, start, goal, 1));
        }
        for pair in cells.windows(2) {
            let ((c0, r0), (c1, r1)) = (pair[0], pair[1]);
            if c0 != c1 && r0 != r1 {
                for (c, r) in [(c1, r0), (c0, r1)] {
                    assert_ne!(crowded[r as usize].as_bytes()[c as usize], b'#', "{pair:?}");
                }
            }
        }
    }
}

#[test]
fn a_two_cell_body_keeps_out_of_a_one_cell_gap() {
    // A wall across row 4 with a one-cell gap at column 5 and a two-cell one
    // at columns 12 and 13: a 12 px body takes the near gap, a 24 px one the
    // far, every cell of its 2 × 2 footprint free along the way.
    let rows = [
        "................",
        "................",
        "................",
        "................",
        "#####.######..##",
        "................",
        "................",
        "................",
    ];
    let mut world = placed(&rows);
    let (from, to) = (centre(4, 1), centre(4, 7));
    path(&mut world, from, to, 12.0);
    assert!(raw(&world).contains(&(5, 4)));
    let found = path(&mut world, from, to, 24.0);
    assert_eq!(found.end(), NavEnd::Complete);
    let cells = raw(&world);
    assert!(cells.contains(&(12, 4)), "{cells:?}");
    for &(col, row) in &cells {
        assert!(
            fits(&rows, i64::from(col), i64::from(row), 2),
            "({col}, {row})"
        );
    }
    assert_eq!(
        Some(cost(&cells)),
        least_cost(&rows, cells[0], *cells.last().unwrap(), 2)
    );
}

#[test]
fn a_goal_its_box_cannot_stand_on_ends_near() {
    // A goal in the middle of a 3 × 3 block snaps to the nearest free cell
    // two rings out, ties by index: (7, 1). Deep in a 5 × 5 block there is
    // none within two, and no path.
    let rows = [
        "..........",
        "..........",
        "......###.",
        "......###.",
        "......###.",
        "..........",
    ];
    let mut world = placed(&rows);
    let found = path(&mut world, centre(1, 3), centre(7, 3), 12.0);
    assert_eq!(found.end(), NavEnd::Near);
    assert_eq!(*raw(&world).last().unwrap(), (7, 1));
    assert_eq!(*found.points().last().unwrap(), centre(7, 1));
    let thick = [
        "............",
        ".#####......",
        ".#####......",
        ".#####......",
        ".#####......",
        ".#####......",
        "............",
    ];
    let mut world = placed(&thick);
    let filter = SpatialFilter::new();
    assert_eq!(
        find_path(
            &mut world,
            centre(8, 3),
            centre(3, 3),
            Vec2::splat(12.0),
            &filter
        ),
        None
    );
    // A start no cell near can hold is no path either.
    assert_eq!(
        find_path(
            &mut world,
            centre(3, 3),
            centre(8, 3),
            Vec2::splat(12.0),
            &filter
        ),
        None
    );
}

#[test]
fn an_unreachable_goal_ends_unreachable_at_the_closest_cell() {
    // The goal is a free cell walled in: the search empties the outside
    // and ends at the expanded cell nearest the goal, (7, 1) and (5, 3)
    // tying at 20 and the lower index taken.
    let rows = [
        "............",
        "............",
        "......####..",
        "......#..#..",
        "......#..#..",
        "......####..",
        "............",
    ];
    let mut world = placed(&rows);
    let found = path(&mut world, centre(1, 3), centre(7, 3), 12.0);
    assert_eq!(found.end(), NavEnd::Unreachable);
    assert_eq!(*raw(&world).last().unwrap(), (7, 1));
    assert_eq!(*found.points().last().unwrap(), centre(7, 1));
}

#[test]
fn a_search_past_its_node_bound_ends_bounded() {
    // Eight expansions on a long open strip stop short of the goal, at the
    // expanded cell nearest it.
    let mut world = placed(&[
        "..............................",
        "..............................",
    ]);
    world.insert_resource(NavBudget::new().with_nodes(8));
    let (from, to) = (centre(1, 0), centre(28, 0));
    let found = path(&mut world, from, to, 12.0);
    assert_eq!(found.end(), NavEnd::Bounded);
    let cells = raw(&world);
    let end = *cells.last().unwrap();
    assert!(end.0 > 1 && end.0 < 28, "{cells:?}");
    let last = *found.points().last().unwrap();
    assert!(last.x > from.x && last.x < to.x, "{last}");
    // With the default bound it is complete.
    world.insert_resource(NavBudget::new());
    assert_eq!(path(&mut world, from, to, 12.0).end(), NavEnd::Complete);
}

#[test]
fn a_path_pulled_straight_never_clips_a_wall_with_its_box() {
    // Along every pulled segment a cast of the body's own box meets no wall,
    // for bodies from 8 to 30 px, on a map of corners whose corridors are
    // two cells wide.
    let rows = [
        "........................",
        "........................",
        "..####....####....####..",
        "..####....####....####..",
        "......................##",
        "......................##",
        "####....######....##....",
        "####....######....##....",
        "........................",
        "........................",
        "..##....##....##....##..",
        "..##....##....##....##..",
    ];
    let mut world = placed(&rows);
    physics_step(&mut world);
    let filter = SpatialFilter::new();
    // Centres of free 2 × 2 blocks, where a 30 px box fits.
    let ends = [
        (Vec2::new(16.0, 16.0), Vec2::new(368.0, 144.0)),
        (Vec2::new(368.0, 16.0), Vec2::new(16.0, 176.0)),
        (Vec2::new(112.0, 80.0), Vec2::new(272.0, 176.0)),
        (Vec2::new(272.0, 176.0), Vec2::new(16.0, 16.0)),
    ];
    let mut pulled = false;
    for side in [8.0, 12.0, 16.0, 24.0, 30.0] {
        let probe = Shape::Aabb {
            half_extents: Vec2::splat(side * 0.5),
        };
        let mut complete = 0;
        for (from, to) in ends {
            let mut met = Vec::new();
            overlap(&world, probe, from, &filter, &mut met);
            assert!(met.is_empty(), "{side} px at {from} starts in a wall");
            let Some(found) = find_path(&mut world, from, to, Vec2::splat(side), &filter) else {
                continue;
            };
            let cells = raw(&world);
            pulled |= found.points().len() + 1 < cells.len();
            complete += usize::from(found.end() == NavEnd::Complete);
            let mut at = from;
            for &point in found.points() {
                let length = at.distance(point);
                if length > 0.0 {
                    // Arriving flush against a face is a touch at the cast's
                    // full length, not a clip.
                    let hit = cast_shape(&world, probe, at, (point - at) / length, length, &filter);
                    assert!(
                        hit.is_none_or(|hit| hit.distance >= length - 1e-3),
                        "{side} px from {at} to {point} met {hit:?}, path {found:?}"
                    );
                }
                at = point;
            }
        }
        assert_eq!(complete, ends.len(), "{side} px");
    }
    assert!(pulled);
}

#[test]
fn a_goal_beside_a_wall_ends_where_the_box_fits() {
    // The wall's face is at x 96. A 12 px box at x 93 would overlap it, so
    // the path ends at its cell's centre; at x 89 it fits, and the path
    // ends at the goal itself.
    let rows = [
        "..........",
        "..........",
        "......#...",
        "......#...",
        "......#...",
        "..........",
    ];
    let mut world = placed(&rows);
    let from = centre(1, 3);
    let pressed = path(&mut world, from, Vec2::new(93.0, 56.0), 12.0);
    assert_eq!(pressed.end(), NavEnd::Complete);
    assert_eq!(*pressed.points().last().unwrap(), centre(5, 3));
    let fits = Vec2::new(89.0, 56.0);
    let clear = path(&mut world, from, fits, 12.0);
    assert_eq!(*clear.points().last().unwrap(), fits);
}

#[test]
fn equal_paths_tie_the_same_way_every_run() {
    // Many paths cost the same across an open room: every run, in one World
    // or a fresh one, takes the same cells and waypoints.
    let rows = ["................"; 10];
    let (from, to) = (centre(1, 1), centre(13, 7));
    let mut world = placed(&rows);
    let first = path(&mut world, from, to, 12.0);
    let cells = raw(&world);
    assert_eq!(Some(cost(&cells)), least_cost(&rows, (1, 1), (13, 7), 1));
    for _ in 0..3 {
        assert_eq!(path(&mut world, from, to, 12.0), first);
        assert_eq!(raw(&world), cells);
    }
    let mut fresh = placed(&rows);
    assert_eq!(path(&mut fresh, from, to, 12.0), first);
    assert_eq!(raw(&fresh), cells);
    let distinct: BTreeSet<(u32, u32)> = cells.iter().copied().collect();
    assert_eq!(distinct.len(), cells.len());
}

#[test]
fn a_search_allocates_only_its_path() {
    // Once a grid stands, a search on it allocates its path alone: its
    // waypoints and its crossed cells, two allocations, its scratch reused.
    let rows = [
        "................",
        ".....#..........",
        ".....#....#.....",
        ".....#....#.....",
        "..........#.....",
        "................",
    ];
    let mut world = placed(&rows);
    let (from, to, size) = (centre(1, 3), centre(14, 1), Vec2::splat(12.0));
    let warm = path(&mut world, from, to, 12.0);
    let grids = world.resource_mut::<NavGrids>();
    let grid = &mut grids.grids[0];
    let before = allocations();
    let again = grid.search(from, to, size, NavBudget::new().nodes());
    let spent = allocations() - before;
    assert_eq!(again.as_ref(), Some(&warm));
    assert_eq!(spent, 2);
    // A shorter search on the same scratch: still its path alone.
    let before = allocations();
    let short = grid.search(from, centre(3, 4), size, NavBudget::new().nodes());
    assert_eq!(allocations() - before, 2);
    assert_eq!(short.unwrap().end(), NavEnd::Complete);
}
