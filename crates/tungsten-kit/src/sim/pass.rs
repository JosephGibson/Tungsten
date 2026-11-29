//! The span pass (redo 8.9): each holder's events processed in world-time
//! order, each at its own time, within a budget a step, and the calls the
//! set's code makes around a holder's inputs: [`settle`] before it changes
//! them, a mark after, [`add_delta`] for a write to a base the sim owns.

use tungsten_core::{DataRef, Entity, Saved, World};

use crate::chemistry::Output;
use crate::damage::effects::{
    Effect, EffectInstance, Effects, Refresh, definition, end_sim_status, holder_factor,
    sim_mirror, sim_reach,
};
use crate::foundation::lines::Read;
use crate::foundation::rng::keyed_unit;
use crate::foundation::saved::order_of;
use crate::foundation::spans::{HeldSpan, Motion, NEVER, SimState, Span, StatusSpan};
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
/// marks nothing, so live play re-anchors no span a skip would not, and its
/// event's world time, which its outputs act at; whether a skip runs,
/// which plays no cue.
#[derive(Debug, Default)]
pub(crate) struct SimRuntime {
    pub(crate) in_process: Option<Entity>,
    pub(crate) at: u64,
    pub(crate) skipping: bool,
    /// Whether a chain past its rounds has been logged.
    pub(crate) warned: bool,
}

/// The most rounds of outputs one event runs at its own time (§5.3); the
/// rest waits a world millisecond.
const CHAIN: usize = 8;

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
/// design): every span evaluated and anchored at `t`, a delta added within
/// its clamp; then its sim statuses' ends and band changes with their
/// outputs, at `t` and chained 8 rounds deep, the rest a world millisecond
/// later; then each sim status's mirror, lines and motion, its stats'
/// inputs read again with a span started for each dynamic stat its
/// [`Stats`] gained and dropped for each it lost, the mirror written and
/// its next event solved. A holder not started starts here, each span from
/// its stat's base. The holder is in process throughout, so the outputs'
/// own changes settle and mark nothing.
fn run_event(world: &mut World, entity: Entity, t: u64, delta: Option<(StatId, f64)>) {
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    let fresh = !state.started;
    state.started = true;
    if fresh {
        let seed = seed_of(world, entity);
        world.get_mut::<SimState>(entity).unwrap().seed = seed;
    }
    let previous = enter(world, entity, t);
    {
        let state = world.get_mut::<SimState>(entity).unwrap();
        for held in &mut state.spans {
            held.span.x0 = held.span.value_at(t);
            held.span.t0 = t;
        }
        for status in &mut state.statuses {
            status.span.x0 = status.span.value_at(t);
            status.span.t0 = t;
        }
        if let Some((id, amount)) = delta
            && let Some(held) = state.spans.iter_mut().find(|held| held.id == id)
        {
            held.span.x0 = (held.span.x0 + amount).clamp(held.span.min, held.span.max);
        }
    }
    reconcile_statuses(world, entity, t);
    let mut waits = false;
    let mut rounds = 0;
    loop {
        let work = status_work(world, entity, t);
        if work.is_empty() {
            break;
        }
        if rounds == CHAIN {
            waits = true;
            break;
        }
        run_work(world, entity, &work);
        reconcile_statuses(world, entity, t);
        rounds += 1;
    }
    refresh_statuses(world, entity, t);
    let mut state = std::mem::take(world.get_mut::<SimState>(entity).unwrap());
    refresh_spans(world, entity, &mut state, t);
    if let Some(stats) = world.get_mut::<Stats>(entity) {
        for held in &state.spans {
            stats.set_base_id(held.id, held.span.x0 as f32);
        }
    }
    state.next = next_event(world, entity, &state, t);
    if state.pending.is_some_and(|pending| pending <= t) {
        state.pending = None;
    }
    if waits {
        state.pending = Some(t + 1);
        let runtime = world.resource_mut::<SimRuntime>();
        if !runtime.warned {
            runtime.warned = true;
            log::warn!(
                "sim: {entity:?}'s outputs at {t} ran {CHAIN} rounds; the rest wait a world millisecond"
            );
        }
    }
    *world.get_mut::<SimState>(entity).unwrap() = state;
    leave(world, previous);
}

/// Puts `entity` in process at `t`; the holder in process before, with its
/// time.
fn enter(world: &mut World, entity: Entity, t: u64) -> Option<(Entity, u64)> {
    let runtime = world.get_resource_mut::<SimRuntime>()?;
    let previous = runtime.in_process.map(|held| (held, runtime.at));
    runtime.in_process = Some(entity);
    runtime.at = t;
    previous
}

/// Puts back the holder in process before.
fn leave(world: &mut World, previous: Option<(Entity, u64)>) {
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        runtime.in_process = previous.map(|(entity, _)| entity);
        if let Some((_, at)) = previous {
            runtime.at = at;
        }
    }
}

/// What the event does to a sim status at its time.
enum Work {
    /// It ends, expired (run out, or its hours passed).
    End(u64),
    /// Its intensity now holds this many bands.
    Bands(u64, usize),
}

/// The sim status instances `entity` carries, by serial: each one's
/// effect.
fn sim_instances(world: &World, entity: Entity) -> Vec<(u64, DataRef<Effect>)> {
    let Some(effects) = world.get::<Effects>(entity) else {
        return Vec::new();
    };
    let mut out: Vec<(u64, DataRef<Effect>)> = effects
        .instances()
        .filter(|instance| definition(world, instance.effect()).is_some_and(Effect::is_sim_status))
        .map(|instance| (instance.serial(), instance.effect().clone()))
        .collect();
    out.sort_by_key(|&(serial, _)| serial);
    out
}

/// `entity`'s status spans brought to its sim status instances at `t`: a
/// span dropped whose instance left, one started at the instance's mirror
/// for each instance without one.
fn reconcile_statuses(world: &mut World, entity: Entity, t: u64) {
    let live = sim_instances(world, entity);
    let Some(state) = world.get::<SimState>(entity) else {
        return;
    };
    let same = state.statuses.len() == live.len()
        && state
            .statuses
            .iter()
            .zip(&live)
            .all(|(status, (serial, _))| status.serial == *serial);
    if same {
        return;
    }
    let missing: Vec<(u64, f64)> = live
        .iter()
        .filter(|(serial, _)| state.status_of(*serial).is_none())
        .map(|(serial, _)| {
            let mirror = world
                .get::<Effects>(entity)
                .and_then(|effects| effects.instances().find(|i| i.serial() == *serial))
                .and_then(EffectInstance::intensity)
                .unwrap_or(0.0);
            (*serial, f64::from(mirror))
        })
        .collect();
    let state = world.get_mut::<SimState>(entity).unwrap();
    state
        .statuses
        .retain(|status| live.iter().any(|(serial, _)| *serial == status.serial));
    for (serial, x) in missing {
        status_start(world, entity, serial, x, t, None);
    }
}

/// The ends and band changes `entity`'s sim statuses come to at `t`.
fn status_work(world: &World, entity: Entity, t: u64) -> Vec<Work> {
    let (Some(state), Some(effects)) =
        (world.get::<SimState>(entity), world.get::<Effects>(entity))
    else {
        return Vec::new();
    };
    let mut work = Vec::new();
    for status in &state.statuses {
        let Some(instance) = effects.instances().find(|i| i.serial() == status.serial) else {
            continue;
        };
        if status.end <= t || status.span.x0 <= 0.0 {
            work.push(Work::End(status.serial));
            continue;
        }
        let Some(effect) = definition(world, instance.effect()) else {
            continue;
        };
        let reached = (0..effect.band_count())
            .take_while(|&band| status.span.x0 >= status.level(band, effect.band_level(band).0))
            .count();
        if reached != instance.bands_held() {
            work.push(Work::Bands(status.serial, reached));
        }
    }
    work
}

/// Runs `work` on `entity`: each end with its outputs, each band change
/// with its exits (the highest first) and its enters (the lowest first),
/// as sim outputs.
fn run_work(world: &mut World, entity: Entity, work: &[Work]) {
    for item in work {
        match *item {
            Work::End(serial) => {
                end_sim_status(world, entity, serial, true, false);
            }
            Work::Bands(serial, reached) => {
                let effect = world
                    .get::<Effects>(entity)
                    .and_then(|effects| effects.instances().find(|i| i.serial() == serial))
                    .map(|instance| instance.effect().clone());
                let (left, entered) = sim_reach(world, entity, serial, reached);
                let Some(effect) = effect else {
                    continue;
                };
                let lists: Vec<Vec<Output>> = {
                    let Some(definition) = definition(world, &effect) else {
                        continue;
                    };
                    left.iter()
                        .filter_map(|&band| definition.band_exit(band).map(<[Output]>::to_vec))
                        .chain(entered.iter().filter_map(|&band| {
                            definition.band_enter(band).map(<[Output]>::to_vec)
                        }))
                        .collect()
                };
                for list in &lists {
                    crate::sim::outputs::run(world, entity, list);
                }
            }
        }
    }
}

/// Each sim status of `entity` at `t`: its mirror and its lines at its
/// intensity, and its motion, its rate times the holder's `status_rate`
/// read in the instance's context.
fn refresh_statuses(world: &mut World, entity: Entity, t: u64) {
    let Some(state) = world.get::<SimState>(entity) else {
        return;
    };
    let serials: Vec<(u64, f64)> = state
        .statuses
        .iter()
        .map(|status| (status.serial, status.span.x0))
        .collect();
    for (serial, x) in serials {
        sim_mirror(world, entity, serial, x);
        let Some(instance) = world
            .get::<Effects>(entity)
            .and_then(|effects| effects.instances().find(|i| i.serial() == serial))
        else {
            continue;
        };
        let Some(effect) = definition(world, instance.effect()) else {
            continue;
        };
        let rate = f64::from(effect.sim_rate().unwrap_or(0.0));
        let max = f64::from(effect.intensity().map_or(1.0, |(max, _)| max));
        let factor = holder_factor(
            world,
            entity,
            StatId::STATUS_RATE,
            instance.effect().id(),
            instance.granted(),
        );
        let rate = factor.map_or(rate, |factor| rate * factor);
        if let Some(status) = world
            .get_mut::<SimState>(entity)
            .and_then(|state| state.status_mut(serial))
        {
            status.span = Span::new(x, t, Motion::Rate(rate), 0.0, max);
        }
    }
}

/// The world time of `entity`'s next event after `t`: the earliest of its
/// stats' stops, its sim statuses' stops, ends and band crossings, and the
/// resample grid while a sim status whose lines follow its intensity moves.
fn next_event(world: &World, entity: Entity, state: &SimState, t: u64) -> u64 {
    let mut next = state
        .spans
        .iter()
        .filter_map(|held| held.span.limit().map(|(at, _)| at))
        .min()
        .unwrap_or(NEVER);
    let effects = world.get::<Effects>(entity);
    let mut grid = false;
    for status in &state.statuses {
        if let Some((at, _)) = status.span.limit() {
            next = next.min(at);
        }
        next = next.min(status.end);
        let Some(instance) =
            effects.and_then(|effects| effects.instances().find(|i| i.serial() == status.serial))
        else {
            continue;
        };
        let Some(effect) = definition(world, instance.effect()) else {
            continue;
        };
        let held = instance.bands_held();
        if held < effect.band_count() {
            let level = status.level(held, effect.band_level(held).0);
            if let Some(at) = status.span.crossing(level, true, false) {
                next = next.min(at);
            }
        }
        if let Some(band) = held.checked_sub(1) {
            let level = status.level(band, effect.band_level(band).0);
            if let Some(at) = status.span.crossing(level, false, true) {
                next = next.min(at);
            }
        }
        if status.span.moving() && effect.scales_modifiers() && effect.has_lines() {
            grid = true;
        }
    }
    if grid {
        let length = world
            .get_resource::<SimSettings>()
            .map_or(15 * 60_000, |settings| settings.grid)
            .max(1);
        let phase = state.phase.unwrap_or(state.seed % length) % length;
        let point = if t < phase {
            phase
        } else {
            phase + ((t - phase) / length + 1) * length
        };
        next = next.min(point);
    }
    next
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

/// The world time the sim acts on `entity` at: its event's while it is in
/// process, else now.
fn time_for(world: &World, entity: Entity) -> Option<u64> {
    if let Some(runtime) = world.get_resource::<SimRuntime>()
        && runtime.in_process == Some(entity)
    {
        return Some(runtime.at);
    }
    now_of(world)
}

/// Whether `entity` is a holder the sim runs: it carries [`SimState`] in a
/// World with the sim clock.
pub(crate) fn holds(world: &World, entity: Entity) -> bool {
    world.has::<SimState>(entity) && world.has_resource::<SimClock>()
}

/// The intensity of `entity`'s sim status instance numbered `serial` at the
/// sim's time for it, by its span.
pub(crate) fn status_value(world: &World, entity: Entity, serial: u64) -> Option<f64> {
    let at = time_for(world, entity)?;
    world.get::<SimState>(entity)?.status_value(serial, at)
}

/// `entity`'s sim status instance numbered `serial` at intensity `x` at the
/// sim's time for it (redo 8.9): its span moved there, or started there
/// for a `fresh` instance with its bands' levels drawn; `hours`, in world
/// milliseconds, set or kept by `refresh` as a duration is.
pub(crate) fn status_set(
    world: &mut World,
    entity: Entity,
    serial: u64,
    x: f64,
    hours: Option<f64>,
    refresh: Refresh,
    fresh: bool,
) {
    let Some(at) = time_for(world, entity) else {
        return;
    };
    let exists = world
        .get::<SimState>(entity)
        .is_some_and(|state| state.status_of(serial).is_some());
    if fresh || !exists {
        status_start(world, entity, serial, x, at, hours);
        return;
    }
    let Some(status) = world
        .get_mut::<SimState>(entity)
        .and_then(|state| state.status_mut(serial))
    else {
        return;
    };
    status.span.x0 = x.clamp(0.0, status.span.max);
    status.span.t0 = at;
    if let Some(hours) = hours {
        let length = hours.round().max(1.0) as u64;
        status.end = match refresh {
            Refresh::Keep => status.end,
            Refresh::Extend if status.end != NEVER => status.end.saturating_add(length),
            _ => at.saturating_add(length),
        };
    }
    // Its bands and its end are solved again from here.
    mark(world, entity);
}

/// Starts a span for `entity`'s sim status instance numbered `serial` at
/// `x` at `at`, its drawn bands' levels drawn by the holder's keyed stream,
/// ending `hours` world milliseconds on when it has them.
fn status_start(
    world: &mut World,
    entity: Entity,
    serial: u64,
    x: f64,
    at: u64,
    hours: Option<f64>,
) {
    let Some(instance) = world
        .get::<Effects>(entity)
        .and_then(|effects| effects.instances().find(|i| i.serial() == serial))
    else {
        return;
    };
    let Some(effect) = definition(world, instance.effect()) else {
        return;
    };
    let max = f64::from(effect.intensity().map_or(1.0, |(max, _)| max));
    let ranges: Vec<(u32, f32, f32)> = (0..effect.band_count())
        .filter_map(|band| {
            let (low, high) = effect.band_level(band);
            high.map(|high| (band as u32, low, high))
        })
        .collect();
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    let mut drawn = Vec::with_capacity(ranges.len());
    for (band, low, high) in ranges {
        let unit = keyed_unit(state.seed, serial, state.draws);
        state.draws += 1;
        let (low, high) = (f64::from(low), f64::from(high));
        drawn.push((band, (low + (high - low) * unit).clamp(low, high)));
    }
    let end = hours.map_or(NEVER, |hours| {
        at.saturating_add(hours.round().max(1.0) as u64)
    });
    let status = StatusSpan {
        serial,
        span: Span::new(x, at, Motion::Rate(0.0), 0.0, max),
        end,
        drawn,
    };
    let place = state
        .statuses
        .binary_search_by_key(&serial, |held| held.serial)
        .unwrap_or_else(|place| place);
    if state
        .statuses
        .get(place)
        .is_some_and(|held| held.serial == serial)
    {
        state.statuses[place] = status;
    } else {
        state.statuses.insert(place, status);
    }
    mark(world, entity);
}

/// Drops the span of `entity`'s sim status instance numbered `serial`,
/// which has ended.
pub(crate) fn status_gone(world: &mut World, entity: Entity, serial: u64) {
    if let Some(state) = world.get_mut::<SimState>(entity) {
        state.statuses.retain(|status| status.serial != serial);
    }
    mark(world, entity);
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
    if !world.has::<SimState>(entity) || !amount.is_finite() {
        return false;
    }
    // A holder's own output: its span, anchored at the event, moves there.
    if in_process(world, entity) {
        let Some(held) = world
            .get_mut::<SimState>(entity)
            .and_then(|state| state.spans.iter_mut().find(|held| held.id == id))
        else {
            return false;
        };
        held.span.x0 = (held.span.x0 + amount).clamp(held.span.min, held.span.max);
        return true;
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
