//! The context of a conformance run: the fixture, the report and the small helpers the rules share.
//!
//! Pattern: Test helper (a setup that fails is a failure of the rule "setup", never a panic).

use super::fixture::ConformanceFixture;
use crate::agreements_v1::{
    Agreement, AgreementDesk, AgreementDraft, BasicValue, HoldClaim, PersonRef, Position,
    PositionId, PositionState, Reference, Utc, holder_of, needs_lock,
};
use crate::sample::build::{draft, iri};
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Poll;
use std::time::{SystemTime, UNIX_EPOCH};

/// The failed and the skipped rules of a run; empty `failures` means conformant.
#[derive(Debug, Default)]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// Rules a fixture could not set up; not a failure, but not proven either.
    pub skipped: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
}

impl Report {
    /// Fully conformant: nothing failed, nothing skipped.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.failures.is_empty() && self.skipped.is_empty()
    }
}

static RUNS: AtomicU64 = AtomicU64::new(0);

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0))
}

/// An accepted agreement the rules work on.
pub(crate) struct Deal {
    pub offer: Reference,
    pub sender: PersonRef,
    pub decider: PersonRef,
}

/// Fixture, report and a counter for the names of one run.
pub(crate) struct Cx<'a> {
    pub fx: &'a dyn ConformanceFixture,
    pub report: Report,
    n: u32,
    /// Tells this run from every other on the same home (the offers of an earlier run stay there).
    run: u64,
}

/// The number as a position id.
///
/// # Panics
/// On 0 (a mistake of the rule).
pub(crate) fn pid(n: u16) -> PositionId {
    PositionId::new(n).expect("position number")
}

impl<'a> Cx<'a> {
    pub(crate) fn new(fx: &'a dyn ConformanceFixture) -> Self {
        Self {
            fx,
            report: Report::default(),
            n: 0,
            run: RUNS.fetch_add(1, Ordering::Relaxed) + epoch_ms(),
        }
    }

    pub(crate) fn ensure(&mut self, ok: bool, rule: &str) {
        self.report.checked += 1;
        if !ok {
            self.report.failures.push(rule.to_owned());
        }
    }

    pub(crate) fn skip(&mut self, rule: &str) {
        self.report.skipped.push(rule.to_owned());
    }

    pub(crate) fn desk(&self, who: &PersonRef) -> Box<dyn AgreementDesk> {
        self.fx.desk(who)
    }

    /// A draft with an offer of its own (`zzconf-<label>-<n>`).
    pub(crate) fn draft(
        &mut self,
        label: &str,
        decider: &PersonRef,
        ps: Vec<Position>,
    ) -> AgreementDraft {
        self.n += 1;
        draft(
            &format!("zzconf-{label}-{}-{}", self.run, self.n),
            decider,
            ps,
        )
    }

    /// A name that is new in this run (`zzconf-<label>-<run>-<n>`).
    pub(crate) fn uniq(&mut self, label: &str) -> String {
        self.n += 1;
        format!("zzconf-{label}-{}-{}", self.run, self.n)
    }

    /// Prepare, offer and accept a draft: the agreement is `Accepted`. `None` and a failure of the rule "setup".
    pub(crate) async fn accepted(
        &mut self,
        label: &str,
        sender: &PersonRef,
        decider: &PersonRef,
        ps: Vec<Position>,
    ) -> Option<Deal> {
        self.accepted_until(label, sender, decider, ps, far()).await
    }

    /// Like `accepted`, the locks of the sender run until `until`.
    pub(crate) async fn accepted_until(
        &mut self,
        label: &str,
        sender: &PersonRef,
        decider: &PersonRef,
        ps: Vec<Position>,
        until: Utc,
    ) -> Option<Deal> {
        let deal = self
            .offered_until(label, sender, decider, ps, until)
            .await?;
        let c = self.desk(decider);
        let run = async {
            let a = c
                .get(&deal.offer)
                .await
                .map_err(|e| format!("get: {e:?}"))?;
            c.accept(&deal.offer, a.revision, holds(&a.positions, decider, far()))
                .await
                .map_err(|e| format!("accept: {e:?}"))?;
            Ok::<(), String>(())
        };
        if let Err(why) = run.await {
            self.report.checked += 1;
            self.report.failures.push(format!("setup: {label}: {why}"));
            return None;
        }
        Some(deal)
    }

    /// Prepare and offer a draft (not accepted yet); the locks of the sender run until `until`.
    pub(crate) async fn offered_until(
        &mut self,
        label: &str,
        sender: &PersonRef,
        decider: &PersonRef,
        ps: Vec<Position>,
        until: Utc,
    ) -> Option<Deal> {
        let d = self.draft(label, decider, ps);
        let home = iri("https://market.example/");
        let s = self.desk(sender);
        let run = async {
            let offer = s
                .prepare(&home, d.clone(), &d.offer.canonical())
                .await
                .ok()?;
            s.offer(&offer, holds(&d.positions, sender, until))
                .await
                .ok()?;
            Some(offer)
        };
        let Some(offer) = run.await else {
            self.report.checked += 1;
            self.report.failures.push(format!("setup: {label}"));
            return None;
        };
        Some(Deal {
            offer,
            sender: sender.clone(),
            decider: decider.clone(),
        })
    }

    /// The agreement as `who` sees it. Nothing is a FAILURE of the rule (never a quiet end of the case).
    pub(crate) async fn get(&mut self, deal: &Deal, who: &PersonRef) -> Option<Agreement> {
        let got = self.desk(who).get(&deal.offer).await.ok();
        if got.is_none() {
            self.report.checked += 1;
            self.report
                .failures
                .push(format!("get: {} is not readable", deal.offer.canonical()));
        }
        got
    }
}

/// The locks of the positions `who` holds (`holder_of`): the ones with a thing of their own, not a Return.
pub(crate) fn holds(ps: &[Position], who: &PersonRef, until: Utc) -> Vec<HoldClaim> {
    ps.iter()
        .filter(|p| needs_lock(p) && holder_of(p).id == who.id)
        .map(|p| {
            (
                p.id,
                iri(&format!(
                    "https://market.example/holds/zzconf/{}",
                    p.id.get()
                )),
                until,
            )
        })
        .collect()
}

/// Far away: a lock that never runs out within a run.
pub(crate) fn far() -> Utc {
    Utc::from_millis(4_000_000_000_000)
}

/// Run two futures at the same time on one thread (polled in turns), for the rules of simultaneous calls.
///
/// # Panics
/// Never in practice: it returns only when both are ready.
pub(crate) async fn both<A, B>(a: impl Future<Output = A>, b: impl Future<Output = B>) -> (A, B) {
    let (mut a, mut b) = (Box::pin(a), Box::pin(b));
    let (mut ra, mut rb) = (None, None);
    std::future::poll_fn(|cx| {
        if ra.is_none()
            && let Poll::Ready(v) = a.as_mut().poll(cx)
        {
            ra = Some(v);
        }
        if rb.is_none()
            && let Poll::Ready(v) = b.as_mut().poll(cx)
        {
            rb = Some(v);
        }
        if ra.is_some() && rb.is_some() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await;
    (ra.expect("a is ready"), rb.expect("b is ready"))
}

/// Where a position stands, if it exists.
pub(crate) fn state(a: &Agreement, n: u16) -> Option<&PositionState> {
    a.position(pid(n)).map(|p| &p.state)
}

pub(crate) fn is_active(a: &Agreement, n: u16) -> bool {
    matches!(state(a, n), Some(PositionState::Active))
}

pub(crate) fn is_cancelled(a: &Agreement, n: u16) -> bool {
    matches!(state(a, n), Some(PositionState::Cancelled(_)))
}

pub(crate) fn is_fulfilled(a: &Agreement, n: u16) -> bool {
    matches!(state(a, n), Some(PositionState::Fulfilled { .. }))
}

/// The numbers as position ids.
pub(crate) fn ids(ns: &[u16]) -> Vec<PositionId> {
    ns.iter().map(|n| pid(*n)).collect()
}

/// `t` plus `secs` seconds.
pub(crate) fn plus(t: Utc, secs: i64) -> Utc {
    Utc::from_millis(t.millis() + secs * 1000)
}

/// The key of a lock.
pub(crate) fn key(offer: &Reference, n: u16) -> crate::agreements_v1::Key {
    crate::agreements_v1::Key {
        offer: offer.clone(),
        position: pid(n),
    }
}
