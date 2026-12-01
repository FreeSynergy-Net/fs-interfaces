//! Rules of `GroupRecords` alone: create, read, change (compare and set), search by text, trash and restore.
//! They need no other trait (a stage-1 provider carries `GroupRecords` + `GroupMemberships` only).
//!
//! Pattern: Template method (a fixed list of rules; each rule seeds its own groups through the trait).

use super::cx::{Cx, err};
use crate::groups::shared::Revision;
use crate::groups::{Error, GroupPatch, GroupQuery, ParentFilter};

pub(crate) async fn rules(cx: &mut Cx<'_>) {
    change(cx).await;
    search(cx).await;
    trash(cx).await;
}

async fn change(cx: &mut Cx<'_>) {
    let Some(g) = cx.group("rec change").await else {
        return;
    };
    let patch = GroupPatch {
        description: Some(Some("changed".to_owned())),
        ..GroupPatch::default()
    };
    let stale = Revision(g.revision.0 + 7);
    cx.ensure(
        matches!(
            err(&cx.rec().update(g.id, stale, patch.clone()).await),
            Some(Error::Changed { .. })
        ),
        "records: update with a stale revision is Changed",
    );
    let done = cx.rec().update(g.id, g.revision, patch).await;
    cx.ensure(
        done.as_ref()
            .is_ok_and(|n| n.revision > g.revision && n.description.as_deref() == Some("changed")),
        "records: update with the right revision changes the field and the revision",
    );
    cx.ensure(
        cx.rec().get(g.id).await.ok().flatten() == done.ok(),
        "records: get returns what update returned",
    );
}

async fn search(cx: &mut Cx<'_>) {
    let (Some(a), Some(b)) = (cx.group("rec find").await, cx.group("rec other").await) else {
        return;
    };
    let q = |text: &str| GroupQuery {
        text: text.to_owned(),
        parent: ParentFilter::Any,
        member: None,
        include_deleted: false,
    };
    let hit = cx.rec().list(&q(&a.name.to_uppercase()), None, 10).await;
    cx.ensure(
        hit.as_ref().is_ok_and(|p| {
            p.items.iter().any(|s| s.id == a.id) && p.items.iter().all(|s| s.id != b.id)
        }),
        "records: list finds a group by its name text without case",
    );
    let none = cx.rec().list(&q("zzconf no such text"), None, 10).await;
    cx.ensure(
        none.is_ok_and(|p| p.items.is_empty()),
        "records: list with a text that matches nothing is empty",
    );
}

async fn trash(cx: &mut Cx<'_>) {
    let Some(g) = cx.group("rec trash").await else {
        return;
    };
    let gone = cx.rec().delete(g.id, g.revision).await;
    cx.ensure(gone.is_ok(), "records: delete moves the group to the trash");
    cx.ensure(
        matches!(cx.rec().get(g.id).await, Ok(None)),
        "records: a deleted group is None",
    );
    let q = GroupQuery {
        text: g.name.clone(),
        parent: ParentFilter::Any,
        member: None,
        include_deleted: true,
    };
    cx.ensure(
        cx.rec().list(&q, None, 10).await.is_ok_and(|p| {
            p.items
                .iter()
                .any(|s| s.id == g.id && s.restorable_until.is_some())
        }),
        "records: list with include_deleted shows it with restorable_until",
    );
    cx.ensure(
        cx.rec().restore(g.id).await.is_ok_and(|r| r.id == g.id),
        "records: restore brings the group back",
    );
}
