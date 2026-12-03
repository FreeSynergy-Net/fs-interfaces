//! The end of a lock at its HOLDER: the holder rule, R5 cases 1-4, W1e/W1g, the voucher, `release` on a key never
//! held, the closed offer (draft 2.2, R5, F3b K-F3-2). Whether a lock ends is decided by the shared
//! `release_decision`; the rules check what the holder then does.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, far, ids, key};
use super::holder::Holder;
use super::scenes_locks as scenes;
use crate::agreements_v1::{
    CancelCause, CancelReason, Clash, Decision, Error, LockContext, PersonRef, ReleaseReason, Utc,
};
use crate::fake::LockState;
use crate::sample::build::{iri, note, person};

fn ctx(cause: CancelCause, confirmed: bool, now: Utc) -> LockContext {
    LockContext {
        cause,
        confirmed,
        now,
    }
}

fn by_party() -> CancelReason {
    CancelReason::ByParty(note("zzconf"))
}

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    let now = cx
        .fx
        .now()
        .unwrap_or_else(|| Utc::from_millis(1_700_000_000_000));
    holder_rule(cx, &s, &b, now).await;
    voucher(cx, &s, &b, now).await;
    never_held(cx, &s);
    closed_offer(cx, &s, &b, now).await;
}

/// Case 1 and the holder rule: own cancellation frees at once, a foreign one or `HoldLost` only after the holder's
/// command.
async fn holder_rule(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef, now: Utc) {
    let Some(d) = cx.accepted("hr-swap", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let ds = cx.desk(s);
    let (hs, hb) = (Holder::new(s), Holder::new(b));
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    cx.ensure(
        hs.take_all(&a, far(), Some(now)).is_ok() && hb.take_all(&a, far(), Some(now)).is_ok(),
        "holder: setup, each party holds the lock of what he gives",
    );
    let r = ds.cancel(&d.offer, Some(ids(&[1])), by_party()).await;
    cx.ensure(r.is_ok(), "holder: setup, the sender cancels the swap");
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Own, false, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0])
            == Some(LockState::Released(ReleaseReason::PositionCancelled)),
        "holder: a cancellation the holder made himself frees at once (R5 case 1)",
    );
    let seen = hb.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
    cx.ensure(
        seen == [(ids(&[2])[0], Decision::AwaitConfirmation)]
            && hb.state(&d.offer, ids(&[2])[0]) == Some(LockState::Confirmed),
        "holder: a foreign cancellation (also by cascade) frees NOTHING without the holder's command",
    );
    hb.end_locks(&a, &ctx(CancelCause::Foreign, true, now));
    cx.ensure(
        hb.state(&d.offer, ids(&[2])[0])
            == Some(LockState::Released(ReleaseReason::HolderConfirmed)),
        "holder: after the command the lock is released with HolderConfirmed",
    );
    hb.end_locks(&a, &ctx(CancelCause::Foreign, true, now));
    cx.ensure(
        hb.state(&d.offer, ids(&[2])[0])
            == Some(LockState::Released(ReleaseReason::HolderConfirmed)),
        "holder: W1e and W1g may run on the same key, the second changes nothing",
    );
    // A foreign cancellation by the other side of a fresh deal, and HoldLost even from the holder's own call.
    let Some(d) = cx.accepted("hr-foreign", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let (db, ds) = (cx.desk(b), cx.desk(s));
    let hs = Holder::new(s);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let _ = hs.take_all(&a, far(), Some(now));
    let _ = db.cancel(&d.offer, Some(ids(&[1])), by_party()).await;
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Confirmed),
        "holder: the other party cancelled: the lock stays until the holder confirms",
    );
    let Some(d) = cx.accepted("hr-lost", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let hs = Holder::new(s);
    let _ = hs.take_all(&a, far(), Some(now));
    let id = a.id.clone().unwrap_or_else(|| d.offer.clone());
    let _ = ds.cancel(&id, None, CancelReason::HoldLost).await;
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Own, false, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Confirmed),
        "holder: HoldLost never frees by itself, even when the holder's own W1b sent it",
    );
}

/// The voucher: the buyer sends, the issuer (the decider) holds the lock of the payment the BUYER provides.
async fn voucher(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef, now: Utc) {
    let Some(d) = cx.accepted("voucher", b, s, scenes::voucher(s, b)).await else {
        return;
    };
    let hs = Holder::new(s);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let voucher = a.position(ids(&[2])[0]).cloned();
    let held = voucher.as_ref().is_some_and(|p| {
        hs.hold(&d.offer, p, far()).is_ok() && hs.res.confirm(&key(&d.offer, 2), now).is_ok()
    });
    cx.ensure(
        held,
        "voucher: setup, the issuer holds the lock of the voucher the buyer pays with",
    );
    let _ = cx
        .desk(b)
        .cancel(&d.offer, Some(ids(&[1])), by_party())
        .await;
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[2])[0]) == Some(LockState::Confirmed),
        "voucher: the buyer's cancellation does not free the issuer's voucher",
    );
    hs.end_locks(&a, &ctx(CancelCause::Foreign, true, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[2])[0])
            == Some(LockState::Released(ReleaseReason::HolderConfirmed)),
        "voucher: the ISSUER (the holder) frees it with his command",
    );
}

/// `release` on a key that was never held, and a second release with another reason.
fn never_held(cx: &mut Cx<'_>, s: &PersonRef) {
    let h = Holder::new(s);
    let offer = iri("https://market.example/offers/zzconf-never");
    let k = key(&offer, 7);
    cx.ensure(
        h.res.release(&k, ReleaseReason::Fulfilled).is_ok(),
        "release: a key never held is a success",
    );
    cx.ensure(
        h.res.state(&k).is_none(),
        "release: and it does not invent a lock",
    );
    let p = crate::sample::build::with_resource(
        crate::sample::build::commitment(
            s,
            s,
            crate::agreements_v1::Action::Transfer,
            "fs:Ticket",
            crate::sample::build::pieces("1"),
        ),
        "https://market.example/resources/zzconf-x",
    );
    let _ = h.res.hold(&k, p.resource.as_ref().unwrap_or(&offer), far());
    let _ = h.res.release(&k, ReleaseReason::Cancelled);
    let again = h.res.release(&k, ReleaseReason::Fulfilled);
    cx.ensure(
        again.is_ok() && h.res.state(&k) == Some(LockState::Released(ReleaseReason::Cancelled)),
        "release: the second call with another reason is a success, the first reason stays",
    );
}

/// K-F3-2: a closed offer is never revived; the sender frees at once on `withdraw`, on `reject`.
async fn closed_offer(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef, now: Utc) {
    for (label, withdraw) in [("k2-w", true), ("k2-r", false)] {
        let Some(d) = cx
            .offered_until(label, s, b, scenes::seat_and_ticket(s, b), far())
            .await
        else {
            return;
        };
        let (ds, db) = (cx.desk(s), cx.desk(b));
        let Ok(offered) = ds.get(&d.offer).await else {
            return;
        };
        let hs = Holder::new(s);
        let _ = hs.take_all(&offered, far(), Some(now));
        let rev = offered.revision;
        let closed = if withdraw {
            ds.withdraw(&d.offer).await
        } else {
            db.reject(&d.offer, note("no")).await
        };
        cx.ensure(closed.is_ok(), "k-f3-2: setup, the offer is closed");
        let reason = if withdraw {
            ReleaseReason::Withdrawn
        } else {
            ReleaseReason::Rejected
        };
        hs.release_all(&d.offer, reason);
        cx.ensure(
            hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Released(reason)),
            "k-f3-2: the holder frees with the reason of the closing",
        );
        let r = db.accept(&d.offer, rev, Vec::new()).await;
        cx.ensure(
            matches!(r, Err(Error::Conflict(Clash::WrongState))),
            "k-f3-2: a closed offer is never revived by accept",
        );
        cx.ensure(
            matches!(
                ds.offer(&d.offer, Vec::new()).await,
                Err(Error::Conflict(Clash::WrongState))
            ),
            "k-f3-2: and never sent again",
        );
    }
}
