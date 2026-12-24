//! The skills' resource.

use tungsten::kit::Used;

/// Why a skill's press did nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The kit refused the use: its cost unpaid, its cooldown running, no
    /// aim to take.
    Refused(Used),
    /// The forbidden skill with his corruption at its cap: he has nothing
    /// left to give it.
    Lost,
}

impl Why {
    /// The name the parish's words hold the reason under.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Lost => "refused.lost",
            Self::Refused(Used::NoCost) => "refused.no_cost",
            Self::Refused(Used::NotReady) => "refused.not_ready",
            Self::Refused(Used::NoTarget) => "refused.no_target",
            Self::Refused(_) => "refused.other",
        }
    }
}

/// The last press of a skill that did nothing: a `World` resource from
/// the press to the skill's next use or the run's end.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    /// The skill's ability.
    pub what: String,
    /// The skill's fuel, whose window in the HUD shows it.
    pub fuel: String,
    pub why: Why,
    /// The game time of the press, `Time::elapsed`'s.
    pub at: f64,
}
