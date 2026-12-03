//! The outbox: the order per agreement, `Discarded` after a failing W1a, calls at the same time (draft 2.2, R9).
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, both, far, ids, key, plus};
use super::holder::Holder;
use super::scenes::{pairs, service};
use super::scenes_locks as scenes;
use crate::agreements_v1::{
    BasicValue, CancelReason, Clash, Delivery, Error, OutboxKind, OutboxState, PersonRef,
    PositionState, Reference, ReleaseReason,
};
use crate::fake::LockState;
use crate::sample::build::{iri, note, person};

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    order(cx, &s, &b).await;
    discarded(cx, &s, &b).await;
    simultaneous(cx, &s, &b).await;
    cancel_against_fulfil(cx, &s, &b).await;
}

fn by_party() -> CancelReason {
    CancelReason::ByParty(note("zzconf"))
}

async fn order(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(d) = cx.accepted("outbox", s, b, pairs(s, b)).await else {
        return;
    };
    let (ds, db) = (cx.desk(s), cx.desk(b));
    let _ = db.fulfil(&d.offer, ids(&[1]), None).await;
    let _ = ds.cancel(&d.offer, Some(ids(&[3])), by_party()).await;
    let Ok(view) = ds.outbox(&d.offer).await else {
        return cx.ensure(false, "outbox: the sender can read his outbox");
    };
    let seqs: Vec<u64> = view.entries.iter().map(|e| e.seq).collect();
    cx.ensure(
        seqs == [1, 2, 3],
        "outbox: seq counts 1, 2, 3 per agreement, no gap",
    );
    cx.ensure(
        matches!(
            view.entries.first().map(|e| &e.kind),
            Some(OutboxKind::Accept)
        ) && matches!(
            view.entries.get(1).map(|e| &e.kind),
            Some(OutboxKind::Fulfil)
        ) && matches!(
            view.entries.get(2).map(|e| &e.kind),
            Some(OutboxKind::Cancel(_))
        ),
        "outbox: the accept comes before every later fulfil and cancel",
    );
    cx.ensure(
        view.entries
            .get(2)
            .is_some_and(|e| e.positions == ids(&[3, 4])),
        "outbox: a partial cancel names its cascade in the SAME entry",
    );
    cx.ensure(
        view.state == Some(OutboxState::Sent),
        "outbox: a sent offer is Sent",
    );
    cx.ensure(
        db.outbox(&d.offer)
            .await
            .is_ok_and(|v| v.state.is_none() && v.entries == view.entries),
        "outbox: the decider reads the same entries, but never the state of the sender's offer",
    );
    let mut got = Vec::new();
    while let Some(e) = cx.fx.deliver(&d.offer) {
        got.push(e.seq);
    }
    if got.is_empty() {
        return cx.skip("outbox: the provider cannot deliver");
    }
    cx.ensure(
        got == [1, 2, 3],
        "outbox: delivered strictly in seq order, each once",
    );
    cx.ensure(
        ds.outbox(&d.offer)
            .await
            .is_ok_and(|v| v.entries.iter().all(|e| e.delivery == Delivery::Delivered)),
        "outbox: after the delivery every entry is Delivered",
    );
}

/// A draft in the outbox that W1a could not send because the second lock failed.
async fn discarded(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let now = cx.fx.now().unwrap_or_else(far);
    let until = plus(now, 3600);
    let draft = cx.draft("w1a", b, scenes::seat_and_ticket(s, b));
    let holder = Holder::new(s);
    // Somebody else holds the key of position 3 with other values: the second hold fails (HoldMismatch).
    let blocker = holder.hold(&draft.offer, &draft.positions[2], plus(until, 60));
    cx.ensure(blocker.is_ok(), "w1a: setup of the blocking lock");
    let ds = cx.desk(s);
    let r = holder
        .w1a(&*ds, &draft, &draft.offer.canonical(), until)
        .await;
    cx.ensure(
        matches!(r, Err(Error::Conflict(Clash::HoldMismatch))),
        "w1a: a failing hold fails the whole try",
    );
    cx.ensure(
        holder.state(&draft.offer, ids(&[1])[0])
            == Some(LockState::Released(ReleaseReason::NotSent)),
        "w1a: the lock already got is released with NotSent",
    );
    cx.ensure(
        ds.outbox(&draft.offer)
            .await
            .is_ok_and(|v| v.state == Some(OutboxState::Discarded)),
        "w1a: the entry in the outbox is Discarded",
    );
    cx.ensure(
        matches!(
            ds.offer(&draft.offer, Vec::new()).await,
            Err(Error::Conflict(Clash::WrongState))
        ),
        "w1a: a discarded entry cannot be sent",
    );
    cx.ensure(
        cx.desk(b).get(&draft.offer).await.is_err(),
        "w1a: the home never saw the offer",
    );
    cx.ensure(
        ds.discard(&draft.offer).await.is_ok(),
        "w1a: discard twice is a success",
    );
    cx.ensure(
        cx.desk(b).discard(&draft.offer).await.is_err(),
        "w1a: only the sender discards",
    );
    // A new try is a NEW prepare with a new token and a new offer.
    let again = cx.draft("w1a-again", b, scenes::seat_and_ticket(s, b));
    let r: Result<Reference, Error> = holder
        .w1a(&*ds, &again, &again.offer.canonical(), until)
        .await;
    cx.ensure(
        r.is_ok(),
        "w1a: a new prepare with a new token goes through",
    );
    cx.ensure(
        ds.outbox(&again.offer)
            .await
            .is_ok_and(|v| v.state == Some(OutboxState::Sent)),
        "w1a: the new one is Sent",
    );
    cx.ensure(
        ds.discard(&again.offer).await.is_err(),
        "w1a: a sent offer cannot be discarded",
    );
    let _ = iri("https://market.example/");
}

async fn simultaneous(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(d) = cx.accepted("both", s, b, pairs(s, b)).await else {
        return;
    };
    let (ds, db) = (cx.desk(s), cx.desk(b));
    let (x, y) = both(
        ds.cancel(&d.offer, Some(ids(&[1])), by_party()),
        db.cancel(&d.offer, Some(ids(&[3])), by_party()),
    )
    .await;
    cx.ensure(
        x.is_ok() && y.is_ok(),
        "both: partial cancels of two positions at once both succeed",
    );
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    cx.ensure(
        [1, 2, 3, 4].iter().all(|n| {
            matches!(
                a.position(ids(&[*n])[0]).map(|p| &p.state),
                Some(PositionState::Cancelled(_))
            )
        }),
        "both: both cascades are in",
    );
    let seqs = ds
        .outbox(&d.offer)
        .await
        .map(|v| v.entries.iter().map(|e| e.seq).collect::<Vec<_>>());
    cx.ensure(
        seqs.is_ok_and(|v| v == [1, 2, 3]),
        "both: two cancel entries, seq without a gap or a double",
    );
    // The SAME position from both sides: one entry, the second call is a success without a change.
    let Some(d) = cx.accepted("both2", s, b, pairs(s, b)).await else {
        return;
    };
    let (x, y) = both(
        ds.cancel(&d.offer, Some(ids(&[1])), by_party()),
        db.cancel(&d.offer, Some(ids(&[1])), by_party()),
    )
    .await;
    cx.ensure(
        x.is_ok() && y.is_ok(),
        "both: the same position cancelled by both: both succeed",
    );
    let n = ds.outbox(&d.offer).await.map(|v| v.entries.len());
    cx.ensure(
        n.is_ok_and(|n| n == 2),
        "both: ONE cancel entry for the position, not two",
    );
    let _ = key(&d.offer, 1);
}

async fn cancel_against_fulfil(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let evidence = iri("https://market.example/passages/zzconf-w2b");
    for (label, cancel_first) in [("w2b-c", true), ("w2b-f", false)] {
        let Some(d) = cx.accepted(label, s, b, service(s, b)).await else {
            return;
        };
        let (ds, db) = (cx.desk(s), cx.desk(b));
        if cancel_first {
            let _ = db.cancel(&d.offer, Some(ids(&[1])), by_party()).await;
            let r = ds.fulfil(&d.offer, ids(&[1]), Some(evidence.clone())).await;
            cx.ensure(
                matches!(r, Err(Error::Conflict(Clash::WrongState))),
                "w2b: a fulfil after the cancellation is WrongState (the passage is flagged)",
            );
            let seen = cx.get(&d, s).await;
            cx.ensure(
                seen.is_some_and(|a| {
                    matches!(
                        a.position(ids(&[1])[0]).map(|p| &p.state),
                        Some(PositionState::Cancelled(_))
                    )
                }),
                "w2b: nothing is turned back",
            );
        } else {
            let _ = ds.fulfil(&d.offer, ids(&[1]), Some(evidence.clone())).await;
            let r = db.cancel(&d.offer, Some(ids(&[1])), by_party()).await;
            cx.ensure(
                matches!(r, Err(Error::Conflict(Clash::WrongState))),
                "w2b: a cancel after the fulfil is WrongState",
            );
            let kinds = ds.outbox(&d.offer).await.map(|v| v.entries.len());
            cx.ensure(
                kinds.is_ok_and(|n| n == 2),
                "w2b: the failed cancel left no entry",
            );
        }
    }
    let Some(d) = cx.accepted("w2b-both", s, b, service(s, b)).await else {
        return;
    };
    let (ds, db) = (cx.desk(s), cx.desk(b));
    let (c, f) = both(
        db.cancel(&d.offer, Some(ids(&[1])), by_party()),
        ds.fulfil(&d.offer, ids(&[1]), Some(evidence)),
    )
    .await;
    cx.ensure(
        c.is_ok() != f.is_ok(),
        "w2b: at the same time exactly one of cancel and fulfil wins",
    );
}
