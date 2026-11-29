//! The world (redo 8.9): a seeded weather timeline over the calendar's
//! seasons, the world stats the hour and the period's weather give, the
//! world tags every sim read takes and the ambient light. Each is a step
//! function of world time, read at any time the kept history reaches, so a
//! holder's event reads the world as it stood then.

use std::collections::BTreeMap;

use glam::Vec3;
use serde::{Deserialize, Serialize};
use tungsten_core::{AmbientLight, DataRegistry, World};

use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};
use crate::foundation::lines::{Sums, TagSet};
use crate::foundation::rng::keyed_unit;
use crate::foundation::spans::MS_PER_HOUR;
use crate::foundation::stats::{Modifier, valid_stat, value_f64};
use crate::sim::clock::{Calendar, SimClock};

/// The data kind and its states' shape.
pub(crate) const WEATHER: &str = "weather";
const WEATHER_STATE: &str = "weather_state";

/// The keys of a period's state draw and its wind's.
const WEATHER_KEY: u64 = 0x7765_6174_6865_7200;
const WIND_KEY: u64 = 0x7769_6e64;

/// A period with no weather: its season names none.
const NO_WEATHER: u8 = u8::MAX;

/// The most states a weather holds: a state is a byte of the history.
const MOST_STATES: usize = 254;

/// The world stats the world gives whatever its weather: the outdoor
/// temperature, the rain, the wind and the daylight. A weather line may
/// name any other.
pub(crate) const WORLD_STATS: [&str; 4] = ["temperature", "rain", "wind", "light"];

/// The world tags of the hour's part.
const DAY: &str = "time.day";
const NIGHT: &str = "time.night";

/// A weather, a `weather` entry (redo 8.9): a period in world hours, the
/// state of its first period, and its states by name, each with lines on
/// the world stats, a wind and the weights of the state after it.
///
/// Data form: `{ "period": 6, "start": "clear", "states": { "clear": {
/// "wind": 3, "next": { "clear": 6, "rain": 1 } }, "rain": { "lines": [{
/// "stat": "rain", "modifier": { "add": 0.8 } }], "wind": [4, 9], "next": {
/// "rain": 3, "clear": 2 } } } }`.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::Weather;
///
/// let weather: Weather = serde_json::from_str(
///     r#"{ "period": 6, "start": "clear", "states": { "clear": { "next": { "rain": 1 } }, "rain": {} } }"#,
/// ).unwrap();
/// assert_eq!(weather.period(), 6.0);
/// assert_eq!(weather.states().collect::<Vec<_>>(), ["clear", "rain"]);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WeatherDef", into = "WeatherDef")]
pub struct Weather {
    period: f32,
    start: u8,
    /// By name.
    states: Vec<WeatherState>,
}

/// One state of a weather.
#[derive(Debug, Clone, PartialEq)]
struct WeatherState {
    name: String,
    /// `weather.<name>`, the world tag while it holds.
    tag: String,
    lines: Vec<(String, Modifier)>,
    wind: Wind,
    /// The state after it by index, and its weight; empty, it holds.
    next: Vec<(u8, f32)>,
}

/// A state's wind: a speed, or one drawn per period from a range.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Wind {
    Speed(f32),
    Range(f32, f32),
}

/// A weather as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WeatherDef {
    period: f32,
    start: String,
    states: BTreeMap<String, WeatherStateDef>,
}

/// A state as data writes it.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WeatherStateDef {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lines: Vec<WorldLineDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wind: Option<WindDef>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    next: BTreeMap<String, f32>,
}

/// A weather line: a world stat and its modifier.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorldLineDef {
    stat: String,
    modifier: Modifier,
}

/// A wind as data writes it: a speed, or `[min, max]`.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(untagged)]
enum WindDef {
    Speed(f32),
    Range([f32; 2]),
}

impl TryFrom<WeatherDef> for Weather {
    type Error = String;

    fn try_from(def: WeatherDef) -> Result<Self, Self::Error> {
        if !(def.period.is_finite() && def.period > 0.0) {
            return Err(format!(
                "period: world hours, finite and above 0 (got {})",
                def.period
            ));
        }
        if def.states.is_empty() || def.states.len() > MOST_STATES {
            return Err(format!(
                "states: a weather holds 1 to {MOST_STATES} states (got {})",
                def.states.len()
            ));
        }
        let names: Vec<&String> = def.states.keys().collect();
        let index = |name: &str| names.iter().position(|held| *held == name);
        let Some(start) = index(&def.start) else {
            return Err(format!("start: `{}` is none of its states", def.start));
        };
        let mut states = Vec::with_capacity(def.states.len());
        for (name, state) in &def.states {
            if !valid_stat(name) {
                return Err(format!(
                    "states: `{name}` is not a state name (`[a-z][a-z0-9_]*`), the tag `weather.<name>`'s"
                ));
            }
            let mut lines = Vec::with_capacity(state.lines.len());
            for (i, line) in state.lines.iter().enumerate() {
                if !valid_stat(&line.stat) {
                    return Err(format!(
                        "states.{name}.lines.{i}.stat: `{}` is not a stat name",
                        line.stat
                    ));
                }
                if !line.modifier.is_finite() {
                    return Err(format!("states.{name}.lines.{i}.modifier: must be finite"));
                }
                lines.push((line.stat.clone(), line.modifier));
            }
            let wind = match state.wind {
                None => Wind::Speed(0.0),
                Some(WindDef::Speed(speed)) if speed.is_finite() && speed >= 0.0 => {
                    Wind::Speed(speed)
                }
                Some(WindDef::Range([min, max]))
                    if min.is_finite() && max.is_finite() && 0.0 <= min && min <= max =>
                {
                    Wind::Range(min, max)
                }
                Some(_) => {
                    return Err(format!(
                        "states.{name}.wind: a speed >= 0, or [min, max] with 0 <= min <= max"
                    ));
                }
            };
            let mut next = Vec::with_capacity(state.next.len());
            for (after, &weight) in &state.next {
                let Some(at) = index(after) else {
                    return Err(format!(
                        "states.{name}.next: `{after}` is none of its states"
                    ));
                };
                if !(weight.is_finite() && weight >= 0.0) {
                    return Err(format!(
                        "states.{name}.next.{after}: a weight finite and >= 0 (got {weight})"
                    ));
                }
                next.push((at as u8, weight));
            }
            if !next.is_empty() && next.iter().all(|&(_, weight)| weight == 0.0) {
                return Err(format!("states.{name}.next: its weights sum above 0"));
            }
            states.push(WeatherState {
                name: name.clone(),
                tag: format!("weather.{name}"),
                lines,
                wind,
                next,
            });
        }
        Ok(Self {
            period: def.period,
            start: start as u8,
            states,
        })
    }
}

impl From<Weather> for WeatherDef {
    fn from(weather: Weather) -> Self {
        let names: Vec<String> = weather
            .states
            .iter()
            .map(|state| state.name.clone())
            .collect();
        Self {
            period: weather.period,
            start: names[usize::from(weather.start)].clone(),
            states: weather
                .states
                .into_iter()
                .map(|state| {
                    let def = WeatherStateDef {
                        lines: state
                            .lines
                            .into_iter()
                            .map(|(stat, modifier)| WorldLineDef { stat, modifier })
                            .collect(),
                        wind: match state.wind {
                            Wind::Speed(0.0) => None,
                            Wind::Speed(speed) => Some(WindDef::Speed(speed)),
                            Wind::Range(min, max) => Some(WindDef::Range([min, max])),
                        },
                        next: state
                            .next
                            .into_iter()
                            .map(|(at, weight)| (names[usize::from(at)].clone(), weight))
                            .collect(),
                    };
                    (state.name, def)
                })
                .collect(),
        }
    }
}

impl Weather {
    /// Its period, in world hours.
    #[must_use]
    pub fn period(&self) -> f32 {
        self.period
    }

    /// Its states' names, by name.
    pub fn states(&self) -> impl Iterator<Item = &str> {
        self.states.iter().map(|state| state.name.as_str())
    }

    /// Its period, in world milliseconds.
    fn period_ms(&self) -> u64 {
        ((f64::from(self.period) * MS_PER_HOUR).round() as u64).max(1)
    }
}

/// The weather the season at world time `t` draws from, by its ID.
fn weather_at<'w>(
    data: &'w DataRegistry,
    calendar: &'w Calendar,
    t: u64,
) -> Option<(&'w str, &'w Weather)> {
    let season = calendar.season(calendar.read(t).season);
    let id = season.weather.as_deref()?;
    data.get::<Weather>(id).map(|weather| (id, weather))
}

/// The world's weather period in world milliseconds: its seasons'
/// weathers share one, which the load checks.
fn world_period(data: &DataRegistry, calendar: &Calendar) -> Option<u64> {
    calendar
        .each_season()
        .iter()
        .filter_map(|season| season.weather.as_deref())
        .find_map(|id| data.get::<Weather>(id))
        .map(Weather::period_ms)
}

/// A pick by `weights` at the draw `unit`, in `[0, 1)`.
fn pick(unit: f64, weights: &[(u8, f32)]) -> u8 {
    let total: f64 = weights.iter().map(|&(_, weight)| f64::from(weight)).sum();
    let mut left = unit * total;
    for &(state, weight) in weights {
        left -= f64::from(weight);
        if left < 0.0 {
            return state;
        }
    }
    weights
        .iter()
        .rev()
        .find(|&&(_, weight)| weight > 0.0)
        .map_or(weights[0].0, |&(state, _)| state)
}

/// Period `index`'s state, given the period before's: its season's
/// weather's start at the first period and wherever the weather changes,
/// else one the state before's `next` weights pick by a draw keyed by the
/// world's seed and the period; a season with no weather has none.
fn draw_period(
    data: &DataRegistry,
    calendar: &Calendar,
    seed: u64,
    period: u64,
    index: u64,
    before: Option<u8>,
) -> u8 {
    let Some((id, weather)) = weather_at(data, calendar, index * period) else {
        return NO_WEATHER;
    };
    let previous = index
        .checked_sub(1)
        .and_then(|before| weather_at(data, calendar, before * period));
    let held = match (before, previous) {
        (Some(state), Some((before_id, _))) if before_id == id => {
            weather.states.get(usize::from(state))
        }
        _ => None,
    };
    match held {
        Some(state) if state.next.is_empty() => before.unwrap_or(weather.start),
        Some(state) => pick(keyed_unit(seed, WEATHER_KEY, index), &state.next),
        None => weather.start,
    }
}

/// Draws the kept weather on to the period that holds world time `until`
/// (redo 8.9), each period once, in order: reading period 40 first keeps
/// what reading periods 0 to 40 in order keeps. Nothing without a weather.
pub(crate) fn extend_weather(world: &mut World, until: u64) {
    let (Some(clock), Some(data)) = (
        world.get_resource::<SimClock>(),
        world.get_resource::<DataRegistry>(),
    ) else {
        return;
    };
    let calendar = clock.calendar_in_use();
    let Some(period) = world_period(data, calendar) else {
        return;
    };
    let last = until / period;
    if clock.weather().len() as u64 > last {
        return;
    }
    let seed = clock.seed();
    let mut kept = clock.weather().to_vec();
    while kept.len() as u64 <= last {
        let index = kept.len() as u64;
        let before = kept.last().copied().filter(|&state| state != NO_WEATHER);
        kept.push(draw_period(data, calendar, seed, period, index, before));
    }
    *world.resource_mut::<SimClock>().weather_mut() = kept;
}

/// The weather state at world time `t` and its period's index, when the
/// kept weather reaches it and its season has a weather.
fn state_at(world: &World, t: u64) -> Option<(u64, &WeatherState)> {
    let clock = world.get_resource::<SimClock>()?;
    let data = world.get_resource::<DataRegistry>()?;
    let calendar = clock.calendar_in_use();
    let period = world_period(data, calendar)?;
    let index = t / period;
    let state = *clock.weather().get(usize::try_from(index).ok()?)?;
    let (_, weather) = weather_at(data, calendar, index * period)?;
    weather
        .states
        .get(usize::from(state))
        .map(|state| (index, state))
}

/// Whether `name` is a world stat: one the world always gives, or one a
/// line of a `weather` entry the World's data holds names.
pub(crate) fn is_world_stat(world: &World, name: &str) -> bool {
    WORLD_STATS.contains(&name)
        || world.get_resource::<DataRegistry>().is_some_and(|data| {
            data.ids(WEATHER)
                .filter_map(|id| data.get::<Weather>(id))
                .any(|weather| {
                    weather
                        .states
                        .iter()
                        .any(|state| state.lines.iter().any(|(stat, _)| stat == name))
                })
        })
}

/// The world's stat `name` at world time `t` (redo 8.9): a step function
/// of the whole hour and the period's weather. `temperature` is the
/// season's mean plus its swing times its `day` curve at the hour, `light`
/// 1 inside its daylight and 0 outside (1 without one), `wind` the
/// period's, any other 0; then the period's state's lines on it. `None`
/// for a World whose calendar gives no world.
pub(crate) fn world_stat(world: &World, name: &str, t: u64) -> Option<f64> {
    let clock = world.get_resource::<SimClock>()?;
    let calendar = clock.calendar_in_use();
    if !calendar.has_world() {
        return None;
    }
    let read = calendar.read(t);
    let season = calendar.season(read.season);
    let hour = read.hour.floor();
    let state = state_at(world, t);
    let base = match name {
        "temperature" => {
            let day = season
                .day
                .as_ref()
                .map_or(0.0, |curve| crate::sim::pass::curve_at(world, curve, hour));
            f64::from(season.mean) + f64::from(season.swing) * day
        }
        "light" => season
            .lit(hour)
            .map_or(1.0, |lit| if lit { 1.0 } else { 0.0 }),
        "wind" => state.map_or(0.0, |(index, state)| match state.wind {
            Wind::Speed(speed) => f64::from(speed),
            Wind::Range(min, max) => {
                let unit = keyed_unit(clock.seed(), WIND_KEY, index);
                f64::from(min) + (f64::from(max) - f64::from(min)) * unit
            }
        }),
        _ => 0.0,
    };
    let mut sums = Sums::from_numbers(base, 1.0, 1.0, false, None);
    if let Some((_, state)) = state {
        for (stat, modifier) in &state.lines {
            if stat == name {
                sums.fold(*modifier);
            }
        }
    }
    Some(value_f64(&sums, f64::NEG_INFINITY, f64::INFINITY))
}

/// The world's tags at world time `t` (redo 8.9): the hour's part
/// (`time.day` or `time.night`, by the season's daylight), the season
/// (`season.<name>`) and the weather (`weather.<state>`), each `None`
/// where the world gives none; all `None` without a world.
pub(crate) fn world_tags(world: &World, t: u64) -> [Option<&str>; 3] {
    let Some(clock) = world.get_resource::<SimClock>() else {
        return [None; 3];
    };
    let calendar = clock.calendar_in_use();
    if !calendar.has_world() {
        return [None; 3];
    }
    let read = calendar.read(t);
    let season = calendar.season(read.season);
    let time = season
        .lit(read.hour.floor())
        .map(|lit| if lit { DAY } else { NIGHT });
    let weather = state_at(world, t).map(|(_, state)| state.tag.as_str());
    [time, Some(season.tag.as_str()), weather]
}

/// The world's tags as a read's context sets: a sim read takes them beside
/// its own.
pub(crate) fn context_of<'a>(tags: &[Option<&'a str>; 3]) -> [TagSet<'a>; 3] {
    tags.map(|tag| tag.map_or(TagSet::Names(&[]), TagSet::Name))
}

/// The world's next event after world time `t`: the next whole hour or
/// weather period, whichever comes first; `None` for a World whose
/// calendar gives no world.
pub(crate) fn next_world_event(world: &World, t: u64) -> Option<u64> {
    let clock = world.get_resource::<SimClock>()?;
    let calendar = clock.calendar_in_use();
    if !calendar.has_world() {
        return None;
    }
    let hour = MS_PER_HOUR as u64;
    let mut next = (t / hour + 1) * hour;
    if let Some(period) = world
        .get_resource::<DataRegistry>()
        .and_then(|data| world_period(data, calendar))
    {
        next = next.min((t / period + 1) * period);
    }
    Some(next)
}

/// The world tier at world time now (redo 8.9), the sim clock's last work
/// a step: the weather drawn on to now's period, and the ambient light
/// written when the hour's part changed and the calendar has one.
pub(crate) fn world_tier(world: &mut World) {
    let Some(clock) = world.get_resource::<SimClock>() else {
        return;
    };
    if !clock.calendar_in_use().has_world() {
        return;
    }
    let now = clock.now();
    extend_weather(world, now);
    let clock = world.resource::<SimClock>();
    let calendar = clock.calendar_in_use();
    let Some(ambient) = calendar.ambient().copied() else {
        return;
    };
    let read = calendar.read(now);
    let lit = calendar
        .season(read.season)
        .lit(read.hour.floor())
        .unwrap_or(true);
    if clock.lit == Some(lit) {
        return;
    }
    let colour = if lit { ambient.day } else { ambient.night };
    world.insert_resource(AmbientLight(Vec3::from(colour)));
    world.resource_mut::<SimClock>().lit = Some(lit);
}

/// Registers the `weather` kind and describes it and its states.
pub(crate) fn register_weather(world: &mut World) {
    world.register_data_kind::<Weather>(WEATHER);
    describe_kind(
        world,
        WEATHER,
        "A `weather` entry: a period and states a season's periods draw from (redo 8.9).",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WEATHER,
            "A weather: its period in world hours, the state its first period holds, and its states by name.",
        )
        .field(FieldDescription::new(
            "period",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "world hours a state holds; every season's weather shares one",
        ))
        .field(FieldDescription::new(
            "start",
            FieldType::Text,
            "the state of the first period, and of the first after a season of another weather",
        ))
        .field(FieldDescription::new(
            "states",
            FieldType::Object("state name → weather_state"),
            "1 to 254, each name a `[a-z][a-z0-9_]*`, the world tag `weather.<name>` while it holds",
        ))
        .sample(r#"{ "period": 6, "start": "clear", "states": { "clear": {} } }"#)
        .roundtrip(round_trip::<Weather>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WEATHER_STATE,
            "A weather's state: its lines on the world stats, its wind and the weights of the state after it.",
        )
        .field(
            FieldDescription::new(
                "lines",
                FieldType::Object("[{ \"stat\": world stat, \"modifier\": add, pct or mul }]"),
                "lines on world stats (`temperature`, `rain`, `wind`, `light` or any other) while it holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "wind",
                FieldType::Object("a speed >= 0, or [min, max] drawn per period"),
                "the world stat `wind`'s base while it holds; 0 left out",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "next",
                FieldType::Object("state name → weight >= 0, their sum above 0"),
                "the weights the next period's state is drawn by, keyed by the world's seed and the period; left out, it holds",
            )
            .default("null"),
        )
        .sample(r#"{ "next": { "clear": 1 } }"#)
        .roundtrip(round_trip::<WeatherStateDef>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_weather.rs"]
mod tests;
