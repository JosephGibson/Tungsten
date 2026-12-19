//! A storyteller (redo 8.9's second part, §2.7): events paced by points
//! that grow, in on phases, with the game's wealth and the days, one drawn
//! by weight at a check keyed by a seed and the check's index, each a
//! world cue. The World's own, saved as `storyteller`: one seed and the
//! counters its checks read give one log, live, skipped or across a save;
//! a world cue queued within a skip plays at its end, so a counter that cue
//! moves reads as before until then. A catch-up runs none.

use std::collections::{BTreeMap, VecDeque};

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::{DataRef, DataRegistry, MissingAsset, Plugin, Schedule, World, system};

use crate::foundation::curve::{CURVES, Curve, register_curves};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::rng::keyed_unit;
use crate::foundation::stats::valid_stat;
use crate::foundation::tags::valid_tag;
use crate::react::world_cues::{WORLD_CUES, WorldCueActions};
use crate::sim::clock::{Calendar, SimClock, calendar_of};
use crate::sim::pass::curve_at;
use crate::story::condition::Condition;
use crate::{Counters, CueListener, WorldCue};

/// The data kind of storytellers.
pub(crate) const STORYTELLERS: &str = "storytellers";

/// The shapes of an entry and its parts.
const ENTRY: &str = "storyteller";
const PHASES: &str = "storyteller_phases";
const POINTS: &str = "storyteller_points";
const WEALTH: &str = "storyteller_wealth";
const EVENT: &str = "storyteller_event";

/// The storyteller's save name.
const SAVE: &str = "storyteller";

/// [`StorytellerPlugin`]'s system: the storyteller's checks that world time
/// reached.
pub const STORYTELLER: &str = "storyteller";

/// The key a check's draw takes beside the seed and the check's index
/// (`D-319`'s keyed draws).
const DRAW_KEY: u64 = 0x7374_6f72;

/// The firings a log keeps.
const LOG: usize = 256;

/// The fewest world hours between checks: 36 world seconds.
const LEAST_EVERY: f32 = 0.01;

/// The most events an entry lists.
const MOST_EVENTS: usize = 32;

/// A world hour in world milliseconds.
const HOUR_MS: u64 = 3_600_000;

/// `hours` world hours in world milliseconds, at least 1.
fn hours_ms(hours: f32) -> u64 {
    (f64::from(hours) * HOUR_MS as f64).round().max(1.0) as u64
}

/// `days` days of `day` world milliseconds each.
fn days_ms(days: f32, day: u64) -> u64 {
    (f64::from(days) * day as f64).round() as u64
}

/// An entry's on and off phases, in days from its start.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PhasesDef", into = "PhasesDef")]
struct Phases {
    on: f32,
    off: f32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PhasesDef {
    on: f32,
    off: f32,
}

impl TryFrom<PhasesDef> for Phases {
    type Error = String;

    fn try_from(def: PhasesDef) -> Result<Self, Self::Error> {
        if !(def.on.is_finite() && def.on > 0.0) {
            return Err(format!("on: days above 0 (got {})", def.on));
        }
        if !(def.off.is_finite() && def.off >= 0.0) {
            return Err(format!("off: days at least 0 (got {})", def.off));
        }
        Ok(Self {
            on: def.on,
            off: def.off,
        })
    }
}

impl From<Phases> for PhasesDef {
    fn from(phases: Phases) -> Self {
        Self {
            on: phases.on,
            off: phases.off,
        }
    }
}

impl Phases {
    /// Whether `elapsed` world milliseconds from the start fall in an on
    /// phase, a day `day` milliseconds long.
    fn on_at(self, elapsed: u64, day: u64) -> bool {
        let on = days_ms(self.on, day).max(1);
        let off = days_ms(self.off, day);
        // Days past what a `u64` of milliseconds holds are one phase on.
        off == 0 || elapsed % on.saturating_add(off) < on
    }
}

/// How an entry's points grow at a check in an on phase.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PointsDef", into = "PointsDef")]
struct Points {
    per_day: f32,
    wealth: Option<Wealth>,
    days: Option<DataRef<Curve>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PointsDef {
    per_day: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wealth: Option<Wealth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    days: Option<DataRef<Curve>>,
}

impl TryFrom<PointsDef> for Points {
    type Error = String;

    fn try_from(def: PointsDef) -> Result<Self, Self::Error> {
        if !(def.per_day.is_finite() && def.per_day >= 0.0) {
            return Err(format!("per_day: at least 0 (got {})", def.per_day));
        }
        Ok(Self {
            per_day: def.per_day,
            wealth: def.wealth,
            days: def.days,
        })
    }
}

impl From<Points> for PointsDef {
    fn from(points: Points) -> Self {
        Self {
            per_day: points.per_day,
            wealth: points.wealth,
            days: points.days,
        }
    }
}

/// An entry's wealth: a curve at one of the game's own counters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WealthDef", into = "WealthDef")]
struct Wealth {
    counter: String,
    curve: DataRef<Curve>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WealthDef {
    counter: String,
    curve: DataRef<Curve>,
}

impl TryFrom<WealthDef> for Wealth {
    type Error = String;

    fn try_from(def: WealthDef) -> Result<Self, Self::Error> {
        if !valid_tag(&def.counter) {
            return Err(format!(
                "counter: `{}` is not a counter name (`[a-z][a-z0-9_]*` segments joined by dots)",
                def.counter
            ));
        }
        Ok(Self {
            counter: def.counter,
            curve: def.curve,
        })
    }
}

impl From<Wealth> for WealthDef {
    fn from(wealth: Wealth) -> Self {
        Self {
            counter: wealth.counter,
            curve: wealth.curve,
        }
    }
}

/// An entry's event: its cost and weight, when it may fire, and its cue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "EventDef", into = "EventDef")]
struct StoryEvent {
    id: String,
    cost: f32,
    weight: f32,
    after: f32,
    cooldown: f32,
    when: Option<Condition>,
    cue: String,
}

fn one() -> f32 {
    1.0
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EventDef {
    id: String,
    cost: f32,
    #[serde(default = "one")]
    weight: f32,
    #[serde(default)]
    after: f32,
    #[serde(default)]
    cooldown: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    when: Option<Condition>,
    cue: String,
}

impl TryFrom<EventDef> for StoryEvent {
    type Error = String;

    fn try_from(def: EventDef) -> Result<Self, Self::Error> {
        if !valid_stat(&def.id) {
            return Err(format!(
                "id: `{}` is not an event name (`[a-z][a-z0-9_]*`)",
                def.id
            ));
        }
        for (field, value, least) in [
            ("cost", def.cost, 0.0),
            ("after", def.after, 0.0),
            ("cooldown", def.cooldown, 0.0),
        ] {
            if !(value.is_finite() && value >= least) {
                return Err(format!("{field}: at least 0 (got {value})"));
            }
        }
        if !(def.weight.is_finite() && def.weight > 0.0) {
            return Err(format!("weight: above 0 (got {})", def.weight));
        }
        if def.cue.is_empty() {
            return Err("cue: an empty ID".to_owned());
        }
        Ok(Self {
            id: def.id,
            cost: def.cost,
            weight: def.weight,
            after: def.after,
            cooldown: def.cooldown,
            when: def.when,
            cue: def.cue,
        })
    }
}

impl From<StoryEvent> for EventDef {
    fn from(event: StoryEvent) -> Self {
        Self {
            id: event.id,
            cost: event.cost,
            weight: event.weight,
            after: event.after,
            cooldown: event.cooldown,
            when: event.when,
            cue: event.cue,
        }
    }
}

/// A `storytellers` entry (redo 8.9's second part, §2.7): a check every
/// `every` world hours from its start; in an on phase of `phases` (always,
/// left out) its points grow by `points.per_day` × the `wealth` curve at
/// one of the game's own counters (1 left out) × the `days` curve at the
/// days since its start (1 left out) × `every` over the calendar's hours a
/// day, and of its `events` that cost no more, whose `after` and
/// `cooldown` days have passed and whose `when` holds, one is drawn by
/// `weight`, paid for, and its world `cue` played.
///
/// Data form: `{ "every": 6, "phases": { "on": 5, "off": 2 }, "points": {
/// "per_day": 12, "wealth": { "counter": "wealth", "curve": [[0, 0.5],
/// [100, 1.5]] }, "days": [[0, 1], [60, 2]] }, "events": [{ "id":
/// "trader", "cost": 10, "weight": 3, "after": 1, "cooldown": 3, "when": {
/// "counter": { "name": "traders", "min": 1, "target": "game" } }, "cue":
/// "trader_arrives" }] }`: `every` at least 0.01 (36 world seconds), `on`
/// above 0 and `off` at least 0, `per_day` at least 0, 1 to 32 events with
/// distinct `[a-z][a-z0-9_]*` IDs, `cost`, `after` and `cooldown` at least
/// 0 and `weight` (1 left out) above 0. A `when` reads the game's own
/// (`target: game`): there is no subject, so a form on `self` or `other`
/// reads false, and its `not` true. The load checks the curves, the
/// `when`s and the cues.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::StorytellerEntry;
///
/// let steady: StorytellerEntry = serde_json::from_str(
///     r#"{ "every": 6, "points": { "per_day": 12 }, "events": [{ "id": "trader", "cost": 10, "cue": "trader_arrives" }] }"#,
/// )
/// .unwrap();
/// assert_eq!(steady.every(), 6.0);
/// assert_eq!(steady.event_ids().collect::<Vec<_>>(), ["trader"]);
/// let twice = r#"{ "every": 6, "points": { "per_day": 1 }, "events": [
///     { "id": "a", "cost": 1, "cue": "x" }, { "id": "a", "cost": 2, "cue": "y" }] }"#;
/// assert!(serde_json::from_str::<StorytellerEntry>(twice).is_err(), "IDs are distinct");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "EntryDef", into = "EntryDef")]
pub struct StorytellerEntry {
    every: f32,
    phases: Option<Phases>,
    points: Points,
    events: Vec<StoryEvent>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryDef {
    every: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phases: Option<Phases>,
    points: Points,
    events: Vec<StoryEvent>,
}

impl TryFrom<EntryDef> for StorytellerEntry {
    type Error = String;

    fn try_from(def: EntryDef) -> Result<Self, Self::Error> {
        if !(def.every.is_finite() && def.every >= LEAST_EVERY) {
            return Err(format!(
                "every: world hours at least {LEAST_EVERY} (got {})",
                def.every
            ));
        }
        if !(1..=MOST_EVENTS).contains(&def.events.len()) {
            return Err(format!(
                "events: 1 to {MOST_EVENTS} (got {})",
                def.events.len()
            ));
        }
        for (i, event) in def.events.iter().enumerate() {
            if def.events[..i].iter().any(|before| before.id == event.id) {
                return Err(format!("events.{i}.id: `{}` twice", event.id));
            }
        }
        Ok(Self {
            every: def.every,
            phases: def.phases,
            points: def.points,
            events: def.events,
        })
    }
}

impl From<StorytellerEntry> for EntryDef {
    fn from(entry: StorytellerEntry) -> Self {
        Self {
            every: entry.every,
            phases: entry.phases,
            points: entry.points,
            events: entry.events,
        }
    }
}

impl StorytellerEntry {
    /// World hours between its checks.
    #[must_use]
    pub fn every(&self) -> f32 {
        self.every
    }

    /// Its events' IDs, in order.
    pub fn event_ids(&self) -> impl Iterator<Item = &str> {
        self.events.iter().map(|event| event.id.as_str())
    }
}

/// The load's check: the curves, each `when` and each cue.
fn check_entry(entry: &StorytellerEntry, world: &World) -> Result<(), MissingAsset> {
    if let Some(wealth) = &entry.points.wealth {
        wealth.curve.check(world, "points.wealth.curve")?;
    }
    if let Some(days) = &entry.points.days {
        days.check(world, "points.days")?;
    }
    for (i, event) in entry.events.iter().enumerate() {
        if let Some(when) = &event.when {
            when.check(world, &format!("events.{i}.when"))?;
        }
        let cued = world
            .get_resource::<DataRegistry>()
            .is_some_and(|data| data.get::<WorldCueActions>(&event.cue).is_some());
        if !cued {
            return Err(MissingAsset::new(
                format!("events.{i}.cue"),
                WORLD_CUES,
                event.cue.as_str(),
            ));
        }
    }
    Ok(())
}

/// One of a storyteller's firings: its check's world time and its event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Firing {
    at: u64,
    event: String,
}

impl Firing {
    /// The world time of the check that fired it.
    #[must_use]
    pub fn at(&self) -> u64 {
        self.at
    }

    /// The event's ID.
    #[must_use]
    pub fn event(&self) -> &str {
        &self.event
    }
}

/// The World's storyteller (redo 8.9's second part, §2.7), a resource
/// saved as `storyteller`: its `storytellers` entry, seed and start, its
/// next check's world time and index, its points, each event's last firing
/// and its last 256 firings. [`start_storyteller`] inserts it;
/// [`StorytellerPlugin`]'s system runs each check as world time reaches
/// it, and a skip runs the checks inside it, ending at one that fires, so
/// the event's world cue plays in live play. An entry the data no longer
/// holds stands, warned of once.
///
/// It is data: a save holds `{ "entry", "seed", "start", "next", "check",
/// "points", "last", "log" }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Storyteller {
    entry: String,
    seed: u64,
    start: u64,
    next: u64,
    check: u64,
    /// Written as the sim's own `f64`s are, so a slot's text reads the
    /// same bits back; a plain number reads too.
    #[serde(with = "crate::foundation::spans::exact")]
    points: f64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    last: BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "VecDeque::is_empty")]
    log: VecDeque<Firing>,
}

impl Storyteller {
    /// Its `storytellers` entry's ID.
    #[must_use]
    pub fn entry(&self) -> &str {
        &self.entry
    }

    /// The seed its draws are keyed by.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The world time it started at.
    #[must_use]
    pub fn start(&self) -> u64 {
        self.start
    }

    /// The world time of its next check.
    #[must_use]
    pub fn next_check(&self) -> u64 {
        self.next
    }

    /// The checks it ran: the next one's index.
    #[must_use]
    pub fn checks(&self) -> u64 {
        self.check
    }

    /// The points it holds.
    #[must_use]
    pub fn points(&self) -> f64 {
        self.points
    }

    /// The world time `event` last fired at, if it has.
    #[must_use]
    pub fn last_fired(&self, event: &str) -> Option<u64> {
        self.last.get(event).copied()
    }

    /// Its last 256 firings, oldest first.
    pub fn log(&self) -> impl Iterator<Item = &Firing> {
        self.log.iter()
    }
}

/// The `storytellers` entry `id`, if the data holds it.
fn entry_of<'w>(world: &'w World, id: &str) -> Option<&'w StorytellerEntry> {
    world
        .get_resource::<DataRegistry>()?
        .get::<StorytellerEntry>(id)
}

/// Starts the storyteller of the `storytellers` entry `id`, its draws
/// keyed by `seed` (redo 8.9's second part, §2.7), in place of any: from
/// world time now, or, before the sim clock's first step, from the start
/// that step takes; its first check one `every` on, with no points. False,
/// changing nothing, for an entry the data lacks or a World with no sim
/// clock.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, World};
/// use tungsten_kit::sim::{SimClock, SimPlugin, Storyteller, StorytellerEntry, StorytellerPlugin, start_storyteller};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// SimPlugin::new().build(&mut schedule, &mut world);
/// StorytellerPlugin.build(&mut schedule, &mut world);
/// let steady: StorytellerEntry = serde_json::from_str(
///     r#"{ "every": 6, "points": { "per_day": 12 }, "events": [{ "id": "trader", "cost": 10, "cue": "trader_arrives" }] }"#,
/// )
/// .unwrap();
/// world.resource_mut::<DataRegistry>().insert("steady", steady);
/// assert!(!start_storyteller(&mut world, "wild", 7), "no such entry");
/// assert!(start_storyteller(&mut world, "steady", 7));
/// let teller = world.resource::<Storyteller>();
/// assert_eq!((teller.entry(), teller.seed(), teller.checks()), ("steady", 7, 0));
/// assert_eq!(teller.next_check() - teller.start(), 6 * 3_600_000);
/// ```
pub fn start_storyteller(world: &mut World, id: &str, seed: u64) -> bool {
    let Some(every) = entry_of(world, id).map(|entry| hours_ms(entry.every)) else {
        return false;
    };
    let start = match world.get_resource::<SimClock>() {
        Some(clock) if clock.started() => clock.now(),
        Some(_) => {
            let named = world
                .get_resource::<super::SimSettings>()
                .and_then(|settings| settings.calendar.clone());
            calendar_of(world, named.as_deref())
                .map_or_else(|| Calendar::default().start_ms(), Calendar::start_ms)
        }
        None => return false,
    };
    world.insert_resource(Storyteller {
        entry: id.to_owned(),
        seed,
        start,
        next: start.saturating_add(every),
        check: 0,
        points: 0.0,
        last: BTreeMap::new(),
        log: VecDeque::new(),
    });
    true
}

/// While the data lacks the storyteller's entry, its next check follows
/// world time: the checks it misses never run, and the next runs once the
/// entry is back.
pub(crate) fn hold(world: &mut World) {
    let now = match world.get_resource::<SimClock>() {
        Some(clock) if clock.started() => clock.now(),
        _ => return,
    };
    let Some(teller) = world.get_resource::<Storyteller>() else {
        return;
    };
    if teller.next < now && entry_of(world, &teller.entry).is_none() {
        world.resource_mut::<Storyteller>().next = now;
    }
}

/// The world time of the storyteller's next check, when the World has one
/// whose entry the data holds.
pub(crate) fn next_check(world: &World) -> Option<u64> {
    let teller = world.get_resource::<Storyteller>()?;
    entry_of(world, &teller.entry)?;
    Some(teller.next)
}

/// `curve` at `x` as a factor of a check's points: 1 when the data no
/// longer holds it.
fn factor(world: &World, curve: &DataRef<Curve>, x: f64) -> f64 {
    let held = match world.get_resource::<DataRegistry>() {
        Some(data) => curve.resolve(data).is_some(),
        None => curve.as_inline().is_some(),
    };
    if held { curve_at(world, curve, x) } else { 1.0 }
}

/// Runs the storyteller's next check at its own world time (redo 8.9's
/// second part, §2.7). In an on phase its points grow; of the events that
/// cost no more than the points, whose `after` and `cooldown` have passed
/// and whose `when` holds at the check's time
/// ([`Condition::holds_at`](crate::Condition::holds_at)), one is drawn by weight from the key of its seed
/// and the check's index, its cost paid, its firing logged and its world
/// cue played at the cue listener's point. An off phase grows nothing and
/// fires nothing; a curve the data no longer holds reads 1. Whether it
/// fired; `None`, nothing run, without a storyteller whose entry the data
/// holds.
pub(crate) fn run_check(world: &mut World) -> Option<bool> {
    let teller = world.get_resource::<Storyteller>()?;
    let entry = entry_of(world, &teller.entry)?;
    let (day, hours) =
        crate::sim::clock::calendar_ahead(world).map_or((24 * HOUR_MS, 24.0), |calendar| {
            (
                calendar.day_ms().max(1),
                f64::from(calendar.hours_per_day()),
            )
        });
    let at = teller.next;
    let elapsed = at.saturating_sub(teller.start);
    let mut points = teller.points;
    let mut fired: Option<(String, String, f64)> = None;
    if entry.phases.is_none_or(|phases| phases.on_at(elapsed, day)) {
        let wealth = entry.points.wealth.as_ref().map_or(1.0, |wealth| {
            let count = world
                .get_resource::<Counters>()
                .map_or(0, |counters| counters.get(&wealth.counter));
            factor(world, &wealth.curve, count as f64)
        });
        let days = entry.points.days.as_ref().map_or(1.0, |curve| {
            factor(world, curve, elapsed as f64 / day as f64)
        });
        points += f64::from(entry.points.per_day) * wealth * days * f64::from(entry.every) / hours;
        let open = |event: &&StoryEvent| {
            f64::from(event.cost) <= points
                && elapsed >= days_ms(event.after, day)
                && teller
                    .last
                    .get(&event.id)
                    .is_none_or(|&last| at.saturating_sub(last) >= days_ms(event.cooldown, day))
                && event
                    .when
                    .as_ref()
                    .is_none_or(|when| when.holds_at(world, None, None, at))
        };
        let total: f64 = entry
            .events
            .iter()
            .filter(open)
            .map(|event| f64::from(event.weight))
            .sum();
        if total > 0.0 {
            let mut left = keyed_unit(teller.seed, DRAW_KEY, teller.check) * total;
            let mut drawn = None;
            for event in entry.events.iter().filter(open) {
                drawn = Some(event);
                let weight = f64::from(event.weight);
                if left < weight {
                    break;
                }
                left -= weight;
            }
            fired = drawn.map(|event| (event.id.clone(), event.cue.clone(), f64::from(event.cost)));
        }
    }
    let every = hours_ms(entry.every);
    let teller = world.resource_mut::<Storyteller>();
    teller.next = at.saturating_add(every);
    teller.check += 1;
    teller.points = points;
    let Some((event, cue, cost)) = fired else {
        return Some(false);
    };
    teller.points = points - cost;
    teller.last.insert(event.clone(), at);
    teller.log.push_back(Firing { at, event });
    while teller.log.len() > LOG {
        teller.log.pop_front();
    }
    let point = world
        .get_resource::<CueListener>()
        .map_or(Vec2::ZERO, CueListener::position);
    WorldCue::new(cue, point).play(world);
    Some(true)
}

/// [`STORYTELLER`]'s state: the entry it warned of, once.
#[derive(Default)]
struct Teller {
    warned: Option<String>,
}

impl Teller {
    /// Each check world time reached, in order.
    fn run(&mut self, world: &mut World) {
        let Some(teller) = world.get_resource::<Storyteller>() else {
            return;
        };
        let now = match world.get_resource::<SimClock>() {
            Some(clock) if clock.started() => clock.now(),
            _ => return,
        };
        if teller.next > now {
            return;
        }
        if entry_of(world, &teller.entry).is_none() {
            if self.warned.as_deref() != Some(teller.entry.as_str()) {
                log::warn!(
                    "Storyteller: the data holds no `storytellers` entry `{}`; its checks wait for it",
                    teller.entry
                );
                self.warned = Some(teller.entry.clone());
            }
            hold(world);
            return;
        }
        while next_check(world).is_some_and(|next| next <= now) {
            run_check(world);
        }
    }
}

/// The storyteller (redo 8.9's second part, §2.7): registers the
/// `storytellers` kind, the [`Storyteller`] resource's save as
/// `storyteller` and [`STORYTELLER`] in the tick phase after the sim's
/// pass, which runs each check world time reaches. A World with no started
/// storyteller runs nothing of it.
#[derive(Debug, Clone, Copy, Default)]
pub struct StorytellerPlugin;

impl Plugin for StorytellerPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_curves(world);
        world.register_data_kind_with_assets::<StorytellerEntry>(STORYTELLERS, check_entry);
        world.register_saved_resource::<Storyteller>(SAVE);
        describe_storytellers(world);
        let mut teller = Teller::default();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(STORYTELLER, move |world: &mut World| {
                    teller.run(world);
                }))
                .after_if_present(crate::sim::SIM_PASS),
        );
    }
}

/// Describes the `storytellers` kind, its entry and the entry's parts.
fn describe_storytellers(world: &mut World) {
    let at_least_0 = FieldType::F32 {
        min: Bound::Inclusive(0.0),
        max: Bound::Open,
    };
    let above_0 = FieldType::F32 {
        min: Bound::Exclusive(0.0),
        max: Bound::Open,
    };
    describe_kind(
        world,
        STORYTELLERS,
        "A `storytellers` entry: events paced by points that grow with the game's wealth and the days in on phases, one drawn at a check (redo 8.9's second part).",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            ENTRY,
            "A storyteller: its checks' period, its phases, how its points grow and its events.",
        )
        .field(FieldDescription::new(
            "every",
            FieldType::F32 {
                min: Bound::Inclusive(LEAST_EVERY),
                max: Bound::Open,
            },
            "world hours between checks, at least 36 world seconds, the first one on from its start",
        ))
        .field(
            FieldDescription::new(
                "phases",
                FieldType::Shape(PHASES),
                "on and off days from its start, points growing and events firing only on; always on when left out",
            )
            .default("null"),
        )
        .field(FieldDescription::new(
            "points",
            FieldType::Shape(POINTS),
            "how its points grow at a check",
        ))
        .field(FieldDescription::new(
            "events",
            FieldType::List(Box::new(FieldType::Shape(EVENT))),
            "1 to 32, their IDs distinct: of those its points pay for and whose `after`, `cooldown` and `when` allow, one drawn by weight at a check, keyed by its seed and the check",
        ))
        .sample(
            r#"{ "every": 6, "points": { "per_day": 12 }, "events": [{ "id": "trader", "cost": 10, "cue": "trader_arrives" }] }"#,
        )
        .roundtrip(round_trip::<StorytellerEntry>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PHASES,
            "A storyteller's phases: on days, then off days, from its start.",
        )
        .field(FieldDescription::new(
            "on",
            above_0.clone(),
            "days its points grow and its events fire",
        ))
        .field(FieldDescription::new(
            "off",
            at_least_0.clone(),
            "days after each on phase that grow nothing and fire nothing; 0 is always on",
        ))
        .sample(r#"{ "on": 5, "off": 2 }"#)
        .roundtrip(round_trip::<Phases>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            POINTS,
            "How a storyteller's points grow at a check in an on phase: `per_day` × wealth × days × `every` over the calendar's hours a day.",
        )
        .field(FieldDescription::new(
            "per_day",
            at_least_0.clone(),
            "points a day at a wealth and a days of 1",
        ))
        .field(
            FieldDescription::new(
                "wealth",
                FieldType::Shape(WEALTH),
                "a factor from one of the game's counters; 1 when left out",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "days",
                FieldType::Data(CURVES),
                "a factor at the days since its start; 1 when left out",
            )
            .default("null"),
        )
        .sample(r#"{ "per_day": 12 }"#)
        .roundtrip(round_trip::<Points>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WEALTH,
            "A storyteller's wealth: a curve at one of the game's own counters.",
        )
        .field(FieldDescription::new(
            "counter",
            FieldType::Text,
            "a counter of the game's own (`target: game`), 0 while never set",
        ))
        .field(FieldDescription::new(
            "curve",
            FieldType::Data(CURVES),
            "the factor at the counter's count",
        ))
        .sample(r#"{ "counter": "wealth", "curve": [[0, 0.5], [100, 1.5]] }"#)
        .roundtrip(round_trip::<Wealth>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            EVENT,
            "A storyteller's event: its cost, its weight in a draw, when it may fire and the world cue it plays.",
        )
        .field(FieldDescription::new(
            "id",
            FieldType::Text,
            "its name in the log, `[a-z][a-z0-9_]*`",
        ))
        .field(FieldDescription::new(
            "cost",
            at_least_0.clone(),
            "points it takes, at most the points a check holds",
        ))
        .field(
            FieldDescription::new(
                "weight",
                above_0,
                "its weight among the events a check may fire",
            )
            .default("1.0"),
        )
        .field(
            FieldDescription::new(
                "after",
                at_least_0.clone(),
                "days from the storyteller's start before it may fire",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "cooldown",
                at_least_0,
                "days from its last firing before it may fire again",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "when",
                FieldType::Shape("condition"),
                "holds for it to fire, reading the game's own (`target: game`); with no subject, a form on `self` or `other` reads false, and its `not` true",
            )
            .default("null"),
        )
        .field(FieldDescription::new(
            "cue",
            FieldType::Data(WORLD_CUES),
            "the `world_cues` entry it plays at the cue listener's point; the load checks it",
        ))
        .sample(r#"{ "id": "trader", "cost": 10, "cue": "trader_arrives" }"#)
        .roundtrip(round_trip::<StoryEvent>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_storyteller.rs"]
mod tests;
