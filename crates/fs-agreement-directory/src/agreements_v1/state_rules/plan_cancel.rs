//! The plan of a cancellation (draft 3.3, R3, R3a, R4, R7, 11 rule 5): what changes, or why nothing does.
//!
//! Pattern: Specification (pure function) + Command (the answer is a list of [`Change`]s the home applies in ONE
//! transaction).

use super::access::after_accept;
use super::cancel_origin::{origin_of, stored_reason};
use super::cancel_right::cancel_right;
use super::cascade::cascade;
use super::change::Change;
use super::derive::derive_state;
use super::linked::linked;
use super::protected::unprotected_active;
use crate::agreements_v1::{
    Agreement, AgreementState, CancelReason, Clash, Denied, Error, PersonRef, Position, PositionId,
    PositionState, Problem, Result, Role,
};

const CAP: &str = "agreement.cancel";

/// The changes of `cancel(id, list, reason)` asked by `who`. `None` cancels every `Active` position that is not
/// protected (R7); a list cancels exactly those (rights per role), then the cascade (R3) and the check of R4.
/// An already cancelled listed position is a success without a change, a `Fulfilled` one is `WrongState`.
///
/// # Errors
/// `NotFound` (a stranger), `Conflict(WrongState)`, `Invalid` (`Cascade`/`AgreementCancelled` as a reason: only the
/// home sets them; `ByPartyOf` naming someone else; an empty or unknown list), `Forbidden(NotReceiver)`, `Forbidden(NotParty)` (`HoldLost` from the decider), `Conflict(Linked)`. Nothing changes then.
pub fn plan_cancel(
    agreement: &Agreement,
    who: &PersonRef,
    list: Option<&[PositionId]>,
    reason: &CancelReason,
) -> Result<Vec<Change>> {
    after_accept(agreement, who)?;
    // Only the home sets `Cascade`/`AgreementCancelled` (`stored_reason`); the home stores WHO cancelled.
    let stored = stored_reason(reason, who)?;
    let origin = origin_of(reason);
    if list.is_some() && origin.whole_only() {
        // `HoldLost` is the end of the agreement's promise as a whole (draft 2.2): never a part.
        return Err(Error::Invalid(vec![Problem::Field("positions")]));
    }
    if origin.sender_only() && who.id != agreement.by.id {
        // Only the sender (W1b) may send `HoldLost`; the decider could disguise his own cancellation as foreign
        // or machine-made (the holder rule, an objection with `None`).
        return Err(Error::Forbidden {
            capability: CAP,
            why: Denied::NotParty,
        });
    }
    let all = &agreement.positions;
    let direct = match list {
        None => unprotected_active(all),
        Some(ids) => listed(all, who, ids)?,
    };
    let mut changes: Vec<Change> = direct.iter().map(|id| to(*id, stored.clone())).collect();
    let mut gone = direct;
    let falling = cascade(all, &gone);
    for id in &falling {
        let cause = by_id(all, *id).and_then(|p| p.for_positions.iter().min().copied());
        changes.push(to(*id, CancelReason::Cascade(cause.unwrap_or(*id))));
    }
    gone.extend(falling);
    if list.is_some() {
        let stuck = linked(all, &gone);
        if !stuck.is_empty() {
            return Err(Error::Conflict(Clash::Linked { positions: stuck }));
        }
    }
    changes.extend(voluntary_left(agreement, &changes));
    Ok(changes)
}

fn to(position: PositionId, why: CancelReason) -> Change {
    Change {
        position,
        to: PositionState::Cancelled(why),
    }
}

fn by_id(all: &[Position], id: PositionId) -> Option<&Position> {
    all.iter().find(|p| p.id == id)
}

/// The listed `Active` positions `who` may cancel; checks everything before anything is planned.
fn listed(all: &[Position], who: &PersonRef, ids: &[PositionId]) -> Result<Vec<PositionId>> {
    if ids.is_empty() {
        return Err(Error::Invalid(vec![Problem::Field("positions")]));
    }
    let mut out = Vec::new();
    for id in ids {
        let p = by_id(all, *id).ok_or_else(|| Error::Invalid(vec![Problem::Field("positions")]))?;
        match p.state {
            PositionState::Cancelled(_) => {}
            PositionState::Fulfilled { .. } => return Err(Error::Conflict(Clash::WrongState)),
            PositionState::Active => {
                if !cancel_right(p.role).allows(p, who) {
                    return Err(Error::Forbidden {
                        capability: CAP,
                        why: Denied::NotReceiver,
                    });
                }
                if !out.contains(id) {
                    out.push(*id);
                }
            }
        }
    }
    Ok(out)
}

/// 11 rule 5: when the agreement becomes `cancelled`, its `Active` voluntary positions fall with it.
fn voluntary_left(agreement: &Agreement, changes: &[Change]) -> Vec<Change> {
    let mut after = agreement.clone();
    super::change::apply(&mut after, changes);
    if derive_state(&after.positions) != AgreementState::Cancelled {
        return Vec::new();
    }
    after
        .positions
        .iter()
        .filter(|p| p.role == Role::Voluntary && p.state == PositionState::Active)
        .map(|p| to(p.id, CancelReason::AgreementCancelled))
        .collect()
}
