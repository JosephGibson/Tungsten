//! The `watch` scene on the headless harness (8.2's first plan): the
//! fixtures' manifest loads beside the kit, the scene's data passes every
//! kind's load check, and its toss, its sighting and its chase run to
//! their end states: a prowler hears a pebble land and walks round the
//! wall to it, sees the sneak in the lamplight and tells the other, the
//! hounds stay penned until the wall breaks and then flow through it, and
//! the lever opens the vault's door.

use std::path::PathBuf;

use example_03_fixtures::watch::{
    self, CELL, GAP_ROWS, HOUNDS_AT, INTERACT, LEVER_AT, MOTES, WALL_COLUMN, WatchScene,
};
use glam::Vec2;
use tungsten::App;
use tungsten::core::physics::{Position, PrevPosition};
use tungsten::core::{Config, DataRegistry, Entity, Light, Tag, TilemapInstance, World};
use tungsten::kit::{Door, Effect, LinearMotion, Navigator, Perception, Sense, Tags, centre_of};
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the room and its walkers set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    watch::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    watch::setup(harness.world_mut());
    harness
}

fn scene(harness: &Harness) -> WatchScene {
    harness.world().resource::<WatchScene>().clone()
}

fn centre(harness: &Harness, entity: Entity) -> Vec2 {
    centre_of(harness.world(), entity).expect("a point")
}

/// Sets `entity` at rest with its point at `at`.
fn place(harness: &mut Harness, entity: Entity, at: Vec2) {
    let world = harness.world_mut();
    world.get_mut::<Position>(entity).unwrap().0 = at;
    if let Some(prev) = world.get_mut::<PrevPosition>(entity) {
        prev.0 = at;
    }
}

fn memory(harness: &Harness, entity: Entity) -> Vec<(Sense, Vec2)> {
    harness
        .world()
        .get::<Perception>(entity)
        .unwrap()
        .memory()
        .iter()
        .map(|record| (record.sense(), record.point()))
        .collect()
}

fn goal(harness: &Harness, entity: Entity) -> Option<Vec2> {
    harness
        .world()
        .get::<Navigator>(entity)
        .unwrap()
        .goal_point()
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

fn tagged(world: &World, tag: &str) -> usize {
    world.query::<&Tags>().filter(|tags| tags.has(tag)).count()
}

#[test]
fn the_watch_scene_loads_and_its_data_checks() {
    let mut harness = rig();
    {
        let data = harness.world().resource::<DataRegistry>();
        assert!(data.get::<Effect>("watch_smouldering").is_some());
        assert!(data.get::<Effect>("smoke").is_some());
    }
    harness.step(2);
    let world = harness.world();
    assert_eq!(world.query::<&TilemapInstance>().count(), 1, "the vault");
    assert_eq!(world.query::<&Perception>().count(), 2, "two prowlers");
    assert_eq!(tagged(world, "watch.hound"), HOUNDS_AT.len(), "the hounds");
    assert_eq!(tagged(world, "watch.mote"), MOTES, "the motes");
    let lamps = world
        .query::<(&Tag, &Light)>()
        .filter(|(tag, _)| tag.name == "lamp")
        .count();
    assert_eq!(lamps, 1, "the lamp's cone");
    let doors: Vec<bool> = world.query::<&Door>().map(Door::is_open).collect();
    assert_eq!(doors, [false], "the vault's door shut");
}

#[test]
fn the_toss_the_sighting_and_the_chase_run() {
    let mut harness = rig();
    let scene = scene(&harness);
    let [prowler_a, prowler_b] = scene.prowlers;
    harness.step(10);
    // The toss: a pebble from the sneak, west of the middle wall, out of
    // the prowlers' sight, up and to the left; it lands 96 px off.
    let from = centre(&harness, scene.sneak);
    let toward = Vec2::new(-0.8, -0.6);
    let pebble = harness
        .world_mut()
        .spawn_prefab("watch_pebble", from + toward * 8.0)
        .expect("the pebble");
    harness
        .world_mut()
        .get_mut::<LinearMotion>(pebble)
        .unwrap()
        .set_velocity(toward * 240.0);
    assert!(
        until(&mut harness, 60, |h| memory(h, prowler_a)
            .iter()
            .any(|(sense, _)| *sense == Sense::Heard)),
        "the prowler heard it land"
    );
    let landed = memory(&harness, prowler_a)
        .into_iter()
        .find(|(sense, _)| *sense == Sense::Heard)
        .unwrap()
        .1;
    let wall_x = WALL_COLUMN as f32 * CELL;
    assert!(landed.x < wall_x, "west of the wall, at {landed}");
    assert!(
        memory(&harness, prowler_a)
            .iter()
            .all(|(sense, _)| *sense != Sense::Seen),
        "it never saw the sneak"
    );
    // The sneak slips off; the prowler walks round through the gap.
    place(
        &mut harness,
        scene.sneak,
        Vec2::new(4.0 * CELL, 21.0 * CELL),
    );
    let gap = (GAP_ROWS[0] as f32 * CELL)..((GAP_ROWS[1] + 1) as f32 * CELL);
    let mut through = false;
    let arrived = until(&mut harness, 600, |h| {
        let at = centre(h, prowler_a);
        through |= (wall_x..wall_x + CELL).contains(&at.x) && gap.contains(&at.y);
        h.world().get::<Navigator>(prowler_a).unwrap().arrived()
    });
    assert!(arrived && through, "round through the gap to the pebble");
    assert!(centre(&harness, prowler_a).distance(landed) <= 8.0);
    // The sighting: the sneak in the lamp's cone, near the prowler; it
    // sees it and tells the other; both go after it.
    let lit = Vec2::new(12.0 * CELL, 8.0 * CELL);
    place(&mut harness, scene.sneak, lit);
    let seen = centre(&harness, scene.sneak);
    assert!(
        until(&mut harness, 30, |h| goal(h, prowler_b) == Some(seen)),
        "told, the other prowler goes after the sneak"
    );
    assert!(memory(&harness, prowler_a).contains(&(Sense::Seen, seen)));
    assert!(memory(&harness, prowler_b).contains(&(Sense::Told, seen)));
    assert_eq!(goal(&harness, prowler_a), Some(seen));
    // The chase: penned, the hounds stay east until the wall breaks; then
    // their field takes them through it.
    let west = |h: &Harness| {
        scene
            .hounds
            .iter()
            .filter(|&&hound| centre(h, hound).x < wall_x)
            .count()
    };
    harness.step(60);
    assert_eq!(west(&harness), 0, "penned");
    watch::break_wall(harness.world_mut());
    assert!(
        until(&mut harness, 600, |h| west(h) == HOUNDS_AT.len()),
        "every hound through the broken wall"
    );
    // The lever opens the vault's door.
    place(&mut harness, scene.sneak, LEVER_AT);
    harness.step(2);
    harness.tap_action(INTERACT);
    assert!(
        until(&mut harness, 10, |h| h
            .world()
            .query::<&Door>()
            .all(Door::is_open)),
        "the vault's door open"
    );
}
