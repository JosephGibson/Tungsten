//! Stats: named values with ordered modifiers and scoped lines, which the
//! kit's movers, health, cooldowns and hit items read when an entity
//! carries them.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tungsten_core::save::on_restore;
use tungsten_core::{
    DataRef, DataRegistry, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext,
    World, system,
};

use crate::chemistry::Output;
use crate::damage::effects::StatModifierDef;
use crate::damage::health::Health;
use crate::foundation::curve::{CURVES, Curve, register_curves};
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, SHOOTER, SIM,
    TOP_DOWN, describe, describe_kind, describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::lines::{Line, Per, PerLine, Reach, Read, Scope, Sums};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::tags::{TagFilter, check_declared, valid_tag};
use crate::foundation::world_sources::{WorldSources, bring_stale};
use crate::lifecycle::cooldown::Cooldown;
use crate::motion::platformer::PlatformerController;
use crate::motion::steering::Steering;
use crate::motion::top_down::TopDownMover;
use crate::overlap::contact::ContactDamage;
use crate::overlap::hit::Hitbox;
use crate::react::level::Level;

/// [`StatsPlugin`]'s system, in the tick phase.
pub const STATS_APPLY: &str = "stats_apply";

/// The scene component the plugin registers, and the data kind.
const STATS: &str = "stats";
/// The shape of a `stats` entry's value.
const STAT_BOUNDS: &str = "stat_bounds";
/// The shapes of a dynamic stat's `toward` and `approach` (redo 8.9).
const STAT_TOWARD: &str = "stat_toward";
const STAT_APPROACH: &str = "stat_approach";
/// The shapes of a derived stat's source, a declared line, its modifier
/// and its amount, and a stat band (redo 8.9).
const STAT_FROM: &str = "stat_from";
const STAT_LINE: &str = "stat_line";
const LINE_MODIFIER: &str = "line_modifier";
const LINE_AMOUNT: &str = "line_amount";
const STAT_BAND: &str = "stat_band";
/// The shape of a line's `per` (redo 8.7).
pub(crate) const PER: &str = "per";
/// The most bands a stat holds.
pub(crate) const MOST_BANDS: usize = 8;

/// Whether `name` is a stat name: `[a-z][a-z0-9_]*`.
pub(crate) fn valid_stat(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The bounds of a well-known stat: `max_health` from 1, `crit_chance` in
/// `[0, 1]`, `crit_multiplier` from 1, the rest from 0, none above; `None`
/// for any other name.
pub(crate) fn well_known_bounds(name: &str) -> Option<(f32, f32)> {
    if name == Stats::MAX_HEALTH || name == Stats::CRIT_MULTIPLIER {
        Some((1.0, f32::INFINITY))
    } else if name == Stats::CRIT_CHANCE {
        Some((0.0, 1.0))
    } else if Stats::WELL_KNOWN.contains(&name) {
        Some((0.0, f32::INFINITY))
    } else {
        None
    }
}

/// A stat's ID: the FNV-1a 64 hash of its name's bytes (redo 8.9), so a
/// well-known stat's ID is a constant and nothing interns a name at run
/// time. Each entry of [`Stats`] carries its ID beside its name, and the
/// by-ID reads ([`Stats::get_id`], [`Stats::base_id`], [`Stats::sums_id`],
/// [`Stats::has_lines_id`]) compare IDs, never strings. The `stats` kind
/// refuses two declared or well-known names with one ID, so a by-ID read of
/// a declared stat never meets another; stats a game builds in code under
/// names no load checked find the first entry by name with the ID.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{StatId, Stats};
///
/// assert_eq!(StatId::of(Stats::MOVE_SPEED), StatId::MOVE_SPEED);
/// let stats = Stats::new().with("armor", 2.0);
/// assert_eq!(stats.get_id(StatId::of("armor")), stats.get("armor"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StatId(u64);

impl StatId {
    /// [`Stats::MOVE_SPEED`]'s ID.
    pub const MOVE_SPEED: Self = Self::of(Stats::MOVE_SPEED);
    /// [`Stats::MAX_HEALTH`]'s ID.
    pub const MAX_HEALTH: Self = Self::of(Stats::MAX_HEALTH);
    /// [`Stats::DAMAGE`]'s ID.
    pub const DAMAGE: Self = Self::of(Stats::DAMAGE);
    /// [`Stats::COOLDOWN_RATE`]'s ID.
    pub const COOLDOWN_RATE: Self = Self::of(Stats::COOLDOWN_RATE);
    /// [`Stats::AREA`]'s ID.
    pub const AREA: Self = Self::of(Stats::AREA);
    /// [`Stats::PICKUP_RADIUS`]'s ID.
    pub const PICKUP_RADIUS: Self = Self::of(Stats::PICKUP_RADIUS);
    /// [`Stats::PROJECTILE_SPEED`]'s ID.
    pub const PROJECTILE_SPEED: Self = Self::of(Stats::PROJECTILE_SPEED);
    /// [`Stats::CRIT_CHANCE`]'s ID.
    pub const CRIT_CHANCE: Self = Self::of(Stats::CRIT_CHANCE);
    /// [`Stats::CRIT_MULTIPLIER`]'s ID.
    pub const CRIT_MULTIPLIER: Self = Self::of(Stats::CRIT_MULTIPLIER);
    /// [`Stats::DAMAGE_TAKEN`]'s ID.
    pub const DAMAGE_TAKEN: Self = Self::of(Stats::DAMAGE_TAKEN);
    /// [`Stats::DAMAGE_DEALT`]'s ID.
    pub const DAMAGE_DEALT: Self = Self::of(Stats::DAMAGE_DEALT);
    /// [`Stats::STATUS_EFFECT`]'s ID.
    pub const STATUS_EFFECT: Self = Self::of(Stats::STATUS_EFFECT);
    /// [`Stats::STATUS_BUILD`]'s ID.
    pub const STATUS_BUILD: Self = Self::of(Stats::STATUS_BUILD);
    /// [`Stats::STATUS_RATE`]'s ID.
    pub const STATUS_RATE: Self = Self::of(Stats::STATUS_RATE);
    /// [`Stats::STATUS_DURATION`]'s ID.
    pub const STATUS_DURATION: Self = Self::of(Stats::STATUS_DURATION);
    /// [`Stats::STATUS_STRENGTH`]'s ID.
    pub const STATUS_STRENGTH: Self = Self::of(Stats::STATUS_STRENGTH);

    /// The ID of the stat named `name`: FNV-1a 64 over its bytes.
    #[must_use]
    pub const fn of(name: &str) -> Self {
        let bytes = name.as_bytes();
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut i = 0;
        while i < bytes.len() {
            hash ^= bytes[i] as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            i += 1;
        }
        Self(hash)
    }

    /// The hash itself.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// One stat: its ID, its base, its clamp, its modifiers in add order and
/// the value they make. Its name sits in a `Box<str>` beside the ID, the
/// 24 bytes a `String` took, so the stat stays 64 bytes and its name the
/// same one allocation.
#[derive(Debug, Clone, PartialEq)]
struct Stat {
    id: StatId,
    name: Box<str>,
    base: f32,
    min: f32,
    max: f32,
    modifiers: Vec<(String, Modifier)>,
    value: f32,
}

impl Stat {
    fn new(name: &str, base: f32) -> Self {
        let (min, max) = well_known_bounds(name).unwrap_or((f32::NEG_INFINITY, f32::INFINITY));
        let mut stat = Self {
            id: StatId::of(name),
            name: Box::from(name),
            base,
            min,
            max,
            modifiers: Vec::new(),
            value: 0.0,
        };
        stat.recompute();
        stat
    }

    /// The value [`modified`] makes of the base, the modifiers and the
    /// bounds.
    fn recompute(&mut self) {
        self.value = modified(
            self.base,
            self.modifiers.iter().map(|&(_, modifier)| modifier),
            self.min,
            self.max,
        );
    }
}

/// `((base + Σadd) × (1 + Σpct) × Πmul)`, replaced by the last-added
/// override, then clamped to `[min, max]` and to `±f32::MAX`: a stat's value,
/// and a [`Resist`](crate::Resist) factor's under its modifiers. The sums
/// and products run in `f64`, and a zero factor makes the product 0, so no
/// `0 × ∞` arises and the value is always finite.
pub(crate) fn modified(
    base: f32,
    modifiers: impl IntoIterator<Item = Modifier>,
    min: f32,
    max: f32,
) -> f32 {
    let mut sums = Sums::new(base);
    for modifier in modifiers {
        sums.fold(modifier);
    }
    sums.value(min, max)
}

/// `sums` finished as [`Sums::value`] finishes them, in `f64` and clamped
/// to `[min, max]` alone: an input the sim reads (redo 8.9), its `f32`
/// amounts exact in `f64`.
pub(crate) fn value_f64(sums: &Sums, min: f64, max: f64) -> f64 {
    let (add, factor, product, zero, over) = sums.numbers();
    let raw = match over {
        Some(value) => value,
        None if zero || add == 0.0 || factor == 0.0 => 0.0,
        None => add * factor * product,
    };
    raw.clamp(min, max)
}

/// A line [`Stats`] keeps for the reads that take a context: a scoped one,
/// or one on a stat the entity lacks. Its stat's ID and name sit where a
/// `String` did, so it stays 272 bytes.
#[derive(Debug, Clone, PartialEq)]
struct KeptLine {
    id: StatId,
    stat: Box<str>,
    source: String,
    line: Line,
}

/// A kept line, or one counted per a primary with its [`Per`] behind a box,
/// so an entry stays [`KeptLine`]'s 272 bytes (redo 8.7).
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "boxing the plain line would allocate once more for every kept line; the entry stays 272 bytes as it is"
)]
enum KeptEntry {
    Line(KeptLine),
    Per(Box<KeptPer>),
}

/// A kept line counted per a primary.
#[derive(Debug, Clone, PartialEq)]
struct KeptPer {
    kept: KeptLine,
    per: Per,
}

impl KeptEntry {
    fn kept(&self) -> &KeptLine {
        match self {
            KeptEntry::Line(kept) => kept,
            KeptEntry::Per(per) => &per.kept,
        }
    }

    fn per(&self) -> Option<&Per> {
        match self {
            KeptEntry::Line(_) => None,
            KeptEntry::Per(per) => Some(&per.per),
        }
    }
}

/// Puts what a source just added at the end of `list`, the last entries
/// `ours` takes, after the first `before`, where its earlier ones stood
/// (Sexton's step 8). Whether that moved any.
pub(crate) fn tail_back<T>(list: &mut [T], before: usize, ours: impl Fn(&T) -> bool) -> bool {
    let added = list.iter().rev().take_while(|entry| ours(entry)).count();
    let at = before.min(list.len() - added);
    if added == 0 || at + added == list.len() {
        return false;
    }
    list[at..].rotate_right(added);
    true
}

/// Where a source's lines stand on a [`Stats`]: in each list that holds
/// one, how many entries stand before its first.
#[derive(Debug, Default)]
pub(crate) struct StatPlaces {
    /// A stat's modifiers, by its name.
    modifiers: Vec<(Box<str>, usize)>,
    /// A stat's kept lines, by its name.
    kept: Vec<(Box<str>, usize)>,
}

/// The lines [`Stats`] keeps beside its stats, and the curves its bases
/// read, boxed so stats without either stay small. The lines alone fill
/// the box's 24 bytes, as they always have; a holder with a curve keeps
/// both behind one box more (redo 8.7's second plan).
#[derive(Debug, Clone, PartialEq)]
enum Kept {
    Lines(Vec<KeptEntry>),
    Curved(Box<Curved>),
}

/// A holder's kept lines beside its curve bases.
#[derive(Debug, Clone, PartialEq)]
struct Curved {
    lines: Vec<KeptEntry>,
    /// Sorted by stat; never empty.
    curves: Vec<KeptCurve>,
}

/// A stat whose base a curve reads at its holder's level.
#[derive(Debug, Clone)]
struct KeptCurve {
    stat: Box<str>,
    curve: DataRef<Curve>,
    /// The level the base was read at; 0 before its first read.
    read_at: u32,
}

impl PartialEq for KeptCurve {
    /// The stat and its curve, not the level it was read at, which no save
    /// holds: the base read shows in the stat.
    fn eq(&self, other: &Self) -> bool {
        self.stat == other.stat && self.curve == other.curve
    }
}

impl Default for Kept {
    fn default() -> Self {
        Kept::Lines(Vec::new())
    }
}

impl Kept {
    /// The kept lines: sorted by stat, in add order within one.
    fn lines(&self) -> &Vec<KeptEntry> {
        match self {
            Kept::Lines(lines) => lines,
            Kept::Curved(curved) => &curved.lines,
        }
    }

    fn lines_mut(&mut self) -> &mut Vec<KeptEntry> {
        match self {
            Kept::Lines(lines) => lines,
            Kept::Curved(curved) => &mut curved.lines,
        }
    }

    /// The curve bases, sorted by stat.
    fn curves(&self) -> &[KeptCurve] {
        match self {
            Kept::Lines(_) => &[],
            Kept::Curved(curved) => &curved.curves,
        }
    }

    /// The curve bases, the lines moved behind the second box first.
    fn curves_mut(&mut self) -> &mut Vec<KeptCurve> {
        if let Kept::Lines(lines) = self {
            let lines = std::mem::take(lines);
            *self = Kept::Curved(Box::new(Curved {
                lines,
                curves: Vec::new(),
            }));
        }
        let Kept::Curved(curved) = self else {
            unreachable!("the lines moved behind the second box");
        };
        &mut curved.curves
    }

    fn is_empty(&self) -> bool {
        self.lines().is_empty() && self.curves().is_empty()
    }

    fn into_parts(self) -> (Vec<KeptEntry>, Vec<KeptCurve>) {
        match self {
            Kept::Lines(lines) => (lines, Vec::new()),
            Kept::Curved(curved) => (curved.lines, curved.curves),
        }
    }

    /// Whether a line is counted per a primary, so stats without one
    /// recompute as they did.
    fn has_per(&self) -> bool {
        self.lines().iter().any(|entry| entry.per().is_some())
    }
}

/// An entity's stats: named values such as `move_speed` or `armor`, each a
/// base changed by modifiers. A stat's value is `((base + Σadd) × (1 +
/// Σpct) × Πmul)`, replaced by the last-added [`Modifier::Override`], then
/// clamped to its bounds, and it is recomputed when a base or a modifier
/// changes, so [`get`](Self::get) never computes. Every value is finite:
/// the arithmetic runs in `f64`, a zero factor makes the product 0, and
/// the result is clamped to `±f32::MAX` too.
///
/// A [`Line`] scoped by tag filters ([`add_line`](Self::add_line)) reaches
/// only the reads that take a context: [`read`](Self::read), and
/// [`sums`](Self::sums), whose skill sheets bring their own base, so a line
/// on a stat the entity lacks is kept for them. [`get`](Self::get) and every
/// item's read stay the base and the unscoped modifiers (§5.1 of the ARPG
/// design's empty context).
///
/// The well-known stats ([`WELL_KNOWN`](Self::WELL_KNOWN)) are bounded to
/// `[0, ∞)`, [`MAX_HEALTH`](Self::MAX_HEALTH) and
/// [`CRIT_MULTIPLIER`](Self::CRIT_MULTIPLIER) to `[1, ∞)`,
/// [`CRIT_CHANCE`](Self::CRIT_CHANCE) to `[0, 1]`. [`StatsPlugin`]'s
/// [`STATS_APPLY`] writes each one an entity has into its item, when they
/// differ: [`MOVE_SPEED`](Self::MOVE_SPEED) into a [`TopDownMover`]'s speed,
/// a [`PlatformerController`]'s run speed or a [`Steering`]'s top speed (0
/// stops it),
/// [`MAX_HEALTH`](Self::MAX_HEALTH) into a [`Health`]'s max, its current
/// health kept as the same fraction of it,
/// [`COOLDOWN_RATE`](Self::COOLDOWN_RATE) into a [`Cooldown`]'s rate and
/// [`DAMAGE`](Self::DAMAGE) into a [`Hitbox`]'s and a [`ContactDamage`]'s
/// damage. An item without that stat runs on its own field; an item reads
/// no stat of another entity's, but for a pickup's magnet, which reads its
/// collector's [`PICKUP_RADIUS`](Self::PICKUP_RADIUS). A game's stat is
/// unbounded unless [`with_bounds`](Self::with_bounds),
/// [`StatsPlugin::with_stat`] or the `stats` data kind bound it.
///
/// Modifiers and lines are keyed by a source, such as an effect's ID, so
/// [`remove_modifiers`](Self::remove_modifiers) takes back everything one
/// source gave.
///
/// Scene name `stats`: `{ "move_speed": 160, "armor": 2 }`, the base
/// values by stat name, or a stat as `{ "base": 1, "lines": [{ "modifier":
/// { "mul": 0.5 }, "with": { "all": ["hit.blast"] } }] }`, its lines the
/// entity's own under the source `base`; the load checks each name is
/// well-known or declared, each base lies in its bounds and each line's
/// tags are declared. A stat as `{ "curve": "beast_life" }`, with
/// `lines` or without, takes its base from a `curves` entry or a curve in
/// place at its holder's [`Level`], 1 without one: read at level 1 at the
/// spawn, then by [`STATS_APPLY`] whenever the level differs from the one
/// it was read at, its first step included, so a [`Health`]'s max follows
/// with its fraction kept; the load checks the curve. It is data: a game's
/// save holds the bases, bounds, modifiers and kept lines, and a curve
/// base's curve in place of its number, which a restore reads at the
/// saved level.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Modifier, Stats};
///
/// let mut stats = Stats::new().with(Stats::MOVE_SPEED, 100.0).with("armor", 2.0);
/// stats.add_modifier(Stats::MOVE_SPEED, "haste", Modifier::Pct(0.5));
/// stats.add_modifier(Stats::MOVE_SPEED, "boots", Modifier::Add(20.0));
/// assert_eq!(stats.get(Stats::MOVE_SPEED), Some(180.0), "(100 + 20) × 1.5");
///
/// // A slow below zero clamps to the well-known stat's floor.
/// stats.add_modifier(Stats::MOVE_SPEED, "glue", Modifier::Add(-500.0));
/// assert_eq!(stats.get(Stats::MOVE_SPEED), Some(0.0));
/// assert_eq!(stats.remove_modifiers("glue"), 1);
/// assert_eq!(stats.get(Stats::MOVE_SPEED), Some(180.0));
///
/// // An override wins over the rest; a game stat takes its own clamp.
/// stats.add_modifier("armor", "stone", Modifier::Override(50.0));
/// let stats = stats.with_bounds("armor", 0.0, 10.0);
/// assert_eq!(stats.get("armor"), Some(10.0));
/// assert_eq!(stats.base("armor"), Some(2.0));
/// assert_eq!(stats.get("luck"), None);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(try_from = "ReadStats", into = "SavedStats")]
#[allow(clippy::struct_field_names)] // `stats` holds the stats themselves, beside the kept lines.
pub struct Stats {
    /// Sorted by name.
    stats: Vec<Stat>,
    /// The kept lines, when there are any.
    kept: Option<Box<Kept>>,
    /// The [`WorldSources`] revision the stats were brought to; neither
    /// saved nor compared.
    revision: u64,
    /// What [`STATS_APPLY`] reads of them, kept by every change; neither
    /// saved nor compared.
    known: Known,
}

impl PartialEq for Stats {
    /// The stats, their kept lines and their curves, not the world-source
    /// revision.
    fn eq(&self, other: &Self) -> bool {
        self.stats == other.stats && self.kept == other.kept
    }
}

/// What [`write_each`] reads of a holder's stats, kept beside them so its
/// walk over every holder reads neither the stats' heap nor the kept box:
/// the four well-known stats as [`Applied::of`] reads them, in its order,
/// and whether a curve reads a base. [`Stats::refresh_known`] brings it to
/// the stats as the last step of each change to a value, the stat list or
/// the curves.
#[derive(Debug, Clone, Copy, Default)]
struct Known {
    /// Each held stat's value; 0 where `present` lacks its bit.
    values: [f32; 4],
    /// A bit per stat held, in `values`' order.
    present: u8,
    /// Whether a curve reads a base of these stats.
    curved: bool,
}

impl Known {
    /// A fresh read: [`Applied::of`]'s pass and the curves.
    fn of(stats: &Stats) -> Self {
        let mut known = Self {
            curved: stats.has_curves(),
            ..Self::default()
        };
        for (bit, value) in Applied::of(stats).values().into_iter().enumerate() {
            if let Some(value) = value {
                known.values[bit] = value;
                known.present |= 1 << bit;
            }
        }
        known
    }

    /// Whether a stat with `id` is one of the four kept. A stat's ID is its
    /// name's, so a stat with another ID has none of the four names either:
    /// neither [`Applied::of`]'s pass nor its fallback by name reads it.
    fn keeps(id: StatId) -> bool {
        matches!(
            id,
            StatId::MOVE_SPEED | StatId::MAX_HEALTH | StatId::COOLDOWN_RATE | StatId::DAMAGE
        )
    }

    /// The kept reads' bits, so a check meets a NaN as it meets a number.
    #[cfg(test)]
    fn bits(self) -> ([u32; 4], u8, bool) {
        (self.values.map(f32::to_bits), self.present, self.curved)
    }
}

/// Stats as a save writes them: each stat's fields by name, and the curve
/// bases, each written in its stat's `base` place. The fields stay 48
/// bytes, the size a capture has always built one per stat at, and a save
/// without a curve allocates nothing more (redo 8.7's second plan).
struct SavedStats {
    stats: BTreeMap<String, StatFields>,
    curves: Vec<KeptCurve>,
}

impl Serialize for SavedStats {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        if self.curves.is_empty() {
            return self.stats.serialize(serializer);
        }
        let mut map = serializer.serialize_map(Some(self.stats.len()))?;
        for (name, fields) in &self.stats {
            match self.curves.iter().find(|curve| *curve.stat == **name) {
                Some(curve) => map.serialize_entry(
                    name,
                    &CurveStatFields {
                        curve: &curve.curve,
                        min: fields.min,
                        max: fields.max,
                        modifiers: &fields.modifiers,
                        lines: fields.lines.as_deref(),
                    },
                )?,
                None => map.serialize_entry(name, fields)?,
            }
        }
        map.end()
    }
}

/// A curve base's stat as a save writes it: its curve in its base's place,
/// so a restore reads the curve of the day.
#[derive(Serialize)]
struct CurveStatFields<'a> {
    curve: &'a DataRef<Curve>,
    min: SavedBound,
    max: SavedBound,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    modifiers: &'a [(String, Modifier)],
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<&'a SavedLines>,
}

/// Stats as a save reads them: each stat's [`StatFields`] by name, in the
/// map of 48-byte fields a restore has always built, so an area's entry
/// allocates no more than before curves, and each curve base's stat and
/// curve beside it, its base 0 until the restore reads its curve.
struct ReadStats {
    stats: BTreeMap<String, StatFields>,
    curves: Vec<(String, DataRef<Curve>)>,
}

impl<'de> Deserialize<'de> for ReadStats {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ReadVisitor;

        impl<'de> Visitor<'de> for ReadVisitor {
            type Value = ReadStats;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a map of stat names to their saved fields")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<ReadStats, A::Error> {
                use serde::de::Error as _;
                let mut read = ReadStats {
                    stats: BTreeMap::new(),
                    curves: Vec::new(),
                };
                while let Some((name, stat)) = map.next_entry::<String, ReadStat>()? {
                    // A name written twice keeps its last entry, as a map
                    // does.
                    if !read.curves.is_empty() {
                        read.curves.retain(|(stat, _)| *stat != name);
                    }
                    let ReadStat {
                        base,
                        curve,
                        min,
                        max,
                        modifiers,
                        lines,
                    } = stat;
                    let base = match (base, curve) {
                        (Some(_), Some(_)) => {
                            return Err(A::Error::custom(format!(
                                "{name}: `base` and `curve` together; a base is a number or a curve"
                            )));
                        }
                        (base, None) => base,
                        (None, Some(curve)) => {
                            read.curves.push((name.clone(), curve));
                            Some(0.0)
                        }
                    };
                    let fields = StatFields {
                        base,
                        min,
                        max,
                        modifiers,
                        lines,
                    };
                    read.stats.insert(name, fields);
                }
                Ok(read)
            }
        }

        deserializer.deserialize_map(ReadVisitor)
    }
}

/// A stat as a save reads it: [`StatFields`], or a curve base's
/// [`CurveStatFields`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadStat {
    #[serde(default)]
    base: Option<f32>,
    #[serde(default)]
    curve: Option<DataRef<Curve>>,
    #[serde(default)]
    min: SavedBound,
    #[serde(default)]
    max: SavedBound,
    #[serde(default)]
    modifiers: Vec<(String, Modifier)>,
    #[serde(default)]
    lines: Option<Box<SavedLines>>,
}

/// A stat as a save writes it: unbounded ends as `null`; a stat the entity
/// lacks, holding only kept lines, without a base. Its bounds sit in an
/// `f32` each and its kept lines behind one pointer, so it is as small as a
/// save of stats without lines has always made it: a capture builds one
/// per stat.
#[derive(Serialize)]
struct StatFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base: Option<f32>,
    #[serde(default)]
    min: SavedBound,
    #[serde(default)]
    max: SavedBound,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    modifiers: Vec<(String, Modifier)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lines: Option<Box<SavedLines>>,
}

/// A stat's kept lines as a save writes them: source and line pairs, a
/// line's `per` beside its filters when it has one.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct SavedLines(Vec<(String, PerLine)>);

/// A bound as a save writes it, `null` for none, held as NaN.
#[derive(Clone, Copy)]
struct SavedBound(f32);

impl Default for SavedBound {
    fn default() -> Self {
        Self(f32::NAN)
    }
}

impl SavedBound {
    /// The bound of a finite value, else none.
    fn of(value: f32) -> Self {
        if value.is_finite() {
            Self(value)
        } else {
            Self::default()
        }
    }

    /// Its value, `none` when it holds none.
    fn or(self, none: f32) -> f32 {
        if self.0.is_nan() { none } else { self.0 }
    }

    fn is_some(self) -> bool {
        !self.0.is_nan()
    }
}

impl Serialize for SavedBound {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0.is_nan() {
            serializer.serialize_none()
        } else {
            serializer.serialize_some(&self.0)
        }
    }
}

impl<'de> Deserialize<'de> for SavedBound {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Option::<f32>::deserialize(deserializer)?.map_or_else(Self::default, Self))
    }
}

impl TryFrom<ReadStats> for Stats {
    type Error = String;

    fn try_from(read: ReadStats) -> Result<Self, Self::Error> {
        let ReadStats {
            stats: fields,
            mut curves,
        } = read;
        let mut stats = Self {
            stats: Vec::with_capacity(fields.len()),
            ..Self::default()
        };
        for (name, fields) in fields {
            if !valid_stat(&name) {
                return Err(format!("`{name}` is not a stat name (`[a-z][a-z0-9_]*`)"));
            }
            let lines = fields.lines.map(|lines| lines.0).unwrap_or_default();
            let curve = curves
                .iter()
                .position(|(stat, _)| *stat == name)
                .map(|at| curves.swap_remove(at).1);
            match fields.base {
                Some(base) => {
                    if !base.is_finite() {
                        return Err(format!("{name}.base: must be finite (got {base})"));
                    }
                    let min = fields.min.or(f32::NEG_INFINITY);
                    let max = fields.max.or(f32::INFINITY);
                    check_bounds(min, max).map_err(|e| format!("{name}: {e}"))?;
                    if let Some((_, modifier)) =
                        fields.modifiers.iter().find(|(_, m)| !m.is_finite())
                    {
                        return Err(format!(
                            "{name}: a modifier must be finite (got {modifier:?})"
                        ));
                    }
                    let mut stat = Stat::new(&name, base);
                    stat.min = min;
                    stat.max = max;
                    stat.modifiers = fields.modifiers;
                    stat.recompute();
                    stats.stats.push(stat);
                    if let Some(curve) = curve {
                        stats.keep_curve(&name, curve, 0);
                    }
                }
                None if lines.is_empty() => {
                    return Err(format!("{name}: a stat needs a base or kept lines"));
                }
                None if fields.min.is_some()
                    || fields.max.is_some()
                    || !fields.modifiers.is_empty() =>
                {
                    return Err(format!(
                        "{name}: a stat without a base holds only kept lines"
                    ));
                }
                None => {}
            }
            for (source, line) in lines {
                let (line, per) = line.into_parts();
                check_at_use(&name, line.scope()).map_err(|e| format!("{name}: {e}"))?;
                match per {
                    Some(per) => {
                        Per::check_modifier(line.modifier()).map_err(|e| format!("{name}: {e}"))?;
                        if let Some(error) = stats.per_conflict(&name, &per) {
                            return Err(format!("{name}: {error}"));
                        }
                        stats.add_line_per(&name, &source, line, per);
                    }
                    None => stats.add_line(&name, &source, line),
                }
            }
        }
        // Each stat counted per a primary once every primary is in.
        stats.recompute_all();
        stats.refresh_known();
        Ok(stats)
    }
}

impl From<Stats> for SavedStats {
    fn from(stats: Stats) -> Self {
        let (lines, curves) = stats
            .kept
            .map_or_else(Default::default, |kept| kept.into_parts());
        let mut out: BTreeMap<String, StatFields> = stats
            .stats
            .into_iter()
            .map(|stat| {
                let curved = curves.iter().any(|curve| curve.stat == stat.name);
                let fields = StatFields {
                    base: (!curved).then_some(stat.base),
                    min: SavedBound::of(stat.min),
                    max: SavedBound::of(stat.max),
                    modifiers: stat.modifiers,
                    lines: None,
                };
                (stat.name.into_string(), fields)
            })
            .collect();
        for entry in lines {
            let (
                KeptLine {
                    stat, source, line, ..
                },
                per,
            ) = match entry {
                KeptEntry::Line(kept) => (kept, None),
                KeptEntry::Per(per) => {
                    let KeptPer { kept, per } = *per;
                    (kept, Some(per))
                }
            };
            let fields = out.entry(stat.into_string()).or_insert_with(|| StatFields {
                base: None,
                min: SavedBound::default(),
                max: SavedBound::default(),
                modifiers: Vec::new(),
                lines: None,
            });
            fields
                .lines
                .get_or_insert_with(|| Box::new(SavedLines(Vec::new())))
                .0
                .push((
                    source,
                    match per {
                        None => PerLine::Plain(line),
                        Some(per) => PerLine::Per(Box::new((line, per))),
                    },
                ));
        }
        Self { stats: out, curves }
    }
}

/// One line on a stat, as [`Stats::lines_on`] gives it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum StatLine<'a> {
    /// An unscoped modifier, from its source.
    Modifier(&'a str, Modifier),
    /// A kept line, from its source.
    Kept(&'a str, KeptRead<'a>),
}

/// A kept line as a read meets it: the line and its modifier read at the
/// call, a line counted per a primary's scaled by its coefficient.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KeptRead<'a> {
    line: &'a Line,
    modifier: Modifier,
}

impl<'a> StatLine<'a> {
    pub(crate) fn source(self) -> &'a str {
        match self {
            StatLine::Modifier(source, _) | StatLine::Kept(source, _) => source,
        }
    }

    /// Its modifier: a line counted per a primary's scaled by its
    /// coefficient at the call.
    pub(crate) fn modifier(self) -> Modifier {
        match self {
            StatLine::Modifier(_, modifier) => modifier,
            StatLine::Kept(_, kept) => kept.modifier,
        }
    }

    /// Its filters; none for an unscoped modifier.
    pub(crate) fn scope(self) -> Option<&'a Scope> {
        self.line().map(Line::scope)
    }

    /// The kept line as written, its modifier unscaled; none for an
    /// unscoped modifier.
    pub(crate) fn line(self) -> Option<&'a Line> {
        match self {
            StatLine::Modifier(..) => None,
            StatLine::Kept(_, kept) => Some(kept.line),
        }
    }

    /// The kept line with its modifier as [`modifier`](Self::modifier)
    /// reads it, a `per`'s coefficient frozen in: what a use leaves for
    /// the hit (§5.4 of the ARPG design).
    pub(crate) fn frozen(self) -> Option<Line> {
        self.line()
            .map(|line| line.clone().with_modifier(self.modifier()))
    }
}

/// The stat a timed skill's use speed reads (redo 8.7): no well-known
/// name, so a game declares its bounds, and a sheet holds it to 0.1–10.
pub(crate) const USE_SPEED: &str = "use_speed";

/// Whether `stat` is one a sheet spends at its use.
pub(crate) fn spent_at_use(stat: &str) -> bool {
    [
        Stats::SKILL_LEVEL,
        Stats::COST,
        Stats::COOLDOWN,
        Stats::PROJECTILE_COUNT,
        Stats::PIERCE,
        Stats::REPEATS,
        Stats::CHAIN,
        Stats::FORK,
        Stats::AREA,
        Stats::PROJECTILE_SPEED,
        USE_SPEED,
    ]
    .contains(&stat)
}

/// A line on a stat spent at a use may not wait for the hit.
pub(crate) fn check_at_use(stat: &str, scope: &Scope) -> Result<(), String> {
    if spent_at_use(stat) && scope.waits_for_hit() {
        Err(format!(
            "a line on `{stat}`, spent at a use, may not wait for the hit (`against`, or a state tag in `with`)"
        ))
    } else {
        Ok(())
    }
}

/// `min <= max`, neither NaN.
fn check_bounds(min: f32, max: f32) -> Result<(), String> {
    if min.is_nan() || max.is_nan() || min > max {
        Err(format!("the bounds {min}..{max} are not ordered"))
    } else {
        Ok(())
    }
}

impl Stats {
    /// The speed a mover runs at, in world pixels per second.
    pub const MOVE_SPEED: &'static str = "move_speed";
    /// A [`Health`]'s full health.
    pub const MAX_HEALTH: &'static str = "max_health";
    /// The damage of the entity's [`Hitbox`] and [`ContactDamage`], which
    /// `stats_apply` writes: one number, or a typed item's total, which its
    /// parts split by their proportions.
    pub const DAMAGE: &'static str = "damage";
    /// How fast a [`Cooldown`] counts down: 1 is the game clock, 2 twice
    /// as fast, 0 holds it.
    pub const COOLDOWN_RATE: &'static str = "cooldown_rate";
    /// An area's size, which the kit's effects will read (W13k); no item
    /// reads it yet.
    pub const AREA: &'static str = "area";
    /// How far from a collector its pickups' magnets reach, in world
    /// pixels: a [`Pickup`](crate::Pickup) with a magnet moves toward the
    /// nearest collector whose radius reaches it.
    pub const PICKUP_RADIUS: &'static str = "pickup_radius";
    /// The speed of the projectiles an entity fires, which the kit's
    /// abilities will read when they spawn one (W13k); no item reads it
    /// yet.
    pub const PROJECTILE_SPEED: &'static str = "projectile_speed";
    /// The chance in `[0, 1]` that a source's hit crits, so every genre's
    /// source can crit without a declaration.
    pub const CRIT_CHANCE: &'static str = "crit_chance";
    /// What a crit multiplies a hit by, from 1.
    pub const CRIT_MULTIPLIER: &'static str = "crit_multiplier";
    /// What a target's hits are multiplied by, from 0, read in the hit's
    /// context: `damage_taken` lines scoped by a hit's tags shape what it
    /// takes.
    pub const DAMAGE_TAKEN: &'static str = "damage_taken";
    /// What a source's hits are multiplied by, from 0, read in the hit's
    /// context at the resolve: `damage_dealt` lines scoped by a hit's tags
    /// shape what it deals, before the conversion and the target's
    /// defences; a periodic hit takes none.
    pub const DAMAGE_DEALT: &'static str = "damage_dealt";
    /// A skill's level at a use: its owner's level plus `add` lines in its
    /// context, from 1 to 40 (a sheet's stat, read through
    /// [`sums`](Self::sums)).
    pub const SKILL_LEVEL: &'static str = "skill_level";
    /// A skill's cost at a use (a sheet's stat).
    pub const COST: &'static str = "cost";
    /// A skill's cooldown at a use, in seconds (a sheet's stat).
    pub const COOLDOWN: &'static str = "cooldown";
    /// The rounds a skill's `volley` payload spawns in a run, from the
    /// volley's `count`, 1 to 32, floored (a sheet's stat, read at the use).
    pub const PROJECTILE_COUNT: &'static str = "projectile_count";
    /// The targets a skill's volley rounds pass before their next hit
    /// ends them, from the volley's `pierce`, else 0, 0 to 16, floored (a
    /// sheet's stat, read at the use).
    pub const PIERCE: &'static str = "pierce";
    /// The runs a skill's use makes past its first, from its weapon's
    /// burst `count` less 1, else 0, 0 to 8, floored (a sheet's stat, read
    /// at the use): each later run at the ability tick, its hits marked
    /// `delivery.repeated`.
    pub const REPEATS: &'static str = "repeats";
    /// The new targets each of a skill's volley rounds turns to, one after
    /// each strike past its pierce and its forks, from the volley's
    /// `chain`, 0 to 16, floored (a sheet's stat, read at the use): its hits
    /// from its first turn on marked `delivery.chained`.
    pub const CHAIN: &'static str = "chain";
    /// The times a skill's volley rounds split in two, once a strike is
    /// past their pierce, from the volley's `fork`, 0 to 3, floored (a
    /// sheet's stat, read at the use): the children's hits marked
    /// `delivery.forked`.
    pub const FORK: &'static str = "fork";
    /// What a source's statuses are built and scaled by, from 0, read as 1
    /// where absent: an [`EffectRequest`](crate::EffectRequest) from it
    /// multiplies its amount and its scale by its source's value at the
    /// resolve, unless it names its own.
    pub const STATUS_EFFECT: &'static str = "status_effect";
    /// What a holder's statuses are built by, from 0, 1 where it lacks the
    /// stat and any line on it (redo 8.9): read in an instance's context
    /// (`status.<id>`, its granted tags) with the holder's tags, it
    /// multiplies an application's amount.
    pub const STATUS_BUILD: &'static str = "status_build";
    /// What a holder's statuses move by, read as
    /// [`STATUS_BUILD`](Self::STATUS_BUILD) is: it multiplies a sim status's
    /// rate and a combat status's decay.
    pub const STATUS_RATE: &'static str = "status_rate";
    /// What a holder's timed statuses last by, read as
    /// [`STATUS_BUILD`](Self::STATUS_BUILD) is: it multiplies a duration, in
    /// game seconds or world hours, at the application.
    pub const STATUS_DURATION: &'static str = "status_duration";
    /// What a holder's statuses act by, read as
    /// [`STATUS_BUILD`](Self::STATUS_BUILD) is: it multiplies an instance's
    /// modifiers (their `add` and `pct`) and its payload, beside its factor.
    pub const STATUS_STRENGTH: &'static str = "status_strength";
    /// The stats every game knows without declaring them.
    pub const WELL_KNOWN: [&'static str; 16] = [
        Self::MOVE_SPEED,
        Self::MAX_HEALTH,
        Self::DAMAGE,
        Self::COOLDOWN_RATE,
        Self::AREA,
        Self::PICKUP_RADIUS,
        Self::PROJECTILE_SPEED,
        Self::CRIT_CHANCE,
        Self::CRIT_MULTIPLIER,
        Self::DAMAGE_TAKEN,
        Self::DAMAGE_DEALT,
        Self::STATUS_EFFECT,
        Self::STATUS_BUILD,
        Self::STATUS_RATE,
        Self::STATUS_DURATION,
        Self::STATUS_STRENGTH,
    ];

    /// No stats.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The stats with `stat` at base `base`, added or replaced; a new
    /// well-known stat takes its bounds, a new game stat none.
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*` or `base` is not finite.
    #[must_use]
    #[track_caller]
    pub fn with(mut self, stat: &str, base: f32) -> Self {
        self.set_base(stat, base);
        self
    }

    /// The stats with `stat` clamped to `[min, max]`, either end infinite
    /// for none: a game stat's clamp.
    ///
    /// # Panics
    ///
    /// When the stats lack `stat`, or `min` is above `max` or either is
    /// NaN.
    #[must_use]
    #[track_caller]
    pub fn with_bounds(mut self, stat: &str, min: f32, max: f32) -> Self {
        if let Err(error) = check_bounds(min, max) {
            panic!("Stats::with_bounds: {stat}: {error}");
        }
        let Ok(at) = self.search(stat) else {
            panic!("Stats::with_bounds: no stat `{stat}`; add it with `with` first");
        };
        self.stats[at].min = min;
        self.stats[at].max = max;
        self.recompute_at(at);
        self.follow_at(at);
        self.refresh_known();
        self
    }

    /// Sets `stat`'s base, adding the stat when it is not there, with
    /// [`with`](Self::with)'s bounds; a new stat takes the unscoped lines
    /// kept for it as its modifiers, in add order. A base a curve read is
    /// the number from now: the curve is dropped, and a save writes the
    /// number.
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*` or `base` is not finite.
    #[track_caller]
    pub fn set_base(&mut self, stat: &str, base: f32) {
        assert!(
            valid_stat(stat),
            "Stats: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        assert!(
            base.is_finite(),
            "Stats: {stat}'s base must be finite (got {base})"
        );
        let at = match self.search(stat) {
            Ok(at) => {
                self.stats[at].base = base;
                self.drop_curve_at(at);
                at
            }
            Err(at) => {
                let mut entry = Stat::new(stat, base);
                if let Some(kept) = &mut self.kept {
                    let lines = kept.lines_mut();
                    let mut i = 0;
                    while i < lines.len() {
                        match &lines[i] {
                            KeptEntry::Line(line)
                                if &*line.stat == stat && !line.line.is_scoped() =>
                            {
                                if let KeptEntry::Line(moved) = lines.remove(i) {
                                    entry.modifiers.push((moved.source, moved.line.modifier()));
                                }
                            }
                            _ => i += 1,
                        }
                    }
                }
                self.drop_empty_kept();
                self.stats.insert(at, entry);
                at
            }
        };
        self.recompute_at(at);
        self.follow_at(at);
        self.refresh_known_after(at);
    }

    /// `stat`'s base, when it has the stat.
    #[must_use]
    pub fn base(&self, stat: &str) -> Option<f32> {
        self.find(stat).map(|stat| stat.base)
    }

    /// `stat`'s current value, when it has the stat: kept up to date, never
    /// computed on read.
    #[must_use]
    pub fn get(&self, stat: &str) -> Option<f32> {
        self.find(stat).map(|stat| stat.value)
    }

    /// `stat`'s bounds, the least and the most its value takes, when it has
    /// the stat; an end it lacks is infinite. A meter is full at a finite
    /// most.
    #[must_use]
    pub fn bounds(&self, stat: &str) -> Option<(f32, f32)> {
        self.find(stat).map(|stat| (stat.min, stat.max))
    }

    /// Adds `modifier` to `stat` from `source`, after its earlier ones, and
    /// recomputes it; whether the stats have `stat`. A stat the entity lacks
    /// takes nothing, since there is no base to change.
    ///
    /// # Panics
    ///
    /// When the modifier's value is not finite.
    #[track_caller]
    pub fn add_modifier(&mut self, stat: &str, source: &str, modifier: Modifier) -> bool {
        assert!(
            modifier.is_finite(),
            "Stats::add_modifier: {stat}: the modifier must be finite (got {modifier:?})"
        );
        let Ok(at) = self.search(stat) else {
            return false;
        };
        self.stats[at].modifiers.push((source.to_owned(), modifier));
        self.recompute_at(at);
        self.follow_at(at);
        self.refresh_known_after(at);
        true
    }

    /// Adds `line` to `stat` from `source`, after its earlier ones. An
    /// unscoped line on a stat the entity has is
    /// [`add_modifier`](Self::add_modifier)'s, so [`get`](Self::get) takes
    /// it; a scoped one, or any on a stat the entity lacks, is kept for the
    /// reads that take a context, [`read`](Self::read) and
    /// [`sums`](Self::sums), whose skill sheets bring their own base. A
    /// [`Line`] cannot be a scoped override, which its builders and the
    /// loads refuse.
    ///
    /// A sheet spends [`SKILL_LEVEL`](Self::SKILL_LEVEL),
    /// [`COST`](Self::COST), [`COOLDOWN`](Self::COOLDOWN),
    /// [`PROJECTILE_COUNT`](Self::PROJECTILE_COUNT), [`PIERCE`](Self::PIERCE),
    /// [`REPEATS`](Self::REPEATS), [`CHAIN`](Self::CHAIN),
    /// [`FORK`](Self::FORK), [`AREA`](Self::AREA),
    /// [`PROJECTILE_SPEED`](Self::PROJECTILE_SPEED) and `use_speed` at its
    /// use, so a line on one may not wait for the hit (`against`, or a state
    /// tag in `with`).
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*`, or a line on a stat spent at
    /// a use waits for the hit.
    #[track_caller]
    pub fn add_line(&mut self, stat: &str, source: &str, line: Line) {
        assert!(
            valid_stat(stat),
            "Stats::add_line: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        if let Err(error) = check_at_use(stat, line.scope()) {
            panic!("Stats::add_line: {error}");
        }
        if !line.is_scoped()
            && let Ok(at) = self.search(stat)
        {
            self.stats[at]
                .modifiers
                .push((source.to_owned(), line.modifier()));
            self.recompute_at(at);
            self.follow_at(at);
            self.refresh_known_after(at);
            return;
        }
        // A plain kept line moves no value and no curve: `known` stands.
        self.keep(KeptEntry::Line(KeptLine {
            id: StatId::of(stat),
            stat: Box::from(stat),
            source: source.to_owned(),
            line,
        }));
    }

    /// Adds `line` to `stat` from `source`, counted per the primary `per`
    /// names (§5.3 of the ARPG design, redo 8.7): its value times
    /// `floor(primary / step)`, read on the primary's entity-level value,
    /// 0 without it. It is kept, scoped or not: an unscoped one on a stat
    /// the entity has folds into [`get`](Self::get)'s value, and any change
    /// to the primary's value recomputes it at once; a scoped one reaches
    /// [`read`](Self::read) and [`sums`](Self::sums), and a read at use
    /// leaves one that waits for the hit with its coefficient frozen in.
    ///
    /// # Panics
    ///
    /// As [`add_line`](Self::add_line) does, and when the line is no `add`
    /// or `pct`, or sits on its own primary.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_kit::{Line, Modifier, Per, Stats};
    ///
    /// let mut stats = Stats::new().with("vigour", 20.0).with(Stats::MAX_HEALTH, 100.0);
    /// stats.add_line_per(Stats::MAX_HEALTH, "base", Line::new(Modifier::Add(2.0)), Per::new("vigour", 1.0));
    /// assert_eq!(stats.get(Stats::MAX_HEALTH), Some(140.0));
    /// stats.set_base("vigour", 25.0);
    /// assert_eq!(stats.get(Stats::MAX_HEALTH), Some(150.0), "the primary's change, at once");
    /// ```
    #[track_caller]
    pub fn add_line_per(&mut self, stat: &str, source: &str, line: Line, per: Per) {
        assert!(
            valid_stat(stat),
            "Stats::add_line_per: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        if let Err(error) = check_at_use(stat, line.scope()) {
            panic!("Stats::add_line_per: {error}");
        }
        if let Err(error) = Per::check_modifier(line.modifier()) {
            panic!("Stats::add_line_per: {error}");
        }
        if let Some(error) = self.per_conflict(stat, &per) {
            panic!("Stats::add_line_per: {error}");
        }
        let unscoped = !line.is_scoped();
        self.keep(KeptEntry::Per(Box::new(KeptPer {
            kept: KeptLine {
                id: StatId::of(stat),
                stat: Box::from(stat),
                source: source.to_owned(),
                line,
            },
            per,
        })));
        if unscoped && let Ok(at) = self.search(stat) {
            self.recompute_at(at);
            self.follow_at(at);
        }
        self.refresh_known();
    }

    /// Why a line on `stat` counted `per` may not stand beside the lines
    /// kept: a primary resolves first, so no line on it counts per another
    /// and no line counts per a stat that has one, and none counts per its
    /// own stat.
    pub(crate) fn per_conflict(&self, stat: &str, per: &Per) -> Option<String> {
        if per.stat() == stat {
            return Some(format!(
                "`{stat}` is the primary its line counts per; a primary takes no `per` line"
            ));
        }
        let kept = self.kept.as_deref()?;
        for entry in kept.lines() {
            let Some(other) = entry.per() else {
                continue;
            };
            let on = &*entry.kept().stat;
            if on == per.stat() {
                return Some(format!(
                    "`{}` has a line counted per `{}`, so no line counts per it",
                    per.stat(),
                    other.stat()
                ));
            }
            if other.stat() == stat {
                return Some(format!(
                    "`{on}` counts per `{stat}`, a primary, which takes no `per` line"
                ));
            }
        }
        None
    }

    /// Keeps `entry` among the kept lines, after the earlier ones on its
    /// stat.
    fn keep(&mut self, entry: KeptEntry) {
        let lines = self.kept.get_or_insert_with(Box::default).lines_mut();
        let stat = &*entry.kept().stat;
        let at = lines.partition_point(|kept| &*kept.kept().stat <= stat);
        lines.insert(at, entry);
    }

    /// Recomputes stat `at`'s value: its base and modifiers, and its
    /// unscoped kept lines counted per a primary, each at the primary's
    /// value now.
    fn recompute_at(&mut self, at: usize) {
        if !self.kept.as_ref().is_some_and(|kept| kept.has_per()) {
            self.stats[at].recompute();
            return;
        }
        let stat = &self.stats[at];
        let mut sums = Sums::new(stat.base);
        for &(_, modifier) in &stat.modifiers {
            sums.fold(modifier);
        }
        for entry in self.kept_on(&stat.name) {
            if let KeptEntry::Per(per) = entry
                && !per.kept.line.is_scoped()
            {
                sums.fold(self.modifier_of(entry));
            }
        }
        let value = sums.value(stat.min, stat.max);
        self.stats[at].value = value;
    }

    /// After stat `at`'s value moved: recomputes each stat with an
    /// unscoped line counted per it.
    fn follow_at(&mut self, at: usize) {
        let count = match self.kept.as_deref() {
            Some(kept) if kept.has_per() => kept.lines().len(),
            _ => return,
        };
        for i in 0..count {
            let target = match self.kept.as_deref().map(|kept| &kept.lines()[i]) {
                Some(KeptEntry::Per(per))
                    if per.per.stat() == &*self.stats[at].name && !per.kept.line.is_scoped() =>
                {
                    self.search(&per.kept.stat).ok()
                }
                _ => None,
            };
            if let Some(target) = target
                && target != at
            {
                self.recompute_at(target);
            }
        }
    }

    /// Recomputes every stat, once the lines counted per a primary may
    /// read primaries that changed beside them.
    fn recompute_all(&mut self) {
        if !self.kept.as_ref().is_some_and(|kept| kept.has_per()) {
            return;
        }
        for at in 0..self.stats.len() {
            self.recompute_at(at);
        }
    }

    /// `entry`'s modifier as a read takes it: a line counted per a primary
    /// scaled by the primary's value now.
    fn modifier_of(&self, entry: &KeptEntry) -> Modifier {
        match entry {
            KeptEntry::Line(kept) => kept.line.modifier(),
            KeptEntry::Per(per) => per.per.scale(
                per.kept.line.modifier(),
                self.get(per.per.stat()).unwrap_or(0.0),
            ),
        }
    }

    /// Folds the kept `entries` a read takes into `sums`: those that apply,
    /// and those a read at use leaves for the hit, a `per`'s coefficient
    /// frozen into the copy.
    fn fold_kept<'s>(
        &'s self,
        sums: &mut Sums,
        read: &Read<'_>,
        entries: impl Iterator<Item = &'s KeptEntry>,
    ) {
        for entry in entries {
            let kept = entry.kept();
            if !read.takes_source(&kept.source) {
                continue;
            }
            match read.reach(&kept.line) {
                Reach::Applies => sums.fold(self.modifier_of(entry)),
                Reach::Deferred => match entry {
                    KeptEntry::Line(_) => sums.defer(&kept.source, &kept.line),
                    KeptEntry::Per(_) => sums.defer(
                        &kept.source,
                        &kept.line.clone().with_modifier(self.modifier_of(entry)),
                    ),
                },
                Reach::Skipped(_) => {}
            }
        }
    }

    /// `stat` read in `read`'s context, when the entity has the stat: its
    /// base, its modifiers and the kept lines the read takes, clamped to its
    /// bounds. A read without kept lines is [`get`](Self::get)'s value; a
    /// read at use skips the lines it defers.
    #[must_use]
    pub fn read(&self, stat: &str, read: &Read<'_>) -> Option<f32> {
        let entry = self.find(stat)?;
        if self
            .kept
            .as_deref()
            .is_none_or(|kept| kept.lines().is_empty())
        {
            return Some(entry.value);
        }
        Some(self.sums(stat, read).value(entry.min, entry.max))
    }

    /// `stat`'s sums in `read`'s context, for a skill sheet or a hit that
    /// brings its own base: the entity's base (0 without the stat), its
    /// modifiers and the kept lines the read takes, with the lines a read
    /// at use leaves for the hit.
    #[must_use]
    pub fn sums(&self, stat: &str, read: &Read<'_>) -> Sums {
        let entry = self.find(stat);
        let mut sums = Sums::new(entry.map_or(0.0, |entry| entry.base));
        if let Some(entry) = entry {
            for (source, modifier) in &entry.modifiers {
                if read.takes_source(source) {
                    sums.fold(*modifier);
                }
            }
        }
        self.fold_kept(&mut sums, read, self.kept_on(stat));
        sums
    }

    /// [`get`](Self::get) by ID: the value of the stat whose ID is `id`,
    /// found by comparing IDs.
    #[must_use]
    pub fn get_id(&self, id: StatId) -> Option<f32> {
        self.find_id(id).map(|stat| stat.value)
    }

    /// [`base`](Self::base) by ID.
    #[must_use]
    pub fn base_id(&self, id: StatId) -> Option<f32> {
        self.find_id(id).map(|stat| stat.base)
    }

    /// [`sums`](Self::sums) by ID: the stat's base (0 without it), its
    /// modifiers and the kept lines on it the read takes, each found by
    /// comparing IDs.
    #[must_use]
    pub fn sums_id(&self, id: StatId, read: &Read<'_>) -> Sums {
        let entry = self.find_id(id);
        let mut sums = Sums::new(entry.map_or(0.0, |entry| entry.base));
        if let Some(entry) = entry {
            for (source, modifier) in &entry.modifiers {
                if read.takes_source(source) {
                    sums.fold(*modifier);
                }
            }
        }
        self.fold_kept(&mut sums, read, self.kept_on_id(id));
        sums
    }

    /// Whether a kept line sits on the stat whose ID is `id`: a scoped line,
    /// or any line on a stat the entity lacks.
    #[must_use]
    pub fn has_lines_id(&self, id: StatId) -> bool {
        self.kept_on_id(id).next().is_some()
    }

    /// [`sums_id`](Self::sums_id) over `absent` for a stat the entity lacks:
    /// a holder-side factor's sums, over a base of 1 (redo 8.9).
    pub(crate) fn sums_id_or(&self, id: StatId, read: &Read<'_>, absent: f32) -> Sums {
        if self.find_id(id).is_some() {
            return self.sums_id(id, read);
        }
        let mut sums = Sums::new(absent);
        self.fold_kept(&mut sums, read, self.kept_on_id(id));
        sums
    }

    /// [`sums_id`](Self::sums_id) over `base` in `f64` in place of the
    /// stored base: a stat whose base the sim owns, read as an input
    /// (redo 8.9), its `f32` mirror never read back.
    pub(crate) fn sums_id_over(&self, id: StatId, read: &Read<'_>, base: f64) -> Sums {
        let mut sums = Sums::from_numbers(base, 1.0, 1.0, false, None);
        if let Some(entry) = self.find_id(id) {
            for (source, modifier) in &entry.modifiers {
                if read.takes_source(source) {
                    sums.fold(*modifier);
                }
            }
        }
        self.fold_kept(&mut sums, read, self.kept_on_id(id));
        sums
    }

    /// The bounds of the stat whose ID is `id`, when it has the stat.
    pub(crate) fn bounds_id(&self, id: StatId) -> Option<(f32, f32)> {
        self.find_id(id).map(|stat| (stat.min, stat.max))
    }

    /// Sets the base of the stat whose ID is `id` and recomputes it, when
    /// it has the stat: the sim's mirror of a base it owns (redo 8.9).
    /// Whether it had the stat.
    pub(crate) fn set_base_id(&mut self, id: StatId, base: f32) -> bool {
        match self.stats.iter().position(|stat| stat.id == id) {
            Some(at) => {
                if self.stats[at].base != base {
                    self.stats[at].base = base;
                    self.drop_curve_at(at);
                    self.recompute_at(at);
                    self.follow_at(at);
                    self.refresh_known_after(at);
                }
                true
            }
            None => false,
        }
    }

    /// Each line on `stat`: its unscoped modifiers in add order, then its
    /// kept lines in add order, each with its source.
    pub(crate) fn lines_on<'s>(&'s self, stat: &'s str) -> impl Iterator<Item = StatLine<'s>> {
        let modifiers = self.find(stat).into_iter().flat_map(|entry| {
            entry
                .modifiers
                .iter()
                .map(|(source, modifier)| StatLine::Modifier(source, *modifier))
        });
        modifiers.chain(self.kept_on(stat).map(|entry| {
            let kept = entry.kept();
            StatLine::Kept(
                &kept.source,
                KeptRead {
                    line: &kept.line,
                    modifier: self.modifier_of(entry),
                },
            )
        }))
    }

    /// Each kept line: its stat, its source and the line, by stat and then
    /// in add order; a line counted per a primary as written, unscaled.
    pub fn lines(&self) -> impl Iterator<Item = (&str, &str, &Line)> {
        self.kept.iter().flat_map(|kept| {
            kept.lines().iter().map(|entry| {
                let kept = entry.kept();
                (&*kept.stat, kept.source.as_str(), &kept.line)
            })
        })
    }

    /// Each unscoped modifier under `source`, with its stat, in stat order:
    /// what a contributor last put on its space (redo 8.9).
    pub(crate) fn modifiers_from(&self, source: &str) -> Vec<(String, Modifier)> {
        self.stats
            .iter()
            .flat_map(|stat| {
                stat.modifiers
                    .iter()
                    .filter(|(from, _)| from == source)
                    .map(|&(_, modifier)| (stat.name.to_string(), modifier))
            })
            .collect()
    }

    /// Where `source`'s lines stand, for [`put_back`](Self::put_back).
    pub(crate) fn places_of(&self, source: &str) -> StatPlaces {
        let mut places = StatPlaces::default();
        for stat in &self.stats {
            if let Some(before) = stat.modifiers.iter().position(|(from, _)| from == source) {
                places.modifiers.push((stat.name.clone(), before));
            }
        }
        let lines = self.kept.as_deref().map_or(&[][..], |kept| kept.lines());
        for run in lines.chunk_by(|a, b| a.kept().stat == b.kept().stat) {
            if let Some(before) = run.iter().position(|entry| entry.kept().source == source) {
                places.kept.push((run[0].kept().stat.clone(), before));
            }
        }
        places
    }

    /// Puts the lines `source` has just been given again, the last of each
    /// list, back where `places` has its earlier ones, so a worn item worn
    /// again passes no later source's `override` (Sexton's step 8). A list
    /// it had no line in keeps them last.
    pub(crate) fn put_back(&mut self, source: &str, places: &StatPlaces) {
        let mut moved = false;
        for (stat, before) in &places.modifiers {
            let Ok(at) = self.search(stat) else {
                continue;
            };
            let list = &mut self.stats[at].modifiers;
            if tail_back(list, *before, |(from, _)| from == source) {
                self.recompute_at(at);
                self.follow_at(at);
                moved = true;
            }
        }
        if let Some(kept) = &mut self.kept {
            let lines = kept.lines_mut();
            for (stat, before) in &places.kept {
                let from = lines.partition_point(|entry| *entry.kept().stat < **stat);
                let to = lines.partition_point(|entry| *entry.kept().stat <= **stat);
                tail_back(&mut lines[from..to], *before, |entry| {
                    entry.kept().source == source
                });
            }
        }
        if moved {
            self.refresh_known();
        }
    }

    /// Removes every modifier and kept line `source` gave, on every stat,
    /// and recomputes those stats; how many it removed.
    pub fn remove_modifiers(&mut self, source: &str) -> usize {
        self.remove_where(|from| from == source)
    }

    /// Removes every modifier and kept line from a source under `prefix`
    /// (`passive:`), as [`remove_modifiers`](Self::remove_modifiers) does
    /// for one source; how many it removed (redo 8.7).
    pub(crate) fn remove_modifiers_under(&mut self, prefix: &str) -> usize {
        self.remove_where(|from| from.starts_with(prefix))
    }

    /// Removes every modifier and kept line whose source `gone` takes.
    fn remove_where(&mut self, gone: impl Fn(&str) -> bool) -> usize {
        let had_per = self.kept.as_ref().is_some_and(|kept| kept.has_per());
        let mut removed = 0;
        // Whether a value `known` keeps may have moved: plain kept lines and
        // another stat's modifiers move none, nor any curve.
        let mut moved = false;
        for stat in &mut self.stats {
            let before = stat.modifiers.len();
            stat.modifiers.retain(|(from, _)| !gone(from));
            if stat.modifiers.len() != before {
                removed += before - stat.modifiers.len();
                stat.recompute();
                moved |= Known::keeps(stat.id);
            }
        }
        if let Some(kept) = &mut self.kept {
            let lines = kept.lines_mut();
            let before = lines.len();
            lines.retain(|entry| !gone(&entry.kept().source));
            removed += before - lines.len();
        }
        if had_per && removed > 0 {
            // A removed line counted per a primary, or a primary's own: every
            // stat recomputes, so any value may have moved.
            for at in 0..self.stats.len() {
                self.recompute_at(at);
            }
            moved = true;
        }
        self.drop_empty_kept();
        if moved {
            self.refresh_known();
        }
        removed
    }

    /// Each stat's name and value, by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, f32)> {
        self.stats.iter().map(|stat| (&*stat.name, stat.value))
    }

    /// The [`WorldSources`] revision the stats were brought to.
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn set_revision(&mut self, revision: u64) {
        self.revision = revision;
    }

    /// Whether what `source` gave is exactly what `wanted` would give,
    /// `wanted` sorted by stat: each stat's modifiers from it, then its kept
    /// lines, in order.
    pub(crate) fn holds_exactly(&self, source: &str, wanted: &[(String, Line)]) -> bool {
        for entry in &self.stats {
            let have = entry
                .modifiers
                .iter()
                .filter(|(from, _)| from == source)
                .map(|&(_, modifier)| modifier);
            let want = wanted
                .iter()
                .filter(|(stat, line)| stat.as_str() == &*entry.name && !line.is_scoped())
                .map(|(_, line)| line.modifier());
            if !have.eq(want) {
                return false;
            }
        }
        let have = self
            .kept
            .iter()
            .flat_map(|kept| kept.lines())
            .map(KeptEntry::kept)
            .filter(|kept| kept.source == source)
            .map(|kept| (&*kept.stat, &kept.line));
        let want = wanted
            .iter()
            .filter(|(stat, line)| line.is_scoped() || self.find(stat).is_none())
            .map(|(stat, line)| (stat.as_str(), line));
        have.eq(want)
    }

    /// The kept lines on `stat`, in add order.
    fn kept_on<'s>(&'s self, stat: &'s str) -> impl Iterator<Item = &'s KeptEntry> {
        let lines = self.kept.as_deref().map_or(&[][..], |kept| kept.lines());
        let start = lines.partition_point(|entry| &*entry.kept().stat < stat);
        lines[start..]
            .iter()
            .take_while(move |entry| &*entry.kept().stat == stat)
    }

    /// The kept lines on the stat whose ID is `id`, in add order: one
    /// stat's lines sit together, sorted by name.
    fn kept_on_id(&self, id: StatId) -> impl Iterator<Item = &KeptEntry> {
        let lines = self.kept.as_deref().map_or(&[][..], |kept| kept.lines());
        lines.iter().filter(move |entry| entry.kept().id == id)
    }

    /// Drops the box once it keeps no line and no curve.
    fn drop_empty_kept(&mut self) {
        if self.kept.as_ref().is_some_and(|kept| kept.is_empty()) {
            self.kept = None;
        }
    }

    /// Keeps `stat`'s base read from `curve`, last read at level
    /// `read_at` (0 for none), in place of any curve it had.
    fn keep_curve(&mut self, stat: &str, curve: DataRef<Curve>, read_at: u32) {
        let curves = self.kept.get_or_insert_with(Box::default).curves_mut();
        match curves.binary_search_by(|kept| (*kept.stat).cmp(stat)) {
            Ok(at) => {
                curves[at].curve = curve;
                curves[at].read_at = read_at;
            }
            Err(at) => curves.insert(
                at,
                KeptCurve {
                    stat: Box::from(stat),
                    curve,
                    read_at,
                },
            ),
        }
        self.refresh_known();
    }

    /// Drops stat `at`'s curve, when a curve reads its base, the second box
    /// with the last one.
    fn drop_curve_at(&mut self, at: usize) {
        let Some(Kept::Curved(curved)) = self.kept.as_deref_mut() else {
            return;
        };
        let stat = &*self.stats[at].name;
        let Ok(index) = curved
            .curves
            .binary_search_by(|kept| (*kept.stat).cmp(stat))
        else {
            return;
        };
        curved.curves.remove(index);
        if curved.curves.is_empty() {
            let lines = std::mem::take(&mut curved.lines);
            self.kept = Some(Box::new(Kept::Lines(lines)));
            self.drop_empty_kept();
        }
    }

    /// Whether a curve reads a base of these stats.
    fn has_curves(&self) -> bool {
        self.kept
            .as_deref()
            .is_some_and(|kept| !kept.curves().is_empty())
    }

    /// Brings [`Known`] to the stats and their curves: the last step of each
    /// change to a value, the stat list or the curves, which are the public
    /// and crate mutators, [`keep_curve`](Self::keep_curve),
    /// [`set_curve_base`](Self::set_curve_base) and the load. The steps
    /// inside one (`keep`, `recompute_at`, `follow_at`, `recompute_all`,
    /// `drop_empty_kept`, `drop_curve_at`) leave it to their caller, so a
    /// change reads the stats once more, not once a step; a plain kept line
    /// added or removed alone moves no value and no curve, and skips it, as
    /// does a change to a stat outside the four
    /// ([`refresh_known_after`](Self::refresh_known_after)).
    fn refresh_known(&mut self) {
        self.known = Known::of(self);
    }

    /// [`refresh_known`](Self::refresh_known) once stat `at` alone took a
    /// new base, a new modifier or a new place in the list: only when it is
    /// one of the four [`Known`] keeps, a line counted per a primary may
    /// have moved another stat, or a curve may have gone with the base.
    /// `known.curved` is still the flag from before the change, so a change
    /// that adds a curve calls [`refresh_known`](Self::refresh_known) instead.
    fn refresh_known_after(&mut self, at: usize) {
        if Known::keeps(self.stats[at].id)
            || self.known.curved
            || self.kept.as_deref().is_some_and(Kept::has_per)
        {
            self.refresh_known();
        }
    }

    /// Asserts the kept [`Known`] is a fresh read's.
    #[cfg(test)]
    #[track_caller]
    pub(crate) fn check_known(&self) {
        assert_eq!(
            self.known.bits(),
            Known::of(self).bits(),
            "`known` lags the stats: {self:?}"
        );
    }

    /// Whether a curve base waits for its first read, its base a stand-in.
    fn curves_unread(&self) -> bool {
        self.kept
            .as_deref()
            .is_some_and(|kept| kept.curves().iter().any(|curve| curve.read_at == 0))
    }

    /// Whether a curve base was last read at a level other than `level`.
    fn curves_lag(&self, level: u32) -> bool {
        self.kept
            .as_deref()
            .is_some_and(|kept| kept.curves().iter().any(|curve| curve.read_at != level))
    }

    /// Sets the base the curve at `index` reads, when it read one, and
    /// marks it read at `level`.
    fn set_curve_base(&mut self, index: usize, base: Option<f32>, level: u32) {
        let Some(Kept::Curved(curved)) = self.kept.as_deref_mut() else {
            return;
        };
        let Some(curve) = curved.curves.get_mut(index) else {
            return;
        };
        curve.read_at = level;
        let Some(base) = base else {
            return;
        };
        let Some(at) = self
            .kept
            .as_deref()
            .and_then(|kept| self.search(&kept.curves()[index].stat).ok())
        else {
            return;
        };
        self.stats[at].base = base;
        self.recompute_at(at);
        self.follow_at(at);
        self.refresh_known();
    }

    fn search(&self, stat: &str) -> Result<usize, usize> {
        self.stats.binary_search_by(|entry| (*entry.name).cmp(stat))
    }

    fn find(&self, stat: &str) -> Option<&Stat> {
        self.search(stat).ok().map(|at| &self.stats[at])
    }

    /// The first stat by name whose ID is `id`, found by comparing IDs.
    fn find_id(&self, id: StatId) -> Option<&Stat> {
        self.stats.iter().find(|stat| stat.id == id)
    }
}

/// A change to a stat, from a source. A match outside this crate needs a
/// wildcard arm, since later forms are additions.
///
/// Data form, snake case: `{ "add": 20 }`, `{ "pct": 0.5 }`,
/// `{ "mul": 2 }`, `{ "override": 0 }`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Modifier {
    /// Added to the base.
    Add(f32),
    /// Added to the percentage factor, which starts at 1: 0.5 is +50 %.
    Pct(f32),
    /// Multiplies the result.
    Mul(f32),
    /// Replaces the result; the last-added override wins.
    Override(f32),
}

impl Modifier {
    /// Whether its value is finite.
    pub(crate) fn is_finite(self) -> bool {
        match self {
            Modifier::Add(v) | Modifier::Pct(v) | Modifier::Mul(v) | Modifier::Override(v) => {
                v.is_finite()
            }
        }
    }
}

/// The game stats declared at build, a World resource: name, min, max.
#[derive(Debug, Default)]
struct StatDeclarations(Vec<(String, f32, f32)>);

/// A `stats` data entry: declarations by stat name, each a game stat's
/// clamp and, for a dynamic stat, how it moves (redo 8.9).
#[derive(Deserialize)]
#[serde(try_from = "BTreeMap<String, StatBoundsDef>")]
pub(crate) struct StatBoundsList(BTreeMap<String, StatDecl>);

/// One declared game stat: its clamp and, for a dynamic stat, its one
/// dynamic; for a derived stat, its source; the lines it puts on every
/// holder of the stat, and its bands (redo 8.9).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StatDecl {
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) dynamic: Option<Dynamic>,
    pub(crate) from: Option<Source>,
    pub(crate) lines: Vec<DeclaredLine>,
    pub(crate) bands: Vec<StatBand>,
    /// How pressing a need is at each level (redo 8.2's minds): a curve
    /// from the holder's level of the stat to an urgency in `[0, 1]`.
    pub(crate) urgency: Option<DataRef<Curve>>,
    /// A primary (§5.3 of the ARPG design, redo 8.7): it resolves first,
    /// and a line elsewhere may count per it.
    pub(crate) primary: bool,
}

/// Where a derived stat's base comes from (redo 8.9): another of the
/// holder's stats read in its context, or a capacity of its body, through
/// a curve when it names one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Source {
    /// Another of the holder's stats.
    Stat {
        stat: String,
        curve: Option<DataRef<Curve>>,
    },
    /// A capacity of the holder's body: `1 − Σ weight × min(1, Σ impair)`
    /// over its plan's sites.
    Capacity {
        capacity: String,
        curve: Option<DataRef<Curve>>,
    },
    /// A world stat at the event's time: the outdoor temperature, the rain,
    /// the wind, the light or any a weather line names.
    World {
        stat: String,
        curve: Option<DataRef<Curve>>,
    },
    /// A stat of the holder's space at the event's time: a space's parent's,
    /// the outdoors' the world's.
    Space {
        stat: String,
        curve: Option<DataRef<Curve>>,
    },
}

impl Source {
    /// The stat it reads, when it reads one.
    #[allow(
        clippy::unnecessary_wraps,
        reason = "a body's, a world's or a space's source reads none"
    )]
    pub(crate) fn stat(&self) -> Option<&str> {
        match self {
            Source::Stat { stat, .. } => Some(stat),
            Source::Capacity { .. } | Source::World { .. } | Source::Space { .. } => None,
        }
    }

    /// The curve it reads through.
    pub(crate) fn curve(&self) -> Option<&DataRef<Curve>> {
        match self {
            Source::Stat { curve, .. }
            | Source::Capacity { curve, .. }
            | Source::World { curve, .. }
            | Source::Space { curve, .. } => curve.as_ref(),
        }
    }
}

/// A declared line's kind: `add`, `pct` or `mul`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineKind {
    Add,
    Pct,
    Mul,
}

impl LineKind {
    /// The modifier of this kind at `value`.
    pub(crate) fn modifier(self, value: f32) -> Modifier {
        match self {
            LineKind::Add => Modifier::Add(value),
            LineKind::Pct => Modifier::Pct(value),
            LineKind::Mul => Modifier::Mul(value),
        }
    }
}

/// A declared line's amount: a number, or another stat's value read in the
/// holder's context, through a curve when it names one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum LineAmount {
    Number(f32),
    From {
        stat: String,
        curve: Option<DataRef<Curve>>,
    },
}

/// A line a `stats` entry puts on every sim holder of its stat under the
/// source `stat`, its amount read again at each of the holder's events
/// (redo 8.9).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DeclaredLine {
    pub(crate) kind: LineKind,
    pub(crate) amount: LineAmount,
    pub(crate) scope: Scope,
}

/// What a band's entry asks (redo 8.9): `choose` asks the holder's mind to
/// choose again (8.2's), `wake` ends a skip watching the holder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Interrupt {
    Choose,
    Wake,
}

/// A band on a dynamic or derived stat (redo 8.9): entered as the value
/// passes its level, below it or above it, and left past the level and its
/// gap; its tags granted while it holds, its lines while it is the deepest
/// its chain holds, its outputs run as sim outputs at the crossing.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StatBand {
    pub(crate) below: bool,
    pub(crate) level: f32,
    pub(crate) gap: f32,
    /// Sorted and deduplicated.
    pub(crate) grant: Vec<String>,
    pub(crate) lines: Vec<(String, Line)>,
    pub(crate) enter: Vec<Output>,
    pub(crate) exit: Vec<Output>,
    pub(crate) interrupt: Option<Interrupt>,
}

impl StatBand {
    /// The level the value leaves it past: its level and its gap, away from
    /// the side it holds.
    pub(crate) fn exit_level(&self) -> f32 {
        if self.below {
            self.level + self.gap
        } else {
            self.level - self.gap
        }
    }
}

/// How a dynamic stat's base moves, per world hour, its inputs read in
/// the holder's context (redo 8.9): by a rate stat's value, linearly
/// toward a target stat at an up or a down rate and then held, or
/// exponentially toward a target at a rate.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Dynamic {
    /// By the named stat's value an hour, clamped by the stat's bounds.
    Rate(String),
    /// Toward `target`'s value at `up` an hour below it and `down` above.
    Toward {
        target: String,
        up: Amount,
        down: Amount,
    },
    /// Exponentially toward `target`'s value at `rate` an hour.
    Approach { target: String, rate: Amount },
}

impl Dynamic {
    /// The stats it reads, in its fields' order.
    pub(crate) fn inputs(&self) -> impl Iterator<Item = &str> {
        let (first, second, third) = match self {
            Dynamic::Rate(rate) => (Some(rate.as_str()), None, None),
            Dynamic::Toward { target, up, down } => (Some(target.as_str()), up.stat(), down.stat()),
            Dynamic::Approach { target, rate } => (Some(target.as_str()), rate.stat(), None),
        };
        first.into_iter().chain(second).chain(third)
    }
}

/// A rate as data writes it: a number per world hour, or a stat's name
/// whose value, read in the holder's context, gives it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum Amount {
    /// A fixed rate.
    Number(f32),
    /// A stat's value.
    Stat(String),
}

impl Amount {
    /// As data writes it.
    pub(crate) fn text(&self) -> String {
        match self {
            Amount::Number(value) => value.to_string(),
            Amount::Stat(stat) => stat.clone(),
        }
    }

    /// The stat it reads, when it reads one.
    pub(crate) fn stat(&self) -> Option<&str> {
        match self {
            Amount::Number(_) => None,
            Amount::Stat(stat) => Some(stat),
        }
    }

    /// A number finite and at least 0, or a stat name.
    fn check(&self, field: &str) -> Result<(), String> {
        match self {
            Amount::Number(value) if !(value.is_finite() && *value >= 0.0) => Err(format!(
                "{field}: a rate must be finite and at least 0 (got {value})"
            )),
            Amount::Stat(stat) if !valid_stat(stat) => Err(format!(
                "{field}: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
            )),
            _ => Ok(()),
        }
    }
}

impl TryFrom<BTreeMap<String, StatBoundsDef>> for StatBoundsList {
    type Error = String;

    fn try_from(entries: BTreeMap<String, StatBoundsDef>) -> Result<Self, Self::Error> {
        let mut out: BTreeMap<String, StatDecl> = BTreeMap::new();
        for (name, def) in entries {
            if !valid_stat(&name) {
                return Err(format!("`{name}` is not a stat name (`[a-z][a-z0-9_]*`)"));
            }
            let known = well_known_bounds(&name);
            if known.is_some() && !def.lines_alone() {
                return Err(format!(
                    "`{name}` is a well-known stat; its bounds are the kit's, and it takes declared `lines` alone"
                ));
            }
            if let Some(other) = Stats::WELL_KNOWN
                .iter()
                .copied()
                .chain(out.keys().map(String::as_str))
                .find(|other| *other != name && StatId::of(other) == StatId::of(&name))
            {
                return Err(format!(
                    "`{name}` has the stat ID of `{other}`; rename one of them"
                ));
            }
            let lines = def
                .lines
                .iter()
                .map(StatLineDef::declared)
                .collect::<Result<Vec<_>, _>>()?;
            let (min, max) = known.unwrap_or((
                def.min.unwrap_or(f32::NEG_INFINITY),
                def.max.unwrap_or(f32::INFINITY),
            ));
            // A band sits on a stat the sim moves or derives, or on the
            // occupants a space's index keeps (redo 8.9).
            if !def.bands.is_empty()
                && def.from.is_none()
                && def.dynamic().is_none()
                && name != crate::sim::spaces::OCCUPANTS
            {
                return Err(format!(
                    "{name}.bands: a band sits on a dynamic or a derived stat (`rate`, `toward`, `approach` or `from`), or on a space's `occupants`"
                ));
            }
            out.insert(
                name,
                StatDecl {
                    min,
                    max,
                    dynamic: def.dynamic(),
                    from: def.from.as_ref().map(FromDef::source),
                    lines,
                    bands: def.bands.iter().map(StatBandDef::band).collect(),
                    urgency: def.urgency.clone(),
                    primary: def.primary,
                },
            );
        }
        // An input of a dynamic stat is static or derived, never dynamic,
        // so a span's rate holds between its events.
        for (name, decl) in &out {
            if let Some(dynamic) = &decl.dynamic
                && let Some(input) = dynamic
                    .inputs()
                    .find(|input| out.get(*input).is_some_and(|d| d.dynamic.is_some()))
            {
                return Err(format!(
                    "{name}: its input `{input}` is a dynamic stat; a dynamic stat reads static or derived ones"
                ));
            }
        }
        Ok(Self(out))
    }
}

/// A game stat as data declares it: `{ "min": 0, "max": 10 }`, each
/// optional, and at most one dynamic (redo 8.9): `rate` (a stat), `toward`
/// or `approach`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "StatBoundsFields")]
struct StatBoundsDef {
    #[serde(default)]
    min: Option<f32>,
    #[serde(default)]
    max: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    toward: Option<TowardDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    approach: Option<ApproachDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<FromDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lines: Vec<StatLineDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bands: Vec<StatBandDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    urgency: Option<DataRef<Curve>>,
    #[serde(default)]
    primary: bool,
}

impl StatBoundsDef {
    /// Whether it declares lines and nothing else: what a well-known stat's
    /// entry may.
    fn lines_alone(&self) -> bool {
        self.min.is_none()
            && self.max.is_none()
            && self.dynamic().is_none()
            && self.from.is_none()
            && self.bands.is_empty()
            && self.urgency.is_none()
            && !self.primary
            && !self.lines.is_empty()
    }

    /// Its dynamic, when it declares one.
    fn dynamic(&self) -> Option<Dynamic> {
        if let Some(rate) = &self.rate {
            return Some(Dynamic::Rate(rate.clone()));
        }
        if let Some(toward) = &self.toward {
            return Some(Dynamic::Toward {
                target: toward.target.clone(),
                up: toward.up.clone(),
                down: toward.down.clone(),
            });
        }
        self.approach.as_ref().map(|approach| Dynamic::Approach {
            target: approach.target.clone(),
            rate: approach.rate.clone(),
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatBoundsFields {
    #[serde(default)]
    min: Option<f32>,
    #[serde(default)]
    max: Option<f32>,
    #[serde(default)]
    rate: Option<String>,
    #[serde(default)]
    toward: Option<TowardDef>,
    #[serde(default)]
    approach: Option<ApproachDef>,
    #[serde(default)]
    from: Option<FromDef>,
    #[serde(default)]
    lines: Vec<StatLineDef>,
    #[serde(default)]
    bands: Vec<StatBandDef>,
    #[serde(default)]
    urgency: Option<DataRef<Curve>>,
    #[serde(default)]
    primary: bool,
}

/// A `toward` dynamic as data writes it: `{ "target": "mood_target",
/// "up": 0.12, "down": "mood_fall" }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TowardDef {
    target: String,
    up: Amount,
    down: Amount,
}

/// An `approach` dynamic as data writes it: `{ "target": "body_target",
/// "rate": "thermal_rate" }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ApproachDef {
    target: String,
    rate: Amount,
}

/// A derived stat's source as data writes it: `{ "stat": "felt_temp",
/// "curve": "thermoregulation" }`, the curve optional.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "FromFields")]
struct FromDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    capacity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    world: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    space: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    curve: Option<DataRef<Curve>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FromFields {
    #[serde(default)]
    stat: Option<String>,
    #[serde(default)]
    capacity: Option<String>,
    #[serde(default)]
    world: Option<String>,
    #[serde(default)]
    space: Option<String>,
    #[serde(default)]
    curve: Option<DataRef<Curve>>,
}

impl TryFrom<FromFields> for FromDef {
    type Error = String;

    fn try_from(fields: FromFields) -> Result<Self, Self::Error> {
        let named: Vec<(&str, &String)> = [
            ("stat", &fields.stat),
            ("capacity", &fields.capacity),
            ("world", &fields.world),
            ("space", &fields.space),
        ]
        .into_iter()
        .filter_map(|(field, name)| name.as_ref().map(|name| (field, name)))
        .collect();
        match named.as_slice() {
            [] => {
                return Err(
                    "a `from` names the `stat`, the `capacity`, the `world` or the `space` stat it reads"
                        .to_string(),
                );
            }
            [(field, name)] if !valid_stat(name) => {
                return Err(format!(
                    "{field}: `{name}` is not a {field} name (`[a-z][a-z0-9_]*`)"
                ));
            }
            [_] => {}
            _ => {
                return Err(
                    "a `from` names one of `stat`, `capacity`, `world` and `space`".to_string(),
                );
            }
        }
        Ok(Self {
            stat: fields.stat,
            capacity: fields.capacity,
            world: fields.world,
            space: fields.space,
            curve: fields.curve,
        })
    }
}

impl FromDef {
    fn source(&self) -> Source {
        let curve = self.curve.clone();
        if let Some(capacity) = &self.capacity {
            Source::Capacity {
                capacity: capacity.clone(),
                curve,
            }
        } else if let Some(stat) = &self.world {
            Source::World {
                stat: stat.clone(),
                curve,
            }
        } else if let Some(stat) = &self.space {
            Source::Space {
                stat: stat.clone(),
                curve,
            }
        } else {
            Source::Stat {
                stat: self.stat.clone().unwrap_or_default(),
                curve,
            }
        }
    }
}

/// A declared line as data writes it: `{ "modifier": { "pct": { "from":
/// "moving", "curve": "moving_speed" } }, "with": .., "while": .. }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StatLineDef {
    modifier: LineModifierDef,
    #[serde(default, skip_serializing_if = "TagFilter::is_everything")]
    with: TagFilter,
    #[serde(
        default,
        rename = "while",
        skip_serializing_if = "TagFilter::is_everything"
    )]
    holder: TagFilter,
}

/// A declared line's modifier: one of `add`, `pct` and `mul`, each an
/// amount.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum LineModifierDef {
    Add(LineAmountDef),
    Pct(LineAmountDef),
    Mul(LineAmountDef),
}

/// A declared line's amount as data writes it: a number, or `{ "from":
/// "moving", "curve": "moving_speed" }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum LineAmountDef {
    Number(f32),
    From(LineFromDef),
}

/// A declared line's amount from another stat.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "LineFromFields")]
struct LineFromDef {
    from: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    curve: Option<DataRef<Curve>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineFromFields {
    from: String,
    #[serde(default)]
    curve: Option<DataRef<Curve>>,
}

impl TryFrom<LineFromFields> for LineFromDef {
    type Error = String;

    fn try_from(fields: LineFromFields) -> Result<Self, Self::Error> {
        if !valid_stat(&fields.from) {
            return Err(format!(
                "from: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                fields.from
            ));
        }
        Ok(Self {
            from: fields.from,
            curve: fields.curve,
        })
    }
}

impl StatLineDef {
    /// The line it declares.
    fn declared(&self) -> Result<DeclaredLine, String> {
        let (kind, amount) = match &self.modifier {
            LineModifierDef::Add(amount) => (LineKind::Add, amount),
            LineModifierDef::Pct(amount) => (LineKind::Pct, amount),
            LineModifierDef::Mul(amount) => (LineKind::Mul, amount),
        };
        let amount = match amount {
            LineAmountDef::Number(value) if !value.is_finite() => {
                return Err(format!("modifier: must be finite (got {value})"));
            }
            LineAmountDef::Number(value) => LineAmount::Number(*value),
            LineAmountDef::From(from) => LineAmount::From {
                stat: from.from.clone(),
                curve: from.curve.clone(),
            },
        };
        Ok(DeclaredLine {
            kind,
            amount,
            scope: Scope::new()
                .with(self.with.clone())
                .while_holder(self.holder.clone()),
        })
    }
}

/// A stat band as data writes it: `{ "below": 0.3, "gap": 0.02, "grant":
/// [..], "lines": [..], "enter": [..], "exit": [..], "interrupt": "wake" }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "StatBandFields")]
struct StatBandDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    below: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    above: Option<f32>,
    #[serde(default)]
    gap: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    grant: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lines: Vec<StatModifierDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    enter: Vec<Output>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    exit: Vec<Output>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interrupt: Option<Interrupt>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatBandFields {
    #[serde(default)]
    below: Option<f32>,
    #[serde(default)]
    above: Option<f32>,
    #[serde(default)]
    gap: f32,
    #[serde(default)]
    grant: Vec<String>,
    #[serde(default)]
    lines: Vec<StatModifierDef>,
    #[serde(default)]
    enter: Vec<Output>,
    #[serde(default)]
    exit: Vec<Output>,
    #[serde(default)]
    interrupt: Option<Interrupt>,
}

impl TryFrom<StatBandFields> for StatBandDef {
    type Error = String;

    fn try_from(fields: StatBandFields) -> Result<Self, Self::Error> {
        let ((Some(level), None) | (None, Some(level))) = (fields.below, fields.above) else {
            return Err("a band takes one of `below` and `above`".to_string());
        };
        if !level.is_finite() {
            return Err(format!("its level must be finite (got {level})"));
        }
        if !(fields.gap.is_finite() && fields.gap >= 0.0) {
            return Err(format!("gap: must be finite and >= 0 (got {})", fields.gap));
        }
        if let Some(tag) = fields.grant.iter().find(|tag| !valid_tag(tag)) {
            return Err(format!(
                "grant: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            ));
        }
        let mut grant = fields.grant;
        grant.sort();
        grant.dedup();
        Ok(Self {
            below: fields.below,
            above: fields.above,
            gap: fields.gap,
            grant,
            lines: fields.lines,
            enter: fields.enter,
            exit: fields.exit,
            interrupt: fields.interrupt,
        })
    }
}

impl StatBandDef {
    fn band(&self) -> StatBand {
        StatBand {
            below: self.below.is_some(),
            level: self.below.or(self.above).unwrap_or_default(),
            gap: self.gap,
            grant: self.grant.clone(),
            lines: self
                .lines
                .iter()
                .map(|line| line.clone().into_line())
                .collect(),
            enter: self.enter.clone(),
            exit: self.exit.clone(),
            interrupt: self.interrupt,
        }
    }
}

/// `bands`' chains checked (redo 8.9): at most eight, each chain's levels
/// one way, below ones each lower and above ones each higher than the one
/// before, their gaps clear of each other.
fn check_chains(bands: &[StatBand]) -> Result<(), String> {
    if bands.len() > MOST_BANDS {
        return Err(format!(
            "bands: a stat holds at most {MOST_BANDS} (got {})",
            bands.len()
        ));
    }
    for below in [true, false] {
        let mut last: Option<&StatBand> = None;
        for (i, band) in bands
            .iter()
            .enumerate()
            .filter(|(_, band)| band.below == below)
        {
            if let Some(last) = last {
                let ordered = if below {
                    band.level < last.level
                } else {
                    band.level > last.level
                };
                if !ordered {
                    return Err(format!(
                        "bands.{i}: each {} band lies {} the one before",
                        if below { "below" } else { "above" },
                        if below { "below" } else { "above" }
                    ));
                }
                let clear = if below {
                    band.exit_level() <= last.level
                } else {
                    band.exit_level() >= last.level
                };
                if !clear {
                    return Err(format!(
                        "bands.{i}.gap: its gap reaches into the band before's"
                    ));
                }
            }
            last = Some(band);
        }
    }
    Ok(())
}

impl TryFrom<StatBoundsFields> for StatBoundsDef {
    type Error = String;

    fn try_from(fields: StatBoundsFields) -> Result<Self, Self::Error> {
        for (field, value) in [("min", fields.min), ("max", fields.max)] {
            if let Some(value) = value
                && !value.is_finite()
            {
                return Err(format!("{field}: must be finite (got {value})"));
            }
        }
        check_bounds(
            fields.min.unwrap_or(f32::NEG_INFINITY),
            fields.max.unwrap_or(f32::INFINITY),
        )?;
        let dynamics = [
            fields.rate.is_some(),
            fields.toward.is_some(),
            fields.approach.is_some(),
        ];
        if dynamics.iter().filter(|&&set| set).count() > 1 {
            return Err("a stat takes one dynamic: `rate`, `toward` or `approach`".to_string());
        }
        if let Some(rate) = &fields.rate
            && !valid_stat(rate)
        {
            return Err(format!(
                "rate: `{rate}` is not a stat name (`[a-z][a-z0-9_]*`)"
            ));
        }
        if let Some(toward) = &fields.toward {
            if !valid_stat(&toward.target) {
                return Err(format!(
                    "toward.target: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                    toward.target
                ));
            }
            toward.up.check("toward.up")?;
            toward.down.check("toward.down")?;
        }
        if let Some(approach) = &fields.approach {
            if !valid_stat(&approach.target) {
                return Err(format!(
                    "approach.target: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                    approach.target
                ));
            }
            approach.rate.check("approach.rate")?;
        }
        if fields.from.is_some() && dynamics.iter().any(|&set| set) {
            return Err("a stat takes one of `from`, `rate`, `toward` and `approach`".to_string());
        }
        for (i, line) in fields.lines.iter().enumerate() {
            line.declared().map_err(|e| format!("lines.{i}.{e}"))?;
        }
        let bands: Vec<StatBand> = fields.bands.iter().map(StatBandDef::band).collect();
        check_chains(&bands)?;
        Ok(Self {
            min: fields.min,
            max: fields.max,
            rate: fields.rate,
            toward: fields.toward,
            approach: fields.approach,
            from: fields.from,
            lines: fields.lines,
            bands: fields.bands,
            urgency: fields.urgency,
            primary: fields.primary,
        })
    }
}

/// `components.stats` as a scene writes it: by stat name, a base, or a base
/// or a curve with the entity's own lines, each name and value checked.
/// The map keeps the entries a spawn has always parsed, a number and the
/// lines, so a prefab's stats parse in the bytes they took before curves
/// (redo 8.7's second plan); a curve base's entry holds 0, its curve on
/// the side.
struct StatsDef {
    entries: BTreeMap<String, StatEntryDef>,
    /// Each curve base's stat and curve.
    curves: Vec<(String, DataRef<Curve>)>,
}

impl StatsDef {
    /// The curve stat `name`'s base reads, when it has one.
    fn curve(&self, name: &str) -> Option<&DataRef<Curve>> {
        self.curves
            .iter()
            .find(|(stat, _)| stat == name)
            .map(|(_, curve)| curve)
    }

    /// Each name a stat name, each number finite, and each line one a use
    /// reads, a primary taking no `per` line; in name order.
    fn checked(self) -> Result<Self, String> {
        for (name, entry) in &self.entries {
            if !valid_stat(name) {
                return Err(format!("`{name}` is not a stat name (`[a-z][a-z0-9_]*`)"));
            }
            if !entry.base.is_finite() {
                return Err(format!("{name}: must be finite (got {})", entry.base));
            }
            for line in &entry.lines {
                check_at_use(name, line.line().scope()).map_err(|e| format!("{name}: {e}"))?;
                if line.per().is_some_and(|per| per.stat() == name) {
                    return Err(format!("{name}: a primary takes no `per` line"));
                }
            }
        }
        Ok(self)
    }
}

impl Serialize for StatsDef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        let mut map = serializer.serialize_map(Some(self.entries.len()))?;
        for (name, entry) in &self.entries {
            let base = match self.curve(name) {
                Some(curve) => EntryBase::Curve(curve),
                None => EntryBase::Number(entry.base),
            };
            map.serialize_entry(
                name,
                &EntryRef {
                    base,
                    lines: &entry.lines,
                },
            )?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for StatsDef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct StatsVisitor;

        impl<'de> Visitor<'de> for StatsVisitor {
            type Value = StatsDef;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a map of stat names to bases")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<StatsDef, A::Error> {
                use serde::de::Error as _;
                let mut def = StatsDef {
                    entries: BTreeMap::new(),
                    curves: Vec::new(),
                };
                while let Some((name, entry)) = map.next_entry::<String, StatEntryRead>()? {
                    // A name written twice keeps its last entry, as a map
                    // does.
                    if !def.curves.is_empty() {
                        def.curves.retain(|(stat, _)| *stat != name);
                    }
                    let base = match entry.base {
                        EntryBase::Number(base) => base,
                        EntryBase::Curve(curve) => {
                            def.curves.push((name.clone(), curve));
                            0.0
                        }
                    };
                    let lines = entry.lines;
                    def.entries.insert(name, StatEntryDef { base, lines });
                }
                def.checked().map_err(A::Error::custom)
            }
        }

        deserializer.deserialize_map(StatsVisitor)
    }
}

/// One stat in a scene's map: its base, 0 for a curve base, and its lines.
struct StatEntryDef {
    base: f32,
    lines: Vec<PerLine>,
}

/// One stat as a scene writes it: its base, `{ "base": 1, "lines": [..] }`
/// or `{ "curve": "beast_life", "lines": [..] }`.
struct StatEntryRead {
    base: EntryBase<DataRef<Curve>>,
    lines: Vec<PerLine>,
}

/// A stat entry as a scene writes it, from the map's entry and its curve.
struct EntryRef<'a> {
    base: EntryBase<&'a DataRef<Curve>>,
    lines: &'a [PerLine],
}

/// Where a scene's stat takes its base: a number, or a curve read at its
/// holder's level.
enum EntryBase<C> {
    Number(f32),
    Curve(C),
}

/// The object form of a [`StatEntryDef`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatEntryFields {
    #[serde(default)]
    base: Option<f32>,
    #[serde(default)]
    curve: Option<DataRef<Curve>>,
    #[serde(default)]
    lines: Vec<PerLine>,
}

impl Serialize for EntryRef<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct as _;
        match self.base {
            EntryBase::Number(base) if self.lines.is_empty() => serializer.serialize_f32(base),
            EntryBase::Number(base) => {
                let mut entry = serializer.serialize_struct("StatEntry", 2)?;
                entry.serialize_field("base", &base)?;
                entry.serialize_field("lines", self.lines)?;
                entry.end()
            }
            EntryBase::Curve(curve) => {
                let lines = !self.lines.is_empty();
                let mut entry = serializer.serialize_struct("StatEntry", 1 + usize::from(lines))?;
                entry.serialize_field("curve", curve)?;
                if lines {
                    entry.serialize_field("lines", self.lines)?;
                }
                entry.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for StatEntryRead {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StatEntryVisitor)
    }
}

/// Reads either form of a stat.
struct StatEntryVisitor;

impl<'de> Visitor<'de> for StatEntryVisitor {
    type Value = StatEntryRead;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a base, or an object of `base` or `curve`, and `lines`")
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<StatEntryRead, E> {
        Ok(StatEntryRead {
            base: EntryBase::Number(value as f32),
            lines: Vec::new(),
        })
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<StatEntryRead, E> {
        self.visit_f64(value as f64)
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<StatEntryRead, E> {
        self.visit_f64(value as f64)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<StatEntryRead, A::Error> {
        use serde::de::Error as _;
        let fields =
            StatEntryFields::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
        let base = match (fields.base, fields.curve) {
            (Some(base), None) => EntryBase::Number(base),
            (None, Some(curve)) => EntryBase::Curve(curve),
            (Some(_), Some(_)) => {
                return Err(A::Error::custom(
                    "`base` and `curve` together; a base is a number or a curve",
                ));
            }
            (None, None) => return Err(A::Error::missing_field("base")),
        };
        Ok(StatEntryRead {
            base,
            lines: fields.lines,
        })
    }
}

/// The load's check of a stat a kit item reads by name, such as a story
/// condition's (redo 8.1): a well-known or declared stat passes, else the
/// [`MissingAsset`] of kind `stat` at `field`.
pub(crate) fn check_stat(world: &World, field: &str, stat: &str) -> Result<(), MissingAsset> {
    if bounds_of(world, stat).is_some() {
        Ok(())
    } else {
        Err(MissingAsset::new(field, "stat", stat))
    }
}

/// `stat`'s bounds: a well-known stat's, else the first declaration found,
/// the build's and then the `stats` entries' in ID order; `None` for an
/// undeclared stat.
pub(crate) fn bounds_of(world: &World, stat: &str) -> Option<(f32, f32)> {
    if let Some(bounds) = well_known_bounds(stat) {
        return Some(bounds);
    }
    let by_build = world
        .get_resource::<StatDeclarations>()
        .and_then(|declared| {
            declared
                .0
                .iter()
                .find(|(name, ..)| name == stat)
                .map(|&(_, min, max)| (min, max))
        });
    by_build.or_else(|| declaration(world, stat).map(|decl| (decl.min, decl.max)))
}

/// `stat`'s first declaration among the `stats` entries, in ID order.
pub(crate) fn declaration<'w>(world: &'w World, stat: &str) -> Option<&'w StatDecl> {
    let data = world.get_resource::<DataRegistry>()?;
    data.ids(STATS)
        .find_map(|id| data.get::<StatBoundsList>(id)?.0.get(stat))
}

/// Whether `stat` is a primary (§5.3 of the ARPG design, redo 8.7): its
/// first declaration says `"primary": true`.
pub(crate) fn is_primary(world: &World, stat: &str) -> bool {
    declaration(world, stat).is_some_and(|decl| decl.primary)
}

/// The load's check of a line on `stat` counted `per` a primary, at
/// `field`: `per.stat` a declared primary, and `stat` no primary, which
/// resolves first from its own lines.
pub(crate) fn check_per(
    world: &World,
    field: &str,
    stat: &str,
    per: &Per,
) -> Result<(), MissingAsset> {
    if !is_primary(world, per.stat()) {
        return Err(MissingAsset::new(
            format!("{field}.per.stat"),
            "primary stat",
            per.stat(),
        ));
    }
    if is_primary(world, stat) {
        return Err(MissingAsset::new(
            format!("{field}.per"),
            "stat that is no primary (a primary takes no `per` line)",
            stat,
        ));
    }
    Ok(())
}

/// `stat`'s urgency curve (redo 8.2's minds): its first declaration's
/// `urgency`, resolved; `None` without one.
pub(crate) fn urgency_of<'w>(world: &'w World, stat: &str) -> Option<&'w Curve> {
    let data = world.get_resource::<DataRegistry>()?;
    declaration(world, stat)?.urgency.as_ref()?.resolve(data)
}

/// Whether `stat` is a dynamic stat: its first declaration has a dynamic
/// (redo 8.9).
pub(crate) fn is_dynamic(world: &World, stat: &str) -> bool {
    declaration(world, stat).is_some_and(|decl| decl.dynamic.is_some())
}

/// Each declared stat's name and declaration, every `stats` entry's in ID
/// order: the same name may come again, its first declaration the one that
/// holds.
pub(crate) fn declarations(world: &World) -> impl Iterator<Item = (&str, &StatDecl)> {
    let data = world.get_resource::<DataRegistry>();
    data.into_iter().flat_map(|data| {
        data.ids(STATS)
            .filter_map(|id| data.get::<StatBoundsList>(id))
            .flat_map(|list| list.0.iter().map(|(name, decl)| (name.as_str(), decl)))
    })
}

/// Registers the `stats` scene component and data kind, declares the game
/// stats a load may name, and adds [`STATS_APPLY`] to the tick phase, after
/// the health tick by registration, so a spawned entity moves at its stats
/// from its first step. A game stat is declared by
/// [`with_stat`](Self::with_stat) at build or by an entry of the `stats`
/// kind, `{ "armor": { "min": 0, "max": 10 }, "luck": {} }` under the
/// manifest's `data.stats`; the first declaration found gives its bounds.
/// A scene's stat that is neither well-known nor declared, or whose base
/// lies outside its bounds, fails the load.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, Stage, Time, World};
/// use tungsten_kit::{Health, Stats, StatsPlugin, TopDownMover};
///
/// let mut world = World::new();
/// world.insert_resource(Time::new());
/// let mut schedule = Schedule::new();
/// StatsPlugin::new().with_stat("armor", 0.0, 10.0).build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
///
/// let knight = world.spawn_with((
///     TopDownMover::new(100.0),
///     Health::new(5.0),
///     Stats::new().with(Stats::MOVE_SPEED, 60.0).with(Stats::MAX_HEALTH, 8.0),
/// ));
/// world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
/// schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
/// let health = world.get::<Health>(knight).unwrap();
/// assert_eq!((health.current(), health.max()), (8.0, 8.0), "5/5 becomes 8/8");
/// ```
#[derive(Debug, Default, Clone)]
pub struct StatsPlugin {
    declared: Vec<(String, f32, f32)>,
}

impl StatsPlugin {
    /// A plugin declaring no game stat at build; the `stats` data kind
    /// declares the rest.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The plugin, declaring the game stat `name` clamped to `[min, max]`,
    /// either end infinite for none.
    ///
    /// # Panics
    ///
    /// When `name` is not `[a-z][a-z0-9_]*` or is a well-known stat, when
    /// `min` is above `max` or either is NaN, or when `name` has the
    /// [`StatId`] of a well-known or earlier declared stat.
    #[must_use]
    #[track_caller]
    pub fn with_stat(mut self, name: &str, min: f32, max: f32) -> Self {
        assert!(
            valid_stat(name),
            "StatsPlugin::with_stat: `{name}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        assert!(
            well_known_bounds(name).is_none(),
            "StatsPlugin::with_stat: `{name}` is a well-known stat; its bounds are the kit's"
        );
        if let Err(error) = check_bounds(min, max) {
            panic!("StatsPlugin::with_stat: {name}: {error}");
        }
        if let Some(other) = Stats::WELL_KNOWN
            .iter()
            .copied()
            .chain(self.declared.iter().map(|(other, ..)| other.as_str()))
            .find(|other| *other != name && StatId::of(other) == StatId::of(name))
        {
            panic!("StatsPlugin::with_stat: `{name}` has the stat ID of `{other}`; rename one");
        }
        self.declared.push((name.to_owned(), min, max));
        self
    }
}

impl Plugin for StatsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Stats>(world, "Stats");
        world.register_saved::<Stats>(STATS);
        register_curves(world);
        describe(
            world,
            ComponentDescription::new(
                STATS,
                "Named values with ordered modifiers, which the movers, health and cooldowns read.",
            )
            .field(FieldDescription::new(
                "bases",
                FieldType::Object(
                    "stat name → finite base, or { base, lines: [line] }, or { curve, lines: [line] }",
                ),
                "the value itself: each stat well-known or declared, its base within its bounds, or a `curves` entry or a curve in place read at the holder's `level` (1 without one), the load checking it; a line is `{ modifier, with, while, against, per }`, the entity's own under the source `base`, its tags declared; `per` (an `add` or `pct` line, not on a primary) counts it once per whole step of a declared primary",
            ))
            .genre(PLATFORMER)
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(SHOOTER)
            .genre(ARPG)
            .genre(SIM)
            .sample(r#"{ "move_speed": 160 }"#)
            .roundtrip(round_trip::<StatsDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(STAT_BOUNDS, "A game stat's clamp.")
                .field(
                    FieldDescription::new(
                        "min",
                        FieldType::F32 {
                            min: Bound::Open,
                            max: Bound::Open,
                        },
                        "the least value; none when left out",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "max",
                        FieldType::F32 {
                            min: Bound::Open,
                            max: Bound::Open,
                        },
                        "the greatest value, at least `min`; none when left out",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "rate",
                        FieldType::Text,
                        "a dynamic (redo 8.9): the stat whose value, read in the holder's context, moves the base by that much a world hour, clamped by `min` and `max`; one of `rate`, `toward` and `approach`, and its inputs static or derived",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "toward",
                        FieldType::Shape(STAT_TOWARD),
                        "a dynamic: linearly toward a target stat at an up or a down rate a world hour, then held",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "approach",
                        FieldType::Shape(STAT_APPROACH),
                        "a dynamic: exponentially toward a target stat at a rate a world hour",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "from",
                        FieldType::Shape(STAT_FROM),
                        "makes it a derived stat (redo 8.9): its base computed at each of the holder's events from another of its stats, held between and mirrored; refused beside a dynamic",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "lines",
                        FieldType::List(Box::new(FieldType::Shape(STAT_LINE))),
                        "lines on every sim holder of the stat under the source `stat`, their amounts read again at each event; a well-known stat's entry takes these alone (redo 8.9)",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "bands",
                        FieldType::List(Box::new(FieldType::Shape(STAT_BAND))),
                        "a dynamic or derived stat's thresholds, at most eight: a chain of `below` bands each lower than the last and one of `above` bands each higher, their gaps clear of each other (redo 8.9)",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "urgency",
                        FieldType::Data(CURVES),
                        "a need's urgency (redo 8.2's minds): the curve from the holder's level of the stat to how pressing it is, 0 to 1, which a mind's `benefit` multiplies each advert's `satisfies` by",
                    )
                    .default("null"),
                )
                .field(
                    FieldDescription::new(
                        "primary",
                        FieldType::Bool,
                        "a primary (redo 8.7): it resolves first from its own lines, and an `add` or `pct` line on another stat may count per it; no line on it takes a `per`",
                    )
                    .default("false"),
                )
                .sample("{}")
                .roundtrip(round_trip::<StatBoundsDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                PER,
                "A line's count per a primary (redo 8.7): its value times `floor(primary / step)`, the holder's entity-level value, 0 without it.",
            )
            .field(FieldDescription::new(
                "stat",
                FieldType::Text,
                "the primary it reads, a `stats` entry declared `primary`; the line's own stat is none",
            ))
            .field(
                FieldDescription::new(
                    "step",
                    FieldType::F32 {
                        min: Bound::Exclusive(0.0),
                        max: Bound::Open,
                    },
                    "the primary's amount each count takes",
                )
                .default("1.0"),
            )
            .sample(r#"{ "stat": "vigour", "step": 1 }"#)
            .roundtrip(round_trip::<Per>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                STAT_FROM,
                "A derived stat's source: another of the holder's stats read in its context, a capacity of its body, a world stat or a stat of its space, through a curve (redo 8.9).",
            )
            .field(
                FieldDescription::new(
                    "stat",
                    FieldType::Text,
                    "the stat it reads, well-known or declared, no source of its own leading back; one of it, `capacity`, `world` and `space`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "capacity",
                    FieldType::Text,
                    "a capacity of the holder's body: 1 less each site's share times `min(1, impairment there)`, 1 without a body; one of it, `stat`, `world` and `space`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "world",
                    FieldType::Text,
                    "a world stat at each of the holder's events, which take every world hour: `temperature`, `rain`, `wind`, `light` or one a weather line names; one of it, `stat`, `capacity` and `space`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "space",
                    FieldType::Text,
                    "a stat of the holder's space at each of its events: a space's parent's, the outdoors' the world's; a moving one sampled on the grid; one of it, `stat`, `capacity` and `world`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "curve",
                    FieldType::Data(CURVES),
                    "the curve the value goes through; the value itself when left out",
                )
                .default("null"),
            )
            .sample(r#"{ "stat": "felt_temp" }"#)
            .roundtrip(round_trip::<FromDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                STAT_LINE,
                "A line a `stats` entry declares on every sim holder of its stat (redo 8.9).",
            )
            .field(FieldDescription::new(
                "modifier",
                FieldType::Shape(LINE_MODIFIER),
                "its kind and amount",
            ))
            .field(
                FieldDescription::new("with", FieldType::Filter, "the read's context it reaches")
                    .default("null"),
            )
            .field(
                FieldDescription::new("while", FieldType::Filter, "the holder's tags it reaches")
                    .default("null"),
            )
            .sample(r#"{ "modifier": { "pct": 0.5 } }"#)
            .roundtrip(round_trip::<StatLineDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                LINE_MODIFIER,
                "A declared line's modifier: one of `add`, `pct` and `mul`, each an amount (redo 8.9).",
            )
            .one_of()
            .field(FieldDescription::new(
                "add",
                FieldType::Shape(LINE_AMOUNT),
                "added to the base: a number, or another stat's value",
            ))
            .field(FieldDescription::new(
                "pct",
                FieldType::Shape(LINE_AMOUNT),
                "added to the percentage factor: a number, or another stat's value",
            ))
            .field(FieldDescription::new(
                "mul",
                FieldType::Shape(LINE_AMOUNT),
                "multiplies the value: a number, or another stat's value",
            ))
            .sample(r#"{ "add": 1 }"#)
            .roundtrip(round_trip::<LineModifierDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                LINE_AMOUNT,
                "A declared line's amount from another stat, read in the holder's context at each event, through a curve (redo 8.9); a number in its place is the amount itself.",
            )
            .field(FieldDescription::new(
                "from",
                FieldType::Text,
                "the stat it reads, well-known or declared",
            ))
            .field(
                FieldDescription::new(
                    "curve",
                    FieldType::Data(CURVES),
                    "the curve the value goes through; the value itself when left out",
                )
                .default("null"),
            )
            .sample(r#"{ "from": "moving" }"#)
            .roundtrip(round_trip::<LineFromDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                STAT_BAND,
                "A band on a dynamic or derived stat: entered as the value passes its level, left past the level and its gap (redo 8.9).",
            )
            .field(
                FieldDescription::new(
                    "below",
                    FieldType::F32 {
                        min: Bound::Open,
                        max: Bound::Open,
                    },
                    "the level it holds at and below; one of `below` and `above`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "above",
                    FieldType::F32 {
                        min: Bound::Open,
                        max: Bound::Open,
                    },
                    "the level it holds at and above; one of `below` and `above`",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "gap",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Open,
                    },
                    "the hysteresis: it leaves past the level by more than this, away from its side",
                )
                .default("0.0"),
            )
            .field(
                FieldDescription::new(
                    "grant",
                    FieldType::List(Box::new(FieldType::Tag)),
                    "tags the holder carries while it holds; the load checks each",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "lines",
                    FieldType::List(Box::new(FieldType::Shape("stat_modifier"))),
                    "lines on the holder's stats while it is the deepest band its chain holds",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "enter",
                    FieldType::List(Box::new(FieldType::Shape("interaction_output"))),
                    "sim outputs run on the holder at the world time it enters",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "exit",
                    FieldType::List(Box::new(FieldType::Shape("interaction_output"))),
                    "sim outputs run on the holder at the world time it leaves",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "interrupt",
                    FieldType::Enum(&["choose", "wake"]),
                    "what its entry asks: `wake` ends a skip watching the holder; `choose` asks its mind to choose again",
                )
                .default("null"),
            )
            .sample(r#"{ "below": 0.3 }"#)
            .roundtrip(round_trip::<StatBandDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                STAT_TOWARD,
                "A dynamic stat's move toward a target, linear and then held (redo 8.9).",
            )
            .field(FieldDescription::new(
                "target",
                FieldType::Text,
                "the stat whose value, read in the holder's context, it moves toward",
            ))
            .field(FieldDescription::new(
                "up",
                FieldType::Object("a number at least 0, or a stat's name"),
                "how fast it rises while below the target, a world hour",
            ))
            .field(FieldDescription::new(
                "down",
                FieldType::Object("a number at least 0, or a stat's name"),
                "how fast it falls while above the target, a world hour",
            ))
            .sample(r#"{ "target": "mood_target", "up": 0.12, "down": 0.08 }"#)
            .roundtrip(round_trip::<TowardDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                STAT_APPROACH,
                "A dynamic stat's exponential approach to a target: `T + (x - T) e^(-k h)` (redo 8.9).",
            )
            .field(FieldDescription::new(
                "target",
                FieldType::Text,
                "the stat whose value, read in the holder's context, it approaches",
            ))
            .field(FieldDescription::new(
                "rate",
                FieldType::Object("a number at least 0, or a stat's name"),
                "`k`, a world hour",
            ))
            .sample(r#"{ "target": "body_target", "rate": 0.8 }"#)
            .roundtrip(round_trip::<ApproachDef>),
        );
        describe_kind(
            world,
            STATS,
            "An object of `stat_bounds` by stat name: each declares a game stat, its clamp and, for a dynamic stat, how it moves a world hour.",
        );
        if let Some(declared) = world.get_resource_mut::<StatDeclarations>() {
            declared.0.extend(self.declared.iter().cloned());
        } else {
            world.insert_resource(StatDeclarations(self.declared.clone()));
        }
        world.register_data_kind_with_assets::<StatBoundsList>(STATS, check_declarations);
        world.register_component_with_assets(
            STATS,
            |def: &StatsDef, world: &World| {
                for (name, entry) in &def.entries {
                    let Some((min, max)) = bounds_of(world, name) else {
                        return Err(MissingAsset::new(name.as_str(), "stat", name.as_str()));
                    };
                    match def.curve(name) {
                        None if !(min..=max).contains(&entry.base) => {
                            return Err(MissingAsset::new(
                                name.as_str(),
                                "stat whose bounds hold its base",
                                format!("{name} = {}", entry.base),
                            ));
                        }
                        None => {}
                        Some(curve) => {
                            let field = format!("{name}.curve");
                            curve.check(world, &field)?;
                            // Linear between its points, so its points
                            // bound every value it reads.
                            let read = match world.get_resource::<DataRegistry>() {
                                Some(data) => curve.resolve(data),
                                None => curve.as_inline(),
                            };
                            if let Some(&(x, y)) = read.and_then(|read| {
                                read.points().iter().find(|(_, y)| !(min..=max).contains(y))
                            }) {
                                return Err(MissingAsset::new(
                                    field,
                                    "curve whose values its stat's bounds hold",
                                    format!("{name} = {y} at {x}"),
                                ));
                            }
                        }
                    }
                    for (i, line) in entry.lines.iter().enumerate() {
                        let field = format!("{name}.lines.{i}");
                        line.line().check(world, &field)?;
                        if let Some(per) = line.per() {
                            check_per(world, &field, name, per)?;
                        }
                    }
                }
                Ok(())
            },
            |def: StatsDef, ctx: &SpawnContext<'_>| {
                let StatsDef {
                    entries,
                    mut curves,
                } = def;
                let mut stats = Stats::new();
                for (name, entry) in entries {
                    let curve = curves
                        .iter()
                        .position(|(stat, _)| *stat == name)
                        .map(|at| curves.swap_remove(at).1);
                    match curve {
                        None => stats.set_base(&name, entry.base),
                        // Read at level 1 until `stats_apply` reads the
                        // holder's, its first step included.
                        Some(curve) => {
                            let read = match ctx.world().get_resource::<DataRegistry>() {
                                Some(data) => curve.resolve(data),
                                None => curve.as_inline(),
                            }
                            .map(|read| read.at(1.0));
                            stats.set_base(&name, read.unwrap_or(0.0));
                            stats.keep_curve(&name, curve, u32::from(read.is_some()));
                        }
                    }
                    if well_known_bounds(&name).is_none()
                        && let Some((min, max)) = bounds_of(ctx.world(), &name)
                    {
                        stats = stats.with_bounds(&name, min, max);
                    }
                    for line in entry.lines {
                        match line.into_parts() {
                            (line, Some(per)) => stats.add_line_per(&name, BASE_SOURCE, line, per),
                            (line, None) => stats.add_line(&name, BASE_SOURCE, line),
                        }
                    }
                }
                (stats,)
            },
        );
        on_restore(world, CURVES_RESTORE, read_restored_curves);
        let mut lagging = Vec::new();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick.join(system(STATS_APPLY, move |world: &mut World| {
                stats_apply(world, &mut lagging);
            })),
        );
    }
}

/// The source of an entity's own lines, written in its `stats`.
const BASE_SOURCE: &str = "base";

/// The `stats` kind's World check (redo 8.9): no name an entry declares
/// shares its [`StatId`] with another declared name, at build or in another
/// entry, so a by-ID read of a declared stat never meets another; and each
/// input of a dynamic stat is a well-known or declared stat that is not
/// dynamic. An entry's own names and the well-known ones are checked as it
/// is read.
pub(crate) fn check_declarations(list: &StatBoundsList, world: &World) -> Result<(), MissingAsset> {
    for (name, decl) in &list.0 {
        check_sim_parts(world, name, decl)?;
    }
    for (name, decl) in &list.0 {
        let Some(dynamic) = &decl.dynamic else {
            continue;
        };
        for input in dynamic.inputs() {
            if bounds_of(world, input).is_none() {
                return Err(MissingAsset::new(name.as_str(), "stat", input));
            }
            if is_dynamic(world, input) {
                return Err(MissingAsset::new(
                    name.as_str(),
                    "input stat that is not dynamic",
                    input,
                ));
            }
        }
    }
    check_declared_ids(list, world)
}

/// A declaration's derived source, declared lines and bands (redo 8.9):
/// each stat they read well-known or declared, a source no cycle, each
/// curve and tag there, each band list a sim list.
fn check_sim_parts(world: &World, name: &str, decl: &StatDecl) -> Result<(), MissingAsset> {
    if let Some(Source::World { stat, .. }) = &decl.from
        && !crate::sim::weather::is_world_stat(world, stat)
    {
        return Err(MissingAsset::new(
            format!("{name}.from.world"),
            "world stat (`temperature`, `rain`, `wind`, `light` or one a weather line names)",
            stat.as_str(),
        ));
    }
    if let Some(source) = &decl.from {
        if let Some(stat) = source.stat() {
            if bounds_of(world, stat).is_none() {
                return Err(MissingAsset::new(format!("{name}.from.stat"), "stat", stat));
            }
            // Follow the sources: a derived stat never reads itself.
            let mut at = stat.to_owned();
            for _ in 0..64 {
                if at == name {
                    return Err(MissingAsset::new(
                        format!("{name}.from.stat"),
                        "source that does not lead back to its stat",
                        stat,
                    ));
                }
                let Some(next) = declaration(world, &at)
                    .and_then(|decl| decl.from.as_ref())
                    .and_then(Source::stat)
                else {
                    break;
                };
                at = next.to_owned();
            }
        }
        if let Some(curve) = source.curve() {
            curve.check(world, &format!("{name}.from.curve"))?;
        }
    }
    for (i, line) in decl.lines.iter().enumerate() {
        let field = format!("{name}.lines.{i}");
        if let LineAmount::From { stat, curve } = &line.amount {
            if bounds_of(world, stat).is_none() {
                return Err(MissingAsset::new(
                    format!("{field}.from"),
                    "stat",
                    stat.as_str(),
                ));
            }
            if let Some(curve) = curve {
                curve.check(world, &format!("{field}.curve"))?;
            }
        }
        line.scope.check(world, &field)?;
    }
    if let Some(urgency) = &decl.urgency {
        urgency.check(world, &format!("{name}.urgency"))?;
    }
    let mut seen = Vec::new();
    for (i, band) in decl.bands.iter().enumerate() {
        let field = format!("{name}.bands.{i}");
        for (j, tag) in band.grant.iter().enumerate() {
            check_declared(world, &format!("{field}.grant.{j}"), tag)?;
        }
        for (j, (_, line)) in band.lines.iter().enumerate() {
            line.check(world, &format!("{field}.lines.{j}"))?;
        }
        crate::sim::outputs::check_list(world, &format!("{field}.enter"), &band.enter, &mut seen)?;
        crate::sim::outputs::check_list(world, &format!("{field}.exit"), &band.exit, &mut seen)?;
    }
    Ok(())
}

/// No name `list` declares shares its [`StatId`] with another declared
/// name.
fn check_declared_ids(list: &StatBoundsList, world: &World) -> Result<(), MissingAsset> {
    let mut others: Vec<&str> = Vec::new();
    if let Some(declared) = world.get_resource::<StatDeclarations>() {
        others.extend(declared.0.iter().map(|(name, ..)| name.as_str()));
    }
    if let Some(data) = world.get_resource::<DataRegistry>() {
        for id in data.ids(STATS) {
            if let Some(entry) = data.get::<StatBoundsList>(id) {
                others.extend(entry.0.keys().map(String::as_str));
            }
        }
    }
    for name in list.0.keys() {
        let id = StatId::of(name);
        if let Some(other) = others
            .iter()
            .find(|other| **other != name.as_str() && StatId::of(other) == id)
        {
            return Err(MissingAsset::new(
                name.as_str(),
                "stat whose ID no other declared stat has",
                format!("{name} (the ID of `{other}`)"),
            ));
        }
    }
    Ok(())
}

/// Writes each well-known stat an entity has into its item, when they
/// differ; on a step that met stats behind the [`WorldSources`] revision,
/// brings them up to date and writes again, so a spawn's items take the
/// world's sources in the step its stats first apply. On a step that met a
/// curve base, reads each one whose holder's level moved, and writes again
/// when one did, its first step included. A world without a source or a
/// curve never meets one, so it runs one query.
fn stats_apply(world: &mut World, lagging: &mut Vec<(Entity, u32)>) {
    let revision = world
        .get_resource::<WorldSources>()
        .map_or(0, WorldSources::revision);
    let (stale, curved) = write_each(world, revision);
    if stale {
        // A source's lines are a holder's inputs: it settles before they
        // change and reads them again from now (redo 8.9).
        let lagging = crate::sim::pass::settle_lagging(world, revision);
        bring_stale(world, revision);
        crate::sim::pass::mark_each(world, &lagging);
        write_each(world, revision);
    }
    if curved && read_curves(world, lagging, true) {
        write_each(world, revision);
    }
}

/// The restore hook that reads each curve base at its holder's saved
/// level, before anything reads the stats.
const CURVES_RESTORE: &str = "kit.stat_curves";

/// Reads each curve base whose holder's level is not the one it was read
/// at: the holder's [`Level`], 1 without one (redo 8.7's second plan). In a
/// step (`settle`), a sim holder settles before its inputs move and is
/// marked after, as a source's lines do. Whether any was read; `lagging`
/// is scratch.
fn read_curves(world: &mut World, lagging: &mut Vec<(Entity, u32)>, settle: bool) -> bool {
    lagging.clear();
    lagging.extend(
        world
            .query::<(Entity, &Stats, Option<&Level>)>()
            .filter_map(|(entity, stats, level)| {
                let level = level.map_or(1, Level::level);
                stats.curves_lag(level).then_some((entity, level))
            }),
    );
    for &(entity, level) in lagging.iter() {
        if settle {
            crate::sim::pass::settle(world, entity);
        }
        read_curves_of(world, entity, level);
        if settle {
            crate::sim::pass::mark(world, entity);
        }
    }
    !lagging.is_empty()
}

/// Reads each of `entity`'s curve bases not read at `level` at `level`; a
/// curve the World's data lacks keeps its base, with a warning.
fn read_curves_of(world: &mut World, entity: Entity, level: u32) {
    let count = world
        .get::<Stats>(entity)
        .and_then(|stats| stats.kept.as_deref())
        .map_or(0, |kept| kept.curves().len());
    for index in 0..count {
        let base = {
            let Some(curve) = world
                .get::<Stats>(entity)
                .and_then(|stats| stats.kept.as_deref())
                .and_then(|kept| kept.curves().get(index))
            else {
                return;
            };
            if curve.read_at == level {
                continue;
            }
            let read = match world.get_resource::<DataRegistry>() {
                Some(data) => curve.curve.resolve(data),
                None => curve.curve.as_inline(),
            };
            if read.is_none() {
                log::warn!(
                    "stats: `{}`'s curve `{}` is not in the data; its base stays",
                    curve.stat,
                    curve.curve.id().unwrap_or_default()
                );
            }
            read.map(|read| read.at(level as f32))
        };
        if let Some(stats) = world.get_mut::<Stats>(entity) {
            stats.set_curve_base(index, base, level);
        }
    }
}

/// [`CURVES_RESTORE`]: the curve bases a restore left unread, read at the
/// saved levels, so the restored World reads as the saved one. An area's
/// kept record reads them at its first step's [`STATS_APPLY`], before its
/// items take them.
fn read_restored_curves(world: &mut World) {
    read_curves(world, &mut Vec::new(), false);
}

/// Writes each well-known stat an entity has into its item, when they
/// differ; whether any entity's stats lag `revision`, and whether any has a
/// curve base.
fn write_each(world: &mut World, revision: u64) -> (bool, bool) {
    let mut stale = false;
    let mut curved = false;
    for (stats, mover, controller, steering, health, cooldown, hitbox, contact) in world
        .query_mut::<(
            &Stats,
            Option<&mut TopDownMover>,
            Option<&mut PlatformerController>,
            Option<&mut Steering>,
            Option<&mut Health>,
            Option<&mut Cooldown>,
            Option<&mut Hitbox>,
            Option<&mut ContactDamage>,
        )>()
    {
        stale |= stats.revision != revision;
        // The kept reads, each checked against the stats it keeps under
        // `debug_assertions`: a change that missed `refresh_known` fails here.
        debug_assert_eq!(
            stats.known.curved,
            stats.has_curves(),
            "stats_apply's kept curve flag differs from the curves"
        );
        if stats.known.curved {
            curved = true;
            // A restored record's stand-in reaches no item: `read_curves`
            // reads it first, and the write after it writes.
            if stats.curves_unread() {
                continue;
            }
        }
        let applied = Applied::from_known(&stats.known);
        debug_assert_eq!(
            applied.bits(),
            Applied::by_name(stats).bits(),
            "stats_apply's kept read differs from `get`'s"
        );
        if let Some(speed) = applied.move_speed {
            if let Some(mover) = mover {
                mover.set_speed(speed);
            }
            if let Some(controller) = controller {
                controller.set_run_speed(speed);
            }
            if let Some(steering) = steering {
                steering.set_max_speed(speed);
            }
        }
        if let (Some(max), Some(health)) = (applied.max_health, health) {
            health.set_max(max);
        }
        if let (Some(rate), Some(cooldown)) = (applied.cooldown_rate, cooldown) {
            cooldown.set_rate(rate);
        }
        if let Some(damage) = applied.damage {
            if let Some(hitbox) = hitbox {
                hitbox.set_damage(damage);
            }
            if let Some(contact) = contact {
                contact.set_damage(damage);
            }
        }
    }
    (stale, curved)
}

/// The four well-known stats [`write_each`] writes into a holder's items,
/// each as [`Stats::get`] reads it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Applied {
    move_speed: Option<f32>,
    max_health: Option<f32>,
    cooldown_rate: Option<f32>,
    damage: Option<f32>,
}

impl Applied {
    /// The four in one pass over the holder's stats that compares IDs, in
    /// place of four searches by name (redo 8.11, `D-342`'s KP3). A stat with one of
    /// the four IDs counts when its name is the stat's; one under another
    /// name sends the read to [`by_name`](Self::by_name). A stat's ID is its
    /// name's, since [`Stat::new`] alone builds one and neither is written
    /// after, so an ID the pass misses is a name the holder lacks. Under
    /// `debug_assertions` each read is checked against
    /// [`by_name`](Self::by_name).
    fn of(stats: &Stats) -> Self {
        let mut read = Self::default();
        for stat in &stats.stats {
            let (name, slot) = match stat.id {
                StatId::MOVE_SPEED => (Stats::MOVE_SPEED, &mut read.move_speed),
                StatId::MAX_HEALTH => (Stats::MAX_HEALTH, &mut read.max_health),
                StatId::COOLDOWN_RATE => (Stats::COOLDOWN_RATE, &mut read.cooldown_rate),
                StatId::DAMAGE => (Stats::DAMAGE, &mut read.damage),
                _ => continue,
            };
            if *stat.name != *name {
                return Self::by_name(stats);
            }
            *slot = Some(stat.value);
        }
        debug_assert_eq!(
            read.bits(),
            Self::by_name(stats).bits(),
            "stats_apply's one-pass read differs from `get`'s"
        );
        read
    }

    /// The four by [`Stats::get`], a search by name each: the pass's
    /// fallback and its check.
    fn by_name(stats: &Stats) -> Self {
        Self {
            move_speed: stats.get(Stats::MOVE_SPEED),
            max_health: stats.get(Stats::MAX_HEALTH),
            cooldown_rate: stats.get(Stats::COOLDOWN_RATE),
            damage: stats.get(Stats::DAMAGE),
        }
    }

    /// The four as `known` keeps them: [`of`](Self::of)'s read at the
    /// stats' last change, with no read of the stats themselves.
    fn from_known(known: &Known) -> Self {
        let read = |bit: usize| ((known.present & (1 << bit)) != 0).then_some(known.values[bit]);
        Self {
            move_speed: read(0),
            max_health: read(1),
            cooldown_rate: read(2),
            damage: read(3),
        }
    }

    /// The four in [`Known`]'s order.
    fn values(self) -> [Option<f32>; 4] {
        [
            self.move_speed,
            self.max_health,
            self.cooldown_rate,
            self.damage,
        ]
    }

    /// The reads' bits, so the check meets a NaN as it meets a number.
    fn bits(self) -> [Option<u32>; 4] {
        self.values().map(|value| value.map(f32::to_bits))
    }
}

impl Inspectable for Stats {
    /// A row per stat, then one for the kept lines when there are any.
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let mut rows: Vec<(&'static str, String)> = self
            .stats
            .iter()
            .map(|stat| {
                (
                    "stat",
                    format!(
                        "{} = {} (base {}, {} mods)",
                        stat.name,
                        stat.value,
                        stat.base,
                        stat.modifiers.len()
                    ),
                )
            })
            .collect();
        if let Some(kept) = self.kept.as_deref().filter(|kept| !kept.lines().is_empty()) {
            let lines: Vec<String> = kept
                .lines()
                .iter()
                .map(|entry| {
                    let kept = entry.kept();
                    match entry.per() {
                        Some(per) => {
                            format!("{} from {} per {}", kept.stat, kept.source, per.stat())
                        }
                        None => format!("{} from {}", kept.stat, kept.source),
                    }
                })
                .collect();
            rows.push(("lines", lines.join(", ")));
        }
        if let Some(kept) = self
            .kept
            .as_deref()
            .filter(|kept| !kept.curves().is_empty())
        {
            let curves: Vec<String> = kept
                .curves()
                .iter()
                .map(|curve| {
                    format!(
                        "{} from {} at {}",
                        curve.stat,
                        curve.curve.id().unwrap_or("a curve in place"),
                        curve.read_at
                    )
                })
                .collect();
            rows.push(("curves", curves.join(", ")));
        }
        rows
    }
}

#[cfg(test)]
#[path = "../tests/stats.rs"]
mod tests;
