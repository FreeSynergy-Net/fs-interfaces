//! Rules: leaving keeps the row (`until`) and `MemberFilter` picks current, former or all members.
//!
//! Pattern: Template method (a fixed list of rules; each rule seeds its own data through the trait).

use super::cx::{Cx, err};
use super::fixture::Kind;
use crate::groups::shared::ObjectId;
use crate::groups::{Error, MemberFilter, Membership, Result};

pub(crate) async fn rules(cx: &mut Cx<'_>) {
    let (Some(g), Some(p), Some(q)) = (
        cx.group("until").await,
        cx.person(Kind::Human).await,
        cx.person(Kind::Human).await,
    ) else {
        return;
    };
    let (Some(_mp), Some(mq)) = (cx.member(g.id, &p).await, cx.member(g.id, &q).await) else {
        return;
    };
    cx.ensure(
        mq.until.is_none(),
        "add_member: a new membership has no until",
    );
    cx.ensure(
        cx.mem().remove_member(mq.id, mq.revision).await.is_ok(),
        "remove_member: leaving works",
    );

    let current = list(cx, g.id, MemberFilter::Current)
        .await
        .unwrap_or_default();
    cx.ensure(
        current.iter().any(|m| m.person == p) && !current.iter().any(|m| m.person == q),
        "members(Current): the one who left is gone, the others stay",
    );
    let former = list(cx, g.id, MemberFilter::Former)
        .await
        .unwrap_or_default();
    cx.ensure(
        former.len() == 1 && former[0].person == q && former[0].until.is_some(),
        "members(Former): the one who left stays as a row with until set",
    );
    let all = list(cx, g.id, MemberFilter::All).await.unwrap_or_default();
    cx.ensure(
        all.iter().any(|m| m.person == q) && all.iter().any(|m| m.person == p),
        "members(All): current and former together",
    );
    cx.ensure(
        former.first().is_some_and(|m| m.until >= Some(m.since)),
        "members(Former): until is not before since",
    );
    cx.ensure(
        matches!(
            err(&cx.mem().remove_member(mq.id, mq.revision).await),
            Some(Error::NotFound(_))
        ),
        "remove_member: a membership that already ended is NotFound",
    );
    cx.ensure(
        cx.mem().add_member(g.id, &q, None).await.is_ok(),
        "add_member: the one who left can join again (a new row)",
    );
    let now = list(cx, g.id, MemberFilter::Current)
        .await
        .unwrap_or_default();
    cx.ensure(
        now.iter().filter(|m| m.person == q).count() == 1,
        "members(Current): the one who joined again counts once",
    );
}

async fn list(cx: &Cx<'_>, group: ObjectId, filter: MemberFilter) -> Result<Vec<Membership>> {
    cx.mem()
        .members(group, filter, None, 100)
        .await
        .map(|p| p.items)
}
