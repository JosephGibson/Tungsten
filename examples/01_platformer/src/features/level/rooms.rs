//! The cellar: a room the kit's areas driver spawns past the map's east
//! edge, at [`ROOMS_AT`]. Its door stands on the map at the ravine's cave
//! mouth, its prefab's cue travelling to the cellar's `entry`; its exit,
//! the room's object `exit`, leaves for the door. The run's box holds each
//! room, the camera keeps to the box of the room the player stands in, and
//! a save made in one starts it again on its load.

use glam::Vec2;
use tungsten::areas;
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::{EventCursor, EventQueue, World};
use tungsten::kit::Interacted;

use super::marker;
use crate::features::player;
use crate::shared::{SaveId, Saved};

/// Where the areas driver spawns each room's top-left: 2,048 px past the
/// map's east edge, in its top rows, clear of the map and over its kill
/// row.
pub const ROOMS_AT: Vec2 = Vec2::new(29_568.0, 0.0);
/// The map's place where the cellar's door stands, its feet's point, named
/// for the prefab it spawns ([`super::spawn_placed`]), whose cue travels
/// to the cellar's `entry`.
pub const DOOR: &str = "prefab.cellar_door";
/// The cellar's exit, by its save name (`<room>.<object>`).
pub const EXIT: &str = "cellar.exit";

/// Each room with its box's far corner: the near one is [`ROOMS_AT`].
pub fn boxes(world: &World) -> impl Iterator<Item = (&str, Vec2)> {
    let rooms = world.get_resource::<RoomRegistry>().into_iter();
    rooms.flat_map(|rooms| {
        let far = move |id| Some((id, ROOMS_AT + rooms.compiled(id)?.map.pixel_size()));
        rooms.ids().filter_map(far)
    })
}

/// The room whose box holds `point`, with its box's far corner.
#[must_use]
pub fn room_at(world: &World, point: Vec2) -> Option<(&str, Vec2)> {
    boxes(world).find(|&(_, far)| point.cmpge(ROOMS_AT).all() && point.cmplt(far).all())
}

/// `level_exits`, in the react phase: a press on the cellar's exit takes
/// its presser out of the room, to stand at the door.
pub fn exits(world: &mut World, presses: &mut EventCursor<Interacted>) {
    let Some(events) = world.get_resource::<EventQueue<Interacted>>() else {
        return;
    };
    let exit = Some(SaveId::authored(EXIT));
    let saved = |entity| world.get::<Saved>(entity).map(Saved::id);
    let pressed = presses
        .read(events)
        .find(|press| saved(press.interactable) == exit);
    let who = pressed.map(|press| press.interactor);
    let Some((who, feet)) = who.and_then(|who| Some((who, marker(world, DOOR)?))) else {
        return;
    };
    let body = player::body(world);
    let at = feet - Vec2::new(0.0, body.half.y + 0.5) - body.centre;
    if let Err(err) = areas::leave(world, who, at) {
        log::warn!("leaving the cellar: {err}");
    }
}

/// Despawns each room the run left loaded, so the next run's start or load
/// spawns it again: a room is live once at a time.
pub fn despawn(world: &mut World) {
    let rooms: Vec<String> = boxes(world).map(|(id, _)| id.to_owned()).collect();
    for room in rooms {
        if let Err(err) = world.despawn_room(&room) {
            log::warn!("{err}");
        }
    }
}
