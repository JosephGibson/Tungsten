//! The storyteller as kit tests (redo 8.9's second part, §2.7).

use super::*;
use serde_json::{Value, json};
use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::{AudioCommands, CommandBuffer, PrefabRegistry, ShakeEvent, Stage, Time};

use crate::damage::effects::EffectsPlugin;
use crate::foundation::spans::SimState;
use crate::foundation::stats::{StatBoundsList, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::foundation::trace::KitTrace;
use crate::sim::{SimPlugin, SkipReason, Space, SpaceShape, SpacesPlugin, skip};
use crate::{CountersPlugin, CuesPlugin, Flags, Stats, Tags};

const STEP: f32 = 1.0 / 60.0;
const HOUR: u64 = 3_600_000;
const DAY: u64 = 24 * HOUR;

/// What a restore's spawns take.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// A World with the cues, the game's counters and flags, the sim on a
/// calendar of a world minute a step from 06:00 of day 1, the storyteller,
/// and three world cues that each count on the game's own: `trader`
/// (`traders`), `cold` (`colds`) and `alarm` (`alarms`).
fn rig() -> (World, Schedule) {
    rig_with(false)
}

/// [`rig`], with the tags, the stats, the effects and the spaces when
/// `spaces` is set: a `progress` that rises by its `build_rate` an hour and
/// the tag `space.mess`.
fn rig_with(spaces: bool) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(PrefabRegistry::new());
    world.insert_resource(KitTrace::default());
    world.insert_resource(AudioCommands::new());
    world.register_event::<ShakeEvent>();
    let mut schedule = Schedule::new();
    CuesPlugin.build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    if spaces {
        TagsPlugin::new()
            .with_tags(["space.mess", "time.day", "time.night"])
            .build(&mut schedule, &mut world);
        StatsPlugin::new().build(&mut schedule, &mut world);
        EffectsPlugin.build(&mut schedule, &mut world);
    }
    SimPlugin::new()
        .with_calendar("days")
        .build(&mut schedule, &mut world);
    if spaces {
        SpacesPlugin.build(&mut schedule, &mut world);
        let list: StatBoundsList = serde_json::from_value(json!({
            "progress": { "min": 0, "max": 1, "rate": "build_rate" },
            "build_rate": { "min": 0, "max": 100 }
        }))
        .unwrap();
        world.resource_mut::<DataRegistry>().insert("decl", list);
    }
    StorytellerPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 6 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    for (id, counter) in [
        ("trader", "traders"),
        ("cold", "colds"),
        ("alarm", "alarms"),
    ] {
        let cue: WorldCueActions = serde_json::from_value(
            json!([{ "counter": { "name": counter, "add": 1, "target": "game" } }]),
        )
        .unwrap();
        data.insert(id, cue);
    }
    (world, schedule)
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

/// The `storytellers` entry `id` from its data form.
fn entry(world: &mut World, id: &str, value: Value) {
    let entry: StorytellerEntry = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, entry);
}

/// The storyteller's log: each firing's time from its start, and event.
fn log(world: &World) -> Vec<(u64, String)> {
    let teller = world.resource::<Storyteller>();
    teller
        .log()
        .map(|firing| (firing.at() - teller.start(), firing.event().to_owned()))
        .collect()
}

fn points(world: &World) -> f64 {
    world.resource::<Storyteller>().points()
}

/// The game's own count of `name`.
fn count(world: &World, name: &str) -> i64 {
    world.resource::<Counters>().get(name)
}

/// Runs `n` checks.
fn run_checks(world: &mut World, n: u64) -> Vec<bool> {
    (0..n).map(|_| run_check(world).unwrap()).collect()
}

/// Skips to `until`, a step after each firing so its cue plays, as a game
/// skipping by its storyteller does.
fn to(world: &mut World, schedule: &mut Schedule, until: u64) {
    while now(world) < until {
        let done = skip(world, until, &[]).unwrap();
        if done.reason == SkipReason::Story {
            step(world, schedule);
        }
    }
}

/// A storyteller of three events: its points 3 × wealth × days a check,
/// four checks a day, five days on and two off; `trader` from day 1 every
/// third day, `cold_snap` from day 5 every eighth, and `alarm` from day 10
/// every sixth once two traders came.
fn steady(world: &mut World) {
    entry(
        world,
        "steady",
        json!({
            "every": 6,
            "phases": { "on": 5, "off": 2 },
            "points": {
                "per_day": 12,
                "wealth": { "counter": "wealth", "curve": [[0, 0.5], [100, 1.5]] },
                "days": [[0, 1], [60, 2]]
            },
            "events": [
                { "id": "trader", "cost": 10, "weight": 3, "after": 1, "cooldown": 3, "cue": "trader" },
                { "id": "cold_snap", "cost": 15, "after": 5, "cooldown": 8, "cue": "cold" },
                {
                    "id": "alarm", "cost": 25, "weight": 2, "after": 10, "cooldown": 6,
                    "when": { "counter": { "name": "traders", "min": 2, "target": "game" } },
                    "cue": "alarm"
                }
            ]
        }),
    );
    world.resource_mut::<Counters>().set("wealth", 50);
}

#[test]
fn points_grow_only_in_on_phases_by_the_curves() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    entry(
        &mut world,
        "paced",
        json!({
            "every": 6,
            "phases": { "on": 1, "off": 1 },
            "points": {
                "per_day": 8,
                "wealth": { "counter": "wealth", "curve": [[0, 1], [10, 2]] },
                "days": [[0, 1], [4, 3]]
            },
            "events": [{ "id": "never", "cost": 1_000_000, "cue": "trader" }]
        }),
    );
    world.resource_mut::<Counters>().set("wealth", 5);
    assert!(start_storyteller(&mut world, "paced", 1));
    // 8 a day × 1.5 × (1 + days / 2) × 6 / 24: 3 × (1 + hours / 48) in the
    // first day, none in the second, 6 at the third's first check.
    let mut grown = Vec::new();
    for _ in 0..8 {
        assert_eq!(run_check(&mut world), Some(false));
        grown.push(points(&world));
    }
    let want = [3.375, 7.125, 11.25, 11.25, 11.25, 11.25, 11.25, 17.25];
    for (got, want) in grown.iter().zip(want) {
        assert!((got - want).abs() < 1e-9, "{grown:?}");
    }
    // No wealth, days or phases: 1, 1 and always on (Q13).
    entry(
        &mut world,
        "plain",
        json!({ "every": 6, "points": { "per_day": 8 }, "events": [{ "id": "never", "cost": 1_000_000, "cue": "trader" }] }),
    );
    assert!(start_storyteller(&mut world, "plain", 1));
    run_checks(&mut world, 3);
    assert!((points(&world) - 6.0).abs() < 1e-9);
}

#[test]
fn a_draw_is_keyed_by_its_seed_and_check() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    entry(
        &mut world,
        "coin",
        json!({
            "every": 1,
            "points": { "per_day": 0 },
            "events": [
                { "id": "heads", "cost": 0, "cue": "trader" },
                { "id": "tails", "cost": 0, "weight": 3, "cue": "cold" }
            ]
        }),
    );
    let drawn = |world: &mut World, seed: u64| -> Vec<String> {
        assert!(start_storyteller(world, "coin", seed));
        assert!(run_checks(world, 40).into_iter().all(|fired| fired));
        log(world).into_iter().map(|(_, event)| event).collect()
    };
    let first = drawn(&mut world, 11);
    let want: Vec<&str> = (0..40)
        .map(|check| {
            if keyed_unit(11, DRAW_KEY, check) * 4.0 < 1.0 {
                "heads"
            } else {
                "tails"
            }
        })
        .collect();
    assert_eq!(first, want);
    assert!(first.iter().any(|event| event == "heads"));
    assert_eq!(drawn(&mut world, 11), first, "a seed draws as it did");
    assert_ne!(drawn(&mut world, 12), first, "another seed draws others");
}

#[test]
fn after_and_cooldown_hold_an_event_back() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    entry(
        &mut world,
        "slow",
        json!({
            "every": 6,
            "points": { "per_day": 0 },
            "events": [{ "id": "visit", "cost": 0, "after": 1, "cooldown": 0.5, "cue": "trader" }]
        }),
    );
    assert!(start_storyteller(&mut world, "slow", 1));
    run_checks(&mut world, 12);
    let visit = |hours: u64| (hours * HOUR, "visit".to_owned());
    assert_eq!(
        log(&world),
        [visit(24), visit(36), visit(48), visit(60), visit(72)]
    );
    assert_eq!(
        world.resource::<Storyteller>().last_fired("visit"),
        Some(world.resource::<Storyteller>().start() + 72 * HOUR)
    );
}

#[test]
fn when_holds_an_event_back_reading_the_games_own() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    entry(
        &mut world,
        "gated",
        json!({
            "every": 6,
            "points": { "per_day": 0 },
            "events": [
                { "id": "open", "cost": 0, "when": { "flag": { "name": "gate", "target": "game" } }, "cue": "trader" },
                { "id": "mine", "cost": 0, "when": { "flag": "gate" }, "cue": "cold" }
            ]
        }),
    );
    assert!(start_storyteller(&mut world, "gated", 1));
    assert_eq!(run_checks(&mut world, 2), [false, false]);
    world.resource_mut::<Flags>().set("gate", true);
    assert_eq!(run_checks(&mut world, 2), [true, true]);
    // A form on `self` has no subject to read: `mine` never fires.
    let open = |hours: u64| (hours * HOUR, "open".to_owned());
    assert_eq!(log(&world), [open(18), open(24)]);
}

#[test]
fn a_firing_plays_its_cue_once_in_live_play() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    entry(
        &mut world,
        "once",
        json!({
            "every": 1,
            "points": { "per_day": 24 },
            "events": [{ "id": "visit", "cost": 3, "cooldown": 100, "cue": "trader" }]
        }),
    );
    assert!(start_storyteller(&mut world, "once", 1));
    // A point an hour: the third hour's check fires, at its step.
    for _ in 0..179 {
        step(&mut world, &mut schedule);
    }
    assert!(log(&world).is_empty());
    step(&mut world, &mut schedule);
    assert_eq!(log(&world), [(3 * HOUR, "visit".to_owned())]);
    step(&mut world, &mut schedule);
    assert_eq!(count(&world, "traders"), 1);
    for _ in 0..600 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(count(&world, "traders"), 1, "played once");
    assert_eq!(log(&world).len(), 1);
}

#[test]
fn the_log_keeps_the_last_256_firings() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    entry(
        &mut world,
        "busy",
        json!({ "every": 1, "points": { "per_day": 0 }, "events": [{ "id": "tick", "cost": 0, "cue": "trader" }] }),
    );
    assert!(start_storyteller(&mut world, "busy", 1));
    run_checks(&mut world, 300);
    let log = log(&world);
    assert_eq!(log.len(), 256);
    assert_eq!((log[0].0, log[255].0), (45 * HOUR, 300 * HOUR));
    assert_eq!(world.resource::<Storyteller>().checks(), 300);
}

#[test]
fn a_save_at_day_30_replays_to_day_60() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    steady(&mut world);
    assert!(start_storyteller(&mut world, "steady", 2026));
    let start = world.resource::<Storyteller>().start();
    to(&mut world, &mut schedule, start + 30 * DAY);
    let saved = capture_world(&world).unwrap();
    let at_save = (log(&world), points(&world), count(&world, "traders"));
    to(&mut world, &mut schedule, start + 60 * DAY);
    let whole = (log(&world), points(&world), count(&world, "traders"));
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    assert_eq!(
        (log(&world), points(&world), count(&world, "traders")),
        at_save
    );
    to(&mut world, &mut schedule, start + 60 * DAY);
    assert_eq!(
        (log(&world), points(&world), count(&world, "traders")),
        whole
    );
    let events = |log: &[(u64, String)], id: &str| log.iter().filter(|(_, e)| e == id).count();
    assert!(at_save.0.len() < whole.0.len());
    for id in ["trader", "cold_snap", "alarm"] {
        assert!(events(&whole.0, id) > 0, "{id}: {:?}", whole.0);
    }
    assert_eq!(
        i64::try_from(events(&whole.0, "trader")).unwrap(),
        whole.2,
        "each trader's cue played"
    );
}

#[test]
fn live_and_skipped_logs_are_equal() {
    let start = |world: &mut World, schedule: &mut Schedule| {
        step(world, schedule);
        steady(world);
        assert!(start_storyteller(world, "steady", 7));
    };
    let (mut live, mut live_schedule) = rig();
    start(&mut live, &mut live_schedule);
    // Twelve world days at a world minute a step.
    for _ in 0..12 * 24 * 60 {
        step(&mut live, &mut live_schedule);
    }
    let (mut skipped, mut skipped_schedule) = rig();
    start(&mut skipped, &mut skipped_schedule);
    let until = skipped.resource::<Storyteller>().start() + 12 * DAY;
    to(&mut skipped, &mut skipped_schedule, until);
    assert!(log(&live).len() >= 5, "{:?}", log(&live));
    assert_eq!(log(&skipped), log(&live));
    assert_eq!(points(&skipped).to_bits(), points(&live).to_bits());
    assert_eq!(
        skipped.resource::<Storyteller>().checks(),
        live.resource::<Storyteller>().checks()
    );
}

#[test]
fn start_storyteller_refuses_an_unknown_entry_or_no_clock() {
    let (mut world, mut schedule) = rig();
    steady(&mut world);
    assert!(!start_storyteller(&mut world, "wild", 1));
    assert!(!world.has_resource::<Storyteller>());
    // Before the clock's first step: from the start that step takes.
    assert!(start_storyteller(&mut world, "steady", 1));
    assert_eq!(world.resource::<Storyteller>().start(), 6 * HOUR);
    step(&mut world, &mut schedule);
    assert_eq!(now(&world), 6 * HOUR);
    // No sim clock: nothing to start from.
    let mut bare = World::new();
    let mut bare_schedule = Schedule::new();
    CuesPlugin.build(&mut bare_schedule, &mut bare);
    StorytellerPlugin.build(&mut bare_schedule, &mut bare);
    entry(
        &mut bare,
        "plain",
        json!({ "every": 6, "points": { "per_day": 8 }, "events": [{ "id": "never", "cost": 1, "cue": "trader" }] }),
    );
    assert!(!start_storyteller(&mut bare, "plain", 1));
}

#[test]
fn an_entry_refuses_bad_values_and_the_load_checks_its_cues_and_curves() {
    let good = json!({
        "every": 6,
        "points": { "per_day": 12 },
        "events": [{ "id": "trader", "cost": 10, "cue": "trader" }]
    });
    let with = |path: &[&str], value: Value| {
        let mut changed = good.clone();
        let mut at = &mut changed;
        for key in &path[..path.len() - 1] {
            at = match key.parse::<usize>() {
                Ok(i) => &mut at[i],
                Err(_) => &mut at[*key],
            };
        }
        at[path[path.len() - 1]] = value;
        changed
    };
    for (bad, why) in [
        (with(&["every"], json!(0)), "every"),
        (with(&["every"], json!(0.005)), "every"),
        (with(&["events"], json!([])), "events"),
        (with(&["events", "0", "id"], json!("Trader")), "id"),
        (with(&["events", "0", "weight"], json!(0)), "weight"),
        (with(&["events", "0", "cooldown"], json!(-1)), "cooldown"),
        (with(&["phases"], json!({ "on": 0, "off": 1 })), "on"),
        (
            with(
                &["points", "wealth"],
                json!({ "counter": "Wealth", "curve": [[0, 1]] }),
            ),
            "counter",
        ),
    ] {
        let error = serde_json::from_value::<StorytellerEntry>(bad.clone()).unwrap_err();
        assert!(error.to_string().contains(why), "{bad}: {error}");
    }
    let (world, _) = rig();
    let read = |value: Value| serde_json::from_value::<StorytellerEntry>(value).unwrap();
    assert!(check_entry(&read(good.clone()), &world).is_ok());
    let missing = check_entry(
        &read(with(&["events", "0", "cue"], json!("parade"))),
        &world,
    )
    .unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.kind, missing.id.as_str()),
        ("events.0.cue", WORLD_CUES, "parade")
    );
    let missing = check_entry(&read(with(&["points", "days"], json!("ramp"))), &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("points.days", "ramp")
    );
}

#[test]
fn a_save_through_a_slots_text_keeps_the_storytellers_points_to_the_bit() {
    use tungsten_core::save::WorldSave;
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    // 12 a day at a wealth curve's 0.7, four checks a day: a growth a check
    // that is no dyadic number, and no event it can afford.
    entry(
        &mut world,
        "lean",
        json!({
            "every": 6,
            "points": {
                "per_day": 12,
                "wealth": { "counter": "wealth", "curve": [[0, 0.7], [100, 0.7]] }
            },
            "events": [{ "id": "never", "cost": 1_000_000, "cue": "trader" }]
        }),
    );
    assert!(start_storyteller(&mut world, "lean", 1));
    // After each check, the World saved, written as a slot's text, read
    // back and restored: the first check whose points came back as other
    // bits, with the points kept and the points loaded.
    let mut off = None;
    for check in 1..=200 {
        assert_eq!(run_check(&mut world), Some(false));
        let kept = points(&world);
        let text = serde_json::to_string(&capture_world(&world).unwrap()).unwrap();
        let read: WorldSave = serde_json::from_str(&text).unwrap();
        restore_world(&mut world, &read, &(Restored,)).unwrap();
        let loaded = points(&world);
        if loaded.to_bits() != kept.to_bits() {
            off = Some((check, kept, loaded));
            break;
        }
    }
    assert_eq!(
        off, None,
        "a save through text loads the points it kept: (check, kept, loaded)"
    );
}

#[test]
fn an_entry_that_loads_runs_its_checks_whatever_its_phases_days() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    // 3e11 days on: more world milliseconds than a `u64` holds, on a 24 h
    // day. An entry the load refuses for it has no check to run.
    let long = json!({
        "every": 6,
        "phases": { "on": 3e11, "off": 1 },
        "points": { "per_day": 8 },
        "events": [{ "id": "never", "cost": 1_000_000, "cue": "trader" }]
    });
    let Ok(long) = serde_json::from_value::<StorytellerEntry>(long) else {
        return;
    };
    world.resource_mut::<DataRegistry>().insert("long", long);
    assert!(start_storyteller(&mut world, "long", 1));
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_check(&mut world)));
    assert_eq!(
        ran.ok(),
        Some(Some(false)),
        "its first check runs, in its on phase: none, it panicked"
    );
}

/// A check a world hour that fires `raid` at a point.
fn raids(world: &mut World) {
    entry(
        world,
        "raids",
        json!({ "every": 1, "points": { "per_day": 24 }, "events": [{ "id": "raid", "cost": 1, "cue": "alarm" }] }),
    );
}

#[test]
fn an_overdue_check_that_fires_stops_a_skip_at_now() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    raids(&mut world);
    assert!(start_storyteller(&mut world, "raids", 3));
    // The clock two hours on, its system yet to run the checks there.
    let from = world.resource::<Storyteller>().start() + 2 * HOUR;
    world.resource_mut::<SimClock>().set_now(from);
    let done = skip(&mut world, from + 5 * HOUR, &[]).unwrap();
    assert_eq!((done.reached, done.reason), (from, SkipReason::Story));
    assert_eq!(now(&world), from, "never back");
    assert_eq!(
        log(&world),
        [(HOUR, "raid".to_owned()), (2 * HOUR, "raid".to_owned())]
    );
}

#[test]
fn a_missing_entry_holds_its_checks_live_and_skipped() {
    let (mut world, mut schedule) = rig();
    step(&mut world, &mut schedule);
    raids(&mut world);
    assert!(start_storyteller(&mut world, "raids", 3));
    world.resource_mut::<Storyteller>().entry = "gone".to_owned();
    // Three world hours stepped, five skipped: no check runs.
    for _ in 0..3 * 60 {
        step(&mut world, &mut schedule);
    }
    let until = now(&world) + 5 * HOUR;
    assert_eq!(
        skip(&mut world, until, &[]).unwrap().reason,
        SkipReason::Until
    );
    let teller = world.resource::<Storyteller>();
    assert_eq!((teller.checks(), teller.next_check()), (0, until));
    // Back: one check at once, then one an hour.
    world.resource_mut::<Storyteller>().entry = "raids".to_owned();
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Storyteller>().checks(), 1);
    for _ in 0..60 {
        step(&mut world, &mut schedule);
    }
    let teller = world.resource::<Storyteller>();
    assert_eq!(
        (teller.checks(), teller.next_check()),
        (2, until + 2 * HOUR)
    );
    assert_eq!(count(&world, "alarms"), 2);
}

// Sexton's spiral: a check reads its conditions at its own time.

/// The `watch` storyteller of the sim recipes: a check every three world
/// hours from 06:00 of day 0, `night_alarm` from 21:00 to 04:00,
/// `second_morning` at day 1's 06:00 alone and `hall_trade` from 08:00 to
/// 19:00 once the space tagged `space.mess` is nine tenths built. One gate
/// at most holds at a check, so the seed draws nothing.
fn watch(world: &mut World) {
    entry(
        world,
        "watch",
        json!({
            "every": 3,
            "points": { "per_day": 24 },
            "events": [
                { "id": "night_alarm", "cost": 1, "when": { "hour": { "min": 21, "max": 4 } }, "cue": "alarm" },
                {
                    "id": "second_morning", "cost": 1,
                    "when": { "all": [{ "day": { "min": 1, "max": 1 } }, { "hour": { "min": 5, "max": 7 } }] },
                    "cue": "cold"
                },
                {
                    "id": "hall_trade", "cost": 1,
                    "when": { "all": [
                        { "space": { "stat": "progress", "min": 0.9, "tag": "space.mess" } },
                        { "hour": { "min": 8, "max": 19 } }
                    ] },
                    "cue": "trader"
                }
            ]
        }),
    );
}

/// A mess hall that builds 0.04 of itself a world hour, and the `watch`
/// storyteller started at the rig's first step.
fn watched() -> (World, Schedule) {
    let (mut world, mut schedule) = rig_with(true);
    world.spawn_with((
        Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0])),
        Stats::new()
            .with("progress", 0.0)
            .with_bounds("progress", 0.0, 1.0)
            .with("build_rate", 0.04)
            .with_bounds("build_rate", 0.0, 100.0),
        Tags::new(["space.mess"]),
        SimState::new(),
    ));
    step(&mut world, &mut schedule);
    watch(&mut world);
    assert!(start_storyteller(&mut world, "watch", 7));
    (world, schedule)
}

#[test]
fn a_skipped_span_fires_what_the_ticked_span_fires_by_the_clock() {
    let (mut ticked, mut ticked_schedule) = watched();
    let start = ticked.resource::<Storyteller>().start();
    assert_eq!(start, 6 * HOUR, "06:00 of day 0");
    // Fifty-two world hours at a world minute a step: to day 2's 10:00.
    while now(&ticked) < start + 52 * HOUR {
        step(&mut ticked, &mut ticked_schedule);
    }
    let expected: Vec<(u64, String)> = [
        (15, "night_alarm"),
        (18, "night_alarm"),
        (21, "night_alarm"),
        (24, "second_morning"),
        (27, "hall_trade"),
        (30, "hall_trade"),
        (33, "hall_trade"),
        (36, "hall_trade"),
        (39, "night_alarm"),
        (42, "night_alarm"),
        (45, "night_alarm"),
        (51, "hall_trade"),
    ]
    .map(|(hours, event)| (hours * HOUR, event.to_owned()))
    .into();
    assert_eq!(log(&ticked), expected);

    // The same span by skips, each going on from the firing that ended the
    // one before: every check reads its own hour, day and the hall's span.
    let (mut skipped, mut skipped_schedule) = watched();
    to(&mut skipped, &mut skipped_schedule, start + 52 * HOUR);
    assert_eq!(
        log(&skipped),
        log(&ticked),
        "event for event, time for time"
    );
    assert_eq!(
        skipped.resource::<Storyteller>().checks(),
        ticked.resource::<Storyteller>().checks()
    );
    assert_eq!(points(&skipped).to_bits(), points(&ticked).to_bits());
    assert_eq!(
        ["alarms", "colds", "traders"].map(|name| count(&skipped, name)),
        [6, 1, 5],
        "each firing's cue played at the step after it"
    );

    // One skip with no step between: it ends at the first firing, 21:00 of
    // day 0, the clock there and the checks before it run at their times.
    let (mut once, _) = watched();
    let done = skip(&mut once, start + 52 * HOUR, &[]).unwrap();
    assert_eq!(
        (done.reached, done.reason),
        (start + 15 * HOUR, SkipReason::Story)
    );
    assert_eq!(log(&once), expected[..1]);
}

#[test]
fn a_catch_up_reads_each_check_at_its_own_time() {
    let (mut world, mut schedule) = watched();
    let start = world.resource::<Storyteller>().start();
    // The clock 52 world hours on with no check run: the next step's
    // catch-up runs seventeen, each at its own time, not at the step's.
    world.resource_mut::<SimClock>().set_now(start + 52 * HOUR);
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Storyteller>().checks(), 17);
    let fired: Vec<(u64, String)> = log(&world)
        .into_iter()
        .filter(|(_, event)| event != "hall_trade")
        .collect();
    let expected: Vec<(u64, String)> = [
        (15, "night_alarm"),
        (18, "night_alarm"),
        (21, "night_alarm"),
        (24, "second_morning"),
        (39, "night_alarm"),
        (42, "night_alarm"),
        (45, "night_alarm"),
    ]
    .map(|(hours, event)| (hours * HOUR, event.to_owned()))
    .into();
    assert_eq!(fired, expected, "the clock's forms, check by check");
    // The hall's span is read at each check's time too: unbuilt through
    // day 0, so no trade before day 1's 09:00, 27 hours in.
    let trades: Vec<u64> = log(&world)
        .into_iter()
        .filter(|(_, event)| event == "hall_trade")
        .map(|(at, _)| at / HOUR)
        .collect();
    assert_eq!(trades, [27, 30, 33, 36, 51]);
}
