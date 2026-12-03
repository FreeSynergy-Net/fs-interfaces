//! Who may act on an accepted agreement at all.
//!
//! Pattern: Specification (guard shared by the plans).

use crate::agreements_v1::{Agreement, AgreementState, Clash, Error, PersonRef, Result};

/// A party only (a stranger sees nothing: `NotFound`, like `get`), and only after accept.
pub(super) fn after_accept(agreement: &Agreement, who: &PersonRef) -> Result<()> {
    if who.id != agreement.by.id && who.id != agreement.decider.id {
        return Err(Error::NotFound);
    }
    match agreement.state {
        AgreementState::Accepted | AgreementState::Cancelled | AgreementState::Fulfilled => Ok(()),
        _ => Err(Error::Conflict(Clash::WrongState)),
    }
}
