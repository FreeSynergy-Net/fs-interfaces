//! Mutants of the fake: a desk with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (a desk around the fake that breaks one thing through a hook) + Strategy (each mutant is a set of
//! plain functions). Red when the rules stop noticing a broken rule.
use async_trait::async_trait;
use fs_agreement_directory::agreements_v1::*;
use fs_agreement_directory::conformance::{ConformanceFixture, run_conformance};
use fs_agreement_directory::fake::FakeDesk;
use fs_proposal_directory::proposals_v1::IntentQuantity;
use std::sync::Arc;

/// The ways to break a desk: each one is a hook that sees the answer of the real one and may change it.
#[derive(Clone, Copy)]
struct Hooks {
    offer: fn(Result<()>) -> Result<()>,
    object: fn(Result<Vec<Objection>>) -> Result<Vec<Objection>>,
    get: fn(Result<Agreement>) -> Result<Agreement>,
}

fn keep_offer(r: Result<()>) -> Result<()> {
    r
}
fn keep_object(r: Result<Vec<Objection>>) -> Result<Vec<Objection>> {
    r
}
fn keep_get(r: Result<Agreement>) -> Result<Agreement> {
    r
}

const REAL: Hooks = Hooks {
    offer: keep_offer,
    object: keep_object,
    get: keep_get,
};

/// The lock duty is ignored: an offer without the locks it needs goes through.
fn ignore_lock_duty(r: Result<()>) -> Result<()> {
    r.or_else(|e| match e {
        Error::Invalid(_) => Ok(()),
        other => Err(other),
    })
}

/// An objection to one's own cancellation is allowed (an empty answer instead of `WrongState`).
fn object_to_own_cancel(r: Result<Vec<Objection>>) -> Result<Vec<Objection>> {
    r.or_else(|e| match e {
        Error::Conflict(Clash::WrongState) => Ok(Vec::new()),
        other => Err(other),
    })
}

/// `HoldLost` only takes the first position: the others look `Active` again.
fn hold_lost_only_one(r: Result<Agreement>) -> Result<Agreement> {
    let mut a = r?;
    let mut seen = false;
    for p in &mut a.positions {
        if p.state == PositionState::Cancelled(CancelReason::HoldLost) {
            if seen {
                p.state = PositionState::Active;
            }
            seen = true;
        }
    }
    Ok(a)
}

struct Mutant {
    inner: FakeDesk,
    hooks: Hooks,
}

#[async_trait]
impl AgreementDesk for Mutant {
    fn capabilities(&self) -> Capabilities {
        self.inner.capabilities()
    }
    async fn get(&self, offer: &Reference) -> Result<Agreement> {
        (self.hooks.get)(self.inner.get(offer).await)
    }
    async fn mine(
        &self,
        q: &AgreementQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Agreement>> {
        self.inner.mine(q, from, limit).await
    }
    async fn prepare(&self, home: &Reference, d: AgreementDraft, t: &str) -> Result<Reference> {
        self.inner.prepare(home, d, t).await
    }
    async fn offer(&self, offer: &Reference, holds: Vec<HoldClaim>) -> Result<()> {
        (self.hooks.offer)(self.inner.offer(offer, holds).await)
    }
    async fn discard(&self, offer: &Reference) -> Result<()> {
        self.inner.discard(offer).await
    }
    async fn outbox(&self, offer: &Reference) -> Result<OutboxView> {
        self.inner.outbox(offer).await
    }
    async fn accept(&self, o: &Reference, r: Revision, h: Vec<HoldClaim>) -> Result<Agreement> {
        self.inner.accept(o, r, h).await
    }
    async fn reject(&self, offer: &Reference, why: MultilineText) -> Result<Agreement> {
        self.inner.reject(offer, why).await
    }
    async fn withdraw(&self, offer: &Reference) -> Result<Agreement> {
        self.inner.withdraw(offer).await
    }
    async fn cancel(
        &self,
        id: &Reference,
        positions: Option<Vec<PositionId>>,
        reason: CancelReason,
    ) -> Result<Agreement> {
        self.inner.cancel(id, positions, reason).await
    }
    async fn fulfil(
        &self,
        id: &Reference,
        positions: Vec<PositionId>,
        evidence: Option<Reference>,
    ) -> Result<Agreement> {
        self.inner.fulfil(id, positions, evidence).await
    }
    async fn object(
        &self,
        id: &Reference,
        positions: Option<Vec<PositionId>>,
        reason: MultilineText,
    ) -> Result<Vec<Objection>> {
        (self.hooks.object)(self.inner.object(id, positions, reason).await)
    }
}

struct MutantFixture {
    fake: Arc<FakeDesk>,
    hooks: Hooks,
}

impl MutantFixture {
    fn new(hooks: Hooks) -> Self {
        Self {
            fake: Arc::new(FakeDesk::new()),
            hooks,
        }
    }
}

impl ConformanceFixture for MutantFixture {
    fn desk(&self, person: &PersonRef) -> Box<dyn AgreementDesk> {
        Box::new(Mutant {
            inner: self.fake.acting_as(Some(person.clone())),
            hooks: self.hooks,
        })
    }
    fn set_minimum(&self, intent: &Reference, minimum: &Measure) -> bool {
        self.fake.set_minimum(intent.clone(), minimum.clone());
        true
    }
    fn set_capacity(&self, intent: &Reference, capacity: &Measure) -> bool {
        self.fake.set_capacity(intent.clone(), capacity.clone());
        true
    }
    fn now(&self) -> Option<Utc> {
        Some(self.fake.now())
    }
    fn advance(&self, seconds: i64) -> bool {
        self.fake.advance(seconds);
        true
    }
    fn deliver(&self, offer: &Reference) -> Option<OutboxEntry> {
        self.fake.deliver_next(offer)
    }
    fn quantity(&self) -> Option<Box<dyn IntentQuantity>> {
        Some(Box::new(self.fake.quantity()))
    }
    fn crash_before_release_once(&self) -> bool {
        self.fake.crash_before_release_once();
        true
    }
    fn restart(&self) -> bool {
        self.fake.restart();
        true
    }
}

async fn failures(hooks: Hooks) -> Vec<String> {
    run_conformance(&MutantFixture::new(hooks)).await.failures
}

#[tokio::test]
async fn the_unbroken_wrapper_is_conformant() {
    let f = failures(REAL).await;
    assert!(f.is_empty(), "{f:#?}");
}

#[tokio::test]
async fn ignoring_the_lock_duty_turns_the_rules_red() {
    let f = failures(Hooks {
        offer: ignore_lock_duty,
        ..REAL
    })
    .await;
    assert!(!f.is_empty(), "the rules did not notice");
}

#[tokio::test]
async fn hold_lost_that_takes_only_one_position_turns_the_rules_red() {
    let f = failures(Hooks {
        get: hold_lost_only_one,
        ..REAL
    })
    .await;
    assert!(!f.is_empty(), "the rules did not notice");
}

#[tokio::test]
async fn an_objection_to_the_own_cancellation_turns_the_rules_red() {
    let f = failures(Hooks {
        object: object_to_own_cancel,
        ..REAL
    })
    .await;
    assert!(!f.is_empty(), "the rules did not notice");
}
