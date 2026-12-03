//! The cases 2, 3 and 4 of R5 "Ende der Sperre" at the holder: a handed-over thing, a lent thing and its Return, a
//! seat with and without an end (case 1 and the holder rule are in `rules_holder.rs`).
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, far, ids};
use super::holder::Holder;
use super::scenes::{deposit, held_service};
use super::scenes_locks as scenes;
use crate::agreements_v1::{
    CancelCause, CancelReason, Decision, LockContext, PersonRef, ReleaseReason, Utc,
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
    cases(cx, &s, &b, now).await;
}

/// Cases 2, 3 and 4 of R5.
async fn cases(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef, now: Utc) {
    let hs = Holder::new(s);
    // Case 2: the ticket with a thing is handed over (Transfer).
    let Some(d) = cx
        .accepted("r5-2", s, b, scenes::seat_and_ticket(s, b))
        .await
    else {
        return;
    };
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let _ = hs.take_all(&a, far(), Some(now));
    let r = cx.desk(b).fulfil(&d.offer, ids(&[3]), None).await;
    cx.ensure(r.is_ok(), "r5: setup, the receiver confirms the handover");
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[3])[0]) == Some(LockState::Released(ReleaseReason::Fulfilled)),
        "r5 case 2: a handed-over thing (Transfer, Fulfilled) frees the lock",
    );
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Confirmed),
        "r5: a position that is still Active keeps its lock",
    );
    // Case 3: the lent thing waits for its Return; the Return ends it by arrival or by waiver.
    for (label, waive) in [("r5-3a", false), ("r5-3b", true)] {
        let Some(d) = cx.accepted(label, s, b, deposit(s, b)).await else {
            return;
        };
        let (ds, db) = (cx.desk(s), cx.desk(b));
        let hs = Holder::new(s);
        let Some(a) = cx.get(&d, s).await else {
            return;
        };
        let _ = hs.take_all(&a, far(), Some(now));
        let _ = db.fulfil(&d.offer, ids(&[1]), None).await;
        let Some(a) = cx.get(&d, s).await else {
            return;
        };
        hs.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
        cx.ensure(
            hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Confirmed),
            "r5 case 3: the lent thing keeps its lock until its Return is final",
        );
        let r = if waive {
            ds.cancel(&d.offer, Some(ids(&[4])), by_party()).await
        } else {
            ds.fulfil(&d.offer, ids(&[4]), None).await
        };
        cx.ensure(
            r.is_ok(),
            "r5: setup, the Return arrives or its receiver waives",
        );
        let Some(a) = cx.get(&d, s).await else {
            return;
        };
        hs.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
        cx.ensure(
            hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Released(ReleaseReason::Fulfilled)),
            "r5 case 3: a Return that arrived or was waived frees the lock",
        );
    }
    // Case 4: a seat with an end is free at its end; one without an end at once.
    let Some(d) = cx.accepted("r5-4a", s, b, held_service(s, b, true)).await else {
        return;
    };
    let hs = Holder::new(s);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let _ = hs.take_all(&a, far(), Some(now));
    let evidence = iri("https://market.example/passages/zzconf-r54");
    let r = cx.desk(s).fulfil(&d.offer, ids(&[1]), Some(evidence)).await;
    cx.ensure(r.is_ok(), "r5: setup, the holder fulfils a seat that ends");
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let seen = hs.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
    cx.ensure(
        matches!(seen.first(), Some((_, Decision::At(_)))),
        "r5 case 4: with a time.end in the future the lock is free AT that time (a step that survives a restart)",
    );
    let late = Utc::from_millis(4_000_000_000_000);
    hs.end_locks(&a, &ctx(CancelCause::Foreign, false, late));
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Released(ReleaseReason::Fulfilled)),
        "r5 case 4: once the end has passed the lock is free",
    );
    let Some(d) = cx.accepted("r5-4b", s, b, held_service(s, b, false)).await else {
        return;
    };
    let hs = Holder::new(s);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let _ = hs.take_all(&a, far(), Some(now));
    let _ = cx.desk(b).fulfil(&d.offer, ids(&[1]), None).await;
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Foreign, false, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Released(ReleaseReason::Fulfilled)),
        "r5 case 4: without a time.end the lock is free at once",
    );
}
