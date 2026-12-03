//! The rules of the positions of a draft, one object per rule (draft R1, R2, R5 structure, R6).
//!
//! Pattern: Strategy / Specification - every rule is an object behind the trait [`Rule`]; the list of all rules is
//! in ONE place (`registry`). Only modules and re-exports live here.

mod draft_fresh;
mod duplicate_ids;
mod for_positions;
mod has_primary;
mod reciprocal_target;
mod registry;
mod return_source;
mod rule;
mod terms_at_primary;
mod terms_kinds;
mod use_needs_end;
mod voluntary_no_thing;

pub use registry::{all, problems};
pub use rule::Rule;
