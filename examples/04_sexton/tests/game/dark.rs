//! Step 8a: the dark (SX49). One rule hides what stands unlit from the
//! Sexton, the people, the Warden and the foes alike, and a foe fights what
//! it senses and searches where it last sensed him.

use example_04_sexton::features::foes::HUNT;
use example_04_sexton::features::parish;
use tungsten::core::lighting::light_level;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{Entity, Position, Vec2};
use tungsten::kit::{Health, Mind, Navigator, Perception, TopDownMover};
use tungsten::testing::UiHarness;

use super::{
    at, foe, harness, keep, mend, player_entity, quiet_site, skip_to, start, step_until, to_site,
};

/// How far from him a test's foes start.
const OFF: f32 = 200.0;

/// Whether `seer`'s last look saw `seen`.
fn sees(harness: &UiHarness, seer: Entity, seen: Entity) -> bool {
    let sight = harness.world().get::<Perception>(seer);
    sight.expect("a sight").sees(seen)
}

/// How far `body` stands from `point`.
fn off(harness: &UiHarness, body: Entity, point: Vec2) -> f32 {
    let body = harness.world().get::<Position>(body).expect("a body");
    body.0.distance(point)
}

/// Him on the site's plain at 23:00, no foe there but a test's own.
fn night() -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    skip_to(&mut harness, 1, 23.0);
    keep(&mut harness);
    harness.step(2);
    harness
}

/// Steps `frames` with his health kept: the nearest `foe` came to him.
fn nearest(harness: &mut UiHarness, foe: Entity, frames: u32) -> f32 {
    let mut nearest = f32::MAX;
    for _ in 0..frames {
        mend(harness);
        harness.step(1);
        nearest = nearest.min(off(harness, foe, at(harness)));
    }
    nearest
}

/// The behaviour `foe`'s mind runs.
fn mind(harness: &UiHarness, foe: Entity) -> Option<String> {
    let mind = harness.world().get::<Mind>(foe).expect("a mind");
    mind.behaviour().map(str::to_owned)
}

/// Whether `foe`'s navigator is on.
fn walks(harness: &UiHarness, foe: Entity) -> bool {
    let navigator = harness.world().get::<Navigator>(foe);
    navigator.expect("a navigator").is_on()
}

fn luma([r, g, b]: [f32; 3]) -> f32 {
    r * 0.2126 + g * 0.7152 + b * 0.0722
}

/// The light under which every sight in the game sees near alone: one rule,
/// the same in each prefab that looks.
fn below() -> f32 {
    let rules = ["sexton", "person", "warden", "gaunt", "raider"].map(|id| {
        let text = std::fs::read_to_string(format!("assets/prefabs/{id}.json")).expect(id);
        let prefab: Value = text.parse().expect(id);
        prefab["components"]["perception"]["sight"]["dark"].clone()
    });
    assert!(rules.iter().all(|rule| *rule == rules[0]), "{rules:?}");
    rules[0]["below"].as_f64().expect("a light") as f32
}

#[test]
fn the_hours_numbers_keep_the_rule() {
    // By day all is lit, by night nothing is but by a lamp or the
    // engine's fire, his own lenses' light short of it.
    let mut harness = night();
    let light = parish::data(harness.world()).expect("the parish").light;
    let below = below();
    assert!(luma(light.day) > below && luma(light.night) < below);
    let own = light_level(harness.world(), at(&harness));
    assert!(own > 0.0, "his lenses light the ground at his feet");
    assert!(luma(light.night) + own < below, "{own}");
    foe(&mut harness, "lamp", Vec2::new(-60.0, 0.0));
    harness.step(1);
    let lit = light_level(harness.world(), at(&harness));
    assert!(luma(light.night) + lit > below, "{lit}");
}

#[test]
fn a_foe_comes_for_him_under_a_lamp_and_not_in_the_dark() {
    for (kind, near) in [("gaunt", 40.0), ("raider", 160.0)] {
        let mut harness = night();
        let dark = foe(&mut harness, kind, Vec2::new(OFF, 0.0));
        let came = nearest(&mut harness, dark, 300);
        assert!((came - OFF).abs() < 1.0, "{kind}: {came} in the dark");
        assert!(!sees(&harness, dark, player_entity(&harness)), "{kind}");

        foe(&mut harness, "lamp", Vec2::new(-20.0, 0.0));
        let came = nearest(&mut harness, dark, 300);
        assert!(came <= near, "{kind}: {came} under a lamp");
        assert!(sees(&harness, dark, player_entity(&harness)), "{kind}");
    }
}

#[test]
fn he_sees_a_raider_by_the_same_rule() {
    let mut harness = night();
    let sexton = player_entity(&harness);
    let raider = foe(&mut harness, "raider", Vec2::new(OFF, 0.0));
    harness.step(30);
    assert!(!sees(&harness, sexton, raider), "unlit");
    // The lamp beside the raider: he sees it, and it does not see him.
    foe(&mut harness, "lamp", Vec2::new(OFF + 20.0, 0.0));
    harness.step(30);
    assert!(sees(&harness, sexton, raider), "lit");
    assert!(!sees(&harness, raider, sexton), "he stands unlit");
}

#[test]
fn a_foe_searches_where_it_last_sensed_him_and_forgets() {
    for (kind, fight) in [("gaunt", "maul"), ("raider", "harry")] {
        // From three places in the half second between two of its choices.
        for wait in [0, 10, 20] {
            let mut harness = night();
            foe(&mut harness, "lamp", Vec2::new(-20.0, 0.0));
            let foe = foe(&mut harness, kind, Vec2::new(OFF, 0.0));
            harness.step(45 + wait);
            let (seen, sexton) = (at(&harness), player_entity(&harness));
            assert!(sees(&harness, foe, sexton), "{kind}");
            assert_eq!(mind(&harness, foe).as_deref(), Some(fight));
            teleport(harness.world_mut(), sexton, seen + Vec2::new(0.0, 250.0));
            let hunts = |harness: &UiHarness| mind(harness, foe).as_deref() == Some(HUNT);
            let mut gone = step_until(&mut harness, 105, "the hunt", hunts);
            gone += step_until(&mut harness, 300, "the search", |harness| {
                off(harness, foe, seen) <= 12.0
            });
            assert!(hunts(&harness), "{kind}: hunting as it comes there");
            // No behaviour for a frame is one ended, its next to come; the
            // navigator goes off with a choice that finds none.
            gone += step_until(&mut harness, 420, "forgetting him", |harness| {
                mind(harness, foe).is_none() && !walks(harness, foe)
            });
            assert!((330..=402).contains(&gone), "{kind}: {gone} frames");
            // It stands there, choice after choice.
            let stood = harness.world().get::<Position>(foe).expect("a foe").0;
            assert!(stood.distance(seen) <= 12.0, "{kind}: {stood}");
            for _ in 0..120 {
                harness.step(1);
                assert!(mind(&harness, foe).is_none() && !walks(&harness, foe));
            }
            assert!(off(&harness, foe, stood) < 1.0, "{kind}: it walked on");
        }
    }
}

#[test]
fn a_hunting_foe_that_sees_him_again_fights() {
    for (kind, fight) in [("gaunt", "maul"), ("raider", "harry")] {
        let mut harness = night();
        foe(&mut harness, "lamp", Vec2::new(-20.0, 0.0));
        let foe = foe(&mut harness, kind, Vec2::new(OFF, 0.0));
        harness.step(45);
        let (seen, sexton) = (at(&harness), player_entity(&harness));
        teleport(harness.world_mut(), sexton, seen + Vec2::new(0.0, 250.0));
        step_until(&mut harness, 105, "the hunt", |harness| {
            mind(harness, foe).as_deref() == Some(HUNT)
        });
        assert!(walks(&harness, foe), "{kind}");
        teleport(harness.world_mut(), sexton, seen);
        step_until(&mut harness, 60, "the fight", |harness| {
            mind(harness, foe).as_deref() == Some(fight)
        });
        assert!(!walks(&harness, foe), "{kind}: its pattern moves it");
    }
}

/// The cursor on the ground point `point`, for the next skill to aim at.
fn aim(harness: &mut UiHarness, point: Vec2) {
    let args = Value::from_iter([("at", vec![point.x, point.y])]);
    let read = super::probe(harness, "view", args);
    let axis = |i: usize| read["screen"][i].as_f64().expect("a screen point") as f32;
    harness.harness_mut().set_cursor(axis(0), axis(1));
    harness.step(1);
}

/// The sense by which `seer` last sensed anyone.
fn sense(harness: &UiHarness, seer: Entity) -> Option<&'static str> {
    let sight = harness.world().get::<Perception>(seer);
    let last = sight.expect("a sight").freshest();
    last.map(|last| last.sense().name())
}

/// `body` stands where it is put: its mind, its way and its mover off.
fn still(harness: &mut UiHarness, body: Entity) {
    let world = harness.world_mut();
    world.remove_component::<Mind>(body);
    world.remove_component::<Navigator>(body);
    world.remove_component::<TopDownMover>(body);
}

#[test]
fn a_shot_or_the_rite_in_the_dark_gives_him_away() {
    for (skill, away) in [("skill_gun", OFF), ("skill_pit", OFF / 2.0)] {
        let mut harness = night();
        let gaunt = foe(&mut harness, "gaunt", Vec2::new(0.0, away));
        harness.step(30);
        let stood = at(&harness);
        let sexton = player_entity(&harness);
        assert_eq!(sense(&harness, gaunt), None, "{skill}");
        // Away from it, at nothing.
        aim(&mut harness, stood + Vec2::new(100.0, 0.0));
        harness.tap_action(skill);
        harness.step(1);
        assert_eq!(sense(&harness, gaunt), Some("heard"), "{skill}");
        // Off to the side of its way there, so to follow him is to miss it.
        teleport(harness.world_mut(), sexton, stood + Vec2::new(-200.0, 0.0));
        step_until(&mut harness, 400, "where he stood", |harness| {
            off(harness, gaunt, stood) <= 12.0
        });
        assert_eq!(mind(&harness, gaunt).as_deref(), Some(HUNT), "{skill}");
        harness.step(60);
        assert!(off(&harness, gaunt, stood) <= 12.0, "{skill}: it stands");
    }
    // And one held at the farthest each strikes: struck, it has heard him.
    for (skill, away) in [("skill_gun", 342.0), ("skill_pit", 147.0)] {
        let mut harness = night();
        let gaunt = foe(&mut harness, "gaunt", Vec2::new(0.0, away));
        still(&mut harness, gaunt);
        harness.world_mut().insert(gaunt, Health::new(9.0));
        harness.step(30);
        let toward = at(&harness) + Vec2::new(0.0, 100.0);
        aim(&mut harness, toward);
        harness.tap_action(skill);
        step_until(&mut harness, 90, "the blow", |harness| {
            let health = harness.world().get::<Health>(gaunt);
            health.expect("its health").current() < 9.0
        });
        harness.step(1);
        assert_eq!(sense(&harness, gaunt), Some("heard"), "{skill} at {away}");
    }
}
