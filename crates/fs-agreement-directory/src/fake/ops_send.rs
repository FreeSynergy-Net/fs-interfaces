//! `prepare` and `offer` of the fake: the sender's side.
//!
//! Pattern: Fake (the operations of the trait as functions on the state; the rules are the shared `check_draft`).

use super::state::FakeDesk;
use super::store::Prepared;
use crate::agreements_v1::{
    Agreement, AgreementDraft, AgreementState, Asserted, Clash, Error, HoldClaim, OutboxState,
    Problem, Reference, Result, Revision, Role, check_draft, check_open_minimum,
};
use fs_proposal_directory::pricing_types::Catalog;

impl FakeDesk {
    pub(crate) fn do_prepare(
        &self,
        home: &Reference,
        draft: AgreementDraft,
        token: &str,
    ) -> Result<Reference> {
        let by = self.asker("agreement.prepare")?.clone();
        let mut g = self.lock();
        if let Some(p) = g
            .prepared
            .iter()
            .find(|p| p.by.id == by.id && p.home == *home && p.token == token)
        {
            return if p.draft == draft {
                Ok(p.draft.offer.clone())
            } else {
                Err(Error::Conflict(Clash::TokenMismatch))
            };
        }
        check_draft(&by, &draft, &Catalog::standard())?;
        let minimum = |i: &Reference| {
            g.minimums
                .iter()
                .find(|(k, _)| k == i)
                .map(|(_, m)| m.clone())
        };
        let low = check_open_minimum(&draft.positions, &minimum);
        if !low.is_empty() {
            return Err(Error::Invalid(low));
        }
        if g.prepared.iter().any(|p| p.draft.offer == draft.offer) {
            return Err(Error::Invalid(vec![Problem::Field("offer")]));
        }
        let offer = draft.offer.clone();
        g.prepared.push(Prepared {
            by,
            home: home.clone(),
            token: token.to_owned(),
            draft,
            outbox: OutboxState::Prepared,
        });
        Ok(offer)
    }

    pub(crate) fn do_offer(&self, offer: &Reference, holds: Vec<HoldClaim>) -> Result<()> {
        let by = self.asker("agreement.offer")?.clone();
        let mut g = self.lock();
        let p = g
            .prepared
            .iter_mut()
            .find(|p| p.draft.offer == *offer && p.by.id == by.id)
            .ok_or(Error::NotFound)?;
        if p.outbox != OutboxState::Prepared {
            return Err(Error::Conflict(Clash::WrongState));
        }
        let mut positions = p.draft.positions.clone();
        for (id, reservation, until) in holds {
            let pos = positions
                .iter_mut()
                .find(|x| x.id == id && x.commitment.provider.id == by.id)
                .ok_or_else(|| Error::Invalid(vec![Problem::Field("holds")]))?;
            pos.commitment.hold = Some(reservation);
            pos.commitment.hold_until = Some(until);
        }
        let missing = positions.iter().any(|x| {
            x.role != Role::Return
                && x.commitment.resource.is_some()
                && x.commitment.provider.id == by.id
                && x.commitment.hold.is_none()
        });
        if missing {
            return Err(Error::Invalid(vec![Problem::Field("hold")]));
        }
        p.outbox = OutboxState::Sent;
        let d = p.draft.clone();
        g.agreements.push(Agreement {
            id: None,
            offer: d.offer,
            revision: Revision(1),
            by,
            decider: d.decider,
            positions,
            adjustments: d.adjustments,
            payment_terms: d.payment_terms,
            state: AgreementState::Offered,
            note: d.note,
            generator: None,
            asserted: Asserted::LocalUnverified,
            decided: None,
            objections: Vec::new(),
        });
        Ok(())
    }
}
