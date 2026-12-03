//! Case 3 of R5: a `Fulfilled` position with a Return (custody, thing as security): the lock waits for the Return.
//!
//! Pattern: Strategy (one case of the end of a lock).

use super::decision::{Decision, EndOfLock, LockContext};
use crate::agreements_v1::{Agreement, CancelReason, Position, PositionState, ReleaseReason, Role};

/// Ends when every Return of the position is final: `Fulfilled` (it came back) or `Cancelled(ByParty)` (its
/// receiver waived, the thing stays with the borrower). Until then `Keep`.
pub struct ReturnFinal;

impl EndOfLock for ReturnFinal {
    fn decide(&self, a: &Agreement, p: &Position, _ctx: &LockContext) -> Option<Decision> {
        if !matches!(p.state, PositionState::Fulfilled { .. }) {
            return None;
        }
        let mut returns = a
            .positions
            .iter()
            .filter(|r| r.role == Role::Return && r.for_positions.contains(&p.id))
            .peekable();
        returns.peek()?;
        let all_final = returns.all(|r| {
            matches!(
                r.state,
                PositionState::Fulfilled { .. }
                    | PositionState::Cancelled(CancelReason::ByParty(_))
            )
        });
        Some(if all_final {
            Decision::Release(ReleaseReason::Fulfilled)
        } else {
            Decision::Keep
        })
    }
}
