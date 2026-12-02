//! Position number and key of a lock.
//!
//! Pattern: Newtype (`PositionId`) and Value object (`Key`).

use super::shared::Reference;

/// Pattern: Newtype - the number 1..n of a position inside ONE `OfferAgreement` activity; fixed at `prepare`,
/// unique in the activity, never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PositionId(u16);

impl PositionId {
    /// The number; `None` for 0 (numbers start at 1).
    #[must_use]
    pub fn new(n: u16) -> Option<Self> {
        (n >= 1).then_some(Self(n))
    }

    /// The number.
    #[must_use]
    pub fn get(self) -> u16 {
        self.0
    }
}

/// Pattern: Value object - the key of every lock: the `id` of the `OfferAgreement` activity (given by the sender)
/// and the position. A new revision of an agreement is a new activity and so a new key for ALL positions.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub offer: Reference,
    pub position: PositionId,
}
