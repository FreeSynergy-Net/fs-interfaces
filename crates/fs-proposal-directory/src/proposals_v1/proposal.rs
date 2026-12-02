//! `Proposal` and its parts.
//!
//! Pattern: Value object (the proposal) + State (`ProposalState`; transitions in the table of the draft 3.3, run
//! only by the module).

use super::intent::Intent;
use super::shared::{Measure, MultilineText, PersonRef, Reference, Revision, Text, TimeSpan, Utc};
use super::terms::{Purpose, Terms};

/// Pattern: Value object - who may see the proposal (AS2 `to`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Audience {
    /// `as:Public`.
    Public,
    /// Exactly these actors and groups.
    Recipients(Vec<Reference>),
}

/// Pattern: State - where a proposal stands. `Paused`: `IntentQuantity::commit` answers `WrongState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ProposalState {
    Draft,
    Open,
    Paused,
    Closed,
    Withdrawn,
}

/// What happens to the adjustments of an agreement after a partial cancellation (draft 3.7). Only `Keep` is
/// worked out; `Recalculate` waits for the pricing cut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AfterPartialCancel {
    #[default]
    Keep,
    Recalculate,
}

/// Pattern: Value object - how donated work is shown in a cost offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DonatedWork {
    /// Not shown (default).
    #[default]
    Hidden,
    /// Shown, but not counted into the price.
    VisibleNotCounted,
}

/// Pattern: Value object - settings of a cost offer (cut `SCHNITT-preis-anpassungen` 2.8, decisions 19/20); the
/// defaults come from the settings of the program, everything is off at the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CostOptions {
    pub include_overhead: bool,
    pub receipts_visible: bool,
    pub count_donated_work: DonatedWork,
}

/// Pattern: Value object - a proposal at its home (Valueflows `Proposal`, AS2 object).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub id: Reference,
    pub revision: Revision,
    pub purpose: Purpose,
    pub name: Text,
    pub content: MultilineText,
    pub attributed_to: PersonRef,
    pub audience: Audience,
    /// Where it hangs (a group, an event); the agreements of an event find their gate through it.
    pub context: Option<Reference>,
    pub location: Option<Reference>,
    pub terms: Terms,
    pub primary: Intent,
    pub reciprocal: Option<Intent>,
    /// FEP `unitBased`: quantities may be multiplied.
    pub unit_based: bool,
    pub valid: Option<TimeSpan>,
    pub cost_options: CostOptions,
    pub adjustments_after_partial_cancel: AfterPartialCancel,
    pub state: ProposalState,
    pub published: Option<Utc>,
    /// Derived: what is booked at the primary intent (in its unit); never written by a caller.
    pub committed: Measure,
}
