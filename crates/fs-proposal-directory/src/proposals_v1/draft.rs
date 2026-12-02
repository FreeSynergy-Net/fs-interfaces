//! What a caller hands over to create, change or search proposals.
//!
//! Pattern: Value object (Draft / Patch / Query; the provider makes the `Proposal` of them).

use super::intent::Intent;
use super::proposal::{AfterPartialCancel, Audience, CostOptions, ProposalState};
use super::shared::{MultilineText, PersonRef, Reference, Text, TimeSpan};
use super::terms::{Purpose, Terms};

/// A new proposal; the provider sets `id`, `revision`, `state = Draft`, `committed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProposalDraft {
    pub purpose: Purpose,
    pub name: Text,
    pub content: MultilineText,
    /// Whose proposal it is: the asking person or a group they manage.
    pub attributed_to: PersonRef,
    pub audience: Audience,
    pub context: Option<Reference>,
    pub location: Option<Reference>,
    pub terms: Terms,
    pub primary: Intent,
    pub reciprocal: Option<Intent>,
    pub unit_based: bool,
    pub valid: Option<TimeSpan>,
    pub cost_options: CostOptions,
    pub adjustments_after_partial_cancel: AfterPartialCancel,
}

/// A change; `None` leaves the field as it is. Changing a quantity below what is booked is
/// `Clash::NotEnough`; changing the period of an accepted proposal, or intents and terms of an offered or
/// accepted one, is `Clash::WrongState`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProposalPatch {
    pub name: Option<Text>,
    pub content: Option<MultilineText>,
    pub audience: Option<Audience>,
    pub location: Option<Option<Reference>>,
    pub terms: Option<Terms>,
    pub primary: Option<Intent>,
    pub reciprocal: Option<Option<Intent>>,
    pub unit_based: Option<bool>,
    pub valid: Option<Option<TimeSpan>>,
    pub cost_options: Option<CostOptions>,
    pub adjustments_after_partial_cancel: Option<AfterPartialCancel>,
}

/// A search; every set field narrows, the asking person sees only what they may read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProposalQuery {
    pub purpose: Option<Purpose>,
    pub state: Option<ProposalState>,
    pub attributed_to: Option<PersonRef>,
    pub context: Option<Reference>,
    /// Kind of resource of the primary intent.
    pub conforms_to: Option<Reference>,
    /// Words of name and content.
    pub text: Option<Text>,
}
