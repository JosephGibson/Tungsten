use super::*;
use serde_json::json;
use tungsten_core::{CommandBuffer, DataRef, DataRegistry, Plugin, Schedule, Stage, Time};

use crate::damage::effects::{Effect, EffectRequest, EffectsPlugin};
use crate::foundation::lines::Line;
use crate::foundation::stats::{Modifier, StatBoundsList, StatsPlugin};
use crate::foundation::tags::{TagFilter, TagsPlugin};
use crate::sim::SimPlugin;

const HOUR: u64 = 3_600_000;

/// A World with tags, stats, effects and the sim, a `food` falling by
/// `food_rate` with a band below 0.3.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["status.cold"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let list: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
            { "below": 0.3, "gap": 0.05, "grant": ["status.cold"] }
        ] },
        "food_rate": { "min": -10, "max": 10 }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("needs", list);
    (world, schedule)
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

#[test]
fn explain_rate_lists_each_line_the_value_and_the_bands_ahead() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitExplain::new());
    let mut stats = Stats::new()
        .with("food", 1.0)
        .with_bounds("food", 0.0, 1.0)
        .with("food_rate", -0.5);
    stats.add_line(
        "food_rate",
        "trait:hardy",
        Line::new(Modifier::Add(-0.25)).while_holder(TagFilter::new().all(["status.cold"])),
    );
    let entity = world.spawn_with((stats, SimState::new()));
    step(&mut world, &mut schedule);
    // A status's line on the rate, applied: half the fall.
    let slow = Effect::new().with_modifier("food_rate", Modifier::Pct(-0.5));
    EffectRequest::new(entity, DataRef::inline(slow)).apply(&mut world);
    let pending = explain_rate(&world, entity, "food").unwrap();
    assert!(pending.pending, "the change waits for the pass");
    step(&mut world, &mut schedule);
    let record = explain_rate(&world, entity, "food").unwrap();
    assert_eq!(record.stat, "food");
    assert_eq!(record.dynamic, "rate food_rate");
    assert!(!record.pending);
    assert_eq!(record.motion, "-0.2500 an hour");
    // Anchored at the change, at 0, falling at 0.25 an hour for a second.
    assert_eq!(record.since, 0);
    assert_eq!(record.value, 1.0 + -0.25 * (1_000.0 / HOUR as f64));
    // Its input, each line on it with what the read did.
    assert_eq!(record.inputs.len(), 1);
    let input = &record.inputs[0];
    assert_eq!(
        (input.stat.as_str(), input.role, input.value),
        ("food_rate", "rate", -0.25)
    );
    let lines: Vec<(&str, &LineOutcome)> = input
        .lines
        .iter()
        .map(|line| (line.source.as_str(), &line.outcome))
        .collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().any(
        |(source, outcome)| source.starts_with("effect#") && **outcome == LineOutcome::Applied
    ));
    assert!(
        lines
            .iter()
            .any(|(source, outcome)| *source == "trait:hardy"
                && matches!(outcome, LineOutcome::Skipped(why) if why.contains("status.cold")))
    );
    assert!(input.lines.iter().all(|line| line.read == ReadAt::Event));
    // The band ahead and the world time its span reaches it: 0.7 at 0.25 an
    // hour from the step at 1 s.
    assert_eq!(record.bands.len(), 1);
    let band = &record.bands[0];
    assert!(band.below && !band.held);
    assert_eq!(band.level, f64::from(0.3_f32));
    let span = *world
        .get::<SimState>(entity)
        .unwrap()
        .span_of(StatId::of("food"))
        .unwrap();
    assert_eq!(band.at, span.crossing(f64::from(0.3_f32), false, false));
    assert!(band.at.is_some_and(|at| at > 2 * HOUR && at < 3 * HOUR));
    // Kept by the World's why-records, and printed.
    let kept = world.resource::<KitExplain>().last_rate().unwrap();
    assert_eq!(kept, record);
    let text = ExplainRecord::Rate(record).to_string();
    for part in [
        "rate food of",
        "rate food_rate",
        "value 0.999931, -0.2500 an hour",
        "rate food_rate = -0.250000",
        "trait:hardy",
        "skipped:",
        "band 0 below 0.3000 ahead, flips at",
    ] {
        assert!(text.contains(part), "{part:?} in\n{text}");
    }
    // A stat it does not simulate, or an entity that is no holder: none.
    assert!(explain_rate(&world, entity, "food_rate").is_none());
    let other = world.spawn();
    assert!(explain_rate(&world, other, "food").is_none());
}

#[test]
fn explain_skip_lists_the_watched_holders_events() {
    let (mut world, mut schedule) = rig();
    assert!(explain_skip(&world).is_none(), "no KitExplain");
    world.insert_resource(KitExplain::new());
    let stats = Stats::new()
        .with("food", 1.0)
        .with_bounds("food", 0.0, 1.0)
        .with("food_rate", -0.25);
    let entity = world.spawn_with((stats, Tags::new([] as [&str; 0]), SimState::new()));
    step(&mut world, &mut schedule);
    assert!(explain_skip(&world).is_none(), "no skip yet");
    // Food from 1 at 0.25 an hour enters its band below 0.3 at 2:48.
    crate::sim::skip(&mut world, 4 * HOUR, &[entity]).unwrap();
    let record = explain_skip(&world).unwrap();
    assert_eq!((record.from, record.reached), (0, 4 * HOUR));
    assert_eq!(record.reason, crate::sim::SkipReason::Until);
    assert_eq!(record.watched.len(), 1);
    let holder = &record.watched[0];
    assert_eq!(holder.entity, entity);
    let cold: Vec<&crate::sim::SkipEvent> = holder
        .events
        .iter()
        .filter(|event| event.entered.iter().any(|tag| tag == "status.cold"))
        .collect();
    assert_eq!(cold.len(), 1, "{holder:?}");
    let at = (0.7_f64 / 0.25 * HOUR as f64).ceil() as u64;
    assert!(cold[0].at.abs_diff(at) <= 1, "{} vs {at}", cold[0].at);
    let text = ExplainRecord::Skip(record.clone()).to_string();
    for part in [
        "skip from d1 00:00:00 to d1 04:00:00",
        "ended at its time, 1 watched",
        "+status.cold",
    ] {
        assert!(text.contains(part), "{part:?} in\n{text}");
    }
    assert_eq!(world.resource::<KitExplain>().last_skip(), Some(record));
}

#[test]
#[ignore = "known issue: explain prints 24-hour days whatever the calendar says"]
fn explain_prints_a_world_time_by_the_calendars_day() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitExplain::new());
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "hours_per_day": 20, "seasons": [{ "name": "thaw", "days": 15 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("world", calendar);
    let stats = Stats::new()
        .with("food", 1.0)
        .with_bounds("food", 0.0, 1.0)
        .with("food_rate", 0.0);
    let entity = world.spawn_with((stats, Tags::new([] as [&str; 0]), SimState::new()));
    step(&mut world, &mut schedule);
    // 21 world hours into days of 20: the second day's 01:00, as the clock
    // reads it.
    crate::sim::skip(&mut world, 21 * HOUR, &[entity]).unwrap();
    let at = world.resource::<crate::sim::SimClock>().calendar();
    assert_eq!((at.day, at.whole_hour(), at.minute()), (2, 1, 0));
    let text = ExplainRecord::Skip(explain_skip(&world).unwrap()).to_string();
    assert!(
        text.contains("to d2 01:00:00"),
        "the day and time its calendar reads, in\n{text}"
    );
}
