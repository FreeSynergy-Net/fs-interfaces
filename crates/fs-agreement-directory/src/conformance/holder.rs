//! The holder side of the workflows W1a-W1g, played by the rules: the person who holds locks, his reservation
//! stand-in, and the calls to the desk. WHEN a lock ends is never decided here: that is
//! `state_rules::release_decision`.
//!
//! Pattern: Test helper (a small actor; the workflows are data in the module `fs-market`, this plays them).

use crate::agreements_v1::{
    Agreement, AgreementDesk, AgreementDraft, BasicValue, Decision, Error, HoldClaim, Key,
    LockContext, PersonRef, Position, PositionId, Reference, ReleaseReason, Result, Role, Utc,
    release_decision,
};
use crate::fake::{FakeReservations, LockState};
use crate::sample::build::iri;
use std::sync::Mutex;

pub(crate) struct Holder {
    pub who: PersonRef,
    pub res: FakeReservations,
    mine: Mutex<Vec<Key>>,
}

fn key(offer: &Reference, p: PositionId) -> Key {
    Key {
        offer: offer.clone(),
        position: p,
    }
}

/// Positions with a thing of their own that `who` provides (a Return runs under the lock of its source).
fn held_by<'a>(ps: &'a [Position], who: &'a PersonRef) -> impl Iterator<Item = &'a Position> {
    ps.iter().filter(move |p| {
        p.role != Role::Return
            && p.commitment.resource.is_some()
            && p.commitment.provider.id == who.id
    })
}

impl Holder {
    pub(crate) fn new(who: &PersonRef) -> Self {
        Self {
            who: who.clone(),
            res: FakeReservations::new(),
            mine: Mutex::new(Vec::new()),
        }
    }

    /// `reservation.hold` for ONE position (also one the holder does not provide: a voucher he issued).
    pub(crate) fn hold(&self, offer: &Reference, p: &Position, until: Utc) -> Result<()> {
        let Some(r) = &p.commitment.resource else {
            return Err(Error::NotFound);
        };
        let k = key(offer, p.id);
        self.res.hold(&k, r, until)?;
        self.mine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(k);
        Ok(())
    }

    /// `hold` for every position the holder provides with a thing, and `confirm` at `confirm_at` when it is given
    /// (W1c: `hold+confirm`; W1a only holds, W1b confirms later).
    pub(crate) fn take_all(
        &self,
        a: &Agreement,
        until: Utc,
        confirm_at: Option<Utc>,
    ) -> Result<()> {
        for p in held_by(&a.positions, &self.who) {
            self.hold(&a.offer, p, until)?;
            if let Some(now) = confirm_at {
                self.res.confirm(&key(&a.offer, p.id), now)?;
            }
        }
        Ok(())
    }

    /// W1a: prepare, hold every own position with a thing, offer. A failing hold frees the ones already held with
    /// `NotSent` and discards the outbox entry.
    pub(crate) async fn w1a(
        &self,
        desk: &dyn AgreementDesk,
        draft: &AgreementDraft,
        token: &str,
        until: Utc,
    ) -> Result<Reference> {
        let offer = desk
            .prepare(&iri("https://market.example/"), draft.clone(), token)
            .await?;
        let mut claims: Vec<HoldClaim> = Vec::new();
        for p in held_by(&draft.positions, &self.who) {
            if let Err(e) = self.hold(&offer, p, until) {
                for (id, _, _) in &claims {
                    self.release(&offer, *id, ReleaseReason::NotSent);
                }
                desk.discard(&offer).await?;
                return Err(e);
            }
            claims.push((p.id, hold_ref(&offer, p.id), until));
        }
        desk.offer(&offer, claims).await?;
        Ok(offer)
    }

    /// W1b: confirm ALL own keys (also after a failure); when at least one fails, `cancel(HoldLost)` as a whole.
    /// Answers whether the cancellation was sent.
    pub(crate) async fn w1b(
        &self,
        desk: &dyn AgreementDesk,
        a: &Agreement,
        now: Utc,
    ) -> Result<bool> {
        let keys: Vec<Key> = self
            .mine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .filter(|k| k.offer == a.offer)
            .cloned()
            .collect();
        // ALL are confirmed, also after a failure (bestätigte Sperren schaden nicht).
        let failures: Vec<bool> = keys
            .iter()
            .map(|k| self.res.confirm(k, now).is_err())
            .collect();
        let failed = failures.contains(&true);
        if failed {
            let id = a.id.clone().unwrap_or_else(|| a.offer.clone());
            desk.cancel(&id, None, crate::agreements_v1::CancelReason::HoldLost)
                .await?;
        }
        Ok(failed)
    }

    /// W1e/W1g: for every own key of the agreement ask the shared decision and do what it says. Answers the
    /// decisions.
    pub(crate) fn end_locks(
        &self,
        a: &Agreement,
        ctx: &LockContext,
    ) -> Vec<(PositionId, Decision)> {
        let keys: Vec<Key> = self
            .mine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .filter(|k| k.offer == a.offer)
            .cloned()
            .collect();
        keys.into_iter()
            .map(|k| {
                let d = release_decision(a, k.position, ctx);
                if let Decision::Release(r) = d {
                    let _ = self.res.release(&k, r);
                }
                (k.position, d)
            })
            .collect()
    }

    /// W1e after a rejection, a withdrawal or a replaced version: free every own key at once.
    pub(crate) fn release_all(&self, offer: &Reference, reason: ReleaseReason) {
        let keys = self
            .mine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        for k in keys.iter().filter(|k| k.offer == *offer) {
            let _ = self.res.release(k, reason);
        }
    }

    pub(crate) fn release(&self, offer: &Reference, n: PositionId, reason: ReleaseReason) {
        let _ = self.res.release(&key(offer, n), reason);
    }

    pub(crate) fn state(&self, offer: &Reference, n: PositionId) -> Option<LockState> {
        self.res.state(&key(offer, n))
    }
}

/// The address of the lock in the reservation (the claim names it to the home).
fn hold_ref(offer: &Reference, n: PositionId) -> Reference {
    iri(&format!("{}/holds/{}", offer.canonical(), n.get()))
}
