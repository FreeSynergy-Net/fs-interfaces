//! The context of a conformance run: the fixture, the report and the small helpers the rules share.
//!
//! Pattern: Test helper (a setup that fails is a failure of the rule "setup", never a panic).

use super::fixture::ConformanceFixture;
use crate::agreements_v1::{
    Agreement, AgreementDesk, AgreementDraft, BasicValue, HoldClaim, PersonRef, Position,
    PositionId, PositionState, Reference, Role, Utc,
};
use crate::sample::build::{draft, iri};
use std::sync::atomic::{AtomicU64, Ordering};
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

    /// Prepare, offer and accept a draft: the agreement is `Accepted`. `None` and a failure of the rule "setup".
    pub(crate) async fn accepted(
        &mut self,
        label: &str,
        sender: &PersonRef,
        decider: &PersonRef,
        ps: Vec<Position>,
    ) -> Option<Deal> {
        let d = self.draft(label, decider, ps);
        let home = iri("https://market.example/");
        let (s, c) = (self.desk(sender), self.desk(decider));
        let run = async {
            let offer = s
                .prepare(&home, d.clone(), &d.offer.canonical())
                .await
                .ok()?;
            s.offer(&offer, holds(&d.positions, sender)).await.ok()?;
            let rev = c.get(&offer).await.ok()?.revision;
            c.accept(&offer, rev, holds(&d.positions, decider))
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

    pub(crate) async fn get(&self, deal: &Deal, who: &PersonRef) -> Option<Agreement> {
        self.desk(who).get(&deal.offer).await.ok()
    }
}

/// The locks of the positions `who` provides with a thing (not a Return).
fn holds(ps: &[Position], who: &PersonRef) -> Vec<HoldClaim> {
    ps.iter()
        .filter(|p| p.role != Role::Return && p.commitment.resource.is_some())
        .filter(|p| p.commitment.provider.id == who.id)
        .map(|p| {
            (
                p.id,
                iri(&format!(
                    "https://market.example/holds/zzconf/{}",
                    p.id.get()
                )),
                Utc::from_millis(4_000_000_000_000),
            )
        })
        .collect()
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
