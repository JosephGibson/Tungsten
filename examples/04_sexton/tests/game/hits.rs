//! What a blow does beside its harm (SX14): the time it stops, its number
//! over whoever it lands on, the bars of the foe he struck last, and the
//! slots' two states of a skill he cannot use.

use example_04_sexton::features::hud::Hud;
use example_04_sexton::features::skills;
use tungsten::core::physics::teleport;
use tungsten::core::ui::{UiKey, Visibility};
use tungsten::core::{CameraController, Entity, Vec2};
use tungsten::kit::{
    CueListener, DamagePart, DamageRequest, HitStops, Mind, Navigator, Pattern, Tags, damage,
};
use tungsten::render::WorldLabelRun;
use tungsten::testing::UiHarness;

use super::skills::{Watch, famish, press, set};
use super::{at, foe, hale, harness, player_entity, quiet_site, start, step_until, to_site};

/// Him on a site with no foe but the test's, its pictures known.
fn out() -> UiHarness {
    let mut harness = harness();
    let harness_ = harness.harness_mut();
    harness_
        .note_sprite_sizes(example_04_sexton::game::MANIFEST)
        .expect("the manifest's pictures");
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    famish(&mut harness);
    set(&mut harness, "stamina", 10.0);
    harness
}

/// A starveling with nothing in its head at `off` from him, `health` to it.
fn dummy(harness: &mut UiHarness, off: Vec2, health: f32) -> Entity {
    let starveling = foe(harness, "starveling", off);
    let world = harness.world_mut();
    world.remove_component::<Mind>(starveling);
    world.remove_component::<Pattern>(starveling);
    world.remove_component::<Navigator>(starveling);
    hale(harness, starveling, health);
    starveling
}

/// The numbers drawn this frame.
fn numbers(harness: &UiHarness) -> Vec<WorldLabelRun> {
    let labels = &harness.harness().draw().expect("a frame").world_labels;
    let number = |label: &&WorldLabelRun| label.font_id == "grenze_semibold";
    labels.iter().filter(number).cloned().collect()
}

/// The bars that show, lit and dark, and how much of them does.
fn bars(harness: &UiHarness) -> (usize, usize, f32) {
    let root = harness.world().resource::<Hud>().bar;
    let tree = harness.tree();
    if tree.visibility(root) != Some(Visibility::Visible) {
        return (0, 0, 0.0);
    }
    let row = tree.find_key(root, UiKey::new("bars")).expect("its bars");
    let looks = tree.children(row).iter().map(|&bar| {
        let bar = tree.children(bar).first().copied().unwrap_or(bar);
        tree.look(bar).unwrap_or_default().to_owned()
    });
    let looks: Vec<String> = looks.collect();
    let lit = looks.iter().filter(|look| *look == "foe_bar").count();
    (lit, looks.len() - lit, tree.opacity(root).unwrap_or(1.0))
}

#[test]
fn a_blow_stops_both_and_a_foes_stops_nothing_of_his() {
    let mut harness = out();
    let sexton = player_entity(&harness);
    let starveling = dummy(&mut harness, Vec2::new(26.0, 0.0), 9.0);
    harness.step(2);
    let mut watch = Watch::default();
    let ahead = at(&harness) + Vec2::new(60.0, 0.0);
    assert_eq!(press(&mut harness, &mut watch, "skill_saw", ahead), ["saw"]);
    let stopped = |harness: &UiHarness, entity: Entity| {
        harness.world().resource::<HitStops>().is_stopped(entity)
    };
    assert!(stopped(&harness, sexton) && stopped(&harness, starveling));
    harness.step(6);
    assert!(!stopped(&harness, sexton) && !stopped(&harness, starveling));
    // His shot stops the foe alone, and a foe's blow nobody.
    assert_eq!(press(&mut harness, &mut watch, "skill_gun", ahead), ["gun"]);
    let mut shot = false;
    for _ in 0..20 {
        shot |= stopped(&harness, starveling);
        assert!(!stopped(&harness, sexton));
        harness.step(1);
    }
    assert!(shot);
    let claw = DamagePart::new(0.5).with_tags(Tags::new(["claw"]));
    let claw = DamageRequest::from_parts(sexton, [claw]).with_source(starveling);
    claw.apply(harness.world_mut());
    for _ in 0..4 {
        harness.step(1);
        assert!(!stopped(&harness, sexton) && !stopped(&harness, starveling));
    }
    // What burns or starves him stops nobody, and shakes nothing.
    damage(harness.world_mut(), sexton, 1.0);
    harness.step(1);
    assert!(!stopped(&harness, sexton));
    let camera = harness.world().resource::<CameraController>();
    assert!(camera.shake_max_offset.length() > 0.0 && camera.shake_frequency_hz > 0.0);
    assert!(harness.world().has_resource::<CueListener>());
}

#[test]
fn a_number_rises_over_whoever_is_struck_while_the_settings_have_it() {
    let mut harness = out();
    let _ = dummy(&mut harness, Vec2::new(26.0, 0.0), 9.0);
    harness.step(2);
    let mut watch = Watch::default();
    let ahead = at(&harness) + Vec2::new(60.0, 0.0);
    press(&mut harness, &mut watch, "skill_saw", ahead);
    harness.step(1);
    let first = numbers(&harness);
    assert_eq!(first.len(), 1);
    assert_eq!(
        (first[0].content.as_str(), first[0].color[2] > 200),
        ("2", true)
    );
    assert!(first[0].outline.is_some(), "{:?}", first[0]);
    harness.step(20);
    let later = numbers(&harness);
    assert!(later[0].position[1] < first[0].position[1] && later[0].color[3] < 255);
    harness.step(40);
    assert!(numbers(&harness).is_empty());
    // One on him is red; hunger, which nobody dealt, has none.
    let _ = foe(&mut harness, "starveling", Vec2::new(20.0, 0.0));
    let red = (0..240).any(|_| {
        harness.step(1);
        numbers(&harness).iter().any(|number| number.color[2] < 120)
    });
    assert!(red);
    quiet_site(&mut harness);
    harness.step(60);
    let sexton = player_entity(&harness);
    damage(harness.world_mut(), sexton, 0.5);
    harness.step(2);
    assert!(numbers(&harness).is_empty());
    // Off in the settings, none.
    let options = harness
        .world_mut()
        .resource_mut::<example_04_sexton::shell::options::GameOptions>();
    options.damage_numbers = false;
    let _ = dummy(&mut harness, Vec2::new(26.0, 0.0), 9.0);
    set(&mut harness, "stamina", 10.0);
    press(&mut harness, &mut watch, "skill_saw", ahead);
    harness.step(2);
    assert!(numbers(&harness).is_empty());
}

#[test]
fn the_foe_he_struck_last_shows_its_health_while_he_sees_it() {
    let mut harness = out();
    let near = dummy(&mut harness, Vec2::new(26.0, 0.0), 5.0);
    let _ = dummy(&mut harness, Vec2::new(-26.0, 0.0), 3.0);
    harness.step(12);
    assert_eq!(bars(&harness), (0, 0, 0.0), "none is struck");
    let mut watch = Watch::default();
    let here = at(&harness);
    press(
        &mut harness,
        &mut watch,
        "skill_saw",
        here + Vec2::new(60.0, 0.0),
    );
    harness.step(30);
    assert_eq!(bars(&harness), (3, 2, 1.0));
    // Another struck: its own, at once.
    press(
        &mut harness,
        &mut watch,
        "skill_saw",
        here - Vec2::new(60.0, 0.0),
    );
    step_until(&mut harness, 30, "the other's bars", |harness| {
        let share = bars(harness).2;
        share > 0.0 && share < 1.0
    });
    let (lit, dark, _) = bars(&harness);
    assert_eq!((lit, dark), (1, 2));
    harness.step(30);
    assert_eq!(bars(&harness), (1, 2, 1.0));
    // Struck again, and killed: gone.
    press(
        &mut harness,
        &mut watch,
        "skill_saw",
        here - Vec2::new(60.0, 0.0),
    );
    harness.step(40);
    assert_eq!(bars(&harness).2, 0.0);
    // Out of his sight, gone.
    set(&mut harness, "stamina", 10.0);
    press(
        &mut harness,
        &mut watch,
        "skill_saw",
        here + Vec2::new(60.0, 0.0),
    );
    harness.step(30);
    assert_eq!(bars(&harness), (1, 4, 1.0));
    teleport(harness.world_mut(), near, here + Vec2::new(0.0, 300.0));
    harness.step(40);
    assert_eq!(bars(&harness).2, 0.0);
}

#[test]
fn whoever_he_strikes_shows_its_own_bars_at_once() {
    let mut harness = out();
    let sexton = player_entity(&harness);
    let foes = [(26.0, 9), (-26.0, 7)];
    let foes = foes.map(|(off, points)| {
        let foe = dummy(&mut harness, Vec2::new(off, 0.0), points as f32);
        (foe, points)
    });
    // One and the other, at each frame of the tenth of a second the HUD
    // reads its files by.
    for turn in 0..8 {
        harness.step(30 + turn as u32);
        let (foe, points) = foes[turn % 2];
        let blow = DamageRequest::new(foe, 0.25).with_source(sexton);
        blow.apply(harness.world_mut());
        harness.step(2);
        let (lit, dark, share) = bars(&harness);
        assert!(share > 0.0);
        assert_eq!(lit + dark, points, "turn {turn}");
    }
}

#[test]
fn a_slot_cools_from_the_foot_up_and_is_amber_while_its_part_is_locked() {
    let mut harness = out();
    skills::systems::put(harness.world_mut(), "scythe").expect("his");
    harness.step(8);
    let part = |harness: &UiHarness, key: &str| {
        let hud = harness.world().resource::<Hud>();
        let found = harness
            .tree()
            .find_key(hud.root, UiKey::new(&format!("skills/saw/{key}")));
        found.expect("a part of its window")
    };
    let dark = |harness: &UiHarness| {
        let cut = part(harness, "lit");
        harness.tree().translation(cut).expect("a node").y / 42.0
    };
    assert_eq!(dark(&harness), 0.0);
    let mut watch = Watch::default();
    let here = at(&harness);
    press(
        &mut harness,
        &mut watch,
        "skill_saw",
        here + Vec2::new(60.0, 0.0),
    );
    assert!(dark(&harness) > 0.95, "{}", dark(&harness));
    harness.step(30);
    assert!((dark(&harness) - 0.5).abs() < 0.06, "{}", dark(&harness));
    harness.step(40);
    assert_eq!(dark(&harness), 0.0);
    // His right arm too hot: the frame says so, through the press as well.
    let sexton = player_entity(&harness);
    let tags = harness
        .world_mut()
        .get_mut::<Tags>(sexton)
        .expect("his tags");
    let _ = tags.insert("hot.arm_right");
    harness.step(8);
    let look = |harness: &UiHarness| {
        let window = part(harness, "window");
        harness.tree().look(window).unwrap_or_default().to_owned()
    };
    assert_eq!(look(&harness), "skill_hot");
}
