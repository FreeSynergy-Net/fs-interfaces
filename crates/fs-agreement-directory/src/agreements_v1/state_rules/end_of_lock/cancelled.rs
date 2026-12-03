//! Case 1 of R5: the position is `Cancelled`; the holder rule decides how fast the lock ends.
//!
//! Pattern: Strategy (one case of the end of a lock).

use super::decision::{CancelCause, Decision, EndOfLock, LockContext};
use crate::agreements_v1::{Agreement, CancelReason, Position, PositionState, ReleaseReason};

/// Own cancellation: free at once. Foreign cancellation or `HoldLost`: only after the holder's confirmation
/// (`HolderConfirmed`), because only he knows whether the thing is already gone.
pub struct Cancelled;

impl EndOfLock for Cancelled {
    fn decide(&self, _a: &Agreement, p: &Position, ctx: &LockContext) -> Option<Decision> {
        let PositionState::Cancelled(why) = &p.state else {
            return None;
        };
        let own = ctx.cause == CancelCause::Own && !matches!(why, CancelReason::HoldLost);
        Some(if own {
            Decision::Release(ReleaseReason::PositionCancelled)
        } else if ctx.confirmed {
            Decision::Release(ReleaseReason::HolderConfirmed)
        } else {
            Decision::AwaitConfirmation
        })
    }
}
