//! Why a build reads what it does (redo 8.7, PA-22's first half, §10 of
//! the ARPG design): [`explain_stat`], a stat's lines as an entity's read
//! or a skill's sheet meets them, and [`explain_hit`], a target's recent
//! hits from [`KitExplain`]'s ring. Both take `&World`, so a script probe
//! can call them; neither spends, sets, draws or records anything.

use std::fmt;

use tungsten_core::{Entity, World};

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
/// payload's own count adds to before its clamp and floor.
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

#[cfg(test)]
#[path = "../tests/build_explain.rs"]
mod tests;
