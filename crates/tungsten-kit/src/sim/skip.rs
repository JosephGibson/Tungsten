//! The skip (redo 8.9's §5.6): world time run forward in one call, every
//! holder's events in the live pass's order and the storyteller's checks,
//! until a time, the first time a watched holder's `wake` band enters or a
//! check that fires and no rule of the game's answers
//! ([`on_firing`](super::on_firing)). No step runs: its minded holders
//! choose in abstract mode and stand at their activities' spots at its end,
//! and nothing else moves or chooses.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use tungsten_core::{Entity, EventQueue, World};

use crate::foundation::explain::{ExplainRecord, KitExplain};
use crate::foundation::saved::order_of;
use crate::foundation::spans::SimState;
use crate::foundation::stats::Interrupt;
use crate::foundation::tags::Tags;
use crate::sim::activity::{END, EVENT, Minds, Places, Turn, take_same};
use crate::sim::clock::SimClock;
use crate::sim::explain::{SkipEvent, SkipRecord, WatchedHolder};
use crate::sim::pass::{Rounds, SimRuntime, ensure_table, prune_kept, settle_all, stamped};

/// Why a skip ended (redo 8.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// It reached the time it ran to.
    Until,
    /// A watched holder's `wake` band entered: this holder's, the first in
    /// save order at that time.
    Wake(Entity),
    /// The storyteller's check fired an event (redo 8.9's second part,
    /// §2.7), whose world cue plays in live play, and no rule answered it
    /// ([`on_firing`](super::on_firing)).
    Story,
}

/// A skip ran (redo 8.9): the world time it reached and why it ended. The
/// event a skip sends, and what [`skip`] answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Skipped {
    /// The world time it ended at, which the clock reads after.
    pub reached: u64,
    /// Why it ended there.
    pub reason: SkipReason,
}

/// Why a skip was refused (redo 8.9).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SkipError {
    /// The World has no started sim clock.
    NoClock,
    /// The time is not after world time now.
    NotAhead {
        /// World time now.
        now: u64,
        /// The time asked for.
        until: u64,
    },
    /// A screen change waits or runs, or a rebind captures: the umbrella's
    /// refusal (`tungsten::sim::skip`), never the kit's.
    NotIdle,
    /// A rule of the game's for a storyteller's firing runs, and asked for
    /// it ([`on_firing`](super::on_firing)).
    InFiring,
}

impl std::fmt::Display for SkipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SkipError::NoClock => f.write_str("the World has no started sim clock"),
            SkipError::NotAhead { now, until } => {
                write!(f, "a skip runs to a time after now ({now}); {until} is not")
            }
            SkipError::NotIdle => {
                f.write_str("a screen change waits or runs, or a rebind captures")
            }
            SkipError::InFiring => f.write_str("a storyteller's firing is being answered"),
        }
    }
}

impl std::error::Error for SkipError {}

/// Skips world time to `until` (redo 8.9's §5.6), in one call: each resident
/// promoted since the residents' tick caught up and every pending change
/// processed first, then every holder's events in the live pass's
/// order (world time, tier, save order) serially, and each of the
/// storyteller's checks after the events at or before its time (redo 8.9's
/// second part, §2.7), until `until`, the first world time a holder of
/// `watch` enters a `wake` band, or the first check that fires and no rule
/// answers ([`on_firing`](super::on_firing)), every event at that time
/// processed, so no holder outruns a space another reads. A watched holder's
/// wake raised before the skip's first event (by a settle since the last
/// pass, by such a resident's time away, or by a pending change's event from
/// before now) ends the skip where it began: the time reached is now, no time
/// passed and no event of the skip's recorded. One raised as a rule brings a
/// resident up to a firing ends it at the firing. Its minded holders run
/// abstract mode (redo 8.9's second part, §2.9): activities chosen on the
/// grid in save order, left at the time reached, each holder standing at its
/// activity's spot. The clock reads the time reached after, a [`Skipped`]
/// event goes out, and a World holding [`KitExplain`] keeps an
/// [`ExplainRecord::Skip`] of each watched holder's events. No step runs:
/// nothing else moves or chooses, and the sim's world cues play nothing; a
/// fired check's cue is queued, so it plays at the next step. The band
/// crossings its events find, every holder's, wait for that step's pass,
/// which sends them in the skip's time order
/// ([`BandCrossed`](super::BandCrossed)).
///
/// # Errors
///
/// [`SkipError::NoClock`] without a started clock, [`SkipError::NotAhead`]
/// for a time not after now.
pub fn skip(world: &mut World, until: u64, watch: &[Entity]) -> Result<Skipped, SkipError> {
    if crate::sim::storyteller::enacting(world) {
        return Err(SkipError::InFiring);
    }
    let now = match world.get_resource::<SimClock>() {
        Some(clock) if clock.started() => clock.now(),
        _ => return Err(SkipError::NoClock),
    };
    if until <= now {
        return Err(SkipError::NotAhead { now, until });
    }
    crate::sim::weather::extend_weather(world, until);
    ensure_table(world);
    if !world.has_resource::<SimRuntime>() {
        world.insert_resource(SimRuntime::default());
    }
    {
        let runtime = world.resource_mut::<SimRuntime>();
        runtime.skipping = true;
        // What a settle raised since the last pass stays, read below with
        // the pending changes' own.
        runtime.marked.clear();
    }
    // The skip has whoever was promoted before it from now on.
    crate::sim::activity::catch_up_at_once(world);
    // Every pending change first, at its own time.
    settle_all(world);
    let crossed = world.resource::<SimRuntime>().crossings.len();
    let mut enacted = false;
    let order = order_of(world);
    let mut holders: Vec<((bool, u64), Entity)> = world
        .query::<(Entity, &SimState)>()
        .map(|(entity, _)| (order.key(entity), entity))
        .collect();
    holders.sort_unstable_by_key(|&(key, _)| key);
    let mut tiers: Vec<u32> = holders
        .iter()
        .map(|&(_, entity)| crate::sim::spaces::tier_of(world, entity))
        .collect();
    let mut watched: Vec<WatchedHolder> = watch
        .iter()
        .map(|&entity| WatchedHolder {
            entity,
            events: Vec::new(),
        })
        .collect();
    let keep = world.has_resource::<KitExplain>();
    let due_of = |world: &World, holder: Entity, limit: u64| {
        world
            .get::<SimState>(holder)
            .and_then(SimState::due)
            .filter(|&due| due <= limit)
    };
    let mut heap: BinaryHeap<Reverse<Turn>> = BinaryHeap::new();
    // The minds entered first, so each due is read after what their ends
    // moved.
    let mut minds = Minds::enter(world, &holders, &|_, _| Some(now), false, &mut heap);
    world.resource_mut::<SimRuntime>().marked.clear();
    for i in 0..holders.len() {
        if let Some(due) = due_of(world, holders[i].1, until) {
            heap.push(Reverse((due, EVENT, tiers[i], holders[i].0, i)));
        }
    }
    let mut places = Places::new(&holders);
    let mut changed: Vec<Entity> = Vec::new();
    let mut batch: Vec<usize> = Vec::new();
    let mut ran: Vec<usize> = Vec::new();
    let mut raised: Vec<(Entity, u64, Interrupt)> = Vec::new();
    let mut rounds = Rounds::default();
    let mut stop: Option<(u64, SkipReason)> = None;
    // The least the skip may reach: where it began, then each firing a rule
    // answered, since every holder has run to it. One brought back there may
    // raise a wake or a `choose` from the time it was away.
    let mut least = now;
    // What was raised before the skip's first event, by a settle since the
    // last pass or by the pending changes' own events, at times up to now:
    // a watched holder's wake ends the skip where it began, and a `choose`
    // ends its mind's activity there. A skip never takes time back.
    raised.append(&mut world.resource_mut::<SimRuntime>().interrupts);
    if let Some(&(holder, ..)) = raised
        .iter()
        .find(|&&(holder, _, interrupt)| interrupt == Interrupt::Wake && watch.contains(&holder))
    {
        stop = Some((now, SkipReason::Wake(holder)));
    }
    for (holder, t, interrupt) in raised.drain(..) {
        if interrupt == Interrupt::Choose
            && let Some(j) = places.of(&holders, holder)
        {
            minds.interrupted(world, &holders, j, t.max(now), &mut heap, &mut changed);
        }
    }
    // A holder whose activity that ended takes its turn at the time it
    // moved its next event to.
    push_changed(
        world,
        &holders,
        &places,
        &tiers,
        &mut changed,
        stop.map_or(until, |(at, _)| at),
        &mut heap,
    );
    let mut story = crate::sim::storyteller::next_check(world).filter(|&at| at <= until);
    loop {
        let limit = stop.map_or(until, |(at, _)| at);
        let first = heap.peek().map(|Reverse((due, ..))| *due);
        // The storyteller's check, once every event at or before its time
        // ran; one that fires, and no rule answers, ends the skip there, or
        // at `now` for a check the live system has yet to run: a skip never
        // takes time back.
        if let Some(at) = story.filter(|&at| at <= limit && first.is_none_or(|due| due > at)) {
            if crate::sim::storyteller::run_check(world) == Some(true) {
                let answered = crate::sim::storyteller::enact(world);
                if answered.is_some() {
                    enacted = true;
                    // Who the rules spawned joins the run at the firing, in
                    // the space it stands in, and who and what they took
                    // leaves it, its place, its work and its lines with it:
                    // a step's work in live play.
                    let fired = at.max(now);
                    least = fired;
                    let mut fresh: Vec<((bool, u64), Entity)> = {
                        let order = order_of(world);
                        world
                            .query::<(Entity, &SimState)>()
                            .filter(|&(entity, _)| places.of(&holders, entity).is_none())
                            .map(|(entity, _)| (order.key(entity), entity))
                            .collect()
                    };
                    fresh.sort_unstable_by_key(|&(key, _)| key);
                    let known = holders.len();
                    holders.extend(fresh);
                    let made: Vec<Entity> =
                        holders[known..].iter().map(|&(_, made)| made).collect();
                    stamped(world, fired, |world| {
                        crate::sim::spaces::follow(world, &made);
                    });
                    // A space that came or went moves another's depth, so
                    // every tier is read again, and the events pushed under
                    // the old ones go: each holder's next is pushed below.
                    tiers.clear();
                    tiers.extend(
                        holders
                            .iter()
                            .map(|&(_, entity)| crate::sim::spaces::tier_of(world, entity)),
                    );
                    heap.retain(|Reverse((_, kind, ..))| *kind != EVENT);
                    places = Places::living(world, &holders);
                    minds.follow(world, &holders, fired, &mut heap, &mut changed);
                    stamped(world, fired, |world| {
                        crate::ai::smart::drop_lapsed(world, &mut Vec::new());
                    });
                    let runtime = world.resource_mut::<SimRuntime>();
                    raised.append(&mut runtime.interrupts);
                    runtime.marked.clear();
                    if stop.is_none()
                        && let Some(&(holder, t, _)) =
                            raised.iter().find(|&&(holder, _, interrupt)| {
                                interrupt == Interrupt::Wake && watch.contains(&holder)
                            })
                    {
                        stop = Some((t.max(least), SkipReason::Wake(holder)));
                    }
                    for (holder, t, interrupt) in raised.drain(..) {
                        if interrupt == Interrupt::Choose
                            && let Some(j) = places.of(&holders, holder)
                        {
                            minds.interrupted(
                                world,
                                &holders,
                                j,
                                t.max(least),
                                &mut heap,
                                &mut changed,
                            );
                        }
                    }
                    // A rule may have moved any holder's next event.
                    changed.clear();
                    changed.extend(holders.iter().map(|&(_, entity)| entity));
                    push_changed(
                        world,
                        &holders,
                        &places,
                        &tiers,
                        &mut changed,
                        stop.map_or(until, |(at, _)| at),
                        &mut heap,
                    );
                }
                if answered != Some(true) && stop.is_none() {
                    stop = Some((at.max(now), SkipReason::Story));
                }
            }
            story = crate::sim::storyteller::next_check(world).filter(|&next| next <= until);
            continue;
        }
        let Some(Reverse((due, kind, _, _, i))) = heap.pop() else {
            break;
        };
        if due > limit {
            break;
        }
        // An end runs alone, the events it moved before the next end at
        // its time; events and a decision time's choices run together.
        batch.clear();
        batch.push(i);
        if kind != END {
            take_same(&mut heap, due, kind, &mut batch);
        }
        if kind != EVENT {
            // Activities' ends or choices before the skip's end; those at
            // its end are the leaving's.
            if due < limit {
                minds.turns(world, &holders, kind, due, &batch, &mut heap, &mut changed);
                push_changed(
                    world,
                    &holders,
                    &places,
                    &tiers,
                    &mut changed,
                    limit,
                    &mut heap,
                );
            }
            continue;
        }
        // A round (redo 8.9's second part, §2.10): each holder's event at
        // `due` by tier and save order, the next events solved on the
        // workers; then the interrupts its events raised, in turn.
        ran.clear();
        for &j in &batch {
            let entity = holders[j].1;
            // A stale entry: the holder's event moved since it was pushed.
            if due_of(world, entity, u64::MAX) != Some(due) {
                continue;
            }
            let at = watched.iter().position(|held| held.entity == entity);
            let before = at.filter(|_| keep).map(|_| tag_names(world, entity));
            rounds.event(world, entity, due);
            minds.counts.events += 1;
            ran.push(j);
            if let (Some(at), Some(before)) = (at, before) {
                let after = tag_names(world, entity);
                watched[at].events.push(SkipEvent {
                    at: due,
                    entered: after
                        .iter()
                        .filter(|tag| !before.contains(tag))
                        .cloned()
                        .collect(),
                    left: before
                        .iter()
                        .filter(|tag| !after.contains(tag))
                        .cloned()
                        .collect(),
                });
            }
            let runtime = world.resource_mut::<SimRuntime>();
            raised.append(&mut runtime.interrupts);
            changed.append(&mut runtime.marked);
        }
        rounds.finish(world);
        if stop.is_none()
            && let Some(&(holder, t, _)) = raised.iter().find(|&&(holder, _, interrupt)| {
                interrupt == Interrupt::Wake && watch.contains(&holder)
            })
        {
            stop = Some((t.max(least), SkipReason::Wake(holder)));
        }
        let limit = stop.map_or(until, |(at, _)| at);
        // A band's `choose` ends a minded holder's activity at its time.
        for (holder, t, interrupt) in raised.drain(..) {
            if interrupt == Interrupt::Choose
                && let Some(j) = places.of(&holders, holder)
            {
                minds.interrupted(world, &holders, j, t.max(least), &mut heap, &mut changed);
            }
        }
        for &j in &ran {
            if let Some(next) = due_of(world, holders[j].1, limit) {
                heap.push(Reverse((next, EVENT, tiers[j], holders[j].0, j)));
            }
        }
        // A holder these events marked takes its turn at the marked time.
        push_changed(
            world,
            &holders,
            &places,
            &tiers,
            &mut changed,
            limit,
            &mut heap,
        );
    }
    let (reached, reason) = stop.unwrap_or((until, SkipReason::Until));
    world.resource_mut::<SimClock>().set_now(reached);
    minds.leave(world, &holders, reached);
    crate::sim::storyteller::hold(world);
    {
        let runtime = world.resource_mut::<SimRuntime>();
        runtime.skipping = false;
        runtime.last = minds.counts;
        // One a rule promoted brings the crossings of the time it was away,
        // from before those the skip had met by then.
        if enacted && let Some(own) = runtime.crossings.get_mut(crossed..) {
            own.sort_by_key(|crossing| crossing.at);
        }
    }
    for &(_, entity) in &holders {
        if world.has::<crate::sim::spaces::Space>(entity)
            && let Some(mut state) = world.get_mut::<SimState>(entity).map(std::mem::take)
        {
            prune_kept(world, &mut state);
            *world.get_mut::<SimState>(entity).unwrap() = state;
        }
    }
    crate::sim::weather::world_tier(world);
    let skipped = Skipped { reached, reason };
    if let Some(queue) = world.get_resource_mut::<EventQueue<Skipped>>() {
        queue.send(skipped);
    }
    if let Some(explain) = world.get_resource::<KitExplain>() {
        explain.push(ExplainRecord::Skip(SkipRecord {
            from: now,
            reached,
            reason,
            watched,
        }));
    }
    Ok(skipped)
}

/// Each holder of `changed` takes its turn at its next event at or before
/// `limit`; `changed` emptied.
fn push_changed(
    world: &World,
    holders: &[((bool, u64), Entity)],
    places: &Places,
    tiers: &[u32],
    changed: &mut Vec<Entity>,
    limit: u64,
    heap: &mut BinaryHeap<Reverse<Turn>>,
) {
    for holder in changed.drain(..) {
        if let Some(j) = places.of(holders, holder)
            && let Some(next) = world
                .get::<SimState>(holder)
                .and_then(SimState::due)
                .filter(|&due| due <= limit)
        {
            heap.push(Reverse((next, EVENT, tiers[j], holders[j].0, j)));
        }
    }
}

/// `entity`'s tags by name.
fn tag_names(world: &World, entity: Entity) -> Vec<String> {
    world
        .get::<Tags>(entity)
        .map(|tags| tags.iter().map(str::to_owned).collect())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "../tests/sim_skip.rs"]
mod tests;
