//! WHO holds the lock of a position (draft 2.2, 3.7, W1a, W1c, W1e).
//!
//! Pattern: Strategy - one object per way to find the holder; the first that answers decides. A new way is a new
//! object, no existing code changes.

use super::issued_kinds::IssuedKinds;
use crate::agreements_v1::{PersonRef, Position};
use std::sync::LazyLock;

/// Finds the holder of the lock of a position, or says "not mine" (`None`).
pub trait HolderRule: Send + Sync {
    fn holder<'a>(&self, pos: &'a Position) -> Option<&'a PersonRef>;
}

/// A thing that is issued (a voucher): the issuer, the RECEIVER of the position, holds the lock.
pub struct IssuerHolds {
    kinds: IssuedKinds,
}

impl IssuerHolds {
    /// With the kinds that are issued.
    #[must_use]
    pub fn new(kinds: IssuedKinds) -> Self {
        Self { kinds }
    }
}

impl HolderRule for IssuerHolds {
    fn holder<'a>(&self, pos: &'a Position) -> Option<&'a PersonRef> {
        self.kinds
            .contains(&pos.commitment.conforms_to)
            .then_some(&pos.commitment.receiver)
    }
}

/// The default: the provider holds the lock.
pub struct ProviderHolds;

impl HolderRule for ProviderHolds {
    fn holder<'a>(&self, pos: &'a Position) -> Option<&'a PersonRef> {
        Some(&pos.commitment.provider)
    }
}

/// ALL ways, the specific ones first, the default last.
#[must_use]
pub fn all_holder_rules() -> Vec<Box<dyn HolderRule>> {
    vec![
        Box::new(IssuerHolds::new(IssuedKinds::standard())),
        Box::new(ProviderHolds),
    ]
}

/// The rules, built once.
static RULES: LazyLock<Vec<Box<dyn HolderRule>>> = LazyLock::new(all_holder_rules);

/// The holder of the lock of this position: the provider, except for an issued thing (its issuer).
///
/// # Panics
/// Never: the last rule always answers.
#[must_use]
pub fn holder_of(pos: &Position) -> &PersonRef {
    RULES
        .iter()
        .find_map(|r| r.holder(pos))
        .expect("the default rule always answers")
}
