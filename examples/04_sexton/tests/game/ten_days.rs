//! Step 8 of the spiral: ten days on the parish's seed. Idle, he stands in
//! the square, his meals and his bed stood in for at dawn and at 20:00 and
//! each night the game's skip, and the spiral turns without him: the
//! district darkens, a townsperson's stage changes and the engine falls
//! silent, each event with its causes, and what reaches him is in his
//! notebook. The same days played again are the same run, and with the
//! engine fed by his own hand each dawn the district stays lower.

use std::sync::OnceLock;

use example_04_sexton::features::annals::{Annals, Event, Kind};
use example_04_sexton::features::notebook::{self, Entry, Notebook};
use example_04_sexton::features::parish;
use example_04_sexton::game::GAMEPLAY;
use tungsten::core::save::{Saved, Value, state_digest};
use tungsten::core::script::ScriptHooks;
use tungsten::kit::Health;
use tungsten::kit::sim::SimClock;
use tungsten::testing::UiHarness;

use super::{
    discord, harness, player_entity, press_at, put, sim_clock, start, time_at, top, using,
};

/// What ten days left, at day 11's dawn.
struct Run {
    /// The state's digest.
    digest: u64,
    events: Vec<Event>,
    /// The run's day each event fell on.
    days: Vec<u32>,
    entries: Vec<Entry>,
    /// The district's discord at the start, and the most it came to by a dusk
    /// or a dawn: the last of it a purge may have burned back.
    discord: (f64, f64),
    /// The nights he slept, each from its 20:00 to its waking.
    nights: Vec<(u64, u64)>,
    /// His save ID, and his health at the end.
    sexton: u64,
    health: f32,
}

impl Run {
    /// The day of the first event that passes `test`.
    fn first(&self, test: impl Fn(&Event) -> bool) -> Option<u32> {
        let mut dated = self.events.iter().zip(&self.days);
        dated.find(|(event, _)| test(event)).map(|(_, &day)| day)
    }

    /// The events that reached him.
    fn reached(&self) -> Vec<&Event> {
        let events = self.events.iter();
        events.filter(|event| event.reach.is_some()).collect()
    }
}

/// Calls the script action `name` with no arguments, as a script's step
/// does.
pub fn act(harness: &mut UiHarness, name: &str) {
    ScriptHooks::call_action(harness.world_mut(), name, &Value::Null)
        .unwrap_or_else(|err| panic!("the `{name}` action: {err}"));
}

/// Ticks the run to `hour` on `day`, ten steps a frame, one a frame for
/// the last of it, the run live throughout.
fn tick(harness: &mut UiHarness, day: u32, hour: f64) {
    let until = time_at(harness, day, hour);
    let step = sim_clock(harness).step_ms();
    SimClock::set_speed(harness.world_mut(), 10.0);
    while sim_clock(harness).now() < until {
        assert_eq!(top(harness), Some(GAMEPLAY), "day {day}: the run ended");
        if until - sim_clock(harness).now() <= 40 * step {
            SimClock::set_speed(harness.world_mut(), 1.0);
        }
        harness.step(1);
    }
    SimClock::set_speed(harness.world_mut(), 1.0);
}

/// His own `feed` begun at the engine on `day`'s dawn, until it has had enough
/// of him, and back to the square.
pub fn feed(harness: &mut UiHarness, day: u32) {
    let engine = parish::engine(harness.world()).expect("the town's engine");
    press_at(harness, engine, "feed");
    assert_eq!(using(harness).as_deref(), Some("feed"), "day {day}");
    let mut hour = 6.0;
    while using(harness).as_deref() == Some("feed") {
        hour += 0.5;
        assert!(hour < 20.0, "day {day}: he feeds it still");
        tick(harness, day, hour);
    }
    let sexton = player_entity(harness);
    put(harness, sexton, "square");
}

/// Ten days from a New Game: him in the square, kept at dawn and at
/// 20:00, each night slept from then on; with `fed`, his own `feed` begun
/// at the engine each dawn, and back to the square once it is done.
fn ten_days(fed: bool) -> Run {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let began = discord(&harness);
    let mut most = began;
    let sexton = player_entity(&harness);
    put(&mut harness, sexton, "square");
    let mut nights = Vec::new();
    for day in 1..=10 {
        act(&mut harness, "keep");
        if fed {
            feed(&mut harness, day);
        }
        tick(&mut harness, day, 20.0);
        most = most.max(discord(&harness));
        act(&mut harness, "keep");
        let from = sim_clock(&harness).now();
        act(&mut harness, "night");
        let woke = sim_clock(&harness).now();
        assert_eq!(woke, time_at(&harness, day + 1, 6.0), "day {day}: woken");
        nights.push((from, woke));
        most = most.max(discord(&harness));
        harness.step(1);
    }
    assert_eq!(top(&harness), Some(GAMEPLAY));
    let world = harness.world();
    let events = world.resource::<Annals>().events.clone();
    Run {
        digest: state_digest(world).expect("the state's digest"),
        days: events
            .iter()
            .map(|event| notebook::dated(world, event.at).0)
            .collect(),
        events,
        entries: world.resource::<Notebook>().entries.clone(),
        discord: (began, most),
        nights,
        sexton: world.get::<Saved>(sexton).expect("saved").id().0,
        health: world.get::<Health>(sexton).expect("his health").current(),
    }
}

/// The idle run, played once a test binary.
fn idle() -> &'static Run {
    static IDLE: OnceLock<Run> = OnceLock::new();
    IDLE.get_or_init(|| ten_days(false))
}

#[test]
fn ten_idle_days_turn_the_spiral() {
    let run = idle();
    let (began, most) = run.discord;
    let reached = run.reached();
    println!(
        "ten idle days: discord {began:.3} to {most:.3}, {} events, {} reached",
        run.events.len(),
        reached.len()
    );
    assert!(most - began >= 0.1, "{began} to {most}");
    assert!(run.health > 0.0, "he is alive");

    // A townsperson's stage changed and the engine fell silent, when the
    // spiral is tuned for.
    let him = Some(run.sexton);
    let stage = |event: &Event| event.kind == Kind::Stage;
    let theirs = run.first(|event| stage(event) && event.subject.id != him);
    assert!(theirs.is_some(), "a townsperson's stage: {:?}", run.events);
    let first = run.first(stage).expect("a stage");
    assert!((3..=6).contains(&first), "the first stage on day {first}");
    let silent = run.first(|event| event.kind == Kind::Engine);
    let silent = silent.expect("the engine's silence");
    assert!((4..=8).contains(&silent), "silent on day {silent}");

    // Every event has a cause; five or more reached him, each in his
    // notebook, one of them from a night he slept.
    assert!(run.events.iter().all(|event| !event.causes.is_empty()));
    assert!(reached.len() >= 5, "{reached:?}");
    assert_eq!(reached.len(), run.entries.len());
    let slept = |at: u64| run.nights.iter().any(|&(from, to)| from < at && at < to);
    assert!(reached.iter().any(|event| slept(event.at)), "{reached:?}");
}

#[test]
fn one_seed_gives_one_digest() {
    let (first, second) = (idle(), ten_days(false));
    assert_eq!(first.events, second.events);
    assert_eq!(first.entries, second.entries);
    assert_eq!(first.digest, second.digest);
}

/// On the parish's seed. His dawn feed is burned by evening, and the
/// spoiled night, day 4's, starts with the engine as full in both runs:
/// this one gets through it on a stoker's feed that runs on past 20:00,
/// which the idle one has not.
#[test]
fn feeding_the_engine_each_day_holds_the_district() {
    let (idle, fed) = (idle(), ten_days(true));
    let (left, held) = (idle.discord.1, fed.discord.1);
    println!("ten fed days: discord {held:.3} at most, left idle {left:.3}");
    assert!(left - held >= 0.05, "{held} fed, {left} idle");
    let silent = fed.first(|event| event.kind == Kind::Engine);
    assert_eq!(silent, None, "{:?}", fed.events);
}
