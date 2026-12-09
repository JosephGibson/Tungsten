//! `explain rate` (redo 8.9): why a holder's dynamic stat moves as it
//! does, its inputs' lines as the sim read them, its value now and the
//! bands ahead with the world times its span reaches them.

use std::fmt;

use tungsten_core::{Entity, World};

use crate::foundation::explain::{ExplainRecord, KitExplain, LineOutcome, LineRecord, ReadAt};
use crate::foundation::lines::{Read, Scope};
use crate::foundation::spans::{Motion, NEVER, SimState};
use crate::foundation::stats::{Dynamic, StatId, Stats, declaration};
use crate::foundation::tags::Tags;
use crate::sim::clock::SimClock;

/// One input of a dynamic stat as `explain rate` lists it: the stat, its
/// value as the sim reads it now, and each line on it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct InputRecord {
    /// The input stat (`food_rate`).
    pub stat: String,
    /// What it reads as now: the field of the dynamic it fills.
    pub role: &'static str,
    /// Its value read in the holder's context.
    pub value: f64,
    /// Each line on it, with what the read did.
    pub lines: Vec<LineRecord>,
}

/// A band ahead of a dynamic stat's value: its level, which way it lies,
/// whether the holder holds it, and the world time the span reaches the
/// level that flips it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct BandAhead {
    /// The band's index among the stat's.
    pub band: usize,
    /// Its level; a held band flips at its level and gap.
    pub level: f64,
    /// Whether it holds below its level.
    pub below: bool,
    /// Whether the holder holds it.
    pub held: bool,
    /// The world time its span reaches the flip; `None` when it never does
    /// on its held inputs.
    pub at: Option<u64>,
}

/// `explain rate`'s record (redo 8.9): a dynamic stat, its dynamic, its
/// held motion and inputs with their lines, its value now, the bands ahead
/// and whether the holder is pending, with a change the pass has not read.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RateRecord {
    /// The holder.
    pub entity: Entity,
    /// The stat.
    pub stat: String,
    /// Its dynamic as data declares it (`rate food_rate`).
    pub dynamic: String,
    /// The motion its span holds since its last event, a world hour.
    pub motion: String,
    /// Each input it reads, now.
    pub inputs: Vec<InputRecord>,
    /// Its value at `at`, by its span.
    pub value: f64,
    /// The world time the record reads.
    pub at: u64,
    /// The world time of its span's anchor, its last event.
    pub since: u64,
    /// Its bands, each with the time its span reaches it.
    pub bands: Vec<BandAhead>,
    /// Whether the holder has a change the pass has not processed, so its
    /// span may read new inputs at its next event.
    pub pending: bool,
}

/// Why `entity`'s dynamic stat `stat` moves as it does (redo 8.9): its
/// dynamic, its inputs read in its context now with each line on them, its
/// value now by its span, the bands ahead and the world times its span
/// reaches them, and whether it is pending. `None` unless the holder
/// simulates the stat. A World that holds [`KitExplain`] keeps the record.
#[must_use]
pub fn explain_rate(world: &World, entity: Entity, stat: &str) -> Option<RateRecord> {
    let state = world.get::<SimState>(entity)?;
    let id = StatId::of(stat);
    let span = *state.span_of(id)?;
    let decl = declaration(world, stat)?;
    let dynamic = decl.dynamic.as_ref()?;
    let stats = world.get::<Stats>(entity)?;
    let at = world.get_resource::<SimClock>()?.now().max(span.t0);
    let tags = world.get::<Tags>(entity);
    // The world's tags join the read as they join the pass's (redo 8.9).
    let world_tags = crate::sim::weather::world_tags(world, at);
    let context = crate::sim::weather::context_of(&world_tags);
    let read = Read::new(&context).holder(tags);
    let inputs: Vec<(&'static str, &str)> = match dynamic {
        Dynamic::Rate(rate) => vec![("rate", rate.as_str())],
        Dynamic::Toward { target, up, down } => {
            let mut inputs = vec![("target", target.as_str())];
            if let Some(up) = up.stat() {
                inputs.push(("up", up));
            }
            if let Some(down) = down.stat() {
                inputs.push(("down", down));
            }
            inputs
        }
        Dynamic::Approach { target, rate } => {
            let mut inputs = vec![("target", target.as_str())];
            if let Some(rate) = rate.stat() {
                inputs.push(("rate", rate));
            }
            inputs
        }
    };
    let inputs = inputs
        .into_iter()
        .map(|(role, name)| InputRecord {
            stat: name.to_owned(),
            role,
            value: crate::sim::pass::input_value(world, entity, state, stats, &read, name),
            lines: lines_of(stats, &read, tags, name),
        })
        .collect();
    let bands = crate::sim::pass::bands_ahead(world, state, id)
        .into_iter()
        .map(|(band, level, below, held, at)| BandAhead {
            band,
            level,
            below,
            held,
            at: (at != NEVER).then_some(at),
        })
        .collect();
    let record = RateRecord {
        entity,
        stat: stat.to_owned(),
        dynamic: describe(dynamic),
        motion: motion_text(span.motion),
        inputs,
        value: span.value_at(at),
        at,
        since: span.t0,
        bands,
        pending: state.pending().is_some(),
    };
    if let Some(explain) = world.get_resource::<KitExplain>() {
        explain.push(ExplainRecord::Rate(record.clone()));
    }
    Some(record)
}

/// Each line on `stat` as an event's read meets it.
pub(crate) fn lines_of(
    stats: &Stats,
    read: &Read<'_>,
    tags: Option<&Tags>,
    stat: &str,
) -> Vec<LineRecord> {
    stats
        .lines_on(stat)
        .map(|line| {
            let scope = line.scope().cloned().unwrap_or_else(Scope::new);
            let outcome = match line.line() {
                None => LineOutcome::Applied,
                Some(kept) => crate::foundation::explain::outcome(
                    read.reach(kept),
                    || read.reach(kept),
                    |skip| crate::foundation::explain::why(skip, kept.scope(), read, tags, None),
                ),
            };
            LineRecord {
                source: line.source().to_owned(),
                stat: stat.to_owned(),
                modifier: line.modifier(),
                scope,
                read: ReadAt::Event,
                outcome,
            }
        })
        .collect()
}

/// A dynamic as data declares it.
fn describe(dynamic: &Dynamic) -> String {
    match dynamic {
        Dynamic::Rate(rate) => format!("rate {rate}"),
        Dynamic::Toward { target, up, down } => {
            format!("toward {target} (up {}, down {})", up.text(), down.text())
        }
        Dynamic::Approach { target, rate } => format!("approach {target} at {}", rate.text()),
    }
}

/// A held motion, a world hour.
fn motion_text(motion: Motion) -> String {
    match motion {
        Motion::Rate(rate) => format!("{rate:+.4} an hour"),
        Motion::Toward { target, up, down } => {
            format!("toward {target:.4} at +{up:.4} / -{down:.4} an hour")
        }
        Motion::Approach { target, k } => format!("toward {target:.4} at k {k:.4} an hour"),
    }
}

/// `at` world milliseconds as day and time, `d1 06:00:00`.
pub(crate) fn clock_text(at: u64) -> String {
    let seconds = at / 1000;
    let (day, rest) = (seconds / 86_400, seconds % 86_400);
    format!(
        "d{} {:02}:{:02}:{:02}",
        day + 1,
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

impl fmt::Display for RateRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "rate {} of {:?}: {} at {}, since {}",
            self.stat,
            self.entity,
            self.dynamic,
            clock_text(self.at),
            clock_text(self.since)
        )?;
        writeln!(f, "  value {:.6}, {}", self.value, self.motion)?;
        if self.pending {
            writeln!(f, "  pending: a change the pass reads at its next event")?;
        }
        for input in &self.inputs {
            writeln!(f, "  {} {} = {:.6}", input.role, input.stat, input.value)?;
            for line in &input.lines {
                crate::foundation::explain::write_line(f, "    ", line)?;
            }
        }
        for band in &self.bands {
            let side = if band.below { "below" } else { "above" };
            let state = if band.held { "held" } else { "ahead" };
            match band.at {
                Some(at) => writeln!(
                    f,
                    "  band {} {side} {:.4} {state}, flips at {}",
                    band.band,
                    band.level,
                    clock_text(at)
                )?,
                None => writeln!(
                    f,
                    "  band {} {side} {:.4} {state}, not reached on these inputs",
                    band.band, band.level
                )?,
            }
        }
        Ok(())
    }
}

/// One event of a watched holder in a skip: its world time and the tags it
/// entered and left there.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkipEvent {
    /// Its world time.
    pub at: u64,
    /// The tags the holder took at it, by name.
    pub entered: Vec<String>,
    /// The tags it gave up.
    pub left: Vec<String>,
}

/// A watched holder of a skip and its events, in time order.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WatchedHolder {
    /// The holder.
    pub entity: Entity,
    /// Each of its events the skip ran.
    pub events: Vec<SkipEvent>,
}

/// `explain skip`'s record (redo 8.9): where a skip started and ended, why,
/// and each watched holder's events.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SkipRecord {
    /// World time when it started.
    pub from: u64,
    /// World time it reached.
    pub reached: u64,
    /// Why it ended there.
    pub reason: crate::sim::skip::SkipReason,
    /// Each watched holder, in the order the skip named them.
    pub watched: Vec<WatchedHolder>,
}

/// Why the World's last skip ended where it did (redo 8.9): its record,
/// kept while the World holds [`KitExplain`]; `None` without one or before
/// a skip.
#[must_use]
pub fn explain_skip(world: &World) -> Option<SkipRecord> {
    world.get_resource::<KitExplain>()?.last_skip()
}

impl fmt::Display for SkipRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let why = match self.reason {
            crate::sim::skip::SkipReason::Until => "its time".to_owned(),
            crate::sim::skip::SkipReason::Wake(entity) => format!("{entity:?}'s wake"),
            crate::sim::skip::SkipReason::Story => "a storyteller's firing".to_owned(),
        };
        writeln!(
            f,
            "skip from {} to {}: ended at {why}, {} watched",
            clock_text(self.from),
            clock_text(self.reached),
            self.watched.len()
        )?;
        for holder in &self.watched {
            writeln!(f, "  {:?}: {} events", holder.entity, holder.events.len())?;
            for event in holder
                .events
                .iter()
                .filter(|event| !(event.entered.is_empty() && event.left.is_empty()))
            {
                let entered = event.entered.iter().map(|tag| format!("+{tag}"));
                let left = event.left.iter().map(|tag| format!("-{tag}"));
                writeln!(
                    f,
                    "    {} {}",
                    clock_text(event.at),
                    entered.chain(left).collect::<Vec<_>>().join(" ")
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/sim_explain.rs"]
mod tests;
