//! The stages' resource.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::features::people::Townsperson;

/// What [`answer`](super::answer) has answered, saved with the run: the
/// bands it has seen entered and not left, each by its holder's save ID,
/// its stat and its index; the engine's silence while it lasts; the
/// dusk of the last night the lamps' going dark was recorded for; the
/// turned who have gone out by the gate, oldest first, each until his arm
/// ends them; and the last day he met any of those at the site, with how many
/// have stood there since it was drawn, the fallen too.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stages {
    pub held: BTreeSet<(u64, String, usize)>,
    pub silent: Option<Silent>,
    pub dark: Option<u64>,
    #[serde(default)]
    pub lost: Vec<Lost>,
    #[serde(default)]
    pub met: (u32, usize),
}

/// One gone out by the gate: who they were, by the save ID they had in the
/// town, and the day whose site they last stood in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lost {
    pub id: u64,
    pub who: Townsperson,
    pub met: Option<u32>,
}

/// The engine's silence: the world time it began at and its `engine`
/// event, which each night's `lamps` event cites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Silent {
    pub since: u64,
    pub event: u32,
}
