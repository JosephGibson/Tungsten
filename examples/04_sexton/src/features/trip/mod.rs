//! The trip (SX21, SX44): the Sexton's way from the kept town to a site
//! and back through the areas driver, whose rooms spawn at [`SITES_AT`],
//! clear of the town's ground. In town, inside the gate, he travels to
//! the site's [`ENTRY`]; in the site, inside its [`EXIT`], he leaves for
//! the town's `gate_return`. Where he is comes from the game's own
//! [`Trip`], never the driver's `Areas::current`, which outlives a run:
//! the driver keeping a stale room is a gap the game works around here,
//! in the roadmap's forced-change log. The gameplay state's exit puts the
//! run's live rooms away ([`despawn_rooms`]), so the next run spawns them
//! again.

pub mod components;
pub mod systems;

use tungsten::Plugin;
use tungsten::areas::{self, AREAS_TRAVEL, AreaChanged};
use tungsten::core::assets::room::{PlaceShape, RoomRegistry};
use tungsten::core::{EventCursor, Schedule, Stage, TilemapInstance, Vec2, World, system};
use tungsten::kit::{Phase, ensure_phases};

pub use components::Trip;

use crate::features::town::TOWN;

/// The site's room, by its manifest ID, the place he enters it at, as a
/// travel names it, and its exit, a place of the site.
pub const SITE: &str = "site";
pub const ENTRY: &str = "site.entry";
pub const EXIT: &str = "exit";

/// Where the areas driver spawns its rooms: east of the town's 1,536 px.
pub const SITES_AT: Vec2 = Vec2::new(4096.0, 0.0);

/// [`systems::arrive`] and [`systems::cross`]'s names in the schedule.
pub const ARRIVE: &str = "trip_arrive";
pub const CROSS: &str = "trip_cross";

/// Adds [`systems::arrive`] to the frame's pre-update, after the driver's
/// system, which sends the changes, and [`systems::cross`] to the react
/// phase, after the movers.
pub struct TripPlugin;

impl Plugin for TripPlugin {
    fn build(&self, schedule: &mut Schedule, _: &mut World) {
        ensure_phases(schedule);
        let mut changes = EventCursor::<AreaChanged>::new();
        let arrive = system(ARRIVE, move |world: &mut World| {
            systems::arrive(world, &mut changes);
        });
        schedule.add(Stage::PreUpdate, arrive.after(AREAS_TRAVEL));
        let cross = Phase::React.join(system(CROSS, systems::cross));
        schedule.add(Phase::React.stage(), cross);
    }
}

/// Starts the run in `room`, as a continue of a save made there does: the
/// driver enters it at once, and [`Trip`] names it. False, logged, when
/// the driver refuses it, a room this build does not have among them.
pub fn start_in(world: &mut World, room: &str) -> bool {
    match areas::start(world, room) {
        Ok(_) => world.resource_mut::<Trip>().room = Some(room.to_owned()),
        Err(err) => {
            log::warn!("The save's room `{room}` did not start: {err}");
            return false;
        }
    }
    true
}

/// Puts away each room the run left live, the town and the site, as
/// example 01's rooms are put away, so the next run's start or load spawns
/// them again: a room is live once at a time.
pub fn despawn_rooms(world: &mut World) {
    for room in [TOWN, SITE] {
        if let Err(err) = world.despawn_room(room) {
            log::warn!("The room `{room}` stays: {err}");
        }
    }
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
