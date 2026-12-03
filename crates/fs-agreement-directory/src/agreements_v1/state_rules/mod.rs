//! The pure state functions of the positions (draft 3.3, R3, R3a, R4, R7), ONE implementation for the fake and
//! for the module `agreement`.
//!
//! Pattern: Specification - pure functions over the positions, no state, no I/O; rights are objects (Strategy)
//! behind a trait. Only modules and re-exports live here.

mod access;
mod cancel_origin;
mod cancel_right;
mod cascade;
mod change;
mod derive;
mod end_of_lock;
mod fulfil_right;
mod hold;
mod hold_lost;
mod hold_window;
mod holder_rule;
mod issued_kinds;
mod linked;
mod lock_duty;
mod open_minimum;
mod origins;
mod plan_cancel;
mod plan_fulfil;
mod plan_object;
mod protected;
mod stale_bookings;

pub use cancel_origin::{CancelOrigin, origin_of, stored_cause, stored_reason};
pub use cancel_right::{AnyParty, CancelRight, OnlyReceiver, cancel_right};
pub use cascade::cascade;
pub use change::{Change, apply};
pub use derive::derive_state;
pub use end_of_lock::{CancelCause, Decision, EndOfLock, LockContext, all_cases, release_decision};
pub use fulfil_right::{FulfilRight, all_fulfil_rights, may_fulfil};
pub use hold::min_unconfirmed_hold_until;
pub use hold_lost::{HoldLostPlan, plan_hold_lost};
pub use hold_window::check_hold_window;
pub use holder_rule::{HolderRule, IssuerHolds, ProviderHolds, all_holder_rules, holder_of};
pub use issued_kinds::IssuedKinds;
pub use linked::linked;
pub use lock_duty::{apply_holds, missing_holds, needs_lock};
pub use open_minimum::check_open_minimum;
pub use plan_cancel::plan_cancel;
pub use plan_fulfil::plan_fulfil;
pub use plan_object::plan_object;
pub use protected::{is_protected, unprotected_active};
pub use stale_bookings::stale_bookings;
