//! The five origins of a cancellation, one object each.
//!
//! Pattern: Strategy (the objects behind `CancelOrigin`).

use super::cancel_origin::CancelOrigin;
use super::end_of_lock::CancelCause;
use crate::agreements_v1::{CancelReason, PersonRef};

/// A party cancelled and the home knows who (`ByPartyOf`).
pub struct ByPartyActor;

impl CancelOrigin for ByPartyActor {
    fn knows(&self, r: &CancelReason) -> bool {
        matches!(r, CancelReason::ByPartyOf { .. })
    }
    fn caller_may_send(&self) -> bool {
        true
    }
    /// Only as himself: a caller cannot name someone else.
    fn stored(&self, r: &CancelReason, who: &PersonRef) -> Option<CancelReason> {
        matches!(r, CancelReason::ByPartyOf { by, .. } if by.id == who.id).then(|| r.clone())
    }
    fn objectable(&self, r: &CancelReason, who: &PersonRef, _listed: bool) -> bool {
        !matches!(r, CancelReason::ByPartyOf { by, .. } if by.id == who.id)
    }
    fn waives_return(&self) -> bool {
        true
    }
    fn cause(&self, r: &CancelReason, holder: &PersonRef) -> Option<CancelCause> {
        match r {
            CancelReason::ByPartyOf { by, .. } if by.id == holder.id => Some(CancelCause::Own),
            CancelReason::ByPartyOf { .. } => Some(CancelCause::Foreign),
            _ => None,
        }
    }
}

/// A party cancelled, nobody says who (`ByParty`): an old record, or a caller that does not name himself.
pub struct ByParty;

impl CancelOrigin for ByParty {
    fn knows(&self, r: &CancelReason) -> bool {
        matches!(r, CancelReason::ByParty(_))
    }
    fn caller_may_send(&self) -> bool {
        true
    }
    /// The home adds the caller as the actor.
    fn stored(&self, r: &CancelReason, who: &PersonRef) -> Option<CancelReason> {
        let CancelReason::ByParty(text) = r else {
            return None;
        };
        Some(CancelReason::ByPartyOf {
            by: who.clone(),
            reason: text.clone(),
        })
    }
    fn objectable(&self, _r: &CancelReason, _who: &PersonRef, listed: bool) -> bool {
        listed
    }
    fn waives_return(&self) -> bool {
        true
    }
}

/// The promise ran out (`HoldLost`): only the sender sends it, only as a whole, and it is never "own".
pub struct ByHoldLost;

impl CancelOrigin for ByHoldLost {
    fn knows(&self, r: &CancelReason) -> bool {
        matches!(r, CancelReason::HoldLost)
    }
    fn caller_may_send(&self) -> bool {
        true
    }
    fn whole_only(&self) -> bool {
        true
    }
    fn sender_only(&self) -> bool {
        true
    }
    fn cause(&self, _r: &CancelReason, _holder: &PersonRef) -> Option<CancelCause> {
        Some(CancelCause::Foreign)
    }
}

/// A cascade (R3): the home sets it; its cause is the position it hangs on.
pub struct ByCascade;

impl CancelOrigin for ByCascade {
    fn knows(&self, r: &CancelReason) -> bool {
        matches!(r, CancelReason::Cascade(_))
    }
    fn caller_may_send(&self) -> bool {
        false
    }
}

/// A voluntary position that fell with the agreement: the home sets it.
pub struct ByAgreementEnd;

impl CancelOrigin for ByAgreementEnd {
    fn knows(&self, r: &CancelReason) -> bool {
        matches!(r, CancelReason::AgreementCancelled)
    }
    fn caller_may_send(&self) -> bool {
        false
    }
}
