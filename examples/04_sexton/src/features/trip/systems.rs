//! The trip's systems: [`arrive`] and [`cross`].

use tungsten::areas::{self, AreaChanged, LeaveError};
use tungsten::core::{EventCursor, EventQueue, Position, World};
use tungsten::kit::TravelError;

use super::{ENTRY, EXIT, SITE, Trip, inside, live_place};
use crate::features::sexton;
use crate::features::town::Town;

/// `trip_arrive`, in the frame's pre-update after the driver's system: each
/// [`AreaChanged`] it sent names where the Sexton is now, and turns his
/// navigator off before the frame's steps, its goal left in the room he
/// left.
pub fn arrive(world: &mut World, changes: &mut EventCursor<AreaChanged>) {
    let Some(queue) = world.get_resource::<EventQueue<AreaChanged>>() else {
        return;
    };
    let entered: Vec<Option<String>> = changes
        .read(queue)
        .map(|change| change.to.clone())
        .collect();
    if world.get_resource::<Trip>().is_none() {
        return;
    }
    for room in entered {
        world.resource_mut::<Trip>().room = room;
        sexton::stop(world);
    }
}

/// `trip_cross`, in the react phase after the movers: in town, the Sexton
/// inside the gate travels to the site's entry; in the site, inside its
/// exit, he leaves for the town's `gate_return`. Nothing while a change
/// runs, and a request that waits is asked for once.
pub fn cross(world: &mut World) {
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    let Some(at) = world.get::<Position>(sexton).map(|at| at.0) else {
        return;
    };
    let (Some(trip), Some(town)) = (world.get_resource::<Trip>(), world.get_resource::<Town>())
    else {
        return;
    };
    if areas::changing(world) {
        return;
    }
    let back = town.gate_return;
    let out = trip.room.is_none() && inside(&town.gate, at);
    let home = trip.room.as_deref() == Some(SITE)
        && live_place(world, SITE, EXIT).is_some_and(|exit| inside(&exit, at));
    if out {
        match areas::travel(world, sexton, ENTRY) {
            Ok(()) | Err(TravelError::Waiting) => {}
            Err(err) => log::warn!("The gate's travel: {err}"),
        }
    } else if home {
        match areas::leave(world, sexton, back) {
            Ok(()) | Err(LeaveError::Travel(TravelError::Waiting)) => {}
            Err(err) => log::warn!("The site's exit: {err}"),
        }
    }
}
