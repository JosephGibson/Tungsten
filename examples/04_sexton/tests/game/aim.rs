//! Where he aims (SX1, SX53, Q1): by the device last used, the ground under
//! the cursor or along the pad's right stick; the pad's buttons for his four
//! slots; and his strike, played by that aim whichever way he walks.

use example_04_sexton::features::sexton::REACH;
use example_04_sexton::features::skills;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::input::{GamepadAxis, GamepadButton, GamepadId, KeyCode};
use tungsten::core::save::Value;
use tungsten::core::{InputState, Orientation, Vec2};
use tungsten::kit::{Aim, CharacterAnimator, Facing};
use tungsten::testing::UiHarness;

use super::menus::pad;
use super::skills::{Watch, aim, set};
use super::{at, harness, hud_reads, player_entity, probe, start, start_with};

fn input(harness: &mut UiHarness) -> &mut InputState {
    harness.world_mut().resource_mut::<InputState>()
}

/// The first pad's `axis` pushed to `to`.
fn push(harness: &mut UiHarness, axis: GamepadAxis, to: f32) {
    input(harness).set_gamepad_axis(GamepadId::new(0), axis, to);
}

/// A run a frame in, on the first pad.
fn on_pad() -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    input(&mut harness).gamepad_connected(GamepadId::new(0));
    pad(&mut harness, GamepadButton::East);
    harness
}

/// Moves the mouse to the ground point `ground`, in a frame's two moves: the
/// first after a pad's press is where it rested.
fn point(harness: &mut UiHarness, ground: Vec2) {
    let args = Value::from_iter([("at", vec![ground.x, ground.y])]);
    let read = probe(harness, "view", args);
    let axis = |i: usize| read["screen"][i].as_f64().expect("a screen point") as f32;
    harness.pointer_to(axis(0) - 40.0, axis(1));
    harness.step(1);
    harness.pointer_to(axis(0), axis(1));
}

/// The way he aims, as the view draws it, and the point he aims at.
fn aims(harness: &UiHarness) -> (Vec2, Vec2) {
    let aim = harness
        .world()
        .get::<Aim>(player_entity(harness))
        .expect("his aim");
    let way = aim.direction().expect("a way");
    let seen = Orientation::of(harness.world()).to_view(way).normalize();
    (seen, aim.point().expect("a point"))
}

#[test]
fn he_aims_by_the_device_last_used() {
    let mut harness = on_pad();
    // The stick up: north as drawn, a reach off.
    push(&mut harness, GamepadAxis::RightStickY, 1.0);
    harness.step(2);
    let (way, spot) = aims(&harness);
    assert!((way - Vec2::NEG_Y).length() < 0.01, "{way}");
    assert!(((spot - at(&harness)).length() - REACH).abs() < 0.1);
    // At rest it keeps the way, and follows the way he goes.
    push(&mut harness, GamepadAxis::RightStickY, 0.0);
    harness.step(2);
    assert!((aims(&harness).0 - Vec2::NEG_Y).length() < 0.01);
    push(&mut harness, GamepadAxis::LeftStickX, 1.0);
    harness.step(3);
    assert!((aims(&harness).0 - Vec2::X).length() < 0.01);
    push(&mut harness, GamepadAxis::LeftStickX, 0.0);
    harness.step(3);
    assert!(
        (aims(&harness).0 - Vec2::X).length() < 0.01,
        "and stays there"
    );
    // The mouse moves: the cursor's ground, and the pad's button takes it
    // back.
    let ground = at(&harness) + Vec2::new(-50.0, 20.0);
    point(&mut harness, ground);
    harness.step(2);
    assert!(
        (aims(&harness).1 - ground).length() < 1.5,
        "{}",
        aims(&harness).1
    );
    pad(&mut harness, GamepadButton::East);
    let (_, spot) = aims(&harness);
    assert!(((spot - at(&harness)).length() - REACH).abs() < 0.1);
    // The stick alone does as well.
    point(&mut harness, ground);
    harness.step(2);
    push(&mut harness, GamepadAxis::RightStickX, -1.0);
    harness.step(2);
    assert!((aims(&harness).0 - Vec2::NEG_X).length() < 0.01);
    // A run saved so goes on by the mouse, whose it was before the load too.
    let saved = save::capture(harness.world()).expect("the run saves");
    push(&mut harness, GamepadAxis::RightStickX, 0.0);
    point(&mut harness, ground);
    harness.step(2);
    start_with(&mut harness, RunStart::from(saved));
    point(&mut harness, ground);
    harness.step(2);
    let (_, spot) = aims(&harness);
    assert!((spot - ground).length() < 1.5, "{spot}");
}

/// The keys take over from a pad before there is a cursor: he keeps the way
/// he had.
#[test]
fn with_no_cursor_yet_he_keeps_the_way_he_had() {
    let mut harness = on_pad();
    push(&mut harness, GamepadAxis::RightStickX, 1.0);
    harness.step(2);
    push(&mut harness, GamepadAxis::RightStickX, 0.0);
    harness.step(1);
    harness.tap_key(KeyCode::KeyQ);
    assert!((aims(&harness).0 - Vec2::X).length() < 0.05);
    let ground = at(&harness) + Vec2::new(-50.0, 20.0);
    point(&mut harness, ground);
    harness.step(2);
    assert!((aims(&harness).1 - ground).length() < 1.5);
}

#[test]
fn the_pads_buttons_use_his_four_slots_and_the_hud_names_them() {
    let mut harness = on_pad();
    harness.step(10);
    let keys = |harness: &UiHarness| {
        ["gun", "saw", "rite", "pit"].map(|slot| {
            hud_reads(harness, &format!("skills/{slot}"))
                .pop()
                .expect("its key")
        })
    };
    assert_eq!(keys(&harness), ["RB", "RT", "LB", "LT"]);
    let mut watch = Watch::default();
    set(&mut harness, "stamina", 10.0);
    for (button, skill) in [
        (GamepadButton::RightShoulder, "gun"),
        (GamepadButton::RightTrigger, "saw"),
        (GamepadButton::LeftShoulder, "litany"),
        (GamepadButton::LeftTrigger, "wrack"),
    ] {
        input(&mut harness).gamepad_button_down(GamepadId::new(0), button);
        let mut used = watch.step(&mut harness);
        input(&mut harness).gamepad_button_up(GamepadId::new(0), button);
        used.extend(watch.step(&mut harness));
        assert_eq!(used, [skill], "{button:?}");
        harness.step(4);
    }
    let ground = at(&harness) + Vec2::new(60.0, 0.0);
    point(&mut harness, ground);
    harness.step(10);
    assert_eq!(keys(&harness), ["Q", "RMB", "R", "F"]);
}

/// The eight ways, each a use at a point drawn there, as he walks east.
#[test]
fn his_strike_plays_by_his_aim_and_leaves_him_facing_it() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    let ways = ["e", "se", "s", "sw", "w", "nw", "n", "ne"];
    for (turn, way) in ways.iter().enumerate() {
        set(&mut harness, "stamina", 10.0);
        let view = Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4);
        let ground = Orientation::of(harness.world()).to_ground(view).normalize();
        let ground = at(&harness) + ground * 60.0;
        aim(&mut harness, ground);
        harness.step(1);
        harness.tap_action("skill_saw");
        let playing = |harness: &UiHarness| {
            let shown = harness.world().get::<CharacterAnimator>(sexton);
            let shown = shown.expect("his clips").playing();
            shown.map(|clips| format!("{clips:?}"))
        };
        let shown = playing(&harness).expect("a strike");
        assert!(
            shown.contains(&format!("sexton_strike_{way}\"")),
            "{way}: {shown}"
        );
        harness.step(24);
        assert_eq!(playing(&harness), None, "it ends");
        let faces = harness.world().get::<Facing>(sexton).expect("his facing");
        let seen = Orientation::of(harness.world()).to_view(faces.direction());
        assert!((seen.normalize() - view).length() < 0.45, "{way}: {seen}");
    }
    // The four rounds of the nails are one strike, over as soon as another.
    assert!(skills::choose(harness.world_mut(), "nails"));
    set(&mut harness, "supply", 6.0);
    harness.tap_action("skill_gun");
    assert!(
        harness
            .world()
            .get::<CharacterAnimator>(sexton)
            .expect("his")
            .playing()
            .is_some()
    );
    harness.step(22);
    assert_eq!(
        harness
            .world()
            .get::<CharacterAnimator>(sexton)
            .expect("his")
            .playing(),
        None
    );
}
