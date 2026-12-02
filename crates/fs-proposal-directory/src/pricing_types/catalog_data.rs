//! The rows of the catalog (#1-#24 of the table of the cut "Preis-Anpassungen"), as DATA.
//!
//! Pattern: Registry (data part: one row per kind, no logic). Source: `.scratch/sonnet/c4/SCHNITT-preis-anpassungen.md`
//! (F3) table 1 and 2.2; codes: UNCL 5189/7161 as there (see `codes.rs`).

use super::codes::{ReasonCode, Uncl7161Code, uncl5189, uncl7161};
use super::kind::{Effect, MoneyNeed, Stage};

/// Prefix of the kind IRIs (the namespace `fs:`).
pub const BASE: &str = "fs:adjustment/";

/// A code written as data.
#[derive(Clone, Copy)]
pub enum CodeRow {
    None,
    Uncl5189(u16),
    Uncl7161(&'static str),
}

impl CodeRow {
    /// The code of the row; `None` when the kind has no code.
    pub fn to_code(self) -> Option<ReasonCode> {
        match self {
            Self::None => None,
            Self::Uncl5189(n) => Some(ReasonCode::Uncl5189(n)),
            Self::Uncl7161(c) => Uncl7161Code::parse(c).ok().map(ReasonCode::Uncl7161),
        }
    }
}

/// One row.
pub struct Row {
    pub slug: &'static str,
    pub stage: Stage,
    pub money: MoneyNeed,
    pub effect: Effect,
    pub code: CodeRow,
}

const fn row(
    slug: &'static str,
    stage: Stage,
    money: MoneyNeed,
    effect: Effect,
    code: CodeRow,
) -> Row {
    Row {
        slug,
        stage,
        money,
        effect,
        code,
    }
}

use CodeRow as C;
use Effect as E;
use MoneyNeed::{Never, Optional, Required};
use Stage::{Agreement as Ag, Offer, Payment as Pay};

#[rustfmt::skip]
pub const ROWS: [Row; 24] = [
    row("rebate", Offer, Never, E::ChangesConsideration, C::Uncl5189(uncl5189::DISCOUNT)),
    row("bonus", Pay, Optional, E::ReducesAtPayment, C::Uncl5189(uncl5189::YEARLY_TURNOVER)),
    row("surcharge", Offer, Never, E::ChangesConsideration, C::Uncl7161(uncl7161::MUTUAL)),
    row("cancellation-fee", Pay, Optional, E::SeparateClaim, C::Uncl7161(uncl7161::MUTUAL)),
    row("early-payment-discount", Ag, Required, E::ReducesAtPayment, C::None),
    row("value-voucher", Pay, Optional, E::PaymentMeans, C::None),
    row("service-voucher", Ag, Never, E::SupplyAtIssue, C::None),
    row("free-ticket", Ag, Never, E::NoConsideration, C::None),
    row("promo-code", Offer, Never, E::ChangesConsideration, C::Uncl5189(uncl5189::DISCOUNT)),
    row("tiered-price", Offer, Never, E::ChangesConsideration, C::Uncl7161(uncl7161::MULTI_BUY)),
    row("pay-what-you-can", Pay, Never, E::OpenAmount, C::None),
    row("in-kind-condition", Ag, Never, E::InKind, C::None),
    row("donation", Pay, Never, E::NoConsideration, C::None),
    row("gift", Ag, Never, E::NoConsideration, C::None),
    row("deposit-container", Ag, Optional, E::ChangesConsideration, C::Uncl7161(uncl7161::RETURNABLE_CONTAINER)),
    row("security-deposit", Ag, Optional, E::Security, C::None),
    row("prepayment", Ag, Optional, E::Prepayment, C::None),
    row("tip", Pay, Optional, E::NoConsideration, C::None),
    row("dunning-fee", Pay, Required, E::SeparateClaim, C::None),
    row("third-party-payment", Ag, Optional, E::ThirdParty, C::None),
    row("tax", Ag, Required, E::TaxOnTop, C::None),
    row("rounding", Pay, Required, E::Rounding, C::None),
    row("at-cost", Offer, Never, E::AtCost, C::None),
    row("support-on-deficit", Pay, Never, E::NoConsideration, C::None),
];
