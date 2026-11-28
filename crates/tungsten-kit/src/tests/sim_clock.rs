use super::*;
use tungsten_core::{Plugin, Schedule, Stage};

use crate::KitPlugins;
use crate::sim::{SIM_PASS, SimPlugin, SimPlugins};

/// A World with the sim plugin, and `calendar` as its only entry when
/// given.
fn rig(calendar: Option<Calendar>) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    if let Some(calendar) = calendar {
        world
            .resource_mut::<DataRegistry>()
            .insert("world", calendar);
    }
    (world, schedule)
}

/// One frame of `dt`, its fixed steps run as the app runs them.
fn frame(world: &mut World, schedule: &mut Schedule, dt: f32) {
    world.resource_mut::<Time>().advance_frame(dt);
    let steps = world.resource::<Time>().fixed_steps_this_frame();
    for _ in 0..steps {
        world.resource_mut::<Time>().enter_fixed_step();
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    }
    world.resource_mut::<Time>().leave_fixed_steps();
}

fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

fn calendar(json: serde_json::Value) -> Calendar {
    serde_json::from_value(json).unwrap()
}

#[test]
fn world_time_counts_the_steps_that_ran_at_the_calendars_ratio() {
    // 1/60 s steps at the default ratio: the first at the start, then 1,000
    // world milliseconds each.
    let (mut world, mut schedule) = rig(None);
    for _ in 0..10 {
        frame(&mut world, &mut schedule, 1.0 / 60.0);
    }
    assert_eq!(now(&world), 9_000);
    assert_eq!(world.resource::<SimClock>().step_ms(), 1_000);
    // A frame owing four steps runs two and drops the rest: world time
    // drops them too, while the game's elapsed time does not.
    let elapsed = world.resource::<Time>().elapsed();
    frame(&mut world, &mut schedule, 4.0 / 60.0);
    assert_eq!(world.resource::<Time>().fixed_steps_this_frame(), 2);
    assert!(world.resource::<Time>().dropped_this_frame() > 0.0);
    assert_eq!(now(&world), 11_000, "two steps' world time");
    assert!(world.resource::<Time>().elapsed() - elapsed > 3.5 / 60.0);
    // A paused frame runs no step and adds nothing.
    world.resource_mut::<Time>().pause();
    frame(&mut world, &mut schedule, 1.0 / 60.0);
    assert_eq!(now(&world), 11_000);
    world.resource_mut::<Time>().resume();
    // 1/30 s steps: 2,000 a step.
    world.resource_mut::<Time>().set_fixed_step(1.0 / 30.0);
    frame(&mut world, &mut schedule, 1.0 / 30.0);
    assert_eq!(now(&world), 13_000);
    // A calendar's ratio of 30 and its start, from its first step.
    let (mut world, mut schedule) = rig(Some(calendar(json!({
        "ratio": 30,
        "start": { "season": 0, "day": 2, "hour": 6 },
        "seasons": [{ "name": "thaw", "days": 15 }]
    }))));
    let start = (24 + 6) * 3_600_000;
    frame(&mut world, &mut schedule, 1.0 / 60.0);
    assert_eq!(now(&world), start);
    for _ in 0..4 {
        frame(&mut world, &mut schedule, 1.0 / 60.0);
    }
    assert_eq!(now(&world), start + 4 * 500);
}

#[test]
fn the_calendar_reads_hour_day_season_and_year() {
    let calendar = calendar(json!({
        "hours_per_day": 20,
        "seed": 99,
        "start": { "season": 1, "day": 3, "hour": 8.5 },
        "seasons": [{ "name": "thaw", "days": 15 }, { "name": "bloom", "days": 10 }]
    }));
    let hour = 3_600_000;
    let day = 20 * hour;
    assert_eq!(calendar.day_ms(), day);
    assert_eq!(calendar.year_ms(), 25 * day);
    assert_eq!(calendar.start_ms(), (15 + 2) * day + 8 * hour + hour / 2);
    let start = calendar.read(calendar.start_ms());
    assert_eq!((start.year, start.season, start.day), (0, 1, 3));
    assert_eq!((start.whole_hour(), start.minute()), (8, 30));
    assert_eq!(calendar.season_name(start.season), Some("bloom"));
    // The last hour of the year, then the first of the next.
    let last = calendar.read(25 * day - 1);
    assert_eq!(
        (last.year, last.season, last.day, last.whole_hour()),
        (0, 1, 10, 19)
    );
    let next = calendar.read(25 * day + 2 * day + 5 * hour);
    assert_eq!(
        (next.year, next.season, next.day, next.whole_hour()),
        (1, 0, 3, 5)
    );
    // The clock reads its time through the calendar it runs on, and takes
    // its seed at the start.
    let (mut world, mut schedule) = rig(Some(calendar.clone()));
    frame(&mut world, &mut schedule, 1.0 / 60.0);
    let clock = world.resource::<SimClock>();
    assert_eq!(clock.calendar(), calendar.read(calendar.start_ms()));
    assert_eq!(clock.seed(), 99);
    // Its checks.
    for bad in [
        json!({ "seasons": [] }),
        json!({ "ratio": 0, "seasons": [{ "name": "thaw", "days": 1 }] }),
        json!({ "seasons": [{ "name": "Thaw", "days": 1 }] }),
        json!({ "seasons": [{ "name": "thaw", "days": 0 }] }),
        json!({ "start": { "season": 1 }, "seasons": [{ "name": "thaw", "days": 1 }] }),
        json!({ "start": { "day": 2 }, "seasons": [{ "name": "thaw", "days": 1 }] }),
        json!({ "start": { "hour": 24 }, "seasons": [{ "name": "thaw", "days": 1 }] }),
        json!({ "seasons": [{ "name": "thaw", "days": 1 }, { "name": "thaw", "days": 2 }] }),
    ] {
        assert!(
            serde_json::from_value::<Calendar>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    // The default: one 360-day season of 24-hour days.
    let default = Calendar::default();
    assert_eq!(
        (default.ratio(), default.hours_per_day(), default.start_ms()),
        (60.0, 24, 0)
    );
    assert_eq!(default.seasons().collect::<Vec<_>>(), [("year", 360)]);
}

#[test]
fn the_sim_runs_first_in_tick_before_stats_apply_and_effect_tick() {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    SimPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let names: Vec<&str> = schedule.names(Stage::FixedUpdate).collect();
    let at = |name: &str| {
        names
            .iter()
            .position(|held| *held == name)
            .unwrap_or_else(|| panic!("{name} is not in {names:?}"))
    };
    assert!(at("kit_tick") < at(SIM_CLOCK));
    assert!(at(SIM_CLOCK) < at(SIM_PASS));
    assert!(at(SIM_PASS) < at(crate::STATS_APPLY));
    assert!(at(crate::STATS_APPLY) < at(crate::EFFECT_TICK));
    assert!(at(crate::EFFECT_TICK) < at("kit_intent"));
}

use serde_json::json;
