//! The type `FakeDesk` and its construction.
//!
//! Pattern: Fake (in-memory state behind one lock, shared between the people who act on the same home).

use super::store::Inner;
use crate::agreements_v1::{Error, PersonRef, Reference, Result};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One home of agreements; `asker` is a property of the handle (who acts), the state is shared by all handles
/// made with [`FakeDesk::acting_as`].
#[derive(Clone, Default)]
pub struct FakeDesk {
    pub(crate) asker: Option<PersonRef>,
    pub(crate) inner: Arc<Mutex<Inner>>,
}

impl FakeDesk {
    /// An empty home with nobody signed in.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same home, asked by `person` (`None` = not signed in).
    #[must_use]
    pub fn acting_as(&self, person: Option<PersonRef>) -> Self {
        Self {
            asker: person,
            inner: Arc::clone(&self.inner),
        }
    }

    /// Say that the intent belongs to the context (what the real home knows through the proposal).
    pub fn set_context(&self, intent: Reference, context: Reference) {
        self.lock().contexts.push((intent, context));
    }

    /// Say what the least is that the intent asks for (what the real home knows through the proposal): `Terms::Open`
    /// must pay at least that.
    pub fn set_minimum(&self, intent: Reference, minimum: crate::agreements_v1::Measure) {
        self.lock().minimums.push((intent, minimum));
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The asking person, or `Forbidden(NotParty)` when nobody is signed in.
    pub(crate) fn asker(&self, capability: &'static str) -> Result<&PersonRef> {
        self.asker.as_ref().ok_or(Error::Forbidden {
            capability,
            why: crate::agreements_v1::Denied::NotParty,
        })
    }
}
