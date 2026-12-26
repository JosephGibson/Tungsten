//! The slab (SX26): the chapel's table, where a body laid within [`REACH`]
//! waits. A press on it, or on one that waits at it, does nothing yet.

use tungsten::core::save::Saved;
use tungsten::core::{Entity, Position, Transform, Vec2, World};
use tungsten::kit::sim::{Body, SimClock};
use tungsten::kit::{
    Effects, Inventory, ItemPlace, Tags, carried_by, end_effect_serial, move_item,
};

use super::{SLOTS, keep, left, wind};
use crate::features::trip::room;
use crate::features::{dead, parish, sexton};

/// The slab's tag.
pub const SLAB: &str = "slab";
/// How near the slab a body waits at it, in pixels, and how near he is at
/// it: so near that he is with any that waits in his reach.
pub const REACH: f32 = 48.0;
pub const BY: f32 = 96.0;

/// The town's slab, while he is in town.
#[must_use]
pub fn slab(world: &World) -> Option<Entity> {
    if room(world).is_some() {
        return None;
    }
    let mut tagged = world.query::<(Entity, &Tags)>();
    tagged
        .find(|(_, tags)| tags.has(SLAB))
        .map(|(slab, _)| slab)
}

/// Where `entity` stands: its body's point, or a bodiless thing's own, as
/// the slab's.
fn point(world: &World, entity: Entity) -> Option<Vec2> {
    let body = world.get::<Position>(entity).map(|at| at.0);
    body.or_else(|| world.get::<Transform>(entity).map(|at| at.position))
}

/// How far `entity` is from the slab.
fn off(world: &World, entity: Entity) -> Option<f32> {
    let slab = point(world, slab(world)?)?;
    Some(slab.distance(point(world, entity)?))
}

/// Whether `entity`, a body, lies within [`REACH`] of the slab.
#[must_use]
pub fn near(world: &World, entity: Entity) -> bool {
    off(world, entity).is_some_and(|off| off <= REACH)
}

/// Whether he stands at the slab.
#[must_use]
pub fn at(world: &World) -> bool {
    let off = sexton::entity(world).and_then(|sexton| off(world, sexton));
    off.is_some_and(|off| off <= BY)
}

/// Whether his press on `on` opens the slab: on itself, or on a body that
/// waits at it.
#[must_use]
pub fn opens(world: &World, on: Entity) -> bool {
    Some(on) == slab(world) || dead::is_remains(world, on) && near(world, on)
}

/// The bodies that wait at the slab, in the order of their save IDs.
#[must_use]
pub fn waiting(world: &World) -> Vec<(u64, Entity)> {
    let held = sexton::entity(world).and_then(|sexton| carried_by(world, sexton));
    let mut bodies: Vec<(u64, Entity)> = world
        .query::<(Entity, &Tags, &Saved)>()
        .filter(|(body, tags, _)| tags.has(dead::REMAINS) && Some(*body) != held)
        .map(|(body, _, saved)| (saved.id().0, body))
        .filter(|&(_, body)| near(world, body))
        .collect();
    bodies.sort_unstable_by_key(|&(id, _)| id);
    bodies
}

/// Puts the graft in `cell` on at `slot`: what was there goes back to the
/// cell and wears no more, and flesh drops its wounds.
pub fn put_on(world: &mut World, sexton: Entity, cell: usize, slot: &str) -> bool {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let old = world
        .get::<Inventory>(sexton)
        .and_then(|bag| bag.worn(slot));
    if let Some(left) = old.map(|old| left(world, old, now)) {
        wind(world, sexton, &ItemPlace::worn(slot), left, None);
    }
    if move_item(world, sexton, ItemPlace::Cell(cell), ItemPlace::worn(slot)).is_err() {
        return false;
    }
    let site = SLOTS
        .iter()
        .find(|(name, _)| *name == slot)
        .map(|&(_, site)| site);
    let running: Vec<u64> = world
        .get::<Effects>(sexton)
        .map_or_else(Vec::new, |effects| {
            effects.instances().map(|held| held.serial()).collect()
        });
    let wounds: Vec<u64> = world.get::<Body>(sexton).map_or_else(Vec::new, |body| {
        let here = body.sited().filter(|&(_, at)| Some(at) == site);
        here.map(|(serial, _)| serial)
            .filter(|serial| running.contains(serial))
            .collect()
    });
    for wound in wounds {
        end_effect_serial(world, sexton, wound);
    }
    keep(world);
    true
}

/// Gives the body of save ID `body` that waits at the slab to the engine,
/// as one laid down in the chapel is.
pub fn feed(world: &mut World, body: u64) -> bool {
    let waits = waiting(world).into_iter().find(|&(id, _)| id == body);
    waits.is_some_and(|(_, body)| at(world) && dead::feed(world, body))
}

/// What the slab has for him, as the prompt over it says: `1 body, 2 on the
/// bench`, empty with nothing.
#[must_use]
pub fn holds(world: &World) -> String {
    let bag = sexton::entity(world).and_then(|sexton| world.get::<Inventory>(sexton));
    let bench = bag.map_or(0, |bag| bag.cells().flatten().count());
    let Some(words) = parish::data(world).map(|parish| &parish.hud) else {
        return String::new();
    };
    let count = |count: usize, one: &str, many: &str| {
        let word = words.word(if count == 1 { one } else { many });
        (count > 0).then(|| format!("{count} {word}"))
    };
    let parts = [
        count(waiting(world).len(), "prompt.body", "prompt.bodies"),
        count(bench, "prompt.bench", "prompt.bench"),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}
