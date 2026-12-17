use super::*;
use crate::ai::mind::tests::{
    counts, insert_behaviour, insert_curve, insert_mind, mind, rig, step, steps,
};
use crate::ai::mind::{Candidate, Mind, Scorer, candidates, entry_of, objects_in_order};
use crate::ai::perception::Sense;
use crate::ai::smart::{Reservations, reservation_of, reserve_cover};
use crate::foundation::tags::{TagFilter, Tags};
use crate::foundation::trace::{KitTrace, TraceKind};
use crate::intent::action_input::Intent;
use crate::motion::top_down::TopDownMover;
use crate::nav::navigator::{NavGoal, Navigator};
use serde_json::json;
use tungsten_core::physics::{Collider, Position, RigidBodyBundle};
use tungsten_core::{
    Bundle, EMPTY_TILE, LayerKind, Schedule, TilemapData, TilemapInstance, TilemapRegistry,
};

/// `rows` as a map of 16 px cells, `#` a wall, placed at the origin.
fn walls(world: &mut World, rows: &[&str]) -> Entity {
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
    placed
}

/// A 20 × 12 field with a wall down column 10, rows 3 to 7.
const FIELD: [&str; 12] = [
    "....................",
    "....................",
    "....................",
    "..........#.........",
    "..........#.........",
    "..........#.........",
    "..........#.........",
    "..........#.........",
    "....................",
    "....................",
    "....................",
    "....................",
];

fn cell(col: u32, row: u32) -> Vec2 {
    Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0)
}

/// The `trooper` mind: cover points first, near ones preferred.
fn trooper_mind(world: &mut World) {
    insert_behaviour(
        world,
        "take_cover",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    insert_mind(
        world,
        "trooper",
        json!({ "considerations": [
            { "input": "cover", "with": { "any": ["advert.cover"] } },
            { "input": "distance", "curve": "falloff" }
        ], "hostile": { "any": ["team.player"] },
        "cover": { "advert": { "id": "cover", "tags": ["advert.cover"], "behaviour": "take_cover" } } }),
    );
}

/// A bodiless trooper at `at`, remembering a hostile target at `threat`.
fn trooper(world: &mut World, at: Vec2, foe: Entity, threat: Vec2) -> Entity {
    let mut perception = Perception::new();
    perception.remember(Some(foe), threat, Sense::Seen, 0.5);
    let mut navigator = Navigator::new(NavGoal::point(at));
    navigator.set_on(false);
    world.spawn_with((
        Position(at),
        TopDownMover::new(120.0),
        navigator,
        Intent::default(),
        perception,
        Mind::new("trooper"),
    ))
}

fn breacher(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((Position(at), Tags::new(["team.player"])))
}

/// The cover square `holder` holds.
fn held_square(world: &World, holder: Entity) -> Option<Square> {
    world
        .resource::<Reservations>()
        .of(holder)
        .and_then(|held| held.cover.map(|(square, _)| square))
}

#[test]
fn cover_points_lie_beside_blocked_cells_that_block_the_line_to_the_threat() {
    let (mut world, _) = rig();
    walls(&mut world, &FIELD);
    let holder = world.spawn_with((Position(cell(14, 5)),));
    build_grid(&mut world, holder, cell(14, 5));
    let spots = cover_points(&world, holder, cell(2, 5), 256.0);
    // Beside the wall's east face, the walk west meeting it: column 11,
    // rows 3 to 7, nearest first.
    assert_eq!(
        spots,
        [
            cell(11, 5),
            cell(11, 4),
            cell(11, 6),
            cell(11, 3),
            cell(11, 7)
        ]
    );
    // From the east, its west face covers instead.
    let west = cover_points(&world, holder, cell(18, 5), 256.0);
    assert!(west.iter().all(|spot| spot.x == cell(9, 0).x), "{west:?}");
    assert_eq!(west.len(), 5);
    // No grid there: none.
    let lost = world.spawn_with((Position(Vec2::new(-500.0, -500.0)),));
    assert!(cover_points(&world, lost, cell(2, 5), 256.0).is_empty());
}

#[test]
fn a_two_cell_holders_point_stands_clear_beside_cover_on_each_side() {
    let (mut world, _) = rig();
    walls(&mut world, &FIELD);
    // A 24 px box on 16 px cells: a 2 × 2 footprint.
    let holder = world.spawn_with(
        RigidBodyBundle::kinematic(Position(cell(15, 5)), Collider::aabb(Vec2::splat(12.0)))
            .with((TopDownMover::new(120.0),)),
    );
    build_grid(&mut world, holder, cell(15, 5));
    let (grid, k) = grid_of(&world, holder, cell(15, 5)).unwrap();
    assert_eq!(k, 2);
    for (threat, face) in [(cell(2, 5), 11_u16), (cell(18, 5), 8)] {
        let mut found = Vec::new();
        points(grid, k, cell(15, 5), threat, 256.0, &mut found);
        assert!(!found.is_empty());
        for &(_, square, spot) in &found {
            assert_eq!(square.col, face, "beside the wall's face: {square:?}");
            let index = grid.index(u32::from(square.col), u32::from(square.row));
            assert!(grid.holds(index, 2), "its whole footprint free");
            // The spot is the footprint's centre: a cell corner for k = 2.
            assert_eq!(spot, grid.footprint_centre(index, 2));
            assert_eq!(spot.x, f32::from(face + 1) * 16.0);
        }
    }
}

#[test]
fn two_two_cell_holders_never_hold_overlapping_points() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &FIELD);
    trooper_mind(&mut world);
    let foe = breacher(&mut world, cell(2, 5));
    let pair: Vec<Entity> = [cell(15, 5), cell(15, 6)]
        .into_iter()
        .map(|at| {
            let holder = trooper(&mut world, at, foe, cell(2, 5));
            let body = RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(12.0)));
            world.insert_bundle(holder, body);
            holder
        })
        .collect();
    step(&mut world, &mut schedule);
    let squares: Vec<Square> = pair
        .iter()
        .map(|&holder| held_square(&world, holder).expect("a point each"))
        .collect();
    assert!(squares.iter().all(|square| square.k == 2));
    assert!(!squares[0].overlaps(squares[1]), "{squares:?}");
    // A square sharing a cell with a held one is refused outright.
    let placement = world.resource::<Reservations>().of(pair[0]).unwrap().object;
    let shifted = Square {
        row: squares[0].row + 1,
        ..squares[0]
    };
    let third = breacher(&mut world, cell(16, 9));
    assert!(!reserve_cover(
        &mut world,
        placement,
        shifted,
        Vec2::ZERO,
        third
    ));
}

#[test]
fn each_cover_point_is_an_advert_of_capacity_one() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &FIELD);
    trooper_mind(&mut world);
    let foe = breacher(&mut world, cell(2, 5));
    let holder = trooper(&mut world, cell(14, 5), foe, cell(2, 5));
    step(&mut world, &mut schedule);
    let record = crate::ai::choice::explain_choice(&world, holder).unwrap();
    let covers: Vec<_> = record
        .candidates
        .iter()
        .filter(|candidate| candidate.advert == "cover")
        .collect();
    assert_eq!(covers.len(), 5, "{record}");
    assert!(covers.iter().all(|candidate| candidate.capacity == 1));
    let held = reservation_of(&world, holder).unwrap();
    assert_eq!((held.advert(), held.place()), ("cover", 0));
    assert_eq!(held.spot(), cell(11, 5), "the nearest");
    assert_eq!(mind(&world, holder).behaviour(), Some("take_cover"));
    // Its one place: a second holder at the same spot takes another.
    let other = trooper(&mut world, cell(14, 5), foe, cell(2, 5));
    step(&mut world, &mut schedule);
    assert_ne!(held_square(&world, other), held_square(&world, holder));
}

#[test]
fn three_holders_take_three_points() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &FIELD);
    trooper_mind(&mut world);
    let foe = breacher(&mut world, cell(2, 5));
    let squad: Vec<Entity> = [cell(14, 4), cell(14, 5), cell(14, 6)]
        .into_iter()
        .map(|at| trooper(&mut world, at, foe, cell(2, 5)))
        .collect();
    step(&mut world, &mut schedule);
    let mut squares: Vec<Square> = squad
        .iter()
        .map(|&holder| held_square(&world, holder).expect("a point each"))
        .collect();
    squares.sort_by_key(|square| square.row);
    squares.dedup();
    assert_eq!(squares.len(), 3, "three distinct points");
    // Each walks to its point and stands there.
    steps(&mut world, &mut schedule, 120);
    for &holder in &squad {
        let spot = reservation_of(&world, holder).unwrap().spot();
        assert!(world.get::<Position>(holder).unwrap().0.distance(spot) <= 4.0);
    }
}

#[test]
fn a_broken_cover_cell_drops_its_point_and_its_holder_chooses_again() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitTrace::new(64));
    walls(&mut world, &FIELD);
    trooper_mind(&mut world);
    let foe = breacher(&mut world, cell(2, 5));
    let holder = trooper(&mut world, cell(14, 5), foe, cell(2, 5));
    steps(&mut world, &mut schedule, 2);
    assert_eq!(reservation_of(&world, holder).unwrap().spot(), cell(11, 5));
    // A blast breaks the wall cell beside it.
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("walls", 0, 10, 5, EMPTY_TILE)
    );
    steps(&mut world, &mut schedule, 3);
    assert_eq!(counts(&world).lost(), 1, "the point no longer covers it");
    let lost = world.resource::<KitTrace>().about(holder).any(|entry| {
        matches!(
            entry.kind,
            TraceKind::Skipped {
                why: "cover lost",
                ..
            }
        )
    });
    assert!(lost);
    let spot = reservation_of(&world, holder)
        .expect("another point")
        .spot();
    assert_ne!(spot, cell(11, 5));
    assert!([cell(11, 4), cell(11, 6)].contains(&spot), "{spot}");
}

#[test]
fn a_threat_moving_round_the_cover_drops_the_point() {
    let (mut world, mut schedule) = rig();
    walls(&mut world, &FIELD);
    trooper_mind(&mut world);
    let foe = breacher(&mut world, cell(2, 5));
    let holder = trooper(&mut world, cell(14, 5), foe, cell(2, 5));
    steps(&mut world, &mut schedule, 2);
    assert_eq!(reservation_of(&world, holder).unwrap().spot(), cell(11, 5));
    // The breacher comes round to the east: a fresher sighting there.
    world
        .get_mut::<Perception>(holder)
        .unwrap()
        .remember(Some(foe), cell(18, 5), Sense::Seen, 0.1);
    steps(&mut world, &mut schedule, 2);
    assert_eq!(counts(&world).lost(), 1);
    let spot = reservation_of(&world, holder)
        .expect("cover from the east")
        .spot();
    assert_eq!(spot.x, cell(9, 0).x, "the wall's west face: {spot}");
}

#[test]
fn threat_reads_the_freshest_hostile_record_by_age() {
    let (mut world, _) = rig();
    trooper_mind(&mut world);
    let old_foe = breacher(&mut world, Vec2::new(10.0, 0.0));
    let new_foe = breacher(&mut world, Vec2::new(20.0, 0.0));
    let friend = world.spawn_with((Position(Vec2::ZERO), Tags::new(["team.enemy"])));
    let gone = breacher(&mut world, Vec2::new(30.0, 0.0));
    let mut perception = Perception::new().with_memory(6.0, 8);
    perception.remember(Some(old_foe), Vec2::new(10.0, 0.0), Sense::Seen, 3.0);
    perception.remember(Some(new_foe), Vec2::new(20.0, 0.0), Sense::Heard, 1.5);
    perception.remember(Some(friend), Vec2::new(0.0, 5.0), Sense::Seen, 0.2);
    perception.remember(Some(gone), Vec2::new(30.0, 0.0), Sense::Seen, 0.1);
    perception.remember(None, Vec2::new(40.0, 0.0), Sense::Heard, 0.05);
    let holder = world.spawn_with((Position(Vec2::ZERO), perception, Mind::new("trooper")));
    world.despawn(gone);
    let entry = entry_of(&world, mind(&world, holder)).unwrap();
    let threat = threat_of(&world, holder, entry).unwrap();
    assert_eq!(
        (threat.target, threat.point, threat.age),
        (Some(new_foe), Vec2::new(20.0, 0.0), 1.5),
        "not the friend, the dead or the sourceless noise"
    );
    insert_curve(&mut world, "fresh", &[[0.0, 1.0], [10.0, 0.0]]);
    let rule: MindEntry = serde_json::from_value(json!({
        "considerations": [{ "input": "threat", "curve": "fresh" }],
        "hostile": { "any": ["team.player"] }
    }))
    .unwrap();
    let mind = Mind::new("x");
    let scorer = Scorer::new(&world, holder, &mind, &rule, Vec2::ZERO).unwrap();
    let advert = Advert::new("x", "loiter");
    let read = scorer
        .score(&advert, Entity::PLACEHOLDER, None, true, Vec2::ZERO)
        .unwrap()
        .read[0]
        .unwrap();
    assert_eq!(read.raw, 1.5, "its age");
    assert!((read.curved - 0.85).abs() < 1e-6, "{}", read.curved);
}

/// The scorer's raw reading of a one-input mind for a spot.
fn raw(world: &World, holder: Entity, input: &str, spot: Vec2) -> f64 {
    raw_on(world, holder, input, Entity::PLACEHOLDER, spot)
}

/// The scorer's raw reading of a one-input mind for a spot of an advert
/// on `object`.
fn raw_on(world: &World, holder: Entity, input: &str, object: Entity, spot: Vec2) -> f64 {
    let rule: MindEntry = serde_json::from_value(json!({
        "considerations": [{ "input": input, "curve": "falloff" }],
    }))
    .unwrap();
    let mind = Mind::new("x");
    let centre = crate::motion::drive::centre_of(world, holder).unwrap();
    let scorer = Scorer::new(world, holder, &mind, &rule, centre).unwrap();
    let advert = Advert::new("x", "loiter");
    scorer
        .score(&advert, object, None, true, spot)
        .unwrap()
        .read[0]
        .unwrap()
        .raw
}

#[test]
fn flank_reads_the_angle_at_the_threat_from_the_holder() {
    let (mut world, _) = rig();
    let foe = breacher(&mut world, Vec2::ZERO);
    let mut perception = Perception::new();
    perception.remember(Some(foe), Vec2::ZERO, Sense::Seen, 0.0);
    let holder = world.spawn_with((Position(Vec2::new(100.0, 0.0)), perception));
    assert!((raw(&world, holder, "flank", Vec2::new(0.0, 100.0)) - 90.0).abs() < 1e-4);
    assert!((raw(&world, holder, "flank", Vec2::new(100.0, 100.0)) - 45.0).abs() < 1e-4);
    assert!((raw(&world, holder, "flank", Vec2::new(-50.0, 0.0)) - 180.0).abs() < 1e-4);
    assert!(raw(&world, holder, "flank", Vec2::new(300.0, 0.0)).abs() < 1e-4);
}

#[test]
fn range_reads_the_spots_distance_to_the_threat() {
    let (mut world, _) = rig();
    let foe = breacher(&mut world, Vec2::ZERO);
    let mut perception = Perception::new();
    perception.remember(Some(foe), Vec2::ZERO, Sense::Seen, 0.0);
    let holder = world.spawn_with((Position(Vec2::new(10.0, 0.0)), perception));
    assert!((raw(&world, holder, "range", Vec2::new(300.0, 400.0)) - 500.0).abs() < 1e-3);
    let blind = world.spawn_with((Position(Vec2::ZERO), Perception::new()));
    assert_eq!(
        raw(&world, blind, "range", Vec2::new(300.0, 400.0)),
        f64::INFINITY,
        "no threat: past every point"
    );
    assert_eq!(raw(&world, blind, "threat", Vec2::ZERO), f64::INFINITY);
}

#[test]
fn no_threat_gathers_no_cover_points() {
    let (mut world, _) = rig();
    walls(&mut world, &FIELD);
    trooper_mind(&mut world);
    let foe = breacher(&mut world, cell(2, 5));
    let calm = world.spawn_with((
        Position(cell(14, 5)),
        Perception::new(),
        Mind::new("trooper"),
    ));
    let alert = trooper(&mut world, cell(14, 6), foe, cell(2, 5));
    build_grid(&mut world, calm, cell(14, 5));
    let list = |holder: Entity| -> Vec<Candidate> {
        let mind = world.get::<Mind>(holder).unwrap();
        let entry = entry_of(&world, mind).unwrap();
        let centre = crate::motion::drive::centre_of(&world, holder).unwrap();
        let scorer = Scorer::new(&world, holder, mind, entry, centre).unwrap();
        let mut objects = Vec::new();
        objects_in_order(&world, &mut objects);
        let mut out = Vec::new();
        candidates(&scorer, &objects, None, &[], &mut out);
        out
    };
    assert!(list(calm).is_empty(), "no threat, no point");
    assert_eq!(list(alert).len(), 5);
}

#[test]
fn the_load_refuses_threat_inputs_without_a_curve() {
    for input in ["threat", "flank", "range"] {
        let error = serde_json::from_value::<MindEntry>(json!({
            "considerations": [{ "input": input }]
        }))
        .unwrap_err()
        .to_string();
        assert!(error.contains("takes a curve"), "{input}: {error}");
    }
    let fine = serde_json::from_value::<MindEntry>(json!({
        "considerations": [{ "input": "cover" }]
    }));
    assert!(fine.is_ok(), "`cover` reads 0 or 1");
    for (cover, says) in [
        (
            json!({ "advert": { "id": "cover", "behaviour": "take_cover" }, "max": 0 }),
            "max",
        ),
        (
            json!({ "advert": { "id": "cover", "behaviour": "take_cover" }, "radius": 0 }),
            "radius",
        ),
        (
            json!({ "advert": { "id": "", "behaviour": "take_cover" } }),
            "`id`",
        ),
        (
            json!({ "advert": { "id": "cover", "behaviour": "take_cover", "capacity": 2 } }),
            "unknown field",
        ),
    ] {
        let error = serde_json::from_value::<MindEntry>(json!({
            "considerations": [{ "input": "cover" }], "cover": cover
        }))
        .unwrap_err()
        .to_string();
        assert!(error.contains(says), "{says}: {error}");
    }
    // The load checks the template's tags and behaviour.
    let (world, _) = rig();
    let entry: MindEntry = serde_json::from_value(json!({
        "considerations": [{ "input": "cover" }],
        "cover": { "advert": { "id": "cover", "behaviour": "nowhere" } }
    }))
    .unwrap();
    let missing = crate::ai::mind::check_entry(&entry, &world).unwrap_err();
    assert_eq!(missing.id, "nowhere");
    let _ = (TagFilter::new(), Schedule::new());
}

#[test]
#[ignore = "known issue: a cover rule's max cuts the held point"]
fn a_held_cover_point_past_the_rules_max_is_scored_with_its_inertia() {
    let (mut world, mut schedule) = rig();
    // A wall down column 6 and one along row 3 from column 13 to the edge.
    walls(
        &mut world,
        &[
            "....................",
            "....................",
            "....................",
            "......#......#######",
            "......#.............",
            "......#.............",
            "......#.............",
            "......#.............",
            "....................",
            "....................",
            "....................",
            "....................",
        ],
    );
    insert_behaviour(
        &mut world,
        "take_cover",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    insert_mind(
        &mut world,
        "trooper",
        json!({ "considerations": [
            { "input": "cover", "with": { "any": ["advert.cover"] } },
            { "input": "distance", "curve": "falloff" }
        ], "hostile": { "any": ["team.player"] }, "inertia": 0.5,
        "cover": { "advert": { "id": "cover", "tags": ["advert.cover"], "behaviour": "take_cover" },
            "max": 1 } }),
    );
    // From the west the far wall alone covers: its nearest point is taken.
    let foe = breacher(&mut world, cell(1, 2));
    let holder = trooper(&mut world, cell(16, 5), foe, cell(1, 2));
    step(&mut world, &mut schedule);
    assert_eq!(reservation_of(&world, holder).unwrap().spot(), cell(7, 5));
    // The threat moves north: the point under the near wall covers too, and
    // the held one still does.
    world
        .get_mut::<Perception>(holder)
        .unwrap()
        .remember(Some(foe), cell(1, 0), Sense::Seen, 0.1);
    let spots = cover_points(&world, holder, cell(1, 0), 256.0);
    assert_eq!(
        spots.first(),
        Some(&cell(16, 4)),
        "a nearer point: {spots:?}"
    );
    assert!(
        spots.contains(&cell(7, 5)),
        "its own still covers: {spots:?}"
    );
    crate::ai::mind::rethink(&mut world, holder);
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).lost(), 0, "its point still covers it");
    // Scored, the held point leads: 0.92 and 0.5 of inertia over 0.99.
    assert_eq!(
        reservation_of(&world, holder).map(|held| held.spot()),
        Some(cell(7, 5)),
        "its held point is a candidate past `max`, its inertia read"
    );
}

#[test]
fn with_no_grid_cover_reads_the_line_through_the_adverts_object() {
    // Redo 8.4, a side view's: a 32 px crate at x 100, the threat at x 300.
    let (mut world, mut schedule) = rig();
    let foe = breacher(&mut world, Vec2::new(300.0, 0.0));
    let crate_ = world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(100.0, 0.0)),
        Collider::aabb(Vec2::splat(16.0)),
    ));
    let mut perception = Perception::new();
    perception.remember(Some(foe), Vec2::new(300.0, 0.0), Sense::Seen, 0.0);
    let holder = world.spawn_with((Position(Vec2::new(-100.0, 0.0)), perception));
    // The crate enters the spatial index.
    step(&mut world, &mut schedule);
    let cover = |spot: Vec2| raw_on(&world, holder, "cover", crate_, spot);
    assert_eq!(cover(Vec2::new(60.0, 0.0)), 1.0, "behind the crate");
    assert_eq!(cover(Vec2::new(200.0, 0.0)), 0.0, "in the open");
    assert_eq!(cover(Vec2::new(100.0, -40.0)), 0.0, "above it");
    assert_eq!(
        raw_on(
            &world,
            holder,
            "cover",
            Entity::PLACEHOLDER,
            Vec2::new(60.0, 0.0)
        ),
        0.0,
        "another object's collider covers nothing"
    );
}
