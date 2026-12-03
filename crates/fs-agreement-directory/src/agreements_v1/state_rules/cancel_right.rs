//! Who may cancel a position by name, per role (draft 3.3, position table).
//!
//! Pattern: Strategy - one object per kind of right behind [`CancelRight`]; a new role is a new object, not a
//! longer `match`.

use crate::agreements_v1::{PersonRef, Position, Role};

/// May `who` (already known to be a party) cancel this position in a partial cancellation with a list?
pub trait CancelRight: Send + Sync {
    fn allows(&self, pos: &Position, who: &PersonRef) -> bool;
}

/// Primary and Voluntary: each party.
pub struct AnyParty;

impl CancelRight for AnyParty {
    fn allows(&self, _pos: &Position, _who: &PersonRef) -> bool {
        true
    }
}

/// Security, Return and Reciprocal: only the receiver of the position (he waives).
pub struct OnlyReceiver;

impl CancelRight for OnlyReceiver {
    fn allows(&self, pos: &Position, who: &PersonRef) -> bool {
        pos.commitment.receiver.id == who.id
    }
}

/// The right that belongs to a role (a role this version does not know: the narrow one, fail closed).
#[must_use]
pub fn cancel_right(role: Role) -> &'static dyn CancelRight {
    match role {
        Role::Primary | Role::Voluntary => &AnyParty,
        _ => &OnlyReceiver,
    }
}
