//! W1 (0.4.0): `CommandKind` and `Verify` are `#[non_exhaustive]`; a `match` from outside needs a wildcard arm. Each
//! function names EVERY variant and keeps a `_` arm: with `deny(unreachable_patterns)` the arm is an error as soon as
//! the attribute is gone (mutant check).
//!
//! Pattern: none (test).
#![deny(unreachable_patterns)]

use fs_module::{CommandKind, Verify};

fn kind(k: CommandKind) -> &'static str {
    match k {
        CommandKind::Record => "record",
        CommandKind::Set => "set",
        _ => "other",
    }
}

fn verify(v: &Verify) -> &'static str {
    match v {
        Verify::None => "none",
        Verify::Value { .. } => "value",
        Verify::Gone { .. } => "gone",
        _ => "other",
    }
}

#[test]
fn growing_enums_need_a_wildcard_arm() {
    assert_eq!(kind(CommandKind::Record), "record");
    assert_eq!(verify(&Verify::None), "none");
}
