//! The sim clock and the calendar (redo 8.9): world time in integer world
//! milliseconds, counted by the fixed steps that ran, and the calendar that
//! reads it as hours, days, seasons and years.

use serde::{Deserialize, Serialize};
use tungsten_core::{DataRegistry, Time, World};

use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};
use crate::foundation::spans::MS_PER_HOUR;
use crate::foundation::stats::valid_stat;

/// [`SimPlugin`](super::SimPlugin)'s first system, which advances the
/// clock, leading the tick phase.
pub const SIM_CLOCK: &str = "sim_clock";

/// The data kind and its entry's shape.
pub(crate) const CALENDAR: &str = "calendar";
const CALENDAR_START: &str = "calendar_start";
const SEASON: &str = "season";

/// The name a save holds [`SimClock`] under.
pub(crate) const SIM_CLOCK_SAVE: &str = "sim_clock";

/// A calendar, a `calendar` entry: world seconds a game second, the hours
/// of a day, the world's seed, the start and the seasons of a year. World
/// time 0 is the first hour of the first day of the first season of year 0.
///
/// Data form: `{ "ratio": 60, "hours_per_day": 24, "seed": 7, "start": {
/// "season": 0, "day": 1, "hour": 8 }, "seasons": [{ "name": "thaw",
/// "days": 15 }] }`, every field but `seasons` optional.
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

/// A season: its name and its days.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Season {
    name: String,
    days: u32,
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
        Ok(Self {
            ratio: def.ratio,
            hours_per_day: def.hours_per_day,
            seed: def.seed,
            start,
            seasons: def.seasons,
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
            }],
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
}

impl PartialEq for SimClock {
    /// What a save holds.
    fn eq(&self, other: &Self) -> bool {
        (self.now, self.started, self.seed, self.counter)
            == (other.now, other.started, other.seed, other.counter)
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
}

impl From<SimClock> for ClockSave {
    fn from(clock: SimClock) -> Self {
        Self {
            now: clock.now,
            started: clock.started,
            seed: clock.seed,
            counter: clock.counter,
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
        }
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
}

/// Registers the `calendar` kind and describes it.
pub(crate) fn register_calendar(world: &mut World) {
    world.register_data_kind::<Calendar>(CALENDAR);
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
            "the seasons of a year, in order, at least one",
        ))
        .sample(r#"{ "seasons": [{ "name": "thaw", "days": 15 }] }"#)
        .roundtrip(round_trip::<Calendar>),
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
            .sample(r#"{ "name": "thaw", "days": 15 }"#)
            .roundtrip(round_trip::<Season>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_clock.rs"]
mod tests;
