//! WHERE a cancellation came from: the one place that reads a `CancelReason` (draft 3.3, 3.6 R5, objection, holder rule).
//!
//! Pattern: Strategy - one object per origin behind [`CancelOrigin`] (a party with its actor, a party without, the
//! machine, a cascade, the end of the agreement). A new reason is a new object in `ORIGINS`, not a new `match` at
//! four places.

use super::end_of_lock::CancelCause;
use super::origins::{ByAgreementEnd, ByCascade, ByHoldLost, ByParty, ByPartyActor};
use crate::agreements_v1::{
    Agreement, CancelReason, Error, PersonRef, PositionState, Problem, Result,
};

/// What the rules want to know about the origin of one cancellation.
pub trait CancelOrigin: Send + Sync {
    /// Is `reason` of this origin?
    fn knows(&self, reason: &CancelReason) -> bool;

    /// May a caller of `cancel` send it (else only the home sets it)?
    fn caller_may_send(&self) -> bool;

    /// Only the whole agreement, never a list of positions?
    fn whole_only(&self) -> bool {
        false
    }

    /// Only the sender of the offer (W1b)?
    fn sender_only(&self) -> bool {
        false
    }

    /// What the home stores when `who` sends `reason` (the actor is the caller); `None` = not allowed.
    fn stored(&self, reason: &CancelReason, who: &PersonRef) -> Option<CancelReason> {
        let _ = who;
        Some(reason.clone())
    }

    /// May `who` object to it? `listed` = he named the position (a bare "all" skips what does not say who).
    fn objectable(&self, reason: &CancelReason, who: &PersonRef, listed: bool) -> bool {
        let _ = (reason, who, listed);
        true
    }

    /// A waiver by a party that makes a Return final (its receiver lets the thing stay).
    fn waives_return(&self) -> bool {
        false
    }

    /// Own or foreign, seen from `holder`; `None` = the reason does not say (the caller asks the next source).
    fn cause(&self, reason: &CancelReason, holder: &PersonRef) -> Option<CancelCause> {
        let _ = (reason, holder);
        None
    }
}

static ORIGINS: [&dyn CancelOrigin; 5] = [
    &ByPartyActor,
    &ByParty,
    &ByHoldLost,
    &ByCascade,
    &ByAgreementEnd,
];

/// The origin of a reason. Every reason of this version has one; a future one would be treated like the end of the
/// agreement (home only), never like a party.
#[must_use]
pub fn origin_of(reason: &CancelReason) -> &'static dyn CancelOrigin {
    ORIGINS
        .iter()
        .copied()
        .find(|o| o.knows(reason))
        .unwrap_or(&ByAgreementEnd)
}

/// The reason as the home stores it, or `Invalid(reason)` when `who` may not send it.
///
/// # Errors
/// `Invalid([Field("reason")])`.
pub fn stored_reason(reason: &CancelReason, who: &PersonRef) -> Result<CancelReason> {
    let o = origin_of(reason);
    if !o.caller_may_send() {
        return Err(Error::Invalid(vec![Problem::Field("reason")]));
    }
    o.stored(reason, who)
        .ok_or_else(|| Error::Invalid(vec![Problem::Field("reason")]))
}

/// Was the cancelled position `p` cancelled by its HOLDER (`Own`) or by someone else (`Foreign`), read from the
/// reason the home stored; a cascade follows the position it hangs on. `None` when nothing says (an old `ByParty`,
/// the end of the agreement): the holder's workflow tells then.
#[must_use]
pub fn stored_cause(
    agreement: &Agreement,
    p: &crate::agreements_v1::Position,
    holder: &PersonRef,
) -> Option<CancelCause> {
    let mut state = &p.state;
    for _ in 0..=agreement.positions.len() {
        let PositionState::Cancelled(why) = state else {
            return None;
        };
        if let CancelReason::Cascade(next) = why {
            state = &agreement.position(*next)?.state;
            continue;
        }
        return origin_of(why).cause(why, holder);
    }
    None
}
