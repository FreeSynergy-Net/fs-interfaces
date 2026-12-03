//! `accept`, `reject` and `withdraw` of the fake: the answers to an offer.
//!
//! Pattern: Fake (the operations of the trait as functions on the state). `accept` is in `ops_accept.rs`.

use super::state::FakeDesk;
use crate::agreements_v1::{
    Agreement, AgreementState, Clash, Denied, Error, MultilineText, Reference, Result,
};

impl FakeDesk {
    pub(crate) fn do_reject(&self, offer: &Reference, _reason: MultilineText) -> Result<Agreement> {
        let me = self.asker("agreement.accept")?.clone();
        let mut g = self.lock();
        let at = g.now();
        let a = g.agreement_mut(offer).ok_or(Error::NotFound)?;
        if me.id != a.decider.id {
            return Err(forbidden("agreement.accept", Denied::NotDecider));
        }
        close(a, AgreementState::Rejected, at)
    }

    pub(crate) fn do_withdraw(&self, offer: &Reference) -> Result<Agreement> {
        let me = self.asker("agreement.offer")?.clone();
        let mut g = self.lock();
        let at = g.now();
        let a = g.agreement_mut(offer).ok_or(Error::NotFound)?;
        if me.id != a.by.id {
            return Err(forbidden("agreement.offer", Denied::NotParty));
        }
        close(a, AgreementState::Withdrawn, at)
    }
}

pub(super) fn forbidden(capability: &'static str, why: Denied) -> Error {
    Error::Forbidden { capability, why }
}

fn close(
    a: &mut Agreement,
    to: AgreementState,
    at: crate::agreements_v1::Utc,
) -> Result<Agreement> {
    if a.state != AgreementState::Offered {
        return Err(Error::Conflict(Clash::WrongState));
    }
    a.state = to;
    a.decided = Some(at);
    Ok(a.clone())
}
