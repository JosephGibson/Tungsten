//! The annals (SX22's use, SX38): the truth of what went wrong. Each bad
//! event of a run is recorded once in [`Annals`], saved with it: a death,
//! a stage of corruption, the engine falling silent, the lamps going
//! dark, an edict's coming or lifting, a confrontation, a fuel run out, what
//! the Sexton learned another did, a purge called and ended; each with its
//! world time, who it is about and its causes, which are never empty:
//! [`record`] refuses an event with none.
//!
//! The causes come from the record that raised the event, in the
//! parish's words, the HUD's own ([`causes`]): a crossing's lines on the
//! inputs of the motion that carried it, strongest first, and before them
//! the delta that took it across, by the word the game kept for the last
//! delta it made on that holder's stat ([`delta`], [`note`]). A death's
//! are its hit's damage types and what dealt it, and by the Censers' fire in
//! town the purge that lit it ([`deaths`]).
//!
//! Nothing here shows an event: the notebook holds what reached the
//! Sexton, each entry made by [`reach`], which marks the event in the
//! same call, and the truth log writes the rest for a tester.

pub mod components;

use std::collections::HashMap;

use tungsten::Plugin;
use tungsten::core::save::{Saved, Value};
use tungsten::core::{Entity, EventCursor, EventQueue, Schedule, World, system};
use tungsten::kit::sim::{BandCrossed, CrossedBand, SimClock, add_delta, explain_rate};
use tungsten::kit::{Damaged, LineOutcome, Modifier, Phase, Tags, centre_of, ensure_phases};

pub use components::{ActRef, Annals, Cause, Draft, Event, How, Kind, Reach, Subject};

use crate::features::hud::systems::source_word;
use crate::features::notebook::{self, Entry, Notebook};
use crate::features::parish::{self, HudWords};
use crate::features::people::Townsperson;
use crate::features::trip::YARD;
use crate::features::{purge, sexton};

/// The name a save holds [`Annals`] under.
pub const SAVED: &str = "annals";

/// The script probe that counts the annals.
pub const PROBE: &str = "annals";

/// [`deaths`]' name in the schedule.
pub const DEATHS: &str = "annals_deaths";

/// The words for the Sexton, the engine, the lamps and one with no name.
pub const SEXTON: &str = "subject.sexton";
pub const ENGINE: &str = "subject.engine";
pub const LAMPS: &str = "subject.lamps";
pub const SOMEONE: &str = "subject.someone";

/// The words for a delta no one named, a motion no line drove and a
/// line whose effect has ended since.
pub const DELTA: &str = "cause.delta";
pub const MOTION: &str = "cause.motion";
pub const EFFECT: &str = "cause.effect";

/// The word of the last delta the game made on a holder's stat and the
/// world time it made it at, by the holder and the stat: a run's own,
/// unsaved, read by the crossing that delta carries, which is at that
/// time; a later delta no one named does not take it.
#[derive(Debug, Default)]
pub struct Deltas(HashMap<(Entity, String), (String, u64)>);

/// Registers [`Annals`] as a saved resource and adds [`deaths`] to the
/// react phase, after the step's hits have landed, and the [`PROBE`]
/// probe.
pub struct AnnalsPlugin;

impl Plugin for AnnalsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_saved_resource::<Annals>(SAVED);
        let mut hits = EventCursor::<Damaged>::new();
        let deaths = system(DEATHS, move |world: &mut World| {
            deaths(world, &mut hits);
        });
        schedule.add(Phase::React.stage(), Phase::React.join(deaths));
        world.add_script_probe(
            PROBE,
            "The annals: `{events, reached, by_kind}`, how many bad events the run has recorded, how many have reached the Sexton, and the count of each kind (`death`, `stage`, `engine`, `lamps`, `edict`, `confrontation`, `fuel`, `act`, `purge`).",
            probe,
        );
    }
}

/// Starts a run's annals, in `parish::begin_run`: none, and no delta's
/// word kept. A continue's restore then puts the save's annals over them.
pub fn begin_run(world: &mut World) {
    world.insert_resource(Annals::default());
    world.insert_resource(Deltas::default());
}

/// The parish's word for `key`, or `key` itself.
#[must_use]
pub fn word(world: &World, key: &str) -> String {
    parish::data(world)
        .map_or(key, |parish| parish.hud.word(key))
        .to_owned()
}

/// Keeps `word`, a key of the parish's words, as what a delta on
/// `holder`'s `stat` at the clock's now is: for a delta the kit makes on
/// the game's behalf in this step, as an effect's or a skill's cost.
pub fn note(world: &mut World, holder: Entity, stat: &str, word: &str) {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    if let Some(deltas) = world.get_resource_mut::<Deltas>() {
        let kept = (word.to_owned(), now);
        deltas.0.insert((holder, stat.to_owned()), kept);
    }
}

/// Adds `amount` to `holder`'s simulated `stat` by the sim's delta and
/// keeps `word` as what did it. False when the sim took none.
pub fn delta(world: &mut World, holder: Entity, stat: &str, amount: f64, word: &str) -> bool {
    let taken = add_delta(world, holder, stat, amount);
    if taken {
        note(world, holder, stat, word);
    }
    taken
}

/// Who `entity` is: a townsperson by their rolled name, the Sexton and the
/// engine by the parish's words, anyone else as [`SOMEONE`]; with its save
/// ID where it has one.
#[must_use]
pub fn subject(world: &World, entity: Entity) -> Subject {
    let key = if Some(entity) == sexton::entity(world) {
        SEXTON
    } else if Some(entity) == parish::engine(world) {
        ENGINE
    } else {
        SOMEONE
    };
    let rolled = world.get::<Townsperson>(entity).map(Townsperson::name);
    Subject {
        name: rolled.unwrap_or_else(|| word(world, key)),
        id: world.get::<Saved>(entity).map(|saved| saved.id().0),
    }
}

/// `lines`, each a word and what it adds an hour, as causes: strongest
/// first, one a word, a word's amounts summed.
fn ranked(lines: Vec<(String, f64)>) -> Vec<Cause> {
    let mut summed: Vec<(String, f64)> = Vec::new();
    for (word, by) in lines {
        match summed.iter_mut().find(|(known, _)| *known == word) {
            Some((_, sum)) => *sum += by,
            None => summed.push((word, by)),
        }
    }
    summed.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    let causes = summed.into_iter();
    causes.map(|(word, by)| Cause::amount(word, by)).collect()
}

/// The word for the `source` of a line on `holder`'s input `stat`, as
/// the HUD words it; [`EFFECT`]'s for an effect that has ended since the
/// line was read, whose ID no one holds any more.
fn line_word(world: &World, holder: Entity, stat: &str, source: &str, words: &HudWords) -> String {
    let word = source_word(world, holder, stat, source, words);
    if word.starts_with("effect#") {
        return words.word(EFFECT).to_owned();
    }
    word
}

/// Why `crossed` happened, for a band the value goes `way`'s sign to
/// enter: the delta that took it across, by the word kept for a delta at
/// the crossing's time, within a step, or [`DELTA`]'s, then each line in
/// force on the motion's inputs that adds that way, as the HUD words its
/// source. Empty when its own motion carried it on no such line.
#[must_use]
pub fn causes(world: &World, crossed: &BandCrossed, way: f64) -> Vec<Cause> {
    let Some(words) = parish::data(world).map(|parish| &parish.hud) else {
        return Vec::new();
    };
    let holder = crossed.holder;
    let mut causes = Vec::new();
    if let (Some(delta), CrossedBand::Stat { stat, .. }) = (crossed.delta, &crossed.band) {
        let step = world
            .get_resource::<SimClock>()
            .map_or(0, SimClock::step_ms);
        let deltas = world.get_resource::<Deltas>();
        let kept = deltas
            .and_then(|deltas| deltas.0.get(&(holder, stat.clone())))
            .filter(|(_, at)| at.abs_diff(crossed.at) <= step);
        let key = kept.map_or(DELTA, |(word, _)| word.as_str());
        causes.push(Cause::amount(words.word(key), delta));
    }
    let lines = crossed.lines.iter().filter_map(|line| match line.modifier {
        Modifier::Add(by) if f64::from(by) * way > 0.0 => {
            let word = line_word(world, holder, &line.stat, &line.source, words);
            Some((word, f64::from(by)))
        }
        _ => None,
    });
    causes.extend(ranked(lines.collect()));
    causes
}

/// Why `holder`'s `stat` moves `way`'s sign now, for a band found held
/// with no crossing: each line its rate's read applies that adds that
/// way, as the HUD words its source.
#[must_use]
pub fn standing(world: &World, holder: Entity, stat: &str, way: f64) -> Vec<Cause> {
    let Some(words) = parish::data(world).map(|parish| &parish.hud) else {
        return Vec::new();
    };
    let Some(record) = explain_rate(world, holder, stat) else {
        return Vec::new();
    };
    let Some(input) = record.inputs.first() else {
        return Vec::new();
    };
    let applied = input.lines.iter().filter(|line| {
        matches!(
            line.outcome,
            LineOutcome::Applied | LineOutcome::ThroughHistory
        )
    });
    let lines = applied.filter_map(|line| match line.modifier {
        Modifier::Add(by) if f64::from(by) * way > 0.0 => {
            let word = line_word(world, holder, &input.stat, &line.source, words);
            Some((word, f64::from(by)))
        }
        _ => None,
    });
    ranked(lines.collect())
}

/// Records `draft` as the annals' next event: its number, from 1. `None`,
/// logged, for an event with no cause, and with no run's annals.
pub fn record(world: &mut World, draft: Draft) -> Option<u32> {
    if draft.causes.is_empty() {
        log::warn!(
            "No cause: the {} of {} is not recorded",
            draft.kind.name(),
            draft.subject.name
        );
        return None;
    }
    let annals = world.get_resource_mut::<Annals>()?;
    let id = annals.events.len() as u32 + 1;
    let Draft {
        at,
        kind,
        subject,
        detail,
        causes,
        public,
        act,
    } = draft;
    annals.events.push(Event {
        id,
        at,
        kind,
        subject,
        detail,
        causes,
        public,
        act,
        reach: None,
    });
    Some(id)
}

/// Marks the event numbered `id` as having reached the Sexton at world
/// time `at`, `how`, and writes its entry in the notebook, `by` whoever
/// told him where a townsperson did: once an event. False for an event
/// that had reached him already, or that the annals do not hold.
pub fn reach(world: &mut World, id: u32, at: u64, how: How, by: Option<String>) -> bool {
    let event = world.get_resource_mut::<Annals>().and_then(|annals| {
        let place = (id as usize).checked_sub(1)?;
        annals.events.get_mut(place)
    });
    let Some(event) = event.filter(|event| event.reach.is_none()) else {
        return false;
    };
    event.reach = Some(Reach { at, how });
    if !world.has_resource::<Notebook>() {
        world.insert_resource(Notebook::default());
    }
    let notebook = world.resource_mut::<Notebook>();
    notebook.lying.retain(|lying| lying.event != id);
    let (event, read) = (id, false);
    notebook.entries.push(Entry {
        event,
        at,
        how,
        by,
        read,
    });
    true
}

/// `annals_deaths`, each step in the react phase: a hit that killed a
/// townsperson is their `death`, once, at the clock's now: its causes
/// the hit's damage types and the kind of what dealt it, as the HUD
/// words a harm; the Censers' fire cites the purge it was, but for one lit at
/// the site, which is none of it. The notebook keeps where the body fell, for
/// the sight of it.
pub fn deaths(world: &mut World, hits: &mut EventCursor<Damaged>) {
    let Some(queue) = world.get_resource::<EventQueue<Damaged>>() else {
        return;
    };
    let killed: Vec<Damaged> = hits.read(queue).filter(|hit| hit.killed).copied().collect();
    let Some(now) = world.get_resource::<SimClock>().map(SimClock::now) else {
        return;
    };
    for hit in killed {
        if !world.has::<Townsperson>(hit.entity) {
            continue;
        }
        let subject = subject(world, hit.entity);
        let known = world.get_resource::<Annals>().is_some_and(|annals| {
            let mut deaths = annals.of(Kind::Death);
            deaths.any(|death| death.subject == subject)
        });
        if known {
            continue;
        }
        let kinds = hit.kinds.names(world).into_iter();
        let mut keys: Vec<String> = kinds.map(|kind| format!("harm.{kind}")).collect();
        let by = hit
            .source
            .and_then(|source| world.get::<Tags>(source))
            .and_then(|tags| tags.iter().find(|tag| tag.starts_with("kind.")));
        keys.extend(by.map(str::to_owned));
        if keys.is_empty() {
            keys.push(DELTA.to_owned());
        }
        let area = world.get::<Saved>(hit.entity).and_then(Saved::area);
        let purge = purge::cited(world).filter(|_| area != Some(YARD));
        let causes = keys.iter().map(|key| Cause {
            event: purge.filter(|_| key.strip_prefix("harm.") == Some(purge::FIRE)),
            ..Cause::word(word(world, key))
        });
        let draft = Draft {
            at: now,
            kind: Kind::Death,
            subject,
            detail: "death".to_owned(),
            causes: causes.collect(),
            public: true,
            act: None,
        };
        // Where the kit's `killed` cue leaves the body: the hit's own
        // point, else the body's centre.
        let fell = hit.position.or_else(|| centre_of(world, hit.entity));
        if let (Some(event), Some(fell)) = (record(world, draft), fell) {
            notebook::lay(world, event, fell);
        }
    }
}

/// The [`PROBE`] probe's value: `{events, reached, by_kind}`.
///
/// # Errors
///
/// None; a World with no run reads zeros.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let none = Annals::default();
    let annals = world.get_resource::<Annals>().unwrap_or(&none);
    let reached = annals.events.iter().filter(|event| event.reach.is_some());
    let by_kind: Value = Kind::ALL
        .into_iter()
        .map(|kind| (kind.name(), Value::from(annals.of(kind).count())))
        .collect();
    Ok([
        ("events", Value::from(annals.events.len())),
        ("reached", Value::from(reached.count())),
        ("by_kind", by_kind),
    ]
    .into_iter()
    .collect())
}
