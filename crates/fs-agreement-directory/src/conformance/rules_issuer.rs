//! The lock of the ISSUER (voucher), `HoldLost` of everything undelivered, `HoldLost` only from the sender, and the
//! outbox for BOTH parties (draft 2.2, 3.7; review M1c-2b). Needs the clock of the provider; without it the clock
//! rules are SKIPPED.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait and the hooks).

use super::cx::{Cx, ids, plus};
use super::scenes_locks as scenes;
use crate::agreements_v1::{
    AgreementState, CancelReason, Delivery, Denied, Error, OutboxKind, OutboxState, PersonRef,
    PositionState,
};
use crate::sample::build::{note, person};

const HOUR: i64 = 3600;

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    from_the_sender_only(cx, &s, &b).await;
    both_read_the_outbox(cx, &s, &b).await;
    let Some(now) = cx.fx.now() else {
        return cx.skip("issuer: the provider has no clock");
    };
    if !cx.fx.advance(0) {
        return cx.skip("issuer: the provider cannot let time pass");
    }
    issuer_lock_has_no_deadline(cx, &s, &b, now).await;
    let now = cx.fx.now().unwrap_or(now);
    undelivered_partial_cancel(cx, &s, &b, now).await;
}

/// `HoldLost` as the reason of a call: only the sender (W1b); the decider is no party to it.
async fn from_the_sender_only(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(d) = cx.accepted("hl-caller", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let r = cx
        .desk(b)
        .cancel(&d.offer, None, CancelReason::HoldLost)
        .await;
    cx.ensure(
        matches!(
            r,
            Err(Error::Forbidden {
                why: Denied::NotParty,
                ..
            })
        ),
        "hl-caller: the decider cannot send HoldLost (he could disguise his own cancellation)",
    );
    let a = cx.get(&d, s).await;
    cx.ensure(
        a.is_some_and(|a| a.state == AgreementState::Accepted),
        "hl-caller: nothing changed after the refusal",
    );
    let r = cx
        .desk(s)
        .cancel(&d.offer, None, CancelReason::HoldLost)
        .await;
    cx.ensure(r.is_ok(), "hl-caller: the sender sends HoldLost (W1b)");
}

/// The entries of the outbox are readable by both parties; the state of the `OfferAgreement` only by the sender.
async fn both_read_the_outbox(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(d) = cx.accepted("outbox-both", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let (vs, vb) = (
        cx.desk(s).outbox(&d.offer).await,
        cx.desk(b).outbox(&d.offer).await,
    );
    cx.ensure(
        vs.as_ref()
            .is_ok_and(|v| v.state == Some(OutboxState::Sent) && v.entries.len() == 1),
        "outbox-both: the sender reads the entries and the state of his offer",
    );
    cx.ensure(
        vb.as_ref()
            .is_ok_and(|v| v.state.is_none() && v.entries.len() == 1),
        "outbox-both: the decider reads the entries, never the state of the sender's offer",
    );
    let same_id = vs
        .ok()
        .zip(vb.ok())
        .is_some_and(|(x, y)| x.entries[0].id == y.entries[0].id);
    cx.ensure(same_id, "outbox-both: both see the same activity id");
    let r = cx.desk(&person("zzconf-nobody")).outbox(&d.offer).await;
    cx.ensure(
        r == Err(Error::NotFound),
        "outbox-both: a stranger sees nothing",
    );
}

/// The buyer sends, the issuer (decider) holds the lock of the voucher: it is HIS lock, so it starts no
/// `HoldLost` deadline of the sender, and the window check does not count it.
async fn issuer_lock_has_no_deadline(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    now: crate::agreements_v1::Utc,
) {
    let Some(deal) = cx
        .offered_until("issuer", b, s, scenes::voucher(s, b), plus(now, HOUR))
        .await
    else {
        return;
    };
    let Some(a) = cx.get(&deal, s).await else {
        return cx.ensure(false, "issuer: the issuer reads the offer");
    };
    let soon = plus(now, 60);
    let r = cx
        .desk(s)
        .accept(
            &deal.offer,
            a.revision,
            super::cx::holds(&a.positions, s, soon),
        )
        .await;
    cx.ensure(
        r.is_ok(),
        "issuer: the lock of the issuer (ends in a minute) is no HoldExpired of the sender",
    );
    cx.fx.advance(2 * HOUR);
    let a = cx.get(&deal, s).await;
    cx.ensure(
        a.as_ref().is_some_and(|a| {
            a.state == AgreementState::Accepted
                && a.positions.iter().all(|p| p.state == PositionState::Active)
        }),
        "issuer: the issuer's lock runs out and nothing is cancelled (no HoldLost deadline of the sender)",
    );
}

/// A partial cancellation made BEFORE the delivery goes with the accept: `HoldLost` drops ALL that is undelivered
/// and names every cancelled position, so accept always comes before cancel at the receiver.
async fn undelivered_partial_cancel(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    now: crate::agreements_v1::Utc,
) {
    let Some(d) = cx
        .accepted_until(
            "hl-partial",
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
    let _ = ds
        .cancel(
            &d.offer,
            Some(ids(&[3])),
            CancelReason::ByParty(note("zzconf")),
        )
        .await;
    cx.fx.advance(2 * HOUR);
    let view = ds.outbox(&d.offer).await.ok();
    cx.ensure(
        view.as_ref().is_some_and(|v| {
            v.entries.len() == 3
                && v.entries[..2]
                    .iter()
                    .all(|e| e.delivery == Delivery::Discarded)
                && v.entries[2].kind == OutboxKind::Cancel(CancelReason::HoldLost)
                && v.entries[2].positions == ids(&[1, 2, 3, 4])
        }),
        "hl-partial: accept AND the earlier partial cancellation are dropped, HoldLost names all four",
    );
    let Some(first) = cx.fx.deliver(&d.offer) else {
        return cx.skip("hl-partial: the provider cannot deliver");
    };
    cx.ensure(
        first.seq == 3,
        "hl-partial: exactly ONE entry is delivered, the HoldLost cancellation",
    );
    let again = cx.fx.deliver(&d.offer);
    cx.ensure(again.is_none(), "hl-partial: nothing else is delivered");
}
