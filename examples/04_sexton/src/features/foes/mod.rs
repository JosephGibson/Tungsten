//! The outside's foes (SX42, SX49): kit parts alone. A foe fights while it
//! senses him and hunts while it remembers him, its mind's choice of his two
//! kinds of advert.

use tungsten::core::{Entity, World};
use tungsten::kit::{Perception, Tags};

/// The tag every foe of the town's bears.
pub const TEAM: &str = "team.foe";

/// The `behaviours` entry a foe that remembers him runs.
pub const HUNT: &str = "hunt";

/// Whether `it` is one of them.
#[must_use]
pub fn is_one(world: &World, it: Entity) -> bool {
    world.get::<Tags>(it).is_some_and(|tags| tags.has(TEAM))
}

/// Whether the last look of `holder` holds one of them.
#[must_use]
pub fn in_sight(world: &World, holder: Entity) -> bool {
    let Some(sight) = world.get::<Perception>(holder) else {
        return false;
    };
    let mut tagged = world.query::<(Entity, &Tags)>();
    tagged.any(|(it, tags)| tags.has(TEAM) && sight.sees(it))
}
