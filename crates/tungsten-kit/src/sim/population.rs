//! Population rows (redo 8.9's second part, §2.8): an area's unnamed
//! members out of the World as rows of one table, in columns, its strings
//! interned. A member is live in its loaded area, a saved run's spawn
//! carrying [`Member`]. Its area's unload settles it, writes its row (its
//! `SimState`, `Stats`, sim statuses with their serials and tags as a save
//! holds them, and its activity) and takes it out before the capture, so
//! the area's record holds no copy; the area's load promotes its rows, each
//! prefab at its place with that state put back, nothing redrawn. A
//! `populations` entry makes an area's rows at its first load, the
//! prefab's values and its schedule's block at that time (Q15); an area
//! never loaded holds none. Its hooks run inside the residents' (the
//! design's §9.3): the unload's first, the load's before the residents
//! settle.

use std::collections::{BTreeMap, BTreeSet};

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::save::{Saved, on_restore, take_entity};
use tungsten_core::{DataRegistry, Entity, MissingAsset, Plugin, Schedule, World};

use crate::ai::mind::Mind;
use crate::ai::smart::SmartObject;
use crate::damage::effects::{
    Effect, EffectInstance, Effects, definition, end_effect_serial_quietly,
};
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape, round_trip,
};
use crate::foundation::spans::{NEVER, SimState};
use crate::foundation::stats::Stats;
use crate::foundation::tags::Tags;
use crate::sim::SimSettings;
use crate::sim::clock::{Calendar, SimClock, calendar_of};
use crate::sim::residents::{DaySchedule, SCHEDULES, block_at, check_place, day_ms, spot};
use crate::sim::spaces::Space;
use crate::story::travel::destination;

/// The data kind of populations.
pub(crate) const POPULATIONS: &str = "populations";

/// The shapes of an entry and its groups.
const ENTRY: &str = "population";
const GROUP: &str = "population_group";

/// The table's save name, and a member's.
const SAVE: &str = "population";
const MEMBER_SAVE: &str = "member";

/// The name the restore hook runs under.
const HOOK: &str = "kit.population";

/// The most groups an entry lists, and the most members a group counts.
const MOST_GROUPS: usize = 32;
const MOST_COUNT: u32 = 100_000;

/// A group of a `populations` entry: `count` members of `prefab`, at home
/// at `home`, a place of the entry's area, their minds following
/// `schedule` when it names one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "GroupDef", into = "GroupDef")]
struct Group {
    prefab: String,
    count: u32,
    home: String,
    schedule: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupDef {
    prefab: String,
    count: u32,
    home: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    schedule: Option<String>,
}

impl TryFrom<GroupDef> for Group {
    type Error = String;

    fn try_from(def: GroupDef) -> Result<Self, Self::Error> {
        if def.prefab.is_empty() {
            return Err("prefab: an empty ID".to_owned());
        }
        if !(1..=MOST_COUNT).contains(&def.count) {
            return Err(format!("count: 1 to {MOST_COUNT} (got {})", def.count));
        }
        if destination(&def.home).is_none() {
            return Err(format!("home: `{}` is not `<area>.<place>`", def.home));
        }
        if def.schedule.as_deref().is_some_and(str::is_empty) {
            return Err("schedule: an empty ID".to_owned());
        }
        Ok(Self {
            prefab: def.prefab,
            count: def.count,
            home: def.home,
            schedule: def.schedule,
        })
    }
}

impl From<Group> for GroupDef {
    fn from(group: Group) -> Self {
        Self {
            prefab: group.prefab,
            count: group.count,
            home: group.home,
            schedule: group.schedule,
        }
    }
}

/// A `populations` entry (redo 8.9's second part, §2.8): an area's
/// unnamed members by group, made at the area's first load from their
/// prefab's values, each first at its schedule's block then (Q15), and kept
/// as rows while the area is unloaded.
///
/// Data form: `{ "area": "green", "groups": [{ "prefab": "colonist",
/// "count": 6, "home": "green.cottages", "schedule": "colonist" }] }`: 1 to
/// 32 groups, `count` 1 to 100,000, `home` a place of `area` where a member
/// stands when its schedule names no place there, `schedule` optional, the
/// `schedules` entry its mind follows. Its members are keyed
/// `<area>.<group>.<n>`, the groups counted across the area's entries in ID
/// order and `n` from 0. The load checks the prefabs, homes and schedules.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::PopulationEntry;
///
/// let hamlet: PopulationEntry = serde_json::from_str(
///     r#"{ "area": "green", "groups": [{ "prefab": "colonist", "count": 6, "home": "green.cottages" }] }"#,
/// )
/// .unwrap();
/// assert_eq!((hamlet.area(), hamlet.members()), ("green", 6));
/// let away = r#"{ "area": "green", "groups": [{ "prefab": "colonist", "count": 1, "home": "lane.post" }] }"#;
/// assert!(serde_json::from_str::<PopulationEntry>(away).is_err(), "a home in its area");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "EntryDef", into = "EntryDef")]
pub struct PopulationEntry {
    area: String,
    groups: Vec<Group>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryDef {
    area: String,
    groups: Vec<Group>,
}

impl TryFrom<EntryDef> for PopulationEntry {
    type Error = String;

    fn try_from(def: EntryDef) -> Result<Self, Self::Error> {
        if def.area.is_empty() || def.area.contains('.') {
            return Err(format!("area: `{}` is not a room's ID", def.area));
        }
        if !(1..=MOST_GROUPS).contains(&def.groups.len()) {
            return Err(format!(
                "groups: 1 to {MOST_GROUPS} (got {})",
                def.groups.len()
            ));
        }
        for (i, group) in def.groups.iter().enumerate() {
            if destination(&group.home).is_none_or(|(room, _)| room != def.area) {
                return Err(format!(
                    "groups.{i}.home: `{}` is not a place of `{}`",
                    group.home, def.area
                ));
            }
        }
        Ok(Self {
            area: def.area,
            groups: def.groups,
        })
    }
}

impl From<PopulationEntry> for EntryDef {
    fn from(entry: PopulationEntry) -> Self {
        Self {
            area: entry.area,
            groups: entry.groups,
        }
    }
}

impl PopulationEntry {
    /// The area its members live in.
    #[must_use]
    pub fn area(&self) -> &str {
        &self.area
    }

    /// Its members, across its groups.
    #[must_use]
    pub fn members(&self) -> u32 {
        self.groups.iter().map(|group| group.count).sum()
    }
}

/// The `populations` kind's check: each group's prefab, its home in the
/// World's rooms when it holds any, and its schedule.
fn check_entry(entry: &PopulationEntry, world: &World) -> Result<(), MissingAsset> {
    for (i, group) in entry.groups.iter().enumerate() {
        world.check_prefab_id(&format!("groups.{i}.prefab"), &group.prefab)?;
        check_place(world, &format!("groups.{i}.home"), &group.home)?;
        if let Some(schedule) = &group.schedule {
            let known = world
                .get_resource::<DataRegistry>()
                .and_then(|data| data.get::<DaySchedule>(schedule))
                .is_some();
            if !known {
                return Err(MissingAsset::new(
                    format!("groups.{i}.schedule"),
                    SCHEDULES,
                    schedule.as_str(),
                ));
            }
        }
    }
    Ok(())
}

/// A live member of an area's population (redo 8.9's second part, §2.8):
/// its key; its group's home and schedule as its row was made with them,
/// so a later change to the area's entries moves no member to another
/// group's; and the activity its row gave it at its promotion (an advert it
/// was using, or its schedule's block at its first) until a world time.
/// Saved as `member`, a component of the save and not of scenes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    home: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    schedule: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    activity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<u64>,
}

impl Member {
    /// The activity its row gave it is over.
    pub(crate) fn clear_activity(&mut self) {
        self.activity = None;
        self.until = None;
    }

    /// Its key, `<area>.<group>.<n>`.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Its home, `<area>.<place>`.
    #[must_use]
    pub fn home(&self) -> Option<&str> {
        self.home.as_deref()
    }

    /// The `schedules` entry its mind follows, its group's.
    #[must_use]
    pub fn schedule(&self) -> Option<&str> {
        self.schedule.as_deref()
    }

    /// The activity its row gave it: an advert's ID, or its schedule's
    /// block's activity at its first promotion.
    #[must_use]
    pub fn activity(&self) -> Option<&str> {
        self.activity.as_deref()
    }

    /// The world time that activity ends at, when it has an end.
    #[must_use]
    pub fn until(&self) -> Option<u64> {
        self.until
    }
}

/// A demoted row's state, as a save holds it: its `SimState` (spans,
/// bands, granted tags, statuses with their serials and drawn levels, seed
/// and draws), its `Stats`, its effects, its sim statuses alone, and its
/// body, which names their sites; and the
/// space it was in, by its save ID or as the outdoors, which its promotion
/// finds again, so the membership moves it on from there and an occupant
/// status it holds is neither lost nor applied twice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sim: Option<SimState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    space: Option<SpaceRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stats: Option<Stats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    effects: Option<Effects>,
    /// Its body, for the sites of the statuses it keeps; boxed, so a row
    /// with none holds a pointer's room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    body: Option<Box<crate::sim::Body>>,
}

/// The space a demoted row was in: the outdoors, or a saved space by its
/// save ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SpaceRef {
    Outdoors,
    Id(u64),
}

/// One row, out of the table's columns.
#[derive(Debug, Clone)]
struct Row {
    key: String,
    area: String,
    prefab: String,
    home: Option<String>,
    schedule: Option<String>,
    activity: Option<String>,
    until: Option<u64>,
    departed: Option<u64>,
    kept: Option<Box<Kept>>,
    tags: Option<Vec<String>>,
}

/// An interned column's none.
const NONE: u32 = u32::MAX;

/// An area's members out of the World (redo 8.9's second part, §2.8), a
/// World resource saved as `population`: a row a member, in columns, its
/// strings interned; the areas whose rows were made; and the world time
/// each area was last unloaded at. `f64`s are saved as their shortest exact
/// text, so a save and a load change no value.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(try_from = "PopulationSave", into = "PopulationSave")]
pub struct Population {
    strings: Vec<Box<str>>,
    keys: Vec<Box<str>>,
    area: Vec<u32>,
    prefab: Vec<u32>,
    home: Vec<u32>,
    schedule: Vec<u32>,
    activity: Vec<u32>,
    /// [`NEVER`] for none.
    until: Vec<u64>,
    /// [`NEVER`] for a row that never left the World.
    departed: Vec<u64>,
    kept: Vec<Option<Box<Kept>>>,
    tags: Vec<Option<Box<[u32]>>>,
    generated: BTreeSet<String>,
    left: BTreeMap<String, u64>,
    /// The areas a catch-up has run from their last unload.
    caught: BTreeSet<String>,
    /// Each string's place in `strings`; not saved.
    interned: BTreeMap<Box<str>, u32>,
    /// The prefabs warned of, each once; not saved.
    warned: BTreeSet<String>,
}

/// [`Population`] as a save writes it: its columns, an index into
/// `strings` for each interned one.
#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct PopulationSave {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    strings: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    keys: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    area: Vec<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    prefab: Vec<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    home: Vec<Option<u32>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    schedule: Vec<Option<u32>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    activity: Vec<Option<u32>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    until: Vec<Option<u64>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    departed: Vec<Option<u64>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    kept: Vec<Option<Kept>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tags: Vec<Option<Vec<u32>>>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    generated: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    left: BTreeMap<String, u64>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    caught: BTreeSet<String>,
}

/// `at` as a column's index: `None` for [`NONE`].
fn some_index(at: u32) -> Option<u32> {
    (at != NONE).then_some(at)
}

/// `t` as a column's time: `None` for [`NEVER`].
fn some_time(t: u64) -> Option<u64> {
    (t != NEVER).then_some(t)
}

impl From<Population> for PopulationSave {
    fn from(table: Population) -> Self {
        Self {
            strings: table.strings.into_iter().map(String::from).collect(),
            keys: table.keys.into_iter().map(String::from).collect(),
            area: table.area,
            prefab: table.prefab,
            home: table.home.into_iter().map(some_index).collect(),
            schedule: table.schedule.into_iter().map(some_index).collect(),
            activity: table.activity.into_iter().map(some_index).collect(),
            until: table.until.into_iter().map(some_time).collect(),
            departed: table.departed.into_iter().map(some_time).collect(),
            kept: table
                .kept
                .into_iter()
                .map(|kept| kept.map(|kept| *kept))
                .collect(),
            tags: table
                .tags
                .into_iter()
                .map(|tags| tags.map(Vec::from))
                .collect(),
            generated: table.generated,
            left: table.left,
            caught: table.caught,
        }
    }
}

impl TryFrom<PopulationSave> for Population {
    type Error = String;

    fn try_from(save: PopulationSave) -> Result<Self, Self::Error> {
        let rows = save.keys.len();
        for (column, len) in [
            ("area", save.area.len()),
            ("prefab", save.prefab.len()),
            ("home", save.home.len()),
            ("schedule", save.schedule.len()),
            ("activity", save.activity.len()),
            ("until", save.until.len()),
            ("departed", save.departed.len()),
            ("kept", save.kept.len()),
            ("tags", save.tags.len()),
        ] {
            if len != rows {
                return Err(format!("{column}: {len} rows beside {rows} keys"));
            }
        }
        let strings = save.strings.len();
        let mut interned = BTreeMap::new();
        for (at, string) in save.strings.iter().enumerate() {
            let at = u32::try_from(at).map_err(|_| "strings: too many".to_owned())?;
            if interned.insert(Box::from(string.as_str()), at).is_some() {
                return Err(format!("strings: `{string}` twice"));
            }
        }
        let known = |at: u32| (at as usize) < strings;
        let mut seen = BTreeSet::new();
        for (i, key) in save.keys.iter().enumerate() {
            if key.is_empty() || !seen.insert(key.as_str()) {
                return Err(format!("keys.{i}: `{key}` is empty or twice"));
            }
        }
        let indexed = save.area.iter().chain(&save.prefab).all(|&at| known(at))
            && save
                .home
                .iter()
                .chain(&save.schedule)
                .chain(&save.activity)
                .flatten()
                .all(|&at| known(at))
            && save.tags.iter().flatten().flatten().all(|&at| known(at));
        if !indexed {
            return Err("a column names a string past `strings`".to_owned());
        }
        let none = |at: Option<u32>| at.unwrap_or(NONE);
        let never = |t: Option<u64>| t.unwrap_or(NEVER);
        Ok(Self {
            strings: save
                .strings
                .into_iter()
                .map(String::into_boxed_str)
                .collect(),
            keys: save.keys.into_iter().map(String::into_boxed_str).collect(),
            area: save.area,
            prefab: save.prefab,
            home: save.home.into_iter().map(none).collect(),
            schedule: save.schedule.into_iter().map(none).collect(),
            activity: save.activity.into_iter().map(none).collect(),
            until: save.until.into_iter().map(never).collect(),
            departed: save.departed.into_iter().map(never).collect(),
            kept: save
                .kept
                .into_iter()
                .map(|kept| kept.map(Box::new))
                .collect(),
            tags: save
                .tags
                .into_iter()
                .map(|tags| tags.map(Vec::into_boxed_slice))
                .collect(),
            generated: save.generated,
            left: save.left,
            caught: save.caught,
            interned,
            warned: BTreeSet::new(),
        })
    }
}

impl Population {
    /// Its rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Whether it holds no row.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Each row's key, in the table's order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().map(|key| &**key)
    }

    /// The area of row `key`; `None` for a key no row holds.
    #[must_use]
    pub fn area_of(&self, key: &str) -> Option<&str> {
        let at = self.keys.iter().position(|held| &**held == key)?;
        self.name(self.area[at])
    }

    /// Whether area `area`'s rows were made: its first load ran.
    #[must_use]
    pub fn generated(&self, area: &str) -> bool {
        self.generated.contains(area)
    }

    /// The world time area `area` was last unloaded at, for an area the
    /// table made rows for or one that held a sim holder, whose catch-up
    /// starts there (redo 8.9's second part, §2.9).
    #[must_use]
    pub fn departed(&self, area: &str) -> Option<u64> {
        self.left.get(area).copied()
    }

    /// The world time area `area`'s own holders are caught up from: its
    /// last unload's, until a catch-up has run from it.
    pub(crate) fn to_catch_up(&self, area: &str) -> Option<u64> {
        self.departed(area).filter(|_| !self.caught.contains(area))
    }

    /// Records that area `area`'s catch-up ran from its last unload: a
    /// second one before it unloads again, the entry after a load among
    /// them, runs none of its own holders from there again. Saved, so a
    /// load knows it of an area the save holds loaded.
    pub(crate) fn caught_up(&mut self, area: &str) {
        if self.left.contains_key(area) && !self.caught.contains(area) {
            self.caught.insert(area.to_owned());
        }
    }

    /// Its bytes: the columns' capacities, the keys' and strings' text, the
    /// strings' lookup (its keys and two words a node) and each row's tags,
    /// counted; a demoted row's state at its struct's size and its body's,
    /// its spans, lines, instances and sites on the heap left out.
    #[must_use]
    pub fn bytes(&self) -> usize {
        use std::mem::size_of;
        let interned = self.area.capacity()
            + self.prefab.capacity()
            + self.home.capacity()
            + self.schedule.capacity()
            + self.activity.capacity();
        let columns = self.keys.capacity() * size_of::<Box<str>>()
            + interned * size_of::<u32>()
            + (self.until.capacity() + self.departed.capacity()) * size_of::<u64>()
            + self.kept.capacity() * size_of::<Option<Box<Kept>>>()
            + self.tags.capacity() * size_of::<Option<Box<[u32]>>>();
        let heap = self.keys.iter().map(|key| key.len()).sum::<usize>()
            + self
                .strings
                .iter()
                .map(|string| string.len() + size_of::<Box<str>>())
                .sum::<usize>()
            + self
                .interned
                .keys()
                .map(|string| string.len() + size_of::<Box<str>>() + 2 * size_of::<usize>())
                .sum::<usize>()
            + self.kept.iter().flatten().count() * size_of::<Kept>()
            + self
                .kept
                .iter()
                .flatten()
                .filter(|kept| kept.body.is_some())
                .count()
                * size_of::<crate::sim::Body>()
            + self
                .tags
                .iter()
                .flatten()
                .map(|tags| tags.len() * size_of::<u32>())
                .sum::<usize>();
        columns + heap
    }

    /// The string at `at`; `None` for [`NONE`].
    fn name(&self, at: u32) -> Option<&str> {
        self.strings.get(at as usize).map(|name| &**name)
    }

    /// `string`'s place, interned when new.
    fn intern(&mut self, string: &str) -> u32 {
        if let Some(&at) = self.interned.get(string) {
            return at;
        }
        let at = u32::try_from(self.strings.len()).expect("population: fewer strings than u32");
        self.strings.push(Box::from(string));
        self.interned.insert(Box::from(string), at);
        at
    }

    /// `row` as the table's last row.
    fn push(&mut self, row: Row) {
        let area = self.intern(&row.area);
        let prefab = self.intern(&row.prefab);
        let mut optional = |name: Option<&str>| name.map_or(NONE, |name| self.intern(name));
        let home = optional(row.home.as_deref());
        let schedule = optional(row.schedule.as_deref());
        let activity = optional(row.activity.as_deref());
        let tags = row.tags.map(|tags| {
            tags.iter()
                .map(|tag| self.intern(tag))
                .collect::<Box<[u32]>>()
        });
        self.keys.push(row.key.into_boxed_str());
        self.area.push(area);
        self.prefab.push(prefab);
        self.home.push(home);
        self.schedule.push(schedule);
        self.activity.push(activity);
        self.until.push(row.until.unwrap_or(NEVER));
        self.departed.push(row.departed.unwrap_or(NEVER));
        self.kept.push(row.kept);
        self.tags.push(tags);
    }

    /// Takes every row of `area` out of the table, in key order; the rest
    /// keep theirs.
    fn take_area(&mut self, area: &str) -> Vec<Row> {
        let Some(&at) = self.interned.get(area) else {
            return Vec::new();
        };
        let mask: Vec<bool> = self.area.iter().map(|&held| held != at).collect();
        if mask.iter().all(|&keep| keep) {
            return Vec::new();
        }
        let mut rows = Vec::new();
        for i in (0..mask.len()).filter(|&i| !mask[i]) {
            let named = |at: u32| self.name(at).map(str::to_owned);
            rows.push(Row {
                key: self.keys[i].to_string(),
                area: area.to_owned(),
                prefab: named(self.prefab[i]).unwrap_or_default(),
                home: named(self.home[i]),
                schedule: named(self.schedule[i]),
                activity: named(self.activity[i]),
                until: some_time(self.until[i]),
                departed: some_time(self.departed[i]),
                kept: self.kept[i].take(),
                tags: self.tags[i].take().map(|tags| {
                    tags.iter()
                        .filter_map(|&tag| self.name(tag).map(str::to_owned))
                        .collect()
                }),
            });
        }
        retain(&mut self.keys, &mask);
        retain(&mut self.area, &mask);
        retain(&mut self.prefab, &mask);
        retain(&mut self.home, &mask);
        retain(&mut self.schedule, &mask);
        retain(&mut self.activity, &mask);
        retain(&mut self.until, &mask);
        retain(&mut self.departed, &mask);
        retain(&mut self.kept, &mask);
        retain(&mut self.tags, &mask);
        rows.sort_by(|a, b| key_order(&a.key).cmp(&key_order(&b.key)));
        rows
    }

    /// Drops each row whose key `live` holds.
    fn drop_keys(&mut self, live: &BTreeSet<String>) {
        let mask: Vec<bool> = self.keys.iter().map(|key| !live.contains(&**key)).collect();
        if mask.iter().all(|&keep| keep) {
            return;
        }
        for key in self.keys.iter().filter(|key| live.contains(&***key)) {
            log::info!("population: `{key}` was live and a row; the live one stays");
        }
        retain(&mut self.keys, &mask);
        retain(&mut self.area, &mask);
        retain(&mut self.prefab, &mask);
        retain(&mut self.home, &mask);
        retain(&mut self.schedule, &mask);
        retain(&mut self.activity, &mask);
        retain(&mut self.until, &mask);
        retain(&mut self.departed, &mask);
        retain(&mut self.kept, &mask);
        retain(&mut self.tags, &mask);
    }
}

/// A key's order: its group, then its number, then its text, so
/// `green.0.2` comes before `green.0.10`.
fn key_order(key: &str) -> (u64, u64, &str) {
    let mut parts = key.rsplitn(3, '.');
    let n = parts.next().and_then(|n| n.parse().ok());
    let group = parts.next().and_then(|group| group.parse().ok());
    (group.unwrap_or(u64::MAX), n.unwrap_or(u64::MAX), key)
}

/// `column` with each value `mask` marks false dropped.
fn retain<T>(column: &mut Vec<T>, mask: &[bool]) {
    let mut at = 0;
    column.retain(|_| {
        at += 1;
        mask[at - 1]
    });
}

/// World time now, while the clock runs; before its first step, the start
/// of the calendar it will run on. `None` without the sim clock.
fn world_now(world: &World) -> Option<u64> {
    let clock = world.get_resource::<SimClock>()?;
    if clock.started() {
        return Some(clock.now());
    }
    let named = world
        .get_resource::<SimSettings>()
        .and_then(|settings| settings.calendar.as_deref());
    Some(
        calendar_of(world, named)
            .map_or_else(|| clock.calendar_in_use().start_ms(), Calendar::start_ms),
    )
}

/// The `populations` entries naming `area`, in ID order.
fn entries_of<'w>(world: &'w World, area: &str) -> Vec<&'w PopulationEntry> {
    let Some(data) = world.get_resource::<DataRegistry>() else {
        return Vec::new();
    };
    let mut ids: Vec<&str> = data.ids(POPULATIONS).collect();
    ids.sort_unstable();
    ids.into_iter()
        .filter_map(|id| data.get::<PopulationEntry>(id))
        .filter(|entry| entry.area == area)
        .collect()
}

/// Makes `area`'s rows at its first load (Q15): each group's members with
/// no state, so their prefab's values serve, each at its schedule's block
/// at `now` until the block changes. Nothing for an area no entry names.
pub(crate) fn generate(world: &mut World, area: &str, now: u64) {
    let day = day_ms(world);
    let mut rows = Vec::new();
    for (g, group) in entries_of(world, area)
        .into_iter()
        .flat_map(|entry| &entry.groups)
        .enumerate()
    {
        let scheduled = group.schedule.as_deref().and_then(|id| {
            let schedule = world
                .get_resource::<DataRegistry>()?
                .get::<DaySchedule>(id)?;
            let block = block_at(world, id, now)?;
            Some((block.activity().to_owned(), schedule.next_change(now, day)))
        });
        let (activity, until) = scheduled.unzip();
        for n in 0..group.count {
            rows.push(Row {
                key: format!("{area}.{g}.{n}"),
                area: area.to_owned(),
                prefab: group.prefab.clone(),
                home: Some(group.home.clone()),
                schedule: group.schedule.clone(),
                activity: activity.clone(),
                until,
                departed: None,
                kept: None,
                tags: None,
            });
        }
    }
    if rows.is_empty() {
        return;
    }
    let table = world.resource_mut::<Population>();
    table.generated.insert(area.to_owned());
    for row in rows {
        table.push(row);
    }
}

/// The activity `entity` is at, at `now`: the advert its use holds, until
/// its `using` status ends; else the one its row gave it, while it lasts.
fn activity_of(world: &World, entity: Entity, now: u64) -> (Option<String>, Option<u64>) {
    if let Some(mind) = world.get::<Mind>(entity)
        && let (Some(serial), Some(choice)) = (mind.run.using, mind.run.choice)
        && let Some(advert) = world
            .get::<SmartObject>(choice.object)
            .and_then(|smart| smart.adverts().get(usize::from(choice.advert)))
    {
        let until = world
            .get::<SimState>(entity)
            .and_then(|state| state.status_of(serial))
            .map(|status| status.end)
            .and_then(some_time);
        return (Some(advert.id().to_owned()), until);
    }
    match world.get::<Member>(entity) {
        Some(member) if member.until.is_none_or(|until| until > now) => {
            (member.activity.clone(), member.until)
        }
        _ => (None, None),
    }
}

/// Member `entity` out of the World into its row: settled to now, its
/// other effects ended quietly (a row keeps its sim statuses, Q14), its
/// state written, then the entity taken out.
fn demote_member(world: &mut World, entity: Entity, key: &str, area: &str, now: Option<u64>) {
    let Some(prefab) = world
        .get::<Saved>(entity)
        .and_then(Saved::prefab)
        .map(str::to_owned)
    else {
        log::warn!("population: `{key}` is no saved spawn of a prefab; it stays");
        return;
    };
    if now.is_some() {
        crate::sim::settle(world, entity);
    }
    let holds = world.has::<SimState>(entity);
    let sim = |world: &World, effect: &tungsten_core::DataRef<Effect>| {
        holds && definition(world, effect).is_some_and(Effect::is_sim_status)
    };
    let others: Vec<u64> = world
        .get::<Effects>(entity)
        .map(|effects| {
            effects
                .instances()
                .filter(|instance| !sim(world, instance.effect()))
                .map(EffectInstance::serial)
                .collect()
        })
        .unwrap_or_default();
    for serial in others {
        end_effect_serial_quietly(world, entity, serial);
    }
    crate::ai::smart::end_work_with(world, entity);
    let (activity, until) = activity_of(world, entity, now.unwrap_or(0));
    let (home, schedule) = world
        .get::<Member>(entity)
        .map(|member| (member.home.clone(), member.schedule.clone()))
        .unwrap_or_default();
    let space = world
        .get::<SimState>(entity)
        .and_then(|state| state.space)
        .and_then(|space| {
            if world.get::<Space>(space)?.is_outdoors() {
                return Some(SpaceRef::Outdoors);
            }
            world
                .get::<Saved>(space)
                .map(|saved| SpaceRef::Id(saved.id().0))
        });
    let kept = Kept {
        sim: world.get::<SimState>(entity).map(SimState::row_form),
        space,
        stats: world.get::<Stats>(entity).cloned(),
        effects: world
            .get::<Effects>(entity)
            .map(|effects| effects.row_form(|effect| sim(world, effect))),
        body: world
            .get::<crate::sim::Body>(entity)
            .map(|body| Box::new(body.clone())),
    };
    let tags = world
        .get::<Tags>(entity)
        .map(|tags| tags.iter().map(str::to_owned).collect());
    if let Err(err) = take_entity(world, entity) {
        log::warn!("population: `{key}`: {err}; despawned");
        world.despawn(entity);
    }
    world.resource_mut::<Population>().push(Row {
        key: key.to_owned(),
        area: area.to_owned(),
        prefab,
        home,
        schedule,
        activity,
        until,
        departed: now,
        kept: Some(Box::new(kept)),
        tags,
    });
}

/// The unload hook's part (§2.8): each live member of `area`, in key
/// order, settled to now and taken out into its row before the area's
/// capture, and the departure time of an area with a population or a sim
/// holder recorded.
pub(crate) fn demote_area(world: &mut World, area: &str) {
    if !world.has_resource::<Population>() {
        return;
    }
    let now = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now);
    // Whether the area holds a sim holder its catch-up runs from its
    // departure; a World without one, or without members, queries nothing:
    // a query's shape allocates its archetype bits at a first use and as
    // archetypes grow.
    let holds_sim = world.has_any::<SimState>()
        && world
            .query::<(&SimState, &Saved)>()
            .any(|(_, saved)| saved.area() == Some(area));
    if world.has_any::<Member>() {
        let mut leaving: Vec<(String, Entity)> = world
            .query::<(Entity, &Member, &Saved)>()
            .filter(|(_, _, saved)| saved.area() == Some(area))
            .map(|(entity, member, _)| (member.key.clone(), entity))
            .collect();
        leaving.sort_by(|a, b| key_order(&a.0).cmp(&key_order(&b.0)));
        for (key, entity) in leaving {
            demote_member(world, entity, &key, area, now);
        }
    }
    // Only an area with a population or a sim holder records its
    // departure, and one unloaded before keeps its name: an unload
    // elsewhere allocates nothing.
    if let Some(now) = now {
        let table = world.resource_mut::<Population>();
        if holds_sim || table.generated.contains(area) {
            // Its next catch-up runs its own from this departure.
            table.caught.remove(area);
            match table.left.get_mut(area) {
                Some(at) => *at = now,
                None => {
                    table.left.insert(area.to_owned(), now);
                }
            }
        }
    }
}

/// Where row `row` stands in `area` at `now`: its schedule's block's place
/// when it is there, else its home.
fn place_of(world: &World, row: &Row, area: &str, now: u64) -> Option<Vec2> {
    let block = row
        .schedule
        .as_deref()
        .and_then(|schedule| block_at(world, schedule, now))
        .map(|block| block.at().to_owned());
    block
        .iter()
        .chain(&row.home)
        .filter_map(|at| destination(at))
        .filter(|&(room, _)| room == area)
        .find_map(|(room, place)| spot(world, room, place))
}

/// Row `row` promoted into `area`: its prefab spawned saved there at its
/// place, carrying [`Member`]; its mind on its group's schedule; then its
/// kept `SimState`, `Stats`, effects (their serials kept, the prefab's own
/// entries that are no sim statuses applied again) and tags. The row back
/// for a prefab the World lacks, warned once.
fn promote_row(world: &mut World, row: Row, area: &str, now: u64) -> Result<(), Box<Row>> {
    let at = place_of(world, &row, area, now).unwrap_or(Vec2::ZERO);
    let prepared = match world.prepare_prefab(&row.prefab, at) {
        Ok(prepared) => prepared,
        Err(err) => {
            if world
                .resource_mut::<Population>()
                .warned
                .insert(row.prefab.clone())
            {
                log::warn!("population: `{}`: {err}; its rows stay", row.prefab);
            }
            return Err(Box::new(row));
        }
    };
    let member = Member {
        key: row.key,
        home: row.home,
        schedule: row.schedule.clone(),
        activity: row.activity,
        until: row.until,
    };
    let entity = prepared
        .saved(world, Some(area))
        .with((member,))
        .spawn(world);
    if let Some(schedule) = row.schedule
        && let Some(mind) = world.get::<Mind>(entity)
        && mind.schedule() != Some(schedule.as_str())
    {
        let mind = Mind::new(mind.mind()).with_schedule(schedule);
        world.insert(entity, mind);
    }
    let Some(kept) = row.kept else {
        return Ok(());
    };
    let Kept {
        sim,
        space,
        stats,
        effects,
        body,
    } = *kept;
    if let Some(stats) = stats {
        world.insert(entity, stats);
    }
    if let Some(mut effects) = effects {
        // The prefab's own entries that are no sim statuses apply again,
        // as at its first spawn: the row ended theirs.
        let again: Vec<_> = world
            .get::<Effects>(entity)
            .map(|fresh| {
                fresh
                    .pending()
                    .iter()
                    .filter(|effect| {
                        !(sim.is_some()
                            && definition(world, effect).is_some_and(Effect::is_sim_status))
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        for effect in again {
            effects = effects.with(effect);
        }
        world.insert(entity, effects);
    }
    // The sites of the statuses it kept, on the body its prefab gives now.
    if let Some(kept) = body {
        let held: Vec<u64> = world
            .get::<Effects>(entity)
            .map(|effects| effects.instances().map(EffectInstance::serial).collect())
            .unwrap_or_default();
        if let Some(fresh) = world.get_mut::<crate::sim::Body>(entity) {
            fresh.adopt_sites(&kept, &held);
        }
    }
    if let Some(tags) = row.tags {
        world.insert(entity, Tags::new(tags));
    }
    if let Some(mut sim) = sim {
        sim.space = space.and_then(|space| space_of_ref(world, space));
        // Named by its flag while no pass has made the outdoors yet.
        sim.outdoors = space == Some(SpaceRef::Outdoors);
        world.insert(entity, sim);
        // Its catch-up runs it from its departure (§2.9).
        if let Some(departed) = row.departed {
            crate::sim::activity::arrived(world, entity, departed);
        }
    }
    Ok(())
}

/// The live space `space` names: the outdoors, or the saved space with
/// that save ID; `None` for one gone.
fn space_of_ref(world: &World, space: SpaceRef) -> Option<Entity> {
    world
        .query::<(Entity, &Space)>()
        .find(|&(entity, held)| match space {
            SpaceRef::Outdoors => held.is_outdoors(),
            SpaceRef::Id(id) => world
                .get::<Saved>(entity)
                .is_some_and(|saved| saved.id().0 == id),
        })
        .map(|(entity, _)| entity)
}

/// The load hook's part (§2.8), before the residents settle: `area`'s rows
/// made at its first load, then each promoted in key order, a row whose
/// prefab the World lacks staying.
pub(crate) fn promote_area(world: &mut World, area: &str) {
    if !world.has_resource::<Population>() {
        return;
    }
    let now = world_now(world).unwrap_or(0);
    if !world.resource::<Population>().generated.contains(area) {
        generate(world, area, now);
    }
    let rows = world.resource_mut::<Population>().take_area(area);
    for row in rows {
        if let Err(row) = promote_row(world, row, area, now) {
            world.resource_mut::<Population>().push(*row);
        }
    }
}

/// The restore hook: a key both live and a row keeps the live one, and
/// each live member's mind follows its schedule again, since a save holds
/// no mind.
fn on_restored(world: &mut World) {
    let live: Vec<(Entity, String, Option<String>)> = world
        .query::<(Entity, &Member)>()
        .map(|(entity, member)| (entity, member.key.clone(), member.schedule.clone()))
        .collect();
    for (entity, _, schedule) in &live {
        let Some(schedule) = schedule.clone() else {
            continue;
        };
        if let Some(mind) = world.get::<Mind>(*entity)
            && mind.schedule() != Some(schedule.as_str())
        {
            let mind = Mind::new(mind.mind()).with_schedule(schedule);
            world.insert(*entity, mind);
        }
    }
    let keys: BTreeSet<String> = live.into_iter().map(|(_, key, _)| key).collect();
    if let Some(table) = world.get_resource_mut::<Population>() {
        table.drop_keys(&keys);
    }
}

/// Population rows (redo 8.9's second part, §2.8): registers the
/// `populations` kind, the [`Population`] table (saved as `population`),
/// [`Member`] (saved as `member`) and the restore hook `kit.population`. Its
/// demotions and promotions run inside [`ResidentsPlugin`]'s area hooks,
/// which a World building it also builds. In
/// [`SimPlugins::set()`](crate::sim::SimPlugins::set) last.
///
/// [`ResidentsPlugin`]: crate::sim::ResidentsPlugin
#[derive(Debug, Clone, Copy, Default)]
pub struct PopulationPlugin;

impl Plugin for PopulationPlugin {
    fn build(&self, _: &mut Schedule, world: &mut World) {
        world.register_data_kind_with_assets::<PopulationEntry>(POPULATIONS, check_entry);
        world.register_saved_resource::<Population>(SAVE);
        world.register_saved::<Member>(MEMBER_SAVE);
        if !world.has_resource::<Population>() {
            world.insert_resource(Population::default());
        }
        on_restore(world, HOOK, on_restored);
        describe_populations(world);
    }
}

/// Describes the `populations` kind, its entry and its groups.
fn describe_populations(world: &mut World) {
    describe_kind(
        world,
        POPULATIONS,
        "A `populations` entry: an area's unnamed members by group, made at its first load and kept as rows while it is unloaded (redo 8.9's second part).",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            ENTRY,
            "A population: the area its members live in and their groups.",
        )
        .field(FieldDescription::new(
            "area",
            FieldType::Text,
            "the room its members live in, its rows made at its first load",
        ))
        .field(FieldDescription::new(
            "groups",
            FieldType::List(Box::new(FieldType::Shape(GROUP))),
            "1 to 32, counted across the area's entries in ID order for its members' keys, `<area>.<group>.<n>`",
        ))
        .sample(
            r#"{ "area": "green", "groups": [{ "prefab": "colonist", "count": 6, "home": "green.cottages" }] }"#,
        )
        .roundtrip(round_trip::<PopulationEntry>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            GROUP,
            "A population's group: members of one prefab, their home and the schedule their minds follow.",
        )
        .field(FieldDescription::new(
            "prefab",
            FieldType::Prefab,
            "each member's prefab, its values a new member's",
        ))
        .field(FieldDescription::new(
            "count",
            FieldType::U32 {
                min: Some(1),
                max: Some(MOST_COUNT),
            },
            "its members",
        ))
        .field(FieldDescription::new(
            "home",
            FieldType::Text,
            "`<area>.<place>`, a place of the entry's area, where a member stands when its schedule names no place there",
        ))
        .field(
            FieldDescription::new(
                "schedule",
                FieldType::Data(SCHEDULES),
                "the `schedules` entry its members' minds follow, a new member's activity its block's; none when left out",
            )
            .default("null"),
        )
        .sample(r#"{ "prefab": "colonist", "count": 6, "home": "green.cottages", "schedule": "colonist" }"#)
        .roundtrip(round_trip::<Group>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_population.rs"]
mod tests;
