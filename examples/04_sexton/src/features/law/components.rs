//! The law's data and what an offender carries.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tungsten::kit::Condition;

/// An `edicts` entry: a law of the parish's. While it is in force and `when`
/// holds, a witness of the law's who sees or is told of the act `act` has it
/// judged: one more on the actor's counter `counter`, `heresy` more of what
/// stands against them, and each `penance` at the confrontation over it. Its
/// `name` and `words` are what the annals and the notebook say of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edict {
    pub name: String,
    /// The `acts` entry it forbids.
    pub act: String,
    /// What narrows it, read with the actor as its subject and the witness
    /// as its other; nothing, left out.
    #[serde(default)]
    pub when: Option<Condition>,
    /// What makes whoever it holds of the doer of `act`, once somebody sees
    /// them: for an edict on how one is and not on what one does.
    #[serde(default)]
    pub state: Option<Condition>,
    /// The hours in which it is one offence, however often it is done.
    #[serde(default)]
    pub every: Option<f64>,
    pub counter: String,
    pub heresy: i64,
    pub penance: Vec<Penance>,
    #[serde(default)]
    pub licence: Option<Licence>,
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

/// What leave to do what an edict forbids costs in favour, and its hours.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Licence {
    pub favour: i64,
    pub hours: f64,
}

/// A licence of the Sexton's: the edict it is for, and the world times it runs
/// from and ends at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Licensed {
    pub edict: String,
    pub from: u64,
    pub until: u64,
}

/// The licences the Sexton bought, saved with him, oldest first: each for as
/// long after its end as anyone may tell the law of what he did by it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Licences(pub Vec<Licensed>);

/// What an edict is called: what it `forbids`, a line of its own; the
/// `offence` in the few words a sentence takes; and how the law came by it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdictWords {
    pub forbids: String,
    pub offence: String,
    pub seen: String,
    pub told: String,
}

/// One act judged against an edict: the edict and the counter it
/// counts on, kept beside it so an edict the data has lost since still
/// comes off its counter, the act and the world time the act was made at,
/// whether the law was told of it and not shown it, and `by` whom, and the
/// world time it was answered at, by a confrontation or as its edict was
/// lifted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offence {
    pub edict: String,
    pub counter: String,
    pub act: String,
    pub at: u64,
    pub told: bool,
    #[serde(default)]
    pub by: Option<String>,
    pub answered: Option<u64>,
}

/// An act one saw or was told of: its number in the kit's records, the act,
/// the save ID of who did it, the world time it was made at, and whether they
/// have `told` the law since.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownAct {
    pub number: u64,
    pub act: String,
    pub by: u64,
    pub at: u64,
    pub told: bool,
}

/// What a townsperson, or the Sexton, knows of what others did, saved with
/// them: the `acts` the kit keeps of them, by number.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    pub acts: Vec<KnownAct>,
    /// When they last told the law of an act they made up.
    #[serde(default)]
    pub lied: Option<u64>,
    /// Where they last saw the Sexton.
    #[serde(default)]
    pub saw: Option<[f32; 2]>,
    /// By a kind thing the Sexton did, when a sight of it last won something of
    /// a townsperson's opinion.
    #[serde(default)]
    pub kind: BTreeMap<String, u64>,
}

/// Something the Sexton did: the act and the world time he did it at, and
/// `of` whom, in words, where it was done to somebody or to what is theirs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deed {
    pub act: String,
    pub at: u64,
    pub of: Option<String>,
}

/// What the Sexton has done that some edict names, whoever saw it and
/// whether or not it was in force, oldest first: saved with him, since he
/// knows it when nobody else does.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Deeds(pub Vec<Deed>);

/// What the Sexton told the Prior of his [`Deeds`], saved with him.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Confession {
    /// What he confessed, oldest first, each for as long as anyone may still
    /// tell the law of it, which judges it no more.
    pub confessed: Vec<Deed>,
    /// The last day he answered for anything.
    pub last: Shrift,
}

/// One day of his before the Prior, the run's `day`: what he `held` back,
/// whether that was `known`, and whether he was absolved.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shrift {
    pub day: u32,
    pub held: Vec<Deed>,
    pub known: bool,
    pub absolved: bool,
}

/// On the Prior: the hours of the day he stands beside the engine, `from` up
/// to `to`, and how far off it, in pixels of the ground.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prior {
    pub from: f64,
    pub to: f64,
    pub by: [f32; 2],
}

/// What an actor has been judged for, saved with them, oldest first: an
/// act kept here is judged no second time, though the kit sends its
/// witness a second event for it. Their counters follow it: each stands
/// at the offences kept on it that nothing has answered.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offences {
    pub kept: Vec<Offence>,
    /// When the act of each edict's `state` was last made of them, seen by
    /// whomever, by the edict.
    #[serde(default)]
    pub made: BTreeMap<String, u64>,
    /// When a confrontation last answered one: the kit may send a second
    /// witnessing of it.
    #[serde(default)]
    pub confronted: Option<u64>,
    /// The last time the stocks held them.
    #[serde(default)]
    pub stay: Option<Stay>,
}

/// A stay in the stocks: the world time it began at and the one it ended at,
/// or will.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stay {
    pub from: u64,
    pub until: u64,
}

/// Where the law last knew an offender to be, saved with them: the place, the
/// world time it knew them there, by a sight of its own or by the act it was
/// told of, and whether a Warden has stood there since.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sought {
    pub point: [f32; 2],
    pub at: u64,
    pub searched: bool,
}

/// One the stocks hold until world time `until`, saved with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    pub until: u64,
}
