//! Abstract mode (redo 8.9's second part, §2.9): a span of world time run
//! for a set of holders in one heap, shared by the skip and an area's
//! catch-up. Every holder's events run as the live pass's do, by world
//! time, tier and save order; a minded holder's day runs as activities
//! instead of behaviours: an advert's `using` status held for its hours or
//! until its block ends, rounded up to the grid, its stock drawn and its
//! `work` line added at the commit and ended with it. Choices fall on the
//! grid alone and commit in save order against the live reservations and
//! the stocks, a failed reservation or draw taking the next candidate; a
//! band's `choose` ends an activity at its time. Nothing moves until the
//! leaving, which ends the activities, releases their places, makes the
//! minds due and stands each holder at its activity's spot.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use glam::Vec2;
use tungsten_core::physics::teleport;
use tungsten_core::save::Saved;
use tungsten_core::{Entity, World};

use crate::ai::behaviour::{end_for_abstract, in_use};
use crate::ai::mind::{
    Candidate, Choice, Mind, Scorer, candidates, entry_of, objects_in_order, ranked,
};
use crate::ai::smart::{
    Advert, SmartObject, begin_use, end_using, end_work, release_place, reservation_of, reserve_at,
};
use crate::foundation::saved::order_of;
use crate::foundation::spans::{NEVER, SimState};
use crate::foundation::stats::Interrupt;
use crate::motion::drive::centre_of;
use crate::sim::clock::SimClock;
use crate::sim::pass::{SimRuntime, end_status_at, ensure_table, prune_kept, run_event, stamped};
use crate::sim::population::{Member, Population};
use crate::sim::residents::{DaySchedule, block_at, day_ms, spot};
use crate::sim::spaces::{Space, tier_of};
use crate::story::travel::destination;

/// The grid abstract choices fall on: five world minutes.
pub(crate) const GRID_MS: u64 = 5 * 60_000;

/// A holder's event: its span ends and crossings.
pub(crate) const EVENT: u8 = 0;
/// An activity's end.
pub(crate) const END: u8 = 1;
/// A minded holder's choice.
pub(crate) const CHOOSE: u8 = 2;

/// A turn of a skip's or a catch-up's heap: its world time, its kind (an
/// event before an end before a choice at one time), its tier, its save
/// order and its holder's place among the holders.
pub(crate) type Turn = (u64, u8, u32, (bool, u64), usize);

/// What a skip or a catch-up ran (redo 8.9's second part, §2.9): its
/// holders' events, its choices and the choices that committed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct RunCounts {
    pub(crate) events: u64,
    pub(crate) choices: u64,
    pub(crate) commits: u64,
}

/// The first grid time after `t`.
pub(crate) fn after_grid(t: u64) -> u64 {
    (t / GRID_MS).saturating_add(1).saturating_mul(GRID_MS)
}

/// `t` rounded up to the grid.
pub(crate) fn grid_ceil(t: u64) -> u64 {
    t.div_ceil(GRID_MS).saturating_mul(GRID_MS)
}

/// An activity (§2.9): the choice it holds a place of, none for a member's
/// kept at its promotion; its `using` status; the grid time it ends at.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Activity {
    choice: Option<Choice>,
    serial: Option<u64>,
    ends: u64,
}

/// A minded holder in abstract mode: its activity, or the grid time it
/// chooses at.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Minded {
    Doing(Activity),
    Choosing(u64),
}

/// The minded holders of a run, by their place among its holders, and the
/// lists a choice reuses.
pub(crate) struct Minds {
    held: Vec<Option<Minded>>,
    objects: Vec<(Entity, Vec2, (bool, u64))>,
    candidates: Vec<Candidate>,
    order: Vec<(usize, f64)>,
    pub(crate) counts: RunCounts,
}

impl Minds {
    /// Abstract mode entered (§2.9) by `holders`, in save order, each with
    /// a mind and a time from `from` (none leaves it as it is): one
    /// mid-use keeps its advert as its activity until its status's end or
    /// its block's, whichever is first, rounded up to the grid; with
    /// `members`, a member promoted mid-activity keeps its activity until
    /// its end; any other's behaviour ends and it chooses at the first grid
    /// time after its time.
    pub(crate) fn enter(
        world: &mut World,
        holders: &[((bool, u64), Entity)],
        from: &dyn Fn(&World, Entity) -> Option<u64>,
        members: bool,
        heap: &mut BinaryHeap<Reverse<Turn>>,
    ) -> Self {
        let mut minds = Self {
            held: vec![None; holders.len()],
            objects: Vec::new(),
            candidates: Vec::new(),
            order: Vec::new(),
            counts: RunCounts::default(),
        };
        if !world.has_any::<Mind>() {
            return minds;
        }
        for (i, &(key, entity)) in holders.iter().enumerate() {
            if !world.has::<Mind>(entity) {
                continue;
            }
            let Some(from) = from(world, entity) else {
                continue;
            };
            let keep = in_use(world, entity);
            let kept = end_for_abstract(world, entity, keep);
            let (until, serial) = match kept {
                Some((_, serial)) => (
                    Some(
                        serial
                            .and_then(|serial| {
                                world
                                    .get::<SimState>(entity)?
                                    .status_of(serial)
                                    .map(|status| status.end)
                            })
                            .unwrap_or(NEVER),
                    ),
                    serial,
                ),
                None if members => {
                    let until = world
                        .get::<Member>(entity)
                        .filter(|member| member.activity().is_some())
                        .and_then(Member::until)
                        .filter(|&until| until > from);
                    // The row's use's status, whose end its activity's
                    // `until` is (§2.8): ended with the activity.
                    let serial = until.and_then(|until| {
                        world
                            .get::<SimState>(entity)?
                            .statuses
                            .iter()
                            .find(|status| status.end == until)
                            .map(|status| status.serial)
                    });
                    (until, serial)
                }
                None => (None, None),
            };
            let state = if let Some(until) = until {
                let end = block_end(world, entity, from).map_or(until, |block| block.min(until));
                let ends = if end == NEVER {
                    after_grid(from)
                } else {
                    grid_ceil(end.max(from.saturating_add(1)))
                };
                heap.push(Reverse((ends, END, 0, key, i)));
                Minded::Doing(Activity {
                    choice: kept.map(|(choice, _)| choice),
                    serial,
                    ends,
                })
            } else {
                let at = after_grid(from);
                heap.push(Reverse((at, CHOOSE, 0, key, i)));
                Minded::Choosing(at)
            };
            minds.held[i] = Some(state);
        }
        minds
    }

    /// Runs turn `kind` of the holder at `i` at `t`, an activity's end or a
    /// choice; a stale one, its activity ended or its choice moved, does
    /// nothing. The holders whose events it may have moved go in `changed`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn turn(
        &mut self,
        world: &mut World,
        holders: &[((bool, u64), Entity)],
        kind: u8,
        t: u64,
        i: usize,
        heap: &mut BinaryHeap<Reverse<Turn>>,
        changed: &mut Vec<Entity>,
    ) {
        let Some(state) = self.held.get(i).copied().flatten() else {
            return;
        };
        let (key, entity) = holders[i];
        match (kind, state) {
            (END, Minded::Doing(activity)) if activity.ends == t => {
                stamped(world, t, |world| end_activity(world, entity, activity));
                changed.push(entity);
                changed.extend(activity.choice.map(|choice| choice.object));
                self.held[i] = Some(Minded::Choosing(t));
                heap.push(Reverse((t, CHOOSE, 0, key, i)));
            }
            (CHOOSE, Minded::Choosing(at)) if at == t => {
                self.counts.choices += 1;
                let chosen = stamped(world, t, |world| self.choose(world, entity, key.1, t));
                if let Some(activity) = chosen {
                    self.counts.commits += 1;
                    changed.push(entity);
                    changed.extend(activity.choice.map(|choice| choice.object));
                    heap.push(Reverse((activity.ends, END, 0, key, i)));
                    self.held[i] = Some(Minded::Doing(activity));
                } else {
                    let next = t.saturating_add(GRID_MS);
                    heap.push(Reverse((next, CHOOSE, 0, key, i)));
                    self.held[i] = Some(Minded::Choosing(next));
                }
            }
            _ => {}
        }
    }

    /// The holder at `i` entered a band asking it to choose at `t`: its
    /// activity ends there and it chooses at the grid time at or after
    /// `t`; nothing for one already choosing.
    pub(crate) fn interrupted(
        &mut self,
        world: &mut World,
        holders: &[((bool, u64), Entity)],
        i: usize,
        t: u64,
        heap: &mut BinaryHeap<Reverse<Turn>>,
        changed: &mut Vec<Entity>,
    ) {
        let Some(Some(Minded::Doing(activity))) = self.held.get(i).copied() else {
            return;
        };
        let (key, entity) = holders[i];
        stamped(world, t, |world| end_activity(world, entity, activity));
        changed.push(entity);
        changed.extend(activity.choice.map(|choice| choice.object));
        let at = grid_ceil(t);
        heap.push(Reverse((at, CHOOSE, 0, key, i)));
        self.held[i] = Some(Minded::Choosing(at));
    }

    /// Abstract mode left at `at` (§2.9): each activity ended there and its
    /// place released, its holder standing at the place's spot; every mind
    /// due at its next pass.
    pub(crate) fn leave(&mut self, world: &mut World, holders: &[((bool, u64), Entity)], at: u64) {
        for (i, state) in self.held.iter_mut().enumerate() {
            let Some(state) = state.take() else {
                continue;
            };
            let entity = holders[i].1;
            if let Minded::Doing(activity) = state {
                stamped(world, at, |world| end_activity(world, entity, activity));
            }
            if let Some(mind) = world.get_mut::<Mind>(entity) {
                mind.run.due = true;
            }
        }
    }

    /// `entity`'s choice at `t`, under the stamp: settled to `t`, its
    /// candidates within its search of its block's place (else of where it
    /// stands) scored as abstract mode reads them, then committed in rank
    /// order, a full place or a short stock taking the next. Its activity,
    /// or none.
    fn choose(&mut self, world: &mut World, entity: Entity, key: u64, t: u64) -> Option<Activity> {
        crate::sim::settle(world, entity);
        objects_in_order(world, &mut self.objects);
        let count = {
            let mind = world.get::<Mind>(entity)?;
            let entry = entry_of(world, mind)?;
            let centre = place_centre(world, mind, t).or_else(|| centre_of(world, entity))?;
            let scorer = Scorer::at_time(world, entity, mind, entry, centre, t)?;
            candidates(&scorer, &self.objects, None, &[], &mut self.candidates);
            let count = mind.run.choices;
            ranked(world, &self.candidates, 0.0, key, count, &mut self.order);
            count
        };
        if let Some(mind) = world.get_mut::<Mind>(entity) {
            mind.run.choices = count + 1;
        }
        for at in 0..self.order.len() {
            let (index, score) = self.order[at];
            let candidate = self.candidates[index];
            if score <= 0.0 || !candidate.free || candidate.choice.square.is_some() {
                continue;
            }
            let choice = candidate.choice;
            let advert = usize::from(choice.advert);
            if reserve_at(world, choice.object, advert, entity, false).is_none() {
                continue;
            }
            match begin_use(world, entity, choice.object, advert) {
                Ok(serial) => {
                    let ends = activity_end(world, entity, choice, t);
                    if let Some(serial) = serial {
                        end_status_at(world, entity, serial, ends);
                    }
                    return Some(Activity {
                        choice: Some(choice),
                        serial,
                        ends,
                    });
                }
                Err(_) => {
                    release_place(world, entity);
                }
            }
        }
        None
    }
}

/// Ends `activity` of `entity`: its status, its work and its place, at
/// whose spot it then stands, as a holder ends an activity where it held
/// it.
fn end_activity(world: &mut World, entity: Entity, activity: Activity) {
    if let Some(serial) = activity.serial {
        end_using(world, entity, serial);
    }
    end_work(world, entity);
    if activity.choice.is_some() {
        if let Some(spot) = reservation_of(world, entity).map(|reservation| reservation.spot()) {
            teleport(world, entity, spot);
        }
        release_place(world, entity);
    }
}

/// When an activity of `choice` committed at `t` ends: its advert's hours
/// or its block's end, whichever is first, rounded up to the grid, at
/// least one grid step on.
fn activity_end(world: &World, entity: Entity, choice: Choice, t: u64) -> u64 {
    let hours = world
        .get::<SmartObject>(choice.object)
        .and_then(|smart| smart.adverts().get(usize::from(choice.advert)))
        .map_or(0.0, Advert::hours);
    let by_hours = (hours > 0.0)
        .then(|| t.saturating_add((f64::from(hours) * hour_ms(world) as f64).round() as u64));
    let end = match (by_hours, block_end(world, entity, t)) {
        (Some(hours), Some(block)) => hours.min(block),
        (hours, block) => hours.or(block).unwrap_or(t),
    };
    grid_ceil(end).max(t.saturating_add(GRID_MS))
}

/// World milliseconds in a calendar hour.
fn hour_ms(world: &World) -> u64 {
    crate::sim::pass::hour_ms(world).unwrap_or(3_600_000)
}

/// When `entity`'s schedule block at `t` ends; none without a schedule.
fn block_end(world: &World, entity: Entity, t: u64) -> Option<u64> {
    let schedule = world.get::<Mind>(entity)?.schedule()?;
    let day = world
        .get_resource::<tungsten_core::DataRegistry>()?
        .get::<DaySchedule>(schedule)?;
    Some(day.next_change(t, day_ms(world)))
}

/// The spot of the place `mind`'s block names at `t`, in a loaded room.
fn place_centre(world: &World, mind: &Mind, t: u64) -> Option<Vec2> {
    let block = block_at(world, mind.schedule()?, t)?;
    let (room, place) = destination(block.at())?;
    spot(world, room, place)
}

/// World time now, once the clock has started.
fn started_now(world: &World) -> Option<u64> {
    world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)
}

/// Holder `entity` arrived, promoted from a row it left at `departed`: a
/// catch-up runs it from there.
pub(crate) fn arrived(world: &mut World, entity: Entity, departed: u64) {
    if !world.has_resource::<SimRuntime>() {
        world.insert_resource(SimRuntime::default());
    }
    world
        .resource_mut::<SimRuntime>()
        .arrivals
        .push((entity, departed));
}

/// The catch-up of area `area` at its load (A13, §2.9): every sim holder
/// of the area run in abstract mode from its departure to now, a promoted
/// row from its own, a resident from its row's, the area's restored
/// holders from the area's, a minded one choosing from the first grid
/// time after it; then each stands at its activity's spot. A holder with
/// no departure is left to the live pass.
pub(crate) fn catch_up_area(world: &mut World, area: &str) {
    if !world.has_any::<SimState>() {
        return;
    }
    let Some(now) = started_now(world) else {
        return;
    };
    // The area's arrivals; another area's wait for its own catch-up.
    let pending = world
        .get_resource_mut::<SimRuntime>()
        .map(|runtime| std::mem::take(&mut runtime.arrivals))
        .unwrap_or_default();
    let (arrivals, rest): (Vec<_>, Vec<_>) = pending.into_iter().partition(|&(entity, _)| {
        world
            .get::<Saved>(entity)
            .is_some_and(|saved| saved.area() == Some(area))
    });
    if !rest.is_empty() {
        world.resource_mut::<SimRuntime>().arrivals.extend(rest);
    }
    let order = order_of(world);
    let holders: Vec<((bool, u64), Entity)> = world
        .query::<(Entity, &SimState, &Saved)>()
        .filter(|(_, _, saved)| saved.area() == Some(area))
        .map(|(entity, ..)| (order.key(entity), entity))
        .collect();
    let left = world
        .get_resource::<Population>()
        .and_then(|table| table.departed(area));
    let from = |_: &World, entity: Entity| {
        arrivals
            .iter()
            .find(|&&(arrived, _)| arrived == entity)
            .map(|&(_, at)| at)
            .or(left)
    };
    run(world, holders, &from, true, now);
}

/// The catch-up of the holders promoted live since the last one (a
/// resident its block brought into a loaded room): each run from its
/// departure to now.
pub(crate) fn catch_up_arrivals(world: &mut World) {
    let Some(runtime) = world.get_resource_mut::<SimRuntime>() else {
        return;
    };
    if runtime.arrivals.is_empty() {
        return;
    }
    let arrivals = std::mem::take(&mut runtime.arrivals);
    let Some(now) = started_now(world) else {
        return;
    };
    let order = order_of(world);
    let holders: Vec<((bool, u64), Entity)> = arrivals
        .iter()
        .filter(|&&(entity, _)| world.has::<SimState>(entity))
        .map(|&(entity, _)| (order.key(entity), entity))
        .collect();
    let from = |_: &World, entity: Entity| {
        arrivals
            .iter()
            .find(|&&(arrived, _)| arrived == entity)
            .map(|&(_, at)| at)
    };
    run(world, holders, &from, false, now);
}

/// Runs `holders` in abstract mode to `now` (§2.9): their events by world
/// time, tier and save order, each minded one's activities and choices
/// from its time by `from`, a choice or an end at `now` left to the
/// leaving; then the leaving. No cue plays, as in a skip.
fn run(
    world: &mut World,
    mut holders: Vec<((bool, u64), Entity)>,
    from: &dyn Fn(&World, Entity) -> Option<u64>,
    members: bool,
    now: u64,
) -> RunCounts {
    if holders.is_empty() {
        return RunCounts::default();
    }
    holders.sort_unstable_by_key(|&(key, _)| key);
    ensure_table(world);
    if !world.has_resource::<SimRuntime>() {
        world.insert_resource(SimRuntime::default());
    }
    // A holder not started, one this load made, starts now as the live
    // pass would start it, never at time 0.
    for &(_, entity) in &holders {
        if world
            .get::<SimState>(entity)
            .is_some_and(|state| !state.started)
        {
            crate::sim::settle(world, entity);
        }
    }
    {
        let runtime = world.resource_mut::<SimRuntime>();
        runtime.skipping = true;
        runtime.interrupts.clear();
        runtime.marked.clear();
    }
    let tiers: Vec<u32> = holders
        .iter()
        .map(|&(_, entity)| tier_of(world, entity))
        .collect();
    let due_of = |world: &World, i: usize, limit: u64| {
        world
            .get::<SimState>(holders[i].1)
            .and_then(SimState::due)
            .filter(|&due| due <= limit)
    };
    let place_of = |entity: Entity| holders.iter().position(|&(_, held)| held == entity);
    let mut heap: BinaryHeap<Reverse<Turn>> = BinaryHeap::new();
    // The minds entered first, so each due is read after what their ends
    // moved.
    let mut minds = Minds::enter(world, &holders, from, members, &mut heap);
    world.resource_mut::<SimRuntime>().marked.clear();
    for i in 0..holders.len() {
        if let Some(due) = due_of(world, i, now) {
            heap.push(Reverse((due, EVENT, tiers[i], holders[i].0, i)));
        }
    }
    let mut changed: Vec<Entity> = Vec::new();
    while let Some(Reverse((t, kind, tier, key, i))) = heap.pop() {
        if t > now {
            break;
        }
        if kind == EVENT {
            if due_of(world, i, u64::MAX) != Some(t) {
                continue;
            }
            run_event(world, holders[i].1, t, None);
            minds.counts.events += 1;
            let raised = std::mem::take(&mut world.resource_mut::<SimRuntime>().interrupts);
            for (holder, at, interrupt) in raised {
                if interrupt == Interrupt::Choose
                    && let Some(j) = place_of(holder)
                {
                    minds.interrupted(world, &holders, j, at, &mut heap, &mut changed);
                }
            }
            if let Some(next) = due_of(world, i, now) {
                heap.push(Reverse((next, EVENT, tier, key, i)));
            }
            let marked = std::mem::take(&mut world.resource_mut::<SimRuntime>().marked);
            changed.extend(marked);
        } else if t < now {
            minds.turn(world, &holders, kind, t, i, &mut heap, &mut changed);
        }
        for entity in changed.drain(..) {
            if let Some(j) = place_of(entity)
                && let Some(next) = due_of(world, j, now)
            {
                heap.push(Reverse((next, EVENT, tiers[j], holders[j].0, j)));
            }
        }
    }
    minds.leave(world, &holders, now);
    for &(_, entity) in &holders {
        if world.has::<Space>(entity)
            && let Some(mut state) = world.get_mut::<SimState>(entity).map(std::mem::take)
        {
            prune_kept(world, &mut state);
            *world.get_mut::<SimState>(entity).unwrap() = state;
        }
    }
    let runtime = world.resource_mut::<SimRuntime>();
    runtime.skipping = false;
    runtime.last = minds.counts;
    minds.counts
}

#[cfg(test)]
#[path = "../tests/sim_activity.rs"]
pub(crate) mod tests;
