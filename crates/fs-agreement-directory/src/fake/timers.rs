//! The timers of the home in the fake: the clock, the `HoldLost` sweep and the cleaning at start (draft 2.2, 2.4).
//!
//! Pattern: Fake over Specification - the decisions are `plan_hold_lost` and `stale_bookings`; the fake only
//! applies what they plan.

use super::state::FakeDesk;
use super::store::Inner;
use crate::agreements_v1::{
    CancelReason, Delivery, Key, OutboxKind, Utc, apply, plan_hold_lost, stale_bookings,
};

impl Inner {
    /// Free the booking of every listed position of the agreement (step 4 of R9).
    pub(crate) fn release_bookings(
        &mut self,
        offer: &crate::agreements_v1::Reference,
        ids: &[crate::agreements_v1::PositionId],
    ) {
        for id in ids {
            self.ledger.release(&Key {
                offer: offer.clone(),
                position: *id,
            });
        }
    }

    /// The `HoldLost` rule for every agreement at `now`.
    pub(crate) fn sweep(&mut self, now: Utc) {
        for i in 0..self.agreements.len() {
            let offer = self.agreements[i].offer.clone();
            let delivered = self.accept_delivered(&offer);
            let Some(plan) = plan_hold_lost(&self.agreements[i], now, delivered) else {
                continue;
            };
            apply(&mut self.agreements[i], &plan.changes);
            if plan.drop_accept {
                for (o, e) in &mut self.outbox {
                    if *o == offer && e.kind == OutboxKind::Accept && e.delivery == Delivery::Queued
                    {
                        e.delivery = Delivery::Discarded;
                    }
                }
            }
            let ids: Vec<_> = plan.changes.iter().map(|c| c.position).collect();
            self.push_entry(
                &offer,
                OutboxKind::Cancel(CancelReason::HoldLost),
                ids.clone(),
            );
            self.release_bookings(&offer, &ids);
        }
    }
}

impl FakeDesk {
    /// The fake clock now (it ticks one second per call, like every operation).
    #[must_use]
    pub fn now(&self) -> Utc {
        self.lock().now()
    }

    /// Let `seconds` pass and run the `HoldLost` rule of the home.
    pub fn advance(&self, seconds: i64) {
        let mut g = self.lock();
        g.skew_ms += seconds * 1000;
        let now = g.now();
        g.sweep(now);
    }

    /// The next `cancel` stops after its transaction, before it frees the bookings (a crash between step 3 and 4 of R9).
    pub fn crash_before_release_once(&self) {
        self.lock().crash_before_release = true;
    }

    /// The agreement service starts again: bookings older than fifteen minutes that belong to no live position are
    /// freed (draft 2.4), and the `HoldLost` rule runs.
    pub fn restart(&self) {
        let mut g = self.lock();
        let now = g.now();
        let stale = stale_bookings(&g.ledger.all(), &g.agreements, now);
        for key in stale {
            g.ledger.release(&key);
        }
        g.sweep(now);
    }
}
