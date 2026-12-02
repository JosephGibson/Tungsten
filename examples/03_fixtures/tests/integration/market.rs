//! The `market` scene on the headless harness (8.14's second plan): the
//! fixtures' manifest loads beside the kit, the scene's data passes every
//! kind's load check, villagers meet in pairs and part, the player's take
//! from the stall turns the merchant against it and brings the guard, and
//! a run on the workers equals the serial one bit for bit.

use std::path::PathBuf;

use example_03_fixtures::market::{self, MarketScene, MarketTally};
use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{Config, Entity, Position, PrevPosition, SystemWorkers, TilemapInstance};
use tungsten::kit::{Barks, Interactable, Meeting, Mind, Relations, SmartObject, meeting_of};
use tungsten::testing::Harness;

/// The frames the market runs before the theft in the workers' run.
const BEFORE: u32 = 120;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the square and its people set up, with `workers` in
/// its World when given.
fn rig(workers: Option<SystemWorkers>) -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    market::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    if let Some(workers) = workers {
        harness.world_mut().insert_resource(workers);
    }
    market::setup(harness.world_mut());
    harness
}

fn scene(harness: &Harness) -> MarketScene {
    harness.world().resource::<MarketScene>().clone()
}

/// The scene's probe now.
fn probe(harness: &Harness) -> Value {
    ScriptHooks::read_probe(harness.world(), market::MARKET, &Value::Null).expect("the probe")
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

/// Puts the player's centre at `centre`, as a walk there would.
fn place_player(harness: &mut Harness, centre: Vec2) {
    let player = scene(harness).player;
    let at = centre - Vec2::splat(12.0);
    let world = harness.world_mut();
    world.get_mut::<Position>(player).expect("a position").0 = at;
    if let Some(prev) = world.get_mut::<PrevPosition>(player) {
        prev.0 = at;
    }
}

/// The started meetings among `villagers`, host then user, each once.
fn started(harness: &Harness, villagers: &[Entity]) -> Vec<(Entity, Entity)> {
    let mut pairs: Vec<(Entity, Entity)> = villagers
        .iter()
        .filter_map(|&villager| meeting_of(harness.world(), villager))
        .filter(Meeting::started)
        .map(|meeting| (meeting.host(), meeting.user()))
        .collect();
    pairs.sort_unstable_by_key(|&(host, user)| (host.id(), user.id()));
    pairs.dedup();
    pairs
}

#[test]
fn the_scene_loads_and_its_data_checks() {
    let mut harness = rig(None);
    harness.step(1);
    let world = harness.world();
    assert_eq!(world.query::<&Mind>().count(), 9, "8 villagers, the guard");
    assert_eq!(
        world.query::<&SmartObject>().count(),
        11,
        "8 villagers, the merchant, the fountain, the player"
    );
    assert_eq!(
        world.query::<&Interactable>().count(),
        2,
        "the merchant, the stall"
    );
    assert_eq!(
        world.query::<&Relations>().count(),
        3,
        "the merchant, the guard, the player"
    );
    assert_eq!(world.query::<&TilemapInstance>().count(), 1, "the square");
    let probe = probe(&harness);
    assert_eq!(probe["stance"], "neutral", "{probe}");
    assert_eq!(probe["guard"], Value::Null, "{probe}");
    assert_eq!(probe["records"], 0, "{probe}");
    assert_eq!(probe["seen"], false, "{probe}");
    let guard = ScriptHooks::read_probe(
        harness.world(),
        "agent",
        &json!({ "tag": "market.guard", "toward": "team.player" }),
    )
    .expect("the agent probe");
    assert_eq!(guard["faction"], "watch", "{guard}");
    assert_eq!(guard["stance"], "neutral", "{guard}");
}

#[test]
fn villagers_meet_in_pairs_and_part() {
    let mut harness = rig(None);
    let villagers = scene(&harness).villagers;
    // Every started meeting pairs two villagers, none in two.
    let check = |pairs: &[(Entity, Entity)]| {
        let mut seen: Vec<Entity> = Vec::new();
        for &(host, user) in pairs {
            assert_ne!(host, user, "a villager meeting itself");
            assert!(
                villagers.contains(&host) && villagers.contains(&user),
                "a meeting of villagers"
            );
            assert!(
                !seen.contains(&host) && !seen.contains(&user),
                "a villager in two meetings: {pairs:?}"
            );
            seen.extend([host, user]);
        }
    };
    let mut first = None;
    let met = until(&mut harness, 600, |harness| {
        let pairs = started(harness, &villagers);
        check(&pairs);
        first = pairs.first().copied();
        first.is_some()
    });
    assert!(met, "no villagers met in 600 frames");
    let pair = first.expect("a pair");
    let met_at = harness.frame();
    let parted = until(&mut harness, 600, |harness| {
        let pairs = started(harness, &villagers);
        check(&pairs);
        !pairs.contains(&pair)
    });
    assert!(parted, "the first pair still meeting 600 frames on");
    let parted_at = harness.frame();
    let more = until(&mut harness, 900, |harness| {
        check(&started(harness, &villagers));
        harness.world().resource::<MarketTally>().started >= 4
    });
    let tally = harness.world().resource::<MarketTally>().started;
    println!(
        "the first pair met by frame {met_at} and parted by {parted_at}; {tally} meetings by frame {}",
        harness.frame()
    );
    assert!(more, "{tally} meetings started");
}

#[test]
fn the_guard_confronts_a_seen_thief_and_the_merchant_refuses_the_thief() {
    let mut harness = rig(None);
    let MarketScene {
        player,
        merchant,
        guard,
        ..
    } = scene(&harness);
    harness.step(1);
    // Trade: the merchant, 24 px north, is the player's focus, and the
    // meeting starts at once.
    harness.tap_action(market::INTERACT);
    let trading = probe(&harness);
    assert_eq!(trading["trading"], true, "{trading}");
    assert!(trading["meetings"].as_u64().unwrap() >= 1, "{trading}");
    // At the stall, 64 px east, the focus leaves the merchant and the trade
    // ends.
    place_player(&mut harness, market::PLAYER_AT + Vec2::new(64.0, 0.0));
    harness.step(1);
    assert_eq!(probe(&harness)["trading"], false);
    assert!(
        meeting_of(harness.world(), player).is_none(),
        "the trade ended"
    );
    // The take: the merchant and the guard see the theft.
    harness.tap_action(market::INTERACT);
    harness.step(1);
    let taken = probe(&harness);
    assert_eq!(taken["seen"], true, "{taken}");
    assert_eq!(taken["stance"], "hostile", "{taken}");
    assert!(taken["records"].as_u64().unwrap() >= 1, "{taken}");
    // The guard chooses the thief's `confront`, comes and barks.
    let came = until(&mut harness, 300, |harness| {
        let now = probe(harness);
        now["guard"] == "confront" && now["guard_near"].as_f64().is_some_and(|px| px <= 32.0)
    });
    assert!(came, "the guard within 32 px: {}", probe(&harness));
    let barked = until(&mut harness, 120, |harness| {
        harness
            .world()
            .get_resource::<Barks>()
            .and_then(|barks| barks.text_of(guard))
            == Some("Stop, thief!")
    });
    assert!(barked, "the guard's bark");
    // Back at the merchant, a use starts no meeting.
    place_player(&mut harness, market::PLAYER_AT);
    harness.step(1);
    harness.tap_action(market::INTERACT);
    harness.step(1);
    let refused = probe(&harness);
    assert_eq!(refused["trading"], false, "{refused}");
    assert_eq!(refused["stance"], "hostile", "{refused}");
    assert!(
        meeting_of(harness.world(), merchant).is_none(),
        "the merchant meets no one"
    );
}

/// Each character's position, bit for bit, in spawn order.
fn positions(harness: &Harness) -> Vec<[u32; 2]> {
    let scene = scene(harness);
    scene
        .villagers
        .iter()
        .chain([&scene.guard, &scene.player])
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
    let start = positions(&serial);
    for harness in [&mut serial, &mut forked] {
        harness.step(BEFORE);
        place_player(harness, market::PLAYER_AT + Vec2::new(64.0, 0.0));
        harness.step(1);
        harness.tap_action(market::INTERACT);
        harness.step(600 - BEFORE - 3);
    }
    assert_eq!(positions(&serial), positions(&forked));
    assert_eq!(probe(&serial), probe(&forked));
    assert_eq!(
        started(&serial, &scene(&serial).villagers),
        started(&forked, &scene(&forked).villagers),
        "the same pairs meeting"
    );
    let moved = positions(&serial)
        .iter()
        .zip(&start)
        .filter(|(now, then)| now != then)
        .count();
    assert!(moved >= 8, "{moved} of 10 characters moved");
}
