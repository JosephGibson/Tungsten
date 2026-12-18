//! The parish's data: the game's `parish` kind, one entry, read as
//! strictly as any data file.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

/// The `parish` entry: the town's own numbers and words, each a data edit.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parish {
    /// The seed every fresh run starts on: the sim clock's and the kit's
    /// random stream's.
    pub seed: u64,
    /// The hour's light.
    pub light: HourLight,
    /// The names a townsperson's roll draws from.
    pub names: Names,
    /// The traits a roll draws from.
    pub traits: Traits,
    /// The posts and how many people each takes: a post's name is its
    /// job's, the `job.<name>` tag its adverts carry.
    pub posts: BTreeMap<String, u32>,
    /// The Sexton's night.
    pub sleep: Sleep,
    /// The HUD's labels and words.
    pub hud: HudWords,
}

/// The HUD's words: a row for each of his needs, and the words its lines
/// use, by what they name: `at`, `until`, `rising`, `falling` and
/// `steady`; a band as `<stat>.<index>`; a cause by its effect's ID, its
/// line's source, or `line:<stat>` for a line the stat declares. A name
/// with no word shows as itself.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudWords {
    pub food: HudRow,
    pub rest: HudRow,
    pub mood: HudRow,
    pub words: BTreeMap<String, String>,
}

impl HudWords {
    /// The word for `name`, or `name` itself.
    #[must_use]
    pub fn word<'a>(&'a self, name: &'a str) -> &'a str {
        self.words.get(name).map_or(name, String::as_str)
    }
}

/// One of the HUD's rows: its label, and the value its meter is full at,
/// the stat's own maximum, which the kit gives a game no read of.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudRow {
    pub label: String,
    pub max: f64,
}

/// The Sexton's night: the hours of the day, `from` to `to` past
/// midnight, in which a cot's sleep is a skip, and the hour it wakes him
/// at.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sleep {
    pub from: f64,
    pub to: f64,
    pub wake: f64,
}

impl Sleep {
    /// Whether `hour` of the day is in the night: `from` up to `to`,
    /// which may wrap past midnight.
    #[must_use]
    pub fn holds(&self, hour: f64) -> bool {
        if self.from <= self.to {
            (self.from..self.to).contains(&hour)
        } else {
            hour >= self.from || hour < self.to
        }
    }
}

/// The names a townsperson's roll draws from, each list holding one at
/// least.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    #[serde(deserialize_with = "some")]
    pub given: Vec<String>,
    #[serde(deserialize_with = "some")]
    pub family: Vec<String>,
}

/// A list that holds one entry at least.
fn some<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let list = Vec::<String>::deserialize(deserializer)?;
    if list.is_empty() {
        return Err(serde::de::Error::custom("the list is empty"));
    }
    Ok(list)
}

/// The traits a roll draws from: `min` to `max` of the `pool`'s effects,
/// each once and no two of one `exclusive` group, with `min` at most
/// `max` and `max` at most the pool.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, try_from = "TraitsData")]
pub struct Traits {
    /// `effects` entries, each a sim status with its lines.
    pub pool: Vec<String>,
    pub min: u32,
    pub max: u32,
    /// Groups of the pool's traits a person holds one of at most:
    /// opposites, whose lines would cancel.
    pub exclusive: Vec<Vec<String>>,
}

/// [`Traits`] as written, before its counts are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraitsData {
    pool: Vec<String>,
    min: u32,
    max: u32,
    #[serde(default)]
    exclusive: Vec<Vec<String>>,
}

impl TryFrom<TraitsData> for Traits {
    type Error = String;

    fn try_from(data: TraitsData) -> Result<Self, String> {
        let TraitsData {
            pool,
            min,
            max,
            exclusive,
        } = data;
        if min > max || max as usize > pool.len() {
            return Err(format!(
                "`min` {min} to `max` {max} of a pool of {}: `min` is at most `max`, and `max` the pool",
                pool.len()
            ));
        }
        Ok(Self {
            pool,
            min,
            max,
            exclusive,
        })
    }
}

/// The light the hour gives: the ambient by day and by night, the hours
/// dawn and dusk ease between them over, and a lamp's full intensity.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HourLight {
    /// The ambient in full daylight, linear.
    pub day: [f32; 3],
    /// The ambient at night, linear.
    pub night: [f32; 3],
    /// Dawn's first and last hours: the daylight rises from 0 to 1 over
    /// them.
    pub dawn: [f32; 2],
    /// Dusk's first and last hours: the daylight falls from 1 to 0 over
    /// them.
    pub dusk: [f32; 2],
    /// A lamp's intensity in full night.
    pub lamp: f32,
}

/// 0 at and below `from`, 1 at and above `to`, eased between (smoothstep);
/// a span of no length steps at `from`.
fn eased([from, to]: [f32; 2], hour: f32) -> f32 {
    if to <= from {
        return f32::from(hour >= from);
    }
    let t = ((hour - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl HourLight {
    /// The daylight at `hour` of the day: 0 by night, 1 by day, eased over
    /// dawn and over dusk.
    #[must_use]
    pub fn daylight(&self, hour: f32) -> f32 {
        eased(self.dawn, hour) * (1.0 - eased(self.dusk, hour))
    }

    /// The ambient at `daylight`: the night's colour at 0, the day's at 1.
    #[must_use]
    pub fn ambient(&self, daylight: f32) -> [f32; 3] {
        std::array::from_fn(|i| self.night[i] + (self.day[i] - self.night[i]) * daylight)
    }

    /// A lamp's intensity at `daylight`: full at 0, out at 1.
    #[must_use]
    pub fn lamp_at(&self, daylight: f32) -> f32 {
        self.lamp * (1.0 - daylight)
    }
}
