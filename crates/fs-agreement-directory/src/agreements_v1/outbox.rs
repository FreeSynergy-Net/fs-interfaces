//! The outbox of an agreement, visible in the contract (review card K2).
//!
//! Pattern: State (`Delivery`) + Value object (`OutboxEntry`, `OutboxView`). Additive: `Agreement` itself did not
//! change, the outbox is read through its own trait method.

use super::{CancelReason, OutboxState, PositionId};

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
pub struct OutboxEntry {
    /// 1, 2, 3 ... per agreement, never reused.
    pub seq: u64,
    pub kind: OutboxKind,
    pub positions: Vec<PositionId>,
    pub delivery: Delivery,
}

/// What the sender reads: the state of his `OfferAgreement` in his outbox and the entries of the agreement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutboxView {
    pub state: OutboxState,
    pub entries: Vec<OutboxEntry>,
}
