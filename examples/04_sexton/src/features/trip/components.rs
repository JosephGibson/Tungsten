//! The trip's resource.

use tungsten::core::Vec2;

use super::{SITES_AT, YARD};

/// A leg of the trip: out through the town's gate, back through the
/// site's exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    Out,
    Back,
}

/// Where the Sexton is: the room the areas driver has him in, none in
/// town. A `World` resource from the run's start to its end, which
/// gameplay owns, so it never outlives a run as the driver's `current`
/// does; an `AreaChanged`'s `to` sets it, and so does a continue's start.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trip {
    pub room: Option<String>,
    /// The leg the place he stands in asks for, as the last step read it:
    /// out inside the gate, back inside the exit.
    pub want: Option<Leg>,
    /// Whether that place has had its answer, a departure or a refusal:
    /// it asks nothing more until he has left it.
    pub asked: bool,
    /// Whether the answer was a leg the driver took: he is on the road
    /// until he stands outside the place.
    pub leaving: bool,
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
            (true, None) => Some(YARD.to_owned()),
            (false, Some(_)) => None,
            (_, room) => room.clone(),
        }
    }
}
