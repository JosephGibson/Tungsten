//! Item instances (redo 8.1's second plan, PA-12, §4.6 of the ARPG design):
//! a base with its level, rarity, seed, rolled affixes, name and count, and
//! the world time it was made with its freshness (redo 8.9's second part,
//! §2.5), or a unique at its values (redo 8.7's second plan, §2.5); what a
//! game keeps on one and its condition (Sexton's step 8); the load's check
//! of one a prefab holds; and what one builds into, its name, its block
//! after its local lines and its global lines with their text.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use tungsten_core::save::SaveOptions;
use tungsten_core::{DataRegistry, MissingAsset, World};

use crate::build::uniques::{UNIQUES, Unique};
use crate::foundation::stats::valid_stat;
use crate::items::affix::{Affix, AffixKind, MAX_LEVEL, MAX_TIERS};
use crate::items::base::{
    BuiltLine, ItemBase, LocalTerm, MAX_STACK, MAX_VALUES, Spoils, WeaponBlock,
};
use crate::sim::clock::calendar_of;
use crate::sim::{Calendar, SimClock, SimSettings};

/// The most affixes an instance holds.
const MAX_AFFIXES: usize = 12;
/// The most words of an instance's own name.
const MAX_WORDS: usize = 4;
/// The most characters of a name's word.
const MAX_WORD: usize = 32;
/// The most names an instance's data holds.
const MAX_DATA: usize = 16;
/// The most characters of a string in an instance's data.
const MAX_DATA_TEXT: usize = 200;
/// The most entries of a list in an instance's data.
const MAX_DATA_LIST: usize = 32;
/// A world minute in world milliseconds.
const MINUTE_MS: u64 = 60_000;
/// A world hour in world milliseconds.
const HOUR_MS: f64 = 3_600_000.0;
/// The tier a unique rides an item's affix list at, as its one entry: no
/// affix has it.
const UNIQUE_TIER: u32 = 0;

/// One rolled affix of an instance: its `affixes` ID, its tier (1 the
/// lowest) and its rolled values, one a range of the tier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RolledAffixFields", into = "RolledAffixFields")]
pub struct RolledAffix {
    id: String,
    tier: u32,
    values: Vec<f32>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RolledAffixFields {
    id: String,
    tier: u32,
    values: Vec<f32>,
}

impl TryFrom<RolledAffixFields> for RolledAffix {
    type Error = String;

    fn try_from(fields: RolledAffixFields) -> Result<Self, Self::Error> {
        let tiers = u32::try_from(MAX_TIERS).unwrap_or(u32::MAX);
        if !(1..=tiers).contains(&fields.tier) {
            return Err(format!("tier: 1 to {tiers} (got {})", fields.tier));
        }
        if fields.values.is_empty() || fields.values.len() > MAX_VALUES {
            return Err(format!("values: 1 to {MAX_VALUES}"));
        }
        if let Some((i, value)) = fields
            .values
            .iter()
            .enumerate()
            .find(|(_, value)| !value.is_finite())
        {
            return Err(format!("values.{i}: must be finite (got {value})"));
        }
        Ok(Self {
            id: fields.id,
            tier: fields.tier,
            values: fields.values,
        })
    }
}

impl From<RolledAffix> for RolledAffixFields {
    fn from(affix: RolledAffix) -> Self {
        Self {
            id: affix.id,
            tier: affix.tier,
            values: affix.values,
        }
    }
}

impl RolledAffix {
    /// The affix `id` at tier `tier` (1 the lowest) with `values`.
    ///
    /// # Panics
    ///
    /// When the tier is outside 1 to 16, or the values are not 1 to 4
    /// finite numbers.
    #[must_use]
    #[track_caller]
    pub fn new(id: impl Into<String>, tier: u32, values: impl IntoIterator<Item = f32>) -> Self {
        let fields = RolledAffixFields {
            id: id.into(),
            tier,
            values: values.into_iter().collect(),
        };
        Self::try_from(fields).unwrap_or_else(|e| panic!("RolledAffix::new: {e}"))
    }

    /// Its `affixes` ID.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Its tier, 1 the lowest.
    #[must_use]
    pub fn tier(&self) -> u32 {
        self.tier
    }

    /// Its rolled values.
    #[must_use]
    pub fn values(&self) -> &[f32] {
        &self.values
    }
}

/// What an instance holds past its roll (Sexton's step 8), boxed and there
/// only past its default, so an item that holds none of it is a pointer
/// wider and allocates nothing.
#[derive(Debug, Clone, PartialEq)]
struct Own {
    /// How much of its lines it gives, 0 to 1.
    condition: f32,
    data: BTreeMap<String, Value>,
}

impl Default for Own {
    fn default() -> Self {
        Self {
            condition: whole(),
            data: BTreeMap::new(),
        }
    }
}

/// The condition of an item that has not worn down.
fn whole() -> f32 {
    1.0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_whole(condition: &f32) -> bool {
    *condition == whole()
}

/// Whether `condition` is one: 0 to 1.
fn check_condition(condition: f32) -> Result<(), String> {
    if (0.0..=1.0).contains(&condition) {
        Ok(())
    } else {
        Err(format!("0 to 1 (got {condition})"))
    }
}

impl Own {
    /// What an item holds for it: nothing at its default.
    fn boxed(self) -> Option<Box<Self>> {
        (self != Self::default()).then(|| Box::new(self))
    }
}

/// Whether `name` is one an instance's data holds a value under.
fn check_data_name(name: &str) -> Result<(), String> {
    if valid_stat(name) {
        Ok(())
    } else {
        Err(format!("data: `{name}` is not a name (`[a-z][a-z0-9_]*`)"))
    }
}

/// Whether an instance's data takes `value` under `name`: a name, and a
/// string, a number, a bool or a list of those, within their bounds. A
/// `null` would say what a missing name does, and an object's keys could be
/// the `-` a save's patch reads as its list of removed ones.
fn check_data(name: &str, value: &Value) -> Result<(), String> {
    fn plain(value: &Value) -> Result<(), String> {
        match value {
            Value::String(text) if text.chars().count() > MAX_DATA_TEXT => {
                Err(format!("at most {MAX_DATA_TEXT} characters"))
            }
            Value::String(_) | Value::Number(_) | Value::Bool(_) => Ok(()),
            _ => Err("a string, a number, a bool or a list of those".into()),
        }
    }
    check_data_name(name)?;
    let Value::Array(list) = value else {
        return plain(value).map_err(|why| format!("data.{name}: {why}"));
    };
    if list.len() > MAX_DATA_LIST {
        return Err(format!("data.{name}: a list of at most {MAX_DATA_LIST}"));
    }
    list.iter().enumerate().try_for_each(|(i, value)| {
        if value.is_array() {
            return Err(format!("data.{name}.{i}: a list holds no list"));
        }
        plain(value).map_err(|why| format!("data.{name}.{i}: {why}"))
    })
}

/// An item instance (§4.6 of the ARPG design): its uid (0 until a bag
/// first takes it), its `item_bases` ID, its level, rarity and seed, its
/// rolled affixes, the words of its own name, how many it stands for,
/// when it was made (`made`, a world minute plus one, 0 for none; redo
/// 8.9's second part, §2.5), written only when not 0, how far it has worn
/// down (`condition`), written only below 1, and what a game keeps on it
/// (`data`), written only when it keeps any.
///
/// ```json
/// { "uid": 9137, "base": "ashwood_wand", "level": 42, "rarity": "rare", "seed": "0x9e3779b97f4a7c15",
///   "affixes": [{ "id": "searing", "tier": 2, "values": [22] }],
///   "name": ["Ember", "Coil"] }
/// ```
///
/// A unique (redo 8.7's second plan, §2.5) names its `uniques` entry and
/// its rolled values in place of affixes, which it never holds:
///
/// ```json
/// { "uid": 9140, "base": "iron_band", "unique": "ashen_circlet", "level": 51, "rarity": "unique",
///   "seed": "0x51", "values": [18] }
/// ```
///
/// The parse holds the level to 1–100, the seed to a hex `u64`, at most 12
/// affixes and 4 words, a unique's values to at most 4 finite numbers,
/// the count to 1–9,999, its [condition](Item::condition) to 0–1, and its
/// [data](Item::data) to its bounds; a data item a prefix holds is checked
/// at load
/// against its base and affixes or its unique
/// ([`ItemsPlugin`](crate::ItemsPlugin)). A restored item is kept as
/// saved: what it names that the data lacks builds to nothing, warned once.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Item, RolledAffix};
///
/// let wand = Item::new("ashwood_wand")
///     .with_level(42)
///     .with_rarity("rare")
///     .with_affix(RolledAffix::new("searing", 2, [22.0]));
/// let data = serde_json::to_value(&wand).unwrap();
/// assert_eq!(data["affixes"][0]["values"], serde_json::json!([22.0]));
/// assert_eq!(serde_json::from_value::<Item>(data).unwrap(), wand);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ItemFields", into = "ItemFields")]
pub struct Item {
    uid: u32,
    base: String,
    level: u32,
    rarity: String,
    seed: u64,
    affixes: Vec<RolledAffix>,
    name: Vec<String>,
    count: u32,
    made: u32,
    own: Option<Box<Own>>,
}

/// An item as data writes it; `count` written past 1, `made` past 0,
/// `condition` below 1, `data` when it holds any, and a unique as `unique`
/// and `values` in place of `affixes`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemFields {
    #[serde(default)]
    uid: u32,
    base: String,
    #[serde(default = "first_level")]
    level: u32,
    #[serde(default = "normal")]
    rarity: String,
    #[serde(default = "zero_seed")]
    seed: String,
    #[serde(
        default,
        deserialize_with = "some_list",
        skip_serializing_if = "Option::is_none"
    )]
    affixes: Option<Vec<RolledAffix>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unique: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    values: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    name: Vec<String>,
    #[serde(default = "first_level", skip_serializing_if = "is_one")]
    count: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    made: u32,
    #[serde(default = "whole", skip_serializing_if = "is_whole")]
    condition: f32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    data: BTreeMap<String, Value>,
}

fn first_level() -> u32 {
    1
}

/// `affixes` as written: a list, never `null`; left out, none.
fn some_list<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<RolledAffix>>, D::Error> {
    Vec::deserialize(deserializer).map(Some)
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_one(count: &u32) -> bool {
    *count == 1
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(made: &u32) -> bool {
    *made == 0
}

fn normal() -> String {
    "normal".to_owned()
}

fn zero_seed() -> String {
    "0x0".to_owned()
}

/// `0x`-led hex digits as a `u64`.
fn parse_seed(text: &str) -> Option<u64> {
    let digits = text.strip_prefix("0x")?;
    if digits.is_empty() || digits.len() > 16 {
        return None;
    }
    u64::from_str_radix(digits, 16).ok()
}

/// Unique `id` at `values` as the one entry of an item's affix list, at
/// the unique tier: an ID, and at most 4 finite values.
fn unique_entry(id: String, values: Vec<f32>) -> Result<RolledAffix, String> {
    if id.is_empty() {
        return Err("unique: a `uniques` ID".into());
    }
    if values.len() > MAX_VALUES {
        return Err(format!("values: at most {MAX_VALUES}"));
    }
    if let Some((i, value)) = values
        .iter()
        .enumerate()
        .find(|(_, value)| !value.is_finite())
    {
        return Err(format!("values.{i}: must be finite (got {value})"));
    }
    Ok(RolledAffix {
        id,
        tier: UNIQUE_TIER,
        values,
    })
}

/// The unique an affix list stands for: its one entry, at the unique tier.
fn unique_of(affixes: &[RolledAffix]) -> Option<&RolledAffix> {
    match affixes {
        [only] if only.tier == UNIQUE_TIER => Some(only),
        _ => None,
    }
}

impl TryFrom<ItemFields> for Item {
    type Error = String;

    fn try_from(fields: ItemFields) -> Result<Self, Self::Error> {
        if fields.base.is_empty() {
            return Err("base: an `item_bases` ID".into());
        }
        if !(1..=MAX_LEVEL).contains(&fields.level) {
            return Err(format!("level: 1 to {MAX_LEVEL} (got {})", fields.level));
        }
        if !valid_stat(&fields.rarity) {
            return Err(format!(
                "rarity: `{}` is not a rarity name (`[a-z][a-z0-9_]*`)",
                fields.rarity
            ));
        }
        let Some(seed) = parse_seed(&fields.seed) else {
            return Err(format!(
                "seed: `{}` is not a hex u64 (`0x` and 1 to 16 digits)",
                fields.seed
            ));
        };
        let affixes = match (fields.unique, fields.values) {
            (Some(unique), Some(values)) => {
                if fields.affixes.is_some_and(|affixes| !affixes.is_empty()) {
                    return Err("affixes: a unique holds none; its lines are its unique's".into());
                }
                vec![unique_entry(unique, values)?]
            }
            (Some(_), None) => {
                return Err("unique: a unique writes its rolled `values` beside it".into());
            }
            (None, Some(_)) => {
                return Err(
                    "values: an item's own values are a unique's, which `unique` names".into(),
                );
            }
            (None, None) => {
                let affixes = fields.affixes.unwrap_or_default();
                if affixes.len() > MAX_AFFIXES {
                    return Err(format!("affixes: at most {MAX_AFFIXES}"));
                }
                affixes
            }
        };
        if fields.name.len() > MAX_WORDS {
            return Err(format!("name: at most {MAX_WORDS} words"));
        }
        for (i, word) in fields.name.iter().enumerate() {
            if word.is_empty() || word.chars().count() > MAX_WORD || word.contains(' ') {
                return Err(format!(
                    "name.{i}: a word of 1 to {MAX_WORD} characters, no space"
                ));
            }
        }
        if !(1..=MAX_STACK).contains(&fields.count) {
            return Err(format!("count: 1 to {MAX_STACK} (got {})", fields.count));
        }
        check_condition(fields.condition).map_err(|why| format!("condition: {why}"))?;
        if fields.data.len() > MAX_DATA {
            return Err(format!("data: at most {MAX_DATA} names"));
        }
        for (name, value) in &fields.data {
            check_data(name, value)?;
        }
        Ok(Self {
            uid: fields.uid,
            base: fields.base,
            level: fields.level,
            rarity: fields.rarity,
            seed,
            affixes,
            name: fields.name,
            count: fields.count,
            made: fields.made,
            own: Own {
                condition: fields.condition,
                data: fields.data,
            }
            .boxed(),
        })
    }
}

impl From<Item> for ItemFields {
    fn from(item: Item) -> Self {
        let (affixes, unique, values) = if unique_of(&item.affixes).is_some() {
            let entry = item
                .affixes
                .into_iter()
                .next()
                .expect("a unique's one entry");
            (None, Some(entry.id), Some(entry.values))
        } else {
            (Some(item.affixes), None, None)
        };
        let own = item.own.map_or_else(Own::default, |own| *own);
        Self {
            uid: item.uid,
            base: item.base,
            level: item.level,
            rarity: item.rarity,
            seed: format!("{:#x}", item.seed),
            affixes,
            unique,
            values,
            name: item.name,
            count: item.count,
            made: item.made,
            condition: own.condition,
            data: own.data,
        }
    }
}

impl Item {
    /// One of base `base`: level 1, `normal`, seed 0, no affixes, its
    /// base's name, uid 0, made never, whole, no data.
    #[must_use]
    pub fn new(base: impl Into<String>) -> Self {
        Self {
            uid: 0,
            base: base.into(),
            level: 1,
            rarity: normal(),
            seed: 0,
            affixes: Vec::new(),
            name: Vec::new(),
            count: 1,
            made: 0,
            own: None,
        }
    }

    /// At item level `level`.
    ///
    /// # Panics
    ///
    /// When `level` is outside 1 to 100.
    #[must_use]
    #[track_caller]
    pub fn with_level(mut self, level: u32) -> Self {
        assert!(
            (1..=MAX_LEVEL).contains(&level),
            "Item::with_level: 1 to {MAX_LEVEL} (got {level})"
        );
        self.level = level;
        self
    }

    /// Of rarity `rarity`, a name.
    ///
    /// # Panics
    ///
    /// When `rarity` is not `[a-z][a-z0-9_]*`.
    #[must_use]
    #[track_caller]
    pub fn with_rarity(mut self, rarity: impl Into<String>) -> Self {
        let rarity = rarity.into();
        assert!(
            valid_stat(&rarity),
            "Item::with_rarity: `{rarity}` is not a rarity name"
        );
        self.rarity = rarity;
        self
    }

    /// With seed `seed`, kept for 8.7's reroll.
    #[must_use]
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// With `affix` after its others.
    ///
    /// # Panics
    ///
    /// When the item holds 12 affixes, or is a unique.
    #[must_use]
    #[track_caller]
    pub fn with_affix(mut self, affix: RolledAffix) -> Self {
        assert!(
            self.unique().is_none(),
            "Item::with_affix: a unique holds no affixes"
        );
        assert!(
            self.affixes.len() < MAX_AFFIXES,
            "Item::with_affix: at most {MAX_AFFIXES} affixes"
        );
        self.affixes.push(affix);
        self
    }

    /// The unique `unique`, a `uniques` ID, at `values`, its rolled values,
    /// one a range of the unique (redo 8.7's second plan, §2.5), in place
    /// of any unique it was. It holds no affixes: in memory it rides the
    /// affix list as its one entry, and its saved form writes `unique` and
    /// `values`.
    ///
    /// # Panics
    ///
    /// When the item holds affixes, the ID is empty, or the values are
    /// more than 4 or not finite.
    #[must_use]
    #[track_caller]
    pub fn with_unique(
        mut self,
        unique: impl Into<String>,
        values: impl IntoIterator<Item = f32>,
    ) -> Self {
        assert!(
            self.affixes().is_empty(),
            "Item::with_unique: a unique holds no affixes"
        );
        let entry = unique_entry(unique.into(), values.into_iter().collect())
            .unwrap_or_else(|e| panic!("Item::with_unique: {e}"));
        self.affixes = vec![entry];
        self
    }

    /// Named by `words`, in place of its base's name.
    ///
    /// # Panics
    ///
    /// When there are more than 4 words, or a word is empty, past 32
    /// characters or holds a space.
    #[must_use]
    #[track_caller]
    pub fn with_name<S: Into<String>>(mut self, words: impl IntoIterator<Item = S>) -> Self {
        let words: Vec<String> = words.into_iter().map(Into::into).collect();
        assert!(
            words.len() <= MAX_WORDS
                && words.iter().all(|word| {
                    !word.is_empty() && word.chars().count() <= MAX_WORD && !word.contains(' ')
                }),
            "Item::with_name: at most {MAX_WORDS} words of 1 to {MAX_WORD} characters"
        );
        self.name = words;
        self
    }

    /// Standing for `count` of its base, stacked in one cell.
    ///
    /// # Panics
    ///
    /// When `count` is outside 1 to 9,999.
    #[must_use]
    #[track_caller]
    pub fn with_count(mut self, count: u32) -> Self {
        assert!(
            (1..=MAX_STACK).contains(&count),
            "Item::with_count: 1 to {MAX_STACK} (got {count})"
        );
        self.count = count;
        self
    }

    /// Made at `made`, a world minute plus one; 0 for never (redo 8.9's
    /// second part, §2.5).
    #[must_use]
    pub fn with_made(mut self, made: u32) -> Self {
        self.made = made;
        self
    }

    /// At `condition`, how much of its lines it [gives](Self::condition).
    ///
    /// # Panics
    ///
    /// Past 0–1.
    #[must_use]
    #[track_caller]
    pub fn with_condition(mut self, condition: f32) -> Self {
        check_condition(condition).unwrap_or_else(|e| panic!("Item::with_condition: {e}"));
        self.set_condition(condition);
        self
    }

    /// Keeping `value` under `name` in its [data](Self::data), in place of
    /// what it kept there.
    ///
    /// # Panics
    ///
    /// When the name is not `[a-z][a-z0-9_]*`, the data does not hold such a
    /// value, or it holds 16 other names.
    #[must_use]
    #[track_caller]
    pub fn with_data(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.set_data(name, Some(value.into()))
            .unwrap_or_else(|e| panic!("Item::with_data: {e}"));
        self
    }

    /// Its uid: 0 until a bag first takes it.
    #[must_use]
    pub fn uid(&self) -> u32 {
        self.uid
    }

    /// Its `item_bases` ID.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Its item level.
    #[must_use]
    pub fn level(&self) -> u32 {
        self.level
    }

    /// Its rarity's name.
    #[must_use]
    pub fn rarity(&self) -> &str {
        &self.rarity
    }

    /// Its seed.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Its rolled affixes, in order; none on a unique.
    #[must_use]
    pub fn affixes(&self) -> &[RolledAffix] {
        if unique_of(&self.affixes).is_some() {
            &[]
        } else {
            &self.affixes
        }
    }

    /// The unique it is, its `uniques` ID and rolled values, when it is one
    /// (redo 8.7's second plan, §2.5).
    #[must_use]
    pub fn unique(&self) -> Option<(&str, &[f32])> {
        unique_of(&self.affixes).map(|entry| (entry.id.as_str(), entry.values.as_slice()))
    }

    /// The words of its own name; none: its base's name.
    pub fn name_words(&self) -> impl Iterator<Item = &str> {
        self.name.iter().map(String::as_str)
    }

    /// How many it stands for.
    #[must_use]
    pub fn count(&self) -> u32 {
        self.count
    }

    /// When it was made: the world minute plus one, 0 when it never was
    /// stamped (redo 8.9's second part, §2.5).
    #[must_use]
    pub fn made(&self) -> u32 {
        self.made
    }

    /// How much of its lines it gives, 0 to 1 (Sexton's step 8): 1 for one
    /// that has not worn down. What wears it down or mends it is the game's,
    /// by [`with_condition`](Self::with_condition) and, for an item a bag
    /// holds, [`set_item_condition`](crate::set_item_condition).
    ///
    /// At `c` each line it builds into, implicit ones and those that fold
    /// into its weapon block included, gives `c` of what it adds, and a
    /// `mul` goes `c` of its way from 1; an `override` stands whole, and an
    /// `add` to a stat that counts whole things (`projectile_count`,
    /// `pierce`, `repeats`, `chain`, `fork`) goes on to the next whole number
    /// away from 0, never past its full value, so a lone `+1` stands until
    /// the item is worn out. A line's text shows what it gives. At 0 the item
    /// gives no line and its block is its base's own. What its base is, its
    /// block's own numbers, its grants, a unique's handler and its `use`
    /// list, stands at any condition.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_kit::Item;
    ///
    /// let arm = Item::new("brass_arm");
    /// assert_eq!(arm.condition(), 1.0);
    /// let worn = arm.with_condition(0.4);
    /// assert!(!worn.stacks_with(&Item::new("brass_arm")), "worn down");
    /// ```
    #[must_use]
    pub fn condition(&self) -> f32 {
        self.own.as_ref().map_or_else(whole, |own| own.condition)
    }

    /// What a game keeps on it under `name` (Sexton's step 8): the name of
    /// the donor an arm came from, a seed, a label. At most 16 names
    /// (`[a-z][a-z0-9_]*`), each a string of at most 200 characters, a
    /// number, a bool or a list of at most 32 of those. The kit reads none
    /// of it, and keeps it with the item: in a bag, worn, on the ground,
    /// carried and through a save. Written there by
    /// [`with_data`](Self::with_data) and, for an item a bag holds,
    /// [`set_item_data`](crate::set_item_data).
    ///
    /// A whole number or a short decimal comes back from a save as it was
    /// written; a long fraction may come back one bit off, and its item then
    /// no longer [stacks](Self::stacks_with) with one that kept it, so keep
    /// such a one as a string.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_kit::Item;
    ///
    /// let arm = Item::new("brass_arm").with_data("donor", "Tobin Reed");
    /// assert_eq!(arm.data("donor").and_then(|donor| donor.as_str()), Some("Tobin Reed"));
    /// assert!(!arm.stacks_with(&Item::new("brass_arm")), "an arm with a past");
    /// ```
    #[must_use]
    pub fn data(&self, name: &str) -> Option<&Value> {
        self.own.as_ref()?.data.get(name)
    }

    /// What a game keeps on it, each name and value, by name.
    pub fn data_entries(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.own
            .iter()
            .flat_map(|own| &own.data)
            .map(|(name, value)| (name.as_str(), value))
    }

    /// Whether it stacks with `other`: the same base, level, rarity,
    /// condition and data, value for value, and neither is a unique or has
    /// affixes or a name of its own, whenever each was made.
    #[must_use]
    pub fn stacks_with(&self, other: &Item) -> bool {
        self.unique().is_none()
            && other.unique().is_none()
            && self.base == other.base
            && self.level == other.level
            && self.rarity == other.rarity
            && self.affixes.is_empty()
            && other.affixes.is_empty()
            && self.name.is_empty()
            && other.name.is_empty()
            && self.own == other.own
    }

    /// Sets its condition, held to 0–1.
    pub(crate) fn set_condition(&mut self, condition: f32) {
        let mut own = self.own.take().map_or_else(Own::default, |own| *own);
        own.condition = condition.clamp(0.0, 1.0);
        self.own = own.boxed();
    }

    /// Writes `value` under `name` in its data, or removes that name for
    /// `None`; an error, the item as it was, for one the data does not hold.
    pub(crate) fn set_data(&mut self, name: &str, value: Option<Value>) -> Result<(), String> {
        if let Some(value) = &value {
            check_data(name, value)?;
            if self.data(name).is_none() && self.data_entries().count() == MAX_DATA {
                return Err(format!("data: at most {MAX_DATA} names"));
            }
        } else {
            check_data_name(name)?;
        }
        let mut own = self.own.take().map_or_else(Own::default, |own| *own);
        match value {
            Some(value) => own.data.insert(name.to_owned(), value),
            None => own.data.remove(name),
        };
        self.own = own.boxed();
        Ok(())
    }

    pub(crate) fn set_uid(&mut self, uid: u32) {
        self.uid = uid;
    }

    pub(crate) fn set_count(&mut self, count: u32) {
        self.count = count;
    }

    /// Merged with a stack made at `made`: as old as its older part (redo
    /// 8.9's second part, Q8), a part never stamped counting for none.
    pub(crate) fn keep_older(&mut self, made: u32) {
        if self.made == 0 || (made != 0 && made < self.made) {
            self.made = made;
        }
    }
}

/// The save options of a component that holds items, `inventory`,
/// `ground_item` and `hauling`: version 2, whose items may keep data and be
/// worn down (Sexton's step 8). A version 1 value says neither, which
/// version 2 reads as none and whole, so its step passes it on; a build
/// before it refuses the newer version whole, not a field it does not know.
pub(crate) fn saved_items<T: Serialize + DeserializeOwned + 'static>() -> SaveOptions<T> {
    SaveOptions::new().version(2).step(1, Ok)
}

/// The `made` an item takes now (redo 8.9's second part, §2.5): the
/// [`SimClock`]'s world minute plus one, or, before its first step, as a
/// scene's items are made, the minute of the calendar's start, where that
/// step sets it; `None` without a clock.
fn made_now(world: &World) -> Option<u32> {
    let clock = world.get_resource::<SimClock>()?;
    let now = if clock.started() {
        clock.now()
    } else {
        let named = world
            .get_resource::<SimSettings>()
            .and_then(|settings| settings.calendar.as_deref());
        calendar_of(world, named).map_or_else(|| Calendar::default().start_ms(), Calendar::start_ms)
    };
    Some(u32::try_from(now / MINUTE_MS).map_or(u32::MAX, |minute| minute.saturating_add(1)))
}

/// Stamps `item` made now (redo 8.9's second part, §2.5) when its base
/// spoils, it was never stamped and the World has a clock: when a bag
/// first takes it, a scene's bag spawns with it or it first lands on the
/// ground.
pub(crate) fn stamp(world: &World, item: &mut Item) {
    if item.made != 0 {
        return;
    }
    let spoils = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<ItemBase>(&item.base))
        .is_some_and(|base| base.spoils().is_some());
    if spoils && let Some(made) = made_now(world) {
        item.made = made;
    }
}

/// How fresh `item` is (redo 8.9's second part, §2.5): 1 when it was made,
/// falling to 0 at its base's `spoils` hours of world time, in closed form,
/// `max(0, 1 − (now − made) / hours)` by the [`SimClock`], its age read
/// from the start of the world minute it was made; 1 for an item never
/// stamped or in a World with no clock; `None` when its base does not
/// spoil or the data lacks it.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, World};
/// use tungsten_kit::{Item, ItemBase, freshness};
///
/// let mut world = World::new();
/// let mut data = DataRegistry::new();
/// data.register::<ItemBase>("item_bases");
/// let bread: ItemBase = serde_json::from_str(
///     r#"{ "name": "Bread", "icon": "bread", "spoils": { "hours": 72 } }"#,
/// )
/// .unwrap();
/// data.insert("bread", bread);
/// world.insert_resource(data);
/// assert_eq!(freshness(&world, &Item::new("bread")), Some(1.0), "never stamped");
/// assert_eq!(freshness(&world, &Item::new("stone")), None);
/// ```
#[must_use]
pub fn freshness(world: &World, item: &Item) -> Option<f32> {
    let spoils = world
        .get_resource::<DataRegistry>()?
        .get::<ItemBase>(&item.base)?
        .spoils()?;
    Some(fresh(world, item, spoils))
}

/// `item`'s freshness under `spoils`.
pub(crate) fn fresh(world: &World, item: &Item, spoils: &Spoils) -> f32 {
    let Some(now) = world.get_resource::<SimClock>().map(SimClock::now) else {
        return 1.0;
    };
    if item.made == 0 {
        return 1.0;
    }
    let age = now as f64 - f64::from(item.made - 1) * MINUTE_MS as f64;
    (1.0 - age / (f64::from(spoils.hours()) * HOUR_MS)).clamp(0.0, 1.0) as f32
}

/// The load's check of an item data holds, at `field`: its base and each
/// affix known, each tier there at or below the item's level, one value a
/// range, each inside its range on the tier's step, no group twice, a
/// local line only on a base with a block, and the count within the base's
/// stack; a unique's as [`check_unique_item`] reads it.
pub(crate) fn check_item(world: &World, field: &str, item: &Item) -> Result<(), MissingAsset> {
    let Some(data) = world.get_resource::<DataRegistry>() else {
        return Ok(());
    };
    let Some(base) = data.get::<ItemBase>(&item.base) else {
        return Err(MissingAsset::new(
            format!("{field}.base"),
            "item base",
            item.base.as_str(),
        ));
    };
    if item.count > base.stack() {
        return Err(MissingAsset::new(
            format!("{field}.count"),
            "count within its base's stack",
            item.count.to_string(),
        ));
    }
    if let Some((id, values)) = item.unique() {
        return check_unique_item(data, field, item, id, values);
    }
    let mut groups = BTreeSet::new();
    for (i, rolled) in item.affixes.iter().enumerate() {
        let at = format!("{field}.affixes.{i}");
        let Some(affix) = data.get::<Affix>(&rolled.id) else {
            return Err(MissingAsset::new(
                format!("{at}.id"),
                "affix",
                rolled.id.as_str(),
            ));
        };
        let tier = usize::try_from(rolled.tier)
            .ok()
            .and_then(|tier| tier.checked_sub(1))
            .and_then(|i| affix.tiers().get(i));
        let Some(tier) = tier.filter(|tier| tier.level() <= item.level) else {
            return Err(MissingAsset::new(
                format!("{at}.tier"),
                "affix tier at or below the item's level",
                rolled.tier.to_string(),
            ));
        };
        if rolled.values.len() != tier.values().len() {
            return Err(MissingAsset::new(
                format!("{at}.values"),
                "one value a range of the tier",
                rolled.values.len().to_string(),
            ));
        }
        for (j, value) in rolled.values.iter().enumerate() {
            if !tier.holds(j, *value) {
                return Err(MissingAsset::new(
                    format!("{at}.values.{j}"),
                    "value inside its range, on its step",
                    value.to_string(),
                ));
            }
        }
        if !groups.insert(affix.group()) {
            return Err(MissingAsset::new(
                format!("{at}.id"),
                "affix of a group the item has not",
                rolled.id.as_str(),
            ));
        }
        if affix.has_local() && base.weapon().is_none() {
            return Err(MissingAsset::new(
                format!("{at}.id"),
                "affix whose local lines fold into a weapon block",
                rolled.id.as_str(),
            ));
        }
    }
    Ok(())
}

/// The load's check of unique item `item`, unique `id` at `values` (redo
/// 8.7's second plan, §2.5): the `uniques` kind registered, by
/// [`ItemGenPlugin`](crate::build::ItemGenPlugin), the unique known, its
/// base the item's, the item's level at or above the unique's, and one
/// value a range of the unique, each inside it on its step.
fn check_unique_item(
    data: &DataRegistry,
    field: &str,
    item: &Item,
    id: &str,
    values: &[f32],
) -> Result<(), MissingAsset> {
    if !data.contains_kind(UNIQUES) {
        return Err(MissingAsset::new(
            format!("{field}.unique"),
            "kind of ItemGenPlugin (BuildPlugins::set)",
            UNIQUES,
        ));
    }
    let Some(unique) = data.get::<Unique>(id) else {
        return Err(MissingAsset::new(format!("{field}.unique"), "unique", id));
    };
    if unique.base() != item.base {
        return Err(MissingAsset::new(
            format!("{field}.base"),
            "base of its unique",
            item.base.as_str(),
        ));
    }
    if item.level < unique.level() {
        return Err(MissingAsset::new(
            format!("{field}.level"),
            "item level at or above its unique's",
            item.level.to_string(),
        ));
    }
    if values.len() != unique.values().len() {
        return Err(MissingAsset::new(
            format!("{field}.values"),
            "one value a range of the unique",
            values.len().to_string(),
        ));
    }
    for (j, value) in values.iter().enumerate() {
        if !unique.holds(j, *value) {
            return Err(MissingAsset::new(
                format!("{field}.values.{j}"),
                "value inside its range, on its step",
                value.to_string(),
            ));
        }
    }
    Ok(())
}

/// The warnings a build gave, by what it could not read: a World resource
/// [`ItemsPlugin`](crate::ItemsPlugin) inserts, so each warns once.
#[derive(Debug, Default)]
pub(crate) struct ItemWarnings(RefCell<BTreeSet<String>>);

impl ItemWarnings {
    /// How many distinct warnings were given.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.0.borrow().len()
    }
}

/// Warns `message` once a `key`, else every time in a World without
/// [`ItemWarnings`].
fn warn_once(world: &World, key: String, message: impl FnOnce() -> String) {
    let fresh = world
        .get_resource::<ItemWarnings>()
        .is_none_or(|warnings| warnings.0.borrow_mut().insert(key));
    if fresh {
        log::warn!("{}", message());
    }
}

/// What an item builds into from the data of the day: its name, its
/// rarity, its block after its local lines, and its global lines in order,
/// the base's implicit lines and then its unique's or each affix's at its
/// values, each with its text.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltItem {
    name: String,
    rarity: String,
    known: bool,
    block: Option<WeaponBlock>,
    lines: Vec<BuiltLine>,
}

impl BuiltItem {
    /// Its name: its own words; else its unique's name; else its first
    /// named prefix's name, its base's name and its first named suffix's
    /// (redo 8.7's second plan); else its base's name, or its base's ID
    /// when the data lacks the base.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its rarity's name.
    #[must_use]
    pub fn rarity(&self) -> &str {
        &self.rarity
    }

    /// Whether the data holds its base.
    #[must_use]
    pub fn known(&self) -> bool {
        self.known
    }

    /// Its weapon block after its local lines, when its base has one.
    #[must_use]
    pub fn block(&self) -> Option<&WeaponBlock> {
        self.block.as_ref()
    }

    /// Its global lines, in order.
    #[must_use]
    pub fn lines(&self) -> &[BuiltLine] {
        &self.lines
    }
}

/// What `item` builds into from `world`'s data (§2.3 of the plan): `None`
/// in a World with no data registry. A base the data lacks leaves the item
/// shown by its base ID with no block or lines; a unique, an affix, a tier
/// or a line the data or the saved values cannot fill leaves those lines
/// out, a gone unique showing its base's name; each warned once. Each line
/// gives what the item's [condition](Item::condition) leaves of it, and an
/// item worn out gives none.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, World};
/// use tungsten_kit::{Item, ItemBase, ItemsPlugin, built};
///
/// let mut world = World::new();
/// let mut schedule = tungsten_core::Schedule::new();
/// tungsten_core::Plugin::build(&ItemsPlugin, &mut schedule, &mut world);
/// let hood: ItemBase = serde_json::from_str(
///     r#"{ "name": "Oilskin Hood", "icon": "hood", "slot": "hood",
///          "implicit": [{ "stat": "move_speed", "modifier": { "pct": -0.05 } }] }"#,
/// )
/// .unwrap();
/// world.resource_mut::<DataRegistry>().insert("oilskin_hood", hood);
/// let built = built(&world, &Item::new("oilskin_hood")).unwrap();
/// assert_eq!(built.name(), "Oilskin Hood");
/// assert_eq!(built.lines()[0].text(), "-5% move_speed");
/// ```
#[must_use]
pub fn built(world: &World, item: &Item) -> Option<BuiltItem> {
    let data = world.get_resource::<DataRegistry>()?;
    let own_name = (!item.name.is_empty()).then(|| item.name.join(" "));
    let Some(base) = data.get::<ItemBase>(&item.base) else {
        warn_once(world, format!("base:{}", item.base), || {
            format!(
                "item `{}`: its base is gone from the data; it shows by its base ID with no lines",
                item.base
            )
        });
        return Some(BuiltItem {
            name: own_name.unwrap_or_else(|| item.base.clone()),
            rarity: item.rarity.clone(),
            known: false,
            block: None,
            lines: Vec::new(),
        });
    };
    let mut terms: Vec<LocalTerm> = Vec::new();
    let mut lines = Vec::new();
    let condition = item.condition();
    let mut take = |line: &crate::items::base::ItemLine, values: &[f32], key: String| {
        if condition == 0.0 {
            return;
        }
        if line.is_local() {
            if base.weapon().is_none() {
                warn_once(world, key.clone(), || {
                    format!(
                        "item line {key}: a local line on a base with no weapon block; left out"
                    )
                });
            } else if let Some(term) = line.local_term(values, condition) {
                terms.push(term);
            } else {
                warn_once(world, key.clone(), || {
                    format!("item line {key}: its saved values do not fill it; left out")
                });
            }
        } else if let Some(built) = line.build_at(values, condition) {
            lines.push(built);
        } else {
            warn_once(world, key.clone(), || {
                format!("item line {key}: its saved values do not fill it; left out")
            });
        }
    };
    for (i, line) in base.implicit().iter().enumerate() {
        take(line, &[], format!("{}/implicit.{i}", item.base));
    }
    let mut unique_name = None;
    if let Some((id, values)) = item.unique() {
        if let Some(unique) = data.get::<Unique>(id) {
            for (j, line) in unique.lines().iter().enumerate() {
                take(line, values, format!("{id}/lines.{j}"));
            }
            unique_name = Some(unique.name().to_owned());
        } else {
            warn_once(world, format!("unique:{id}"), || {
                format!(
                    "unique `{id}`: gone from the data; its lines are left out and it shows its base's name"
                )
            });
        }
    }
    for rolled in item.affixes() {
        let Some(affix) = data.get::<Affix>(&rolled.id) else {
            warn_once(world, format!("affix:{}", rolled.id), || {
                format!(
                    "affix `{}`: gone from the data; its lines are left out",
                    rolled.id
                )
            });
            continue;
        };
        let tiers = affix.tiers().len();
        if usize::try_from(rolled.tier).map_or(true, |tier| tier == 0 || tier > tiers) {
            warn_once(world, format!("tier:{}/{}", rolled.id, rolled.tier), || {
                format!(
                    "affix `{}`: tier {} is gone from the data; its lines are left out",
                    rolled.id, rolled.tier
                )
            });
            continue;
        }
        for (j, line) in affix.lines().iter().enumerate() {
            take(line, &rolled.values, format!("{}/lines.{j}", rolled.id));
        }
    }
    let block = base.weapon().map(|block| block.folded(&terms));
    let name = own_name
        .or(unique_name)
        .or_else(|| affix_name(data, item, base.name()))
        .unwrap_or_else(|| base.name().to_owned());
    Some(BuiltItem {
        name,
        rarity: item.rarity.clone(),
        known: true,
        block,
        lines,
    })
}

/// An item's name from its affixes' (redo 8.7's second plan, §2.3): its
/// first named prefix's, its base's name and its first named suffix's;
/// `None` when no affix the data holds has a name.
fn affix_name(data: &DataRegistry, item: &Item, base: &str) -> Option<String> {
    let named = |kind: AffixKind| {
        item.affixes().iter().find_map(|rolled| {
            data.get::<Affix>(&rolled.id)
                .filter(|affix| affix.kind() == kind)
                .and_then(Affix::name)
        })
    };
    match (named(AffixKind::Prefix), named(AffixKind::Suffix)) {
        (None, None) => None,
        (prefix, suffix) => Some(
            [prefix, Some(base), suffix]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" "),
        ),
    }
}

#[cfg(test)]
#[path = "../tests/item.rs"]
mod tests;
