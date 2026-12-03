//! A position number appears only once.
//!
//! Pattern: Strategy (one rule).

use super::rule::Rule;
use crate::agreements_v1::{Position, Problem};

pub struct DuplicateIds;

impl Rule for DuplicateIds {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        for (i, p) in all.iter().enumerate() {
            if all[..i].iter().any(|q| q.id == p.id) {
                bad.push(Problem::DuplicatePositionId);
            }
        }
    }
}
