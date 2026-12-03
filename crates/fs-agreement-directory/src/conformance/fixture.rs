//! What a provider under test offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, a provider adapts itself to it). Every hook beyond `desk` has a
//! default that says "cannot": the rules that need it are SKIPPED, never passed.

use crate::agreements_v1::{AgreementDesk, Measure, OutboxEntry, PersonRef, Reference, Utc};
use fs_proposal_directory::proposals_v1::IntentQuantity;

/// The provider under test. One home, asked by different people.
pub trait ConformanceFixture: Send + Sync {
    /// The desk of the home as seen by `person` (who asks is a property of the handle).
    fn desk(&self, person: &PersonRef) -> Box<dyn AgreementDesk>;

    /// Tell the home the `minimum` of an intent (the real home knows it through the proposal). `false` = this
    /// provider cannot be told; the rule of `Terms::Open` is then skipped.
    fn set_minimum(&self, _intent: &Reference, _minimum: &Measure) -> bool {
        false
    }

    /// Tell the home how much of an intent there is. `false` = cannot; the rules of the bookings are skipped.
    fn set_capacity(&self, _intent: &Reference, _capacity: &Measure) -> bool {
        false
    }

    /// The home's clock; `None` = the rules of the deadlines are skipped.
    fn now(&self) -> Option<Utc> {
        None
    }

    /// Let `seconds` pass at the home and run its timers (the `HoldLost` rule). `false` = cannot.
    fn advance(&self, _seconds: i64) -> bool {
        false
    }

    /// Deliver the next queued outbox entry of the agreement, in order; `None` = nothing waits (or cannot).
    fn deliver(&self, _offer: &Reference) -> Option<OutboxEntry> {
        None
    }

    /// The capability object of the bookings (`proposal.commit`) of this home.
    fn quantity(&self) -> Option<Box<dyn IntentQuantity>> {
        None
    }

    /// The next `cancel` stops after its transaction, before it frees the bookings (a crash). `false` = cannot.
    fn crash_before_release_once(&self) -> bool {
        false
    }

    /// The agreement service starts again and cleans (draft 2.4). `false` = cannot.
    fn restart(&self) -> bool {
        false
    }
}
