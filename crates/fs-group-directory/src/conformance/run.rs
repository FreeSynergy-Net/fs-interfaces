//! The runners of the conformance rules: one entry for the whole contract and one per trait.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the provider under test) + Role
//! Interface (every rule names the parts it needs; a part the fixture does not offer makes the rule SKIPPED, never
//! passed). A rule runs once, under the entry of the LAST trait it needs: it needs the earlier ones to set up data.

use super::cx::{Cx, Report};
use super::parts::{INV, LOG, MEM, NEST, Need, REC, RIG, entry_of, names};
use super::{
    ConformanceFixture, rules_deep, rules_directions, rules_groups, rules_hidden, rules_invites,
    rules_leaving, rules_members, rules_mirror, rules_nesting, rules_records, rules_requests,
    rules_rights, rules_until,
};

/// Every part of the contract.
const ALL: Need = REC | MEM | NEST | INV | RIG | LOG;

/// Run one rule when it belongs to `entry` (or `entry` is `ALL`) and the fixture offers the parts it needs;
/// otherwise note it as skipped.
macro_rules! rule {
    ($cx:ident, $entry:ident, $need:expr, $name:literal, $call:expr) => {
        if $entry == ALL || $entry == entry_of($need) {
            let missing = $cx.parts.missing($need);
            if missing == 0 {
                $call.await;
            } else {
                $cx.skip(&format!("{}: needs {}", $name, names(missing)));
            }
        }
    };
}

async fn run(fixture: &dyn ConformanceFixture, entry: Need) -> Report {
    let Some(mut cx) = Cx::new(fixture).await else {
        return Report {
            failures: vec!["setup: the fixture names no asking person".to_owned()],
            ..Report::default()
        };
    };
    if cx.parts.missing(REC) != 0 {
        cx.skip("records: the fixture offers no GroupRecords");
        return cx.report;
    }
    rule!(cx, entry, REC, "records", rules_records::rules(&mut cx));
    rule!(
        cx,
        entry,
        REC | MEM | NEST | RIG | LOG,
        "groups",
        rules_groups::rules(&mut cx)
    );
    rule!(
        cx,
        entry,
        REC | MEM | NEST | RIG,
        "nesting",
        rules_nesting::rules(&mut cx)
    );
    rule!(cx, entry, REC | NEST, "deep", rules_deep::rules(&mut cx));
    rule!(
        cx,
        entry,
        REC | MEM | NEST | RIG,
        "directions",
        rules_directions::rules(&mut cx)
    );
    rule!(
        cx,
        entry,
        REC | NEST,
        "requests",
        rules_requests::rules(&mut cx)
    );
    rule!(
        cx,
        entry,
        REC | MEM,
        "members",
        rules_members::rules(&mut cx)
    );
    rule!(
        cx,
        entry,
        REC | MEM | INV,
        "invitations",
        rules_invites::rules(&mut cx)
    );
    rule!(
        cx,
        entry,
        REC | MEM | NEST | RIG,
        "leaving",
        rules_leaving::rules(&mut cx)
    );
    rule!(cx, entry, REC | MEM, "until", rules_until::rules(&mut cx));
    rule!(
        cx,
        entry,
        REC | MEM | RIG | LOG,
        "rights",
        rules_rights::rules(&mut cx)
    );
    rule!(cx, entry, ALL, "hidden", rules_hidden::rules(&mut cx));
    rule!(
        cx,
        entry,
        REC | MEM | NEST,
        "mirror",
        rules_mirror::rules(&mut cx)
    );
    cx.act_me().await;
    cx.report
}

/// Run every rule against the provider of `fixture` (data is seeded through the trait: the asking person needs
/// `create`). Returns the failed and the skipped rules; empty `failures` means conformant. A provider that carries
/// only some of the six traits gets its other rules SKIPPED (so `is_complete` is false); use the entries of the
/// traits it does carry.
pub async fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    run(fixture, ALL).await
}

/// The rules of `GroupRecords` alone (create, read, change, search by text, trash, restore).
pub async fn run_group_records(fixture: &dyn ConformanceFixture) -> Report {
    run(fixture, REC).await
}

/// The rules under `GroupMemberships` (they set up their groups through `GroupRecords`; the provider needs both).
pub async fn run_group_memberships(fixture: &dyn ConformanceFixture) -> Report {
    run(fixture, MEM).await
}

/// The rules under `GroupNestings` (needs `GroupRecords`; rules that also need memberships, rights or the log
/// are skipped when the fixture offers no such part).
pub async fn run_group_nestings(fixture: &dyn ConformanceFixture) -> Report {
    run(fixture, NEST).await
}

/// The rules under `GroupInvitations`.
pub async fn run_group_invitations(fixture: &dyn ConformanceFixture) -> Report {
    run(fixture, INV).await
}

/// The rules under `GroupRights`.
pub async fn run_group_rights(fixture: &dyn ConformanceFixture) -> Report {
    run(fixture, RIG).await
}

/// The rules under `GroupLog` (the largest ones: they touch every part).
pub async fn run_group_log(fixture: &dyn ConformanceFixture) -> Report {
    run(fixture, LOG).await
}

/// Run the rules of `groups` (owners, levels, addons, interventions) against the provider of `fixture`; the
/// fixture must offer `groups()` and `governance()`, else every rule is skipped. Run `run_conformance` too: the governance rules come on top of the base rules.
pub async fn run_conformance_governance(fixture: &dyn ConformanceFixture) -> Report {
    let Some(mut cx) = Cx::new(fixture).await else {
        return Report {
            failures: vec!["setup: the fixture names no asking person".to_owned()],
            ..Report::default()
        };
    };
    if cx.gov.is_none() {
        cx.skip("groups: the fixture offers no GroupGovernance");
        return cx.report;
    }
    let missing = cx.parts.missing(ALL);
    if missing != 0 {
        cx.skip(&format!("groups: governance rules need {}", names(missing)));
        return cx.report;
    }
    super::rules_owner::rules(&mut cx).await;
    super::rules_addon::rules(&mut cx).await;
    super::rules_scope::rules(&mut cx).await;
    super::rules_operator::rules(&mut cx).await;
    cx.act_me().await;
    cx.report
}
