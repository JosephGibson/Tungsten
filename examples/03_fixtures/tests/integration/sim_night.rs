//! The `sim_night` scene on the headless harness (redo 8.9): the fixtures'
//! manifest loads beside the kit and the sim, the scene's data passes every
//! kind's load check, and §10.4's night runs: frames at 6× to 22:00, the
//! night started, a skip to Pell's wake at 05:54.

use std::path::PathBuf;

use example_03_fixtures::sim_night::{self, NIGHT, NightScene, START};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{AmbientLight, Config, DataRegistry};
use tungsten::kit::Tags;
use tungsten::kit::sim::{Calendar, SimClock, SimState, Space, space_of};
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the room set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    sim_night::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit and the sim");
    sim_night::setup(harness.world_mut());
    harness
}

fn scene(harness: &Harness) -> NightScene {
    *harness.world().resource::<NightScene>()
}

fn now(harness: &Harness) -> u64 {
    harness.world().resource::<SimClock>().now()
}

#[test]
fn the_sim_night_scene_loads_and_its_data_checks() {
    let mut harness = rig();
    let data = harness.world().resource::<DataRegistry>();
    assert!(data.get::<Calendar>("night").is_some());
    assert!(data.ids("stats").any(|id| id == "night"));
    harness.step(2);
    let scene = scene(&harness);
    let world = harness.world();
    assert!(world.has::<Space>(scene.shack));
    assert_eq!(
        space_of(world, scene.pell),
        Some(scene.shack),
        "Pell in the shack"
    );
    assert_eq!(space_of(world, scene.stove), Some(scene.shack));
    assert!(world.has::<SimState>(scene.stove));
    assert!(world.get::<SimState>(scene.pell).unwrap().started());
    // At 21:50, lit by day.
    assert!(now(&harness) >= START && now(&harness) < START + 60_000);
    assert_eq!(
        harness
            .world()
            .get_resource::<AmbientLight>()
            .map(|light| light.0.to_array()),
        Some([1.0, 1.0, 1.0])
    );
}

#[test]
fn the_night_skips_to_pells_wake_at_05_54() {
    let mut harness = rig();
    ScriptHooks::call_action(harness.world_mut(), "sim_speed", &json!({ "speed": 6 })).unwrap();
    while now(&harness) < NIGHT {
        harness.step(1);
    }
    assert!(now(&harness) - NIGHT < 6_000, "at 22:00");
    assert_eq!(
        harness
            .world()
            .get_resource::<AmbientLight>()
            .map(|light| light.0.to_array()),
        Some([0.32, 0.34, 0.5]),
        "dimmed at 22:00"
    );
    assert!(scene(&harness).slept, "the night started at 22:00");
    ScriptHooks::call_action(
        harness.world_mut(),
        "sim_skip",
        &json!({ "until": 30 * 3_600_000_u64, "watch": [sim_night::PELL] }),
    )
    .unwrap();
    let time = ScriptHooks::read_probe(harness.world(), "sim_time", &Value::Null).unwrap();
    let minutes = (time["now"].as_u64().unwrap() + 30_000) / 60_000;
    assert_eq!((minutes / 60, minutes % 60), (24 + 5, 54), "{time}");
    let value = |stat: &str| {
        ScriptHooks::read_probe(
            harness.world(),
            "sim_value",
            &json!({ "entity": sim_night::PELL, "stat": stat }),
        )
        .unwrap()
        .as_f64()
        .unwrap()
    };
    assert_eq!((value("body") * 100.0).round() / 100.0, 35.90);
    assert_eq!((value("food") * 1000.0).round() / 1000.0, 0.337);
    assert!(value("rest") >= 1.0 - 1e-9);
    let tags = harness.world().get::<Tags>(scene(&harness).pell).unwrap();
    assert!(tags.has("rested") && tags.has("cold.chilled") && tags.has("status.asleep"));
    assert!(
        harness
            .world()
            .get::<Tags>(scene(&harness).stove)
            .unwrap()
            .has("fire.out")
    );
    let skip = ScriptHooks::read_probe(harness.world(), "explain_skip", &Value::Null).unwrap();
    assert!(skip.is_string(), "{skip}");
    let rate = ScriptHooks::read_probe(
        harness.world(),
        "explain_rate",
        &json!({ "entity": sim_night::PELL, "stat": "body" }),
    )
    .unwrap();
    assert!(
        rate.as_str().unwrap().contains("approach body_target"),
        "{rate}"
    );
}
