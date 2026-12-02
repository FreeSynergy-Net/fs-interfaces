//! Why a lock (reservation) is released.
//!
//! Pattern: Value object (plain enum; the rules of the end of a lock are the draft R5).

/// Why `reservation.release` is called; a second call with another reason is still a success (idempotent).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReleaseReason {
    Rejected,
    Withdrawn,
    Cancelled,
    PositionCancelled,
    Expired,
    Superseded,
    AcceptFailed,
    NotSent,
    Fulfilled,
    /// The holder confirms after a foreign cancellation (only a human).
    HolderConfirmed,
}
