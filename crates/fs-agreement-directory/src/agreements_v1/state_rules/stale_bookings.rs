//! Cleaning at the start of the agreement service (draft 2.4, K-F3-3).
//!
//! Pattern: Specification (pure function).

use crate::agreements_v1::{Agreement, AgreementState, Key, PositionState, Utc};

/// A booking is older than this (fifteen minutes, in milliseconds) before it may be freed.
const MAX_AGE_MS: i64 = 15 * 60 * 1000;

/// The keys to release: booked more than fifteen minutes ago, and the key belongs to NO position that is `Active` or
/// `Fulfilled` in an agreement that is `Accepted` or `Fulfilled`. That also covers the crash between the partial
/// cancellation transaction and its `release`.
#[must_use]
pub fn stale_bookings(booked: &[(Key, Utc)], agreements: &[Agreement], now: Utc) -> Vec<Key> {
    booked
        .iter()
        .filter(|(_, at)| now.millis() - at.millis() > MAX_AGE_MS)
        .filter(|(key, _)| !in_use(key, agreements))
        .map(|(key, _)| key.clone())
        .collect()
}

fn in_use(key: &Key, agreements: &[Agreement]) -> bool {
    agreements
        .iter()
        .filter(|a| a.offer == key.offer)
        .filter(|a| {
            matches!(
                a.state,
                AgreementState::Accepted | AgreementState::Fulfilled
            )
        })
        .filter_map(|a| a.position(key.position))
        .any(|p| {
            matches!(
                p.state,
                PositionState::Active | PositionState::Fulfilled { .. }
            )
        })
}
