//! The law's data and what an offender carries.

use serde::{Deserialize, Serialize};
use tungsten::kit::Condition;

/// An `edicts` entry: a law of the parish's. While `when` holds, a
/// witness of the law's who sees or is told of the act `act` adds one to
/// the actor's counter `counter`, and a confrontation over it costs the
/// offender each `penance`. Its `name` and `words` are what the annals
/// and the notebook say of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edict {
    pub name: String,
    /// The `acts` entry it forbids.
    pub act: String,
    /// Read with the actor as its subject and the witness as its other.
    pub when: Condition,
    pub counter: String,
    pub penance: Vec<Penance>,
    pub words: EdictWords,
}

/// One cost of a confrontation: `delta` on the offender's simulated
/// `stat`, where they simulate it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Penance {
    pub stat: String,
    pub delta: f64,
}

/// An edict's causes, as a confrontation's event words them: the offence,
/// and how the law came by it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdictWords {
    pub offence: String,
    pub seen: String,
    pub told: String,
}

/// One act judged against an edict: the edict and the counter it
/// counts on, kept beside it so an edict the data has lost since still
/// comes off its counter, the act and the world time the act was made at,
/// whether the law was told of it and not shown it, and the world time of
/// the confrontation that answered it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offence {
    pub edict: String,
    pub counter: String,
    pub act: String,
    pub at: u64,
    pub told: bool,
    pub confronted: Option<u64>,
}

/// What an actor has been judged for, saved with them, oldest first: an
/// act kept here is judged no second time, though the kit sends its
/// witness a second event for it. Their counters follow it: each stands
/// at the offences kept on it that no confrontation has answered.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offences {
    pub kept: Vec<Offence>,
}
