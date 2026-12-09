//! The `crypt` scene on the headless harness (redo 8.12, §2.13): the room
//! sets the view from its data alone, a click on a ground point walks the
//! player there, a walk to the screen's right shows the walker's `e` clip,
//! the screen wall in front of the player draws its cut and a pillar
//! fades, the pack lands its lash on the player, and the review actions
//! walk the player to a point and round all eight headings.

use std::collections::BTreeSet;
use std::path::PathBuf;

use example_03_fixtures::crypt::{
    self, CIRCLE, CryptScene, LASH, MOVE_TO, PLAYER, PLAYER_HEALTH, WALK,
};
use glam::{Vec2, Vec3};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::physics::{Position, PrevPosition};
use tungsten::core::script::ScriptHooks;
use tungsten::core::{AmbientLight, Config, Orientation};
use tungsten::kit::build::explain_hit;
use tungsten::kit::{NavGoal, navigate};
use tungsten::testing::Harness;

/// The walker's clips' screen directions.
const FACINGS: [&str; 8] = ["e", "se", "s", "sw", "w", "nw", "n", "ne"];

/// A standing tile's drawn size: a wall's cut, and a pillar.
const CUT: [f32; 2] = [64.0, 48.0];
const PILLAR: [f32; 2] = [64.0, 112.0];

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json")
}

/// The scene configured as `run` configures it and the fixtures' manifest
/// loaded, before its setup; with `sprites`, their metadata registered
/// too, so its frames draw headless.
fn configured(sprites: bool) -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    crypt::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(manifest())
        .expect("the fixtures' manifest loads beside the kit");
    if sprites {
        harness
            .register_sprites(manifest())
            .expect("the fixtures' sprites register");
    }
    harness
}

/// [`configured`], set up and a second on: the player on its place and
/// the camera on the player.
fn rig(sprites: bool) -> Harness {
    let mut harness = configured(sprites);
    crypt::setup(harness.world_mut());
    harness.step(60);
    harness
}

fn scene(harness: &Harness) -> CryptScene {
    harness.world().resource::<CryptScene>().clone()
}

fn act(harness: &mut Harness, action: &str, args: &Value) {
    ScriptHooks::call_action(harness.world_mut(), action, args)
        .unwrap_or_else(|e| panic!("`{action}`: {e}"));
}

fn probe(harness: &Harness, name: &str, args: &Value) -> Value {
    ScriptHooks::read_probe(harness.world(), name, args).expect("the probe")
}

fn point(value: &Value) -> Vec2 {
    let at = |i: usize| value[i].as_f64().expect("a point's coordinate") as f32;
    Vec2::new(at(0), at(1))
}

/// The player's ground point.
fn at(harness: &Harness) -> Vec2 {
    point(&probe(harness, PLAYER, &json!({}))["at"])
}

/// The player's animation.
fn clip(harness: &Harness) -> String {
    probe(harness, PLAYER, &json!({}))["clip"]
        .as_str()
        .expect("the player animates")
        .to_owned()
}

fn arrived(harness: &Harness) -> bool {
    probe(harness, PLAYER, &json!({}))["arrived"] == json!(true)
}

/// Where core's `view` probe draws ground point `ground`: its view point
/// and its window point through the game's camera.
fn view_of(harness: &Harness, ground: Vec2) -> (Vec2, Vec2) {
    let read = probe(harness, "view", &json!({ "at": [ground.x, ground.y] }));
    (point(&read["view"]), point(&read["screen"]))
}

/// Steps until `done` holds, at most `frames`; the frames it took.
fn step_until(harness: &mut Harness, frames: u32, mut done: impl FnMut(&Harness) -> bool) -> u32 {
    for frame in 1..=frames {
        harness.step(1);
        if done(harness) {
            return frame;
        }
    }
    panic!("not done in {frames} frames");
}

/// Sets the player at rest on `at`, its navigator's goal there.
fn place(harness: &mut Harness, at: Vec2) {
    let player = scene(harness).player;
    let world = harness.world_mut();
    world.get_mut::<Position>(player).unwrap().0 = at;
    if let Some(prev) = world.get_mut::<PrevPosition>(player) {
        prev.0 = at;
    }
    assert!(navigate(world, player, NavGoal::point(at)));
}

/// The last frame's drawn instances of `size`: each one's top-left and
/// alpha, sorted.
fn drawn(harness: &Harness, size: [f32; 2]) -> Vec<([f32; 2], u8)> {
    let mut drawn: Vec<_> = harness
        .draw()
        .expect("a frame drew")
        .sprites
        .iter()
        .flat_map(|batch| &batch.instances)
        .filter(|instance| instance.size == size)
        .map(|instance| (instance.position, instance.color[3]))
        .collect();
    drawn.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    drawn
}

/// The top-left of a standing tile `height` tall on cell (`col`, `row`):
/// its cell's diamond's bottom vertex at the bottom of its 64 px width.
fn standing_at(col: f32, row: f32, height: f32) -> [f32; 2] {
    [32.0 * (col - row) - 32.0, 16.0 * (col + row + 2.0) - height]
}

#[test]
fn the_room_sets_the_view_from_data_alone() {
    let source = include_str!("../../src/crypt.rs");
    assert!(
        !source.contains("Orientation"),
        "the scene names no view: its room's data set it"
    );
    let mut harness = configured(false);
    assert_eq!(Orientation::of(harness.world()), Orientation::Orthogonal);
    crypt::setup(harness.world_mut());
    assert_eq!(Orientation::of(harness.world()), Orientation::Isometric);
    assert_eq!(
        probe(&harness, "view", &json!({}))["orientation"],
        json!("isometric")
    );
    assert_eq!(
        harness.world().resource::<AmbientLight>().0,
        Vec3::new(0.08, 0.09, 0.13),
        "the room's dark ambient"
    );
    harness.step(2);
    // The `player` place, cell (6.5, 6.5), drawn at view (0, 208).
    assert_eq!(at(&harness), Vec2::new(208.0, 208.0));
    assert_eq!(view_of(&harness, at(&harness)).0, Vec2::new(0.0, 208.0));
    assert!(arrived(&harness));
}

#[test]
fn a_click_on_a_ground_point_brings_the_player_there() {
    let mut harness = rig(false);
    let goal = Vec2::new(304.0, 176.0);
    let (_, cursor) = view_of(&harness, goal);
    harness.set_cursor(cursor.x, cursor.y);
    harness.tap_action(MOVE_TO);
    assert!(!arrived(&harness), "the click sent the player off");
    let frames = step_until(&mut harness, 300, arrived);
    let off = at(&harness).distance(goal);
    assert!(off <= 8.0, "{off} px off the click after {frames} frames");
}

#[test]
fn walking_screen_right_shows_the_walkers_e_clip() {
    let mut harness = rig(false);
    let from = at(&harness);
    // Ground (1, -1) draws as view (2, 0): the screen's right.
    let to = from + Vec2::new(48.0, -48.0);
    act(&mut harness, WALK, &json!({ "to": [to.x, to.y] }));
    harness.step(12);
    assert_eq!(clip(&harness), "iso_walker_walk_e");
    let moved = view_of(&harness, at(&harness)).0 - view_of(&harness, from).0;
    assert!(
        moved.x > 8.0 && moved.y.abs() < 0.5,
        "drawn moving right: {moved}"
    );
}

#[test]
fn a_wall_in_front_of_the_player_draws_cut_and_a_pillar_fades() {
    let mut harness = rig(true);
    let whole = |harness: &Harness| {
        drawn(harness, PILLAR)
            .iter()
            .all(|&(_, alpha)| alpha == 255)
    };
    // On its place nothing stands in front of the player.
    assert_eq!(drawn(&harness, CUT), []);
    assert!(whole(&harness));
    // Cell (8, 11), just behind the screen wall on row 12: the wall's
    // cells (8, 12) to (10, 12) cover the player's box and give way to
    // their cut, 64 x 48 on the same bottom vertex.
    place(&mut harness, Vec2::new(272.0, 368.0));
    harness.step(90);
    assert_eq!(
        drawn(&harness, CUT),
        [8.0, 9.0, 10.0].map(|col| (standing_at(col, 12.0, 48.0), 255))
    );
    assert!(whole(&harness));
    // Cell (12, 4), just behind the first pillar, which has no cut: it
    // fades to 0.35 of its alpha, 89, and the other three stand whole.
    place(&mut harness, Vec2::new(400.0, 144.0));
    harness.step(90);
    assert_eq!(drawn(&harness, CUT), []);
    assert_eq!(
        drawn(&harness, PILLAR),
        [
            (standing_at(12.0, 8.0, 112.0), 255),
            (standing_at(12.0, 5.0, 112.0), 89),
            (standing_at(15.0, 8.0, 112.0), 255),
            (standing_at(15.0, 5.0, 112.0), 255),
        ]
    );
}

#[test]
fn the_pack_lands_a_skill_hit_on_the_player() {
    let mut harness = rig(false);
    let scene = scene(&harness);
    assert!(explain_hit(harness.world(), scene.player, 0).is_none());
    // Beside the lair, within the pack's 192 px.
    act(&mut harness, WALK, &json!({ "to": [432, 400] }));
    step_until(&mut harness, 1200, |harness| {
        explain_hit(harness.world(), scene.player, 0).is_some()
    });
    let hit = explain_hit(harness.world(), scene.player, 0).expect("a hit");
    let sheet = hit.sheet.expect("a skill's hit carries its sheet");
    assert_eq!(sheet.ability, LASH);
    assert!(
        scene.pack.contains(&sheet.holder),
        "a pack walker's lash: {sheet:?}"
    );
    assert!(hit.amount > 0.0);
    let health = probe(&harness, PLAYER, &json!({}))["health"]
        .as_f64()
        .expect("the player's health");
    assert!(health < f64::from(PLAYER_HEALTH), "health {health}");
}

#[test]
fn walk_brings_the_player_to_its_point_and_circle_shows_all_eight_walk_clips() {
    let mut harness = rig(false);
    let to = Vec2::new(240.0, 176.0);
    act(&mut harness, WALK, &json!({ "to": [to.x, to.y] }));
    assert!(!arrived(&harness));
    step_until(&mut harness, 300, arrived);
    let off = at(&harness).distance(to);
    assert!(off <= 4.0, "{off} px off the walk's point");
    act(&mut harness, CIRCLE, &json!({ "radius": 64 }));
    let walks: BTreeSet<String> = FACINGS
        .iter()
        .map(|facing| format!("iso_walker_walk_{facing}"))
        .collect();
    let mut seen = BTreeSet::new();
    step_until(&mut harness, 900, |harness| {
        seen.insert(clip(harness));
        walks.is_subset(&seen)
    });
}
