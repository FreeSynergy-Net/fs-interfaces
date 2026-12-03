//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the provider under test).

use super::cx::{Cx, Report};
use super::{
    ConformanceFixture, rules_actor, rules_cancel, rules_cleanup, rules_draft, rules_fulfil,
    rules_holder, rules_holdlost, rules_issuer, rules_keys, rules_outbox, rules_r5, rules_state,
    rules_terms,
};

/// Run ALL rules against the provider.
pub async fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::new(fixture);
    rules_draft::rules(&mut cx).await;
    rules_terms::rules(&mut cx).await;
    rules_state::rules(&mut cx).await;
    rules_cancel::rules(&mut cx).await;
    rules_fulfil::rules(&mut cx).await;
    rules_keys::rules(&mut cx).await;
    rules_outbox::rules(&mut cx).await;
    rules_holdlost::rules(&mut cx).await;
    rules_issuer::rules(&mut cx).await;
    rules_holder::rules(&mut cx).await;
    rules_r5::rules(&mut cx).await;
    rules_actor::rules(&mut cx).await;
    rules_cleanup::rules(&mut cx).await;
    cx.report
}
