//! R5: `Use` of a thing needs `time.end` (else the lock would end at once, case 4).
//!
//! Pattern: Strategy (one rule).

use super::rule::Rule;
use crate::agreements_v1::{Action, Position, Problem};

pub struct UseNeedsEnd;

impl Rule for UseNeedsEnd {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for p in all {
            let c = &p.commitment;
            let has_end = c.time.as_ref().is_some_and(|t| t.end.is_some());
            if c.action == Action::Use && c.resource.is_some() && !has_end {
                bad.push(Problem::UseWithoutEnd);
            }
        }
    }
}
