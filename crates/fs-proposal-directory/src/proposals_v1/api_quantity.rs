//! Trait `IntentQuantity`: the quantity of an intent, booked per position.
//!
//! Pattern: Capability object (only the agreement service of the same home gets it; having it is the right).

use super::shared::{Measure, Reference, Utc};
use super::{Key, Result};
use async_trait::async_trait;

/// A booking of a quantity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Booked {
    pub key: Key,
    pub intent: Reference,
    pub amount: Measure,
    pub at: Utc,
}

/// Pattern: Capability object - books quantities at the intents of a proposal. Every method is idempotent over
/// `Key` (the second call with the same key and values is a success). Serialised in the ONE owner process
/// (ADR 0104 E2), not by a lock across processes.
#[async_trait]
pub trait IntentQuantity: Send + Sync {
    /// Book `amount` at `intent` for `key`. `NotEnough` if the quantity is missing, `WrongState` if the proposal
    /// is not open, `HoldMismatch` if the key is booked with other values.
    async fn commit(&self, intent: &Reference, key: &Key, amount: &Measure) -> Result<Booked>;

    /// Free the booking of `key`; a key that is not booked is a success.
    async fn release(&self, key: &Key) -> Result<()>;

    /// The booking of `key`, if there is one (the cleaning at start asks this, draft 2.4).
    async fn booked(&self, key: &Key) -> Result<Option<Booked>>;
}
