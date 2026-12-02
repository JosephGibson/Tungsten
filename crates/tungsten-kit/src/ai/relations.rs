//! Relations (redo 8.14's second plan, §2.3, `D-323`): factions, each a
//! `factions` entry saying how its members regard the others, one-sided,
//! and the `relations` component that puts a character in one, behind one
//! hostility query, [`stance`]. Perception's sight and sharing, minds' and
//! squads' `hostile`, `Target`'s `nearest`, the conditions' `stance` form,
//! a mind's `stance` input and influence's `faction` read it; [`Who`] is
//! the tag filter with an optional stance those sites write.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tungsten_core::save::{self, RefCodec, RefReader, RefWriter, SaveOptions};
use tungsten_core::{
    DataRegistry, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, World, system,
};

use super::influence::INFLUENCE;
use super::perception::PERCEIVE;
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, RPG, SHOOTER, describe, describe_kind,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::tags::{TagFilter, Tags};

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
/// The restore hook that drops the opinions a restore left unresolved.
const RESTORE_HOOK: &str = "kit.relations";

/// The opinions a holder keeps by default.
const DEFAULT_MOST: u8 = 16;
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

/// A `factions` entry (§2.3): its members' stance toward each other
/// faction by ID, one-sided, `default` for a faction it does not name; its
/// own members are friendly unless it names itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FactionEntry {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    stance: BTreeMap<String, Stance>,
    #[serde(default)]
    default: Stance,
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

/// `viewer`'s stance toward `other` (§2.3), the one hostility query: the
/// same entity is friendly; a viewer or an other without a faction is
/// neutral; else the [`FactionTable`]'s matrix, `viewer`'s faction's row at
/// `other`'s column. It allocates nothing: two component reads and a table
/// index.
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
    let place = |entity: Entity| {
        world
            .get::<Relations>(entity)
            .and_then(|relations| table.place_of(relations))
    };
    match (place(viewer), place(other)) {
        (Some(viewer), Some(other)) => table.at(viewer, other),
        _ => Stance::Neutral,
    }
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
/// Scene name `relations`: `{ "faction": "watch", "most": 16 }`, both
/// optional, `most` 1 to 64. A faction no entry defines reads as none,
/// logged once. Saved: its faction by name, each opinion under its own key
/// with its entity by reference; an opinion whose entity a restore does not
/// bring back drops with it.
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
    /// Its opinions, at most `most`.
    pub(crate) opinions: Vec<Opinion>,
}

impl Default for Relations {
    fn default() -> Self {
        Self {
            faction: None,
            most: DEFAULT_MOST,
            id: NO_FACTION,
            // No table's yet, so a new one is placed at its first step.
            generation: u32::MAX,
            opinions: Vec::new(),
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
}

fn default_most() -> u8 {
    DEFAULT_MOST
}

/// A holder's most opinions: 1 to 64.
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
            opinions: Vec::with_capacity(usize::from(def.most)),
            ..Self::default()
        }
    }
}

/// [`Relations`] in a save: its faction, its bound and each opinion's
/// value, its entity under the opinion's key.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelationsSave {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    faction: Option<String>,
    #[serde(default = "default_most")]
    most: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    opinions: Vec<i8>,
}

impl From<&Relations> for RelationsSave {
    fn from(relations: &Relations) -> Self {
        Self {
            faction: relations.faction.clone(),
            most: relations.most,
            opinions: relations
                .opinions
                .iter()
                .map(|opinion| opinion.value)
                .collect(),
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
            opinions,
            ..Self::default()
        }
    }
}

/// `Relations` saved with each opinion's entity under the opinion's place;
/// one whose entity does not resolve keeps no entity and the restore hook
/// drops it, so none waits on an area.
fn relations_saved() -> SaveOptions<Relations> {
    SaveOptions::<Relations>::form::<RelationsSave>().refs(RefCodec {
        save: |relations, out: &mut RefWriter<'_>| {
            for (at, opinion) in relations.opinions.iter().enumerate() {
                out.put(&at.to_string(), opinion.of);
            }
        },
        load: |relations, refs: &RefReader<'_>| {
            for (at, opinion) in relations.opinions.iter_mut().enumerate() {
                if let Some(of) = refs.first(&at.to_string()) {
                    opinion.of = of;
                }
            }
        },
        keys: |_| Vec::new(),
    })
}

/// The restore hook: each opinion whose entity did not come back dropped.
fn drop_unresolved(world: &mut World) {
    if !world.has_any::<Relations>() {
        return;
    }
    for relations in world.query_mut::<&mut Relations>() {
        relations
            .opinions
            .retain(|opinion| opinion.of != Entity::PLACEHOLDER);
    }
}

/// The [`RELATIONS`] system: the [`FactionTable`] kept to the `factions`
/// entries and each character's faction found in it again once the table
/// was made again or the character is new. Idle without a `Relations`.
fn run(world: &mut World) {
    if !world.has_any::<Relations>() {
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
        relations.id = match relations.faction.as_deref() {
            None => NO_FACTION,
            Some(name) => table.id(name).unwrap_or_else(|| {
                table.warn_unknown(name, entity);
                NO_FACTION
            }),
        };
    }
    *world.resource_mut::<FactionTable>() = table;
}

/// The relations' plugin (redo 8.14's second plan): the `factions` kind,
/// the `relations` scene component, saved, the [`FactionTable`] and
/// [`RELATIONS`] in the tick phase after `influence` and before `perceive`,
/// idle without a `Relations`.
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
        world.register_component_with_assets(
            RELATIONS_COMPONENT,
            |_: &RelationsDef, _: &World| Ok(()),
            |def: RelationsDef, _: &SpawnContext<'_>| (Relations::from(def),),
        );
        world.register_saved_with(RELATIONS_COMPONENT, relations_saved());
        save::on_restore(world, RESTORE_HOOK, drop_unresolved);
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(RELATIONS, run))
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
            "A faction: its members' stance toward each faction `stance` names, by ID, and `default` toward the rest; its own members are friendly unless it names itself.",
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
        .sample(r#"{ "stance": { "brigands": "hostile" } }"#)
        .roundtrip(round_trip::<FactionEntry>),
    );
}

#[cfg(test)]
#[path = "../tests/relations.rs"]
pub(crate) mod tests;
