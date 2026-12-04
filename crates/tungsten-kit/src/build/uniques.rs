//! Uniques (redo 8.7's second plan, PA-20): the `uniques` kind, an entry
//! per unique item from §3.6 and §7 of the ARPG design: its base, the name
//! its items show, its level and weight at a roll, the ranges its values
//! roll from, its lines, which read them, and its handler.

use serde::{Deserialize, Serialize};
use tungsten_core::{DataRegistry, MissingAsset, World};

use crate::build::handlers::{HandlerRef, check_handler};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};
use crate::items::affix::{MAX_LEVEL, check_ranges, range_holds, range_value};
use crate::items::base::{ItemBase, ItemLine, MAX_LINES, MAX_VALUES};
use crate::items::inventory::check_base_ref;

/// The data kind of uniques, and its manifest section.
pub const UNIQUES: &str = "uniques";

/// The shape of a `uniques` entry.
const UNIQUE: &str = "unique";

/// The most bytes of a unique's name.
const MAX_NAME: usize = 64;

/// A unique: a `uniques` entry, one a file, its ID the name an item's
/// `unique` holds. Its base, the name its items show, the least item level
/// that rolls it, its weight among its base's uniques at a roll, the
/// ranges its values roll from on its step, its lines, which read those
/// values by index (`{ "value": i, "times": k }`), and the handler its
/// worn items call on its hook ([`add_handler`](crate::build::add_handler)).
///
/// Data form, §2.5's:
///
/// ```json
/// { "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10, "values": [[15, 20]],
///   "lines": [{ "resist": "elemental.cold", "modifier": { "add": 0.1 } }],
///   "handler": { "name": "burning_wake", "seconds": 1, "radius": 32 } }
/// ```
///
/// The parse holds the name to 1 to 64 bytes, the level to 1 to 100, the
/// ranges to at most 4 that a roll's values land on (as an affix tier's),
/// and the lines to at most 8, each reading a range the unique has; the
/// load checks the base, the lines' names, a `local` line only on a base
/// with a weapon block, and the handler registered.
///
/// # Examples
///
/// ```
/// use tungsten_kit::build::Unique;
///
/// let band: Unique = serde_json::from_str(
///     r#"{ "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10,
///          "values": [[15, 20]],
///          "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } } }] }"#,
/// )
/// .unwrap();
/// assert_eq!((band.base(), band.name(), band.level()), ("iron_band", "Cinderwake Band", 30));
/// assert_eq!((band.values(), band.step()), (&[[15.0, 20.0]][..], 1.0));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "UniqueFields", into = "UniqueFields")]
pub struct Unique {
    base: String,
    name: String,
    level: u32,
    weight: f32,
    values: Vec<[f32; 2]>,
    step: f32,
    lines: Vec<ItemLine>,
    handler: Option<HandlerRef>,
}

/// A unique as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct UniqueFields {
    base: String,
    name: String,
    level: u32,
    #[serde(deserialize_with = "crate::foundation::non_negative")]
    weight: f32,
    #[serde(default)]
    values: Vec<[f32; 2]>,
    #[serde(
        default = "unit_step",
        deserialize_with = "crate::foundation::positive"
    )]
    step: f32,
    #[serde(default)]
    lines: Vec<ItemLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    handler: Option<HandlerRef>,
}

fn unit_step() -> f32 {
    1.0
}

impl TryFrom<UniqueFields> for Unique {
    type Error = String;

    fn try_from(fields: UniqueFields) -> Result<Self, Self::Error> {
        if fields.base.is_empty() {
            return Err("base: an `item_bases` ID".into());
        }
        let name = &fields.name;
        if name.is_empty() || name.len() > MAX_NAME || name.trim() != name {
            return Err(format!(
                "name: 1 to {MAX_NAME} bytes with no space at its ends (got `{name}`)"
            ));
        }
        if !(1..=MAX_LEVEL).contains(&fields.level) {
            return Err(format!("level: 1 to {MAX_LEVEL} (got {})", fields.level));
        }
        if fields.values.len() > MAX_VALUES {
            return Err(format!("values: at most {MAX_VALUES} ranges"));
        }
        check_ranges(&fields.values, fields.step)?;
        if fields.lines.len() > MAX_LINES {
            return Err(format!("lines: at most {MAX_LINES}"));
        }
        let ranges = fields.values.len();
        for (i, line) in fields.lines.iter().enumerate() {
            if let Some(value) = line.rolled_values().find(|&v| usize::from(v) >= ranges) {
                return Err(format!(
                    "lines.{i}: reads rolled value {value}, past the unique's {ranges} ranges"
                ));
            }
            // A rolled share lands in [0, 1] at every value its range rolls.
            if let Some((value, times)) = line.rolled_rule_pct() {
                let [min, max] = fields.values[usize::from(value)];
                let (low, high) = (min * times, max * times);
                if !((0.0..=1.0).contains(&low) && (0.0..=1.0).contains(&high)) {
                    return Err(format!(
                        "lines.{i}: rolls its `pct` from {low} to {high}; a share is in [0, 1]"
                    ));
                }
            }
        }
        Ok(Self {
            base: fields.base,
            name: fields.name,
            level: fields.level,
            weight: fields.weight,
            values: fields.values,
            step: fields.step,
            lines: fields.lines,
            handler: fields.handler,
        })
    }
}

impl From<Unique> for UniqueFields {
    fn from(unique: Unique) -> Self {
        Self {
            base: unique.base,
            name: unique.name,
            level: unique.level,
            weight: unique.weight,
            values: unique.values,
            step: unique.step,
            lines: unique.lines,
            handler: unique.handler,
        }
    }
}

impl Unique {
    /// Its base's `item_bases` ID, the base of every item of it.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// The name its items show.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The least item level that rolls it.
    #[must_use]
    pub fn level(&self) -> u32 {
        self.level
    }

    /// Its weight among its base's uniques at a unique rarity's roll; 0:
    /// never drawn.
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

    /// Range `i`'s value at a draw `u` in `[0, 1)`, as an affix tier's;
    /// `None` past its ranges.
    pub(crate) fn value_at(&self, i: usize, u: f32) -> Option<f32> {
        let range = *self.values.get(i)?;
        Some(range_value(range, self.step, u))
    }

    /// Its lines.
    pub(crate) fn lines(&self) -> &[ItemLine] {
        &self.lines
    }

    /// The handler its worn items call, on the hook it is registered on.
    #[must_use]
    pub fn handler(&self) -> Option<&HandlerRef> {
        self.handler.as_ref()
    }
}

/// The `uniques` kind's check: the base known, each line's names, a
/// `local` line only on a base with a weapon block, and the handler
/// registered, on any hook.
pub(crate) fn check_unique(unique: &Unique, world: &World) -> Result<(), MissingAsset> {
    check_base_ref(world, "base", &unique.base)?;
    let blockless = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<ItemBase>(&unique.base))
        .is_some_and(|base| base.weapon().is_none());
    for (i, line) in unique.lines.iter().enumerate() {
        let field = format!("lines.{i}");
        if line.is_local() && blockless {
            return Err(MissingAsset::new(
                field,
                "base with a weapon block, which a local line folds into",
                unique.base.as_str(),
            ));
        }
        line.check_in(world, &field)?;
    }
    if let Some(handler) = &unique.handler {
        check_handler(world, "handler", handler, None)?;
    }
    Ok(())
}

/// Registers the `uniques` kind with its check and description.
pub(crate) fn register_uniques(world: &mut World) {
    world.register_data_kind_with_assets(UNIQUES, check_unique);
    describe_kind(
        world,
        UNIQUES,
        "A `unique`: a unique item's base, name, level and weight at a roll, its value ranges and its lines.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            UNIQUE,
            "A `uniques` entry, its ID the name an item's `unique` holds: its base, name, level, weight, value ranges and step, its lines and its handler.",
        )
        .field(FieldDescription::new(
            "base",
            FieldType::Text,
            "its `item_bases` ID, the base of every item of it; the load checks it",
        ))
        .field(FieldDescription::new(
            "name",
            FieldType::Text,
            "the name its items show; 1 to 64 bytes with no space at its ends",
        ))
        .field(FieldDescription::new(
            "level",
            FieldType::U32 {
                min: Some(1),
                max: Some(MAX_LEVEL),
            },
            "the least item level that rolls it",
        ))
        .field(FieldDescription::new(
            "weight",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            "its weight among its base's uniques at a unique rarity's roll; 0: never drawn",
        ))
        .field(
            FieldDescription::new(
                "values",
                FieldType::List(Box::new(FieldType::Object("[min, max]"))),
                "at most 4 ranges, min <= max, one rolled value each, as an affix tier's",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "step",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "a rolled value lands on a range's least plus whole steps",
            )
            .default("1.0"),
        )
        .field(
            FieldDescription::new(
                "lines",
                FieldType::List(Box::new(FieldType::Shape("item_line"))),
                "at most 8 lines, each rolled value one of its ranges, a `local` line only on a base with a weapon block; the load checks their names",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "handler",
                FieldType::Object("{ name, ...parameters }"),
                "the handler its worn items call, by a name `add_handler` registered on any hook, its other fields the call's parameters; the load checks the name",
            )
            .default("null"),
        )
        .sample(
            r#"{ "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10, "values": [[15, 20]] }"#,
        )
        .roundtrip(round_trip::<Unique>),
    );
}

#[cfg(test)]
#[path = "../tests/build_uniques.rs"]
mod tests;
