//! The `ledges` scene on the headless harness (8.2's first plan, S-6): the
//! fixtures' manifest loads beside the kit, the scene's tags pass their
//! load check, the stalker hops the crate, steps down, leaps the narrow
//! gap to the runner and stops at the wide one, and the pacer turns at the
//! wide gap's far ledge, steps down and turns at the wall.

use std::path::PathBuf;

use example_03_fixtures::ledges::{
    self, FAR_STEP_X, FAR_WALL_X, HIGH, LOW, LedgesScene, NARROW, WIDE,
};
use glam::Vec2;
use tungsten::App;
use tungsten::core::physics::{Position, PrevPosition, RigidBody};
use tungsten::core::{BodyKind, Config, Entity};
use tungsten::kit::{Ahead, Walker, centre_of};
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the blocks and the characters set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    ledges::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    ledges::setup(harness.world_mut());
    harness
}

fn scene(harness: &Harness) -> LedgesScene {
    *harness.world().resource::<LedgesScene>()
}

fn centre(harness: &Harness, entity: Entity) -> Vec2 {
    centre_of(harness.world(), entity).expect("a point")
}

/// Sets `entity` at rest with its top-left at `at`.
fn place(harness: &mut Harness, entity: Entity, at: Vec2) {
    let world = harness.world_mut();
    world.get_mut::<Position>(entity).unwrap().0 = at;
    if let Some(prev) = world.get_mut::<PrevPosition>(entity) {
        prev.0 = at;
    }
}

#[test]
fn the_ledges_scene_loads_and_its_data_checks() {
    let mut harness = rig();
    harness.step(2);
    let world = harness.world();
    let statics = world
        .query::<&RigidBody>()
        .filter(|body| body.kind == BodyKind::Static)
        .count();
    assert_eq!(statics, 8, "two walls, five grounds and the crate");
    assert_eq!(
        world.query::<&Walker>().count(),
        2,
        "the pacer and the stalker"
    );
    let scene = scene(&harness);
    assert!(
        world.get::<Walker>(scene.runner).is_none(),
        "the runner is the player's"
    );
}

#[test]
fn the_pacer_turns_and_the_stalker_hops_and_leaps_to_the_wide_gap() {
    let mut harness = rig();
    let scene = scene(&harness);
    let heading = |h: &Harness| h.world().get::<Walker>(scene.pacer).unwrap().heading();
    let mut turns: Vec<(f32, f32)> = Vec::new();
    let mut last = heading(&harness);
    let mut stepped_down = false;
    // The runner across the narrow gap: the stalker after it.
    place(&mut harness, scene.runner, Vec2::new(780.0, LOW - 40.0));
    let mut judged: Vec<Ahead> = Vec::new();
    for _ in 0..600 {
        harness.step(1);
        let at = centre(&harness, scene.pacer);
        stepped_down |= at.x > FAR_STEP_X && (at.y - (LOW - 12.0)).abs() < 1.0;
        assert!(at.y < LOW, "the pacer never falls in, {at}");
        if heading(&harness) != last {
            last = heading(&harness);
            turns.push((last, at.x));
        }
        let ahead = harness
            .world()
            .get::<Walker>(scene.stalker)
            .unwrap()
            .ahead();
        if let Some(ahead) = ahead
            && judged.last() != Some(&ahead)
        {
            judged.push(ahead);
        }
    }
    assert!(stepped_down, "the pacer down the far ground's step");
    assert!(turns.len() >= 2, "{turns:?}");
    assert!(
        turns[0].0 > 0.0 && turns[0].1 >= WIDE[1] && turns[0].1 < WIDE[1] + 30.0,
        "first at the wide gap's far ledge, {turns:?}"
    );
    assert!(
        turns[1].0 < 0.0 && turns[1].1 > FAR_WALL_X - 30.0 && turns[1].1 < FAR_WALL_X,
        "then at the wall, {turns:?}"
    );
    assert!(judged.contains(&Ahead::Hop), "{judged:?}");
    assert!(judged.contains(&Ahead::Leap), "{judged:?}");
    let at = centre(&harness, scene.stalker);
    assert!(
        at.x > NARROW[1] && (at.y - (LOW - 12.0)).abs() < 1.0,
        "across, {at}"
    );
    let apart = (at.x - centre(&harness, scene.runner).x).abs();
    assert!(apart <= 24.0, "at the runner, {apart}");
    // The runner across the wide gap, on the far ground's raised part the
    // pacer has left: the stalker stops at the gap's ledge.
    place(&mut harness, scene.runner, Vec2::new(1_180.0, HIGH - 40.0));
    harness.step(300);
    let at = centre(&harness, scene.stalker);
    assert!(
        at.x > WIDE[0] - 30.0 && at.x <= WIDE[0] && (at.y - (LOW - 12.0)).abs() < 1.0,
        "stopped at the wide gap, {at}"
    );
}
