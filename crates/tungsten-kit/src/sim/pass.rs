//! The span pass (redo 8.9): each holder's events processed in world-time
//! order, each at its own time, within a budget a step, and the calls the
//! set's code makes around a holder's inputs: [`settle`] before it changes
//! them, a mark after, [`add_delta`] for a write to a base the sim owns.

use tungsten_core::{DataRef, Entity, EventQueue, Saved, World};

use crate::chemistry::Output;
use crate::damage::effects::{
    Effect, EffectInstance, Effects, FactorAt, Refresh, definition, end_sim_status,
    holder_factor_at, sim_mirror, sim_reach,
};
use tungsten_core::DataRegistry;
use tungsten_core::assets::data::DataStamp;

use crate::foundation::curve::Curve;
use crate::foundation::lines::{Line, Reach, Read, Scope};
use crate::foundation::rng::keyed_unit;
use crate::foundation::saved::order_of;
use crate::foundation::spans::{GrantRow, HeldSpan, Motion, NEVER, SimState, Span, StatusSpan};
use crate::foundation::stats::{
    Amount, Dynamic, Interrupt, LineAmount, LineKind, Modifier, Source, StatBand, StatDecl, StatId,
    Stats, declarations, is_primary, value_f64,
};
use crate::foundation::tags::Tags;
use crate::sim::SimSettings;
use crate::sim::clock::SimClock;

/// [`SimPlugin`](super::SimPlugin)'s pass, after [`SIM_CLOCK`](super::SIM_CLOCK)
/// and before [`STATS_APPLY`](crate::STATS_APPLY).
pub const SIM_PASS: &str = "sim_pass";

/// One input of a dynamic, a derived stat's source or a declared line's
/// amount: a fixed number, or a stat read in the holder's context and
/// clamped to its bounds (the holder's own, else the declared).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Input {
    Number(f64),
    Stat { id: StatId, min: f64, max: f64 },
}

impl Input {
    /// The stat it reads, when it reads one.
    fn stat(self) -> Option<StatId> {
        match self {
            Input::Stat { id, .. } => Some(id),
            Input::Number(_) => None,
        }
    }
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

impl CompiledMotion {
    /// The inputs it reads.
    fn inputs(self) -> [Option<Input>; 3] {
        match self {
            CompiledMotion::Rate(rate) => [Some(rate), None, None],
            CompiledMotion::Toward { target, up, down } => [Some(target), Some(up), Some(down)],
            CompiledMotion::Approach { target, k } => [Some(target), Some(k), None],
        }
    }
}

/// A derived stat's source, compiled.
#[derive(Debug, Clone, PartialEq)]
struct CompiledSource {
    input: Input,
    curve: Option<DataRef<Curve>>,
    /// A body's capacity it reads in place of the input (redo 8.9).
    capacity: Option<Box<str>>,
    /// A world stat it reads in place of the input.
    world: Option<Box<str>>,
    /// A stat of the holder's space it reads in place of the input.
    space: Option<(StatId, Box<str>)>,
    /// The occupant count the space index keeps.
    occupants: bool,
}

/// A declared line, compiled: its kind, its amount's input and curve, its
/// filters.
#[derive(Debug, Clone, PartialEq)]
struct CompiledLine {
    kind: LineKind,
    amount: Input,
    curve: Option<DataRef<Curve>>,
    scope: Scope,
}

/// One declared stat the sim runs, compiled: a dynamic's motion, a
/// derived stat's source, its declared lines and its bands.
#[derive(Debug, Clone, PartialEq)]
struct Compiled {
    id: StatId,
    name: Box<str>,
    motion: Option<CompiledMotion>,
    from: Option<CompiledSource>,
    lines: Vec<CompiledLine>,
    bands: Vec<StatBand>,
}

impl Compiled {
    /// The holder's stats its events read for this one: its motion's, a
    /// derived one's source and its lines' amounts.
    fn reads(&self) -> impl Iterator<Item = StatId> {
        let motion = self.motion.into_iter().flat_map(CompiledMotion::inputs);
        let from = self.from.iter().map(|from| from.input);
        let lines = self.lines.iter().map(|line| line.amount);
        let inputs = motion.flatten().chain(from).chain(lines);
        inputs.filter_map(Input::stat)
    }
}

/// The `stats` kind's sim parts compiled by ID, rebuilt when the
/// declarations change: a World resource the pass and a settle read.
#[derive(Debug, Default)]
pub(crate) struct SimTable {
    /// A hash of the declarations it was built from.
    fingerprint: Option<u64>,
    /// The registry's stamp when the fingerprint was last read: while it
    /// is the registry's, the declarations are as they were.
    stamp: Option<DataStamp>,
    /// By ID.
    stats: Vec<Compiled>,
    /// The derived stats, by index, each after a derived source it reads.
    derived: Vec<usize>,
    /// Whether any stat declares lines.
    lined: bool,
}

impl SimTable {
    /// The compiled parts of the stat whose ID is `id`.
    fn find(&self, id: StatId) -> Option<&Compiled> {
        self.stats
            .binary_search_by_key(&id, |compiled| compiled.id)
            .ok()
            .map(|at| &self.stats[at])
    }
}

/// The guard of a holder in process: the pass's own work on it settles and
/// marks nothing, so live play re-anchors no span a skip would not, and its
/// event's world time, which its outputs act at; whether a skip runs,
/// which plays no cue, and the interrupts its bands raised.
#[derive(Debug, Default)]
pub(crate) struct SimRuntime {
    pub(crate) in_process: Option<Entity>,
    pub(crate) at: u64,
    pub(crate) skipping: bool,
    /// Whether a chain past its rounds has been logged.
    pub(crate) warned: bool,
    /// Each interrupt a band raised as a holder entered it, with the world
    /// time: a `wake` on any holder, a `choose` on one with a mind (redo
    /// 8.9's second part, §2.3); a live pass drains them at its start and
    /// its end, a skip reads its wakes.
    pub(crate) interrupts: Vec<(Entity, u64, Interrupt)>,
    /// The holders an event marked at its time (a space by its
    /// contributor, an occupant by its space), which the pass takes up in
    /// the same step (redo 8.9).
    pub(crate) marked: Vec<Entity>,
    /// The world time abstract mode commits or ends an activity at (redo
    /// 8.9's second part, §2.9): while held, `now_of` reads it, so
    /// `settle`, `mark` and the effect writers anchor there, not at the
    /// clock.
    pub(crate) stamp: Option<u64>,
    /// The holders promoted since the last catch-up, each with its
    /// departure time: a population row's and a resident's row's.
    pub(crate) arrivals: Vec<(Entity, u64)>,
    /// What the last skip or catch-up ran.
    pub(crate) last: crate::sim::activity::RunCounts,
    /// An event's scratch, kept so an event allocates neither (redo 8.11,
    /// KP6): its next event's solve when it is solved at once, and its sim
    /// statuses' serials and intensities.
    pub(crate) solve: Solve,
    pub(crate) serials: Vec<(u64, f64)>,
    /// The round's world, which its events read in place of the weather's
    /// own (redo 9.2, KP6b).
    pub(crate) memo: RoundMemo,
    /// The band crossings built since a pass last sent them
    /// ([`BandCrossed`]), oldest first: unsaved, and empty while no game
    /// registered the event.
    pub(crate) crossings: Vec<BandCrossed>,
    /// Each amount [`add_delta`] added to a stat at an event in process,
    /// summed a stat, kept while the crossings are heard: what the stat's
    /// next flip at that event names, which takes it out. The event in
    /// process holds the ones from `delta_base` on, an event it nests in
    /// those before; an event's leave with it.
    pub(crate) deltas: Vec<(StatId, f64)>,
    pub(crate) delta_base: usize,
}

/// A round's world (redo 9.2, KP6b): the world's tags at the round's time,
/// its next event after it and the world stat each derived stat of the
/// table reads, as the weather gives them then; taken at the round's first
/// event and let go at its end, its buffers kept. They read the clock's
/// calendar, seed and weather and the registry's entries, which no sim
/// event writes (a sim list applies, builds, consumes and removes sim
/// statuses, adds deltas and plays presentation cues); the clock's step,
/// a load, a reload and a skip's checks and turns run between rounds.
#[derive(Debug, Default)]
pub(crate) struct RoundMemo {
    /// The round's world time while it holds.
    at: Option<u64>,
    /// The world's tags, each in its own buffer; `false` where the world
    /// gives none.
    tags: [(bool, String); 3],
    next: Option<u64>,
    /// The world stat a derived stat reads (its `world`, or its `space`'s
    /// outdoors), by the stat's index in the table.
    stats: Vec<(usize, Option<f64>)>,
    /// The reads it answered, for the tests.
    #[cfg(test)]
    pub(crate) reads: std::cell::Cell<u64>,
}

impl RoundMemo {
    /// The world's tags it holds.
    fn tags(&self) -> [Option<&str>; 3] {
        self.tags
            .each_ref()
            .map(|(held, tag)| held.then_some(tag.as_str()))
    }

    /// The round's world time while it holds, for the tests.
    #[cfg(test)]
    pub(crate) fn held_at(&self) -> Option<u64> {
        self.at
    }
}

/// Counts a read the round's world answered, for the tests.
#[cfg(test)]
fn counted(memo: &RoundMemo) {
    memo.reads.set(memo.reads.get() + 1);
}

/// A test's control (redo 9.2, KP6b): the round's world keeps the values
/// of the first round when the time moves, taking the new time alone,
/// which the check of each read against the weather's own catches.
#[cfg(test)]
pub(crate) struct StaleRoundMemo;

/// Takes the round's world at `t` before a round's event, unless it holds
/// it already; none under the reference switch.
fn remember_round(world: &mut World, t: u64) {
    if reference(world) {
        return;
    }
    let Some(at) = world
        .get_resource::<SimRuntime>()
        .map(|runtime| runtime.memo.at)
    else {
        return;
    };
    if at == Some(t) {
        return;
    }
    #[cfg(test)]
    if at.is_some() && world.has_resource::<StaleRoundMemo>() {
        world.resource_mut::<SimRuntime>().memo.at = Some(t);
        return;
    }
    let mut memo = std::mem::take(&mut world.resource_mut::<SimRuntime>().memo);
    let tags = crate::sim::weather::world_tags(world, t);
    for ((held, buffer), tag) in memo.tags.iter_mut().zip(tags) {
        *held = tag.is_some();
        buffer.clear();
        buffer.push_str(tag.unwrap_or_default());
    }
    memo.next = crate::sim::weather::next_world_event(world, t);
    memo.stats.clear();
    if let Some(table) = world.get_resource::<SimTable>() {
        for &i in &table.derived {
            let Some(source) = &table.stats[i].from else {
                continue;
            };
            let ((Some(stat), _) | (None, Some((_, stat)))) = (&source.world, &source.space) else {
                continue;
            };
            memo.stats
                .push((i, crate::sim::weather::world_stat(world, stat, t)));
        }
    }
    memo.at = Some(t);
    world.resource_mut::<SimRuntime>().memo = memo;
}

/// Lets the round's world go at the round's end (kept under the control).
fn forget_round(world: &mut World) {
    #[cfg(test)]
    if world.has_resource::<StaleRoundMemo>() {
        return;
    }
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        runtime.memo.at = None;
    }
}

/// The round's world when its time is `t`; none under the reference
/// switch, so the reference reads the weather's own even past a round the
/// switch interrupted.
fn round_memo(world: &World, t: u64) -> Option<&RoundMemo> {
    if reference(world) {
        return None;
    }
    world
        .get_resource::<SimRuntime>()
        .map(|runtime| &runtime.memo)
        .filter(|memo| memo.at == Some(t))
}

/// The world's tags at `t` (redo 8.9): the round's when its time is `t`,
/// else the weather's own; each of the round's checked against the
/// weather's under test.
fn world_tags_at(world: &World, t: u64) -> [Option<&str>; 3] {
    let Some(memo) = round_memo(world, t) else {
        return crate::sim::weather::world_tags(world, t);
    };
    #[cfg(test)]
    {
        counted(memo);
        assert_eq!(
            memo.tags(),
            crate::sim::weather::world_tags(world, t),
            "the round's world tags are stale at {t}"
        );
    }
    memo.tags()
}

/// The world's next event after `t`, as [`world_tags_at`] reads the tags.
fn next_world_event_at(world: &World, t: u64) -> Option<u64> {
    let Some(memo) = round_memo(world, t) else {
        return crate::sim::weather::next_world_event(world, t);
    };
    #[cfg(test)]
    {
        counted(memo);
        assert_eq!(
            memo.next,
            crate::sim::weather::next_world_event(world, t),
            "the round's next world event is stale at {t}"
        );
    }
    memo.next
}

/// The world stat `stat` at `t` that the table's derived stat `i` reads,
/// as [`world_tags_at`] reads the tags.
fn world_stat_at(world: &World, i: usize, stat: &str, t: u64) -> Option<f64> {
    let held = round_memo(world, t).and_then(|memo| {
        let &(_, value) = memo.stats.iter().find(|&&(at, _)| at == i)?;
        #[cfg(test)]
        counted(memo);
        Some(value)
    });
    let Some(value) = held else {
        return crate::sim::weather::world_stat(world, stat, t);
    };
    #[cfg(test)]
    assert_eq!(
        value.map(f64::to_bits),
        crate::sim::weather::world_stat(world, stat, t).map(f64::to_bits),
        "the round's world stat `{stat}` is stale at {t}"
    );
    value
}

/// The most rounds of outputs one event runs at its own time (§5.3); the
/// rest waits a world millisecond.
const CHAIN: usize = 8;

/// A test's switch (redo 8.11, KP6): the pass runs its old code, each
/// event's clones and fresh lists and a round's two scans, which the
/// equivalence tests compare with today's on a second World.
#[cfg(test)]
pub(crate) struct ReferencePass;

/// A test's trace (redo 8.11, KP6): each event's holder and world time in
/// the order they ran, and each pass's backlog, its holders due before the
/// horizon and its budget.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct EventTrace {
    pub(crate) events: Vec<(Entity, u64)>,
    pub(crate) passes: Vec<(usize, usize, usize)>,
}

/// A test's count of the character tier's forks ([`tier`]): the tiers
/// forked, the events done on the workers, the rests and the wholes.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct TierSeen(pub(crate) [u64; 4]);

/// A test's control (redo 8.11, KP6): the partition takes the budget alone,
/// leaving out the overdue holders past it, which the check against the
/// sort catches.
#[cfg(test)]
pub(crate) struct PartitionAtBudget;

/// Whether a test switched the pass to its old code.
fn reference(world: &World) -> bool {
    #[cfg(test)]
    {
        world.has_resource::<ReferencePass>()
    }
    #[cfg(not(test))]
    {
        let _ = world;
        false
    }
}

/// The source a stat's declared lines go under on its holders.
const DECLARED: &str = "stat";

/// An FNV-1a 64 fold, for the declarations' fingerprint.
fn fold(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// A fold written to as text, so a declaration's debug form hashes with
/// no allocation.
struct Fold(u64);

impl std::fmt::Write for Fold {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.0 = fold(self.0, text.as_bytes());
        Ok(())
    }
}

/// The declarations' fingerprint: every declared name and declaration.
fn fingerprint(world: &World) -> u64 {
    use std::fmt::Write as _;
    let mut hash = Fold(0xcbf2_9ce4_8422_2325);
    for (name, decl) in declarations(world) {
        let _ = write!(hash, "{name}={decl:?};");
    }
    hash.0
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

/// `decl`'s parts compiled.
fn compile(world: &World, name: &str, decl: &StatDecl) -> Compiled {
    let motion = decl.dynamic.as_ref().map(|dynamic| match dynamic {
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
    });
    let from = decl.from.as_ref().map(|source| match source {
        Source::Stat { stat, curve } => CompiledSource {
            input: compile_stat(world, stat),
            curve: curve.clone(),
            capacity: None,
            world: None,
            space: None,
            occupants: false,
        },
        Source::Capacity { capacity, curve } => CompiledSource {
            input: Input::Number(1.0),
            curve: curve.clone(),
            capacity: Some(capacity.as_str().into()),
            world: None,
            space: None,
            occupants: false,
        },
        Source::World { stat, curve } => CompiledSource {
            input: Input::Number(0.0),
            curve: curve.clone(),
            capacity: None,
            world: Some(stat.as_str().into()),
            space: None,
            occupants: false,
        },
        Source::Space { stat, curve } => CompiledSource {
            input: Input::Number(0.0),
            curve: curve.clone(),
            capacity: None,
            world: None,
            space: Some((StatId::of(stat), stat.as_str().into())),
            occupants: false,
        },
    });
    // The index keeps a space's occupants: a declared `occupants` with no
    // source of its own is derived from it, so its bands flip at the count's
    // changes (redo 8.9).
    let from = from.or_else(|| {
        (name == crate::sim::spaces::OCCUPANTS && decl.dynamic.is_none()).then_some(
            CompiledSource {
                input: Input::Number(0.0),
                curve: None,
                capacity: None,
                world: None,
                space: None,
                occupants: true,
            },
        )
    });
    let lines = decl
        .lines
        .iter()
        .map(|line| {
            let (amount, curve) = match &line.amount {
                LineAmount::Number(value) => (Input::Number(f64::from(*value)), None),
                LineAmount::From { stat, curve } => (compile_stat(world, stat), curve.clone()),
            };
            CompiledLine {
                kind: line.kind,
                amount,
                curve,
                scope: line.scope.clone(),
            }
        })
        .collect();
    Compiled {
        id: StatId::of(name),
        name: Box::from(name),
        motion,
        from,
        lines,
        bands: decl.bands.clone(),
    }
}

/// Whether the sim runs a part of `decl`: a dynamic, a source, a declared
/// line or a band.
fn runs(decl: &StatDecl) -> bool {
    decl.dynamic.is_some()
        || decl.from.is_some()
        || !decl.lines.is_empty()
        || !decl.bands.is_empty()
}

/// Builds the table again when the declarations changed since it was
/// built. A table built under the registry's stamp is current, since the
/// registry has not changed since; any other reads the fingerprint, and a
/// fingerprint that matches keeps the table under the new stamp.
pub(crate) fn ensure_table(world: &mut World) {
    let current = world
        .get_resource::<DataRegistry>()
        .map(DataRegistry::stamp);
    let unchanged = world.get_resource::<SimTable>().is_some_and(|table| {
        table.fingerprint.is_some() && table.stamp.is_some() && table.stamp.as_ref() == current
    });
    if unchanged {
        debug_assert_eq!(
            world.resource::<SimTable>().fingerprint,
            Some(fingerprint(world)),
            "the sim's stat table is stale under the registry's stamp"
        );
        return;
    }
    let print = fingerprint(world);
    let stamp = current.cloned();
    if let Some(table) = world
        .get_resource_mut::<SimTable>()
        .filter(|table| table.fingerprint == Some(print))
    {
        table.stamp = stamp;
        return;
    }
    let mut stats: Vec<Compiled> = Vec::new();
    for (name, decl) in declarations(world) {
        let id = StatId::of(name);
        if !runs(decl) || stats.iter().any(|held| held.id == id) {
            continue;
        }
        stats.push(compile(world, name, decl));
    }
    stats.sort_by_key(|compiled| compiled.id);
    // Each derived stat after a derived source it reads; a cycle the load
    // refuses comes last as it stands.
    let mut derived: Vec<usize> = Vec::new();
    let mut waiting: Vec<usize> = (0..stats.len())
        .filter(|&i| stats[i].from.is_some())
        .collect();
    while !waiting.is_empty() {
        let before = waiting.len();
        waiting.retain(|&i| {
            let source = stats[i].from.as_ref().and_then(|from| from.input.stat());
            let blocked = source.is_some_and(|id| {
                stats.iter().enumerate().any(|(j, other)| {
                    other.id == id && other.from.is_some() && !derived.contains(&j) && j != i
                })
            });
            if blocked {
                true
            } else {
                derived.push(i);
                false
            }
        });
        if waiting.len() == before {
            derived.append(&mut waiting);
        }
    }
    let lined = stats.iter().any(|compiled| !compiled.lines.is_empty());
    world.insert_resource(SimTable {
        fingerprint: Some(print),
        stamp,
        stats,
        derived,
        lined,
    });
}

/// World time now, when the World runs the sim clock: abstract mode's
/// stamp while it holds one (redo 8.9's second part, §2.9).
fn now_of(world: &World) -> Option<u64> {
    let clock = world.get_resource::<SimClock>()?;
    Some(
        world
            .get_resource::<SimRuntime>()
            .and_then(|runtime| runtime.stamp)
            .unwrap_or_else(|| clock.now()),
    )
}

/// Runs `write` with world time read as `at` (redo 8.9's second part,
/// §2.9): abstract mode's commits and ends, whose settles, marks and
/// effect writes anchor at their decision time.
pub(crate) fn stamped<R>(world: &mut World, at: u64, write: impl FnOnce(&mut World) -> R) -> R {
    if !world.has_resource::<SimRuntime>() {
        world.insert_resource(SimRuntime::default());
    }
    let before = world.resource_mut::<SimRuntime>().stamp.replace(at);
    let out = write(world);
    world.resource_mut::<SimRuntime>().stamp = before;
    out
}

/// Whether the pass is processing `entity`.
fn in_process(world: &World, entity: Entity) -> bool {
    world
        .get_resource::<SimRuntime>()
        .is_some_and(|runtime| runtime.in_process == Some(entity))
}

/// `input`'s value for a holder whose spans are `spans`: a number, or the
/// stat's sums in `read`'s context finished in `f64` and clamped to the
/// holder's bounds of it, else its declared ones, over the sim's own base
/// for a stat it simulates (a derived or a dynamic one), never its mirror.
fn read_input(stats: &Stats, read: &Read<'_>, spans: &[HeldSpan], input: Input) -> f64 {
    read_input_with(stats, read, input, |id| {
        spans
            .iter()
            .find(|held| held.id == id)
            .map(|held| held.span.x0)
    })
}

/// [`read_input`], a held stat's value at its anchor found by `held`: the
/// stat's span's `x0`, `None` when it has no span.
fn read_input_with(
    stats: &Stats,
    read: &Read<'_>,
    input: Input,
    held: impl Fn(StatId) -> Option<f64>,
) -> f64 {
    match input {
        Input::Number(value) => value,
        Input::Stat { id, min, max } => {
            let (min, max) = stats
                .bounds_id(id)
                .map_or((min, max), |(lo, hi)| (f64::from(lo), f64::from(hi)));
            let sums = match held(id) {
                Some(x0) => stats.sums_id_over(id, read, x0),
                None => stats.sums_id(id, read),
            };
            value_f64(&sums, min, max)
        }
    }
}

/// `compiled`'s motion for a holder, its inputs read now and held: rates
/// below 0 hold where a `toward` or an `approach` needs them at least 0.
fn motion_of(
    stats: &Stats,
    read: &Read<'_>,
    spans: &[HeldSpan],
    compiled: CompiledMotion,
) -> Motion {
    let value = |input| read_input(stats, read, spans, input);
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

/// `curve` at `x` in `f64`, as [`Curve::at`] reads it: linear between the
/// points around `x`, the end points' `y` outside them; `x` itself when
/// the World's data has no such curve.
pub(crate) fn curve_at(world: &World, curve: &DataRef<Curve>, x: f64) -> f64 {
    curve_value(world, curve, x)
}

/// What an event reads beyond its holder's own rows: definitions, the
/// round's world and its space's rows. The World answers on the serial
/// path; the round's snapshot answers on the system workers, where the
/// character tier of a round forks ([`tier`](self::tier)).
pub(crate) trait PassReads {
    /// `effect`'s definition, as [`definition`] finds it.
    fn effect<'a>(&'a self, effect: &'a DataRef<Effect>) -> Option<&'a Effect>;
    /// `curve`'s definition, as [`curve_at`] finds it.
    fn curve<'a>(&'a self, curve: &'a DataRef<Curve>) -> Option<&'a Curve>;
    /// The world's tags at `t`, as [`world_tags_at`] reads them.
    fn world_tags(&self, t: u64) -> [Option<&str>; 3];
    /// The world's next event after `t`, as [`next_world_event_at`].
    fn next_world_event(&self, t: u64) -> Option<u64>;
    /// The world stat the table's derived stat `i` reads, as
    /// [`world_stat_at`].
    fn world_stat(&self, i: usize, stat: &str, t: u64) -> Option<f64>;
    /// What `from: { "space": stat }` reads on `entity`, whose state names
    /// the space `own`, as the reference pass's `space_read`.
    fn space_read(
        &self,
        entity: Entity,
        own: Option<Entity>,
        i: usize,
        id: StatId,
        stat: &str,
        t: u64,
    ) -> f64;
    /// Whether the span of `entity`'s space (its state's `own`) that a
    /// `from: { "space" }` reads moves at `t`.
    fn space_moves(&self, entity: Entity, own: Option<Entity>, id: StatId, t: u64) -> bool;
    /// The body's capacity `capacity` of `entity`, as [`derive`] reads it.
    fn capacity(&self, entity: Entity, capacity: &str) -> f64;
    /// The occupants `entity` holds, as [`derive`] reads them.
    fn occupants(&self, entity: Entity) -> f64;
    /// The resample grid's length in world milliseconds, before its floor
    /// of 1.
    fn grid(&self) -> u64;
}

impl PassReads for World {
    fn effect<'a>(&'a self, effect: &'a DataRef<Effect>) -> Option<&'a Effect> {
        definition(self, effect)
    }

    fn curve<'a>(&'a self, curve: &'a DataRef<Curve>) -> Option<&'a Curve> {
        match self.get_resource::<DataRegistry>() {
            Some(data) => curve.resolve(data),
            None => curve.as_inline(),
        }
    }

    fn world_tags(&self, t: u64) -> [Option<&str>; 3] {
        world_tags_at(self, t)
    }

    fn next_world_event(&self, t: u64) -> Option<u64> {
        next_world_event_at(self, t)
    }

    fn world_stat(&self, i: usize, stat: &str, t: u64) -> Option<f64> {
        world_stat_at(self, i, stat, t)
    }

    fn space_read(
        &self,
        entity: Entity,
        own: Option<Entity>,
        i: usize,
        id: StatId,
        stat: &str,
        t: u64,
    ) -> f64 {
        match crate::sim::spaces::read_space_with(self, entity, own) {
            Some(space) => space_value(self, space, id, stat, t).unwrap_or(0.0),
            None => world_stat_at(self, i, stat, t).unwrap_or(0.0),
        }
    }

    fn space_moves(&self, entity: Entity, own: Option<Entity>, id: StatId, t: u64) -> bool {
        let Some(space) = crate::sim::spaces::read_space_with(self, entity, own) else {
            return false;
        };
        self.get::<SimState>(space)
            .and_then(|state| state.span_of(id))
            .is_some_and(|span| span.t0 <= t && span.moving())
    }

    fn capacity(&self, entity: Entity, capacity: &str) -> f64 {
        crate::sim::body::capacity(self, entity, capacity, |serial| {
            crate::damage::effects::impairment(self, entity, serial)
        })
    }

    fn occupants(&self, entity: Entity) -> f64 {
        crate::sim::spaces::occupant_count(self, entity)
    }

    fn grid(&self) -> u64 {
        self.get_resource::<SimSettings>()
            .map_or(15 * 60_000, |settings| settings.grid)
    }
}

/// [`curve_at`] with its curve found by `reads`.
pub(crate) fn curve_value(reads: &impl PassReads, curve: &DataRef<Curve>, x: f64) -> f64 {
    let Some(curve) = reads.curve(curve) else {
        return x;
    };
    let points = curve.points();
    let (first, last) = (points[0], points[points.len() - 1]);
    if x.is_nan() || x <= f64::from(first.0) {
        return f64::from(first.1);
    }
    if x >= f64::from(last.0) {
        return f64::from(last.1);
    }
    let after = points.partition_point(|point| f64::from(point.0) <= x);
    let (a, b) = (points[after - 1], points[after]);
    let t = (x - f64::from(a.0)) / (f64::from(b.0) - f64::from(a.0));
    f64::from(a.1) + (f64::from(b.1) - f64::from(a.1)) * t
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
pub(crate) fn run_event(world: &mut World, entity: Entity, t: u64, delta: Option<(StatId, f64)>) {
    run_event_into(world, entity, t, delta, None);
}

/// [`run_event`], its next event's solve gathered into `batch` when given
/// (its `next` left at [`NEVER`] until the round's solves scatter), else
/// solved at once.
fn run_event_into(
    world: &mut World,
    entity: Entity,
    t: u64,
    delta: Option<(StatId, f64)>,
    batch: Option<&mut Batch>,
) {
    #[cfg(test)]
    if world.has::<SimState>(entity)
        && let Some(trace) = world.get_resource_mut::<EventTrace>()
    {
        trace.events.push((entity, t));
    }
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
    let keeps = world.has::<crate::sim::spaces::Space>(entity);
    {
        let state = world.get_mut::<SimState>(entity).unwrap();
        // A space keeps the spans its deferred occupants still read.
        if keeps {
            let older: Vec<HeldSpan> = state
                .spans
                .iter()
                .filter(|held| held.span.t0 < t)
                .cloned()
                .collect();
            state.kept.extend(older);
        }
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
    if let Some((id, amount)) = delta {
        note_delta(world, id, amount);
    }
    reconcile_statuses(world, entity, t);
    derive(world, entity, t);
    event_rest(world, entity, t, keeps, previous, batch);
}

/// The rest of [`run_event_into`] from its chain's loop, the holder in
/// process (`previous` the one before it): what the character tier's fork
/// hands back to the serial pass where a holder's event goes past the
/// fork's step ([`tier`](self::tier)).
pub(crate) fn event_rest(
    world: &mut World,
    entity: Entity,
    t: u64,
    keeps: bool,
    previous: Entered,
    batch: Option<&mut Batch>,
) {
    // Only a declared line or a sim status's own can move a value after the
    // outputs ran.
    let places = world
        .get_resource::<SimTable>()
        .is_some_and(|table| table.lined)
        || world
            .get::<SimState>(entity)
            .is_some_and(|state| !state.statuses.is_empty());
    let mut waits = false;
    let mut rounds = 0;
    loop {
        loop {
            let work = status_work(world, entity, t);
            let flips = band_flips(world, entity);
            if work.is_empty() && flips.is_empty() {
                break;
            }
            if rounds == CHAIN {
                waits = true;
                break;
            }
            // The flips' crossings, read as the round found them: before
            // the statuses' work and the flips' own move a line or land a
            // delta.
            let crossed = stat_crossings(world, entity, t, &flips);
            run_work(world, entity, t, &work);
            run_flips(world, entity, t, &flips, crossed);
            reconcile_statuses(world, entity, t);
            derive(world, entity, t);
            rounds += 1;
        }
        refresh_statuses(world, entity, t);
        place_declared(world, entity, t);
        derive(world, entity, t);
        // A line placed last may take a derived value across a band: its
        // flip runs in this event too, within the chain's rounds.
        if waits || !places || band_flips(world, entity).is_empty() {
            break;
        }
    }
    let mut state = std::mem::take(world.get_mut::<SimState>(entity).unwrap());
    refresh_spans(world, entity, &mut state, t);
    if let Some(stats) = world.get_mut::<Stats>(entity) {
        for held in &state.spans {
            stats.set_base_id(held.id, held.span.x0 as f32);
        }
    }
    match batch {
        Some(batch) => {
            gather_into(world, entity, &state, t, batch.next_item(world));
            state.next = NEVER;
        }
        None => state.next = next_event_kept(world, entity, &state, t),
    }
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
    if keeps {
        prune_kept(world, &mut state);
    }
    *world.get_mut::<SimState>(entity).unwrap() = state;
    leave(world, previous);
    // A contributor's lines follow its tags onto its space, and a space's
    // event reaches its occupants, each at the event's time (§5.3).
    if world.has::<crate::sim::spaces::Contributes>(entity)
        && let Some(space) = crate::sim::spaces::contribute(world, entity)
    {
        mark_at(world, space, t);
    }
    if keeps {
        for occupant in crate::sim::spaces::occupants_of(world, entity) {
            mark_at(world, occupant, t);
        }
    }
}

/// Drops the kept spans no occupant deferred within the horizon still
/// reads: each stat keeps the last span it held before the horizon's start
/// and every one after.
pub(crate) fn prune_kept(world: &World, state: &mut SimState) {
    let (Some(now), Some(step)) = (
        now_of(world),
        world.get_resource::<SimClock>().map(SimClock::step_ms),
    ) else {
        return;
    };
    let horizon = world
        .get_resource::<SimSettings>()
        .map_or(64, |settings| settings.horizon);
    let cutoff = now.saturating_sub(horizon.saturating_mul(step.max(1)));
    state.kept.sort_by_key(|held| (held.id, held.span.t0));
    let kept = std::mem::take(&mut state.kept);
    let mut out: Vec<HeldSpan> = Vec::with_capacity(kept.len());
    for held in kept {
        // A later span before the cutoff replaces the one before it.
        if let Some(last) = out.last()
            && last.id == held.id
            && held.span.t0 <= cutoff
        {
            out.pop();
        }
        out.push(held);
    }
    state.kept = out;
}

/// `space`'s stat `id` at world time `t` (redo 8.9): its span then, from
/// the spans it keeps when it has moved on; a stat it does not simulate
/// read from its [`Stats`]; `None` without the stat.
pub(crate) fn space_value(
    world: &World,
    space: Entity,
    id: StatId,
    stat: &str,
    t: u64,
) -> Option<f64> {
    if let Some(state) = world.get::<SimState>(space)
        && let Some(span) = state.span_of(id)
    {
        if span.t0 <= t {
            return Some(span.value_at(t));
        }
        let held = state
            .kept
            .iter()
            .filter(|held| held.id == id && held.span.t0 <= t)
            .max_by_key(|held| held.span.t0);
        return Some(held.map_or(span.x0, |held| held.span.value_at(t)));
    }
    world
        .get::<Stats>(space)
        .and_then(|stats| stats.get(stat))
        .map(f64::from)
}

/// What `from: { "space": stat }` reads on `entity` at `t` for the table's
/// derived stat `i`: the stat of its space (a space's parent's), the
/// world's stat outdoors; 0 for a space without the stat. The reference
/// [`ReferencePass`]'s; the pass reads through [`PassReads::space_read`].
#[cfg(test)]
fn space_read(world: &World, entity: Entity, i: usize, id: StatId, stat: &str, t: u64) -> f64 {
    match crate::sim::spaces::read_space(world, entity) {
        Some(space) => space_value(world, space, id, stat, t).unwrap_or(0.0),
        None => world_stat_at(world, i, stat, t).unwrap_or(0.0),
    }
}

/// The world time of `state`'s last event: its spans' and its statuses'
/// latest anchor, 0 with none.
fn last_event(state: &SimState) -> u64 {
    state
        .spans
        .iter()
        .map(|held| held.span.t0)
        .chain(state.statuses.iter().map(|status| status.span.t0))
        .max()
        .unwrap_or(0)
}

/// Marks `entity`'s pending change at world time `t`, from the pass: a
/// space's contributor or a space's own event reaching it (redo 8.9); the
/// pass takes it up in the same step. A holder not started takes no mark.
pub(crate) fn mark_at(world: &mut World, entity: Entity, t: u64) {
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    if !state.started {
        return;
    }
    // Never before its own last event.
    let t = t.max(last_event(state));
    state.pending = Some(state.pending.map_or(t, |pending| pending.min(t)));
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        runtime.marked.push(entity);
    }
}

/// What [`enter`] took the place of, for [`event_rest`] to put back: the
/// holder in process before, with its time, and where its event's deltas
/// begin.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Entered {
    before: Option<(Entity, u64)>,
    deltas: usize,
}

/// Puts `entity` in process at `t`, its event's deltas beginning after the
/// ones kept so far; what was in process before.
pub(crate) fn enter(world: &mut World, entity: Entity, t: u64) -> Entered {
    let Some(runtime) = world.get_resource_mut::<SimRuntime>() else {
        return Entered {
            before: None,
            deltas: 0,
        };
    };
    let entered = Entered {
        before: runtime.in_process.map(|held| (held, runtime.at)),
        deltas: runtime.delta_base,
    };
    runtime.in_process = Some(entity);
    runtime.at = t;
    runtime.delta_base = runtime.deltas.len();
    entered
}

/// Puts back what was in process before an event, whose own deltas leave
/// with it.
fn leave(world: &mut World, entered: Entered) {
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        runtime.in_process = entered.before.map(|(entity, _)| entity);
        if let Some((_, at)) = entered.before {
            runtime.at = at;
        }
        runtime.deltas.truncate(runtime.delta_base);
        runtime.delta_base = entered.deltas;
    }
}

/// What the event does to a sim status at its time.
pub(crate) enum Work {
    /// It ends, expired (run out, or its hours passed).
    End(u64),
    /// Its intensity now holds this many bands.
    Bands(u64, usize),
}

/// The serials of the sim status instances `entity` carries, ascending
/// (redo 8.11, KP6: no effect's ID cloned).
fn sim_instances(world: &World, entity: Entity) -> Vec<u64> {
    #[cfg(test)]
    if reference(world) {
        return sim_instances_cloned(world, entity)
            .into_iter()
            .map(|(serial, _)| serial)
            .collect();
    }
    let Some(effects) = world.get::<Effects>(entity) else {
        return Vec::new();
    };
    let mut out: Vec<u64> = effects
        .instances()
        .filter(|instance| definition(world, instance.effect()).is_some_and(Effect::is_sim_status))
        .map(EffectInstance::serial)
        .collect();
    out.sort_unstable();
    out
}

/// The old [`sim_instances`], each serial with its effect's ID cloned: the
/// reference [`ReferencePass`] runs.
#[cfg(test)]
fn sim_instances_cloned(world: &World, entity: Entity) -> Vec<(u64, DataRef<Effect>)> {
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
            .all(|(status, serial)| status.serial == *serial);
    if same {
        return;
    }
    let missing: Vec<(u64, f64)> = live
        .iter()
        .filter(|&&serial| state.status_of(serial).is_none())
        .map(|serial| {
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
        .retain(|status| live.contains(&status.serial));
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
    status_work_of(world, state, effects, t)
}

/// [`status_work`] over a holder's `state` and `effects`, its definitions
/// found by `reads`.
pub(crate) fn status_work_of(
    reads: &impl PassReads,
    state: &SimState,
    effects: &Effects,
    t: u64,
) -> Vec<Work> {
    let mut work = Vec::new();
    for status in &state.statuses {
        let Some(instance) = effects.instances().find(|i| i.serial() == status.serial) else {
            continue;
        };
        if status.end <= t || status.span.x0 <= 0.0 {
            work.push(Work::End(status.serial));
            continue;
        }
        let Some(effect) = reads.effect(instance.effect()) else {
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

/// Runs `work` on `entity` at `t`: each end with its outputs, each band
/// change with its exits (the highest first) and its enters (the lowest
/// first), as sim outputs.
fn run_work(world: &mut World, entity: Entity, t: u64, work: &[Work]) {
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
                let (left, entered) = sim_reach(world, entity, serial, reached, t);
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
                // A sited status's lists land at its site (redo 8.9).
                let site = crate::sim::body::instance_site_index(world, entity, serial);
                for list in &lists {
                    crate::sim::outputs::run(world, entity, site, list);
                }
            }
        }
    }
}

/// Each sim status of `entity` at `t`: its mirror and its lines at its
/// intensity, and its motion, its rate times the holder's `status_rate`
/// read in the instance's context.
fn refresh_statuses(world: &mut World, entity: Entity, t: u64) {
    if !world.has::<SimState>(entity) {
        return;
    }
    // The list a step keeps, taken while the statuses run; a fresh one
    // under the reference switch.
    let mut serials = if reference(world) {
        Vec::new()
    } else {
        world
            .get_resource_mut::<SimRuntime>()
            .map(|runtime| std::mem::take(&mut runtime.serials))
            .unwrap_or_default()
    };
    serials.clear();
    if let Some(state) = world.get::<SimState>(entity) {
        serials.extend(
            state
                .statuses
                .iter()
                .map(|status| (status.serial, status.span.x0)),
        );
    }
    for &(serial, x) in &serials {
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
        let factor = holder_factor_at(
            world,
            entity,
            StatId::STATUS_RATE,
            instance.effect().id(),
            instance.granted(),
            FactorAt::Instance(serial),
        );
        let rate = factor.map_or(rate, |factor| rate * factor);
        if let Some(status) = world
            .get_mut::<SimState>(entity)
            .and_then(|state| state.status_mut(serial))
        {
            status.span = Span::new(x, t, Motion::Rate(rate), 0.0, max);
        }
    }
    if !reference(world)
        && let Some(runtime) = world.get_resource_mut::<SimRuntime>()
    {
        runtime.serials = serials;
    }
}

/// What one holder's next event is solved from (redo 8.9's §2.11),
/// gathered on the main thread right after its event: the spans whose
/// stops it reaches, the levels its spans cross (each the span, the
/// level, rising, strict) and the times already fixed (status ends, the
/// world's next event, the grid point). [`solve`] reads it alone.
#[derive(Debug, Clone, Default)]
pub(crate) struct Solve {
    stops: Vec<Span>,
    crossings: Vec<(Span, f64, bool, bool)>,
    fixed: u64,
}

/// The world time of a holder's next event from what [`gather_into`]
/// gathered: the earliest stop, crossing and fixed time; pure, so the
/// pass solves its rounds on the system workers in index order.
pub(crate) fn solve(item: &Solve) -> u64 {
    let stops = item
        .stops
        .iter()
        .filter_map(|span| span.limit().map(|(at, _)| at));
    let crossings = item
        .crossings
        .iter()
        .filter_map(|&(span, level, rising, strict)| span.crossing(level, rising, strict));
    stops.chain(crossings).fold(item.fixed, u64::min)
}

/// Solves each item of `items[range]` into `out`, in index order: the
/// pass's map on the system workers.
#[allow(
    clippy::ptr_arg,
    reason = "`workers::map` hands the owned round it moves in by reference"
)]
pub(crate) fn solve_range(items: &Vec<Solve>, range: std::ops::Range<usize>, out: &mut Vec<u64>) {
    out.extend(items[range].iter().map(solve));
}

/// The world time of `entity`'s next event after `t`: the earliest of its
/// stats' stops, its sim statuses' stops, ends and band crossings, and the
/// resample grid while a sim status whose lines follow its intensity moves.
fn next_event(world: &World, entity: Entity, state: &SimState, t: u64) -> u64 {
    let mut item = Solve::default();
    gather_into(world, entity, state, t, &mut item);
    solve(&item)
}

/// [`next_event`] through the [`SimRuntime`]'s kept solve, which it takes
/// while it gathers (redo 8.11, KP6); a fresh one under the reference
/// switch or without the runtime.
fn next_event_kept(world: &mut World, entity: Entity, state: &SimState, t: u64) -> u64 {
    if reference(world) {
        return next_event(world, entity, state, t);
    }
    let Some(mut item) = world
        .get_resource_mut::<SimRuntime>()
        .map(|runtime| std::mem::take(&mut runtime.solve))
    else {
        return next_event(world, entity, state, t);
    };
    gather_into(world, entity, state, t, &mut item);
    let next = solve(&item);
    world.resource_mut::<SimRuntime>().solve = item;
    next
}

/// What `entity`'s next event after `t` is solved from, into `item`.
fn gather_into(world: &World, entity: Entity, state: &SimState, t: u64, item: &mut Solve) {
    gather_with(
        world,
        world.get_resource::<SimTable>(),
        world.get::<Effects>(entity),
        entity,
        state,
        t,
        item,
    );
}

/// [`gather_into`] over the holder's `effects`, the table and what else it
/// reads found by `reads`.
pub(crate) fn gather_with(
    world: &impl PassReads,
    table: Option<&SimTable>,
    effects: Option<&Effects>,
    entity: Entity,
    state: &SimState,
    t: u64,
    item: &mut Solve,
) {
    item.stops.clear();
    item.crossings.clear();
    // A `toward` whose target moves between events is held where it arrives
    // until the grid reads the target again: its arrival inside its bounds
    // is no event, or each one would read a target a millisecond on and
    // arrive once more. Its own bound is a stop like any other. The room is
    // taken first: a filter gives `extend` no length to take it by.
    item.stops.reserve(state.spans.len());
    item.stops.extend(state.spans.iter().filter_map(|held| {
        let follows = table.is_some_and(|table| {
            matches!(
                table.find(held.id).and_then(|compiled| compiled.motion),
                Some(CompiledMotion::Toward { target, .. })
                    if target
                        .stat()
                        .is_some_and(|id| drifts(world, entity, table, state, id, t, 0))
            )
        });
        let arrives = follows
            && held
                .span
                .limit()
                .is_some_and(|(_, stop)| held.span.min < stop && stop < held.span.max);
        (!arrives).then_some(held.span)
    }));
    let mut next = NEVER;
    let mut grid = false;
    // A dynamic stat's bands flip where its span crosses their levels; a
    // derived value moves only at events. A dynamic stat whose input moves
    // between events is coupled and resamples on the grid.
    if let Some(table) = table {
        for held in &state.spans {
            let Some(compiled) = table.find(held.id) else {
                continue;
            };
            let Some(motion) = compiled.motion else {
                continue;
            };
            let mask = state.band_mask(held.id);
            for (band, spec) in compiled.bands.iter().enumerate() {
                if mask & (1 << band) != 0 {
                    item.crossings.push((
                        held.span,
                        f64::from(spec.exit_level()),
                        spec.below,
                        true,
                    ));
                } else {
                    item.crossings
                        .push((held.span, f64::from(spec.level), !spec.below, false));
                }
            }
            if motion
                .inputs()
                .into_iter()
                .flatten()
                .filter_map(Input::stat)
                .any(|input| moves(table, state, input, 0))
            {
                grid = true;
            }
        }
    }
    for status in &state.statuses {
        item.stops.push(status.span);
        next = next.min(status.end);
        let Some(instance) =
            effects.and_then(|effects| effects.instances().find(|i| i.serial() == status.serial))
        else {
            continue;
        };
        let Some(effect) = world.effect(instance.effect()) else {
            continue;
        };
        let held = instance.bands_held();
        if held < effect.band_count() {
            let level = status.level(held, effect.band_level(held).0);
            item.crossings.push((status.span, level, true, false));
        }
        if let Some(band) = held.checked_sub(1) {
            let level = status.level(band, effect.band_level(band).0);
            item.crossings.push((status.span, level, false, true));
        }
        if status.span.moving() && effect.scales_modifiers() && effect.has_lines() {
            grid = true;
        }
    }
    // Every holder takes the world's hours and weather periods (redo 8.9).
    if let Some(at) = world.next_world_event(t) {
        next = next.min(at);
    }
    // A stat that reads its space's moving span samples it on the grid.
    if !grid
        && let Some(table) = table
        && table.derived.iter().any(|&i| {
            table.stats[i]
                .from
                .as_ref()
                .and_then(|from| from.space.as_ref())
                .is_some_and(|(id, _)| world.space_moves(entity, state.space, *id, t))
        })
    {
        grid = true;
    }
    if grid {
        let length = world.grid().max(1);
        let phase = state.phase.unwrap_or(state.seed % length) % length;
        let point = if t < phase {
            phase
        } else {
            phase + ((t - phase) / length + 1) * length
        };
        next = next.min(point);
    }
    item.fixed = next;
}

/// `state`'s dynamic spans brought to the table and the holder's [`Stats`]
/// at `t`: each kept span's motion read again from its inputs, derived
/// values as they stand, a span dropped whose stat or parts left, one
/// started at the stat's base for each dynamic stat the holder has without
/// one.
fn refresh_spans(world: &World, entity: Entity, state: &mut SimState, t: u64) {
    refresh_spans_with(
        world,
        world.get_resource::<SimTable>(),
        world.get::<Stats>(entity),
        world.get::<Tags>(entity),
        state,
        t,
    );
}

/// [`refresh_spans`] over the holder's `stats` and `tags`, the world's tags
/// read through `reads`.
pub(crate) fn refresh_spans_with(
    reads: &impl PassReads,
    table: Option<&SimTable>,
    stats: Option<&Stats>,
    tags: Option<&Tags>,
    state: &mut SimState,
    t: u64,
) {
    let (Some(table), Some(stats)) = (table, stats) else {
        state.spans.clear();
        return;
    };
    // A sim read takes the world's tags at its time (redo 8.9).
    let world_tags = reads.world_tags(t);
    let context = crate::sim::weather::context_of(&world_tags);
    let read = Read::new(&context).holder(tags);
    let bounds = |id| {
        stats
            .bounds_id(id)
            .map_or((f64::NEG_INFINITY, f64::INFINITY), |(lo, hi)| {
                (f64::from(lo), f64::from(hi))
            })
    };
    // Every motion read first, from the spans and derived values as they
    // stand, so no span reads another's new anchor.
    let motions: Vec<(StatId, Motion)> = table
        .stats
        .iter()
        .filter(|compiled| stats.base_id(compiled.id).is_some())
        .filter_map(|compiled| {
            let motion = compiled.motion?;
            Some((compiled.id, motion_of(stats, &read, &state.spans, motion)))
        })
        .collect();
    state.spans.retain_mut(|held| {
        let Some(compiled) = table.find(held.id) else {
            return false;
        };
        if stats.base_id(held.id).is_none() {
            return false;
        }
        match motions.iter().find(|(id, _)| *id == held.id) {
            Some(&(_, motion)) => {
                let (min, max) = bounds(held.id);
                held.span = Span::new(held.span.x0, t, motion, min, max);
                true
            }
            None => compiled.from.is_some(),
        }
    });
    let mut started = false;
    for &(id, motion) in &motions {
        if state.spans.iter().any(|held| held.id == id) {
            continue;
        }
        let Some(compiled) = table.find(id) else {
            continue;
        };
        let base = stats.base_id(id).unwrap_or_default();
        let (min, max) = bounds(id);
        state.spans.push(HeldSpan {
            id,
            name: compiled.name.clone(),
            span: Span::new(f64::from(base), t, motion, min, max),
        });
        started = true;
    }
    if started {
        state.spans.sort_by_key(|held| held.id);
    }
}

/// A value [`derive`] sets: its stat, its name when the holder has no
/// span for it yet (redo 8.11, KP6), its value and its bounds.
pub(crate) type Derived = (StatId, Option<Box<str>>, f64, f64, f64);

/// `entity`'s derived values at `t` (redo 8.9): each derived stat it has,
/// in the table's order, its source read in its context now through its
/// curve, held as a span that does not move until its next event.
fn derive(world: &mut World, entity: Entity, t: u64) {
    #[cfg(test)]
    if reference(world) {
        derive_cloned(world, entity, t);
        return;
    }
    let derived: Vec<Derived> = {
        let (Some(table), Some(stats), Some(state)) = (
            world.get_resource::<SimTable>(),
            world.get::<Stats>(entity),
            world.get::<SimState>(entity),
        ) else {
            return;
        };
        if !has_derived(table, stats) {
            return;
        }
        let tags = world.get::<Tags>(entity);
        match derived_values(&*world, table, stats, state, tags, entity, t) {
            Some(out) => out,
            None => return,
        }
    };
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    apply_derived(state, derived, t);
}

/// Whether a holder whose stats are `stats` has a derived stat.
fn has_derived(table: &SimTable, stats: &Stats) -> bool {
    table.derived.iter().any(|&i| {
        let compiled = &table.stats[i];
        compiled.from.is_some() && stats.base_id(compiled.id).is_some()
    })
}

/// [`derive`]'s values for a holder whose rows are `stats`, `state` and
/// `tags`, what else it reads found by `reads`; `None` for a holder with no
/// derived stat, which reads no context.
pub(crate) fn derived_values(
    reads: &impl PassReads,
    table: &SimTable,
    stats: &Stats,
    state: &SimState,
    tags: Option<&Tags>,
    entity: Entity,
    t: u64,
) -> Option<Vec<Derived>> {
    // A holder with no derived stat reads no context.
    if !has_derived(table, stats) {
        return None;
    }
    let world_tags = reads.world_tags(t);
    let context = crate::sim::weather::context_of(&world_tags);
    let read = Read::new(&context).holder(tags);
    let mut out: Vec<Derived> = Vec::new();
    for &i in &table.derived {
        let compiled = &table.stats[i];
        let Some(source) = &compiled.from else {
            continue;
        };
        if stats.base_id(compiled.id).is_none() {
            continue;
        }
        let raw = if let Some(capacity) = &source.capacity {
            reads.capacity(entity, capacity)
        } else if let Some(stat) = &source.world {
            reads.world_stat(i, stat, t).unwrap_or(0.0)
        } else if let Some((id, stat)) = &source.space {
            reads.space_read(entity, state.space, i, *id, stat, t)
        } else if source.occupants {
            reads.occupants(entity)
        } else {
            // A value derived earlier in this call first, as the
            // span it replaced; else the holder's span.
            read_input_with(stats, &read, source.input, |id| {
                out.iter()
                    .rev()
                    .find(|derived| derived.0 == id)
                    .map(|derived| derived.2)
                    .or_else(|| {
                        state
                            .spans
                            .iter()
                            .find(|held| held.id == id)
                            .map(|held| held.span.x0)
                    })
            })
        };
        let value = source
            .curve
            .as_ref()
            .map_or(raw, |curve| curve_value(reads, curve, raw));
        let (min, max) = stats
            .bounds_id(compiled.id)
            .map_or((f64::NEG_INFINITY, f64::INFINITY), |(lo, hi)| {
                (f64::from(lo), f64::from(hi))
            });
        let span = Span::new(value, t, Motion::Rate(0.0), min, max);
        let missing = !state.spans.iter().any(|held| held.id == compiled.id);
        out.push((
            compiled.id,
            missing.then(|| compiled.name.clone()),
            span.x0,
            min,
            max,
        ));
    }
    Some(out)
}

/// Sets [`derived_values`]' answer on `state` at `t`.
pub(crate) fn apply_derived(state: &mut SimState, derived: Vec<Derived>, t: u64) {
    let mut started = false;
    for (id, name, x, min, max) in derived {
        let span = Span::new(x, t, Motion::Rate(0.0), min, max);
        if let Some(held) = state.spans.iter_mut().find(|held| held.id == id) {
            held.span = span;
        } else if let Some(name) = name {
            state.spans.push(HeldSpan { id, name, span });
            started = true;
        }
    }
    if started {
        state.spans.sort_by_key(|held| held.id);
    }
}

/// The old [`derive`]: the holder's spans cloned, each derived value set
/// in the clone, every name cloned. The reference [`ReferencePass`] runs.
#[cfg(test)]
fn derive_cloned(world: &mut World, entity: Entity, t: u64) {
    let derived: Vec<(StatId, Box<str>, f64, f64, f64)> = {
        let (Some(table), Some(stats), Some(state)) = (
            world.get_resource::<SimTable>(),
            world.get::<Stats>(entity),
            world.get::<SimState>(entity),
        ) else {
            return;
        };
        if table.derived.is_empty() {
            return;
        }
        let tags = world.get::<Tags>(entity);
        let world_tags = crate::sim::weather::world_tags(world, t);
        let context = crate::sim::weather::context_of(&world_tags);
        let read = Read::new(&context).holder(tags);
        let mut spans = state.spans.clone();
        let mut out = Vec::new();
        for &i in &table.derived {
            let compiled = &table.stats[i];
            let Some(source) = &compiled.from else {
                continue;
            };
            if stats.base_id(compiled.id).is_none() {
                continue;
            }
            let raw = if let Some(capacity) = &source.capacity {
                crate::sim::body::capacity(world, entity, capacity, |serial| {
                    crate::damage::effects::impairment(world, entity, serial)
                })
            } else if let Some(stat) = &source.world {
                crate::sim::weather::world_stat(world, stat, t).unwrap_or(0.0)
            } else if let Some((id, stat)) = &source.space {
                space_read(world, entity, i, *id, stat, t)
            } else if source.occupants {
                crate::sim::spaces::occupant_count(world, entity)
            } else {
                read_input(stats, &read, &spans, source.input)
            };
            let value = source
                .curve
                .as_ref()
                .map_or(raw, |curve| curve_at(world, curve, raw));
            let (min, max) = stats
                .bounds_id(compiled.id)
                .map_or((f64::NEG_INFINITY, f64::INFINITY), |(lo, hi)| {
                    (f64::from(lo), f64::from(hi))
                });
            let span = Span::new(value, t, Motion::Rate(0.0), min, max);
            match spans.iter_mut().find(|held| held.id == compiled.id) {
                Some(held) => held.span = span,
                None => spans.push(HeldSpan {
                    id: compiled.id,
                    name: compiled.name.clone(),
                    span,
                }),
            }
            out.push((compiled.id, compiled.name.clone(), span.x0, min, max));
        }
        out
    };
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    let mut started = false;
    for (id, name, x, min, max) in derived {
        let span = Span::new(x, t, Motion::Rate(0.0), min, max);
        if let Some(held) = state.spans.iter_mut().find(|held| held.id == id) {
            held.span = span;
        } else {
            state.spans.push(HeldSpan { id, name, span });
            started = true;
        }
    }
    if started {
        state.spans.sort_by_key(|held| held.id);
    }
}

/// `entity`'s declared lines placed again (redo 8.9): each line a `stats`
/// entry declares on a stat the holder has, under the source `stat`, its
/// amount read now.
fn place_declared(world: &mut World, entity: Entity, t: u64) {
    let lines: Vec<(Box<str>, Line)> = {
        let (Some(table), Some(stats), Some(state)) = (
            world.get_resource::<SimTable>(),
            world.get::<Stats>(entity),
            world.get::<SimState>(entity),
        ) else {
            return;
        };
        if !table.lined {
            return;
        }
        let tags = world.get::<Tags>(entity);
        match declared_lines(&*world, table, stats, state, tags, t) {
            Some(lines) => lines,
            None => return,
        }
    };
    if let Some(stats) = world.get_mut::<Stats>(entity) {
        place_lines(stats, lines);
    }
}

/// [`place_declared`]'s lines for a holder whose rows are `stats`, `state`
/// and `tags`, the world's tags and curves read through `reads`; `None`
/// when the table declares none.
pub(crate) fn declared_lines(
    reads: &impl PassReads,
    table: &SimTable,
    stats: &Stats,
    state: &SimState,
    tags: Option<&Tags>,
    t: u64,
) -> Option<Vec<(Box<str>, Line)>> {
    if !table.lined {
        return None;
    }
    let world_tags = reads.world_tags(t);
    let context = crate::sim::weather::context_of(&world_tags);
    let read = Read::new(&context).holder(tags);
    let mut out = Vec::new();
    for compiled in table
        .stats
        .iter()
        .filter(|compiled| !compiled.lines.is_empty())
    {
        if stats.base_id(compiled.id).is_none() {
            continue;
        }
        for line in &compiled.lines {
            let raw = read_input(stats, &read, &state.spans, line.amount);
            let amount = line
                .curve
                .as_ref()
                .map_or(raw, |curve| curve_value(reads, curve, raw));
            let value = amount.clamp(-f64::from(f32::MAX), f64::from(f32::MAX)) as f32;
            if let Ok(placed) = Line::scoped(line.kind.modifier(value), line.scope.clone()) {
                out.push((compiled.name.clone(), placed));
            }
        }
    }
    Some(out)
}

/// Puts [`declared_lines`]' answer on `stats` under the declared source.
pub(crate) fn place_lines(stats: &mut Stats, lines: Vec<(Box<str>, Line)>) {
    stats.remove_modifiers(DECLARED);
    for (stat, line) in lines {
        stats.add_line(&stat, DECLARED, line);
    }
}

/// A stat band's flip at an event: the stat, the band and whether it
/// enters.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Flip {
    id: StatId,
    band: usize,
    enter: bool,
}

/// Whether `x` passes `band`'s level into it: at or past it, by a hair's
/// tolerance for a crossing's rounding.
fn enters(x: f64, band: &StatBand) -> bool {
    let level = f64::from(band.level);
    let hair = 1e-9 * level.abs().max(1.0);
    if band.below {
        x <= level + hair
    } else {
        x >= level - hair
    }
}

/// Whether `x` lies past `band`'s level and gap, out of it.
fn leaves(x: f64, band: &StatBand) -> bool {
    let exit = f64::from(band.exit_level());
    if band.below { x > exit } else { x < exit }
}

/// The stat bands `entity`'s values flip at its event: each band left, then
/// each entered, by stat.
fn band_flips(world: &World, entity: Entity) -> Vec<Flip> {
    let (Some(table), Some(state)) = (
        world.get_resource::<SimTable>(),
        world.get::<SimState>(entity),
    ) else {
        return Vec::new();
    };
    band_flips_of(table, state)
}

/// [`band_flips`] over the table and the holder's `state`.
pub(crate) fn band_flips_of(table: &SimTable, state: &SimState) -> Vec<Flip> {
    let mut flips = Vec::new();
    for held in &state.spans {
        let Some(compiled) = table.find(held.id) else {
            continue;
        };
        if compiled.bands.is_empty() {
            continue;
        }
        let mask = state.band_mask(held.id);
        let x = held.span.x0;
        for (band, spec) in compiled.bands.iter().enumerate() {
            if mask & (1 << band) != 0 && leaves(x, spec) {
                flips.push(Flip {
                    id: held.id,
                    band,
                    enter: false,
                });
            }
        }
        for (band, spec) in compiled.bands.iter().enumerate() {
            if mask & (1 << band) == 0 && enters(x, spec) {
                flips.push(Flip {
                    id: held.id,
                    band,
                    enter: true,
                });
            }
        }
    }
    flips
}

/// The source a stat's chain's deepest held band puts its lines under.
fn chain_source(name: &str, below: bool) -> String {
    format!("band:{name}:{}", if below { "below" } else { "above" })
}

/// Runs `flips` on `entity` at `t`: each band's membership, its tags, its
/// chain's lines (the deepest held band's), its outputs as sim outputs and
/// a `wake`'s record; `crossed`, their crossings, kept for the pass to
/// send.
fn run_flips(world: &mut World, entity: Entity, t: u64, flips: &[Flip], crossed: Vec<BandCrossed>) {
    if !crossed.is_empty()
        && world.has::<SimState>(entity)
        && let Some(runtime) = world.get_resource_mut::<SimRuntime>()
    {
        runtime.crossings.extend(crossed);
    }
    for flip in flips {
        let Some((name, bands)) = world
            .get_resource::<SimTable>()
            .and_then(|table| table.find(flip.id))
            .map(|compiled| (compiled.name.clone(), compiled.bands.clone()))
        else {
            continue;
        };
        let spec = &bands[flip.band];
        let mask = {
            let Some(state) = world.get_mut::<SimState>(entity) else {
                return;
            };
            let mask = state.band_mask(flip.id);
            let mask = if flip.enter {
                mask | (1 << flip.band)
            } else {
                mask & !(1 << flip.band)
            };
            state.set_band_mask(flip.id, mask);
            mask
        };
        for tag in &spec.grant {
            if flip.enter {
                grant_tag(world, entity, tag);
            } else {
                release_tag(world, entity, tag);
            }
        }
        // The chain's deepest held band: below, the lowest; above, the
        // highest.
        let deepest = bands
            .iter()
            .enumerate()
            .filter(|(band, other)| other.below == spec.below && mask & (1 << band) != 0)
            .min_by(|(_, a), (_, b)| {
                let order = a.level.total_cmp(&b.level);
                if spec.below { order } else { order.reverse() }
            })
            .map(|(band, _)| band);
        let source = chain_source(&name, spec.below);
        if let Some(stats) = world.get_mut::<Stats>(entity) {
            stats.remove_modifiers(&source);
            if let Some(band) = deepest {
                for (stat, line) in &bands[band].lines {
                    stats.add_line(stat, &source, line.clone());
                }
            }
        }
        let outputs = if flip.enter { &spec.enter } else { &spec.exit };
        crate::sim::outputs::run(world, entity, 0, outputs);
        if flip.enter
            && let Some(interrupt) = spec.interrupt
            && (interrupt == Interrupt::Wake || world.has::<crate::ai::mind::Mind>(entity))
            && let Some(runtime) = world.get_resource_mut::<SimRuntime>()
        {
            runtime.interrupts.push((entity, t, interrupt));
        }
    }
}

/// Drains the interrupts the bands raised: each `choose` makes its
/// holder's mind choose again at its next pass, as a break drops a
/// worker's work (redo 8.9's second part, §2.3); a `wake` is a skip's.
fn drain_interrupts(world: &mut World) {
    let Some(runtime) = world.get_resource_mut::<SimRuntime>() else {
        return;
    };
    if runtime.interrupts.is_empty() {
        return;
    }
    let raised = std::mem::take(&mut runtime.interrupts);
    for &(holder, _, interrupt) in &raised {
        if interrupt == Interrupt::Choose {
            crate::ai::mind::rethink(world, holder);
        }
    }
    // The list's room kept for the next.
    let mut raised = raised;
    raised.clear();
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>()
        && runtime.interrupts.is_empty()
    {
        runtime.interrupts = raised;
    }
}

/// A holder entered or left a band: a dynamic or derived stat's, or a sim
/// status's. An event a game opts into by registering it,
/// `world.register_event::<BandCrossed>()`: [`SimPlugin`](super::SimPlugin)
/// does not, and a World without its queue builds none.
///
/// Live play, a [`skip`](super::skip) and an area's catch-up build the same
/// crossings, each at its own world time. [`SIM_PASS`] sends them at its
/// end, oldest first: its own, and before them those a skip, a catch-up, a
/// [`settle`], an [`add_delta`] or a status's end built since the pass
/// before, which wait for it unsaved, however long no pass runs. A step's
/// crossings come in the order the sim met them, a holder's in time order
/// and a skip's in time order across holders; each carries its time, for a
/// reader that needs another order. One is sent whether or not its holder
/// still lives by then.
///
/// A restore drops the ones not yet sent, and a status it or a holder's
/// leaving play ends quietly leaves its bands with none: a reader that
/// keeps what each holder holds reads the World again after a restore.
///
/// A reader keeps an [`EventCursor`](tungsten_core::EventCursor) and reads
/// each crossing once, wherever it runs; a reader without one, after the
/// pass in the fixed step, reads a crossing again in the next frame's
/// first fixed step.
///
/// # Examples
///
/// ```
/// use tungsten_core::{EventCursor, EventQueue, World};
/// use tungsten_kit::sim::{BandCrossed, CrossedBand};
///
/// let mut world = World::new();
/// world.register_event::<BandCrossed>();
/// let mut cursor = EventCursor::<BandCrossed>::new();
/// // In a system of the game's, each step:
/// for crossed in cursor.read(world.resource::<EventQueue<BandCrossed>>()) {
///     if let CrossedBand::Stat { stat, index } = &crossed.band {
///         let way = if crossed.entered { "entered" } else { "left" };
///         println!("{:?} {way} {stat}'s band {index} at {}", crossed.holder, crossed.at);
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct BandCrossed {
    /// The holder.
    pub holder: Entity,
    /// The world time of the holder's event that found the crossing: the
    /// time its value reached the level, or the time of the change that
    /// took it there.
    pub at: u64,
    /// The band.
    pub band: CrossedBand,
    /// Whether the holder entered it; `false` when it left.
    pub entered: bool,
    /// The amount [`add_delta`] added to the stat at that event since the
    /// stat's crossings before this one there, before its clamp, the sum
    /// where several landed; `None` when the stat's motion carried it
    /// across, and for a status's band.
    pub delta: Option<f64>,
    /// Each line in force at the crossing on the inputs of the motion that
    /// carried the value: a dynamic stat's rate, target and step stats, a
    /// derived stat's source stat, a status's `status_rate` on its holder,
    /// read as the sim reads them there. The band's own lines, which the
    /// crossing places or takes away, are among them only when it leaves.
    pub lines: Vec<CrossingLine>,
    /// A status's source entity, while it lives; `None` for a stat's band.
    pub source: Option<Entity>,
}

/// The band of a [`BandCrossed`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CrossedBand {
    /// A stat's band.
    Stat {
        /// The stat (`food`).
        stat: String,
        /// The band's index among the stat's `bands`.
        index: usize,
    },
    /// A sim status's band.
    Status {
        /// The status's `effects` entry ID; `None` for one written in
        /// place.
        effect: Option<String>,
        /// Its instance's number on the holder.
        serial: u64,
        /// The band's index among the effect's `bands`.
        index: usize,
    },
}

/// A line in force at a [`BandCrossed`]: the input stat it is on, the
/// source that placed it and its modifier.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CrossingLine {
    /// The input stat it is on (`food_rate`; `status_rate` for a status's).
    pub stat: String,
    /// The source key that placed it (`effect#3`, `band:rest:below`, or
    /// `stat` for a declared line).
    pub source: String,
    /// Its kind and value, a line counted per a primary scaled as the read
    /// took it.
    pub modifier: Modifier,
}

/// Whether a game registered [`BandCrossed`]: while none has, no crossing
/// is built and no delta kept.
pub(crate) fn hears_crossings(world: &World) -> bool {
    world.has_resource::<EventQueue<BandCrossed>>()
}

/// Keeps `amount` as added to the stat `id` of the holder in process at
/// its event, summed with the ones the stat's next flip has yet to name,
/// while the crossings are heard.
fn note_delta(world: &mut World, id: StatId, amount: f64) {
    if !hears_crossings(world) {
        return;
    }
    let Some(runtime) = world.get_resource_mut::<SimRuntime>() else {
        return;
    };
    let base = runtime.delta_base.min(runtime.deltas.len());
    match runtime.deltas[base..]
        .iter_mut()
        .find(|(stat, _)| *stat == id)
    {
        Some((_, sum)) => *sum += amount,
        None => runtime.deltas.push((id, amount)),
    }
}

/// The stats `decl`'s motion reads, or a derived stat's source stat: the
/// inputs a crossing lists the lines of.
fn input_stats(decl: &StatDecl) -> [Option<&str>; 3] {
    match (&decl.dynamic, &decl.from) {
        (Some(Dynamic::Rate(rate)), _) => [Some(rate.as_str()), None, None],
        (Some(Dynamic::Toward { target, up, down }), _) => {
            [Some(target.as_str()), up.stat(), down.stat()]
        }
        (Some(Dynamic::Approach { target, rate }), _) => [Some(target.as_str()), rate.stat(), None],
        (None, Some(source)) => [source.stat(), None, None],
        (None, None) => [None; 3],
    }
}

/// Pushes each line on `stat` that `read` takes, as a crossing lists it.
pub(crate) fn lines_in_force(
    stats: &Stats,
    read: &Read<'_>,
    stat: &str,
    out: &mut Vec<CrossingLine>,
) {
    for line in stats.lines_on(stat) {
        let taken = read.takes_source(line.source())
            && line
                .line()
                .is_none_or(|kept| read.reach(kept) == Reach::Applies);
        if taken {
            out.push(CrossingLine {
                stat: stat.to_owned(),
                source: line.source().to_owned(),
                modifier: line.modifier(),
            });
        }
    }
}

/// The crossings of `flips` on `entity`, in process at `t`: each with the
/// lines the sim's read of its inputs takes there and the delta that
/// landed on its stat at this event since the stat's last flip, which the
/// flip takes out. None while no game hears them.
fn stat_crossings(world: &mut World, entity: Entity, t: u64, flips: &[Flip]) -> Vec<BandCrossed> {
    if flips.is_empty() || !hears_crossings(world) {
        return Vec::new();
    }
    let crossed = read_crossings(world, entity, t, flips);
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        // An event this one nests in keeps its own, before the base.
        let base = runtime.delta_base;
        let mut index = 0;
        runtime.deltas.retain(|&(id, _)| {
            let outer = index < base;
            index += 1;
            outer || !flips.iter().any(|flip| flip.id == id)
        });
    }
    crossed
}

/// [`stat_crossings`]' read.
fn read_crossings(world: &World, entity: Entity, t: u64, flips: &[Flip]) -> Vec<BandCrossed> {
    let (Some(table), Some(stats)) = (world.get_resource::<SimTable>(), world.get::<Stats>(entity))
    else {
        return Vec::new();
    };
    // A sim read takes the holder's tags and the world's at its time.
    let world_tags = crate::sim::weather::world_tags(world, t);
    let context = crate::sim::weather::context_of(&world_tags);
    let read = Read::new(&context).holder(world.get::<Tags>(entity));
    let deltas = world
        .get_resource::<SimRuntime>()
        .map_or(&[][..], |runtime| {
            &runtime.deltas[runtime.delta_base.min(runtime.deltas.len())..]
        });
    flips
        .iter()
        .filter_map(|flip| {
            let compiled = table.find(flip.id)?;
            // The declaration the table compiled: the first the sim runs.
            let decl = declarations(world)
                .find(|(name, decl)| *name == &*compiled.name && runs(decl))
                .map(|(_, decl)| decl);
            let mut lines = Vec::new();
            for input in decl.map(input_stats).into_iter().flatten().flatten() {
                lines_in_force(stats, &read, input, &mut lines);
            }
            Some(BandCrossed {
                holder: entity,
                at: t,
                band: CrossedBand::Stat {
                    stat: compiled.name.to_string(),
                    index: flip.band,
                },
                entered: flip.enter,
                delta: deltas
                    .iter()
                    .find(|&&(id, _)| id == flip.id)
                    .map(|&(_, amount)| amount),
                lines,
                source: None,
            })
        })
        .collect()
}

/// What moves a sim status, read before its bands move: its entry's ID,
/// its source while it lives and the lines in force on its holder's
/// `status_rate`.
#[derive(Debug)]
pub(crate) struct StatusCause {
    pub(crate) effect: Option<String>,
    pub(crate) source: Option<Entity>,
    pub(crate) lines: Vec<CrossingLine>,
}

/// Keeps the crossings of `entity`'s sim status numbered `serial` for the
/// next pass to send: each band of `left`, then each of `entered`, at
/// `at`, or without one at the sim's time for the holder: its event's
/// while it is in process and else now, never before its own last event,
/// which abstract mode's stamp may be.
pub(crate) fn status_crossed(
    world: &mut World,
    entity: Entity,
    serial: u64,
    at: Option<u64>,
    cause: &StatusCause,
    left: &[usize],
    entered: &[usize],
) {
    let landed = || {
        let at = time_for(world, entity)?;
        let last = world.get::<SimState>(entity).map_or(0, last_event);
        Some(at.max(last))
    };
    let Some(at) = at.or_else(landed) else {
        return;
    };
    let Some(runtime) = world.get_resource_mut::<SimRuntime>() else {
        return;
    };
    let bands = left
        .iter()
        .map(|&index| (index, false))
        .chain(entered.iter().map(|&index| (index, true)));
    for (index, entered) in bands {
        runtime.crossings.push(BandCrossed {
            holder: entity,
            at,
            band: CrossedBand::Status {
                effect: cause.effect.clone(),
                serial,
                index,
            },
            entered,
            delta: None,
            lines: cause.lines.clone(),
            source: cause.source,
        });
    }
}

/// Sends the crossings built since a pass last did, oldest first, the
/// buffer's room kept.
fn send_crossings(world: &mut World) {
    let Some(runtime) = world.get_resource_mut::<SimRuntime>() else {
        return;
    };
    if runtime.crossings.is_empty() {
        return;
    }
    let mut crossings = std::mem::take(&mut runtime.crossings);
    if let Some(queue) = world.get_resource_mut::<EventQueue<BandCrossed>>() {
        queue.append(&mut crossings);
    }
    crossings.clear();
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>()
        && runtime.crossings.is_empty()
    {
        runtime.crossings = crossings;
    }
}

/// Drops the crossings not yet sent and the deltas kept: a restore's,
/// whose World they belonged to is replaced.
pub(crate) fn drop_crossings(world: &mut World) {
    if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
        runtime.crossings.clear();
        runtime.deltas.clear();
        runtime.delta_base = 0;
    }
}

/// Grants `tag` to `entity` for one of its stat bands: into its [`Tags`]
/// when no band of its grants it yet and it did not carry it.
fn grant_tag(world: &mut World, entity: Entity, tag: &str) {
    let carried = world
        .get::<Tags>(entity)
        .is_some_and(|tags| tags.iter().any(|name| name == tag));
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    match state
        .granted
        .binary_search_by(|row| row.tag.as_str().cmp(tag))
    {
        Ok(at) => state.granted[at].owners += 1,
        Err(at) => state.granted.insert(
            at,
            GrantRow {
                tag: tag.to_owned(),
                owners: 1,
                prior: carried,
            },
        ),
    }
    if !carried {
        if !world.has::<Tags>(entity) {
            world.insert(entity, Tags::default());
        }
        if let Some(tags) = world.get_mut::<Tags>(entity) {
            tags.insert(tag.to_owned());
        }
    }
}

/// Gives back one stat band's grant of `tag`: it leaves when no band of
/// `entity`'s and no effect on it grants it and it did not carry it before.
fn release_tag(world: &mut World, entity: Entity, tag: &str) {
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    let Ok(at) = state
        .granted
        .binary_search_by(|row| row.tag.as_str().cmp(tag))
    else {
        return;
    };
    let row = &mut state.granted[at];
    row.owners = row.owners.saturating_sub(1);
    if row.owners > 0 {
        return;
    }
    let prior = row.prior;
    state.granted.remove(at);
    // A tag an effect still grants stays, that effect's to take off.
    if !prior
        && !crate::damage::effects::takes_over_grant(world, entity, tag)
        && let Some(tags) = world.get_mut::<Tags>(entity)
    {
        tags.remove(tag);
    }
}

/// Takes `entity` out of world time: its sim statuses end, quietly, since
/// none moves or ends on a target the sim does not run; the tags its stat
/// bands granted go, as each band's exit gives them back; then its
/// [`SimState`]. Its values and its other statuses stay as they stand.
pub(crate) fn leave_run(world: &mut World, entity: Entity) {
    for serial in sim_instances(world, entity) {
        crate::damage::effects::end_effect_serial_quietly(world, entity, serial);
    }
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    let mut granted: Vec<String> = Vec::with_capacity(state.granted.len());
    for row in &mut state.granted {
        row.owners = 1;
        granted.push(row.tag.clone());
    }
    for tag in granted {
        release_tag(world, entity, &tag);
    }
    world.remove_component::<SimState>(entity);
}

/// Whether a stat band of `entity`'s still grants `tag`, asked by an effect
/// giving back its own grant of a tag the entity did not carry before: the
/// tag then stays, and the band's row is the one that takes it off.
pub(crate) fn takes_over_grant(world: &mut World, entity: Entity, tag: &str) -> bool {
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return false;
    };
    let Ok(at) = state
        .granted
        .binary_search_by(|row| row.tag.as_str().cmp(tag))
    else {
        return false;
    };
    state.granted[at].prior = false;
    true
}

/// Whether the value of the stat whose ID is `id` moves between `state`'s
/// events: a dynamic span still moving, a derived value whose source moves,
/// a stat whose declared lines read a moving value.
fn moves(table: &SimTable, state: &SimState, id: StatId, depth: u8) -> bool {
    if depth > 16 {
        return false;
    }
    let Some(compiled) = table.find(id) else {
        return false;
    };
    if compiled.motion.is_some() {
        return state.span_of(id).is_some_and(Span::moving);
    }
    if let Some(source) = compiled.from.as_ref().and_then(|from| from.input.stat())
        && moves(table, state, source, depth + 1)
    {
        return true;
    }
    compiled.lines.iter().any(|line| {
        line.amount
            .stat()
            .is_some_and(|source| moves(table, state, source, depth + 1))
    })
}

/// Whether the stat whose ID is `id` reads a value that moves between
/// `state`'s events at `t`, which the holder's grid samples: as [`moves`]
/// reads it, and a derived stat `from` its space's moving span too.
fn drifts(
    world: &impl PassReads,
    entity: Entity,
    table: &SimTable,
    state: &SimState,
    id: StatId,
    t: u64,
    depth: u8,
) -> bool {
    if depth > 16 {
        return false;
    }
    let Some(compiled) = table.find(id) else {
        return false;
    };
    if compiled.motion.is_some() {
        return state.span_of(id).is_some_and(Span::moving);
    }
    let reads = |source| drifts(world, entity, table, state, source, t, depth + 1);
    if let Some(from) = &compiled.from {
        let moving = match &from.space {
            Some((stat, _)) => world.space_moves(entity, state.space, *stat, t),
            None => from.input.stat().is_some_and(reads),
        };
        if moving {
            return true;
        }
    }
    compiled
        .lines
        .iter()
        .any(|line| line.amount.stat().is_some_and(reads))
}

/// `name`'s value for `entity` as its events read it now, in its context:
/// what `explain rate` lists.
pub(crate) fn input_value(
    world: &World,
    entity: Entity,
    state: &SimState,
    stats: &Stats,
    read: &Read<'_>,
    name: &str,
) -> f64 {
    let _ = entity;
    let input = compile_stat(world, name);
    read_input(stats, read, &state.spans, input)
}

/// The bands of `state`'s stat whose ID is `id`: each band's index, level,
/// side and membership, and the world time its span flips it ([`NEVER`]
/// for a span that does not reach it).
pub(crate) fn bands_ahead(
    world: &World,
    state: &SimState,
    id: StatId,
) -> Vec<(usize, f64, bool, bool, u64)> {
    let (Some(table), Some(span)) = (world.get_resource::<SimTable>(), state.span_of(id)) else {
        return Vec::new();
    };
    let Some(compiled) = table.find(id) else {
        return Vec::new();
    };
    let mask = state.band_mask(id);
    compiled
        .bands
        .iter()
        .enumerate()
        .map(|(band, spec)| {
            let held = mask & (1 << band) != 0;
            let (level, at) = if held {
                let exit = f64::from(spec.exit_level());
                (exit, span.crossing(exit, spec.below, true))
            } else {
                let level = f64::from(spec.level);
                (level, span.crossing(level, !spec.below, false))
            };
            (band, level, spec.below, held, at.unwrap_or(NEVER))
        })
        .collect()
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
    let (max, ranges) = status_ranges(effect);
    let Some(state) = world.get_mut::<SimState>(entity) else {
        return;
    };
    start_status_in(state, serial, x, at, hours, max, ranges);
    mark(world, entity);
}

/// A sim status's intensity bound and its bands' drawn ranges, each band
/// with a range: what [`status_start`] draws from.
pub(crate) fn status_ranges(effect: &Effect) -> (f64, Vec<(u32, f32, f32)>) {
    let max = f64::from(effect.intensity().map_or(1.0, |(max, _)| max));
    let ranges: Vec<(u32, f32, f32)> = (0..effect.band_count())
        .filter_map(|band| {
            let (low, high) = effect.band_level(band);
            high.map(|high| (band as u32, low, high))
        })
        .collect();
    (max, ranges)
}

/// [`status_start`] on the holder's `state`, from [`status_ranges`]' answer;
/// the caller marks.
pub(crate) fn start_status_in(
    state: &mut SimState,
    serial: u64,
    x: f64,
    at: u64,
    hours: Option<f64>,
    max: f64,
    ranges: Vec<(u32, f32, f32)>,
) {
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
}

/// Ends `entity`'s sim status instance numbered `serial` `hours` world
/// hours from the sim's time for it at the latest (redo 8.9's second
/// part, §2.3): a use's status, bounded by its advert's hours, so a status
/// a load orphans still ends. Nothing for an instance the sim holds no
/// span of.
pub(crate) fn bound_status(world: &mut World, entity: Entity, serial: u64, hours: f32) {
    let Some(at) = time_for(world, entity) else {
        return;
    };
    let Some(hour_ms) = hour_ms(world) else {
        return;
    };
    let until = at.saturating_add((f64::from(hours) * hour_ms as f64).round().max(1.0) as u64);
    end_status_at(world, entity, serial, until);
}

/// World milliseconds in an hour of the calendar the World runs on, when
/// it runs the sim clock: a use's hours and abstract mode's (§2.9).
pub(crate) fn hour_ms(world: &World) -> Option<u64> {
    crate::sim::clock::calendar_ahead(world)
        .map(|calendar| calendar.day_ms() / u64::from(calendar.hours_per_day().max(1)))
}

/// Ends `entity`'s sim status instance numbered `serial` at world time
/// `until` at the latest: an activity's status, ended with it (redo 8.9's
/// second part, §2.9). Nothing for an instance the sim holds no span of.
pub(crate) fn end_status_at(world: &mut World, entity: Entity, serial: u64, until: u64) {
    let Some(status) = world
        .get_mut::<SimState>(entity)
        .and_then(|state| state.status_mut(serial))
    else {
        return;
    };
    if until < status.end {
        status.end = until;
        mark(world, entity);
    }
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

/// [`settle`] for each of `holders` in turn, and again while one's events
/// marked another before now (redo 8.9's second part): past the pass's
/// budget a lagging space's event reaches its occupants at its own time,
/// and a lagging contributor's its space, so a [`mark`] after it finds
/// each settled. The caller lists spaces before their occupants.
pub(crate) fn settle_together(world: &mut World, holders: &[Option<Entity>]) {
    let Some(now) = now_of(world) else {
        return;
    };
    loop {
        for &entity in holders.iter().flatten() {
            settle(world, entity);
        }
        let due = |entity: Entity| {
            !in_process(world, entity)
                && world
                    .get::<SimState>(entity)
                    .and_then(SimState::due)
                    .is_some_and(|due| due <= now)
        };
        if !holders.iter().flatten().any(|&entity| due(entity)) {
            return;
        }
    }
}

/// Marks `entity`'s pending change at world time now: its inputs moved
/// (an effect's lines or tags, a world source), so the pass reads them
/// again at this time. The set's code settles the holder first; a holder
/// in process, or not started, takes no mark. Under a stamp of abstract
/// mode's before the holder's last event, the mark is at that event: its
/// spans stay where they are, and a mark it holds stays if it is earlier.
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
    // Never before its own last event: abstract mode's stamp may be
    // earlier than a holder that lived on, whose spans stay where they
    // are. A mark it holds from a later live change moves back there.
    let last = last_event(state);
    let stamped_back = now < last;
    let now = now.max(last);
    debug_assert!(
        state.next > now
            && state
                .pending
                .is_none_or(|pending| pending == now || (stamped_back && pending > now)),
        "sim: {entity:?} changed before it settled (next {}, pending {:?}, now {now})",
        state.next,
        state.pending
    );
    let pending = state.pending.map_or(now, |pending| pending.min(now));
    if let Some(state) = world.get_mut::<SimState>(entity) {
        state.pending = Some(pending);
    }
}

/// Whether an event of `entity`'s reads its plain stat `stat`: for a stat it
/// has, or, `entity` a space, for one its occupants may have, which its
/// event reaches. A primary counts as read by any stat of its holder that
/// reads one, since a line on what is read may be counted per it.
pub(crate) fn reads(world: &World, entity: Entity, stat: &str) -> bool {
    let (true, Some(stats), Some(table)) = (
        world.has::<SimState>(entity),
        world.get::<Stats>(entity),
        world.get_resource::<SimTable>(),
    ) else {
        return false;
    };
    let id = StatId::of(stat);
    let held = |compiled: &&Compiled| stats.base_id(compiled.id).is_some();
    let own = || table.stats.iter().filter(held).flat_map(Compiled::reads);
    let lent = |compiled: &Compiled| {
        let from = compiled.from.as_ref().and_then(|from| from.space.as_ref());
        from.is_some_and(|(read, _)| *read == id)
    };
    own().any(|read| read == id)
        || (world.has::<crate::sim::spaces::Space>(entity) && table.stats.iter().any(lent))
        || (is_primary(world, stat) && own().next().is_some())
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
/// simulate `stat`, or `stat` is a derived one: its value is its source's,
/// read again at each event, and the holder's next one writes its mirror
/// again, whatever a caller did to it on this answer. Under a stamp of
/// abstract mode's before the holder's last event, the amount lands at
/// that event, on the value it holds there: no span moves back.
pub fn add_delta(world: &mut World, entity: Entity, stat: &str, amount: f64) -> bool {
    let id = StatId::of(stat);
    if !world.has::<SimState>(entity) || !amount.is_finite() {
        return false;
    }
    let derived = world
        .get_resource::<SimTable>()
        .and_then(|table| table.find(id))
        .is_some_and(|compiled| compiled.from.is_some());
    if derived {
        if !in_process(world, entity) {
            changed(world, entity);
        }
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
        note_delta(world, id, amount);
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
    // At its own last event, when abstract mode's stamp is before it: the
    // amount lands on the value it holds, and no span moves back.
    let now = world
        .get::<SimState>(entity)
        .map_or(now, |state| now.max(last_event(state)));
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

/// Whether `entity` simulates `stat` as it stands, with no settle: what
/// [`settled_value`] answers for.
pub(crate) fn simulated(world: &World, entity: Entity, stat: &str) -> bool {
    world
        .get::<SimState>(entity)
        .is_some_and(|state| state.span_of(StatId::of(stat)).is_some())
}

/// Whether `entity` can spend `amount` of `stat`: for a stat it
/// simulates, its settled value now less the amount at least the stat's
/// minimum, so a clamp never makes a use free; for any other, a base of at
/// least the amount, as before the sim. Under a stamp of abstract mode's
/// before the holder's last event, the value is that event's, where
/// [`add_delta`] lands the spend.
pub(crate) fn affords(world: &World, entity: Entity, stat: &str, amount: f32) -> bool {
    if let Some(state) = world.get::<SimState>(entity)
        && let Some(span) = state.span_of(StatId::of(stat))
        && let Some(now) = now_of(world)
    {
        return span.value_at(now.max(last_event(state))) - f64::from(amount) >= span.min;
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
    /// The character tier's fork on the system workers ([`tier`]).
    tier: tier::TierFork,
    /// A round's holders and their events, the holders its events marked
    /// and the merge's buffers, kept so a warm step allocates little.
    round: Vec<(RoundOrder, Entity)>,
    rounds: Rounds,
    marked: Vec<Entity>,
    joined: Vec<((bool, u64), Entity)>,
    merged: Vec<((bool, u64), Entity)>,
}

/// A round's events (redo 8.9's second part, §2.10), the live pass's and
/// abstract mode's alike: each holder's serial half at once, in the
/// round's order, its next event's solve gathered; then the round's
/// solves mapped on the system workers in chunks of [`ROUND_CHUNK`] and
/// scattered in index order, so every worker count gives the serial run's.
#[derive(Default)]
pub(crate) struct Rounds {
    ran: Vec<Entity>,
    /// The holders whose events the character tier's fork ran whole, each
    /// with its next event, solved on the workers ([`tier`]).
    early: Vec<(Entity, u64)>,
    /// The round's solves, its first `batch.used`; past them, kept for
    /// their room (redo 8.11, KP6).
    batch: Batch,
    solved: Vec<u64>,
}

/// A round's gathered solves, each kept with its lists' room after the
/// round: an event takes the next one, cleared by its gather.
#[derive(Default)]
pub(crate) struct Batch {
    solves: Vec<Solve>,
    used: usize,
}

impl Batch {
    /// The next solve to gather into: a kept one, or a fresh one under the
    /// reference switch, as the old pass pushed.
    fn next_item(&mut self, world: &World) -> &mut Solve {
        if reference(world) {
            self.solves.truncate(self.used);
        }
        if self.used == self.solves.len() {
            self.solves.push(Solve::default());
        }
        self.used += 1;
        &mut self.solves[self.used - 1]
    }
}

impl Rounds {
    /// The serial half of `entity`'s event at world time `t`, its next
    /// event's solve gathered (its `next` left at [`NEVER`] until
    /// [`finish`](Self::finish)).
    pub(crate) fn event(&mut self, world: &mut World, entity: Entity, t: u64) {
        remember_round(world, t);
        let before = self.batch.used;
        run_event_into(world, entity, t, None, Some(&mut self.batch));
        if self.batch.used > before {
            self.ran.push(entity);
        }
    }

    /// The round's next events solved on the system workers and scattered;
    /// the round emptied.
    pub(crate) fn finish(&mut self, world: &mut World) {
        forget_round(world);
        // The batch and the round's holders are taken before the map, so a
        // share's panic leaves nothing the next round would pair with its own
        // results.
        let solves = std::mem::take(&mut self.batch.solves);
        let len = std::mem::take(&mut self.batch.used);
        let mut ran = std::mem::take(&mut self.ran);
        self.solved.clear();
        self.batch.solves = tungsten_core::workers::map(
            world,
            solves,
            len,
            ROUND_CHUNK,
            ROUND_MIN,
            &mut self.solved,
            solve_range,
        );
        for (&entity, &next) in ran.iter().zip(&self.solved) {
            // A holder settled again since its serial half, a mark and a
            // settle at its time, solved its own next event then: kept.
            if let Some(state) = world.get_mut::<SimState>(entity)
                && state.next == NEVER
            {
                state.next = next;
            }
        }
        for &(entity, next) in &self.early {
            if let Some(state) = world.get_mut::<SimState>(entity)
                && state.next == NEVER
            {
                state.next = next;
            }
        }
        self.early.clear();
        if reference(world) {
            self.batch.solves.clear();
        }
        ran.clear();
        self.ran = ran;
    }
}

/// Merges `joined`, sorted by save order, into `chosen`, sorted the same
/// way, each holder once, through `buffer`: the pass's marked join (A16).
fn merge_sorted(
    chosen: &mut Vec<((bool, u64), Entity)>,
    joined: &[((bool, u64), Entity)],
    buffer: &mut Vec<((bool, u64), Entity)>,
) {
    use std::cmp::Ordering;
    buffer.clear();
    buffer.reserve(chosen.len() + joined.len());
    let (mut i, mut j) = (0, 0);
    while i < chosen.len() && j < joined.len() {
        match chosen[i].0.cmp(&joined[j].0) {
            Ordering::Less => {
                buffer.push(chosen[i]);
                i += 1;
            }
            Ordering::Greater => {
                buffer.push(joined[j]);
                j += 1;
            }
            Ordering::Equal => {
                buffer.push(chosen[i]);
                i += 1;
                j += 1;
            }
        }
    }
    buffer.extend_from_slice(&chosen[i..]);
    buffer.extend_from_slice(&joined[j..]);
    std::mem::swap(chosen, buffer);
}

/// A holder's place in a round: its tier, then its save order.
type RoundOrder = (u32, (bool, u64));

/// A round's solves map on the system workers in chunks of this many, and
/// a round of fewer than [`ROUND_MIN`] stays serial (redo 8.9's §2.11).
pub(crate) const ROUND_CHUNK: usize = 16;
pub(crate) const ROUND_MIN: usize = 64;

impl Pass {
    /// The step's pass: the holders due by now processed, then the band
    /// crossings built since the pass before sent, oldest first, this
    /// pass's own last ([`BandCrossed`]).
    pub(crate) fn run(&mut self, world: &mut World) {
        self.run_due(world);
        send_crossings(world);
    }

    /// Processes the holders due by now (§5.4): at most the budget a step,
    /// the oldest due first by due time and save order, and every holder
    /// due for longer than the horizon whatever the budget; in rounds, each
    /// round one event of each chosen holder in save order, until none is
    /// due. A World without a holder returns at once.
    fn run_due(&mut self, world: &mut World) {
        if !world.has_any::<SimState>() {
            return;
        }
        if !world.has_resource::<SimClock>() {
            return;
        }
        // The interrupts raised since the last pass, by a settle elsewhere,
        // first: none outlives a pass (redo 8.9's second part).
        drain_interrupts(world);
        let clock = world.resource::<SimClock>();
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
            drain_interrupts(world);
            return;
        }
        let overdue = now.saturating_sub(horizon.saturating_mul(step));
        #[cfg(test)]
        let reference_chosen = chosen_by_sort(&self.due, budget, overdue);
        // The first `budget` holders by (due, key) and every one due
        // before `overdue`, which come first in that order: the first `n`,
        // taken by a partition, not a sort of the whole backlog (redo
        // 8.11, KP6). Keys differ, so the first `n` are one set.
        let late = self.due.iter().filter(|&&(due, ..)| due < overdue).count();
        #[cfg(test)]
        if let Some(trace) = world.get_resource_mut::<EventTrace>() {
            trace.passes.push((self.due.len(), late, budget));
        }
        #[cfg(test)]
        let late = if world.has_resource::<PartitionAtBudget>() {
            0
        } else {
            late
        };
        let n = budget.max(late).min(self.due.len());
        if n < self.due.len() {
            self.due
                .select_nth_unstable_by_key(n, |&(due, key, _)| (due, key));
        }
        self.chosen.clear();
        self.chosen
            .extend(self.due[..n].iter().map(|&(_, key, entity)| (key, entity)));
        self.chosen.sort_unstable_by_key(|&(key, _)| key);
        #[cfg(test)]
        assert_eq!(
            self.chosen, reference_chosen,
            "the pass's partition chose other holders than the sort"
        );
        // In rounds by world time: each round the holders due at its time,
        // by tier (contributors, spaces outer first, the rest) and save
        // order, each event's serial half at once, so a tier reads the one
        // before it as it stood then (§5.3); then the round's next events
        // solved together on the system workers and scattered in index
        // order, so every worker count gives the serial run's.
        while let Some(at) = self.next_round(world, now) {
            self.round.sort_unstable_by_key(|&(order, _)| order);
            self.marked.clear();
            // The characters close the round: their tier forks on the
            // system workers when it is large enough ([`tier`]).
            let characters = self
                .round
                .partition_point(|&((tier, _), _)| tier != u32::MAX);
            let forks = self.tier.forks(world, self.round.len() - characters);
            let serial = if forks { characters } else { self.round.len() };
            for i in 0..serial {
                let entity = self.round[i].1;
                self.rounds.event(world, entity, at);
                if let Some(runtime) = world.get_resource_mut::<SimRuntime>() {
                    self.marked.append(&mut runtime.marked);
                }
            }
            if forks {
                self.tier.run(
                    world,
                    &mut self.rounds,
                    &self.round[characters..],
                    at,
                    &mut self.marked,
                );
            }
            self.rounds.finish(world);
            // The holders the round's events marked join the step: by save
            // order, merged once into `chosen`, sorted the same way.
            if !self.marked.is_empty() {
                let order = order_of(world);
                self.joined.clear();
                self.joined.extend(
                    self.marked
                        .iter()
                        .map(|&entity| (order.key(entity), entity)),
                );
                self.joined.sort_unstable_by_key(|&(key, _)| key);
                self.joined.dedup_by_key(|&mut (key, _)| key);
                merge_sorted(&mut self.chosen, &self.joined, &mut self.merged);
            }
        }
        drain_interrupts(world);
    }

    /// The next round: its world time, the earliest due at or before `now`
    /// among the chosen, and its holders in `round`, each with its tier and
    /// key, in one scan of the chosen (redo 8.11, KP6); `None` when none is
    /// due. Under the reference switch, the old two scans.
    fn next_round(&mut self, world: &World, now: u64) -> Option<u64> {
        self.round.clear();
        if reference(world) {
            let at = self
                .chosen
                .iter()
                .filter_map(|&(_, entity)| world.get::<SimState>(entity).and_then(SimState::due))
                .filter(|&due| due <= now)
                .min()?;
            for &(key, entity) in &self.chosen {
                if world.get::<SimState>(entity).and_then(SimState::due) == Some(at) {
                    let tier = crate::sim::spaces::tier_of(world, entity);
                    self.round.push(((tier, key), entity));
                }
            }
            return Some(at);
        }
        let mut at = None;
        for &(key, entity) in &self.chosen {
            let Some(due) = world.get::<SimState>(entity).and_then(SimState::due) else {
                continue;
            };
            if due > now || at.is_some_and(|at| due > at) {
                continue;
            }
            if at != Some(due) {
                // An earlier time: the round so far was a later one's.
                at = Some(due);
                self.round.clear();
            }
            self.round.push(((0, key), entity));
        }
        // Tiers are read for the round's holders alone, after the scan.
        for (order, entity) in &mut self.round {
            order.0 = crate::sim::spaces::tier_of(world, *entity);
        }
        at
    }
}

/// The holders the old pass chose from `due`: the whole backlog sorted by
/// (due, key), the first `budget` and every one due before `overdue`, then
/// sorted by key. The reference the partition is checked against on every
/// pass of the kit's tests.
#[cfg(test)]
fn chosen_by_sort(
    due: &[(u64, (bool, u64), Entity)],
    budget: usize,
    overdue: u64,
) -> Vec<((bool, u64), Entity)> {
    let mut due = due.to_vec();
    due.sort_unstable_by_key(|&(due, key, _)| (due, key));
    let mut chosen: Vec<((bool, u64), Entity)> = due
        .iter()
        .enumerate()
        .filter(|&(i, &(due, ..))| i < budget || due < overdue)
        .map(|(_, &(_, key, entity))| (key, entity))
        .collect();
    chosen.sort_unstable_by_key(|&(key, _)| key);
    chosen
}

#[path = "pass_tier.rs"]
mod tier;

#[cfg(test)]
#[path = "../tests/sim_pass.rs"]
mod tests;
