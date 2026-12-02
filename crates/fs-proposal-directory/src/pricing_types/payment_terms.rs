//! Payment terms of an agreement: stored and shown in v1, no evaluation, no state "paid".
//!
//! Pattern: Value object (plain data; wirkt erst bei Zahlung). Names: `PaymentTerms`, not `Terms` (that is the kind
//! of a proposal). Cash discount follows EN 16931 BT-20 (`#SKONTO#TAGE=#PROZENT=#BASISBETRAG=`; the text is made by
//! the export, not here).

use crate::proposals_v1::shared::{Decimal, Measure, MultilineText, TimeSpec};

/// Pattern: Value object - cash discount: pay within `days` and take `rate` percent (of `base` or of the sum).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EarlyPayment {
    pub days: u16,
    pub rate: Decimal,
    pub base: Option<Measure>,
}

/// Down payment or installment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InstallmentKind {
    Downpayment,
    Installment,
}

/// A share of the sum: a percentage or a fixed `Measure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Share {
    Percent(Decimal),
    Fixed(Measure),
}

/// Pattern: Value object - one step of a payment plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installment {
    pub kind: InstallmentKind,
    pub due: TimeSpec,
    pub share: Share,
}

/// Default: only what was agreed; otherwise the law applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultTerms {
    /// Interest per year in percent, only a money debt.
    pub interest_rate: Option<Decimal>,
    /// Flat fee.
    pub flat_fee: Option<Measure>,
}

/// Cancellation: free until a deadline, then against a fee.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CancelRule {
    pub free_until: Option<TimeSpec>,
    pub fee: Option<Share>,
    pub note: Option<MultilineText>,
}

/// Pattern: Value object - the payment terms of one agreement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaymentTerms {
    pub due: Option<TimeSpec>,
    pub early: Vec<EarlyPayment>,
    pub schedule: Vec<Installment>,
    pub default: Option<DefaultTerms>,
    pub cancellation: Option<CancelRule>,
}

impl PaymentTerms {
    /// True when a field only makes sense in money (cash discount, default). `agreements_v1` answers
    /// `MoneyTermsWithoutMoney` when this is true and no reciprocal has a money unit.
    #[must_use]
    pub fn needs_money(&self) -> bool {
        !self.early.is_empty() || self.default.is_some()
    }

    /// True when nothing is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}
