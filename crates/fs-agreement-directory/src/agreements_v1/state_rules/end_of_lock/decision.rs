//! The end of a lock (draft R5 "Ende der Sperre", cases 1-4 and the holder rule), as objects.
//!
//! Pattern: Strategy - one object per case behind [`EndOfLock`]; the first case that knows the position decides. A
//! new case is a new object in `all_cases`, not a longer `match`.

use super::{
    cancelled::Cancelled, returned::ReturnFinal, transferred::Transferred, until_end::UntilEnd,
};
use crate::agreements_v1::{Agreement, Position, PositionId, ReleaseReason, Utc};

/// Who caused the cancellation, seen from the HOLDER of the lock: his own call (own `cancel`, a cascade of it, his own
/// `withdraw`/`reject`) or a foreign one (the other party). The agreement does not store the actor, so the holder's
/// workflow tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CancelCause {
    Own,
    Foreign,
}

/// What the holder knows when he asks whether a lock ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockContext {
    pub cause: CancelCause,
    /// The holder has confirmed with his one command (`release(key, HolderConfirmed)`, only a human).
    pub confirmed: bool,
    pub now: Utc,
}

/// The answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Not yet, and nothing to wait for but another position (case 3) or nothing at all (still `Active`).
    Keep,
    /// A foreign cancellation or `HoldLost`: only the holder's confirmation frees the lock (case 1).
    AwaitConfirmation,
    /// Free at this time (case 4, `time.end`); a timer step that survives a restart.
    At(Utc),
    /// Free now with this reason.
    Release(ReleaseReason),
}

/// Pattern: Strategy - one case of the end of a lock.
pub trait EndOfLock: Send + Sync {
    /// `Some` when this case knows the position, `None` to pass to the next one.
    fn decide(
        &self,
        agreement: &Agreement,
        position: &Position,
        ctx: &LockContext,
    ) -> Option<Decision>;
}

/// ALL cases in the order of the draft; every final position with a thing has exactly one.
#[must_use]
pub fn all_cases() -> Vec<Box<dyn EndOfLock>> {
    vec![
        Box::new(Cancelled),
        Box::new(Transferred),
        Box::new(ReturnFinal),
        Box::new(UntilEnd),
    ]
}

/// What the holder of the lock of `position` does now. A position without a lock of its own (no `hold`, e.g. a
/// Return, which runs under the lock of its source) and an `Active` one: `Keep`.
#[must_use]
pub fn release_decision(
    agreement: &Agreement,
    position: PositionId,
    ctx: &LockContext,
) -> Decision {
    let Some(p) = agreement.position(position) else {
        return Decision::Keep;
    };
    if p.commitment.hold.is_none() {
        return Decision::Keep;
    }
    all_cases()
        .iter()
        .find_map(|c| c.decide(agreement, p, ctx))
        .unwrap_or(Decision::Keep)
}
