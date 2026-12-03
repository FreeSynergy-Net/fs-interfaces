//! `terms` is set exactly at a primary position.
//!
//! Pattern: Strategy (one rule).

use super::rule::Rule;
use crate::agreements_v1::{Position, Problem, Role};

pub struct TermsAtPrimary;

impl Rule for TermsAtPrimary {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for p in all {
            if (p.role == Role::Primary) != p.terms.is_some() {
                bad.push(Problem::Field("terms"));
            }
        }
    }
}
