//! Relations (redo 8.14's second plan, §2.3, `D-323`): factions, each a
//! `factions` entry saying how its members regard the others, one-sided,
//! and the `relations` component that puts a character in one, behind one
//! hostility query, [`stance`]. Perception's sight and sharing, minds' and
//! squads' `hostile`, `Target`'s `nearest`, the conditions' `stance` form,
//! a mind's `stance` input and influence's `faction` read it; [`Who`] is
//! the tag filter with an optional stance those sites write. Its system
//! also runs the witness pass of acts (§2.8).

use std::collections::BTreeMap;

use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tungsten_core::save::{self, RefCodec, RefReader, RefWriter, SaveOptions};
use tungsten_core::{
    DataRegistry, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, World, system,
};

use super::acts::{
    ACT_CLOCK, ActClock, ActRecord, Acts, DEFAULT_ACTS, MOST_ACTS, Witnessed, clock_read,
    fit_records, ms_of, register_acts, resume_acts, witness,
};
use super::agent::register_agent_probe;
use super::influence::INFLUENCE;
use super::neighbours::NEIGHBOURS;
use super::perception::PERCEIVE;
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, RPG, SHOOTER, TOP_DOWN, describe,
    describe_kind, describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::optional_positive;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::tags::{TagFilter, Tags, valid_tag};
use crate::react::counters::Counters;

/// The relations system, in the tick phase after `influence` and before
/// `perceive`.
pub const RELATIONS: &str = "relations";

/// The scene component.
const RELATIONS_COMPONENT: &str = "relations";
/// The data kind.
pub(crate) const FACTIONS: &str = "factions";
/// A `factions` entry's shape.
const FACTION_SHAPE: &str = "faction";
/// The shape of a tag filter with a stance.
pub(crate) const WHO_SHAPE: &str = "who";
/// The restore and area-load hook that drops the opinions and records left
/// unresolved, and runs the acts' clock on.
const RESTORE_HOOK: &str = "kit.relations";

/// The opinions a holder keeps by default.
const DEFAULT_MOST: u8 = 16;

/// The strongest opinion either way.
pub const OPINION_LIMIT: i8 = 100;

/// The shapes of a faction's `reputation` and `opinion` blocks.
const REPUTATION_SHAPE: &str = "reputation_band";
const OPINION_SHAPE: &str = "opinion_band";

/// A faction's opinion bands without an `opinion` block (§2.4).
const DEFAULT_OPINION: OpinionBand = OpinionBand {
    counter: None,
    hostile_below: -25,
    friendly_from: 25,
};
/// The most opinions a holder keeps.
const MOST_OPINIONS: u8 = 64;
/// A faction's place before the table names it.
const NO_FACTION: u16 = u16::MAX;

/// The stances' data names, in their order.
pub(crate) const STANCE_NAMES: &[&str] = &["hostile", "neutral", "friendly"];

/// How one character regards another (§2.3): hostile, neutral or friendly.
/// [`stance`] reads it; a `factions` entry writes its members' toward each
/// faction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    /// Hostile: sight's and the minds' `hostile`, a `nearest` that hunts.
    Hostile,
    /// Neither.
    #[default]
    Neutral,
    /// Friendly: its own faction's members, unless it names itself.
    Friendly,
}

impl Stance {
    /// Its data name.
    #[must_use]
    pub fn name(self) -> &'static str {
        STANCE_NAMES[self as usize]
    }

    /// Its bit in a [`Stances`].
    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// A set of stances in a byte, as a site writes `stance`: a name or a list.
/// None set reads as no stance at all, so every stance passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct Stances(u8);

impl Stances {
    /// No stance: every one passes.
    pub(crate) const ANY: Stances = Stances(0);

    /// The set with `stance` added.
    pub(crate) const fn with(self, stance: Stance) -> Self {
        Self(self.0 | stance.bit())
    }

    /// Whether it sets no stance.
    pub(crate) fn is_any(self) -> bool {
        self.0 == 0
    }

    /// Whether it holds `stance`.
    pub(crate) fn has(self, stance: Stance) -> bool {
        self.0 & stance.bit() != 0
    }

    /// Whether `viewer`'s stance toward `other` passes: always when it sets
    /// none, so a site without a stance reads no relation.
    pub(crate) fn passes(self, world: &World, viewer: Entity, other: Entity) -> bool {
        #[cfg(test)]
        if world.has_resource::<TagsOnly>() {
            return true;
        }
        self.is_any() || self.has(stance(world, viewer, other))
    }

    /// Its stances, in their order.
    pub(crate) fn iter(self) -> impl Iterator<Item = Stance> {
        [Stance::Hostile, Stance::Neutral, Stance::Friendly]
            .into_iter()
            .filter(move |stance| self.has(*stance))
    }

    /// The set in a line, for inspector rows: `hostile`, `hostile or neutral`.
    pub(crate) fn summary(self) -> String {
        self.iter()
            .map(Stance::name)
            .collect::<Vec<_>>()
            .join(" or ")
    }
}

/// Marks a World whose sites read their tag filters alone, as before
/// stance (Step 1), and whose squads merge their members' records as they
/// did: the reference the equivalence test compares against.
#[cfg(test)]
pub(crate) struct TagsOnly;

/// Whether a stance set sets none: serde's `skip_serializing_if`.
// The reference is serde's `skip_serializing_if` signature.
#[allow(clippy::trivially_copy_pass_by_ref)]
pub(crate) fn no_stance(stances: &Stances) -> bool {
    stances.is_any()
}

/// A stance set as data writes it: a name or a list of one to three.
#[derive(Deserialize)]
#[serde(untagged)]
enum StancesData {
    One(Stance),
    Many(Vec<Stance>),
}

impl Serialize for Stances {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let stances: Vec<Stance> = self.iter().collect();
        match stances.as_slice() {
            [one] => one.serialize(serializer),
            many => many.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Stances {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let list = match StancesData::deserialize(deserializer).map_err(|_| {
            D::Error::custom("a stance is `hostile`, `neutral` or `friendly`, or a list of them")
        })? {
            StancesData::One(stance) => vec![stance],
            StancesData::Many(list) => list,
        };
        if list.is_empty() {
            return Err(D::Error::custom("a stance list names at least one"));
        }
        Ok(list.into_iter().fold(Stances::ANY, Stances::with))
    }
}

/// Who a site takes (§2.3): a [`TagFilter`] on the other's tags and,
/// optionally, the viewer's [`stance`] toward it. Without a stance it is the
/// tag filter, result for result.
///
/// Data form, a tag filter's with an optional `stance`, a name or a list:
/// `{ "any": ["character"], "stance": "hostile" }`.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Stance, TagFilter, Who};
///
/// let foes: Who = serde_json::from_str(r#"{ "any": ["character"], "stance": "hostile" }"#).unwrap();
/// assert_eq!(foes, Who::new(TagFilter::new().any(["character"])).with_stance(Stance::Hostile));
/// assert!(serde_json::from_str::<Who>(r#"{ "any": ["character"], "stance": [] }"#).is_err());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WhoFields", into = "WhoData")]
pub struct Who {
    filter: TagFilter,
    stance: Stances,
}

/// A [`Who`] as data writes it.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct WhoFields {
    all: Vec<String>,
    any: Vec<String>,
    none: Vec<String>,
    stance: Option<Stances>,
}

/// A [`Who`] as it serializes: the filter in its own data form.
#[derive(Serialize)]
struct WhoData {
    #[serde(flatten)]
    filter: TagFilter,
    #[serde(skip_serializing_if = "no_stance")]
    stance: Stances,
}

impl TryFrom<WhoFields> for Who {
    type Error = String;

    fn try_from(fields: WhoFields) -> Result<Self, Self::Error> {
        let filter = filter_of(&fields.all, &fields.any, &fields.none)?;
        Ok(Self {
            filter,
            stance: fields.stance.unwrap_or(Stances::ANY),
        })
    }
}

impl From<Who> for WhoData {
    fn from(who: Who) -> Self {
        Self {
            filter: who.filter,
            stance: who.stance,
        }
    }
}

/// A [`TagFilter`] from its three lists, each name checked as a filter's.
pub(crate) fn filter_of(
    all: &[String],
    any: &[String],
    none: &[String],
) -> Result<TagFilter, String> {
    serde_json::from_value(serde_json::json!({ "all": all, "any": any, "none": none }))
        .map_err(|error| error.to_string())
}

impl Who {
    /// Whoever `filter` passes, at any stance.
    #[must_use]
    pub fn new(filter: TagFilter) -> Self {
        Self {
            filter,
            stance: Stances::ANY,
        }
    }

    /// The same, taking only those toward whom the viewer stands at
    /// `stance` too, or at any stance added before.
    #[must_use]
    pub fn with_stance(mut self, stance: Stance) -> Self {
        self.stance = self.stance.with(stance);
        self
    }

    /// Its tag filter.
    #[must_use]
    pub fn filter(&self) -> &TagFilter {
        &self.filter
    }

    /// Whether `other` passes for `viewer`: its tags the filter, then
    /// `viewer`'s stance toward it, when one is set.
    #[must_use]
    pub fn matches(&self, world: &World, viewer: Entity, other: Entity) -> bool {
        self.filter.matches(world.get::<Tags>(other)) && self.stance.passes(world, viewer, other)
    }

    /// Its stances; none set reads every one.
    pub(crate) fn stances(&self) -> Stances {
        self.stance
    }

    /// Its filter and stances apart, for a site that keeps the stance in a
    /// spare byte beside the filter.
    pub(crate) fn into_parts(self) -> (TagFilter, Stances) {
        (self.filter, self.stance)
    }

    /// The load's check: each name its filter uses declared.
    pub(crate) fn check(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        self.filter.check(world, field)
    }

    /// It in a line, for inspector rows.
    pub(crate) fn summary(&self) -> String {
        summary_of(&self.filter, self.stance)
    }
}

/// A filter and its stances in a line, for inspector rows.
pub(crate) fn summary_of(filter: &TagFilter, stance: Stances) -> String {
    if stance.is_any() {
        filter.summary()
    } else {
        format!("{} at {}", filter.summary(), stance.summary())
    }
}

/// A `factions` entry (§2.3, §2.4): its members' stance toward each other
/// faction by ID, one-sided, `default` for a faction it does not name; its
/// own members are friendly unless it names itself. `rated`: its members
/// carry reputation (the player's faction); `reputation`: how its members
/// regard a rated character, by a game counter; `opinion`: its members'
/// opinion bands and, with `counter`, the member counter that is a member's
/// opinion of rated characters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FactionEntry {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    stance: BTreeMap<String, Stance>,
    #[serde(default)]
    default: Stance,
    #[serde(default)]
    rated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reputation: Option<ReputationBand>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opinion: Option<OpinionBand>,
}

/// A value's stance by a band: hostile below `hostile_below`, friendly from
/// `friendly_from`, neutral between.
fn band(value: i64, hostile_below: i64, friendly_from: i64) -> Stance {
    if value < hostile_below {
        Stance::Hostile
    } else if value >= friendly_from {
        Stance::Friendly
    } else {
        Stance::Neutral
    }
}

/// A band's bounds checked: `hostile_below` at most `friendly_from`, and
/// its counter's name a counter name.
fn check_band(counter: Option<&str>, hostile_below: i64, friendly_from: i64) -> Result<(), String> {
    if let Some(name) = counter
        && !valid_tag(name)
    {
        return Err(format!(
            "counter: `{name}` is not a counter name (`[a-z][a-z0-9_]*` segments joined by dots)"
        ));
    }
    if hostile_below > friendly_from {
        return Err(format!(
            "hostile_below ({hostile_below}) must be at most friendly_from ({friendly_from})"
        ));
    }
    Ok(())
}

fn hostile_below() -> i64 {
    i64::from(DEFAULT_OPINION.hostile_below)
}

fn friendly_from() -> i64 {
    i64::from(DEFAULT_OPINION.friendly_from)
}

/// A faction's `reputation` (§2.4, LW7): how its members regard a rated
/// character, read from the game's counter `counter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "ReputationFields")]
pub(crate) struct ReputationBand {
    counter: String,
    hostile_below: i64,
    friendly_from: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReputationFields {
    counter: String,
    #[serde(default = "hostile_below")]
    hostile_below: i64,
    #[serde(default = "friendly_from")]
    friendly_from: i64,
}

impl TryFrom<ReputationFields> for ReputationBand {
    type Error = String;

    fn try_from(fields: ReputationFields) -> Result<Self, Self::Error> {
        check_band(
            Some(&fields.counter),
            fields.hostile_below,
            fields.friendly_from,
        )?;
        Ok(Self {
            counter: fields.counter,
            hostile_below: fields.hostile_below,
            friendly_from: fields.friendly_from,
        })
    }
}

/// A faction's `opinion` block (§2.4, LW7): its members' opinion bands
/// and, with `counter`, the member counter read as a member's opinion of
/// rated characters, its sparse opinions being of the rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "OpinionFields")]
pub(crate) struct OpinionBand {
    #[serde(skip_serializing_if = "Option::is_none")]
    counter: Option<String>,
    hostile_below: i8,
    friendly_from: i8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpinionFields {
    #[serde(default)]
    counter: Option<String>,
    #[serde(default = "hostile_below")]
    hostile_below: i64,
    #[serde(default = "friendly_from")]
    friendly_from: i64,
}

impl TryFrom<OpinionFields> for OpinionBand {
    type Error = String;

    fn try_from(fields: OpinionFields) -> Result<Self, Self::Error> {
        check_band(
            fields.counter.as_deref(),
            fields.hostile_below,
            fields.friendly_from,
        )?;
        let bound = |field: &str, value: i64| {
            i8::try_from(value)
                .ok()
                .filter(|value| value.abs() <= OPINION_LIMIT)
                .ok_or_else(|| format!("{field}: must be -100 to 100 (got {value})"))
        };
        Ok(Self {
            hostile_below: bound("hostile_below", fields.hostile_below)?,
            friendly_from: bound("friendly_from", fields.friendly_from)?,
            counter: fields.counter,
        })
    }
}

/// The factions as one table (§2.3), a resource [`RelationsPlugin`]
/// inserts: each faction's place, by ID order, and an n × n matrix of
/// stances, kept to the `factions` entries by the [`RELATIONS`] system and
/// made again when one changed, came or went.
///
/// ```
/// use tungsten_kit::FactionTable;
///
/// let table = FactionTable::default();
/// assert!(table.is_empty() && table.id("watch").is_none());
/// ```
#[derive(Debug, Default)]
pub struct FactionTable {
    /// The factions' IDs, sorted: a faction's place is its index.
    names: Vec<String>,
    /// The entries the table was made from, in the same order.
    entries: Vec<FactionEntry>,
    /// `stances[viewer × n + other]`.
    stances: Vec<Stance>,
    /// Bumped at each build, so a component's cached place goes stale.
    generation: u32,
    /// The unknown names logged since the last build.
    warned: Vec<String>,
}

impl FactionTable {
    /// The factions held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// Whether it holds no faction.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Faction `name`'s place, by ID order.
    #[must_use]
    pub fn id(&self, name: &str) -> Option<u16> {
        self.names
            .binary_search_by(|held| held.as_str().cmp(name))
            .ok()
            .map(|at| at as u16)
    }

    /// Faction `viewer`'s members' stance toward faction `other`'s, by
    /// their names; `None` when either is unknown.
    #[must_use]
    pub fn between(&self, viewer: &str, other: &str) -> Option<Stance> {
        Some(self.at(self.id(viewer)?, self.id(other)?))
    }

    /// The entry at `place`.
    fn entry(&self, place: u16) -> &FactionEntry {
        &self.entries[usize::from(place)]
    }

    /// The stance at `viewer`'s row and `other`'s column.
    pub(crate) fn at(&self, viewer: u16, other: u16) -> Stance {
        self.stances[usize::from(viewer) * self.names.len() + usize::from(other)]
    }

    /// `relations`' faction's place: its cached one while the table is the
    /// one it was found in, else found by name; `None` without a faction or
    /// for one no entry defines.
    pub(crate) fn place_of(&self, relations: &Relations) -> Option<u16> {
        if relations.generation == self.generation {
            return (relations.id != NO_FACTION).then_some(relations.id);
        }
        self.id(relations.faction.as_deref()?)
    }

    /// Kept to `data`'s `factions` entries: when they differ, made again.
    /// Whether it was.
    fn sync(&mut self, data: &DataRegistry) -> bool {
        let mut entries = data.entries::<FactionEntry>();
        let same = self.names.iter().zip(&self.entries).all(|(name, kept)| {
            entries
                .next()
                .is_some_and(|(id, entry)| name == id && kept == entry)
        }) && entries.next().is_none();
        if same {
            return false;
        }
        self.names.clear();
        self.entries.clear();
        for (id, entry) in data.entries::<FactionEntry>() {
            self.names.push(id.to_owned());
            self.entries.push(entry.clone());
        }
        let n = self.names.len();
        self.stances.clear();
        self.stances.resize(n * n, Stance::Neutral);
        self.warned.clear();
        for (row, entry) in self.entries.iter().enumerate() {
            for column in 0..n {
                self.stances[row * n + column] = if row == column {
                    Stance::Friendly
                } else {
                    entry.default
                };
            }
            for (other, stance) in &entry.stance {
                match self.id(other) {
                    Some(column) => self.stances[row * n + usize::from(column)] = *stance,
                    None => log::warn!(
                        "Faction `{}`: its stance names `{other}`, which no `factions` entry defines; ignored",
                        self.names[row]
                    ),
                }
            }
        }
        self.generation = self.generation.wrapping_add(1);
        true
    }

    /// Logs `name` as a faction no entry defines, once a build.
    fn warn_unknown(&mut self, name: &str, entity: Entity) {
        if !self.warned.iter().any(|warned| warned == name) {
            log::warn!(
                "Relations on {entity:?}: faction `{name}` has no `factions` entry; it reads as none"
            );
            self.warned.push(name.to_owned());
        }
    }
}

/// `viewer`'s stance toward `other` (§2.3, §2.4), the one hostility
/// query, the first decisive reading in order: (1) the same entity is
/// friendly; (2) a viewer without a faction is neutral; (3) the viewer's
/// opinion of the other ([`opinion`]) by its faction's opinion bands, when
/// it holds one and they read hostile or friendly; (4) for a rated other,
/// the viewer's faction's `reputation` band of the game's counter, when it
/// reads hostile or friendly; (5) the [`FactionTable`]'s matrix, the
/// viewer's faction's row at the other's column, an other without a
/// faction neutral. A neutral band falls through. It allocates nothing.
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::{Stance, stance};
///
/// let mut world = World::new();
/// let a = world.spawn();
/// let b = world.spawn();
/// assert_eq!(stance(&world, a, a), Stance::Friendly);
/// assert_eq!(stance(&world, a, b), Stance::Neutral, "no faction reads neutral");
/// ```
#[must_use]
pub fn stance(world: &World, viewer: Entity, other: Entity) -> Stance {
    if viewer == other {
        return Stance::Friendly;
    }
    let Some(table) = world.get_resource::<FactionTable>() else {
        return Stance::Neutral;
    };
    let Some(relations) = world.get::<Relations>(viewer) else {
        return Stance::Neutral;
    };
    let Some(place) = table.place_of(relations) else {
        return Stance::Neutral;
    };
    let entry = table.entry(place);
    let other_place = world
        .get::<Relations>(other)
        .and_then(|relations| table.place_of(relations));
    let rated = other_place.is_some_and(|other| table.entry(other).rated);
    let bands = entry.opinion.as_ref().unwrap_or(&DEFAULT_OPINION);
    let counter = bands.counter.as_deref();
    if let Some(value) = held(world, viewer, relations, counter, other, rated) {
        let read = band(
            value,
            i64::from(bands.hostile_below),
            i64::from(bands.friendly_from),
        );
        if read != Stance::Neutral {
            return read;
        }
    }
    if rated && let Some(reputation) = &entry.reputation {
        let value = world
            .get_resource::<Counters>()
            .map_or(0, |counters| counters.get(&reputation.counter));
        let read = band(value, reputation.hostile_below, reputation.friendly_from);
        if read != Stance::Neutral {
            return read;
        }
    }
    other_place.map_or(Stance::Neutral, |other| table.at(place, other))
}

/// `holder`'s held opinion of `of`, clamped to ±100: the counter `counter`
/// (its faction's link), for a rated `of`, when `holder` holds it; else its
/// sparse entry; `None` when it holds neither.
fn held(
    world: &World,
    holder: Entity,
    relations: &Relations,
    counter: Option<&str>,
    of: Entity,
    rated: bool,
) -> Option<i64> {
    if rated
        && let Some(name) = counter
        && let Some(counters) = world.get::<Counters>(holder)
        && let Some((_, value)) = counters.iter().find(|(held, _)| *held == name)
    {
        return Some(value.clamp(-i64::from(OPINION_LIMIT), i64::from(OPINION_LIMIT)));
    }
    relations
        .opinions
        .iter()
        .find(|opinion| opinion.of == of)
        .map(|opinion| i64::from(opinion.value))
}

/// The counter `holder`'s faction's `opinion` links, for a rated `of`,
/// when `counters` (the holder's) holds it: where its opinion of `of` lives.
fn linked_counter<'w>(
    world: &'w World,
    holder: Entity,
    of: Entity,
    counters: &Counters,
) -> Option<&'w str> {
    let table = world.get_resource::<FactionTable>()?;
    let place = table.place_of(world.get::<Relations>(holder)?)?;
    let name = table.entry(place).opinion.as_ref()?.counter.as_deref()?;
    let rated = table
        .entry(table.place_of(world.get::<Relations>(of)?)?)
        .rated;
    (rated && counters.iter().any(|(held, _)| held == name)).then_some(name)
}

/// `viewer`'s faction's place and the game counter its `reputation` reads,
/// when `of` is rated (§2.4): where an act's reputation moves (§2.8).
pub(crate) fn reputation_of(world: &World, viewer: Entity, of: Entity) -> Option<(u16, &str)> {
    let table = world.get_resource::<FactionTable>()?;
    let place = table.place_of(world.get::<Relations>(viewer)?)?;
    let rated = table
        .entry(table.place_of(world.get::<Relations>(of)?)?)
        .rated;
    let reputation = table.entry(place).reputation.as_ref()?;
    rated.then_some((place, reputation.counter.as_str()))
}

/// `holder`'s opinion of `of` (§2.4), −100 to 100: the counter its
/// faction's `opinion` links, for a rated `of`, when it holds that counter;
/// else its sparse entry; 0 when none.
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::{Relations, add_opinion, opinion};
///
/// let mut world = World::new();
/// let watchman = world.spawn_with((Relations::new("watch"),));
/// let stranger = world.spawn();
/// assert_eq!(opinion(&world, watchman, stranger), 0);
/// assert!(add_opinion(&mut world, watchman, stranger, -130));
/// assert_eq!(opinion(&world, watchman, stranger), -100, "clamped");
/// ```
#[must_use]
pub fn opinion(world: &World, holder: Entity, of: Entity) -> i8 {
    let Some(relations) = world.get::<Relations>(holder) else {
        return 0;
    };
    let (counter, rated) = world
        .get_resource::<FactionTable>()
        .map_or((None, false), |table| {
            let counter = table
                .place_of(relations)
                .and_then(|place| table.entry(place).opinion.as_ref())
                .and_then(|bands| bands.counter.as_deref());
            let rated = world
                .get::<Relations>(of)
                .and_then(|other| table.place_of(other))
                .is_some_and(|other| table.entry(other).rated);
            (counter, rated)
        });
    // Within ±100: a sparse entry is kept so and a counter's is clamped.
    held(world, holder, relations, counter, of, rated).map_or(0, |value| value as i8)
}

/// Adds `by` to `holder`'s opinion of `of`, clamped to ±100 (§2.4): its
/// faction's linked counter for a rated `of` it holds that counter for,
/// else its sparse entry. Whether it holds the sum now: not without
/// `holder`'s `Relations`, of itself, or when [`set_opinion`] drops it.
pub fn add_opinion(world: &mut World, holder: Entity, of: Entity, by: i64) -> bool {
    let now = i64::from(opinion(world, holder, of));
    set_opinion(world, holder, of, now.saturating_add(by))
}

/// Sets `holder`'s opinion of `of` to `value`, clamped to ±100 (§2.4), as
/// [`add_opinion`] writes it; whether it holds `value` now. A sparse entry
/// at 0 is removed; a new one, when `holder` holds `most`, replaces one of
/// an entity that is gone, else the weakest held (nearest zero, ties the
/// lowest saved order key) when it is at least as strong, else it is
/// dropped. False without `holder`'s `Relations`, of itself, or dropped.
pub fn set_opinion(world: &mut World, holder: Entity, of: Entity, value: i64) -> bool {
    if holder == of || !world.has::<Relations>(holder) {
        return false;
    }
    let value = value.clamp(-i64::from(OPINION_LIMIT), i64::from(OPINION_LIMIT));
    let linked = world
        .get::<Counters>(holder)
        .is_some_and(|counters| linked_counter(world, holder, of, counters).is_some());
    if linked {
        // Taken out while the counter's name borrows the World: no copy.
        let mut counters = world
            .get_mut::<Counters>(holder)
            .map(std::mem::take)
            .expect("checked");
        if let Some(name) = linked_counter(world, holder, of, &counters) {
            counters.set(name, value);
        }
        *world.get_mut::<Counters>(holder).expect("checked") = counters;
        return true;
    }
    let value = value as i8;
    let relations = world.get::<Relations>(holder).expect("checked");
    let held = relations
        .opinions
        .iter()
        .position(|opinion| opinion.of == of);
    // When full, one of an entity that is gone, else the weakest held, its
    // strength `None` when gone; found before the write borrows the World.
    let weakest =
        (held.is_none() && value != 0 && relations.opinions.len() >= usize::from(relations.most))
            .then(|| {
                let order = order_of(world);
                relations
                    .opinions
                    .iter()
                    .enumerate()
                    .map(|(at, opinion)| {
                        let strength = world
                            .is_alive(opinion.of)
                            .then_some(opinion.value.unsigned_abs());
                        (at, strength, order.key(opinion.of))
                    })
                    .min_by_key(|&(_, strength, key)| (strength, key))
                    .map(|(at, strength, _)| (at, strength))
            })
            .flatten();
    let relations = world.get_mut::<Relations>(holder).expect("checked");
    match (held, weakest) {
        (Some(at), _) if value == 0 => {
            relations.opinions.remove(at);
        }
        (Some(at), _) => relations.opinions[at].value = value,
        (None, _) if value == 0 => {}
        (None, Some((at, strength))) => {
            if strength.is_some_and(|strength| value.unsigned_abs() < strength) {
                return false;
            }
            relations.opinions[at] = Opinion { of, value };
        }
        (None, None) => relations.opinions.push(Opinion { of, value }),
    }
    true
}

/// `entity`'s faction's ID, as its `relations` names it; `None` without
/// one.
pub(crate) fn faction_of(world: &World, entity: Entity) -> Option<&str> {
    world.get::<Relations>(entity)?.faction()
}

/// Whether `viewer` holds `other` hostile: [`stance`] reads
/// [`Stance::Hostile`].
#[must_use]
pub fn hostile(world: &World, viewer: Entity, other: Entity) -> bool {
    stance(world, viewer, other) == Stance::Hostile
}

/// One opinion a holder keeps of another entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Opinion {
    pub(crate) of: Entity,
    pub(crate) value: i8,
}

/// A character's relations (§2.3): its faction by `factions` ID, the
/// opinions it holds of others, at most `most`, and the place the
/// [`FactionTable`] gives its faction, kept by the [`RELATIONS`] system.
///
/// Scene name `relations`: `{ "faction": "watch", "most": 16, "acts": 4,
/// "keep": 240 }`, each optional, `most` and `acts` 1 to 64. A faction no
/// entry defines reads as none, logged once. `acts` is how many records of
/// acts it witnessed or was told of it keeps at most, and `keep` how many
/// world hours each: with none, for its act's own `forget` seconds. Saved:
/// its faction by name, each opinion with its entity and each record with
/// its actor and its teller by reference; an opinion or a record whose
/// entity a restore or an area's entry does not bring back drops with it,
/// and a teller that does not come back leaves its record none.
///
/// ```
/// use tungsten_kit::Relations;
///
/// let watchman = Relations::new("watch");
/// assert_eq!(watchman.faction(), Some("watch"));
/// assert_eq!(Relations::default().faction(), None);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Relations {
    faction: Option<String>,
    most: u8,
    /// Its faction's place at `generation`.
    id: u16,
    generation: u32,
    /// The records of acts it keeps at most.
    acts: u8,
    /// How many world hours it keeps each; `None` for its act's own time.
    keep: Option<f32>,
    /// Its opinions, at most `most`.
    pub(crate) opinions: Vec<Opinion>,
    /// The acts it witnessed or was told of, at most `acts` (§2.8).
    pub(crate) records: Vec<ActRecord>,
}

impl Default for Relations {
    fn default() -> Self {
        Self {
            faction: None,
            most: DEFAULT_MOST,
            id: NO_FACTION,
            // No table's yet, so a new one is placed at its first step.
            generation: u32::MAX,
            acts: DEFAULT_ACTS,
            keep: None,
            opinions: Vec::new(),
            records: Vec::new(),
        }
    }
}

impl Relations {
    /// A member of faction `faction`, keeping 16 opinions.
    #[must_use]
    pub fn new(faction: impl Into<String>) -> Self {
        Self {
            faction: Some(faction.into()),
            ..Self::default()
        }
    }

    /// The same, keeping `most` opinions.
    ///
    /// # Panics
    ///
    /// When `most` is not 1 to 64.
    #[must_use]
    #[track_caller]
    pub fn with_most(mut self, most: u8) -> Self {
        assert!(
            (1..=MOST_OPINIONS).contains(&most),
            "Relations::with_most: most must be 1 to {MOST_OPINIONS} (got {most})"
        );
        self.most = most;
        self
    }

    /// The same, keeping `most` records of acts.
    ///
    /// # Panics
    ///
    /// When `most` is not 1 to 64.
    #[must_use]
    #[track_caller]
    pub fn with_acts(mut self, most: u8) -> Self {
        assert!(
            (1..=MOST_ACTS).contains(&most),
            "Relations::with_acts: must be 1 to {MOST_ACTS} (got {most})"
        );
        self.acts = most;
        self
    }

    /// The same, keeping each record of an act `hours` world hours.
    ///
    /// # Panics
    ///
    /// When `hours` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_keep(mut self, hours: f32) -> Self {
        assert!(
            hours.is_finite() && hours > 0.0,
            "Relations::with_keep: must be finite and above 0 (got {hours})"
        );
        self.keep = Some(hours);
        self
    }

    /// Its faction's ID; `None` without one.
    #[must_use]
    pub fn faction(&self) -> Option<&str> {
        self.faction.as_deref()
    }

    /// The opinions it keeps at most.
    #[must_use]
    pub fn most(&self) -> u8 {
        self.most
    }

    /// The records of acts it keeps at most.
    #[must_use]
    pub fn acts(&self) -> u8 {
        self.acts
    }

    /// The world hours it keeps a record of an act; `None` for each act's
    /// own `forget` seconds.
    #[must_use]
    pub fn keep(&self) -> Option<f32> {
        self.keep
    }

    /// Whether the [`RELATIONS`] system has met it: not one a spawn or a
    /// save just put.
    pub(crate) fn met(&self) -> bool {
        self.generation != u32::MAX
    }

    /// Drops each opinion and record whose entity did not come back.
    fn drop_unresolved(&mut self) {
        self.opinions
            .retain(|opinion| opinion.of != Entity::PLACEHOLDER);
        self.records
            .retain(|record| record.actor != Entity::PLACEHOLDER);
    }
}

impl Inspectable for Relations {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            (
                "faction",
                self.faction.clone().unwrap_or_else(|| "none".to_owned()),
            ),
            (
                "opinions",
                format!("{} of {}", self.opinions.len(), self.most),
            ),
        ]
    }
}

/// `components.relations` as a scene writes it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelationsDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    faction: Option<String>,
    #[serde(default = "default_most", deserialize_with = "most_field")]
    most: u8,
    #[serde(default = "default_acts", deserialize_with = "most_field")]
    acts: u8,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "optional_positive"
    )]
    keep: Option<f32>,
}

fn default_most() -> u8 {
    DEFAULT_MOST
}

fn default_acts() -> u8 {
    DEFAULT_ACTS
}

/// A holder's most opinions, or records of acts: 1 to 64.
fn most_field<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    let most = u8::deserialize(deserializer)?;
    if (1..=MOST_OPINIONS).contains(&most) {
        Ok(most)
    } else {
        Err(serde::de::Error::custom(format!(
            "must be 1 to {MOST_OPINIONS} (got {most})"
        )))
    }
}

impl From<RelationsDef> for Relations {
    fn from(def: RelationsDef) -> Self {
        Self {
            faction: def.faction,
            most: def.most,
            acts: def.acts,
            keep: def.keep,
            opinions: Vec::with_capacity(usize::from(def.most)),
            ..Self::default()
        }
    }
}

/// [`Relations`] in a save: its faction, its bounds, each opinion's value,
/// its entity under the opinion's key, and each record of an act, its actor
/// and its teller under the record's keys. What a save from before records
/// had lacks reads as the default.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelationsSave {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    faction: Option<String>,
    #[serde(default = "default_most")]
    most: u8,
    #[serde(default = "default_acts", skip_serializing_if = "is_default_acts")]
    acts: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    keep: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    opinions: Vec<i8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    records: Vec<RecordSave>,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn is_default_acts(acts: &u8) -> bool {
    *acts == DEFAULT_ACTS
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn is_false(flag: &bool) -> bool {
    !flag
}

/// A record of an act in a save, the acts' clock's second in whole
/// milliseconds.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordSave {
    act: String,
    at_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    world: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    point: Option<[f32; 2]>,
    number: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    told: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    lie: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    passed: bool,
}

impl From<&ActRecord> for RecordSave {
    fn from(record: &ActRecord) -> Self {
        Self {
            act: record.act.clone(),
            at_ms: ms_of(record.at),
            world: record.world,
            point: record.point.map(|point| point.to_array()),
            number: record.number,
            told: record.told,
            lie: record.lie,
            passed: record.passed,
        }
    }
}

impl From<RecordSave> for ActRecord {
    fn from(save: RecordSave) -> Self {
        Self {
            act: save.act,
            actor: Entity::PLACEHOLDER,
            at: save.at_ms as f64 / 1000.0,
            world: save.world,
            point: save.point.map(Vec2::from_array),
            number: save.number,
            told: save.told,
            teller: None,
            lie: save.lie,
            passed: save.passed,
        }
    }
}

impl From<&Relations> for RelationsSave {
    fn from(relations: &Relations) -> Self {
        Self {
            faction: relations.faction.clone(),
            most: relations.most,
            acts: relations.acts,
            keep: relations.keep,
            opinions: relations
                .opinions
                .iter()
                .map(|opinion| opinion.value)
                .collect(),
            records: relations.records.iter().map(RecordSave::from).collect(),
        }
    }
}

impl From<RelationsSave> for Relations {
    fn from(save: RelationsSave) -> Self {
        let most = save.most.clamp(1, MOST_OPINIONS);
        let mut opinions = Vec::with_capacity(usize::from(most).max(save.opinions.len()));
        opinions.extend(save.opinions.into_iter().map(|value| Opinion {
            of: Entity::PLACEHOLDER,
            value,
        }));
        Self {
            faction: save.faction,
            most,
            acts: save.acts.clamp(1, MOST_ACTS),
            keep: save.keep,
            opinions,
            records: save.records.into_iter().map(ActRecord::from).collect(),
            ..Self::default()
        }
    }
}

/// The keys a record's actor and its teller are saved under, by the
/// record's place.
fn record_keys(at: usize) -> (String, String) {
    (format!("act.{at}"), format!("teller.{at}"))
}

/// `Relations` saved with each opinion's entity under the opinion's place
/// and each record's actor and teller under the record's; an opinion or a
/// record whose entity does not resolve keeps none and the hooks drop it,
/// so none waits on an area. Version 2, which may hold records (Sexton's
/// step 11): a version 1 value holds none, so its step passes it on, and a
/// build before it refuses the newer version whole, where it would keep an
/// unloaded area's records and drop the acts' count and clock they read by.
fn relations_saved() -> SaveOptions<Relations> {
    SaveOptions::<Relations>::form::<RelationsSave>()
        .version(2)
        .step(1, Ok)
        .refs(RefCodec {
            save: |relations, out: &mut RefWriter<'_>| {
                for (at, opinion) in relations.opinions.iter().enumerate() {
                    out.put(&at.to_string(), opinion.of);
                }
                for (at, record) in relations.records.iter().enumerate() {
                    let (actor, teller) = record_keys(at);
                    out.put(&actor, record.actor);
                    if let Some(told) = record.teller {
                        out.put(&teller, told);
                    }
                }
            },
            load: |relations, refs: &RefReader<'_>| {
                for (at, opinion) in relations.opinions.iter_mut().enumerate() {
                    if let Some(of) = refs.first(&at.to_string()) {
                        opinion.of = of;
                    }
                }
                for (at, record) in relations.records.iter_mut().enumerate() {
                    let (actor, teller) = record_keys(at);
                    if let Some(of) = refs.first(&actor) {
                        record.actor = of;
                    }
                    record.teller = refs.first(&teller);
                }
            },
            keys: |_| Vec::new(),
        })
}

/// Each opinion and record whose entity did not come back dropped, then the
/// records past their holder's cap.
fn drop_unresolved(world: &mut World) {
    if !world.has_any::<Relations>() {
        return;
    }
    for relations in world.query_mut::<&mut Relations>() {
        relations.drop_unresolved();
    }
    fit_records(world);
}

/// The [`RELATIONS`] system: the [`FactionTable`] kept to the `factions`
/// entries and each character's faction found in it again once the table
/// was made again or the character is new, then the witness pass of the
/// acts waiting (§2.8). Idle without a `Relations` and with no act
/// waiting; without a `Relations` the waiting go unwitnessed.
fn run(world: &mut World) {
    if !world.has_any::<Relations>() {
        if let Some(acts) = world.get_resource_mut::<Acts>() {
            acts.clear();
        }
        return;
    }
    let Some(mut table) = world.get_resource_mut::<FactionTable>().map(std::mem::take) else {
        return;
    };
    if let Some(data) = world.get_resource::<DataRegistry>() {
        table.sync(data);
    }
    let generation = table.generation;
    for (entity, relations) in world.query_mut::<(Entity, &mut Relations)>() {
        if relations.generation == generation {
            continue;
        }
        relations.generation = generation;
        // One an area's unload put again from its saved form, which no hook
        // follows, holds the unloaded area's as unresolved.
        relations.drop_unresolved();
        let room = usize::from(relations.most).saturating_sub(relations.opinions.len());
        relations.opinions.reserve_exact(room);
        relations.id = match relations.faction.as_deref() {
            None => NO_FACTION,
            Some(name) => table.id(name).unwrap_or_else(|| {
                table.warn_unknown(name, entity);
                NO_FACTION
            }),
        };
    }
    *world.resource_mut::<FactionTable>() = table;
    witness(world);
}

/// The relations' plugin (redo 8.14's second plan): the `factions` and
/// `acts` kinds, the `relations` scene component, saved, the
/// [`FactionTable`], [`Acts`], the [`Witnessed`] event, the `agent` probe
/// and [`RELATIONS`] in the tick phase after `influence` and before
/// `perceive`, idle without a `Relations` and with no act waiting.
#[derive(Debug, Default, Clone, Copy)]
pub struct RelationsPlugin;

impl Plugin for RelationsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Relations>(world, "Relations");
        if !world.has_resource::<FactionTable>() {
            world.insert_resource(FactionTable::default());
        }
        world.register_data_kind::<FactionEntry>(FACTIONS);
        describe_relations(world);
        register_acts(world);
        world.register_event::<Witnessed>();
        register_agent_probe(world);
        world.register_component_with_assets(
            RELATIONS_COMPONENT,
            |_: &RelationsDef, _: &World| Ok(()),
            |def: RelationsDef, _: &SpawnContext<'_>| (Relations::from(def),),
        );
        world.register_saved_with(RELATIONS_COMPONENT, relations_saved());
        world.register_saved_resource_with(
            ACT_CLOCK,
            SaveOptions::<ActClock>::new()
                .capture_as(|world, _, clock| Some(clock_read(world, clock))),
        );
        save::on_restore(world, RESTORE_HOOK, |world| {
            resume_acts(world);
            drop_unresolved(world);
        });
        save::on_area_load(world, RESTORE_HOOK, |world, _| drop_unresolved(world));
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(RELATIONS, run))
                .after_if_present(NEIGHBOURS)
                .after_if_present(INFLUENCE)
                .before_if_present(PERCEIVE),
        );
    }
}

/// Describes the `who` shape, once: a site's tag filter with a stance.
pub(crate) fn describe_who(world: &mut World) {
    let tags = || FieldType::List(Box::new(FieldType::Tag));
    describe_shape(
        world,
        ComponentDescription::new(
            WHO_SHAPE,
            "A tag filter with an optional stance: the other's tags pass `all`, `any` and `none`, then the viewer's stance toward it is one of `stance`'s, when given.",
        )
        .field(FieldDescription::new("all", tags(), "tags it carries every one of").default("[]"))
        .field(
            FieldDescription::new("any", tags(), "tags it carries at least one of").default("[]"),
        )
        .field(FieldDescription::new("none", tags(), "tags it carries none of").default("[]"))
        .field(
            FieldDescription::new(
                "stance",
                FieldType::Enum(STANCE_NAMES),
                "the viewer's stance toward it, or a list of stances; any stance when left out",
            )
            .default("null"),
        )
        .sample(r#"{ "any": ["team.player"], "stance": "hostile" }"#)
        .roundtrip(who_round_trip),
    );
}

/// The `who` round trip: an empty list left out, which the description
/// writes as its default `[]`.
fn who_round_trip(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let mut out = round_trip::<Who>(value)?;
    if let Some(object) = out.as_object_mut() {
        for list in ["all", "any", "none"] {
            object
                .entry(list)
                .or_insert_with(|| serde_json::Value::Array(Vec::new()));
        }
    }
    Ok(out)
}

/// The component's, the kind's and their shapes' descriptions.
fn describe_relations(world: &mut World) {
    describe_who(world);
    describe(
        world,
        ComponentDescription::new(
            RELATIONS_COMPONENT,
            "A character's relations: its faction, whose `factions` entry gives its stance toward each other faction, and the opinions it keeps of others.",
        )
        .field(
            FieldDescription::new(
                "faction",
                FieldType::Text,
                "its faction's `factions` ID; one no entry defines reads as none",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "most",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(u32::from(MOST_OPINIONS)),
                },
                "the opinions it keeps at most",
            )
            .default("16"),
        )
        .field(
            FieldDescription::new(
                "acts",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(u32::from(MOST_ACTS)),
                },
                "the records of acts, seen or told of, it keeps at most, the oldest replaced",
            )
            .default("4"),
        )
        .field(
            FieldDescription::new(
                "keep",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "the world hours it keeps each; none, each act's own `forget` seconds",
            )
            .default("null"),
        )
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SHOOTER)
        .sample(r#"{ "faction": "watch" }"#)
        .roundtrip(round_trip::<RelationsDef>),
    );
    describe_kind(
        world,
        FACTIONS,
        "A `faction`: how its members regard each other faction, one-sided.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            FACTION_SHAPE,
            "A faction: its members' stance toward each faction `stance` names, by ID, and `default` toward the rest; its own members are friendly unless it names itself. A member's opinion of another, then a rated character's reputation, come first when their bands read hostile or friendly.",
        )
        .field(
            FieldDescription::new(
                "stance",
                FieldType::Object("an object of `factions` IDs to `hostile`, `neutral` or `friendly`"),
                "its members' stance toward each faction it names",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "default",
                FieldType::Enum(STANCE_NAMES),
                "its members' stance toward a faction it does not name",
            )
            .default("\"neutral\""),
        )
        .field(
            FieldDescription::new(
                "rated",
                FieldType::Bool,
                "its members carry reputation with the factions whose `reputation` reads it: the player's faction",
            )
            .default("false"),
        )
        .field(
            FieldDescription::new(
                "reputation",
                FieldType::Shape(REPUTATION_SHAPE),
                "how its members regard a rated character, by a game counter; none reads no reputation",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "opinion",
                FieldType::Shape(OPINION_SHAPE),
                "its members' opinion bands and the member counter that is a member's opinion of rated characters; -25 and 25 without one",
            )
            .default("null"),
        )
        .sample(r#"{ "stance": { "brigands": "hostile" } }"#)
        .roundtrip(round_trip::<FactionEntry>),
    );
    let bound = |name: &'static str, doc: &'static str, default: &'static str| {
        FieldDescription::new(
            name,
            FieldType::I64 {
                min: Some(-i64::from(OPINION_LIMIT)),
                max: Some(i64::from(OPINION_LIMIT)),
            },
            doc,
        )
        .default(default)
    };
    describe_shape(
        world,
        ComponentDescription::new(
            REPUTATION_SHAPE,
            "A faction's regard for a rated character, by a game counter: hostile below `hostile_below`, friendly from `friendly_from`, neutral between, which falls through to the matrix.",
        )
        .field(FieldDescription::new(
            "counter",
            FieldType::Text,
            "the game counter it reads, dotted; a counter never set reads 0",
        ))
        .field(
            FieldDescription::new(
                "hostile_below",
                FieldType::I64 {
                    min: None,
                    max: None,
                },
                "hostile below this count; at most `friendly_from`",
            )
            .default("-25"),
        )
        .field(
            FieldDescription::new(
                "friendly_from",
                FieldType::I64 {
                    min: None,
                    max: None,
                },
                "friendly from this count",
            )
            .default("25"),
        )
        .sample(r#"{ "counter": "rep_watch", "hostile_below": -20, "friendly_from": 20 }"#)
        .roundtrip(round_trip::<ReputationBand>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            OPINION_SHAPE,
            "A faction's opinion bands: a member's opinion of another reads hostile below `hostile_below`, friendly from `friendly_from`, neutral between, which falls through; with `counter`, a member's counter of that name is its opinion of rated characters.",
        )
        .field(
            FieldDescription::new(
                "counter",
                FieldType::Text,
                "the member counter that is a member's opinion of rated characters, when the member holds it; none keeps every opinion sparse",
            )
            .default("null"),
        )
        .field(bound(
            "hostile_below",
            "hostile below this opinion; at most `friendly_from`",
            "-25",
        ))
        .field(bound("friendly_from", "friendly from this opinion", "25"))
        .sample(r#"{ "counter": "trust", "hostile_below": -25, "friendly_from": 25 }"#)
        .roundtrip(round_trip::<OpinionBand>),
    );
}

#[cfg(test)]
#[path = "../tests/relations.rs"]
pub(crate) mod tests;
