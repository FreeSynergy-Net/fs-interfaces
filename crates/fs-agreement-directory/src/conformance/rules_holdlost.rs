//! `HoldLost` at the home: as a whole, only unprotected positions, accept and fulfilment first (draft 2.2, K-F3-1,
//! R3a). Needs the clock of the provider; without it the rules are SKIPPED.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait and the hooks).

use super::cx::{Cx, ids, plus};
use super::holder::Holder;
use super::scenes::service;
use super::scenes_locks as scenes;
use crate::agreements_v1::{
    AgreementState, CancelReason, Delivery, Error, OutboxKind, PersonRef, PositionState,
};
use crate::fake::LockState;
use crate::sample::build::{iri, person};

const HOUR: i64 = 3600;

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    let Some(now) = cx.fx.now() else {
        return cx.skip("holdlost: the provider has no clock");
    };
    if !cx.fx.advance(0) {
        return cx.skip("holdlost: the provider cannot let time pass");
    }
    whole_and_dropped(cx, &s, &b, now).await;
    // The clock moved: every scene takes its own `now`.
    let now = cx.fx.now().unwrap_or(now);
    after_delivery(cx, &s, &b, now).await;
    let now = cx.fx.now().unwrap_or(now);
    with_fulfilled(cx, &s, &b, now).await;
    without_lock(cx, &s, &b).await;
}

fn lost(a: &crate::agreements_v1::Agreement, n: u16) -> bool {
    matches!(
        a.position(ids(&[n])[0]).map(|p| &p.state),
        Some(PositionState::Cancelled(CancelReason::HoldLost))
    )
}

/// Not delivered, nothing fulfilled: the accept is dropped and ALL positions fall at once.
async fn whole_and_dropped(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    now: crate::agreements_v1::Utc,
) {
    let Some(d) = cx
        .accepted_until(
            "hl-whole",
            s,
            b,
            scenes::seat_and_ticket(s, b),
            plus(now, HOUR),
        )
        .await
    else {
        return;
    };
    cx.fx.advance(2 * HOUR);
    let (ds, a) = (cx.desk(s), cx.get(&d, s).await);
    cx.ensure(
        a.as_ref().is_some_and(|a| (1..=4).all(|n| lost(a, n))),
        "holdlost: when the earliest lock runs out before the delivery ALL positions fall, none stays",
    );
    cx.ensure(
        a.as_ref()
            .is_some_and(|a| a.state == AgreementState::Cancelled),
        "holdlost: the derived state is cancelled",
    );
    let view = ds.outbox(&d.offer).await.ok();
    cx.ensure(
        view.as_ref().is_some_and(|v| {
            v.entries.len() == 2
                && v.entries[0].kind == OutboxKind::Accept
                && v.entries[0].delivery == Delivery::Discarded
                && v.entries[1].kind == OutboxKind::Cancel(CancelReason::HoldLost)
                && v.entries[1].positions == ids(&[1, 2, 3, 4])
        }),
        "holdlost: the undelivered accept is dropped, CancelAgreement(HoldLost) with ALL positions follows",
    );
    cx.fx.advance(HOUR);
    cx.ensure(
        ds.outbox(&d.offer)
            .await
            .is_ok_and(|v| v.entries.len() == 2),
        "holdlost: it happens once (a later sweep adds nothing)",
    );
    let Some(e) = cx.fx.deliver(&d.offer) else {
        return cx.skip("holdlost: the provider cannot deliver");
    };
    cx.ensure(e.seq == 2, "holdlost: only the cancellation is delivered");
}

/// Delivered in time: the deadline is gone; W1b fails the confirm and cancels as a whole, never in parts.
async fn after_delivery(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    now: crate::agreements_v1::Utc,
) {
    let Some(d) = cx
        .accepted_until(
            "hl-late",
            s,
            b,
            scenes::seat_and_ticket(s, b),
            plus(now, HOUR),
        )
        .await
    else {
        return;
    };
    let ds = cx.desk(s);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let holder = Holder::new(s);
    let _ = holder.take_all(&a, plus(now, HOUR), None);
    let id = a.id.clone().unwrap_or_else(|| d.offer.clone());
    let r = ds
        .cancel(&id, Some(ids(&[3])), CancelReason::HoldLost)
        .await;
    cx.ensure(
        matches!(r, Err(Error::Invalid(_))),
        "holdlost: HoldLost is only a whole, a list of positions is Invalid",
    );
    let Some(first) = cx.fx.deliver(&d.offer) else {
        return cx.skip("holdlost: the provider cannot deliver");
    };
    cx.ensure(
        first.kind == OutboxKind::Accept,
        "holdlost: the accept is delivered first",
    );
    cx.fx.advance(2 * HOUR);
    let seen = cx.get(&d, s).await;
    cx.ensure(
        seen.is_some_and(|a| (1..=4).all(|n| super::cx::is_active(&a, n))),
        "holdlost: after the delivery the term of the home is gone (W1b decides)",
    );
    // W1b at the sender: his lock has run out, the confirm fails, he cancels HoldLost as a whole.
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let sent = holder.w1b(&*ds, &a, plus(now, 2 * HOUR)).await;
    cx.ensure(
        sent.is_ok_and(|x| x),
        "holdlost: a confirm that fails makes W1b send the cancellation",
    );
    let seen = cx.get(&d, s).await;
    cx.ensure(
        seen.is_some_and(|a| (1..=4).all(|n| lost(&a, n))),
        "holdlost: the cancellation of W1b is a whole too",
    );
    cx.ensure(
        holder.state(&d.offer, ids(&[1])[0]) == Some(LockState::Held),
        "holdlost: W1b frees nothing itself (the holder rule decides, R5)",
    );
}

/// A position is already fulfilled (admission before the delivery): nothing is dropped; the protected ones stay.
async fn with_fulfilled(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    now: crate::agreements_v1::Utc,
) {
    let Some(d) = cx
        .accepted_until(
            "hl-ful",
            s,
            b,
            scenes::seat_and_ticket(s, b),
            plus(now, HOUR),
        )
        .await
    else {
        return;
    };
    let ds = cx.desk(s);
    let evidence = iri("https://market.example/passages/zzconf-hl");
    let r = ds.fulfil(&d.offer, ids(&[1]), Some(evidence)).await;
    cx.ensure(
        r.is_ok(),
        "holdlost: setup, the holder fulfils the seat with the passage",
    );
    cx.fx.advance(2 * HOUR);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    cx.ensure(
        super::cx::is_fulfilled(&a, 1) && super::cx::is_active(&a, 2),
        "holdlost: the fulfilled position stays, the protected payment stays Active (R3a)",
    );
    cx.ensure(
        lost(&a, 3) && lost(&a, 4),
        "holdlost: the unprotected positions fall",
    );
    cx.ensure(
        a.state == AgreementState::Accepted,
        "holdlost: the agreement stays accepted",
    );
    let mut kinds = Vec::new();
    while let Some(e) = cx.fx.deliver(&d.offer) {
        kinds.push((e.kind.clone(), e.positions));
    }
    if kinds.is_empty() {
        return cx.skip("holdlost: the provider cannot deliver");
    }
    cx.ensure(
        kinds.len() == 3
            && kinds[0].0 == OutboxKind::Accept
            && kinds[1] == (OutboxKind::Fulfil, ids(&[1]))
            && kinds[2] == (OutboxKind::Cancel(CancelReason::HoldLost), ids(&[3, 4])),
        "holdlost: the outbox delivers accept, fulfilment, then the cancellation of the unprotected ones only",
    );
}

/// No unconfirmed lock of the sender: no deadline at all (B-3).
async fn without_lock(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(d) = cx.accepted("hl-none", s, b, service(s, b)).await else {
        return;
    };
    cx.fx.advance(10 * 24 * HOUR);
    let seen = cx.get(&d, s).await;
    cx.ensure(
        seen.is_some_and(|a| (1..=2).all(|n| super::cx::is_active(&a, n))),
        "holdlost: without a lock of the sender there is no deadline",
    );
    cx.ensure(
        cx.desk(s)
            .outbox(&d.offer)
            .await
            .is_ok_and(|v| v.entries.len() == 1),
        "holdlost: only the accept is queued, it is delivered without a term",
    );
}
