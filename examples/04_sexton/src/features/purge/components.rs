//! The purge's resource.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// The run's purge, saved with it: the one called, the one that burns, and
/// what today's eyes and fires have had of the marked.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Purge {
    /// The one called, which has not come.
    pub called: Option<Call>,
    /// The one that burns.
    pub burning: Option<Burning>,
    /// The day the next two are of.
    pub day: u32,
    /// The save IDs of the marked one of the law's or a Censer has seen, the
    /// Sexton's until he goes elsewhere.
    pub seen: BTreeSet<u64>,
    /// How many half seconds of the fire each of them has taken.
    pub hits: BTreeMap<u64, u32>,
    /// The day of the last site drawn for two of its own.
    pub outside: u32,
}

/// A purge the law has called.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    /// The call's number in the annals.
    pub event: u32,
    /// The world time it comes at, at the soonest.
    pub due: u64,
}

/// A purge that burns, and its account so far: what the fire took, the
/// bodies by their save IDs.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Burning {
    /// Its call's number in the annals.
    pub event: u32,
    /// The world time its Censers go at, whatever is left.
    pub until: u64,
    /// The cells of blight.
    pub cells: u32,
    pub turned: BTreeSet<u64>,
    pub marked: BTreeSet<u64>,
    /// The steps since hours that are to be skipped have overtaken it, in
    /// which what is left burns with nobody to walk there; 0 before that.
    pub settles: u32,
}
