//! Affixes (redo 8.1's second plan, PA-12): the `affixes` kind, each a
//! prefix or suffix of a group with its weights by base tag, its tiers of
//! value ranges by item level and the lines its rolled values fill. 8.7's
//! roll reads the weights; an instance names its affixes by ID, tier and
//! values.

use serde::{Deserialize, Serialize};
use tungsten_core::{MissingAsset, World};

use crate::foundation::stats::valid_stat;
use crate::foundation::tags::{check_declared, valid_tag};
use crate::items::base::{ItemLine, MAX_LINES, MAX_VALUES};

/// The data kind.
pub(crate) const AFFIXES: &str = "affixes";
/// The most weights and tiers an affix holds.
const MAX_WEIGHTS: usize = 16;
/// The most tiers an affix holds.
pub(crate) const MAX_TIERS: usize = 16;
/// The highest item level.
pub(crate) const MAX_LEVEL: u32 = 100;
/// How far a value may sit off its step and still be on it, as a share of
/// the step.
const STEP_SLACK: f32 = 1e-3;
/// The most bytes of an affix's name.
const MAX_NAME: usize = 32;
/// The most values one range of a tier rolls (redo 8.7's second plan).
const MAX_POSITIONS: u64 = 10_000;

/// Where an affix goes on an item's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AffixKind {
    /// Before the base's name.
    Prefix,
    /// After it.
    Suffix,
}

/// An affix's weight for bases carrying a tag: 8.7's roll takes the first
/// entry whose tag a base carries; none, or 0, leaves the affix out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AffixWeightFields", into = "AffixWeightFields")]
pub struct AffixWeight {
    tag: String,
    weight: f32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AffixWeightFields {
    tag: String,
    #[serde(deserialize_with = "crate::foundation::non_negative")]
    weight: f32,
}

impl TryFrom<AffixWeightFields> for AffixWeight {
    type Error = String;

    fn try_from(fields: AffixWeightFields) -> Result<Self, Self::Error> {
        if !valid_tag(&fields.tag) {
            return Err(format!(
                "tag: `{}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)",
                fields.tag
            ));
        }
        Ok(Self {
            tag: fields.tag,
            weight: fields.weight,
        })
    }
}

impl From<AffixWeight> for AffixWeightFields {
    fn from(weight: AffixWeight) -> Self {
        Self {
            tag: weight.tag,
            weight: weight.weight,
        }
    }
}

impl AffixWeight {
    /// The base tag it weighs.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// Its weight, at least 0.
    #[must_use]
    pub fn weight(&self) -> f32 {
        self.weight
    }
}

/// One tier of an affix: the least item level that rolls it, its weight
/// among the affix's tiers, its value ranges and the step a value lands
/// on. A range rolls at most 10,000 values, each of which, stored as an
/// `f32`, still lands on its step, or the parse refuses it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AffixTierFields", into = "AffixTierFields")]
pub struct AffixTier {
    level: u32,
    weight: f32,
    values: Vec<[f32; 2]>,
    step: f32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AffixTierFields {
    level: u32,
    #[serde(deserialize_with = "crate::foundation::positive")]
    weight: f32,
    values: Vec<[f32; 2]>,
    #[serde(
        default = "unit_step",
        deserialize_with = "crate::foundation::positive"
    )]
    step: f32,
}

fn unit_step() -> f32 {
    1.0
}

impl TryFrom<AffixTierFields> for AffixTier {
    type Error = String;

    fn try_from(fields: AffixTierFields) -> Result<Self, Self::Error> {
        if !(1..=MAX_LEVEL).contains(&fields.level) {
            return Err(format!("level: 1 to {MAX_LEVEL} (got {})", fields.level));
        }
        if fields.values.is_empty() || fields.values.len() > MAX_VALUES {
            return Err(format!("values: 1 to {MAX_VALUES} ranges"));
        }
        check_ranges(&fields.values, fields.step)?;
        Ok(Self {
            level: fields.level,
            weight: fields.weight,
            values: fields.values,
            step: fields.step,
        })
    }
}

/// Checks `ranges` on `step`, a positive number (redo 8.7's second plan,
/// an affix tier's and a unique's): each finite with min <= max, rolling
/// at most 10,000 values, each of which, stored as its nearest `f32`,
/// still lands on its step inside its range, so every value a roll draws
/// holds.
pub(crate) fn check_ranges(ranges: &[[f32; 2]], step: f32) -> Result<(), String> {
    for (i, &[min, max]) in ranges.iter().enumerate() {
        if !(min.is_finite() && max.is_finite() && min <= max) {
            return Err(format!(
                "values.{i}: [{min}, {max}] is not a range with min <= max"
            ));
        }
        let positions = range_positions([min, max], step);
        if positions > MAX_POSITIONS {
            return Err(format!(
                "values.{i}: [{min}, {max}] on a step of {step} rolls {positions} values, past {MAX_POSITIONS}"
            ));
        }
        if let Some(k) =
            (0..positions).find(|&k| !range_holds([min, max], step, position(min, step, k)))
        {
            return Err(format!(
                "values.{i}: [{min}, {max}] on a step of {step}: its value {k} stores as {}, off its step",
                position(min, step, k)
            ));
        }
    }
    Ok(())
}

/// Whether `value` lies in `range` on `step`, within the step's slack.
pub(crate) fn range_holds([min, max]: [f32; 2], step: f32, value: f32) -> bool {
    if !(value.is_finite() && min <= value && value <= max) {
        return false;
    }
    let steps = (value - min) / step;
    (steps - steps.round()).abs() <= STEP_SLACK
}

/// How many values `range` rolls on `step`: its width in steps, floored
/// within the step's slack, plus one, saturating.
pub(crate) fn range_positions([min, max]: [f32; 2], step: f32) -> u64 {
    let width = (f64::from(max) - f64::from(min)) / f64::from(step) + f64::from(STEP_SLACK);
    // `as` saturates a width past u64's range; the cap refuses it.
    (width.floor() as u64).saturating_add(1)
}

/// `range`'s value on `step` at a draw `u` in `[0, 1)` (redo 8.7's second
/// plan, §2.4): `min + floor(u × n) × step` over its `n` values, in `f64`,
/// stored as the nearest `f32`.
pub(crate) fn range_value(range: [f32; 2], step: f32, u: f32) -> f32 {
    let n = range_positions(range, step);
    let k = ((f64::from(u) * n as f64).floor() as u64).min(n.saturating_sub(1));
    position(range[0], step, k)
}

/// Value `k` of a range from `min` on `step`, in `f64`, stored as the
/// nearest `f32`.
fn position(min: f32, step: f32, k: u64) -> f32 {
    (f64::from(min) + k as f64 * f64::from(step)) as f32
}

impl From<AffixTier> for AffixTierFields {
    fn from(tier: AffixTier) -> Self {
        Self {
            level: tier.level,
            weight: tier.weight,
            values: tier.values,
            step: tier.step,
        }
    }
}

impl AffixTier {
    /// The least item level that rolls it.
    #[must_use]
    pub fn level(&self) -> u32 {
        self.level
    }

    /// Its weight among the affix's tiers.
    #[must_use]
    pub fn weight(&self) -> f32 {
        self.weight
    }

    /// Its value ranges, each `[min, max]`.
    #[must_use]
    pub fn values(&self) -> &[[f32; 2]] {
        &self.values
    }

    /// The step a rolled value lands on, from each range's least.
    #[must_use]
    pub fn step(&self) -> f32 {
        self.step
    }

    /// Whether `value` lies in range `i` on its step.
    pub(crate) fn holds(&self, i: usize, value: f32) -> bool {
        self.values
            .get(i)
            .is_some_and(|&range| range_holds(range, self.step, value))
    }

    /// Range `i`'s value at a draw `u` in `[0, 1)` (redo 8.7's second
    /// plan, §2.4): `min + floor(u × n) × step` over its `n` positions, in
    /// `f64`, stored as the nearest `f32`; `None` past its ranges.
    pub(crate) fn value_at(&self, i: usize, u: f32) -> Option<f32> {
        let range = *self.values.get(i)?;
        Some(range_value(range, self.step, u))
    }
}

/// An affix: an `affixes` entry, one a file. A prefix or suffix of a group
/// (an item takes one affix of a group), its name on an item with no words
/// of its own (1 to 32 bytes, redo 8.7's second plan), its weights by base
/// tag, its tiers, ascending by item level, and its lines, whose numbers
/// may read the tier's rolled values (`{ "value": i, "times": k }`).
///
/// ```json
/// { "kind": "prefix", "group": "fire_damage_pct", "name": "Searing",
///   "weights": [{ "tag": "item.wand", "weight": 1000 }],
///   "tiers": [{ "level": 1, "weight": 1000, "values": [[10, 16]] },
///             { "level": 20, "weight": 600, "values": [[17, 24]] }],
///   "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } },
///               "with": { "any": ["damage.fire"] } }] }
/// ```
///
/// The parse holds the tiers' levels ascending and every rolled value a
/// line reads to a range every tier has; the load checks the weights' and
/// lines' tags, the lines' stats and damage types.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Affix, AffixKind};
///
/// let searing: Affix = serde_json::from_str(
///     r#"{ "kind": "prefix", "group": "fire_damage_pct",
///          "tiers": [{ "level": 1, "weight": 1000, "values": [[10, 16]] }],
///          "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } } }] }"#,
/// )
/// .unwrap();
/// assert_eq!((searing.kind(), searing.group()), (AffixKind::Prefix, "fire_damage_pct"));
/// assert_eq!(searing.tiers()[0].values(), [[10.0, 16.0]]);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AffixFields", into = "AffixFields")]
pub struct Affix {
    kind: AffixKind,
    group: String,
    name: Option<String>,
    weights: Vec<AffixWeight>,
    tiers: Vec<AffixTier>,
    lines: Vec<ItemLine>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AffixFields {
    kind: AffixKind,
    group: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default)]
    weights: Vec<AffixWeight>,
    tiers: Vec<AffixTier>,
    lines: Vec<ItemLine>,
}

impl TryFrom<AffixFields> for Affix {
    type Error = String;

    fn try_from(fields: AffixFields) -> Result<Self, Self::Error> {
        if !valid_stat(&fields.group) {
            return Err(format!(
                "group: `{}` is not a group name (`[a-z][a-z0-9_]*`)",
                fields.group
            ));
        }
        if let Some(name) = &fields.name
            && (name.is_empty() || name.len() > MAX_NAME || name.trim() != name)
        {
            return Err(format!(
                "name: 1 to {MAX_NAME} bytes with no space at its ends (got `{name}`)"
            ));
        }
        if fields.weights.len() > MAX_WEIGHTS {
            return Err(format!("weights: at most {MAX_WEIGHTS}"));
        }
        if fields.tiers.is_empty() || fields.tiers.len() > MAX_TIERS {
            return Err(format!("tiers: 1 to {MAX_TIERS}"));
        }
        for (i, pair) in fields.tiers.windows(2).enumerate() {
            if pair[1].level <= pair[0].level {
                return Err(format!(
                    "tiers.{}.level: {} after {}; tiers ascend by level",
                    i + 1,
                    pair[1].level,
                    pair[0].level
                ));
            }
        }
        if fields.lines.is_empty() || fields.lines.len() > MAX_LINES {
            return Err(format!("lines: 1 to {MAX_LINES}"));
        }
        let ranges = fields
            .tiers
            .iter()
            .map(|tier| tier.values.len())
            .min()
            .unwrap_or(0);
        for (i, line) in fields.lines.iter().enumerate() {
            if let Some(value) = line.rolled_values().find(|&v| usize::from(v) >= ranges) {
                return Err(format!(
                    "lines.{i}: reads rolled value {value}, past the {ranges} every tier rolls"
                ));
            }
            // A rolled share lands in [0, 1] at every roll of every tier.
            if let Some((value, times)) = line.rolled_rule_pct() {
                for (t, tier) in fields.tiers.iter().enumerate() {
                    let [min, max] = tier.values[usize::from(value)];
                    let (low, high) = (min * times, max * times);
                    if !((0.0..=1.0).contains(&low) && (0.0..=1.0).contains(&high)) {
                        return Err(format!(
                            "lines.{i}: tiers.{t} rolls its `pct` from {low} to {high}; a share is in [0, 1]"
                        ));
                    }
                }
            }
        }
        Ok(Self {
            kind: fields.kind,
            group: fields.group,
            name: fields.name,
            weights: fields.weights,
            tiers: fields.tiers,
            lines: fields.lines,
        })
    }
}

impl From<Affix> for AffixFields {
    fn from(affix: Affix) -> Self {
        Self {
            kind: affix.kind,
            group: affix.group,
            name: affix.name,
            weights: affix.weights,
            tiers: affix.tiers,
            lines: affix.lines,
        }
    }
}

impl Affix {
    /// A prefix or a suffix.
    #[must_use]
    pub fn kind(&self) -> AffixKind {
        self.kind
    }

    /// Its group: an item takes one affix of a group.
    #[must_use]
    pub fn group(&self) -> &str {
        &self.group
    }

    /// Its name on an item with no words of its own (redo 8.7's second
    /// plan): a prefix's before its base's name, a suffix's after it.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Its weights by base tag, in order.
    #[must_use]
    pub fn weights(&self) -> &[AffixWeight] {
        &self.weights
    }

    /// Its tiers, ascending by level; tier 1 is the first.
    #[must_use]
    pub fn tiers(&self) -> &[AffixTier] {
        &self.tiers
    }

    /// Whether a line folds into the base's block.
    pub(crate) fn has_local(&self) -> bool {
        self.lines.iter().any(ItemLine::is_local)
    }

    /// Its lines.
    pub(crate) fn lines(&self) -> &[ItemLine] {
        &self.lines
    }
}

/// The `affixes` kind's check: the weights' tags and the lines' names.
pub(crate) fn check_affix(affix: &Affix, world: &World) -> Result<(), MissingAsset> {
    for (i, weight) in affix.weights.iter().enumerate() {
        check_declared(world, &format!("weights.{i}.tag"), &weight.tag)?;
    }
    for (i, line) in affix.lines.iter().enumerate() {
        line.check_in(world, &format!("lines.{i}"))?;
    }
    Ok(())
}
