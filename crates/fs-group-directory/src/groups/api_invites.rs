//! Trait `GroupInvitations`: invitations to a group (list, invite, answer, revoke).
//!
//! Pattern: Role Interface / Interface Segregation (one narrow port of the contract `groups`; every method is required, no Null Object).

use super::shared::{ObjectId, PersonRef, Revision, Utc};
use super::{Invitation, InvitationAnswer, InvitationOutcome, Result, RoleRef};
use async_trait::async_trait;

/// Invitations; accepting creates the membership in one atomic step. Capabilities `invite.write`, `invite.answer`.
#[async_trait]
pub trait GroupInvitations: Send + Sync {
    /// Einladungen einer Gruppe, neueste zuerst (`Read` nötig).
    async fn invitations(&self, group: ObjectId) -> Result<Vec<Invitation>>;
    /// Offene Einladungen an die fragende Person, neueste zuerst.
    async fn my_invitations(&self) -> Result<Vec<Invitation>>;
    /// `AddMembers` nötig; `expires` in der Zukunft. Schon Mitglied mit dieser Rolle: `AlreadyThere`.
    async fn invite(
        &self,
        group: ObjectId,
        invitee: &PersonRef,
        role: Option<&RoleRef>,
        expires: Option<Utc>,
    ) -> Result<Invitation>;
    /// Nur die eingeladene Person. Annehmen legt die Mitgliedschaft an (ein Schritt, atomar).
    async fn answer_invitation(
        &self,
        invitation: ObjectId,
        expected: Revision,
        answer: InvitationAnswer,
    ) -> Result<InvitationOutcome>;
    /// `RemoveMembers` nötig, oder wer eingeladen hat.
    async fn revoke_invitation(
        &self,
        invitation: ObjectId,
        expected: Revision,
    ) -> Result<Invitation>;
}
