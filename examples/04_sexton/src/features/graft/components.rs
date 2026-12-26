//! The grafts' components, both saved.

use serde::{Deserialize, Serialize};

/// Who a body was, kept on it from the step it lies there: a townsperson by
/// name, post and traits; a stranger by one trait alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Donor {
    pub name: Option<String>,
    pub post: Option<String>,
    /// Effect IDs, as [`Townsperson`](crate::features::people::Townsperson)
    /// holds them: each is the tag `trait.<id>` to its graft's affixes.
    pub traits: Vec<String>,
}

/// What is done on the slab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deed {
    /// The graft of this uid put on at a slot, for the flesh or the graft
    /// that is there.
    Wear { slot: String, graft: u32 },
    /// The graft at a slot taken off, with nothing in its place.
    TakeOff { slot: String },
    /// A worn graft made whole.
    Mend { slot: String },
    /// The body of this save ID rendered into its graft.
    Render { body: u64 },
}

/// The deed begun on the slab, on the Sexton until its last hour: what a
/// waking or a load leaves of it is still to do.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub deed: Deed,
    /// World hours left.
    pub left: f64,
    /// Whether he lies down to it at the next free frame.
    #[serde(skip)]
    pub on: bool,
}

impl Operation {
    /// The slot that lies open for it: the one a graft goes on or comes off.
    #[must_use]
    pub fn slot(&self) -> Option<&str> {
        match &self.deed {
            Deed::Wear { slot, .. } | Deed::TakeOff { slot } => Some(slot),
            Deed::Mend { .. } | Deed::Render { .. } => None,
        }
    }
}
