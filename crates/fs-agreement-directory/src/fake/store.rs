//! The records the fake keeps.
//!
//! Pattern: Value object (plain data behind the one lock of the fake).

use crate::agreements_v1::{Agreement, AgreementDraft, OutboxState, PersonRef, Reference};

/// A draft a sender has handed to `prepare`, with its outbox state (the home never sees `Prepared`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prepared {
    pub by: PersonRef,
    pub home: Reference,
    pub token: String,
    pub draft: AgreementDraft,
    pub outbox: OutboxState,
}

/// Mutable state of the fake, behind one lock.
#[derive(Default)]
pub(crate) struct Inner {
    pub(crate) prepared: Vec<Prepared>,
    /// Agreements at their home, oldest first.
    pub(crate) agreements: Vec<Agreement>,
    /// Which `context` (an event, a date) the intent of a proposal belongs to: the fake has no proposals.
    pub(crate) contexts: Vec<(Reference, Reference)>,
    /// The `minimum` of an intent (what a proposal says): the fake has no proposals.
    pub(crate) minimums: Vec<(Reference, crate::agreements_v1::Measure)>,
    pub(crate) tick: u64,
}

impl Inner {
    /// The fake clock: one second per call.
    pub(crate) fn now(&mut self) -> crate::agreements_v1::Utc {
        self.tick += 1;
        crate::agreements_v1::Utc::from_millis(
            1_700_000_000_000 + i64::try_from(self.tick).unwrap_or(0) * 1000,
        )
    }

    pub(crate) fn agreement_mut(&mut self, offer: &Reference) -> Option<&mut Agreement> {
        self.agreements.iter_mut().find(|a| a.offer == *offer)
    }

    /// By the address of the agreement or by the `offer` (what a caller holds before and after accept).
    pub(crate) fn agreement_by_id_mut(&mut self, id: &Reference) -> Option<&mut Agreement> {
        self.agreements
            .iter_mut()
            .find(|a| a.offer == *id || a.id.as_ref() == Some(id))
    }
}
