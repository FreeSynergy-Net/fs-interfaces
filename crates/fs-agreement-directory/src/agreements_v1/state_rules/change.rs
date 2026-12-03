//! What a plan changes, and how a home applies it.
//!
//! Pattern: Command (a plan is a list of small changes; applying is the same everywhere).

use super::derive::derive_state;
use crate::agreements_v1::{Agreement, AgreementState, PositionId, PositionState};

/// One position gets a new state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub position: PositionId,
    pub to: PositionState,
}

/// Apply the changes and derive the state of the agreement again (R7, only after accept). The state of a position
/// is not part of the revision: the revision stays.
pub fn apply(agreement: &mut Agreement, changes: &[Change]) {
    for c in changes {
        if let Some(p) = agreement.positions.iter_mut().find(|p| p.id == c.position) {
            p.state = c.to.clone();
        }
    }
    if matches!(
        agreement.state,
        AgreementState::Accepted | AgreementState::Cancelled | AgreementState::Fulfilled
    ) {
        agreement.state = derive_state(&agreement.positions);
    }
}
