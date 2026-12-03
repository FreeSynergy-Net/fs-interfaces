//! Locks per position: the keys, accept books all or nothing, the window of the locks (draft 2.1, 2.2).
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait and the hooks of the
//! fixture; a hook that is missing SKIPS the rule).

use super::cx::{Cx, far, ids, key, plus};
use super::scenes_locks as scenes;
use crate::agreements_v1::{AgreementState, BasicValue, Clash, Error, PersonRef, Problem};
use crate::sample::build::{iri, person, pieces};

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    keys(cx, &s, &b).await;
    all_or_nothing(cx, &s, &b).await;
    window(cx, &s, &b).await;
    lock_duty(cx, &s, &b).await;
}

/// A position with a thing needs its lock: the sender at `offer`, the decider at `accept` (draft 2.2 step 1, R5).
async fn lock_duty(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let d = cx.draft("duty", b, scenes::swap(s, b));
    let ds = cx.desk(s);
    let Ok(offer) = ds
        .prepare(
            &iri("https://market.example/"),
            d.clone(),
            &d.offer.canonical(),
        )
        .await
    else {
        return cx.ensure(false, "duty: setup, the swap is prepared");
    };
    let r = ds.offer(&offer, Vec::new()).await;
    cx.ensure(
        matches!(r, Err(Error::Invalid(p)) if p.contains(&Problem::Field("hold"))),
        "duty: an offer without the locks of the sender is Invalid(hold)",
    );
    let Some(sent) = cx
        .offered_until("duty-b", s, b, scenes::swap(s, b), far())
        .await
    else {
        return;
    };
    let Some(a) = cx.get(&sent, b).await else {
        return;
    };
    let r = cx.desk(b).accept(&sent.offer, a.revision, Vec::new()).await;
    cx.ensure(
        matches!(r, Err(Error::Invalid(p)) if p.contains(&Problem::Field("hold"))),
        "duty: an accept without the locks of the decider is Invalid(hold)",
    );
}

async fn keys(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let intent = iri(&format!(
        "https://market.example/intents/{}",
        cx.uniq("keys")
    ));
    let Some(q) = cx.fx.quantity() else {
        return cx.skip("keys: no quantity of this provider");
    };
    if !cx.fx.set_capacity(&intent, &pieces("10")) {
        return cx.skip("keys: capacity cannot be set");
    }
    let ps = scenes::booked_tickets(s, b, &intent.canonical());
    let Some(d) = cx.accepted("keys", s, b, ps).await else {
        return;
    };
    for n in [1, 2] {
        let booked = q.booked(&key(&d.offer, n)).await.ok().flatten();
        cx.ensure(
            booked.is_some_and(|x| x.intent == intent && x.amount == pieces("1")),
            "keys: every position with an intent has ITS OWN booking under Key{offer, n}",
        );
    }
    for n in [3, 4] {
        let booked = q.booked(&key(&d.offer, n)).await.ok().flatten();
        cx.ensure(
            booked.is_none(),
            "keys: a position without an intent books nothing",
        );
    }
}

async fn all_or_nothing(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(q) = cx.fx.quantity() else {
        return cx.skip("accept: no quantity of this provider");
    };
    let intent = iri(&format!(
        "https://market.example/intents/{}",
        cx.uniq("aon")
    ));
    if !cx.fx.set_capacity(&intent, &pieces("1")) {
        return cx.skip("accept: capacity cannot be set");
    }
    let ps = scenes::booked_tickets(s, b, &intent.canonical());
    let Some(d) = cx.offered_until("aon", s, b, ps, super::cx::far()).await else {
        return;
    };
    let (ds, db) = (cx.desk(s), cx.desk(b));
    let rev = db.get(&d.offer).await.map(|a| a.revision);
    let Ok(rev) = rev else {
        return cx.ensure(false, "accept: the offer is readable");
    };
    let r = db.accept(&d.offer, rev, Vec::new()).await;
    cx.ensure(
        matches!(&r, Err(Error::Conflict(Clash::NotEnough { positions })) if *positions == ids(&[2])),
        "accept: one short position fails the whole accept and is NAMED (NotEnough{positions})",
    );
    cx.ensure(
        q.booked(&key(&d.offer, 1)).await.ok().flatten().is_none(),
        "accept: the key booked by the failed call is freed again (all or nothing)",
    );
    cx.ensure(
        ds.get(&d.offer)
            .await
            .is_ok_and(|a| a.state == AgreementState::Offered),
        "accept: after the failure the agreement is still offered",
    );
    cx.fx.set_capacity(&intent, &pieces("0"));
    let r = db.accept(&d.offer, rev, Vec::new()).await;
    cx.ensure(
        matches!(&r, Err(Error::Conflict(Clash::NotEnough { positions })) if *positions == ids(&[1, 2])),
        "accept: ALL positions that do not fit are named, not only the first",
    );
    cx.fx.set_capacity(&intent, &pieces("5"));
    let r = db.accept(&d.offer, rev, Vec::new()).await;
    cx.ensure(
        r.is_ok(),
        "accept: the same offer can be accepted when the quantity is there",
    );
    let again = db.accept(&d.offer, rev, Vec::new()).await;
    cx.ensure(
        matches!(again, Err(Error::Conflict(Clash::WrongState))),
        "accept: a second accept is WrongState and books nothing twice",
    );
    cx.ensure(
        q.booked(&key(&d.offer, 2)).await.ok().flatten().is_some(),
        "accept: after the success both keys are booked",
    );
}

async fn window(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(now) = cx.fx.now() else {
        return cx.skip("accept: the provider has no clock");
    };
    let Some(d) = cx
        .offered_until(
            "win",
            s,
            b,
            scenes::seat_and_ticket(s, b),
            plus(now, 5 * 60),
        )
        .await
    else {
        return;
    };
    let db = cx.desk(b);
    let Ok(rev) = db.get(&d.offer).await.map(|a| a.revision) else {
        return cx.ensure(false, "accept: the offer is readable");
    };
    let r = db.accept(&d.offer, rev, Vec::new()).await;
    cx.ensure(
        matches!(r, Err(Error::Conflict(Clash::HoldExpired))),
        "accept: the sender's lock ends within ten minutes: HoldExpired",
    );
    let Some(d) = cx
        .accepted_until("win2", s, b, scenes::seat_and_ticket(s, b), plus(now, 3600))
        .await
    else {
        return;
    };
    let seen = cx.get(&d, b).await;
    cx.ensure(
        seen.is_some_and(|a| a.state == AgreementState::Accepted),
        "accept: a lock that lasts an hour carries the accept",
    );
    let Some(d) = cx
        .offered_until("win3", s, b, scenes::swap(s, b), plus(now, 3600))
        .await
    else {
        return;
    };
    let swap = scenes::swap(s, b);
    let own = super::cx::holds(&swap, b, plus(now, 60));
    let Ok(rev) = db.get(&d.offer).await.map(|a| a.revision) else {
        return cx.ensure(false, "accept: the offer is readable");
    };
    cx.ensure(
        db.accept(&d.offer, rev, own).await.is_ok(),
        "accept: the decider's OWN lock, already confirmed in W1c, does not count for the window",
    );
}
