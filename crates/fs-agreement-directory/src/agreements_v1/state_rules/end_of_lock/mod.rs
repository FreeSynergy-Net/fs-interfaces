//! R5 "Ende der Sperre": the four cases and the holder rule, as objects. Only modules and re-exports.
//!
//! Pattern: Strategy (see `decision.rs`).

mod cancelled;
mod decision;
mod returned;
mod transferred;
mod until_end;

pub use decision::{CancelCause, Decision, EndOfLock, LockContext, all_cases, release_decision};
