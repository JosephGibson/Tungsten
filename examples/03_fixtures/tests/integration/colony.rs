//! The `colony` scene on the headless harness (redo 8.9's §2.13): the
//! fixtures' manifest loads beside the kit and the sim and the scene's data
//! passes every kind's load check; the colonists choose by need, Ada's meal
//! drawn from the larder; two logs go to the blueprint, two to the yard,
//! and the wall stands at its cell; and K's 60 world days, skipped a check
//! at a time, replay the pinned log while the larder feeds the colony.

use std::path::PathBuf;

use example_03_fixtures::colony::{self, ColonyScene, MEALS, PINNED, WALL_CELL, WALL_TILE};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::script::ScriptHooks;
use tungsten::core::{Config, Entity, TilemapRegistry};
use tungsten::kit::{Counters, Mind, Tags, reservation_of};
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded and both manifests' sprite sizes noted, so centres read
/// as a window's do, the yard set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    colony::configure(&mut app);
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
    colony::setup(harness.world_mut());
    harness
}

fn scene(harness: &Harness) -> ColonyScene {
    *harness.world().resource::<ColonyScene>()
}

/// The scene's probe now.
fn probe(harness: &Harness) -> Value {
    ScriptHooks::read_probe(harness.world(), colony::COLONY, &Value::Null).expect("the probe")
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

fn has_tag(harness: &Harness, entity: Entity, tag: &str) -> bool {
    harness
        .world()
        .get::<Tags>(entity)
        .is_some_and(|tags| tags.has(tag))
}

#[test]
fn the_colonists_choose_by_need_and_ada_draws_a_meal() {
    let mut harness = rig();
    let scene = scene(&harness);
    let [ada, bram, cole] = scene.colonists;
    assert!(
        until(&mut harness, 60, |harness| {
            has_tag(harness, ada, "status.eating") && has_tag(harness, bram, "status.sleeping")
        }),
        "Ada eats, Bram sleeps: {}",
        probe(&harness)
    );
    let world = harness.world();
    let held = |colonist| reservation_of(world, colonist).map(|held| held.object());
    assert_eq!(held(ada), Some(scene.larder), "Ada at the larder");
    assert!(held(bram).is_some_and(|cot| scene.cots.contains(&cot)));
    assert_eq!(
        world.get::<Mind>(cole).and_then(Mind::behaviour),
        Some("colony_haul"),
        "Cole, fed and rested, hauls"
    );
    assert_eq!(probe(&harness)["draws"], 1, "Ada's meal");
    assert_eq!(colony::meals(harness.world()), MEALS - 1.0);
}

#[test]
fn two_logs_build_the_wall_and_two_stock_the_yard() {
    let mut harness = rig();
    let plan = scene(&harness).plan;
    assert!(
        until(&mut harness, 200, |harness| probe(harness)["delivered"]
            == 2),
        "{}",
        probe(&harness)
    );
    assert!(has_tag(&harness, plan, "construction.frame"));
    assert!(
        until(&mut harness, 300, |harness| probe(harness)["wall"]
            == WALL_TILE),
        "the wall stands: {}",
        probe(&harness)
    );
    assert_eq!(probe(&harness)["plan"], false, "the blueprint went");
    assert!(
        until(&mut harness, 200, |harness| {
            probe(harness)["logs"] == json!({ "lying": 0, "stored": 2, "carried": 0 })
        }),
        "the yard stocked: {}",
        probe(&harness)
    );
    let map = harness
        .world()
        .resource::<TilemapRegistry>()
        .get(colony::ROOM)
        .expect("the room's map");
    let built = map
        .layers
        .iter()
        .position(|layer| layer.name == "built")
        .expect("the `built` layer");
    let [col, row] = WALL_CELL;
    assert_eq!(map.tile_at(built, col, row), Some(WALL_TILE), "drawn");
}

#[test]
fn sixty_days_replay_the_pinned_log() {
    let mut harness = rig();
    harness.step(1);
    // K before any haul: the log is the storyteller's own from its seed,
    // whenever K is pressed.
    harness.tap_action(colony::SKIP);
    assert!(
        until(&mut harness, 80, |harness| probe(harness)["skip"]["done"]
            == true),
        "{}",
        probe(&harness)
    );
    let probe = probe(&harness);
    assert_eq!(
        probe["skip"],
        json!({ "started": true, "done": true, "skips": 60, "checks": 60 }),
        "a check a skip"
    );
    let pinned: Vec<(u64, String)> = PINNED
        .iter()
        .map(|&(day, event)| (day, event.to_owned()))
        .collect();
    assert_eq!(colony::story(harness.world()), pinned);
    assert_eq!(probe["pinned"], true);
    // Each firing's world cue played before the next check.
    let counters = harness.world().resource::<Counters>();
    let fired = |id: &str| PINNED.iter().filter(|(_, event)| *event == id).count() as i64;
    assert_eq!(
        ["traders", "cold_snaps", "raids"].map(|name| counters.get(name)),
        [fired("trader"), fired("cold_snap"), fired("raid")]
    );
    // The larder fed the colony through the days and never ran dry.
    let meals = colony::meals(harness.world());
    assert!(
        MEALS - meals >= 3.0 * 60.0 && meals > 0.0,
        "{meals} meals left"
    );
}
