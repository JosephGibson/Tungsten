//! Witnessed acts (redo 8.14's second plan, §2.8): the `acts` kind, the
//! [`Acts`] queue that the cue action `act` and [`make_act`] fill, and the
//! witness pass the `relations` system runs, so a mind's think reads its
//! records the same step: each act seen by the perceivers with relations
//! whose sight test passes, and by its victim, who keep a record of it,
//! move their opinion of its actor and, once a faction, a rated actor's
//! reputation; a record told on once by perception's sharing; the mind
//! input `witnessed`; and the [`Witnessed`] event, one for each record
//! kept, seen or told. Nothing here is saved.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::{
    DataRegistry, Entity, EventQueue, Floors, MissingAsset, Time, World, floor_of,
};

use super::mind::rethink;
use super::neighbours::Neighbours;
use super::perception::{Perception, sees};
use super::relations::{Relations, add_opinion, reputation_of};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};
use crate::foundation::tags::{TagFilter, Tags, check_declared};
use crate::motion::drive::centre_of;
use crate::react::counters::Counters;
use crate::react::cues::{SensedCue, WITNESSED, cue_named, push_sensed_cue};
use crate::sim::SimClock;

/// The data kind.
pub(crate) const ACTS: &str = "acts";
/// An `acts` entry's shape.
const ACT_SHAPE: &str = "act";
/// The most acts that wait for a pass.
const MOST_WAITING: usize = 256;
/// The most records a character keeps.
pub(crate) const MOST_RECORDS: usize = 4;
/// The largest move either way an act gives an opinion: enough to turn
/// the strongest to the strongest other.
const MOVE_LIMIT: i64 = 200;
/// A told record's share of `opinion` when none is given.
const TOLD: f32 = 0.5;
/// A record's game seconds when none are given.
const FORGET: f32 = 30.0;

/// An `acts` entry (§2.8): its `tags`, which the mind input `witnessed`
/// filters on and which declare themselves; how far a witness's opinion of
/// its actor moves, `opinion`, and its victim's, `victim`, `opinion`'s
/// when none is given; how far a rated
/// actor's reputation moves with each faction that witnesses it, once,
/// `reputation`; a told record's share of `opinion`, `told`; and the game
/// seconds a record is kept, `forget`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "ActFields")]
pub(crate) struct ActEntry {
    tags: Tags,
    opinion: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    victim: Option<i64>,
    reputation: i64,
    told: f32,
    forget: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActFields {
    #[serde(default)]
    tags: Tags,
    #[serde(default)]
    opinion: i64,
    #[serde(default)]
    victim: Option<i64>,
    #[serde(default)]
    reputation: i64,
    #[serde(default = "half")]
    told: f32,
    #[serde(default = "thirty")]
    forget: f32,
}

fn half() -> f32 {
    TOLD
}

fn thirty() -> f32 {
    FORGET
}

impl TryFrom<ActFields> for ActEntry {
    type Error = String;

    fn try_from(fields: ActFields) -> Result<Self, Self::Error> {
        for (field, value) in [("opinion", Some(fields.opinion)), ("victim", fields.victim)] {
            if let Some(value) = value
                && !(-MOVE_LIMIT..=MOVE_LIMIT).contains(&value)
            {
                return Err(format!("{field}: must be -200 to 200 (got {value})"));
            }
        }
        if !(fields.told.is_finite() && (0.0..=1.0).contains(&fields.told)) {
            return Err(format!("told: must be 0 to 1 (got {})", fields.told));
        }
        if !(fields.forget.is_finite() && fields.forget > 0.0) {
            return Err(format!(
                "forget: must be finite and above 0 (got {})",
                fields.forget
            ));
        }
        Ok(Self {
            tags: fields.tags,
            opinion: fields.opinion,
            victim: fields.victim,
            reputation: fields.reputation,
            told: fields.told,
            forget: fields.forget,
        })
    }
}

/// An act its holder witnessed or was told of (§2.8): the act's `acts`
/// ID, its actor, the game second it was done and its world time under a
/// sim clock, its number among the acts made, whether it was told, which is
/// never told on, and whether its holder's sharing told it on, which
/// happens once.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ActRecord {
    pub(crate) act: String,
    pub(crate) actor: Entity,
    pub(crate) at: f64,
    pub(crate) world: Option<u64>,
    pub(crate) number: u64,
    pub(crate) told: bool,
    pub(crate) passed: bool,
}

/// An act made and waiting: its `acts` ID, actor and victim, the game
/// second and the world time it was made at and its number.
#[derive(Debug)]
struct Made {
    act: String,
    actor: Entity,
    victim: Option<Entity>,
    at: f64,
    world: Option<u64>,
    number: u64,
}

/// A character came to know of an act (§2.8): sent once it keeps the act's
/// record, to the act's victim and each perceiver that saw it at the
/// [`RELATIONS`](crate::RELATIONS) system's pass, and to each listener a
/// witness's sharing tells it to, at that witness's look. A character that
/// keeps the act's record is sent no other for it, so it learns of an act
/// once, seen or told, save one whose record its four-record cap replaced:
/// told the act once it has room again, it keeps a second record and is
/// sent a second event. An act no one keeps a record of sends none.
/// [`RelationsPlugin`](crate::RelationsPlugin) registers the event. It
/// names no teller, and it is apart from the cue `witnessed`, which fires
/// for a witness that saw the act and carries no act.
///
/// ```
/// use tungsten_core::{EventQueue, Plugin, Schedule, World};
/// use tungsten_kit::{RelationsPlugin, Witnessed};
///
/// let (mut world, mut schedule) = (World::new(), Schedule::new());
/// RelationsPlugin.build(&mut schedule, &mut world);
/// let known: Vec<&Witnessed> = world.resource::<EventQueue<Witnessed>>().iter().collect();
/// assert!(known.is_empty(), "no act made, none known of");
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Witnessed {
    /// Who came to know of it and keeps its record.
    pub witness: Entity,
    /// The act's `acts` ID.
    pub act: String,
    /// Who did it.
    pub actor: Entity,
    /// Whether it was told of the act; else it saw it, or was its victim.
    pub told: bool,
    /// Whether it saw the actor, by its sight's own test at the pass: never
    /// one told, and a victim only where that test passes. One neither told
    /// nor seen was done to its witness by someone it could not see.
    pub saw: bool,
    /// The game second the act was done, as its record keeps: a told
    /// one's too, not its telling's.
    pub at: f64,
    /// The world time the act was done at, in world milliseconds
    /// ([`SimClock::now`](crate::sim::SimClock::now)); `None` for an act
    /// made in a World without a sim clock.
    pub world: Option<u64>,
}

/// The acts made since the [`RELATIONS`](crate::RELATIONS) system's last
/// pass (redo 8.14's second plan, §2.8), a World resource
/// [`RelationsPlugin`](crate::RelationsPlugin) inserts: at most 256 wait,
/// and one made past them is dropped and counted.
#[derive(Debug, Default)]
pub struct Acts {
    waiting: Vec<Made>,
    /// The acts made so far.
    made: u64,
    dropped: u64,
    /// A pass's witnesses of one act, and the factions whose reputation it
    /// moved, reused.
    witnesses: Vec<Entity>,
    factions: Vec<u16>,
}

impl Acts {
    /// The acts waiting for the next pass.
    #[must_use]
    pub fn len(&self) -> usize {
        self.waiting.len()
    }

    /// Whether none waits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// The acts dropped so far, each made with 256 waiting.
    #[must_use]
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// The waiting dropped uncounted, as a pass without relations leaves
    /// them: no one can witness them.
    pub(crate) fn clear(&mut self) {
        self.waiting.clear();
    }
}

/// The game clock's seconds, 0 without a [`Time`].
pub(crate) fn now(world: &World) -> f64 {
    world.get_resource::<Time>().map_or(0.0, Time::elapsed)
}

/// `id`'s `acts` entry.
fn entry<'w>(world: &'w World, id: &str) -> Option<&'w ActEntry> {
    world.get_resource::<DataRegistry>()?.get::<ActEntry>(id)
}

/// Makes the act `act` by `actor`, against `victim` when given (redo
/// 8.14's second plan, §2.8): queued for the [`RELATIONS`](crate::RELATIONS)
/// system's next pass, which finds its witnesses. Whether it is queued: not
/// without the World's [`Acts`], for an `act` no `acts` entry defines while
/// data is loaded, or with 256 waiting, which counts it dropped. A pass
/// with no relations in the World drops the acts waiting, and one whose
/// `acts` entry is gone by then drops that act, both untraced. The act
/// keeps the game second it was made at and, under a sim clock, its world
/// time, which its records and their [`Witnessed`] events carry.
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::{Acts, make_act};
///
/// let mut world = World::new();
/// world.insert_resource(Acts::default());
/// let (thief, mark) = (world.spawn(), world.spawn());
/// assert!(make_act(&mut world, "theft", thief, Some(mark)));
/// assert_eq!(world.resource::<Acts>().len(), 1);
/// ```
pub fn make_act(world: &mut World, act: &str, actor: Entity, victim: Option<Entity>) -> bool {
    if world
        .get_resource::<DataRegistry>()
        .is_some_and(|data| data.get::<ActEntry>(act).is_none())
    {
        return false;
    }
    let at = now(world);
    let world_time = world.get_resource::<SimClock>().map(SimClock::now);
    let Some(acts) = world.get_resource_mut::<Acts>() else {
        return false;
    };
    if acts.waiting.len() >= MOST_WAITING {
        acts.dropped += 1;
        return false;
    }
    acts.made += 1;
    let number = acts.made;
    acts.waiting.push(Made {
        act: act.to_owned(),
        actor,
        victim: victim.filter(|&victim| victim != actor),
        at,
        world: world_time,
        number,
    });
    true
}

/// How far past the actor's centre a witness may stand: the largest sight
/// range of a perceiver with relations plus the largest eye offset, as
/// sight measures from the eye and the index from centres (A3).
fn reach(world: &World) -> f32 {
    if !world.has_any::<Relations>() || !world.has_any::<Perception>() {
        return 0.0;
    }
    let (mut range, mut eye) = (0.0_f32, 0.0_f32);
    for (perception, _) in world.query::<(&Perception, &Relations)>() {
        if let Some((sight, offset)) = perception.sight_reach() {
            range = range.max(sight);
            eye = eye.max(offset);
        }
    }
    range + eye
}

/// The witness pass, the [`RELATIONS`](crate::RELATIONS) system's (§2.8):
/// each act waiting, in order, whose actor is alive, witnessed by its
/// victim with relations and then by each perceiver with relations among
/// the index's members within [`reach`] of the actor's centre whose sight
/// test passes it, `see` and stance aside, in the index's order. Each
/// witness keeps a record, moves its opinion of the actor by the act's
/// `opinion`, the victim's by `victim`, moves a rated actor's reputation
/// with its faction once an act, falls due to choose and has `witnessed`
/// fire with the actor its other entity; its record's [`Witnessed`] is
/// sent.
pub(crate) fn witness(world: &mut World) {
    if world.get_resource::<Acts>().is_none_or(Acts::is_empty) {
        return;
    }
    // Taken out while the World is written; an act made meanwhile waits
    // for the next pass.
    let acts = world.resource_mut::<Acts>();
    let mut waiting = std::mem::take(&mut acts.waiting);
    let mut witnesses = std::mem::take(&mut acts.witnesses);
    let mut factions = std::mem::take(&mut acts.factions);
    let reach = reach(world);
    for made in waiting.drain(..) {
        witness_one(world, (&mut witnesses, &mut factions), &made, reach);
    }
    let acts = world.resource_mut::<Acts>();
    waiting.append(&mut acts.waiting);
    acts.waiting = waiting;
    acts.witnesses = witnesses;
    acts.factions = factions;
}

/// One act's witnesses, as [`witness`] finds them, into `witnesses`, and
/// the factions whose reputation it moved, into `factions`.
fn witness_one(
    world: &mut World,
    (witnesses, factions): (&mut Vec<Entity>, &mut Vec<u16>),
    made: &Made,
    reach: f32,
) {
    if !world.is_alive(made.actor) {
        return;
    }
    let Some(act) = entry(world, &made.act) else {
        return;
    };
    let (opinion, victim_by, reputation) = (act.opinion, act.victim, act.reputation);
    let point = centre_of(world, made.actor);
    witnesses.clear();
    if let Some(victim) = made.victim
        && world.has::<Relations>(victim)
    {
        witnesses.push(victim);
    }
    if let Some(point) = point
        && reach > 0.0
        && let Some(index) = world.get_resource::<Neighbours>()
        && index.built()
    {
        // Under a `Floors` table, its floor's witnesses alone (redo 8.13).
        let floor = world
            .has_resource::<Floors>()
            .then(|| floor_of(world, made.actor));
        index.within(point, reach, floor, |member| {
            let seer = member.entity;
            if seer != made.actor
                && Some(seer) != made.victim
                && world.has::<Relations>(seer)
                && sees(world, seer, made.actor, point)
            {
                witnesses.push(seer);
            }
        });
    }
    factions.clear();
    for &witness in witnesses.iter() {
        let record = ActRecord {
            act: made.act.clone(),
            actor: made.actor,
            at: made.at,
            world: made.world,
            number: made.number,
            told: false,
            passed: false,
        };
        // A victim knows of it whatever it could see.
        let saw = Some(witness) != made.victim
            || point.is_some_and(|point| sees(world, witness, made.actor, point));
        if !keep(world, witness, record, saw) {
            continue;
        }
        let by = if Some(witness) == made.victim {
            victim_by.unwrap_or(opinion)
        } else {
            opinion
        };
        if by != 0 {
            add_opinion(world, witness, made.actor, by);
        }
        if reputation != 0
            && let Some((faction, counter)) = reputation_of(world, witness, made.actor)
                .map(|(faction, counter)| (faction, counter.to_owned()))
            && !factions.contains(&faction)
        {
            factions.push(faction);
            if let Some(counters) = world.get_resource_mut::<Counters>() {
                counters.add(&counter, reputation);
            } else {
                world.insert_resource(Counters::default().with(&counter, reputation));
            }
        }
        rethink(world, witness);
        if cue_named(world, witness, WITNESSED) {
            let at = point
                .or_else(|| centre_of(world, witness))
                .unwrap_or(Vec2::ZERO);
            push_sensed_cue(
                world,
                SensedCue {
                    event: WITNESSED,
                    subject: witness,
                    other: Some(made.actor),
                    at,
                },
            );
        }
    }
}

/// Whether `record`, held at `now`, is forgotten: its entry gone or its
/// `forget` seconds past.
pub(crate) fn forgotten(world: &World, record: &ActRecord, now: f64) -> bool {
    entry(world, &record.act).is_none_or(|act| now - record.at >= f64::from(act.forget))
}

/// Keeps `record` among `holder`'s records (§2.8): not when it keeps that
/// act already; the forgotten dropped first, then, with 4 kept, the oldest
/// replaced, unless `record` is older still. Whether it was kept: a record
/// kept sends its holder's [`Witnessed`], where the event is registered,
/// with whether it `saw` the actor.
fn keep(world: &mut World, holder: Entity, record: ActRecord, saw: bool) -> bool {
    let Some(relations) = world.get_mut::<Relations>(holder) else {
        return false;
    };
    if relations
        .records
        .iter()
        .any(|held| held.number == record.number)
    {
        return false;
    }
    // Taken out while the World is read: no copy.
    let mut records = std::mem::take(&mut relations.records);
    let now = now(world);
    records.retain(|held| !forgotten(world, held, now));
    let kept = if records.len() >= MOST_RECORDS
        && let Some((oldest, at)) = records
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.at.total_cmp(&b.at))
            .map(|(index, held)| (index, held.at))
    {
        // A told record older than all it keeps replaces none.
        let newer = record.at >= at;
        if newer {
            records.remove(oldest);
        }
        newer
    } else {
        true
    };
    let known = (kept && world.has_event::<Witnessed>()).then(|| Witnessed {
        witness: holder,
        act: record.act.clone(),
        actor: record.actor,
        told: record.told,
        saw,
        at: record.at,
        world: record.world,
    });
    if kept {
        records.push(record);
    }
    world.get_mut::<Relations>(holder).expect("held").records = records;
    if let Some(known) = known
        && let Some(queue) = world.get_resource_mut::<EventQueue<Witnessed>>()
    {
        queue.send(known);
    }
    kept
}

/// Whether `holder` keeps a record, not forgotten, of an act whose tags
/// pass `filter` with `actor` its actor (§2.8): the mind input
/// `witnessed`.
pub(crate) fn witnessed(world: &World, holder: Entity, actor: Entity, filter: &TagFilter) -> bool {
    let Some(relations) = world.get::<Relations>(holder) else {
        return false;
    };
    if relations.records.is_empty() {
        return false;
    }
    let now = now(world);
    relations.records.iter().any(|record| {
        record.actor == actor
            && entry(world, &record.act).is_some_and(|act| {
                now - record.at < f64::from(act.forget) && filter.matches(Some(&act.tags))
            })
    })
}

/// Whether `teller` keeps a record it witnessed itself and has not told
/// on, which its sharing tells at its next look (§2.8, Q24).
pub(crate) fn has_untold(world: &World, teller: Entity) -> bool {
    world.get::<Relations>(teller).is_some_and(|relations| {
        relations
            .records
            .iter()
            .any(|record| !record.told && !record.passed)
    })
}

/// Tells `teller`'s own records, not yet told on and not forgotten, to
/// `listeners`, its sharing's at this look (§2.8, Q24), each record once: a
/// listener with relations, not the act's actor, that keeps no record of
/// the act keeps it, told, with the act's own times, is sent its
/// [`Witnessed`] and moves its opinion of the actor by `opinion × told`; a
/// told record is never told on and moves no reputation. A sharer tells at
/// its looks, so one without sight tells none.
pub(crate) fn tell_acts(world: &mut World, teller: Entity, listeners: &[Entity]) {
    let now = now(world);
    let mut tells: Vec<(Entity, ActRecord, i64)> = Vec::new();
    if let Some(relations) = world.get::<Relations>(teller) {
        for record in relations
            .records
            .iter()
            .filter(|record| !record.told && !record.passed)
        {
            let Some(act) = entry(world, &record.act) else {
                continue;
            };
            if now - record.at >= f64::from(act.forget) {
                continue;
            }
            let by = (act.opinion as f64 * f64::from(act.told)).round() as i64;
            for &listener in listeners {
                let fresh = listener != teller
                    && listener != record.actor
                    && world.get::<Relations>(listener).is_some_and(|heard| {
                        heard
                            .records
                            .iter()
                            .all(|held| held.number != record.number)
                    });
                if fresh {
                    let told = ActRecord {
                        told: true,
                        ..record.clone()
                    };
                    tells.push((listener, told, by));
                }
            }
        }
    }
    if let Some(relations) = world.get_mut::<Relations>(teller) {
        for record in relations.records.iter_mut().filter(|record| !record.told) {
            record.passed = true;
        }
    }
    for (listener, record, by) in tells {
        let actor = record.actor;
        if keep(world, listener, record, false) && by != 0 {
            add_opinion(world, listener, actor, by);
        }
    }
}

/// The load's check of the cue action `act`'s ID.
pub(crate) fn check_act_ref(world: &World, field: &str, id: &str) -> Result<(), MissingAsset> {
    match world.get_resource::<DataRegistry>() {
        Some(data) if data.get::<ActEntry>(id).is_none() => {
            Err(MissingAsset::new(field, "acts entry", id))
        }
        _ => Ok(()),
    }
}

/// The load's check of a `witnessed` input's filter (§2.8): each name it
/// uses an `acts` entry's tag, or else declared as every tag is.
pub(crate) fn check_act_tags(
    world: &World,
    field: &str,
    filter: &TagFilter,
) -> Result<(), MissingAsset> {
    for name in filter.names() {
        let by_act = world.get_resource::<DataRegistry>().is_some_and(|data| {
            data.entries::<ActEntry>()
                .any(|(_, act)| act.tags.has(name))
        });
        if !by_act {
            check_declared(world, field, name)?;
        }
    }
    Ok(())
}

/// Registers the `acts` kind, inserts [`Acts`] and describes the kind (redo
/// 8.14's second plan, §2.8); the relations' plugin calls it.
pub(crate) fn register_acts(world: &mut World) {
    if !world.has_resource::<Acts>() {
        world.insert_resource(Acts::default());
    }
    world.register_data_kind::<ActEntry>(ACTS);
    describe_kind(
        world,
        ACTS,
        "An `act`: what its witnesses come to think of its actor, by its tags, and how a rated actor's reputation moves.",
    );
    let moves = FieldType::I64 {
        min: Some(-MOVE_LIMIT),
        max: Some(MOVE_LIMIT),
    };
    describe_shape(
        world,
        ComponentDescription::new(
            ACT_SHAPE,
            "An act a cue's `act` action or `make_act` makes: the perceivers with relations that see its actor, and its victim, keep a record of it for `forget` seconds and think the worse or better of its actor; a witness's sharing tells it on once, at its next look, to each listener then in reach that keeps none.",
        )
        .field(
            FieldDescription::new(
                "tags",
                FieldType::List(Box::new(FieldType::Text)),
                "its tag names, which the mind input `witnessed` filters on; they declare themselves",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "opinion",
                moves.clone(),
                "how far a witness's opinion of its actor moves",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "victim",
                moves,
                "how far its victim's opinion of its actor moves, in place of `opinion`; none, by `opinion`",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "reputation",
                FieldType::I64 {
                    min: None,
                    max: None,
                },
                "how far a rated actor's reputation moves with each faction that witnesses it, once an act, by the faction's `reputation` counter",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "told",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Inclusive(1.0),
                },
                "a told record's share of `opinion`; a told record moves no reputation",
            )
            .default("0.5"),
        )
        .field(
            FieldDescription::new(
                "forget",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "the game seconds a record is kept",
            )
            .default("30.0"),
        )
        .sample(
            r#"{ "tags": ["act.theft"], "opinion": -30, "victim": -60, "reputation": -10, "told": 0.5, "forget": 30 }"#,
        )
        .roundtrip(round_trip::<ActEntry>),
    );
}

#[cfg(test)]
#[path = "../tests/acts.rs"]
mod tests;
