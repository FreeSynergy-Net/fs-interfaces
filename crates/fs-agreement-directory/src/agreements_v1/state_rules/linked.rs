//! R4: linked reciprocals.
//!
//! Pattern: Specification (pure function).

use crate::agreements_v1::{Position, PositionId, PositionState, Role};

/// Only for a partial cancellation WITH a list. `cancelled` is everything the call cancels (the listed positions
/// and their cascade). Returns the `Active` reciprocals that stay although some of their `for_positions` are
/// cancelled and some are not (`Active` or `Fulfilled`): the call is then `Conflict(Linked)` and changes nothing.
#[must_use]
pub fn linked(positions: &[Position], cancelled: &[PositionId]) -> Vec<PositionId> {
    let gone = |id: &PositionId| {
        cancelled.contains(id)
            || positions
                .iter()
                .any(|p| p.id == *id && matches!(p.state, PositionState::Cancelled(_)))
    };
    positions
        .iter()
        .filter(|p| {
            p.role == Role::Reciprocal
                && p.state == PositionState::Active
                && !cancelled.contains(&p.id)
        })
        .filter(|p| {
            let n = p.for_positions.iter().filter(|id| gone(id)).count();
            n >= 1 && n < p.for_positions.len()
        })
        .map(|p| p.id)
        .collect()
}
