//! `HoldLost` at the home (draft 2.2, K-F3-1, F4c, F4d, R3a): what happens when the earliest unconfirmed lock of the
//! sender runs out before `AcceptAgreement` is delivered.
//!
//! Pattern: Specification (pure function) + Command (a list of [`Change`]s).

use super::change::Change;
use super::hold::min_unconfirmed_hold_until;
use super::protected::unprotected_active;
use crate::agreements_v1::{
    Agreement, AgreementState, CancelReason, PositionId, PositionState, Utc,
};

/// The result: everything not yet delivered is dropped (nothing is `Fulfilled`) and these positions fall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldLostPlan {
    /// Drop ALL not yet delivered entries of the agreement (the accept, and a partial cancellation made before the
    /// delivery: accept comes before cancel). `false` when a position is `Fulfilled`: the outbox delivers accept
    /// and fulfilment first, then the cancellation (F4c).
    pub drop_undelivered: bool,
    /// The positions `CancelAgreement(HoldLost)` names: the ones that fall now and, with `drop_undelivered`, also
    /// every position cancelled before (its own entry was dropped).
    pub announce: Vec<PositionId>,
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
    let deadline = min_unconfirmed_hold_until(&agreement.positions, &agreement.by)?;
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
    let mut announce: Vec<PositionId> = changes.iter().map(|c| c.position).collect();
    if !fulfilled {
        let before = agreement
            .positions
            .iter()
            .filter(|p| matches!(p.state, PositionState::Cancelled(_)))
            .map(|p| p.id);
        announce.extend(before);
        announce.sort();
    }
    Some(HoldLostPlan {
        drop_undelivered: !fulfilled,
        announce,
        changes,
    })
}
