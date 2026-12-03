//! WHO cancelled (draft 3.3 objection, 3.6 R5 holder rule): the home stores the actor of a cancellation; an objection
//! only goes to a foreign one, and the holder rule reads the actor from the agreement, not from the caller's word.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, far, ids, state};
use super::holder::Holder;
use super::scenes_locks as scenes;
use crate::agreements_v1::{
    CancelCause, CancelReason, Clash, Error, LockContext, PersonRef, PositionState, ReleaseReason,
    Utc,
};
use crate::fake::LockState;
use crate::sample::build::{note, person};

fn ctx(cause: CancelCause, now: Utc) -> LockContext {
    LockContext {
        cause,
        confirmed: false,
        now,
    }
}

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    let now = cx
        .fx
        .now()
        .unwrap_or_else(|| Utc::from_millis(1_700_000_000_000));
    own_and_foreign(cx, &s, &b).await;
    holder_reads_the_actor(cx, &s, &b, now).await;
}

/// The actor is stored; his own cancellation is nothing to object to, a foreign one is, and nobody names someone else.
async fn own_and_foreign(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef) {
    let Some(d) = cx.accepted("actor-obj", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let (ds, db) = (cx.desk(s), cx.desk(b));
    let why = note("zzconf");
    let r = db
        .cancel(
            &d.offer,
            Some(ids(&[2])),
            CancelReason::ByPartyOf {
                by: s.clone(),
                reason: why.clone(),
            },
        )
        .await;
    cx.ensure(
        matches!(r, Err(Error::Invalid(_))),
        "actor: a caller cannot cancel in the name of someone else (ByPartyOf of another)",
    );
    let r = ds
        .cancel(
            &d.offer,
            Some(ids(&[1])),
            CancelReason::ByParty(why.clone()),
        )
        .await;
    cx.ensure(r.is_ok(), "actor: setup, the sender cancels his position");
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    cx.ensure(
        matches!(
            state(&a, 1),
            Some(PositionState::Cancelled(CancelReason::ByPartyOf { by, .. })) if by.id == s.id
        ),
        "actor: the home stores who cancelled (the caller)",
    );
    let r = ds.object(&d.offer, Some(ids(&[1])), why.clone()).await;
    cx.ensure(
        matches!(r, Err(Error::Conflict(Clash::WrongState))),
        "actor: an objection to the own cancellation is WrongState (nothing to object to)",
    );
    let r = db.object(&d.offer, Some(ids(&[1])), why).await;
    cx.ensure(
        r.is_ok(),
        "actor: the other party objects to a foreign cancellation",
    );
}

/// The holder rule: the stored actor decides, whatever the caller's `LockContext` says.
async fn holder_reads_the_actor(cx: &mut Cx<'_>, s: &PersonRef, b: &PersonRef, now: Utc) {
    let by_party = || CancelReason::ByParty(note("zzconf"));
    let Some(d) = cx.accepted("actor-own", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let hs = Holder::new(s);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let _ = hs.take_all(&a, far(), Some(now));
    let _ = cx
        .desk(s)
        .cancel(&d.offer, Some(ids(&[1])), by_party())
        .await;
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Foreign, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0])
            == Some(LockState::Released(ReleaseReason::PositionCancelled)),
        "actor: the holder's own cancellation frees at once, also when the context says foreign",
    );
    let Some(d) = cx.accepted("actor-foreign", s, b, scenes::swap(s, b)).await else {
        return;
    };
    let hs = Holder::new(s);
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    let _ = hs.take_all(&a, far(), Some(now));
    let _ = cx
        .desk(b)
        .cancel(&d.offer, Some(ids(&[1])), by_party())
        .await;
    let Some(a) = cx.get(&d, s).await else {
        return;
    };
    hs.end_locks(&a, &ctx(CancelCause::Own, now));
    cx.ensure(
        hs.state(&d.offer, ids(&[1])[0]) == Some(LockState::Confirmed),
        "actor: a cancellation by the other party frees nothing, also when the context says own",
    );
}
