//! The `house` scene on the headless harness (redo 8.13, §2.14): its room
//! stacks the floors from data alone; from the cellar the floors above are
//! cut away; the roof is cut away over the storey the player stands in and
//! drawn whole from the yard; upstairs the player walks through a body on
//! the floor below that stops it there; a click crosses the stair and the
//! ladder; the resident goes upstairs to sleep; a save mid-climb loads and
//! finishes the climb; and the demo's script passes.

use std::path::PathBuf;

use example_03_fixtures::house::{
    self, ASLEEP, CELLAR, HouseScene, MOVE_TO, OUTSIDE, PLAYER, PROBE, RESIDENT, UPSTAIRS,
};
use glam::Vec2;
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::physics::{Collider, Position, RigidBodyBundle};
use tungsten::core::save::{capture_world, restore_world};
use tungsten::core::script::{Script, ScriptHooks};
use tungsten::core::{CameraState, Climb, Config, Floors, Orientation};
use tungsten::kit::{NavGoal, navigate};
use tungsten::testing::Harness;

/// The storeys' layer tints, sRGB bytes as the room gives them: a drawn
/// tile's colour names its storey.
const CELLAR_TINT: [u8; 4] = [168, 178, 206, 255];
const UPSTAIRS_TINT: [u8; 4] = [240, 222, 196, 255];
const ROOF_TINT: [u8; 4] = [255, 244, 236, 255];

/// The roof's slabs over the house's 8 x 7 cells.
const ROOF_SLABS: usize = 56;

/// The room's places, in ground px: the stair's foot (floor 0) and head
/// (floor 1), the hatch (floor 0) over the ladder's foot (floor -1), the
/// hall, the resident's bed (floor 1) and the yard.
const STAIR_FOOT: Vec2 = Vec2::new(208.0, 176.0);
const STAIR_HEAD: Vec2 = Vec2::new(208.0, 112.0);
const HATCH: Vec2 = Vec2::new(272.0, 176.0);
const HALL: Vec2 = Vec2::new(272.0, 208.0);
const BED: Vec2 = Vec2::new(272.0, 112.0);
const YARD: Vec2 = Vec2::new(272.0, 368.0);

/// The harness's fixed step, 1/60 s.
const DT: f32 = 1.0 / 60.0;

/// The words the scene leaves to the room's data and the kit.
const FLOOR_CALLS: [&str; 5] = ["Floors", "set_floor", "take_link", "Climb", "insert_floors"];

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json")
}

/// The scene configured as `run` configures it and the fixtures' manifest
/// loaded, before its setup; with `sprites`, their metadata registered
/// too, so its frames draw headless.
fn configured(sprites: bool) -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    house::configure(&mut app);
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

/// [`configured`], set up and a frame on.
fn fresh(sprites: bool) -> Harness {
    let mut harness = configured(sprites);
    house::setup(harness.world_mut());
    harness.step(1);
    harness
}

/// [`fresh`] and a second on: the camera on the player in the yard.
fn rig(sprites: bool) -> Harness {
    let mut harness = fresh(sprites);
    harness.step(59);
    harness
}

fn scene(harness: &Harness) -> HouseScene {
    harness.world().resource::<HouseScene>().clone()
}

fn act(harness: &mut Harness, action: &str) {
    ScriptHooks::call_action(harness.world_mut(), action, &json!({}))
        .unwrap_or_else(|e| panic!("`{action}`: {e}"));
}

fn probe(harness: &Harness, name: &str, args: &Value) -> Value {
    ScriptHooks::read_probe(harness.world(), name, args).expect("the probe")
}

/// `who`'s floor and whether it climbs, through core's `floors` probe.
fn floor(harness: &Harness, who: &str) -> i64 {
    probe(harness, "floors", &json!({ "of": who }))["floor"]
        .as_i64()
        .expect("a floor")
}

fn climbing(harness: &Harness, who: &str) -> bool {
    probe(harness, "floors", &json!({ "of": who }))["climbing"] == json!(true)
}

/// `who`'s entry of the scene's probe, `player` or `resident`.
fn actor(harness: &Harness, who: &str) -> Value {
    probe(harness, PROBE, &json!({}))[who].clone()
}

fn at(harness: &Harness, who: &str) -> Vec2 {
    let value = actor(harness, who);
    let at = |i: usize| value["at"][i].as_f64().expect("a coordinate") as f32;
    Vec2::new(at(0), at(1))
}

fn arrived(harness: &Harness, who: &str) -> bool {
    actor(harness, who)["arrived"] == json!(true)
}

fn asleep(harness: &Harness) -> bool {
    actor(harness, RESIDENT)["asleep"] == json!(true)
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

/// Steps until the player's navigator arrives, at most `frames`; the frames
/// it climbed on the way.
fn until_arrived(harness: &mut Harness, frames: u32) -> u32 {
    let mut held = 0;
    step_until(harness, frames, |harness| {
        held += u32::from(climbing(harness, PLAYER));
        arrived(harness, PLAYER)
    });
    held
}

/// Clicks ground point `ground` where floor `floor` draws it, as a script's
/// `cursor` step with a `floor` lands, then presses [`MOVE_TO`].
fn click(harness: &mut Harness, ground: Vec2, floor: i8) {
    let world = harness.world();
    let lift = world.resource::<Floors>().lift(floor);
    let view = Orientation::of(world).to_view(ground) - Vec2::new(0.0, lift);
    let screen = world.resource::<CameraState>().world_to_screen(view);
    harness.set_cursor(screen.x, screen.y);
    harness.tap_action(MOVE_TO);
}

/// The last frame's drawn instances tinted `tint`.
fn tinted(harness: &Harness, tint: [u8; 4]) -> usize {
    harness
        .draw()
        .expect("a frame drew")
        .sprites
        .iter()
        .flat_map(|batch| &batch.instances)
        .filter(|instance| instance.color == tint)
        .count()
}

/// A climb held `frames` frames of `seconds`, within a frame.
fn held_for(frames: u32, seconds: f32) -> bool {
    (frames as f32 * DT - seconds).abs() <= DT + 1e-4
}

#[test]
fn the_room_stacks_the_floors_from_data_alone() {
    let source = include_str!("../../src/house.rs");
    let words: Vec<&str> = source
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    for call in FLOOR_CALLS {
        assert!(
            !words.contains(&call),
            "the scene names `{call}`: its room's data and the kit carry the floors"
        );
    }
    let mut harness = configured(false);
    assert_eq!(
        probe(&harness, "floors", &json!({})),
        json!({ "levels": [] })
    );
    house::setup(harness.world_mut());
    harness.step(2);
    assert_eq!(Orientation::of(harness.world()), Orientation::Isometric);
    let floors = probe(&harness, "floors", &json!({}));
    assert_eq!(floors["base"], json!(["world"]), "{floors}");
    assert_eq!(
        floors["levels"],
        json!([
            { "floor": -1, "layers": ["world_b1"] },
            { "floor": 1, "layers": ["world_1"] }
        ]),
        "{floors}"
    );
    assert_eq!(floors["storey"], json!(64.0), "{floors}");
    assert_eq!(floors["above"], json!("cut"), "{floors}");
    assert_eq!(floors["focus"], json!(0), "the player in the yard");
    assert_eq!(at(&harness, PLAYER), YARD);
    assert_eq!((floor(&harness, PLAYER), floor(&harness, RESIDENT)), (0, 0));
}

#[test]
fn upstairs_is_hidden_from_the_cellar() {
    let mut harness = rig(true);
    act(&mut harness, CELLAR);
    let held = until_arrived(&mut harness, 1800);
    assert!(held_for(held, 1.5), "held {held} frames on the ladder");
    harness.step(2);
    assert_eq!(floor(&harness, PLAYER), -1);
    assert_eq!(probe(&harness, "floors", &json!({}))["focus"], json!(-1));
    assert!(tinted(&harness, CELLAR_TINT) > 0, "the cellar draws");
    assert_eq!(
        tinted(&harness, UPSTAIRS_TINT),
        0,
        "the upper storey is cut away"
    );
    assert_eq!(tinted(&harness, ROOF_TINT), 0, "the roof is cut away");
}

#[test]
fn the_roof_is_cut_inside_and_drawn_from_the_yard() {
    let mut harness = rig(true);
    // From the yard the house draws whole, the roof over the upper storey:
    // every slab the camera's view holds.
    let roof = tinted(&harness, ROOF_TINT);
    assert!(roof > 0 && roof <= ROOF_SLABS, "{roof} slabs");
    assert!(tinted(&harness, UPSTAIRS_TINT) > 0);
    // In the hall the storeys above it are cut away, the roof with them.
    let player = scene(&harness).player;
    assert!(navigate(harness.world_mut(), player, NavGoal::point(HALL)));
    until_arrived(&mut harness, 900);
    harness.step(2);
    assert_eq!(probe(&harness, "floors", &json!({}))["focus"], json!(0));
    assert_eq!(tinted(&harness, ROOF_TINT), 0);
    assert_eq!(tinted(&harness, UPSTAIRS_TINT), 0);
    // Out in the yard again, whole.
    act(&mut harness, OUTSIDE);
    until_arrived(&mut harness, 900);
    harness.step(2);
    assert!(at(&harness, PLAYER).distance(YARD) <= 4.0);
    assert!(tinted(&harness, ROOF_TINT) > 0);
    assert!(tinted(&harness, UPSTAIRS_TINT) > 0);
}

#[test]
fn upstairs_the_player_walks_through_a_body_below_that_stops_it_there() {
    let mut harness = rig(false);
    let player = scene(&harness).player;
    // A crate on floor 0 in the hall, on row 6 between cells 5 and 10.
    let crate_at = Vec2::new(272.0, 208.0);
    harness.world_mut().spawn_with(RigidBodyBundle::r#static(
        Position(crate_at),
        Collider::aabb(Vec2::splat(10.0)),
    ));
    let (west, east) = (Vec2::new(176.0, 208.0), Vec2::new(336.0, 208.0));
    let walk = |harness: &mut Harness, floor: i8, frames: u32| {
        let world = harness.world_mut();
        assert!(navigate(
            world,
            player,
            NavGoal::point(west).on_floor(floor)
        ));
        until_arrived(harness, 1800);
        assert!(navigate(
            harness.world_mut(),
            player,
            NavGoal::point(east).on_floor(floor)
        ));
        let mut nearest = f32::INFINITY;
        let mut there = false;
        for _ in 0..frames {
            harness.step(1);
            nearest = nearest.min(at(harness, PLAYER).distance(crate_at));
            there |= arrived(harness, PLAYER);
        }
        (nearest, there)
    };
    // On the crate's floor its box keeps the player's out: 10 + 8 px.
    let (nearest, _) = walk(&mut harness, 0, 300);
    assert!(
        nearest >= 17.5,
        "on floor 0 the player came {nearest} px near the crate"
    );
    // Upstairs the player walks straight through where it stands below.
    let (nearest, there) = walk(&mut harness, 1, 300);
    assert_eq!(floor(&harness, PLAYER), 1);
    assert!(
        nearest <= 2.0,
        "upstairs the player passed {nearest} px off the crate"
    );
    assert!(there, "upstairs the player arrived past the crate");
}

#[test]
fn a_click_crosses_the_stair_and_the_ladder() {
    let mut harness = rig(false);
    // The resident goes to bed first, off the stair.
    step_until(&mut harness, 1800, asleep);
    for (end, on, to, onto, seconds) in [
        (STAIR_FOOT, 0, STAIR_HEAD, 1, 0.5),
        (STAIR_HEAD, 1, STAIR_FOOT, 0, 0.5),
        (HATCH, 0, HATCH, -1, 1.5),
        (HATCH, -1, HATCH, 0, 1.5),
    ] {
        click(&mut harness, end, on);
        assert!(
            !arrived(&harness, PLAYER),
            "the click on {end} floor {on} sent the player"
        );
        let held = until_arrived(&mut harness, 1800);
        assert!(
            held_for(held, seconds),
            "{end} floor {on}: held {held} frames"
        );
        assert_eq!(floor(&harness, PLAYER), i64::from(onto), "{end} floor {on}");
        let off = at(&harness, PLAYER).distance(to);
        assert!(off <= 4.0, "{end} floor {on}: {off} px off {to}");
    }
}

#[test]
fn the_resident_goes_upstairs_to_sleep() {
    let mut harness = fresh(false);
    assert_eq!(floor(&harness, RESIDENT), 0);
    assert!(!asleep(&harness));
    let mut held = 0;
    step_until(&mut harness, 1800, |harness| {
        held += u32::from(climbing(harness, RESIDENT));
        asleep(harness)
    });
    assert!(held_for(held, 0.5), "held {held} frames on the stair");
    assert_eq!(floor(&harness, RESIDENT), 1);
    let off = at(&harness, RESIDENT).distance(BED);
    assert!(off <= ASLEEP, "{off} px off the bed");
    harness.step(60);
    assert!(asleep(&harness), "it stays asleep");
}

#[test]
fn a_save_mid_climb_loads_and_finishes_the_climb() {
    #[derive(Debug, Clone, Copy)]
    struct Restored;

    let mut kept = fresh(false);
    let resident = scene(&kept).resident;
    step_until(&mut kept, 1800, |harness| {
        harness.world().has::<Climb>(resident)
    });
    kept.step(15);
    let left = kept.world().get::<Climb>(resident).map(|climb| climb.left);
    let held_at = at(&kept, RESIDENT);
    let saved = capture_world(kept.world()).unwrap();

    let mut loaded = fresh(false);
    restore_world(loaded.world_mut(), &saved, &(Restored,)).unwrap();
    let again = scene(&loaded).resident;
    let climb = loaded.world().get::<Climb>(again).map(|climb| climb.left);
    assert!(
        climb.is_some() && climb == left,
        "{climb:?}, saved {left:?}"
    );
    assert_eq!(at(&loaded, RESIDENT), held_at);
    assert_eq!(floor(&loaded, RESIDENT), 0);
    let more = step_until(&mut loaded, 60, |harness| !climbing(harness, RESIDENT));
    assert!(held_for(more, 0.25), "held {more} frames more");
    assert_eq!(floor(&loaded, RESIDENT), 1);
    step_until(&mut loaded, 1200, asleep);
    assert!(at(&loaded, RESIDENT).distance(BED) <= ASLEEP);
}

/// The demo's steps, its captures and their camera left out, on the frames
/// a window runs them: a click on the stair's foot at frame 40 takes the
/// player up by frame 190, the resident asleep upstairs before it;
/// `house_upstairs` brings it to the landing, the view on floor 1;
/// `house_cellar` takes it down the stair and the ladder by frame 500, the
/// view on floor -1; `house_outside` brings it back up and out to the yard
/// by frame 760.
#[test]
fn the_demo_script_passes_headless() {
    let mut harness = configured(false);
    house::setup(harness.world_mut());
    let assert = |frame: u32, probe: &str, args: Value, path: &str, value: Value| {
        json!({ "frame": frame, "assert": {
            "probe": probe, "args": args, "path": path, "op": "==", "value": value
        } })
    };
    let of = |who: &str| json!({ "of": who });
    let script = json!({ "version": 1, "frames": 770, "resolution": [1280, 720], "steps": [
        assert(2, "floors", json!({}), "/focus", json!(0)),
        { "frame": 40, "cursor": { "world": [208, 176], "floor": 0 } },
        { "frame": 40, "press": MOVE_TO },
        { "frame": 41, "release": MOVE_TO },
        { "frame": 190, "probe": "floors", "args": of(PLAYER) },
        assert(190, "floors", of(PLAYER), "/floor", json!(1)),
        assert(190, PROBE, json!({}), "/player/arrived", json!(true)),
        assert(190, PROBE, json!({}), "/resident/asleep", json!(true)),
        { "frame": 191, "action": UPSTAIRS },
        { "frame": 230, "probe": "floors" },
        assert(230, "floors", json!({}), "/focus", json!(1)),
        assert(230, PROBE, json!({}), "/player/arrived", json!(true)),
        { "frame": 232, "action": CELLAR },
        { "frame": 500, "probe": "floors" },
        assert(500, "floors", json!({}), "/focus", json!(-1)),
        assert(500, "floors", of(PLAYER), "/floor", json!(-1)),
        { "frame": 501, "action": OUTSIDE },
        { "frame": 760, "probe": PROBE },
        assert(760, "floors", of(PLAYER), "/floor", json!(0)),
        assert(760, PROBE, json!({}), "/player/arrived", json!(true)),
        assert(760, "floors", of(RESIDENT), "/floor", json!(1)),
        assert(760, PROBE, json!({}), "/resident/asleep", json!(true))
    ] });
    let script = Script::parse(&script.to_string()).expect("the demo's script parses");
    let report = harness.run_script(&script);
    assert!(report.passed, "{report:#?}");
}
