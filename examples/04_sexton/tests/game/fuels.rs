//! The four fuels (SX12's share): supply, faith and corruption on the
//! sim's clock and flesh by the game second, each from his prefab and on
//! the HUD beside his health; faith rising where he hears the hymn; and
//! the save's schema, which refuses a run from before them.

use example_04_sexton::features::hud::Hud;
use example_04_sexton::features::parish::{self, HudRow, SILENT};
use example_04_sexton::features::people::{self, Townsperson};
use example_04_sexton::features::town::TOWN;
use example_04_sexton::features::trip::live_place;
use example_04_sexton::save::SaveGame;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{Entity, SaveData};
use tungsten::kit::sim::{SkipReason, add_delta, explain_rate};
use tungsten::kit::{Health, LineOutcome, Modifier, Stats};
use tungsten::testing::UiHarness;

use super::{centre, harness, player_entity, sim_clock, start, step_until, tagged, time_at, value};

/// Skips `hours` world hours on from now, watching no one, and steps no
/// frame.
fn skip_hours(harness: &mut UiHarness, hours: f64) {
    let hour = (time_at(harness, 1, 8.0) - time_at(harness, 1, 7.0)) as f64;
    let until = sim_clock(harness).now() + (hours * hour).round() as u64;
    let skipped = tungsten::sim::skip(harness.world_mut(), until, &[]).expect("the skip runs");
    assert_eq!(
        (skipped.reached, skipped.reason),
        (until, SkipReason::Until)
    );
}

/// His plain `stat`, as his `Stats` read it.
fn stat(harness: &UiHarness, stat: &str) -> f32 {
    let stats = harness.world().get::<Stats>(player_entity(harness));
    stats
        .and_then(|stats| stats.get(stat))
        .unwrap_or_else(|| panic!("he carries `{stat}`"))
}

/// Stands him at the centre of the town's place `place` and steps until
/// he hears the hymn as `heard`, by his next event there.
fn stand_in(harness: &mut UiHarness, place: &str, heard: f32) {
    let shape = live_place(harness.world(), TOWN, place).expect("the town is live");
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, centre(&shape));
    harness.step(1);
    step_until(harness, 1000, "what he hears there", |harness| {
        (stat(harness, "heard") - heard).abs() < 1e-6
    });
}

#[test]
fn the_four_fuels_start_at_his_prefabs_and_show_on_the_hud() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);

    // His prefab's: half his supply and his faith, no corruption, his
    // flesh whole.
    for (fuel, at) in [("supply", 6.0), ("faith", 0.5), ("corruption", 0.0)] {
        let level = value(&harness, sexton, fuel);
        assert!((level - at).abs() < 1e-6, "{fuel}: {level} of {at}");
    }
    let stats = harness.world().get::<Stats>(sexton).expect("his stats");
    assert_eq!(stats.base("stamina"), Some(10.0));
    assert_eq!(stats.get("max_stamina"), Some(10.0));

    // Eight rows from the parish, in its order, each meter at his level
    // over its full.
    let rows = parish::data(harness.world())
        .expect("the parish")
        .hud
        .rows
        .clone();
    let order: Vec<&str> = rows.iter().map(HudRow::stat).collect();
    let fuels = ["supply", "stamina", "faith", "corruption"];
    assert_eq!(order[..4], ["health", "food", "rest", "mood"]);
    assert_eq!(order[4..], fuels);
    let hud = harness.world().resource::<Hud>().clone();
    assert_eq!(hud.rows.len(), 8);
    for (row, kind) in hud.rows.iter().zip(&rows) {
        assert_eq!(harness.tree().plain_text(row.label), kind.label());
        let level = match kind {
            HudRow::Health { .. } => {
                let health = harness.world().get::<Health>(sexton).expect("his health");
                f64::from(health.current() / health.max())
            }
            HudRow::Sim { stat, max, .. } => value(&harness, sexton, stat) / max,
            HudRow::Plain { stat, max, .. } => {
                f64::from(self::stat(&harness, stat) / self::stat(&harness, max))
            }
        };
        let track = harness
            .rect(row.meter.track)
            .expect("the meter is laid out");
        let fill = harness.rect(row.meter.fill).expect("its fill too");
        let shown = f64::from(fill.width() / track.width());
        let name = kind.stat();
        assert!((shown - level).abs() < 0.01, "{name}: {shown} of {level}");
    }
}

#[test]
fn faith_rises_where_he_hears_the_hymn() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    assert!(add_delta(harness.world_mut(), sexton, "faith", -0.3));
    let faith = |harness: &UiHarness| value(harness, sexton, "faith");
    assert!((faith(&harness) - 0.2).abs() < 1e-6);

    // On the square he hears nothing: two hours leave his faith.
    stand_in(&mut harness, "square", 0.0);
    skip_hours(&mut harness, 2.0);
    harness.step(1);
    assert!((faith(&harness) - 0.2).abs() < 1e-6, "{}", faith(&harness));

    // In the chapel, by the engine's hymn: 0.3 an hour, the stat's own
    // line on its rate.
    stand_in(&mut harness, "chapel", 1.0);
    let record = explain_rate(harness.world(), sexton, "faith").expect("his faith's rate");
    let input = record.inputs.first().expect("its rate");
    assert_eq!(input.role, "rate");
    assert_eq!(input.stat, "faith_rate");
    assert!((input.value - 0.3).abs() < 1e-6, "{input:?}");
    let own: Vec<_> = input
        .lines
        .iter()
        .filter(|line| line.source == "stat")
        .map(|line| (line.modifier, line.outcome.clone()))
        .collect();
    assert_eq!(own, [(Modifier::Add(0.3), LineOutcome::Applied)]);
    let before = faith(&harness);
    skip_hours(&mut harness, 2.0);
    harness.step(1);
    let risen = faith(&harness) - before;
    assert!((risen - 0.6).abs() < 0.02, "two hours gave {risen}");

    // The engine out of tallow and unfed, the chapel is as silent as the
    // square.
    let stokers: Vec<Entity> = people::people(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .filter(|&person| {
            let rolled = harness.world().get::<Townsperson>(person);
            rolled.is_some_and(|rolled| rolled.post.as_deref() == Some("stoker"))
        })
        .collect();
    for stoker in stokers {
        harness.world_mut().despawn(stoker);
    }
    let engine = parish::engine(harness.world()).expect("the town's engine");
    assert!(add_delta(harness.world_mut(), engine, "tallow", -10.0));
    step_until(&mut harness, 120, "the engine's silence", |harness| {
        tagged(harness, engine, SILENT)
    });
    stand_in(&mut harness, "chapel", 0.0);
    let before = faith(&harness);
    skip_hours(&mut harness, 2.0);
    harness.step(1);
    assert!(tagged(&harness, engine, SILENT));
    let risen = faith(&harness) - before;
    assert!(risen.abs() < 1e-6, "silent, two hours gave {risen}");
}

#[test]
fn flesh_comes_back_by_the_second_and_not_by_the_hour() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    let spend = |harness: &mut UiHarness| {
        let stats = harness.world_mut().get_mut::<Stats>(sexton);
        stats.expect("his stats").set_base("stamina", 0.0);
    };

    // A game second gives 2 of his 10.
    spend(&mut harness);
    harness.step(60);
    let regained = stat(&harness, "stamina");
    assert!(
        (regained - 2.0).abs() < 0.3,
        "a game second gave {regained}"
    );

    // World hours give none: a skip steps nothing.
    skip_hours(&mut harness, 2.0);
    assert_eq!(stat(&harness, "stamina"), regained);

    // A starving body regains nothing.
    assert!(add_delta(harness.world_mut(), sexton, "food", -1.0));
    step_until(&mut harness, 120, "the starving band", |harness| {
        tagged(harness, sexton, "need.starving")
    });
    spend(&mut harness);
    harness.step(60);
    assert_eq!(stat(&harness, "stamina"), 0.0);
}

#[test]
fn a_save_from_before_the_fuels_is_refused() {
    assert_eq!(SaveGame::SCHEMA, 7);
    assert!(SaveGame::migrate_step(6, Value::Null).is_err());
}
