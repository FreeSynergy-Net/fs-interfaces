//! What a caller hands over, and what the gate sees.
//!
//! Pattern: Value object.

use super::{AgreementState, Position, PositionState, Role};
use fs_proposal_directory::pricing_types::{Adjustment, PaymentTerms};
use fs_proposal_directory::proposals_v1::PositionId;
use fs_proposal_directory::proposals_v1::shared::{MultilineText, PersonRef, Reference};

/// A new agreement for `prepare`. The positions arrive with their numbers and `state = Active`; the provider
/// checks them with `rules::check_draft` before it keeps anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgreementDraft {
    /// The `id` of the `OfferAgreement` activity (given by the sender).
    pub offer: Reference,
    pub decider: PersonRef,
    pub positions: Vec<Position>,
    pub adjustments: Vec<Adjustment>,
    pub payment_terms: Option<PaymentTerms>,
    pub note: MultilineText,
}

/// Which agreements `mine` lists; every set field narrows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgreementQuery {
    pub state: Option<AgreementState>,
    /// Agreements with a position of this proposal intent.
    pub satisfies: Option<Reference>,
}

/// Pattern: Value object - what the checkin service may see of a position of its `context` (and nothing more).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatePosition {
    pub agreement: Reference,
    pub position: PositionId,
    pub role: Role,
    pub kind: Reference,
    pub state: PositionState,
    pub attendee: Option<Reference>,
    pub receiver: PersonRef,
}
