//! K7: `Terms::Open` pays at least the `minimum` of the intent.
//!
//! Pattern: Specification (pure function; the minimum comes from the intent, which only the home knows).

use crate::agreements_v1::{Decimal, Measure, Position, Problem, Reference, Role, Terms};

/// The problems of the open primaries: with a `minimum` for the intent they satisfy, the reciprocals that hang on
/// them (money in the unit of the minimum) must add up to at least that. `minimum_of` answers for an intent.
#[must_use]
pub fn check_open_minimum(
    positions: &[Position],
    minimum_of: &dyn Fn(&Reference) -> Option<Measure>,
) -> Vec<Problem> {
    let mut bad = Vec::new();
    for p in positions
        .iter()
        .filter(|p| p.role == Role::Primary && p.terms == Some(Terms::Open))
    {
        let Some(min) = p.commitment.satisfies.as_ref().and_then(minimum_of) else {
            continue;
        };
        let paid = positions
            .iter()
            .filter(|q| q.role == Role::Reciprocal && q.for_positions.contains(&p.id))
            .try_fold(
                Measure::new(Decimal::from_i64(0), min.unit.clone()),
                |sum, q| sum.checked_add(&q.commitment.amount).ok(),
            );
        let enough = paid
            .and_then(|s| s.compare(&min).ok())
            .is_some_and(|o| o != std::cmp::Ordering::Less);
        if !enough {
            bad.push(Problem::TermsMismatch(p.id));
        }
    }
    bad
}
