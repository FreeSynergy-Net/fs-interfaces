//! The trait every position rule implements, and the lookup helper they share.
//!
//! Pattern: Strategy - one rule over ALL positions of a draft; it adds the problems it finds, nothing else.

use super::super::{Position, PositionId, Problem};

/// Pattern: Strategy - one rule over ALL positions of a draft; it adds the problems it finds, nothing else.
pub trait Rule: Send + Sync {
    /// Add every problem of this rule to `bad`.
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>);
}

/// The position with this number.
pub(super) fn find(all: &[Position], id: PositionId) -> Option<&Position> {
    all.iter().find(|p| p.id == id)
}
