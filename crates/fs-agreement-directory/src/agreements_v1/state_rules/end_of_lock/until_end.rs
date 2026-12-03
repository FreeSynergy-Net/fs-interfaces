//! Case 4 of R5 (catch-all): a `Fulfilled` position that no other case holds: free at the end of its time.
//!
//! Pattern: Strategy (one case of the end of a lock).

use super::decision::{Decision, EndOfLock, LockContext};
use crate::agreements_v1::{Agreement, Position, PositionState, ReleaseReason, TimeSpec, Utc};

/// Free at `time.end`; without an end, or when it is past, at once. An end that is not an instant (a day, a span
/// after an event) cannot be compared without a guess: `Keep` (open question in the report).
pub struct UntilEnd;

impl EndOfLock for UntilEnd {
    fn decide(&self, _a: &Agreement, p: &Position, ctx: &LockContext) -> Option<Decision> {
        if !matches!(p.state, PositionState::Fulfilled { .. }) {
            return None;
        }
        let Some(end) = p.commitment.time.as_ref().and_then(|t| t.end.as_ref()) else {
            return Some(Decision::Release(ReleaseReason::Fulfilled));
        };
        let TimeSpec::At(at) = end else {
            return Some(Decision::Keep);
        };
        let end = Utc::from_millis(at.as_chrono().timestamp_millis());
        Some(if end <= ctx.now {
            Decision::Release(ReleaseReason::Fulfilled)
        } else {
            Decision::At(end)
        })
    }
}
