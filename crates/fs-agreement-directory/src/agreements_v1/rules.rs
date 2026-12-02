//! The pure checks of a draft that need positions (draft R1, R2, R5 structure, rule of two parties).
//!
//! Pattern: Specification - pure functions over the positions, no state, no I/O; the provider runs them in
//! `prepare` before it keeps anything. All problems found are returned together.

use super::position_rules;
use super::rules_prices::{check_adjustments, check_payment_terms};
use super::{AgreementDraft, Error, PersonRef, Position, Problem, Result, UnsupportedReason};
use fs_proposal_directory::pricing_types::Catalog;

/// The whole check of a draft sent by `by`.
///
/// # Errors
/// `Unsupported(ThirdParty)` when a provider or receiver is neither `by` nor `decider`; otherwise
/// `Invalid(problems)` with everything the positions, the adjustments and the payment terms say wrong.
pub fn check_draft(by: &PersonRef, draft: &AgreementDraft, catalog: &Catalog) -> Result<()> {
    check_parties(by, &draft.decider, &draft.positions)?;
    let mut bad = positions_problems(&draft.positions);
    bad.extend(check_adjustments(
        &draft.positions,
        &draft.adjustments,
        catalog,
    ));
    if let Some(t) = &draft.payment_terms {
        bad.extend(check_payment_terms(&draft.positions, t));
    }
    done(bad)
}

/// The rules of the positions alone (R1, R2, R5 structure, R6).
///
/// # Errors
/// `Invalid(problems)`.
pub fn check_positions(positions: &[Position]) -> Result<()> {
    done(positions_problems(positions))
}

/// v1 is two-sided: both sides of every position are the two parties.
///
/// # Errors
/// `Unsupported(ThirdParty)`.
pub fn check_parties(by: &PersonRef, decider: &PersonRef, positions: &[Position]) -> Result<()> {
    let known = |p: &PersonRef| p.id == by.id || p.id == decider.id;
    if positions
        .iter()
        .all(|p| known(&p.commitment.provider) && known(&p.commitment.receiver))
    {
        Ok(())
    } else {
        Err(Error::Unsupported {
            capability: "agreement.prepare",
            reason: UnsupportedReason::ThirdParty,
        })
    }
}

fn done(bad: Vec<Problem>) -> Result<()> {
    if bad.is_empty() {
        Ok(())
    } else {
        Err(Error::Invalid(bad))
    }
}
fn positions_problems(positions: &[Position]) -> Vec<Problem> {
    position_rules::problems(positions)
}
