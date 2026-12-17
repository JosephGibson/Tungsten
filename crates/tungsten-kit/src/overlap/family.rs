//! Projectile families (redo 8.2's third plan: the ARPG design's PA-15 and
//! its §6.3): the rounds one volley payload spawns in a run, with the
//! children they fork, strike a target once between them; past each strike
//! a round passes while it has pierce, else forks while it has forks, else
//! chains while it has chains and a target in range, else ends; and a
//! family holds at most [`FAMILY_BOUND`] rounds alive. The rounds carry a
//! crate-private [`Lineage`]; [`Families`] keeps each family's counts, the
//! targets it struck and the ones its rounds claimed. Both are unsaved, so
//! a restored round hits as a plain one.

use glam::Vec2;
use tungsten_core::{Entity, Time, World, save};

use crate::damage::health::Health;
use crate::foundation::source::Source;
use crate::foundation::stats::Stats;
use crate::foundation::tags::Tags;
use crate::foundation::trace::{TraceKind, trace};
use crate::intent::sheet::{Delivery, Sheet};
use crate::intent::volley::{Round, Volley, pierced, spawn_round, turned};
use crate::lifecycle::ended::Despawning;
use crate::motion::drive::prefab_motion;
use crate::motion::linear::LinearMotion;
use crate::overlap::grid::{Emitter, HitGrid, spares};
use crate::overlap::hit::Hitbox;
use crate::overlap::projectile::Projectile;

/// The most rounds a family holds alive, those queued and not yet in the
/// World counted (§6.3 of the ARPG design).
pub(crate) const FAMILY_BOUND: u32 = 64;

/// The state tag a family round's hits carry from its first pass on.
const PIERCED: &str = "delivery.pierced";
/// The state tag a fork's children's hits carry.
const FORKED: &str = "delivery.forked";
/// The state tag a round's hits carry from its first chain on.
const CHAINED: &str = "delivery.chained";
/// What a fork's children are traced as spawned by.
const FORK: &str = "fork";
/// Why a fork was skipped.
const PAST_BOUND: &str = "its family is at its bound of 64 rounds";
/// The name [`Families`]' restore hook runs under.
const RESTORE_HOOK: &str = "projectile_families";

/// A family round's place in its family: crate-private and unsaved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Lineage {
    /// Its family's ID.
    pub(crate) family: u64,
    /// The times it may still fork.
    pub(crate) forks: u32,
    /// The new targets it may still chain to.
    pub(crate) chains: u32,
    /// World pixels from it its chain's next target may be.
    pub(crate) range: f32,
    /// Degrees either side of its heading its children fly.
    pub(crate) angle: f32,
    /// The target its last chain turned it to, until it strikes it or
    /// another.
    pub(crate) claimed: Option<Entity>,
    /// A recount has seen it in the World.
    pub(crate) landed: bool,
}

/// One family: its rounds' prefab, its counts, the frame its last round
/// was queued in, the targets it struck and those its rounds claimed.
#[derive(Debug)]
struct Family {
    id: u64,
    prefab: String,
    /// Its rounds in the World at the tick's start, less those ended since.
    alive: u32,
    /// Its rounds queued and not yet seen in the World.
    queued: u32,
    frame: u64,
    struck: Vec<Entity>,
    claims: Vec<Entity>,
}

/// The live families, a resource [`ProjectilePlugin`] adds, with a restore
/// hook that empties it: unsaved, as the lineages are.
///
/// [`ProjectilePlugin`]: crate::ProjectilePlugin
#[derive(Debug, Default)]
pub(crate) struct Families {
    /// The next family's ID: a restore keeps it, so a stale lineage never
    /// names a new family. 64 bits never wrap, so the list stays sorted.
    next: u64,
    /// By ID, ascending.
    list: Vec<Family>,
}

impl Families {
    /// Whether no family is live.
    pub(crate) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// How many families are live.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.list.len()
    }

    /// Family `id`'s alive and queued rounds.
    #[cfg(test)]
    pub(crate) fn counts(&self, id: u64) -> Option<(u32, u32)> {
        self.find(id).map(|family| (family.alive, family.queued))
    }

    fn find(&self, id: u64) -> Option<&Family> {
        self.list
            .binary_search_by_key(&id, |family| family.id)
            .ok()
            .map(|at| &self.list[at])
    }

    fn find_mut(&mut self, id: u64) -> Option<&mut Family> {
        self.list
            .binary_search_by_key(&id, |family| family.id)
            .ok()
            .map(|at| &mut self.list[at])
    }

    /// Whether `entity` is a round of a live family.
    pub(crate) fn holds(&self, world: &World, entity: Entity) -> bool {
        world
            .get::<Lineage>(entity)
            .is_some_and(|lineage| self.find(lineage.family).is_some())
    }
}

/// Adds [`Families`] and its restore hook; [`ProjectilePlugin`] calls it.
///
/// [`ProjectilePlugin`]: crate::ProjectilePlugin
pub(crate) fn ensure_families(world: &mut World) {
    if !world.has_resource::<Families>() {
        world.insert_resource(Families::default());
    }
    save::on_restore(world, RESTORE_HOOK, drop_families);
}

/// The restore hook: every family goes, as the lineages did.
fn drop_families(world: &mut World) {
    if let Some(families) = world.get_resource_mut::<Families>() {
        families.list.clear();
    }
}

/// The frame the World's clock is in; 0 without one.
fn frame_of(world: &World) -> u64 {
    world.get_resource::<Time>().map_or(0, Time::frame)
}

/// The lineage a run of `volley` gives its rounds, its family started,
/// when the run flies as a family: a skill's, or a volley's that chains or
/// forks, in a World whose projectiles keep families. Its forks and chains
/// are the sheet's counts from the volley's, else the volley's.
pub(crate) fn start(world: &mut World, volley: &Volley, sheet: Option<&Sheet>) -> Option<Lineage> {
    if sheet.is_none() && !volley.lineal() {
        return None;
    }
    let families = world.get_resource_mut::<Families>()?;
    let id = families.next;
    families.next += 1;
    families.list.push(Family {
        id,
        prefab: volley.prefab.clone(),
        alive: 0,
        queued: 0,
        frame: 0,
        struck: Vec::new(),
        claims: Vec::new(),
    });
    let count = |stat: &str, base: u32| sheet.map_or(base, |sheet| sheet.count(stat, base));
    Some(Lineage {
        family: id,
        forks: count(Stats::FORK, volley.fork),
        chains: count(Stats::CHAIN, volley.chain),
        range: volley.chain_range,
        angle: volley.fork_angle,
        claimed: None,
        landed: false,
    })
}

/// Counts a round of family `id` queued, in this frame.
pub(crate) fn queued(world: &mut World, id: u64) {
    let frame = frame_of(world);
    if let Some(family) = world
        .get_resource_mut::<Families>()
        .and_then(|families| families.find_mut(id))
    {
        family.queued += 1;
        family.frame = frame;
    }
}

/// The recount at the projectile tick's start: each family's rounds in the
/// World, not ended, a round seen for the first time no longer queued
/// (ended or not), and its rounds' claims. A round queued before the last frame and never seen
/// never landed. A family with no rounds and none queued is freed.
/// `rounds` is the caller's scratch.
pub(crate) fn recount(world: &mut World, families: &mut Families, rounds: &mut Vec<Entity>) {
    let frame = frame_of(world);
    for family in &mut families.list {
        family.alive = 0;
        family.claims.clear();
    }
    rounds.clear();
    rounds.extend(
        world
            .query::<(Entity, &Lineage)>()
            .map(|(entity, _)| entity),
    );
    for &entity in rounds.iter() {
        let over = world.has::<Despawning>(entity)
            || world
                .get::<Projectile>(entity)
                .is_some_and(Projectile::is_spent);
        let Some(lineage) = world.get_mut::<Lineage>(entity) else {
            continue;
        };
        let Some(family) = families.find_mut(lineage.family) else {
            continue;
        };
        if !lineage.landed {
            lineage.landed = true;
            family.queued = family.queued.saturating_sub(1);
        }
        if over {
            continue;
        }
        family.alive += 1;
        if let Some(target) = lineage.claimed {
            family.claims.push(target);
        }
    }
    families.list.retain_mut(|family| {
        if frame > family.frame.saturating_add(1) {
            family.queued = 0;
        }
        family.alive > 0 || family.queued > 0
    });
}

/// Whether family round `entity` passes `target` by: its family struck it,
/// or another of its rounds claimed it.
pub(crate) fn passes_by(
    world: &World,
    families: &Families,
    entity: Entity,
    target: Entity,
) -> bool {
    let Some(lineage) = world.get::<Lineage>(entity) else {
        return false;
    };
    families.find(lineage.family).is_some_and(|family| {
        family.struck.contains(&target)
            || (lineage.claimed != Some(target) && family.claims.contains(&target))
    })
}

/// Family round `entity` struck `target`: its family's list takes it, and
/// its claim, on `target` or another, is let go.
pub(crate) fn took(world: &mut World, families: &mut Families, entity: Entity, target: Entity) {
    let Some(lineage) = world.get_mut::<Lineage>(entity) else {
        return;
    };
    let Some(family) = families.find_mut(lineage.family) else {
        return;
    };
    family.struck.push(target);
    let_go(family, lineage);
}

/// Lets `lineage`'s claim go, when it holds one.
fn let_go(family: &mut Family, lineage: &mut Lineage) {
    if let Some(claimed) = lineage.claimed.take()
        && let Some(at) = family.claims.iter().position(|&held| held == claimed)
    {
        family.claims.swap_remove(at);
    }
}

/// Family round `entity` passed a target on its pierce: its hits carry
/// `delivery.pierced`, and one more pass in their count, from now on.
pub(crate) fn passed(world: &mut World, entity: Entity) {
    if let Some(delivery) = world.get_mut::<Delivery>(entity) {
        delivery.add_state(PIERCED);
        delivery.pierced += 1;
    }
}

/// What a family round does past a strike with no pierce left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Past {
    /// It ends.
    End,
    /// It ends and forks.
    Fork,
    /// It turns to the claimed target's centre there.
    Chain(Vec2),
}

/// Family round `entity`'s choice past a strike with no pierce left, from
/// `from`, its hitbox's centre there: a fork while it has forks; else a
/// chain to the nearest target in range, claimed, a chain fewer and its
/// hits `delivery.chained` from now on; else its end. `candidates` is the
/// caller's scratch.
pub(crate) fn past(
    world: &mut World,
    families: &mut Families,
    grid: &HitGrid,
    entity: Entity,
    from: Vec2,
    candidates: &mut Vec<u32>,
) -> Past {
    let Some(lineage) = world.get::<Lineage>(entity).copied() else {
        return Past::End;
    };
    if lineage.forks > 0 {
        return Past::Fork;
    }
    if lineage.chains == 0 {
        return Past::End;
    }
    let Some(family) = families.find_mut(lineage.family) else {
        return Past::End;
    };
    let Some((target, toward)) = chain_target(
        world,
        family,
        grid,
        entity,
        (from, lineage.range),
        candidates,
    ) else {
        return Past::End;
    };
    family.claims.push(target);
    if let Some(lineage) = world.get_mut::<Lineage>(entity) {
        lineage.chains -= 1;
        lineage.claimed = Some(target);
    }
    if let Some(delivery) = world.get_mut::<Delivery>(entity) {
        delivery.add_state(CHAINED);
    }
    Past::Chain(toward)
}

/// The nearest target within `reach`'s range of its point that round
/// `entity`'s hitbox would strike, alive and not despawning, its family
/// having neither struck nor claimed it, ties by entity ID; with its
/// centre.
fn chain_target(
    world: &World,
    family: &Family,
    grid: &HitGrid,
    entity: Entity,
    (from, range): (Vec2, f32),
    candidates: &mut Vec<u32>,
) -> Option<(Entity, Vec2)> {
    let hitbox = world.get::<Hitbox>(entity)?;
    let reach = Vec2::splat(range);
    grid.candidates(from - reach, from + reach, candidates);
    let mut best: Option<(f32, Entity, Vec2)> = None;
    for &index in candidates.iter() {
        let entry = &grid.entries()[index as usize];
        let (target, at) = (entry.entity, entry.sweep.end);
        let distance = from.distance(at);
        if distance > range
            || hitbox.has_hit(target)
            || family.struck.contains(&target)
            || family.claims.contains(&target)
            || spares(world, entity, target)
            || !world.is_alive(target)
            || world.has::<Despawning>(target)
            || world.get::<Health>(target).is_some_and(Health::is_dead)
            || !hitbox.filter().matches(world.get::<Tags>(target))
        {
            continue;
        }
        if best.is_none_or(|(nearest, held, _)| {
            distance < nearest || (distance == nearest && target.id() < held.id())
        }) {
            best = Some((distance, target, at));
        }
    }
    best.map(|(_, target, at)| (target, at))
}

/// Family round `entity` ended: its family's alive count is one fewer, and
/// a claim it holds is let go.
pub(crate) fn ended(world: &mut World, families: &mut Families, entity: Entity) {
    if let Some(lineage) = world.get_mut::<Lineage>(entity)
        && let Some(family) = families.find_mut(lineage.family)
    {
        family.alive = family.alive.saturating_sub(1);
        let_go(family, lineage);
    }
}

/// Queues the two children of forking round `entity`, ended at `point`,
/// its lineage's angle either side of `velocity` at its speed: spawned
/// from its source, else its emitter, else itself, a fork fewer, its
/// chains kept, no pierce, its delivery, state tags and all (a
/// `delivery.pierced` among them), marked `delivery.forked`. Past its
/// family's bound it has none, traced as a skipped `fork`.
pub(crate) fn fork(
    world: &mut World,
    families: &mut Families,
    entity: Entity,
    point: Vec2,
    velocity: Vec2,
) {
    let Some(lineage) = world.get::<Lineage>(entity).copied() else {
        return;
    };
    let frame = frame_of(world);
    let Some(family) = families.find_mut(lineage.family) else {
        return;
    };
    if family.alive + family.queued + 2 > FAMILY_BOUND {
        trace(world, entity, || TraceKind::Skipped {
            event: "projectile",
            action: FORK,
            why: PAST_BOUND,
        });
        return;
    }
    let prefab = family.prefab.clone();
    let user = world
        .get::<Source>(entity)
        .map(|source| source.entity())
        .or_else(|| world.get::<Emitter>(entity).map(|emitter| emitter.0))
        .unwrap_or(entity);
    let mut delivery = world.get::<Delivery>(entity).cloned();
    if let Some(delivery) = delivery.as_mut() {
        delivery.add_state(FORKED);
    }
    let child = Lineage {
        forks: lineage.forks - 1,
        claimed: None,
        landed: false,
        ..lineage
    };
    let projectile = pierced(world, &prefab, 0);
    let acceleration = prefab_motion(world, &prefab)
        .and_then(|motion| motion.acceleration)
        .unwrap_or(Vec2::ZERO);
    for side in [-1.0_f32, 1.0] {
        let motion = LinearMotion::new(turned(velocity, side * lineage.angle))
            .with_acceleration(acceleration);
        let round = Round {
            user,
            prefab: &prefab,
            position: point,
            motion: Some(motion),
            delivery: delivery.as_ref(),
            projectile: projectile.as_ref(),
            lineage: Some(child),
            by: FORK,
        };
        if spawn_round(world, round) {
            family.queued += 1;
            family.frame = frame;
        }
    }
}

#[cfg(test)]
#[path = "../tests/family.rs"]
mod tests;
