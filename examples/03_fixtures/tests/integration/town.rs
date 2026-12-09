//! The `town` scene on the headless harness (redo 8.9's §2.13): the
//! fixtures' manifest loads beside the kit and the sim and the scene's data
//! passes every kind's load check; the view's band gains its bodies at most
//! 32 a step and a jump trades them both ways at that cap; N skips the day
//! to 22:00, then the night's 8 hours, keeping the town and its rows; and V
//! loads the village, its rows generated, unloads it, and after the night
//! loads it again, its members caught up and fed from the granary.
//! `town_iso` (redo 8.13's §2.15) runs the same town through the isometric
//! view: its ground drawn in floor tiles, its band read on the ground, its
//! arrows panning the screen and its label where `town` draws it.

use std::path::PathBuf;

use example_03_fixtures::town::{self, HOUR, NIGHT_FROM, NIGHT_HOURS, TownSize, Townsfolk};
use glam::Vec2;
use serde_json::{Value, json};
use tungsten::core::physics::{Position, RigidBody};
use tungsten::core::script::ScriptHooks;
use tungsten::core::{CameraState, Config, Orientation, World};
use tungsten::kit::sim::SimClock;
use tungsten::testing::Harness;
use tungsten::{App, WindowSize};

/// A town of 1,200 characters on the least area, three bands' worth: about
/// 200 stand in the near band of a 1280 × 720 view, so the tiers' first
/// steps and a jump swap at their cap.
const DENSE: TownSize = TownSize {
    characters: 1_200,
    objects: 600,
    spaces: 24,
    rows: 2_000,
    village: 16,
    seed: 1,
};

/// `AiDetail`'s defaults: near within 160 px of the view, kept to 224 px;
/// and the slack for a character's walk and its centre's tier.
const NEAR: f32 = 160.0;
const KEPT: f32 = 224.0;
const SLACK: f32 = 8.0;

/// The scene on the harness at `size`: configured as `run` does, the
/// fixtures' manifest loaded and both manifests' sprite sizes noted, so
/// centres read as a window's do, the town set up.
fn rig(size: TownSize) -> Harness {
    rig_with(size, town::setup_with, false)
}

/// [`rig`]'s harness with `town_iso`'s setup, both manifests' sprites
/// registered so its frames draw headless.
fn rig_iso(size: TownSize) -> Harness {
    rig_with(size, town::setup_iso_with, true)
}

/// The harness at `size`, set up by `setup`; with `drawn`, both
/// manifests' sprites registered.
fn rig_with(size: TownSize, setup: fn(&mut World, TownSize), drawn: bool) -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    town::configure(&mut app);
    let mut harness = Harness::new(app);
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/manifest.json");
    harness
        .load_manifest(&local)
        .expect("the fixtures' manifest loads beside the kit and the sim");
    harness
        .note_sprite_sizes(&root)
        .expect("the root's sprites");
    harness
        .note_sprite_sizes(&local)
        .expect("the fixtures' sprites");
    if drawn {
        for manifest in [&root, &local] {
            harness
                .register_sprites(manifest)
                .expect("the manifest's sprites register");
        }
    }
    setup(harness.world_mut(), size);
    harness
}

/// The scene's probe now.
fn probe(harness: &Harness) -> Value {
    ScriptHooks::read_probe(harness.world(), town::TOWN, &Value::Null).expect("the probe")
}

/// The view's rect in its own space: the camera's world rect.
fn shown(harness: &Harness) -> (Vec2, Vec2) {
    let world = harness.world();
    let size = world.resource::<WindowSize>();
    world
        .resource::<CameraState>()
        .unshaken()
        .visible_world_aabb(size.width as f32, size.height as f32)
}

/// The view's rect on the ground, as the tiers read it: [`shown`]'s rect
/// through the World's orientation.
fn view(harness: &Harness) -> (Vec2, Vec2) {
    let (min, max) = shown(harness);
    Orientation::of(harness.world()).ground_rect(min, max)
}

/// Whether every town character inside the view's band, short of the
/// slack, holds its body and none past the kept distance does.
fn bands_hold(harness: &Harness) -> Result<(), String> {
    let (min, max) = view(harness);
    let outside = |at: Vec2| {
        let gap = (min - at).max(at - max).max(Vec2::ZERO);
        gap.length()
    };
    for (_, position, body) in harness
        .world()
        .query::<(&Townsfolk, &Position, Option<&RigidBody>)>()
    {
        let gap = outside(position.0);
        if body.is_some() && gap > KEPT + SLACK {
            return Err(format!("a body {gap} px off the view"));
        }
        if body.is_none() && gap < NEAR - SLACK {
            return Err(format!("no body {gap} px off the view"));
        }
    }
    Ok(())
}

#[test]
fn the_view_gains_its_bodies_at_most_32_a_step_and_a_jump_trades_them() {
    let mut harness = rig(DENSE);
    harness.step(12);
    let start = probe(&harness);
    assert_eq!(start["town"], 1_200, "{start}");
    assert_eq!(start["rows"], 2_000, "{start}");
    // The band holds more than a step's swaps: the first steps take 32
    // each, the nearest first, until it is whole.
    assert_eq!(start["swaps"]["most_gained"], 32, "{start}");
    assert_eq!(start["swaps"]["lost"], 0, "{start}");
    let near = start["near"].as_u64().expect("near");
    assert!(near > 96, "three steps' worth at the least: {start}");
    assert_eq!(start["swaps"]["gained"], near, "{start}");
    bands_hold(&harness).unwrap_or_else(|e| panic!("{e}: {start}"));

    harness.tap_action(town::JUMP);
    harness.step(12);
    let jumped = probe(&harness);
    assert_eq!(jumped["jumps"], 1, "{jumped}");
    assert_eq!(jumped["swaps"]["most_gained"], 32, "{jumped}");
    assert_eq!(jumped["swaps"]["most_lost"], 32, "{jumped}");
    let swaps = &jumped["swaps"];
    assert_eq!(
        swaps["gained"]
            .as_u64()
            .zip(swaps["lost"].as_u64())
            .map(|(gained, lost)| gained - lost),
        jumped["near"].as_u64(),
        "{jumped}"
    );
    assert!(
        swaps["most_near"].as_u64() < Some(400),
        "the most near a step left: {jumped}"
    );
    bands_hold(&harness).unwrap_or_else(|e| panic!("{e}: {jumped}"));
}

#[test]
fn the_night_skips_eight_hours_from_22_and_keeps_the_town() {
    let mut harness = rig(TownSize::MIN);
    harness.step(2);
    assert_eq!(probe(&harness)["night"], Value::Null);
    harness.tap_action(town::NIGHT);
    let probe = probe(&harness);
    let night = &probe["night"];
    assert_eq!(night["skips"], 1, "{probe}");
    let from = night["from"].as_u64().expect("from");
    assert_eq!(from % (24 * HOUR), NIGHT_FROM * HOUR, "from 22:00: {probe}");
    assert_eq!(night["reached"], from + NIGHT_HOURS * HOUR, "{probe}");
    assert_eq!(night["hours"], 8.0, "{probe}");
    assert_eq!(
        [&night["characters"], &night["rows"]],
        [&json!(120), &json!(2_000)],
        "the town and its rows kept: {probe}"
    );
    let now = harness.world().resource::<SimClock>().now();
    assert!(now >= from + NIGHT_HOURS * HOUR, "{now}: {probe}");
}

#[test]
fn the_village_loads_its_rows_and_catches_up_after_a_night_away() {
    let mut harness = rig(TownSize::MIN);
    harness.step(2);
    harness.tap_action(town::VISIT);
    let first = probe(&harness);
    assert_eq!(
        first["village"],
        json!({ "loaded": true, "loads": 1, "promoted": 16, "drawn": 0.0, "away_hours": null,
                "ms": first["village"]["ms"] }),
        "the first load generates the rows: {first}"
    );
    assert_eq!(
        first["characters"], 136,
        "the town's and the village's: {first}"
    );

    harness.tap_action(town::VISIT);
    let left = probe(&harness);
    assert_eq!(left["village"]["loaded"], false, "{left}");
    assert_eq!(left["characters"], 120, "{left}");
    assert_eq!(
        left["rows"], 2_016,
        "the village's rows in the table: {left}"
    );

    harness.tap_action(town::NIGHT);
    harness.tap_action(town::VISIT);
    let back = probe(&harness);
    let village = &back["village"];
    assert_eq!(village["loaded"], true, "{back}");
    assert_eq!(village["loads"], 2, "{back}");
    assert_eq!(village["promoted"], 16, "{back}");
    let away = village["away_hours"].as_f64().expect("away");
    assert!((19.9..20.1).contains(&away), "10:00 to 06:00: {back}");
    // Two meals in the day away, 12:00's and 19:00's, a meal each.
    assert_eq!(village["drawn"], 32.0, "{back}");
    assert_eq!(back["characters"], 136, "{back}");
}

#[test]
fn a_night_with_the_village_loaded_keeps_the_town_on_its_area() {
    let mut harness = rig(TownSize::MIN);
    harness.step(2);
    harness.tap_action(town::VISIT);
    harness.tap_action(town::NIGHT);
    let probe = probe(&harness);
    assert_eq!(probe["night"]["skips"], 1, "{probe}");
    assert_eq!(probe["village"]["loaded"], true, "{probe}");
    let area = TownSize::MIN.area();
    let strays: Vec<Vec2> = harness
        .world()
        .query::<(&Townsfolk, &Position)>()
        .map(|(_, position)| position.0)
        .filter(|at| !(at.cmpge(Vec2::splat(-SLACK)).all() && at.cmple(area + SLACK).all()))
        .collect();
    assert!(
        strays.is_empty(),
        "{} of 120 off the area, the first at {:?}: {probe}",
        strays.len(),
        strays.first()
    );
}

#[test]
fn town_iso_runs_the_town_through_the_view() {
    let mut harness = rig_iso(DENSE);
    harness.step(12);
    assert_eq!(Orientation::of(harness.world()), Orientation::Isometric);
    let start = probe(&harness);
    assert_eq!(start["town"], 1_200, "{start}");
    // The view's point stays on the ground, as `town`'s, and the camera
    // centres where the view draws it.
    let middle = DENSE.area() * 0.5;
    assert_eq!(
        start["view"],
        json!([middle.x.round(), middle.y.round()]),
        "{start}"
    );
    let (min, max) = shown(&harness);
    let centre = (min + max) * 0.5;
    let drawn = Orientation::Isometric.to_view(middle);
    assert!(centre.distance(drawn) < 0.5, "{centre} against {drawn}");
    // The ground: the `iso` floors' 64 × 32 diamonds, culled to the view.
    // Its open ground covers the screen, a diamond's 1,024 px² each at the
    // least; at the most both layers draw each diamond that meets it.
    let screen = {
        let size = harness.world().resource::<WindowSize>();
        Vec2::new(size.width as f32, size.height as f32)
    };
    let diamond = 64.0 * 32.0 / 2.0;
    let least = (screen.x * screen.y / diamond) as usize;
    let most = (2.0 * (screen.x + 128.0) * (screen.y + 64.0) / diamond) as usize;
    let tiles = harness
        .draw()
        .expect("a frame")
        .sprites
        .iter()
        .flat_map(|batch| &batch.instances)
        .filter(|instance| instance.size == [64.0, 32.0])
        .count();
    assert!(
        (least..=most).contains(&tiles),
        "{tiles} floor tiles, {least} to {most}"
    );
    // The tiers read the view's rect on the ground: the band gains its
    // bodies 32 a step and holds them.
    assert_eq!(start["swaps"]["most_gained"], 32, "{start}");
    assert!(start["near"].as_u64() > Some(96), "{start}");
    bands_hold(&harness).unwrap_or_else(|e| panic!("{e}: {start}"));

    // The arrows pan the screen: right moves the view right on it, and its
    // ground point right and up the ground's diagonal.
    harness.press_action("move_right");
    harness.step(30);
    harness.release_action("move_right");
    let (min, max) = shown(&harness);
    let moved = (min + max) * 0.5 - centre;
    assert!(moved.x > 100.0 && moved.y.abs() < 0.5, "moved {moved}");
    let panned = probe(&harness);
    let ground = Vec2::new(
        panned["view"][0].as_f64().expect("x") as f32,
        panned["view"][1].as_f64().expect("y") as f32,
    ) - middle;
    assert!(
        ground.x > 50.0 && (ground.x + ground.y).abs() < 2.0,
        "{ground}: {panned}"
    );
    harness.step(12);
    bands_hold(&harness).unwrap_or_else(|e| panic!("{e}: {panned}"));
}

#[test]
fn town_iso_draws_its_label_where_town_does() {
    let mut flat = rig(TownSize::MIN);
    let mut iso = rig_iso(TownSize::MIN);
    flat.step(2);
    iso.step(2);
    let lines = |harness: &Harness| -> Vec<[f32; 2]> {
        let draw = harness.draw().expect("a frame");
        draw.world_labels.iter().map(|run| run.position).collect()
    };
    let (flat_lines, iso_lines) = (lines(&flat), lines(&iso));
    assert!(!flat_lines.is_empty(), "town draws its label");
    // Its anchor is the ground point the view draws at its top-left corner,
    // so each line lands on `town`'s pixel.
    assert_eq!(iso_lines.len(), flat_lines.len(), "{iso_lines:?}");
    for (iso_at, flat_at) in iso_lines.iter().zip(&flat_lines) {
        let off = Vec2::from(*iso_at).distance(Vec2::from(*flat_at));
        assert!(off < 0.01, "{iso_at:?} against {flat_at:?}");
    }
}
