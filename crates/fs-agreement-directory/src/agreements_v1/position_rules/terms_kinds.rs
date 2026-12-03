//! R6: the kind of every primary (`Terms`) decides which positions may hang on it.
//!
//! Pattern: Strategy (one rule; the kinds themselves are in `TermsCheck`).

use super::rule::Rule;
use crate::agreements_v1::{Error, Position, Problem, Role, TermsCheck};

pub struct TermsKinds;

impl Rule for TermsKinds {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for p in all.iter().filter(|p| p.role == Role::Primary) {
            let Some(terms) = &p.terms else { continue };
            let linked: Vec<&Position> = all
                .iter()
                .filter(|q| q.for_positions.contains(&p.id))
                .collect();
            if let Err(Error::Invalid(mut more)) = TermsCheck::check(terms, p, &linked) {
                bad.append(&mut more);
            }
        }
    }
}
