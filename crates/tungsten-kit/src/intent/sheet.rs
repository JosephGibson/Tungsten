//! Skill sheets (§4.2, §4.3, §6.2 and §6.4 of the ARPG design): an
//! ability's tags, bases, level curves and skill-local lines, resolved at a
//! use into a [`Delivery`], the snapshot its spawns and armed hitboxes carry
//! to their hits.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tungsten_core::save::{RefCodec, RefReader, RefWriter, SaveOptions};
use tungsten_core::{DataRef, DataRegistry, Entity, MissingAsset, World};

use crate::build::supports::Support;
use crate::damage::effects::MODIFIER;
use crate::damage::kinds::{CONVERSION_RULE, ConversionRuleDef, check_rule, check_type};
use crate::foundation::curve::Curve;
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_shape, round_trip,
};
use crate::foundation::explain::{
    CritRecord, ExplainRecord, HitPartRecord, HitRecord, InertReason, KitExplain, LineOutcome,
    LineRecord, OriginStep, PartOrigin, PartRecord, ReadAt, SheetRecord, StatRecord, SupportRecord,
    outcome, why,
};
use crate::foundation::lines::{Line, Per, Reach, Read, Scope, Sums, TagSet};
use crate::foundation::stats::{
    Modifier, PER, StatId, StatLine, Stats, USE_SPEED, bounds_of, check_at_use, check_per,
    valid_stat,
};
use crate::foundation::tags::{TRACK_DOT, TRACK_HIT, TagFilter, Tags, covers, valid_tag};
use crate::foundation::{optional_non_negative, optional_positive};
use crate::intent::ability::{Abilities, Ability};
use crate::items::inventory::{item_source, worn_block};

/// The lowest and the highest skill level.
const LEVELS: (f32, f32) = (1.0, 40.0);
/// A crit's multiplier for a holder without `crit_multiplier`.
const CRIT_MULTIPLIER: f32 = 1.5;
/// The bases a skill's `levels` may name.
const LEVEL_BASES: [&str; 4] = ["damage", "crit_chance", "cost", "cooldown"];
/// The name a save holds a [`Delivery`] under.
pub(crate) const DELIVERY: &str = "delivery";

/// What a skill's line changes.
#[derive(Debug, Clone, PartialEq)]
enum LineKind {
    /// A stat the sheet reads, by a modifier, counted per a primary when
    /// it has a `per` (redo 8.7), boxed so the line keeps its size.
    Stat {
        stat: String,
        modifier: Modifier,
        per: Option<Box<Per>>,
    },
    /// Flat damage of a type, a range, added to that type's part.
    Added { kind: String, range: [f32; 2] },
    /// Penetration points for the parts of a type.
    Pen { kind: String, points: f32 },
    /// A share of each part of a type converted to another.
    Convert { from: String, to: String, pct: f32 },
    /// A share of each part carrying a type added as another.
    Extra { from: String, to: String, pct: f32 },
}

/// A line a skill reads (§4.1 of the ARPG design): a stat line, flat damage
/// of a damage type (`added`), penetration points for a type's parts
/// (`pen`), or a share of a type converted to another (`convert`) or added
/// as another (`extra`), each with a [`Scope`]. Only the lines on `damage`,
/// `crit_chance` and `crit_multiplier`, and `pen` lines, may wait for the
/// hit (an `against` filter, or a state tag in `with`): one on
/// `skill_level`, `cost`, `cooldown`, `projectile_count` or `pierce`, or an
/// `added`, `convert` or `extra` line, is refused, since a use spends them.
///
/// Data form, one kind with its filters beside it:
/// `{ "stat": "damage", "modifier": { "pct": 0.4 }, "with": { "all": ["skill.spell"] } }`,
/// `{ "added": { "damage.fire": [4, 6] } }`,
/// `{ "pen": { "damage.fire": 0.1 }, "against": { "all": ["status.chilled"] } }`,
/// `{ "convert": { "from": "damage.fire", "to": "damage.cold", "pct": 0.5 } }` or
/// `{ "extra": { "from": "damage.cold", "to": "damage.fire", "pct": 0.18 } }`.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Line, Modifier, SkillLine, TagFilter};
///
/// let spells = TagFilter::new().all(["skill.spell"]);
/// let line = SkillLine::stat("damage", Line::new(Modifier::Pct(0.4)).with(spells));
/// assert_eq!(line.as_stat(), Some(("damage", Modifier::Pct(0.4))));
/// let added = SkillLine::added("damage.fire", 4.0, 6.0);
/// assert_eq!(added.as_added(), Some(("damage.fire", [4.0, 6.0])));
/// let data = serde_json::to_value(&added).unwrap();
/// assert_eq!(data, serde_json::json!({ "added": { "damage.fire": [4.0, 6.0] } }));
/// let half: SkillLine = serde_json::from_value(serde_json::json!({
///     "convert": { "from": "damage.fire", "to": "damage.cold", "pct": 0.5 }
/// }))
/// .unwrap();
/// assert_eq!(half, SkillLine::convert("damage.fire", "damage.cold", 0.5));
/// assert_eq!(half.as_convert(), Some(("damage.fire", "damage.cold", 0.5)));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SkillLineFields", into = "SkillLineFields")]
pub struct SkillLine {
    kind: LineKind,
    scope: Scope,
}

impl SkillLine {
    /// A line on `stat`, `line`'s modifier in its scope.
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*`, or the line waits for the hit
    /// on a stat a use spends.
    #[must_use]
    #[track_caller]
    pub fn stat(stat: &str, line: Line) -> Self {
        let (modifier, scope) = line.into_parts();
        let made = Self {
            kind: LineKind::Stat {
                stat: stat.to_owned(),
                modifier,
                per: None,
            },
            scope,
        };
        made.checked("stat")
    }

    /// The stat line, counted per the primary `per` names (redo 8.7): its
    /// value times `floor(primary / step)`, the holder's primary read at
    /// the use; a line the use leaves for the hit carries the count frozen
    /// in.
    ///
    /// # Panics
    ///
    /// When it is no stat line, its modifier is no `add` or `pct`, or it
    /// sits on its own primary.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_kit::{Line, Modifier, Per, SkillLine};
    ///
    /// let line = SkillLine::stat("damage", Line::new(Modifier::Pct(0.02))).with_per(Per::new("might", 1.0));
    /// assert_eq!(line.per().map(Per::stat), Some("might"));
    /// ```
    #[must_use]
    #[track_caller]
    pub fn with_per(mut self, with: Per) -> Self {
        match &mut self.kind {
            LineKind::Stat { per, .. } => *per = Some(Box::new(with)),
            _ => panic!("SkillLine::with_per: only a stat line takes a `per`"),
        }
        self.checked("with_per")
    }

    /// Its `per`, for a stat line counted per a primary.
    #[must_use]
    pub fn per(&self) -> Option<&Per> {
        match &self.kind {
            LineKind::Stat { per, .. } => per.as_deref(),
            _ => None,
        }
    }

    /// Its stat modifier at the use of a holder with `stats`: a `per`
    /// line's value counted by the holder's primary, 0 without it.
    pub(crate) fn modifier_for(&self, stats: Option<&Stats>) -> Option<Modifier> {
        match &self.kind {
            LineKind::Stat {
                modifier,
                per: None,
                ..
            } => Some(*modifier),
            LineKind::Stat {
                modifier,
                per: Some(per),
                ..
            } => Some(per.scale(
                *modifier,
                stats.and_then(|s| s.get(per.stat())).unwrap_or(0.0),
            )),
            _ => None,
        }
    }

    /// The line as a use leaves it for the hit, its `per`'s count by
    /// `stats`' primary frozen into its modifier (§5.4 of the ARPG
    /// design): a hit never reads its user.
    pub(crate) fn frozen(&self, stats: Option<&Stats>) -> Self {
        match (&self.kind, self.modifier_for(stats)) {
            (
                LineKind::Stat {
                    stat, per: Some(_), ..
                },
                Some(modifier),
            ) => Self {
                kind: LineKind::Stat {
                    stat: stat.clone(),
                    modifier,
                    per: None,
                },
                scope: self.scope.clone(),
            },
            _ => self.clone(),
        }
    }

    /// Flat damage of `kind`, from `min` to `max`, added to that type's
    /// part in the skill's context.
    ///
    /// # Panics
    ///
    /// When `kind` is not a tag name, or `min` and `max` are not finite with
    /// `0 <= min <= max`.
    #[must_use]
    #[track_caller]
    pub fn added(kind: &str, min: f32, max: f32) -> Self {
        Self {
            kind: LineKind::Added {
                kind: kind.to_owned(),
                range: [min, max],
            },
            scope: Scope::new(),
        }
        .checked("added")
    }

    /// `points` of penetration for the parts of `kind` and its dotted
    /// descendants, by type: a part's history reaches only its filters, so
    /// a cold `pen` line `with` `damage.fire` reaches cold converted from
    /// fire and not native cold.
    ///
    /// # Panics
    ///
    /// When `kind` is not a tag name or `points` is not finite.
    #[must_use]
    #[track_caller]
    pub fn pen(kind: &str, points: f32) -> Self {
        Self {
            kind: LineKind::Pen {
                kind: kind.to_owned(),
                points,
            },
            scope: Scope::new(),
        }
        .checked("pen")
    }

    /// `pct` of each part whose type is `from` or a dotted descendant
    /// converted to `to` at a use (§6.2 step 6), the share's history the
    /// part's plus its type; one part's shares past 1 normalize, and no
    /// share converts again.
    ///
    /// # Panics
    ///
    /// When `from` or `to` is not a tag name, they are equal, or `pct` is
    /// outside `[0, 1]`.
    #[must_use]
    #[track_caller]
    pub fn convert(from: &str, to: &str, pct: f32) -> Self {
        Self {
            kind: LineKind::Convert {
                from: from.to_owned(),
                to: to.to_owned(),
                pct,
            },
            scope: Scope::new(),
        }
        .checked("convert")
    }

    /// `pct` of each part whose type or history carries `from` added as a
    /// new part of `to` at a use, after the conversion (§6.2 step 7): its
    /// history the part's plus its type; an extra part makes none.
    ///
    /// # Panics
    ///
    /// When `from` or `to` is not a tag name, they are equal, or `pct` is
    /// outside `[0, 1]`.
    #[must_use]
    #[track_caller]
    pub fn extra(from: &str, to: &str, pct: f32) -> Self {
        Self {
            kind: LineKind::Extra {
                from: from.to_owned(),
                to: to.to_owned(),
                pct,
            },
            scope: Scope::new(),
        }
        .checked("extra")
    }

    /// The line, read only where `filter` passes the read's context.
    ///
    /// # Panics
    ///
    /// When the line may then not stand: see [`SkillLine`].
    #[must_use]
    #[track_caller]
    pub fn with(mut self, filter: TagFilter) -> Self {
        self.scope = self.scope.with(filter);
        self.checked("with")
    }

    /// The line, read only while `filter` passes the holder's tags.
    ///
    /// # Panics
    ///
    /// When the line may then not stand: see [`SkillLine`].
    #[must_use]
    #[track_caller]
    pub fn while_holder(mut self, filter: TagFilter) -> Self {
        self.scope = self.scope.while_holder(filter);
        self.checked("while_holder")
    }

    /// The line, read only at a hit whose other party's tags pass `filter`.
    ///
    /// # Panics
    ///
    /// When the line may then not stand: see [`SkillLine`].
    #[must_use]
    #[track_caller]
    pub fn against(mut self, filter: TagFilter) -> Self {
        self.scope = self.scope.against(filter);
        self.checked("against")
    }

    /// Its stat and modifier, for a stat line: a line with a
    /// [`per`](Self::per) gives its value for one count, which a use
    /// scales by its holder's primary.
    #[must_use]
    pub fn as_stat(&self) -> Option<(&str, Modifier)> {
        match &self.kind {
            LineKind::Stat { stat, modifier, .. } => Some((stat, *modifier)),
            _ => None,
        }
    }

    /// Its damage type and range, for an `added` line.
    #[must_use]
    pub fn as_added(&self) -> Option<(&str, [f32; 2])> {
        match &self.kind {
            LineKind::Added { kind, range } => Some((kind, *range)),
            _ => None,
        }
    }

    /// Its damage type and points, for a `pen` line.
    #[must_use]
    pub fn as_pen(&self) -> Option<(&str, f32)> {
        match &self.kind {
            LineKind::Pen { kind, points } => Some((kind, *points)),
            _ => None,
        }
    }

    /// Its source type, target type and share, for a `convert` line.
    #[must_use]
    pub fn as_convert(&self) -> Option<(&str, &str, f32)> {
        match &self.kind {
            LineKind::Convert { from, to, pct } => Some((from, to, *pct)),
            _ => None,
        }
    }

    /// Its source type, target type and share, for an `extra` line.
    #[must_use]
    pub fn as_extra(&self) -> Option<(&str, &str, f32)> {
        match &self.kind {
            LineKind::Extra { from, to, pct } => Some((from, to, *pct)),
            _ => None,
        }
    }

    /// Its filters.
    #[must_use]
    pub fn scope(&self) -> &Scope {
        &self.scope
    }

    /// Whether a sheet keeps it for the hit: a line on `damage`,
    /// `crit_chance` or `crit_multiplier`, or a `pen` line, that waits for
    /// the hit.
    pub(crate) fn deferred(&self) -> bool {
        self.scope.waits_for_hit()
            && match &self.kind {
                LineKind::Stat { stat, .. } => {
                    [Stats::DAMAGE, Stats::CRIT_CHANCE, Stats::CRIT_MULTIPLIER]
                        .contains(&stat.as_str())
                }
                LineKind::Pen { .. } => true,
                LineKind::Added { .. } | LineKind::Convert { .. } | LineKind::Extra { .. } => false,
            }
    }

    /// Whether it may stand: names and numbers checked, no scoped override,
    /// and no wait for the hit on what a use spends.
    fn check(&self) -> Result<(), String> {
        match &self.kind {
            LineKind::Stat {
                stat,
                modifier,
                per,
            } => {
                if !valid_stat(stat) {
                    return Err(format!(
                        "stat: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
                    ));
                }
                Line::scoped(*modifier, self.scope.clone())?;
                if let Some(per) = per {
                    Per::check_modifier(*modifier)?;
                    if per.stat() == stat {
                        return Err(format!(
                            "per: `{stat}` is the primary its line counts per; a primary takes no `per` line"
                        ));
                    }
                }
                check_at_use(stat, &self.scope)
            }
            LineKind::Added { kind, range } => {
                check_kind(kind)?;
                if !(range.iter().all(|v| v.is_finite()) && 0.0 <= range[0] && range[0] <= range[1])
                {
                    return Err(format!(
                        "added: {kind}: [{}, {}] is not a range with 0 <= min <= max",
                        range[0], range[1]
                    ));
                }
                if self.scope.waits_for_hit() {
                    return Err("an `added` line, spent at a use, may not wait for the hit (`against`, or a state tag in `with`)".to_string());
                }
                Ok(())
            }
            LineKind::Pen { kind, points } => {
                check_kind(kind)?;
                if points.is_finite() {
                    Ok(())
                } else {
                    Err(format!("pen: {kind}: must be finite (got {points})"))
                }
            }
            LineKind::Convert { from, to, pct } | LineKind::Extra { from, to, pct } => {
                check_rule(from, to, *pct)?;
                if self.scope.waits_for_hit() {
                    return Err("a `convert` or `extra` line, spent at a use, may not wait for the hit (`against`, or a state tag in `with`)".to_string());
                }
                Ok(())
            }
        }
    }

    #[track_caller]
    fn checked(self, method: &str) -> Self {
        if let Err(error) = self.check() {
            panic!("SkillLine::{method}: {error}");
        }
        self
    }

    /// The load's check: its filters' tags and its damage type.
    pub(crate) fn check_in(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        self.scope.check(world, field)?;
        match &self.kind {
            LineKind::Added { kind, .. } => {
                check_type(world, &format!("{field}.added"), kind, true)
            }
            LineKind::Pen { kind, .. } => check_type(world, &format!("{field}.pen"), kind, true),
            LineKind::Convert { from, to, .. } | LineKind::Extra { from, to, .. } => {
                let form = if matches!(self.kind, LineKind::Convert { .. }) {
                    "convert"
                } else {
                    "extra"
                };
                check_type(world, &format!("{field}.{form}.from"), from, true)?;
                check_type(world, &format!("{field}.{form}.to"), to, false)
            }
            LineKind::Stat {
                stat,
                per: Some(per),
                ..
            } => check_per(world, field, stat, per),
            LineKind::Stat { per: None, .. } => Ok(()),
        }
    }
}

/// `kind` a tag name.
fn check_kind(kind: &str) -> Result<(), String> {
    if valid_tag(kind) {
        Ok(())
    } else {
        Err(format!(
            "`{kind}` is not a damage type (`[a-z][a-z0-9_]*` segments joined by dots)"
        ))
    }
}

/// A skill's line as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SkillLineFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    modifier: Option<Modifier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    per: Option<Per>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    added: Option<BTreeMap<String, [f32; 2]>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pen: Option<BTreeMap<String, f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    convert: Option<ConversionRuleDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    extra: Option<ConversionRuleDef>,
    #[serde(default, skip_serializing_if = "TagFilter::is_everything")]
    with: TagFilter,
    #[serde(
        default,
        rename = "while",
        skip_serializing_if = "TagFilter::is_everything"
    )]
    holder: TagFilter,
    #[serde(default, skip_serializing_if = "TagFilter::is_everything")]
    against: TagFilter,
}

/// The one entry of a one-type map.
fn only<T>(map: BTreeMap<String, T>, field: &str) -> Result<(String, T), String> {
    let mut entries = map.into_iter();
    match (entries.next(), entries.next()) {
        (Some(entry), None) => Ok(entry),
        _ => Err(format!("{field}: exactly one damage type")),
    }
}

impl TryFrom<SkillLineFields> for SkillLine {
    type Error = String;

    fn try_from(fields: SkillLineFields) -> Result<Self, Self::Error> {
        let kinds = usize::from(fields.stat.is_some() || fields.modifier.is_some())
            + usize::from(fields.added.is_some())
            + usize::from(fields.pen.is_some())
            + usize::from(fields.convert.is_some())
            + usize::from(fields.extra.is_some());
        if kinds != 1 {
            return Err(
                "a line is one of `stat` with `modifier`, `added`, `pen`, `convert` or `extra`"
                    .to_string(),
            );
        }
        if fields.per.is_some() && fields.stat.is_none() {
            return Err("per: only a stat line takes a `per`".to_string());
        }
        let kind = if let Some(added) = fields.added {
            let (kind, range) = only(added, "added")?;
            LineKind::Added { kind, range }
        } else if let Some(pen) = fields.pen {
            let (kind, points) = only(pen, "pen")?;
            LineKind::Pen { kind, points }
        } else if let Some(rule) = fields.convert {
            let (from, to, pct) = rule.into_parts();
            LineKind::Convert { from, to, pct }
        } else if let Some(rule) = fields.extra {
            let (from, to, pct) = rule.into_parts();
            LineKind::Extra { from, to, pct }
        } else if let (Some(stat), Some(modifier)) = (fields.stat, fields.modifier) {
            LineKind::Stat {
                stat,
                modifier,
                per: fields.per.map(Box::new),
            }
        } else {
            return Err("a stat line names its `stat` and its `modifier`".to_string());
        };
        let line = Self {
            kind,
            scope: Scope::new()
                .with(fields.with)
                .while_holder(fields.holder)
                .against(fields.against),
        };
        line.check()?;
        Ok(line)
    }
}

impl From<SkillLine> for SkillLineFields {
    fn from(line: SkillLine) -> Self {
        let rule = |from: &str, to: &str, pct: f32| {
            ConversionRuleDef::new(from, to, pct).expect("a line's rule was checked when made")
        };
        let mut fields = Self {
            stat: None,
            modifier: None,
            per: None,
            added: None,
            pen: None,
            convert: None,
            extra: None,
            with: line.scope.context_filter().clone(),
            holder: line.scope.holder_filter().clone(),
            against: line.scope.against_filter().clone(),
        };
        match line.kind {
            LineKind::Stat {
                stat,
                modifier,
                per,
            } => {
                fields.stat = Some(stat);
                fields.modifier = Some(modifier);
                fields.per = per.map(|per| *per);
            }
            LineKind::Added { kind, range } => fields.added = Some(BTreeMap::from([(kind, range)])),
            LineKind::Pen { kind, points } => fields.pen = Some(BTreeMap::from([(kind, points)])),
            LineKind::Convert { from, to, pct } => fields.convert = Some(rule(&from, &to, pct)),
            LineKind::Extra { from, to, pct } => fields.extra = Some(rule(&from, &to, pct)),
        }
        fields
    }
}

/// An ability's skill sheet (§4.2 of the ARPG design): its bases (damage
/// ranges by type, a crit chance, a cost, a cooldown), the curves its level
/// reads them through, and its skill-local lines, which reach this skill
/// alone under the source `skill:<entry>`. A use resolves it in the
/// ability's tags, its context: the sheet's cost and cooldown replace the
/// ability's, and every payload carries the [`Delivery`] it makes.
///
/// A level curve maps the skill's level (its owner's entry's, plus `add`
/// lines on `skill_level`, from 1 to 40) to a base: a scalar's value, or a
/// damage range's midpoint, the range scaled to it about its midpoint, so
/// it keeps its spread.
///
/// Data form, the `skill` of an `abilities` entry:
///
/// ```json
/// {
///   "bases": { "damage": { "damage.fire": [16, 24] }, "crit_chance": 0.06, "cost": 12 },
///   "levels": { "damage": "cinder_damage_by_level" },
///   "lines": [{ "stat": "damage", "modifier": { "mul": 0.8 } }]
/// }
/// ```
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Line, Modifier, Skill, SkillLine};
///
/// let cinder = Skill::new()
///     .with_damage("damage.fire", 16.0, 24.0)
///     .with_crit_chance(0.06)
///     .with_cost(12.0)
///     .with_line(SkillLine::stat("cost", Line::new(Modifier::Mul(1.3))));
/// assert_eq!(cinder.damage().collect::<Vec<_>>(), [("damage.fire", [16.0, 24.0])]);
/// assert_eq!((cinder.crit_chance(), cinder.cost(), cinder.cooldown()), (Some(0.06), Some(12.0), None));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SkillDef", into = "SkillDef")]
pub struct Skill {
    /// Sorted by type.
    damage: Vec<(String, [f32; 2])>,
    crit_chance: Option<f32>,
    cost: Option<f32>,
    cooldown: Option<f32>,
    /// Seconds a use takes, before `use_speed` (redo 8.7).
    use_time: Option<f32>,
    /// The share of [`use_time`](Self::use_time) before the payloads.
    windup: f32,
    /// Sorted by base.
    levels: Vec<(String, DataRef<Curve>)>,
    lines: Vec<SkillLine>,
    /// The worn weapon block it reads, boxed, as few skills read one (redo
    /// 8.7's second plan).
    weapon: Option<Box<WeaponShare>>,
}

/// The slot a weapon share reads when its data names none.
const MAIN_HAND: &str = "main_hand";

/// An attack's share of the weapon block its holder wears in `slot`.
#[derive(Debug, Clone, PartialEq)]
struct WeaponShare {
    share: f32,
    slot: String,
}

impl Skill {
    /// A skill with no base, curve or line.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The skill, with `min` to `max` of `kind` among its damage bases.
    ///
    /// # Panics
    ///
    /// When `kind` is not a tag name, or the range is not finite with
    /// `0 <= min <= max`.
    #[must_use]
    #[track_caller]
    pub fn with_damage(mut self, kind: &str, min: f32, max: f32) -> Self {
        // Checked as the data form checks it: `SkillLine::added` would panic
        // first, under its own name.
        let base = SkillLine {
            kind: LineKind::Added {
                kind: kind.to_owned(),
                range: [min, max],
            },
            scope: Scope::new(),
        };
        if let Err(error) = base.check() {
            panic!("Skill::with_damage: {error}");
        }
        let at = self
            .damage
            .partition_point(|(name, _)| name.as_str() < kind);
        if self.damage.get(at).is_some_and(|(name, _)| name == kind) {
            self.damage[at].1 = [min, max];
        } else {
            self.damage.insert(at, (kind.to_owned(), [min, max]));
        }
        self
    }

    /// The skill, with a base crit chance in `[0, 1]`.
    ///
    /// # Panics
    ///
    /// When `chance` is outside `[0, 1]`.
    #[must_use]
    #[track_caller]
    pub fn with_crit_chance(mut self, chance: f32) -> Self {
        assert!(
            (0.0..=1.0).contains(&chance),
            "Skill::with_crit_chance: {chance} is not in [0, 1]"
        );
        self.crit_chance = Some(chance);
        self
    }

    /// The skill, with a base cost of at least 0, which replaces its
    /// ability's amount.
    ///
    /// # Panics
    ///
    /// When `cost` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_cost(mut self, cost: f32) -> Self {
        assert!(
            cost.is_finite() && cost >= 0.0,
            "Skill::with_cost: must be finite and >= 0 (got {cost})"
        );
        self.cost = Some(cost);
        self
    }

    /// The skill, with a base cooldown in seconds, which replaces its
    /// ability's.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_cooldown(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds >= 0.0,
            "Skill::with_cooldown: must be finite and >= 0 (got {seconds})"
        );
        self.cooldown = Some(seconds);
        self
    }

    /// The skill, a use of it taking `seconds` before `use_speed`, the
    /// `windup` share of them before its payloads and the rest a recovery
    /// after them, nothing else of its user firing meanwhile.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and above 0, or `windup` is outside
    /// `[0, 1]`.
    #[must_use]
    #[track_caller]
    pub fn with_use_time(mut self, seconds: f32, windup: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds > 0.0,
            "Skill::with_use_time: seconds must be finite and > 0 (got {seconds})"
        );
        assert!(
            (0.0..=1.0).contains(&windup),
            "Skill::with_use_time: windup {windup} is not in [0, 1]"
        );
        self.use_time = Some(seconds);
        self.windup = windup;
        self
    }

    /// The skill, reading `base` (`damage`, `crit_chance`, `cost` or
    /// `cooldown`) at its level through `curve`.
    ///
    /// # Panics
    ///
    /// When `base` is none of those.
    #[must_use]
    #[track_caller]
    pub fn with_level_curve(mut self, base: &str, curve: DataRef<Curve>) -> Self {
        assert!(
            LEVEL_BASES.contains(&base),
            "Skill::with_level_curve: `{base}` is not one of {LEVEL_BASES:?}"
        );
        self.levels.retain(|(name, _)| name != base);
        let at = self
            .levels
            .partition_point(|(name, _)| name.as_str() < base);
        self.levels.insert(at, (base.to_owned(), curve));
        self
    }

    /// The skill, with `line` among its skill-local lines.
    #[must_use]
    pub fn with_line(mut self, line: SkillLine) -> Self {
        self.lines.push(line);
        self
    }

    /// The skill, an attack reading the weapon block its holder wears in
    /// slot `slot` (§4.2 of the ARPG design): the block's parts, after its
    /// item's local lines, `share` times over, join its own by type; the
    /// block's use time and crit chance replace its own and their curves,
    /// its own wind-up share, which needs its own use time, splitting the
    /// block's; its base's tags join the context. With no block worn there,
    /// it reads its own bases.
    ///
    /// # Panics
    ///
    /// When `share` is not finite and above 0, or `slot` is not a name
    /// (`[a-z][a-z0-9_]*`).
    #[must_use]
    #[track_caller]
    pub fn with_weapon_share(mut self, share: f32, slot: &str) -> Self {
        assert!(
            share.is_finite() && share > 0.0,
            "Skill::with_weapon_share: share must be finite and > 0 (got {share})"
        );
        assert!(
            valid_stat(slot),
            "Skill::with_weapon_share: `{slot}` is not a slot name (`[a-z][a-z0-9_]*`)"
        );
        self.weapon = Some(Box::new(WeaponShare {
            share,
            slot: slot.to_owned(),
        }));
        self
    }

    /// Its damage bases, by type.
    pub fn damage(&self) -> impl Iterator<Item = (&str, [f32; 2])> {
        self.damage
            .iter()
            .map(|(kind, range)| (kind.as_str(), *range))
    }

    /// Its base crit chance.
    #[must_use]
    pub fn crit_chance(&self) -> Option<f32> {
        self.crit_chance
    }

    /// Its base cost.
    #[must_use]
    pub fn cost(&self) -> Option<f32> {
        self.cost
    }

    /// Its base cooldown.
    #[must_use]
    pub fn cooldown(&self) -> Option<f32> {
        self.cooldown
    }

    /// Seconds a use takes before `use_speed`, when it is timed.
    #[must_use]
    pub fn use_time(&self) -> Option<f32> {
        self.use_time
    }

    /// The share of its use time before its payloads, 0 untimed.
    #[must_use]
    pub fn windup(&self) -> f32 {
        self.windup
    }

    /// Its skill-local lines, in order.
    #[must_use]
    pub fn lines(&self) -> &[SkillLine] {
        &self.lines
    }

    /// The share of a worn weapon block's parts it adds to its own, when
    /// it reads one.
    #[must_use]
    pub fn weapon_share(&self) -> Option<f32> {
        self.weapon.as_ref().map(|weapon| weapon.share)
    }

    /// The worn slot whose weapon block it reads, when it reads one.
    #[must_use]
    pub fn weapon_slot(&self) -> Option<&str> {
        self.weapon.as_ref().map(|weapon| weapon.slot.as_str())
    }

    /// The load's check: its damage types, curves and lines' tags.
    pub(crate) fn check(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        for (kind, _) in &self.damage {
            check_type(world, &format!("{field}.bases.damage.{kind}"), kind, true)?;
        }
        for (base, curve) in &self.levels {
            curve.check(world, &format!("{field}.levels.{base}"))?;
        }
        for (i, line) in self.lines.iter().enumerate() {
            line.check_in(world, &format!("{field}.lines.{i}"))?;
        }
        Ok(())
    }
}

/// A skill as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SkillDef {
    #[serde(default)]
    bases: BasesDef,
    #[serde(default)]
    levels: BTreeMap<String, DataRef<Curve>>,
    #[serde(default)]
    lines: Vec<SkillLine>,
}

/// A skill's bases as data writes them.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BasesDef {
    #[serde(default)]
    damage: BTreeMap<String, [f32; 2]>,
    #[serde(default, deserialize_with = "optional_unit")]
    crit_chance: Option<f32>,
    #[serde(default, deserialize_with = "optional_non_negative")]
    cost: Option<f32>,
    #[serde(default, deserialize_with = "optional_non_negative")]
    cooldown: Option<f32>,
    #[serde(
        default,
        deserialize_with = "optional_positive",
        skip_serializing_if = "Option::is_none"
    )]
    use_time: Option<f32>,
    #[serde(
        default,
        deserialize_with = "optional_unit",
        skip_serializing_if = "Option::is_none"
    )]
    windup: Option<f32>,
    #[serde(
        default,
        deserialize_with = "optional_positive",
        skip_serializing_if = "Option::is_none"
    )]
    weapon_share: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weapon_slot: Option<String>,
}

/// An optional number in `[0, 1]`, for `deserialize_with`.
fn optional_unit<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<f32>, D::Error> {
    use serde::de::Error as _;
    match Option::<f32>::deserialize(deserializer)? {
        Some(value) if !(0.0..=1.0).contains(&value) => {
            Err(D::Error::custom(format!("must be in [0, 1] (got {value})")))
        }
        value => Ok(value),
    }
}

impl TryFrom<SkillDef> for Skill {
    type Error = String;

    fn try_from(def: SkillDef) -> Result<Self, Self::Error> {
        let mut skill = Skill::new();
        for (kind, [min, max]) in def.bases.damage {
            SkillLine {
                kind: LineKind::Added {
                    kind: kind.clone(),
                    range: [min, max],
                },
                scope: Scope::new(),
            }
            .check()
            .map_err(|e| format!("bases.damage: {e}"))?;
            skill.damage.push((kind, [min, max]));
        }
        if let Some(chance) = def.bases.crit_chance
            && !(0.0..=1.0).contains(&chance)
        {
            return Err(format!("bases.crit_chance: {chance} is not in [0, 1]"));
        }
        for (field, value) in [("cost", def.bases.cost), ("cooldown", def.bases.cooldown)] {
            if let Some(value) = value
                && !(value.is_finite() && value >= 0.0)
            {
                return Err(format!(
                    "bases.{field}: must be finite and >= 0 (got {value})"
                ));
            }
        }
        match (def.bases.use_time, def.bases.windup) {
            (Some(seconds), windup) => {
                if !(seconds.is_finite() && seconds > 0.0) {
                    return Err(format!(
                        "bases.use_time: must be finite and > 0 (got {seconds})"
                    ));
                }
                let windup = windup.unwrap_or(0.0);
                if !(0.0..=1.0).contains(&windup) {
                    return Err(format!("bases.windup: {windup} is not in [0, 1]"));
                }
                skill.use_time = Some(seconds);
                skill.windup = windup;
            }
            (None, Some(_)) => {
                return Err("bases.windup: a wind-up needs a `use_time`".to_owned());
            }
            (None, None) => {}
        }
        match (def.bases.weapon_share, def.bases.weapon_slot) {
            (Some(share), slot) => {
                if !(share.is_finite() && share > 0.0) {
                    return Err(format!(
                        "bases.weapon_share: must be finite and > 0 (got {share})"
                    ));
                }
                let slot = slot.unwrap_or_else(|| MAIN_HAND.to_owned());
                if !valid_stat(&slot) {
                    return Err(format!(
                        "bases.weapon_slot: `{slot}` is not a slot name (`[a-z][a-z0-9_]*`)"
                    ));
                }
                skill.weapon = Some(Box::new(WeaponShare { share, slot }));
            }
            (None, Some(_)) => {
                return Err("bases.weapon_slot: a slot needs a `weapon_share`".to_owned());
            }
            (None, None) => {}
        }
        skill.crit_chance = def.bases.crit_chance;
        skill.cost = def.bases.cost;
        skill.cooldown = def.bases.cooldown;
        for (base, curve) in def.levels {
            if !LEVEL_BASES.contains(&base.as_str()) {
                return Err(format!("levels: `{base}` is not one of {LEVEL_BASES:?}"));
            }
            skill.levels.push((base, curve));
        }
        skill.lines = def.lines;
        Ok(skill)
    }
}

impl From<Skill> for SkillDef {
    fn from(skill: Skill) -> Self {
        Self {
            bases: BasesDef {
                damage: skill.damage.into_iter().collect(),
                crit_chance: skill.crit_chance,
                cost: skill.cost,
                cooldown: skill.cooldown,
                use_time: skill.use_time,
                windup: skill
                    .use_time
                    .and((skill.windup > 0.0).then_some(skill.windup)),
                weapon_share: skill.weapon.as_ref().map(|weapon| weapon.share),
                weapon_slot: skill
                    .weapon
                    .and_then(|weapon| (weapon.slot != MAIN_HAND).then_some(weapon.slot)),
            },
            levels: skill.levels.into_iter().collect(),
            lines: skill.lines,
        }
    }
}

/// A read's sums as a snapshot keeps them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Partial {
    add: f64,
    factor: f64,
    product: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    zero: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    over: Option<f64>,
}

impl Partial {
    fn of(sums: &Sums) -> Self {
        let (add, factor, product, zero, over) = sums.numbers();
        Self {
            add,
            factor,
            product,
            zero,
            over,
        }
    }

    fn sums(self) -> Sums {
        Sums::from_numbers(self.add, self.factor, self.product, self.zero, self.over)
    }
}

/// One damage part a delivery carries: its type and history, its range,
/// its use-time sums on both tracks and its penetration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DeliveryPart {
    pub(crate) kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) history: Vec<String>,
    pub(crate) range: [f32; 2],
    hit: Partial,
    dot: Partial,
    #[serde(default)]
    pen: f32,
}

/// What a skill's use snapshots for its hits (§3.5 of the ARPG design): per
/// damage part its type, history, range, use-time sums on the hit and the
/// damage-over-time tracks and penetration; the crit chance and
/// multiplier sums; the skill's context, its holder's tags at the use and
/// the lines left for the hit; the hit's state tags; and the holder, for
/// credit while it lives. A `spawn` payload adds a clone to what it spawns,
/// a `hitbox` payload arms its hitbox with one for that activation; a hit
/// from either resolves from it ([`DamageRequest::from_delivery`]), never
/// reading its user again, so a user who died, swapped gear or lost a buff
/// changes nothing in flight. It is saved, the holder by save ID, and a hit
/// after its holder is gone has no source. While [`KitExplain`] is kept it
/// carries its sheet's record to its hits' records, never saved.
///
/// [`DamageRequest::from_delivery`]: crate::DamageRequest::from_delivery
#[derive(Debug, Clone, PartialEq)]
pub struct Delivery {
    holder: Option<Entity>,
    /// The skill's level at the use.
    level: f32,
    holder_tags: Tags,
    context: Vec<String>,
    state: Tags,
    /// The targets its family round passed on its pierce, a fork's parents'
    /// included, for its hits' records: unsaved, as the round's family is.
    pub(crate) pierced: u32,
    pub(crate) parts: Vec<DeliveryPart>,
    crit_chance: Partial,
    crit_multiplier: Partial,
    deferred: Vec<(String, SkillLine)>,
    /// The hitbox activation it arms, for one a `hitbox` payload placed.
    activation: Option<u32>,
    /// Its sheet's why-record, while one is kept.
    explain: Option<Box<SheetRecord>>,
    /// The skill's `status_effect` at the use, which its hits' statuses
    /// are built and their damage over time based by.
    status_effect: f32,
}

impl Delivery {
    /// The entity whose use made it, while it is known.
    #[must_use]
    pub fn holder(&self) -> Option<Entity> {
        self.holder
    }

    /// Its skill's level at the use, from 1 to 40.
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// Its parts' damage types and ranges, in order.
    pub fn ranges(&self) -> impl Iterator<Item = (&str, [f32; 2])> {
        self.parts
            .iter()
            .map(|part| (part.kind.as_str(), part.range))
    }

    /// Its skill's context at the use.
    #[must_use]
    pub fn context(&self) -> &[String] {
        &self.context
    }

    /// Its holder's tags at the use, which the hit reads for every
    /// `against`, a defender's lines included.
    #[must_use]
    pub fn holder_tags(&self) -> &Tags {
        &self.holder_tags
    }

    /// Its skill's [`Stats::STATUS_EFFECT`] at the use: the holder's base,
    /// 1 without one, with the lines that reach it in the skill's context.
    #[must_use]
    pub fn status_effect(&self) -> f32 {
        self.status_effect
    }

    /// The state tags its hits carry.
    #[must_use]
    pub fn state(&self) -> &Tags {
        &self.state
    }

    /// It, with the state tags `tags` (`delivery.chained`) on its hits.
    #[must_use]
    pub fn with_state(mut self, tags: Tags) -> Self {
        self.state = tags;
        self
    }

    /// Adds state tag `tag` (`delivery.pierced`, `delivery.forked` or
    /// `delivery.chained`) to its hits from now on.
    pub(crate) fn add_state(&mut self, tag: &str) {
        self.state.insert(tag);
    }

    /// It, arming the hitbox activation `activation`.
    pub(crate) fn armed(mut self, activation: u32) -> Self {
        self.activation = Some(activation);
        self
    }

    /// Whether a hit by an entity whose hitbox is at `activation` carries
    /// it: one a spawn carries always, one an armed hitbox carries for its
    /// activation alone.
    pub(crate) fn reaches(&self, activation: Option<u32>) -> bool {
        self.activation.is_none() || self.activation == activation
    }

    /// The holder while it lives in `world`.
    pub(crate) fn credit(&self, world: &World) -> Option<Entity> {
        self.holder.filter(|&holder| world.is_alive(holder))
    }

    /// The parts' amounts at a hit on a target with `target` tags, in the
    /// hit's `context` (its track and the state tags among it): the
    /// deferred lines folded in, one range draw `u` shared by every part,
    /// the factors, then the crit draw `crit` under the chance; each part's
    /// amount in `f64` and its penetration, and whether it crit. With a
    /// `record`, each part's lines, sums and origins go in it with the
    /// draws and the sheet's record.
    pub(crate) fn amounts(
        &self,
        target: Option<&Tags>,
        u: f32,
        crit: f32,
        out: &mut Vec<(f64, f32, f64)>,
        mut record: Option<&mut HitRecord>,
    ) -> bool {
        out.clear();
        let mut chance = self.crit_chance.sums();
        let mut multiplier = self.crit_multiplier.sums();
        let at_hit = [
            TagSet::Names(&self.context),
            TagSet::Name(TRACK_HIT),
            TagSet::Tags(&self.state),
        ];
        let read = Read::new(&at_hit)
            .holder(Some(&self.holder_tags))
            .against(target);
        for (_, line) in &self.deferred {
            if let LineKind::Stat { stat, modifier, .. } = &line.kind
                && read.reach_scope(&line.scope) == Reach::Applies
            {
                match stat.as_str() {
                    Stats::CRIT_CHANCE => chance.fold(*modifier),
                    Stats::CRIT_MULTIPLIER => multiplier.fold(*modifier),
                    _ => {}
                }
            }
        }
        for (at, part) in self.parts.iter().enumerate() {
            let sets = [
                TagSet::Names(&self.context),
                TagSet::Name(TRACK_HIT),
                TagSet::Tags(&self.state),
                TagSet::Name(&part.kind),
                TagSet::Names(&part.history),
            ];
            let read = Read::new(&sets)
                .holder(Some(&self.holder_tags))
                .against(target);
            let mut hit = part.hit.sums();
            let mut pen = part.pen;
            for (_, line) in &self.deferred {
                if read.reach_scope(&line.scope) != Reach::Applies {
                    continue;
                }
                match &line.kind {
                    LineKind::Stat { stat, modifier, .. } if stat == Stats::DAMAGE => {
                        hit.fold(*modifier);
                    }
                    LineKind::Pen { kind, points } if covers(&part.kind, kind) => pen += points,
                    _ => {}
                }
            }
            // The damage-over-time track: its sums with the deferred lines
            // its read meets.
            let at_dot = [
                TagSet::Names(&self.context),
                TagSet::Name(TRACK_DOT),
                TagSet::Tags(&self.state),
                TagSet::Name(&part.kind),
                TagSet::Names(&part.history),
            ];
            let dot_read = Read::new(&at_dot)
                .holder(Some(&self.holder_tags))
                .against(target);
            let mut dot = part.dot.sums();
            for (_, line) in &self.deferred {
                if let LineKind::Stat { stat, modifier, .. } = &line.kind
                    && stat == Stats::DAMAGE
                    && dot_read.reach_scope(&line.scope) == Reach::Applies
                {
                    dot.fold(*modifier);
                }
            }
            let [min, max] = part.range;
            let rolled = f64::from(min) + f64::from(u) * (f64::from(max) - f64::from(min));
            let dot_base = rolled * factor_of(&dot) * f64::from(self.status_effect);
            out.push((rolled * factor_of(&hit), pen.clamp(0.0, 1.0), dot_base));
            if let Some(record) = record.as_deref_mut() {
                let noted = self.noted(at, target, &read, &hit, rolled);
                record.parts.push(noted);
            }
        }
        let chance = chance.value(0.0, 1.0);
        let multiplier = multiplier.value(1.0, f32::INFINITY);
        let roll = crit;
        let crit = roll < chance;
        if crit {
            for (amount, _, _) in out.iter_mut() {
                *amount *= f64::from(multiplier);
            }
        }
        if let Some(record) = record {
            record.draw = Some(u);
            record.crit = CritRecord::Drawn {
                chance,
                roll,
                multiplier,
            };
            record.sheet.clone_from(&self.explain);
            record.pierced = self.pierced;
            if crit {
                for part in &mut record.parts {
                    part.crit = f64::from(multiplier);
                    part.before *= part.crit;
                }
            }
        }
        crit
    }

    /// Part `at`'s record at a hit `read` met: the lines of its use from the
    /// sheet's record, those the use left for the hit as the read met them,
    /// its origins, its sums `hit` and its amount `rolled` at the draw.
    fn noted(
        &self,
        at: usize,
        target: Option<&Tags>,
        read: &Read<'_>,
        hit: &Sums,
        rolled: f64,
    ) -> HitPartRecord {
        let part = &self.parts[at];
        let used = self.explain.as_ref().and_then(|sheet| sheet.parts.get(at));
        let mut lines: Vec<LineRecord> = used.map_or_else(Vec::new, |used| {
            used.lines
                .iter()
                .filter(|line| line.outcome != LineOutcome::Deferred)
                .cloned()
                .collect()
        });
        let bare_sets = [
            TagSet::Names(&self.context),
            TagSet::Name(TRACK_HIT),
            TagSet::Tags(&self.state),
            TagSet::Name(&part.kind),
        ];
        let bare = Read::new(&bare_sets)
            .holder(Some(&self.holder_tags))
            .against(target);
        for (source, line) in &self.deferred {
            let (stat, modifier) = match &line.kind {
                LineKind::Stat { stat, modifier, .. } if stat == Stats::DAMAGE => {
                    (Stats::DAMAGE, *modifier)
                }
                LineKind::Pen { kind, points } if covers(&part.kind, kind) => {
                    ("pen", Modifier::Add(*points))
                }
                _ => continue,
            };
            let outcome = outcome(
                read.reach_scope(&line.scope),
                || bare.reach_scope(&line.scope),
                |skip| why(skip, &line.scope, read, Some(&self.holder_tags), target),
            );
            lines.push(LineRecord {
                source: source.clone(),
                stat: stat.to_owned(),
                modifier,
                scope: line.scope.clone(),
                read: ReadAt::Hit,
                outcome,
            });
        }
        let factor = factor_of(hit);
        HitPartRecord {
            tags: vec![part.kind.clone()],
            history: part.history.clone(),
            origins: used.map_or_else(Vec::new, |used| used.origins.clone()),
            base: rolled,
            lines,
            pct: hit.pct(),
            mul: hit.mul(),
            factor,
            crit: 1.0,
            before: rolled * factor,
            resist: None,
            taken: 1.0,
            after: 0.0,
            immune: false,
        }
    }
}

/// The damage factor `(1 + Σpct) × Πmul` of a part's sums, 0 below 0; an
/// override wins.
fn factor_of(sums: &Sums) -> f64 {
    if let Some(over) = sums.override_value() {
        return over.max(0.0);
    }
    ((1.0 + sums.pct()) * sums.mul()).max(0.0)
}

/// A delivery as a save writes it, its holder by reference.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeliverySave {
    level: f32,
    #[serde(default, skip_serializing_if = "Tags::is_empty")]
    holder_tags: Tags,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    context: Vec<String>,
    #[serde(default, skip_serializing_if = "Tags::is_empty")]
    state: Tags,
    parts: Vec<DeliveryPart>,
    crit_chance: Partial,
    crit_multiplier: Partial,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    deferred: Vec<(String, SkillLine)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    activation: Option<u32>,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    status_effect: f32,
}

fn one() -> f32 {
    1.0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_one(value: &f32) -> bool {
    *value == 1.0
}

impl From<&Delivery> for DeliverySave {
    fn from(delivery: &Delivery) -> Self {
        Self {
            level: delivery.level,
            holder_tags: delivery.holder_tags.clone(),
            context: delivery.context.clone(),
            state: delivery.state.clone(),
            parts: delivery.parts.clone(),
            crit_chance: delivery.crit_chance,
            crit_multiplier: delivery.crit_multiplier,
            deferred: delivery.deferred.clone(),
            activation: delivery.activation,
            status_effect: delivery.status_effect,
        }
    }
}

impl From<DeliverySave> for Delivery {
    fn from(save: DeliverySave) -> Self {
        Self {
            holder: None,
            level: save.level.clamp(LEVELS.0, LEVELS.1),
            holder_tags: save.holder_tags,
            context: save.context,
            state: save.state,
            pierced: 0,
            parts: save.parts,
            crit_chance: save.crit_chance,
            crit_multiplier: save.crit_multiplier,
            deferred: save.deferred,
            activation: save.activation,
            explain: None,
            status_effect: if save.status_effect.is_finite() {
                save.status_effect.max(0.0)
            } else {
                1.0
            },
        }
    }
}

impl Serialize for Delivery {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        DeliverySave::from(self).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Delivery {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        DeliverySave::deserialize(deserializer).map(Delivery::from)
    }
}

/// The descriptions of a skill's shapes: `skill`, `skill_bases` and
/// `skill_line`.
pub(crate) fn describe_skills(
    world: &mut World,
    skill: &'static str,
    bases: &'static str,
    line: &'static str,
) {
    let filter = |name: &'static str, doc: &'static str| {
        FieldDescription::new(name, FieldType::Filter, doc).default("null")
    };
    let shapes = [
        ComponentDescription::new(
            skill,
            "An ability's skill sheet: its bases, the curves its level reads them through, and its skill-local lines.",
        )
        .field(
            FieldDescription::new(
                "bases",
                FieldType::Shape(bases),
                "the sheet's own values before any line",
            )
            .default(r#"{ "damage": {}, "crit_chance": null, "cost": null, "cooldown": null }"#),
        )
        .field(
            FieldDescription::new(
                "levels",
                FieldType::Object("base (`damage`, `crit_chance`, `cost` or `cooldown`) → curves ID"),
                "each read at the skill's level, its owner's entry's plus `add` lines on `skill_level`, 1 to 40; a damage range scaled about its midpoint to the curve's value",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "lines",
                FieldType::List(Box::new(FieldType::Shape(line))),
                "skill-local lines, under the source `skill:<entry>`",
            )
            .default("[]"),
        )
        .sample(r#"{ "bases": { "damage": { "damage.fire": [16, 24] }, "cost": 12 } }"#)
        .roundtrip(round_trip::<SkillDef>),
        ComponentDescription::new(bases, "A skill sheet's own values.")
            .field(
                FieldDescription::new(
                    "damage",
                    FieldType::Object("damage type → [min, max]"),
                    "a part's range by type, 0 <= min <= max; the load checks each type",
                )
                .default("{}"),
            )
            .field(
                FieldDescription::new(
                    "crit_chance",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Inclusive(1.0),
                    },
                    "the chance its hits crit, before lines",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "cost",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Open,
                    },
                    "replaces the ability's cost amount, its stat the ability's",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "cooldown",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Open,
                    },
                    "replaces the ability's cooldown, in seconds",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "use_time",
                    FieldType::F32 {
                        min: Bound::Exclusive(0.0),
                        max: Bound::Open,
                    },
                    "seconds a use takes before `use_speed`: its wind-up, then its payloads, then its recovery, nothing else of its user firing meanwhile; null fires at once as before",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "windup",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Inclusive(1.0),
                    },
                    "the share of `use_time` before the payloads, the rest the recovery after them; null is 0, and it needs `use_time`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "weapon_share",
                    FieldType::F32 {
                        min: Bound::Exclusive(0.0),
                        max: Bound::Open,
                    },
                    "an attack's share of the weapon block its holder wears in `weapon_slot`: the block's parts, after its item's local lines, times the share join the skill's own by type, its use time and crit chance replace the skill's and their curves, the skill's `windup` splitting the block's time, and its base's tags join the context; with no block worn there, the skill's own; null reads no weapon",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "weapon_slot",
                    FieldType::Text,
                    "the worn slot whose block `weapon_share` reads; null is `main_hand`, and it needs `weapon_share`",
                )
                .default("null"),
            )
            .sample("{}")
            .roundtrip(round_trip::<BasesDef>),
        ComponentDescription::new(
            line,
            "A line a skill reads: a stat's modifier, flat damage of a type, or penetration for a type's parts, with its filters.",
        )
        .field(
            FieldDescription::new(
                "stat",
                FieldType::Text,
                "the stat its `modifier` changes; beside `modifier` alone",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new("modifier", FieldType::Shape(MODIFIER), "the change, with `stat`")
                .default("null"),
        )
        .field(
            FieldDescription::new(
                "per",
                FieldType::Shape(PER),
                "a stat line counted per a primary: an `add` or `pct` line's value times `floor(primary / step)`, the holder's at the use; frozen into a line left for the hit",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "added",
                FieldType::Object("one damage type → [min, max]"),
                "flat damage added to that type's part; may not wait for the hit",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "pen",
                FieldType::Object("one damage type → points"),
                "penetration for the parts of that type and its descendants, by type or history",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "convert",
                FieldType::Shape(CONVERSION_RULE),
                "a share of each part of `from` (or a descendant) converted to `to` at a use, its history the part's and its type; may not wait for the hit",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "extra",
                FieldType::Shape(CONVERSION_RULE),
                "a share of each part whose type or history carries `from` added as `to` after the conversion; may not wait for the hit",
            )
            .default("null"),
        )
        .field(filter("with", "read only where it passes the context: the skill's tags, a part's track, type and history"))
        .field(filter("while", "read only while it passes the holder's tags at the use"))
        .field(filter(
            "against",
            "read at the hit, against the target's tags; only `damage`, `crit_chance`, `crit_multiplier` and `pen` may wait for the hit",
        ))
        .sample(r#"{ "stat": "damage", "modifier": { "mul": 0.8 } }"#)
        .roundtrip(round_trip::<SkillLine>),
    ];
    for shape in shapes {
        describe_shape(world, shape);
    }
}

/// The key a save holds a delivery's holder under.
const HOLDER: &str = "holder";

/// [`Delivery`] as a save holds it, its holder by save ID: one gone before
/// the save, or without a save ID, comes back as none.
pub(crate) fn delivery_saved() -> SaveOptions<Delivery> {
    SaveOptions::<Delivery>::form::<DeliverySave>().refs(RefCodec {
        save: |delivery, out: &mut RefWriter<'_>| {
            if let Some(holder) = delivery.holder {
                out.put(HOLDER, holder);
            }
        },
        load: |delivery, refs: &RefReader<'_>| {
            delivery.holder = refs.first(HOLDER);
        },
        keys: |delivery| {
            delivery
                .holder
                .map(|_| HOLDER.to_owned())
                .into_iter()
                .collect()
        },
    })
}

/// What a use of a skilled ability resolved: its cost and cooldown,
/// which replace the ability's, the delivery its payloads carry, and the
/// lines on its count stats.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sheet {
    pub(crate) cost: Option<f32>,
    pub(crate) cooldown: f32,
    pub(crate) delivery: Delivery,
    /// The lines on each of [`COUNT_STATS`] at the use, folded from 0, so
    /// each payload starts them from its own value.
    counts: [Partial; COUNT_STATS.len()],
    /// The lines on `projectile_speed` at the use, folded from 0, so each
    /// payload starts them from its own speed (redo 8.7).
    speed: Partial,
    /// `area` at the use: 1 with its lines, within [`AREA_BOUNDS`].
    area: f32,
    /// A timed use's wind-up and recovery in seconds, both 0 untimed.
    windup: f32,
    recovery: f32,
}

/// The bounds a sheet holds `use_speed` to, whatever a game declares.
const USE_SPEED_BOUNDS: [f32; 2] = [0.1, 10.0];

/// The bounds a sheet's `area` is held to.
const AREA_BOUNDS: [f32; 2] = [0.1, 10.0];

/// Speed `base` with `lines`, a sheet's `projectile_speed` lines folded
/// from 0: at least 0 and finite.
fn speed_from(lines: Partial, base: f32) -> f32 {
    Sums::from_numbers(
        lines.add + f64::from(base),
        lines.factor,
        lines.product,
        lines.zero,
        lines.over,
    )
    .value(0.0, f32::MAX)
}

/// The state tag a burst's later runs' hits carry.
const REPEATED: &str = "delivery.repeated";

/// The count stats a use reads (§4.3 of the ARPG design), each with its
/// bounds, floored after its lines.
const COUNT_STATS: [(&str, f32, f32); 5] = [
    (Stats::PROJECTILE_COUNT, 1.0, 32.0),
    (Stats::PIERCE, 0.0, 16.0),
    (Stats::REPEATS, 0.0, 8.0),
    (Stats::CHAIN, 0.0, 16.0),
    (Stats::FORK, 0.0, 3.0),
];

/// Whether `stat` is a count stat, which a use floors to a whole number.
pub(crate) fn is_count(stat: &str) -> bool {
    COUNT_STATS.iter().any(|&(name, ..)| name == stat)
}

impl Sheet {
    /// Count stat `stat` for a payload whose own value is `base`: `base`
    /// with the stat's lines at the use, clamped to the stat's bounds,
    /// then floored; `base` for a stat that is not a count.
    pub(crate) fn count(&self, stat: &str, base: u32) -> u32 {
        let Some(i) = COUNT_STATS.iter().position(|&(name, ..)| name == stat) else {
            return base;
        };
        let (_, min, max) = COUNT_STATS[i];
        let lines = self.counts[i];
        let sums = Sums::from_numbers(
            lines.add + f64::from(base),
            lines.factor,
            lines.product,
            lines.zero,
            lines.over,
        );
        sums.value(min, max).floor() as u32
    }

    /// A payload's own speed `base` with the sheet's `projectile_speed`
    /// lines, at least 0 and finite.
    pub(crate) fn speed(&self, base: f32) -> f32 {
        speed_from(self.speed, base)
    }

    /// A timed use's wind-up and recovery in seconds; none untimed.
    pub(crate) fn timing(&self) -> Option<(f32, f32)> {
        (self.windup + self.recovery > 0.0).then_some((self.windup, self.recovery))
    }

    /// What its area scales a length by: the area's square root, exactly 1
    /// at an area of 1.
    pub(crate) fn reach_scale(&self) -> f32 {
        self.area.sqrt()
    }

    /// It for a burst's later runs: its delivery's hits marked
    /// `delivery.repeated`.
    pub(crate) fn repeated(mut self) -> Self {
        self.delivery.state.insert(REPEATED);
        self
    }
}

/// A line a sheet reads, with its source: one of the holder's stat lines,
/// or a skill line.
#[derive(Clone, Copy)]
enum Source<'a> {
    Stat(&'a str, StatLine<'a>),
    Skill(&'a str, &'a SkillLine),
}

impl<'a> Source<'a> {
    /// The source key that placed the line.
    fn source(self) -> &'a str {
        match self {
            Source::Stat(_, stat_line) => stat_line.source(),
            Source::Skill(source, _) => source,
        }
    }
}

/// `curve`'s definition.
fn curve_of<'a>(world: &'a World, curve: &'a DataRef<Curve>) -> Option<&'a Curve> {
    match world.get_resource::<DataRegistry>() {
        Some(data) => curve.resolve(data),
        None => curve.as_inline(),
    }
}

/// A part between its base and its snapshot: its type, its history (the
/// types it came from, sorted), its range and, while a record is kept,
/// where it came from.
struct Working {
    kind: String,
    history: Vec<String>,
    range: [f64; 2],
    origins: Vec<PartOrigin>,
}

impl Working {
    /// A base part of `kind` over `range`, the skill's own or an `added`
    /// line's, its origin kept while `explaining`.
    fn base(kind: &str, range: [f64; 2], added: Option<&str>, explaining: bool) -> Self {
        let origins = if explaining {
            vec![PartOrigin::new(kind, range.map(|v| v as f32), added)]
        } else {
            Vec::new()
        };
        Self {
            kind: kind.to_owned(),
            history: Vec::new(),
            range,
            origins,
        }
    }

    /// Its origins, each with `step` after its own: none while none is kept.
    fn stepped(&self, step: impl FnOnce() -> OriginStep) -> Vec<PartOrigin> {
        if self.origins.is_empty() {
            Vec::new()
        } else {
            PartOrigin::stepped(&self.origins, &step())
        }
    }
}

/// A conversion or extra line's rule: its types and share, its scope and
/// its source.
struct Rule<'a> {
    from: &'a str,
    to: &'a str,
    pct: f32,
    scope: &'a Scope,
    source: &'a str,
}

/// A line's rule of one kind: [`SkillLine::as_convert`] or
/// [`SkillLine::as_extra`].
type RuleOf = fn(&SkillLine) -> Option<(&str, &str, f32)>;

/// Whether `rule` reaches a part of `kind` and `history` at the use: its
/// filters read in the skill's context and the part's type and history.
fn rule_reaches(
    scope: &Scope,
    context: &[String],
    holder: Option<&Tags>,
    kind: &str,
    history: &[String],
) -> bool {
    let sets = [
        TagSet::Names(context),
        TagSet::Name(kind),
        TagSet::Names(history),
    ];
    Read::new(&sets).holder(holder).reach_scope(scope) == Reach::Applies
}

/// `history` with `kind` added, sorted and deduplicated.
fn grown(history: &[String], kind: &str) -> Vec<String> {
    let mut grown = history.to_vec();
    grown.push(kind.to_owned());
    grown.sort();
    grown.dedup();
    grown
}

/// §6.2 step 6: in one pass, each part's matching `convert` lines (its type
/// `from` or a descendant) take their shares, normalized past 1, each a part
/// of `to` whose history is the part's plus its type; the remainder stays,
/// first.
fn convert(
    parts: Vec<Working>,
    rules: &[Rule<'_>],
    context: &[String],
    holder: Option<&Tags>,
) -> Vec<Working> {
    let mut out = Vec::with_capacity(parts.len());
    for part in parts {
        let matching: Vec<&Rule<'_>> = rules
            .iter()
            .filter(|rule| {
                covers(&part.kind, rule.from)
                    && rule_reaches(rule.scope, context, holder, &part.kind, &part.history)
            })
            .collect();
        if matching.is_empty() {
            out.push(part);
            continue;
        }
        let sum: f64 = matching.iter().map(|rule| f64::from(rule.pct)).sum();
        if sum < 1.0 {
            let keep = 1.0 - sum;
            out.push(Working {
                kind: part.kind.clone(),
                history: part.history.clone(),
                range: part.range.map(|v| v * keep),
                origins: part.stepped(|| OriginStep::Kept(keep as f32)),
            });
        }
        for rule in matching {
            let share = if sum > 1.0 {
                f64::from(rule.pct) / sum
            } else {
                f64::from(rule.pct)
            };
            out.push(Working {
                kind: rule.to.to_owned(),
                history: grown(&part.history, &part.kind),
                range: part.range.map(|v| v * share),
                origins: part.stepped(|| OriginStep::Converted {
                    share: share as f32,
                    to: rule.to.to_owned(),
                    source: rule.source.to_owned(),
                }),
            });
        }
    }
    out
}

/// §6.2 step 7: in one pass over the converted parts, each `extra` line adds
/// `pct` of every part whose type or history carries `from` as a part of
/// `to`, its history that part's plus its type; an extra part makes none.
fn extra(
    parts: Vec<Working>,
    rules: &[Rule<'_>],
    context: &[String],
    holder: Option<&Tags>,
) -> Vec<Working> {
    let mut added = Vec::new();
    for part in &parts {
        for rule in rules {
            let carries = covers(&part.kind, rule.from)
                || part.history.iter().any(|kind| covers(kind, rule.from));
            if carries && rule_reaches(rule.scope, context, holder, &part.kind, &part.history) {
                let pct = f64::from(rule.pct);
                added.push(Working {
                    kind: rule.to.to_owned(),
                    history: grown(&part.history, &part.kind),
                    range: part.range.map(|v| v * pct),
                    origins: part.stepped(|| OriginStep::Extra {
                        share: rule.pct,
                        to: rule.to.to_owned(),
                        source: rule.source.to_owned(),
                    }),
                });
            }
        }
    }
    let mut parts = parts;
    parts.extend(added);
    parts
}

/// §6.2 step 8: parts of equal type and history merged, in first-appearance
/// order, their origins together; a part of nothing drops.
fn merge(parts: Vec<Working>) -> Vec<Working> {
    let mut out: Vec<Working> = Vec::with_capacity(parts.len());
    for part in parts {
        if part.range[0] <= 0.0 && part.range[1] <= 0.0 {
            continue;
        }
        match out
            .iter_mut()
            .find(|known| known.kind == part.kind && known.history == part.history)
        {
            Some(known) => {
                known.range[0] += part.range[0];
                known.range[1] += part.range[1];
                known.origins.extend(part.origins);
            }
            None => out.push(part),
        }
    }
    out
}

/// Resolves `entry`'s sheet for `holder`'s use of `ability` with `skill`
/// (§6.2 steps 1–3, 5 and 9 of the ARPG design), from the holder's stat
/// lines, its holder-wide skill lines and the skill's own and placed
/// lines, read in the ability's tags.
pub(crate) fn resolve(
    world: &World,
    holder: Entity,
    entry: &str,
    ability: &Ability,
    skill: &Skill,
) -> Sheet {
    resolve_with(world, holder, entry, ability, skill, Recording::Use).0
}

/// What a resolve records: at a use, its record into [`KitExplain`]'s ring
/// and its delivery while the World holds the ring; for an explain (redo
/// 8.7), a record returned and kept nowhere, with `stat` read as the use
/// reads it, or as a hit on a holder of `against`'s tags would.
#[derive(Debug, Clone, Copy)]
enum Recording<'a> {
    Use,
    Explain {
        stat: &'a str,
        against: Option<&'a Tags>,
    },
}

/// A `per` as an explain shows it: the primary it reads, its step and its
/// coefficient now.
pub(crate) type PerShown = (String, f32, f32);

/// An explain's resolve (redo 8.7): the sheet's record, kept in no ring;
/// its context; and the asked stat as the use reads it, or as a hit on the
/// `against` tags would, with each of its lines' `per` when it is a skill
/// line counted per a primary.
pub(crate) struct Explained {
    pub(crate) record: SheetRecord,
    pub(crate) context: Vec<String>,
    pub(crate) stat: StatRecord,
    pub(crate) per: Vec<Option<PerShown>>,
}

/// Resolves `entry`'s sheet as [`resolve`] does for an explain: nothing
/// spent, set or drawn, and [`KitExplain`]'s ring left as it was.
pub(crate) fn resolve_explained(
    world: &World,
    holder: Entity,
    entry: &str,
    ability: &Ability,
    skill: &Skill,
    stat: &str,
    against: Option<&Tags>,
) -> Explained {
    let mode = Recording::Explain { stat, against };
    let (_, explained) = resolve_with(world, holder, entry, ability, skill, mode);
    explained.expect("an explain's resolve records")
}

/// A skill entry's links, in order, by a use's rule (redo 8.7): each is
/// inert when the `supports` kind lacks its ID, when its filter misses the
/// skill's `own` tags, or when an earlier applied support shares its
/// group; else applied, and pushed on `applied`. `each` takes each link's
/// ID and why it is inert, the names a filter misses only when `misses`.
/// A use's sheet and its handlers (redo 8.7's second plan) both read its
/// links through it.
pub(crate) fn apply_links<'a>(
    data: Option<&'a DataRegistry>,
    links: impl IntoIterator<Item = &'a str>,
    own: &[String],
    misses: bool,
    applied: &mut Vec<(&'a str, &'a Support)>,
    mut each: impl FnMut(&'a str, Option<InertReason>),
) {
    for id in links {
        let support = data.and_then(|data| data.get::<Support>(id));
        let reason = match support {
            None => Some(InertReason::Unknown),
            Some(support) if !support.passes(own) => Some(InertReason::Filter(if misses {
                support.misses(own)
            } else {
                Vec::new()
            })),
            Some(support) => support.group().and_then(|group| {
                applied
                    .iter()
                    .find(|(_, earlier)| earlier.group() == Some(group))
                    .map(|&(earlier, _)| InertReason::Group(earlier.to_owned()))
            }),
        };
        if let (None, Some(support)) = (&reason, support) {
            applied.push((id, support));
        }
        each(id, reason);
    }
}

fn resolve_with(
    world: &World,
    holder: Entity,
    entry: &str,
    ability: &Ability,
    skill: &Skill,
    mode: Recording<'_>,
) -> (Sheet, Option<Explained>) {
    let stats = world.get::<Stats>(holder);
    let holder_tags = world.get::<Tags>(holder);
    let abilities = world.get::<Abilities>(holder);
    let explain = world.get_resource::<KitExplain>();
    // Whether this resolve builds its why-record: a use's while the World
    // holds the ring, an explain's always.
    let recording = explain.is_some() || matches!(mode, Recording::Explain { .. });
    let own_tags = ability.tags();
    // The weapon block an attack's share reads, worn in its slot (redo
    // 8.7's second plan); else none, and the skill's own bases.
    let worn = skill.weapon.as_deref().and_then(|weapon| {
        worn_block(world, holder, &weapon.slot).map(|worn| (f64::from(weapon.share), worn))
    });

    // The links, in order, by the use's rule.
    let mut applied: Vec<(&str, &Support)> = Vec::new();
    let mut support_records: Vec<SupportRecord> = Vec::new();
    apply_links(
        world.get_resource::<DataRegistry>(),
        abilities
            .into_iter()
            .flat_map(|abilities| abilities.links(entry)),
        own_tags,
        recording,
        &mut applied,
        |id, reason| {
            if recording {
                support_records.push(SupportRecord {
                    id: id.to_owned(),
                    applied: reason.is_none(),
                    reason,
                });
            }
        },
    );
    // An applied support's added tags join the context its lines and the
    // rest read, at the use and at the hit; never another support's filter.
    // A worn block's base's tags join it after them, so they never unlock
    // a support either.
    let context: Cow<'_, [String]> = if worn.is_some()
        || applied
            .iter()
            .any(|(_, support)| !support.adds_tags().is_empty())
    {
        let mut names = own_tags.to_vec();
        let added = applied
            .iter()
            .flat_map(|(_, support)| support.adds_tags().iter().map(String::as_str))
            .chain(worn.iter().flat_map(|(_, worn)| worn.base.tags()));
        for tag in added {
            if !names.iter().any(|name| name == tag) {
                names.push(tag.to_owned());
            }
        }
        Cow::Owned(names)
    } else {
        Cow::Borrowed(own_tags)
    };
    let context: &[String] = &context;
    let support_sources: Vec<String> = applied
        .iter()
        .map(|(id, _)| format!("support:{id}"))
        .collect();

    let own_source = format!("skill:{entry}");
    let mut local: Vec<(&str, &SkillLine)> = skill
        .lines
        .iter()
        .map(|line| (own_source.as_str(), line))
        .collect();
    for (source, (_, support)) in support_sources.iter().zip(&applied) {
        local.extend(support.lines().iter().map(|line| (source.as_str(), line)));
    }
    if let Some(abilities) = abilities {
        local.extend(abilities.skill_lines(entry));
        local.extend(abilities.holder_lines());
    }
    let lines_on = |stat: &'static str| {
        stats
            .into_iter()
            .flat_map(move |stats| {
                stats
                    .lines_on(stat)
                    .map(move |line| Source::Stat(stat, line))
            })
            .chain(
                local
                    .iter()
                    .filter(move |(_, line)| line.as_stat().is_some_and(|(name, _)| name == stat))
                    .map(|&(source, line)| Source::Skill(source, line)),
            )
    };
    let reach = |read: &Read<'_>, line: Source<'_>| match line {
        Source::Stat(_, StatLine::Modifier(..)) => Reach::Applies,
        Source::Stat(_, stat_line) => stat_line
            .scope()
            .map_or(Reach::Applies, |scope| read.reach_scope(scope)),
        Source::Skill(_, line) => read.reach_scope(&line.scope),
    };
    let modifier_of = |line: Source<'_>| match line {
        Source::Stat(_, stat_line) => stat_line.modifier(),
        Source::Skill(_, line) => line.modifier_for(stats).unwrap_or(Modifier::Add(0.0)),
    };
    let scope_of = |line: Source<'_>| match line {
        Source::Stat(_, stat_line) => stat_line.scope().cloned().unwrap_or_default(),
        Source::Skill(_, line) => line.scope.clone(),
    };
    let in_context = [TagSet::Names(context)];
    let at_use = Read::new(&in_context).holder(holder_tags).at_use();

    // The level: the entry's, plus `add` lines in the context.
    let entry_level = abilities.and_then(|a| a.level(entry)).unwrap_or(1) as f32;
    let mut level = entry_level;
    for line in lines_on(Stats::SKILL_LEVEL) {
        if let (Reach::Applies, Modifier::Add(v)) = (reach(&at_use, line), modifier_of(line)) {
            level += v;
        }
    }
    let level = level.clamp(LEVELS.0, LEVELS.1);
    let curve_at = |base: &str| {
        skill
            .levels
            .iter()
            .find(|(name, _)| name == base)
            .and_then(|(_, curve)| curve_of(world, curve))
            .map(|curve| curve.at(level))
    };

    // A sheet stat: its base, then the lines that reach it at the use.
    let sums_of = |stat: &'static str, base: f32| {
        let mut sums = Sums::new(base);
        for line in lines_on(stat) {
            if reach(&at_use, line) == Reach::Applies {
                sums.fold(modifier_of(line));
            }
        }
        sums
    };
    // A worn block's crit chance replaces the skill's own and its curve.
    let own_crit = match &worn {
        Some((_, worn)) => worn.block.crit_chance(),
        None => curve_at("crit_chance").or(skill.crit_chance).unwrap_or(0.0),
    };
    let crit_base = own_crit
        + stats
            .and_then(|s| s.base(Stats::CRIT_CHANCE))
            .unwrap_or(0.0);
    let crit_chance = sums_of(Stats::CRIT_CHANCE, crit_base);
    let multiplier_base = stats
        .and_then(|s| s.base(Stats::CRIT_MULTIPLIER))
        .unwrap_or(CRIT_MULTIPLIER);
    let crit_multiplier = sums_of(Stats::CRIT_MULTIPLIER, multiplier_base);
    let cost_base = curve_at("cost")
        .or(skill.cost)
        .or(ability.cost().map(|(_, amount)| amount));
    let cost_scale = ability
        .cost_scale()
        .and_then(|scale| stats?.get(scale))
        .unwrap_or(1.0);
    let cost = cost_base
        .map(|base| (sums_of(Stats::COST, base).value(0.0, f32::INFINITY) * cost_scale).max(0.0));
    let cooldown_base = curve_at("cooldown")
        .or(skill.cooldown)
        .unwrap_or(ability.cooldown());
    let cooldown = sums_of(Stats::COOLDOWN, cooldown_base).value(0.0, f32::INFINITY);
    let status_effect_base = stats
        .and_then(|s| s.base(Stats::STATUS_EFFECT))
        .unwrap_or(1.0);
    let status_effect = sums_of(Stats::STATUS_EFFECT, status_effect_base).value(0.0, f32::INFINITY);
    let counts = COUNT_STATS.map(|(stat, ..)| Partial::of(&sums_of(stat, 0.0)));
    let speed = Partial::of(&sums_of(Stats::PROJECTILE_SPEED, 0.0));
    let area = sums_of(Stats::AREA, 1.0).value(AREA_BOUNDS[0], AREA_BOUNDS[1]);
    // A timed use's lengths: its use time, a worn block's in place of its
    // own, over its use speed, split at its wind-up's share.
    let use_time = worn
        .as_ref()
        .map(|(_, worn)| worn.block.use_time())
        .or(skill.use_time);
    let use_speed =
        use_time.map(|_| sums_of(USE_SPEED, 1.0).value(USE_SPEED_BOUNDS[0], USE_SPEED_BOUNDS[1]));
    let (windup, recovery) = match (use_time, use_speed) {
        (Some(seconds), Some(speed)) => (
            seconds * skill.windup / speed,
            seconds * (1.0 - skill.windup) / speed,
        ),
        _ => (0.0, 0.0),
    };

    // The lines kept for the hit.
    let mut deferred: Vec<(String, SkillLine)> = Vec::new();
    for stat in [Stats::DAMAGE, Stats::CRIT_CHANCE, Stats::CRIT_MULTIPLIER] {
        for line in lines_on(stat) {
            if reach(&at_use, line) == Reach::Deferred {
                let (source, kept) = match line {
                    Source::Stat(stat, stat_line) => {
                        let Some(line) = stat_line.frozen() else {
                            continue;
                        };
                        (stat_line.source(), SkillLine::stat(stat, line))
                    }
                    Source::Skill(source, line) => (source, line.frozen(stats)),
                };
                deferred.push((source.to_owned(), kept));
            }
        }
    }
    for &(source, line) in &local {
        if line.as_pen().is_some() && line.deferred() {
            deferred.push((source.to_owned(), line.clone()));
        }
    }

    // The parts: each damage type's base, at the level, plus `added` lines,
    // converted, with their extras, merged.
    let to_f32 = |v: f64| v.clamp(0.0, f64::from(f32::MAX)) as f32;
    let mut ranges: Vec<Working> = Vec::new();
    let damage_curve = curve_at("damage");
    let curve_id = (skill.levels.iter())
        .find(|(base, _)| base == "damage")
        .map(|(_, curve)| curve.id().unwrap_or("in place"));
    for (kind, [min, max]) in &skill.damage {
        let (mut min, mut max) = (f64::from(*min), f64::from(*max));
        let mid = f64::midpoint(min, max);
        let mut levelled = None;
        if let Some(at) = damage_curve
            && mid > 0.0
        {
            let k = f64::from(at) / mid;
            (min, max) = (min * k, max * k);
            levelled = curve_id;
        }
        let mut part = Working::base(kind, [min, max], None, recording);
        if let (Some(origin), Some(id)) = (part.origins.first_mut(), levelled) {
            origin.curve = Some((id.to_owned(), level));
        }
        ranges.push(part);
    }
    // A worn block's parts, after its item's local lines, `share` times
    // over, merged by type with the skill's own under the item's source;
    // the damage curve scales the skill's own alone.
    if let Some((share, worn)) = &worn {
        let source = item_source(worn.uid);
        for (kind, [min, max]) in worn.block.damage() {
            let range = [f64::from(min) * share, f64::from(max) * share];
            match ranges.iter_mut().find(|part| part.kind == kind) {
                Some(part) => {
                    part.range[0] += range[0];
                    part.range[1] += range[1];
                    if recording {
                        part.origins.push(PartOrigin::new(
                            kind,
                            range.map(|v| v as f32),
                            Some(&source),
                        ));
                    }
                }
                None => ranges.push(Working::base(kind, range, Some(&source), recording)),
            }
        }
    }
    for &(source, line) in &local {
        if let Some((kind, [min, max])) = line.as_added()
            && at_use.reach_scope(&line.scope) == Reach::Applies
        {
            let range = [f64::from(min), f64::from(max)];
            match ranges.iter_mut().find(|part| part.kind == kind) {
                Some(part) => {
                    part.range[0] += range[0];
                    part.range[1] += range[1];
                    if recording {
                        part.origins
                            .push(PartOrigin::new(kind, [min, max], Some(source)));
                    }
                }
                None => ranges.push(Working::base(kind, range, Some(source), recording)),
            }
        }
    }
    ranges.retain(|part| part.range[0] > 0.0 || part.range[1] > 0.0);
    let rules = |kind: RuleOf| {
        local
            .iter()
            .filter_map(|&(source, line)| {
                kind(line).map(|(from, to, pct)| Rule {
                    from,
                    to,
                    pct,
                    scope: &line.scope,
                    source,
                })
            })
            .collect::<Vec<_>>()
    };
    let converted = convert(ranges, &rules(SkillLine::as_convert), context, holder_tags);
    let merged = merge(extra(
        converted,
        &rules(SkillLine::as_extra),
        context,
        holder_tags,
    ));

    // The why-record, while one is kept or for an explain: each sheet
    // stat's lines and each part's on the hit track, read as the use read
    // them.
    let explained = recording.then(|| {
        let stat_record = |stat: &'static str, base: f32, clamp: [f32; 2], value: f32| {
            let mut sums = Sums::new(base);
            let mut lines = Vec::new();
            for line in lines_on(stat) {
                let modifier = modifier_of(line);
                let scope = scope_of(line);
                let mut outcome = outcome(
                    reach(&at_use, line),
                    || Reach::Applies,
                    |skip| why(skip, &scope, &at_use, holder_tags, None),
                );
                if stat == Stats::SKILL_LEVEL
                    && outcome == LineOutcome::Applied
                    && !matches!(modifier, Modifier::Add(_))
                {
                    outcome = LineOutcome::Skipped("a level takes add lines only".to_owned());
                }
                if outcome == LineOutcome::Applied {
                    sums.fold(modifier);
                }
                lines.push(LineRecord {
                    source: line.source().to_owned(),
                    stat: stat.to_owned(),
                    modifier,
                    scope,
                    read: ReadAt::Use,
                    outcome,
                });
            }
            StatRecord {
                stat: stat.to_owned(),
                base,
                lines,
                sums,
                clamp,
                scale: None,
                value,
            }
        };
        let part_lines = |part: &Working| {
            let sets = [
                TagSet::Names(context),
                TagSet::Name(TRACK_HIT),
                TagSet::Name(&part.kind),
                TagSet::Names(&part.history),
            ];
            let bare_sets = [
                TagSet::Names(context),
                TagSet::Name(TRACK_HIT),
                TagSet::Name(&part.kind),
            ];
            let read = Read::new(&sets).holder(holder_tags).at_use();
            let bare = Read::new(&bare_sets).holder(holder_tags).at_use();
            let mut lines = Vec::new();
            for line in lines_on(Stats::DAMAGE) {
                let modifier = modifier_of(line);
                if !matches!(modifier, Modifier::Pct(_) | Modifier::Mul(_)) {
                    continue;
                }
                let scope = scope_of(line);
                let outcome = outcome(
                    reach(&read, line),
                    || reach(&bare, line),
                    |skip| why(skip, &scope, &read, holder_tags, None),
                );
                lines.push(LineRecord {
                    source: line.source().to_owned(),
                    stat: Stats::DAMAGE.to_owned(),
                    modifier,
                    scope,
                    read: ReadAt::Use,
                    outcome,
                });
            }
            for &(source, line) in &local {
                if let Some((pen_kind, points)) = line.as_pen()
                    && covers(&part.kind, pen_kind)
                {
                    let outcome = outcome(
                        read.reach_scope(&line.scope),
                        || bare.reach_scope(&line.scope),
                        |skip| why(skip, &line.scope, &read, holder_tags, None),
                    );
                    lines.push(LineRecord {
                        source: source.to_owned(),
                        stat: "pen".to_owned(),
                        modifier: Modifier::Add(points),
                        scope: line.scope.clone(),
                        read: ReadAt::Use,
                        outcome,
                    });
                }
            }
            lines
        };
        let mut sheet_stats = vec![
            stat_record(Stats::SKILL_LEVEL, entry_level, [LEVELS.0, LEVELS.1], level),
            stat_record(
                Stats::CRIT_CHANCE,
                crit_base,
                [0.0, 1.0],
                crit_chance.value(0.0, 1.0),
            ),
            stat_record(
                Stats::CRIT_MULTIPLIER,
                multiplier_base,
                [1.0, f32::INFINITY],
                crit_multiplier.value(1.0, f32::INFINITY),
            ),
        ];
        if let (Some(base), Some(cost)) = (cost_base, cost) {
            let mut record = stat_record(Stats::COST, base, [0.0, f32::INFINITY], cost);
            record.scale = ability
                .cost_scale()
                .map(|scale| (scale.to_owned(), cost_scale));
            sheet_stats.push(record);
        }
        sheet_stats.push(stat_record(
            Stats::COOLDOWN,
            cooldown_base,
            [0.0, f32::INFINITY],
            cooldown,
        ));
        // Speed from the first payload that flies at one, as each payload
        // reads it from its own.
        if let Some(base) = ability.first_speed() {
            sheet_stats.push(stat_record(
                Stats::PROJECTILE_SPEED,
                base,
                [0.0, f32::INFINITY],
                speed_from(speed, base),
            ));
        }
        // Pierce from the first volley, as its rounds read it (`pierce_of`).
        if let (Some(volley), Some(&(stat, min, max))) = (
            ability.first_volley(),
            COUNT_STATS.iter().find(|(name, ..)| *name == Stats::PIERCE),
        ) {
            let base = volley.pierce().unwrap_or(0) as f32;
            let value = sums_of(stat, base).value(min, max).floor();
            sheet_stats.push(stat_record(stat, base, [min, max], value));
        }
        sheet_stats.push(stat_record(Stats::AREA, 1.0, AREA_BOUNDS, area));
        if let Some(use_speed) = use_speed {
            sheet_stats.push(stat_record(USE_SPEED, 1.0, USE_SPEED_BOUNDS, use_speed));
        }
        // The asked stat, for an explain: read as the use reads it, and for
        // damage and the crit stats, which a hit reads, the lines the use
        // leaves for the hit read as a hit on the `against` tags reads them,
        // on the hit track; its value the sheet's but at a hit.
        let asked = |stat: &str, against: Option<&Tags>, sheet: &[StatRecord]| {
            let at_hit = against.filter(|_| {
                [Stats::DAMAGE, Stats::CRIT_CHANCE, Stats::CRIT_MULTIPLIER].contains(&stat)
            });
            let hit_sets = [TagSet::Names(context), TagSet::Name(TRACK_HIT)];
            let hit_read = Read::new(&hit_sets).holder(holder_tags).against(at_hit);
            let on_sheet = sheet.iter().find(|record| record.stat == stat);
            let (base, clamp, scale) = match on_sheet {
                Some(record) => (record.base, record.clamp, record.scale.clone()),
                // The sheet's bases where it reads one the record lacks.
                None if stat == Stats::STATUS_EFFECT => {
                    (status_effect_base, [0.0, f32::INFINITY], None)
                }
                None if stat == USE_SPEED => (1.0, USE_SPEED_BOUNDS, None),
                None => (
                    stats.and_then(|s| s.base(stat)).unwrap_or(0.0),
                    stats
                        .and_then(|s| s.bounds_id(StatId::of(stat)))
                        .or_else(|| bounds_of(world, stat))
                        .map_or([f32::NEG_INFINITY, f32::INFINITY], |(min, max)| [min, max]),
                    None,
                ),
            };
            let mut found: Vec<Source<'_>> = stats
                .into_iter()
                .flat_map(|s| s.lines_on(stat))
                .map(|line| Source::Stat(stat, line))
                .collect();
            found.extend(
                local
                    .iter()
                    .filter(|(_, line)| line.as_stat().is_some_and(|(name, _)| name == stat))
                    .map(|&(source, line)| Source::Skill(source, line)),
            );
            let mut sums = Sums::new(base);
            let mut lines = Vec::new();
            let mut per = Vec::new();
            for line in found {
                let modifier = modifier_of(line);
                let scope = scope_of(line);
                let (read, read_at) = match at_hit {
                    Some(_) if reach(&at_use, line) == Reach::Deferred => (&hit_read, ReadAt::Hit),
                    _ => (&at_use, ReadAt::Use),
                };
                let mut outcome = outcome(
                    reach(read, line),
                    || Reach::Applies,
                    |skip| why(skip, &scope, read, holder_tags, against),
                );
                if stat == Stats::SKILL_LEVEL
                    && outcome == LineOutcome::Applied
                    && !matches!(modifier, Modifier::Add(_))
                {
                    outcome = LineOutcome::Skipped("a level takes add lines only".to_owned());
                }
                if outcome == LineOutcome::Applied {
                    sums.fold(modifier);
                }
                per.push(match line {
                    Source::Skill(_, skill_line) => skill_line.per().map(|per| {
                        let primary = stats.and_then(|s| s.get(per.stat())).unwrap_or(0.0);
                        (per.stat().to_owned(), per.step(), per.coefficient(primary))
                    }),
                    Source::Stat(..) => None,
                });
                lines.push(LineRecord {
                    source: line.source().to_owned(),
                    stat: stat.to_owned(),
                    modifier,
                    scope,
                    read: read_at,
                    outcome,
                });
            }
            let value = if let (Some(record), None) = (on_sheet, at_hit) {
                record.value
            } else {
                let [min, max] = clamp;
                let factor = scale.as_ref().map_or(1.0, |(_, factor)| *factor);
                sums.value(min, max) * factor
            };
            let record = StatRecord {
                stat: stat.to_owned(),
                base,
                lines,
                sums,
                clamp,
                scale,
                value,
            };
            (record, per)
        };
        let record = SheetRecord {
            holder,
            ability: entry.to_owned(),
            level,
            supports: support_records,
            stats: sheet_stats,
            parts: merged
                .iter()
                .map(|part| PartRecord {
                    kind: part.kind.clone(),
                    history: part.history.clone(),
                    range: part.range.map(to_f32),
                    origins: part.origins.clone(),
                    lines: part_lines(part),
                })
                .collect(),
        };
        let asked = match mode {
            Recording::Use => None,
            Recording::Explain { stat, against } => Some(asked(stat, against, &record.stats)),
        };
        (record, asked)
    });
    let (explain_box, explained) = match explained {
        Some((record, None)) => {
            if let Some(explain) = explain {
                explain.push(ExplainRecord::Sheet(record.clone()));
            }
            (Some(Box::new(record)), None)
        }
        Some((record, Some((stat, per)))) => (
            None,
            Some(Explained {
                record,
                context: context.to_vec(),
                stat,
                per,
            }),
        ),
        None => (None, None),
    };

    let parts = merged
        .into_iter()
        .map(
            |Working {
                 kind,
                 history,
                 range: [min, max],
                 ..
             }| {
                let track = |track: &str| {
                    let sets = [
                        TagSet::Names(context),
                        TagSet::Name(track),
                        TagSet::Name(&kind),
                        TagSet::Names(&history),
                    ];
                    let read = Read::new(&sets).holder(holder_tags).at_use();
                    let mut sums = Sums::new(0.0);
                    for line in lines_on(Stats::DAMAGE) {
                        if reach(&read, line) == Reach::Applies
                            && let modifier @ (Modifier::Pct(_) | Modifier::Mul(_)) =
                                modifier_of(line)
                        {
                            sums.fold(modifier);
                        }
                    }
                    let mut pen = 0.0_f32;
                    for &(_, line) in &local {
                        if let Some((pen_kind, points)) = line.as_pen()
                            && covers(&kind, pen_kind)
                            && read.reach_scope(&line.scope) == Reach::Applies
                        {
                            pen += points;
                        }
                    }
                    (Partial::of(&sums), pen)
                };
                let (hit, pen) = track(TRACK_HIT);
                let (dot, _) = track(TRACK_DOT);
                DeliveryPart {
                    range: [to_f32(min), to_f32(max)],
                    kind,
                    history,
                    hit,
                    dot,
                    pen: pen.clamp(0.0, 1.0),
                }
            },
        )
        .collect();

    let sheet = Sheet {
        cost,
        cooldown,
        counts,
        speed,
        area,
        windup,
        recovery,
        delivery: Delivery {
            holder: Some(holder),
            level,
            holder_tags: holder_tags.cloned().unwrap_or_default(),
            context: context.to_vec(),
            state: Tags::default(),
            pierced: 0,
            parts,
            crit_chance: Partial::of(&crit_chance),
            crit_multiplier: Partial::of(&crit_multiplier),
            deferred,
            activation: None,
            explain: explain_box,
            status_effect,
        },
    };
    (sheet, explained)
}

#[cfg(test)]
#[path = "../tests/sheet.rs"]
mod tests;
