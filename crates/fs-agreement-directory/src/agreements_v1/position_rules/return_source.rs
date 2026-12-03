//! R2/R5: a return gives back exactly ONE position: a security, or a primary that handed over custody or use. The
//! same thing comes back (equal `resource`; a money deposit has none on either side) in the same unit.
//!
//! Pattern: Strategy (one rule).

use super::rule::{Rule, find};
use crate::agreements_v1::{Action, Position, Problem, Role};

pub struct ReturnSource;

/// May a return hang on this position?
fn gives_back(source: &Position) -> bool {
    match source.role {
        Role::Security => true,
        Role::Primary => matches!(
            source.commitment.action,
            Action::TransferCustody | Action::Use
        ),
        _ => false,
    }
}

impl Rule for ReturnSource {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for p in all.iter().filter(|p| p.role == Role::Return) {
            let source = match p.for_positions.as_slice() {
                [one] => find(all, *one),
                _ => None,
            };
            let c = &p.commitment;
            let fits = source.is_some_and(|s| {
                gives_back(s)
                    && s.commitment.resource == c.resource
                    && s.commitment.amount.unit == c.amount.unit
            });
            if !fits {
                bad.push(Problem::ReturnWithoutSource);
            }
        }
    }
}
