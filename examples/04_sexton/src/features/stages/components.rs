//! The stages' resource.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// What [`answer`](super::answer) has answered, saved with the run: the
/// bands it has seen entered and not left, each by its holder's save ID,
/// its stat and its index; the engine's silence while it lasts; and the
/// dusk of the last night the lamps' going dark was recorded for.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stages {
    pub held: BTreeSet<(u64, String, usize)>,
    pub silent: Option<Silent>,
    pub dark: Option<u64>,
}

/// The engine's silence: the world time it began at and its `engine`
/// event, which each night's `lamps` event cites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Silent {
    pub since: u64,
    pub event: u32,
}
