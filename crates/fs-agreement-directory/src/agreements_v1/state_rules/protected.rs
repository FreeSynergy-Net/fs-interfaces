//! R3a: protected positions.
//!
//! Pattern: Specification (pure function).

use crate::agreements_v1::{Position, PositionState, Role};

/// A Reciprocal, Return or Security position is protected as soon as one position in its `for_positions` is
/// `Fulfilled`. No machine (cascade, `cancel(id, None)`, `HoldLost`) ends it; only `Fulfilled` or the explicit
/// partial cancellation of its receiver. Voluntary and Primary are never protected.
#[must_use]
pub fn is_protected(pos: &Position, all: &[Position]) -> bool {
    matches!(pos.role, Role::Reciprocal | Role::Return | Role::Security)
        && pos.for_positions.iter().any(|id| {
            all.iter()
                .any(|p| p.id == *id && matches!(p.state, PositionState::Fulfilled { .. }))
        })
}
