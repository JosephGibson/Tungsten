//! Rarities (redo 8.7's second plan, PA-19): the `rarities` kind, an entry
//! per item rarity, from §7 of the ARPG design: its weight at a roll, its
//! affix counts and its prefix and suffix caps, the word lists a rare's
//! name draws from, and whether it rolls a unique.

use serde::{Deserialize, Serialize};
use tungsten_core::{DataRef, DataRegistry, MissingAsset, World};

use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};

/// The data kind of rarities, and its manifest section.
pub const RARITIES: &str = "rarities";

/// The shape of a `rarities` entry.
const RARITY: &str = "rarity";

/// The most affixes an item holds, and so a count or a cap.
pub(crate) const MAX_AFFIXES: u32 = 12;

/// The most word lists a rarity's names draw from: an item's words.
const MAX_LISTS: usize = 4;

/// The most bytes of a word.
const MAX_WORD: usize = 32;

/// A rarity: a `rarities` entry, one a file, its ID the name an item's
/// `rarity` holds. Its weight among the rarities a roll draws; its affix
/// counts, each `[count, weight]`; how many prefixes and suffixes it holds
/// at most; the word lists a rolled item's name draws one word from each
/// of; and, for a unique rarity, the rarity a roll falls back to when the
/// base has no unique to draw.
///
/// Data form, §7's:
///
/// ```json
/// { "weight": 45, "counts": [[3, 40], [4, 30], [5, 20], [6, 10]], "prefixes": 3, "suffixes": 3,
///   "names": [["Ember", "Gloom", "Ash"], ["Coil", "Brand", "Spire"]] }
/// ```
///
/// A rarity whose counts are all 0 and that is not unique is a plain one,
/// whose weight a finder's `rarity` never scales.
///
/// # Examples
///
/// ```
/// use tungsten_kit::build::Rarity;
///
/// let magic: Rarity = serde_json::from_str(
///     r#"{ "weight": 250, "counts": [[1, 60], [2, 40]], "prefixes": 1, "suffixes": 1 }"#,
/// )
/// .unwrap();
/// assert_eq!(magic.counts(), [(1, 60.0), (2, 40.0)]);
/// assert!(!magic.is_plain() && !magic.is_unique());
/// let normal: Rarity = serde_json::from_str(r#"{ "weight": 700 }"#).unwrap();
/// assert!(normal.is_plain());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RarityFields", into = "RarityFields")]
pub struct Rarity {
    weight: f32,
    counts: Vec<(u32, f32)>,
    prefixes: u32,
    suffixes: u32,
    names: Vec<Vec<String>>,
    unique: bool,
    fallback: Option<String>,
}

/// A rarity as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RarityFields {
    #[serde(deserialize_with = "crate::foundation::non_negative")]
    weight: f32,
    #[serde(default = "no_affixes")]
    counts: Vec<(u32, f32)>,
    #[serde(default)]
    prefixes: u32,
    #[serde(default)]
    suffixes: u32,
    #[serde(default)]
    names: Vec<Vec<String>>,
    #[serde(default)]
    unique: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fallback: Option<String>,
}

/// The counts of a rarity that holds no affixes.
fn no_affixes() -> Vec<(u32, f32)> {
    vec![(0, 1.0)]
}

impl TryFrom<RarityFields> for Rarity {
    type Error = String;

    fn try_from(fields: RarityFields) -> Result<Self, Self::Error> {
        if fields.counts.is_empty() || fields.counts.len() > MAX_AFFIXES as usize + 1 {
            return Err(format!("counts: 1 to {} pairs", MAX_AFFIXES + 1));
        }
        for (field, cap) in [("prefixes", fields.prefixes), ("suffixes", fields.suffixes)] {
            if cap > MAX_AFFIXES {
                return Err(format!("{field}: 0 to {MAX_AFFIXES} (got {cap})"));
            }
        }
        let caps = fields.prefixes + fields.suffixes;
        for (i, &(count, weight)) in fields.counts.iter().enumerate() {
            if count > MAX_AFFIXES {
                return Err(format!(
                    "counts.{i}: a count of 0 to {MAX_AFFIXES} (got {count})"
                ));
            }
            if count > caps {
                return Err(format!(
                    "counts.{i}: {count} affixes, past its {caps} prefixes and suffixes"
                ));
            }
            if !(weight.is_finite() && weight > 0.0) {
                return Err(format!("counts.{i}: a weight above 0 (got {weight})"));
            }
        }
        if fields.names.len() > MAX_LISTS {
            return Err(format!("names: at most {MAX_LISTS} word lists"));
        }
        for (i, list) in fields.names.iter().enumerate() {
            if list.is_empty() {
                return Err(format!("names.{i}: at least one word"));
            }
            if let Some(word) = list
                .iter()
                .find(|word| word.is_empty() || word.len() > MAX_WORD || word.contains(' '))
            {
                return Err(format!(
                    "names.{i}: `{word}` is not a word of 1 to {MAX_WORD} bytes with no space"
                ));
            }
        }
        if fields.unique {
            if fields.counts != no_affixes() || caps > 0 || !fields.names.is_empty() {
                return Err(
                    "unique: a unique rarity rolls a unique, with no counts, caps or names".into(),
                );
            }
            if fields.fallback.is_none() {
                return Err(
                    "fallback: a unique rarity names the rarity a roll falls back to".into(),
                );
            }
        } else if fields.fallback.is_some() {
            return Err("fallback: only a unique rarity falls back".into());
        }
        Ok(Self {
            weight: fields.weight,
            counts: fields.counts,
            prefixes: fields.prefixes,
            suffixes: fields.suffixes,
            names: fields.names,
            unique: fields.unique,
            fallback: fields.fallback,
        })
    }
}

impl From<Rarity> for RarityFields {
    fn from(rarity: Rarity) -> Self {
        Self {
            weight: rarity.weight,
            counts: rarity.counts,
            prefixes: rarity.prefixes,
            suffixes: rarity.suffixes,
            names: rarity.names,
            unique: rarity.unique,
            fallback: rarity.fallback,
        }
    }
}

impl Rarity {
    /// Its weight among the rarities a roll draws.
    #[must_use]
    pub fn weight(&self) -> f32 {
        self.weight
    }

    /// Its affix counts, each `(count, weight)`.
    #[must_use]
    pub fn counts(&self) -> &[(u32, f32)] {
        &self.counts
    }

    /// The most prefixes an item of it holds.
    #[must_use]
    pub fn prefixes(&self) -> u32 {
        self.prefixes
    }

    /// The most suffixes an item of it holds.
    #[must_use]
    pub fn suffixes(&self) -> u32 {
        self.suffixes
    }

    /// The word lists a rolled item's name draws one word from each of.
    #[must_use]
    pub fn names(&self) -> &[Vec<String>] {
        &self.names
    }

    /// Whether it rolls a unique.
    #[must_use]
    pub fn is_unique(&self) -> bool {
        self.unique
    }

    /// The rarity a unique rarity's roll falls back to.
    #[must_use]
    pub fn fallback(&self) -> Option<&str> {
        self.fallback.as_deref()
    }

    /// Whether it is plain: every count 0, and not unique; a finder's
    /// `rarity` never scales its weight.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        !self.unique && self.counts.iter().all(|&(count, _)| count == 0)
    }
}

/// The load's check of a `rarities` entry: a unique rarity's `fallback`
/// known and not itself unique.
pub(crate) fn check_rarity(rarity: &Rarity, world: &World) -> Result<(), MissingAsset> {
    let Some(fallback) = &rarity.fallback else {
        return Ok(());
    };
    DataRef::<Rarity>::by_id(fallback.clone()).check(world, "fallback")?;
    let unique = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<Rarity>(fallback))
        .is_some_and(Rarity::is_unique);
    if unique {
        return Err(MissingAsset::new(
            "fallback",
            "rarity that is not unique",
            fallback.as_str(),
        ));
    }
    Ok(())
}

/// Registers the `rarities` kind with its check and description.
pub(crate) fn register_rarities(world: &mut World) {
    world.register_data_kind_with_assets(RARITIES, check_rarity);
    describe_kind(
        world,
        RARITIES,
        "A `rarity`: an item rarity's weight at a roll, its affix counts and caps, its names and its unique fallback.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            RARITY,
            "A `rarities` entry, its ID the name an item's `rarity` holds: its weight, affix counts, prefix and suffix caps, word lists, and whether it rolls a unique.",
        )
        .field(FieldDescription::new(
            "weight",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            "its weight among the rarities a roll draws; a finder's `rarity` stat scales it unless the rarity is plain (every count 0, not unique)",
        ))
        .field(
            FieldDescription::new(
                "counts",
                FieldType::List(Box::new(FieldType::Object("[count, weight]"))),
                "1 to 13 pairs: a count of 0 to 12, at most its caps together, and a weight above 0",
            )
            .default("[[0, 1]]"),
        )
        .field(
            FieldDescription::new(
                "prefixes",
                FieldType::U32 {
                    min: Some(0),
                    max: Some(MAX_AFFIXES),
                },
                "the most prefixes an item of it holds",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "suffixes",
                FieldType::U32 {
                    min: Some(0),
                    max: Some(MAX_AFFIXES),
                },
                "the most suffixes an item of it holds",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "names",
                FieldType::List(Box::new(FieldType::List(Box::new(FieldType::Text)))),
                "at most 4 lists, each of words of 1 to 32 bytes with no space; a roll draws one from each into the item's name",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "unique",
                FieldType::Bool,
                "whether a roll draws a unique of the base, with no counts, caps or names",
            )
            .default("false"),
        )
        .field(
            FieldDescription::new(
                "fallback",
                FieldType::Text,
                "a unique rarity's: the rarity a roll goes on with when the base has no unique; the load checks it is known and not unique",
            )
            .default("null"),
        )
        .sample(r#"{ "weight": 45, "counts": [[3, 1]], "prefixes": 3, "suffixes": 3 }"#)
        .roundtrip(round_trip::<Rarity>),
    );
}

#[cfg(test)]
#[path = "../tests/build_rarities.rs"]
mod tests;
