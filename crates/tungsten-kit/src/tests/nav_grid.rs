use super::*;
use tungsten_core::physics::{PhysicsConfig, Shape, overlap, physics_step};
use tungsten_core::{EMPTY_TILE, LayerPhysics, TileProps, Time};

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

/// A map of 16 px cells from rows of text on one collision layer: `#` a
/// solid tile, `-` a one-way tile, anything else empty.
fn map_of(rows: &[&str]) -> TilemapData {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut map = TilemapData::new(16, 16, width, height);
    let solid = map.add_tile("solid");
    let ledge = map.add_tile("ledge");
    let mut props = TileProps::default();
    props.one_way = true;
    map.set_tile_props(ledge, props);
    let layer = map.add_layer("walls", LayerKind::Collision);
    for (row, text) in rows.iter().enumerate() {
        for (col, mark) in text.chars().enumerate() {
            let tile = match mark {
                '#' => solid,
                '-' => ledge,
                _ => continue,
            };
            map.set_tile(layer, col as u32, row as u32, tile);
        }
    }
    map
}

/// `map` registered as `id` and placed at `origin`.
fn place(world: &mut World, id: &str, map: TilemapData, origin: Vec2) -> Entity {
    world
        .resource_mut::<TilemapRegistry>()
        .insert(id.into(), map);
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new(id, origin));
    placed
}

/// The grid under `point` for `filter`, refreshed first.
fn grid_under<'g>(
    grids: &'g mut NavGrids,
    world: &World,
    point: Vec2,
    filter: &SpatialFilter,
) -> &'g Grid {
    grids.refresh(world);
    let index = grids.grid_at(world, point, Sight::of(filter)).unwrap();
    &grids.grids[index]
}

/// The blocked cells of `grid` as `(col, row)`, in row-major order.
fn blocked(grid: &Grid) -> Vec<(u32, u32)> {
    (0..grid.blocked.len())
        .filter(|&at| grid.blocked[at] != 0)
        .map(|at| grid.col_row(at))
        .collect()
}

/// Each cell's clearance worked out the long way: the side of the largest
/// free square from it inside the grid, at most 8.
fn clearance_by_hand(grid: &Grid) -> Vec<u8> {
    let mut out = Vec::new();
    for row in 0..grid.height {
        for col in 0..grid.width {
            let mut side = 0;
            'grow: for k in 1..=u32::from(MAX_FOOTPRINT) {
                if col + k > grid.width || row + k > grid.height {
                    break;
                }
                for r in row..row + k {
                    for c in col..col + k {
                        if grid.blocked[grid.index(c, r)] != 0 {
                            break 'grow;
                        }
                    }
                }
                side = k as u8;
            }
            out.push(side);
        }
    }
    out
}

const ROOM: [&str; 6] = [
    "........", ".##.....", ".#...#..", "....##..", "#.......", "......##",
];

#[test]
fn a_grid_blocks_the_cells_its_movers_casts_meet() {
    // Every cell the grid blocks holds a tile a box of the mover's filter
    // overlaps at its centre, and every free cell holds none: the grid and
    // the casts agree. A render layer full of tiles blocks nothing.
    let mut world = world();
    let mut map = map_of(&ROOM);
    let floor = map.add_tile("floor");
    let ground = map.add_layer("ground", LayerKind::Render);
    map.fill(ground, floor);
    let origin = Vec2::new(32.0, -16.0);
    place(&mut world, "room", map, origin);
    physics_step(&mut world);
    let filter = SpatialFilter::new();
    let mut grids = NavGrids::default();
    let grid = grid_under(&mut grids, &world, origin + Vec2::splat(4.0), &filter);
    assert_eq!(
        (grid.width, grid.height, grid.cell),
        (8, 6, Vec2::splat(16.0))
    );
    let mut met = Vec::new();
    for row in 0..6 {
        for col in 0..8 {
            let centre = origin + Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0);
            let probe = Shape::Aabb {
                half_extents: Vec2::splat(2.0),
            };
            overlap(&world, probe, centre, &filter, &mut met);
            let wall = ROOM[row as usize].as_bytes()[col as usize] == b'#';
            assert_eq!(!met.is_empty(), wall, "({col}, {row}) met {met:?}");
            assert_eq!(
                grid.blocked[grid.index(col, row)] != 0,
                wall,
                "({col}, {row})"
            );
        }
    }
}

#[test]
fn a_grid_follows_its_filters_layers_tiles_one_way_and_bodies() {
    // Column 1's tiles are in physics layer 0, column 3's in layer 1 and
    // column 5's are one-way tiles in layer 0: each filter blocks the cells
    // its casts would meet, and each filter keeps its own grid.
    let mut world = world();
    let mut map = map_of(&[".#...-", ".#...-"]);
    let solid = map.add_tile("solid_b");
    let second = map.add_layer("walls_b", LayerKind::Collision);
    map.set_layer_physics(
        second,
        LayerPhysics {
            layers: 0b10,
            mask: u32::MAX,
        },
    );
    map.set_tile(second, 3, 0, solid);
    map.set_tile(second, 3, 1, solid);
    place(&mut world, "layers", map, Vec2::ZERO);
    let point = Vec2::splat(8.0);
    let mut grids = NavGrids::default();
    let columns = |grids: &mut NavGrids, filter: SpatialFilter| {
        let grid = grid_under(grids, &world, point, &filter);
        let mut cols: Vec<u32> = blocked(grid).into_iter().map(|(col, _)| col).collect();
        cols.sort_unstable();
        cols.dedup();
        cols
    };
    let all = SpatialFilter::new();
    assert_eq!(columns(&mut grids, all), [1, 3, 5]);
    assert_eq!(columns(&mut grids, all.with_mask(0b01)), [1, 5]);
    assert_eq!(columns(&mut grids, all.with_mask(0b10)), [3]);
    assert_eq!(columns(&mut grids, all.without_layers(0b01)), [3]);
    assert_eq!(columns(&mut grids, all.with_one_way(false)), [1, 3]);
    assert!(columns(&mut grids, all.with_tiles(false)).is_empty());
    assert_eq!(grids.len(), 6);
    // Bodies are a seventh grid: its tiles as the default's.
    assert_eq!(columns(&mut grids, all.with_bodies(false)), [1, 3, 5]);
    assert_eq!(grids.len(), 7);
    // The same filter again finds its grid.
    assert_eq!(columns(&mut grids, all.with_mask(0b01)), [1, 5]);
    assert_eq!(grids.len(), 7);
}

#[test]
fn clearance_is_the_free_square_below_and_right() {
    // On a 20 × 12 map with walls about, every cell's clearance is the side
    // of the largest free square whose top-left it is, at most 8, 0 when
    // blocked, the map's right and bottom edges ending a square.
    let mut world = world();
    let rows = [
        "....................",
        "..#.................",
        "....................",
        ".....##.............",
        "....................",
        "..........#.........",
        "....................",
        "#...................",
        "....................",
        "....................",
        "...............#....",
        "....................",
    ];
    place(&mut world, "open", map_of(&rows), Vec2::ZERO);
    let mut grids = NavGrids::default();
    let grid = grid_under(&mut grids, &world, Vec2::ONE, &SpatialFilter::new());
    assert_eq!(grid.clearance, clearance_by_hand(grid));
    assert_eq!(grid.clearance[grid.index(0, 0)], 2);
    assert_eq!(grid.clearance[grid.index(2, 1)], 0);
    assert_eq!(grid.clearance[grid.index(9, 4)], 1);
    assert_eq!(grid.clearance[grid.index(11, 0)], MAX_FOOTPRINT);
    assert_eq!(grid.clearance[grid.index(19, 11)], 1);
    assert!(grid.clearance.contains(&MAX_FOOTPRINT));
}

#[test]
fn a_written_cell_updates_its_grid_and_clearance() {
    // A wall written into the map, and one cleared, reach the grid at its
    // next read, the clearance about each recomputed; a render layer's write
    // changes nothing.
    let mut world = world();
    let mut map = map_of(&["............"; 10]);
    let floor = map.add_tile("floor");
    let ground = map.add_layer("ground", LayerKind::Render);
    map.fill(ground, floor);
    map.set_tile(0, 4, 4, 0);
    place(&mut world, "yard", map, Vec2::ZERO);
    let filter = SpatialFilter::new();
    let mut grids = NavGrids::default();
    let grid = grid_under(&mut grids, &world, Vec2::ONE, &filter);
    assert_eq!(blocked(grid), [(4, 4)]);
    let set = |world: &mut World, layer: usize, col: u32, row: u32, tile| {
        assert!(
            world
                .resource_mut::<TilemapRegistry>()
                .set_tile("yard", layer, col, row, tile)
        );
    };
    set(&mut world, 0, 9, 7, 0);
    set(&mut world, 0, 4, 4, EMPTY_TILE);
    set(&mut world, 0, 2, 9, 0);
    let grid = grid_under(&mut grids, &world, Vec2::ONE, &filter);
    assert_eq!(blocked(grid), [(9, 7), (2, 9)]);
    assert_eq!(grid.clearance, clearance_by_hand(grid));
    assert_eq!(grid.clearance[grid.index(2, 2)], 7);
    // A render-layer write leaves every cell as it was.
    let before = (grid.blocked.clone(), grid.clearance.clone());
    set(&mut world, ground, 5, 5, EMPTY_TILE);
    let grid = grid_under(&mut grids, &world, Vec2::ONE, &filter);
    assert_eq!((grid.blocked.clone(), grid.clearance.clone()), before);
    assert_eq!(grids.len(), 1);
}

#[test]
fn a_replaced_map_rebuilds_its_grid() {
    // A map inserted again under its ID, at another size, reads as
    // replaced: the grid takes the new map whole.
    let mut world = world();
    place(
        &mut world,
        "cave",
        map_of(&["....", ".#..", "...."]),
        Vec2::ZERO,
    );
    let filter = SpatialFilter::new();
    let mut grids = NavGrids::default();
    let grid = grid_under(&mut grids, &world, Vec2::ONE, &filter);
    assert_eq!(blocked(grid), [(1, 1)]);
    world.resource_mut::<TilemapRegistry>().insert(
        "cave".into(),
        map_of(&["......", "......", "...##.", "......"]),
    );
    let grid = grid_under(&mut grids, &world, Vec2::ONE, &filter);
    assert_eq!((grid.width, grid.height), (6, 4));
    assert_eq!(blocked(grid), [(3, 2), (4, 2)]);
    assert_eq!(grid.clearance, clearance_by_hand(grid));
    // A revert reads as replaced too.
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("cave", 0, 0, 0, 0)
    );
    assert!(world.resource_mut::<TilemapRegistry>().revert("cave"));
    let grid = grid_under(&mut grids, &world, Vec2::ONE, &filter);
    assert_eq!(blocked(grid), [(3, 2), (4, 2)]);
    assert_eq!(grids.len(), 1);
}

#[test]
fn one_map_at_two_origins_keeps_two_grids() {
    // One map placed twice keeps a grid per placement, each at its origin;
    // a moved placement's grid is dropped and a new one built; a despawned
    // one's is dropped.
    let mut world = world();
    let west = place(
        &mut world,
        "hall",
        map_of(&["....", "..#.", "...."]),
        Vec2::ZERO,
    );
    let east = world.spawn();
    world.insert(east, TilemapInstance::new("hall", Vec2::new(200.0, 0.0)));
    let filter = SpatialFilter::new();
    let mut grids = NavGrids::default();
    let west_grid = grid_under(&mut grids, &world, Vec2::new(10.0, 10.0), &filter);
    assert_eq!((west_grid.placement, west_grid.origin), (west, Vec2::ZERO));
    let east_grid = grid_under(&mut grids, &world, Vec2::new(210.0, 10.0), &filter);
    assert_eq!(
        (east_grid.placement, east_grid.origin),
        (east, Vec2::new(200.0, 0.0))
    );
    assert_eq!(grids.len(), 2);
    // Between them, no placement and no grid.
    grids.refresh(&world);
    assert_eq!(
        grids.grid_at(&world, Vec2::new(100.0, 10.0), Sight::of(&filter)),
        None
    );
    // Moved, the east placement's grid goes; the next read builds one at
    // its new origin.
    world.get_mut::<TilemapInstance>(east).unwrap().origin = Vec2::new(300.0, 0.0);
    grids.refresh(&world);
    assert_eq!(grids.len(), 1);
    let moved = grid_under(&mut grids, &world, Vec2::new(310.0, 10.0), &filter);
    assert_eq!(moved.origin, Vec2::new(300.0, 0.0));
    assert_eq!(grids.len(), 2);
    world.despawn(west);
    grids.refresh(&world);
    assert_eq!(grids.len(), 1);
    assert_eq!(grids.grids[0].placement, east);
}
