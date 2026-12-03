//! `HoldLost` at the home (draft 2.2, K-F3-1, F4c, F4d, R3a): what happens when the earliest unconfirmed lock of the
//! sender runs out before `AcceptAgreement` is delivered.
//!
//! Pattern: Specification (pure function) + Command (a list of [`Change`]s).

use super::change::Change;
use super::hold::min_unconfirmed_hold_until;
use super::protected::unprotected_active;
use crate::agreements_v1::{Agreement, AgreementState, CancelReason, PositionState, Utc};

/// The result: the undelivered `AcceptAgreement` is dropped (nothing is `Fulfilled`) and these positions fall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldLostPlan {
    /// Drop the not yet delivered `AcceptAgreement`. `false` when a position is `Fulfilled`: the outbox delivers
    /// accept and fulfilment first, then the cancellation (F4c).
    pub drop_accept: bool,
    /// ALL `Active` positions that are not protected (R3a), at once; never a part.
    pub changes: Vec<Change>,
}

/// `None` = nothing to do: accept already delivered (the deadline is gone, W1b decides), no unconfirmed lock of
/// the sender (no deadline, B-3), the deadline not reached, or nothing left to cancel.
#[must_use]
pub fn plan_hold_lost(
    agreement: &Agreement,
    now: Utc,
    accept_delivered: bool,
) -> Option<HoldLostPlan> {
    if accept_delivered || agreement.state != AgreementState::Accepted {
        return None;
    }
    let deadline = min_unconfirmed_hold_until(&agreement.positions, &agreement.by, &[])?;
    if now < deadline {
        return None;
    }
    let changes: Vec<Change> = unprotected_active(&agreement.positions)
        .into_iter()
        .map(|position| Change {
            position,
            to: PositionState::Cancelled(CancelReason::HoldLost),
        })
        .collect();
    if changes.is_empty() {
        return None;
    }
    let fulfilled = agreement
        .positions
        .iter()
        .any(|p| matches!(p.state, PositionState::Fulfilled { .. }));
    Some(HoldLostPlan {
        drop_accept: !fulfilled,
        changes,
    })
}
