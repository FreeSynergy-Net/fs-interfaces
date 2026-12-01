//! Trait `GroupRights`: rights on a group (grants, `may_do`, `my_rights`).
//!
//! Pattern: Role Interface / Interface Segregation (one narrow port of the contract `groups`; every method is required, no Null Object).

use super::shared::{ObjectId, PersonRef, Revision};
use super::{Decision, Grant, Result, Right};
use async_trait::async_trait;

/// Rights of a group. Capabilities `right.read`, `right.write`.
#[async_trait]
pub trait GroupRights: Send + Sync {
    /// Vergebene Rechte einer Gruppe (`Read` nötig).
    async fn grants(&self, group: ObjectId) -> Result<Vec<Grant>>;
    /// `Manage` nötig. Gleiches Recht an gleichen Inhaber: `AlreadyThere`. `Manage` an KI: `AgentNotAdmin`;
    /// an einer Gruppe mit Admin-Recht oder einer sensiblen Gruppe jedes Recht an eine KI: `AgentNotAdmin`.
    async fn grant(&self, group: ObjectId, holder: &PersonRef, right: Right) -> Result<Grant>;
    /// `Manage` nötig; `LastManager` möglich.
    async fn revoke_grant(&self, grant: ObjectId, expected: Revision) -> Result<()>;
    /// Auskunft für eine beliebige Person, mit Grund; im Zweifel nein. Schreibt nichts.
    async fn may_do(&self, group: ObjectId, who: &PersonRef, right: Right) -> Result<Decision>;
    /// Rechte der fragenden Person an der Gruppe (das Frontend zeigt nur, was geht).
    async fn my_rights(&self, group: ObjectId) -> Result<Vec<Right>>;
}
