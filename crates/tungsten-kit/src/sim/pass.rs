//! The span pass (redo 8.9): each holder's events processed in world-time
//! order, each at its own time, within a budget a step, and the calls the
//! set's code makes around a holder's inputs: [`settle`] before it changes
//! them, a mark after, [`add_delta`] for a write to a base the sim owns.

use tungsten_core::{Entity, Saved, World};

use crate::foundation::lines::Read;
use crate::foundation::saved::order_of;
use crate::foundation::spans::{HeldSpan, Motion, NEVER, SimState, Span};
use crate::foundation::stats::{Amount, Dynamic, StatId, Stats, declarations, value_f64};
use crate::foundation::tags::Tags;
use crate::sim::SimSettings;
use crate::sim::clock::SimClock;

/// [`SimPlugin`](super::SimPlugin)'s pass, after [`SIM_CLOCK`](super::SIM_CLOCK)
/// and before [`STATS_APPLY`](crate::STATS_APPLY).
pub const SIM_PASS: &str = "sim_pass";

/// One input of a dynamic: a fixed number, or a stat read in the holder's
/// context and clamped to its bounds (the holder's own, else the declared).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Input {
    Number(f64),
    Stat { id: StatId, min: f64, max: f64 },
}

/// A dynamic stat's motion, its inputs compiled.
#[derive(Debug, Clone, Copy, PartialEq)]
enum CompiledMotion {
    Rate(Input),
    Toward {
        target: Input,
        up: Input,
        down: Input,
    },
    Approach {
        target: Input,
        k: Input,
    },
}

/// One declared dynamic stat, compiled.
#[derive(Debug, Clone, PartialEq)]
struct Compiled {
    id: StatId,
    name: Box<str>,
    motion: CompiledMotion,
}

/// The `stats` kind's dynamics compiled by ID, rebuilt when the
/// declarations change: a World resource the pass and a settle read.
#[derive(Debug, Default)]
pub(crate) struct SimTable {
    /// A hash of the declarations it was built from.
    fingerprint: Option<u64>,
    /// By ID.
    dynamics: Vec<Compiled>,
}

impl SimTable {
    /// The compiled dynamic of the stat whose ID is `id`.
    fn find(&self, id: StatId) -> Option<&Compiled> {
        self.dynamics
            .binary_search_by_key(&id, |compiled| compiled.id)
            .ok()
            .map(|at| &self.dynamics[at])
    }
}

/// The guard of a holder in process: the pass's own work on it settles and
/// marks nothing, so live play re-anchors no span a skip would not.
#[derive(Debug, Default)]
pub(crate) struct SimRuntime {
    pub(crate) in_process: Option<Entity>,
}

/// An FNV-1a 64 fold, for the declarations' fingerprint.
fn fold(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The declarations' fingerprint: every declared name, clamp and dynamic.
fn fingerprint(world: &World) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    for (name, decl) in declarations(world) {
        hash = fold(hash, name.as_bytes());
        hash = fold(hash, &decl.min.to_bits().to_le_bytes());
        hash = fold(hash, &decl.max.to_bits().to_le_bytes());
        if let Some(dynamic) = &decl.dynamic {
            let kind: &[u8] = match dynamic {
                Dynamic::Rate(_) => b"r",
                Dynamic::Toward { .. } => b"t",
                Dynamic::Approach { .. } => b"a",
            };
            hash = fold(hash, kind);
            let amounts: [Option<&Amount>; 2] = match dynamic {
                Dynamic::Rate(_) => [None, None],
                Dynamic::Toward { up, down, .. } => [Some(up), Some(down)],
                Dynamic::Approach { rate, .. } => [Some(rate), None],
            };
            for input in dynamic.inputs() {
                hash = fold(hash, input.as_bytes());
            }
            for amount in amounts.into_iter().flatten() {
                if let Amount::Number(value) = amount {
                    hash = fold(hash, &value.to_bits().to_le_bytes());
                }
            }
        }
        hash = fold(hash, b";");
    }
    hash
}

/// `amount` compiled: a number, or the stat with its declared bounds.
fn compile_amount(world: &World, amount: &Amount) -> Input {
    match amount {
        Amount::Number(value) => Input::Number(f64::from(*value)),
        Amount::Stat(stat) => compile_stat(world, stat),
    }
}

/// The stat `stat` as an input, with its declared bounds.
fn compile_stat(world: &World, stat: &str) -> Input {
    let (min, max) = crate::foundation::stats::bounds_of(world, stat)
        .unwrap_or((f32::NEG_INFINITY, f32::INFINITY));
    Input::Stat {
        id: StatId::of(stat),
        min: f64::from(min),
        max: f64::from(max),
    }
}

/// Builds the table again when the declarations changed since it was
/// built.
pub(crate) fn ensure_table(world: &mut World) {
    let print = fingerprint(world);
    if world
        .get_resource::<SimTable>()
        .is_some_and(|table| table.fingerprint == Some(print))
    {
        return;
    }
    let mut dynamics: Vec<Compiled> = Vec::new();
    for (name, decl) in declarations(world) {
        let Some(dynamic) = &decl.dynamic else {
            continue;
        };
        let id = StatId::of(name);
        if dynamics.iter().any(|held| held.id == id) {
            continue;
        }
        let motion = match dynamic {
            Dynamic::Rate(rate) => CompiledMotion::Rate(compile_stat(world, rate)),
            Dynamic::Toward { target, up, down } => CompiledMotion::Toward {
                target: compile_stat(world, target),
                up: compile_amount(world, up),
                down: compile_amount(world, down),
            },
            Dynamic::Approach { target, rate } => CompiledMotion::Approach {
                target: compile_stat(world, target),
                k: compile_amount(world, rate),
            },
        };
        dynamics.push(Compiled {
            id,
            name: Box::from(name),
            motion,
        });
    }
    dynamics.sort_by_key(|compiled| compiled.id);
    let table = SimTable {
        fingerprint: Some(print),
        dynamics,
    };
    world.insert_resource(table);
}

/// World time now, when the World runs the sim clock.
fn now_of(world: &World) -> Option<u64> {
    world.get_resource::<SimClock>().map(SimClock::now)
}

/// Whether the pass is processing `entity`.
fn in_process(world: &World, entity: Entity) -> bool {
    world
        .get_resource::<SimRuntime>()
        .is_some_and(|runtime| runtime.in_process == Some(entity))
}

/// `input`'s value for a holder: a number, or the stat's sums in `read`'s
/// context finished in `f64` and clamped to the holder's bounds of it, else
/// its declared ones.
fn read_input(stats: &Stats, read: &Read<'_>, input: Input) -> f64 {
    match input {
        Input::Number(value) => value,
        Input::Stat { id, min, max } => {
            let (min, max) = stats
                .bounds_id(id)
                .map_or((min, max), |(lo, hi)| (f64::from(lo), f64::from(hi)));
            value_f64(&stats.sums_id(id, read), min, max)
        }
    }
}

/// `compiled`'s motion for a holder, its inputs read now and held: rates
/// below 0 hold where a `toward` or an `approach` needs them at least 0.
fn motion_of(stats: &Stats, read: &Read<'_>, compiled: CompiledMotion) -> Motion {
    let value = |input| read_input(stats, read, input);
    match compiled {
        CompiledMotion::Rate(rate) => Motion::Rate(value(rate)),
        CompiledMotion::Toward { target, up, down } => Motion::Toward {
            target: value(target),
            up: value(up).max(0.0),
            down: value(down).max(0.0),
        },
        CompiledMotion::Approach { target, k } => Motion::Approach {
            target: value(target),
            k: value(k).max(0.0),
        },
    }
}

/// The seed a holder starts with: its save ID when the World names it,
/// else the clock's next.
fn seed_of(world: &mut World, entity: Entity) -> u64 {
    if let Some(saved) = world.get::<Saved>(entity) {
        return saved.id().0;
    }
    world
        .get_resource_mut::<SimClock>()
        .map_or(0, SimClock::next_holder_seed)
}

/// One event of `entity` at world time `t` (§5.3 of the simulation
/// design): its spans evaluated and anchored at `t`, a delta added within
/// its clamp, its inputs read again, a span started for each dynamic stat
/// its [`Stats`] gained and dropped for each it lost, the mirror written
/// and its next event solved. A holder not started starts here, each span
/// from its stat's base.
fn run_event(world: &mut World, entity: Entity, t: u64, delta: Option<(StatId, f64)>) {
    let Some(slot) = world.get_mut::<SimState>(entity) else {
        return;
    };
    let mut state = std::mem::take(slot);
    if !state.started {
        state.started = true;
        state.seed = seed_of(world, entity);
    }
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        runtime.in_process = Some(entity);
    }
    // Every span evaluated at `t` and anchored there, its motion held.
    for held in &mut state.spans {
        let x = held.span.value_at(t);
        held.span.x0 = x;
        held.span.t0 = t;
    }
    if let Some((id, amount)) = delta
        && let Some(held) = state.spans.iter_mut().find(|held| held.id == id)
    {
        held.span.x0 = (held.span.x0 + amount).clamp(held.span.min, held.span.max);
    }
    refresh_spans(world, entity, &mut state, t);
    if let Some(stats) = world.get_mut::<Stats>(entity) {
        for held in &state.spans {
            stats.set_base_id(held.id, held.span.x0 as f32);
        }
    }
    state.next = state
        .spans
        .iter()
        .filter_map(|held| held.span.limit().map(|(at, _)| at))
        .min()
        .unwrap_or(NEVER);
    if state.pending.is_some_and(|pending| pending <= t) {
        state.pending = None;
    }
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        runtime.in_process = None;
    }
    if let Some(slot) = world.get_mut::<SimState>(entity) {
        *slot = state;
    }
}

/// `state`'s spans brought to the table and the holder's [`Stats`] at `t`:
/// each kept span's motion read again from its inputs, a span dropped whose
/// stat or dynamic left, one started at the stat's base for each dynamic
/// stat the holder has without one.
fn refresh_spans(world: &World, entity: Entity, state: &mut SimState, t: u64) {
    let (Some(table), Some(stats)) = (world.get_resource::<SimTable>(), world.get::<Stats>(entity))
    else {
        state.spans.clear();
        return;
    };
    let tags = world.get::<Tags>(entity);
    let read = Read::new(&[]).holder(tags);
    let bounds = |id| {
        stats
            .bounds_id(id)
            .map_or((f64::NEG_INFINITY, f64::INFINITY), |(lo, hi)| {
                (f64::from(lo), f64::from(hi))
            })
    };
    state.spans.retain_mut(|held| {
        let Some(compiled) = table.find(held.id) else {
            return false;
        };
        if stats.base_id(held.id).is_none() {
            return false;
        }
        let (min, max) = bounds(held.id);
        let motion = motion_of(stats, &read, compiled.motion);
        held.span = Span::new(held.span.x0, t, motion, min, max);
        true
    });
    let mut started = false;
    for compiled in &table.dynamics {
        let Some(base) = stats.base_id(compiled.id) else {
            continue;
        };
        if state.spans.iter().any(|held| held.id == compiled.id) {
            continue;
        }
        let (min, max) = bounds(compiled.id);
        let motion = motion_of(stats, &read, compiled.motion);
        state.spans.push(HeldSpan {
            id: compiled.id,
            name: compiled.name.clone(),
            span: Span::new(f64::from(base), t, motion, min, max),
        });
        started = true;
    }
    if started {
        state.spans.sort_by_key(|held| held.id);
    }
}

/// Processes `entity`'s pending change and events up to `until`, each at
/// its own time, starting a holder not started at `until`.
fn process_until(world: &mut World, entity: Entity, until: u64) {
    loop {
        let Some(state) = world.get::<SimState>(entity) else {
            return;
        };
        let due = if state.started {
            match state.due() {
                Some(due) if due <= until => due,
                _ => return,
            }
        } else {
            until
        };
        run_event(world, entity, due, None);
    }
}

/// Processes `entity`'s due events and pending change to now, so a reader
/// that must not see a deferred value, or a change about to move its
/// inputs, finds it current (redo 8.9). Nothing for an entity without
/// [`SimState`], a World without the sim clock, or a holder the pass is
/// processing.
pub fn settle(world: &mut World, entity: Entity) {
    if !world.has::<SimState>(entity) {
        return;
    }
    let Some(now) = now_of(world) else {
        return;
    };
    if in_process(world, entity) {
        return;
    }
    ensure_table(world);
    process_until(world, entity, now);
}

/// [`settle`] for every holder, in save order.
pub fn settle_all(world: &mut World) {
    if !world.has_any::<SimState>() {
        return;
    }
    let Some(now) = now_of(world) else {
        return;
    };
    ensure_table(world);
    let order = order_of(world);
    let mut holders: Vec<((bool, u64), Entity)> = world
        .query::<(Entity, &SimState)>()
        .map(|(entity, _)| (order.key(entity), entity))
        .collect();
    holders.sort_unstable_by_key(|&(key, _)| key);
    for (_, entity) in holders {
        process_until(world, entity, now);
    }
}

/// Marks `entity`'s pending change at world time now: its inputs moved
/// (an effect's lines or tags, a world source), so the pass reads them
/// again at this time. The set's code settles the holder first; a holder
/// in process, or not started, takes no mark.
pub(crate) fn mark(world: &mut World, entity: Entity) {
    let Some(state) = world.get::<SimState>(entity) else {
        return;
    };
    if !state.started {
        return;
    }
    let Some(now) = now_of(world) else {
        return;
    };
    if in_process(world, entity) {
        return;
    }
    debug_assert!(
        state.next > now && state.pending.is_none_or(|pending| pending == now),
        "sim: {entity:?} changed before it settled (next {}, pending {:?}, now {now})",
        state.next,
        state.pending
    );
    if let Some(state) = world.get_mut::<SimState>(entity) {
        state.pending = Some(now);
    }
}

/// Settles `entity` and marks its pending change now: the call for a game
/// that changes a holder's tags or lines itself (redo 8.9).
pub fn changed(world: &mut World, entity: Entity) {
    settle(world, entity);
    mark(world, entity);
}

/// Adds `amount` to `entity`'s dynamic stat `stat` at world time now,
/// within its clamp (redo 8.9): the holder settled, the span's value now
/// moved, the span anchored there and the mirror written, so the next read
/// of the base sees it. False, changing nothing, when `entity` does not
/// simulate `stat`.
pub fn add_delta(world: &mut World, entity: Entity, stat: &str, amount: f64) -> bool {
    let id = StatId::of(stat);
    if !world.has::<SimState>(entity) {
        return false;
    }
    let Some(now) = now_of(world) else {
        return false;
    };
    settle(world, entity);
    let simulates = world
        .get::<SimState>(entity)
        .is_some_and(|state| state.started && state.span_of(id).is_some());
    if !simulates || !amount.is_finite() {
        return false;
    }
    run_event(world, entity, now, Some((id, amount)));
    true
}

/// `entity`'s settled value of `stat` now, when it simulates the stat: the
/// holder settled first, then its span's closed form at world time now.
pub(crate) fn settled_value(world: &mut World, entity: Entity, stat: &str) -> Option<f64> {
    if !world.has::<SimState>(entity) {
        return None;
    }
    settle(world, entity);
    let now = now_of(world)?;
    let span = world.get::<SimState>(entity)?.span_of(StatId::of(stat))?;
    Some(span.value_at(now.max(span.t0)))
}

/// Whether `entity` can spend `amount` of `stat`: for a stat it
/// simulates, its settled value now less the amount at least the stat's
/// minimum, so a clamp never makes a use free; for any other, a base of at
/// least the amount, as before the sim.
pub(crate) fn affords(world: &World, entity: Entity, stat: &str, amount: f32) -> bool {
    if let Some(state) = world.get::<SimState>(entity)
        && let Some(span) = state.span_of(StatId::of(stat))
        && let Some(now) = now_of(world)
    {
        return span.value_at(now.max(span.t0)) - f64::from(amount) >= span.min;
    }
    world
        .get::<Stats>(entity)
        .and_then(|stats| stats.base(stat))
        .is_some_and(|base| base >= amount)
}

/// Settles every holder whose [`Stats`] lag the world sources' `revision`,
/// before `stats_apply` brings them up to date; the holders it settled.
pub(crate) fn settle_lagging(world: &mut World, revision: u64) -> Vec<Entity> {
    if !world.has_any::<SimState>() {
        return Vec::new();
    }
    let lagging: Vec<Entity> = world
        .query::<(Entity, &Stats, &SimState)>()
        .filter(|(_, stats, _)| stats.revision() != revision)
        .map(|(entity, ..)| entity)
        .collect();
    for &entity in &lagging {
        settle(world, entity);
    }
    lagging
}

/// Marks each of `holders`' pending change now.
pub(crate) fn mark_each(world: &mut World, holders: &[Entity]) {
    for &entity in holders {
        mark(world, entity);
    }
}

/// [`SIM_PASS`]'s state between steps.
#[derive(Default)]
pub(crate) struct Pass {
    due: Vec<(u64, (bool, u64), Entity)>,
    chosen: Vec<((bool, u64), Entity)>,
}

impl Pass {
    /// Processes the holders due by now (§5.4): at most the budget a step,
    /// the oldest due first by due time and save order, and every holder
    /// due for longer than the horizon whatever the budget; in rounds, each
    /// round one event of each chosen holder in save order, until none is
    /// due. A World without a holder returns at once.
    pub(crate) fn run(&mut self, world: &mut World) {
        if !world.has_any::<SimState>() {
            return;
        }
        let Some(clock) = world.get_resource::<SimClock>() else {
            return;
        };
        let (now, step) = (clock.now(), clock.step_ms().max(1));
        let (budget, horizon) = world
            .get_resource::<SimSettings>()
            .map_or((512, 64), |settings| (settings.budget, settings.horizon));
        ensure_table(world);
        // A holder starts at the step that first meets it, whatever the
        // budget: a start put off would read its stats at a later time.
        self.chosen.clear();
        let order = order_of(world);
        for (entity, state) in world.query::<(Entity, &SimState)>() {
            if !state.started {
                self.chosen.push((order.key(entity), entity));
            }
        }
        self.chosen.sort_unstable_by_key(|&(key, _)| key);
        for i in 0..self.chosen.len() {
            run_event(world, self.chosen[i].1, now, None);
        }
        self.due.clear();
        let order = order_of(world);
        for (entity, state) in world.query::<(Entity, &SimState)>() {
            if let Some(due) = state.due()
                && due <= now
            {
                self.due.push((due, order.key(entity), entity));
            }
        }
        if self.due.is_empty() {
            return;
        }
        self.due.sort_unstable_by_key(|&(due, key, _)| (due, key));
        let overdue = now.saturating_sub(horizon.saturating_mul(step));
        self.chosen.clear();
        for (i, &(due, key, entity)) in self.due.iter().enumerate() {
            if i < budget || due < overdue {
                self.chosen.push((key, entity));
            }
        }
        self.chosen.sort_unstable_by_key(|&(key, _)| key);
        loop {
            let mut ran = false;
            for i in 0..self.chosen.len() {
                let entity = self.chosen[i].1;
                let Some(state) = world.get::<SimState>(entity) else {
                    continue;
                };
                if let Some(due) = state.due()
                    && due <= now
                {
                    run_event(world, entity, due, None);
                    ran = true;
                }
            }
            if !ran {
                break;
            }
        }
    }
}

#[cfg(test)]
#[path = "../tests/sim_pass.rs"]
mod tests;
