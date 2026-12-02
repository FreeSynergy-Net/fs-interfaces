//! The rules of the positions of a draft, one object per rule (draft R1, R2, R5 structure, R6).
//!
//! Pattern: Strategy / Specification - every rule is an object behind the trait [`Rule`]; the list of all rules is
//! in ONE place ([`all`]). A new rule is a new file and one line there, never a longer `if` chain.

mod duplicate_ids;
mod for_positions;
mod has_primary;
mod reciprocal_target;
mod return_source;
mod terms_at_primary;
mod terms_kinds;
mod use_needs_end;
mod voluntary_no_thing;

use super::{Position, PositionId, Problem};

/// Pattern: Strategy - one rule over ALL positions of a draft; it adds the problems it finds, nothing else.
pub trait Rule: Send + Sync {
    /// Add every problem of this rule to `bad`.
    fn check(&self, all: &[Position], bad: &mut Vec<Problem>);
}

/// The position with this number.
pub(super) fn find(all: &[Position], id: PositionId) -> Option<&Position> {
    all.iter().find(|p| p.id == id)
}

/// ALL rules, in the order their problems are reported.
#[must_use]
pub fn all() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(has_primary::HasPrimary),
        Box::new(duplicate_ids::DuplicateIds),
        Box::new(terms_at_primary::TermsAtPrimary),
        Box::new(for_positions::ForPositions),
        Box::new(reciprocal_target::ReciprocalTarget),
        Box::new(voluntary_no_thing::VoluntaryNoThing),
        Box::new(return_source::ReturnSource),
        Box::new(use_needs_end::UseNeedsEnd),
        Box::new(terms_kinds::TermsKinds),
    ]
}

/// Run all rules.
#[must_use]
pub fn problems(positions: &[Position]) -> Vec<Problem> {
    let mut bad = Vec::new();
    for r in all() {
        r.check(positions, &mut bad);
    }
    bad
}
