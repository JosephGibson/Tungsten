//! Why a build reads what it does (redo 8.7, PA-22, §10 of the ARPG
//! design): [`explain_stat`], a stat's lines as an entity's read or a
//! skill's sheet meets them; [`explain_hit`], a target's recent hits from
//! [`KitExplain`]'s ring; and [`explain_item`], an item's base, rolls,
//! block and lines. Each takes `&World`, so a script probe can call it;
//! none spends, sets or draws anything. Only `explain_item` records: it
//! builds the item as a wearer's lines do, which logs a gone piece's
//! warning once ([`built`]).

use std::fmt;

use tungsten_core::{DataRegistry, Entity, World};

use crate::build::handlers::{Handlers, Hook};
use crate::build::uniques::Unique;
use crate::items::affix::{Affix, AffixKind, AffixTier};
use crate::items::base::{ItemBase, ItemLine, WeaponBlock, shown};
use crate::items::ground::GroundItem;
use crate::items::inventory::{Inventory, ItemPlace, item_source};
use crate::items::item::{Item, built};

use crate::foundation::explain::{
    HitRecord, KitExplain, LineOutcome, LineRecord, ReadAt, StatRecord, SupportRecord, outcome,
    why, write_line, write_stat,
};
use crate::foundation::lines::{Reach, Read, Sums};
use crate::foundation::stats::{StatId, StatLine, Stats, bounds_of};
use crate::foundation::tags::Tags;
use crate::intent::ability::{Abilities, definition};
use crate::intent::sheet::resolve_explained;

/// A line's `per` as [`explain_stat`] shows it: the primary it reads, the
/// step each count takes and the times it counts now. A skill line's; a
/// stat line counted per a primary shows its scaled value alone.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PerRecord {
    /// The primary it reads (`might`).
    pub stat: String,
    /// The primary's step each count takes.
    pub step: f32,
    /// `floor(primary / step)` now.
    pub coefficient: f32,
}

/// Why a stat reads what it does, as [`explain_stat`] made it: the
/// context, each line with its source, kind, value, filters, `per` and
/// outcome, then the partial sums, the clamp, a cost's scale and the
/// value. Its `Display` writes the listing, a line each.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StatExplain {
    /// The entity whose stat it is.
    pub entity: Entity,
    /// The ability entry whose sheet read it, when one did.
    pub skill: Option<String>,
    /// The entity whose tags the `against` lines read, when one did.
    pub against: Option<Entity>,
    /// The tags the read was in: the skill's own and its applied supports'
    /// added tags; none for an entity's read.
    pub context: Vec<String>,
    /// The supports the entry links, each applied or inert, in link order.
    pub supports: Vec<SupportRecord>,
    /// The stat: its base, each line, the sums, the clamp, the scale and
    /// the value.
    pub stat: StatRecord,
    /// Each of `stat`'s lines' `per`, in their order.
    pub per: Vec<Option<PerRecord>>,
}

/// Why `entity`'s `stat` reads what it does (redo 8.7).
///
/// - With `skill`, an ability entry's name: as that entry's sheet reads it
///   at a use, in the skill's context with its supports' added tags, a
///   sheet stat (`cost`, `cooldown`, `crit_chance`, `projectile_speed`,
///   `area`, `use_speed`, …) at the value a use takes. The sheet is
///   resolved as a use resolves it, but nothing is spent, set or drawn and
///   [`KitExplain`]'s ring is left as it was.
/// - Without, as the entity's own read in no context.
/// - With `against`, an `against` line reads that entity's tags, as a hit
///   on it would; without, such a line waits for a hit. In a skill's
///   sheet only damage and the crit stats, which a hit reads, take the
///   lines a use leaves for the hit, read on the hit track; every other
///   sheet stat is the use's.
///
/// A count (`projectile_count`, `chain`, …) shows its lines' sum, which a
/// payload's own count adds to before its clamp and floor; `pierce` starts
/// from a skill's first volley: its own payloads', else its charge levels'.
///
/// `None` without the entity's [`Stats`] (an entity's read), or without
/// the entry, its ability or its skill (a skill's).
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, World};
/// use tungsten_kit::build::explain_stat;
/// use tungsten_kit::{KitPlugins, Line, Modifier, Stats};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// KitPlugins::set().build(&mut schedule, &mut world);
/// let mut stats = Stats::new().with("might", 20.0);
/// stats.add_line("might", "passive:brawn", Line::new(Modifier::Add(5.0)));
/// let retainer = world.spawn_with((stats,));
/// let why = explain_stat(&world, retainer, "might", None, None).unwrap();
/// assert_eq!(why.stat.value, 25.0);
/// assert!(why.to_string().contains("passive:brawn"));
/// ```
#[must_use]
pub fn explain_stat(
    world: &World,
    entity: Entity,
    stat: &str,
    skill: Option<&str>,
    against: Option<Entity>,
) -> Option<StatExplain> {
    let empty = Tags::default();
    let other = against.map(|other| world.get::<Tags>(other).unwrap_or(&empty));
    let Some(entry) = skill else {
        let (stat, per) = entity_read(world, entity, stat, other)?;
        return Some(StatExplain {
            entity,
            skill: None,
            against,
            context: Vec::new(),
            supports: Vec::new(),
            stat,
            per,
        });
    };
    let (ability, _) = world.get::<Abilities>(entity)?.entry_of(entry)?;
    let ability = definition(world, ability)?;
    let explained = resolve_explained(world, entity, entry, ability, ability.skill()?, stat, other);
    let per = explained
        .per
        .into_iter()
        .map(|per| {
            per.map(|(stat, step, coefficient)| PerRecord {
                stat,
                step,
                coefficient,
            })
        })
        .collect();
    Some(StatExplain {
        entity,
        skill: Some(entry.to_owned()),
        against,
        context: explained.context,
        supports: explained.record.supports,
        stat: explained.stat,
        per,
    })
}

/// `stat` as `entity`'s own read meets it: in no context, its holder's
/// tags for `while` lines, at a hit on `other` when given.
fn entity_read(
    world: &World,
    entity: Entity,
    stat: &str,
    other: Option<&Tags>,
) -> Option<(StatRecord, Vec<Option<PerRecord>>)> {
    let stats = world.get::<Stats>(entity)?;
    let tags = world.get::<Tags>(entity);
    let (read, read_at) = match other {
        Some(other) => (
            Read::new(&[]).holder(tags).against(Some(other)),
            ReadAt::Hit,
        ),
        None => (Read::new(&[]).holder(tags), ReadAt::Use),
    };
    let base = stats.base(stat).unwrap_or(0.0);
    let clamp = stats
        .bounds_id(StatId::of(stat))
        .or_else(|| bounds_of(world, stat))
        .map_or([f32::NEG_INFINITY, f32::INFINITY], |(min, max)| [min, max]);
    let mut sums = Sums::new(base);
    let mut lines = Vec::new();
    for line in stats.lines_on(stat) {
        let modifier = line.modifier();
        let scope = line.scope().cloned().unwrap_or_default();
        let reach = match line {
            StatLine::Modifier(..) => Reach::Applies,
            StatLine::Kept(..) => line.line().map_or(Reach::Applies, |kept| read.reach(kept)),
        };
        let outcome = outcome(
            reach,
            || Reach::Applies,
            |skip| why(skip, &scope, &read, tags, other),
        );
        if outcome == LineOutcome::Applied {
            sums.fold(modifier);
        }
        lines.push(LineRecord {
            source: line.source().to_owned(),
            stat: stat.to_owned(),
            modifier,
            scope,
            read: read_at,
            outcome,
        });
    }
    // From the sums the listing shows, so its arithmetic is the value.
    let [min, max] = clamp;
    let value = sums.value(min, max);
    let per = vec![None; lines.len()];
    let record = StatRecord {
        stat: stat.to_owned(),
        base,
        lines,
        sums,
        clamp,
        scale: None,
        value,
    };
    Some((record, per))
}

/// The `back`-th latest hit on `target` that [`KitExplain`]'s ring holds,
/// 0 the latest: each part's origin, lines, draw, factor, resistance and
/// damage taken (§9.1's listing). `None` without the ring or such a hit.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, Time, World};
/// use tungsten_kit::build::explain_hit;
/// use tungsten_kit::{DamageRequest, Health, HealthPlugin, KitExplain};
///
/// let mut world = World::new();
/// world.insert_resource(Time::new());
/// let mut schedule = Schedule::new();
/// HealthPlugin.build(&mut schedule, &mut world);
/// world.insert_resource(KitExplain::new());
/// let golem = world.spawn_with((Health::new(10.0),));
/// DamageRequest::new(golem, 4.0).apply(&mut world);
/// DamageRequest::new(golem, 3.0).apply(&mut world);
/// assert_eq!(explain_hit(&world, golem, 0).unwrap().amount, 3.0);
/// assert_eq!(explain_hit(&world, golem, 1).unwrap().amount, 4.0);
/// assert!(explain_hit(&world, golem, 2).is_none());
/// ```
#[must_use]
pub fn explain_hit(world: &World, target: Entity, back: usize) -> Option<HitRecord> {
    world.get_resource::<KitExplain>()?.hit_on(target, back)
}

impl fmt::Display for StatExplain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "explain {} of {}", self.stat.stat, self.entity)?;
        if let Some(skill) = &self.skill {
            write!(f, " with {skill}")?;
        }
        if !self.context.is_empty() {
            write!(f, " in {}", self.context.join(", "))?;
        }
        if let Some(against) = self.against {
            write!(f, " against {against}")?;
        }
        writeln!(f)?;
        for support in &self.supports {
            writeln!(f, "  {support}")?;
        }
        write_stat(f, "  ", &self.stat)?;
        for (i, line) in self.stat.lines.iter().enumerate() {
            write_line(f, "    ", line)?;
            if let Some(Some(per)) = self.per.get(i) {
                writeln!(
                    f,
                    "      per {} every {}: ×{}",
                    per.stat, per.step, per.coefficient
                )?;
            }
        }
        Ok(())
    }
}

/// Where [`explain_item`] found an item.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ItemFound {
    /// In the holder's inventory: a bag cell or a worn slot.
    Held(Entity, ItemPlace),
    /// Lying on the ground: the entity carrying its [`GroundItem`].
    Ground(Entity),
}

/// A rolled affix as [`explain_item`] shows it: its kind and group and its
/// tier's least item level and ranges, each none when the data lacks the
/// affix or the tier, its saved values, and its lines' texts at them.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AffixExplain {
    /// Its `affixes` ID.
    pub id: String,
    /// Prefix or suffix.
    pub kind: Option<AffixKind>,
    /// Its group.
    pub group: Option<String>,
    /// Its tier, from 1.
    pub tier: u32,
    /// The tier's least item level.
    pub level: Option<u32>,
    /// The tier's ranges, one a value.
    pub ranges: Vec<[f32; 2]>,
    /// The values the item saved.
    pub values: Vec<f32>,
    /// Its lines' texts at the values, marked as the item's build takes
    /// them: `(local)` for a line folded into the weapon block, `left out`
    /// for a local line on a base with no block and for every line once
    /// the base or the tier is gone from the data.
    pub lines: Vec<String>,
}

/// A unique as [`explain_item`] shows it: its name, least item level,
/// ranges and lines, each from the data, none or empty when the data lacks
/// it, its saved values, and its handler's name and hook.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UniqueExplain {
    /// Its `uniques` ID.
    pub id: String,
    /// Its name.
    pub name: Option<String>,
    /// Its least item level.
    pub level: Option<u32>,
    /// Its ranges, one a value.
    pub ranges: Vec<[f32; 2]>,
    /// The values the item saved.
    pub values: Vec<f32>,
    /// Its lines' texts at the values, marked as an affix's are
    /// ([`AffixExplain::lines`]).
    pub lines: Vec<String>,
    /// Its handler's name, and the hook a handler of that name is
    /// registered on: the one it runs on while the kit's handler system
    /// runs.
    pub handler: Option<(String, Option<Hook>)>,
}

/// Why an item reads what it does, as [`explain_item`] made it: where it
/// is; its name, base, rarity, level and seed; each affix or its unique;
/// its weapon block before and after its local lines; and the lines a
/// wearer gains under `item:<uid>`. Its `Display` writes the listing, a
/// line each.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ItemExplain {
    /// Its uid.
    pub uid: u32,
    /// Where it is.
    pub found: ItemFound,
    /// Its name as it shows.
    pub name: String,
    /// Its base's ID.
    pub base: String,
    /// Its base's name, none when the data lacks the base.
    pub base_name: Option<String>,
    /// Its base's tags.
    pub tags: Vec<String>,
    /// Its base's slot kind.
    pub slot: Option<String>,
    /// Its rarity's name.
    pub rarity: String,
    /// Its item level.
    pub level: u32,
    /// Its roll's seed.
    pub seed: u64,
    /// Its [condition](crate::Item::condition), 1 for one that has not worn
    /// down.
    pub condition: f32,
    /// Its affixes, in order, as they rolled.
    pub affixes: Vec<AffixExplain>,
    /// Its unique, when it is one.
    pub unique: Option<UniqueExplain>,
    /// Its base's block, then the block after its local lines.
    pub block: Option<(WeaponBlock, WeaponBlock)>,
    /// The source a wearer's lines from it sit under: `item:<uid>`.
    pub source: String,
    /// The texts of the lines a wearer gains, in order, at what its condition
    /// leaves of each.
    pub lines: Vec<String>,
}

/// Why the item of uid `uid` reads what it does (redo 8.7's second plan):
/// where it is, in an [`Inventory`]'s cells or worn slots or a
/// [`GroundItem`]; its base, with its ID, name, tags and slot; its rarity,
/// level and seed; each affix with its kind, group, tier, the tier's level
/// and ranges, its values and its lines' texts, or its unique with its
/// name, ranges, values, lines and handler; its weapon block before and
/// after its local lines; and the lines a wearer gains, under
/// `item:<uid>`. Values are the saved ones, today's data read around them.
/// An item worn down shows its condition beside its seed: its affixes and
/// its unique as they rolled, the block after its lines and the lines a
/// wearer gains at what that leaves of them.
///
/// `None` for uid 0, or when no inventory or ground item holds it: a
/// hauler's cargo is not searched until it is laid.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, World};
/// use tungsten_kit::build::explain_item;
/// use tungsten_kit::{Inventory, Item, ItemBase, KitPlugins, give_item};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// KitPlugins::set().build(&mut schedule, &mut world);
/// let hood: ItemBase =
///     serde_json::from_str(r#"{ "name": "Hood", "icon": "hood", "slot": "hood" }"#).unwrap();
/// world.resource_mut::<DataRegistry>().insert("hood", hood);
/// let warden = world.spawn_with((Inventory::new(4),));
/// give_item(&mut world, warden, Item::new("hood")).unwrap();
/// let uid = world.get::<Inventory>(warden).unwrap().cell(0).unwrap().uid();
/// let why = explain_item(&world, uid).unwrap();
/// assert_eq!((why.name.as_str(), why.slot.as_deref()), ("Hood", Some("hood")));
/// assert!(why.to_string().contains("base hood (Hood)"));
/// assert!(explain_item(&world, 0).is_none());
/// ```
#[must_use]
pub fn explain_item(world: &World, uid: u32) -> Option<ItemExplain> {
    if uid == 0 {
        return None;
    }
    let (item, found) = find_item(world, uid)?;
    let data = world.get_resource::<DataRegistry>();
    let base = data.and_then(|data| data.get::<ItemBase>(item.base()));
    let block = base.and_then(ItemBase::weapon).is_some();
    let made = built(world, item);
    let unique = item.unique().map(|(id, values)| {
        let unique = data.and_then(|data| data.get::<Unique>(id));
        let handlers = world.get_resource::<Handlers>();
        UniqueExplain {
            id: id.to_owned(),
            name: unique.map(|unique| unique.name().to_owned()),
            level: unique.map(Unique::level),
            ranges: unique
                .map(|unique| unique.values().to_vec())
                .unwrap_or_default(),
            values: values.to_vec(),
            lines: unique.map_or_else(Vec::new, |unique| {
                texts(unique.lines(), values, block, base.is_some())
            }),
            handler: unique.and_then(Unique::handler).map(|handler| {
                let hook = handlers
                    .and_then(|handlers| handlers.find(handler.name()))
                    .map(|(hook, _)| hook);
                (handler.name().to_owned(), hook)
            }),
        }
    });
    let affixes = item
        .affixes()
        .iter()
        .map(|rolled| {
            let affix = data.and_then(|data| data.get::<Affix>(rolled.id()));
            let tier = affix.and_then(|affix| {
                let at = usize::try_from(rolled.tier()).ok()?.checked_sub(1)?;
                affix.tiers().get(at)
            });
            AffixExplain {
                id: rolled.id().to_owned(),
                kind: affix.map(Affix::kind),
                group: affix.map(|affix| affix.group().to_owned()),
                tier: rolled.tier(),
                level: tier.map(AffixTier::level),
                ranges: tier.map(|tier| tier.values().to_vec()).unwrap_or_default(),
                values: rolled.values().to_vec(),
                lines: affix.map_or_else(Vec::new, |affix| {
                    let kept = base.is_some() && tier.is_some();
                    texts(affix.lines(), rolled.values(), block, kept)
                }),
            }
        })
        .collect();
    Some(ItemExplain {
        uid,
        found,
        name: made.as_ref().map_or_else(
            || {
                let own: Vec<&str> = item.name_words().collect();
                if own.is_empty() {
                    item.base().to_owned()
                } else {
                    own.join(" ")
                }
            },
            |made| made.name().to_owned(),
        ),
        base: item.base().to_owned(),
        base_name: base.map(|base| base.name().to_owned()),
        tags: base
            .map(|base| base.tags().map(str::to_owned).collect())
            .unwrap_or_default(),
        slot: base.and_then(ItemBase::slot).map(str::to_owned),
        rarity: item.rarity().to_owned(),
        level: item.level(),
        seed: item.seed(),
        condition: item.condition(),
        affixes,
        unique,
        block: base
            .and_then(ItemBase::weapon)
            .zip(made.as_ref().and_then(|made| made.block()))
            .map(|(before, after)| (before.clone(), after.clone())),
        source: item_source(uid),
        lines: made.map_or_else(Vec::new, |made| {
            made.lines()
                .iter()
                .map(|line| line.text().to_owned())
                .collect()
        }),
    })
}

/// The item of uid `uid` and where it is: each inventory's cells, then its
/// worn slots, then the ground.
fn find_item(world: &World, uid: u32) -> Option<(&Item, ItemFound)> {
    for (holder, bag) in world.query::<(Entity, &Inventory)>() {
        for (cell, item) in bag.cells().enumerate() {
            if let Some(item) = item.filter(|item| item.uid() == uid) {
                return Some((item, ItemFound::Held(holder, ItemPlace::Cell(cell))));
            }
        }
        for (slot, worn) in bag.slots() {
            if let Some(item) = worn.item().filter(|item| item.uid() == uid) {
                return Some((item, ItemFound::Held(holder, ItemPlace::worn(slot))));
            }
        }
    }
    world
        .query::<(Entity, &GroundItem)>()
        .find(|(_, ground)| ground.item().uid() == uid)
        .map(|(entity, ground)| (ground.item(), ItemFound::Ground(entity)))
}

/// `lines`' texts at `values`, marked as [`built`] takes them: a local
/// line folds into the base's block, or is left out with no `block`; every
/// line is left out unless `kept`, its base or tier gone.
fn texts(lines: &[ItemLine], values: &[f32], block: bool, kept: bool) -> Vec<String> {
    lines
        .iter()
        .map(|line| {
            let text = line.build(values).map_or_else(
                || "(its values do not fill it)".to_owned(),
                |built| built.text().to_owned(),
            );
            match (kept, line.is_local(), block) {
                (false, ..) => format!("{text} (left out)"),
                (true, false, _) => text,
                (true, true, true) => format!("{text} (local)"),
                (true, true, false) => format!("{text} (local, left out: no weapon block)"),
            }
        })
        .collect()
}

/// A hook's name, as a listing writes it.
fn hook_name(hook: Hook) -> &'static str {
    match hook {
        Hook::Equip => "equip",
        Hook::Use => "use",
        Hook::Hit => "hit",
        Hook::Kill => "kill",
        Hook::Chain => "chain",
    }
}

/// `ranges → values`: `17–24 → 22`, or `1–2, 3–5 → 1, 4`.
fn rolled(ranges: &[[f32; 2]], values: &[f32]) -> String {
    let ranges = ranges
        .iter()
        .map(|[min, max]| format!("{}\u{2013}{}", shown(*min), shown(*max)))
        .collect::<Vec<_>>()
        .join(", ");
    let values = values
        .iter()
        .map(|value| shown(*value))
        .collect::<Vec<_>>()
        .join(", ");
    if ranges.is_empty() {
        values
    } else {
        format!("{ranges} \u{2192} {values}")
    }
}

impl fmt::Display for ItemExplain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "explain item {}: {}, ", self.uid, self.name)?;
        match &self.found {
            ItemFound::Held(holder, ItemPlace::Cell(cell)) => {
                writeln!(f, "in {holder}'s bag, cell {cell}")?;
            }
            ItemFound::Held(holder, ItemPlace::Worn(slot)) => {
                writeln!(f, "worn by {holder} in {slot}")?;
            }
            ItemFound::Ground(entity) => writeln!(f, "on the ground as {entity}")?,
        }
        match &self.base_name {
            Some(name) => write!(f, "  base {} ({name})", self.base)?,
            None => write!(f, "  base {} (gone from the data)", self.base)?,
        }
        if let Some(slot) = &self.slot {
            write!(f, ", slot {slot}")?;
        }
        if !self.tags.is_empty() {
            write!(f, ", tags {}", self.tags.join(", "))?;
        }
        writeln!(f)?;
        write!(
            f,
            "  {}, level {}, seed {:#x}",
            self.rarity, self.level, self.seed
        )?;
        if self.condition < 1.0 {
            write!(f, ", condition {}%", shown(self.condition * 100.0))?;
        }
        writeln!(f)?;
        for affix in &self.affixes {
            let kind = match affix.kind {
                Some(AffixKind::Prefix) => "prefix",
                Some(AffixKind::Suffix) => "suffix",
                None => "affix",
            };
            write!(f, "  {kind} {}", affix.id)?;
            if let Some(group) = &affix.group {
                write!(f, " ({group})")?;
            }
            write!(f, ", tier {}", affix.tier)?;
            match affix.level {
                Some(level) => write!(f, " from level {level}")?,
                None if affix.kind.is_none() => write!(f, ", gone from the data")?,
                None => write!(f, ", its tier gone from the data")?,
            }
            writeln!(f, ": {}", rolled(&affix.ranges, &affix.values))?;
            for line in &affix.lines {
                writeln!(f, "    {line}")?;
            }
        }
        if let Some(unique) = &self.unique {
            write!(f, "  unique {}", unique.id)?;
            match (&unique.name, unique.level) {
                (Some(name), Some(level)) => write!(f, " ({name}) from level {level}")?,
                _ => write!(f, ", gone from the data")?,
            }
            writeln!(f, ": {}", rolled(&unique.ranges, &unique.values))?;
            for line in &unique.lines {
                writeln!(f, "    {line}")?;
            }
            if let Some((name, hook)) = &unique.handler {
                match hook {
                    Some(hook) => writeln!(f, "    handler {name} on {}", hook_name(*hook))?,
                    None => writeln!(f, "    handler {name}, which no handler holds")?,
                }
            }
        }
        if let Some((before, after)) = &self.block {
            writeln!(f, "  block {}", before.text().join(", "))?;
            writeln!(f, "  after its local lines {}", after.text().join(", "))?;
        }
        if !self.lines.is_empty() {
            writeln!(f, "  a wearer gains, under {}:", self.source)?;
            for line in &self.lines {
                writeln!(f, "    {line}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/build_explain.rs"]
mod tests;
