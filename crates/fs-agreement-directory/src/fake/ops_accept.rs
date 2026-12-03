//! `accept` of the fake: the checks, the bookings (all or nothing), then ONE transaction with the outbox entry.
//!
//! Pattern: Fake (the operation of the trait as a function on the state) over Specification: the window of the
//! locks is `check_hold_window`; the quantities are booked per key `Key{offer, n}` in ascending order.

use super::ops_decide::forbidden;
use super::state::FakeDesk;
use super::store::Inner;
use crate::agreements_v1::{
    Agreement, AgreementState, BasicValue, Clash, Denied, Error, HoldClaim, Key, OutboxKind,
    Problem, Reference, Result, Revision, Role, Utc, check_hold_window,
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
        let mut a = g.agreement(offer).ok_or(Error::NotFound)?.clone();
        if me.id != a.decider.id {
            return Err(forbidden("agreement.accept", Denied::NotDecider));
        }
        if a.state != AgreementState::Offered {
            return Err(Error::Conflict(Clash::WrongState));
        }
        if a.revision != revision {
            return Err(Error::Conflict(Clash::StaleRevision));
        }
        for (id, reservation, until) in holds {
            let pos = a
                .positions
                .iter_mut()
                .find(|x| x.id == id && x.commitment.provider.id == me.id)
                .ok_or_else(|| Error::Invalid(vec![Problem::Field("holds")]))?;
            pos.commitment.hold = Some(reservation);
            pos.commitment.hold_until = Some(until);
        }
        let missing = a.positions.iter().any(|x| {
            x.role != Role::Return && x.commitment.resource.is_some() && x.commitment.hold.is_none()
        });
        if missing {
            return Err(Error::Invalid(vec![Problem::Field("hold")]));
        }
        check_hold_window(&a, at)?;
        g.book(&a, at)?;
        a.state = AgreementState::Accepted;
        a.id = Reference::parse(&format!("{}/agreement", offer.canonical())).ok();
        a.decided = Some(at);
        let ids = a.positions.iter().map(|p| p.id).collect();
        if let Some(slot) = g.agreement_mut(offer) {
            *slot = a.clone();
        }
        g.push_entry(offer, OutboxKind::Accept, ids);
        Ok(a)
    }
}

impl Inner {
    /// Book the quantity of every position with `satisfies`, in ascending order. ALL or nothing: when one is short,
    /// the keys booked by THIS call are freed and the error names ALL positions that do not fit.
    fn book(&mut self, a: &Agreement, at: Utc) -> Result<()> {
        let mut fresh: Vec<Key> = Vec::new();
        let mut short = Vec::new();
        let mut ps: Vec<_> = a.positions.iter().collect();
        ps.sort_by_key(|p| p.id);
        for p in ps {
            let Some(intent) = &p.commitment.satisfies else {
                continue;
            };
            let key = Key {
                offer: a.offer.clone(),
                position: p.id,
            };
            let was = self.ledger.booked(&key).is_some();
            match self.ledger.commit(intent, &key, &p.commitment.amount, at) {
                Ok(_) if !was => fresh.push(key),
                Ok(_) => {}
                Err(Error::Conflict(Clash::NotEnough { positions })) => short.extend(positions),
                Err(e) => {
                    self.free(&fresh);
                    return Err(e);
                }
            }
        }
        if short.is_empty() {
            return Ok(());
        }
        self.free(&fresh);
        Err(Error::Conflict(Clash::NotEnough { positions: short }))
    }

    fn free(&mut self, keys: &[Key]) {
        for k in keys {
            self.ledger.release(k);
        }
    }
}
