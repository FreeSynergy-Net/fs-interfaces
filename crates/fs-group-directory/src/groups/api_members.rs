//! Trait `GroupMemberships`: who belongs to a group (direct and effective members, add, role, leave, groups of a person).
//!
//! Pattern: Role Interface / Interface Segregation (one narrow port of the contract `groups`; every method is required, no Null Object).

use super::shared::{ObjectId, Page, PersonRef, Place, Revision};
use super::{EffectiveGroup, EffectiveMember, MemberFilter, Membership, Result, RoleRef};
use async_trait::async_trait;

/// The memberships of a group. Capabilities `member.read`, `member.write`.
#[async_trait]
pub trait GroupMemberships: Send + Sync {
    /// Direkte Mitglieder nach `filter` (aktuelle, frühere, alle), seitenweise; `Visibility` gilt.
    async fn members(
        &self,
        group: ObjectId,
        filter: MemberFilter,
        after: Option<&Place>,
        size: usize,
    ) -> Result<Page<Membership>>;
    /// Wirksame Mitglieder (Regel `nesting.rs`: direkt und über die Hülle des Mitgliedsgraphen), je Person einmal
    /// mit Herkunft "direkt"/"geerbt aus X", seitenweise in stabiler Reihenfolge des Anbieters; `Visibility` gilt.
    async fn effective_members(
        &self,
        group: ObjectId,
        after: Option<&Place>,
        size: usize,
    ) -> Result<Page<EffectiveMember>>;
    /// `AddMembers` nötig. Gleiche Person mit gleicher Rolle: `AlreadyThere`. Gruppe als Person: `WrongArt`.
    /// KI-Konto: `AiNotMember { group }`; Person mit unbekanntem KI-Status mit Admin-Rolle: `AiStatusUnknown`.
    /// Gilt auch für `invite` und Annehmen. Wird eine Person erst später als KI markiert, bleibt die
    /// Mitgliedschaft stehen und zählt nicht (`InForce::KindMismatch`, `nesting.rs`; auch die umgekehrte).
    async fn add_member(
        &self,
        group: ObjectId,
        person: &PersonRef,
        role: Option<&RoleRef>,
    ) -> Result<Membership>;
    /// Rolle ändern (`Manage` nötig; Admin-Rolle für KI: `AgentNotAdmin`).
    async fn set_role(
        &self,
        membership: ObjectId,
        expected: Revision,
        role: Option<&RoleRef>,
    ) -> Result<Membership>;
    /// `RemoveMembers` nötig, oder die Person entfernt sich selbst. Das ist der Austritt: die Zeile bleibt, `until`
    /// wird gesetzt (sie erscheint dann unter `MemberFilter::Former`). `LastManager` möglich.
    async fn remove_member(&self, membership: ObjectId, expected: Revision) -> Result<()>;
    /// Gruppen, in denen `person` wirksam Mitglied ist, mit Herkunft (nur, was die fragende Person sehen darf;
    /// `Inherited` nach der Regel "verborgen").
    async fn groups_of(&self, person: &PersonRef) -> Result<Vec<EffectiveGroup>>;
}
