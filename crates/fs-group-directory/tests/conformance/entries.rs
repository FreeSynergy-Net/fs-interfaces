//! The entries of the conformance run: one per trait, and a provider that carries only some of the traits.

use crate::fx::Fx;
use crate::partial::Partial;
use fs_group_directory::FakeGroups;
use fs_group_directory::conformance::{
    run_conformance, run_group_invitations, run_group_log, run_group_memberships,
    run_group_nestings, run_group_records, run_group_rights,
};

/// The six entries together run exactly the rules of `run_conformance`, each one once, nothing skipped.
#[tokio::test]
async fn the_six_entries_run_the_same_rules_as_the_whole() {
    let whole = run_conformance(&Fx::new(FakeGroups::new())).await;
    let fx = Fx::new(FakeGroups::new());
    let parts = [
        run_group_records(&fx).await,
        run_group_memberships(&fx).await,
        run_group_nestings(&fx).await,
        run_group_invitations(&fx).await,
        run_group_rights(&fx).await,
        run_group_log(&fx).await,
    ];
    for part in &parts {
        assert!(part.failures.is_empty(), "failed: {:#?}", part.failures);
        assert!(part.skipped.is_empty(), "skipped: {:#?}", part.skipped);
    }
    let sum: usize = parts.iter().map(|p| p.checked).sum();
    // The records rules come on top of the whole's own rules (they are part of the whole as well).
    assert_eq!(
        sum, whole.checked,
        "every rule runs under exactly one entry"
    );
    assert!(parts.iter().all(|p| p.checked > 0), "an entry ran nothing");
}

/// Stage 1 (records + memberships): its two entries are green and complete; the rules that need more are skipped.
#[tokio::test]
async fn a_stage_one_provider_passes_its_entries_and_skips_the_rest() {
    let fx = Partial::stage_one();
    let records = run_group_records(&fx).await;
    let members = run_group_memberships(&fx).await;
    for r in [&records, &members] {
        assert!(r.failures.is_empty(), "failed: {:#?}", r.failures);
        assert!(r.skipped.is_empty(), "skipped: {:#?}", r.skipped);
        assert!(r.checked > 0);
    }
    let nest = run_group_nestings(&fx).await;
    assert!(nest.failures.is_empty(), "failed: {:#?}", nest.failures);
    assert_eq!(nest.checked, 0, "nothing of a missing trait is checked");
    assert!(
        nest.skipped.iter().any(|s| s.contains("GroupNestings")),
        "{:#?}",
        nest.skipped
    );
    let whole = run_conformance(&fx).await;
    assert!(whole.failures.is_empty(), "failed: {:#?}", whole.failures);
    assert!(!whole.skipped.is_empty() && !whole.is_complete());
}

/// A provider with `GroupRecords` alone: the records entry is green, the memberships entry is skipped.
#[tokio::test]
async fn a_records_only_provider_skips_the_memberships_rules() {
    let fx = Partial::records_only();
    let records = run_group_records(&fx).await;
    assert!(records.failures.is_empty(), "{:#?}", records.failures);
    assert!(records.skipped.is_empty(), "{:#?}", records.skipped);
    let members = run_group_memberships(&fx).await;
    assert_eq!(members.checked, 0);
    assert!(!members.skipped.is_empty() && !members.is_complete());
}
