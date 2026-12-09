//! The `range` scene on the headless harness (8.2's third plan): the
//! fixtures' manifest loads beside the kit, the scene's data passes every
//! kind's load check, the carbine's burst lands three rounds on the dummy it
//! aims at and stops it, its reload refills the magazine, and the wand's
//! embers chain through nine of the pack, all twelve with the band.

use std::path::PathBuf;

use example_03_fixtures::range::{self, RangeScene};
use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{CameraState, Config};
use tungsten::kit::Hurtbox;
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the field set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    range::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    range::setup(harness.world_mut());
    harness.step(2);
    harness
}

/// The scene's probe now.
fn probe(harness: &Harness) -> Value {
    ScriptHooks::read_probe(harness.world(), range::RANGE, &Value::Null).expect("the probe")
}

/// Steps until `done` holds, at most `frames` frames.
fn until(harness: &mut Harness, frames: u32, mut done: impl FnMut(&Harness) -> bool) -> bool {
    for _ in 0..frames {
        if done(harness) {
            return true;
        }
        harness.step(1);
    }
    done(harness)
}

/// The cursor on the world point `at`, through the camera's view.
fn aim(harness: &mut Harness, at: Vec2) {
    let screen = harness
        .world()
        .resource::<CameraState>()
        .world_to_screen(at);
    harness.set_cursor(screen.x, screen.y);
}

#[test]
fn the_scene_loads_and_its_data_checks() {
    let harness = rig();
    let world = harness.world();
    let scene = world.resource::<RangeScene>().clone();
    assert_eq!(scene.lane.len(), 5, "the lane's dummies");
    assert_eq!(scene.pack.len(), 12, "the pack's brutes");
    assert_eq!(world.query::<&Hurtbox>().count(), 17, "the targets");
    let probe = probe(&harness);
    assert_eq!(probe["weapon"], range::WEAPONS[0].0, "{probe}");
    assert_eq!(probe["magazine"], 24, "{probe}");
    assert_eq!(probe["strikes"], 0, "{probe}");
    assert_eq!(probe["rounds"], 0, "{probe}");
    assert_eq!(probe["band"], false, "{probe}");
}

#[test]
fn the_carbine_bursts_three_and_reloads() {
    let mut harness = rig();
    aim(&mut harness, Vec2::from(range::LANE[2]));
    harness.press_action(range::FIRE);
    harness.step(2);
    harness.release_action(range::FIRE);
    let mut stopped = false;
    assert!(
        until(&mut harness, 90, |harness| {
            let probe = probe(harness);
            stopped |= probe["stopped"].as_u64() > Some(0);
            probe["strikes"] == 3 && probe["rounds"] == 0
        }),
        "a burst's three strikes: {}",
        probe(&harness)
    );
    assert!(stopped, "a struck dummy stopped");
    let after = probe(&harness);
    assert_eq!(after["struck"], 1, "the one aimed at: {after}");
    assert_eq!(after["magazine"], 21, "a charge a round: {after}");

    harness.tap_action(range::RELOAD);
    assert_eq!(probe(&harness)["magazine"], 0, "reloading");
    assert!(
        until(&mut harness, 120, |harness| probe(harness)["magazine"]
            == 24),
        "the magazine refilled: {}",
        probe(&harness)
    );
}

#[test]
fn the_wand_lands_nine_then_twelve_with_the_band() {
    let mut harness = rig();
    ScriptHooks::call_action(
        harness.world_mut(),
        "place",
        &json!({ "tag": range::PLAYER_TAG, "at": range::WAND_AT }),
    )
    .expect("the player placed");
    range::pick(harness.world_mut(), 4);
    harness.step(2);
    assert_eq!(probe(&harness)["weapon"], range::WAND);
    harness.tap_action(range::FIRE);
    assert!(
        until(&mut harness, 120, |harness| {
            let probe = probe(harness);
            probe["strikes"] == 9 && probe["rounds"] == 0
        }),
        "three embers chaining twice: {}",
        probe(&harness)
    );
    assert_eq!(probe(&harness)["struck"], 9, "nine of the pack, each once");

    range::toggle_band(harness.world_mut());
    assert_eq!(probe(&harness)["band"], true);
    harness.tap_action(range::FIRE);
    assert!(
        until(&mut harness, 120, |harness| {
            let probe = probe(harness);
            probe["strikes"] == 12 && probe["rounds"] == 0
        }),
        "the band's third chain: {}",
        probe(&harness)
    );
    assert_eq!(probe(&harness)["struck"], 12, "the whole pack, each once");
}
