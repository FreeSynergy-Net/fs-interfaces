//! The plan of a confirmation of fulfilment (draft 3.3).
//!
//! Pattern: Specification (pure function) + Command (a list of [`Change`]s).

use super::access::after_accept;
use super::change::Change;
use super::fulfil_right::may_fulfil;
use crate::agreements_v1::{
    Agreement, Clash, Denied, Error, PersonRef, PositionId, PositionState, Problem, Reference,
    Result,
};

/// The changes of `fulfil(id, positions, evidence)` asked by `who`. A `Fulfilled` position stays as it is (the
/// first evidence stays: success without a change), a `Cancelled` one is `WrongState`.
///
/// # Errors
/// `NotFound` (a stranger), `Conflict(WrongState)`, `Invalid` (empty or unknown list), `Forbidden(NotReceiver)`.
/// Nothing changes then.
pub fn plan_fulfil(
    agreement: &Agreement,
    who: &PersonRef,
    positions: &[PositionId],
    evidence: Option<&Reference>,
) -> Result<Vec<Change>> {
    after_accept(agreement, who)?;
    if positions.is_empty() {
        return Err(Error::Invalid(vec![Problem::Field("positions")]));
    }
    let mut out: Vec<Change> = Vec::new();
    for id in positions {
        let p = agreement
            .position(*id)
            .ok_or_else(|| Error::Invalid(vec![Problem::Field("positions")]))?;
        match p.state {
            PositionState::Cancelled(_) => return Err(Error::Conflict(Clash::WrongState)),
            PositionState::Fulfilled { .. } => {}
            PositionState::Active => {
                if !may_fulfil(p, who, evidence) {
                    return Err(Error::Forbidden {
                        capability: "agreement.fulfil",
                        why: Denied::NotReceiver,
                    });
                }
                if !out.iter().any(|c| c.position == *id) {
                    out.push(Change {
                        position: *id,
                        to: PositionState::Fulfilled {
                            by: who.clone(),
                            evidence: evidence.cloned(),
                        },
                    });
                }
            }
        }
    }
    Ok(out)
}
