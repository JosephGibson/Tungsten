//! The trip's systems: [`arrive`], [`cross`] and [`depart`].

use tungsten::areas::{self, AreaChanged, LeaveError};
use tungsten::core::{Entity, EventCursor, EventQueue, Position, Time, World};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{Health, Stats, TravelError, Used};

use super::{ENTRY, EXIT, Leg, Trip, YARD, inside, live_place, room};
use crate::features::skills::Refusal;
use crate::features::town::Town;
use crate::features::{annals, dead, hud, law, parish, sexton, site, spiral};
use crate::game::GAMEPLAY;
use crate::shell;

/// The road, as a [`Refusal`] names it and the stat its hours are times, and
/// the stat its cost is paid in.
pub const ROAD: &str = "road";
pub const SUPPLY: &str = "supply";

/// The word, among the parish's, for what the road takes of his supply.
pub const ROAD_WORD: &str = "cause.road";

/// How near its cost his supply counts as enough.
const EDGE: f64 = 1e-6;

/// `trip_arrive`, in the frame's pre-update after the driver's system: an
/// [`AreaChanged`] it sent turns his navigator off before the frame's
/// steps, its goal left in the room he left.
pub fn arrive(world: &mut World, changes: &mut EventCursor<AreaChanged>) {
    let Some(queue) = world.get_resource::<EventQueue<AreaChanged>>() else {
        return;
    };
    if changes.read(queue).count() > 0 {
        sexton::stop(world);
    }
}

/// The leg the place the Sexton stands in asks for: out in town inside
/// the gate, back in the site inside its exit.
fn standing(world: &World) -> Option<Leg> {
    let sexton = sexton::entity(world)?;
    let at = world.get::<Position>(sexton)?.0;
    let town = world.get_resource::<Town>()?;
    match room(world) {
        None => inside(&town.gate, at).then_some(Leg::Out),
        Some(YARD) => live_place(world, YARD, EXIT)
            .is_some_and(|exit| inside(&exit, at))
            .then_some(Leg::Back),
        Some(_) => None,
    }
}

/// `trip_cross`, in the react phase after the movers: records the leg the
/// place he stands in asks for, which [`depart`] carries out, and none
/// once the place has had its answer, until he has left it. Nothing while
/// a change runs, nor once the gate has taken him.
pub fn cross(world: &mut World) {
    if areas::changing(world) {
        return;
    }
    let standing = standing(world);
    let trip = world.get_resource_mut::<Trip>();
    let Some(trip) = trip.filter(|trip| !trip.held) else {
        return;
    };
    if standing.is_none() {
        (trip.asked, trip.leaving) = (false, false);
    }
    trip.want = standing.filter(|_| !trip.asked);
}

/// The place he stands in has its answer.
fn answer(world: &mut World) {
    let trip = world.resource_mut::<Trip>();
    (trip.want, trip.asked, trip.held) = (None, true, false);
}

/// `holder`'s supply now, as the sim holds it.
fn supply(world: &World, holder: Entity) -> f64 {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let state = world.get::<SimState>(holder);
    state
        .and_then(|state| state.value(SUPPLY, now))
        .unwrap_or(0.0)
}

/// `trip_depart`, each frame's update, with gameplay on top, the screens
/// idle and no change running: carries out the leg [`cross`] recorded.
/// Out, with his supply under the parish's `trip` cost, is refused, kept
/// as the run's [`Refusal`] of the [`ROAD`], which the supply's HUD row
/// shows; else the site of the day he reaches it is made
/// ([`site::prepare`]), and the gate takes him: he has done [`law::LEFT`],
/// once, and goes, wherever he steps until then. Who saw it is found at the
/// next step, before the driver or the clock moves ([`spiral::ready`]); then
/// the driver is asked for the site's entry. Back asks it to leave for the
/// gate's return. A leg the driver takes then
/// costs its hours times his [`ROAD`], skipped, watching no one, and the
/// way out the supply, the whole trip's; one it has no room for yet waits
/// a frame, nothing paid, and any other answer is the place's last until
/// he has left it. The skip runs the sim alone, so what the road's hunger
/// takes of him lands in the steps after it.
pub fn depart(world: &mut World) {
    let Some(leg) = world.get_resource::<Trip>().and_then(|trip| trip.want) else {
        return;
    };
    let free = shell::top(world) == Some(GAMEPLAY)
        && shell::idle(world)
        && tungsten::screens::idle(world)
        && !areas::changing(world);
    let alive = |sexton: &Entity| {
        let health = world.get::<Health>(*sexton);
        !health.is_some_and(Health::is_dead)
    };
    let sexton = sexton::entity(world).filter(|_| free).filter(alive);
    let cost = parish::data(world).map(|parish| parish.trip);
    let back = world.get_resource::<Town>().map(|town| town.gate_return);
    let (Some(sexton), Some(cost), Some(back)) = (sexton, cost, back) else {
        return;
    };
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
    else {
        return;
    };
    let calendar = clock.calendar_in_use();
    let hour_ms = calendar.day_ms() as f64 / f64::from(calendar.hours_per_day());
    let now = clock.now();
    let road = world.get::<Stats>(sexton).and_then(|stats| stats.get(ROAD));
    let hours = cost.hours * f64::from(road.unwrap_or(1.0));
    let until = now + (hours * hour_ms).round() as u64;
    if leg == Leg::Out && !world.resource::<Trip>().held {
        if supply(world, sexton) < cost.supply - EDGE {
            let at = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
            world.insert_resource(Refusal {
                what: ROAD.to_owned(),
                fuel: SUPPLY.to_owned(),
                why: Used::NoCost,
                tag: None,
                at,
            });
            answer(world);
            hud::refresh(world);
            return;
        }
        let day = site::day_at(world, until).unwrap_or(1);
        if let Err(err) = site::prepare(world, day) {
            log::warn!("No site stands on day {day}: {err}");
            answer(world);
            return;
        }
        world.resource_mut::<Trip>().held = true;
        law::act(world, law::LEFT, sexton, None);
    }
    if !spiral::ready(world) {
        return;
    }
    // The driver first: a leg it does not take costs him nothing.
    let waits = |err: &TravelError| matches!(err, TravelError::Waiting | TravelError::Cutscene);
    let asked = match leg {
        Leg::Out => {
            areas::travel(world, sexton, ENTRY).map_err(|err| (waits(&err), err.to_string()))
        }
        Leg::Back => areas::leave(world, sexton, back).map_err(|err| {
            let waiting = matches!(&err, LeaveError::Travel(err) if waits(err));
            (waiting, err.to_string())
        }),
    };
    match asked {
        Ok(()) => {}
        Err((true, _)) => return,
        Err((false, err)) => {
            log::warn!("The trip's leg {leg:?} did not start: {err}");
            answer(world);
            return;
        }
    }
    world.resource_mut::<Trip>().leaving = true;
    // The town's dead stay in town; the site's come home in his hold.
    if leg == Leg::Out {
        dead::set_down(world, sexton);
    }
    if until > now
        && let Err(err) = spiral::pass(world, until, &[])
    {
        log::warn!("The road's hours were not skipped: {err:?}");
    }
    if leg == Leg::Out {
        annals::delta(world, sexton, SUPPLY, -cost.supply, ROAD_WORD);
    }
    answer(world);
    hud::refresh(world);
}
