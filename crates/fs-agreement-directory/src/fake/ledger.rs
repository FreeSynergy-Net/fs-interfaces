//! The quantity ledger of the fake: what `IntentQuantity` books per key.
//!
//! Pattern: Fake (test double) behind the capability object `IntentQuantity`. The fake has no proposals: the capacity
//! of an intent is told to it (`set_capacity`); an intent without a capacity has no limit.

use super::state::FakeDesk;
use super::store::Inner;
use crate::agreements_v1::{Clash, Error, Key, Measure, Problem, Reference, Result, Utc};
use async_trait::async_trait;
use fs_proposal_directory::proposals_v1::{Booked, IntentQuantity};
use std::cmp::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

/// The bookings and the capacities.
#[derive(Default)]
pub(crate) struct Ledger {
    capacities: Vec<(Reference, Measure)>,
    booked: Vec<Booked>,
}

impl Ledger {
    pub(crate) fn set_capacity(&mut self, intent: Reference, capacity: Measure) {
        self.capacities.retain(|(i, _)| *i != intent);
        self.capacities.push((intent, capacity));
    }

    /// Book; the second call with the same key and values is a success, other values `HoldMismatch`,
    /// not enough left `NotEnough` with this key's position.
    pub(crate) fn commit(
        &mut self,
        intent: &Reference,
        key: &Key,
        amount: &Measure,
        at: Utc,
    ) -> Result<Booked> {
        if let Some(b) = self.booked(key) {
            return if b.intent == *intent && b.amount == *amount {
                Ok(b)
            } else {
                Err(Error::Conflict(Clash::HoldMismatch))
            };
        }
        if let Some((_, capacity)) = self.capacities.iter().find(|(i, _)| i == intent) {
            let mut used = amount.clone();
            for b in self.booked.iter().filter(|b| b.intent == *intent) {
                used = used
                    .checked_add(&b.amount)
                    .map_err(|_| Error::Invalid(vec![Problem::Field("amount")]))?;
            }
            let over = used
                .compare(capacity)
                .map_err(|_| Error::Invalid(vec![Problem::Field("amount")]))?;
            if over == Ordering::Greater {
                return Err(Error::Conflict(Clash::NotEnough {
                    positions: vec![key.position],
                }));
            }
        }
        let b = Booked {
            key: key.clone(),
            intent: intent.clone(),
            amount: amount.clone(),
            at,
        };
        self.booked.push(b.clone());
        Ok(b)
    }

    /// Free a key; one that is not booked is a success.
    pub(crate) fn release(&mut self, key: &Key) {
        self.booked.retain(|b| b.key != *key);
    }

    pub(crate) fn booked(&self, key: &Key) -> Option<Booked> {
        self.booked.iter().find(|b| b.key == *key).cloned()
    }

    /// Every key with the time it was booked (the cleaning at start reads this).
    pub(crate) fn all(&self) -> Vec<(Key, Utc)> {
        self.booked.iter().map(|b| (b.key.clone(), b.at)).collect()
    }
}

/// The `IntentQuantity` of one fake home (what the agreement service of this home holds).
#[derive(Clone)]
pub struct FakeQuantity {
    inner: Arc<Mutex<Inner>>,
}

impl FakeDesk {
    /// The capability object of this home: the bookings that `accept` makes, readable and releasable.
    #[must_use]
    pub fn quantity(&self) -> FakeQuantity {
        FakeQuantity {
            inner: Arc::clone(&self.inner),
        }
    }

    /// Say how much of an intent there is (what the real home knows through the proposal).
    pub fn set_capacity(&self, intent: Reference, capacity: Measure) {
        self.lock().ledger.set_capacity(intent, capacity);
    }
}

#[async_trait]
impl IntentQuantity for FakeQuantity {
    async fn commit(&self, intent: &Reference, key: &Key, amount: &Measure) -> Result<Booked> {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let at = g.now();
        g.ledger.commit(intent, key, amount, at)
    }

    async fn release(&self, key: &Key) -> Result<()> {
        let mut g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        g.ledger.release(key);
        Ok(())
    }

    async fn booked(&self, key: &Key) -> Result<Option<Booked>> {
        let g = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(g.ledger.booked(key))
    }
}
