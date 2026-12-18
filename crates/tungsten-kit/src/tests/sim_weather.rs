//! The world's calendar, weather and world stats as kit tests (redo 8.9).

use super::*;
use serde_json::{Value, json};
use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::{CommandBuffer, DataRef, Entity, Plugin, Schedule, Stage, Time};

use crate::foundation::curve::Curve;
use crate::foundation::spans::{Motion, SimState};
use crate::foundation::stats::{StatBoundsList, StatId, Stats, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::sim::SimPlugin;

const STEP: f32 = 1.0 / 60.0;
const HOUR: u64 = 3_600_000;
const MINUTE: u64 = 60_000;

/// What a restored spawn takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// Two seasons of two days, a world minute a step: `thaw` (mean 10, swing
/// 5, daylight 6 to 20) and `frost` (mean −4, swing 3, daylight 8 to 16),
/// both on the `vale` weather, with an ambient light.
fn calendar_json() -> Value {
    json!({
        "ratio": 3600, "seed": 7,
        "seasons": [
            { "name": "thaw", "days": 2, "mean": 10, "swing": 5, "day": "daily",
              "daylight": [6, 20], "weather": "vale" },
            { "name": "frost", "days": 2, "mean": -4, "swing": 3, "day": "daily",
              "daylight": [8, 16], "weather": "vale" }
        ],
        "ambient": { "day": [1, 1, 1], "night": [0.2, 0.2, 0.35] }
    })
}

/// `vale`: six-hour periods from `clear`, with `overcast` and `rain`.
fn vale_json() -> Value {
    json!({ "period": 6, "start": "clear", "states": {
        "clear": { "wind": 2, "next": { "clear": 6, "overcast": 3, "rain": 1 } },
        "overcast": {
            "lines": [
                { "stat": "temperature", "modifier": { "add": -1 } },
                { "stat": "light", "modifier": { "mul": 0.6 } }
            ],
            "wind": [3, 6],
            "next": { "clear": 3, "overcast": 4, "rain": 3 }
        },
        "rain": {
            "lines": [
                { "stat": "rain", "modifier": { "add": 0.8 } },
                { "stat": "temperature", "modifier": { "add": -2 } }
            ],
            "wind": [5, 10],
            "next": { "rain": 3, "overcast": 4, "clear": 2 }
        }
    } })
}

fn weather(value: Value) -> Weather {
    serde_json::from_value(value).unwrap()
}

/// A World with tags, stats and the sim on `calendar`, the weather `vale`,
/// the curve `daily` (−1 at midnight, 1 at 14:00) and `declarations`.
fn rig_with(calendar: Value, declarations: Value) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags([
            "time.day",
            "time.night",
            "season.thaw",
            "season.frost",
            "weather.rain",
        ])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    SimPlugin::new()
        .with_calendar("days")
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert(
        "daily",
        Curve::new([(0.0, -1.0), (14.0, 1.0), (24.0, -1.0)]),
    );
    data.insert("vale", weather(vale_json()));
    let calendar: Calendar = serde_json::from_value(calendar).unwrap();
    data.insert("days", calendar);
    let list: StatBoundsList = serde_json::from_value(declarations).unwrap();
    data.insert("decl", list);
    (world, schedule)
}

fn rig() -> (World, Schedule) {
    rig_with(calendar_json(), json!({}))
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

fn until(world: &mut World, schedule: &mut Schedule, t: u64) {
    while now(world) < t {
        step(world, schedule);
    }
    assert_eq!(now(world), t);
}

/// The period length of `vale`, in world milliseconds.
const PERIOD: u64 = 6 * HOUR;

/// The state the kept history holds for period `index`, by name.
fn kept(world: &World, index: usize) -> &str {
    let state = world.resource::<SimClock>().weather()[index];
    let data = world.resource::<DataRegistry>();
    let vale = data.get::<Weather>("vale").unwrap();
    &vale.states[usize::from(state)].name
}

#[test]
fn the_calendar_and_weather_kinds_check_their_tables_and_tags() {
    let vale = weather(vale_json());
    assert_eq!(
        vale.states().collect::<Vec<_>>(),
        ["clear", "overcast", "rain"]
    );
    assert_eq!((vale.period(), vale.start), (6.0, 0));
    assert_eq!(vale.states[2].tag, "weather.rain");
    assert_eq!(vale.states[1].wind, Wind::Range(3.0, 6.0));
    let back: Weather = serde_json::from_value(serde_json::to_value(&vale).unwrap()).unwrap();
    assert_eq!(back, vale, "a weather round-trips");
    let states = |states: Value| json!({ "period": 6, "start": "clear", "states": states });
    for (bad, why) in [
        (
            json!({ "period": 0, "start": "clear", "states": { "clear": {} } }),
            "period",
        ),
        (
            json!({ "period": 6, "start": "fog", "states": { "clear": {} } }),
            "start: `fog`",
        ),
        (
            json!({ "period": 6, "start": "clear", "states": {} }),
            "1 to 254",
        ),
        (
            states(json!({ "clear": { "next": { "fog": 1 } } })),
            "`fog` is none",
        ),
        (
            states(json!({ "clear": { "next": { "clear": -1 } } })),
            "finite and >= 0",
        ),
        (
            states(json!({ "clear": { "next": { "clear": 0 } } })),
            "sum above 0",
        ),
        (states(json!({ "clear": { "wind": [5, 2] } })), "wind"),
        (states(json!({ "clear": { "wind": -1 } })), "wind"),
        (
            states(json!({ "clear": {}, "Rain": {} })),
            "not a state name",
        ),
        (
            states(json!({ "clear": { "lines": [{ "stat": "Rain", "modifier": { "add": 1 } }] } })),
            "not a stat name",
        ),
        (states(json!({ "clear": { "fog": 1 } })), "unknown field"),
    ] {
        let error = serde_json::from_value::<Weather>(bad.clone())
            .unwrap_err()
            .to_string();
        assert!(error.contains(why), "{bad}: {error}");
    }
    // A calendar's world fields and their checks.
    let season = |extra: Value| {
        let mut season = json!({ "name": "thaw", "days": 2 });
        for (key, value) in extra.as_object().unwrap() {
            season[key] = value.clone();
        }
        json!({ "seasons": [season] })
    };
    for (bad, why) in [
        (season(json!({ "daylight": [20, 6] })), "daylight"),
        (season(json!({ "daylight": [6, 30] })), "daylight"),
        (season(json!({ "weather": "" })), "empty ID"),
        (
            json!({ "seasons": [{ "name": "thaw", "days": 2 }], "ambient": { "day": [1, -1, 1], "night": [0, 0, 0] } }),
            "ambient",
        ),
    ] {
        let error = serde_json::from_value::<Calendar>(bad.clone())
            .unwrap_err()
            .to_string();
        assert!(error.contains(why), "{bad}: {error}");
    }
    let (mut world, _) = rig();
    let calendar: Calendar = serde_json::from_value(calendar_json()).unwrap();
    assert!(calendar.has_world());
    assert!(
        !Calendar::default().has_world(),
        "the default gives no world"
    );
    assert!(DataRef::inline(calendar).check(&world, "days").is_ok());
    // The load checks each season's weather and curve, and one period.
    let unknown: Calendar = serde_json::from_value(season(json!({ "weather": "fog" }))).unwrap();
    let error = DataRef::inline(unknown).check(&world, "days").unwrap_err();
    assert_eq!(
        (error.kind, error.id.as_str()),
        ("weather", "fog"),
        "{error:?}"
    );
    let curveless: Calendar = serde_json::from_value(season(json!({ "day": "dusk" }))).unwrap();
    assert!(DataRef::inline(curveless).check(&world, "days").is_err());
    let mut slow = vale_json();
    slow["period"] = json!(4);
    world
        .resource_mut::<DataRegistry>()
        .insert("slow", weather(slow));
    let mut mixed = calendar_json();
    mixed["seasons"][1]["weather"] = json!("slow");
    let mixed: Calendar = serde_json::from_value(mixed).unwrap();
    let error = DataRef::inline(mixed).check(&world, "days").unwrap_err();
    assert!(error.id.contains("slow"), "{error:?}");
    // A season's and a state's world tags; a line naming one needs the
    // game's declaration, as any tag.
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    assert_eq!(
        world_tags(&world, 0),
        [
            Some("time.night"),
            Some("season.thaw"),
            Some("weather.clear")
        ]
    );
    assert_eq!(world_tags(&world, 7 * HOUR)[0], Some("time.day"));
    let undeclared: StatBoundsList = serde_json::from_value(json!({
        "warmth_rate": { "lines": [{ "modifier": { "add": -1 }, "with": { "all": ["time.dusk"] } }] }
    }))
    .unwrap();
    assert!(DataRef::inline(undeclared).check(&world, "decl").is_err());
    let declared: StatBoundsList = serde_json::from_value(json!({
        "warmth_rate": { "lines": [{ "modifier": { "add": -1 }, "with": { "all": ["time.night"] } }] }
    }))
    .unwrap();
    assert!(DataRef::inline(declared).check(&world, "decl").is_ok());
    // A `from: { world }` names a world stat.
    let unknown: StatBoundsList =
        serde_json::from_value(json!({ "felt": { "from": { "world": "fog" } } })).unwrap();
    assert!(DataRef::inline(unknown).check(&world, "decl").is_err());
    let rain: StatBoundsList =
        serde_json::from_value(json!({ "wet": { "from": { "world": "rain" } } })).unwrap();
    assert!(DataRef::inline(rain).check(&world, "decl").is_ok());
}

#[test]
fn the_timeline_draws_each_period_once_by_its_key_and_keeps_it() {
    // Period 40 read first keeps what periods 0 to 40 read in order keep.
    let (mut first, mut schedule) = rig();
    step(&mut first, &mut schedule);
    extend_weather(&mut first, 40 * PERIOD);
    let (mut ordered, mut schedule) = rig();
    step(&mut ordered, &mut schedule);
    for index in 0..=40 {
        extend_weather(&mut ordered, index * PERIOD);
    }
    let history = first.resource::<SimClock>().weather().to_vec();
    assert_eq!(history.len(), 41);
    assert_eq!(ordered.resource::<SimClock>().weather(), history);
    // The first period holds the start; each later one is drawn from the
    // state before's weights, by the seed and the period's index alone.
    assert_eq!(kept(&first, 0), "clear");
    let vale = weather(vale_json());
    for index in 1..history.len() {
        let before = &vale.states[usize::from(history[index - 1])];
        let unit = keyed_unit(7, WEATHER_KEY, index as u64);
        assert_eq!(history[index], pick(unit, &before.next), "period {index}");
    }
    assert!(
        history
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            > 1,
        "{history:?}"
    );
    // Kept: reading an earlier period draws nothing again.
    extend_weather(&mut first, 3 * PERIOD);
    assert_eq!(first.resource::<SimClock>().weather(), history);
    // Another seed, another weather.
    let mut seeded = calendar_json();
    seeded["seed"] = json!(8);
    let (mut other, mut schedule) = rig_with(seeded, json!({}));
    step(&mut other, &mut schedule);
    extend_weather(&mut other, 40 * PERIOD);
    assert_ne!(other.resource::<SimClock>().weather(), history);
    // A season of another weather starts it at its start.
    let mut storm = vale_json();
    storm["start"] = json!("rain");
    let mut switched = calendar_json();
    switched["seasons"][1]["weather"] = json!("storm");
    let (mut world, mut schedule) = rig_with(switched, json!({}));
    world
        .resource_mut::<DataRegistry>()
        .insert("storm", weather(storm));
    step(&mut world, &mut schedule);
    extend_weather(&mut world, 9 * PERIOD);
    // Frost begins on day 3: period 8.
    assert_eq!(
        world.resource::<SimClock>().weather()[8],
        2,
        "storm's start"
    );
}

#[test]
fn outdoor_temperature_steps_at_each_hour_from_mean_swing_and_weather() {
    let (mut world, mut schedule) = rig();
    until(&mut world, &mut schedule, 3 * 24 * HOUR);
    let daily = |hour: f64| {
        if hour <= 14.0 {
            -1.0 + 2.0 * hour / 14.0
        } else {
            1.0 - 2.0 * (hour - 14.0) / 10.0
        }
    };
    let vale = weather(vale_json());
    let history = world.resource::<SimClock>().weather().to_vec();
    for day in 0..3_u64 {
        let (mean, swing) = if day < 2 { (10.0, 5.0) } else { (-4.0, 3.0) };
        for hour in 0..24_u64 {
            let t = day * 24 * HOUR + hour * HOUR;
            let state = &vale.states[usize::from(history[(t / PERIOD) as usize])];
            let lines: f64 = state
                .lines
                .iter()
                .filter(|(stat, _)| stat == "temperature")
                .map(|(_, modifier)| match modifier {
                    Modifier::Add(add) => f64::from(*add),
                    _ => 0.0,
                })
                .sum();
            let expected = mean + swing * daily(hour as f64) + lines;
            let at = world_stat(&world, "temperature", t).unwrap();
            assert!(
                (at - expected).abs() < 1e-9,
                "day {day} {hour}:00: {at} != {expected}"
            );
            // A step function of the hour: the same to its last minute.
            assert_eq!(world_stat(&world, "temperature", t + 59 * MINUTE), Some(at));
            let rain = world_stat(&world, "rain", t).unwrap();
            assert_eq!(
                rain,
                if state.name == "rain" {
                    f64::from(0.8_f32)
                } else {
                    0.0
                }
            );
        }
    }
    // The wind: the state's speed, or one its range draws per period.
    for (index, &state) in history.iter().enumerate() {
        let t = index as u64 * PERIOD;
        let wind = world_stat(&world, "wind", t).unwrap();
        match vale.states[usize::from(state)].wind {
            Wind::Speed(speed) => assert_eq!(wind, f64::from(speed)),
            Wind::Range(min, max) => {
                assert!((f64::from(min)..=f64::from(max)).contains(&wind), "{wind}");
                assert_eq!(world_stat(&world, "wind", t + PERIOD - 1), Some(wind));
            }
        }
    }
    // A World without a world gives no world stat.
    let (mut plain, mut schedule) = rig_with(
        json!({ "seasons": [{ "name": "year", "days": 9 }] }),
        json!({}),
    );
    step(&mut plain, &mut schedule);
    assert_eq!(world_stat(&plain, "temperature", 0), None);
}

/// A holder with `stats` and a sim state on a 0-minute phase.
fn holder(world: &mut World, stats: Stats) -> Entity {
    world.spawn_with((stats, SimState::new().with_phase(0.0)))
}

/// `stat`'s held motion on `entity`.
fn motion(world: &World, entity: Entity, stat: &str) -> (u64, Motion) {
    let span = world
        .get::<SimState>(entity)
        .unwrap()
        .span_of(StatId::of(stat))
        .copied()
        .unwrap();
    (span.t0, span.motion)
}

#[test]
fn world_tags_join_every_sim_read() {
    let (mut world, mut schedule) = rig_with(
        calendar_json(),
        json!({
            "warmth": { "min": 0, "max": 100, "rate": "warmth_rate" },
            "warmth_rate": { "min": -10, "max": 10, "lines": [
                { "modifier": { "add": -1 }, "with": { "all": ["time.night"] } },
                { "modifier": { "add": -2 }, "with": { "all": ["season.frost"] } },
                { "modifier": { "add": -4 }, "with": { "all": ["weather.rain"] } }
            ] }
        }),
    );
    let warm = holder(
        &mut world,
        Stats::new()
            .with("warmth", 50.0)
            .with_bounds("warmth", 0.0, 100.0)
            .with("warmth_rate", 0.5)
            .with_bounds("warmth_rate", -10.0, 10.0),
    );
    step(&mut world, &mut schedule);
    let vale = weather(vale_json());
    let rain = |world: &World, t: u64| {
        vale.states[usize::from(world_history(world)[(t / PERIOD) as usize])].name == "rain"
    };
    // Each hour the holder reads the world's tags at its event: night until
    // 06:00, day to 20:00, frost from day 3; and the weather's.
    for t in [
        5 * HOUR,
        6 * HOUR,
        19 * HOUR,
        20 * HOUR,
        2 * 24 * HOUR + 7 * HOUR,
        2 * 24 * HOUR + 9 * HOUR,
    ] {
        until(&mut world, &mut schedule, t + MINUTE);
        let (since, Motion::Rate(rate)) = motion(&world, warm, "warmth") else {
            panic!("a rate");
        };
        assert_eq!(since, t, "the hour's event");
        let hour = (t % (24 * HOUR)) / HOUR;
        let frost = t >= 2 * 24 * HOUR;
        let night = if frost {
            !(8..16).contains(&hour)
        } else {
            !(6..20).contains(&hour)
        };
        let expected = 0.5
            - if night { 1.0 } else { 0.0 }
            - if frost { 2.0 } else { 0.0 }
            - if rain(&world, t) { 4.0 } else { 0.0 };
        assert_eq!(rate, expected, "{hour}:00 on day {}", t / (24 * HOUR) + 1);
    }
}

/// The kept weather.
fn world_history(world: &World) -> Vec<u8> {
    world.resource::<SimClock>().weather().to_vec()
}

#[test]
fn daylight_sets_the_light_stat_and_the_ambient_light() {
    let (mut world, mut schedule) = rig();
    let ambient = |world: &World| {
        world
            .get_resource::<tungsten_core::AmbientLight>()
            .map(|light| light.0.to_array())
    };
    step(&mut world, &mut schedule);
    assert_eq!(ambient(&world), Some([0.2, 0.2, 0.35]), "midnight");
    let vale = weather(vale_json());
    let light_of = |world: &World, t: u64| {
        let state = &vale.states[usize::from(world_history(world)[(t / PERIOD) as usize])];
        let overcast = if state.name == "overcast" {
            f64::from(0.6_f32)
        } else {
            1.0
        };
        world_stat(world, "light", t).map(|light| (light, overcast))
    };
    until(&mut world, &mut schedule, 5 * HOUR + 59 * MINUTE);
    assert_eq!(
        light_of(&world, now(&world)).map(|(light, _)| light),
        Some(0.0)
    );
    assert_eq!(ambient(&world), Some([0.2, 0.2, 0.35]));
    step(&mut world, &mut schedule);
    let (light, overcast) = light_of(&world, 6 * HOUR).unwrap();
    assert_eq!(
        light, overcast,
        "daylight from 06:00, an overcast's 0.6 of it"
    );
    assert_eq!(ambient(&world), Some([1.0, 1.0, 1.0]));
    until(&mut world, &mut schedule, 20 * HOUR);
    assert_eq!(
        light_of(&world, 20 * HOUR).map(|(light, _)| light),
        Some(0.0)
    );
    assert_eq!(ambient(&world), Some([0.2, 0.2, 0.35]));
    // Frost's daylight is 08:00 to 16:00.
    until(&mut world, &mut schedule, 2 * 24 * HOUR + 7 * HOUR);
    assert_eq!(ambient(&world), Some([0.2, 0.2, 0.35]));
    until(&mut world, &mut schedule, 2 * 24 * HOUR + 8 * HOUR);
    assert_eq!(ambient(&world), Some([1.0, 1.0, 1.0]));
    // A calendar without an ambient writes none.
    let mut dark = calendar_json();
    dark.as_object_mut().unwrap().remove("ambient");
    let (mut world, mut schedule) = rig_with(dark, json!({}));
    until(&mut world, &mut schedule, 7 * HOUR);
    assert_eq!(ambient(&world), None);
}

#[test]
fn a_from_world_stat_steps_with_the_world_at_hourly_events() {
    let (mut world, mut schedule) = rig_with(
        calendar_json(),
        json!({
            "outdoor": { "min": -50, "max": 50, "from": { "world": "temperature" } },
            "drizzle": { "min": 0, "max": 1, "from": { "world": "rain" } }
        }),
    );
    let walker = holder(
        &mut world,
        Stats::new()
            .with("outdoor", 0.0)
            .with_bounds("outdoor", -50.0, 50.0)
            .with("drizzle", 0.0)
            .with_bounds("drizzle", 0.0, 1.0),
    );
    step(&mut world, &mut schedule);
    let base = |world: &World, stat: &str| {
        f64::from(world.get::<Stats>(walker).unwrap().base(stat).unwrap())
    };
    for t in (0..30).map(|hour| hour * HOUR) {
        let to = t.max(now(&world)) + MINUTE;
        until(&mut world, &mut schedule, to);
        let outdoor = world_stat(&world, "temperature", t).unwrap() as f32;
        assert_eq!(
            base(&world, "outdoor"),
            f64::from(outdoor),
            "at {}:00",
            t / HOUR
        );
        let drizzle = world_stat(&world, "rain", t).unwrap() as f32;
        assert_eq!(base(&world, "drizzle"), f64::from(drizzle));
        // Held to the hour's end: its next event is the next hour.
        let state = world.get::<SimState>(walker).unwrap();
        assert_eq!(state.next_event(), Some(t + HOUR));
    }
    // On the default calendar a holder takes no hour.
    let (mut plain, mut schedule) = rig_with(
        json!({ "seasons": [{ "name": "year", "days": 9 }] }),
        json!({}),
    );
    let idle = holder(&mut plain, Stats::new().with("idle", 1.0));
    until(&mut plain, &mut schedule, 3 * HOUR);
    assert_eq!(plain.get::<SimState>(idle).unwrap().next_event(), None);
}

#[test]
fn the_timeline_and_world_stats_survive_a_save() {
    let declarations = json!({
        "outdoor": { "min": -50, "max": 50, "from": { "world": "temperature" } }
    });
    let (mut world, mut schedule) = rig_with(calendar_json(), declarations.clone());
    let outdoor = || {
        Stats::new()
            .with("outdoor", 0.0)
            .with_bounds("outdoor", -50.0, 50.0)
    };
    let walker = holder(&mut world, outdoor());
    tungsten_core::save::name(&mut world, walker, None, "walker").unwrap();
    until(&mut world, &mut schedule, 30 * HOUR + 17 * MINUTE);
    let saved = capture_world(&world).unwrap();
    let (mut loaded, mut loaded_schedule) = rig_with(calendar_json(), declarations);
    let twin = holder(&mut loaded, outdoor());
    tungsten_core::save::name(&mut loaded, twin, None, "walker").unwrap();
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(loaded.resource::<SimClock>(), world.resource::<SimClock>());
    assert_eq!(world_history(&loaded), world_history(&world));
    for t in [0, 7 * HOUR, 29 * HOUR, 30 * HOUR] {
        assert_eq!(
            world_stat(&loaded, "temperature", t),
            world_stat(&world, "temperature", t)
        );
        assert_eq!(world_tags(&loaded, t), world_tags(&world, t));
    }
    // Both run on: one weather, one value.
    until(&mut world, &mut schedule, 60 * HOUR);
    until(&mut loaded, &mut loaded_schedule, 60 * HOUR);
    assert_eq!(world_history(&loaded), world_history(&world));
    let read = |world: &World, entity: Entity| world.get::<Stats>(entity).unwrap().base("outdoor");
    assert_eq!(read(&loaded, twin), read(&world, walker));
    assert_eq!(
        loaded.get::<SimState>(twin).unwrap().next_event(),
        world.get::<SimState>(walker).unwrap().next_event()
    );
}

/// The round memo's World (redo 9.2, KP6b): eight holders on one phase,
/// each with a rate whose declared lines read the world's tags, an outdoor
/// temperature from the world and a drizzle from its space's rain, the
/// world's outdoors, so each round's events read every part of the
/// round's world; on the reference pass when `reference`.
fn memo_world(reference: bool) -> (World, Schedule, Vec<Entity>) {
    let (mut world, schedule) = rig_with(
        calendar_json(),
        json!({
            "warmth": { "min": 0, "max": 100, "rate": "warmth_rate" },
            "warmth_rate": { "min": -10, "max": 10, "lines": [
                { "modifier": { "add": -1 }, "with": { "all": ["time.night"] } },
                { "modifier": { "add": -2 }, "with": { "all": ["season.frost"] } },
                { "modifier": { "add": -4 }, "with": { "all": ["weather.rain"] } }
            ] },
            "outdoor": { "min": -50, "max": 50, "from": { "world": "temperature" } },
            "drizzle": { "min": 0, "max": 1, "from": { "space": "rain" } }
        }),
    );
    if reference {
        world.insert_resource(crate::sim::pass::ReferencePass);
    }
    let holders = (0..8_u8)
        .map(|at| {
            holder(
                &mut world,
                Stats::new()
                    .with("warmth", 40.0 + f32::from(at))
                    .with_bounds("warmth", 0.0, 100.0)
                    .with("warmth_rate", 0.5)
                    .with_bounds("warmth_rate", -10.0, 10.0)
                    .with("outdoor", 0.0)
                    .with_bounds("outdoor", -50.0, 50.0)
                    .with("drizzle", 0.0)
                    .with_bounds("drizzle", 0.0, 1.0),
            )
        })
        .collect();
    (world, schedule, holders)
}

/// The reads the round's world answered.
fn memo_reads(world: &World) -> u64 {
    world
        .resource::<crate::sim::pass::SimRuntime>()
        .memo
        .reads
        .get()
}

#[test]
fn round_memo_each_round_reads_the_world_the_reference_pass_reads() {
    // Each read of a round's world is checked against the weather's own as
    // it runs; the two Worlds then end alike through three days of hours'
    // parts, weather periods and frost from day 3, and a skip's rounds.
    let (mut kept, mut kept_schedule, kept_holders) = memo_world(false);
    let (mut old, mut old_schedule, old_holders) = memo_world(true);
    let end = 3 * 24 * HOUR + 5 * HOUR;
    until(&mut kept, &mut kept_schedule, end);
    until(&mut old, &mut old_schedule, end);
    let live = memo_reads(&kept);
    assert!(live > 0, "the live rounds read their world");
    for world in [&mut kept, &mut old] {
        crate::sim::skip(world, end + 30 * HOUR, &[]).unwrap();
    }
    assert!(memo_reads(&kept) > live, "the skip's rounds read theirs");
    assert_eq!(memo_reads(&old), 0, "the reference pass reads the weather");
    let runtime = kept.resource::<crate::sim::pass::SimRuntime>();
    assert_eq!(runtime.memo.held_at(), None, "let go at the round's end");
    assert_eq!(kept_holders, old_holders);
    for &entity in &kept_holders {
        let (a, b) = (
            kept.get::<SimState>(entity).unwrap(),
            old.get::<SimState>(entity).unwrap(),
        );
        assert_eq!(a, b);
        assert_eq!(
            a.span_bits().collect::<Vec<_>>(),
            b.span_bits().collect::<Vec<_>>()
        );
        assert_eq!(kept.get::<Stats>(entity), old.get::<Stats>(entity));
    }
    assert_eq!(world_history(&kept), world_history(&old));
}

#[test]
fn round_memo_a_world_kept_past_its_round_fails_the_check() {
    // The control: the round's world kept when the time moves, taking the
    // new time alone, fails the check of its reads at the next hour's
    // round, whose temperature it holds an hour old; the first round's
    // reads pass.
    let (mut world, mut schedule, _) = memo_world(false);
    world.insert_resource(crate::sim::pass::StaleRoundMemo);
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        until(&mut world, &mut schedule, 6 * HOUR);
    }));
    let Err(panic) = run else {
        panic!("a round's world kept past its round passed the check");
    };
    let message = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or_default();
    assert!(message.contains("is stale at 7200000"), "{message}");
    assert!(memo_reads(&world) > 0, "the first round's reads passed");
}

/// Sexton's grey-box kit: the public reads are the crate's at the clock's
/// now.
#[test]
fn world_stat_and_world_tags_read_the_clocks_now() {
    let (mut world, mut schedule) = rig();
    // Before the clock's first step no calendar gives a world.
    assert_eq!(crate::sim::world_stat(&world, "temperature"), None);
    assert_eq!(crate::sim::world_tags(&world), [None; 3]);
    for t in [HOUR, 14 * HOUR, 30 * HOUR, 3 * 24 * HOUR + 2 * HOUR] {
        until(&mut world, &mut schedule, t);
        for stat in ["temperature", "light", "wind", "rain"] {
            let read = crate::sim::world_stat(&world, stat);
            assert!(read.is_some(), "{stat} at {t}");
            assert_eq!(read, world_stat(&world, stat, t), "{stat} at {t}");
        }
        assert_eq!(
            crate::sim::world_tags(&world),
            world_tags(&world, t),
            "at {t}"
        );
    }
    // The fourth day's small hours: the frost's night, 02:00 on its curve.
    let tags = crate::sim::world_tags(&world);
    assert_eq!(tags[..2], [Some("time.night"), Some("season.frost")]);
    assert_eq!(tags[2].map(|tag| tag.starts_with("weather.")), Some(true));
    assert_ne!(
        crate::sim::world_stat(&world, "temperature"),
        world_stat(&world, "temperature", 14 * HOUR),
        "now's, not an earlier hour's"
    );
    // A World with no clock reads nothing.
    let bare = World::new();
    assert_eq!(crate::sim::world_stat(&bare, "temperature"), None);
    assert_eq!(crate::sim::world_tags(&bare), [None; 3]);
}
