//! R2: `for_positions` points only at smaller numbers that exist (the graph stays acyclic).
//!
//! Pattern: Strategy (one rule).

use super::rule::{Rule, find};
use crate::agreements_v1::{Position, Problem};

pub struct ForPositions;

impl Rule for ForPositions {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for p in all {
            for t in &p.for_positions {
                if *t >= p.id {
                    bad.push(Problem::ForwardReference);
                } else if find(all, *t).is_none() {
                    bad.push(Problem::Field("for_positions"));
                }
            }
        }
    }
}
