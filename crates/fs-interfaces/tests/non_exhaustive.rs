//! W1 (0.4.0): the growing enums of `fs-interfaces` are `#[non_exhaustive]`, so a later variant is not a break. From
//! outside the crate every `match` needs a wildcard arm. Each function below names EVERY variant and keeps a `_` arm:
//! with `deny(unreachable_patterns)` the arm is an error as soon as the attribute is gone (mutant check).
//!
//! Pattern: none (test).
#![deny(unreachable_patterns)]

use fs_interfaces::capabilities;
use fs_interfaces::forms::{Art, Status};

fn cap(s: capabilities::Status) -> &'static str {
    match s {
        capabilities::Status::Stable => "stable",
        capabilities::Status::Planned => "planned",
        _ => "other",
    }
}

fn form(s: Status) -> &'static str {
    match s {
        Status::Stable => "stable",
        Status::Planned => "planned",
        _ => "other",
    }
}

fn art(a: Art) -> &'static str {
    match a {
        Art::Records => "records",
        Art::Text => "text",
        Art::Flag => "flag",
        Art::Command => "command",
        Art::Time => "time",
        Art::Reference => "reference",
        Art::Number => "number",
        _ => "other",
    }
}

#[test]
fn growing_enums_need_a_wildcard_arm() {
    assert_eq!(cap(capabilities::Status::Stable), "stable");
    assert_eq!(form(Status::Planned), "planned");
    assert_eq!(art(Art::Time), "time");
}
