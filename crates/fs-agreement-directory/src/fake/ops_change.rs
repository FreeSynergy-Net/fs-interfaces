//! `cancel`, `fulfil` and `object` of the fake: ONLY the calls of the shared state functions (`state_rules`) and
//! the storing of what they plan. No rule of the contract is written here.
//!
//! Pattern: Fake (the operations of the trait as functions on the state) over Specification (the pure plans).

use super::state::FakeDesk;
use crate::agreements_v1::{
    Agreement, BasicValue, CancelReason, Error, MultilineText, Objection, OutboxKind, PersonRef,
    PositionId, Reference, Result, Utc, apply, plan_cancel, plan_fulfil, plan_object,
};

impl FakeDesk {
    pub(crate) fn do_cancel(
        &self,
        id: &Reference,
        positions: Option<&[PositionId]>,
        reason: &CancelReason,
    ) -> Result<Agreement> {
        let me = self.asker("agreement.cancel")?.clone();
        let mut g = self.lock();
        let a = g.agreement_by_id_mut(id).ok_or(Error::NotFound)?;
        let changes = plan_cancel(a, &me, positions, reason)?;
        apply(a, &changes);
        let (offer, done) = (a.offer.clone(), a.clone());
        // R9: step 3 is the transaction (states + outbox), step 4 frees the bookings; a crash in between is cleaned
        // at the next start (draft 2.4).
        let ids: Vec<PositionId> = changes.iter().map(|c| c.position).collect();
        if !ids.is_empty() {
            g.push_entry(&offer, OutboxKind::Cancel(reason.clone()), ids.clone());
            if std::mem::take(&mut g.crash_before_release) {
                return Ok(done);
            }
            g.release_bookings(&offer, &ids);
        }
        Ok(done)
    }

    pub(crate) fn do_fulfil(
        &self,
        id: &Reference,
        positions: &[PositionId],
        evidence: Option<&Reference>,
    ) -> Result<Agreement> {
        let me = self.asker("agreement.fulfil")?.clone();
        let mut g = self.lock();
        let a = g.agreement_by_id_mut(id).ok_or(Error::NotFound)?;
        let changes = plan_fulfil(a, &me, positions, evidence)?;
        apply(a, &changes);
        let (offer, done) = (a.offer.clone(), a.clone());
        if !changes.is_empty() {
            let ids = changes.iter().map(|c| c.position).collect();
            g.push_entry(&offer, OutboxKind::Fulfil, ids);
        }
        Ok(done)
    }

    pub(crate) fn do_object(
        &self,
        id: &Reference,
        positions: Option<&[PositionId]>,
        reason: &MultilineText,
    ) -> Result<Vec<Objection>> {
        let me = self.asker("agreement.object")?.clone();
        let mut g = self.lock();
        let at = g.now();
        let a = g.agreement_by_id_mut(id).ok_or(Error::NotFound)?;
        let targets = plan_object(a, &me, positions)?;
        let made = targets
            .into_iter()
            .map(|p| objection(a, &me, p, reason, at))
            .collect::<Vec<_>>();
        a.objections.extend(made.iter().cloned());
        Ok(made)
    }
}

/// The `Flag` activity of an objection gets its own address below the agreement.
fn objection(
    a: &Agreement,
    by: &PersonRef,
    position: PositionId,
    reason: &MultilineText,
    at: Utc,
) -> Objection {
    let n = a.objections.len() + 1;
    let flag = Reference::parse(&format!("{}/flags/{n}", a.offer.canonical()))
        .unwrap_or_else(|_| a.offer.clone());
    Objection {
        id: flag,
        position,
        by: by.clone(),
        reason: reason.clone(),
        at,
        ticket: None,
    }
}
