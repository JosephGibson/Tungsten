//! The `cores` scene on the headless harness (8.2's third plan): the
//! fixtures' manifest loads beside the kit, the scene's data passes every
//! kind's load check, the core cycles its ring (turning 7° a run), its fan
//! at the player and its fan away from the lure, a strike stops the player,
//! and the vault shuts its doors, runs its three waves and opens on
//! `waves_cleared`.

use std::path::PathBuf;

use example_03_fixtures::cores::{self, CoresScene};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{Config, Entity, Tag};
use tungsten::kit::{Door, LinearMotion};
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the room set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    cores::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    cores::setup(harness.world_mut());
    harness.step(1);
    harness
}

/// The scene's probe now.
fn probe(harness: &Harness) -> Value {
    ScriptHooks::read_probe(harness.world(), cores::CORES, &Value::Null).expect("the probe")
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

/// The shards named `tag` in the air, with their headings in degrees.
fn shards(harness: &Harness, tag: &str) -> Vec<(Entity, f32)> {
    harness
        .world()
        .query::<(Entity, &Tag, &LinearMotion)>()
        .filter(|(_, name, _)| name.name == tag)
        .map(|(shard, _, motion)| {
            let velocity = motion.velocity();
            (shard, velocity.y.atan2(velocity.x).to_degrees())
        })
        .collect()
}

/// Each heading's turn past `from`, in `[0, 360)`, sorted.
fn turns_past(headings: &[f32], from: f32) -> Vec<f32> {
    let mut turns: Vec<f32> = headings
        .iter()
        .map(|heading| (heading - from).rem_euclid(360.0))
        .map(|turn| if 360.0 - turn < 1e-3 { 0.0 } else { turn })
        .collect();
    turns.sort_by(f32::total_cmp);
    turns
}

/// Whether `turns` are sixteen, 22.5° apart from 0.
fn a_ring(turns: &[f32]) -> bool {
    turns.len() == 16
        && turns
            .iter()
            .enumerate()
            .all(|(i, turn)| (turn - 22.5 * i as f32).abs() < 1e-2)
}

#[test]
fn the_scene_loads_and_its_data_checks() {
    let harness = rig();
    let world = harness.world();
    let scene = world.resource::<CoresScene>().clone();
    assert_eq!(scene.doors.len(), 2, "the vault's two doors");
    assert!(world.is_alive(scene.vault) && world.is_alive(scene.core));
    let probe = probe(&harness);
    assert_eq!(probe["wave"], 0, "{probe}");
    assert_eq!(probe["locked"], false, "{probe}");
    assert_eq!(probe["doors_open"], 2, "{probe}");
    assert_eq!(probe["drones"], 0, "{probe}");
    assert_eq!(probe["pattern"], Value::Null, "{probe}");
}

#[test]
fn the_core_turns_its_ring_and_fans_at_the_player_and_from_the_lure() {
    let mut harness = rig();
    assert!(until(
        &mut harness,
        40,
        |harness| probe(harness)["runs"]["ring"] == 1
    ));
    let first = shards(&harness, "ring_shard");
    let headings: Vec<f32> = first.iter().map(|&(_, heading)| heading).collect();
    assert!(a_ring(&turns_past(&headings, 0.0)), "{headings:?}");

    // The fan at the player in the west.
    assert!(until(
        &mut harness,
        40,
        |harness| probe(harness)["runs"]["fan"] == 1
    ));
    let fan = shards(&harness, "fan_shard");
    assert_eq!(fan.len(), 5);
    assert!(
        fan.iter().all(|&(_, heading)| heading.abs() > 110.0),
        "westward: {fan:?}"
    );

    // The away fan from the lure in the south: northward.
    assert!(until(
        &mut harness,
        40,
        |harness| probe(harness)["runs"]["away"] == 1
    ));
    let away = shards(&harness, "away_shard");
    assert_eq!(away.len(), 5);
    assert!(
        away.iter()
            .all(|&(_, heading)| (heading + 90.0).abs() < 40.0),
        "northward: {away:?}"
    );

    // The next ring turned 7°.
    assert!(until(
        &mut harness,
        40,
        |harness| probe(harness)["runs"]["ring"] == 2
    ));
    let second: Vec<f32> = shards(&harness, "ring_shard")
        .into_iter()
        .filter(|(shard, _)| !first.iter().any(|(seen, _)| seen == shard))
        .map(|(_, heading)| heading)
        .collect();
    assert!(a_ring(&turns_past(&second, 7.0)), "{second:?}");
}

#[test]
fn a_strike_stops_the_player() {
    let mut harness = rig();
    assert!(
        until(&mut harness, 300, |harness| probe(harness)["hits"].as_u64()
            >= Some(1)),
        "a shard reaches the player: {}",
        probe(&harness)
    );
    assert!(
        until(&mut harness, 3, |harness| probe(harness)["stopped"] == true),
        "stopped: {}",
        probe(&harness)
    );
}

#[test]
fn the_vault_shuts_runs_three_waves_and_opens() {
    let mut harness = rig();
    let scene = harness.world().resource::<CoresScene>().clone();
    ScriptHooks::call_action(
        harness.world_mut(),
        "place",
        &json!({ "tag": cores::PLAYER_TAG, "at": [948, 348] }),
    )
    .expect("the player placed in the vault");
    assert!(
        until(&mut harness, 10, |harness| {
            let probe = probe(harness);
            probe["locked"] == true && probe["doors_open"] == 0 && probe["wave"] == 1
        }),
        "locked in, the first wave: {}",
        probe(&harness)
    );
    let mut waves = vec![1];
    for _ in 0..600 {
        let now = probe(&harness);
        if now["cleared"] == true {
            break;
        }
        let wave = now["wave"].as_u64().unwrap();
        if waves.last() != Some(&wave) {
            waves.push(wave);
        }
        if now["drones"].as_u64() > Some(0) {
            assert_eq!(now["doors_open"], 0, "shut while drones live: {now}");
            harness.tap_action(cores::KILL);
        } else {
            harness.step(1);
        }
    }
    let end = probe(&harness);
    assert_eq!(waves, [1, 2, 3], "{end}");
    assert_eq!(end["cleared"], true, "{end}");
    assert_eq!(end["wave"], 3, "{end}");
    harness.step(2);
    let end = probe(&harness);
    assert_eq!(end["locked"], false, "{end}");
    assert_eq!(end["doors_open"], 2, "{end}");
    assert!(
        scene
            .doors
            .iter()
            .all(|&door| harness.world().get::<Door>(door).unwrap().is_open())
    );
    assert!(!harness.world().is_alive(scene.vault), "its zone gone");
}
