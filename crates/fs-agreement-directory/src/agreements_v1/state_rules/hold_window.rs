//! The window of the sender's locks at `accept` (draft 2.2 step 1, 11 rule 6).
//!
//! Pattern: Specification (pure function).

use super::hold::min_unconfirmed_hold_until;
use crate::agreements_v1::{Agreement, Clash, Error, Result, Utc};

/// Ten minutes in milliseconds: a lock that ends sooner cannot carry the delivery of the accept.
const MARGIN_MS: i64 = 10 * 60 * 1000;

/// `Conflict(HoldExpired)` when the earliest UNCONFIRMED lock of the sender ends within ten minutes from `now`. The
/// decider's own locks (confirmed in W1c) do not count (11 rule 6).
///
/// # Errors
/// `Conflict(HoldExpired)`.
pub fn check_hold_window(agreement: &Agreement, now: Utc) -> Result<()> {
    match min_unconfirmed_hold_until(&agreement.positions, &agreement.by, &[]) {
        Some(until) if until.millis() <= now.millis() + MARGIN_MS => {
            Err(Error::Conflict(Clash::HoldExpired))
        }
        _ => Ok(()),
    }
}
