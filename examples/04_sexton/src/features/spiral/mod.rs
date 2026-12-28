//! The spiral (SX23's holder, SX31): the district, a `space` over the
//! town tagged [`DISTRICT`], whose [`DISCORD`] is the truth of how far the
//! parish has gone. The sim moves it by the world hour, up by night and
//! down by day, so it moves through a slept night and while the Sexton is
//! out; a body's `exposure` reads it, and the dark's line on a body's
//! corruption follows that.
//!
//! No data form carries a machine's state up to the space around its
//! own: the engine stands in the chapel, and nothing puts its silence on
//! the district. A gap worked around here, in the roadmap's forced-change
//! log: the dawn reckoning. The engine's own [`SILENCE`] counts its silent
//! hours, a stat the sim moves while its tallow band holds, so a slept
//! night counts what a ticked one does and a save keeps the count; at the
//! first step at or after each day's dawn [`reckon`] takes the count and
//! adds the parish's `spiral` rule to the district: so much a silent
//! hour, so much a turned body. Nothing of it lands between dusk and
//! dawn, and the game's skip stops at each dawn to reckon it there.
//!
//! The director (SX24) is the kit's storyteller on the entry [`TELLER`]:
//! its points grow by the day, and its checks fire the edicts' coming and
//! lifting, the dread, the spoiled tallow and the call for a purge by how
//! dark the district is.
//! [`enact`] is the game's rule for a firing, which the kit runs at the
//! firing's own time, ticked or inside a skip, and the skip goes on: so a
//! consequence lands at its firing, slept through or ticked.

pub mod components;

use serde::Deserialize;
use tungsten::Plugin;
use tungsten::core::save::{SaveOptions, Value};
use tungsten::core::{Entity, Schedule, World, system};
use tungsten::kit::sim::{
    BandCrossed, Firing, SIM_PASS, STORYTELLER, SimClock, SimState, SkipError, SkipReason, Skipped,
    Space, add_delta, on_firing, start_storyteller,
};
use tungsten::kit::{Acts, Counters, Health, Phase, Tags, TileStatuses, ensure_phases};

pub use components::{Reckoning, Spiral};

use crate::features::{
    annals, blight, graft, law, notebook, parish, people, purge, sexton, site, stages,
};

/// The tag the district's space carries, and its stat.
pub const DISTRICT: &str = "district";
pub const DISCORD: &str = "discord";

/// A body's stat, on the Sexton and each townsperson.
pub const CORRUPTION: &str = "corruption";

/// The engine's count of its silent hours since the last dawn reckoned.
pub const SILENCE: &str = "silence";

/// The tag a turned body carries.
pub const TURNED: &str = "team.turned";

/// The `storytellers` entry that paces the spiral's events, and the
/// events [`enact`] answers: an edict's coming and its lifting by what
/// their IDs begin with, the edict's own ID after it.
pub const TELLER: &str = "spiral";
pub const ENACTS: &str = "enact_";
pub const REPEALS: &str = "repeal_";
pub const DREAD: &str = "dread";
pub const SPOIL: &str = "spoil";

/// The game counters the events' world cues add to, each under the name
/// the probe gives it: `edict` for whatever the law gives out, an edict
/// enacted, one lifted and a purge called alike. Nothing else reads them: a
/// cue plays a step late.
pub const FIRED: [(&str, &str); 3] = [
    ("edict", "spiral.edict"),
    ("dread", "spiral.dread"),
    ("spoil", "spiral.spoil"),
];

/// A body's stat the dread takes of.
pub const MOOD: &str = "mood";

/// The parish's words for what the district's discord and the spiral's own
/// two events are as causes.
pub const BY_DISCORD: &str = "cause.discord";
pub const BY_DREAD: &str = "cause.dread";
pub const BY_SPOIL: &str = "cause.spoil";

/// [`enact`]'s name among the rules for a firing.
pub const ENACT: &str = "spiral_enact";

/// The name a save holds [`Spiral`] under.
pub const SAVED: &str = "spiral";

/// The script probe that reads the district.
pub const PROBE: &str = "spiral";

/// [`reckon`]'s name in the schedule.
pub const RECKON: &str = "spiral_reckon";

/// The `spoil` script action's arguments: how much it takes, or the
/// level it leaves.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScriptSpoil {
    #[serde(default)]
    amount: Option<f64>,
    #[serde(default)]
    to: Option<f64>,
}

/// Registers [`Spiral`] as a saved resource, [`BandCrossed`] as an event
/// the game hears, and adds [`enact`] as the rule for the storyteller's
/// firings, [`reckon`] to the tick phase after its checks, the [`PROBE`]
/// probe and the `spoil` script action.
pub struct SpiralPlugin;

impl Plugin for SpiralPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        // Version 1 held the last firing enacted, which nothing asks for
        // now: a firing is answered as it is made.
        world.register_saved_resource_with(
            SAVED,
            SaveOptions::<Spiral>::new()
                .version(2)
                .step(1, |mut saved| {
                    if let Some(spiral) = saved.as_object_mut() {
                        spiral.remove("handled");
                    }
                    Ok(saved)
                }),
        );
        world.register_event::<BandCrossed>();
        on_firing(world, ENACT, enact);
        // After the firings, as in `pass`: a check on the dawn's own hour
        // reads the district before the dawn's reckoning, slept or ticked.
        let reckon = Phase::Tick.join(system(RECKON, reckon));
        schedule.add(
            Phase::Tick.stage(),
            reckon.after(SIM_PASS).after(STORYTELLER),
        );
        world.add_script_action_typed(
            "spoil",
            "Spoils the engine's tallow as the spiral's `spoil` event does: `{\"amount\"?: number}`, the parish's own left out, or `{\"to\": number}` for the level it leaves.",
            |world, spoiled: ScriptSpoil| {
                let amount = match (spoiled.amount, spoiled.to) {
                    (Some(_), Some(_)) => return Err("`amount` or `to`, not both".to_owned()),
                    (amount, None) => amount,
                    (None, Some(to)) => {
                        let now = world.get_resource::<SimClock>().map(SimClock::now);
                        let engine = parish::engine(world);
                        let state = engine.and_then(|engine| world.get::<SimState>(engine));
                        let tallow = state.zip(now);
                        let tallow = tallow.and_then(|(state, now)| state.value(stages::TALLOW, now));
                        Some((tallow.ok_or("no engine burns tallow")? - to).max(0.0))
                    }
                };
                if spoil(world, amount) {
                    Ok(())
                } else {
                    Err("no engine took it".to_owned())
                }
            },
        );
        world.add_script_probe(
            PROBE,
            "The district: `{day, discord, threat, silent_hours, turned, fired, last}`, the run's day, the district's discord now and the site's threat it gives, the engine's silent hours since the last dawn, the turned, the storyteller's firings played as `{edict, dread, spoil}`, the edicts enacted and lifted and the purges called under one name, and the last dawn's reckoning as `{day, silent_hours, turned, delta}` (null before one).",
            probe,
        );
    }
}

/// Starts a run's spiral, in [`parish::begin_run`]: no tile carries a
/// status of the last run's, the reckoning starts from nothing, the
/// storyteller starts on the parish's seed with no edict in force and no
/// purge called, the annals are empty, no stage is answered and the blight is
/// unpainted. A continue's restore then puts the save's over each saved one.
pub fn begin_run(world: &mut World) {
    world.insert_resource(TileStatuses::default());
    world.insert_resource(Spiral::default());
    let seed = parish::data(world).map_or(0, |parish| parish.seed);
    if !start_storyteller(world, TELLER, seed) {
        log::warn!("The spiral's storyteller `{TELLER}` did not start");
    }
    law::begin_run(world);
    purge::begin_run(world);
    if let Some(counters) = world.get_resource_mut::<Counters>() {
        for (_, counter) in FIRED {
            counters.set(counter, 0);
        }
    }
    annals::begin_run(world);
    notebook::begin_run(world);
    stages::begin_run(world);
    blight::begin_run(world);
}

/// The district: the space tagged [`DISTRICT`].
#[must_use]
pub fn district(world: &World) -> Option<Entity> {
    world
        .query::<(Entity, &Space, &Tags)>()
        .find(|(_, _, tags)| tags.has(DISTRICT))
        .map(|(district, ..)| district)
}

/// The district's [`DISCORD`] now, as the sim holds it.
#[must_use]
pub fn discord(world: &World) -> Option<f64> {
    let now = world.get_resource::<SimClock>()?.now();
    let state = world.get::<SimState>(district(world)?)?;
    state.value(DISCORD, now)
}

/// The threat a site takes from the district: a step each quarter of its
/// discord, 3 at most, 0 with no district.
#[must_use]
pub fn threat(world: &World) -> u32 {
    let discord = discord(world).unwrap_or(0.0);
    ((discord * 4.0).floor().max(0.0) as u32).min(3)
}

/// How many turned bodies stand in the World, those alive.
#[must_use]
pub fn turned(world: &World) -> u32 {
    let turned = world.query::<(Entity, &Tags)>();
    let turned = turned.filter(|(_, tags)| tags.has(TURNED));
    let dead = |body: Entity| world.get::<Health>(body).is_some_and(Health::is_dead);
    turned.filter(|&(body, _)| !dead(body)).count() as u32
}

/// The engine's silent hours since the last dawn reckoned, as the sim
/// holds them now; 0 with no engine.
#[must_use]
pub fn silent_hours(world: &World) -> f64 {
    let Some(now) = world.get_resource::<SimClock>().map(SimClock::now) else {
        return 0.0;
    };
    let state = parish::engine(world).and_then(|engine| world.get::<SimState>(engine));
    state
        .and_then(|state| state.value(SILENCE, now))
        .unwrap_or(0.0)
}

/// The world time of the last dawn at or before `at`, by the calendar the
/// clock runs on and the parish's dawn hour.
fn dawn_before(clock: &SimClock, dawn: f64, at: u64) -> u64 {
    let calendar = clock.calendar_in_use();
    let day_ms = calendar.day_ms().max(1);
    let hour_ms = day_ms as f64 / f64::from(calendar.hours_per_day());
    let offset = (dawn * hour_ms).round() as u64 % day_ms;
    let day_start = at - at % day_ms;
    if at % day_ms >= offset {
        day_start + offset
    } else {
        (day_start + offset).saturating_sub(day_ms)
    }
}

/// The world time of the first dawn after now; `None` before the clock's
/// first step.
fn next_dawn(world: &World) -> Option<u64> {
    let rule = parish::data(world)?.spiral;
    let clock = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())?;
    let day_ms = clock.calendar_in_use().day_ms().max(1);
    Some(dawn_before(clock, rule.dawn, clock.now()) + day_ms)
}

/// `spiral_reckon`, each step after the sim's pass, and at each stop of
/// [`pass`]: closes every dawn from the last reckoned up to now. Each takes the
/// engine's silent hours as they stand, back to none, and the turned, those
/// gone who were to leave in the night ([`stages::gone_by`]), and adds both by
/// the parish's rule to the district, kept as the last [`Reckoning`] with
/// what the district took; then the emptiest post is filled
/// ([`people::even`]). A run's first step only marks the dawn its days count
/// from.
pub fn reckon(world: &mut World) {
    let Some(rule) = parish::data(world).map(|parish| parish.spiral) else {
        return;
    };
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
    else {
        return;
    };
    let now = clock.now();
    let day_ms = clock.calendar_in_use().day_ms().max(1);
    let last = dawn_before(clock, rule.dawn, now);
    let Some(mut spiral) = world.remove_resource::<Spiral>() else {
        return;
    };
    let mut reckoned = spiral.reckoned.unwrap_or(last);
    while reckoned + day_ms <= now {
        let dawn = reckoned + day_ms;
        let silent_hours = silent_hours(world);
        if silent_hours > 0.0
            && let Some(engine) = parish::engine(world)
        {
            add_delta(world, engine, SILENCE, -silent_hours);
        }
        stages::gone_by(world, dawn);
        let turned = turned(world);
        let delta = silent_hours * rule.silent + f64::from(turned) * rule.turned;
        let taken = delta > 0.0
            && district(world).is_some_and(|district| add_delta(world, district, DISCORD, delta));
        spiral.last = Some(Reckoning {
            day: site::day_at(world, dawn).unwrap_or(0),
            silent_hours,
            turned,
            delta: if taken { delta } else { 0.0 },
        });
        people::even(world);
        reckoned = dawn;
    }
    spiral.reckoned = Some(reckoned);
    world.insert_resource(spiral);
}

/// The night's dread: the parish's `dread` off the mood of the Sexton and
/// of every townsperson, by the sim's delta.
fn dread(world: &mut World) {
    let Some(by) = parish::data(world).map(|parish| parish.spiral.dread) else {
        return;
    };
    let mut bodies: Vec<Entity> = sexton::entity(world).into_iter().collect();
    bodies.extend(people::people(world).into_iter().map(|(_, person)| person));
    for body in bodies {
        annals::delta(world, body, MOOD, -by, BY_DREAD);
    }
}

/// Spoils `amount` of the engine's tallow, the parish's `spoil` when
/// `None`, by the sim's delta, worded for the engine's event if it falls
/// silent by it. False with no engine, or when the sim took none.
pub fn spoil(world: &mut World, amount: Option<f64>) -> bool {
    let rule = parish::data(world).map(|parish| parish.spiral.spoil);
    let (Some(amount), Some(engine)) = (amount.or(rule), parish::engine(world)) else {
        return false;
    };
    annals::delta(world, engine, stages::TALLOW, -amount, BY_SPOIL)
}

/// The rule for a firing of the storyteller's: its event's consequence, by
/// calls that land at the firing's time. An edict's flag so stands, or is
/// gone, before the next check reads it.
pub fn enact(world: &mut World, firing: &Firing) -> bool {
    let (event, at) = (firing.event(), firing.at());
    let done = if let Some(edict) = event.strip_prefix(ENACTS) {
        law::enact(world, edict, at)
    } else if let Some(edict) = event.strip_prefix(REPEALS) {
        law::repeal(world, edict, at)
    } else if event == purge::PURGE {
        purge::call(world, at)
    } else if event == DREAD {
        dread(world);
        true
    } else {
        event == SPOIL && {
            spoil(world, None);
            true
        }
    };
    if !done {
        log::warn!("The spiral's storyteller fired `{event}`, which changes nothing");
    }
    true
}

/// Whether a skip of the game's may begin: no act waits for its witnesses,
/// whom the kit finds at its next step by where everyone stands then, or those
/// who stand about once the hours are over would have seen it; and no purge
/// burns, which has what is left burn at once as soon as it sees hours wait for
/// it ([`purge::tick`]). Asked before he or the clock moves.
#[must_use]
pub fn ready(world: &World) -> bool {
    let acts = world.get_resource::<Acts>();
    acts.is_none_or(Acts::is_empty) && purge::burning(world).is_none()
}

/// The game's skip: the kit's, to `until` or the first wake of `watch`,
/// stopped at each dawn, [`reckon`] run there, and on while `until` is
/// ahead. So a dawn's reckoning lands at its own time through a night slept
/// or a road walked, as a firing's consequence does inside the kit's skip
/// ([`enact`]). His heat is gone before it, and so are the Censers on their
/// way out ([`purge::gone`]); and where a worn graft starts to
/// fail, seizes or goes dark the skip stops too, for [`graft::keep`]. Each
/// stop uses up its dawn or its change, so it ends.
///
/// # Errors
///
/// The kit's skip's, of the piece refused.
pub fn pass(world: &mut World, until: u64, watch: &[Entity]) -> Result<Skipped, SkipError> {
    graft::cool(world);
    purge::gone(world);
    graft::keep(world);
    loop {
        let flips = sexton::entity(world).and_then(|sexton| graft::next(world, sexton));
        let stops = [next_dawn(world), flips].into_iter().flatten();
        let stop = stops.fold(until, u64::min);
        let skipped = tungsten::sim::skip(world, stop, watch);
        reckon(world);
        graft::keep(world);
        let skipped = skipped?;
        if matches!(skipped.reason, SkipReason::Wake(_)) || skipped.reached >= until {
            return Ok(skipped);
        }
    }
}

/// The [`PROBE`] probe's value: `{day, discord, threat, silent_hours,
/// turned, fired, last}`.
///
/// # Errors
///
/// Before the clock's first step.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let clock = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .ok_or("the clock has not started")?;
    let now = clock.now();
    let spiral = world.get_resource::<Spiral>();
    let last = spiral.and_then(|spiral| spiral.last).map(|last| {
        Value::from_iter([
            ("day", Value::from(last.day)),
            ("silent_hours", Value::from(last.silent_hours)),
            ("turned", Value::from(last.turned)),
            ("delta", Value::from(last.delta)),
        ])
    });
    let counters = world.get_resource::<Counters>();
    let fired: Value = FIRED
        .into_iter()
        .map(|(name, counter)| (name, counters.map_or(0, |counters| counters.get(counter))))
        .map(|(name, count)| (name, Value::from(count)))
        .collect();
    Ok([
        ("day", Value::from(site::day_at(world, now).unwrap_or(0))),
        ("discord", discord(world).map_or(Value::Null, Value::from)),
        ("threat", Value::from(threat(world))),
        ("silent_hours", Value::from(silent_hours(world))),
        ("turned", Value::from(turned(world))),
        ("fired", fired),
        ("last", last.unwrap_or(Value::Null)),
    ]
    .into_iter()
    .collect())
}
