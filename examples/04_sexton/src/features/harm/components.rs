//! Harm's component and resource.

use serde::{Deserialize, Serialize};

/// A starving holder's charge: the world time its hunger was last
/// charged to, the band's entry at first. Saved with its holder, from the
/// band's entry to its exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Starving {
    pub charged: u64,
}

/// The last hit that hurt the Sexton: a `World` resource from his first
/// harm to the run's end.
#[derive(Debug, Clone, PartialEq)]
pub struct LastHarm {
    /// What it took, after his resistances.
    pub amount: f32,
    /// The damage types that landed, by name; none for an untyped hit.
    pub kinds: Vec<String>,
    /// The `kind.*` tag of what dealt it, when its source carries one.
    pub by: Option<String>,
    /// The game time it landed at, `Time::elapsed`'s.
    pub at: f64,
}
