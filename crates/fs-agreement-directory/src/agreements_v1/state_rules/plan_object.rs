//! The plan of an objection per position (draft 3.3, "Einspruch je Position").
//!
//! Pattern: Specification (pure function).

use super::access::after_accept;
use super::cancel_origin::origin_of;
use crate::agreements_v1::{
    Agreement, Clash, Error, PersonRef, Position, PositionId, PositionState, Problem, Result,
};

/// The positions `who` objects to. The counterparty may object to a `Fulfilled` position it did not fulfil itself and
/// to a `Cancelled` one. An objection changes no state, so it also works on a `fulfilled` agreement. `None` = all
/// positions he may object to; a cancellation by a party whose actor the position does not say (an old `ByParty`) is
/// then NOT included: it needs an explicit list. His own cancellation (`ByPartyOf` with his id) is nothing to object to.
///
/// # Errors
/// `NotFound` (a stranger), `Conflict(WrongState)` (a listed `Active` position, his own fulfilment, or an agreement before accept),
/// `Invalid` (empty or unknown list). Nothing happens then.
pub fn plan_object(
    agreement: &Agreement,
    who: &PersonRef,
    list: Option<&[PositionId]>,
) -> Result<Vec<PositionId>> {
    after_accept(agreement, who)?;
    let Some(ids) = list else {
        return Ok(agreement
            .positions
            .iter()
            .filter(|p| open_to(p, who, false))
            .map(|p| p.id)
            .collect());
    };
    if ids.is_empty() {
        return Err(Error::Invalid(vec![Problem::Field("positions")]));
    }
    let mut out = Vec::new();
    for id in ids {
        let p = agreement
            .position(*id)
            .ok_or_else(|| Error::Invalid(vec![Problem::Field("positions")]))?;
        if p.state == PositionState::Active {
            return Err(Error::Conflict(Clash::WrongState));
        }
        if !open_to(p, who, true) {
            // His own fulfilment: he IS a party, there is only nothing to object to (like `Active`).
            return Err(Error::Conflict(Clash::WrongState));
        }
        if !out.contains(id) {
            out.push(*id);
        }
    }
    Ok(out)
}

fn open_to(p: &Position, who: &PersonRef, listed: bool) -> bool {
    match &p.state {
        PositionState::Active => false,
        PositionState::Fulfilled { by, .. } => by.id != who.id,
        PositionState::Cancelled(why) => origin_of(why).objectable(why, who, listed),
    }
}
