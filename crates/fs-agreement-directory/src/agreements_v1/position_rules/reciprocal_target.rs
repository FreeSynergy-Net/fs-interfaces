//! R2: a reciprocal is the counter-performance FOR something: `for_positions` is not empty.
//!
//! Pattern: Strategy (one rule).

use super::rule::Rule;
use crate::agreements_v1::{Position, Problem, Role};

pub struct ReciprocalTarget;

impl Rule for ReciprocalTarget {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for p in all {
            if p.role == Role::Reciprocal && p.for_positions.is_empty() {
                bad.push(Problem::ReciprocalWithoutTarget);
            }
        }
    }
}
