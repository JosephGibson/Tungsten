//! A system's parallel map (`D-311`): a fork over owned inputs on worker
//! threads of the map's own, cut into fixed chunks and laid out in index
//! order, so its output is one serial call's bit for bit at every worker
//! count.
//!
//! A system moves what its work reads into one value, `shared`, and calls
//! [`map`] over a length: each participant, the calling thread among them,
//! claims chunks of the range through one atomic counter and appends its
//! outputs, and the caller appends each chunk's outputs to `out` in index
//! order and takes `shared` back. Threads cannot borrow from the World, so a
//! component the work reads is gathered or moved out first; `Send` and
//! `Sync` are bounds of the call alone (`D-131`), never of a component or a
//! resource.
//!
//! A system whose work is a row loop over World columns calls
//! [`lease_map`] instead: its query's columns are lent to the same threads
//! by value ([`crate::ecs::lease`]), read columns whole and written ones in
//! owned chunks of rows that come home in index order, so the World and the
//! outputs are one serial loop's bit for bit at every worker count.
//!
//! [`SystemWorkers`] holds the participants. `App::run` inserts it at the
//! physics step's count; `App::new`, the harness, the tests and the counter
//! guards insert none, so their maps run serially.

use std::any::Any;
use std::fmt;
use std::ops::Range;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::ecs::World;
use crate::ecs::lease::{LeaseData, LeaseRows};
use crate::ecs::query::{QueryData, QueryFilter};

/// How long the calling thread spins for a worker's answer before it blocks:
/// a map's shares end within microseconds of its own.
const ANSWER_SPIN: Duration = Duration::from_micros(50);

/// The threads a system's [`map`] forks on, the calling thread among them: a
/// World resource. The threads start at the first map that forks, so a game
/// whose maps stay under their minimum starts none.
pub struct SystemWorkers {
    participants: u32,
    /// Whether every map of more than one chunk forks, in chunks of
    /// `forced_chunk`, whatever its minimum, as the tests ask.
    fork_any: bool,
    forced_chunk: u32,
    pool: Option<Box<Pool>>,
    /// Tests: the worker threads that have ended, across every pool made.
    #[cfg(test)]
    exits: Arc<AtomicUsize>,
}

impl fmt::Debug for SystemWorkers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SystemWorkers")
            .field("participants", &self.participants)
            .field("fork_any", &self.fork_any)
            .field("forced_chunk", &self.forced_chunk)
            .field("started", &self.pool.is_some())
            .finish_non_exhaustive()
    }
}

impl SystemWorkers {
    /// The most participants a map takes.
    pub const MAX: usize = 16;

    /// `participants` threads, the calling thread among them, clamped to 1
    /// through [`Self::MAX`]; 1 maps serially.
    #[must_use]
    pub fn new(participants: usize) -> Self {
        Self {
            participants: participants.clamp(1, Self::MAX) as u32,
            fork_any: false,
            forced_chunk: 0,
            pool: None,
            #[cfg(test)]
            exits: Arc::default(),
        }
    }

    /// For tests: `participants` threads that fork every map of more than one
    /// chunk, whatever its minimum, in chunks of `chunk` (at least 1) in place
    /// of the caller's, so a small test world runs the forked code.
    #[must_use]
    pub fn forced(participants: usize, chunk: usize) -> Self {
        Self {
            fork_any: true,
            forced_chunk: chunk.clamp(1, u32::MAX as usize) as u32,
            ..Self::new(participants)
        }
    }

    /// The participants, the calling thread among them.
    #[must_use]
    pub fn participants(&self) -> usize {
        self.participants as usize
    }

    /// Whether the threads have started.
    #[must_use]
    pub fn started(&self) -> bool {
        self.pool.is_some()
    }

    /// Whether [`Self::map`] forks a range of `len` in chunks of `chunk`
    /// from `min`: with two participants or more and more than one chunk,
    /// and `len` at `min` or above unless the workers are
    /// [forced](Self::forced). A system that keeps its serial code calls the
    /// map only when this holds; that code must then give what `f` gives over
    /// `0..len`, which the system's own tests hold at forced counts.
    #[must_use]
    pub fn forks(&self, len: usize, chunk: usize, min: usize) -> bool {
        self.participants > 1 && len > self.chunk(chunk) && (self.fork_any || len >= min)
    }

    /// The chunk a map takes: the caller's, at least 1, or the forced one.
    fn chunk(&self, chunk: usize) -> usize {
        if self.fork_any {
            self.forced_chunk as usize
        } else {
            chunk.max(1)
        }
    }

    /// [`map`] on these threads.
    pub fn map<S, O>(
        &mut self,
        shared: S,
        len: usize,
        chunk: usize,
        min: usize,
        out: &mut Vec<O>,
        f: fn(&S, Range<usize>, &mut Vec<O>),
    ) -> S
    where
        S: Send + Sync + 'static,
        O: Send + 'static,
    {
        if !self.forks(len, chunk, min) {
            f(&shared, 0..len, out);
            return shared;
        }
        let chunk = self.chunk(chunk);
        // The pool is out of `self` for the fork: when a share panics, the
        // unwinding drops it, joining its threads, and the next fork starts
        // fresh ones rather than reading this fork's late answers.
        let mut pool = self.pool.take().unwrap_or_else(|| Box::new(self.start()));
        let shared = fork(&mut pool, shared, len, chunk, out, f);
        self.pool = Some(pool);
        shared
    }

    /// The pool, made at the first fork. Cold and out of line: it runs once.
    #[cold]
    #[inline(never)]
    fn start(&self) -> Pool {
        #[cfg(test)]
        let pool = Pool::new(self.participants as usize, &self.exits);
        #[cfg(not(test))]
        let pool = Pool::new(self.participants as usize);
        pool
    }

    /// Tests: the worker threads that have ended so far.
    #[cfg(test)]
    pub(crate) fn exits(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.exits)
    }
}

/// The forked map on `pool`; out of line, so a map that stays serial holds a
/// call.
#[inline(never)]
fn fork<S, O>(
    pool: &mut Pool,
    shared: S,
    len: usize,
    chunk: usize,
    out: &mut Vec<O>,
    f: fn(&S, Range<usize>, &mut Vec<O>),
) -> S
where
    S: Send + Sync + 'static,
    O: Send + 'static,
{
    let threads = pool
        .threads
        .get_mut()
        .unwrap_or_else(PoisonError::into_inner);
    if threads.senders.is_empty() {
        // Every spawn was refused: the calling thread maps alone.
        f(&shared, 0..len, out);
        return shared;
    }
    let chunks = len.div_ceil(chunk);
    let mut results = Vec::new();
    results.resize_with(threads.senders.len() + 1, || Mutex::new(None));
    let job = Arc::new(MapJob {
        shared,
        len,
        chunk,
        chunks,
        next: AtomicUsize::new(0),
        f,
        results,
    });
    for sender in &threads.senders {
        let share: Arc<dyn Share> = job.clone();
        sender
            .send(share)
            .expect("a map worker ended before its pool");
    }
    job.run(0);
    let waited = Instant::now();
    for _ in 0..threads.senders.len() {
        loop {
            match threads.answers.try_recv() {
                Ok(_) => break,
                Err(mpsc::TryRecvError::Empty) if waited.elapsed() < ANSWER_SPIN => {
                    std::hint::spin_loop();
                }
                Err(_) => {
                    threads
                        .answers
                        .recv()
                        .expect("a map worker ended before its pool");
                    break;
                }
            }
        }
    }
    // A worker that answered without its outputs panicked in its share.
    let complete = job.results.iter().all(|slot| {
        slot.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    });
    assert!(complete, "a worker's share of a system's map panicked");
    let job = Arc::try_unwrap(job)
        .ok()
        .expect("every map worker drops its share before it answers");
    // A participant claims its chunks in rising order, so its outputs are in
    // chunk order: the chunks are laid out by index from the counts.
    let mut at = vec![(0usize, 0usize); chunks];
    let mut total = 0;
    let mut outputs = Vec::with_capacity(job.results.len());
    for (participant, slot) in job.results.into_iter().enumerate() {
        let taken = slot
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .expect("checked above");
        for &(chunk, count) in &taken.spans {
            at[chunk] = (participant, count);
            total += count;
        }
        outputs.push(taken.out.into_iter());
    }
    out.reserve(total);
    for &(participant, count) in &at {
        out.extend(outputs[participant].by_ref().take(count));
    }
    job.shared
}

/// `f` over `0..len`, its outputs appended to `out`, forked on the World's
/// [`SystemWorkers`] when there are two participants or more, `len` is at
/// least `min` and more than one `chunk`; one call `f(&shared, 0..len, out)`
/// otherwise. Returns `shared`.
///
/// Forked, the range is cut into chunks of `chunk` that the participants
/// claim; each chunk's outputs go to `out` in index order. The output equals
/// the serial call's whenever `f`'s output for a range is the concatenation
/// of its outputs for any split of that range, which holds when each item's
/// outputs depend only on the item and on `shared`. An item may give any
/// number of outputs. `f` only appends to the vector it is handed and never
/// reads it: forked, it is a participant's own, holding that participant's
/// earlier chunks; serially, it is `out` with whatever `out` held.
///
/// # Panics
///
/// When a worker's share panicked, as the serial call would have.
pub fn map<S, O>(
    world: &mut World,
    shared: S,
    len: usize,
    chunk: usize,
    min: usize,
    out: &mut Vec<O>,
    f: fn(&S, Range<usize>, &mut Vec<O>),
) -> S
where
    S: Send + Sync + 'static,
    O: Send + 'static,
{
    if let Some(workers) = world.get_resource_mut::<SystemWorkers>() {
        workers.map(shared, len, chunk, min, out, f)
    } else {
        f(&shared, 0..len, out);
        shared
    }
}

/// Whether [`map`] forks on the World's [`SystemWorkers`]: never without
/// them; see [`SystemWorkers::forks`].
#[must_use]
pub fn forks(world: &World, len: usize, chunk: usize, min: usize) -> bool {
    world
        .get_resource::<SystemWorkers>()
        .is_some_and(|workers| workers.forks(len, chunk, min))
}

/// The rows a [`lease_map`] of `Q` over `F` lends: the rows of every
/// matching archetype, which is the fork's length.
#[must_use]
pub fn lease_len<Q: LeaseData, F: QueryFilter>(world: &World) -> usize {
    world.lease_len::<Q, F>()
}

/// Whether [`lease_map`] of `Q` over `F` forks on the World's
/// [`SystemWorkers`], its length the rows the lease lends.
#[must_use]
pub fn lease_forks<Q: LeaseData, F: QueryFilter>(world: &World, chunk: usize, min: usize) -> bool {
    world
        .get_resource::<SystemWorkers>()
        .is_some_and(|workers| {
            workers.participants > 1 && workers.forks(world.lease_len::<Q, F>(), chunk, min)
        })
}

/// `f` over the rows of every archetype that matches `Q` and `F`, in the
/// query's order (archetype order, then row order), `Q`'s columns lent for
/// the call: forked on the World's [`SystemWorkers`] as [`map`] forks, its
/// length the rows ([`lease_forks`]); one call `f` per archetype in place
/// otherwise, where nothing moves and the walk is the query's own. Returns
/// `shared`.
///
/// Forked, each archetype's rows are cut into chunks of `chunk` (fixed by the
/// rows and the chunk alone, never by the participants): a read item's
/// column moves whole into the fork, a written item's moves into the chunks,
/// each row's value moved once out and once back, and every column is home
/// in index order before the call returns. Each participant claims chunks
/// through one counter; each chunk's outputs go to `out` in index order. `f`
/// writes only the rows it is handed and appends their outputs, so the World
/// and `out` equal the serial call's whenever each row's writes and outputs
/// depend only on that row and `shared`: no sum across rows inside `f`, no
/// interior mutability in `shared`, no memo that answers by chunk. `start`
/// counts rows in the lease's order, so an output tagged with it names the
/// row the serial pass would.
///
/// No row can move and nothing structural can happen while the columns are
/// out: the call holds `&mut World` from take to restore. A row that needs a
/// spawn, a despawn, an event or a first-come shared write gives an output,
/// and the caller applies it afterwards in the outputs' order, the serial
/// pass's.
///
/// # Panics
///
/// When `f` panicked, with the payload of the first chunk in the lease's
/// order that panicked, which is the serial call's, after every column is
/// back (the rows' values then any mix of written and unwritten, and `out`
/// unspecified: the serial path keeps what the rows before the panic pushed,
/// the forked path pushes nothing); when the lease names a component or the
/// entity twice, before anything moves.
pub fn lease_map<Q, F, S, O>(
    world: &mut World,
    shared: S,
    chunk: usize,
    min: usize,
    out: &mut Vec<O>,
    f: fn(&S, LeaseRows<'_, Q>, &mut Vec<O>),
) -> S
where
    Q: LeaseData,
    F: QueryFilter,
    S: Send + Sync + 'static,
    O: Send + 'static,
{
    Q::check_entities();
    if !lease_forks::<Q, F>(world, chunk, min) {
        lease_serial::<Q, F, S, O>(world, &shared, out, f);
        return shared;
    }
    let workers = world.resource_mut::<SystemWorkers>();
    let chunk = workers.chunk(chunk);
    // Out of `self` for the fork, as `map` takes it: an unwinding that
    // leaves this call drops it, joining its threads.
    let mut pool = workers
        .pool
        .take()
        .unwrap_or_else(|| Box::new(workers.start()));
    let (shared, failed, broken) =
        lease_fork::<Q, F, S, O>(world, &mut pool, shared, chunk, out, f);
    // A share's panic is caught on its thread, which answers and parks
    // again: the pool stays whole. A worker that ended (a refused send, a
    // share never answered) breaks it: it is dropped, as `map` drops its
    // pool on a panic, and the next fork starts fresh threads.
    if !broken {
        world.resource_mut::<SystemWorkers>().pool = Some(pool);
    }
    if let Some(payload) = failed {
        std::panic::resume_unwind(payload);
    }
    shared
}

/// [`lease_map`] in place: one call a matching archetype with rows, over the
/// query's own slices, as the query's own pass.
fn lease_serial<Q, F, S, O>(
    world: &mut World,
    shared: &S,
    out: &mut Vec<O>,
    f: fn(&S, LeaseRows<'_, Q>, &mut Vec<O>),
) where
    Q: LeaseData,
    F: QueryFilter,
{
    let mut start = 0;
    for (rows, slices) in world.query_mut_slices_filtered::<Q::Query<'_>, F>() {
        let iter = <Q::Query<'_> as QueryData<'_>>::iter(slices, rows);
        f(shared, LeaseRows::new(start, iter), out);
        start += rows;
    }
}

/// A value alone on its cache lines, so participants' chunk locks and
/// answer slots share none.
#[repr(align(64))]
struct Padded<T>(T);

/// One chunk of a lease: its archetype's place in the lease, its rows
/// there, its first row's index in the lease's order and its written sides.
struct LeaseChunk<P> {
    arch: usize,
    rows: Range<usize>,
    start: usize,
    part: P,
}

/// A participant's outputs, per chunk it took in rising order the chunk's
/// index and output count, and the first chunk whose `f` panicked, with the
/// panic.
struct LeaseTaken<O> {
    out: Vec<O>,
    spans: Vec<(usize, usize)>,
    failed: Option<(usize, Box<dyn Any + Send>)>,
}

impl<O> LeaseTaken<O> {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            spans: Vec::new(),
            failed: None,
        }
    }
}

struct LeaseJob<S, Q: LeaseData, O> {
    shared: S,
    lents: Vec<Q::Lent>,
    chunks: Vec<Padded<Mutex<LeaseChunk<Q::Part>>>>,
    next: AtomicUsize,
    /// The lowest chunk whose `f` panicked, or `usize::MAX`: a chunk past it
    /// would run rows the serial call never reached, so it is not run.
    failed: AtomicUsize,
    f: fn(&S, LeaseRows<'_, Q>, &mut Vec<O>),
    /// A participant's outputs, the caller's first.
    results: Vec<Padded<Mutex<Option<LeaseTaken<O>>>>>,
}

impl<S, Q, O> Share for LeaseJob<S, Q, O>
where
    S: Send + Sync,
    Q: LeaseData,
    O: Send,
{
    fn run(&self, participant: usize) {
        let mut taken = LeaseTaken::new();
        loop {
            let index = self.next.fetch_add(1, Ordering::Relaxed);
            if index >= self.chunks.len() {
                break;
            }
            // Every chunk below a failed one was claimed before it and runs.
            if self.failed.load(Ordering::Relaxed) < index {
                continue;
            }
            // Each chunk is claimed once, so its lock is never contended. The
            // panic of `f` is caught under the lock, which it leaves unpoisoned.
            let mut chunk = self.chunks[index]
                .0
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let LeaseChunk {
                arch,
                rows,
                start,
                part,
            } = &mut *chunk;
            let before = taken.out.len();
            let out = &mut taken.out;
            let ran = std::panic::catch_unwind(AssertUnwindSafe(|| {
                let slices = Q::slices(&self.lents[*arch], part, rows.clone());
                let iter = <Q::Query<'_> as QueryData<'_>>::iter(slices, rows.len());
                (self.f)(&self.shared, LeaseRows::new(*start, iter), out);
            }));
            match ran {
                Ok(()) => taken.spans.push((index, taken.out.len() - before)),
                Err(payload) => {
                    self.failed.fetch_min(index, Ordering::Relaxed);
                    taken.out.truncate(before);
                    // Claims rise, so a participant's first failure is its lowest.
                    taken.failed.get_or_insert((index, payload));
                }
            }
        }
        *self.results[participant]
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(taken);
    }
}

/// The forked lease on `pool`: the columns out, cut, run, joined and put
/// back, then the outputs laid out by chunk. Returns `shared` and, when a
/// share panicked, the panic to resume once the columns are back.
#[inline(never)]
#[allow(clippy::type_complexity)]
fn lease_fork<Q, F, S, O>(
    world: &mut World,
    pool: &mut Pool,
    shared: S,
    chunk: usize,
    out: &mut Vec<O>,
    f: fn(&S, LeaseRows<'_, Q>, &mut Vec<O>),
) -> (S, Option<Box<dyn Any + Send>>, bool)
where
    Q: LeaseData,
    F: QueryFilter,
    S: Send + Sync + 'static,
    O: Send + 'static,
{
    let threads = pool
        .threads
        .get_mut()
        .unwrap_or_else(PoisonError::into_inner);
    if threads.senders.is_empty() {
        // Every spawn was refused: the calling thread leases alone.
        lease_serial::<Q, F, S, O>(world, &shared, out, f);
        return (shared, None, false);
    }
    let mut leased = world.lease_take::<Q, F>();
    // Each archetype's rows in chunks; its written columns move into them
    // from the back, so the drains shift nothing and the columns keep their
    // room for the rows' return.
    let mut chunks: Vec<Padded<Mutex<LeaseChunk<Q::Part>>>> = Vec::new();
    let mut start = 0;
    for (arch, &(_, rows)) in leased.archetypes.iter().enumerate() {
        let first = chunks.len();
        let mut from = 0;
        while from < rows {
            let to = (from + chunk).min(rows);
            chunks.push(Padded(Mutex::new(LeaseChunk {
                arch,
                rows: from..to,
                start: start + from,
                part: Q::Part::default(),
            })));
            from = to;
        }
        let whole = &mut leased.wholes[arch];
        for piece in chunks[first..].iter_mut().rev() {
            let piece = piece.0.get_mut().unwrap_or_else(PoisonError::into_inner);
            Q::split_tail(whole, piece.rows.start, &mut piece.part);
        }
        start += rows;
    }
    let count = chunks.len();
    // A fork wakes no more workers than it has chunks to share.
    let wake = threads.senders.len().min(count.saturating_sub(1));
    let mut results: Vec<Padded<Mutex<Option<LeaseTaken<O>>>>> = Vec::new();
    results.resize_with(threads.senders.len() + 1, || Padded(Mutex::new(None)));
    // A worker left asleep answers nothing: its slot reads as empty.
    for slot in &mut results[wake + 1..] {
        *slot.0.get_mut().unwrap_or_else(PoisonError::into_inner) = Some(LeaseTaken::new());
    }
    let job = Arc::new(LeaseJob {
        shared,
        lents: std::mem::take(&mut leased.lents),
        chunks,
        next: AtomicUsize::new(0),
        failed: AtomicUsize::new(usize::MAX),
        f,
        results,
    });
    // The columns are out: nothing here may panic before they are back. A
    // worker that ended takes no share and answers nothing: its slot reads
    // as empty, and the others and the caller claim its chunks.
    let mut sent = 0;
    // A worker that ended leaves the pool broken: the caller drops it.
    let mut broken = false;
    for (worker, sender) in threads.senders.iter().enumerate().take(wake) {
        let share: Arc<dyn Share> = job.clone();
        if sender.send(share).is_ok() {
            sent += 1;
        } else {
            broken = true;
            *job.results[worker + 1]
                .0
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(LeaseTaken::new());
        }
    }
    // `f`'s panics are caught per chunk inside `run`; this one catches the
    // lease's own, so the columns come back first all the same.
    let mine = std::panic::catch_unwind(AssertUnwindSafe(|| job.run(0))).err();
    let waited = Instant::now();
    for _ in 0..sent {
        loop {
            match threads.answers.try_recv() {
                Ok(_) => break,
                Err(mpsc::TryRecvError::Empty) if waited.elapsed() < ANSWER_SPIN => {
                    std::hint::spin_loop();
                }
                Err(_) => {
                    threads
                        .answers
                        .recv()
                        .expect("a map worker ended before its pool");
                    break;
                }
            }
        }
    }
    let job = Arc::try_unwrap(job)
        .ok()
        .expect("every map worker drops its share before it answers");
    let LeaseJob {
        shared,
        lents,
        chunks,
        results,
        ..
    } = job;
    // Every chunk comes home in index order, a failed one's too.
    for piece in chunks {
        let LeaseChunk { arch, mut part, .. } =
            piece.0.into_inner().unwrap_or_else(PoisonError::into_inner);
        Q::rejoin(&mut leased.wholes[arch], &mut part);
    }
    leased.lents = lents;
    world.lease_restore(leased);
    // The first chunk in the lease's order that panicked holds the serial
    // call's panic: its rows run in order, as the serial call's do.
    let mut failed: Option<(usize, Box<dyn Any + Send>)> = None;
    let mut silent = false;
    let mut taken = Vec::with_capacity(results.len());
    for slot in results {
        // `None` is unreachable while `run` catches `f`: a participant that
        // never answered failed outside its chunks.
        let Some(mut slot) = slot.0.into_inner().unwrap_or_else(PoisonError::into_inner) else {
            silent = true;
            taken.push(LeaseTaken::new());
            continue;
        };
        if let Some((at, payload)) = slot.failed.take()
            && failed.as_ref().is_none_or(|&(lowest, _)| at < lowest)
        {
            failed = Some((at, payload));
        }
        taken.push(slot);
    }
    let failed = failed.map(|(_, payload)| payload).or(mine).or_else(|| {
        silent.then(|| {
            Box::new("a worker's share of a system's lease panicked") as Box<dyn Any + Send>
        })
    });
    if failed.is_some() {
        return (shared, failed, broken || silent);
    }
    // A participant claims its chunks in rising order, so its outputs are in
    // chunk order: the chunks are laid out by index from the counts.
    let mut at = vec![(0usize, 0usize); count];
    let mut total = 0;
    for (participant, slot) in taken.iter().enumerate() {
        for &(chunk, count) in &slot.spans {
            at[chunk] = (participant, count);
            total += count;
        }
    }
    let mut outputs: Vec<_> = taken.into_iter().map(|slot| slot.out.into_iter()).collect();
    out.reserve(total);
    for &(participant, count) in &at {
        out.extend(outputs[participant].by_ref().take(count));
    }
    (shared, None, broken)
}

/// A fork's share as a participant runs it.
trait Share: Send + Sync {
    /// Claims chunks until none is left, keeping the outputs for the caller.
    fn run(&self, participant: usize);
}

struct MapJob<S, O> {
    shared: S,
    len: usize,
    chunk: usize,
    chunks: usize,
    next: AtomicUsize,
    f: fn(&S, Range<usize>, &mut Vec<O>),
    /// A participant's outputs, the caller's first.
    results: Vec<Mutex<Option<Taken<O>>>>,
}

/// A participant's outputs and, per chunk it took in rising order, the
/// chunk's index and its output count.
struct Taken<O> {
    out: Vec<O>,
    spans: Vec<(usize, usize)>,
}

impl<S, O> Share for MapJob<S, O>
where
    S: Send + Sync,
    O: Send,
{
    fn run(&self, participant: usize) {
        let mut taken = Taken {
            out: Vec::new(),
            spans: Vec::new(),
        };
        loop {
            let chunk = self.next.fetch_add(1, Ordering::Relaxed);
            if chunk >= self.chunks {
                break;
            }
            let start = chunk * self.chunk;
            let end = (start + self.chunk).min(self.len);
            let before = taken.out.len();
            (self.f)(&self.shared, start..end, &mut taken.out);
            taken.spans.push((chunk, taken.out.len() - before));
        }
        *self.results[participant]
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(taken);
    }
}

/// Sends a worker's answer when it drops, so a share that panics still
/// answers and the map does not wait for it forever.
struct Answering<'a> {
    answers: &'a mpsc::Sender<usize>,
    worker: usize,
}

impl Drop for Answering<'_> {
    fn drop(&mut self) {
        // The map went away with its receiver: nothing waits.
        let _ = self.answers.send(self.worker);
    }
}

fn worker_loop(
    worker: usize,
    jobs: &mpsc::Receiver<Arc<dyn Share>>,
    answers: &mpsc::Sender<usize>,
) {
    // Parked in `recv` between maps; a closed channel ends the thread.
    while let Ok(share) = jobs.recv() {
        let answering = Answering { answers, worker };
        // Bound after the guard, so a share that panics drops its job
        // before the guard answers, as a normal return does: the caller
        // takes the job back once every worker has answered.
        let job = share;
        job.run(worker);
        drop(job);
        drop(answering);
    }
}

/// Tests: counts a worker thread's end as it ends, by a return or a panic.
#[cfg(test)]
struct Exit(Arc<AtomicUsize>);

#[cfg(test)]
impl Drop for Exit {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

/// The threads: each worker's channel, the channel they answer on and their
/// handles.
struct Threads {
    senders: Vec<mpsc::Sender<Arc<dyn Share>>>,
    answers: mpsc::Receiver<usize>,
    handles: Vec<JoinHandle<()>>,
}

/// The map's threads, behind a `Mutex` only for what the lock lends the
/// resource: `Sync` and unwind safety, which a channel's receiver lacks. The
/// map reaches them through `get_mut` and never locks.
struct Pool {
    threads: Mutex<Threads>,
}

impl Pool {
    /// `participants - 1` worker threads, fewer where the system refuses a
    /// thread: the map then forks among those it has.
    fn new(participants: usize, #[cfg(test)] exits: &Arc<AtomicUsize>) -> Self {
        let (answer_tx, answers) = mpsc::channel();
        let mut senders = Vec::new();
        let mut handles = Vec::new();
        for worker in 1..participants.max(1) {
            let (tx, rx) = mpsc::channel::<Arc<dyn Share>>();
            let answer_tx = answer_tx.clone();
            #[cfg(test)]
            let exits = Arc::clone(exits);
            let spawned = std::thread::Builder::new()
                .name(format!("tungsten-map-{worker}"))
                .spawn(move || {
                    #[cfg(test)]
                    let _exit = Exit(exits);
                    worker_loop(worker, &rx, &answer_tx);
                });
            match spawned {
                Ok(handle) => {
                    senders.push(tx);
                    handles.push(handle);
                }
                Err(error) => {
                    log::warn!(
                        "map worker {worker} of {} did not start ({error}); maps fork among {}",
                        participants - 1,
                        handles.len() + 1
                    );
                    break;
                }
            }
        }
        Self {
            threads: Mutex::new(Threads {
                senders,
                answers,
                handles,
            }),
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        let threads = self
            .threads
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        // Closing a worker's channel ends its `recv`, and with it the thread.
        threads.senders.clear();
        for thread in threads.handles.drain(..) {
            // A worker that panicked has already failed its map.
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
#[path = "tests/workers.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/lease.rs"]
mod lease_tests;
