//! Doors (redo 8.2's first plan, §2.6): a static body that stands open
//! while a condition holds, meeting nothing and blocking no grid cell, and
//! shut, with the layers it was spawned with, blocking the cells it covers
//! otherwise.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use tungsten_core::physics::{BodyKind, Collider, Position, RigidBody};
use tungsten_core::{Entity, Floors, Inspectable, World, floor_of};

use super::grid::{DoorBox, NavGrids};
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, SHOOTER, TOP_DOWN, describe, round_trip,
};
use crate::foundation::saved::order_of;
use crate::story::condition::{Condition, describe_conditions};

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
