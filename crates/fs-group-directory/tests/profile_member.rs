//! A written-down profile may be a member until its account exists (decision 8e U1), a group and an
//! organisation may not: the fake's own check of the rule in `members.rs`.

use fs_group_directory::groups::shared::PersonArt;
use fs_group_directory::groups::{
    Error, GroupDraft, GroupMemberships, GroupRecords, MemberFilter, NestingMode, Visibility,
};
use fs_group_directory::{FakeGroups, group_ref};

fn draft() -> GroupDraft {
    GroupDraft {
        name: "Profiles".to_owned(),
        kind: None,
        description: None,
        default_mode: NestingMode::BottomUp,
        visibility: Visibility::Everyone,
        sensitive: false,
        mirror: false,
    }
}

#[tokio::test]
async fn a_profile_is_allowed_as_a_member_and_a_group_is_not() {
    let fake = FakeGroups::new();
    let g = fake.create(draft()).await.expect("create");
    let mut profile = fake.people().human("Pia Profile");
    profile.art = PersonArt::Profile;
    fake.people()
        .insert(profile.clone(), "Pia Profile", Some(false));
    let m = fake
        .add_member(g.id, &profile, None)
        .await
        .expect("a profile may be a member");
    assert_eq!(m.person.art, PersonArt::Profile);
    let list = fake
        .members(g.id, MemberFilter::Current, None, 10)
        .await
        .expect("members");
    assert!(list.items.iter().any(|x| x.person == profile));
    let other = fake.create(draft()).await.expect("other");
    let r = fake.add_member(g.id, &group_ref(other.id), None).await;
    assert!(matches!(r, Err(Error::WrongArt { .. })), "{r:?}");
}
