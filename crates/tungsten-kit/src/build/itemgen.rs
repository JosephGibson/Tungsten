//! Item generation (redo 8.7's second plan, PA-19, PA-20): the plugin
//! that registers the `rarities` and `uniques` kinds and adds the system
//! that calls handlers, and the roll, from §7 of the ARPG design.

use std::collections::BTreeSet;

use tungsten_core::{DataRegistry, Entity, Plugin, Schedule, World, system};

use crate::KitRng;
use crate::build::handlers::{Dispatcher, HANDLERS, ensure_called};
use crate::build::rarities::{Rarity, register_rarities};
use crate::build::uniques::{Unique, register_uniques};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::stats::{Stats, valid_stat};
use crate::foundation::tags::{TagFilter, covers};
use crate::items::affix::{Affix, AffixKind, AffixWeight, MAX_LEVEL};
use crate::items::base::ItemBase;
use crate::items::inventory::take_uid;
use crate::items::item::{Item, RolledAffix};
use crate::lifecycle::ended::KIT_DESPAWN;
use crate::react::cues::CUES;

/// The stat a finder's rarity factor reads (§7's `rarity`, Q2).
const RARITY_STAT: &str = "rarity";

/// Item generation's plugin, in [`BuildPlugins::set`](crate::build::BuildPlugins::set):
/// it registers the `rarities` kind, whose entries an item's `rarity`
/// names, and the `uniques` kind, whose entries an item's `unique` names,
/// both of which [`roll_item`] draws from; and it adds [`HANDLERS`], which
/// calls the handlers [`add_handler`](crate::build::add_handler) registered,
/// in the react phase after [`CUES`] and before the kit's despawn.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, World};
/// use tungsten_kit::build::{ItemGenPlugin, RARITIES};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// ItemGenPlugin.build(&mut schedule, &mut world);
/// assert!(world.resource::<DataRegistry>().contains_kind(RARITIES));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct ItemGenPlugin;

impl Plugin for ItemGenPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rarities(world);
        register_uniques(world);
        ensure_called(world);
        let mut dispatcher = Dispatcher::default();
        schedule.add(
            Phase::React.stage(),
            Phase::React
                .join(system(HANDLERS, move |world: &mut World| {
                    dispatcher.run(world);
                }))
                .after_if_present(CUES)
                .before_if_present(KIT_DESPAWN),
        );
    }
}

/// What [`roll_item`] rolls: the item level (1 to 100, clamped), and
/// optionally the base, a filter its drawn base's tags pass, the rarity
/// and the finder whose `rarity` stat scales the rarities.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemRoll {
    level: u32,
    base: Option<String>,
    tags: TagFilter,
    rarity: Option<String>,
    finder: Option<Entity>,
}

impl ItemRoll {
    /// A roll at item level `level`, clamped to 1 to 100: any base, rarity
    /// drawn, no finder.
    #[must_use]
    pub fn new(level: u32) -> Self {
        Self {
            level: level.clamp(1, MAX_LEVEL),
            base: None,
            tags: TagFilter::new(),
            rarity: None,
            finder: None,
        }
    }

    /// Of base `id`, an `item_bases` ID, rather than one drawn: the filter
    /// and the base's drop level and weight then go unread.
    #[must_use]
    pub fn with_base(mut self, id: impl Into<String>) -> Self {
        self.base = Some(id.into());
        self
    }

    /// Drawing only bases whose tags pass `tags`.
    #[must_use]
    pub fn with_tags(mut self, tags: TagFilter) -> Self {
        self.tags = tags;
        self
    }

    /// Of rarity `id`, a `rarities` ID, rather than one drawn.
    #[must_use]
    pub fn with_rarity(mut self, id: impl Into<String>) -> Self {
        self.rarity = Some(id.into());
        self
    }

    /// Found by `finder`, whose `rarity` stat scales every rarity's weight
    /// but a plain one's: a game declares the stat with base 1, so a `pct`
    /// 0.5 line makes 1.5.
    #[must_use]
    pub fn with_finder(mut self, finder: Entity) -> Self {
        self.finder = Some(finder);
        self
    }

    /// The item level.
    #[must_use]
    pub fn level(&self) -> u32 {
        self.level
    }
}

/// Rolls an item (§7 of the ARPG design, redo 8.7's second plan): two
/// draws from the World's [`KitRng`] seed a stream of its own, so a roll
/// moves the World's stream by two whatever it rolls, a failed one too.
/// From that stream, in order:
///
/// 1. the base, when the roll names none: by weight among the
///    `item_bases` entries, in ID order, whose `drop_level` is at most the
///    level, whose weight is above 0 and whose tags pass the roll's filter;
/// 2. the rarity, when the roll names none: by weight among the
///    `rarities` entries, in ID order, each weight but a plain rarity's
///    times the finder's `rarity` stat (1 without one, never below 0);
///    a unique rarity draws by weight among the `uniques` entries of the
///    base, in ID order, whose `level` is at most the item level, then one
///    draw a value, and the item is that unique; with none, its rarity's
///    `fallback` rolls on;
/// 3. the affix count, by weight from the rarity's counts;
/// 4. the affixes, one at a time until the count or until none is
///    eligible, each eligible tier weighed as its affix's weight for the
///    base times its share of the affix's eligible tiers' weight, one draw
///    picking one, then one draw a value;
/// 5. a word from each of the rarity's word lists.
///
/// The item takes its uid from the [`ItemLedger`](crate::ItemLedger),
/// stamped made now when its base spoils. `None` when no base or rarity
/// can be rolled, the data lacks a named one, or the World has no data;
/// a rarity whose ID is not a rarity name (`[a-z][a-z0-9_]*`) never rolls.
pub fn roll_item(world: &mut World, roll: &ItemRoll) -> Option<Item> {
    let mut rng = world.remove_resource::<KitRng>().unwrap_or_default();
    let high = u64::from(rng.next_u32());
    let low = u64::from(rng.next_u32());
    world.insert_resource(rng);
    let seed = (high << 32) | low;
    let factor = finder_factor(world, roll.finder);
    let mut item = rolled(world.get_resource::<DataRegistry>()?, roll, seed, factor)?;
    take_uid(world, &mut item);
    Some(item)
}

/// The finder's factor on a rarity's weight: its `rarity` stat, 1 without
/// one or a finder, never below 0.
pub(crate) fn finder_factor(world: &World, finder: Option<Entity>) -> f64 {
    let factor = finder
        .and_then(|finder| world.get::<Stats>(finder))
        .and_then(|stats| stats.get(RARITY_STAT))
        .filter(|factor| factor.is_finite())
        .unwrap_or(1.0);
    f64::from(factor.max(0.0))
}

/// The item `roll` rolls from `seed`, uid 0: [`roll_item`]'s steps after
/// its seed, so a seed rolls the same item again.
pub(crate) fn rolled(data: &DataRegistry, roll: &ItemRoll, seed: u64, factor: f64) -> Option<Item> {
    let mut rng = KitRng::seeded(seed);
    let level = roll.level;
    let (base_id, base) = match &roll.base {
        Some(id) => (id.as_str(), data.get::<ItemBase>(id)?),
        None => pick(
            &mut rng,
            data.entries::<ItemBase>()
                .filter(|(_, base)| {
                    base.drop_level() <= level && roll.tags.matches_by(|tag| carries(base, tag))
                })
                .map(|(id, base)| ((id, base), f64::from(base.weight()))),
        )?,
    };
    let (mut rarity_id, mut rarity) = match &roll.rarity {
        Some(id) => (id.as_str(), data.get::<Rarity>(id)?),
        None => pick(
            &mut rng,
            rarity_weights(data, factor)
                .into_iter()
                .map(|(id, rarity, weight)| ((id, rarity), weight)),
        )?,
    };
    if !valid_stat(rarity_id) {
        return None;
    }
    // A unique rarity rolls one of the base's uniques; with none, its
    // fallback rolls on.
    if rarity.is_unique() {
        let drawn = pick(
            &mut rng,
            data.entries::<Unique>()
                .filter(|(_, unique)| unique.base() == base_id && unique.level() <= level)
                .map(|(id, unique)| ((id, unique), f64::from(unique.weight()))),
        );
        if let Some((id, unique)) = drawn {
            let values: Vec<f32> = (0..unique.values().len())
                .map(|i| unique.value_at(i, rng.unit()).unwrap_or_default())
                .collect();
            return Some(
                Item::new(base_id)
                    .with_level(level)
                    .with_rarity(rarity_id)
                    .with_seed(seed)
                    .with_unique(id, values),
            );
        }
        rarity_id = rarity.fallback()?;
        rarity = data.get::<Rarity>(rarity_id)?;
    }
    if !valid_stat(rarity_id) || rarity.is_unique() {
        return None;
    }
    let mut item = Item::new(base_id)
        .with_level(level)
        .with_rarity(rarity_id)
        .with_seed(seed);
    let count = pick(
        &mut rng,
        rarity
            .counts()
            .iter()
            .map(|&(count, weight)| (count, f64::from(weight))),
    )
    .unwrap_or(0);
    let affixes = roll_affixes(
        &mut rng,
        data,
        &|tag: &str| carries(base, tag),
        base.weapon().is_some(),
        level,
        Taken::new(rarity),
        count,
    );
    for affix in affixes {
        item = item.with_affix(affix);
    }
    if !rarity.names().is_empty() {
        let words: Vec<&str> = rarity
            .names()
            .iter()
            .map(|list| list[rng.index(list.len())].as_str())
            .collect();
        item = item.with_name(words);
    }
    Some(item)
}

/// Each rarity a roll may draw, in ID order, with its weight times the
/// finder's `factor` unless it is plain.
pub(crate) fn rarity_weights(data: &DataRegistry, factor: f64) -> Vec<(&str, &Rarity, f64)> {
    data.entries::<Rarity>()
        .filter(|(id, _)| valid_stat(id))
        .map(|(id, rarity)| {
            let weight = f64::from(rarity.weight());
            let weight = if rarity.is_plain() {
                weight
            } else {
                weight * factor
            };
            (id, rarity, weight)
        })
        .collect()
}

/// Rolls up to `count` affixes from `rng`, one at a time until none is
/// eligible (§2.4's steps 5 and 6): one draw picks an entry of the pool,
/// then one draw each of its tier's ranges a value. `carries` says which
/// tags the roll's base carries, `local` whether a `local` line may roll,
/// and `taken` each kind's room and the groups used: an item's roll and a
/// monster's (§2.8) draw alike.
pub(crate) fn roll_affixes(
    rng: &mut KitRng,
    data: &DataRegistry,
    carries: &dyn Fn(&str) -> bool,
    local: bool,
    level: u32,
    mut taken: Taken,
    count: u32,
) -> Vec<RolledAffix> {
    let mut affixes = Vec::new();
    for _ in 0..count {
        let Some(entry) = pick(
            rng,
            pool_by(data, carries, local, level, &taken)
                .into_iter()
                .map(|entry| (entry, entry.weight)),
        ) else {
            break;
        };
        let tier = &entry.affix.tiers()[entry.tier];
        let values: Vec<f32> = (0..tier.values().len())
            .map(|i| tier.value_at(i, rng.unit()).unwrap_or_default())
            .collect();
        let number = u32::try_from(entry.tier + 1).expect("at most 16 tiers");
        affixes.push(RolledAffix::new(entry.id, number, values));
        taken.take(entry.affix);
    }
    affixes
}

/// What a roll's affixes have taken: each kind's room left and the groups
/// used.
#[derive(Debug, Clone)]
pub(crate) struct Taken {
    prefixes: u32,
    suffixes: u32,
    groups: BTreeSet<String>,
}

impl Taken {
    /// Nothing taken under `rarity`'s caps.
    pub(crate) fn new(rarity: &Rarity) -> Self {
        Self {
            prefixes: rarity.prefixes(),
            suffixes: rarity.suffixes(),
            groups: BTreeSet::new(),
        }
    }

    /// Nothing taken and no kind capped: a monster's roll, whose count is
    /// its capacity (Q8).
    pub(crate) fn unbounded() -> Self {
        Self {
            prefixes: u32::MAX,
            suffixes: u32::MAX,
            groups: BTreeSet::new(),
        }
    }

    /// Whether `affix`'s kind has room and its group is unused.
    fn admits(&self, affix: &Affix) -> bool {
        let room = match affix.kind() {
            AffixKind::Prefix => self.prefixes,
            AffixKind::Suffix => self.suffixes,
        };
        room > 0 && !self.groups.contains(affix.group())
    }

    /// `affix` taken: its kind's room down one, its group used.
    pub(crate) fn take(&mut self, affix: &Affix) {
        let room = match affix.kind() {
            AffixKind::Prefix => &mut self.prefixes,
            AffixKind::Suffix => &mut self.suffixes,
        };
        *room = room.saturating_sub(1);
        self.groups.insert(affix.group().to_owned());
    }
}

/// One eligible tier of the pool: its affix, the tier's index (0 the
/// first) and its weight.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PoolEntry<'a> {
    pub(crate) id: &'a str,
    pub(crate) affix: &'a Affix,
    pub(crate) tier: usize,
    pub(crate) weight: f64,
}

/// The pool an item's roll draws its next affix from: [`pool_by`] with
/// the base's tags, a `local` line eligible when the base has a block.
#[cfg(test)]
pub(crate) fn pool<'a>(
    data: &'a DataRegistry,
    base: &ItemBase,
    level: u32,
    taken: &Taken,
) -> Vec<PoolEntry<'a>> {
    pool_by(
        data,
        &|tag: &str| carries(base, tag),
        base.weapon().is_some(),
        level,
        taken,
    )
}

/// The pool a roll draws its next affix from (§2.4's step 5): each tier at
/// or below `level` of each eligible affix, by affix ID then tier, weighing
/// its affix's weight times its share of those tiers' weight. An affix is
/// eligible when its kind has room, its group is unused, its weight is
/// above 0 (its first `weights` entry whose tag `carries` holds), a tier is
/// at or below the level, and it has no `local` line or `local` allows one.
pub(crate) fn pool_by<'a>(
    data: &'a DataRegistry,
    carries: &dyn Fn(&str) -> bool,
    local: bool,
    level: u32,
    taken: &Taken,
) -> Vec<PoolEntry<'a>> {
    let mut entries = Vec::new();
    for (id, affix) in data.entries::<Affix>() {
        let weight = f64::from(affix_weight(affix, carries));
        if !(weight > 0.0 && taken.admits(affix)) || (affix.has_local() && !local) {
            continue;
        }
        let tiers = affix
            .tiers()
            .iter()
            .take_while(|tier| tier.level() <= level);
        let total: f64 = tiers.clone().map(|tier| f64::from(tier.weight())).sum();
        if total <= 0.0 {
            continue;
        }
        entries.extend(tiers.enumerate().map(|(tier, at)| PoolEntry {
            id,
            affix,
            tier,
            weight: weight * f64::from(at.weight()) / total,
        }));
    }
    entries
}

/// `affix`'s weight for what `carries` holds: its first `weights` entry
/// whose tag it carries, else 0.
fn affix_weight(affix: &Affix, carries: &dyn Fn(&str) -> bool) -> f32 {
    affix
        .weights()
        .iter()
        .find(|weight| carries(weight.tag()))
        .map_or(0.0, AffixWeight::weight)
}

/// Whether `base` carries `tag`, exactly or as a dotted ancestor of one of
/// its tags.
fn carries(base: &ItemBase, tag: &str) -> bool {
    base.tags().any(|name| covers(name, tag))
}

/// One draw picks an entry by weight, in order, as a loot table draws:
/// `None`, and no draw, when no weight is above 0.
pub(crate) fn pick<T>(rng: &mut KitRng, entries: impl IntoIterator<Item = (T, f64)>) -> Option<T> {
    let entries: Vec<(T, f64)> = entries
        .into_iter()
        .filter(|(_, weight)| *weight > 0.0 && weight.is_finite())
        .collect();
    let total: f64 = entries.iter().map(|(_, weight)| weight).sum();
    if entries.is_empty() || !total.is_finite() {
        return None;
    }
    let mut left = f64::from(rng.unit()) * total;
    let last = entries.len() - 1;
    for (i, (entry, weight)) in entries.into_iter().enumerate() {
        if left < weight || i == last {
            return Some(entry);
        }
        left -= weight;
    }
    None
}

#[cfg(test)]
#[path = "../tests/build_itemgen.rs"]
mod tests;
