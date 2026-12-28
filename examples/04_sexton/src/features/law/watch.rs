//! A state seen is an act (SX34): abroad by night, bearing the marks, more
//! machine than the law allows. Nobody does these, so nobody would be seen
//! doing them: [`watch`] makes the act of whoever a last look holds.

use tungsten::core::{Entity, Time, World};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{Perception, Relations, Tags};

use super::{LAW, Offences, edicts, forbids, hours, in_force, judged, now};
use crate::features::{people, sexton};

/// The game seconds between two of its looks.
const LOOK: f32 = 0.5;

/// When [`watch`] last ran: the game seconds since it last looked, and the
/// world time of the step before.
#[derive(Debug, Default)]
pub struct Last {
    since: f32,
    at: u64,
}

/// `law_watch`, twice a game second: for the Sexton and each townsperson,
/// each edict in force whose `state` holds of them has its act made where
/// someone who would keep it saw them at their last look. Once in the edict's
/// `every` hours for them, and where one of the law's sees them, once in as
/// many since it was last judged: a neighbour's look never uses up the law's.
/// It reaches all who see them then, as any act does. Past more time than a
/// step adds a skip passed, and a look outlives it: it waits for one since.
pub fn watch(world: &mut World, last: &mut Last) {
    let now = now(world);
    let step = world
        .get_resource::<SimClock>()
        .map_or(0, SimClock::step_ms);
    let skipped = now.abs_diff(last.at) > step;
    last.at = now;
    if skipped {
        last.since = 0.0;
        return;
    }
    last.since += world.get_resource::<Time>().map_or(0.0, Time::fixed_step);
    if last.since < LOOK {
        return;
    }
    last.since = 0.0;
    let states: Vec<&str> = edicts(world)
        .filter(|(id, edict)| edict.state.is_some() && in_force(world, id))
        .map(|(id, _)| id)
        .collect();
    if states.is_empty() {
        return;
    }
    let lookers: Vec<(Entity, &Perception, bool)> = world
        .query::<(Entity, &Perception, &Relations, Option<&Tags>)>()
        .map(|(looker, sight, _, tags)| (looker, sight, tags.is_some_and(|tags| tags.has(LAW))))
        .collect();
    let bodies = sexton::entity(world).into_iter();
    let bodies = bodies.chain(people::people(world).into_iter().map(|(_, person)| person));
    let mut due: Vec<(Entity, String, String)> = Vec::new();
    for body in bodies {
        let sees =
            |(looker, sight, _): &&(Entity, &Perception, bool)| *looker != body && sight.sees(body);
        if !lookers.iter().any(|looker| sees(&looker)) {
            continue;
        }
        let offences = world.get::<Offences>(body);
        for &id in &states {
            let Some(edict) = super::edict(world, id) else {
                continue;
            };
            let stands = edict.state.as_ref();
            if !stands.is_some_and(|state| state.holds(world, Some(body), None)) {
                continue;
            }
            let every = hours(world, edict.every.unwrap_or(0.0));
            let past =
                |last: Option<u64>| last.is_none_or(|last| now.saturating_sub(last) >= every);
            let made = offences.and_then(|offences| offences.made.get(id)).copied();
            let act = (edict.act.as_str(), now);
            let law = || {
                let mut law = lookers.iter().filter(|looker| looker.2 && sees(looker));
                law.any(|&(law, ..)| forbids(world, (id, edict), act, body, law))
            };
            if past(made) || (past(judged(offences, id)) && law()) {
                due.push((body, id.to_owned(), edict.act.clone()));
            }
        }
    }
    for (body, id, act) in due {
        if !super::act(world, &act, body, None) {
            continue;
        }
        let mut offences = world.get::<Offences>(body).cloned().unwrap_or_default();
        offences.made.insert(id, now);
        world.insert(body, offences);
    }
}
