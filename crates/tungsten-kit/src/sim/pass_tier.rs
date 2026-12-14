//! The character tier of a round on the system workers (the systems fork's
//! port of the sim pass, on `D-311`'s workers and the lease): each
//! character's event split into a step over the holder's own rows, leased to
//! the workers, that returns what it came to, and a serial apply in the
//! round's order of everything beyond those rows.
//!
//! Within a round's character tier no event reads what another writes:
//! contributors and spaces precede the characters (their tiers ran in
//! place), a character marks nobody, and a sim list acts on its own holder
//! alone. A character's event reads its own `SimState`, `Stats`, `Effects`
//! and `Tags`, the round's world (tags, next event, world stats), its
//! space's rows at the round's time and the definitions, all fixed for the
//! tier, which the share carries. So the step runs each event as the serial
//! pass would, in any order, and the apply walks the tier in its order:
//!
//! - **done**: the event ran whole on its rows; its next event, solved on
//!   the worker, joins the round's scatter;
//! - **rest**: the event reached its outputs' chain (a status's end or band,
//!   a stat band's flip) or a status's lines placed again; the serial pass
//!   runs the rest from the chain's loop, from the rows as the step left
//!   them ([`event_rest`]);
//! - **whole**: the step wrote nothing (a holder not started, whose seed is
//!   first-come; a holder without stats or with a body; a space the share
//!   does not hold; a holder of the tier another one's state names as its
//!   space, which reads it as the serial pass leaves it); the serial pass
//!   runs its whole event in its place.
//!
//! A World without [`SystemWorkers`](tungsten_core::workers::SystemWorkers),
//! one participant, a tier under [`TIER_MIN`] or a table the share cannot
//! answer (a body's capacity or a space's occupants derived) runs the base
//! pass's code, one event at a time.

use std::sync::Arc;

use tungsten_core::assets::data::DataStamp;
use tungsten_core::ecs::lease::LeaseRows;
use tungsten_core::{DataRef, DataRegistry, Entity, Without, World, workers};

use crate::damage::effects::{
    Effect, EffectInstance, Effects, holder_factor_own, mirror_own, mirror_write,
};
use crate::foundation::curve::Curve;
use crate::foundation::spans::{Motion, NEVER, SimState, Span};
use crate::foundation::stats::{StatId, Stats};
use crate::foundation::tags::Tags;
use crate::sim::body::Body;
use crate::sim::spaces::Space;

use super::{
    PassReads, Rounds, SimRuntime, SimTable, Solve, apply_derived, band_flips_of, declared_lines,
    derived_values, enter, event_rest, gather_with, next_world_event_at, place_lines, reference,
    refresh_spans_with, remember_round, solve, space_value, start_status_in, status_ranges,
    status_work_of, world_stat_at, world_tags_at,
};

/// The tier forks in chunks of this many leased rows (holders of the
/// whole lease, the round's or not), fixed by the rows alone.
pub(crate) const TIER_CHUNK: usize = 128;
/// The fewest characters in a round's tier that fork: the lease copies
/// every holder's rows out and back, so a small tier stays in place.
pub(crate) const TIER_MIN: usize = 512;

/// The rows a step leases: the holder, its state, stats and effects
/// written, its tags read. Holders with a body stay out (their sites read
/// the World); their events run whole.
type Rows = (
    Entity,
    &'static mut SimState,
    Option<&'static mut Stats>,
    Option<&'static mut Effects>,
    Option<&'static Tags>,
);

/// What a step came to on one holder.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Outcome {
    /// The event ran whole on its rows; its next event's time.
    Done(u64),
    /// The serial pass runs the rest from the chain's loop.
    Rest,
    /// Nothing written: the serial pass runs the whole event.
    Whole,
}

/// The definitions the share resolves by ID: the registry's effect and
/// curve entries, cloned under its stamp and kept until it changes.
#[derive(Default)]
pub(crate) struct Defs {
    stamp: Option<DataStamp>,
    effects: Vec<(String, Effect)>,
    curves: Vec<(String, Curve)>,
}

impl Defs {
    /// The registry's entries as they stand.
    fn of(data: &DataRegistry) -> Self {
        Self {
            stamp: Some(data.stamp().clone()),
            effects: data
                .entries::<Effect>()
                .map(|(id, effect)| (id.to_owned(), effect.clone()))
                .collect(),
            curves: data
                .entries::<Curve>()
                .map(|(id, curve)| (id.to_owned(), curve.clone()))
                .collect(),
        }
    }

    fn find<'a, T>(entries: &'a [(String, T)], id: &str) -> Option<&'a T> {
        entries
            .binary_search_by(|(at, _)| at.as_str().cmp(id))
            .ok()
            .map(|at| &entries[at].1)
    }
}

/// What a step reads beyond its rows, for one tier: moved into the lease
/// and given back.
struct Share {
    at: u64,
    table: SimTable,
    defs: Arc<Defs>,
    /// Whether the World has a registry: without one only definitions in
    /// place resolve.
    registry: bool,
    world_tags: [(bool, String); 3],
    next: Option<u64>,
    /// The world stat each derived stat with a `world` or `space` source
    /// reads at the round's time, by its index in the table.
    world_stats: Vec<(usize, Option<f64>)>,
    /// Whether the World has a space index, and its outdoors.
    index: bool,
    outdoors: Option<Entity>,
    /// The derived stats with a `space` source: their index and the stat
    /// they read.
    spaced: Vec<(usize, StatId)>,
    /// Each space's value and motion of each of `spaced` at the round's
    /// time, by its handle's index.
    spaces: Vec<(Entity, SpaceRow)>,
    grid: u64,
    /// The tier's holders in its order, and each one's place by slot index
    /// plus one (0 for none), [`READ`] set on a holder another holder of
    /// the tier names as its space.
    holders: Vec<Entity>,
    slots: Vec<u32>,
}

/// A space's value and whether its span moves, for each of a share's
/// spaced stats in order.
type SpaceRow = Vec<(Option<f64>, bool)>;

/// A slot's flag: its holder is read as a space by another of the tier, so
/// its event runs whole, in its place.
const READ: u32 = 1 << 31;

/// `entity`'s place in the tier `holders` whose places `slots` holds, and
/// whether its slot carries [`READ`].
fn place_in(slots: &[u32], holders: &[Entity], entity: Entity) -> Option<(u32, bool)> {
    let slot = *slots.get(entity.id() as usize)?;
    let at = (slot & !READ).checked_sub(1)?;
    (holders.get(at as usize) == Some(&entity)).then_some((at, slot & READ != 0))
}

impl Share {
    /// `entity`'s place in the tier, and whether another holder of the
    /// tier reads it as its space.
    fn place(&self, entity: Entity) -> Option<(u32, bool)> {
        place_in(&self.slots, &self.holders, entity)
    }

    /// The space a character whose state names `own` reads, as
    /// [`read_space_with`](crate::sim::spaces::read_space_with) finds it
    /// for a holder that is no space.
    fn space_of(&self, own: Option<Entity>) -> Option<Entity> {
        if !self.index {
            return None;
        }
        let space = own?;
        (Some(space) != self.outdoors).then_some(space)
    }

    /// The share's reads of `space`.
    fn space_row(&self, space: Entity) -> Option<&[(Option<f64>, bool)]> {
        let at = self
            .spaces
            .binary_search_by_key(&space.id(), |(held, _)| held.id())
            .ok()?;
        let (held, row) = &self.spaces[at];
        (*held == space).then_some(row.as_slice())
    }
}

impl PassReads for Share {
    fn effect<'a>(&'a self, effect: &'a DataRef<Effect>) -> Option<&'a Effect> {
        match effect.id() {
            Some(id) if self.registry => Defs::find(&self.defs.effects, id),
            _ => effect.as_inline(),
        }
    }

    fn curve<'a>(&'a self, curve: &'a DataRef<Curve>) -> Option<&'a Curve> {
        match curve.id() {
            Some(id) if self.registry => Defs::find(&self.defs.curves, id),
            _ => curve.as_inline(),
        }
    }

    fn world_tags(&self, t: u64) -> [Option<&str>; 3] {
        debug_assert_eq!(t, self.at, "a tier's event reads its round's time");
        self.world_tags
            .each_ref()
            .map(|(held, tag)| held.then_some(tag.as_str()))
    }

    fn next_world_event(&self, t: u64) -> Option<u64> {
        debug_assert_eq!(t, self.at, "a tier's event reads its round's time");
        self.next
    }

    fn world_stat(&self, i: usize, _stat: &str, t: u64) -> Option<f64> {
        debug_assert_eq!(t, self.at, "a tier's event reads its round's time");
        self.world_stats
            .iter()
            .find(|&&(at, _)| at == i)
            .and_then(|&(_, value)| value)
    }

    fn space_read(
        &self,
        _entity: Entity,
        own: Option<Entity>,
        i: usize,
        _id: StatId,
        stat: &str,
        t: u64,
    ) -> f64 {
        match self.space_of(own) {
            Some(space) => {
                let k = self.spaced.iter().position(|&(at, _)| at == i);
                k.and_then(|k| self.space_row(space).and_then(|row| row[k].0))
                    .unwrap_or(0.0)
            }
            None => self.world_stat(i, stat, t).unwrap_or(0.0),
        }
    }

    fn space_moves(&self, _entity: Entity, own: Option<Entity>, id: StatId, t: u64) -> bool {
        debug_assert_eq!(t, self.at, "a tier's event reads its round's time");
        let Some(space) = self.space_of(own) else {
            return false;
        };
        let k = self.spaced.iter().position(|&(_, stat)| stat == id);
        k.is_some_and(|k| self.space_row(space).is_some_and(|row| row[k].1))
    }

    fn capacity(&self, _entity: Entity, _capacity: &str) -> f64 {
        // A table with a capacity source never forks (`forks_in`).
        if cfg!(debug_assertions) {
            unreachable!("a table with a capacity source forked");
        }
        1.0
    }

    fn occupants(&self, _entity: Entity) -> f64 {
        // A table with an occupants source never forks (`forks_in`).
        if cfg!(debug_assertions) {
            unreachable!("a table with an occupants source forked");
        }
        0.0
    }

    fn grid(&self) -> u64 {
        self.grid
    }
}

/// A chunk's scratch: its sim instances' serials, the statuses they lack,
/// their mirrors and its solve.
#[derive(Default)]
struct Scratch {
    serials: Vec<u64>,
    missing: Vec<(u64, f64)>,
    mirrors: Vec<Option<(usize, f32, f32)>>,
    solve: Solve,
}

/// The tier's state between rounds: the definitions, the slots and the
/// outcome lists, kept so a warm round allocates little.
#[derive(Default)]
pub(crate) struct TierFork {
    defs: Arc<Defs>,
    slots: Vec<u32>,
    holders: Vec<Entity>,
    outs: Vec<(u32, Outcome)>,
    order: Vec<Outcome>,
    /// The tiers forked, the events done on the workers, the rests, the
    /// wholes, the characters of tiers that ran in place and the times the
    /// definitions were taken again, for the tests and the `sim_tier` debug
    /// log.
    pub(crate) counts: [u64; 6],
}

impl TierFork {
    /// Whether a tier of `len` characters forks in `world`; one that does
    /// not counts its characters in place.
    pub(crate) fn forks(&mut self, world: &World, len: usize) -> bool {
        let forks = Self::forks_in(world, len);
        if !forks {
            self.counts[4] += len as u64;
        }
        forks
    }

    fn forks_in(world: &World, len: usize) -> bool {
        if reference(world) || !world.has_resource::<SimRuntime>() {
            return false;
        }
        if !workers::forks(world, len, TIER_CHUNK, TIER_MIN) {
            return false;
        }
        // The share answers no body's capacity and no space's occupants.
        world.get_resource::<SimTable>().is_some_and(|table| {
            table.derived.iter().all(|&i| {
                table.stats[i]
                    .from
                    .as_ref()
                    .is_none_or(|from| from.capacity.is_none() && !from.occupants)
            })
        })
    }

    /// Runs the events of `tier`, the round's characters in its order, at
    /// `at`: forked on the workers, then applied in order; every holder
    /// marked by then joined to `marked`, as the serial pass joins them after
    /// each event: its serial events' marks and those waiting before the
    /// tier (a start or a settle's before the round, which a tier of events
    /// done on the workers alone would otherwise leave for a later pass).
    pub(crate) fn run(
        &mut self,
        world: &mut World,
        rounds: &mut Rounds,
        tier: &[(super::RoundOrder, Entity)],
        at: u64,
        marked: &mut Vec<Entity>,
    ) {
        remember_round(world, at);
        let Some(table) = world.remove_resource::<SimTable>() else {
            for &(_, entity) in tier {
                rounds.event(world, entity, at);
                if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
                    marked.append(&mut runtime.marked);
                }
            }
            return;
        };
        let share = self.share(world, table, tier, at);
        self.outs.clear();
        let mut share = workers::lease_map::<Rows, Without<Body>, _, _>(
            world,
            share,
            TIER_CHUNK,
            0,
            &mut self.outs,
            tier_rows,
        );
        world.insert_resource(std::mem::take(&mut share.table));
        for &entity in &share.holders {
            if let Some(slot) = share.slots.get_mut(entity.id() as usize) {
                *slot = 0;
            }
        }
        self.slots = std::mem::take(&mut share.slots);
        self.holders = std::mem::take(&mut share.holders);
        self.defs = share.defs;
        self.order.clear();
        self.order.resize(tier.len(), Outcome::Whole);
        for &(place, outcome) in &self.outs {
            self.order[place as usize] = outcome;
        }
        self.counts[0] += 1;
        for (i, &(_, entity)) in tier.iter().enumerate() {
            match self.order[i] {
                Outcome::Done(next) => {
                    // Its step marked nobody.
                    self.counts[1] += 1;
                    traced(world, entity, at);
                    rounds.early.push((entity, next));
                }
                Outcome::Rest => {
                    self.counts[2] += 1;
                    traced(world, entity, at);
                    // A character is no space: it keeps no spans.
                    debug_assert!(!world.has::<Space>(entity));
                    let previous = enter(world, entity, at);
                    let before = rounds.batch.used;
                    event_rest(world, entity, at, false, previous, Some(&mut rounds.batch));
                    if rounds.batch.used > before {
                        rounds.ran.push(entity);
                    }
                }
                Outcome::Whole => {
                    self.counts[3] += 1;
                    rounds.event(world, entity, at);
                }
            }
        }
        // As each event's enter left it: the round's time. The marks join
        // by save order, so one drain after the tier joins what the serial
        // pass's drain after each event joins, those waiting before the tier
        // with them.
        if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
            runtime.at = at;
            marked.append(&mut runtime.marked);
        }
        #[cfg(test)]
        if let Some(seen) = world.get_resource_mut::<super::TierSeen>() {
            seen.0[0] += 1;
            for outcome in &self.order {
                match outcome {
                    Outcome::Done(_) => seen.0[1] += 1,
                    Outcome::Rest => seen.0[2] += 1,
                    Outcome::Whole => seen.0[3] += 1,
                }
            }
        }
        if log::log_enabled!(target: "sim_tier", log::Level::Debug) {
            let [tiers, done, rest, whole, in_place, defs] = self.counts;
            log::debug!(
                target: "sim_tier",
                "tier at {at}: {} holders; so far {tiers} tiers, {done} done, {rest} rest, {whole} whole, {in_place} in place, {defs} definitions",
                tier.len(),
            );
        }
    }

    /// The share of the tier `tier` at `at`, `table` moved in.
    fn share(
        &mut self,
        world: &World,
        table: SimTable,
        tier: &[(super::RoundOrder, Entity)],
        at: u64,
    ) -> Share {
        let data = world.get_resource::<DataRegistry>();
        if let Some(data) = data
            && self.defs.stamp.as_ref() != Some(data.stamp())
        {
            self.defs = Arc::new(Defs::of(data));
            self.counts[5] += 1;
        }
        let world_tags =
            world_tags_at(world, at).map(|tag| (tag.is_some(), tag.unwrap_or_default().to_owned()));
        let next = next_world_event_at(world, at);
        let mut world_stats = Vec::new();
        let mut spaced = Vec::new();
        for &i in &table.derived {
            let Some(from) = &table.stats[i].from else {
                continue;
            };
            if let Some(stat) = &from.world {
                world_stats.push((i, world_stat_at(world, i, stat, at)));
            } else if let Some((id, stat)) = &from.space {
                world_stats.push((i, world_stat_at(world, i, stat, at)));
                spaced.push((i, *id));
            }
        }
        let (index, outdoors) = crate::sim::spaces::outdoors_of(world);
        let mut spaces = Vec::new();
        if !spaced.is_empty() {
            for (space, _) in world.query::<(Entity, &Space)>() {
                let row = spaced
                    .iter()
                    .map(|&(i, id)| {
                        let (_, stat) = table.stats[i]
                            .from
                            .as_ref()
                            .and_then(|from| from.space.as_ref())
                            .expect("a spaced stat reads a space");
                        let value = space_value(world, space, id, stat, at);
                        let moving = world
                            .get::<SimState>(space)
                            .and_then(|state| state.span_of(id))
                            .is_some_and(|span| span.t0 <= at && span.moving());
                        (value, moving)
                    })
                    .collect();
                spaces.push((space, row));
            }
            spaces.sort_unstable_by_key(|(space, _)| space.id());
        }
        let mut holders = std::mem::take(&mut self.holders);
        holders.clear();
        holders.extend(tier.iter().map(|&(_, entity)| entity));
        let mut slots = std::mem::take(&mut self.slots);
        for (i, &entity) in holders.iter().enumerate() {
            let slot = entity.id() as usize;
            if slots.len() <= slot {
                slots.resize(slot + 1, 0);
            }
            slots[slot] = i as u32 + 1;
        }
        // A holder of the tier that another one's state names as its space
        // (no space, the outdoors neither) is read as the serial pass
        // leaves it at the reader's turn: its own event runs whole.
        if index && !spaced.is_empty() {
            for (holder, state) in world.query::<(Entity, &SimState)>() {
                let Some(space) = state.space else {
                    continue;
                };
                if Some(space) == outdoors
                    || place_in(&slots, &holders, space).is_none()
                    || place_in(&slots, &holders, holder).is_none()
                {
                    continue;
                }
                slots[space.id() as usize] |= READ;
            }
        }
        Share {
            at,
            table,
            defs: Arc::clone(&self.defs),
            registry: data.is_some(),
            world_tags,
            next,
            world_stats,
            index,
            outdoors,
            spaced,
            spaces,
            grid: world.grid(),
            holders,
            slots,
        }
    }
}

/// The event trace's entry for an event the tier ran (tests).
fn traced(world: &mut World, entity: Entity, at: u64) {
    #[cfg(test)]
    if let Some(trace) = world.get_resource_mut::<super::EventTrace>() {
        trace.events.push((entity, at));
    }
    #[cfg(not(test))]
    let _ = (world, entity, at);
}

/// One chunk of the lease: each of the tier's holders' step, its outcome
/// tagged with its place.
fn tier_rows(share: &Share, rows: LeaseRows<'_, Rows>, out: &mut Vec<(u32, Outcome)>) {
    let mut scratch = Scratch::default();
    for (entity, state, stats, effects, tags) in rows {
        let Some((place, read)) = share.place(entity) else {
            continue;
        };
        // Another holder of the tier reads its rows as its space, as the
        // serial pass leaves them at that holder's turn.
        let outcome = if read {
            Outcome::Whole
        } else {
            step(share, entity, state, stats, effects, tags, &mut scratch)
        };
        out.push((place, outcome));
    }
}

/// `entity`'s event at the round's time over its own rows, as
/// `run_event_into` runs it, as far as it stays on them.
fn step(
    share: &Share,
    entity: Entity,
    state: &mut SimState,
    stats: Option<&mut Stats>,
    mut effects: Option<&mut Effects>,
    tags: Option<&Tags>,
    scratch: &mut Scratch,
) -> Outcome {
    let t = share.at;
    let table = &share.table;
    let Some(stats) = stats else {
        return Outcome::Whole;
    };
    // A holder not started takes the clock's next seed, first-come.
    if !state.started {
        return Outcome::Whole;
    }
    // Its space read from the share.
    if !share.spaced.is_empty()
        && let Some(space) = share.space_of(state.space)
        && share.space_row(space).is_none()
    {
        return Outcome::Whole;
    }
    // Every span evaluated and anchored at `t`.
    for held in &mut state.spans {
        held.span.x0 = held.span.value_at(t);
        held.span.t0 = t;
    }
    for status in &mut state.statuses {
        status.span.x0 = status.span.value_at(t);
        status.span.t0 = t;
    }
    reconcile(share, state, effects.as_deref(), t, scratch);
    if let Some(derived) = derived_values(share, table, stats, state, tags, entity, t) {
        apply_derived(state, derived, t);
    }
    let places = table.lined || !state.statuses.is_empty();
    // The chain's loop: an end, a band or a flip is the serial pass's.
    if effects
        .as_deref()
        .is_some_and(|effects| !status_work_of(share, state, effects, t).is_empty())
        || !band_flips_of(table, state).is_empty()
    {
        return Outcome::Rest;
    }
    // Each status's mirror, read first: lines placed again are the serial
    // pass's, from the chain's loop.
    scratch.mirrors.clear();
    if let Some(effects) = effects.as_deref() {
        for status in &state.statuses {
            match mirror_own(
                effects,
                stats,
                tags,
                |effect| share.effect(effect),
                |curve| share.curve(curve),
                status.serial,
                status.span.x0,
            ) {
                Ok(mirror) => scratch.mirrors.push(mirror),
                Err(()) => return Outcome::Rest,
            }
        }
    }
    for k in 0..state.statuses.len() {
        let (serial, x) = (state.statuses[k].serial, state.statuses[k].span.x0);
        let Some(effects) = effects.as_deref_mut() else {
            continue;
        };
        if let Some((i, mirror, factor)) = scratch.mirrors[k] {
            mirror_write(effects, i, mirror, factor);
        }
        let Some(instance) = effects.instances().find(|i| i.serial() == serial) else {
            continue;
        };
        let Some(effect) = share.effect(instance.effect()) else {
            continue;
        };
        let rate = f64::from(effect.sim_rate().unwrap_or(0.0));
        let max = f64::from(effect.intensity().map_or(1.0, |(max, _)| max));
        let factor = holder_factor_own(
            stats,
            tags,
            StatId::STATUS_RATE,
            instance.effect().id(),
            instance.granted(),
        );
        let rate = factor.map_or(rate, |factor| rate * factor);
        if let Some(status) = state.status_mut(serial) {
            status.span = Span::new(x, t, Motion::Rate(rate), 0.0, max);
        }
    }
    if let Some(lines) = declared_lines(share, table, stats, state, tags, t) {
        place_lines(stats, lines);
    }
    if let Some(derived) = derived_values(share, table, stats, state, tags, entity, t) {
        apply_derived(state, derived, t);
    }
    // A line placed last that takes a value across a band: the chain's.
    if places && !band_flips_of(table, state).is_empty() {
        return Outcome::Rest;
    }
    refresh_spans_with(share, Some(table), Some(&*stats), tags, state, t);
    for held in &state.spans {
        stats.set_base_id(held.id, held.span.x0 as f32);
    }
    gather_with(
        share,
        Some(table),
        effects.as_deref(),
        entity,
        state,
        t,
        &mut scratch.solve,
    );
    state.next = NEVER;
    if state.pending.is_some_and(|pending| pending <= t) {
        state.pending = None;
    }
    Outcome::Done(solve(&scratch.solve))
}

/// `reconcile_statuses` on the holder's rows: its status spans brought to
/// its sim status instances at `t`, a span dropped whose instance left and
/// one started at its instance's mirror for each instance without one (its
/// mark is none: the holder is in process).
fn reconcile(
    share: &Share,
    state: &mut SimState,
    effects: Option<&Effects>,
    t: u64,
    scratch: &mut Scratch,
) {
    scratch.serials.clear();
    if let Some(effects) = effects {
        scratch.serials.extend(
            effects
                .instances()
                .filter(|instance| {
                    share
                        .effect(instance.effect())
                        .is_some_and(Effect::is_sim_status)
                })
                .map(EffectInstance::serial),
        );
        scratch.serials.sort_unstable();
    }
    let same = state.statuses.len() == scratch.serials.len()
        && state
            .statuses
            .iter()
            .zip(&scratch.serials)
            .all(|(status, serial)| status.serial == *serial);
    if same {
        return;
    }
    scratch.missing.clear();
    for &serial in &scratch.serials {
        if state.status_of(serial).is_some() {
            continue;
        }
        let mirror = effects
            .and_then(|effects| effects.instances().find(|i| i.serial() == serial))
            .and_then(EffectInstance::intensity)
            .unwrap_or(0.0);
        scratch.missing.push((serial, f64::from(mirror)));
    }
    let live = &scratch.serials;
    state
        .statuses
        .retain(|status| live.contains(&status.serial));
    for &(serial, x) in &scratch.missing {
        let Some(instance) =
            effects.and_then(|effects| effects.instances().find(|i| i.serial() == serial))
        else {
            continue;
        };
        let Some(effect) = share.effect(instance.effect()) else {
            continue;
        };
        let (max, ranges) = status_ranges(effect);
        start_status_in(state, serial, x, t, None, max, ranges);
    }
}
