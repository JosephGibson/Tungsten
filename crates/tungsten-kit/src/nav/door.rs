//! Doors (redo 8.2's first plan, §2.6): a static body that stands open
//! while a condition holds, meeting nothing and blocking no grid cell, and
//! shut, with the layers it was spawned with, blocking the cells it covers
//! otherwise.
//!
//! Stairs and ladders (redo 8.13): [`take_link`] puts a body across a
//! room's place whose `to` names another of its places on another floor,
//! at once or after the place's `climb`, which the navigators' pass counts
//! down.

use std::collections::HashSet;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::assets::room::RoomRegistry;
use tungsten_core::physics::{BodyKind, Collider, Position, RigidBody, Velocity, teleport};
use tungsten_core::{
    Climb, Entity, Floors, Inspectable, TilemapInstance, World, floor_of, set_floor,
};

use super::grid::{DoorBox, NavGrids};
use super::navigator::{climbed, place_spot};
use crate::count_down;
use crate::damage::health::Health;
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, SHOOTER, TOP_DOWN, describe, round_trip,
};
use crate::foundation::saved::order_of;
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::top_down::TopDownMover;
use crate::story::condition::{Condition, describe_conditions};
use crate::story::travel::destination;

/// The scene component.
pub(crate) const DOOR: &str = "door";

/// A door (redo 8.2): on an entity with a static `rigid_body` and a
/// collider, it stands open while its condition holds, read on the door
/// each step, its body's layers and mask 0 so it meets nothing, and shut
/// otherwise, its body in the layers and mask it was spawned with. A shut
/// door blocks the grid cells its box covers for every mover whose filter
/// sees bodies in its layers, so navigators go round it, and a flip
/// searches again the paths through it. Its pass runs in the navigators'
/// own, before their searches, whether or not a navigator exists; a door on
/// another body is refused, warned once. Its open look is the game's.
///
/// Scene name `door`: `{ "open": { "all": [{ "flag": "open" }, { "not":
/// { "flag": "jammed" } }] } }`. Not saved: its state is its condition's,
/// read each step, and a loaded door's body is its prefab's again.
///
/// ```
/// use tungsten_kit::{Condition, Door};
///
/// let vault = Door::new(Condition::flag("open"));
/// assert!(!vault.is_open(), "shut until its first pass reads it open");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Door {
    open: Condition,
    /// Not saved: the layers and mask its body was spawned with, read at its
    /// first pass before any write; on floor 0 under a `Floors` table.
    #[serde(skip)]
    spawned: Option<(u32, u32)>,
    /// Not saved: whether it stood open at its last pass.
    #[serde(skip)]
    was_open: bool,
}

impl Door {
    /// A door that stands open while `open` holds, the door the subject.
    #[must_use]
    pub fn new(open: Condition) -> Self {
        Self {
            open,
            spawned: None,
            was_open: false,
        }
    }

    /// Whether it stood open at its last pass.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.was_open
    }

    /// The condition it stands open by.
    pub(crate) fn open_condition(&self) -> &Condition {
        &self.open
    }
}

impl Inspectable for Door {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![("open", self.was_open.to_string())]
    }
}

/// The doors' pass, before the navigators' searches: each door in the
/// World's order reads its condition and writes its body's layers and mask
/// when it flips; the shut doors' boxes go to the grids, which mark the
/// cells whose passability flipped. A door off a static body with a
/// collider is refused, warned once.
pub(crate) fn pass_doors(
    world: &mut World,
    grids: &mut NavGrids,
    doors: &mut Vec<Entity>,
    shut: &mut Vec<DoorBox>,
    warned: &mut HashSet<Entity>,
) {
    let order = order_of(world);
    doors.clear();
    doors.extend(world.query::<(Entity, &Door)>().map(|(entity, _)| entity));
    doors.sort_by_key(|&entity| order.key(entity));
    shut.clear();
    for &entity in doors.iter() {
        let body = world.get::<RigidBody>(entity).copied();
        let (Some(body), Some(collider), Some(position)) = (
            body.filter(|body| body.kind == BodyKind::Static),
            world.get::<Collider>(entity).copied(),
            world.get::<Position>(entity).map(|position| position.0),
        ) else {
            if warned.insert(entity) {
                log::warn!(
                    "Door on {entity:?}: needs a static rigid_body with a collider and a position; refused"
                );
            }
            continue;
        };
        let door = world.get::<Door>(entity).unwrap();
        let open = door.open.holds(world, Some(entity), None);
        // Under a `Floors` table the spawned bits are kept on floor 0 and
        // put on the door's floor at each pass (redo 8.13): a first pass
        // before the floors pass keeps no floor's bits, and a reassigned
        // copy leaves the kept bits good, as the base never changes under a
        // live World.
        let floors = world.get_resource::<Floors>();
        let on = |(layers, mask): (u32, u32), floor: i8| {
            floors.map_or((layers, mask), |floors| {
                (floors.bits_on(layers, floor), floors.bits_on(mask, floor))
            })
        };
        let spawned = door
            .spawned
            .unwrap_or_else(|| on((body.layers, body.mask), 0));
        let (layers, mask) = match floors {
            Some(_) => on(spawned, floor_of(world, entity)),
            None => spawned,
        };
        let first = door.spawned.is_none();
        let flipped = first || open != door.was_open;
        let door = world.get_mut::<Door>(entity).unwrap();
        door.spawned = Some(spawned);
        door.was_open = open;
        if flipped {
            let body = world.get_mut::<RigidBody>(entity).unwrap();
            if open {
                body.layers = 0;
                body.mask = 0;
            } else {
                body.layers = layers;
                body.mask = mask;
            }
        }
        if !open {
            let centre = collider.center(position);
            let half = collider.shape.half_extents();
            shut.push(DoorBox {
                min: centre - half,
                max: centre + half,
                layers,
            });
        }
    }
    grids.set_doors(shut);
}

/// Why [`take_link`] took no link (redo 8.13).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LinkError {
    /// The climber is not alive.
    Gone,
    /// The climber is crossing a link already: one at a time.
    Climbing,
    /// The place is no `<room>.<place>` of the World's rooms.
    Place {
        /// The place as given.
        at: String,
    },
    /// The place's `to`, if it has one, names no other place of its room
    /// on another floor: it is no stair or ladder.
    NotALink {
        /// The place.
        at: String,
    },
    /// The place's `to` names another room's place: a door, which travel
    /// crosses ([`request_travel`](crate::request_travel)).
    OtherRoom {
        /// The place.
        at: String,
        /// Its `to`.
        to: String,
    },
    /// The place's room has no live placement.
    Unloaded {
        /// The room.
        room: String,
    },
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LinkError::Gone => f.write_str("the climber is not alive"),
            LinkError::Climbing => f.write_str("the climber is crossing a link already"),
            LinkError::Place { at } => write!(f, "`{at}` is no room's place"),
            LinkError::NotALink { at } => write!(
                f,
                "`{at}` is no stair or ladder: its `to` names no other place of its room on another floor"
            ),
            LinkError::OtherRoom { at, to } => {
                write!(
                    f,
                    "`{at}` leads to `{to}` in another room: travel crosses it"
                )
            }
            LinkError::Unloaded { room } => write!(f, "room `{room}` is not loaded"),
        }
    }
}

impl std::error::Error for LinkError {}

/// Takes the stair or ladder at `place`, `"<room>.<place>"` (redo 8.13): a
/// room's place whose `to` names another of its places on another floor.
/// `entity` crosses to that place's spot and floor ([`set_floor`]): at
/// once when the place's `climb` is 0, else after the `climb` seconds, held
/// where it stands by its [`Climb`], which the navigators' pass
/// ([`NavPlugin`](crate::NavPlugin)) counts down while zeroing its
/// `Velocity` at each step, the kit's movers and knockback leaving it be;
/// gravity still pulls a dynamic body between the passes. A climber that
/// dies on the way stays where it stood, its climb dropped.
/// Its `Velocity` and a top-down mover's kept velocity are zeroed at once,
/// and a navigator on it searches again from where it lands. It crosses
/// from wherever it stands: a navigator arriving at the place, or a cue's
/// `climb`, has put it there.
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::{LinkError, take_link};
///
/// let mut world = World::new();
/// let climber = world.spawn();
/// assert_eq!(
///     take_link(&mut world, climber, "inn.stairs"),
///     Err(LinkError::Place { at: "inn.stairs".into() }),
///     "no rooms, so no such place"
/// );
/// ```
///
/// # Errors
///
/// A [`LinkError`]: the climber gone or crossing already; the place
/// unknown, no stair or ladder, a door to another room, or in a room not
/// loaded.
pub fn take_link(world: &mut World, entity: Entity, place: &str) -> Result<(), LinkError> {
    let Some((room, id)) = destination(place) else {
        if !world.is_alive(entity) {
            return Err(LinkError::Gone);
        }
        return Err(LinkError::Place {
            at: place.to_owned(),
        });
    };
    take_link_at(world, entity, room, id)
}

/// [`take_link`] at `room`'s place `id`.
pub(crate) fn take_link_at(
    world: &mut World,
    entity: Entity,
    room: &str,
    id: &str,
) -> Result<(), LinkError> {
    if !world.is_alive(entity) {
        return Err(LinkError::Gone);
    }
    if world.has::<Climb>(entity) {
        return Err(LinkError::Climbing);
    }
    let (to, floor, climb) = link(world, room, id)?;
    hold(world, entity);
    if climb > 0.0 {
        world.insert(
            entity,
            Climb {
                to,
                floor,
                left: climb,
            },
        );
    } else {
        cross(world, entity, to, floor);
    }
    Ok(())
}

/// `room`'s place `id` as a stair or ladder: its far place's spot in world
/// px, that place's floor and the crossing's seconds.
fn link(world: &World, room: &str, id: &str) -> Result<(Vec2, i8, f32), LinkError> {
    let at = || format!("{room}.{id}");
    let Some((rooms, near)) = world
        .get_resource::<RoomRegistry>()
        .and_then(|rooms| Some((rooms, rooms.place(room, id)?)))
    else {
        return Err(LinkError::Place { at: at() });
    };
    let Some(to) = near.to.as_deref() else {
        return Err(LinkError::NotALink { at: at() });
    };
    let far = match destination(to) {
        Some((other, _)) if other != room => {
            return Err(LinkError::OtherRoom {
                at: at(),
                to: to.to_owned(),
            });
        }
        Some((_, far)) => rooms.place(room, far),
        None => None,
    };
    let Some((far, spot)) = far
        .filter(|far| far.floor != near.floor)
        .and_then(|far| Some((far, place_spot(&far.shape, 0)?)))
    else {
        return Err(LinkError::NotALink { at: at() });
    };
    let Some(origin) = rooms
        .live(room)
        .filter(|&live| world.is_alive(live))
        .and_then(|live| world.get::<TilemapInstance>(live))
        .map(|placed| placed.origin)
    else {
        return Err(LinkError::Unloaded {
            room: room.to_owned(),
        });
    };
    Ok((origin + spot, far.floor, near.climb))
}

/// `entity` stopped where it stands: its `Velocity` and a top-down
/// mover's kept velocity zeroed.
fn hold(world: &mut World, entity: Entity) {
    if let Some(velocity) = world.get_mut::<Velocity>(entity) {
        velocity.0 = Vec2::ZERO;
    }
    if let Some(mover) = world.get_mut::<TopDownMover>(entity) {
        mover.halt();
    }
}

/// `entity` put at `to` on `floor`, its crossing over: a navigator on it
/// searches again from there.
fn cross(world: &mut World, entity: Entity, to: Vec2, floor: i8) {
    teleport(world, entity, to);
    set_floor(world, entity, floor);
    climbed(world, entity);
}

/// The climbs' pass (redo 8.13), first in the navigators' own: each
/// climbing body held, its [`Climb`] counted down by the step, and one
/// whose time is up put at its link's far place on that place's floor, its
/// climb over. A hit-stopped climber's time waits; a dead one's climb is
/// dropped where it stands, as [`knock_back`](crate::knock_back) refuses
/// one.
pub(crate) fn pass_climbs(world: &mut World, climbers: &mut Vec<Entity>, dt: f32) {
    climbers.clear();
    climbers.extend(world.query::<(Entity, &Climb)>().map(|(entity, _)| entity));
    let stopped = Stopped::of(world);
    for &entity in climbers.iter() {
        hold(world, entity);
        if world.get::<Health>(entity).is_some_and(Health::is_dead) {
            world.remove_component::<Climb>(entity);
            continue;
        }
        if stopped.has(entity) {
            continue;
        }
        let climb = world.get_mut::<Climb>(entity).unwrap();
        climb.left = count_down(climb.left, dt);
        if climb.left > 0.0 {
            continue;
        }
        let Climb { to, floor, .. } = *climb;
        world.remove_component::<Climb>(entity);
        cross(world, entity, to, floor);
    }
}

/// The component's description.
pub(crate) fn describe_door(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            DOOR,
            "A static body that stands open while its condition holds, meeting nothing, and shut otherwise, in the layers it was spawned with, blocking the navigators' grid cells it covers.",
        )
        .field(FieldDescription::new(
            "open",
            FieldType::Shape("condition"),
            "it stands open while this holds, the door the subject",
        ))
        .genre(TOP_DOWN)
        .genre(SHOOTER)
        .sample(r#"{ "open": { "flag": "open" } }"#)
        .roundtrip(round_trip::<Door>),
    );
    describe_conditions(world);
}

#[cfg(test)]
#[path = "../tests/door.rs"]
mod tests;
