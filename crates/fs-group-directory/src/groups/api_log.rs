//! Trait `GroupLog`: observing and the log of a group (`changes`, `history`).
//!
//! Pattern: Role Interface / Interface Segregation (one narrow port of the contract `groups`; every method is required, no Null Object).

use super::shared::{ObjectId, Page, Place};
use super::{Change, HistoryEntry, Result};
use async_trait::async_trait;

/// Changes and the log. Capability `group.read`.
#[async_trait]
pub trait GroupLog: Send + Sync {
    /// Änderungen seit `since` (`None` = ab jetzt), älteste zuerst; nur, was die fragende Person sehen darf.
    async fn changes(&self, since: Option<&Place>, size: usize) -> Result<Page<Change>>;
    /// Protokoll einer Gruppe, älteste zuerst (`Read` nötig).
    async fn history(
        &self,
        group: ObjectId,
        after: Option<&Place>,
        size: usize,
    ) -> Result<Page<HistoryEntry>>;
}
