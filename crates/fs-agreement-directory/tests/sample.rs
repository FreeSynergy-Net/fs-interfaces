//! The sample scenarios of the market contract.
//!
//! Pattern: none (tests). Red when a scenario breaks a rule of the contract or loses its point.
use fs_agreement_directory::agreements_v1::*;
use fs_agreement_directory::sample::{all, by_name};
use fs_proposal_directory::pricing_types::Catalog;

#[test]
fn every_scenario_passes_the_checks_of_the_draft() {
    let list = all();
    assert_eq!(list.len(), 9);
    for s in list {
        let s = s.build();
        assert_eq!(
            check_draft(&s.by, &s.draft, &Catalog::standard()),
            Ok(()),
            "{}",
            s.name
        );
    }
}

#[test]
fn the_names_are_unique_and_found() {
    let names: Vec<_> = all().iter().map(|s| s.name()).collect();
    for n in &names {
        assert_eq!(by_name(n).map(|s| s.name), Some(*n));
        assert_eq!(names.iter().filter(|x| *x == n).count(), 1);
    }
    assert!(by_name("nothing").is_none());
}

fn roles(name: &str) -> Vec<Role> {
    by_name(name)
        .unwrap()
        .draft
        .positions
        .iter()
        .map(|p| p.role)
        .collect()
}

#[test]
fn the_ticket_order_has_two_tickets_an_add_on_a_fee_and_a_member_rebate() {
    let d = by_name("ticket-order").unwrap().draft;
    let prim = |t| d.positions.iter().filter(|p| p.terms == Some(t)).count();
    assert_eq!(prim(Terms::Sell), 3, "two tickets and the add-on");
    let add_on = &d.positions[4];
    assert_eq!(add_on.for_positions, vec![PositionId::new(1).unwrap()]);
    assert_eq!(d.adjustments.len(), 3);
}

#[test]
fn deposit_has_a_security_and_two_returns_and_the_free_ticket_has_no_reciprocal() {
    use Role::*;
    assert_eq!(
        roles("deposit"),
        vec![Primary, Reciprocal, Security, Return, Return]
    );
    assert_eq!(roles("free-ticket"), vec![Primary]);
    assert_eq!(
        by_name("free-ticket").unwrap().draft.positions[0].terms,
        Some(Terms::Gift)
    );
}

#[test]
fn helfa_has_no_money_anywhere() {
    let d = by_name("helfa").unwrap().draft;
    assert!(d.positions.iter().all(|p| !p.commitment.amount.is_money()));
    assert!(d.adjustments.is_empty() && d.payment_terms.is_none());
    assert_eq!(d.positions.len(), 5);
    assert!(
        d.positions[1].attendee.is_some(),
        "Tom has a name at the gate"
    );
}
