//! The annals' resource and what an event holds.

use serde::{Deserialize, Serialize};

/// What went wrong, one of the nine kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Death,
    Stage,
    Engine,
    Lamps,
    Edict,
    Confrontation,
    Fuel,
    /// What the Sexton learned that somebody else did.
    Act,
    /// The law's purge, called and ended.
    Purge,
}

impl Kind {
    /// Every kind, in the order the probe counts them.
    pub const ALL: [Kind; 9] = [
        Kind::Death,
        Kind::Stage,
        Kind::Engine,
        Kind::Lamps,
        Kind::Edict,
        Kind::Confrontation,
        Kind::Fuel,
        Kind::Act,
        Kind::Purge,
    ];

    /// The kind as data and the truth log write it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Death => "death",
            Kind::Stage => "stage",
            Kind::Engine => "engine",
            Kind::Lamps => "lamps",
            Kind::Edict => "edict",
            Kind::Confrontation => "confrontation",
            Kind::Fuel => "fuel",
            Kind::Act => "act",
            Kind::Purge => "purge",
        }
    }
}

/// Who or what an event is about: a name, a townsperson's rolled one or
/// the parish's word for the Sexton, the engine or the lamps, and the save
/// ID of the one named, where it has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub name: String,
    pub id: Option<u64>,
}

/// One cause of an event, in the parish's words: what it was, how much of
/// it where it has an amount (a line's rate an hour, a delta's size, a
/// count), and the event it cites where it is one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cause {
    pub word: String,
    pub amount: Option<f64>,
    pub event: Option<u32>,
}

impl Cause {
    /// A cause with no amount.
    #[must_use]
    pub fn word(word: impl Into<String>) -> Self {
        Self {
            word: word.into(),
            amount: None,
            event: None,
        }
    }

    /// A cause and how much of it.
    #[must_use]
    pub fn amount(word: impl Into<String>, amount: f64) -> Self {
        Self {
            word: word.into(),
            amount: Some(amount),
            event: None,
        }
    }
}

/// The act an event raised or was raised by: its ID and the world time
/// the act was made at, which is later than its event's for a crossing
/// slept through.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActRef {
    pub id: String,
    pub at: u64,
}

/// How an event reached the Sexton.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    Felt,
    Saw,
    Told,
}

impl How {
    /// The way as data and the truth log write it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            How::Felt => "felt",
            How::Saw => "saw",
            How::Told => "told",
        }
    }
}

/// When an event reached him, and how.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reach {
    pub at: u64,
    pub how: How,
}

/// One thing that went wrong: its number, from 1, its world time, its
/// kind, who it is about, what happened as a key of the parish's words
/// (`corruption.1`, `engine.silent`, `food.1`, `death`), why, whether
/// anyone may tell of it, the act beside it and whether it has reached
/// the Sexton.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub id: u32,
    pub at: u64,
    pub kind: Kind,
    pub subject: Subject,
    pub detail: String,
    /// Never empty.
    pub causes: Vec<Cause>,
    pub public: bool,
    pub act: Option<ActRef>,
    pub reach: Option<Reach>,
}

/// An event before the annals number it.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    pub at: u64,
    pub kind: Kind,
    pub subject: Subject,
    pub detail: String,
    pub causes: Vec<Cause>,
    pub public: bool,
    pub act: Option<ActRef>,
}

/// The truth of what went wrong in a run, saved with it: every event, in
/// the order recorded, an event's `id` its place from 1.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Annals {
    pub events: Vec<Event>,
}

impl Annals {
    /// The event numbered `id`.
    #[must_use]
    pub fn event(&self, id: u32) -> Option<&Event> {
        self.events.get((id as usize).checked_sub(1)?)
    }

    /// The events of `kind`, oldest first.
    pub fn of(&self, kind: Kind) -> impl Iterator<Item = &Event> {
        self.events.iter().filter(move |event| event.kind == kind)
    }
}
