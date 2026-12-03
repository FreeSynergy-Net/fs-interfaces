//! One position of an agreement.
//!
//! Pattern: Value object (content, part of the revision) + State (`state`, NOT part of the revision).

use super::{Action, PositionId, Terms};
use fs_proposal_directory::proposals_v1::shared::{
    Measure, MultilineText, PersonRef, Reference, TimeSpan, Utc,
};

/// The role of a position (draft 3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    Primary,
    Reciprocal,
    Voluntary,
    Security,
    Return,
}

/// Pattern: Value object - ONE commitment (Valueflows `Commitment`), part of a position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commitment {
    /// The intent of a proposal it satisfies; none = direct agreement (no gate, no quantity).
    pub satisfies: Option<Reference>,
    pub provider: PersonRef,
    pub receiver: PersonRef,
    pub action: Action,
    pub conforms_to: Reference,
    pub resource: Option<Reference>,
    pub amount: Measure,
    pub time: Option<TimeSpan>,
    /// The lock (reservation) at a resource; required at accept for a position with `resource` (not `Return`).
    pub hold: Option<Reference>,
    pub hold_until: Option<Utc>,
}

/// Why a position was cancelled.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CancelReason {
    HoldLost,
    /// A party cancelled, the actor NOT named: what an older home stored (and what a caller may still pass; the
    /// home then stores `ByPartyOf` with the caller). Nothing says who it was, so an objection needs a list.
    ByParty(MultilineText),
    /// A party cancelled and the home stored WHO (the caller): an objection only to a foreign one, the holder rule
    /// tells his own from a foreign one. New calls and stored data use this.
    ByPartyOf {
        by: PersonRef,
        reason: MultilineText,
    },
    /// Cascade (R3): the position this one hangs on was cancelled.
    Cascade(PositionId),
    /// A voluntary position after the derived state `cancelled` (rule 5 of the draft).
    AgreementCancelled,
}

/// Pattern: State - where a position stands. Transitions out of `Cancelled`/`Fulfilled` do not exist.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PositionState {
    Active,
    Cancelled(CancelReason),
    Fulfilled {
        by: PersonRef,
        /// A reference to an existing activity (passage, `FulfilAgreement`), never an own store.
        evidence: Option<Reference>,
    },
}

/// Pattern: Value object (content) + State (`state`) - one position of an agreement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub id: PositionId,
    pub role: Role,
    /// Required exactly for `Primary`.
    pub terms: Option<Terms>,
    pub commitment: Commitment,
    /// Only smaller numbers (a DAG); the meaning per role is in the draft R2.
    pub for_positions: Vec<PositionId>,
    /// Name at the gate (a profile, not a party).
    pub attendee: Option<Reference>,
    pub state: PositionState,
}

impl Position {
    /// True when the position is not `Active` any more.
    #[must_use]
    pub fn is_final(&self) -> bool {
        !matches!(self.state, PositionState::Active)
    }
}
