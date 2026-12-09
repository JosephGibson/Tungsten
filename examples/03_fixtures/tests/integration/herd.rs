//! The `herd` scene on the headless harness (8.14's first plan): the
//! fixtures' manifest loads beside the kit, the scene's data passes every
//! kind's load check, the player walks the pack at the herd until the
//! wolves hold the ring's six slots and the herd has fled through the gate,
//! and a run with its maps on the workers equals the serial one bit for
//! bit.

use std::path::PathBuf;

use example_03_fixtures::herd::{self, HerdScene};
use serde_json::Value;
use tungsten::App;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{Config, Position, SystemWorkers, TilemapInstance};
use tungsten::kit::{Influence, Pattern, Surround};
use tungsten::testing::Harness;

/// The frames the herd grazes before the drive.
const GRAZE: u32 = 150;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the meadow and its creatures set up, with `workers` in
/// its World when given.
fn rig(workers: Option<SystemWorkers>) -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    herd::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    if let Some(workers) = workers {
        harness.world_mut().insert_resource(workers);
    }
    herd::setup(harness.world_mut());
    harness
}

fn scene(harness: &Harness) -> HerdScene {
    harness.world().resource::<HerdScene>().clone()
}

/// The scene's probe now.
fn probe(harness: &Harness) -> Value {
    ScriptHooks::read_probe(harness.world(), herd::HERD, &Value::Null).expect("the probe")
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

#[test]
fn the_scene_loads_and_its_data_checks() {
    let mut harness = rig(None);
    harness.step(1);
    let world = harness.world();
    assert_eq!(
        world.query::<&Pattern>().count(),
        30,
        "24 grazers, 6 wolves"
    );
    assert_eq!(world.query::<&Surround>().count(), 1, "the player's ring");
    assert_eq!(world.query::<&TilemapInstance>().count(), 1, "the meadow");
    assert_eq!(world.resource::<Influence>().len(), 1, "the `wolves` layer");
    let probe = probe(&harness);
    assert_eq!(probe["past"], 0, "{probe}");
    assert!(probe["spread"].as_f64().unwrap() < 120.0, "{probe}");
}

#[test]
fn the_pack_takes_six_slots_and_the_herd_crosses_the_fence() {
    let mut harness = rig(None);
    harness.step(GRAZE);
    let grazing = probe(&harness);
    assert!(
        grazing["spread"].as_f64().unwrap() < 120.0,
        "the herd together: {grazing}"
    );
    assert_eq!(
        grazing["held"], 6,
        "the ring held from the start: {grazing}"
    );
    assert_eq!(grazing["past"], 0, "{grazing}");
    harness.press_action(herd::DRIVE);
    let crossed = until(&mut harness, 1_500, |harness| {
        probe(harness)["past"].as_u64().unwrap() >= 12
    });
    let frame = harness.frame();
    assert!(crossed, "half the herd past the fence: {}", probe(&harness));
    harness.release_action(herd::DRIVE);
    harness.step(60);
    let standing = probe(&harness);
    println!("grazing {grazing}; 12 past by frame {frame}; standing {standing}");
    assert_eq!(
        standing["held"], 6,
        "the ring held about the player: {standing}"
    );
}

/// Each creature's position, bit for bit, in spawn order.
fn positions(harness: &Harness) -> Vec<[u32; 2]> {
    let scene = scene(harness);
    scene
        .grazers
        .iter()
        .chain(&scene.wolves)
        .chain([&scene.player])
        .map(|&entity| {
            let at = harness
                .world()
                .get::<Position>(entity)
                .expect("a position")
                .0;
            [at.x.to_bits(), at.y.to_bits()]
        })
        .collect()
}

#[test]
fn a_run_on_the_workers_equals_the_serial_one() {
    let mut serial = rig(None);
    let mut forked = rig(Some(SystemWorkers::forced(4, 1)));
    let start = herd::spread_of(serial.world(), &scene(&serial).grazers).0;
    for harness in [&mut serial, &mut forked] {
        harness.step(GRAZE);
        harness.press_action(herd::DRIVE);
        harness.step(600 - GRAZE);
    }
    assert_eq!(positions(&serial), positions(&forked));
    let moved = herd::spread_of(serial.world(), &scene(&serial).grazers)
        .0
        .distance(start);
    assert!(moved > 100.0, "the herd moved {moved} px");
}
