//! R7: the derived state of the agreement, and "a voluntary position never blocks".
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, is_active, is_cancelled, is_fulfilled, pid};
use super::scenes;
use crate::agreements_v1::{AgreementState, CancelReason, PositionId};
use crate::sample::build::{note, person};

fn ids(ns: &[u16]) -> Vec<PositionId> {
    ns.iter().map(|n| pid(*n)).collect()
}

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    let (ds, db) = (cx.desk(&s), cx.desk(&b));
    // After accept: accepted, all Active.
    if let Some(d) = cx
        .accepted("r7-cancel", &s, &b, scenes::pairs(&s, &b))
        .await
    {
        let a = db.get(&d.offer).await;
        cx.ensure(
            a.as_ref().is_ok_and(|a| {
                a.state == AgreementState::Accepted && (1..=5).all(|n| is_active(a, n))
            }),
            "R7: after accept the agreement is accepted and all positions are Active",
        );
        let r = db
            .cancel(&d.offer, None, CancelReason::ByParty(note("no")))
            .await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| {
                a.state == AgreementState::Cancelled && (1..=5).all(|n| is_cancelled(a, n))
            }),
            "R7: cancel(None) cancels every active position and the agreement is cancelled",
        );
    }
    // Fulfilled only when all not-voluntary positions are final; the tip (voluntary) never blocks.
    if let Some(d) = cx
        .accepted("r7-fulfil", &s, &b, scenes::pairs(&s, &b))
        .await
    {
        let first = db.fulfil(&d.offer, ids(&[1, 3]), None).await; // b receives the tickets
        cx.ensure(
            first
                .as_ref()
                .is_ok_and(|a| a.state == AgreementState::Accepted),
            "R7: with open payments the agreement stays accepted",
        );
        let last = ds.fulfil(&d.offer, ids(&[2, 4]), None).await; // s receives the money
        cx.ensure(
            last.as_ref()
                .is_ok_and(|a| a.state == AgreementState::Fulfilled && is_active(a, 5)),
            "R7/voluntary: fulfilled although the voluntary tip is still active",
        );
        let tip = ds.fulfil(&d.offer, ids(&[5]), None).await;
        cx.ensure(
            tip.as_ref().is_ok_and(|a| a.state == AgreementState::Fulfilled && is_fulfilled(a, 5)),
            "voluntary: a tip can still be fulfilled after the agreement is fulfilled, the state stays",
        );
    }
    // Cancelled + fulfilled mixed: fulfilled when at least one is fulfilled; the tip falls with the cancelled part.
    if let Some(d) = cx.accepted("r7-mixed", &s, &b, scenes::pairs(&s, &b)).await {
        let _ = db.fulfil(&d.offer, ids(&[1]), None).await;
        let _ = ds.fulfil(&d.offer, ids(&[2]), None).await;
        let r = ds
            .cancel(
                &d.offer,
                Some(ids(&[3])),
                CancelReason::ByParty(note("sold out")),
            )
            .await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| {
                a.state == AgreementState::Fulfilled && is_cancelled(a, 3) && is_cancelled(a, 4)
            }),
            "R7: one fulfilled pair and one cancelled pair make the agreement fulfilled",
        );
    }
    // All not-voluntary cancelled by a list: the active voluntary position is cancelled with the agreement.
    if let Some(d) = cx.accepted("r7-tip", &s, &b, scenes::pairs(&s, &b)).await {
        let r = ds
            .cancel(
                &d.offer,
                Some(ids(&[1, 3])),
                CancelReason::ByParty(note("off")),
            )
            .await;
        cx.ensure(
            r.as_ref().is_ok_and(|a| {
                a.state == AgreementState::Cancelled
                    && matches!(
                        a.position(pid(5)).map(|p| &p.state),
                        Some(crate::agreements_v1::PositionState::Cancelled(CancelReason::AgreementCancelled))
                    )
            }),
            "R7: a derived cancelled agreement cancels its active voluntary positions (AgreementCancelled)",
        );
    }
}
