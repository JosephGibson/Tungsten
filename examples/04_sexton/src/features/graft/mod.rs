//! His grafts (SX3, SX9): items he wears at six parts of his body, each
//! rolled from a donor's traits or a salvaged part's past. [`slab`] puts one
//! on him.

pub mod slab;

use tungsten::core::World;
use tungsten::kit::build::{ItemRoll, roll_item};
use tungsten::kit::{Item, KitRng};

/// His six slots, in the page's order, with the site of each.
pub const SLOTS: [(&str, &str); 6] = [
    ("head", "head"),
    ("torso", "torso"),
    ("arm_right", "arm.right"),
    ("arm_left", "arm.left"),
    ("leg_right", "leg.right"),
    ("leg_left", "leg.left"),
];

/// `roll` from `seed`, the run's own random stream left where it was: the
/// loot after it falls as it would have.
pub fn rolled(world: &mut World, seed: u64, roll: &ItemRoll) -> Option<Item> {
    let own = world.remove_resource::<KitRng>().unwrap_or_default();
    world.insert_resource(KitRng::seeded(seed));
    let item = roll_item(world, roll);
    world.insert_resource(own);
    item
}
