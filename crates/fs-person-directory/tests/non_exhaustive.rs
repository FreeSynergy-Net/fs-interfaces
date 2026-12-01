//! W1 (0.4.0): the error and answer enums of `person_directory_v1` are `#[non_exhaustive]` (a later cause or state is
//! no break); a `match` from outside needs a wildcard arm. Each function names EVERY variant and keeps a `_` arm:
//! with `deny(unreachable_patterns)` the arm is an error as soon as the attribute is gone (mutant check). The structs
//! of the locked trait stay open on purpose: providers build them (a new field would be a `_v2`).
//!
//! Pattern: none (test).
#![deny(unreachable_patterns)]

use fs_person_directory::{EntryState, Error, Resolved, Unreachable};

fn error(e: &Error) -> &'static str {
    match e {
        Error::Unsupported { .. } => "unsupported",
        Error::Forbidden { .. } => "forbidden",
        Error::Invalid(_) => "invalid",
        Error::NoExcerpt { .. } => "no-excerpt",
        Error::BatchClosed(_) => "batch-closed",
        Error::Unavailable(_) => "unavailable",
        _ => "other",
    }
}

fn unreachable_(u: Unreachable) -> &'static str {
    match u {
        Unreachable::NotRunning => "not-running",
        Unreachable::Timeout => "timeout",
        Unreachable::Locked => "locked",
        Unreachable::Storage => "storage",
        _ => "other",
    }
}

fn resolved(r: &Resolved) -> &'static str {
    match r {
        Resolved::Found(_) => "found",
        Resolved::Deleted { .. } => "deleted",
        Resolved::NotShared => "not-shared",
        Resolved::Unknown => "unknown",
        _ => "other",
    }
}

fn state(s: EntryState) -> &'static str {
    match s {
        EntryState::Confirmed => "confirmed",
        EntryState::Proposed => "proposed",
        _ => "other",
    }
}

#[test]
fn growing_enums_need_a_wildcard_arm() {
    assert_eq!(error(&Error::Invalid(vec![])), "invalid");
    assert_eq!(unreachable_(Unreachable::Timeout), "timeout");
    assert_eq!(resolved(&Resolved::Unknown), "unknown");
    assert_eq!(state(EntryState::Confirmed), "confirmed");
}
