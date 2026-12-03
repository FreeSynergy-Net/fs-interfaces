//! The plan of an objection per position (draft 3.3, "Einspruch je Position").
//!
//! Pattern: Specification (pure function).

use super::access::after_accept;
use crate::agreements_v1::{
    Agreement, CancelReason, Clash, Denied, Error, PersonRef, Position, PositionId, PositionState,
    Problem, Result,
};

/// The positions `who` objects to. The counterparty may object to a `Fulfilled` position it did not fulfil itself and
/// to a `Cancelled` one. An objection changes no state, so it also works on a `fulfilled` agreement. `None` = all
/// positions he may object to; a cancellation by a party (`ByParty`) is then NOT included, because the position does
/// not say who cancelled (open card in the report): it needs an explicit list.
///
/// # Errors
/// `NotFound` (a stranger), `Conflict(WrongState)` (a listed `Active` position or an agreement before accept),
/// `Invalid` (empty or unknown list), `Forbidden(NotParty)` (the position is his own fulfilment). Nothing happens then.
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
            return Err(Error::Forbidden {
                capability: "agreement.object",
                why: Denied::NotParty,
            });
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
        PositionState::Cancelled(CancelReason::ByParty(_)) => listed,
        PositionState::Cancelled(_) => true,
    }
}
