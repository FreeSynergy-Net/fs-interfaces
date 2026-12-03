//! A stand-in for the lock module `reservation` (RV/R0 of the draft, not built yet): what the holder side of the
//! workflows W1a-W1g needs. It STORES locks; it decides nothing about WHEN a lock ends (that is
//! `state_rules::release_decision`).
//!
//! Pattern: Fake (test double) - only what the draft R0 says: `hold` is idempotent over the key (other values:
//! `HoldMismatch`), `confirm` refuses `until <= now` itself, `release` is idempotent and a success on a key that was
//! never held (the first reason stays).

use crate::agreements_v1::{Clash, Error, Key, Reference, ReleaseReason, Result, Utc};
use std::sync::{Arc, Mutex, PoisonError};

/// Where a lock stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockState {
    Held,
    Confirmed,
    Released(ReleaseReason),
}

#[derive(Clone)]
struct Lock {
    key: Key,
    resource: Reference,
    until: Utc,
    state: LockState,
}

/// The locks of ONE holder (clones share them). A stand-in without a trait until the module `reservation` (RV/R0)
/// exists; then it is deleted and the port fake of `reservation` is used (one module for all, no second version).
#[doc(hidden)]
#[derive(Clone, Default)]
pub struct FakeReservations {
    locks: Arc<Mutex<Vec<Lock>>>,
}

impl FakeReservations {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, f: impl FnOnce(&mut Vec<Lock>) -> T) -> T {
        f(&mut self.locks.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Hold `resource` for `key` until `until`.
    ///
    /// # Errors
    /// `Conflict(HoldMismatch)` for the same key with other values.
    pub fn hold(&self, key: &Key, resource: &Reference, until: Utc) -> Result<()> {
        self.with(|l| match l.iter().find(|x| x.key == *key) {
            Some(x) if x.resource == *resource && x.until == until => Ok(()),
            Some(_) => Err(Error::Conflict(Clash::HoldMismatch)),
            None => {
                l.push(Lock {
                    key: key.clone(),
                    resource: resource.clone(),
                    until,
                    state: LockState::Held,
                });
                Ok(())
            }
        })
    }

    /// Confirm a held lock; a confirmed one stays confirmed.
    ///
    /// # Errors
    /// `NotFound` (never held), `Conflict(WrongState)` (already released), `Conflict(HoldExpired)` when
    /// `until <= now` (it does not wait for a sweep).
    pub fn confirm(&self, key: &Key, now: Utc) -> Result<()> {
        self.with(|l| {
            let x = l
                .iter_mut()
                .find(|x| x.key == *key)
                .ok_or(Error::NotFound)?;
            match x.state {
                LockState::Released(_) => Err(Error::Conflict(Clash::WrongState)),
                LockState::Confirmed => Ok(()),
                LockState::Held if x.until <= now => Err(Error::Conflict(Clash::HoldExpired)),
                LockState::Held => {
                    x.state = LockState::Confirmed;
                    Ok(())
                }
            }
        })
    }

    /// Release; always a success, also for a key never held or already free (the first reason stays).
    ///
    /// # Errors
    /// None.
    pub fn release(&self, key: &Key, reason: ReleaseReason) -> Result<()> {
        self.with(|l| {
            if let Some(x) = l.iter_mut().find(|x| x.key == *key)
                && !matches!(x.state, LockState::Released(_))
            {
                x.state = LockState::Released(reason);
            }
            Ok(())
        })
    }

    /// Where the lock of `key` stands (`None` = never held).
    #[must_use]
    pub fn state(&self, key: &Key) -> Option<LockState> {
        self.with(|l| l.iter().find(|x| x.key == *key).map(|x| x.state))
    }
}
