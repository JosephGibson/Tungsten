//! The sim for a game (redo 8.9): the kit's skip, refused while a screen
//! changes or captures, so world time never jumps under a transition or a
//! rebind. A cutscene's `clock` step is the kit's own skip, outside this
//! refusal: it runs wherever its cutscene does, a room change's fade
//! included.

use tungsten_core::{Entity, World};

use crate::kit::sim::{SkipError, Skipped};

/// [`tungsten_kit::sim::skip`] once the screens are idle
/// ([`screens::idle`](crate::screens::idle)): world time to `until`, to the
/// first time a holder of `watch` enters a `wake` band, or to the first of
/// the storyteller's checks that fires and no rule of the game's answers
/// ([`on_firing`](crate::kit::sim::on_firing)), its [`Skipped`] saying which.
///
/// # Errors
///
/// [`SkipError::NotIdle`] while a screen change waits or runs or a rebind
/// captures; else as the kit's skip.
pub fn skip(world: &mut World, until: u64, watch: &[Entity]) -> Result<Skipped, SkipError> {
    if !crate::screens::idle(world) {
        return Err(SkipError::NotIdle);
    }
    crate::kit::sim::skip(world, until, watch)
}

#[cfg(test)]
#[path = "tests/sim.rs"]
mod tests;
