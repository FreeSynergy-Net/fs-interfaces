//! The duty to lock (draft 2.2 step 1, R5): which positions need a lock, who gives it, what is missing. ONE
//! implementation for the fake, the conformance and the module `agreement`.
//!
//! Pattern: Specification (pure functions over the positions, no state, no I/O).

use super::holder_rule::holder_of;
use crate::agreements_v1::{
    Error, HoldClaim, PersonRef, Position, PositionId, Problem, Result, Role,
};

/// A position with a thing of its own needs a lock; a Return runs under the lock of its source (R5).
#[must_use]
pub fn needs_lock(pos: &Position) -> bool {
    pos.role != Role::Return && pos.commitment.resource.is_some()
}

/// The positions that need a lock and have none yet, in order. With `who`: only the ones `who` holds (the
/// sender at `offer`, the decider at `accept`); without: all of them (the complete check at `accept`).
#[must_use]
pub fn missing_holds(positions: &[Position], who: Option<&PersonRef>) -> Vec<PositionId> {
    positions
        .iter()
        .filter(|p| needs_lock(p) && p.commitment.hold.is_none())
        .filter(|p| who.is_none_or(|w| holder_of(p).id == w.id))
        .map(|p| p.id)
        .collect()
}

/// Write the claims of `who` into the positions he holds.
///
/// # Errors
/// `Invalid(Field("holds"))` for a claim on an unknown position or on one `who` does not hold.
pub fn apply_holds(
    positions: &mut [Position],
    who: &PersonRef,
    claims: Vec<HoldClaim>,
) -> Result<()> {
    for (id, reservation, until) in claims {
        let pos = positions
            .iter_mut()
            .find(|x| x.id == id && needs_lock(x) && holder_of(x).id == who.id)
            .ok_or_else(|| Error::Invalid(vec![Problem::Field("holds")]))?;
        pos.commitment.hold = Some(reservation);
        pos.commitment.hold_until = Some(until);
    }
    Ok(())
}
