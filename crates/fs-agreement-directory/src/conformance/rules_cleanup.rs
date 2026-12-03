//! The cleaning at the start of the agreement service (draft 2.4, K-F3-3), also after a crash between the partial
//! cancellation transaction and its `release`. Needs the hooks of the fixture; without them the rules are SKIPPED.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait and the hooks).

use super::cx::{Cx, ids, key};
use super::scenes_locks as scenes;
use crate::agreements_v1::{BasicValue, PersonRef};
use crate::sample::build::{iri, note, person, pieces};

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    let Some(q) = cx.fx.quantity() else {
        return cx.skip("cleaning: no quantity of this provider");
    };
    if cx.fx.now().is_none() || !cx.fx.advance(0) || !cx.fx.restart() {
        return cx.skip("cleaning: the provider cannot let time pass or restart");
    }
    let intent = iri(&format!(
        "https://market.example/intents/{}",
        cx.uniq("clean")
    ));
    if !cx.fx.set_capacity(&intent, &pieces("50")) {
        return cx.skip("cleaning: capacity cannot be set");
    }
    orphan_and_live(cx, &*q, &s, &b, &intent).await;
    crash_after_partial_cancel(cx, &*q, &s, &b, &intent).await;
}

async fn orphan_and_live(
    cx: &mut Cx<'_>,
    q: &dyn fs_proposal_directory::proposals_v1::IntentQuantity,
    s: &PersonRef,
    b: &PersonRef,
    intent: &crate::agreements_v1::Reference,
) {
    let Some(d) = cx
        .accepted(
            "clean-1",
            s,
            b,
            scenes::booked_pairs(s, b, &intent.canonical()),
        )
        .await
    else {
        return;
    };
    let orphan = key(
        &iri(&format!(
            "https://market.example/offers/{}",
            cx.uniq("orphan")
        )),
        1,
    );
    cx.ensure(
        q.commit(intent, &orphan, &pieces("1")).await.is_ok(),
        "cleaning: setup, a booking that no agreement owns (a crash between commit and the transaction)",
    );
    cx.fx.restart();
    cx.ensure(
        q.booked(&orphan).await.ok().flatten().is_some(),
        "cleaning: a booking younger than fifteen minutes is left alone",
    );
    cx.fx.advance(16 * 60);
    cx.fx.restart();
    cx.ensure(
        q.booked(&orphan).await.ok().flatten().is_none(),
        "cleaning: a booking older than fifteen minutes without a live position is freed",
    );
    cx.ensure(
        q.booked(&key(&d.offer, 1)).await.ok().flatten().is_some()
            && q.booked(&key(&d.offer, 3)).await.ok().flatten().is_some(),
        "cleaning: the bookings of Active positions stay, however old",
    );
    let _ = cx.desk(b).fulfil(&d.offer, ids(&[1]), None).await;
    cx.fx.advance(16 * 60);
    cx.fx.restart();
    cx.ensure(
        q.booked(&key(&d.offer, 1)).await.ok().flatten().is_some(),
        "cleaning: the booking of a Fulfilled position stays (the quantity is used up)",
    );
}

async fn crash_after_partial_cancel(
    cx: &mut Cx<'_>,
    q: &dyn fs_proposal_directory::proposals_v1::IntentQuantity,
    s: &PersonRef,
    b: &PersonRef,
    intent: &crate::agreements_v1::Reference,
) {
    let Some(d) = cx
        .accepted(
            "clean-2",
            s,
            b,
            scenes::booked_pairs(s, b, &intent.canonical()),
        )
        .await
    else {
        return;
    };
    let ds = cx.desk(s);
    if !cx.fx.crash_before_release_once() {
        return cx.skip("cleaning: the provider cannot simulate a crash");
    }
    let r = ds
        .cancel(
            &d.offer,
            Some(ids(&[1])),
            crate::agreements_v1::CancelReason::ByParty(note("zzconf")),
        )
        .await;
    cx.ensure(
        r.is_ok(),
        "cleaning: setup, the transaction of the partial cancellation is done",
    );
    cx.ensure(
        q.booked(&key(&d.offer, 1)).await.ok().flatten().is_some(),
        "cleaning: setup, the crash left the booking of the cancelled position behind",
    );
    cx.fx.advance(16 * 60);
    cx.fx.restart();
    cx.ensure(
        q.booked(&key(&d.offer, 1)).await.ok().flatten().is_none(),
        "cleaning: the booking of a position cancelled before the crash is freed at the start",
    );
    cx.ensure(
        q.booked(&key(&d.offer, 3)).await.ok().flatten().is_some(),
        "cleaning: the booking of the position that stayed Active is kept",
    );
    let r = ds
        .cancel(
            &d.offer,
            Some(ids(&[3])),
            crate::agreements_v1::CancelReason::ByParty(note("zzconf")),
        )
        .await;
    cx.ensure(
        r.is_ok() && q.booked(&key(&d.offer, 3)).await.ok().flatten().is_none(),
        "cleaning: without a crash the cancellation frees its bookings itself (step 4)",
    );
}
