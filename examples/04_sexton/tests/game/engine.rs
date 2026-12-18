//! The chapel's engine (SX16): unfed, its tallow runs out at the time its
//! rate's record gives, it falls silent, its line comes off the chapel's
//! hymn and the lamps go dark; fed by its stokers, none of that happens.

use example_04_sexton::features::parish::{self, LAMP, SILENT};
use example_04_sexton::features::people::{self, Townsperson};
use tungsten::core::save::Saved;
use tungsten::core::{Entity, EventQueue, Light};
use tungsten::kit::sim::{BandCrossed, CrossedBand, SkipReason, explain_rate, space_of};
use tungsten::kit::{Stats, Tags};
use tungsten::testing::UiHarness;

use super::{harness, sim_clock, skip_to, start, time_at};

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

    // The control: its stokers kept, the same skips leave it singing.
    let mut harness = self::harness();
    let (_, crossed) = past_the_tallow(&mut harness, false);
    assert!(!silent(&harness), "fed, it runs");
    assert_eq!(crossed, []);
    assert_eq!(chapel(&harness), (Some(1.0), 1));
    skip_to(&mut harness, 1, 21.0);
    let lit = lamps(&harness);
    assert!(lit.iter().all(|&lamp| lamp > 0.0), "{lit:?}");
}
