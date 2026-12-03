//! `accept`, `reject` and `withdraw` of the fake: the answers to an offer.
//!
//! Pattern: Fake (the operations of the trait as functions on the state). Not here: the lock arithmetic of
//! accept (`HoldExpired`, quantities): the fake has no clock for locks and no proposals (M1c-2b).

use super::state::FakeDesk;
use crate::agreements_v1::{
    Agreement, AgreementState, BasicValue, Clash, Denied, Error, HoldClaim, MultilineText, Problem,
    Reference, Result, Revision, Role,
};

impl FakeDesk {
    pub(crate) fn do_accept(
        &self,
        offer: &Reference,
        revision: Revision,
        holds: Vec<HoldClaim>,
    ) -> Result<Agreement> {
        let me = self.asker("agreement.accept")?.clone();
        let mut g = self.lock();
        let at = g.now();
        let a = g.agreement_mut(offer).ok_or(Error::NotFound)?;
        if me.id != a.decider.id {
            return Err(forbidden("agreement.accept", Denied::NotDecider));
        }
        if a.state != AgreementState::Offered {
            return Err(Error::Conflict(Clash::WrongState));
        }
        if a.revision != revision {
            return Err(Error::Conflict(Clash::StaleRevision));
        }
        let mut positions = a.positions.clone();
        for (id, reservation, until) in holds {
            let pos = positions
                .iter_mut()
                .find(|x| x.id == id && x.commitment.provider.id == me.id)
                .ok_or_else(|| Error::Invalid(vec![Problem::Field("holds")]))?;
            pos.commitment.hold = Some(reservation);
            pos.commitment.hold_until = Some(until);
        }
        let missing = positions.iter().any(|x| {
            x.role != Role::Return && x.commitment.resource.is_some() && x.commitment.hold.is_none()
        });
        if missing {
            return Err(Error::Invalid(vec![Problem::Field("hold")]));
        }
        a.positions = positions;
        a.state = AgreementState::Accepted;
        a.id = Reference::parse(&format!("{}/agreement", offer.canonical())).ok();
        a.decided = Some(at);
        Ok(a.clone())
    }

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

fn forbidden(capability: &'static str, why: Denied) -> Error {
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
