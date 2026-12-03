//! R1: at least one primary position.
//!
//! Pattern: Strategy (one rule).

use super::rule::Rule;
use crate::agreements_v1::{Position, Problem, Role};

pub struct HasPrimary;

impl Rule for HasPrimary {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        if !all.iter().any(|p| p.role == Role::Primary) {
            bad.push(Problem::NoPrimary);
        }
    }
}
