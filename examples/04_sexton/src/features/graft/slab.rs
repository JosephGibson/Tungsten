//! What puts a graft on him.

use tungsten::core::{Entity, World};
use tungsten::kit::sim::Body;
use tungsten::kit::{Effects, ItemPlace, end_effect_serial, move_item};

use super::SLOTS;

/// Puts the graft in `cell` on at `slot`: what was there goes back to the
/// cell, and flesh drops its wounds.
pub fn put_on(world: &mut World, sexton: Entity, cell: usize, slot: &str) -> bool {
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
    true
}
