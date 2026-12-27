//! The sim clock and the calendar (redo 8.9): world time in integer world
//! milliseconds, counted by the fixed steps that ran, and the calendar that
//! reads it as hours, days, seasons and years.

use serde::{Deserialize, Serialize};
use tungsten_core::{DataRef, DataRegistry, MissingAsset, Time, World};

use crate::foundation::curve::{CURVES, Curve};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};
use crate::foundation::spans::MS_PER_HOUR;
use crate::foundation::stats::valid_stat;
use crate::sim::weather::{WEATHER, Weather};

/// [`SimPlugin`](super::SimPlugin)'s first system, which advances the
/// clock, leading the tick phase.
pub const SIM_CLOCK: &str = "sim_clock";

/// The data kind and its entry's shape.
pub(crate) const CALENDAR: &str = "calendar";
/// A calendar's phase of the day, as a shape (8.1's third plan).
const CALENDAR_PHASE: &str = "calendar_phase";
/// The most phases a calendar's day holds.
const MOST_PHASES: usize = 16;
const CALENDAR_START: &str = "calendar_start";
const SEASON: &str = "season";
const CALENDAR_AMBIENT: &str = "calendar_ambient";

/// The name a save holds [`SimClock`] under.
pub(crate) const SIM_CLOCK_SAVE: &str = "sim_clock";

/// A calendar, a `calendar` entry: world seconds a game second, the hours
/// of a day, the world's seed, the start and the seasons of a year. World
/// time 0 is the first hour of the first day of the first season of year 0.
///
/// Data form: `{ "ratio": 60, "hours_per_day": 24, "seed": 7, "start": {
/// "season": 0, "day": 1, "hour": 8 }, "seasons": [{ "name": "thaw",
/// "days": 15, "mean": 11, "swing": 5, "day": "thaw_day", "daylight": [6,
/// 20], "weather": "thaw_weather" }], "ambient": { "day": [1, 1, 1],
/// "night": [0.2, 0.2, 0.35] } }`, every field but `seasons` and a
/// season's `name` and `days` optional. A season's world fields give the
/// world's stats and tags (redo 8.9's weather).
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::Calendar;
///
/// let calendar: Calendar = serde_json::from_str(
///     r#"{ "start": { "season": 0, "day": 2, "hour": 6 }, "seasons": [{ "name": "thaw", "days": 15 }] }"#,
/// ).unwrap();
/// assert_eq!(calendar.ratio(), 60.0);
/// assert_eq!(calendar.start_ms(), (24 + 6) * 3_600_000);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "CalendarDef", into = "CalendarDef")]
pub struct Calendar {
    ratio: f64,
    hours_per_day: u32,
    seed: u64,
    start: CalendarStart,
    seasons: Vec<Season>,
    ambient: Option<CalendarAmbient>,
    phases: Vec<DayPhase>,
}

/// A phase of a calendar's day (8.1's third plan): its name, the hour it
/// begins at and the world cue it plays then, the same every day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DayPhase {
    name: String,
    at: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cue: Option<String>,
}

/// A phase's own checks: its name and an hour finite and at least 0, of
/// `hours` hours when known; the message names the phase's field.
fn check_phase(phase: &DayPhase, hours: Option<u32>) -> Result<(), String> {
    if !valid_stat(&phase.name) {
        return Err(format!(
            "name: `{}` is not a name (`[a-z][a-z0-9_]*`)",
            phase.name
        ));
    }
    if !(phase.at.is_finite()
        && phase.at >= 0.0
        && hours.is_none_or(|hours| f64::from(phase.at) < f64::from(hours)))
    {
        return Err(match hours {
            Some(hours) => format!("at: {} is outside the day's 0 to {hours} hours", phase.at),
            None => format!("at: must be finite and >= 0 (got {})", phase.at),
        });
    }
    if phase.cue.as_deref() == Some("") {
        return Err("cue: an empty ID".to_string());
    }
    Ok(())
}

/// The `calendar_phase` description's round trip: a phase alone, refusing
/// what its calendar's load refuses of it whatever the calendar.
fn round_trip_phase(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let phase: DayPhase = serde_json::from_value(value).map_err(|e| e.to_string())?;
    check_phase(&phase, None)?;
    serde_json::to_value(phase).map_err(|e| e.to_string())
}

/// A phase of the day began (8.1's third plan), the sim's event: sent once
/// a step whose world time passed into a phase's occurrence the clock had
/// not yet seen, after [`SIM_CLOCK`] advances it. A skip sends the phase
/// it lands in, once, at the next step; a load and the clock's start send
/// none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PhaseBegan {
    /// The phase's index in its calendar ([`Calendar::phase_name`]).
    pub phase: usize,
    /// The day its occurrence began on, counted from world time 0.
    pub day: u64,
}

/// The ambient light a calendar writes at its daylight's hours: its day's
/// and its night's colour, linear.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CalendarAmbient {
    pub(crate) day: [f32; 3],
    pub(crate) night: [f32; 3],
}

/// Where a calendar's world time starts: a season's index, a day of it
/// from 1 and an hour of the day.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CalendarStart {
    #[serde(default)]
    season: u32,
    #[serde(default = "first_day")]
    day: u32,
    #[serde(default)]
    hour: f32,
}

fn first_day() -> u32 {
    1
}

/// A season: its name and its days, and the world it gives (redo 8.9).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Season {
    pub(crate) name: String,
    pub(crate) days: u32,
    /// Its outdoor temperature's mean and its swing over the day, which
    /// the `day` curve of the hour scales (redo 8.9).
    #[serde(default)]
    pub(crate) mean: f32,
    #[serde(default)]
    pub(crate) swing: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) day: Option<DataRef<Curve>>,
    /// Its daylight's first and last hours, `[from, to)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) daylight: Option<[f32; 2]>,
    /// The `weather` entry its periods draw from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) weather: Option<String>,
    /// `season.<name>`, the world tag while it runs; built at load.
    #[serde(skip)]
    pub(crate) tag: String,
}

impl Season {
    /// Whether it gives the world anything: a temperature, a day, a
    /// daylight or a weather.
    fn has_world(&self) -> bool {
        self.mean != 0.0
            || self.swing != 0.0
            || self.day.is_some()
            || self.daylight.is_some()
            || self.weather.is_some()
    }

    /// Whether the whole hour `hour` lies in its daylight; `None` without
    /// one.
    pub(crate) fn lit(&self, hour: f64) -> Option<bool> {
        self.daylight
            .map(|[from, to]| f64::from(from) <= hour && hour < f64::from(to))
    }
}

/// A calendar as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CalendarDef {
    #[serde(default = "default_ratio")]
    ratio: f64,
    #[serde(default = "default_hours")]
    hours_per_day: u32,
    #[serde(default)]
    seed: u64,
    #[serde(default = "default_start")]
    start: CalendarStart,
    seasons: Vec<Season>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ambient: Option<CalendarAmbient>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    phases: Vec<DayPhase>,
}

fn default_ratio() -> f64 {
    60.0
}

fn default_hours() -> u32 {
    24
}

fn default_start() -> CalendarStart {
    CalendarStart {
        season: 0,
        day: 1,
        hour: 0.0,
    }
}

/// A season's own checks: its name, its days from 1, a finite mean and
/// swing, its daylight a span of the day (of `hours` hours when known) and
/// no empty weather ID; the message names the season's field.
fn check_season(season: &Season, hours: Option<u32>) -> Result<(), String> {
    if !valid_stat(&season.name) {
        return Err(format!(
            "name: `{}` is not a name (`[a-z][a-z0-9_]*`)",
            season.name
        ));
    }
    if season.days == 0 {
        return Err("days: a season has at least one day".to_string());
    }
    for (field, value) in [("mean", season.mean), ("swing", season.swing)] {
        if !value.is_finite() {
            return Err(format!("{field}: must be finite (got {value})"));
        }
    }
    if let Some([from, to]) = season.daylight
        && !(from.is_finite()
            && to.is_finite()
            && 0.0 <= from
            && from < to
            && hours.is_none_or(|hours| f64::from(to) <= f64::from(hours)))
    {
        return Err(match hours {
            Some(hours) => {
                format!("daylight: [{from}, {to}] is no span of the day's 0 to {hours} hours")
            }
            None => format!("daylight: [{from}, {to}] is no span of a day"),
        });
    }
    if season.weather.as_deref() == Some("") {
        return Err("weather: an empty ID".to_string());
    }
    Ok(())
}

/// The `season` description's round trip: a season alone, refusing what
/// its calendar's load refuses of it whatever the calendar.
fn round_trip_season(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let season: Season = serde_json::from_value(value).map_err(|e| e.to_string())?;
    check_season(&season, None)?;
    serde_json::to_value(season).map_err(|e| e.to_string())
}

/// The `calendar_start` description's round trip: a start alone, refusing
/// what its calendar's load refuses of it whatever the calendar: a day
/// before 1, an hour not finite or below 0.
fn round_trip_start(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let start: CalendarStart = serde_json::from_value(value).map_err(|e| e.to_string())?;
    if start.day == 0 {
        return Err("day: the days count from 1".to_string());
    }
    if !(start.hour.is_finite() && start.hour >= 0.0) {
        return Err(format!(
            "hour: must be finite and >= 0 (got {})",
            start.hour
        ));
    }
    serde_json::to_value(start).map_err(|e| e.to_string())
}

impl TryFrom<CalendarDef> for Calendar {
    type Error = String;

    fn try_from(def: CalendarDef) -> Result<Self, Self::Error> {
        if !(def.ratio.is_finite() && def.ratio > 0.0) {
            return Err(format!(
                "ratio: must be finite and above 0 (got {})",
                def.ratio
            ));
        }
        if def.hours_per_day == 0 {
            return Err("hours_per_day: a day has at least one hour".to_string());
        }
        if def.seasons.is_empty() {
            return Err("seasons: a calendar has at least one season".to_string());
        }
        for (i, season) in def.seasons.iter().enumerate() {
            check_season(season, Some(def.hours_per_day))
                .map_err(|e| format!("seasons.{i}.{e}"))?;
            if def.seasons[..i]
                .iter()
                .any(|other| other.name == season.name)
            {
                return Err(format!("seasons.{i}.name: `{}` comes twice", season.name));
            }
        }
        if let Some(ambient) = def.ambient
            && let Some(bad) = ambient
                .day
                .iter()
                .chain(&ambient.night)
                .find(|value| !(value.is_finite() && **value >= 0.0))
        {
            return Err(format!(
                "ambient: a colour's parts are finite and >= 0 (got {bad})"
            ));
        }
        let start = def.start;
        let Some(season) = def.seasons.get(start.season as usize) else {
            return Err(format!(
                "start.season: {} is past the {} seasons",
                start.season,
                def.seasons.len()
            ));
        };
        if !(1..=season.days).contains(&start.day) {
            return Err(format!(
                "start.day: {} is outside `{}`'s days 1 to {}",
                start.day, season.name, season.days
            ));
        }
        if !(start.hour.is_finite()
            && start.hour >= 0.0
            && f64::from(start.hour) < f64::from(def.hours_per_day))
        {
            return Err(format!(
                "start.hour: {} is outside the day's 0 to {} hours",
                start.hour, def.hours_per_day
            ));
        }
        if def.phases.len() > MOST_PHASES {
            return Err(format!(
                "phases: a day holds at most {MOST_PHASES} phases (got {})",
                def.phases.len()
            ));
        }
        for (i, phase) in def.phases.iter().enumerate() {
            check_phase(phase, Some(def.hours_per_day)).map_err(|e| format!("phases.{i}.{e}"))?;
            if def.phases[..i].iter().any(|other| other.name == phase.name) {
                return Err(format!("phases.{i}.name: `{}` comes twice", phase.name));
            }
            if let Some(before) = i.checked_sub(1).map(|j| &def.phases[j])
                && phase.at <= before.at
            {
                return Err(format!(
                    "phases.{i}.at: {} comes at or before `{}`'s {}; the phases rise through the day",
                    phase.at, before.name, before.at
                ));
            }
        }
        let mut seasons = def.seasons;
        for season in &mut seasons {
            season.tag = format!("season.{}", season.name);
        }
        Ok(Self {
            ratio: def.ratio,
            hours_per_day: def.hours_per_day,
            seed: def.seed,
            start,
            seasons,
            ambient: def.ambient,
            phases: def.phases,
        })
    }
}

impl From<Calendar> for CalendarDef {
    fn from(calendar: Calendar) -> Self {
        Self {
            ratio: calendar.ratio,
            hours_per_day: calendar.hours_per_day,
            seed: calendar.seed,
            start: calendar.start,
            seasons: calendar.seasons,
            ambient: calendar.ambient,
            phases: calendar.phases,
        }
    }
}

impl Default for Calendar {
    /// The calendar a world without a `calendar` entry keeps: 60 world
    /// seconds a game second, 24-hour days, seed 0, starting at the first
    /// hour of day 1 of one season, `year`, of 360 days.
    fn default() -> Self {
        Self {
            ratio: default_ratio(),
            hours_per_day: default_hours(),
            seed: 0,
            start: default_start(),
            seasons: vec![Season {
                name: "year".to_string(),
                days: 360,
                mean: 0.0,
                swing: 0.0,
                day: None,
                daylight: None,
                weather: None,
                tag: "season.year".to_string(),
            }],
            ambient: None,
            phases: Vec::new(),
        }
    }
}

impl Calendar {
    /// World seconds a game second.
    #[must_use]
    pub fn ratio(&self) -> f64 {
        self.ratio
    }

    /// The hours of a day.
    #[must_use]
    pub fn hours_per_day(&self) -> u32 {
        self.hours_per_day
    }

    /// The world's seed, which a clock starting on it takes.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Each season's name and days, in order.
    pub fn seasons(&self) -> impl Iterator<Item = (&str, u32)> {
        self.seasons
            .iter()
            .map(|season| (season.name.as_str(), season.days))
    }

    /// World milliseconds in a day.
    #[must_use]
    pub fn day_ms(&self) -> u64 {
        u64::from(self.hours_per_day) * MS_PER_HOUR as u64
    }

    /// World milliseconds in a year.
    #[must_use]
    pub fn year_ms(&self) -> u64 {
        self.seasons
            .iter()
            .map(|season| u64::from(season.days))
            .sum::<u64>()
            * self.day_ms()
    }

    /// The world time its start names, from world time 0.
    #[must_use]
    pub fn start_ms(&self) -> u64 {
        let before: u64 = self.seasons[..self.start.season as usize]
            .iter()
            .map(|season| u64::from(season.days))
            .sum();
        (before + u64::from(self.start.day) - 1) * self.day_ms()
            + (f64::from(self.start.hour) * MS_PER_HOUR).round() as u64
    }

    /// World time `at` read as a date and a time of day.
    #[must_use]
    pub fn read(&self, at: u64) -> CalendarTime {
        let year_ms = self.year_ms().max(1);
        let day_ms = self.day_ms().max(1);
        let within = at % year_ms;
        let mut day_of_year = within / day_ms;
        let mut season = 0;
        for (i, held) in self.seasons.iter().enumerate() {
            let days = u64::from(held.days);
            if day_of_year < days {
                season = i;
                break;
            }
            day_of_year -= days;
        }
        let of_day = within % day_ms;
        CalendarTime {
            year: at / year_ms,
            season,
            day: day_of_year as u32 + 1,
            hour: of_day as f64 / MS_PER_HOUR,
        }
    }

    /// The name of the season at index `season`.
    #[must_use]
    pub fn season_name(&self, season: usize) -> Option<&str> {
        self.seasons.get(season).map(|season| season.name.as_str())
    }

    /// The season at index `season`, as [`read`](Self::read) names it.
    pub(crate) fn season(&self, season: usize) -> &Season {
        &self.seasons[season.min(self.seasons.len() - 1)]
    }

    /// Each season, in order.
    pub(crate) fn each_season(&self) -> &[Season] {
        &self.seasons
    }

    /// Its ambient light, when it writes one.
    pub(crate) fn ambient(&self) -> Option<&CalendarAmbient> {
        self.ambient.as_ref()
    }

    /// Each phase of its day, by its name and the hour it begins at, in
    /// order (8.1's third plan).
    pub fn phases(&self) -> impl Iterator<Item = (&str, f32)> {
        self.phases
            .iter()
            .map(|phase| (phase.name.as_str(), phase.at))
    }

    /// The name of the phase at index `phase`.
    #[must_use]
    pub fn phase_name(&self, phase: usize) -> Option<&str> {
        self.phases.get(phase).map(|phase| phase.name.as_str())
    }

    /// The phase at world time `at` (8.1's third plan) and the world time
    /// its occurrence began: the last whose hour has passed that day, else
    /// the day's last, begun the day before; `None` for a calendar with no
    /// phases.
    #[must_use]
    pub fn phase_at(&self, at: u64) -> Option<(usize, u64)> {
        let last = self.phases.len().checked_sub(1)?;
        let day_ms = self.day_ms().max(1);
        let day_start = at - at % day_ms;
        let begins = |phase: &DayPhase| (f64::from(phase.at) * MS_PER_HOUR).round() as u64;
        Some(
            match self
                .phases
                .iter()
                .rposition(|phase| begins(phase) <= at % day_ms)
            {
                Some(phase) => (phase, day_start + begins(&self.phases[phase])),
                None => (
                    last,
                    (day_start + begins(&self.phases[last])).saturating_sub(day_ms),
                ),
            },
        )
    }

    /// The world cue of the phase at index `phase`, when it plays one.
    pub(crate) fn phase_cue(&self, phase: usize) -> Option<&str> {
        self.phases.get(phase)?.cue.as_deref()
    }

    /// Whether it gives a world (redo 8.9): more than one season, or a
    /// season's temperature, day, daylight or weather, or an ambient light.
    /// Its holders then take every world hour and weather period as an
    /// event; the default calendar gives none.
    #[must_use]
    pub fn has_world(&self) -> bool {
        self.seasons.len() > 1
            || self.ambient.is_some()
            || self.seasons.iter().any(Season::has_world)
    }
}

/// A world time read by a [`Calendar`]: its year from 0, its season's
/// index, its day of the season from 1 and its hour of the day, fractional.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct CalendarTime {
    /// The year, from 0.
    pub year: u64,
    /// The season's index in the calendar.
    pub season: usize,
    /// The day of the season, from 1.
    pub day: u32,
    /// The hour of the day, in `[0, hours_per_day)`.
    pub hour: f64,
}

impl CalendarTime {
    /// The whole hour of the day.
    #[must_use]
    pub fn whole_hour(&self) -> u32 {
        self.hour as u32
    }

    /// The minute of the hour.
    #[must_use]
    pub fn minute(&self) -> u32 {
        ((self.hour - self.hour.floor()) * 60.0 + 1e-9) as u32
    }
}

/// The sim clock (redo 8.9), a World resource: world time in integer world
/// milliseconds, the world's seed and the counter that seeds holders a save
/// names no ID for. [`SIM_CLOCK`] advances it once a fixed step that runs,
/// by `round(fixed_step × ratio × 1000)`: 1,000 at 1/60 s and the default
/// ratio of 60. It counts steps, never [`Time::elapsed`], so a frame that
/// drops steps drops world time too. Its first step runs at its calendar's
/// start, and every later one a step on.
///
/// It is data: a save holds `{ "now", "started", "seed", "counter" }`; the
/// calendar comes from the World's data again.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::SimClock;
///
/// let clock = SimClock::new();
/// assert_eq!((clock.now(), clock.started()), (0, false));
/// assert_eq!(clock.calendar().day, 1);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "ClockSave", into = "ClockSave")]
pub struct SimClock {
    now: u64,
    started: bool,
    seed: u64,
    counter: u64,
    /// The last step's world milliseconds; not saved.
    step_ms: u64,
    /// The calendar in use, from the World's data; not saved.
    calendar: Calendar,
    /// The weather drawn for each period from the first, a state's index
    /// a byte (redo 8.9), kept so every reader sees one weather.
    weather: Vec<u8>,
    /// Whether the ambient light last written was the day's; not saved.
    pub(crate) lit: Option<bool>,
    /// The world time the phase the clock last saw began (8.1's third
    /// plan); not saved: the start and a restore set it from now.
    phase_seen: Option<u64>,
    /// Each of the last frames that ran a step: its number, the real time
    /// it began at and the steps run before it; not saved.
    frames: std::collections::VecDeque<(u64, f64, u64)>,
    /// The steps run, the last's real time and the step in game seconds;
    /// not saved.
    steps: u64,
    real: f64,
    step_s: f32,
    /// Whether a game set the seed before the first step, which then keeps
    /// it; saved until the start, false from then on.
    reseeded: bool,
}

/// The frames [`SimClock::speed_reached`] reads.
const SPEED_FRAMES: usize = 60;

impl PartialEq for SimClock {
    /// What a save holds.
    fn eq(&self, other: &Self) -> bool {
        (
            self.now,
            self.started,
            self.seed,
            self.counter,
            &self.weather,
        ) == (
            other.now,
            other.started,
            other.seed,
            other.counter,
            &other.weather,
        )
    }
}

/// The clock as a save writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClockSave {
    now: u64,
    #[serde(default)]
    started: bool,
    #[serde(default)]
    seed: u64,
    #[serde(default)]
    counter: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    weather: Vec<u8>,
    /// A seed set before the first step: only a clock not yet started
    /// writes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    reseeded: bool,
}

impl From<SimClock> for ClockSave {
    fn from(clock: SimClock) -> Self {
        Self {
            now: clock.now,
            started: clock.started,
            seed: clock.seed,
            counter: clock.counter,
            weather: clock.weather,
            reseeded: clock.reseeded,
        }
    }
}

impl TryFrom<ClockSave> for SimClock {
    type Error = String;

    fn try_from(save: ClockSave) -> Result<Self, Self::Error> {
        Ok(Self {
            now: save.now,
            started: save.started,
            seed: save.seed,
            counter: save.counter,
            weather: save.weather,
            reseeded: save.reseeded && !save.started,
            ..Self::new()
        })
    }
}

impl Default for SimClock {
    fn default() -> Self {
        Self::new()
    }
}

impl SimClock {
    /// A clock not started, on the default calendar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            now: 0,
            started: false,
            seed: 0,
            counter: 0,
            step_ms: 0,
            calendar: Calendar::default(),
            weather: Vec::new(),
            lit: None,
            phase_seen: None,
            frames: std::collections::VecDeque::new(),
            steps: 0,
            real: 0.0,
            step_s: 0.0,
            reseeded: false,
        }
    }

    /// Sets world time to `at`: a skip's end (redo 8.9).
    pub(crate) fn set_now(&mut self, at: u64) {
        self.now = at;
    }

    /// Plays the World at `speed` times (redo 8.9's §5.5): the game clock's
    /// scale, and room for `ceil(speed × steps a second / 60) + 1` steps a
    /// frame, 60 Hz the reference frame, so a frame at the reference rate
    /// drops no step. A speed not finite and above 0 changes nothing.
    pub fn set_speed(world: &mut World, speed: f32) {
        if !(speed.is_finite() && speed > 0.0) {
            return;
        }
        let Some(time) = world.get_resource_mut::<Time>() else {
            return;
        };
        time.set_scale(speed);
        let rate = 1.0 / f64::from(time.fixed_step());
        let steps = (f64::from(speed) * rate / 60.0).ceil() as u32 + 1;
        time.set_max_steps_per_frame(steps);
    }

    /// The speed the World reached over its last 60 frames that ran a step
    /// (redo 8.9): game seconds the steps ran over real seconds, below the
    /// speed set when frames drop steps; `None` before two such frames.
    #[must_use]
    pub fn speed_reached(&self) -> Option<f32> {
        let &(_, began, before) = self.frames.front()?;
        if self.frames.len() < 2 {
            return None;
        }
        let real = self.real - began;
        (real > 0.0).then(|| ((self.steps - before) as f64 * f64::from(self.step_s) / real) as f32)
    }

    /// The weather drawn for each period so far, a state's index a period
    /// (redo 8.9).
    pub(crate) fn weather(&self) -> &[u8] {
        &self.weather
    }

    /// The kept weather, for the timeline to draw on.
    pub(crate) fn weather_mut(&mut self) -> &mut Vec<u8> {
        &mut self.weather
    }

    /// World time now, in world milliseconds.
    #[must_use]
    pub fn now(&self) -> u64 {
        self.now
    }

    /// Whether its first step has run.
    #[must_use]
    pub fn started(&self) -> bool {
        self.started
    }

    /// The world milliseconds the last step added.
    #[must_use]
    pub fn step_ms(&self) -> u64 {
        self.step_ms
    }

    /// The world's seed: the calendar's at the start, unless reseeded.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Sets the world's seed, as a game reseeds per run: before the first
    /// step too, which then starts on it and not on the calendar's.
    pub fn reseed(&mut self, seed: u64) {
        self.seed = seed;
        self.reseeded = !self.started;
    }

    /// The calendar in use.
    #[must_use]
    pub fn calendar_in_use(&self) -> &Calendar {
        &self.calendar
    }

    /// World time now read by the calendar in use.
    #[must_use]
    pub fn calendar(&self) -> CalendarTime {
        self.calendar.read(self.now)
    }

    /// The next seed for a holder no save names, from the world's seed and
    /// the counter, which it counts on.
    pub(crate) fn next_holder_seed(&mut self) -> u64 {
        let seed = crate::foundation::rng::keyed_draw(self.seed, 0x686f_6c64, self.counter);
        self.counter += 1;
        seed
    }
}

/// The calendar a World runs on: the entry `named` names, else the
/// `calendar` kind's first by ID, else the default.
pub(crate) fn calendar_of<'w>(world: &'w World, named: Option<&str>) -> Option<&'w Calendar> {
    let data = world.get_resource::<DataRegistry>()?;
    match named {
        Some(id) => data.get::<Calendar>(id),
        None => data
            .ids(CALENDAR)
            .next()
            .and_then(|id| data.get::<Calendar>(id)),
    }
}

/// The calendar the World runs on: the one in use once the clock has
/// started, and before its first step the one that step attaches (the
/// data's, the default without one), so a load check, an area's first rows
/// and a use's hours read the days they will run on. `None` without the
/// sim clock.
pub(crate) fn calendar_ahead(world: &World) -> Option<std::borrow::Cow<'_, Calendar>> {
    use std::borrow::Cow;
    let clock = world.get_resource::<SimClock>()?;
    if clock.started {
        return Some(Cow::Borrowed(&clock.calendar));
    }
    let named = world
        .get_resource::<super::SimSettings>()
        .and_then(|settings| settings.calendar.as_deref());
    Some(calendar_of(world, named).map_or_else(|| Cow::Owned(Calendar::default()), Cow::Borrowed))
}

/// A run's clock: the data's calendar, reading its start until its first
/// step runs there, on `seed`, or the calendar's when `None`.
pub(crate) fn run_clock(world: &World, seed: Option<u64>) -> SimClock {
    let named = world
        .get_resource::<super::SimSettings>()
        .and_then(|settings| settings.calendar.as_deref());
    let calendar = calendar_of(world, named).cloned().unwrap_or_default();
    let mut clock = SimClock::new();
    clock.now = calendar.start_ms();
    clock.seed = calendar.seed;
    clock.calendar = calendar;
    if let Some(seed) = seed {
        clock.reseed(seed);
    }
    clock
}

/// [`SIM_CLOCK`]: starts the clock at its calendar's start on its first
/// step, then adds each later step's world milliseconds; a frame stopped
/// (paused, held, editing) adds nothing.
pub(crate) fn sim_clock(world: &mut World) {
    let Some(time) = world.get_resource::<Time>() else {
        return;
    };
    if time.delta() <= 0.0 || !world.has_resource::<SimClock>() {
        return;
    }
    let fixed = f64::from(time.fixed_step());
    let named = world
        .get_resource::<super::SimSettings>()
        .and_then(|settings| settings.calendar.clone());
    let fresh = match calendar_of(world, named.as_deref()) {
        Some(calendar) if *calendar != world.resource::<SimClock>().calendar => {
            Some(calendar.clone())
        }
        None if world.resource::<SimClock>().calendar != Calendar::default() => {
            Some(Calendar::default())
        }
        _ => None,
    };
    let clock = world.resource_mut::<SimClock>();
    if let Some(calendar) = fresh {
        clock.calendar = calendar;
    }
    clock.step_ms = (fixed * clock.calendar.ratio * 1000.0).round() as u64;
    // A frame's first step samples the real time it began at (redo 8.9).
    let (frame, real, real_delta) = {
        let time = world.resource::<Time>();
        (
            time.frame(),
            time.real_elapsed(),
            f64::from(time.real_delta()),
        )
    };
    let clock = world.resource_mut::<SimClock>();
    if clock.frames.back().is_none_or(|&(last, ..)| last != frame) {
        clock
            .frames
            .push_back((frame, real - real_delta, clock.steps));
        while clock.frames.len() > SPEED_FRAMES + 1 {
            clock.frames.pop_front();
        }
    }
    clock.steps += 1;
    clock.real = real;
    clock.step_s = fixed as f32;
    let began = if clock.started {
        clock.now = clock.now.saturating_add(clock.step_ms);
        true
    } else {
        clock.now = clock.calendar.start_ms();
        if !clock.reseeded {
            clock.seed = clock.calendar.seed;
        }
        clock.reseeded = false;
        clock.started = true;
        clock.phase_seen = clock.calendar.phase_at(clock.now).map(|(_, at)| at);
        false
    };
    // The world tier: its weather drawn to now, its ambient light written.
    crate::sim::weather::world_tier(world);
    if began {
        phase_tick(world);
    }
}

/// A phase whose occurrence the clock has not seen begins: [`PhaseBegan`]
/// sent and its world cue played at the cue listener's point (8.1's third
/// plan). Occurrences, not indices, are compared, so a one-phase day sends
/// its phase each day and a whole day's skip its landing phase.
fn phase_tick(world: &mut World) {
    let clock = world.resource_mut::<SimClock>();
    let Some((phase, at)) = clock.calendar.phase_at(clock.now) else {
        return;
    };
    if clock.phase_seen == Some(at) {
        return;
    }
    clock.phase_seen = Some(at);
    let day = at / clock.calendar.day_ms().max(1);
    let cue = clock.calendar.phase_cue(phase).map(str::to_owned);
    if let Some(queue) = world.get_resource_mut::<tungsten_core::EventQueue<PhaseBegan>>() {
        queue.send(PhaseBegan { phase, day });
    }
    if let Some(cue) = cue {
        let point = world
            .get_resource::<crate::CueListener>()
            .map_or(glam::Vec2::ZERO, crate::CueListener::position);
        crate::WorldCue::new(cue, point).play(world);
    }
}

/// The sim's script probes and actions (redo 8.9).
const SIM_TIME: &str = "sim_time";
const SIM_VALUE: &str = "sim_value";
const EXPLAIN_RATE: &str = "explain_rate";
const EXPLAIN_SKIP: &str = "explain_skip";
const SIM_SKIP: &str = "sim_skip";
const SIM_SPEED: &str = "sim_speed";

/// The holder a script names: `"entity"` its slot, as the core's probes
/// print it, or a tag, the first entity holding it.
fn entity_arg(world: &World, args: &serde_json::Value) -> Result<tungsten_core::Entity, String> {
    let named = &args["entity"];
    if let Some(slot) = named.as_u64() {
        return world
            .query::<(tungsten_core::Entity, &crate::foundation::spans::SimState)>()
            .map(|(entity, _)| entity)
            .find(|entity| u64::from(entity.id()) == slot)
            .ok_or_else(|| format!("no sim holder in slot {slot}"));
    }
    if let Some(tag) = named.as_str() {
        return world
            .query::<(tungsten_core::Entity, &crate::foundation::tags::Tags)>()
            .filter(|(_, tags)| tags.has(tag))
            .map(|(entity, _)| entity)
            .min_by_key(|entity| entity.id())
            .ok_or_else(|| format!("no entity holds `{tag}`"));
    }
    Err("`entity`: a slot number or a tag".to_owned())
}

/// Registers the sim's probes (`sim_time`, `sim_value`, `explain_rate`,
/// `explain_skip`) and actions (`sim_skip`, `sim_speed`), once.
pub(crate) fn register_hooks(world: &mut World) {
    use serde_json::{Value, json};
    use tungsten_core::script::ScriptHooks;
    let has = |world: &World, name: &str| {
        world
            .get_resource::<ScriptHooks>()
            .is_some_and(|hooks| hooks.has_probe(name) || hooks.has_action(name))
    };
    if !has(world, SIM_TIME) {
        world.add_script_probe(
            SIM_TIME,
            "World time: `{now, year, season, day, hour, speed, phase}`, `now` in world milliseconds, `speed` the speed reached, `phase` the day's phase or null; null before the clock starts.",
            |world, _| {
                let Some(clock) = world.get_resource::<SimClock>().filter(|clock| clock.started) else {
                    return Ok(Value::Null);
                };
                let at = clock.calendar();
                Ok(json!({
                    "now": clock.now,
                    "year": at.year,
                    "season": clock.calendar.season_name(at.season),
                    "day": at.day,
                    "hour": at.hour,
                    "speed": clock.speed_reached(),
                    "phase": clock
                        .calendar
                        .phase_at(clock.now)
                        .and_then(|(phase, _)| clock.calendar.phase_name(phase)),
                }))
            },
        );
    }
    if !has(world, SIM_VALUE) {
        world.add_script_probe(
            SIM_VALUE,
            "A holder's simulated stat now: `{\"entity\": slot or tag, \"stat\": name}`, null when it does not simulate it.",
            |world, args| {
                let entity = entity_arg(world, args)?;
                let stat = args["stat"].as_str().ok_or("`stat`: a stat's name")?;
                let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
                Ok(world
                    .get::<crate::foundation::spans::SimState>(entity)
                    .and_then(|state| state.value(stat, now))
                    .map_or(Value::Null, |value| json!(value)))
            },
        );
    }
    if !has(world, EXPLAIN_RATE) {
        world.add_script_probe(
            EXPLAIN_RATE,
            "Why a holder's dynamic stat moves: `{\"entity\": slot or tag, \"stat\": name}`, the record's text; null when it does not simulate it.",
            |world, args| {
                let entity = entity_arg(world, args)?;
                let stat = args["stat"].as_str().ok_or("`stat`: a stat's name")?;
                Ok(crate::sim::explain::explain_rate(world, entity, stat)
                    .map_or(Value::Null, |record| json!(record.to_string())))
            },
        );
    }
    if !has(world, EXPLAIN_SKIP) {
        world.add_script_probe(
            EXPLAIN_SKIP,
            "Why the last skip ended where it did, the record's text; null without `KitExplain` or a skip.",
            |world, _| {
                Ok(crate::sim::explain::explain_skip(world)
                    .map_or(Value::Null, |record| json!(record.to_string())))
            },
        );
    }
    if !has(world, SIM_SKIP) {
        world.add_script_action(
            SIM_SKIP,
            "Skips world time: `{\"until\": world ms, \"watch\": [slots or tags]}`; fails as the skip refuses.",
            |world, args| {
                let until = args["until"].as_u64().ok_or("`until`: world milliseconds")?;
                let mut watch = Vec::new();
                if let Some(list) = args["watch"].as_array() {
                    for named in list {
                        watch.push(entity_arg(world, &json!({ "entity": named }))?);
                    }
                }
                crate::sim::skip::skip(world, until, &watch)
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            },
        );
    }
    if !has(world, SIM_SPEED) {
        world.add_script_action(
            SIM_SPEED,
            "Plays at `{\"speed\": k}` times: the clock's scale and its steps a frame.",
            |world, args| {
                let speed = args["speed"].as_f64().ok_or("`speed`: a number")? as f32;
                if !(speed.is_finite() && speed > 0.0) {
                    return Err("`speed`: finite and above 0".to_owned());
                }
                SimClock::set_speed(world, speed);
                Ok(())
            },
        );
    }
}

/// A restore's work for the clock (redo 8.9): the calendar in use from the
/// World's data again, which no save holds, so a reader before the next
/// step reads the world the save left; the ambient light is written again
/// at that step.
pub(crate) fn reattach_calendar(world: &mut World) {
    let named = world
        .get_resource::<super::SimSettings>()
        .and_then(|settings| settings.calendar.clone());
    let calendar = calendar_of(world, named.as_deref())
        .cloned()
        .unwrap_or_default();
    if let Some(clock) = world.get_resource_mut::<SimClock>() {
        clock.calendar = calendar;
        clock.lit = None;
        // A load sends no phase: the one at its time is seen.
        clock.phase_seen = clock.calendar.phase_at(clock.now).map(|(_, at)| at);
    }
}

/// A calendar's load check: each season's `day` curve and `weather` entry
/// there, every season's weather of one period, each phase's world cue
/// there.
fn check_calendar(calendar: &Calendar, world: &World) -> Result<(), MissingAsset> {
    for (i, phase) in calendar.phases.iter().enumerate() {
        if let Some(cue) = &phase.cue
            && !world.get_resource::<DataRegistry>().is_some_and(|data| {
                data.get::<crate::react::world_cues::WorldCueActions>(cue)
                    .is_some()
            })
        {
            return Err(MissingAsset::new(
                format!("phases.{i}.cue"),
                crate::react::world_cues::WORLD_CUES,
                cue.as_str(),
            ));
        }
    }
    let mut period: Option<(usize, f32)> = None;
    for (i, season) in calendar.seasons.iter().enumerate() {
        if let Some(day) = &season.day {
            day.check(world, &format!("seasons.{i}.day"))?;
        }
        let Some(id) = &season.weather else {
            continue;
        };
        let field = format!("seasons.{i}.weather");
        let Some(weather) = world
            .get_resource::<DataRegistry>()
            .and_then(|data| data.get::<Weather>(id))
        else {
            return Err(MissingAsset::new(field, WEATHER, id.as_str()));
        };
        match period {
            Some((first, hours)) if hours != weather.period() => {
                return Err(MissingAsset::new(
                    field,
                    "weather of the period every season's shares",
                    format!("{id} ({} h, season {first}'s {hours} h)", weather.period()),
                ));
            }
            Some(_) => {}
            None => period = Some((i, weather.period())),
        }
    }
    Ok(())
}

/// Registers the `calendar` kind and describes it.
pub(crate) fn register_calendar(world: &mut World) {
    world.register_data_kind_with_assets::<Calendar>(CALENDAR, check_calendar);
    describe_kind(
        world,
        CALENDAR,
        "A `calendar` entry: the world's time a game second, its days, seasons, start and seed (redo 8.9).",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            CALENDAR,
            "A calendar: world seconds a game second, the hours of a day, the seed, the start and the seasons of a year.",
        )
        .field(
            FieldDescription::new(
                "ratio",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "world seconds a game second; 60 makes a world hour a real minute at 1x",
            )
            .default("60"),
        )
        .field(
            FieldDescription::new(
                "hours_per_day",
                FieldType::U32 {
                    min: Some(1),
                    max: None,
                },
                "the hours of a day",
            )
            .default("24"),
        )
        .field(
            FieldDescription::new(
                "seed",
                FieldType::I64 {
                    min: Some(0),
                    max: Some(i64::MAX),
                },
                "the world's seed, which keyed draws such as the weather's read",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "start",
                FieldType::Shape(CALENDAR_START),
                "where world time starts",
            )
            .default(r#"{ "season": 0, "day": 1, "hour": 0 }"#),
        )
        .field(FieldDescription::new(
            "seasons",
            FieldType::List(Box::new(FieldType::Shape(SEASON))),
            "the seasons of a year, in order, at least one; their weathers share one period",
        ))
        .field(
            FieldDescription::new(
                "ambient",
                FieldType::Shape(CALENDAR_AMBIENT),
                "the ambient light it writes at each world hour, by the season's daylight",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "phases",
                FieldType::List(Box::new(FieldType::Shape(CALENDAR_PHASE))),
                "1 to 16 phases of the day, the same every day, their hours rising: each begins a `PhaseBegan` event and its world cue at the cue listener (8.1's third plan); none when left out",
            )
            .default("null"),
        )
        .sample(r#"{ "seasons": [{ "name": "thaw", "days": 15 }] }"#)
        .roundtrip(round_trip::<Calendar>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            CALENDAR_PHASE,
            "A phase of a calendar's day: its name, the hour it begins at and the world cue it plays then.",
        )
        .field(FieldDescription::new(
            "name",
            FieldType::Text,
            "`[a-z][a-z0-9_]*`, once a calendar",
        ))
        .field(FieldDescription::new(
            "at",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            "the hour it begins, under the calendar's `hours_per_day`, after the phase before it",
        ))
        .field(
            FieldDescription::new(
                "cue",
                FieldType::Data(crate::react::world_cues::WORLD_CUES),
                "a `world_cues` entry played at the cue listener as it begins; the load checks it",
            )
            .default("null"),
        )
        .sample(r#"{ "name": "night", "at": 20 }"#)
        .roundtrip(round_trip_phase),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            CALENDAR_AMBIENT,
            "The ambient light a calendar writes: its day's colour inside a season's daylight, its night's outside (redo 8.9).",
        )
        .field(FieldDescription::new(
            "day",
            FieldType::Object("[r, g, b], linear, each >= 0"),
            "the colour inside daylight hours",
        ))
        .field(FieldDescription::new(
            "night",
            FieldType::Object("[r, g, b], linear, each >= 0"),
            "the colour outside them",
        ))
        .sample(r#"{ "day": [1, 1, 1], "night": [0.2, 0.2, 0.35] }"#)
        .roundtrip(round_trip::<CalendarAmbient>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            CALENDAR_START,
            "Where a calendar's world time starts: a season, a day of it and an hour.",
        )
        .field(
            FieldDescription::new(
                "season",
                FieldType::U32 {
                    min: None,
                    max: None,
                },
                "the season's index",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "day",
                FieldType::U32 {
                    min: Some(1),
                    max: None,
                },
                "the day of the season, from 1",
            )
            .default("1"),
        )
        .field(
            FieldDescription::new(
                "hour",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "the hour of the day, below `hours_per_day`",
            )
            .default("0"),
        )
        .sample("{}")
        .roundtrip(round_trip_start),
    );
    describe_shape(
        world,
        ComponentDescription::new(SEASON, "A season of a calendar's year: its name and days.")
            .field(FieldDescription::new(
                "name",
                FieldType::Text,
                "`[a-z][a-z0-9_]*`, the world tag `season.<name>` while it runs",
            ))
            .field(FieldDescription::new(
                "days",
                FieldType::U32 {
                    min: Some(1),
                    max: None,
                },
                "its days",
            ))
            .field(
                FieldDescription::new(
                    "mean",
                    FieldType::F32 {
                        min: Bound::Open,
                        max: Bound::Open,
                    },
                    "its outdoor temperature's mean, the world stat `temperature`'s base",
                )
                .default("0"),
            )
            .field(
                FieldDescription::new(
                    "swing",
                    FieldType::F32 {
                        min: Bound::Open,
                        max: Bound::Open,
                    },
                    "what the `day` curve's value at the whole hour scales onto the mean",
                )
                .default("0"),
            )
            .field(
                FieldDescription::new(
                    "day",
                    FieldType::Data(CURVES),
                    "a curve over the hour of the day; the load checks it",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "daylight",
                    FieldType::Vec2,
                    "its daylight's first and last hours, `[from, to)`: the world stat `light` 1 inside, 0 outside, and the world tags `time.day` and `time.night`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "weather",
                    FieldType::Data(WEATHER),
                    "the `weather` entry its periods draw from: the world tag `weather.<state>` and the state's lines on the world stats",
                )
                .default("null"),
            )
            .sample(r#"{ "name": "thaw", "days": 15 }"#)
            .roundtrip(round_trip_season),
    );
}

#[cfg(test)]
#[path = "../tests/sim_clock.rs"]
mod tests;
