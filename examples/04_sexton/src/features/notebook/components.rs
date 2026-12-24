//! The notebook's resource and what an entry holds.

use serde::{Deserialize, Serialize};

use crate::features::annals::How;

/// One event that reached the Sexton: its number in the annals, the world
/// time it reached him, how, who told him, where a townsperson did, and
/// whether it has stood on the notebook's glass, which none has in a save
/// from before that was kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub event: u32,
    pub at: u64,
    pub how: How,
    pub by: Option<String>,
    #[serde(default)]
    pub read: bool,
}

/// The body a death left: the death's event, the ground point its hit
/// landed at and, once the body lies there, the body's save ID; kept
/// until the death has reached him, so the sight of that body, wherever
/// it is carried, is the sight of that death.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lying {
    pub event: u32,
    pub at: [f32; 2],
    #[serde(default)]
    pub body: Option<u64>,
}

/// What the Sexton knows of what went wrong, saved with the run: one
/// entry an event that reached him, in the order they did. An event with
/// no entry has not reached him. With them, the bodies whose deaths have
/// not, and the save ID of the one whose meeting with him has told him
/// its one thing, while that meeting lasts, so a load inside it tells no
/// second.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notebook {
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub lying: Vec<Lying>,
    #[serde(default)]
    pub meeting: Option<u64>,
}

impl Notebook {
    /// The entry of the event numbered `event`.
    #[must_use]
    pub fn entry(&self, event: u32) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.event == event)
    }
}
