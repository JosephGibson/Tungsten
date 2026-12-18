//! The roster's component.

use serde::{Deserialize, Serialize};

/// Who a townsperson is, rolled once and saved with them: a name from the
/// parish's lists, one or two traits, each an effect they carry, and a
/// post, a job of the parish's, or none where the deck ran out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Townsperson {
    pub given: String,
    pub family: String,
    /// Effect IDs, in the order rolled.
    pub traits: Vec<String>,
    /// The post's name: its adverts carry the tag `job.<post>`.
    pub post: Option<String>,
}

impl Townsperson {
    /// The given name, then the family name.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.given, self.family)
    }
}
