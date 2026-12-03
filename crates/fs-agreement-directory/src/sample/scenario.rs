//! What a sample scenario is: a name, the sender and the draft it hands to `prepare`.
//!
//! Pattern: Strategy - every scenario is one object behind [`Scenario`]; a new one is a new file and one line in
//! `registry::all`, never a longer `match`.

use crate::agreements_v1::{AgreementDraft, PersonRef};

/// A ready-made draft of the market, for tests of the fake, of the conformance and of the frontends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sample {
    pub name: &'static str,
    /// Who sends it (`prepare`); the decider is `draft.decider`.
    pub by: PersonRef,
    pub draft: AgreementDraft,
}

/// Pattern: Strategy - one scenario of the market.
pub trait Scenario {
    /// The name (the file name of the scenario).
    fn name(&self) -> &'static str;
    /// The sample.
    fn build(&self) -> Sample;
}
