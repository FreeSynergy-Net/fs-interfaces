//! The checks of adjustments and payment terms that need positions (draft 3.7).
//!
//! Pattern: Specification - pure functions; the checks the value alone can make are `Adjustment::check`.

use super::{Position, PositionId, Problem, Role};
use fs_proposal_directory::pricing_types::{
    Adjustment, AdjustmentValue, Catalog, PaymentTerms, Scope,
};

fn reciprocal(positions: &[Position], id: PositionId) -> Option<&Position> {
    positions
        .iter()
        .find(|p| p.id == id && p.role == Role::Reciprocal)
}

/// Every adjustment: kind and value (`Adjustment::check`), scope on a reciprocal (`AdjustmentScope`), a fixed amount
/// in the unit of that reciprocal (`AdjustmentUnit`).
#[must_use]
pub fn check_adjustments(
    positions: &[Position],
    adjustments: &[Adjustment],
    catalog: &Catalog,
) -> Vec<Problem> {
    let mut bad = Vec::new();
    for a in adjustments {
        if let Err(fs_proposal_directory::proposals_v1::Error::Invalid(mut own)) = a.check(catalog)
        {
            bad.append(&mut own);
        }
        let fixed_unit = match &a.value {
            AdjustmentValue::Fixed(m) => Some(&m.unit),
            AdjustmentValue::Percent { .. } => None,
        };
        match a.scope {
            Scope::Line(n) | Scope::UnitPrice(n) => match reciprocal(positions, n) {
                None => bad.push(Problem::AdjustmentScope),
                Some(p) => {
                    if fixed_unit.is_some_and(|u| *u != p.commitment.amount.unit) {
                        bad.push(Problem::AdjustmentUnit);
                    }
                }
            },
            Scope::Agreement => {
                let any = positions.iter().filter(|p| p.role == Role::Reciprocal);
                let none_at_all = any.clone().next().is_none();
                if none_at_all {
                    bad.push(Problem::AdjustmentScope);
                } else if let Some(u) = fixed_unit
                    && !any.into_iter().any(|p| p.commitment.amount.unit == *u)
                {
                    bad.push(Problem::AdjustmentUnit);
                }
            }
        }
    }
    bad
}

/// Terms that need money without a reciprocal in a money unit: `MoneyTermsWithoutMoney`.
#[must_use]
pub fn check_payment_terms(positions: &[Position], terms: &PaymentTerms) -> Vec<Problem> {
    let money = positions
        .iter()
        .any(|p| p.role == Role::Reciprocal && p.commitment.amount.is_money());
    if terms.needs_money() && !money {
        vec![Problem::MoneyTermsWithoutMoney]
    } else {
        Vec::new()
    }
}
