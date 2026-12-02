//! One agreed adjustment of a price, in the form of EN 16931 (BG-20/21/27/28).
//!
//! Pattern: Value object - valid on construction (`Adjustment::new` runs `check`); it only DESCRIBES the result of
//! the price finding. It never computes (no summing, no rounding): that is the calculator `totals`.

use super::catalog::Catalog;
use super::codes::ReasonCode;
use super::kind::AdjustmentKind;
use crate::proposals_v1::shared::{Decimal, Measure, Reference, Text};
use crate::proposals_v1::{Error, PositionId, Problem};

/// The IRI of a kind of the catalog.
pub type AdjustmentKindRef = Reference;

/// `ChargeIndicator` of EN 16931: a reduction or an addition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Allowance,
    Charge,
}

/// What an adjustment applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// The unit price of a position.
    UnitPrice(PositionId),
    /// The whole line of a position.
    Line(PositionId),
    /// The whole agreement.
    Agreement,
}

/// The amount of an adjustment: a share, or a fixed `Measure` (money is only one unit of it).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AdjustmentValue {
    /// A percentage (0..=100 for an allowance), of the position or of `base`.
    Percent {
        rate: Decimal,
        base: Option<Measure>,
    },
    /// A fixed amount in the unit of the base position (checked with the position, M1b-2).
    Fixed(Measure),
}

/// Reference to a tax category (EN 16931 BT-95/BT-102). Only the reference; calculating tax is later.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TaxCategoryRef(pub Reference);

/// Pattern: Value object - see the module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjustment {
    pub kind: AdjustmentKindRef,
    pub direction: Direction,
    pub scope: Scope,
    pub value: AdjustmentValue,
    pub reason: ReasonCode,
    /// Required when `reason` needs a text (`ZZZ` or no code).
    pub reason_text: Option<Text>,
    pub tax: Option<TaxCategoryRef>,
    /// The rule or promo code it came from.
    pub source: Option<Reference>,
}

impl Adjustment {
    /// Build and check.
    ///
    /// # Errors
    /// `Invalid(problems)`, see [`Adjustment::check`].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        catalog: &Catalog,
        kind: AdjustmentKindRef,
        direction: Direction,
        scope: Scope,
        value: AdjustmentValue,
        reason: ReasonCode,
        reason_text: Option<Text>,
        tax: Option<TaxCategoryRef>,
        source: Option<Reference>,
    ) -> Result<Self, Error> {
        let a = Self {
            kind,
            direction,
            scope,
            value,
            reason,
            reason_text,
            tax,
            source,
        };
        a.check(catalog)?;
        Ok(a)
    }

    /// What the value can say about itself (checks with the positions come with `agreements_v1`).
    ///
    /// # Errors
    /// `Invalid` with all problems found: `AdjustmentKind` (kind not in the catalog or not an adjustment),
    /// `Field("rate")` (negative, or over 100 for an allowance), `Field("amount")` (negative),
    /// `Field("reason")` (code type does not fit the direction), `Field("reason_text")` (missing).
    pub fn check(&self, catalog: &Catalog) -> Result<(), Error> {
        let mut bad = Vec::new();
        match catalog.get(&self.kind) {
            Some(k) if k.effect().is_adjustment() => {}
            _ => bad.push(Problem::AdjustmentKind),
        }
        let hundred = Decimal::from_i64(100);
        match &self.value {
            AdjustmentValue::Percent { rate, .. } => {
                if rate.is_negative() || (self.direction == Direction::Allowance && *rate > hundred)
                {
                    bad.push(Problem::Field("rate"));
                }
            }
            AdjustmentValue::Fixed(m) => {
                if m.value.is_negative() {
                    bad.push(Problem::Field("amount"));
                }
            }
        }
        let fits = matches!(
            (&self.reason, self.direction),
            (ReasonCode::Uncl5189(_), Direction::Allowance)
                | (ReasonCode::Uncl7161(_), Direction::Charge)
                | (ReasonCode::None, _)
        );
        if !fits {
            bad.push(Problem::Field("reason"));
        }
        if self.reason.needs_text() && self.reason_text.is_none() {
            bad.push(Problem::Field("reason_text"));
        }
        if bad.is_empty() {
            Ok(())
        } else {
            Err(Error::Invalid(bad))
        }
    }
}
