//! The deadline of the unconfirmed locks of the sender (draft 2.2, 11 rule 6).
//!
//! Pattern: Specification (pure function).

use crate::agreements_v1::{PersonRef, Position, PositionId, Utc};

/// The earliest `hold_until` among the locks of the positions `by` provides, that are still open and that the
/// decider has NOT confirmed (`confirmed`: the positions whose lock he confirmed in W1c; the agreement itself does
/// not store that). `None` = no unconfirmed lock = no `HoldLost` deadline.
#[must_use]
pub fn min_unconfirmed_hold_until(
    positions: &[Position],
    by: &PersonRef,
    confirmed: &[PositionId],
) -> Option<Utc> {
    positions
        .iter()
        .filter(|p| {
            !p.is_final() && p.commitment.provider.id == by.id && !confirmed.contains(&p.id)
        })
        .filter(|p| p.commitment.hold.is_some())
        .filter_map(|p| p.commitment.hold_until)
        .min()
}
