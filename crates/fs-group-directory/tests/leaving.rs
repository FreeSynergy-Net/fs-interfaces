//! Leaving keeps the row (`until`): the fake's own view of `MemberFilter`, the trash and the group as member.

use fs_group_directory::groups::shared::{Revision, Utc};
use fs_group_directory::groups::{
    Error, GroupDraft, MemberFilter, Membership, NestingMode, Visibility,
};
use fs_group_directory::groups::{GroupMemberships, GroupRecords};
use fs_group_directory::{FakeGroups, group_ref};

fn draft() -> GroupDraft {
    GroupDraft {
        name: "Leave".to_owned(),
        kind: None,
        description: None,
        default_mode: NestingMode::BottomUp,
        visibility: Visibility::Everyone,
        sensitive: false,
        mirror: false,
    }
}

#[tokio::test]
async fn leaving_sets_until_and_the_row_survives_delete_and_restore() {
    let fake = FakeGroups::new();
    let g = fake.create(draft()).await.expect("create");
    let p = fake.people().human("Pat Example");
    let m = fake.add_member(g.id, &p, None).await.expect("add");
    assert_eq!(m.until, None);
    fake.remove_member(m.id, m.revision).await.expect("leave");
    let former = fake
        .members(g.id, MemberFilter::Former, None, 10)
        .await
        .expect("former");
    assert_eq!(former.items.len(), 1);
    assert!(former.items[0].until.is_some());
    assert_eq!(former.items[0].revision, Revision(m.revision.0 + 1));
    let gone = fake.get(g.id).await.expect("get").expect("group");
    fake.delete(g.id, gone.revision).await.expect("delete");
    fake.restore(g.id).await.expect("restore");
    let all = fake
        .members(g.id, MemberFilter::All, None, 10)
        .await
        .expect("all");
    assert_eq!(all.items.iter().filter(|x| x.person == p).count(), 1);
}

#[tokio::test]
async fn a_group_as_member_is_refused_clearly_for_now() {
    let fake = FakeGroups::new();
    let a = fake.create(draft()).await.expect("a");
    let b = fake.create(draft()).await.expect("b");
    let r = fake.add_member(a.id, &group_ref(b.id), None).await;
    assert!(matches!(r, Err(Error::WrongArt { .. })), "{r:?}");
}

#[test]
fn membership_is_built_with_new_and_starts_current() {
    let p = fs_group_directory::person(1);
    let m = Membership::new(
        fs_group_directory::object_id(1),
        Revision(1),
        fs_group_directory::object_id(2),
        p.clone(),
        Utc::from_millis(0),
        p,
    );
    assert!(m.until.is_none() && m.role.is_none());
    assert!(MemberFilter::Current.matches(&m) && !MemberFilter::Former.matches(&m));
}
