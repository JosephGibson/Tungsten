//! Abstract mode (redo 8.9's second part, §2.9): a span of world time run
//! for a set of holders in one heap, shared by the skip and an area's
//! catch-up. Every holder's events run as the live pass's do, by world
//! time, tier and save order; a minded holder's day runs as activities
//! instead of behaviours: an advert's `using` status held for its hours or
//! until its block ends, rounded up to the grid, its stock drawn and its
//! `work` line added at the commit and ended with it. Choices fall on the
//! grid alone and commit in save order against the live reservations and
//! the stocks, a failed reservation or draw taking the next candidate; a
//! band's `choose` ends an activity at its time. An activity's end stands
//! its holder at its place's spot, and nothing else moves; the leaving ends
//! the activities still held, releases their places, makes the minds due
//! and stands each holder at its activity's spot.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

use glam::Vec2;
use tungsten_core::physics::teleport;
use tungsten_core::save::Saved;
use tungsten_core::{Entity, Floors, World, floor_of, set_floor};

use crate::ai::behaviour::{end_for_abstract, in_use, lost};
use crate::ai::mind::{Choice, Mind, OwnedChoices, entry_of, objects_in_order, rank, score_range};
use crate::ai::smart::{
    Advert, SmartObject, begin_use, end_using, end_work, leaving, release_place, reservation_of,
    reserve_at,
};
use crate::foundation::saved::order_of;
use crate::foundation::spans::{NEVER, SimState};
use crate::foundation::stats::Interrupt;
use crate::motion::drive::centre_of;
use crate::sim::clock::SimClock;
use crate::sim::pass::{
    ROUND_CHUNK, ROUND_MIN, Rounds, SimRuntime, end_status_at, ensure_table, prune_kept,
    settle_together, stamped,
};
use crate::sim::population::{Member, Population};
use crate::sim::residents::{DaySchedule, Resident, block_at, day_ms, spot};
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

/// Pops every turn of `kind` at `t` off `heap` into `out` after the one
/// already there, by tier and save order, each holder once: a round of
/// events, a decision time's ends or its choices (§2.10).
pub(crate) fn take_same(
    heap: &mut BinaryHeap<Reverse<Turn>>,
    t: u64,
    kind: u8,
    out: &mut Vec<usize>,
) {
    while let Some(&Reverse((at, of, _, _, i))) = heap.peek()
        && at == t
        && of == kind
    {
        heap.pop();
        // A holder pushed twice pops twice in a row.
        if out.last() != Some(&i) {
            out.push(i);
        }
    }
}

/// The holders of a run by slot, each with its place among them, so a
/// holder's place is a search (§2.10).
pub(crate) struct Places(Vec<(u32, usize)>);

impl Places {
    /// The places of `holders`, live entities each once.
    pub(crate) fn new(holders: &[((bool, u64), Entity)]) -> Self {
        let mut places: Vec<(u32, usize)> = holders
            .iter()
            .enumerate()
            .map(|(i, &(_, entity))| (entity.id(), i))
            .collect();
        places.sort_unstable();
        Self(places)
    }

    /// The places of those of `holders` still alive.
    pub(crate) fn living(world: &World, holders: &[((bool, u64), Entity)]) -> Self {
        let mut places: Vec<(u32, usize)> = holders
            .iter()
            .enumerate()
            .filter(|&(_, &(_, entity))| world.is_alive(entity))
            .map(|(i, &(_, entity))| (entity.id(), i))
            .collect();
        places.sort_unstable();
        Self(places)
    }

    /// `entity`'s place among `holders`, which made these places.
    pub(crate) fn of(&self, holders: &[((bool, u64), Entity)], entity: Entity) -> Option<usize> {
        let at = self
            .0
            .binary_search_by_key(&entity.id(), |&(slot, _)| slot)
            .ok()?;
        let i = self.0[at].1;
        (holders[i].1 == entity).then_some(i)
    }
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
/// lists a decision time's choices reuse.
#[derive(Default)]
pub(crate) struct Minds {
    held: Vec<Option<Minded>>,
    objects: Vec<(Entity, Vec2, (bool, u64))>,
    /// A decision time's choosers by their places among the holders, each
    /// one's place among the gathered, its owned input and its scores.
    choosing: Vec<usize>,
    slots: Vec<Option<usize>>,
    input: OwnedChoices,
    scores: Vec<Option<f64>>,
    order: Vec<(usize, f64)>,
    /// The objects the decision time's commits reserved a place on, and
    /// the holders that reserved them.
    touched: HashSet<Entity>,
    pub(crate) counts: RunCounts,
}

impl Minds {
    /// Abstract mode entered (§2.9) by `holders`, in save order, each with
    /// a mind and a time from `from` (none leaves it as it is): one
    /// mid-use keeps its advert as its activity until its status's end
    /// (with no status, its hours' once its wait for them began) or its
    /// block's, whichever is first, rounded up to the grid; with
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
            ..Self::default()
        };
        if !world.has_any::<Mind>() {
            return minds;
        }
        for i in 0..holders.len() {
            minds.enter_one(world, holders, i, from, members, heap);
        }
        minds
    }

    /// The run's holders after a storyteller's rule at `at`: one gone
    /// leaves, one that left play or lost its choice, as a behaviour loses
    /// one (its object gone, its advert's `when` failing), ends its activity
    /// there and chooses again, and each one past those it entered with
    /// enters. The holders whose events they may have moved go in `changed`.
    pub(crate) fn follow(
        &mut self,
        world: &mut World,
        holders: &[((bool, u64), Entity)],
        at: u64,
        heap: &mut BinaryHeap<Reverse<Turn>>,
        changed: &mut Vec<Entity>,
    ) {
        let known = self.held.len();
        for (i, &(_, entity)) in holders.iter().enumerate().take(known) {
            if !world.is_alive(entity) {
                self.held[i] = None;
            } else if let Some(Minded::Doing(activity)) = self.held[i]
                && let Some(choice) = activity.choice
                && (leaving(world, entity) || lost(world, entity, choice))
            {
                self.interrupted(world, holders, i, at, heap, changed);
            }
        }
        self.held.resize(holders.len(), None);
        for i in known..holders.len() {
            self.enter_one(world, holders, i, &|_, _| Some(at), false, heap);
        }
    }

    /// Abstract mode entered by the holder at `i`, as [`enter`](Self::enter)
    /// says.
    fn enter_one(
        &mut self,
        world: &mut World,
        holders: &[((bool, u64), Entity)],
        i: usize,
        from: &dyn Fn(&World, Entity) -> Option<u64>,
        members: bool,
        heap: &mut BinaryHeap<Reverse<Turn>>,
    ) {
        let (key, entity) = holders[i];
        {
            if !world.has::<Mind>(entity) {
                return;
            }
            let Some(from) = from(world, entity) else {
                return;
            };
            let keep = in_use(world, entity);
            let kept = end_for_abstract(world, entity, keep);
            let (until, serial) = match kept {
                Some((_, serial, hours)) => {
                    let end = match serial {
                        Some(serial) => world
                            .get::<SimState>(entity)
                            .and_then(|state| state.status_of(serial))
                            .map(|status| status.end),
                        // No status: the end its wait for its hours set.
                        None => hours,
                    };
                    (Some(end.unwrap_or(NEVER)), serial)
                }
                None if members => {
                    let until = world
                        .get::<Member>(entity)
                        .filter(|member| member.activity().is_some())
                        .and_then(Member::until)
                        .filter(|&until| until > from);
                    // One it does not take up is over: its next row keeps
                    // none.
                    if until.is_none()
                        && let Some(member) = world.get_mut::<Member>(entity)
                    {
                        member.clear_activity();
                    }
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
                    choice: kept.map(|(choice, ..)| choice),
                    serial,
                    ends,
                })
            } else {
                let at = after_grid(from);
                heap.push(Reverse((at, CHOOSE, 0, key, i)));
                Minded::Choosing(at)
            };
            self.held[i] = Some(state);
        }
    }

    /// The turns of `kind` at `t` of the holders at `batch`, by save
    /// order: activities' ends, or a decision time's choices; a stale one,
    /// its activity ended or its choice moved, does nothing. The holders
    /// whose events they may have moved go in `changed`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn turns(
        &mut self,
        world: &mut World,
        holders: &[((bool, u64), Entity)],
        kind: u8,
        t: u64,
        batch: &[usize],
        heap: &mut BinaryHeap<Reverse<Turn>>,
        changed: &mut Vec<Entity>,
    ) {
        if kind == CHOOSE {
            self.choose_at(world, holders, t, batch, heap, changed);
            return;
        }
        for &i in batch {
            let Some(Minded::Doing(activity)) = self.held.get(i).copied().flatten() else {
                continue;
            };
            if activity.ends != t {
                continue;
            }
            let (key, entity) = holders[i];
            stamped(world, t, |world| end_activity(world, entity, activity));
            changed.push(entity);
            changed.extend(activity.choice.map(|choice| choice.object));
            self.held[i] = Some(Minded::Choosing(t));
            heap.push(Reverse((t, CHOOSE, 0, key, i)));
        }
    }

    /// The holders at `batch` still choosing at decision time `t` choose
    /// (§2.10): settled and gathered under the stamp in save order, their
    /// candidates scored on the system workers, then committed in save
    /// order, each candidate on an object an earlier commit reserved read
    /// again first, so every worker count gives the serial result. One
    /// that commits holds its activity; the rest choose a grid step on.
    fn choose_at(
        &mut self,
        world: &mut World,
        holders: &[((bool, u64), Entity)],
        t: u64,
        batch: &[usize],
        heap: &mut BinaryHeap<Reverse<Turn>>,
        changed: &mut Vec<Entity>,
    ) {
        self.choosing.clear();
        for &i in batch {
            if self.held.get(i).copied().flatten() == Some(Minded::Choosing(t)) {
                self.choosing.push(i);
            }
        }
        if self.choosing.is_empty() {
            return;
        }
        let entities: Vec<Entity> = self.choosing.iter().map(|&i| holders[i].1).collect();
        stamped(world, t, |world| self.gather(world, &entities, t));
        self.score(world);
        self.touched.clear();
        for n in 0..self.choosing.len() {
            let i = self.choosing[n];
            let (key, entity) = holders[i];
            self.counts.choices += 1;
            let chosen = self.slots[n].and_then(|slot| {
                stamped(world, t, |world| self.commit(world, entity, key.1, t, slot))
            });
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

    /// Settles each of `entities` at `t`, then gathers its choice as
    /// abstract mode reads it, under the stamp: its candidates within its
    /// search of its block's place, else of where it stands. Each one's
    /// place among the gathered goes in `slots`, none without its mind's
    /// entry or a centre.
    fn gather(&mut self, world: &mut World, entities: &[Entity], t: u64) {
        for &entity in entities {
            crate::sim::settle(world, entity);
        }
        objects_in_order(world, &mut self.objects);
        self.input.clear();
        self.slots.clear();
        for &entity in entities {
            let slot = (|| {
                let mind = world.get::<Mind>(entity)?;
                let entry = entry_of(world, mind)?;
                let centre = place_centre(world, mind, t).or_else(|| centre_of(world, entity))?;
                self.input
                    .gather(world, entity, mind, entry, centre, t, &self.objects)
            })();
            self.slots.push(slot);
        }
    }

    /// The gathered candidates scored on the system workers, a pure read
    /// of the owned input, in chunks of [`ROUND_CHUNK`].
    fn score(&mut self, world: &mut World) {
        let input = std::mem::take(&mut self.input);
        let len = input.candidates.len();
        self.scores.clear();
        self.input = tungsten_core::workers::map(
            world,
            input,
            len,
            ROUND_CHUNK,
            ROUND_MIN,
            &mut self.scores,
            score_range,
        );
    }

    /// `entity`'s commit at `t` of its gathered choice `slot`, under the
    /// stamp: each candidate on an object an earlier commit reserved read
    /// again, the rest ranked as a live choice ranks them and committed in
    /// rank order, a full place or a short stock taking the next. Its
    /// activity, or none.
    fn commit(
        &mut self,
        world: &mut World,
        entity: Entity,
        key: u64,
        t: u64,
        slot: usize,
    ) -> Option<Activity> {
        let range = self.input.ranges[slot].clone();
        if !self.touched.is_empty() {
            for at in range.clone() {
                if self
                    .touched
                    .contains(&self.input.candidates[at].choice.object)
                {
                    self.scores[at] = self.input.rescore(world, at, self.scores[at]);
                }
            }
        }
        self.order.clear();
        let scores = &self.scores;
        self.order
            .extend(range.filter_map(|at| scores[at].map(|score| (at, score))));
        let count = world.get::<Mind>(entity)?.run.choices;
        rank(world, key, count, &mut self.order);
        if let Some(mind) = world.get_mut::<Mind>(entity) {
            mind.run.choices = count + 1;
        }
        for at in 0..self.order.len() {
            let (index, score) = self.order[at];
            let candidate = self.input.candidates[index];
            if score <= 0.0 || !candidate.free || candidate.choice.square.is_some() {
                continue;
            }
            let choice = candidate.choice;
            let advert = usize::from(choice.advert);
            if reserve_at(world, choice.object, advert, entity, false).is_none() {
                continue;
            }
            // Its object's places and stock, and the holder itself as
            // another's candidate (a meeting's side, its `when`).
            self.touched.insert(choice.object);
            self.touched.insert(entity);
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

    /// `entity`'s choice at `t` alone, as a decision time of one makes it,
    /// under the stamp.
    #[cfg(test)]
    fn choose(&mut self, world: &mut World, entity: Entity, key: u64, t: u64) -> Option<Activity> {
        self.gather(world, &[entity], t);
        self.score(world);
        self.touched.clear();
        let slot = self.slots[0]?;
        self.commit(world, entity, key, t, slot)
    }
}

/// Ends `activity` of `entity`: its status, its work and its place, at
/// whose spot it then stands, as a holder ends an activity where it held
/// it; under a [`Floors`] table on the floor of the object whose advert
/// holds the spot while it lives (redo 8.13).
fn end_activity(world: &mut World, entity: Entity, activity: Activity) {
    if let Some(serial) = activity.serial {
        end_using(world, entity, serial);
    }
    end_work(world, entity);
    if activity.choice.is_some() {
        if let Some(reservation) = reservation_of(world, entity) {
            teleport(world, entity, reservation.spot());
            let object = reservation.object();
            if world.has_resource::<Floors>() && world.is_alive(object) {
                let floor = floor_of(world, object);
                set_floor(world, entity, floor);
            }
        }
        release_place(world, entity);
    } else if let Some(member) = world.get_mut::<Member>(entity) {
        // A row's kept activity ends with it: its next row keeps none.
        member.clear_activity();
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

/// World time now, once the clock has started; inside a storyteller's rule
/// the time its changes land at.
fn started_now(world: &World) -> Option<u64> {
    let now = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)?;
    let stamp = world
        .get_resource::<SimRuntime>()
        .and_then(|runtime| runtime.stamp);
    Some(stamp.unwrap_or(now))
}

/// Holder `entity` arrived, promoted from a row it left at `departed`: a
/// catch-up runs it from there. Inside a storyteller's rule it runs at
/// once, so what the rule does to it comes after the time it was away, and
/// two the rule promotes each live theirs without the other; one an area's
/// load brings waits for the area's own.
pub(crate) fn arrived(world: &mut World, entity: Entity, departed: u64) {
    if !world.has_resource::<SimRuntime>() {
        world.insert_resource(SimRuntime::default());
    }
    world
        .resource_mut::<SimRuntime>()
        .arrivals
        .push((entity, departed));
    let loading = world
        .get::<Saved>(entity)
        .and_then(Saved::area)
        .zip(world.get_resource::<Population>())
        .is_some_and(|(area, table)| table.to_catch_up(area).is_some());
    if !loading && crate::sim::storyteller::enacting(world) {
        catch_up_at_once(world);
    }
}

/// The catch-up of area `area` at its load (A13, §2.9): every sim holder
/// of the area run in abstract mode from its departure to now, a promoted
/// row from its own, a resident from its row's, the area's restored
/// holders from the area's, a minded one choosing from the first grid
/// time after it; then each stands at its activity's spot. A holder with
/// no departure is left to the live pass: a row's holder first promoted
/// by this load, and the area's own once a catch-up has run them from its
/// last unload, which a save taken after it keeps.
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
    // The area's own left with it, once: a catch-up that ran since, before
    // a save or in this run, leaves them to the live pass.
    let left = world
        .get_resource::<Population>()
        .and_then(|table| table.to_catch_up(area));
    // A row's holder not yet started was first promoted by this load: it
    // never left, and is the live pass's.
    let fresh: Vec<Entity> = holders
        .iter()
        .map(|&(_, entity)| entity)
        .filter(|&entity| {
            left.is_some()
                && (world.has::<Member>(entity) || world.has::<Resident>(entity))
                && world
                    .get::<SimState>(entity)
                    .is_some_and(|state| !state.started)
        })
        .collect();
    let from = |_: &World, entity: Entity| {
        arrivals
            .iter()
            .find(|&&(arrived, _)| arrived == entity)
            .map(|&(_, at)| at)
            .or_else(|| left.filter(|_| !fresh.contains(&entity)))
    };
    run(world, holders, &from, true, now);
    if let Some(table) = world.get_resource_mut::<Population>() {
        table.caught_up(area);
    }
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

/// [`catch_up_arrivals`] with no pass before it, as a skip begins or a
/// storyteller's rule runs: every other holder's pending change first, at
/// its own time, since the run marks what they used at an earlier one.
pub(crate) fn catch_up_at_once(world: &mut World) {
    let away: Vec<Entity> = world
        .get_resource::<SimRuntime>()
        .map(|runtime| runtime.arrivals.iter().map(|&(entity, _)| entity).collect())
        .unwrap_or_default();
    if away.is_empty() {
        return;
    }
    let order = order_of(world);
    let mut others: Vec<Entity> = world
        .query::<(Entity, &SimState)>()
        .map(|(entity, _)| entity)
        .filter(|entity| !away.contains(entity))
        .collect();
    others.sort_by_cached_key(|&other| (tier_of(world, other), order.key(other)));
    let others: Vec<Option<Entity>> = others.into_iter().map(Some).collect();
    settle_together(world, &others);
    catch_up_arrivals(world);
}

/// Runs `holders` in abstract mode to `now` (§2.9): their events by world
/// time, tier and save order, each minded one's activities and choices
/// from its time by `from`, a choice or an end at `now` left to the
/// leaving; then the leaving. No cue plays, as in a skip; a skip that runs
/// them itself is left the wakes they raised.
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
    // An area's spaces, loaded since the last membership pass, are in the
    // index before they run: their parents, their tiers, the space at a
    // point.
    crate::sim::spaces::refresh_index(world);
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
    // The interrupts a settle raised since the last pass wait here: a mind
    // this run enters takes its own below, and any other holder's is the
    // next pass's to drain.
    let (mut pending, skipping) = {
        let runtime = world.resource_mut::<SimRuntime>();
        runtime.marked.clear();
        (
            std::mem::take(&mut runtime.interrupts),
            std::mem::replace(&mut runtime.skipping, true),
        )
    };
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
    let places = Places::new(&holders);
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
    pending.retain(|&(holder, at, interrupt)| {
        let Some(j) = places
            .of(&holders, holder)
            .filter(|&j| minds.held.get(j).is_some_and(Option::is_some))
        else {
            return true;
        };
        if interrupt == Interrupt::Wake {
            return skipping;
        }
        // Never before the time its abstract mode begins at.
        let at = from(world, holder).map_or(at, |left| at.max(left));
        minds.interrupted(world, &holders, j, at, &mut heap, &mut changed);
        false
    });
    let mut batch: Vec<usize> = Vec::new();
    let mut ran: Vec<usize> = Vec::new();
    let mut raised: Vec<(Entity, u64, Interrupt)> = Vec::new();
    let mut rounds = Rounds::default();
    while let Some(Reverse((t, kind, _, _, i))) = heap.pop() {
        if t > now {
            break;
        }
        // An end runs alone, the events it moved before the next end at
        // its time, as before rounds; events and choices run together.
        batch.clear();
        batch.push(i);
        if kind != END {
            take_same(&mut heap, t, kind, &mut batch);
        }
        if kind == EVENT {
            // A round (§2.10): each holder's event at `t` by tier and save
            // order, the next events solved on the workers; then the
            // interrupts its events raised, in turn.
            ran.clear();
            for &j in &batch {
                if due_of(world, j, u64::MAX) != Some(t) {
                    continue;
                }
                rounds.event(world, holders[j].1, t);
                minds.counts.events += 1;
                ran.push(j);
                let runtime = world.resource_mut::<SimRuntime>();
                raised.append(&mut runtime.interrupts);
                changed.append(&mut runtime.marked);
            }
            rounds.finish(world);
            for (holder, at, interrupt) in raised.drain(..) {
                if interrupt == Interrupt::Wake {
                    if skipping {
                        pending.push((holder, at, interrupt));
                    }
                } else if let Some(j) = places.of(&holders, holder) {
                    minds.interrupted(world, &holders, j, at, &mut heap, &mut changed);
                }
            }
            for &j in &ran {
                if let Some(next) = due_of(world, j, now) {
                    heap.push(Reverse((next, EVENT, tiers[j], holders[j].0, j)));
                }
            }
        } else if t < now {
            minds.turns(world, &holders, kind, t, &batch, &mut heap, &mut changed);
        }
        for entity in changed.drain(..) {
            if let Some(j) = places.of(&holders, entity)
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
    // A skip whose rule brought them goes on.
    runtime.skipping = skipping;
    runtime.last = minds.counts;
    // Those kept, ahead of what the run raised after them.
    let raised = std::mem::replace(&mut runtime.interrupts, pending);
    runtime.interrupts.extend(raised);
    minds.counts
}

#[cfg(test)]
#[path = "../tests/sim_activity.rs"]
pub(crate) mod tests;
