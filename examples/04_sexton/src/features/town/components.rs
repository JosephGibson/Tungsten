//! The town's resource.

use tungsten::core::Vec2;
use tungsten::core::assets::room::PlaceShape;

/// The town's places the run reads, in world pixels: a `World` resource
/// from the town's spawn to the run's end, which gameplay owns.
#[derive(Debug, Clone, PartialEq)]
pub struct Town {
    /// Where a new run's Sexton stands.
    pub start: Vec2,
    /// The gate: the Sexton inside it travels to the site.
    pub gate: PlaceShape,
    /// Where he comes back to from the site: beside the gate, outside it.
    pub gate_return: Vec2,
}
