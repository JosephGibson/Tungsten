//! The skills' component, saved, and their resource.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tungsten::kit::Used;

/// The skills he set, by their slots: a component on him from the first he
/// sets; a slot it does not name holds its first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Chosen(pub BTreeMap<String, String>);

/// The last press of a skill that did nothing: a `World` resource from
/// the press to the skill's next use or the run's end.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    /// The skill's ability.
    pub what: String,
    /// The skill's fuel, whose window in the HUD shows it.
    pub fuel: String,
    /// The kit's answer to it. One blocked by no graft's tag is a
    /// forbidden skill's, with his corruption at its cap: he has nothing
    /// left to give it.
    pub why: Used,
    /// The tag that blocked it, a graft's part's as `hot.arm_right`.
    pub tag: Option<String>,
    /// The game time of the press, `Time::elapsed`'s.
    pub at: f64,
}

impl Refusal {
    /// The name the parish's words hold its reason under.
    #[must_use]
    pub fn word(&self) -> &'static str {
        let by = |of: &str| self.tag.as_deref().is_some_and(|tag| tag.starts_with(of));
        match self.why {
            Used::Blocked if by("hot.") => "refused.hot",
            Used::Blocked if by("open.") => "refused.open",
            Used::Blocked if by("gone.") => "refused.gone",
            Used::Blocked => "refused.lost",
            Used::NoCost => "refused.no_cost",
            Used::NotReady => "refused.not_ready",
            Used::NoTarget => "refused.no_target",
            _ => "refused.other",
        }
    }
}
