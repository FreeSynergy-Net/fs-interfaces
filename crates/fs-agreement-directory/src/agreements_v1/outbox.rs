//! The outbox of an agreement, visible in the contract (review card K2).
//!
//! Pattern: State (`Delivery`) + Value object (`OutboxEntry`, `OutboxView`). Additive: `Agreement` itself did not
//! change, the outbox is read through its own trait method.

use super::{CancelReason, OutboxState, PositionId, Reference};

/// What an entry carries (the activities of the draft 3.8).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutboxKind {
    /// `AcceptAgreement`.
    Accept,
    /// `FulfilAgreement{positions}`.
    Fulfil,
    /// `CancelAgreement{positions, reason}` (the positions include the cascade).
    Cancel(CancelReason),
}

/// Where an entry stands. The outbox delivers strictly in `seq` order, the next one after the receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Delivery {
    Queued,
    Delivered,
    /// Dropped before delivery (`HoldLost` before the accept arrived, K-F3-1).
    Discarded,
}

/// One outgoing activity of an agreement.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct OutboxEntry {
    /// The id of the activity: the receiver drops doubles by it (draft 2.2).
    pub id: Reference,
    /// 1, 2, 3 ... per agreement, never reused.
    pub seq: u64,
    pub kind: OutboxKind,
    pub positions: Vec<PositionId>,
    pub delivery: Delivery,
}

impl OutboxEntry {
    /// An entry.
    #[must_use]
    pub fn new(
        id: Reference,
        seq: u64,
        kind: OutboxKind,
        positions: Vec<PositionId>,
        delivery: Delivery,
    ) -> Self {
        Self {
            id,
            seq,
            kind,
            positions,
            delivery,
        }
    }
}

/// What a party reads: the entries of the outbox of the HOME (both parties may read them) and, for the sender
/// only, the state of his `OfferAgreement`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct OutboxView {
    /// `Some` only for the sender; the decider never sees it.
    pub state: Option<OutboxState>,
    pub entries: Vec<OutboxEntry>,
}

impl OutboxView {
    /// A view.
    #[must_use]
    pub fn new(state: Option<OutboxState>, entries: Vec<OutboxEntry>) -> Self {
        Self { state, entries }
    }
}
