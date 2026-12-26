//! Blight on the ground (SX29, SX30): a status a town cell carries, drawn
//! as its tile and tainting who stands on it, and the picture the game
//! keeps to the district's discord, off the lamps while the engine sings.

use std::collections::BTreeSet;

use example_04_sexton::features::blight;
use example_04_sexton::features::hud::systems::source_word;
use example_04_sexton::features::parish;
use example_04_sexton::features::town::TOWN;
use example_04_sexton::save;
use example_04_sexton::shell::{Difficulty, RunStart};
use tungsten::core::physics::teleport;
use tungsten::core::{Entity, TilemapRegistry, Transform, Vec2};
use tungsten::kit::sim::explain_rate;
use tungsten::kit::{Effects, Tags, TileCell, TileStatuses, apply_tile_status, end_tile_status};
use tungsten::testing::UiHarness;

use super::{
    bystander_at, district, harness, player_entity, set_value, skip_hours, start, start_with,
    step_until, unpost,
};

/// The town's ground cell at `col` and `row`, as a status is kept by it.
fn cell(col: u32, row: u32) -> TileCell<'static> {
    TileCell {
        map: TOWN,
        origin: Vec2::ZERO,
        layer: 0,
        col,
        row,
    }
}

/// The sprite the town's ground shows at `col` and `row`.
fn drawn(harness: &UiHarness, col: u32, row: u32) -> String {
    let maps = harness.world().resource::<TilemapRegistry>();
    let map = maps.get(TOWN).expect("the town's map");
    let tile = map.tile_at(0, col, row).expect("a ground cell");
    map.tileset[tile as usize].clone()
}

/// Whether `holder` carries the effect `id`.
fn carries(harness: &UiHarness, holder: Entity, id: &str) -> bool {
    let effects = harness.world().get::<Effects>(holder);
    effects.is_some_and(|effects| {
        let mut instances = effects.instances();
        instances.any(|instance| instance.effect().id() == Some(id))
    })
}

/// Whether the town's cell carries blight.
fn blighted(harness: &UiHarness, col: u32, row: u32) -> bool {
    let statuses = harness.world().resource::<TileStatuses>();
    statuses.carries(cell(col, row), "blight")
}

#[test]
fn a_blighted_cell_is_drawn_and_taints_who_stands_there() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    // A cell of the square, the Sexton on it and a body two cells off.
    let (col, row) = (19, 17);
    let centre = Vec2::new(19.5, 17.5) * 32.0;
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, centre);
    let off = bystander_at(&mut harness, centre + Vec2::new(64.0, 0.0));
    harness.step(2);
    assert_eq!(drawn(&harness, col, row), "town_ground");
    assert!(!blighted(&harness, col, row));

    // The status on the cell writes its tile.
    assert!(apply_tile_status(
        harness.world_mut(),
        cell(col, row),
        "blight",
        1.0
    ));
    harness.step(2);
    assert!(blighted(&harness, col, row));
    assert_eq!(drawn(&harness, col, row), "town_blight");

    // Within two game seconds he is tainted, and his corruption's rate
    // names it; the body off it is not.
    let frames = step_until(&mut harness, 120, "the taint", |harness| {
        carries(harness, sexton, "tainted")
    });
    println!("tainted after {frames} frames");
    harness.step(2);
    let record = explain_rate(harness.world(), sexton, "corruption").expect("its rate");
    let input = record.inputs.first().expect("its rate");
    let effect = input
        .lines
        .iter()
        .find(|line| line.source.starts_with("effect#"));
    let source = &effect.expect("the taint's line").source;
    let words = &parish::data(harness.world()).expect("the parish").hud;
    let word = source_word(harness.world(), sexton, &input.stat, source, words);
    assert_eq!(word, "the blight underfoot");
    assert!(!carries(&harness, off, "tainted"));

    // Its end writes the ground back.
    assert!(end_tile_status(
        harness.world_mut(),
        cell(col, row),
        "blight"
    ));
    harness.step(2);
    assert!(!blighted(&harness, col, row));
    assert_eq!(drawn(&harness, col, row), "town_ground");
}

/// The town's cells that carry blight, and whether each is drawn so and
/// every other ground cell plain.
fn picture(harness: &UiHarness) -> BTreeSet<(u32, u32)> {
    let cells = blight::cells(harness.world());
    for row in 0..48 {
        for col in 0..48 {
            let wants = ["town_ground", "town_blight"][usize::from(cells.contains(&(col, row)))];
            assert_eq!(drawn(harness, col, row), wants, "the cell ({col}, {row})");
        }
    }
    cells
}

/// How many of `cells` lie within a lamp's 160 px.
fn lit(harness: &UiHarness, cells: &BTreeSet<(u32, u32)>) -> usize {
    let lamps: Vec<Vec2> = harness
        .world()
        .query::<(&Tags, &Transform)>()
        .filter(|(tags, _)| tags.has("lamp"))
        .map(|(_, at)| at.position)
        .collect();
    assert_eq!(lamps.len(), 6);
    let near = |&&(col, row): &&(u32, u32)| {
        let centre = (Vec2::new(col as f32, row as f32) + 0.5) * 32.0;
        lamps.iter().any(|lamp| lamp.distance(centre) < 160.0)
    };
    cells.iter().filter(near).count()
}

/// A run whose district stands at a discord of 0.5 with the engine fed
/// and no stoker to feed it more, an hour passed and a step taken, so the
/// picture is painted.
fn darkened() -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    assert!(picture(&harness).is_empty(), "none at a discord of 0.1");
    unpost(&mut harness, "stoker");
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(&mut harness, engine, "tallow", 10.0);
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.5);
    skip_hours(&mut harness, 1.0);
    harness.step(2);
    harness
}

#[test]
fn the_picture_follows_the_district_and_the_lamps_hold_their_circles() {
    // At 0.5 with the engine singing: 42 cells, none in a lamp's circle.
    let mut harness = darkened();
    assert!(!parish::silent(harness.world()));
    let singing = picture(&harness);
    assert!(singing.len().abs_diff(42) <= 2, "{} cells", singing.len());
    assert_eq!(lit(&harness, &singing), 0);
    // A second run on the seed carries the same cells.
    assert_eq!(picture(&darkened()), singing);

    // A save and a continue bring the picture back, drawn.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    harness.step(2);
    assert_eq!(picture(&harness), singing);

    // The engine silenced: the next pass lets some into the circles, and
    // clears none.
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(&mut harness, engine, "tallow", 0.0);
    harness.step(3);
    assert!(parish::silent(harness.world()));
    let silent = picture(&harness);
    assert!(silent.is_superset(&singing));
    let inside = lit(&harness, &silent);
    println!("{inside} of {} cells inside a lamp's circle", silent.len());
    assert!(inside > 0);

    // The district back at 0.1: none.
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.1);
    skip_hours(&mut harness, 1.0);
    harness.step(2);
    assert!(picture(&harness).is_empty());
}

#[test]
fn a_second_run_starts_clean() {
    let mut harness = darkened();
    assert!(!picture(&harness).is_empty());
    // A New Game, straight from the run left blighted.
    let fresh = RunStart {
        difficulty: Difficulty::Normal,
        save: None,
    };
    start_with(&mut harness, fresh);
    harness.step(1);
    let statuses = harness.world().resource::<TileStatuses>();
    assert_eq!(statuses.iter().count(), 0, "no cell carries a status");
    assert!(picture(&harness).is_empty());
}
