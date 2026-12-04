//! Monster rarities (redo 8.7's second plan, PA-21's second half): the
//! `monster_rarities` kind, an entry per monster rarity from §3.4 and §7 of
//! the ARPG design, and the saved `monster_rarity` component, which rolls
//! its rarity and affixes from the items' `affixes` kind at its holder's
//! first step and puts them on its holder as a worn item is put on.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use tungsten_core::save::on_restore;
use tungsten_core::{
    DataRef, DataRegistry, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext,
    World, system,
};

use crate::KitRng;
use crate::build::itemgen::{Taken, pick, roll_affixes};
use crate::build::rarities::MAX_AFFIXES;
use crate::damage::effects::{
    Effect, EffectRequest, apply_apart_quietly, end_effect_serial_quietly,
};
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, describe, describe_kind,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::stats::{STATS_APPLY, valid_stat};
use crate::foundation::tags::{Tags, check_declared, valid_tag};
use crate::foundation::trace::{TraceKind, trace};
use crate::intent::ability::Abilities;
use crate::items::affix::{Affix, MAX_LEVEL};
use crate::items::base::{BuiltKind, BuiltLine, ItemLine, MAX_LINES};
use crate::items::item::RolledAffix;
use crate::react::level::Level;

/// The data kind of monster rarities, and its manifest section.
pub const MONSTER_RARITIES: &str = "monster_rarities";

/// The scene component and its saved name.
pub const MONSTER_RARITY: &str = "monster_rarity";

/// The system that rolls each new holder's rarity and puts it on, in the
/// tick phase before [`STATS_APPLY`].
pub const MONSTER_RARITY_APPLY: &str = "monster_rarity_apply";

/// The shape of a `monster_rarities` entry.
const MONSTER_RARITY_ENTRY: &str = "monster_rarity_entry";

/// The restore hook's name.
const RESTORE_HOOK: &str = "kit.monster_rarities";

/// The most tags a monster rarity grants.
const MAX_GRANT: usize = 8;

/// Why a rarity's skill lines missed their holder.
const NO_ABILITIES: &str = "the holder has no Abilities for its rarity's skill lines";

/// The source a rarity's skill lines sit under on its holder's skills.
fn source(rarity: &str) -> String {
    format!("rarity:{rarity}")
}

/// A monster rarity: a `monster_rarities` entry, one a file, its ID the
/// name a `monster_rarity` holds. Its weight among the rarities a roll
/// draws, which nothing scales; its affix counts, each `[count, weight]`,
/// a count being its capacity, prefixes and suffixes alike (Q8); its lines,
/// a worn item's global lines that read no rolled value; and the tags it
/// grants. An entry whose ID is not a rarity name (`[a-z][a-z0-9_]*`) never
/// rolls, as an item rarity's.
///
/// Data form, §2.8's:
///
/// ```json
/// { "weight": 8, "counts": [[2, 1]], "lines": [{ "stat": "max_health", "modifier": { "mul": 2.5 } }],
///   "grant": ["rarity.rare"] }
/// ```
///
/// # Examples
///
/// ```
/// use tungsten_kit::build::MonsterRarityEntry;
///
/// let rare: MonsterRarityEntry = serde_json::from_str(
///     r#"{ "weight": 8, "counts": [[2, 1]], "grant": ["rarity.rare"] }"#,
/// )
/// .unwrap();
/// assert_eq!((rare.weight(), rare.counts()), (8.0, &[(2, 1.0)][..]));
/// let normal: MonsterRarityEntry = serde_json::from_str(r#"{ "weight": 80 }"#).unwrap();
/// assert_eq!(normal.counts(), [(0, 1.0)]);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "EntryFields", into = "EntryFields")]
pub struct MonsterRarityEntry {
    weight: f32,
    counts: Vec<(u32, f32)>,
    lines: Vec<ItemLine>,
    grant: Vec<String>,
}

/// A monster rarity as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryFields {
    #[serde(deserialize_with = "crate::foundation::non_negative")]
    weight: f32,
    #[serde(default = "no_affixes")]
    counts: Vec<(u32, f32)>,
    #[serde(default)]
    lines: Vec<ItemLine>,
    #[serde(default)]
    grant: Vec<String>,
}

/// The counts of a rarity that rolls no affixes.
fn no_affixes() -> Vec<(u32, f32)> {
    vec![(0, 1.0)]
}

impl TryFrom<EntryFields> for MonsterRarityEntry {
    type Error = String;

    fn try_from(fields: EntryFields) -> Result<Self, Self::Error> {
        if fields.counts.is_empty() || fields.counts.len() > MAX_AFFIXES as usize + 1 {
            return Err(format!("counts: 1 to {} pairs", MAX_AFFIXES + 1));
        }
        for (i, &(count, weight)) in fields.counts.iter().enumerate() {
            if count > MAX_AFFIXES {
                return Err(format!(
                    "counts.{i}: a count of 0 to {MAX_AFFIXES} (got {count})"
                ));
            }
            if !(weight.is_finite() && weight > 0.0) {
                return Err(format!("counts.{i}: a weight above 0 (got {weight})"));
            }
        }
        if fields.lines.len() > MAX_LINES {
            return Err(format!("lines: at most {MAX_LINES}"));
        }
        for (i, line) in fields.lines.iter().enumerate() {
            if line.is_local() {
                return Err(format!(
                    "lines.{i}: a monster has no weapon block for a `local` line to fold into"
                ));
            }
            if let Some(value) = line.rolled_values().next() {
                return Err(format!(
                    "lines.{i}: reads rolled value {value}; a monster rarity rolls none"
                ));
            }
        }
        if fields.grant.len() > MAX_GRANT {
            return Err(format!("grant: at most {MAX_GRANT} tags"));
        }
        if let Some((i, tag)) = fields
            .grant
            .iter()
            .enumerate()
            .find(|(_, tag)| !valid_tag(tag))
        {
            return Err(format!(
                "grant.{i}: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            ));
        }
        Ok(Self {
            weight: fields.weight,
            counts: fields.counts,
            lines: fields.lines,
            grant: fields.grant,
        })
    }
}

impl From<MonsterRarityEntry> for EntryFields {
    fn from(entry: MonsterRarityEntry) -> Self {
        Self {
            weight: entry.weight,
            counts: entry.counts,
            lines: entry.lines,
            grant: entry.grant,
        }
    }
}

impl MonsterRarityEntry {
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

    /// The tags it grants its holder.
    pub fn grant(&self) -> impl Iterator<Item = &str> {
        self.grant.iter().map(String::as_str)
    }
}

/// The `monster_rarities` kind's check: each line's names and each granted
/// tag declared.
fn check_entry(entry: &MonsterRarityEntry, world: &World) -> Result<(), MissingAsset> {
    for (i, line) in entry.lines.iter().enumerate() {
        line.check_in(world, &format!("lines.{i}"))?;
    }
    for (i, tag) in entry.grant.iter().enumerate() {
        check_declared(world, &format!("grant.{i}"), tag)?;
    }
    Ok(())
}

/// A monster's rarity (redo 8.7's second plan, §2.8): its
/// `monster_rarities` ID, its roll's seed and its rolled affixes, the
/// effect its lines ride, and whether it is on its holder.
///
/// Scene name `monster_rarity`:
///
/// - `{}` rolls a rarity by weight and then its affixes at its holder's
///   first step;
/// - `{ "rarity": "rare" }` rolls its affixes alone;
/// - a form with a `seed` is whole and rolls nothing:
///   `{ "rarity": "rare", "seed": "0x2a", "affixes": [{ "id": "frenzied", "tier": 1, "values": [30] }] }`.
///
/// A roll, in the tick phase before [`STATS_APPLY`] in entity order, takes
/// two draws from the World's [`KitRng`] for its seed, as an item's does,
/// and from that seed's stream the rarity, its count, and each affix from
/// the `affixes` kind's pool, the holder's [`Tags`] then standing for a
/// base's tags and its [`Level`]'s level then (1 without one) for the item
/// level: a fixed level's, or a climbing level's before its first climb,
/// which the react phase makes; a kind takes any number, a group one, and
/// an affix with a `local` line none. It then goes on as a worn item does: one infinite effect apart
/// with the rarity's lines, its affixes' stat and resistance lines and the
/// rarity's grant, and their skill lines on the holder's [`Abilities`]
/// under `rarity:<rarity>`. It saves whole with the effect's serial, so a
/// restore rolls nothing again and puts it on from the data of the day.
///
/// # Examples
///
/// ```
/// use tungsten_kit::RolledAffix;
/// use tungsten_kit::build::MonsterRarity;
///
/// assert!(!MonsterRarity::new().is_rolled());
/// let rare = MonsterRarity::of("rare")
///     .with_seed(42)
///     .with_affix(RolledAffix::new("frenzied", 1, [30.0]));
/// assert!(rare.is_rolled());
/// let data = serde_json::to_value(&rare).unwrap();
/// assert_eq!(data["seed"], serde_json::json!("0x2a"));
/// assert_eq!(serde_json::from_value::<MonsterRarity>(data).unwrap(), rare);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(try_from = "SavedFields", into = "SavedFields")]
pub struct MonsterRarity {
    rarity: Option<String>,
    seed: Option<u64>,
    affixes: Vec<RolledAffix>,
    /// The serial of the effect its lines and grant ride: saved, so a
    /// restore ends the instance the save holds before it puts them on
    /// again.
    status: Option<u64>,
    /// Whether it is on its holder; unsaved, so a spawn's and a load's
    /// first step put it on.
    applied: bool,
}

impl PartialEq for MonsterRarity {
    /// Its rarity, seed, affixes and effect, not whether it is on yet.
    fn eq(&self, other: &Self) -> bool {
        (&self.rarity, self.seed, &self.affixes, self.status)
            == (&other.rarity, other.seed, &other.affixes, other.status)
    }
}

/// The component as a scene writes it, checked at the parse.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "DefFields", into = "DefFields")]
struct MonsterRarityDef(MonsterRarity);

/// The scene's fields: a save's, without the effect's serial.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DefFields {
    #[serde(default)]
    rarity: Option<String>,
    #[serde(default)]
    seed: Option<String>,
    #[serde(default)]
    affixes: Vec<RolledAffix>,
}

/// The component as a save writes it: the scene's form and the effect's
/// serial.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rarity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seed: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    affixes: Vec<RolledAffix>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    status: Option<u64>,
}

/// `0x`-led hex digits as a `u64`, as an item's seed reads.
fn parse_seed(text: &str) -> Option<u64> {
    let digits = text.strip_prefix("0x")?;
    if digits.is_empty() || digits.len() > 16 {
        return None;
    }
    u64::from_str_radix(digits, 16).ok()
}

/// The parse's rules of a form: the rarity a rarity name, the seed a hex
/// `u64`, and affixes, at most 12, only in a whole form with a rarity.
fn checked(
    rarity: Option<String>,
    seed: Option<String>,
    affixes: Vec<RolledAffix>,
) -> Result<MonsterRarity, String> {
    if let Some(rarity) = &rarity
        && !valid_stat(rarity)
    {
        return Err(format!(
            "rarity: `{rarity}` is not a rarity name (`[a-z][a-z0-9_]*`)"
        ));
    }
    let seed =
        match seed {
            Some(text) => Some(parse_seed(&text).ok_or_else(|| {
                format!("seed: `{text}` is not a hex u64 (`0x` and 1 to 16 digits)")
            })?),
            None => None,
        };
    if !affixes.is_empty() {
        if seed.is_none() {
            return Err("affixes: a form with affixes is whole, with its `seed`".into());
        }
        if rarity.is_none() {
            return Err("affixes: a form with affixes names its `rarity`".into());
        }
        if affixes.len() > MAX_AFFIXES as usize {
            return Err(format!("affixes: at most {MAX_AFFIXES}"));
        }
    }
    Ok(MonsterRarity {
        rarity,
        seed,
        affixes,
        status: None,
        applied: false,
    })
}

impl TryFrom<DefFields> for MonsterRarityDef {
    type Error = String;

    fn try_from(fields: DefFields) -> Result<Self, Self::Error> {
        checked(fields.rarity, fields.seed, fields.affixes).map(Self)
    }
}

impl From<MonsterRarityDef> for DefFields {
    fn from(def: MonsterRarityDef) -> Self {
        let rarity = def.0;
        Self {
            rarity: rarity.rarity,
            seed: rarity.seed.map(|seed| format!("{seed:#x}")),
            affixes: rarity.affixes,
        }
    }
}

impl TryFrom<SavedFields> for MonsterRarity {
    type Error = String;

    fn try_from(fields: SavedFields) -> Result<Self, Self::Error> {
        let mut rarity = checked(fields.rarity, fields.seed, fields.affixes)?;
        rarity.status = fields.status;
        Ok(rarity)
    }
}

impl From<MonsterRarity> for SavedFields {
    fn from(rarity: MonsterRarity) -> Self {
        Self {
            rarity: rarity.rarity,
            seed: rarity.seed.map(|seed| format!("{seed:#x}")),
            affixes: rarity.affixes,
            status: rarity.status,
        }
    }
}

impl MonsterRarity {
    /// `{}`: a rarity and its affixes roll at the holder's first step.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `{ "rarity": rarity }`: its affixes roll at the holder's first
    /// step.
    ///
    /// # Panics
    ///
    /// When `rarity` is not a rarity name (`[a-z][a-z0-9_]*`).
    #[must_use]
    #[track_caller]
    pub fn of(rarity: &str) -> Self {
        checked(Some(rarity.to_owned()), None, Vec::new())
            .unwrap_or_else(|e| panic!("MonsterRarity::of: {e}"))
    }

    /// Whole, its roll's seed `seed`: nothing rolls.
    #[must_use]
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }

    /// With `affix` among its affixes.
    ///
    /// # Panics
    ///
    /// When it has no rarity or no seed, or holds 12 affixes.
    #[must_use]
    #[track_caller]
    pub fn with_affix(mut self, affix: RolledAffix) -> Self {
        assert!(
            self.rarity.is_some() && self.seed.is_some(),
            "MonsterRarity::with_affix: a form with affixes is whole, with its rarity and seed"
        );
        assert!(
            self.affixes.len() < MAX_AFFIXES as usize,
            "MonsterRarity::with_affix: at most {MAX_AFFIXES} affixes"
        );
        self.affixes.push(affix);
        self
    }

    /// Its `monster_rarities` ID; none before a roll that draws one, or
    /// after one that found none.
    #[must_use]
    pub fn rarity(&self) -> Option<&str> {
        self.rarity.as_deref()
    }

    /// Its roll's seed, once whole.
    #[must_use]
    pub fn seed(&self) -> Option<u64> {
        self.seed
    }

    /// Its rolled affixes.
    #[must_use]
    pub fn affixes(&self) -> &[RolledAffix] {
        &self.affixes
    }

    /// Whether it is whole: rolled, or written with its seed.
    #[must_use]
    pub fn is_rolled(&self) -> bool {
        self.seed.is_some()
    }

    /// The serial of the effect its lines and grant ride, while on.
    #[must_use]
    pub fn status(&self) -> Option<u64> {
        self.status
    }
}

impl Inspectable for MonsterRarity {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let rarity = match (&self.rarity, self.seed) {
            (Some(rarity), Some(_)) => rarity.clone(),
            (None, Some(_)) => "none".to_owned(),
            (Some(rarity), None) => format!("{rarity}, its affixes roll at its first step"),
            (None, None) => "rolls at its first step".to_owned(),
        };
        let mut rows = vec![("rarity", rarity)];
        if !self.affixes.is_empty() {
            let affixes: Vec<String> = self
                .affixes
                .iter()
                .map(|affix| format!("{} t{} {:?}", affix.id(), affix.tier(), affix.values()))
                .collect();
            rows.push(("affixes", affixes.join(", ")));
        }
        if let Some(seed) = self.seed {
            rows.push(("seed", format!("{seed:#x}")));
        }
        rows
    }
}

/// The load's check of a scene's `monster_rarity`: its rarity known, and
/// each affix known, its tier there, one value a range of the tier, each
/// inside its range on the tier's step, no group twice and no `local`
/// line.
fn check_def(def: &MonsterRarityDef, world: &World) -> Result<(), MissingAsset> {
    let def = &def.0;
    if let Some(rarity) = &def.rarity {
        DataRef::<MonsterRarityEntry>::by_id(rarity.clone()).check(world, "rarity")?;
    }
    let Some(data) = world.get_resource::<DataRegistry>() else {
        return Ok(());
    };
    let mut groups = BTreeSet::new();
    for (i, rolled) in def.affixes.iter().enumerate() {
        let at = format!("affixes.{i}");
        let Some(affix) = data.get::<Affix>(rolled.id()) else {
            return Err(MissingAsset::new(format!("{at}.id"), "affix", rolled.id()));
        };
        let tier = usize::try_from(rolled.tier())
            .ok()
            .and_then(|tier| tier.checked_sub(1))
            .and_then(|i| affix.tiers().get(i));
        let Some(tier) = tier else {
            return Err(MissingAsset::new(
                format!("{at}.tier"),
                "affix tier",
                rolled.tier().to_string(),
            ));
        };
        if rolled.values().len() != tier.values().len() {
            return Err(MissingAsset::new(
                format!("{at}.values"),
                "one value a range of the tier",
                rolled.values().len().to_string(),
            ));
        }
        for (j, value) in rolled.values().iter().enumerate() {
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
                "affix of a group the monster has not",
                rolled.id(),
            ));
        }
        if affix.has_local() {
            return Err(MissingAsset::new(
                format!("{at}.id"),
                "affix with no `local` line, which a monster has no block to fold into",
                rolled.id(),
            ));
        }
    }
    Ok(())
}

/// What a roll from `seed` draws (§2.8): when `rarity` is none, one by
/// weight among the `monster_rarities` entries in ID order, unscaled; then
/// its count by weight, and each affix from the `affixes` kind's pool at
/// item level `level`, `carries` standing for a base's tags, no kind
/// capped and no `local` line eligible. A rarity the data lacks rolls no
/// affix; none drawn, no rarity.
pub(crate) fn rolled(
    data: &DataRegistry,
    rarity: Option<&str>,
    carries: &dyn Fn(&str) -> bool,
    level: u32,
    seed: u64,
) -> (Option<String>, Vec<RolledAffix>) {
    let mut rng = KitRng::seeded(seed);
    let drawn = match rarity {
        Some(id) => Some((id, data.get::<MonsterRarityEntry>(id))),
        None => pick(
            &mut rng,
            data.entries::<MonsterRarityEntry>()
                .filter(|(id, _)| valid_stat(id))
                .map(|(id, entry)| ((id, Some(entry)), f64::from(entry.weight))),
        ),
    };
    let Some((id, entry)) = drawn else {
        return (None, Vec::new());
    };
    let Some(entry) = entry else {
        return (Some(id.to_owned()), Vec::new());
    };
    let count = pick(
        &mut rng,
        entry
            .counts
            .iter()
            .map(|&(count, weight)| (count, f64::from(weight))),
    )
    .unwrap_or(0);
    let level = level.clamp(1, MAX_LEVEL);
    let affixes = roll_affixes(
        &mut rng,
        data,
        carries,
        false,
        level,
        Taken::unbounded(),
        count,
    );
    (Some(id.to_owned()), affixes)
}

/// Rolls `entity`'s rarity: two draws from the World's [`KitRng`] seed its
/// stream, whatever it rolls, then [`rolled`] with its tags and level.
fn roll(world: &mut World, entity: Entity) {
    let mut rng = world.remove_resource::<KitRng>().unwrap_or_default();
    let high = u64::from(rng.next_u32());
    let low = u64::from(rng.next_u32());
    world.insert_resource(rng);
    let seed = (high << 32) | low;
    let level = world.get::<Level>(entity).map_or(1, Level::level);
    let given = world
        .get::<MonsterRarity>(entity)
        .and_then(|held| held.rarity.clone());
    let (rarity, affixes) = match world.get_resource::<DataRegistry>() {
        Some(data) => {
            let tags = world.get::<Tags>(entity);
            let carries = |tag: &str| tags.is_some_and(|tags| tags.has(tag));
            rolled(data, given.as_deref(), &carries, level, seed)
        }
        None => (given, Vec::new()),
    };
    if let Some(held) = world.get_mut::<MonsterRarity>(entity) {
        held.rarity = rarity;
        held.seed = Some(seed);
        held.affixes = affixes;
    }
}

/// The tags and lines `rarity` at `affixes` gives from the data of the
/// day; what the data lacks or the values cannot fill is left out, warned.
fn built(world: &World, rarity: &str, affixes: &[RolledAffix]) -> (Vec<String>, Vec<BuiltLine>) {
    let Some(entry) = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<MonsterRarityEntry>(rarity))
    else {
        log::warn!("monster rarity `{rarity}`: gone from the data; it applies nothing");
        return (Vec::new(), Vec::new());
    };
    let data = world.resource::<DataRegistry>();
    let mut lines: Vec<BuiltLine> = Vec::new();
    for (i, line) in entry.lines.iter().enumerate() {
        match line.build(&[]) {
            Some(built) => lines.push(built),
            None => log::warn!("monster rarity `{rarity}`: lines.{i} does not stand; left out"),
        }
    }
    for rolled in affixes {
        let id = rolled.id();
        let Some(affix) = data.get::<Affix>(id) else {
            log::warn!("affix `{id}`: gone from the data; its lines are left off its monster");
            continue;
        };
        let tier = usize::try_from(rolled.tier()).unwrap_or(usize::MAX);
        if tier == 0 || tier > affix.tiers().len() {
            log::warn!(
                "affix `{id}`: tier {} is gone from the data; its lines are left off its monster",
                rolled.tier()
            );
            continue;
        }
        for (j, line) in affix.lines().iter().enumerate() {
            if line.is_local() {
                log::warn!(
                    "affix `{id}`: lines.{j} is local, which a monster cannot fold; left out"
                );
                continue;
            }
            match line.build(rolled.values()) {
                Some(built) => lines.push(built),
                None => {
                    log::warn!(
                        "affix `{id}`: lines.{j}: its saved values do not fill it; left out"
                    );
                }
            }
        }
    }
    (entry.grant.clone(), lines)
}

/// Puts `entity`'s rarity on it from the data of the day, its effect
/// quietly: the effect its save or its last putting-on made ended and its
/// skill lines off, then one infinite effect apart with its stat and
/// resistance lines and its grant, when it has any, and its skill lines on
/// its [`Abilities`] under `rarity:<rarity>`; a holder without them is
/// traced, but at a restore (`quiet`).
fn put_on(world: &mut World, entity: Entity, quiet: bool) {
    let Some(held) = world.get::<MonsterRarity>(entity) else {
        return;
    };
    let (rarity, affixes, status) = (held.rarity.clone(), held.affixes.clone(), held.status);
    if let Some(serial) = status {
        end_effect_serial_quietly(world, entity, serial);
    }
    let mut serial = None;
    if let Some(rarity) = &rarity {
        let source = source(rarity);
        if let Some(abilities) = world.get_mut::<Abilities>(entity) {
            abilities.remove_lines(&source);
        }
        let (grant, lines) = built(world, rarity, &affixes);
        let mut any = !grant.is_empty();
        let mut effect = Effect::new().with_grant(grant);
        let mut skill = Vec::new();
        for line in lines {
            match line.kind {
                BuiltKind::Stat { stat, line } => {
                    effect = effect.with_line(&stat, line);
                    any = true;
                }
                BuiltKind::Skill(line) => skill.push(line),
                BuiltKind::Resist { tag, line, floor } => {
                    if let Some(line) = line {
                        effect = effect.with_resist_line(&tag, line);
                        any = true;
                    }
                    if let Some(floor) = floor {
                        effect = effect.with_resist_floor(&tag, floor);
                        any = true;
                    }
                }
            }
        }
        if any {
            let request = EffectRequest::new(entity, DataRef::inline(effect));
            serial = apply_apart_quietly(world, &request);
        }
        if !skill.is_empty() {
            match world.get_mut::<Abilities>(entity) {
                Some(abilities) => abilities.add_lines(&source, skill),
                None if !quiet => trace(world, entity, || TraceKind::Skipped {
                    event: "monster_rarity",
                    action: "skill_lines",
                    why: NO_ABILITIES,
                }),
                None => {}
            }
        }
    }
    if let Some(held) = world.get_mut::<MonsterRarity>(entity) {
        held.status = serial;
        held.applied = true;
    }
}

/// [`MONSTER_RARITY_APPLY`]: each holder not yet on, a spawn's or an
/// entered area's, in entity order, rolls when it is not whole and is put
/// on, so its stats read it in the step it rolls; idle in a World with no
/// holder.
fn monster_rarity_apply(world: &mut World) {
    if !world.has_any::<MonsterRarity>() {
        return;
    }
    let mut pending: Vec<Entity> = world
        .query::<(Entity, &MonsterRarity)>()
        .filter(|(_, held)| !held.applied)
        .map(|(entity, _)| entity)
        .collect();
    pending.sort_by_key(|entity| entity.id());
    for entity in pending {
        let rolled = world
            .get::<MonsterRarity>(entity)
            .is_some_and(MonsterRarity::is_rolled);
        if !rolled {
            roll(world, entity);
        }
        put_on(world, entity, false);
    }
}

/// The restore hook: each whole rarity is put on again from the data of
/// the day, quietly, ending the effect the save holds; a holder saved
/// before its first step rolls at its next.
fn rebuild_rarities(world: &mut World) {
    if !world.has_any::<MonsterRarity>() {
        return;
    }
    let mut holders: Vec<Entity> = world
        .query::<(Entity, &MonsterRarity)>()
        .filter(|(_, held)| held.is_rolled())
        .map(|(entity, _)| entity)
        .collect();
    holders.sort_by_key(|entity| entity.id());
    for entity in holders {
        put_on(world, entity, true);
    }
}

/// Monster rarities' plugin, in [`BuildPlugins::set`](crate::build::BuildPlugins::set):
/// it registers the `monster_rarities` kind with its check, the
/// `monster_rarity` component (saved, with inspector rows), the restore
/// hook that puts each whole one on again, and [`MONSTER_RARITY_APPLY`] in
/// the tick phase before [`STATS_APPLY`], idle in a World without a
/// holder.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, World};
/// use tungsten_kit::build::{MONSTER_RARITIES, MonsterRarityPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// MonsterRarityPlugin.build(&mut schedule, &mut world);
/// assert!(world.resource::<DataRegistry>().contains_kind(MONSTER_RARITIES));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct MonsterRarityPlugin;

impl Plugin for MonsterRarityPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_data_kind_with_assets(MONSTER_RARITIES, check_entry);
        register_rows::<MonsterRarity>(world, "MonsterRarity");
        world.register_saved::<MonsterRarity>(MONSTER_RARITY);
        world.register_component_with_assets(
            MONSTER_RARITY,
            check_def,
            |def: MonsterRarityDef, _: &SpawnContext<'_>| (def.0,),
        );
        on_restore(world, RESTORE_HOOK, rebuild_rarities);
        describe_monster_rarities(world);
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(MONSTER_RARITY_APPLY, monster_rarity_apply))
                .before_if_present(STATS_APPLY),
        );
    }
}

/// The descriptions of `monster_rarity`, the `monster_rarities` kind and
/// its entry's shape.
fn describe_monster_rarities(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            MONSTER_RARITY,
            "A monster's rarity and its affixes, rolled at its first step from the `monster_rarities` and `affixes` kinds by its tags and level, and on it as a worn item is: its lines and grant in one effect, its skill lines under `rarity:<rarity>`.",
        )
        .field(
            FieldDescription::new(
                "rarity",
                FieldType::Text,
                "a `monster_rarities` ID; null rolls one by weight at its first step; the load checks it",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "seed",
                FieldType::Text,
                "its roll's seed, a hex u64; with it the form is whole and nothing rolls, else its affixes roll at its first step",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "affixes",
                FieldType::List(Box::new(FieldType::Shape("rolled_affix"))),
                "a whole form's, at most 12, no group twice and none with a `local` line; the load checks each against its affix",
            )
            .default("[]"),
        )
        .genre(RPG)
        .genre(ARPG)
        // Whole, so sixteen spawns of a probe save one record (a roll
        // draws each its own seed).
        .sample(r#"{ "rarity": "rare", "seed": "0x2a" }"#)
        .roundtrip(round_trip::<MonsterRarityDef>),
    );
    describe_kind(
        world,
        MONSTER_RARITIES,
        "A `monster_rarity_entry`: a monster rarity's weight at a roll, its affix counts, its lines and its grant.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            MONSTER_RARITY_ENTRY,
            "A `monster_rarities` entry, its ID the name a `monster_rarity` holds: its weight, affix counts, lines and grant.",
        )
        .field(FieldDescription::new(
            "weight",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            "its weight among the rarities a roll draws, which nothing scales",
        ))
        .field(
            FieldDescription::new(
                "counts",
                FieldType::List(Box::new(FieldType::Object("[count, weight]"))),
                "1 to 13 pairs: a count of 0 to 12, prefixes and suffixes alike, and a weight above 0",
            )
            .default("[[0, 1]]"),
        )
        .field(
            FieldDescription::new(
                "lines",
                FieldType::List(Box::new(FieldType::Shape("item_line"))),
                "at most 8 global lines reading no rolled value, none `local`, on the monster as a worn item's; the load checks their names",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "grant",
                FieldType::List(Box::new(FieldType::Text)),
                "at most 8 tags the monster carries while it holds the rarity; the load checks each is declared",
            )
            .default("[]"),
        )
        .sample(r#"{ "weight": 8, "counts": [[2, 1]], "grant": ["rarity.rare"] }"#)
        .roundtrip(round_trip::<MonsterRarityEntry>),
    );
}

#[cfg(test)]
#[path = "../tests/build_monsters.rs"]
mod tests;
