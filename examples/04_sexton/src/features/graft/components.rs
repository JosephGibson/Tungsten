//! The grafts' components, saved.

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
