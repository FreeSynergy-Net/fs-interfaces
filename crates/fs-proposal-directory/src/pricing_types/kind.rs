//! The family of adjustment kinds: the trait and the fixed properties of a kind.
//!
//! Pattern: Registry (see the trait).

use super::codes::ReasonCode;
use crate::proposals_v1::shared::Reference;

/// Pattern: Registry - every kind reports fixed properties; new kinds are appended to the catalog as data, never
/// scattered into a `match`. The frontend asks this trait instead of deciding for itself.
pub trait AdjustmentKind {
    /// The IRI of the kind (always set; the stable name).
    fn iri(&self) -> &Reference;
    /// When it acts (column "wirkt" of the table).
    fn stage(&self) -> Stage;
    /// Whether it needs money (column "Geld").
    fn money(&self) -> MoneyNeed;
    /// The accounting kind; it says where the kind is stored.
    fn effect(&self) -> Effect;
    /// The code of UNCL 5189/7161 when there is one.
    fn code(&self) -> Option<ReasonCode>;
}

/// When a kind acts: in the offer (shown price), in the agreement (fixed there) or at payment/fulfilment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage {
    Offer,
    Agreement,
    Payment,
}

/// Whether a kind needs a money unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoneyNeed {
    /// Works in any unit (hours, pieces, portions).
    Never,
    /// Either.
    Optional,
    /// Money only (cash discount, default, tax, rounding).
    Required,
}

/// The accounting kind (cut 2.2). Only `ChangesConsideration` becomes an `Adjustment`; every other effect shows up
/// as a position, a payment term or a resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Effect {
    /// Rebate, surcharge, promo code, tiered price, deposit: an `Adjustment` in the agreement.
    ChangesConsideration,
    /// Bonus, cash discount: `PaymentTerms` in the agreement, event in the ledger.
    ReducesAtPayment,
    /// Value voucher: a resource, a payment position in the agreement.
    PaymentMeans,
    /// Service voucher: a resource.
    SupplyAtIssue,
    /// Swap: a counter position.
    InKind,
    /// Pay what you can.
    OpenAmount,
    /// At cost: items are resources, the sum is the rollup calculator, the price kind is on the proposal.
    AtCost,
    /// Gift, donation, tip to staff, support: no counter position.
    NoConsideration,
    /// Security: a position `Security` with its return.
    Security,
    /// Down payment, installments: `PaymentTerms.schedule`.
    Prepayment,
    /// Own claim (default fee, interest, cancellation fee): ledger, later.
    SeparateClaim,
    /// A third party pays a part.
    ThirdParty,
    /// Tax on top: only the category reference; calculation later.
    TaxOnTop,
    /// Rounding: only the calculator.
    Rounding,
}

impl Effect {
    /// True only for the kinds that are stored as an `Adjustment`.
    #[must_use]
    pub fn is_adjustment(self) -> bool {
        self == Self::ChangesConsideration
    }
}
