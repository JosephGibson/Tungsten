//! The Sexton's resource.

use tungsten::core::Entity;

/// The run's Sexton: a `World` resource from the run's start to its end,
/// which gameplay owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sexton {
    pub entity: Entity,
}
