//! Which shapes of an agreement can be written as FEP-0837.
//!
//! Pattern: Specification (one rule, in one place, with the finding of the raw text beside it).

use crate::proposals_v1::{Error, Result, UnsupportedReason};

/// FINDING (M1b-1, 2026-12-02, raw text of FEP-0837): `stipulates` is NOT a list. The text says "`stipulates`
/// (REQUIRED): the primary commitment associated with the agreement" and "`stipulatesReciprocal` (OPTIONAL): the
/// reciprocal commitment" (singular); all examples carry ONE object, no array. The proposal is the same:
/// `publishes` is "the primary intent", `reciprocal` "the reciprocal intent". One sentence is loose ("The first
/// commitment ... The second commitment ..."), but it names the two fields, not an array. The text does not say
/// whether a JSON array would be refused; it does not allow it either. So: no list; our export stays in the form
/// 1 + 1 (draft 3.8) until the FEP says otherwise (an issue at the FEP, copy block for the person, never by bot).
pub const STIPULATES_IS_LIST: bool = false;

/// What an agreement carries, counted by role (the roles are those of `agreements_v1`, M1b-2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoleCount {
    pub primary: usize,
    pub reciprocal: usize,
    /// Voluntary, security, return: no place in the FEP shape.
    pub other: usize,
}

/// Can an agreement of this shape be exported? Exactly one primary, at most one reciprocal, nothing else.
///
/// # Errors
/// `Unsupported(FepShape)` for every other shape (the agreement stays valid inside, only the export is refused).
pub fn check_export_shape(count: RoleCount) -> Result<()> {
    if STIPULATES_IS_LIST || (count.primary == 1 && count.reciprocal <= 1 && count.other == 0) {
        Ok(())
    } else {
        Err(Error::Unsupported {
            capability: "agreement.export",
            reason: UnsupportedReason::FepShape,
        })
    }
}
