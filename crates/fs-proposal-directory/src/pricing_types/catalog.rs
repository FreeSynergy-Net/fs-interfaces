//! The catalog of kinds: a registry of rows of data.
//!
//! Pattern: Registry - holds the kinds by IRI; `standard()` loads the data rows of `catalog_data.rs`, `register`
//! appends further kinds (a new kind is data, not code). Read only after construction; no clock, no storage.

use super::catalog_data::{BASE, ROWS};
use super::codes::ReasonCode;
use super::kind::{AdjustmentKind, Effect, MoneyNeed, Stage};
use crate::proposals_v1::shared::{BasicValue, Reference};

/// Pattern: Value object - one kind as data; implements the trait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindEntry {
    iri: Reference,
    stage: Stage,
    money: MoneyNeed,
    effect: Effect,
    code: Option<ReasonCode>,
}

impl KindEntry {
    /// A kind from its properties.
    #[must_use]
    pub fn new(
        iri: Reference,
        stage: Stage,
        money: MoneyNeed,
        effect: Effect,
        code: Option<ReasonCode>,
    ) -> Self {
        Self {
            iri,
            stage,
            money,
            effect,
            code,
        }
    }
}

impl AdjustmentKind for KindEntry {
    fn iri(&self) -> &Reference {
        &self.iri
    }
    fn stage(&self) -> Stage {
        self.stage
    }
    fn money(&self) -> MoneyNeed {
        self.money
    }
    fn effect(&self) -> Effect {
        self.effect
    }
    fn code(&self) -> Option<ReasonCode> {
        self.code.clone()
    }
}

/// Pattern: Registry - the kinds by IRI, in the order of the table of the cut.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    entries: Vec<KindEntry>,
}

impl Catalog {
    /// The catalog of the cut (#1-#24).
    ///
    /// # Panics
    /// Never for the shipped rows: their IRIs are constants (a test parses every row).
    #[must_use]
    pub fn standard() -> Self {
        let entries = ROWS
            .iter()
            .map(|r| {
                let iri = Reference::parse(&format!("{BASE}{}", r.slug))
                    .expect("catalog IRI is a constant");
                KindEntry::new(iri, r.stage, r.money, r.effect, r.code.to_code())
            })
            .collect();
        Self { entries }
    }

    /// Append a kind; false (and nothing changes) when the IRI is already there.
    pub fn register(&mut self, entry: KindEntry) -> bool {
        if self.get(entry.iri()).is_some() {
            return false;
        }
        self.entries.push(entry);
        true
    }

    /// The kind of an IRI.
    #[must_use]
    pub fn get(&self, iri: &Reference) -> Option<&KindEntry> {
        self.entries.iter().find(|e| e.iri() == iri)
    }

    /// All kinds in order.
    pub fn all(&self) -> impl Iterator<Item = &KindEntry> {
        self.entries.iter()
    }
}
