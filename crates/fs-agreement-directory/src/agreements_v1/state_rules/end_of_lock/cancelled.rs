//! Case 1 of R5: the position is `Cancelled`; the holder rule decides how fast the lock ends.
//!
//! Pattern: Strategy (one case of the end of a lock).

use super::super::cancel_origin::stored_cause;
use super::super::holder_rule::holder_of;
use super::decision::{CancelCause, Decision, EndOfLock, LockContext};
use crate::agreements_v1::{Agreement, Position, PositionState, ReleaseReason};

/// Own cancellation (the stored actor is the holder): free at once. Foreign cancellation or `HoldLost`: only after the holder's confirmation
/// (`HolderConfirmed`), because only he knows whether the thing is already gone.
pub struct Cancelled;

impl EndOfLock for Cancelled {
    fn decide(&self, a: &Agreement, p: &Position, ctx: &LockContext) -> Option<Decision> {
        let PositionState::Cancelled(_) = &p.state else {
            return None;
        };
        // The stored actor decides; only when the reason does not say (an old `ByParty`, the end of the agreement)
        // the holder's workflow does.
        let cause = stored_cause(a, p, holder_of(p)).unwrap_or(ctx.cause);
        let own = cause == CancelCause::Own;
        Some(if own {
            Decision::Release(ReleaseReason::PositionCancelled)
        } else if ctx.confirmed {
            Decision::Release(ReleaseReason::HolderConfirmed)
        } else {
            Decision::AwaitConfirmation
        })
    }
}
