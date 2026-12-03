//! Rights per role, R3 (cascade), R3a (protected positions), R4 (linked), the idempotent cancel, K3.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, is_active, is_cancelled, is_fulfilled, pid};
use super::scenes;
use crate::agreements_v1::{
    AgreementState, CancelReason, Clash, Denied, Error, PersonRef, PositionId, PositionState,
    Problem,
};
use crate::sample::build::{note, person};

fn ids(ns: &[u16]) -> Vec<PositionId> {
    ns.iter().map(|n| pid(*n)).collect()
}

fn why() -> CancelReason {
    CancelReason::ByParty(note("zzconf"))
}

fn denied(r: &Result<crate::agreements_v1::Agreement, Error>) -> bool {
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
    rights(cx, &s, &b).await;
    cascade(cx, &s, &b).await;
    protected(cx, &s, &b).await;
    linked(cx, &s, &b).await;
    idempotent(cx, &s, &b).await;
}

async fn rights(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let (ds, db) = (cx.desk(s), cx.desk(b));
    if let Some(d) = cx.accepted("rights", s, b, scenes::pairs(s, b)).await {
        let stranger = cx.desk(&person("zzconf-x"));
        let r = stranger.cancel(&d.offer, Some(ids(&[1])), why()).await;
        cx.ensure(
            r == Err(Error::NotFound),
            "rights: a stranger sees nothing (NotFound)",
        );
        let r = db.cancel(&d.offer, Some(ids(&[4])), why()).await;
        cx.ensure(
            denied(&r),
            "rights: the provider of a reciprocal cannot cancel it by list (NotReceiver)",
        );
        let r = ds.cancel(&d.offer, Some(ids(&[4])), why()).await;
        cx.ensure(
            r.as_ref()
                .is_ok_and(|a| is_cancelled(a, 4) && is_active(a, 3)),
            "rights: the receiver of a reciprocal waives it, no linked case",
        );
        let r = db.cancel(&d.offer, Some(ids(&[1])), why()).await;
        cx.ensure(
            r.as_ref()
                .is_ok_and(|a| is_cancelled(a, 1) && is_cancelled(a, 2)),
            "rights: either party cancels a primary, its reciprocal falls with it",
        );
        let r = ds.cancel(&d.offer, Some(ids(&[5])), why()).await;
        cx.ensure(
            r.is_ok(),
            "rights: either party cancels a voluntary position",
        );
    }
    if let Some(d) = cx.accepted("rights-sec", b, s, scenes::deposit(s, b)).await {
        let r = db.cancel(&d.offer, Some(ids(&[3])), why()).await;
        cx.ensure(
            denied(&r),
            "rights: only the receiver cancels a security by list (NotReceiver)",
        );
        let r = db.cancel(&d.offer, Some(ids(&[4])), why()).await;
        cx.ensure(
            denied(&r),
            "rights: only the receiver cancels a return by list (NotReceiver)",
        );
        let r = ds.cancel(&d.offer, Some(ids(&[4])), why()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| is_cancelled(a, 4)),
            "rights: the receiver waives a return",
        );
    }
    let offered = offer_only(cx, s, b).await;
    if let Some(o) = offered {
        let r = db.cancel(&o, None, why()).await;
        cx.ensure(
            r == Err(Error::Conflict(Clash::WrongState)),
            "rights: nothing is cancelled before accept (WrongState)",
        );
    }
}

/// Prepare and offer (not accepted).
async fn offer_only(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
) -> Option<crate::agreements_v1::Reference> {
    let d = cx.draft("offered", b, scenes::pairs(s, b));
    let home = crate::sample::build::iri("https://market.example/");
    let ds = cx.desk(s);
    let o = ds.prepare(&home, d.clone(), "zzconf-offered").await.ok()?;
    ds.offer(&o, vec![]).await.ok()?;
    Some(o)
}

async fn cascade(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let ds = cx.desk(s);
    // R3 fixed point: 1 -> 2, 3, 4 (for 1) -> 5 (for 3). Lender g = s... the receiver of the security is s.
    if let Some(d) = cx.accepted("cascade", b, s, scenes::deposit(s, b)).await {
        let r = ds.cancel(&d.offer, Some(ids(&[1])), why()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| {
                (1..=5).all(|n| is_cancelled(a, n))
                    && a.position(pid(5)).map(|p| &p.state)
                        == Some(&PositionState::Cancelled(CancelReason::Cascade(pid(3))))
                    && a.position(pid(2)).map(|p| &p.state)
                        == Some(&PositionState::Cancelled(CancelReason::Cascade(pid(1))))
            }),
            "R3: the cascade reaches a position that hangs on a cascaded one (fixed point)",
        );
    }
    // Empty for_positions never cascade; the tip stays active while a pair is still open.
    if let Some(d) = cx.accepted("cascade-tip", s, b, scenes::pairs(s, b)).await {
        let r = ds.cancel(&d.offer, Some(ids(&[1])), why()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| {
                is_cancelled(a, 2)
                    && is_active(a, 3)
                    && is_active(a, 5)
                    && a.state == AgreementState::Accepted
            }),
            "R3: a position with empty for_positions never cascades",
        );
    }
    // A fulfilled position does not cascade.
    if let Some(d) = cx.accepted("cascade-ful", s, b, scenes::pairs(s, b)).await {
        let _ = ds.fulfil(&d.offer, vec![pid(2)], None).await;
        let r = ds.cancel(&d.offer, Some(ids(&[1])), why()).await;
        cx.ensure(
            r.as_ref()
                .is_ok_and(|a| is_cancelled(a, 1) && is_fulfilled(a, 2)),
            "R3: a fulfilled position does not cascade",
        );
    }
    // K3: only the home sets Cascade and AgreementCancelled.
    if let Some(d) = cx.accepted("k3", s, b, scenes::pairs(s, b)).await {
        for reason in [
            CancelReason::Cascade(pid(1)),
            CancelReason::AgreementCancelled,
        ] {
            let r = ds.cancel(&d.offer, Some(ids(&[1])), reason).await;
            cx.ensure(
                r == Err(Error::Invalid(vec![Problem::Field("reason")])),
                "K3: a caller cannot give Cascade or AgreementCancelled as the reason (Invalid)",
            );
        }
        let after = cx.get(&d, s).await;
        cx.ensure(
            after.is_some_and(|a| is_active(&a, 1)),
            "K3: a refused cancel changes nothing",
        );
    }
}

async fn protected(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let (ds, db) = (cx.desk(s), cx.desk(b));
    // Deposit: sender b, decider s (lender). b receives the drill (1): 2, 3, 4 are then protected.
    if let Some(d) = cx.accepted("protected", b, s, scenes::deposit(s, b)).await {
        let _ = db.fulfil(&d.offer, vec![pid(1)], None).await;
        let r = ds.cancel(&d.offer, None, why()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| {
                is_active(a, 2)
                    && is_active(a, 3)
                    && is_active(a, 4)
                    && a.state == AgreementState::Accepted
            }),
            "R3a: cancel(None) leaves the protected positions active, the agreement stays accepted",
        );
        let r = db.cancel(&d.offer, Some(ids(&[3])), why()).await;
        cx.ensure(
            denied(&r),
            "R3a: a protected security ends only by the waiver of its receiver",
        );
        let r = ds.cancel(&d.offer, Some(ids(&[2, 3, 4])), why()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| {
                a.state == AgreementState::Fulfilled && (2..=4).all(|n| is_cancelled(a, n))
            }),
            "R3a: the receiver waives the protected positions, the agreement is then fulfilled",
        );
    }
    // The cascade does not take a protected position: 3 is fulfilled, so the reciprocal 4 of (1, 3) cannot be taken.
    if let Some(d) = cx
        .accepted("protected-casc", s, b, scenes::two_tickets(s, b))
        .await
    {
        let _ = db.fulfil(&d.offer, vec![pid(1)], None).await;
        let r = ds.cancel(&d.offer, None, why()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| is_cancelled(a, 2) && is_active(a, 3) && is_cancelled(a, 4)),
            "R3a: a shared reciprocal with a delivered position stays active; the voluntary tip is cancelled",
        );
    }
}

async fn linked(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let ds = cx.desk(s);
    if let Some(d) = cx.accepted("linked", s, b, scenes::two_tickets(s, b)).await {
        let r = ds.cancel(&d.offer, Some(ids(&[1])), why()).await;
        cx.ensure(
            r == Err(Error::Conflict(Clash::Linked {
                positions: vec![pid(3)],
            })),
            "R4: a partial cancel of one of two linked positions is Conflict(Linked)",
        );
        let after = cx.get(&d, s).await;
        cx.ensure(
            after.is_some_and(|a| is_active(&a, 1) && is_active(&a, 3)),
            "R4: a Linked refusal changes nothing",
        );
        let r = ds.cancel(&d.offer, Some(ids(&[1, 2])), why()).await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| is_cancelled(a, 3)),
            "R4: both linked positions together: the shared reciprocal falls by cascade",
        );
    }
    let db = cx.desk(b);
    if let Some(d) = cx
        .accepted("linked-ful", s, b, scenes::two_tickets(s, b))
        .await
    {
        let _ = db.fulfil(&d.offer, vec![pid(1)], None).await;
        let r = ds.cancel(&d.offer, Some(ids(&[2])), why()).await;
        cx.ensure(
            r == Err(Error::Conflict(Clash::Linked {
                positions: vec![pid(3)],
            })),
            "R4: also a delivered partner position makes it Linked",
        );
        let r = ds.cancel(&d.offer, Some(ids(&[2, 3])), why()).await;
        cx.ensure(
            r.is_ok(),
            "R4: the receiver waives the shared reciprocal with the list: no Linked case",
        );
    }
}

async fn idempotent(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let (ds, db) = (cx.desk(s), cx.desk(b));
    if let Some(d) = cx.accepted("idem", s, b, scenes::pairs(s, b)).await {
        let first = ds.cancel(&d.offer, Some(ids(&[1])), why()).await;
        let again = ds.cancel(&d.offer, Some(ids(&[1])), why()).await;
        cx.ensure(
            first.is_ok() && first == again,
            "cancel: a second cancel of a cancelled position is a success, nothing changes",
        );
        let _ = db.fulfil(&d.offer, vec![pid(3)], None).await;
        let r = ds.cancel(&d.offer, Some(ids(&[3])), why()).await;
        cx.ensure(
            r == Err(Error::Conflict(Clash::WrongState)),
            "cancel: a fulfilled position cannot be cancelled (WrongState)",
        );
        let r = ds.cancel(&d.offer, Some(ids(&[1, 3])), why()).await;
        cx.ensure(
            r.is_err(),
            "cancel: one wrong position makes the whole call fail",
        );
    }
}
