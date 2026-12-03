//! R3: the cascade of a cancellation.
//!
//! Pattern: Specification (pure function; fixed point).

use super::protected::is_protected;
use crate::agreements_v1::{Position, PositionId, PositionState};

/// The `Active` positions that fall with `cancelled` (plus the positions already `Cancelled`): all those whose
/// `for_positions` are ALL cancelled, again and again until nothing changes. Empty `for_positions` never cascade,
/// `Fulfilled` does not cascade, a protected position (R3a) is never taken. In the order found.
#[must_use]
pub fn cascade(positions: &[Position], cancelled: &[PositionId]) -> Vec<PositionId> {
    let mut gone: Vec<PositionId> = positions
        .iter()
        .filter(|p| matches!(p.state, PositionState::Cancelled(_)))
        .map(|p| p.id)
        .chain(cancelled.iter().copied())
        .collect();
    let mut found = Vec::new();
    loop {
        let next = positions.iter().find(|p| {
            p.state == PositionState::Active
                && !gone.contains(&p.id)
                && !p.for_positions.is_empty()
                && p.for_positions.iter().all(|f| gone.contains(f))
                && !is_protected(p, positions)
        });
        let Some(p) = next else { return found };
        gone.push(p.id);
        found.push(p.id);
    }
}
