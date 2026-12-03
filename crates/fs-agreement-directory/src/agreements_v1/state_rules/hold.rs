//! The deadline of the unconfirmed locks of the sender (draft 2.2, 11 rule 6).
//!
//! Pattern: Specification (pure function).

use super::holder_rule::holder_of;
use crate::agreements_v1::{PersonRef, Position, Utc};

/// The earliest `hold_until` among the locks that `by` HOLDS (`holder_of`) and that are still open. Whether the
/// lock is confirmed is a state of the reservation (one source of truth); the agreement only knows the sender's
/// locks as unconfirmed, the others were confirmed by their holder at `accept` (W1c). `None` = no lock of `by` =
/// no `HoldLost` deadline.
#[must_use]
pub fn min_unconfirmed_hold_until(positions: &[Position], by: &PersonRef) -> Option<Utc> {
    positions
        .iter()
        .filter(|p| !p.is_final() && holder_of(p).id == by.id)
        .filter(|p| p.commitment.hold.is_some())
        .filter_map(|p| p.commitment.hold_until)
        .min()
}
