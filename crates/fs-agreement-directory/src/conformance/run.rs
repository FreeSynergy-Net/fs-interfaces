//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the provider under test).

use super::cx::{Cx, Report};
use super::{ConformanceFixture, rules_cancel, rules_draft, rules_fulfil, rules_state};

/// Run ALL rules against the provider.
pub async fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::new(fixture);
    rules_draft::rules(&mut cx).await;
    rules_state::rules(&mut cx).await;
    rules_cancel::rules(&mut cx).await;
    rules_fulfil::rules(&mut cx).await;
    cx.report
}
