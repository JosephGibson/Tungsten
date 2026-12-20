//! The district (SX23's holder, SX31): a space over the town whose
//! discord the sim moves by the world hour, ticked or slept, which a body
//! outside the chapel is exposed to; and the dawn's reckoning, which
//! carries the engine's silent hours up to it.

use example_04_sexton::features::parish;
use example_04_sexton::features::spiral::{Reckoning, Spiral};
use tungsten::kit::sim::{SkipReason, space_of};
use tungsten::testing::UiHarness;

use super::{
    bystander, discord, district, harness, mirrored, set_value, skip_hours, skip_to, start,
    step_until, tick_to, time_at, unpost,
};

/// The run's world time to `until`: ticked at ten times, or skipped in one
/// call with no step after it.
fn pass_to(harness: &mut UiHarness, until: u64, slept: bool) {
    if slept {
        let skipped = tungsten::sim::skip(harness.world_mut(), until, &[]).expect("the skip runs");
        assert_eq!(
            (skipped.reached, skipped.reason),
            (until, SkipReason::Until)
        );
    } else {
        tick_to(harness, until);
    }
}

#[test]
fn discord_moves_by_the_hour_ticked_or_slept() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let district = district(&harness);
    assert!((discord(&harness) - 0.1).abs() < 1e-3, "its prefab's");

    // The district holds the town and the chapel sits inside it: on the
    // square a body hears no hymn and is exposed to the district's
    // discord; in the chapel, a space with no discord of its own, to none.
    let outside = bystander(&mut harness, "square");
    let inside = bystander(&mut harness, "chapel");
    step_until(&mut harness, 1000, "what each reads there", |harness| {
        mirrored(harness, outside, "exposure") > 0.0 && mirrored(harness, inside, "heard") > 0.0
    });
    assert_eq!(space_of(harness.world(), outside), Some(district));
    assert_ne!(space_of(harness.world(), inside), Some(district));
    assert_eq!(mirrored(&harness, outside, "heard"), 0.0);
    let exposed = f64::from(mirrored(&harness, outside, "exposure"));
    assert!((exposed - discord(&harness)).abs() < 0.01, "{exposed}");
    assert_eq!(mirrored(&harness, inside, "heard"), 1.0);
    assert_eq!(mirrored(&harness, inside, "exposure"), 0.0);

    // From 20:00 to 04:00, eight night hours: the same level ticked and
    // slept, up by the night's line.
    let night = |slept: bool| {
        let mut harness = self::harness();
        start(&mut harness);
        skip_to(&mut harness, 1, 20.0);
        let from = discord(&harness);
        let four = time_at(&harness, 2, 4.0);
        pass_to(&mut harness, four, slept);
        (from, discord(&harness), harness)
    };
    let (from, ticked, _) = night(false);
    let (slept_from, slept, mut harness) = night(true);
    assert!(
        (ticked - slept).abs() < 1e-9,
        "{ticked} ticked, {slept} slept"
    );
    assert!((from - slept_from).abs() < 1e-9);
    let risen = ticked - from;
    assert!(
        (risen - 0.032).abs() < 0.002,
        "eight night hours gave {risen}"
    );

    // Four hours of day take it down, past the dawn's reckoning.
    skip_to(&mut harness, 2, 8.0);
    let morning = discord(&harness);
    skip_hours(&mut harness, 4.0);
    let fallen = morning - discord(&harness);
    assert!(
        (fallen - 0.008).abs() < 0.002,
        "four day hours took {fallen}"
    );
}

/// A night with the engine's tallow emptied at 22:00, when `silenced`, and
/// no stoker to feed it: the district's discord at 22:00, at 05:00 and at
/// the step that reaches 06:00, and the dawn's reckoning.
fn night_of(silenced: bool, slept: bool) -> ([f64; 3], Option<Reckoning>) {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    assert_eq!(unpost(&mut harness, "stoker"), 5);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    // Enough to sing through the day, or the night too.
    set_value(&mut harness, engine, "tallow", 10.0);
    skip_to(&mut harness, 1, 22.0);
    set_value(
        &mut harness,
        engine,
        "tallow",
        if silenced { 0.0 } else { 9.0 },
    );
    harness.step(1);
    assert_eq!(parish::silent(harness.world()), silenced);
    let ten = discord(&harness);
    let (five, six) = (time_at(&harness, 2, 5.0), time_at(&harness, 2, 6.0));
    pass_to(&mut harness, five, slept);
    let before = discord(&harness);
    assert_eq!(harness.world().resource::<Spiral>().last, None);
    pass_to(&mut harness, six, slept);
    if slept {
        harness.step(1);
    }
    let last = harness.world().resource::<Spiral>().last;
    ([ten, before, discord(&harness)], last)
}

#[test]
fn a_silent_night_is_reckoned_at_dawn() {
    let (ticked, reckoned) = night_of(true, false);
    // To 05:00 the district has the night's line alone, seven hours of it.
    let night = ticked[1] - ticked[0];
    assert!((night - 0.028).abs() < 0.002, "22:00 to 05:00 gave {night}");
    // At the step that reaches 06:00: the last night hour, and four
    // hundredths for each of the eight hours the engine stood silent.
    let dawn = ticked[2] - ticked[1] - 0.004;
    assert!((dawn - 0.32).abs() < 0.005, "the dawn gave {dawn}");
    let reckoned = reckoned.expect("the dawn was reckoned");
    assert_eq!((reckoned.day, reckoned.turned), (2, 0));
    assert!((reckoned.silent_hours - 8.0).abs() < 0.1, "{reckoned:?}");
    assert!((reckoned.delta - 0.32).abs() < 0.004, "{reckoned:?}");

    // Slept through, the sim has counted the same hours: the same dawn.
    let (slept, slept_reckoned) = night_of(true, true);
    let slept_reckoned = slept_reckoned.expect("the dawn was reckoned at waking");
    assert_eq!((slept_reckoned.day, slept_reckoned.turned), (2, 0));
    assert!(
        (slept_reckoned.silent_hours - reckoned.silent_hours).abs() < 0.01,
        "{slept_reckoned:?} slept, {reckoned:?} ticked"
    );
    for (i, (a, b)) in ticked.iter().zip(&slept).enumerate() {
        assert!((a - b).abs() < 1e-4, "reading {i}: {a} ticked, {b} slept");
    }

    // The engine singing all night: the dawn adds nothing.
    let (sung, reckoned) = night_of(false, true);
    let reckoned = reckoned.expect("the dawn was reckoned");
    assert_eq!(
        (reckoned.day, reckoned.silent_hours, reckoned.delta),
        (2, 0.0, 0.0)
    );
    let dawn = sung[2] - sung[1];
    assert!((dawn - 0.004).abs() < 0.001, "the last night hour: {dawn}");
}
