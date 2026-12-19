//! The trip (SX21, SX44): the Sexton's way from the kept town to the
//! day's site and back through the areas driver, whose rooms spawn at
//! [`SITES_AT`], clear of the town's ground. In town, inside the gate, he
//! travels to the site's [`ENTRY`]; in the site, inside its [`EXIT`], he
//! leaves for the town's `gate_return`. Each leg takes the parish's
//! `trip` hours, skipped, and the way out its supply, refused without it
//! ([`systems::depart`]). Where he is comes from the game's own
//! [`Trip`], never the driver's `Areas::current`, which outlives a run:
//! the driver keeping a stale room is a gap the game works around here,
//! in the roadmap's forced-change log. The gameplay state's exit puts the
//! run's live rooms away and forgets its site ([`despawn_rooms`]), so the
//! next run spawns the town again and generates its own site.

pub mod components;
pub mod systems;

use tungsten::Plugin;
use tungsten::areas::{self, AREAS_TRAVEL, AreaChanged};
use tungsten::core::assets::room::{PlaceShape, RoomRegistry};
use tungsten::core::{EventCursor, Schedule, Stage, TilemapInstance, Vec2, World, system};
use tungsten::kit::{Phase, ensure_phases};

pub use components::{Leg, Trip};

use crate::features::site;
use crate::features::town::TOWN;

/// The site's template, by its manifest ID, the room generated from it
/// that the trip enters, the place he enters it at, as a travel names it,
/// and its exit, a place of the room.
pub const SITE: &str = "site";
pub const YARD: &str = "site_yard";
pub const ENTRY: &str = "site_yard.entry";
pub const EXIT: &str = "exit";

/// Where the areas driver spawns its rooms: east of the town's 1,536 px.
pub const SITES_AT: Vec2 = Vec2::new(4096.0, 0.0);

/// [`systems::arrive`], [`systems::cross`] and [`systems::depart`]'s names
/// in the schedule.
pub const ARRIVE: &str = "trip_arrive";
pub const CROSS: &str = "trip_cross";
pub const DEPART: &str = "trip_depart";

/// Adds [`systems::arrive`] to the frame's pre-update, after the driver's
/// system, which sends the changes, [`systems::cross`] to the react
/// phase, after the movers, and [`systems::depart`] to the frame's update,
/// where a skip runs, as his sleep's does; and the site's probe, the site
/// being the trip's to make.
pub struct TripPlugin;

impl Plugin for TripPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        site::add_probe(world);
        let mut changes = EventCursor::<AreaChanged>::new();
        let arrive = system(ARRIVE, move |world: &mut World| {
            systems::arrive(world, &mut changes);
        });
        schedule.add(Stage::PreUpdate, arrive.after(AREAS_TRAVEL));
        let cross = Phase::React.join(system(CROSS, systems::cross));
        schedule.add(Phase::React.stage(), cross);
        schedule.add(Stage::Update, system(DEPART, systems::depart));
    }
}

/// Starts the run in `room`, as a continue of a save made there does: the
/// driver enters it at once, and [`Trip`] names it. False, logged, for a
/// room that is not [`YARD`], the one room the trip has a way out of (a
/// save from before the site was generated names its template), and when
/// the driver refuses it, a room this build does not have among them.
pub fn start_in(world: &mut World, room: &str) -> bool {
    if room != YARD {
        log::warn!("The save's room `{room}` is no site of the trip's");
        return false;
    }
    match areas::start(world, room) {
        Ok(_) => world.resource_mut::<Trip>().room = Some(room.to_owned()),
        Err(err) => {
            log::warn!("The save's room `{room}` did not start: {err}");
            return false;
        }
    }
    true
}

/// Puts away each room the run left live, as example 01's rooms are put
/// away: the town, which the next run's start or load spawns again, a
/// room being live once at a time, and the site, forgotten with its kept
/// record, so the next run generates its own.
pub fn despawn_rooms(world: &mut World) {
    if let Err(err) = world.despawn_room(TOWN) {
        log::warn!("The room `{TOWN}` stays: {err}");
    }
    site::remove(world);
}

/// Place `id` of the live room `room`, in world pixels: the room's own,
/// moved by its live instance's origin. `None` while the room is not live.
#[must_use]
pub fn live_place(world: &World, room: &str, id: &str) -> Option<PlaceShape> {
    let rooms = world.get_resource::<RoomRegistry>()?;
    let origin = rooms
        .live(room)
        .filter(|&instance| world.is_alive(instance))
        .and_then(|instance| world.get::<TilemapInstance>(instance))?
        .origin;
    Some(match &rooms.place(room, id)?.shape {
        PlaceShape::Point(at) => PlaceShape::Point(*at + origin),
        PlaceShape::Rect { min, size } => PlaceShape::Rect {
            min: *min + origin,
            size: *size,
        },
        PlaceShape::Route(stops) => {
            PlaceShape::Route(stops.iter().map(|&at| at + origin).collect())
        }
        _ => return None,
    })
}

/// Whether `at` stands inside `shape`, a rect's half-open box; never for a
/// point or a route.
#[must_use]
pub fn inside(shape: &PlaceShape, at: Vec2) -> bool {
    match shape {
        PlaceShape::Rect { min, size } => at.cmpge(*min).all() && at.cmplt(*min + *size).all(),
        _ => false,
    }
}
