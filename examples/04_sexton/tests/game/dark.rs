//! Step 8a: the dark (SX49). One rule hides what stands unlit from the
//! Sexton, the people, the Warden and the foes alike; a foe fights what it
//! senses and searches where it last sensed him; and what he could not
//! see stays out of his notebook.

use example_04_sexton::features::annals::{
    self, ActRef, Annals, Cause, Draft, Event, How, Kind, Subject,
};
use example_04_sexton::features::foes::HUNT;
use example_04_sexton::features::harm::{self, LastHarm};
use example_04_sexton::features::notebook::{self, Notebook};
use example_04_sexton::features::parish;
use example_04_sexton::features::people::{Townsperson, people};
use tungsten::core::components::Light;
use tungsten::core::lighting::light_level;
use tungsten::core::physics::teleport;
use tungsten::core::save::{Saved, Value};
use tungsten::core::{Entity, Position, Transform, Vec2};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{
    Health, Mind, Navigator, Pattern, Perception, Tags, TopDownMover, make_act, meeting_of,
    use_advert,
};
use tungsten::testing::UiHarness;

use super::{
    at, foe, hale, harness, keep, mend, pass_to, player_entity, quiet_site, saved_as, set_value,
    sim_clock, skip_to, start, step_until, time_at, to_site,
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
    let rules = ["sexton", "person", "warden", "demon", "raider"].map(|id| {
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
    for (kind, near) in [("starveling", 40.0), ("raider", 160.0)] {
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
fn he_sees_a_foe_by_the_same_rule() {
    let mut harness = night();
    let sexton = player_entity(&harness);
    let demon = foe(&mut harness, "starveling", Vec2::new(OFF, 0.0));
    harness.step(30);
    assert!(!sees(&harness, sexton, demon), "unlit");
    // The lamp beside it: he sees it, and it does not see him.
    foe(&mut harness, "lamp", Vec2::new(OFF + 20.0, 0.0));
    harness.step(30);
    assert!(sees(&harness, sexton, demon), "lit");
    assert!(!sees(&harness, demon, sexton), "he stands unlit");
}

#[test]
fn a_raiders_lantern_shows_him_the_raider_and_the_raider_him_within_its_range() {
    let mut harness = night();
    let sexton = player_entity(&harness);
    let raider = foe(&mut harness, "raider", Vec2::new(OFF, 0.0));
    harness.step(30);
    assert!(sees(&harness, sexton, raider), "by its own lantern");
    assert!(!sees(&harness, raider, sexton), "too far to be lit by it");
    // At the far end of the range it keeps, he stands in its light.
    let world = harness.world_mut();
    world.remove_component::<Mind>(raider);
    world.remove_component::<Pattern>(raider);
    world.remove_component::<Navigator>(raider);
    let near = at(&harness) + Vec2::new(130.0, 0.0);
    teleport(harness.world_mut(), raider, near);
    harness.step(30);
    assert!(sees(&harness, raider, sexton), "lit by its lantern");
}

#[test]
fn a_foe_searches_where_it_last_sensed_him_and_forgets() {
    for (kind, fight) in [("starveling", "maul"), ("raider", "harry")] {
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
    for (kind, fight) in [("starveling", "maul"), ("raider", "harry")] {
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
        let starveling = foe(&mut harness, "starveling", Vec2::new(0.0, away));
        harness.step(30);
        let stood = at(&harness);
        let sexton = player_entity(&harness);
        assert_eq!(sense(&harness, starveling), None, "{skill}");
        // Away from it, at nothing.
        aim(&mut harness, stood + Vec2::new(100.0, 0.0));
        harness.tap_action(skill);
        harness.step(1);
        assert_eq!(sense(&harness, starveling), Some("heard"), "{skill}");
        // Off to the side of its way there, so to follow him is to miss it.
        teleport(harness.world_mut(), sexton, stood + Vec2::new(-200.0, 0.0));
        step_until(&mut harness, 400, "where he stood", |harness| {
            off(harness, starveling, stood) <= 12.0
        });
        assert_eq!(mind(&harness, starveling).as_deref(), Some(HUNT), "{skill}");
        harness.step(60);
        assert!(
            off(&harness, starveling, stood) <= 12.0,
            "{skill}: it stands"
        );
    }
    // And one held at the farthest each strikes: struck, it has heard him.
    for (skill, away) in [("skill_gun", 342.0), ("skill_pit", 147.0)] {
        let mut harness = night();
        let starveling = foe(&mut harness, "starveling", Vec2::new(0.0, away));
        still(&mut harness, starveling);
        hale(&mut harness, starveling, 9.0);
        harness.step(30);
        let toward = at(&harness) + Vec2::new(0.0, 100.0);
        aim(&mut harness, toward);
        harness.tap_action(skill);
        step_until(&mut harness, 90, "the blow", |harness| {
            let health = harness.world().get::<Health>(starveling);
            health.expect("its health").current() < 9.0
        });
        harness.step(1);
        assert_eq!(
            sense(&harness, starveling),
            Some("heard"),
            "{skill} at {away}"
        );
    }
}

/// The town at `hour`, every townsperson where they are put, him and the
/// first of them at `him` and `beside` it.
fn town(hour: f64, him: Vec2) -> (UiHarness, Vec<Entity>) {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let fed = parish::engine(harness.world()).expect("the engine");
    set_value(&mut harness, fed, "tallow", 10.0);
    let all: Vec<Entity> = people(harness.world())
        .into_iter()
        .map(|(_, it)| it)
        .collect();
    for &person in &all {
        still(&mut harness, person);
    }
    for hour in [13.0, hour] {
        skip_to(&mut harness, 1, hour);
        keep(&mut harness);
        let engine = parish::engine(harness.world()).expect("the engine");
        set_value(&mut harness, engine, "tallow", 10.0);
    }
    for &person in &all {
        for need in ["food", "rest", "mood"] {
            set_value(&mut harness, person, need, 0.9);
        }
    }
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, him);
    harness.step(30);
    (harness, all)
}

/// The far corner no lamp lights.
const CORNER: Vec2 = Vec2::new(112.0, 1424.0);

fn entries(harness: &UiHarness) -> Vec<(u32, How)> {
    let notebook = harness.world().resource::<Notebook>();
    let entries = notebook.entries.iter();
    entries.map(|entry| (entry.event, entry.how)).collect()
}

fn last(harness: &UiHarness, kind: Kind) -> Event {
    let annals = harness.world().resource::<Annals>();
    let last = annals.of(kind).last().cloned();
    last.unwrap_or_else(|| panic!("no {kind:?}"))
}

fn lamp(harness: &mut UiHarness, at: Vec2) -> Entity {
    let him = super::at(harness);
    let lamp = foe(harness, "lamp", at - him);
    harness.step(30);
    lamp
}

#[test]
fn what_the_dark_hides_makes_no_entry_until_a_light_or_a_step_shows_it() {
    let (mut harness, all) = town(22.0, CORNER);
    let sexton = player_entity(&harness);
    let marked = all[0];
    teleport(harness.world_mut(), marked, CORNER + Vec2::new(120.0, 0.0));
    set_value(&mut harness, marked, "corruption", 0.55);
    harness.step(90);
    let marks = last(&harness, Kind::Stage);
    assert_eq!(marks.detail, "corruption.1");
    assert!(!sees(&harness, sexton, marked));
    assert_eq!(entries(&harness), [], "the marks, unlit");
    lamp(&mut harness, CORNER + Vec2::new(130.0, 10.0));
    harness.step(60);
    assert_eq!(entries(&harness), [(marks.id, How::Saw)], "lit");

    // Another, turned in the dark 140 px the other way, and walked up to.
    let other = all[1];
    teleport(harness.world_mut(), other, CORNER + Vec2::new(0.0, -140.0));
    let id = harness.world().get::<Saved>(other).expect("saved").id().0;
    set_value(&mut harness, other, "corruption", 0.8);
    harness.step(90);
    let turn = last(&harness, Kind::Stage);
    assert_eq!(turn.detail, "corruption.2");
    let turned = saved_as(&harness, id, "team.turned").expect("the turned");
    assert!(!sees(&harness, sexton, turned));
    assert_eq!(entries(&harness).len(), 1, "the turned, unlit");
    teleport(harness.world_mut(), sexton, CORNER + Vec2::new(0.0, -100.0));
    harness.step(60);
    assert_eq!(entries(&harness)[1..], [(turn.id, How::Saw)], "at his feet");
}

#[test]
fn marks_borne_between_two_of_his_looks_are_seen_and_named() {
    let mut between = 0;
    for wait in [0, 3, 6, 9] {
        let (mut harness, all) = town(22.0, CORNER);
        lamp(&mut harness, CORNER + Vec2::new(130.0, 10.0));
        harness.step(wait);
        let (sexton, marked) = (player_entity(&harness), all[0]);
        teleport(harness.world_mut(), marked, CORNER + Vec2::new(120.0, 0.0));
        set_value(&mut harness, marked, "corruption", 0.55);
        step_until(&mut harness, 30, "the marks' entry", |harness| {
            !entries(harness).is_empty()
        });
        between += u32::from(!sees(&harness, sexton, marked));
        let marks = last(&harness, Kind::Stage);
        assert_eq!(entries(&harness), [(marks.id, How::Saw)], "{wait}");
        let row = notebook::rows(harness.world()).remove(0);
        assert!(row.line.contains(&marks.subject.name), "{}", row.line);
    }
    assert!(between > 0, "one came before his next look");
}

/// The first of the town's lamps' ground point.
fn a_lamp(harness: &UiHarness) -> Vec2 {
    let mut lamps = harness.world().query::<(&Tags, &Transform)>();
    let lamp = lamps.find(|(tags, _)| tags.has(parish::LAMP));
    lamp.expect("a lamp").1.position
}

/// `tallow` left in the engine.
fn burn(harness: &mut UiHarness, tallow: f64) {
    let engine = parish::engine(harness.world()).expect("the engine");
    set_value(harness, engine, "tallow", tallow);
}

#[test]
fn lamps_that_fail_in_his_sight_make_the_entry() {
    // At each step between two of his looks: the tallow gone at once, at one
    // step a frame, at ten and a step after he wakes, his last look one from
    // before; and burnt out by the hour.
    for (speed, slept, left) in [
        (1.0, false, 0.0),
        (10.0, false, 0.0),
        (1.0, true, 0.0),
        (1.0, false, 0.001),
    ] {
        for wait in 0..12 {
            let (mut harness, _) = town(20.0, CORNER);
            let sexton = player_entity(&harness);
            let by = a_lamp(&harness) + Vec2::new(0.0, 100.0);
            teleport(harness.world_mut(), sexton, by);
            harness.step(30 + wait);
            if slept {
                let until = time_at(&harness, 1, 22.0);
                pass_to(&mut harness, until);
                harness.step(1);
            }
            SimClock::set_speed(harness.world_mut(), speed);
            burn(&mut harness, left);
            harness.step(6);
            let dark = last(&harness, Kind::Lamps);
            let entries = entries(&harness);
            let seen = entries.contains(&(dark.id, How::Saw));
            assert!(seen, "{speed}, {slept}, {left}, {wait}: {entries:?}");
        }
    }
}

#[test]
fn lamps_that_fail_as_he_sleeps_make_none_until_he_finds_one_dark() {
    // 100 px from a lamp he saw lit: an hour's skip from each step of the
    // half second between two of his looks for what stands, a stale look of
    // his lasting two of them, and one of five minutes.
    for (tallow, minutes, waits) in [(0.3, 60, 0..30), (0.02, 5, 0..1)] {
        for wait in waits {
            let (mut harness, _) = town(20.0, CORNER);
            let sexton = player_entity(&harness);
            let near = a_lamp(&harness);
            teleport(harness.world_mut(), sexton, near + Vec2::new(0.0, 100.0));
            harness.step(30 + wait);
            burn(&mut harness, tallow);
            let until = sim_clock(&harness).now() + minutes * 60_000;
            pass_to(&mut harness, until);
            keep(&mut harness);
            harness.step(60);
            let dark = last(&harness, Kind::Lamps);
            assert!(dark.at < until);
            assert_eq!(entries(&harness), [], "{minutes} minutes, {wait}");
            teleport(harness.world_mut(), sexton, near + Vec2::new(0.0, 36.0));
            harness.step(60);
            assert_eq!(entries(&harness), [(dark.id, How::Saw)]);
        }
    }
}

#[test]
fn marks_borne_as_he_slept_into_the_dark_make_none() {
    // By day he sees them, 120 px off; they bear the marks as he sleeps to
    // the night, and the act is made as he wakes. The light he wakes to is
    // due before the first step's looks, whichever of the 12 steps between
    // two of his that is, and at ten steps a frame before the second's.
    for (speed, wait) in [1.0, 10.0]
        .into_iter()
        .flat_map(|it| (0..12).map(move |at| (it, at)))
    {
        let (mut harness, all) = town(17.5, CORNER);
        let (sexton, marked) = (player_entity(&harness), all[0]);
        teleport(harness.world_mut(), marked, CORNER + Vec2::new(120.0, 0.0));
        set_value(&mut harness, marked, "corruption", 0.499);
        harness.step(30 + wait);
        assert!(sees(&harness, sexton, marked), "by day");
        SimClock::set_speed(harness.world_mut(), speed);
        let until = time_at(&harness, 1, 23.0);
        pass_to(&mut harness, until);
        keep(&mut harness);
        harness.step(12);
        let seen = sees(&harness, sexton, marked);
        assert!(!seen, "{speed}, {wait}: a look since, by the day's light");
        harness.step(78);
        let marks = last(&harness, Kind::Stage);
        assert_eq!(marks.detail, "corruption.1");
        assert!(marks.at < until && !sees(&harness, sexton, marked));
        assert_eq!(entries(&harness), [], "{speed}, {wait}");
    }
}

/// `subject`'s marks at `now`, by the dark, `act` theirs where they made one.
fn marks(now: u64, subject: Subject, act: Option<ActRef>) -> Draft {
    Draft {
        at: now,
        kind: Kind::Stage,
        subject,
        detail: "corruption.1".to_owned(),
        causes: vec![Cause {
            word: "the dark".to_owned(),
            amount: None,
            event: None,
        }],
        public: true,
        act,
    }
}

#[test]
fn what_is_done_to_him_in_the_dark_is_felt_and_names_nobody() {
    for lit in [false, true] {
        let (mut harness, all) = town(22.0, CORNER);
        let sexton = player_entity(&harness);
        let other = all[0];
        teleport(harness.world_mut(), other, CORNER + Vec2::new(120.0, 0.0));
        if lit {
            lamp(&mut harness, CORNER + Vec2::new(130.0, 10.0));
        }
        harness.step(30);
        assert_eq!(sees(&harness, sexton, other), lit);
        let subject = annals::subject(harness.world(), other);
        let now = sim_clock(&harness).now();
        let world = harness.world_mut();
        assert!(make_act(world, "heresy", other, Some(sexton)));
        let act = ActRef {
            id: "heresy".to_owned(),
            at: now,
        };
        let draft = marks(now, subject.clone(), Some(act));
        let event = annals::record(world, draft).expect("recorded");
        harness.step(4);
        let how = if lit { How::Saw } else { How::Felt };
        assert_eq!(entries(&harness), [(event, how)], "lit {lit}");
        let row = notebook::rows(harness.world()).remove(0);
        assert_eq!(row.line.contains(&subject.name), lit, "{}", row.line);
        assert_eq!(row.because.contains("the dark"), lit, "{}", row.because);
    }
    // One of his own keeps its name and its causes, though the parish has
    // another word for him since.
    let (mut harness, _) = town(22.0, CORNER);
    let him = Subject {
        name: "the sacristan".to_owned(),
        ..annals::subject(harness.world(), player_entity(&harness))
    };
    let now = sim_clock(&harness).now();
    let world = harness.world_mut();
    let event = annals::record(world, marks(now, him, None)).expect("recorded");
    assert!(annals::reach(world, event, now, How::Felt, None));
    let row = notebook::rows(harness.world()).remove(0);
    assert!(row.line.contains("The sacristan"), "{}", row.line);
    assert!(row.because.contains("the dark"), "{}", row.because);
}

#[test]
fn a_shot_out_of_the_dark_names_nobody() {
    for lit in [false, true] {
        let mut harness = night();
        let sexton = player_entity(&harness);
        foe(&mut harness, "lamp", Vec2::new(-20.0, 0.0));
        let raider = foe(&mut harness, "raider", Vec2::new(OFF, 0.0));
        if !lit {
            // Its lantern is out.
            harness.world_mut().remove_component::<Light>(raider);
        }
        step_until(&mut harness, 600, "a hit", |harness| {
            harness.world().get_resource::<LastHarm>().is_some()
        });
        assert_eq!(sees(&harness, sexton, raider), lit);
        let last = harness.world().resource::<LastHarm>();
        assert_eq!(last.kinds, ["shot"]);
        assert_eq!(last.by.as_deref(), lit.then_some("kind.raider"));
        let shown = harm::shown(harness.world()).expect("fresh");
        assert_eq!(shown.contains("raider"), lit, "{shown}");
        harness.step(12);
        let line = super::hud_reads(&harness, "foot").swap_remove(0);
        assert_eq!(line.contains("raider"), lit, "{line}");
    }
}

#[test]
fn a_death_he_did_not_see_is_told_at_a_meeting() {
    let (mut harness, all) = town(22.0, CORNER);
    let sexton = player_entity(&harness);
    let (dead, teller) = (all[0], all[1]);
    let place = super::town_place(&harness, "square");
    teleport(harness.world_mut(), dead, place);
    tungsten::kit::damage(harness.world_mut(), dead, 99.0);
    harness.step(60);
    let death = last(&harness, Kind::Death);
    assert_eq!(entries(&harness), []);
    let beside = at(&harness) + Vec2::new(40.0, 0.0);
    teleport(harness.world_mut(), teller, beside);
    harness.step(1);
    use_advert(harness.world_mut(), sexton, "greet", teller).expect("the meeting begins");
    assert!(meeting_of(harness.world(), sexton).is_some());
    harness.step(3);
    assert_eq!(entries(&harness), [(death.id, How::Told)]);
    let name = harness
        .world()
        .get::<Townsperson>(teller)
        .expect("rolled")
        .name();
    let row = notebook::rows(harness.world()).remove(0);
    assert!(
        row.line.contains(&format!("told by {name}")),
        "{}",
        row.line
    );
}
