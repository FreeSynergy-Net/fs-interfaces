//! `Intent`: one proposed transaction of a proposal (Valueflows `Intent`).
//!
//! Pattern: Value object.

use super::shared::{Measure, Reference, TimeSpan};
use super::terms::Action;

/// Pattern: Value object - one step of a price scale: from this quantity on, this price (Valueflows has no
/// scale; own extension at the intent of the offer, cut `SCHNITT-preis-anpassungen` 2.1, row 10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tier {
    /// From this quantity (inclusive), in the unit of the intent's `amount`.
    pub from: Measure,
    /// The price at this quantity, in the unit of the reciprocal.
    pub price: Measure,
}

/// Pattern: Value object - one proposed transaction (Valueflows `Intent`): what is given, how much, when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intent {
    pub id: Reference,
    pub action: Action,
    /// Kind of the resource (`resourceConformsTo`); `fs:AiWork` and `fs:HumanWork` are fixed kinds (draft 3.4).
    pub conforms_to: Reference,
    /// A concrete resource (a bike, a room), if the intent is about one thing.
    pub resource: Option<Reference>,
    /// `resourceQuantity`.
    pub amount: Measure,
    /// `availableQuantity`: what is still on offer.
    pub available: Option<Measure>,
    /// `minimumQuantity`; with `Terms::Open` the least that is paid.
    pub minimum: Option<Measure>,
    /// "Pay what you can": the proposed amount next to `minimum` (cut `SCHNITT-preis-anpassungen`, row 11).
    pub suggested: Option<Measure>,
    /// Price scale of this offer; empty = one price. Sorted by `from`, rising (checked by the provider).
    pub tiers: Vec<Tier>,
    pub window: Option<TimeSpan>,
}
