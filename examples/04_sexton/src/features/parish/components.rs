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
    /// The town's factions: a person is of the first that takes them.
    pub factions: Vec<Faction>,
    /// What its people do about each other's acts.
    pub law: LawRule,
    /// The Sexton's night.
    pub sleep: Sleep,
    /// What a starving body pays.
    pub starve: Starve,
    /// The Sexton's slots, in the order of their windows on the HUD and in
    /// which what a step's presses did is told.
    pub skills: Vec<Slot>,
    /// What the road to the site costs.
    pub trip: TripCost,
    /// What a body laid in the chapel gives.
    pub render: Render,
    /// What a graft lasts, costs and does beside its lines.
    pub grafts: GraftRule,
    /// What each dawn adds to the district.
    pub spiral: Reckon,
    /// What a body's stages show, and the fuels whose running out is
    /// recorded.
    pub stages: StageRule,
    /// How much of the town's ground the district's discord blights.
    pub blight: BlightRule,
    /// The HUD's rules and the game's words.
    pub hud: HudWords,
}

/// A faction: who has one of its `traits` or holds one of its `posts`, or
/// with neither named everyone the ones before it left. `machine` is what
/// each part of the Sexton turned machine adds to its people's opinion of
/// him, and what each given up takes from it. Its people `report` an offence
/// of one they think that of or worse.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Faction {
    /// Its words are `faction.<name>` and, for who is in it,
    /// `faction.<name>.who`.
    pub name: String,
    #[serde(default)]
    pub traits: Vec<String>,
    #[serde(default)]
    pub posts: Vec<String>,
    pub machine: i64,
    pub report: i64,
}

/// What the town's people do about an act they know of. The law is `near` him
/// within so many pixels, where it sees him. Whoever holds him hostile makes
/// up the first of the acts `lies` that an edict in force forbids, and each
/// kind thing they see him do `wins` as much of their opinion: neither more
/// than once in `again` hours, nor does one's act of a kind make a second
/// entry in them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LawRule {
    pub near: f32,
    pub again: f64,
    pub lies: Vec<String>,
    pub wins: BTreeMap<String, i64>,
}

/// The HUD's rules and words. A word goes by what it names: `at`, `until`,
/// `rising`, `falling` and `steady`; a band as `<stat>.<index>`; a cause by
/// its effect's ID, its line's source, or `line:<stat>` for a line the stat
/// declares; a skill as `skill.<ability>`; why a press did nothing as
/// `refused.<why>`, or as `refused.<what>` where that says it better; a deed
/// as `prompt.<advert>`. A name with no word shows as itself.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudWords {
    /// What can be wrong with him, in the order it hangs.
    pub marks: Vec<MarkRule>,
    /// The health at which he is near death, and under it.
    pub low: f32,
    /// The first days' names, `first` on.
    pub days: Vec<String>,
    pub words: BTreeMap<String, String>,
}

impl HudWords {
    /// The word for `name`, or `name` itself.
    #[must_use]
    pub fn word<'a>(&'a self, name: &'a str) -> &'a str {
        self.words.get(name).map_or(name, String::as_str)
    }
}

/// A mark: a stat of his the sim moves that calls for him while it holds a
/// band, as bad as the worst band it holds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkRule {
    pub stat: String,
    /// Its sign's name among the pictures: `ui_sign_<sign>_<grade>`.
    pub sign: String,
    /// How bad each of the stat's bands is, in the bands' order.
    pub grades: Vec<Grade>,
    /// A need: the world hours before its first band from which it is noted,
    /// its words giving the band's time and the next one's. `None` for a
    /// stage, which hangs by its name alone once it is reached.
    #[serde(default)]
    pub soon: Option<f64>,
}

/// How bad a mark is, the least first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Grade {
    /// It is on its way.
    Noted,
    Mind,
    Failing,
    /// It calls for him at once.
    Once,
}

impl Grade {
    /// Its name among the pictures and the theme's looks: `mark_<grade>`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Noted => "noted",
            Self::Mind => "mind",
            Self::Failing => "failing",
            Self::Once => "once",
        }
    }
}

/// One of the Sexton's four slots: a window on the HUD, a key,
/// `skill_<slot>`, and one skill at a time, of the abilities tagged
/// `skill.<slot>`. All of them burn the one fuel, whose level is the light in
/// the window.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub slot: String,
    pub fuel: String,
    /// The skill that stands in it until he sets another.
    pub first: String,
    /// For a forbidden slot, whose skills raise the fuel and spend nothing:
    /// the stat at whose value he has nothing left to give them.
    #[serde(default)]
    pub cap: Option<String>,
    /// The stat whose value fills the window, for a fuel that declares no
    /// `max` of its own to fill it at; with neither it is full at 1.
    #[serde(default)]
    pub full: Option<String>,
}

/// What the road costs: each leg, out and back, takes `hours` world
/// hours, and the way out `supply` of his supply, the whole trip's.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TripCost {
    pub hours: f64,
    pub supply: f64,
}

/// What a body gives: laid in the chapel, `tallow` of the engine's tallow;
/// rendered on the slab in `hours`, its graft and `dregs` of it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Render {
    pub tallow: f64,
    pub hours: f64,
    pub dregs: f64,
}

/// The grafts' numbers beside their lines: a whole one runs `hours` world
/// hours, gives `half` of itself from the share `failing` of them down and
/// nothing at none. An operation takes `swap` hours on a graft and `flesh`
/// on what he was born with, `off` hours to take a graft and put nothing in
/// its place, and a mending its own hours and supply; a graft broken up
/// gives `scrap` supply.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraftRule {
    pub hours: f64,
    pub failing: f64,
    pub half: f32,
    pub mend: TripCost,
    pub swap: f64,
    pub flesh: f64,
    pub off: f64,
    pub scrap: f64,
    pub eye: Eye,
    /// By a skill's slot, or by an ability that is in none: the parts its use
    /// heats, and by how much.
    pub heat: BTreeMap<String, Heat>,
    /// By stat: how the page tells its lines, one without in percents.
    pub tells: BTreeMap<String, Tells>,
}

/// How the page tells a stat's lines: in percents, or in `points`; by the
/// day, for an hourly rate; `turned`, for a rate of what he has, which reads
/// as what he lacks; and `worse` where more of it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tells {
    pub points: bool,
    pub daily: bool,
    pub turned: bool,
    pub worse: bool,
}

/// The light of his eyes: his lenses' `lens` over `lens_radius` pixels in
/// `lens_color`, and a lit eye's `intensity` over `radius`, which heats it by
/// `heat` a second. A lit eye has no colour here: what it lights looks as it
/// does by day.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eye {
    pub lens_radius: f32,
    pub lens: f32,
    pub lens_color: [f32; 3],
    pub radius: f32,
    pub intensity: f32,
    pub heat: f32,
}

/// What one use heats, by the unit of fuel it burns, or by the use where it
/// burns none.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heat {
    pub slots: Vec<String>,
    pub by: f32,
}

/// The dawn reckoning: at each day's `dawn` hour the district's discord
/// takes `silent` for each hour the engine has stood silent since the
/// last and `turned` for each turned body standing. The night, in which
/// a silent engine leaves the lamps dark, runs from `dusk` to `dawn`. And
/// what the spiral's storyteller takes: `dread` of every body's mood,
/// `spoil` of the engine's tallow.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reckon {
    pub dawn: f64,
    pub dusk: f64,
    pub silent: f64,
    pub turned: f64,
    pub dread: f64,
    pub spoil: f64,
}

/// The blight's picture: the town's ground cells that carry it are
/// `cells` for each whole of the district's discord above `from`, and a
/// lit lamp holds the cells within `lamp` pixels of it to the last.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlightRule {
    pub from: f64,
    pub cells: f64,
    pub lamp: f32,
}

/// What the stages show and record: the tint a townsperson's sprite takes
/// at the marks, linear, and the Sexton's fuels whose running out is a
/// `fuel` event, each stat by the index of its band among the stat's.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageRule {
    pub marks: [u8; 4],
    pub fuels: BTreeMap<String, usize>,
}

/// What a starving body pays: while a holder with `Health` holds band
/// `band` of `stat`, its index among the stat's `bands`, each `hours`
/// world hours, above 0, take `damage` of its health, 0 or more.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, try_from = "StarveData")]
pub struct Starve {
    pub stat: String,
    pub band: usize,
    pub hours: f64,
    pub damage: f32,
}

/// [`Starve`] as written, before its numbers are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StarveData {
    stat: String,
    band: usize,
    hours: f64,
    damage: f32,
}

impl TryFrom<StarveData> for Starve {
    type Error = String;

    fn try_from(data: StarveData) -> Result<Self, String> {
        let StarveData {
            stat,
            band,
            hours,
            damage,
        } = data;
        if !(hours.is_finite() && hours > 0.0 && damage.is_finite() && damage >= 0.0) {
            return Err(format!(
                "`hours` {hours} and `damage` {damage}: `hours` is above 0, and `damage` 0 or more"
            ));
        }
        Ok(Self {
            stat,
            band,
            hours,
            damage,
        })
    }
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
/// dawn and dusk ease between them over, a lamp's full intensity and the
/// engine's fire's.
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
    /// The engine's fire's intensity, at any hour while it runs.
    pub fire: f32,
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

    /// The day's colour at its brightest: a light so coloured shows what it
    /// lights as the day does.
    #[must_use]
    pub fn hue(&self) -> [f32; 3] {
        let most = self.day.into_iter().fold(f32::MIN_POSITIVE, f32::max);
        self.day.map(|part| part / most)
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
