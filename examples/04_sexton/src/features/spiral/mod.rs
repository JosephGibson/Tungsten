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
//! dawn; a skip that runs past a dawn lands that dawn's at the skip's
//! end, with the silent hours up to there.

pub mod components;

use tungsten::Plugin;
use tungsten::core::save::Value;
use tungsten::core::{Entity, Schedule, World, system};
use tungsten::kit::sim::{BandCrossed, SIM_PASS, SimClock, SimState, Space, add_delta};
use tungsten::kit::{Flags, Phase, Tags, TileStatuses, ensure_phases};

pub use components::{Reckoning, Spiral};

use crate::features::{annals, blight, parish, site, stages};

/// The tag the district's space carries, and its stat.
pub const DISTRICT: &str = "district";
pub const DISCORD: &str = "discord";

/// A body's stat, on the Sexton and each townsperson.
pub const CORRUPTION: &str = "corruption";

/// The engine's count of its silent hours since the last dawn reckoned.
pub const SILENCE: &str = "silence";

/// The tag a turned body carries.
pub const TURNED: &str = "team.turned";

/// The game flag the edict on the forbidden power stands by.
pub const EDICT: &str = "edict.pit";

/// The name a save holds [`Spiral`] under.
pub const SAVED: &str = "spiral";

/// The script probe that reads the district.
pub const PROBE: &str = "spiral";

/// [`reckon`]'s name in the schedule.
pub const RECKON: &str = "spiral_reckon";

/// Registers [`Spiral`] as a saved resource, [`BandCrossed`] as an event
/// the game hears, and adds [`reckon`] to the tick phase after the sim's
/// pass, and the [`PROBE`] probe.
pub struct SpiralPlugin;

impl Plugin for SpiralPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_saved_resource::<Spiral>(SAVED);
        world.register_event::<BandCrossed>();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick.join(system(RECKON, reckon)).after(SIM_PASS),
        );
        world.add_script_probe(
            PROBE,
            "The district: `{day, discord, threat, silent_hours, turned, edict, last}`, the run's day, the district's discord now and the site's threat it gives, the engine's silent hours since the last dawn, the turned, whether the edict on the forbidden power stands, and the last dawn's reckoning as `{day, silent_hours, turned, delta}` (null before one).",
            probe,
        );
    }
}

/// Starts a run's spiral, in [`parish::begin_run`]: no tile carries a
/// status of the last run's, the reckoning starts from nothing, the
/// annals are empty, no stage is answered and the blight is unpainted. A
/// continue's restore then puts the save's over each saved one.
pub fn begin_run(world: &mut World) {
    world.insert_resource(TileStatuses::default());
    world.insert_resource(Spiral::default());
    annals::begin_run(world);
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

/// How many turned bodies stand in the World.
#[must_use]
pub fn turned(world: &World) -> u32 {
    let turned = world.query::<&Tags>().filter(|tags| tags.has(TURNED));
    turned.count() as u32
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

/// `spiral_reckon`, each step after the sim's pass: closes every dawn
/// from the last reckoned up to now. Each takes the engine's silent
/// hours as they stand, back to none, and adds them and the turned by the
/// parish's rule to the district, kept as the last [`Reckoning`] with
/// what the district took. A run's first step only marks the dawn its
/// days count from.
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
        reckoned = dawn;
    }
    spiral.reckoned = Some(reckoned);
    world.insert_resource(spiral);
}

/// The [`PROBE`] probe's value: `{day, discord, threat, silent_hours,
/// turned, edict, last}`.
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
    let edict = world
        .get_resource::<Flags>()
        .is_some_and(|flags| flags.has(EDICT));
    Ok([
        ("day", Value::from(site::day_at(world, now).unwrap_or(0))),
        ("discord", discord(world).map_or(Value::Null, Value::from)),
        ("threat", Value::from(threat(world))),
        ("silent_hours", Value::from(silent_hours(world))),
        ("turned", Value::from(turned(world))),
        ("edict", Value::from(edict)),
        ("last", last.unwrap_or(Value::Null)),
    ]
    .into_iter()
    .collect())
}
