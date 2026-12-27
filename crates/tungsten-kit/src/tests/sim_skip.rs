//! The skip as kit tests (redo 8.9).

use super::*;
use serde_json::{Value, json};
use tungsten_core::{
    CommandBuffer, DataRef, DataRegistry, EventCursor, Plugin, Schedule, Stage, Time, Transform,
    Vec2,
};

use crate::damage::effects::{Effect, EffectInstance, EffectRequest, Effects, EffectsPlugin};
use crate::foundation::spans::Motion;
use crate::foundation::stats::{Modifier, StatBoundsList, StatId, Stats, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::sim::{
    BandCrossed, Calendar, CrossedBand, CrossingLine, SimPlugin, Space, SpaceShape, SpacesPlugin,
};

const STEP: f32 = 1.0 / 60.0;
const HOUR: u64 = 3_600_000;
const MINUTE: u64 = 60_000;

/// A World with tags, stats, effects, the sim and the spaces, a world
/// minute a step on a calendar of a constant 4 °C; needs that fall by a
/// rate, rest rising to a `wake` band at 1, and a space's temperature
/// approaching its target.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["status.hungry", "status.rested", "status.fed", "fire.lit"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    SimPlugin::new()
        .with_calendar("days")
        .build(&mut schedule, &mut world);
    SpacesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "seasons": [{ "name": "winter", "days": 30, "mean": 4 }]
    }))
    .unwrap();
    let list: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [{ "below": 0.3, "grant": ["status.hungry"] }] },
        "food_rate": { "min": -10, "max": 10 },
        "rest": { "min": 0, "max": 1, "rate": "rest_rate", "bands": [{ "above": 1, "grant": ["status.rested"], "interrupt": "wake" }] },
        "rest_rate": { "min": -10, "max": 10 },
        "temperature": { "min": -50, "max": 80, "approach": { "target": "temperature_target", "rate": "exchange" } },
        "temperature_target": { "min": -50, "max": 80, "from": { "space": "temperature" } },
        "exchange": { "min": 0, "max": 10 },
        "felt": { "min": -50, "max": 80, "from": { "space": "temperature" } }
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert("needs", list);
    let fed: Effect = serde_json::from_value(json!({ "grant": ["status.fed"], "modifiers": [{ "stat": "food_rate", "modifier": { "add": 1 } }] })).unwrap();
    world.resource_mut::<DataRegistry>().insert("fed", fed);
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

/// A holder of `pairs`, each bounded 0 to 1 but its rates.
fn holder(world: &mut World, pairs: &[(&str, f32)]) -> Entity {
    let mut stats = Stats::new();
    for &(name, value) in pairs {
        stats = stats.with(name, value);
        stats = if name.ends_with("_rate") {
            stats.with_bounds(name, -10.0, 10.0)
        } else {
            stats.with_bounds(name, 0.0, 1.0)
        };
    }
    world.spawn_with((
        stats,
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ))
}

fn value(world: &World, entity: Entity, stat: &str) -> f64 {
    world
        .get::<SimState>(entity)
        .unwrap()
        .value(stat, now(world))
        .unwrap()
}

fn skipped(world: &World) -> Vec<Skipped> {
    world
        .resource::<EventQueue<Skipped>>()
        .iter()
        .copied()
        .collect()
}

#[test]
fn a_skip_advances_every_holder_to_its_end_and_reports_it() {
    let (mut world, mut schedule) = rig();
    let a = holder(&mut world, &[("food", 1.0), ("food_rate", -0.1)]);
    let b = holder(&mut world, &[("rest", 0.0), ("rest_rate", 0.05)]);
    step(&mut world, &mut schedule);
    let start = now(&world);
    let done = skip(&mut world, start + 3 * HOUR, &[]).unwrap();
    assert_eq!(
        done,
        Skipped {
            reached: start + 3 * HOUR,
            reason: SkipReason::Until
        }
    );
    assert_eq!(
        now(&world),
        start + 3 * HOUR,
        "the clock reads the time reached"
    );
    // The rates are `f32`'s: 0.1 an hour off by about 1.5e-9.
    assert!((value(&world, a, "food") - 0.7).abs() < 1e-6);
    assert!((value(&world, b, "rest") - 0.15).abs() < 1e-6);
    assert_eq!(skipped(&world), [done]);
    // Each holder stands at the end: no event left before it.
    for entity in [a, b] {
        let state = world.get::<SimState>(entity).unwrap();
        assert!(state.due().is_none_or(|due| due > now(&world)));
    }
    // Live play goes on from the time reached.
    step(&mut world, &mut schedule);
    assert_eq!(now(&world), start + 3 * HOUR + MINUTE);
}

#[test]
fn a_watched_wake_ends_the_skip_at_its_time_for_every_holder() {
    let (mut world, mut schedule) = rig();
    // Rest at 0.5 rising 0.1 an hour wakes at 5:00; another, unwatched,
    // at 2:00.
    let sleeper = holder(&mut world, &[("rest", 0.5), ("rest_rate", 0.1)]);
    let napper = holder(&mut world, &[("rest", 0.8), ("rest_rate", 0.1)]);
    let eater = holder(&mut world, &[("food", 1.0), ("food_rate", -0.1)]);
    step(&mut world, &mut schedule);
    let done = skip(&mut world, 12 * HOUR, &[sleeper]).unwrap();
    assert_eq!(done.reason, SkipReason::Wake(sleeper));
    assert_eq!(done.reached, 5 * HOUR, "the watched wake, not the napper's");
    assert_eq!(now(&world), 5 * HOUR);
    assert!(world.get::<Tags>(sleeper).unwrap().has("status.rested"));
    assert!(world.get::<Tags>(napper).unwrap().has("status.rested"));
    // Every holder at the wake's time: the eater too.
    assert!((value(&world, eater, "food") - 0.5).abs() < 1e-6);
    assert_eq!(
        world
            .get::<SimState>(eater)
            .unwrap()
            .due()
            .map(|due| due > 5 * HOUR),
        Some(true)
    );
    // Watching no one runs to the end.
    let done = skip(&mut world, 9 * HOUR, &[]).unwrap();
    assert_eq!((done.reached, done.reason), (9 * HOUR, SkipReason::Until));
}

#[test]
fn a_skip_processes_pending_changes_first_and_refuses_a_past_time() {
    let (mut world, mut schedule) = rig();
    assert_eq!(skip(&mut world, HOUR, &[]), Err(SkipError::NoClock));
    let eater = holder(&mut world, &[("food", 0.5), ("food_rate", -0.1)]);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    let start = now(&world);
    assert_eq!(start, MINUTE);
    // A change marked now applies now, before the skip's first event.
    EffectRequest::new(eater, DataRef::by_id("fed")).apply(&mut world);
    skip(&mut world, start + HOUR, &[]).unwrap();
    let span = *world
        .get::<SimState>(eater)
        .unwrap()
        .span_of(StatId::of("food"))
        .unwrap();
    let food_at_start: f64 = 0.5 - 0.1 / 60.0;
    let expected = (food_at_start + 0.9).min(1.0);
    assert!(
        (span.value_at(start + HOUR) - expected).abs() < 1e-12,
        "{span:?}"
    );
    // A time not after now is refused, changing nothing.
    let at = now(&world);
    assert_eq!(
        skip(&mut world, at, &[]),
        Err(SkipError::NotAhead { now: at, until: at })
    );
    assert_eq!(
        skip(&mut world, at - 1, &[]),
        Err(SkipError::NotAhead {
            now: at,
            until: at - 1
        })
    );
    assert_eq!(now(&world), at);
}

/// A shack at 20 °C exchanging 2 an hour toward the outdoors' 4, with two
/// occupants reading it, one of them waking at rest 1.
fn shack_night(world: &mut World) -> (Entity, Entity, Entity) {
    let shack = world.spawn_with((
        Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0])),
        Stats::new()
            .with("temperature", 20.0)
            .with_bounds("temperature", -50.0, 80.0)
            .with("temperature_target", 0.0)
            .with_bounds("temperature_target", -50.0, 80.0)
            .with("exchange", 2.0)
            .with_bounds("exchange", 0.0, 10.0),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    let occupant = |world: &mut World, x: f32, rest: f32| {
        world.spawn_with((
            Transform::from_position(Vec2::new(x, 10.0)),
            Stats::new()
                .with("felt", 0.0)
                .with_bounds("felt", -50.0, 80.0)
                .with("rest", rest)
                .with_bounds("rest", 0.0, 1.0)
                .with("rest_rate", 0.1)
                .with_bounds("rest_rate", -10.0, 10.0),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(0.0),
        ))
    };
    let sleeper = occupant(world, 10.0, 0.5);
    let reader = occupant(world, 20.0, 0.0);
    (shack, sleeper, reader)
}

#[test]
fn an_unwatched_occupant_of_a_watched_holders_space_ends_where_a_live_run_does() {
    // The sleeper wakes at 5:00, a whole step: the live run stops there.
    let (mut skipped_world, mut schedule) = rig();
    let (shack, sleeper, reader) = shack_night(&mut skipped_world);
    step(&mut skipped_world, &mut schedule);
    step(&mut skipped_world, &mut schedule);
    let done = skip(&mut skipped_world, 12 * HOUR, &[sleeper]).unwrap();
    assert_eq!(done.reached, 5 * HOUR);
    let (mut live, mut schedule) = rig();
    let (live_shack, _, live_reader) = shack_night(&mut live);
    while now(&live) < 5 * HOUR {
        step(&mut live, &mut schedule);
    }
    let span = |world: &World, entity: Entity, stat: &str| {
        *world
            .get::<SimState>(entity)
            .unwrap()
            .span_of(StatId::of(stat))
            .unwrap()
    };
    assert_eq!(
        span(&skipped_world, reader, "felt"),
        span(&live, live_reader, "felt")
    );
    assert_eq!(
        span(&skipped_world, shack, "temperature"),
        span(&live, live_shack, "temperature")
    );
    assert!(matches!(
        span(&skipped_world, reader, "felt").motion,
        Motion::Rate(_)
    ));
    assert_eq!(
        skipped_world.get::<Stats>(reader).unwrap(),
        live.get::<Stats>(live_reader).unwrap()
    );
    let _ = Value::Null;
}

#[test]
fn a_firing_check_ends_a_skip_at_its_time() {
    use crate::foundation::explain::KitExplain;
    use crate::sim::{Storyteller, StorytellerEntry, StorytellerPlugin, start_storyteller};
    let (mut world, mut schedule) = rig();
    StorytellerPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.insert_resource(KitExplain::new());
    // A point an hour: a raid costing 3 fires at 3:00 and at 6:00.
    let raids: StorytellerEntry = serde_json::from_value(json!({
        "every": 1, "points": { "per_day": 24 },
        "events": [{ "id": "raid", "cost": 3, "cue": "alarm" }]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("raids", raids);
    let sleeper = holder(&mut world, &[("rest", 0.5), ("rest_rate", 0.1)]);
    let eater = holder(&mut world, &[("food", 1.0), ("food_rate", -0.1)]);
    step(&mut world, &mut schedule);
    assert!(start_storyteller(&mut world, "raids", 9));
    let done = skip(&mut world, 12 * HOUR, &[sleeper]).unwrap();
    assert_eq!(
        done,
        Skipped {
            reached: 3 * HOUR,
            reason: SkipReason::Story
        }
    );
    assert_eq!(now(&world), 3 * HOUR);
    // The checks at 1:00 and 2:00 passed inside it; every holder stands
    // at 3:00, and the raid's cue waits for live play.
    let teller = world.resource::<Storyteller>();
    assert_eq!(teller.checks(), 3);
    let fired: Vec<(u64, &str)> = teller.log().map(|f| (f.at(), f.event())).collect();
    assert_eq!(fired, [(3 * HOUR, "raid")]);
    assert!((value(&world, eater, "food") - 0.7).abs() < 1e-6);
    let cues: Vec<&str> = world
        .resource::<EventQueue<crate::WorldCue>>()
        .iter()
        .map(|cue| cue.name.as_str())
        .collect();
    assert_eq!(cues, ["alarm"]);
    let record = crate::sim::explain_skip(&world).unwrap();
    assert!(
        record
            .to_string()
            .contains("ended at a storyteller's firing"),
        "{record}"
    );
    // The watched wake at 5:00 comes first, then the raid at 6:00.
    let done = skip(&mut world, 12 * HOUR, &[sleeper]).unwrap();
    assert_eq!(
        (done.reached, done.reason),
        (5 * HOUR, SkipReason::Wake(sleeper))
    );
    let done = skip(&mut world, 12 * HOUR, &[sleeper]).unwrap();
    assert_eq!((done.reached, done.reason), (6 * HOUR, SkipReason::Story));
}

#[test]
fn a_skip_gives_one_result_at_one_two_and_six_workers() {
    use crate::sim::activity::tests as rig;
    use tungsten_core::SystemWorkers;
    // 40 villagers from 21:30 to 07:30, their food spread so the hungry
    // wake through the night: work, sleep, food and work chosen on the
    // grid, the mill too small for all at once.
    let skipped = |workers: SystemWorkers| {
        let (mut world, mut schedule) = rig::village(21.5);
        let _ = rig::yard(&mut world);
        rig::frame(&mut world, &mut schedule);
        for n in 0..40_u8 {
            let at = glam::Vec2::new(64.0 + f32::from(n) * 4.0, 64.0);
            rig::villager(&mut world, at, 0.35 + f32::from(n) * 0.01);
        }
        world.insert_resource(workers);
        skip(&mut world, rig::DAY + 7 * rig::HOUR + 30 * rig::MINUTE, &[]).unwrap();
        let started = world.resource::<SystemWorkers>().started();
        let counts = world.resource::<SimRuntime>().last;
        (rig::census(&world), counts, started)
    };
    let (alone, counts, started) = skipped(SystemWorkers::new(1));
    assert!(!started, "one worker maps serially");
    assert!(counts.commits >= 80 && counts.events > 0, "{counts:?}");
    for (participants, workers) in [
        (2, SystemWorkers::forced(2, 1)),
        (6, SystemWorkers::forced(6, 1)),
    ] {
        let (seen, ran, started) = skipped(workers);
        assert!(started, "{participants} workers fork");
        assert_eq!(ran, counts, "{participants} workers");
        assert_eq!(
            rig::first_difference(&seen, &alone),
            None,
            "{participants} workers"
        );
    }
}

#[test]
fn a_skip_never_ends_before_the_time_it_began_at() {
    // Over two budgets of holders due at 1:00, the world's hour; the last,
    // watched, is rested then, at its `wake` band. Two steps on it still
    // waits on the budget, its event at 1:00 not run, a minute behind now.
    // The time the skip began at and what it answered, run to `ahead` on.
    let run = |ahead: u64| {
        let (mut world, mut schedule) = rig();
        for _ in 0..1100 {
            holder(&mut world, &[("food", 1.0), ("food_rate", 0.0)]);
        }
        let sleeper = holder(&mut world, &[("rest", 0.5), ("rest_rate", 0.5)]);
        step(&mut world, &mut schedule);
        while now(&world) < HOUR + MINUTE {
            step(&mut world, &mut schedule);
        }
        let start = now(&world);
        assert_eq!(start, HOUR + MINUTE);
        assert_eq!(
            world.get::<SimState>(sleeper).unwrap().due(),
            Some(HOUR),
            "deferred past the budget"
        );
        assert!(!world.get::<Tags>(sleeper).unwrap().has("status.rested"));
        let done = skip(&mut world, start + ahead, &[sleeper]).unwrap();
        assert!(world.get::<Tags>(sleeper).unwrap().has("status.rested"));
        assert_eq!(
            now(&world),
            done.reached,
            "the clock reads the time reached"
        );
        (start, done)
    };
    // To 4:01, every holder's hours on the heap; to 1:02, no event before
    // the end.
    let (start, far) = run(3 * HOUR);
    let (_, near) = run(MINUTE);
    assert!(
        far.reached >= start,
        "a skip never takes time back: begun at {start}, it reached {} ({:?}); run a minute, \
         with no event before its end, the same wake gave {} ({:?})",
        far.reached,
        far.reason,
        near.reached,
        near.reason
    );
}

/// The crossings the queue holds: those of the step just run.
fn crossings(world: &World) -> Vec<BandCrossed> {
    world
        .resource::<EventQueue<BandCrossed>>()
        .iter()
        .cloned()
        .collect()
}

#[test]
fn a_skips_crossings_wait_in_time_order_for_the_next_pass() {
    let (mut world, mut schedule) = rig();
    world.register_event::<BandCrossed>();
    // In save order against their crossings': hungry at 7 h, at 2 h, and
    // rested at 4 h.
    let slow = holder(&mut world, &[("food", 1.0), ("food_rate", -0.1)]);
    let fast = holder(&mut world, &[("food", 1.0), ("food_rate", -0.35)]);
    let sleeper = holder(&mut world, &[("rest", 0.0), ("rest_rate", 0.25)]);
    step(&mut world, &mut schedule);
    let start = now(&world);
    skip(&mut world, start + 8 * HOUR, &[]).unwrap();
    // A skip runs no pass: its crossings wait, in its events' time order
    // across holders, each with the time the skip found it at.
    assert_eq!(crossings(&world), []);
    step(&mut world, &mut schedule);
    let sent = crossings(&world);
    let read: Vec<(Entity, CrossedBand, bool)> = sent
        .iter()
        .map(|crossed| (crossed.holder, crossed.band.clone(), crossed.entered))
        .collect();
    let band = |stat: &str| CrossedBand::Stat {
        stat: stat.to_owned(),
        index: 0,
    };
    assert_eq!(
        read,
        [
            (fast, band("food"), true),
            (sleeper, band("rest"), true),
            (slow, band("food"), true)
        ]
    );
    for (crossed, hours) in sent.iter().zip([2, 4, 7]) {
        // The rates are `f32`'s: a few world milliseconds off the hour.
        assert!(
            crossed.at.abs_diff(start + hours * HOUR) < 200,
            "{crossed:?}"
        );
    }
    // Sent once: the queue's window moves on.
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert_eq!(crossings(&world), []);
}

#[test]
fn an_unwatched_holders_crossing_is_the_same_ticked_or_skipped() {
    // Two Worlds alike, one ticked eight hours and one skipping them with
    // nobody watched: a cursor reads the same crossings from both, each
    // time, band and line.
    let run = |skipped: bool| -> Vec<BandCrossed> {
        let (mut world, mut schedule) = rig();
        world.register_event::<BandCrossed>();
        let eater = holder(&mut world, &[("food", 0.5), ("food_rate", -0.1)]);
        world.get_mut::<Stats>(eater).unwrap().add_modifier(
            "food_rate",
            "trait:glutton",
            Modifier::Add(-0.05),
        );
        holder(&mut world, &[("rest", 0.0), ("rest_rate", 0.2)]);
        let mut cursor = EventCursor::<BandCrossed>::new();
        let mut read = Vec::new();
        step(&mut world, &mut schedule);
        let start = now(&world);
        if skipped {
            skip(&mut world, start + 8 * HOUR, &[]).unwrap();
            assert!(
                crate::sim::explain_skip(&world).is_none(),
                "no record without the explain resource"
            );
        }
        while now(&world) <= start + 8 * HOUR {
            step(&mut world, &mut schedule);
            read.extend(
                cursor
                    .read(world.resource::<EventQueue<BandCrossed>>())
                    .cloned(),
            );
        }
        read
    };
    let (ticked, skipped) = (run(false), run(true));
    assert_eq!(ticked.len(), 2, "{ticked:?}");
    assert_eq!(ticked, skipped);
    let lines: Vec<&[CrossingLine]> = ticked.iter().map(|crossed| &*crossed.lines).collect();
    assert_eq!(
        lines,
        [
            &[CrossingLine {
                stat: "food_rate".to_owned(),
                source: "trait:glutton".to_owned(),
                modifier: Modifier::Add(-0.05),
            }][..],
            &[][..]
        ]
    );
}

/// A rig whose storyteller fires `raid` every three hours from 3:00.
fn raided() -> (World, Schedule) {
    use crate::sim::{StorytellerEntry, StorytellerPlugin, start_storyteller};
    let (mut world, mut schedule) = rig();
    StorytellerPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let raids: StorytellerEntry = serde_json::from_value(json!({
        "every": 1, "points": { "per_day": 24 },
        "events": [{ "id": "raid", "cost": 3, "cue": "alarm" }]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("raids", raids);
    step(&mut world, &mut schedule);
    assert!(start_storyteller(&mut world, "raids", 9));
    (world, schedule)
}

/// The holder a test's rule robs.
struct Robbed(Entity);
/// What a test's rule read of the clock.
struct Read(Vec<u64>);

fn rob(world: &mut World, firing: &crate::sim::Firing) -> bool {
    let robbed = world.resource::<Robbed>().0;
    let now = now(world);
    assert_eq!(now, firing.at());
    world.resource_mut::<Read>().0.push(now);
    assert!(crate::sim::add_delta(world, robbed, "food", -0.2));
    true
}

#[test]
fn a_skip_crosses_a_firing_its_rule_answers() {
    // Food falls 0.02 an hour and 0.2 at each raid: 3:00, 6:00, 9:00, 12:00.
    let run = |ticked: bool| {
        let (mut world, mut schedule) = raided();
        crate::sim::on_firing(&mut world, "rob", rob);
        let eater = holder(&mut world, &[("food", 1.0), ("food_rate", -0.02)]);
        world.insert_resource(Robbed(eater));
        world.insert_resource(Read(Vec::new()));
        step(&mut world, &mut schedule);
        let until = 13 * HOUR;
        if ticked {
            while now(&world) < until {
                step(&mut world, &mut schedule);
            }
        } else {
            let done = skip(&mut world, until, &[]).unwrap();
            assert_eq!((done.reached, done.reason), (until, SkipReason::Until));
        }
        assert_eq!(world.resource::<Read>().0, [3, 6, 9, 12].map(|h| h * HOUR));
        assert_eq!(now(&world), until);
        (
            value(&world, eater, "food").to_bits(),
            world.get::<Tags>(eater).unwrap().has("status.hungry"),
            value(&world, eater, "food"),
        )
    };
    let (slept, ticked) = (run(false), run(true));
    assert_eq!(slept, ticked);
}

#[test]
fn a_firing_no_rule_answers_ends_the_skip() {
    fn none(_: &mut World, _: &crate::sim::Firing) -> bool {
        false
    }
    let (mut world, _schedule) = raided();
    crate::sim::on_firing(&mut world, "none", none);
    let done = skip(&mut world, 12 * HOUR, &[]).unwrap();
    assert_eq!((done.reached, done.reason), (3 * HOUR, SkipReason::Story));
}

#[test]
fn a_rule_may_not_skip() {
    fn nested(world: &mut World, firing: &crate::sim::Firing) -> bool {
        assert_eq!(
            skip(world, firing.at() + HOUR, &[]),
            Err(SkipError::InFiring)
        );
        true
    }
    let (mut world, mut schedule) = raided();
    crate::sim::on_firing(&mut world, "nested", nested);
    let done = skip(&mut world, 4 * HOUR, &[]).unwrap();
    assert_eq!((done.reached, done.reason), (4 * HOUR, SkipReason::Until));
    while now(&world) < 7 * HOUR {
        step(&mut world, &mut schedule);
    }
    assert_eq!(skip(&mut world, 8 * HOUR, &[]).unwrap().reached, 8 * HOUR);
}

#[test]
fn a_rules_newcomer_joins_the_skip_and_one_it_ends_leaves() {
    // At 3:00 the old holder goes and another comes in, its food falling
    // 0.1 an hour: hungry seven hours on, at 10:00, inside the skip.
    fn swap(world: &mut World, firing: &crate::sim::Firing) -> bool {
        if firing.at() != 3 * HOUR {
            return true;
        }
        let robbed = world.resource::<Robbed>().0;
        world.despawn(robbed);
        let fresh = holder(world, &[("food", 1.0), ("food_rate", -0.1)]);
        world.insert_resource(Robbed(fresh));
        true
    }
    let (mut world, mut schedule) = raided();
    world.register_event::<BandCrossed>();
    crate::sim::on_firing(&mut world, "swap", swap);
    let old = holder(&mut world, &[("food", 1.0), ("food_rate", -0.02)]);
    world.insert_resource(Robbed(old));
    step(&mut world, &mut schedule);
    let mut cursor = EventCursor::<BandCrossed>::new();
    let done = skip(&mut world, 13 * HOUR, &[]).unwrap();
    assert_eq!((done.reached, done.reason), (13 * HOUR, SkipReason::Until));
    assert!(!world.is_alive(old));
    let fresh = world.resource::<Robbed>().0;
    assert!(world.get::<Tags>(fresh).unwrap().has("status.hungry"));
    assert!((value(&world, fresh, "food")).abs() < 1e-6);
    step(&mut world, &mut schedule);
    let crossed: Vec<u64> = cursor
        .read(world.resource::<EventQueue<BandCrossed>>())
        .filter(|crossed| crossed.holder == fresh)
        .map(|crossed| crossed.at)
        .collect();
    assert!((10 * HOUR).abs_diff(crossed[0]) < 1000);
}

/// The shack of [`shack_night`] feeding who is in it.
fn warm_shack(world: &mut World) -> Entity {
    let (shack, sleeper, reader) = shack_night(world);
    world.despawn(sleeper);
    world.despawn(reader);
    let feeding = Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0]))
        .with_occupant_statuses([DataRef::by_id("fed")]);
    world.insert(shack, feeding);
    shack
}

/// A holder at `x` that feels its space's temperature, its food falling 0.1
/// an hour.
fn lodger(world: &mut World, x: f32) -> Entity {
    let lodger = holder(world, &[("food", 0.5), ("food_rate", -0.1)]);
    let stats = world.get_mut::<Stats>(lodger).unwrap();
    *stats = std::mem::take(stats)
        .with("felt", 0.0)
        .with_bounds("felt", -50.0, 80.0);
    world.insert(lodger, Transform::from_position(Vec2::new(x, 10.0)));
    lodger
}

#[test]
fn a_rules_newcomer_lives_in_the_space_it_stands_in() {
    // At 3:00 a lodger comes into the shack, which feeds him 1 an hour where
    // his food falls 0.1; the hearth that warms it goes; and the shed falls
    // in on the one inside.
    #[derive(Clone, Copy)]
    struct Hearth(Entity, Entity);
    fn arrive(world: &mut World, firing: &crate::sim::Firing) -> bool {
        if firing.at() == 3 * HOUR {
            let Hearth(hearth, shed) = *world.resource::<Hearth>();
            world.despawn(hearth);
            world.despawn(shed);
            let fresh = lodger(world, 30.0);
            world.insert_resource(Robbed(fresh));
        }
        true
    }
    let run = |ticked: bool| {
        let (mut world, mut schedule) = raided();
        crate::sim::on_firing(&mut world, "arrive", arrive);
        let shack = warm_shack(&mut world);
        let hearth: crate::sim::Contributes = serde_json::from_value(json!({ "lines": [
            { "stat": "temperature_target", "modifier": { "add": 60 } }
        ] }))
        .unwrap();
        let hearth = world.spawn_with((
            hearth,
            Transform::from_position(Vec2::new(50.0, 50.0)),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(0.0),
        ));
        let shed = world.spawn_with((
            Space::new(SpaceShape::Rect([200.0, 0.0, 100.0, 100.0])),
            Stats::new()
                .with("temperature", 30.0)
                .with_bounds("temperature", -50.0, 80.0),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(0.0),
        ));
        world.insert_resource(Hearth(hearth, shed));
        let inside = lodger(&mut world, 230.0);
        step(&mut world, &mut schedule);
        step(&mut world, &mut schedule);
        assert!((value(&world, inside, "felt") - 30.0).abs() < 1e-6);
        let until = 3 * HOUR + 20 * MINUTE;
        if ticked {
            while now(&world) < until {
                step(&mut world, &mut schedule);
            }
        } else {
            assert_eq!(skip(&mut world, until, &[]).unwrap().reached, until);
        }
        let fresh = world.resource::<Robbed>().0;
        let index = |space| crate::sim::spaces::occupants_of(&world, space);
        assert_eq!((index(shack), index(shed)), (vec![fresh], Vec::new()));
        [fresh, inside].map(|holder| {
            (
                world.get::<Tags>(holder).unwrap().has("status.fed"),
                value(&world, holder, "food"),
                value(&world, holder, "felt"),
            )
        })
    };
    let (slept, ticked) = (run(false), run(true));
    assert_eq!((slept[0].0, slept[1].0), (true, false));
    assert!((slept[0].1 - (0.5 + 0.9 / 3.0)).abs() < 1e-6, "{slept:?}");
    assert!((slept[1].2 - 4.0).abs() < 1e-6, "out of doors: {slept:?}");
    // Ticked, the overlap phase finds them a step, a world minute, later.
    for (slept, ticked) in slept.iter().zip(&ticked) {
        assert_eq!(slept.0, ticked.0);
        assert!(
            (slept.1 - ticked.1).abs() < 1.1 / 60.0,
            "{slept:?} {ticked:?}"
        );
        assert!((slept.2 - ticked.2).abs() < 1.5, "{slept:?} {ticked:?}");
    }
}

#[test]
fn a_hall_a_rule_raises_runs_before_the_room_it_holds() {
    // At 3:00 a hall goes up around the shack, both then full and falling
    // 0.1 an hour: each crosses 0.3 at 10:00, the hall, now the outer, first.
    fn raise(world: &mut World, firing: &crate::sim::Firing) -> bool {
        if firing.at() == 3 * HOUR {
            let shack = world.resource::<Robbed>().0;
            assert!(crate::sim::add_delta(world, shack, "food", 1.0));
            let hall = holder(world, &[("food", 1.0), ("food_rate", -0.1)]);
            let walls = Space::new(SpaceShape::Rect([-50.0, -50.0, 300.0, 300.0]));
            world.insert(hall, walls);
            world.insert_resource(Robbed(hall));
        }
        true
    }
    let (mut world, mut schedule) = raided();
    crate::sim::on_firing(&mut world, "raise", raise);
    let shack = holder(&mut world, &[("food", 1.0), ("food_rate", -0.1)]);
    let walls = Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0]));
    world.insert(shack, walls);
    world.insert_resource(Robbed(shack));
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    world.insert_resource(crate::sim::pass::EventTrace::default());
    skip(&mut world, 13 * HOUR, &[]).unwrap();
    let hall = world.resource::<Robbed>().0;
    assert_ne!(hall, shack);
    let trace = &world.resource::<crate::sim::pass::EventTrace>().events;
    assert!(trace.is_sorted_by_key(|&(_, at)| at), "each in its turn");
    let crossed: Vec<Entity> = trace
        .iter()
        .filter(|&&(space, at)| [hall, shack].contains(&space) && at.abs_diff(10 * HOUR) < 1000)
        .map(|&(space, _)| space)
        .collect();
    assert_eq!(crossed, [hall, shack]);
}

#[test]
fn a_ticked_firing_is_answered_at_the_end_of_its_step() {
    // Food falls through 0.3, hungry, ten seconds after the raid at 3:00
    // gives 0.2 back; steps of a minute stand on the half minutes.
    fn feed(world: &mut World, firing: &crate::sim::Firing) -> bool {
        let robbed = world.resource::<Robbed>().0;
        assert_eq!(now(world), firing.at());
        crate::sim::add_delta(world, robbed, "food", 0.2)
    }
    let run = |ticked: bool| {
        let (mut world, mut schedule) = raided();
        world.register_event::<BandCrossed>();
        crate::sim::on_firing(&mut world, "feed", feed);
        world.resource_mut::<Time>().set_fixed_step(STEP / 2.0);
        step(&mut world, &mut schedule);
        world.resource_mut::<Time>().set_fixed_step(STEP);
        assert_eq!(now(&world), MINUTE / 2);
        let hours = (3 * HOUR + MINUTE / 6 - MINUTE / 2) as f32 / HOUR as f32;
        let eater = holder(
            &mut world,
            &[("food", 0.3 + 0.1 * hours), ("food_rate", -0.1)],
        );
        world.insert_resource(Robbed(eater));
        let mut cursor = EventCursor::<BandCrossed>::new();
        let mut crossed: Vec<(bool, u64)> = Vec::new();
        let mut read = |world: &World| {
            crossed.extend(
                cursor
                    .read(world.resource::<EventQueue<BandCrossed>>())
                    .map(|crossed| (crossed.entered, crossed.at / MINUTE)),
            );
        };
        crate::sim::settle(&mut world, eater);
        let until = 3 * HOUR + MINUTE / 2;
        if !ticked {
            assert_eq!(skip(&mut world, until, &[]).unwrap().reached, until);
        }
        while now(&world) < until + MINUTE {
            step(&mut world, &mut schedule);
            read(&world);
        }
        (crossed, value(&world, eater, "food"))
    };
    let (slept, ticked) = (run(false), run(true));
    assert_eq!(slept.0, [], "fed before he hungers");
    assert_eq!(
        ticked.0,
        [(true, 180), (false, 180)],
        "a crossing of the step stands"
    );
    assert!((slept.1 - ticked.1).abs() < 1e-6, "{slept:?} {ticked:?}");
}

#[test]
fn a_ticked_rule_finds_everyone_at_its_steps_end() {
    // The shack's food falls through 0.3 ten seconds after the raid at 3:20,
    // in a step whose pass has no budget left for it: the storyteller settles
    // it, after the lodger it reaches.
    fn warn(world: &mut World, _: &crate::sim::Firing) -> bool {
        let lodger = world.resource::<Robbed>().0;
        crate::sim::changed(world, lodger);
        true
    }
    let (mut world, mut schedule) = raided();
    while now(&world) < 20 * MINUTE {
        step(&mut world, &mut schedule);
    }
    assert!(crate::sim::start_storyteller(&mut world, "raids", 9));
    crate::sim::on_firing(&mut world, "warn", warn);
    world.resource_mut::<Time>().set_fixed_step(STEP / 2.0);
    step(&mut world, &mut schedule);
    world.resource_mut::<Time>().set_fixed_step(STEP);
    let raid = 3 * HOUR + 20 * MINUTE;
    let hours = (raid + MINUTE / 6 - now(&world)) as f32 / HOUR as f32;
    let lodger = lodger(&mut world, 30.0);
    let shack = holder(
        &mut world,
        &[("food", 0.3 + 0.1 * hours), ("food_rate", -0.1)],
    );
    let walls = Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0]));
    world.insert(shack, walls);
    crate::sim::settle(&mut world, shack);
    world.insert_resource(Robbed(lodger));
    while now(&world) < raid {
        if now(&world) + MINUTE > raid {
            world.resource_mut::<crate::sim::SimSettings>().budget = 0;
        }
        step(&mut world, &mut schedule);
    }
    assert!(world.get::<Tags>(shack).unwrap().has("status.hungry"));
    assert_eq!(
        world.get::<SimState>(lodger).unwrap().pending,
        Some(raid + MINUTE / 2),
        "the shack's event taken first, the rule's change at the step's end"
    );
}

#[test]
fn a_holder_that_outlives_its_run_lives_on_in_the_next() {
    let (mut world, mut schedule) = raided();
    let shack = warm_shack(&mut world);
    // A scar, which no time moves, and a nap of two world hours.
    for (id, effect) in [
        (
            "scar",
            json!({ "modifiers": [{ "stat": "food_rate", "modifier": { "add": -1.1 } }] }),
        ),
        (
            "nap",
            json!({ "intensity": { "max": 1, "rate": 0 }, "hours": 2, "grant": ["status.rested"] }),
        ),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    let lodger = lodger(&mut world, 30.0);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    for id in ["scar", "nap"] {
        EffectRequest::new(lodger, DataRef::by_id(id)).apply(&mut world);
    }
    let has = |world: &World, tag: &str| world.get::<Tags>(lodger).unwrap().has(tag);
    while !has(&world, "status.hungry") {
        step(&mut world, &mut schedule);
    }
    assert!(
        has(&world, "status.fed") && has(&world, "status.rested") && now(&world) > HOUR,
        "a run lived"
    );
    step(&mut world, &mut schedule);
    let stood = value(&world, lodger, "food");
    crate::sim::end_run(&mut world);
    assert!(!world.has::<SimState>(lodger));
    assert!(!has(&world, "status.hungry") && !has(&world, "status.fed"));
    assert!(
        !has(&world, "status.rested"),
        "world hours end with their world"
    );
    assert!(crate::sim::spaces::occupants_of(&world, shack).is_empty());
    let food = |world: &World| world.get::<Stats>(lodger).unwrap().base("food").unwrap();
    let left = food(&world);
    assert!(
        left < 0.3 && (f64::from(left) - stood).abs() < 1e-6,
        "{left}"
    );
    // Out of world time until it is given a new state, though the run has
    // had a holder of its own to place; then in its room without a step,
    // scarred still, and hungry by its own band again, which gives the tag
    // back as it leaves.
    crate::sim::begin_run(&mut world, None);
    let next = holder(&mut world, &[("food", 1.0)]);
    world.insert(next, Transform::from_position(Vec2::new(500.0, 10.0)));
    for _ in 0..30 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(food(&world), left);
    for space in [shack, lodger] {
        world.insert(space, SimState::new().with_phase(0.0));
    }
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert!(has(&world, "status.hungry") && has(&world, "status.fed"));
    assert!(!has(&world, "status.rested"), "the nap is over");
    assert_eq!(crate::sim::spaces::occupants_of(&world, shack), [lodger]);
    let falls = value(&world, lodger, "food");
    step(&mut world, &mut schedule);
    let fell = falls - value(&world, lodger, "food");
    assert!((fell - 0.2 / 60.0).abs() < 1e-6, "scarred still: {fell}");
    assert!(crate::sim::add_delta(&mut world, lodger, "food", 0.6));
    step(&mut world, &mut schedule);
    assert!(!has(&world, "status.hungry"));
}

#[test]
fn a_wait_in_world_hours_begins_again_with_the_next_run() {
    use crate::ai::mind::tests as minds;
    use crate::ai::smart::Advert;
    let (mut world, mut schedule) = minds::rig_with(true);
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 8 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    minds::insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    minds::insert_behaviour(&mut world, "nap", json!({ "steps": [{ "wait": "hours" }] }));
    // Ten hours into a run he lies down for half an hour, and ten minutes
    // later it ends.
    minds::steps(&mut world, &mut schedule, 600);
    minds::object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("nap", "nap").with_hours(0.5)],
    );
    minds::holder(&mut world, Vec2::ZERO, "near");
    minds::steps(&mut world, &mut schedule, 10);
    assert!(now(&world) >= 18 * HOUR);
    crate::sim::end_run(&mut world);
    crate::sim::begin_run(&mut world, None);
    assert_eq!(minds::counts(&world).ended(), 0);
    // The half hour is this run's, not one that ends at half past six.
    let mut done = None;
    for _ in 0..40 {
        minds::step(&mut world, &mut schedule);
        if minds::counts(&world).ended() == 1 {
            done = Some(now(&world) - 8 * HOUR);
            break;
        }
    }
    assert_eq!(done, Some(30 * MINUTE));
}

#[test]
fn a_runs_end_takes_a_rooms_status_and_no_other_of_its_effect() {
    // Fed by the shack and by a meal of his own, he keeps the meal's.
    let (mut world, mut schedule) = raided();
    let _shack = warm_shack(&mut world);
    let lodger = lodger(&mut world, 30.0);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    let meal = EffectRequest::new(lodger, DataRef::by_id("fed"))
        .apply_apart(&mut world)
        .1;
    let fed = |world: &World| -> Vec<u64> {
        let effects = world.get::<Effects>(lodger).unwrap();
        effects.instances().map(EffectInstance::serial).collect()
    };
    assert_eq!(fed(&world).len(), 2);
    crate::sim::end_run(&mut world);
    assert_eq!(fed(&world), [meal.unwrap()]);
    assert!(world.get::<Tags>(lodger).unwrap().has("status.fed"));
}

#[test]
fn one_staged_between_runs_lives_in_its_room_from_the_next_ones_start() {
    let (mut world, mut schedule) = raided();
    crate::sim::end_run(&mut world);
    // The shack feeds who is in it, and warms them by a status of world time.
    let warm: Effect = serde_json::from_value(json!({
        "intensity": { "max": 1, "rate": 0 }, "grant": ["fire.lit"]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("warm", warm);
    let shack = warm_shack(&mut world);
    let warming = Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0]))
        .with_occupant_statuses(["fed", "warm"].map(DataRef::by_id));
    world.insert(shack, warming);
    let lodger = lodger(&mut world, 30.0);
    // Who is in, and each status the lodger holds.
    let inside = |world: &World| {
        let effects = world.get::<Effects>(lodger).unwrap();
        let held = effects.instances().map(EffectInstance::effect);
        (
            crate::sim::spaces::occupants_of(world, shack),
            held.cloned().collect::<Vec<_>>(),
        )
    };
    for _ in 0..5 {
        step(&mut world, &mut schedule);
    }
    let [fed, warm] = ["fed", "warm"].map(DataRef::by_id);
    assert_eq!(inside(&world), (vec![lodger], vec![fed.clone()]));
    crate::sim::begin_run(&mut world, None);
    assert_eq!(inside(&world), (vec![], vec![]));
    step(&mut world, &mut schedule);
    assert_eq!(inside(&world), (vec![lodger], vec![fed, warm]));
}

#[test]
fn a_run_begins_at_its_calendars_start_and_none_runs_between() {
    let (mut world, mut schedule) = raided();
    let eater = holder(&mut world, &[("food", 1.0), ("food_rate", -0.02)]);
    for _ in 0..90 {
        step(&mut world, &mut schedule);
    }
    assert!(now(&world) >= HOUR);
    crate::sim::end_run(&mut world);
    assert!(!world.has::<SimState>(eater));
    // Spawned between runs: it lives from the next run's start.
    let next = holder(&mut world, &[("food", 1.0), ("food_rate", -0.1)]);
    for _ in 0..90 {
        step(&mut world, &mut schedule);
    }
    assert!(!world.has_resource::<SimClock>());
    assert!(!world.get::<SimState>(next).unwrap().started);
    assert_eq!(skip(&mut world, HOUR, &[]), Err(SkipError::NoClock));
    crate::sim::begin_run(&mut world, Some(77));
    assert_eq!(world.resource::<SimClock>().seed(), 77);
    step(&mut world, &mut schedule);
    assert_eq!(now(&world), 0, "the first step at the start");
    skip(&mut world, 3 * HOUR, &[]).unwrap();
    assert!((value(&world, next, "food") - 0.7).abs() < 1e-6);
    assert_eq!(world.resource::<SimClock>().seed(), 77);
}
