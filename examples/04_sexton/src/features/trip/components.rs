//! The trip's resource.

/// A leg of the trip: out through the town's gate, back through the
/// site's exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    Out,
    Back,
}

/// What the Sexton's place asks of the trip: a `World` resource from the
/// run's start to its end, which gameplay owns. Where he is, the areas
/// driver knows ([`room`](super::room)).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trip {
    /// The leg the place he stands in asks for, as the last step read it:
    /// out inside the gate, back inside the exit.
    pub want: Option<Leg>,
    /// Whether that place has had its answer, a departure or a refusal:
    /// it asks nothing more until he has left it.
    pub asked: bool,
    /// Whether the answer was a leg the driver took: he is on the road
    /// until he stands outside the place.
    pub leaving: bool,
    /// Whether the gate has taken him, the driver not yet: the leg he wants
    /// stays wanted, wherever he steps, until it has its answer.
    pub held: bool,
}
