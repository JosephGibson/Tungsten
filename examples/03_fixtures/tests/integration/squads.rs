//! The `squads` scene on the headless harness (8.2's second plan): the
//! fixtures' manifest loads beside the kit, the scene's data passes every
//! kind's load check, and its fight runs to its end states: squad A takes
//! three distinct cover points that block the line from the breacher and
//! the flanker one past 60°, a broken block moves its trooper, the jam
//! holds squad A for its 3 s, and two kills break squad B for its rally
//! post.

use std::path::PathBuf;

use example_03_fixtures::squads::{self, SquadsScene};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{Config, TilemapInstance};
use tungsten::kit::{Mind, SmartObject, Squads, reservation_of};
use tungsten::testing::Harness;

/// Where the breacher stands in sight of squad A, in world px.
const SEEN_AT: [f32; 2] = [448.0, 352.0];

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the room and its squads set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    squads::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    squads::setup(harness.world_mut());
    harness
}

fn scene(harness: &Harness) -> SquadsScene {
    harness.world().resource::<SquadsScene>().clone()
}

/// The scene's probe now.
fn probe(harness: &Harness) -> Value {
    ScriptHooks::read_probe(harness.world(), squads::SQUADS, &Value::Null).expect("the probe")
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

/// The breacher moved into squad A's sight, then squad A in cover.
fn in_cover(harness: &mut Harness) {
    ScriptHooks::call_action(
        harness.world_mut(),
        "place",
        &json!({ "tag": "front.breacher", "at": SEEN_AT }),
    )
    .expect("the breacher placed");
    assert!(
        until(harness, 600, |harness| {
            let probe = probe(harness);
            probe["a_held"] == 3 && !probe["flank"].is_null()
        }),
        "squad A in cover: {}",
        probe(harness)
    );
}

#[test]
fn the_scene_loads_and_its_data_checks() {
    let mut harness = rig();
    harness.step(1);
    let world = harness.world();
    assert_eq!(world.query::<&Mind>().count(), 7, "seven minds");
    assert_eq!(world.query::<&SmartObject>().count(), 2, "the rally posts");
    assert_eq!(world.query::<&TilemapInstance>().count(), 1, "the room");
    let squads = world.resource::<Squads>();
    assert_eq!(
        squads.board("a").map(|board| board.members().len()),
        Some(4)
    );
    assert_eq!(
        squads.board("b").map(|board| board.members().len()),
        Some(3)
    );
    let probe = probe(&harness);
    assert_eq!(probe["a_held"], 0, "no threat yet: {probe}");
    assert_eq!(probe["b_broken"], false);
}

#[test]
fn squad_a_takes_three_covered_points_and_the_flanker_flanks() {
    let mut harness = rig();
    in_cover(&mut harness);
    let probe = probe(&harness);
    assert_eq!(probe["a_distinct"], 3, "{probe}");
    assert_eq!(probe["a_covered"], 3, "{probe}");
    let flank = probe["flank"].as_f64().expect("the flanker's angle");
    assert!(flank >= 60.0, "{probe}");
}

#[test]
fn a_broken_block_moves_its_trooper_the_jam_holds_and_b_breaks() {
    let mut harness = rig();
    in_cover(&mut harness);
    // The block under the first trooper's cover breaks: it loses the
    // place and takes another.
    let trooper = scene(&harness).squad_a[0];
    let spot = |harness: &Harness| reservation_of(harness.world(), trooper).map(|held| held.spot());
    let held = spot(&harness).expect("the trooper's cover");
    let lost = probe(&harness)["lost"].as_u64().unwrap();
    squads::break_block_near(harness.world_mut(), held);
    assert!(
        until(&mut harness, 120, |harness| probe(harness)["lost"]
            .as_u64()
            .unwrap()
            > lost),
        "the cover lost: {}",
        probe(&harness)
    );
    assert!(
        until(&mut harness, 300, |harness| spot(harness)
            .is_some_and(|now| now.distance(held) > 1.0)),
        "a new cover point"
    );
    // The jam holds squad A for its 3 s.
    squads::jam_a(harness.world_mut());
    harness.step(2);
    assert_eq!(probe(&harness)["a_jammed"], 4, "{}", probe(&harness));
    harness.step(150);
    assert_eq!(probe(&harness)["a_jammed"], 4, "still held at 2.5 s");
    assert!(
        until(&mut harness, 60, |harness| probe(harness)["a_jammed"] == 0),
        "free after 3 s: {}",
        probe(&harness)
    );
    // Two kills break squad B; its survivor falls back to its rally post.
    for _ in 0..2 {
        squads::kill_nearest_b(harness.world_mut());
        harness.step(2);
    }
    let probe_now = probe(&harness);
    assert_eq!(probe_now["b_losses"], 2, "{probe_now}");
    assert_eq!(probe_now["b_broken"], true, "{probe_now}");
    assert!(
        until(&mut harness, 120, |harness| probe(harness)["b_rallied"]
            == 1),
        "the survivor at its rally post: {}",
        probe(&harness)
    );
}
