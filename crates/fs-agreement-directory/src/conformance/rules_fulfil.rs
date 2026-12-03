//! `fulfil` (receiver, provider with evidence, idempotent) and the objection per position.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, is_cancelled, pid};
use super::scenes;
use crate::agreements_v1::{
    AgreementState, CancelReason, Clash, Denied, Error, PersonRef, PositionId, PositionState,
    Reference,
};
use crate::sample::build::{iri, note, person};

fn ids(ns: &[u16]) -> Vec<PositionId> {
    ns.iter().map(|n| pid(*n)).collect()
}

fn evidence(name: &str) -> Reference {
    iri(&format!("https://market.example/passages/{name}"))
}

fn denied<T>(r: &Result<T, Error>) -> bool {
    matches!(
        r,
        Err(Error::Forbidden {
            why: Denied::NotReceiver,
            ..
        })
    )
}

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    fulfil(cx, &s, &b).await;
    held(cx, &s, &b).await;
    objections(cx, &s, &b).await;
}

async fn fulfil(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let (ds, db) = (cx.desk(s), cx.desk(b));
    let Some(d) = cx.accepted("fulfil", s, b, scenes::service(s, b)).await else {
        return;
    };
    let r = ds.fulfil(&d.offer, ids(&[1]), None).await;
    cx.ensure(
        denied(&r),
        "fulfil: the provider without evidence cannot fulfil (NotReceiver)",
    );
    let r = db.fulfil(&d.offer, ids(&[2]), Some(evidence("pay"))).await;
    cx.ensure(
        denied(&r),
        "fulfil: the provider of a reciprocal never fulfils it, evidence or not",
    );
    let r = ds.fulfil(&d.offer, ids(&[1]), Some(evidence("p1"))).await;
    cx.ensure(
        r.as_ref().is_ok_and(|a| {
            a.position(pid(1)).map(|p| &p.state)
                == Some(&PositionState::Fulfilled {
                    by: s.clone(),
                    evidence: Some(evidence("p1")),
                })
        }),
        "fulfil: the provider of a service without a thing fulfils it with evidence",
    );
    let r = db.fulfil(&d.offer, ids(&[1]), None).await;
    cx.ensure(
        r.as_ref().is_ok_and(|a| {
            a.position(pid(1)).map(|p| &p.state)
                == Some(&PositionState::Fulfilled {
                    by: s.clone(),
                    evidence: Some(evidence("p1")),
                })
        }),
        "fulfil: a second fulfil is a success, the first evidence stays",
    );
    let r = db.fulfil(&d.offer, ids(&[9]), None).await;
    cx.ensure(
        matches!(r, Err(Error::Invalid(_))),
        "fulfil: an unknown position is Invalid",
    );
    let _ = db
        .cancel(
            &d.offer,
            Some(ids(&[3])),
            CancelReason::ByParty(note("zzconf")),
        )
        .await;
    let r = ds.fulfil(&d.offer, ids(&[3]), None).await;
    cx.ensure(
        r == Err(Error::Conflict(Clash::WrongState)),
        "fulfil: a cancelled position is WrongState",
    );
    let r = ds.fulfil(&d.offer, ids(&[2]), None).await;
    cx.ensure(
        r.as_ref()
            .is_ok_and(|a| a.state == AgreementState::Fulfilled),
        "fulfil: the receiver of the payment fulfils it, the agreement becomes fulfilled",
    );
    let _ = (&d.sender, &d.decider);
}

async fn held(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let ds = cx.desk(s);
    if let Some(d) = cx
        .accepted("held-end", s, b, scenes::held_service(s, b, true))
        .await
    {
        let r = ds.fulfil(&d.offer, ids(&[1]), Some(evidence("seat"))).await;
        cx.ensure(
            r.is_ok(),
            "fulfil: the provider with a thing, holding the lock and with time.end, fulfils",
        );
        let r = ds.fulfil(&d.offer, ids(&[2]), Some(evidence("seat"))).await;
        cx.ensure(
            r.is_ok(),
            "fulfil: the receiver of the payment may name evidence too",
        );
    }
    if let Some(d) = cx
        .accepted("held-open", s, b, scenes::held_service(s, b, false))
        .await
    {
        let r = ds.fulfil(&d.offer, ids(&[1]), Some(evidence("seat"))).await;
        cx.ensure(
            denied(&r),
            "fulfil: the provider with a thing but without time.end cannot fulfil",
        );
        let r = cx.desk(b).fulfil(&d.offer, ids(&[1]), None).await;
        cx.ensure(
            r.is_ok(),
            "fulfil: the receiver fulfils a position with a thing",
        );
    }
}

async fn objections(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let (ds, db) = (cx.desk(s), cx.desk(b));
    let why = note("not delivered");
    if let Some(d) = cx.accepted("object", s, b, scenes::service(s, b)).await {
        let _ = ds.fulfil(&d.offer, ids(&[1]), Some(evidence("p2"))).await;
        let r = ds.object(&d.offer, Some(ids(&[1])), why.clone()).await;
        cx.ensure(
            matches!(
                r,
                Err(Error::Forbidden {
                    why: Denied::NotParty,
                    ..
                })
            ),
            "object: nobody objects to his own fulfilment",
        );
        let r = db.object(&d.offer, Some(ids(&[2])), why.clone()).await;
        cx.ensure(
            r == Err(Error::Conflict(Clash::WrongState)),
            "object: an active position has nothing to object to",
        );
        let r = db.object(&d.offer, Some(ids(&[1])), why.clone()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|o| o.len() == 1 && o[0].position == pid(1) && o[0].by.id == b.id),
            "object: the counterparty objects to a fulfilled position, also while the agreement is accepted",
        );
        let a = cx.get(&d, b).await;
        cx.ensure(
            a.is_some_and(|a| a.state == AgreementState::Accepted && a.objections.len() == 1),
            "object: an objection changes no state and is kept at the agreement",
        );
        let _ = (
            ds.fulfil(&d.offer, ids(&[2]), None).await,
            ds.fulfil(&d.offer, ids(&[3]), None).await,
        );
        let r = db.object(&d.offer, None, why.clone()).await;
        cx.ensure(
            r.as_ref()
                .is_ok_and(|o| o.iter().any(|x| x.position == pid(1))),
            "object: None objects to everything the caller may object to",
        );
        let a = cx.get(&d, b).await;
        cx.ensure(
            a.is_some_and(|a| a.state == AgreementState::Fulfilled && a.objections.len() > 1),
            "object: also on a fulfilled agreement, the state stays fulfilled",
        );
    }
    if let Some(d) = cx
        .accepted("object-cancel", s, b, scenes::pairs(s, b))
        .await
    {
        let _ = ds
            .cancel(
                &d.offer,
                Some(ids(&[1])),
                CancelReason::ByParty(note("zzconf")),
            )
            .await;
        let r = db.object(&d.offer, Some(ids(&[1])), why.clone()).await;
        cx.ensure(
            r.is_ok(),
            "object: the counterparty objects to a position cancelled by the other party",
        );
        let r = db.object(&d.offer, None, why).await;
        cx.ensure(
            r.as_ref()
                .is_ok_and(|o| o.len() == 1 && o[0].position == pid(2)),
            "object: None includes what fell by cascade, not what a party cancelled by name",
        );
        let a = cx.get(&d, b).await;
        cx.ensure(
            a.is_some_and(|a| is_cancelled(&a, 1)),
            "object: an objection does not bring a position back",
        );
    }
}
