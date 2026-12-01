//! A provider that carries only some of the six traits (stage 1 of the module `group`: `GroupRecords` and
//! `GroupMemberships`): the rules of its parts run, every other rule is reported as skipped, never as passed.

use crate::fx::Fx;
use async_trait::async_trait;
use fs_group_directory::FakeGroups;
use fs_group_directory::conformance::{ByHand, ConformanceFixture, Kind};
use fs_group_directory::groups::shared::{ObjectId, PersonRef};
use fs_group_directory::groups::{GroupMemberships, GroupRecords, RoleRef};

/// The fake behind a fixture that shows only the traits in `rec` and `mem`.
pub struct Partial {
    inner: Fx,
    mem: bool,
}

impl Partial {
    pub fn records_only() -> Self {
        Partial {
            inner: Fx::new(FakeGroups::new()),
            mem: false,
        }
    }
    pub fn stage_one() -> Self {
        Partial {
            inner: Fx::new(FakeGroups::new()),
            mem: true,
        }
    }
}

#[async_trait]
impl ConformanceFixture for Partial {
    fn records(&self) -> Option<&dyn GroupRecords> {
        Some(self.inner.fake.as_ref())
    }
    fn memberships(&self) -> Option<&dyn GroupMemberships> {
        self.mem
            .then(|| self.inner.fake.as_ref() as &dyn GroupMemberships)
    }
    async fn person(&self, kind: Kind) -> Option<PersonRef> {
        self.inner.person(kind).await
    }
    async fn mark(&self, person: &PersonRef, kind: Kind) -> bool {
        self.inner.mark(person, kind).await
    }
    async fn supervise(&self, person: &PersonRef, on: Option<bool>) -> bool {
        self.inner.supervise(person, on).await
    }
    async fn roles(&self) -> Option<(RoleRef, RoleRef)> {
        self.inner.roles().await
    }
    async fn act_as(&self, who: &PersonRef) -> bool {
        self.inner.act_as(who).await
    }
    async fn me(&self) -> Option<PersonRef> {
        self.inner.me().await
    }
    async fn advance_clock(&self, millis: i64) -> bool {
        self.inner.advance_clock(millis).await
    }
    async fn touch_deleted(&self, group: ObjectId) -> bool {
        self.inner.touch_deleted(group).await
    }
    async fn by_hand(&self, change: ByHand) -> bool {
        self.inner.by_hand(change).await
    }
}
