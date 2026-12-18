//! His night (SX18): a cot's sleep held in the night's hours is a skip to
//! the morning that a starving Sexton wakes from early, a cot by day is a
//! nap, and a night slept through leaves the town what the same night
//! ticked leaves it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use example_04_sexton::features::sexton::LastSleep;
use example_04_sexton::features::sexton::sleep::SLEEP;
use example_04_sexton::features::{parish, people};
use tungsten::core::save::Saved;
use tungsten::core::{Entity, EventCursor, EventQueue};
use tungsten::kit::sim::{
    BandCrossed, CrossedBand, SimClock, SimState, SkipReason, add_delta, explain_rate,
};
use tungsten::kit::{Effects, SmartObject, Tags, reservation_of};
use tungsten::testing::UiHarness;

use super::{
    harness, player_entity, press_at, sim_clock, skip_to, start, step_until, tagged, time_at,
    using, value,
};

/// Sets `holder`'s `stat` to `to` by the sim's delta.
fn set(harness: &mut UiHarness, holder: Entity, stat: &str, to: f64) {
    let delta = to - value(harness, holder, stat);
    assert!(add_delta(harness.world_mut(), holder, stat, delta));
}

/// A cot no one holds a place at.
fn free_cot(harness: &UiHarness) -> Entity {
    let world = harness.world();
    let held: Vec<Entity> = people::people(world)
        .into_iter()
        .filter_map(|(_, person)| reservation_of(world, person))
        .map(|place| place.object())
        .collect();
    world
        .query::<(Entity, &SmartObject)>()
        .filter(|(_, smart)| smart.advert(SLEEP).is_some())
        .map(|(cot, _)| cot)
        .find(|cot| !held.contains(cot))
        .expect("sixteen cots for fifteen people")
}

/// The skip his last sleep was.
fn last_sleep(harness: &UiHarness) -> Option<LastSleep> {
    harness.world().get_resource::<LastSleep>().copied()
}

/// A fresh run at 22:30 with the town gone to bed, he at a free cot with
/// `food` and a `rest` of 0.2, his press made: the time he pressed at.
fn to_bed(harness: &mut UiHarness, food: f64) -> u64 {
    start(harness);
    skip_to(harness, 1, 22.5);
    harness.step(120);
    let (sexton, cot) = (player_entity(harness), free_cot(harness));
    set(harness, sexton, "food", food);
    set(harness, sexton, "rest", 0.2);
    assert!(!tagged(harness, sexton, "need.starving"));
    assert_eq!(last_sleep(harness), None);
    let pressed = sim_clock(harness).now();
    press_at(harness, cot, SLEEP);
    pressed
}

#[test]
fn his_cot_at_night_sleeps_him_to_dawn() {
    // By day a cot is a nap: his place held, no time skipped.
    let mut harness = harness();
    start(&mut harness);
    skip_to(&mut harness, 1, 14.0);
    let (from, cot) = (sim_clock(&harness).now(), free_cot(&harness));
    press_at(&mut harness, cot, SLEEP);
    assert_eq!(using(&harness).as_deref(), Some(SLEEP));
    harness.step(10);
    assert_eq!(using(&harness).as_deref(), Some(SLEEP));
    let step = sim_clock(&harness).step_ms();
    assert!(sim_clock(&harness).now() - from <= 20 * step, "ticked");
    assert_eq!(last_sleep(&harness), None);
    // Held into the night it is the night's sleep, its status begun again
    // at 20:00: he sleeps to 06:00, rested, where the nap's own status,
    // ten hours from 14:00, would have left him six hours awake.
    let sexton = player_entity(&harness);
    set(&mut harness, sexton, "food", 0.9);
    set(&mut harness, sexton, "rest", 0.2);
    SimClock::set_speed(harness.world_mut(), 10.0);
    step_until(&mut harness, 600, "the night", |harness| {
        last_sleep(harness).is_some()
    });
    SimClock::set_speed(harness.world_mut(), 1.0);
    let slept = last_sleep(&harness).expect("the night slept him").0;
    let dawn = time_at(&harness, 2, 6.0);
    assert_eq!((slept.reached, slept.reason), (dawn, SkipReason::Until));
    assert_eq!(using(&harness), None);
    let rest = value(&harness, sexton, "rest");
    assert!(rest > 0.95, "the whole night under its status: {rest}");

    // At night it is the night: day 2's 06:00 within the press's frames.
    let mut harness = self::harness();
    let pressed = to_bed(&mut harness, 0.8);
    let sexton = player_entity(&harness);
    let dawn = time_at(&harness, 2, 6.0);
    let slept = last_sleep(&harness).expect("the press slept him").0;
    assert_eq!((slept.reached, slept.reason), (dawn, SkipReason::Until));
    let (now, step) = (sim_clock(&harness).now(), sim_clock(&harness).step_ms());
    assert!(now >= dawn && now - dawn <= 5 * step, "{now} of {dawn}");
    let calendar = sim_clock(&harness).calendar();
    assert_eq!((calendar.day, calendar.whole_hour()), (2, 6));
    assert_eq!(using(&harness), None, "his place goes with the night");
    let rest = value(&harness, sexton, "rest");
    assert!(rest >= 0.7, "up by half and more: {rest}");
    assert!(pressed < dawn);

    // Close to starving, his own band ends the night early.
    let mut harness = self::harness();
    let pressed = to_bed(&mut harness, 0.1);
    let sexton = player_entity(&harness);
    let dawn = time_at(&harness, 2, 6.0);
    let slept = last_sleep(&harness).expect("the press slept him").0;
    assert_eq!(slept.reason, SkipReason::Wake(sexton));
    assert!(pressed < slept.reached && slept.reached < dawn, "{slept:?}");
    assert!(tagged(&harness, sexton, "need.starving"));
    assert_eq!(using(&harness), None);
}

/// Every holder the sim runs, by a name that holds across two runs: its
/// save ID, `sexton`, or, for one the run spawned unsaved, its place among
/// those in the world's order, which one seed spawns alike.
fn holders(harness: &UiHarness) -> BTreeMap<String, Entity> {
    let world = harness.world();
    let sexton = player_entity(harness);
    let mut unsaved = 0;
    let named: BTreeMap<String, Entity> = world
        .query::<(Entity, &SimState)>()
        .map(|(holder, _)| {
            let name = match world.get::<Saved>(holder) {
                Some(saved) => format!("{:#x}", saved.id().0),
                None if holder == sexton => "sexton".to_owned(),
                None => {
                    unsaved += 1;
                    format!("unsaved {unsaved}")
                }
            };
            (name, holder)
        })
        .collect();
    assert!(named.len() > 16, "the people, he and the engine: {named:?}");
    named
}

/// What a night leaves: each holder's simulated values and its `need.*`
/// and `engine.*` tags, by [`holders`]' names.
#[derive(Debug, Default, PartialEq)]
struct Left {
    values: BTreeMap<(String, String), f64>,
    tags: BTreeSet<(String, String)>,
}

fn left(harness: &UiHarness) -> Left {
    let world = harness.world();
    let now = sim_clock(harness).now();
    let mut left = Left::default();
    for (name, holder) in holders(harness) {
        let state = world.get::<SimState>(holder).expect("a holder");
        for stat in state.stats() {
            let value = state.value(stat, now).expect("a simulated stat");
            left.values.insert((name.clone(), stat.to_owned()), value);
        }
        let tags = world.get::<Tags>(holder).into_iter().flat_map(Tags::iter);
        for tag in tags.filter(|tag| tag.starts_with("need.") || tag.starts_with("engine.")) {
            left.tags.insert((name.clone(), tag.to_owned()));
        }
    }
    left
}

/// A crossing by what holds across two runs: its time, its holder's name,
/// its band and the rest of it as it prints, the holder left out.
type Crossing = (u64, String, String, String);

/// Reads `cursor`'s new crossings into `into`.
fn read(harness: &UiHarness, cursor: &mut EventCursor<BandCrossed>, into: &mut Vec<Crossing>) {
    let world = harness.world();
    let names: HashMap<Entity, String> = holders(harness)
        .into_iter()
        .map(|(name, holder)| (holder, name))
        .collect();
    for crossed in cursor.read(world.resource::<EventQueue<BandCrossed>>()) {
        let band = match &crossed.band {
            CrossedBand::Stat { stat, index } => format!("{stat}.{index}"),
            CrossedBand::Status { effect, index, .. } => format!("{effect:?}.{index}"),
            other => format!("{other:?}"),
        };
        let source = crossed.source.map(|source| names.get(&source).cloned());
        let rest = format!(
            "{} {:?} {:?} {source:?}",
            crossed.entered, crossed.lines, crossed.delta
        );
        into.push((crossed.at, names[&crossed.holder].clone(), band, rest));
    }
}

/// A fresh run ticked from 22:00 to 23:00, every townsperson asleep on a
/// cot, then each holder's `food` raised to 0.9 and its `rest` set where
/// no band of it is met before 05:00 (a sleeper's to 0.3, which eight
/// hours do not fill; his, awake, to 0.9): the cursor that has read every
/// crossing so far.
fn eleven(harness: &mut UiHarness) -> EventCursor<BandCrossed> {
    start(harness);
    skip_to(harness, 1, 22.0);
    let until = time_at(harness, 1, 23.0);
    while sim_clock(harness).now() < until {
        harness.step(1);
    }
    let sexton = player_entity(harness);
    for (id, person) in people::people(harness.world()) {
        let world = harness.world();
        let place = reservation_of(world, person).map(|place| place.advert().to_owned());
        assert_eq!(place.as_deref(), Some(SLEEP), "person {id:#x} at 23:00");
        let asleep = world.get::<Effects>(person).expect("effects");
        assert!(asleep.has("sleeping"), "person {id:#x} lies down by 23:00");
    }
    for holder in holders(harness).into_values() {
        let needs = harness.world().get::<SimState>(holder).expect("a holder");
        if !needs.stats().any(|stat| stat == "food") {
            continue;
        }
        set(harness, holder, "food", 0.9);
        set(
            harness,
            holder,
            "rest",
            if holder == sexton { 0.9 } else { 0.3 },
        );
    }
    // The engine is left two hours of tallow, so the night has a crossing
    // of its own: it falls silent at about 01:00.
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set(harness, engine, "tallow", 1.0);
    let mut cursor = EventCursor::new();
    read(harness, &mut cursor, &mut Vec::new());
    // No `choose` or `wake` band of a need is met before 05:00.
    let five = time_at(harness, 2, 5.0);
    for (name, holder) in holders(harness) {
        for need in ["food", "rest"] {
            let Some(record) = explain_rate(harness.world(), holder, need) else {
                continue;
            };
            for band in &record.bands {
                assert!(!band.held, "{name}'s {need}: {band:?}");
                assert!(band.at.is_none_or(|at| at > five), "{name}: {band:?}");
            }
        }
    }
    cursor
}

#[test]
fn a_slept_night_gives_what_a_ticked_night_gives() {
    let mut ticked = harness();
    let mut cursor = eleven(&mut ticked);
    let five = time_at(&ticked, 2, 5.0);
    let step = sim_clock(&ticked).step_ms();
    let mut crossed = Vec::new();
    // To 05:00 exactly: ten steps a frame, one a frame for the last of it.
    SimClock::set_speed(ticked.world_mut(), 10.0);
    while sim_clock(&ticked).now() < five {
        if five - sim_clock(&ticked).now() <= 40 * step {
            SimClock::set_speed(ticked.world_mut(), 1.0);
        }
        ticked.step(1);
        read(&ticked, &mut cursor, &mut crossed);
    }
    assert_eq!(sim_clock(&ticked).now(), five);

    let mut slept = harness();
    let mut cursor = eleven(&mut slept);
    let skipped = tungsten::sim::skip(slept.world_mut(), five, &[]).expect("the skip runs");
    assert_eq!((skipped.reached, skipped.reason), (five, SkipReason::Until));
    // As the skip returns, before any step: the values and the tags.
    let (a, b) = (left(&ticked), left(&slept));
    assert_eq!(a.tags, b.tags);
    assert_eq!(
        a.values.keys().collect::<Vec<_>>(),
        b.values.keys().collect::<Vec<_>>()
    );
    for (key, value) in &a.values {
        let other = b.values[key];
        assert!((value - other).abs() < 1e-9, "{key:?}: {value} of {other}");
    }
    // The next pass sends the skip's crossings, as each live pass sent its
    // own: the same list up to 05:00, by time, holder and band.
    slept.step(1);
    let mut skipped = Vec::new();
    read(&slept, &mut cursor, &mut skipped);
    skipped.retain(|crossing| crossing.0 <= five);
    crossed.sort();
    skipped.sort();
    let silent = |crossing: &&Crossing| crossing.2 == "tallow.0";
    assert_eq!(crossed.iter().filter(silent).count(), 1, "{crossed:?}");
    assert_eq!(crossed, skipped);
}
