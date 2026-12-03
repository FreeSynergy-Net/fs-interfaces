//! The kinds of things an ISSUER keeps the record of (a voucher): the data behind the holder rule.
//!
//! Pattern: Registry - the kinds by IRI; `standard()` loads the data rows, a new kind is a new data row. Read only after construction.

use crate::agreements_v1::{BasicValue, Reference};

/// The data rows: the `conforms_to` of a thing that is issued. The record of such a thing belongs to its issuer
/// (the receiver of the payment), so he holds its lock (draft 3.7, W1c, W1e).
const ISSUED: &[&str] = &["fs:Voucher"];

/// The kinds whose lock is held by the issuer (the receiver of the position), not by its provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuedKinds {
    kinds: Vec<Reference>,
}

impl IssuedKinds {
    /// The kinds of the cut.
    ///
    /// # Panics
    /// Never for the shipped rows: their IRIs are constants (a test parses every row).
    #[must_use]
    pub fn standard() -> Self {
        let kinds = ISSUED
            .iter()
            .map(|r| Reference::parse(r).expect("issued kind is a constant"))
            .collect();
        Self { kinds }
    }

    /// Is a thing of this kind issued?
    #[must_use]
    pub fn contains(&self, kind: &Reference) -> bool {
        self.kinds.contains(kind)
    }
}
