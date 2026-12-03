//! The conformance rules of the states against the fake desk (and against a desk that carries nothing).
//!
//! Pattern: none (tests). Red when the fake breaks a rule of `agreements`, or when the rules stop noticing.
use async_trait::async_trait;
use fs_agreement_directory::agreements_v1::*;
use fs_agreement_directory::conformance::{ConformanceFixture, run_conformance};
use fs_agreement_directory::fake::FakeDesk;
use fs_proposal_directory::proposals_v1::IntentQuantity;

struct FakeFixture(FakeDesk);

impl ConformanceFixture for FakeFixture {
    fn desk(&self, person: &PersonRef) -> Box<dyn AgreementDesk> {
        Box::new(self.0.acting_as(Some(person.clone())))
    }
    fn set_minimum(&self, intent: &Reference, minimum: &Measure) -> bool {
        self.0.set_minimum(intent.clone(), minimum.clone());
        true
    }
    fn set_capacity(&self, intent: &Reference, capacity: &Measure) -> bool {
        self.0.set_capacity(intent.clone(), capacity.clone());
        true
    }
    fn now(&self) -> Option<Utc> {
        Some(self.0.now())
    }
    fn advance(&self, seconds: i64) -> bool {
        self.0.advance(seconds);
        true
    }
    fn deliver(&self, offer: &Reference) -> Option<OutboxEntry> {
        self.0.deliver_next(offer)
    }
    fn quantity(&self) -> Option<Box<dyn IntentQuantity>> {
        Some(Box::new(self.0.quantity()))
    }
    fn crash_before_release_once(&self) -> bool {
        self.0.crash_before_release_once();
        true
    }
    fn restart(&self) -> bool {
        self.0.restart();
        true
    }
}

/// Reads nothing and writes nothing (all defaults of the trait).
struct Nothing;

#[async_trait]
impl AgreementDesk for Nothing {
    fn capabilities(&self) -> Capabilities {
        Capabilities(Vec::new())
    }
    async fn get(&self, _offer: &Reference) -> Result<Agreement> {
        Err(Error::NotFound)
    }
    async fn mine(
        &self,
        _q: &AgreementQuery,
        _from: Option<PageCursor>,
        _limit: u32,
    ) -> Result<Page<Agreement>> {
        Err(Error::NotFound)
    }
}

struct NothingFixture;

impl ConformanceFixture for NothingFixture {
    fn desk(&self, _person: &PersonRef) -> Box<dyn AgreementDesk> {
        Box::new(Nothing)
    }
}

#[tokio::test]
async fn the_fake_desk_passes_every_rule() {
    let report = run_conformance(&FakeFixture(FakeDesk::new())).await;
    assert!(report.failures.is_empty(), "failed: {:#?}", report.failures);
    assert!(report.skipped.is_empty(), "skipped: {:#?}", report.skipped);
    assert!(report.checked >= 205, "only {} checks ran", report.checked);
    assert!(report.is_complete());
}

#[tokio::test]
async fn a_second_run_on_the_same_home_passes_too() {
    let fx = FakeFixture(FakeDesk::new());
    let first = run_conformance(&fx).await;
    let again = run_conformance(&fx).await;
    assert!(
        first.failures.is_empty() && again.failures.is_empty(),
        "{:#?}",
        again.failures
    );
}

#[tokio::test]
async fn a_desk_that_carries_nothing_fails_and_a_provider_without_minimum_skips() {
    let report = run_conformance(&NothingFixture).await;
    assert!(!report.failures.is_empty() && !report.is_complete());
    assert!(
        report.skipped.iter().any(|s| s.starts_with("K7")),
        "{:#?}",
        report.skipped
    );
}
