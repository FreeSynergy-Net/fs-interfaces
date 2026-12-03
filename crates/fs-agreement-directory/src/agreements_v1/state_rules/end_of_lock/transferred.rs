//! Case 2 of R5: a `Fulfilled` `Transfer` (the thing is gone).
//!
//! Pattern: Strategy (one case of the end of a lock).

use super::decision::{Decision, EndOfLock, LockContext};
use crate::agreements_v1::{Action, Agreement, Position, PositionState, ReleaseReason};

pub struct Transferred;

impl EndOfLock for Transferred {
    fn decide(&self, _a: &Agreement, p: &Position, _ctx: &LockContext) -> Option<Decision> {
        (matches!(p.state, PositionState::Fulfilled { .. })
            && p.commitment.action == Action::Transfer)
            .then_some(Decision::Release(ReleaseReason::Fulfilled))
    }
}
