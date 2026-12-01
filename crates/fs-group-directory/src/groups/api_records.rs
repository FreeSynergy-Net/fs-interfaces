//! Trait `GroupRecords`: the group itself (list, get, create, update, delete, restore). The only trait a stage-1 provider cannot do without.
//!
//! Pattern: Role Interface / Interface Segregation (one narrow port of the contract `groups`; every method is required, no Null Object).

use super::shared::{ObjectId, Page, Place, Reference, Revision};
use super::{Deleted, Group, GroupDraft, GroupPatch, GroupQuery, GroupSummary, Result};
use async_trait::async_trait;

/// The groups: list with text search (`GroupQuery.text`), read, create, change, trash and restore. Capabilities `group.read`, `group.write`.
#[async_trait]
pub trait GroupRecords: Send + Sync {
    /// Seitenweise, nach Name sortiert (Unicode-Sortierung des Anbieters, stabil). Gelöschte nur mit
    /// `include_deleted`, erkennbar an `restorable_until`. Für eine fragende KI fehlen Admin- und sensible Gruppen.
    async fn list(
        &self,
        query: &GroupQuery,
        after: Option<&Place>,
        size: usize,
    ) -> Result<Page<GroupSummary>>;
    /// Eine gelöschte Gruppe ergibt `None`; ebenso eine Admin- oder sensible Gruppe für eine fragende KI.
    async fn get(&self, id: ObjectId) -> Result<Option<Group>>;
    /// Über den Verweis (`urn:uuid:…`), z. B. aus einem `PersonRef { art: Group }` des Kalenders.
    async fn get_by_reference(&self, reference: &Reference) -> Result<Option<Group>>;
    /// Die einzige Art, eine Gruppe anzulegen (ADR 0095 Pkt. 6): die fragende Person wird erste Eigentümerin (direkte
    /// Mitgliedschaft mit der Rolle `owner`). Sie bekommt KEIN eigenes, dauerhaftes `Manage`; verliert sie die Rolle
    /// (Übergabe, Herabstufen, Austritt), verliert sie jedes Recht an der Gruppe. Ist sie eine KI: `AgentNotAdmin`,
    /// nichts geschrieben.
    async fn create(&self, draft: GroupDraft) -> Result<Group>;
    async fn update(&self, id: ObjectId, expected: Revision, patch: GroupPatch) -> Result<Group>;
    /// In den Papierkorb, mit Mitgliedschaften, Einladungen, Rechten, Kanten und offenen Anfragen (Kinder
    /// bleiben, verlieren diese Eltern). Spiegel: beim nächsten Abgleich entfernt.
    async fn delete(&self, id: ObjectId, expected: Revision) -> Result<Deleted>;
    /// Bis `restorable_until`; holt alles zurück, was `delete` mitnahm. Eine Kante, die inzwischen einen Kreis
    /// schlösse (oder zu tief, oder sensibel unverträglich wäre, ), bleibt weg und
    /// steht als `NestingRemoved` im Protokoll; Mitgliedschaften, die die KI-Regel inzwischen verletzen (Person
    /// inzwischen als KI markiert), kommen zurück und zählen nicht
    /// (`InForce::KindMismatch`); offene Anfragen von `delete` sind `Withdrawn` und kommen nicht zurück.
    async fn restore(&self, id: ObjectId) -> Result<Group>;
}
