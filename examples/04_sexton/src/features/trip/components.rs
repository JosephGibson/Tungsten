//! The trip's resource.

use tungsten::core::Vec2;

use super::{SITE, SITES_AT};

/// Where the Sexton is: the room the areas driver has him in, none in
/// town. A `World` resource from the run's start to its end, which
/// gameplay owns, so it never outlives a run as the driver's `current`
/// does; an `AreaChanged`'s `to` sets it, and so does a continue's start.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trip {
    pub room: Option<String>,
}

impl Trip {
    /// The room a save names for the Sexton at `at`: this trip's, unless
    /// the driver has landed him across [`SITES_AT`] and its
    /// `AreaChanged`, sent once the game clock runs, has not reached the
    /// trip yet (the landing's frame, or a pause's length), when the side
    /// he stands on gives it.
    #[must_use]
    pub fn saved_room(&self, at: Vec2) -> Option<String> {
        match (at.x >= SITES_AT.x, &self.room) {
            (true, None) => Some(SITE.to_owned()),
            (false, Some(_)) => None,
            (_, room) => room.clone(),
        }
    }
}
