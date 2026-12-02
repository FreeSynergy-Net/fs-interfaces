//! `Agreement` at its home, its outbox state and the objections.
//!
//! Pattern: State (Agreement, Outbox) + Value object.

use super::Position;
use fs_proposal_directory::pricing_types::{Adjustment, PaymentTerms};
use fs_proposal_directory::proposals_v1::PositionId;
use fs_proposal_directory::proposals_v1::shared::{
    MultilineText, PersonRef, Reference, Revision, Utc,
};

/// Pattern: State - the agreement as a whole. `Cancelled` and `Fulfilled` are DERIVED from the positions after
/// accept (R7); there is no `Objected` (objections are `Agreement::objections`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AgreementState {
    Offered,
    Accepted,
    Rejected,
    Withdrawn,
    Expired,
    Cancelled,
    Fulfilled,
}

/// Pattern: State - the stand of an outgoing `OfferAgreement` in the sender's OWN outbox; the home never sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OutboxState {
    Prepared,
    Sent,
    Discarded,
}

/// Whether the sender's identity was checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Asserted {
    Verified,
    LocalUnverified,
}

/// Pattern: Value object - an objection to ONE position (stored as AS2 `Flag`, `content` = reason). It changes no
/// state and no lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Objection {
    /// The `Flag` activity.
    pub id: Reference,
    pub position: PositionId,
    pub by: PersonRef,
    pub reason: MultilineText,
    pub at: Utc,
    /// The ticket in planning, if the workflow made one.
    pub ticket: Option<Reference>,
}

/// Pattern: State - an agreement at its home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agreement {
    /// The IRI of the agreement, given at accept.
    pub id: Option<Reference>,
    /// The `id` of the `OfferAgreement` activity (first part of every `Key`).
    pub offer: Reference,
    pub revision: Revision,
    pub by: PersonRef,
    pub decider: PersonRef,
    pub positions: Vec<Position>,
    pub adjustments: Vec<Adjustment>,
    pub payment_terms: Option<PaymentTerms>,
    pub state: AgreementState,
    pub note: MultilineText,
    pub generator: Option<Reference>,
    pub asserted: Asserted,
    pub decided: Option<Utc>,
    /// Objections per position, in the order they were made.
    pub objections: Vec<Objection>,
}

impl Agreement {
    /// The intents the positions satisfy (the proposals follow from them); no duplicates.
    #[must_use]
    pub fn satisfied_intents(&self) -> Vec<&Reference> {
        let mut out: Vec<&Reference> = Vec::new();
        for r in self
            .positions
            .iter()
            .filter_map(|p| p.commitment.satisfies.as_ref())
        {
            if !out.contains(&r) {
                out.push(r);
            }
        }
        out
    }

    /// The position with this number.
    #[must_use]
    pub fn position(&self, id: PositionId) -> Option<&Position> {
        self.positions.iter().find(|p| p.id == id)
    }
}
