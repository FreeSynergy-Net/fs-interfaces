//! What a provider under test offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, a provider adapts itself to it).

use crate::agreements_v1::{AgreementDesk, Measure, PersonRef, Reference};

/// The provider under test. One home, asked by different people.
pub trait ConformanceFixture: Send + Sync {
    /// The desk of the home as seen by `person` (who asks is a property of the handle).
    fn desk(&self, person: &PersonRef) -> Box<dyn AgreementDesk>;

    /// Tell the home the `minimum` of an intent (the real home knows it through the proposal). `false` = this
    /// provider cannot be told; the rule of `Terms::Open` is then skipped.
    fn set_minimum(&self, _intent: &Reference, _minimum: &Measure) -> bool {
        false
    }
}
