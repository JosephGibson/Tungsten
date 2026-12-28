//! The spiral's storyteller: an edict, the dread and the spoiled tallow, each
//! enacted at its firing through a ticked hour, a slept night and a road.
//! `edicts` holds the eight's coming and lifting.

use example_04_sexton::features::annals::{Annals, Event, Kind};
use example_04_sexton::features::law;
use example_04_sexton::features::parish;
use example_04_sexton::features::purge;
use example_04_sexton::features::sexton::LastSleep;
use example_04_sexton::features::sexton::sleep::SLEEP;
use example_04_sexton::features::spiral;
use example_04_sexton::shell::{Difficulty, RunStart};
use tungsten::core::save::Value;
use tungsten::kit::sim::{SimClock, SkipReason, Storyteller};
use tungsten::kit::{Flags, SmartObject, reservation_of};
use tungsten::testing::UiHarness;

use super::{
    district, holder_of, pass_to, player_entity, press_at, probe, set_value, sim_clock, skip_to,
    start, start_with, step_until, time_at, unpost, value,
};

/// The storyteller's firings, oldest first: each check's time and event.
fn fired(harness: &UiHarness) -> Vec<(u64, String)> {
    let teller = harness.world().resource::<Storyteller>();
    teller
        .log()
        .map(|firing| (firing.at(), firing.event().to_owned()))
        .collect()
}

/// The firings of `event`.
pub fn fired_as(harness: &UiHarness, event: &str) -> Vec<u64> {
    let all = fired(harness).into_iter();
    all.filter(|(_, fired)| fired == event)
        .map(|(at, _)| at)
        .collect()
}

/// The storyteller's firing of the edict on the forbidden powers, the one
/// edict its points pay for.
const EDICT: &str = "enact_pit";

/// Whether that edict stands.
fn edict(harness: &UiHarness) -> bool {
    law::in_force(harness.world(), "pit")
}

/// Has every edict but `open` stand and a purge called, each by its flag
/// alone, so no firing is theirs.
pub fn stand(harness: &mut UiHarness, open: Option<&str>) {
    let ids = law::edicts(harness.world()).map(|(id, _)| id.to_owned());
    let ids: Vec<String> = ids.filter(|id| Some(id.as_str()) != open).collect();
    let flags = harness.world_mut().resource_mut::<Flags>();
    for id in ids {
        flags.set(&law::flag(&id), true);
    }
    flags.set(purge::CALLED, true);
}

/// The annals' events of `kind`.
fn events(harness: &UiHarness, kind: Kind) -> Vec<Event> {
    let annals = harness.world().resource::<Annals>();
    annals.of(kind).cloned().collect()
}

/// A world hour, in world milliseconds.
fn hour(harness: &UiHarness) -> u64 {
    time_at(harness, 1, 8.0) - time_at(harness, 1, 7.0)
}

/// The district's discord set to `to`, and the engine's tallow to full.
pub fn hold(harness: &mut UiHarness, to: f64) {
    let district = district(harness);
    set_value(harness, district, "discord", to);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(harness, engine, "tallow", 10.0);
}

/// A fresh run passed to `hour` on `day` half a day at a time, the
/// district held at a discord of 0.1 and the engine fed at each stop: the
/// storyteller banks its points, and nothing fires.
pub fn banked(day: u32, hour: f64) -> UiHarness {
    let mut harness = super::harness();
    start(&mut harness);
    harness.step(2);
    let until = time_at(&harness, day, hour);
    let half = 12 * self::hour(&harness);
    while sim_clock(&harness).now() < until {
        hold(&mut harness, 0.1);
        super::keep(&mut harness);
        let stop = (sim_clock(&harness).now() + half).min(until);
        pass_to(&mut harness, stop);
        harness.step(1);
    }
    hold(&mut harness, 0.1);
    assert_eq!(fired(&harness), [], "nothing fires at a discord of 0.1");
    harness
}

/// Ticks at ten steps a frame until `done`, at most `hours` world hours.
pub fn tick_until(
    harness: &mut UiHarness,
    hours: u64,
    what: &str,
    done: impl Fn(&UiHarness) -> bool,
) {
    let frames = (hours * hour(harness) / sim_clock(harness).step_ms() / 10) as u32 + 1;
    SimClock::set_speed(harness.world_mut(), 10.0);
    step_until(harness, frames, what, done);
    SimClock::set_speed(harness.world_mut(), 1.0);
}

#[test]
fn the_edict_is_enacted_once_the_district_darkens() {
    // Two days at 0.1: no firing. At 0.25, within three hours the edict.
    let mut harness = banked(3, 6.0);
    assert!(!edict(&harness));
    hold(&mut harness, 0.25);
    stand(&mut harness, Some("pit"));
    let set = sim_clock(&harness).now();
    tick_until(&mut harness, 3, "the edict", edict);
    let log = fired(&harness);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0].1, EDICT);
    assert!(set < log[0].0 && log[0].0 <= set + 3 * hour(&harness));
    let edicts = events(&harness, Kind::Edict);
    assert_eq!(edicts.len(), 1, "{edicts:?}");
    let event = &edicts[0];
    assert_eq!(
        (event.at, event.detail.as_str(), event.public),
        (log[0].0, "edict.pit", true)
    );
    assert_eq!(event.subject.name, "the law");
    assert_eq!(event.causes.len(), 1);
    assert_eq!(event.causes[0].word, "the district's discord");
    let level = event.causes[0].amount.expect("the district's level");
    assert!((level - 0.25).abs() < 0.01, "{level}");
    // Its cue has played, a step late: the probe counts it.
    harness.step(2);
    let read = probe(&harness, "spiral", Value::Null);
    assert_eq!(read["fired"]["edict"], 1);
    let law = probe(&harness, "law", Value::Null);
    assert_eq!(law["in_force"]["pit"], log[0].0);
    // No second firing in the next day: the flag holds the edict off.
    for _ in 0..2 {
        hold(&mut harness, 0.25);
        let stop = sim_clock(&harness).now() + 12 * hour(&harness);
        pass_to(&mut harness, stop);
        harness.step(1);
    }
    assert_eq!(fired(&harness), log);
    assert_eq!(events(&harness, Kind::Edict).len(), 1);

    // A day passed, with no step between: the flag is set inside the
    // pass, so the next check does not fire the edict again.
    let mut harness = banked(4, 6.0);
    hold(&mut harness, 0.25);
    stand(&mut harness, Some("pit"));
    let dusk = time_at(&harness, 4, 18.0);
    pass_to(&mut harness, dusk);
    assert!(edict(&harness));
    let log = fired(&harness);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0].1, EDICT);
    assert!(log[0].0 < dusk);
    assert_eq!(events(&harness, Kind::Edict).len(), 1);

    // A firing on the pass's own end is enacted before it returns.
    let mut harness = banked(3, 6.0);
    hold(&mut harness, 0.25);
    stand(&mut harness, Some("pit"));
    let check = harness.world().resource::<Storyteller>().next_check();
    let passed = spiral::pass(harness.world_mut(), check, &[]).expect("the skip runs");
    assert_eq!((passed.reached, passed.reason), (check, SkipReason::Until));
    assert!(edict(&harness));
    assert_eq!(fired(&harness), [(check, EDICT.to_owned())]);

    // A New Game after it: no edict, no firing, nothing counted.
    let fresh = RunStart {
        difficulty: Difficulty::Normal,
        save: None,
    };
    start_with(&mut harness, fresh);
    harness.step(2);
    assert!(!edict(&harness));
    assert_eq!(fired(&harness), []);
    let read = probe(&harness, "spiral", Value::Null);
    assert_eq!(read["fired"]["edict"], 0);
}

/// A fresh run at 18:00 with the district at a discord of 0.35 and the
/// engine fed: its cook's save ID.
fn dusk(harness: &mut UiHarness) -> u64 {
    start(harness);
    skip_to(harness, 1, 18.0);
    hold(harness, 0.35);
    holder_of(harness, "cook").0
}

/// The townsperson saved as `id`'s mood.
fn mood_of(harness: &UiHarness, id: u64) -> f64 {
    let person = super::saved_as(harness, id, "team.town").expect("the townsperson");
    value(harness, person, "mood")
}

#[test]
fn dread_comes_by_night_slept_or_ticked() {
    // Ticked: one dread in the night, a townsperson's mood down by it at
    // the step after.
    let mut ticked = super::harness();
    let id = dusk(&mut ticked);
    let dawn = time_at(&ticked, 2, 6.0);
    let night = time_at(&ticked, 1, 20.0);
    SimClock::set_speed(ticked.world_mut(), 10.0);
    let mut fell = None;
    while sim_clock(&ticked).now() < dawn - 480 * sim_clock(&ticked).step_ms() {
        let before = (fired(&ticked).len(), mood_of(&ticked, id));
        ticked.step(1);
        if before.0 == 0 && !fired(&ticked).is_empty() {
            fell = Some(before.1 - mood_of(&ticked, id));
        }
    }
    SimClock::set_speed(ticked.world_mut(), 1.0);
    super::tick_to(&mut ticked, dawn);
    let fell = fell.expect("a firing in the night");
    assert!((fell - 0.2).abs() < 0.02, "{fell}");
    let log = fired(&ticked);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0].1, spiral::DREAD);
    assert!(night < log[0].0 && log[0].0 < dawn, "{}", log[0].0);

    // Slept by his cot: the same firing, at the same time, and at 06:00
    // the same mood, which a consequence held to the waking would not
    // give.
    let mut slept = super::harness();
    assert_eq!(dusk(&mut slept), id);
    skip_to(&mut slept, 1, 22.5);
    slept.step(120);
    let sexton = player_entity(&slept);
    set_value(&mut slept, sexton, "food", 0.8);
    set_value(&mut slept, sexton, "rest", 0.2);
    let cot = {
        let world = slept.world();
        let held: Vec<_> = example_04_sexton::features::people::people(world)
            .into_iter()
            .filter_map(|(_, person)| reservation_of(world, person))
            .map(|place| place.object())
            .collect();
        let cots = world.query::<(tungsten::core::Entity, &SmartObject)>();
        cots.filter(|(_, smart)| smart.advert(SLEEP).is_some())
            .map(|(cot, _)| cot)
            .find(|cot| !held.contains(cot))
            .expect("a free cot")
    };
    assert_eq!(fired(&slept), []);
    press_at(&mut slept, cot, SLEEP);
    let last = slept.world().get_resource::<LastSleep>().copied();
    let last = last.expect("the press slept him").0;
    assert_eq!((last.reached, last.reason), (dawn, SkipReason::Until));
    assert_eq!(fired(&slept), log);
    let (slept_mood, ticked_mood) = (mood_of(&slept, id), mood_of(&ticked, id));
    assert!(
        (slept_mood - ticked_mood).abs() < 0.01,
        "{slept_mood} slept, {ticked_mood} ticked"
    );
}

/// A run banked to day 6's 08:00, enough for the spoil, then every edict
/// in force and the district at a discord of 0.45 with no stoker at the
/// engine and 2 tallow in it.
fn spoiling() -> UiHarness {
    let mut harness = banked(6, 8.0);
    unpost(&mut harness, "stoker");
    hold(&mut harness, 0.45);
    stand(&mut harness, None);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(&mut harness, engine, "tallow", 2.0);
    harness
}

#[test]
fn spoiled_tallow_stops_the_engine_and_says_why() {
    // Ticked: within the day a spoil, the tallow gone by it, the engine's
    // event worded for it.
    let mut ticked = spoiling();
    let engine = parish::engine(ticked.world()).expect("the town's engine");
    tick_until(&mut ticked, 3, "the spoil", |harness| {
        !fired_as(harness, spiral::SPOIL).is_empty()
    });
    let spoiled = fired_as(&ticked, spiral::SPOIL);
    assert_eq!(spoiled.len(), 1);
    assert_eq!(value(&ticked, engine, "tallow"), 0.0);
    ticked.step(3);
    let engines = events(&ticked, Kind::Engine);
    assert_eq!(engines.len(), 1, "{engines:?}");
    assert_eq!(engines[0].causes[0].word, "the tallow turned");
    assert_eq!(engines[0].causes[0].amount, Some(-3.0));
    let minute = hour(&ticked) / 60;
    assert!(engines[0].at.abs_diff(spoiled[0]) <= minute);

    // The same day in one pass: the event at the firing's own time.
    let mut passed = spoiling();
    let until = sim_clock(&passed).now() + 24 * hour(&passed);
    pass_to(&mut passed, until);
    passed.step(2);
    assert_eq!(fired_as(&passed, spiral::SPOIL), spoiled);
    let engines_passed = events(&passed, Kind::Engine);
    assert_eq!(engines_passed.len(), 1, "{engines_passed:?}");
    assert_eq!(engines_passed[0].at, spoiled[0]);
    assert_eq!(engines_passed[0].causes[0].word, "the tallow turned");
    assert!(engines_passed[0].at.abs_diff(engines[0].at) <= minute);
}
