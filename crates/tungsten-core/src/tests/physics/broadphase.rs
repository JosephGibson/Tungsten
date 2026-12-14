use super::*;

fn aabb(cx: f32, cy: f32, hx: f32, hy: f32) -> Aabb {
    Aabb::new(Vec2::new(cx, cy), Vec2::new(hx, hy))
}

/// Layout of the last build; query once before asking.
fn is_direct(grid: &SpatialGrid) -> bool {
    matches!(grid.layout, Layout::Direct { .. })
}

/// Stage one point far from everything else, which makes the staged bounds
/// too sparse for a direct table. No query near the origin returns it.
const FAR_ID: ProxyId = 9_999;
fn force_hashed(grid: &mut SpatialGrid) {
    grid.insert(FAR_ID, &aabb(4.0e6, -4.0e6, 0.0, 0.0));
}

#[test]
fn separated_shapes_dont_collide() {
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(0, &aabb(16.0, 16.0, 4.0, 4.0));
    grid.insert(1, &aabb(200.0, 200.0, 4.0, 4.0));
    let mut out = Vec::new();
    grid.query(&aabb(16.0, 16.0, 4.0, 4.0), Some(0), &mut out);
    assert!(out.is_empty(), "got: {out:?}");
}

#[test]
fn neighbours_are_candidates() {
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(0, &aabb(0.0, 0.0, 4.0, 4.0));
    grid.insert(1, &aabb(6.0, 0.0, 4.0, 4.0));
    let mut out = Vec::new();
    grid.query(&aabb(0.0, 0.0, 4.0, 4.0), Some(0), &mut out);
    assert_eq!(out, vec![1]);
}

#[test]
fn repeated_queries_reset_dedup_marks() {
    let mut grid = SpatialGrid::new(32.0);
    let a = aabb(0.0, 0.0, 40.0, 40.0);
    grid.insert(7, &a);

    let mut out = Vec::new();
    grid.query(&a, None, &mut out);
    assert_eq!(out, vec![7]);

    grid.query(&a, None, &mut out);
    assert_eq!(out, vec![7]);
}

#[test]
fn clear_empties_grid() {
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(0, &aabb(0.0, 0.0, 4.0, 4.0));
    grid.clear();
    let mut out = Vec::new();
    grid.query(&aabb(0.0, 0.0, 4.0, 4.0), None, &mut out);
    assert!(out.is_empty());
}

#[test]
fn negative_coords_work() {
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(0, &aabb(-100.0, -100.0, 4.0, 4.0));
    let mut out = Vec::new();
    grid.query(&aabb(-100.0, -100.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![0]);
}

#[test]
fn insert_after_query_rebuilds() {
    let mut grid = SpatialGrid::new(32.0);
    let a = aabb(16.0, 16.0, 4.0, 4.0);
    grid.insert(0, &a);
    let mut out = Vec::new();
    grid.query(&a, None, &mut out);
    assert_eq!(out, vec![0]);

    grid.insert(1, &aabb(20.0, 16.0, 4.0, 4.0));
    grid.query(&a, None, &mut out);
    out.sort_unstable();
    assert_eq!(out, vec![0, 1]);
}

#[test]
fn clear_then_reinsert_reuses_grid() {
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(0, &aabb(16.0, 16.0, 4.0, 4.0));
    let mut out = Vec::new();
    grid.query(&aabb(16.0, 16.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![0]);

    grid.clear();
    grid.insert(5, &aabb(200.0, 200.0, 4.0, 4.0));
    grid.query(&aabb(16.0, 16.0, 4.0, 4.0), None, &mut out);
    assert!(out.is_empty(), "stale entry survived clear: {out:?}");
    grid.query(&aabb(200.0, 200.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![5]);
}

#[test]
fn hash_aliasing_never_produces_false_candidates() {
    // Slot table sized to ref count: many distinct far-apart cells guarantee
    // slot collisions; exact-cell compare must still keep queries precise.
    let mut grid = SpatialGrid::new(32.0);
    let mut positions = Vec::new();
    for i in 0..512u32 {
        let x = (i % 23) as f32 * 512.0 - 4_096.0;
        let y = (i / 23) as f32 * 512.0 - 4_096.0;
        positions.push(Vec2::new(x, y));
        grid.insert(i, &aabb(x, y, 4.0, 4.0));
    }
    let mut out = Vec::new();
    for (i, pos) in positions.iter().enumerate() {
        grid.query(&aabb(pos.x, pos.y, 4.0, 4.0), None, &mut out);
        assert_eq!(out, vec![i as u32], "at {pos:?}");
    }
    assert!(
        !is_direct(&grid),
        "far-apart cells must use the hashed table"
    );
}

#[test]
fn for_each_in_visits_query_results_in_order() {
    let mut grid = SpatialGrid::new(32.0);
    for id in 0..40u32 {
        let x = (id % 8) as f32 * 11.0 - 30.0;
        let y = (id / 8) as f32 * 13.0 - 20.0;
        let half = if id % 3 == 0 { 20.0 } else { 0.0 };
        grid.insert(id, &aabb(x, y, half, half));
    }
    let probe = aabb(5.0, 5.0, 30.0, 24.0);
    let mut queried = Vec::new();
    grid.query(&probe, Some(9), &mut queried);
    let mut visited = Vec::new();
    grid.for_each_in(&probe, Some(9), |id| visited.push(id));
    assert!(!queried.is_empty());
    assert!(!queried.contains(&9), "excluded id returned");
    assert_eq!(visited, queried);
}

#[test]
fn duplicate_point_ids_are_still_returned_once() {
    // A repeated id disables the single-cell no-dedupe path.
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(3, &aabb(10.0, 10.0, 0.0, 0.0));
    grid.insert(3, &aabb(12.0, 12.0, 0.0, 0.0));
    grid.insert(4, &aabb(50.0, 10.0, 0.0, 0.0));
    let mut out = Vec::new();
    grid.query(&aabb(30.0, 10.0, 40.0, 10.0), None, &mut out);
    out.sort_unstable();
    assert_eq!(out, vec![3, 4]);
}

#[test]
fn point_grid_returns_each_covered_point_once() {
    let points: Vec<Vec2> = (0..300)
        .map(|i| {
            Vec2::new(
                ((i * 37) % 400) as f32 - 200.0,
                ((i * 53) % 300) as f32 - 150.0,
            )
        })
        .collect();
    let mut grid = SpatialGrid::new(32.0);
    for round in 0..2 {
        // Round two re-inserts the same ids after `clear`: still unique.
        grid.clear();
        for (id, &p) in points.iter().enumerate() {
            grid.insert(id as u32, &Aabb::new(p, Vec2::ZERO));
        }
        let probe = aabb(10.0, -5.0, 48.0, 40.0);
        let mut out = Vec::new();
        grid.query(&probe, Some(0), &mut out);
        let mut unique = out.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), out.len(), "round {round}: duplicate ids");
        for (id, &p) in points.iter().enumerate().skip(1) {
            let inside = p.cmpge(probe.min()).all() && p.cmplt(probe.max()).all();
            if inside {
                assert!(out.contains(&(id as u32)), "round {round}: missed {id}");
            }
        }
    }
}

#[test]
fn floor_and_ceil_to_i32_equal_the_std_cast_for_every_class_of_value() {
    let edges = [
        0.0,
        -0.0,
        0.5,
        -0.5,
        1.0,
        -1.0,
        1.5,
        -1.5,
        31.999_998,
        32.0,
        -32.0,
        -32.000_004,
        f32::EPSILON,
        -f32::EPSILON,
        f32::MIN_POSITIVE,
        -f32::MIN_POSITIVE,
        8_388_607.5,
        -8_388_607.5,
        16_777_216.0,
        -16_777_216.0,
        2_147_483_520.0,
        2_147_483_648.0,
        -2_147_483_648.0,
        -2_147_483_904.0,
        3.0e9,
        -3.0e9,
        1.0e12,
        -1.0e12,
        f32::MAX,
        f32::MIN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ];
    for x in edges {
        assert_eq!(floor_to_i32(x), x.floor() as i32, "{x:?}");
        assert_eq!(ceil_to_i32(x), x.ceil() as i32, "{x:?}");
    }
    // Every 4,099th bit pattern: each exponent, both signs, NaN payloads.
    let mut bits = 0u32;
    loop {
        let x = f32::from_bits(bits);
        assert_eq!(floor_to_i32(x), x.floor() as i32, "bits {bits:#010x}");
        assert_eq!(ceil_to_i32(x), x.ceil() as i32, "bits {bits:#010x}");
        match bits.checked_add(4_099) {
            Some(next) => bits = next,
            None => break,
        }
    }
}

#[test]
fn boundary_edge_far_from_origin_does_not_claim_next_cell() {
    // B8: `max - f32::EPSILON` is below one ULP from 4.0 up, so a max edge
    // exactly on a cell boundary four or more cells out claimed the next
    // cell. The edge rule holds at any distance from the origin.
    let grid = SpatialGrid::new(32.0);
    let range = |cx, cy, hx, hy| grid.cell_range(&aabb(cx, cy, hx, hy));
    let cell = |x, y| (IVec2::new(x, y), IVec2::new(x, y));
    assert_eq!(range(16.0, 16.0, 16.0, 16.0), cell(0, 0));
    assert_eq!(range(-16.0, -16.0, 16.0, 16.0), cell(-1, -1));
    assert_eq!(range(48.0, 48.0, 16.0, 16.0), cell(1, 1));
    assert_eq!(range(336.0, 336.0, 16.0, 16.0), cell(10, 10));
    assert_eq!(range(-336.0, 32_016.0, 16.0, 16.0), cell(-11, 1000));
    // The probe: a body over x 32..64 never reached a query over x 65..95,
    // and one over x 320..352 reached a query over x 353..383.
    for (body_x, query_x) in [(48.0, 80.0), (336.0, 368.0)] {
        let mut grid = SpatialGrid::new(32.0);
        grid.insert(0, &aabb(body_x, 16.0, 16.0, 8.0));
        let mut out = Vec::new();
        grid.query(&aabb(query_x, 16.0, 15.0, 8.0), None, &mut out);
        assert!(
            out.is_empty(),
            "a body at x {body_x} reached the query at x {query_x}"
        );
    }
}

#[test]
fn cell_range_keeps_its_edge_rules() {
    let grid = SpatialGrid::new(32.0);
    let range = |cx, cy, hx, hy| grid.cell_range(&aabb(cx, cy, hx, hy));
    let cell = |x, y| (IVec2::new(x, y), IVec2::new(x, y));
    // A max edge exactly on a boundary does not claim the next cell.
    assert_eq!(range(16.0, 16.0, 16.0, 16.0), cell(0, 0));
    assert_eq!(range(-16.0, -16.0, 16.0, 16.0), cell(-1, -1));
    // A min edge on a boundary belongs to the cell it starts.
    assert_eq!(range(48.0, -48.0, 16.0, 16.0), cell(1, -2));
    // Negative non-integers floor away from zero.
    assert_eq!(range(-0.5, -33.0, 0.25, 0.25), cell(-1, -2));
    assert_eq!(
        range(0.0, 0.0, 40.0, 40.0),
        (IVec2::splat(-2), IVec2::splat(1))
    );
    // Coordinates beyond `i32` cells saturate.
    assert_eq!(range(1.0e12, -1.0e12, 4.0, 4.0), cell(i32::MAX, i32::MIN));
}

#[test]
fn direct_table_is_chosen_up_to_four_slots_per_ref() {
    let mut out = Vec::new();
    let point = |x: f32| aabb(x * 32.0 + 16.0, 16.0, 0.0, 0.0);
    // Two refs: 8 cells of bounds is the limit, 9 falls back.
    for (far_cell, direct) in [(7.0, true), (8.0, false)] {
        let mut grid = SpatialGrid::new(32.0);
        grid.insert(0, &point(0.0));
        grid.insert(1, &point(far_cell));
        grid.query(&point(far_cell), None, &mut out);
        assert_eq!(out, vec![1]);
        assert_eq!(is_direct(&grid), direct, "far cell {far_cell}");
    }

    // The layout follows the staged bounds from one build to the next.
    let mut grid = SpatialGrid::new(32.0);
    let block = |grid: &mut SpatialGrid| {
        for id in 0..64u32 {
            let (col, row) = ((id % 8) as f32, (id / 8) as f32);
            grid.insert(id, &aabb(col * 32.0 + 16.0, row * 32.0 + 16.0, 4.0, 4.0));
        }
    };
    block(&mut grid);
    grid.query(&aabb(16.0, 16.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![0]);
    assert!(is_direct(&grid));
    force_hashed(&mut grid);
    grid.query(&aabb(16.0, 16.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![0]);
    assert!(!is_direct(&grid));
    grid.query(&aabb(4.0e6, -4.0e6, 1.0, 1.0), None, &mut out);
    assert_eq!(out, vec![FAR_ID]);
    grid.clear();
    block(&mut grid);
    grid.query(&aabb(240.0, 240.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![63]);
    assert!(is_direct(&grid));
    // Queries beside and beyond the direct table's bounds find nothing.
    grid.query(&aabb(-500.0, 16.0, 100.0, 4.0), None, &mut out);
    assert!(out.is_empty(), "got: {out:?}");
    grid.query(&aabb(1.0e12, -1.0e12, 4.0, 4.0), None, &mut out);
    assert!(out.is_empty(), "got: {out:?}");
}

#[test]
fn layouts_return_the_same_ids_in_the_same_order() {
    // D-080: the direct table must not change what a query returns or its
    // order. Both grids stage the same proxies; the far point only makes the
    // second one's bounds sparse.
    use crate::Pcg32;

    for seed in 0..6u64 {
        let mut rng = Pcg32::seeded(0xD080_0000 + seed);
        let mut direct = SpatialGrid::new([8.0, 32.0, 50.0][seed as usize % 3]);
        let mut hashed = direct.clone();
        // Seeds 4 and 5 stage points only: the no-dedupe single-cell path.
        let points_only = seed >= 4;
        for id in 0..400u32 {
            let half = match id % 4 {
                _ if points_only => Vec2::ZERO,
                1 => Vec2::splat(rng.next_range(1.0, 6.0)),
                2 => Vec2::new(rng.next_range(1.0, 90.0), rng.next_range(1.0, 20.0)),
                3 => Vec2::splat(rng.next_range(10.0, 70.0)),
                _ => Vec2::ZERO,
            };
            let center = Vec2::new(rng.next_range(-300.0, 500.0), rng.next_range(-400.0, 200.0));
            let bounds = Aabb::new(center, half);
            direct.insert(id, &bounds);
            hashed.insert(id, &bounds);
        }
        force_hashed(&mut hashed);
        let mut from_direct = Vec::new();
        let mut from_hashed = Vec::new();
        let mut returned = 0;
        for probe_index in 0..300u32 {
            let probe = Aabb::new(
                Vec2::new(rng.next_range(-400.0, 600.0), rng.next_range(-500.0, 300.0)),
                Vec2::new(rng.next_range(0.0, 120.0), rng.next_range(0.0, 120.0)),
            );
            let exclude = (probe_index % 3 == 0).then_some(probe_index);
            direct.query(&probe, exclude, &mut from_direct);
            hashed.query(&probe, exclude, &mut from_hashed);
            assert_eq!(from_direct, from_hashed, "seed {seed}, {probe:?}");
            returned += from_direct.len();
        }
        assert!(is_direct(&direct) && !is_direct(&hashed), "seed {seed}");
        assert_eq!(direct.single_cell_ids, points_only, "seed {seed}");
        assert!(returned > 1_000, "seed {seed}: probes returned {returned}");
    }
}

#[test]
fn hashed_layout_keeps_the_basic_contracts() {
    // Small scenes build a direct table, so the tests above cover that
    // layout. These are their twins on the hashed fall-back.
    let mut out = Vec::new();

    // A shape spanning cells is returned once, on every query.
    let mut grid = SpatialGrid::new(32.0);
    let wide = aabb(0.0, 0.0, 40.0, 40.0);
    grid.insert(7, &wide);
    force_hashed(&mut grid);
    for _ in 0..2 {
        grid.query(&wide, None, &mut out);
        assert_eq!(out, vec![7]);
    }
    assert!(!is_direct(&grid));

    // Neighbours are candidates, the excluded id is not, and a later insert
    // rebuilds.
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(0, &aabb(0.0, 0.0, 4.0, 4.0));
    grid.insert(1, &aabb(6.0, 0.0, 4.0, 4.0));
    force_hashed(&mut grid);
    grid.query(&aabb(0.0, 0.0, 4.0, 4.0), Some(0), &mut out);
    assert_eq!(out, vec![1]);
    grid.insert(2, &aabb(-6.0, 0.0, 4.0, 4.0));
    grid.query(&aabb(0.0, 0.0, 4.0, 4.0), Some(0), &mut out);
    out.sort_unstable();
    assert_eq!(out, vec![1, 2]);
    assert!(!is_direct(&grid));

    // A repeated id is still returned once.
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(3, &aabb(10.0, 10.0, 0.0, 0.0));
    grid.insert(3, &aabb(12.0, 12.0, 0.0, 0.0));
    grid.insert(4, &aabb(50.0, 10.0, 0.0, 0.0));
    force_hashed(&mut grid);
    grid.query(&aabb(30.0, 10.0, 40.0, 10.0), None, &mut out);
    assert_eq!(out, vec![3, 4]);
    assert!(!is_direct(&grid));

    // `clear` drops every entry.
    grid.clear();
    grid.insert(5, &aabb(200.0, 200.0, 4.0, 4.0));
    force_hashed(&mut grid);
    grid.query(&aabb(30.0, 10.0, 40.0, 10.0), None, &mut out);
    assert!(out.is_empty(), "stale entry survived clear: {out:?}");
    grid.query(&aabb(200.0, 200.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![5]);
    assert!(!is_direct(&grid));
}

#[test]
fn proxy_beyond_i32_cells_is_still_found() {
    let mut grid = SpatialGrid::new(32.0);
    grid.insert(0, &aabb(0.0, 0.0, 4.0, 4.0));
    grid.insert(1, &aabb(1.0e12, -1.0e12, 4.0, 4.0));
    let mut out = Vec::new();
    grid.query(&aabb(1.0e12, -1.0e12, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![1]);
    grid.query(&aabb(0.0, 0.0, 4.0, 4.0), None, &mut out);
    assert_eq!(out, vec![0]);
}

/// A distinct twin of a walk's grid: the same cell size, declared distinct
/// before its first staging, as the step's grids are.
fn distinct(cell_size: f32) -> SpatialGrid {
    let mut grid = SpatialGrid::new(cell_size);
    grid.set_distinct();
    grid
}

/// Every id `grid`'s distinct walk visits for `query`, by
/// [`DistinctRun::each`] or, `copied`, [`DistinctRun::each_copied`].
fn distinct_walk(
    grid: &SpatialGrid,
    query: &Aabb,
    exclude: Option<ProxyId>,
    copied: bool,
) -> Vec<ProxyId> {
    let mut out = Vec::new();
    grid.for_each_distinct_run_in(query, 0, |mut run| {
        if copied {
            run.each_copied(exclude, |id| out.push(id));
        } else {
            run.each(exclude, |id| out.push(id));
        }
    });
    out
}

/// [`distinct_walk`] of two grids, the second's ids offset by `base`.
fn distinct_walk_both(
    (first, second): (&SpatialGrid, &SpatialGrid),
    base: ProxyId,
    query: &Aabb,
    exclude: Option<ProxyId>,
    copied: bool,
) -> Vec<ProxyId> {
    let mut out = Vec::new();
    for_each_distinct_run_in_both(first, second, base, query, |mut run| {
        if copied {
            run.each_copied(exclude, |id| out.push(id));
        } else {
            run.each(exclude, |id| out.push(id));
        }
    });
    out
}

#[test]
fn a_two_grid_walk_returns_one_grids_order() {
    // The pair grid keeps the tiles in a grid of their own: walking it with
    // the entity grid must give the order one grid holding both returns,
    // every cell's first-grid entries before its second-grid ones, with
    // exclusion and each entry kept in its first cell, in either layout
    // (`D-080`'s rule, `D-203`).
    use crate::Pcg32;
    for (seed, hashed) in [(1_u64, false), (2, true), (3, false), (4, true)] {
        let mut rng = Pcg32::seeded(0x2C1D + seed);
        let (firsts, seconds) = (40_usize, 120_usize);
        let mut union = SpatialGrid::new(16.0);
        let mut first = distinct(16.0);
        let mut second = distinct(16.0);
        for id in 0..firsts + seconds {
            let half = if id % 3 == 0 {
                Vec2::splat(rng.next_range(1.0, 30.0))
            } else {
                Vec2::splat(7.9)
            };
            let b = aabb(
                rng.next_range(-200.0, 200.0),
                rng.next_range(-120.0, 120.0),
                half.x,
                half.y,
            );
            union.insert(id as ProxyId, &b);
            if id < firsts {
                first.insert(id as ProxyId, &b);
            } else {
                second.insert((id - firsts) as ProxyId, &b);
            }
        }
        if hashed {
            let far = aabb(4.0e6, -4.0e6, 0.0, 0.0);
            union.insert((firsts + seconds) as ProxyId, &far);
            second.insert(seconds as ProxyId, &far);
        }
        first.prepare();
        second.prepare();
        let mut want = Vec::new();
        let mut met = 0;
        for at in 0..300 {
            let query = aabb(
                rng.next_range(-220.0, 220.0),
                rng.next_range(-140.0, 140.0),
                rng.next_range(0.0, 60.0),
                rng.next_range(0.0, 60.0),
            );
            let exclude = (at % 4 == 0).then(|| rng.next_u32() % (firsts + seconds) as u32);
            union.query(&query, exclude, &mut want);
            for copied in [false, true] {
                let got = distinct_walk_both(
                    (&first, &second),
                    firsts as ProxyId,
                    &query,
                    exclude,
                    copied,
                );
                assert_eq!(
                    got, want,
                    "seed {seed}, copied {copied}, query {at}: {query:?}"
                );
            }
            met += want.len();
        }
        assert_eq!(is_direct(&union), !hashed, "seed {seed}'s layout");
        assert!(met > 1_000, "the queries met too little: {met}");
    }
}

#[test]
fn a_walk_by_runs_visits_what_the_walk_by_entries_does() {
    // The public query walks a grid that repeats ids a run at a time
    // (`Run::each_copied`), and the pair passes walk their distinct grids a
    // run at a time (`DistinctRun::each`): both visit the same ids in the
    // same order as the walk by entries (`D-080`'s rule), with exclusion, in
    // either layout, for points, for boxes few of which repeat and for boxes
    // most of which do, the scattered grid whose runs are copied before they
    // are visited, and with every run copied.
    use crate::Pcg32;
    for (seed, hashed, half) in [
        (1_u64, false, 0.0..0.0),
        (2, true, 0.0..0.0),
        (3, false, 1.0..8.0),
        (4, true, 1.0..8.0),
        (5, false, 10.0..70.0),
        (6, true, 10.0..70.0),
    ] {
        let mut rng = Pcg32::seeded(0x0052_554E + seed);
        let mut grid = SpatialGrid::new(32.0);
        let mut twin = distinct(32.0);
        for id in 0..400u32 {
            let half = if half.is_empty() {
                Vec2::ZERO
            } else {
                Vec2::new(
                    rng.next_range(half.start, half.end),
                    rng.next_range(half.start, half.end),
                )
            };
            let center = Vec2::new(rng.next_range(-300.0, 500.0), rng.next_range(-400.0, 200.0));
            grid.insert(id, &Aabb::new(center, half));
            twin.insert(id, &Aabb::new(center, half));
        }
        if hashed {
            force_hashed(&mut grid);
            force_hashed(&mut twin);
        }
        twin.prepare();
        let (mut by_entries, mut by_runs) = (Vec::new(), Vec::new());
        let mut met = 0;
        for probe_index in 0..300u32 {
            let probe = Aabb::new(
                Vec2::new(rng.next_range(-400.0, 600.0), rng.next_range(-500.0, 300.0)),
                Vec2::new(rng.next_range(0.0, 150.0), rng.next_range(0.0, 150.0)),
            );
            let exclude = (probe_index % 3 == 0).then_some(probe_index);
            by_entries.clear();
            grid.for_each_in(&probe, exclude, |id| by_entries.push(id));
            by_runs.clear();
            grid.for_each_run_in(&probe, 0, |mut run| {
                run.each_copied(exclude, |id| by_runs.push(id));
            });
            assert_eq!(by_runs, by_entries, "seed {seed}, copied, {probe:?}");
            for copied in [false, true] {
                assert_eq!(
                    distinct_walk(&twin, &probe, exclude, copied),
                    by_entries,
                    "seed {seed}, distinct, copied {copied}, {probe:?}"
                );
            }
            met += by_runs.len();
        }
        assert_eq!(is_direct(&grid), !hashed, "seed {seed}'s layout");
        assert_eq!(is_direct(&twin), !hashed, "seed {seed}'s twin's layout");
        assert_eq!(grid.single_cell_ids, half.is_empty(), "seed {seed}");
        assert_eq!(twin.scattered(), half.end > 8.0, "seed {seed}");
        assert!(met > 1_000, "seed {seed}: the probes met {met}");
    }
}

#[test]
fn a_two_grid_walk_by_runs_visits_what_one_grids_walk_by_entries_does() {
    // As above for the pair grid's walk of two distinct grids, the second's
    // ids offset: a cell's runs of the first grid, then of the second, as
    // one grid holding both visits them entry by entry.
    use crate::Pcg32;
    for (seed, hashed) in [(1_u64, false), (2, true), (3, false), (4, true)] {
        let mut rng = Pcg32::seeded(0x0032_5255 + seed);
        let (firsts, seconds) = (60_u32, 160_u32);
        let mut union = SpatialGrid::new(16.0);
        let mut first = distinct(16.0);
        let mut second = distinct(16.0);
        for id in 0..firsts + seconds {
            // The first grid's boxes cover many cells, the second's few.
            let half = if id < firsts {
                rng.next_range(8.0, 40.0)
            } else {
                rng.next_range(0.5, 3.0)
            };
            let b = aabb(
                rng.next_range(-200.0, 200.0),
                rng.next_range(-120.0, 120.0),
                half,
                half,
            );
            union.insert(id, &b);
            if id < firsts {
                first.insert(id, &b);
            } else {
                second.insert(id - firsts, &b);
            }
        }
        if hashed {
            let far = aabb(4.0e6, -4.0e6, 0.0, 0.0);
            union.insert(firsts + seconds, &far);
            second.insert(seconds, &far);
        }
        first.prepare();
        second.prepare();
        let mut by_entries = Vec::new();
        let mut met = 0;
        for at in 0..300 {
            let query = aabb(
                rng.next_range(-220.0, 220.0),
                rng.next_range(-140.0, 140.0),
                rng.next_range(0.0, 60.0),
                rng.next_range(0.0, 60.0),
            );
            let exclude = (at % 4 == 0).then(|| rng.next_u32() % (firsts + seconds));
            by_entries.clear();
            union.for_each_in(&query, exclude, |id| by_entries.push(id));
            for copied in [false, true] {
                let by_runs =
                    distinct_walk_both((&first, &second), firsts, &query, exclude, copied);
                assert_eq!(
                    by_runs, by_entries,
                    "seed {seed}, copied {copied}, query {at}: {query:?}"
                );
            }
            met += by_entries.len();
        }
        assert!(first.scattered() && !second.scattered(), "seed {seed}");
        assert_eq!(is_direct(&second), !hashed, "seed {seed}'s layout");
        assert!(met > 1_000, "the queries met too little: {met}");
    }
}

#[test]
fn a_distinct_walk_keeps_a_record_in_the_first_cell_the_query_meets() {
    // One record over 3 x 3 cells and queries starting before it, inside
    // it and on its far edge, in either layout, through one grid and as
    // the second of two: each meets it once, and the run that keeps it is
    // the first that holds it.
    for hashed in [false, true] {
        let mut grid = distinct(10.0);
        grid.insert(
            5,
            &Aabb::from_min_max(Vec2::new(1.0, 1.0), Vec2::new(29.0, 29.0)),
        );
        grid.insert(
            6,
            &Aabb::from_min_max(Vec2::new(12.0, 12.0), Vec2::new(14.0, 14.0)),
        );
        if hashed {
            grid.insert(7, &aabb(4.0e6, -4.0e6, 0.0, 0.0));
        }
        grid.prepare();
        // A first grid whose one record lies far from every query, so the
        // walk of two runs over cells outside `grid`'s bounds.
        let mut far = distinct(10.0);
        far.insert(0, &aabb(-1000.0, -1000.0, 1.0, 1.0));
        far.prepare();
        for (min, max, want) in [
            ((-5.0, -5.0), (35.0, 35.0), vec![5, 6]),
            ((15.0, 15.0), (25.0, 25.0), vec![5, 6]),
            ((21.0, 21.0), (25.0, 25.0), vec![5]),
            ((11.0, 11.0), (13.0, 13.0), vec![5, 6]),
            ((25.0, 1.0), (28.0, 28.0), vec![5]),
            ((1.0, 25.0), (28.0, 28.0), vec![5]),
            ((21.0, 21.0), (40.0, 40.0), vec![5]),
            ((30.5, 30.5), (40.0, 40.0), vec![]),
        ] {
            let query = Aabb::from_min_max(Vec2::new(min.0, min.1), Vec2::new(max.0, max.1));
            for copied in [false, true] {
                assert_eq!(
                    distinct_walk(&grid, &query, None, copied),
                    want,
                    "{query:?}"
                );
                let offset: Vec<ProxyId> = want.iter().map(|id| id + 100).collect();
                assert_eq!(
                    distinct_walk_both((&far, &grid), 100, &query, None, copied),
                    offset,
                    "{query:?} as the second of two grids"
                );
            }
        }
        assert_eq!(is_direct(&grid), !hashed);
    }
}

#[test]
fn a_distinct_grid_holds_ids_up_to_its_entry_bits() {
    // The largest id a distinct entry holds comes back whole beside its
    // first-cell bits; one past it does not stage.
    let mut grid = distinct(8.0);
    grid.insert(ENTRY_ID, &aabb(4.0, 4.0, 6.0, 6.0));
    grid.insert(0, &aabb(4.0, 4.0, 6.0, 6.0));
    grid.prepare();
    assert_eq!(
        distinct_walk(&grid, &aabb(4.0, 4.0, 6.0, 6.0), None, false),
        vec![ENTRY_ID, 0]
    );
    assert_eq!(
        distinct_walk(&grid, &aabb(4.0, 4.0, 6.0, 6.0), Some(ENTRY_ID), true),
        vec![0]
    );
    let refused = std::panic::catch_unwind(|| {
        let mut grid = distinct(8.0);
        grid.insert(ENTRY_ID + 1, &aabb(0.0, 0.0, 1.0, 1.0));
    });
    assert!(
        refused.is_err(),
        "a distinct grid staged an id past its bits"
    );
}
