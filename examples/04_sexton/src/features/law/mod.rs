//! The law's eye (SX33, SX34's part): one edict, a Warden and what he
//! confronts.
//!
//! The game's `edicts` kind holds the parish's laws ([`Edict`]); the one
//! entry forbids the rite once the spiral's storyteller has enacted it.
//! [`judge`] hears each act a witness of the law's saw or was told of:
//! for each edict in force that forbids it, the actor's own counter goes
//! up by one and their saved [`Offences`] keep the act, so nothing later
//! reads a witness's record, which is unsaved and soon forgotten. No
//! branch reads who the actor is: the Sexton and a townsperson are judged
//! alike.
//!
//! The Warden is data: a mind with no needs that walks a beat of the
//! lamps' `beat` adverts and takes an offender's `confront` over it while
//! their counter stands. His confrontation's cue makes the act
//! [`CONFRONTED`] on the offender, who witnesses it as its victim;
//! [`answer`] then takes the offence off the counter, applies the edict's
//! penance by the sim's delta and records the `confrontation`. [`round`]
//! starts his beat again once every lamp is walked.

pub mod components;

use tungsten::Plugin;
use tungsten::core::{DataRegistry, Entity, EventCursor, EventQueue, MissingAsset, Schedule};
use tungsten::core::{World, system};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{
    Counters, Phase, RELATIONS, SmartObject, Tags, Witnessed, ensure_phases, reservation_of,
};

pub use components::{Edict, EdictWords, Offence, Offences, Penance};

use crate::features::annals::{self, ActRef, Cause, Draft, Kind};
use crate::features::parish;

/// The game's data kind of its laws.
pub const KIND: &str = "edicts";

/// The tag a witness of the law's carries.
pub const LAW: &str = "team.law";

/// The act a confrontation is, its actor the law's and its victim the
/// offender; and the advert an offender carries for it.
pub const CONFRONTED: &str = "confronted";
pub const CONFRONT: &str = "confront";

/// A lamp's advert the Warden's beat is made of, and the lamp's counter
/// its behaviour sets once he has stood there.
pub const BEAT: &str = "beat";
pub const WALKED: &str = "walked";

/// The parish's word for a penance as the cause of what it takes.
pub const PENANCE: &str = "cause.penance";

/// The name a save holds [`Offences`] under.
pub const SAVED: &str = "offences";

/// The systems' names in the schedule.
pub const HEAR: &str = "law_hear";
pub const ROUND: &str = "law_round";

/// The offences an actor keeps at most.
const MOST: usize = 16;

/// Registers the `edicts` kind with its load check and [`Offences`] as a
/// saved component, and adds [`hear`] to the tick phase after the kit's
/// relations, which send the step's witnessings, and [`round`] beside it.
pub struct LawPlugin;

impl Plugin for LawPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_data_kind_with_assets(KIND, check);
        world.register_saved::<Offences>(SAVED);
        world.register_event::<Witnessed>();
        let mut seen = EventCursor::<Witnessed>::new();
        let hear = system(HEAR, move |world: &mut World| hear(world, &mut seen));
        schedule.add(Phase::Tick.stage(), Phase::Tick.join(hear).after(RELATIONS));
        schedule.add(Phase::Tick.stage(), Phase::Tick.join(system(ROUND, round)));
    }
}

/// The `edicts` kind's load check: the act an `acts` entry, a counter
/// named and a penance that takes something, so `tungsten check` names an
/// edict that could judge or cost nothing.
fn check(edict: &Edict, world: &World) -> Result<(), MissingAsset> {
    let data = world.get_resource::<DataRegistry>();
    let act = edict.act.as_str();
    if data.is_none_or(|data| !data.ids("acts").any(|id| id == act)) {
        return Err(MissingAsset::new("act", "acts entry", act));
    }
    if edict.counter.is_empty() {
        return Err(MissingAsset::new("counter", "counter's name", ""));
    }
    let idle = |penance: &&Penance| !penance.delta.is_finite() || penance.delta == 0.0;
    if let Some(penance) = edict.penance.iter().find(idle) {
        let stat = penance.stat.as_str();
        return Err(MissingAsset::new("penance.delta", "amount on", stat));
    }
    Ok(())
}

/// The world time an act was made at: the kit's, or the clock's now.
fn made_at(world: &World, seen: &Witnessed) -> u64 {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    seen.world.unwrap_or(now)
}

/// `law_hear`, each step after the kit's relations: each witnessing sent
/// since the last, a confrontation's to [`answer`] and any other to
/// [`judge`].
pub fn hear(world: &mut World, seen: &mut EventCursor<Witnessed>) {
    let Some(queue) = world.get_resource::<EventQueue<Witnessed>>() else {
        return;
    };
    let heard: Vec<Witnessed> = seen.read(queue).cloned().collect();
    for witnessed in &heard {
        if witnessed.act == CONFRONTED {
            answer(world, witnessed);
        } else {
            judge(world, witnessed);
        }
    }
}

/// Writes `offences` to `actor`, the oldest answered going first past
/// [`MOST`], and sets each counter they name to the offences kept on it
/// that are not yet answered: the counter an advert reads never outruns
/// what a confrontation can answer.
fn keep(world: &mut World, actor: Entity, mut offences: Offences) {
    let named: Vec<String> = offences
        .kept
        .iter()
        .map(|kept| kept.counter.clone())
        .collect();
    while offences.kept.len() > MOST {
        let answered = |kept: &Offence| kept.confronted.is_some();
        let oldest = offences.kept.iter().position(answered);
        offences.kept.remove(oldest.unwrap_or(0));
    }
    let mut counters = world.get::<Counters>(actor).cloned().unwrap_or_default();
    for counter in &named {
        let open = |kept: &&Offence| kept.counter == *counter && kept.confronted.is_none();
        let standing = offences.kept.iter().filter(open).count();
        counters.set(counter, standing as i64);
    }
    world.insert(actor, counters);
    world.insert(actor, offences);
}

/// Judges an act the law witnessed, seen or told: for each edict in force
/// that forbids it, the act kept in the actor's [`Offences`], once an act,
/// by the world time it was made at, and so one more on their counter.
/// Nothing for a witness who is not the law's.
pub fn judge(world: &mut World, seen: &Witnessed) {
    let law = world.get::<Tags>(seen.witness);
    if !law.is_some_and(|tags| tags.has(LAW)) || !world.is_alive(seen.actor) {
        return;
    }
    let Some(data) = world.get_resource::<DataRegistry>() else {
        return;
    };
    let (actor, witness) = (Some(seen.actor), Some(seen.witness));
    let broken: Vec<(String, String)> = data
        .entries::<Edict>()
        .filter(|(_, edict)| edict.act == seen.act && edict.when.holds(world, actor, witness))
        .map(|(id, edict)| (id.to_owned(), edict.counter.clone()))
        .collect();
    let at = made_at(world, seen);
    for (edict, counter) in broken {
        let mut offences = world
            .get::<Offences>(seen.actor)
            .cloned()
            .unwrap_or_default();
        let kept = |kept: &Offence| kept.edict == edict && kept.act == seen.act && kept.at == at;
        if offences.kept.iter().any(kept) {
            continue;
        }
        offences.kept.push(Offence {
            edict,
            counter,
            act: seen.act.clone(),
            at,
            told: seen.told,
            confronted: None,
        });
        keep(world, seen.actor, offences);
    }
}

/// Answers a confrontation its victim witnessed: the witness whose
/// `confront` advert the actor holds a place at. Their oldest offence not
/// yet answered is, at the act's world time: off its counter, the edict's
/// penance on each stat they simulate, by the sim's delta, and the
/// `confrontation` in the annals, its causes the offence and how the law
/// came by it. Once a confrontation: a second witnessing of it, or one
/// with no offence left, changes nothing. An edict the data has lost
/// costs nothing and records nothing, its offence answered all the same.
pub fn answer(world: &mut World, seen: &Witnessed) {
    if seen.act != CONFRONTED || seen.told {
        return;
    }
    let held = reservation_of(world, seen.actor);
    if !held.is_some_and(|held| held.advert() == CONFRONT && held.object() == seen.witness) {
        return;
    }
    let offender = seen.witness;
    let at = made_at(world, seen);
    let Some(mut offences) = world.get::<Offences>(offender).cloned() else {
        return;
    };
    if offences.kept.iter().any(|kept| kept.confronted == Some(at)) {
        return;
    }
    let open = |kept: &&mut Offence| kept.confronted.is_none();
    let Some(offence) = offences.kept.iter_mut().find(open) else {
        return;
    };
    offence.confronted = Some(at);
    let offence = offence.clone();
    keep(world, offender, offences);
    let data = world.get_resource::<DataRegistry>();
    let edict = data.and_then(|data| data.get::<Edict>(&offence.edict));
    let Some(edict) = edict.cloned() else {
        log::warn!("No edict `{}` for an offence it judged", offence.edict);
        return;
    };
    for penance in &edict.penance {
        annals::delta(world, offender, &penance.stat, penance.delta, PENANCE);
    }
    // The offence cites the offender's own event that keeps its act,
    // where one does: a townsperson's marks.
    let subject = annals::subject(world, offender);
    let act = ActRef {
        id: offence.act.clone(),
        at: offence.at,
    };
    let cited = world.get_resource::<annals::Annals>().and_then(|annals| {
        let own =
            |event: &&annals::Event| event.subject == subject && event.act.as_ref() == Some(&act);
        annals.events.iter().find(own).map(|event| event.id)
    });
    let how = if offence.told {
        &edict.words.told
    } else {
        &edict.words.seen
    };
    let causes = vec![
        Cause {
            word: edict.words.offence.clone(),
            amount: None,
            event: cited,
        },
        Cause::word(how.clone()),
    ];
    let draft = Draft {
        at,
        kind: Kind::Confrontation,
        subject,
        detail: format!("{CONFRONTED}.{}", offence.edict),
        causes,
        public: true,
        act: Some(ActRef {
            id: CONFRONTED.to_owned(),
            at,
        }),
    };
    annals::record(world, draft);
}

/// `law_round`, each step: once every lamp of the beat is walked, each is
/// unwalked again but the one a walker of the law's stands at, so the
/// round starts from the next.
pub fn round(world: &mut World) {
    let lamps: Vec<Entity> = world
        .query::<(Entity, &Tags, &SmartObject)>()
        .filter(|(_, tags, smart)| tags.has(parish::LAMP) && smart.advert(BEAT).is_some())
        .map(|(lamp, ..)| lamp)
        .collect();
    let walked = |lamp: &Entity| {
        let counters = world.get::<Counters>(*lamp);
        counters.is_some_and(|counters| counters.get(WALKED) > 0)
    };
    if lamps.is_empty() || !lamps.iter().all(walked) {
        return;
    }
    let stood: Vec<Entity> = world
        .query::<(Entity, &Tags)>()
        .filter(|(_, tags)| tags.has(LAW))
        .filter_map(|(walker, _)| reservation_of(world, walker))
        .map(|held| held.object())
        .collect();
    for lamp in lamps {
        if !stood.contains(&lamp)
            && let Some(counters) = world.get_mut::<Counters>(lamp)
        {
            counters.set(WALKED, 0);
        }
    }
}
