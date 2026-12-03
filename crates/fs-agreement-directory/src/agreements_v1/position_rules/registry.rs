//! The list of ALL position rules, in the order their problems are reported.
//!
//! Pattern: Strategy / Specification - a new rule is a new file and one line in [`all`], never a longer `if` chain.

use super::super::{Position, Problem};
use super::rule::Rule;
use super::{
    draft_fresh, duplicate_ids, for_positions, has_primary, reciprocal_target, return_source,
    terms_at_primary, terms_kinds, use_needs_end, voluntary_no_thing,
};

/// ALL rules, in the order their problems are reported.
#[must_use]
pub fn all() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(has_primary::HasPrimary),
        Box::new(draft_fresh::DraftFresh),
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
