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
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) mean: f32,
    #[serde(default, skip_serializing_if = "is_zero")]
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

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(value: &f32) -> bool {
    *value == 0.0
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
            if !valid_stat(&season.name) {
                return Err(format!(
                    "seasons.{i}.name: `{}` is not a name (`[a-z][a-z0-9_]*`)",
                    season.name
                ));
            }
            if season.days == 0 {
                return Err(format!("seasons.{i}.days: a season has at least one day"));
            }
            if def.seasons[..i]
                .iter()
                .any(|other| other.name == season.name)
            {
                return Err(format!("seasons.{i}.name: `{}` comes twice", season.name));
            }
            for (field, value) in [("mean", season.mean), ("swing", season.swing)] {
                if !value.is_finite() {
                    return Err(format!("seasons.{i}.{field}: must be finite (got {value})"));
                }
            }
            if let Some([from, to]) = season.daylight
                && !(from.is_finite()
                    && to.is_finite()
                    && 0.0 <= from
                    && from < to
                    && f64::from(to) <= f64::from(def.hours_per_day))
            {
                return Err(format!(
                    "seasons.{i}.daylight: [{from}, {to}] is no span of the day's 0 to {} hours",
                    def.hours_per_day
                ));
            }
            if season.weather.as_deref() == Some("") {
                return Err(format!("seasons.{i}.weather: an empty ID"));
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
}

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
}

impl From<SimClock> for ClockSave {
    fn from(clock: SimClock) -> Self {
        Self {
            now: clock.now,
            started: clock.started,
            seed: clock.seed,
            counter: clock.counter,
            weather: clock.weather,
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
        }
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

    /// Sets the world's seed, as a game reseeds per run.
    pub fn reseed(&mut self, seed: u64) {
        self.seed = seed;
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

/// [`SIM_CLOCK`]: starts the clock at its calendar's start on its first
/// step, then adds each later step's world milliseconds; a frame stopped
/// (paused, held, editing) adds nothing.
pub(crate) fn sim_clock(world: &mut World) {
    let Some(time) = world.get_resource::<Time>() else {
        return;
    };
    if time.delta() <= 0.0 {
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
    if clock.started {
        clock.now = clock.now.saturating_add(clock.step_ms);
    } else {
        clock.now = clock.calendar.start_ms();
        clock.seed = clock.calendar.seed;
        clock.started = true;
    }
    // The world tier: its weather drawn to now, its ambient light written.
    crate::sim::weather::world_tier(world);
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
    }
}

/// A calendar's load check: each season's `day` curve and `weather` entry
/// there, every season's weather of one period.
fn check_calendar(calendar: &Calendar, world: &World) -> Result<(), MissingAsset> {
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
                    max: None,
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
        .sample(r#"{ "seasons": [{ "name": "thaw", "days": 15 }] }"#)
        .roundtrip(round_trip::<Calendar>),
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
        .roundtrip(round_trip::<CalendarStart>),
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
            .roundtrip(round_trip::<Season>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_clock.rs"]
mod tests;
