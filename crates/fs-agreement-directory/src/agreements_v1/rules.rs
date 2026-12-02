//! The pure checks of a draft that need positions (draft R1, R2, R5 structure, rule of two parties).
//!
//! Pattern: Specification - pure functions over the positions, no state, no I/O; the provider runs them in
//! `prepare` before it keeps anything. All problems found are returned together.

use super::rules_prices::{check_adjustments, check_payment_terms};
use super::{
    Action, AgreementDraft, Error, PersonRef, Position, PositionId, Problem, Result, Role,
    TermsCheck, UnsupportedReason,
};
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

fn find(positions: &[Position], id: PositionId) -> Option<&Position> {
    positions.iter().find(|p| p.id == id)
}

fn positions_problems(positions: &[Position]) -> Vec<Problem> {
    let mut bad = Vec::new();
    let has_primary = positions.iter().any(|p| p.role == Role::Primary);
    if !has_primary {
        bad.push(Problem::NoPrimary);
    }
    for (i, p) in positions.iter().enumerate() {
        if positions[..i].iter().any(|q| q.id == p.id) {
            bad.push(Problem::DuplicatePositionId);
        }
        one_position(positions, p, &mut bad);
    }
    for p in positions.iter().filter(|p| p.role == Role::Primary) {
        if let Some(terms) = &p.terms {
            let linked: Vec<&Position> = positions
                .iter()
                .filter(|q| q.for_positions.contains(&p.id))
                .collect();
            if let Err(Error::Invalid(mut more)) = TermsCheck::check(terms, p, &linked) {
                bad.append(&mut more);
            }
        }
    }
    bad
}

fn one_position(all: &[Position], p: &Position, bad: &mut Vec<Problem>) {
    // `terms` exactly at a Primary.
    if (p.role == Role::Primary) != p.terms.is_some() {
        bad.push(Problem::Field("terms"));
    }
    for t in &p.for_positions {
        if *t >= p.id {
            bad.push(Problem::ForwardReference);
        } else if find(all, *t).is_none() {
            bad.push(Problem::Field("for_positions"));
        }
    }
    let c = &p.commitment;
    match p.role {
        Role::Reciprocal if p.for_positions.is_empty() => {
            bad.push(Problem::ReciprocalWithoutTarget);
        }
        Role::Voluntary if c.resource.is_some() => bad.push(Problem::VoluntaryWithResource),
        Role::Return => {
            // The return of exactly ONE position that carries the same thing.
            let src = match p.for_positions.as_slice() {
                [one] => find(all, *one),
                _ => None,
            };
            // R2: a return is of a Security or of a Primary that hands over custody or use. The same thing comes
            // back (equal `resource`; a money deposit has none on either side) in the same unit.
            let fits = src.is_some_and(|s| {
                let kind_ok = match s.role {
                    Role::Security => true,
                    Role::Primary => {
                        matches!(s.commitment.action, Action::TransferCustody | Action::Use)
                    }
                    _ => false,
                };
                kind_ok
                    && s.commitment.resource == c.resource
                    && s.commitment.amount.unit == c.amount.unit
            });
            if !fits {
                bad.push(Problem::ReturnWithoutSource);
            }
        }
        _ => {}
    }
    // `Use` of a thing needs an end, else the end of the lock would be at once (R5 case 4).
    let has_end = c.time.as_ref().is_some_and(|t| t.end.is_some());
    if c.action == Action::Use && c.resource.is_some() && !has_end {
        bad.push(Problem::UseWithoutEnd);
    }
}
