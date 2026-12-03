//! R7: the state of an accepted agreement is derived from its positions.
//!
//! Pattern: Specification (pure function) - Voluntary never counts.

use crate::agreements_v1::{AgreementState, Position, PositionState, Role};

/// The state of an AFTER-accept agreement: `Accepted` while a not voluntary position is `Active`; otherwise
/// `Fulfilled` when at least one of them is `Fulfilled`, else `Cancelled`. A voluntary position never blocks
/// `Fulfilled` and never makes one. No not voluntary position at all (cannot be drafted, R1) stays `Accepted`.
#[must_use]
pub fn derive_state(positions: &[Position]) -> AgreementState {
    let mut any = false;
    let mut fulfilled = false;
    for p in positions.iter().filter(|p| p.role != Role::Voluntary) {
        any = true;
        match &p.state {
            PositionState::Active => return AgreementState::Accepted,
            PositionState::Fulfilled { .. } => fulfilled = true,
            PositionState::Cancelled(_) => {}
        }
    }
    match (any, fulfilled) {
        (false, _) => AgreementState::Accepted,
        (true, true) => AgreementState::Fulfilled,
        (true, false) => AgreementState::Cancelled,
    }
}
