//! R5: a voluntary position never carries a concrete resource.
//!
//! Pattern: Strategy (one rule).

use super::rule::Rule;
use crate::agreements_v1::{Position, Problem, Role};

pub struct VoluntaryNoThing;

impl Rule for VoluntaryNoThing {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for p in all {
            if p.role == Role::Voluntary && p.commitment.resource.is_some() {
                bad.push(Problem::VoluntaryWithResource);
            }
        }
    }
}
