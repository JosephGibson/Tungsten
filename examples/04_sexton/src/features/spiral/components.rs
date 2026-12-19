//! The spiral's resource.

use serde::{Deserialize, Serialize};

/// The spiral's state, saved with the run: the last dawn the reckoning
/// closed, what that dawn added and the storyteller's last firing
/// enacted.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spiral {
    /// The world time of the last dawn reckoned; `None` until a run's
    /// first step, which counts its dawns from the one before it.
    pub reckoned: Option<u64>,
    /// What the last dawn added.
    pub last: Option<Reckoning>,
    /// The check's world time of the storyteller's last firing enacted: a
    /// check fires one event at most, so a later firing is a later time.
    #[serde(default)]
    pub handled: Option<u64>,
}

/// One dawn's reckoning: the day it opened, counted from 1, the hours
/// the engine was silent up to it, the turned bodies standing and what
/// the district's discord took for the two.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reckoning {
    pub day: u32,
    pub silent_hours: f64,
    pub turned: u32,
    pub delta: f64,
}
