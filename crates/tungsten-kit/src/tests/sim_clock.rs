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

#[test]
fn set_speed_raises_the_step_cap_and_reports_the_speed_reached() {
    let (mut world, mut schedule) = rig(None);
    assert_eq!(
        world.resource::<SimClock>().speed_reached(),
        None,
        "no frame yet"
    );
    // 1×: two steps a frame of room, one taken.
    SimClock::set_speed(&mut world, 1.0);
    assert_eq!(world.resource::<Time>().max_steps_per_frame(), 2);
    for _ in 0..90 {
        frame(&mut world, &mut schedule, 1.0 / 60.0);
    }
    let reached = world.resource::<SimClock>().speed_reached().unwrap();
    assert!((reached - 1.0).abs() < 1e-3, "{reached}");
    // 4×: the scale and ceil(4 × 60 / 60) + 1 = 5 steps a frame.
    SimClock::set_speed(&mut world, 4.0);
    assert_eq!(world.resource::<Time>().scale(), 4.0);
    assert_eq!(world.resource::<Time>().max_steps_per_frame(), 5);
    for _ in 0..90 {
        frame(&mut world, &mut schedule, 1.0 / 60.0);
    }
    let reached = world.resource::<SimClock>().speed_reached().unwrap();
    assert!((reached - 4.0).abs() < 1e-3, "{reached}");
    // A cap below the speed drops steps: the speed reached says so.
    world.resource_mut::<Time>().set_max_steps_per_frame(2);
    for _ in 0..90 {
        frame(&mut world, &mut schedule, 1.0 / 60.0);
    }
    let reached = world.resource::<SimClock>().speed_reached().unwrap();
    assert!((reached - 2.0).abs() < 1e-3, "{reached}");
    // A speed not finite and above 0 changes nothing.
    SimClock::set_speed(&mut world, 0.0);
    SimClock::set_speed(&mut world, f32::NAN);
    assert_eq!(world.resource::<Time>().scale(), 4.0);
}

#[test]
fn at_3x_and_6x_no_step_drops_and_world_time_keeps_pace() {
    for speed in [3.0_f32, 6.0] {
        let (mut world, mut schedule) = rig(None);
        SimClock::set_speed(&mut world, speed);
        frame(&mut world, &mut schedule, 1.0 / 60.0);
        let start = now(&world);
        let frames = 600;
        for _ in 0..frames {
            frame(&mut world, &mut schedule, 1.0 / 60.0);
            let time = world.resource::<Time>();
            assert_eq!(time.dropped_this_frame(), 0.0, "{speed}x drops no step");
            assert_eq!(time.fixed_steps_this_frame(), speed as u32);
        }
        // At the default ratio a step is 1,000 world milliseconds.
        assert_eq!(now(&world) - start, frames * speed as u64 * 1_000);
        let reached = world.resource::<SimClock>().speed_reached().unwrap();
        assert!((reached - speed).abs() < 1e-3, "{speed}x reached {reached}");
    }
}

#[test]
fn the_sim_probes_and_actions_read_and_drive_it() {
    use serde_json::{Value, json};
    use tungsten_core::script::ScriptHooks;

    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    crate::foundation::stats::StatsPlugin::new().build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.insert_resource(crate::foundation::explain::KitExplain::new());
    let list: crate::foundation::stats::StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate" }, "food_rate": { "min": -10, "max": 10 }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("needs", list);
    assert_eq!(
        ScriptHooks::read_probe(&world, "sim_time", &Value::Null),
        Ok(Value::Null)
    );
    let pell = world.spawn_with((
        crate::foundation::stats::Stats::new()
            .with("food", 1.0)
            .with_bounds("food", 0.0, 1.0)
            .with("food_rate", -0.5),
        crate::foundation::tags::Tags::new(["pell"]),
        crate::foundation::spans::SimState::new(),
    ));
    frame(&mut world, &mut schedule, 1.0 / 60.0);
    let time = ScriptHooks::read_probe(&world, "sim_time", &Value::Null).unwrap();
    assert_eq!(
        (
            time["now"].clone(),
            time["day"].clone(),
            time["season"].clone()
        ),
        (json!(0), json!(1), json!("year"))
    );
    // A holder's value by its slot or a tag, null for a stat it does not
    // simulate.
    let by_slot = json!({ "entity": pell.id(), "stat": "food" });
    assert_eq!(
        ScriptHooks::read_probe(&world, "sim_value", &by_slot),
        Ok(json!(1.0))
    );
    let by_tag = json!({ "entity": "pell", "stat": "food_rate" });
    assert_eq!(
        ScriptHooks::read_probe(&world, "sim_value", &by_tag),
        Ok(Value::Null)
    );
    assert!(
        ScriptHooks::read_probe(
            &world,
            "sim_value",
            &json!({ "entity": "nobody", "stat": "food" })
        )
        .is_err()
    );
    let rate = ScriptHooks::read_probe(&world, "explain_rate", &by_slot).unwrap();
    assert!(rate.as_str().unwrap().contains("rate food_rate"), "{rate}");
    // A skip by the action, then its record by the probe.
    ScriptHooks::call_action(
        &mut world,
        "sim_skip",
        &json!({ "until": 3_600_000, "watch": ["pell"] }),
    )
    .unwrap();
    assert_eq!(now(&world), 3_600_000);
    let food = ScriptHooks::read_probe(&world, "sim_value", &by_slot).unwrap();
    assert!((food.as_f64().unwrap() - 0.5).abs() < 1e-12, "{food}");
    let record = ScriptHooks::read_probe(&world, "explain_skip", &Value::Null).unwrap();
    assert!(
        record
            .as_str()
            .unwrap()
            .contains("ended at its time, 1 watched"),
        "{record}"
    );
    assert!(
        ScriptHooks::call_action(&mut world, "sim_skip", &json!({ "until": 1 })).is_err(),
        "a past time"
    );
    // The speed by the action.
    ScriptHooks::call_action(&mut world, "sim_speed", &json!({ "speed": 3 })).unwrap();
    assert_eq!(world.resource::<Time>().scale(), 3.0);
    assert!(ScriptHooks::call_action(&mut world, "sim_speed", &json!({ "speed": -1 })).is_err());
}
