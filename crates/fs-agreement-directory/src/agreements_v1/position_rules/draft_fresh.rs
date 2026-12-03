//! K4: the positions of a draft are `Active` and carry no lock yet (the locks come with `offer` and `accept`).
//!
//! Pattern: Strategy (one rule).

use super::rule::Rule;
use crate::agreements_v1::{Position, PositionState, Problem};

pub struct DraftFresh;

impl Rule for DraftFresh {
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>) {
        if all.iter().any(|p| p.state != PositionState::Active) {
            bad.push(Problem::Field("state"));
        }
        if all
            .iter()
            .any(|p| p.commitment.hold.is_some() || p.commitment.hold_until.is_some())
        {
            bad.push(Problem::Field("hold"));
        }
    }
}
