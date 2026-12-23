//! The chapel's engine (SX16): unfed, its tallow runs out at the time its
//! rate's record gives, it falls silent, its line comes off the chapel's
//! hymn and the lamps go dark; fed by its stokers, none of that happens.

use example_04_sexton::features::parish::{self, LAMP, SILENT};
use example_04_sexton::features::people::{self, Townsperson};
use tungsten::core::physics::teleport;
use tungsten::core::save::Saved;
use tungsten::core::{Entity, EventQueue, Light, Vec2};
use tungsten::kit::sim::{
    BandCrossed, CrossedBand, SimState, SkipReason, add_delta, explain_rate, space_of,
};
use tungsten::kit::{Modifier, Stats, Tags};
use tungsten::testing::UiHarness;

use super::{at, harness, player_entity, press_at, sim_clock, skip_to, start, time_at, using};

/// The run's engine.
fn engine(harness: &UiHarness) -> Entity {
    parish::engine(harness.world()).expect("the town's engine")
}

/// Whether the engine holds `engine.silent`.
fn silent(harness: &UiHarness) -> bool {
    harness
        .world()
        .get::<Tags>(engine(harness))
        .is_some_and(|tags| tags.has(SILENT))
}

/// The chapel, the space that holds the engine: its `hymn` and how many
/// modifiers the engine holds on it, under `contributes:<its save ID>`,
/// counted off a copy.
fn chapel(harness: &UiHarness) -> (Option<f32>, usize) {
    let world = harness.world();
    let engine = engine(harness);
    let chapel = space_of(world, engine).expect("the engine stands in a space");
    let stats = world.get::<Stats>(chapel).expect("the chapel's stats");
    let id = world
        .get::<Saved>(engine)
        .expect("the room names it")
        .id()
        .0;
    let contributed = stats
        .clone()
        .remove_modifiers(&format!("contributes:{id:#x}"));
    (stats.get("hymn"), contributed)
}

/// Each lamp's intensity.
fn lamps(harness: &UiHarness) -> Vec<f32> {
    harness
        .world()
        .query::<(&Tags, &Light)>()
        .filter(|(tags, _)| tags.has(LAMP))
        .map(|(_, light)| light.intensity)
        .collect()
}

/// The engine's fire's intensity, and the parish's for it while it runs.
fn fire(harness: &UiHarness) -> (f32, f32) {
    let light = harness.world().get::<Light>(engine(harness));
    let runs = parish::data(harness.world())
        .expect("the parish")
        .light
        .fire;
    (light.expect("the engine's fire").intensity, runs)
}

/// A fresh run, its stokers gone when `unfed`, skipped past the time the
/// tallow's record gives for its empty band and stepped once: that time
/// and the crossings of the engine's `tallow` band the step sent.
fn past_the_tallow(harness: &mut UiHarness, unfed: bool) -> (u64, Vec<BandCrossed>) {
    start(harness);
    if unfed {
        let stokers: Vec<Entity> = people::people(harness.world())
            .into_iter()
            .map(|(_, person)| person)
            .filter(|&person| {
                let rolled = harness.world().get::<Townsperson>(person);
                rolled.is_some_and(|rolled| rolled.post.as_deref() == Some("stoker"))
            })
            .collect();
        assert_eq!(stokers.len(), 5);
        for stoker in stokers {
            harness.world_mut().despawn(stoker);
        }
        assert_eq!(
            people::vacancies(harness.world()),
            [("stoker".to_owned(), 5)]
        );
    }
    let engine = engine(harness);
    let record = explain_rate(harness.world(), engine, "tallow").expect("the tallow's rate");
    let band = record.bands.first().expect("the tallow's band");
    assert!(band.below && !band.held, "{band:?}");
    let empty = band.at.expect("as it burns now, the tallow runs out");
    // From 4 at half a tallow an hour: about eight hours past the dawn.
    let about = time_at(harness, 1, 14.0);
    let hour = time_at(harness, 1, 15.0) - about;
    assert!(empty.abs_diff(about) < hour / 4, "{empty} of {about}");
    let from = sim_clock(harness).now();
    let skipped = tungsten::sim::skip(harness.world_mut(), empty + hour, &[]).expect("the skip");
    assert_eq!(skipped.reason, SkipReason::Until);
    harness.step(1);
    let crossed = harness
        .world()
        .resource::<EventQueue<BandCrossed>>()
        .iter()
        .filter(|crossed| {
            crossed.holder == engine
                && matches!(&crossed.band, CrossedBand::Stat { stat, index: 0 } if stat == "tallow")
        })
        .cloned()
        .collect();
    assert!(from < empty && empty < skipped.reached);
    (empty, crossed)
}

#[test]
fn the_engine_unfed_stops_and_the_chapels_lines_change() {
    let mut harness = harness();
    start(&mut harness);
    assert!(!silent(&harness));
    assert_eq!(chapel(&harness), (Some(1.0), 1), "the engine sings");
    let (now, runs) = fire(&harness);
    assert!(runs > 0.0 && now == runs, "by day its fire burns: {now}");

    let mut harness = self::harness();
    let (empty, crossed) = past_the_tallow(&mut harness, true);
    assert!(silent(&harness), "unfed, it stops");
    assert_eq!(chapel(&harness), (Some(0.0), 0), "its line is off the hymn");
    assert_eq!(crossed.len(), 1, "{crossed:?}");
    assert!(crossed[0].entered);
    assert!(
        crossed[0].at.abs_diff(empty) <= sim_clock(&harness).step_ms(),
        "at the time the record gave: {} of {empty}",
        crossed[0].at
    );
    skip_to(&mut harness, 1, 21.0);
    let dark = lamps(&harness);
    assert_eq!(dark.len(), 6);
    assert!(dark.iter().all(|&lamp| lamp == 0.0), "{dark:?}");
    assert_eq!(fire(&harness).0, 0.0, "its fire is out");

    // The control: its stokers kept, the same skips leave it singing.
    let mut harness = self::harness();
    let (_, crossed) = past_the_tallow(&mut harness, false);
    assert!(!silent(&harness), "fed, it runs");
    assert_eq!(crossed, []);
    assert_eq!(chapel(&harness), (Some(1.0), 1));
    skip_to(&mut harness, 1, 21.0);
    let lit = lamps(&harness);
    assert!(lit.iter().all(|&lamp| lamp > 0.0), "{lit:?}");
    let (now, runs) = fire(&harness);
    assert_eq!(now, runs, "and by night");
}

/// The engine's `stat` now.
fn level(harness: &UiHarness, stat: &str) -> f64 {
    let now = sim_clock(harness).now();
    harness
        .world()
        .get::<SimState>(engine(harness))
        .and_then(|state| state.value(stat, now))
        .unwrap_or_else(|| panic!("the engine simulates `{stat}`"))
}

/// Sets the engine's `stat` to `to` by the sim's delta.
fn set_level(harness: &mut UiHarness, stat: &str, to: f64) {
    let delta = to - level(harness, stat);
    let engine = engine(harness);
    assert!(add_delta(harness.world_mut(), engine, stat, delta));
}

/// The lines on the tallow's rate, by source and modifier.
fn tallow_lines(harness: &UiHarness) -> Vec<(String, Modifier)> {
    let record = explain_rate(harness.world(), engine(harness), "tallow").expect("its rate");
    let lines = record.inputs.iter().flat_map(|input| &input.lines);
    lines
        .map(|line| (line.source.clone(), line.modifier))
        .collect()
}

/// Walks him off whatever he uses: out of its reach, his place goes.
fn walk_off(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    let away = at(harness) + Vec2::new(200.0, 0.0);
    teleport(harness.world_mut(), sexton, away);
    harness.step(3);
    assert_eq!(using(harness), None, "out of reach, the place goes");
}

#[test]
fn the_sexton_feeds_the_engine_by_a_press() {
    let mut harness = harness();
    start(&mut harness);
    // 06:30: the rite, every stoker at prayer.
    skip_to(&mut harness, 1, 6.5);
    let engine = engine(&harness);
    set_level(&mut harness, "tallow", 2.0);
    assert_eq!(tallow_lines(&harness), []);
    press_at(&mut harness, engine, "feed");
    assert_eq!(using(&harness).as_deref(), Some("feed"));
    let lines = tallow_lines(&harness);
    assert_eq!(lines.len(), 1, "his work alone: {lines:?}");
    assert!(lines[0].0.starts_with("work:"), "{lines:?}");
    assert_eq!(lines[0].1, Modifier::Add(1.5));
    // 0.4 world hours on: up by his rate less the burn.
    let hour = (time_at(&harness, 1, 8.0) - time_at(&harness, 1, 7.0)) as f64;
    let (from, was) = (sim_clock(&harness).now(), level(&harness, "tallow"));
    harness.step(300);
    let hours = (sim_clock(&harness).now() - from) as f64 / hour;
    assert!((hours - 0.4).abs() < 0.01, "{hours} hours");
    let gained = level(&harness, "tallow") - was;
    assert!((gained - (1.5 - 0.5) * hours).abs() < 0.01, "up {gained}");
    assert_eq!(tallow_lines(&harness).len(), 1, "no stoker beside him");
    walk_off(&mut harness);
    assert_eq!(tallow_lines(&harness), [], "his line ends with his place");

    // Fed past its line and worn, a press mends it; sound, it is a prayer.
    set_level(&mut harness, "tallow", 9.0);
    set_level(&mut harness, "condition", 0.8);
    press_at(&mut harness, engine, "feed");
    assert_eq!(using(&harness).as_deref(), Some("mend"));
    walk_off(&mut harness);
    set_level(&mut harness, "condition", 1.0);
    press_at(&mut harness, engine, "feed");
    assert_eq!(using(&harness).as_deref(), Some("pray"));
}
