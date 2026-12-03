//! The duty to lock and the holder rule (`holder_of`, `needs_lock`, `missing_holds`, `apply_holds`).
//!
//! Pattern: none (tests).
use fs_agreement_directory::agreements_v1::*;
mod common;
use common::*;

fn thing(n: u16, from: &PersonRef, to: &PersonRef, kind: &str, role: Role) -> Position {
    let mut c = commitment(from, to, Action::Transfer, pieces("1"));
    c.conforms_to = iri(kind);
    c.resource = Some(iri(&format!("https://market.example/resources/t{n}")));
    position(
        n,
        role,
        (role == Role::Primary).then_some(Terms::Gift),
        c,
        &[],
    )
}

#[test]
fn the_provider_holds_but_the_issuer_of_a_voucher_does() {
    let (seller, buyer) = (person("seller"), person("buyer"));
    let ticket = thing(1, &seller, &buyer, "fs:Ticket", Role::Primary);
    let voucher = thing(2, &buyer, &seller, "fs:Voucher", Role::Reciprocal);
    assert_eq!(holder_of(&ticket).id, seller.id);
    assert_eq!(holder_of(&voucher).id, seller.id, "receiver = issuer");
}

#[test]
fn issued_kinds_are_data_and_can_grow() {
    let mut kinds = IssuedKinds::standard();
    assert!(kinds.contains(&iri("fs:Voucher")));
    assert!(!kinds.contains(&iri("fs:Ticket")));
    assert!(kinds.register(iri("fs:Coupon")));
    assert!(!kinds.register(iri("fs:Coupon")));
}

#[test]
fn a_return_needs_no_lock_and_missing_ones_are_per_holder() {
    let (s, b) = (person("s"), person("b"));
    let ps = vec![
        thing(1, &s, &b, "fs:Ticket", Role::Primary),
        thing(2, &b, &s, "fs:Voucher", Role::Reciprocal),
        thing(3, &b, &s, "fs:Tool", Role::Return),
    ];
    assert!(!needs_lock(&ps[2]));
    let ids = |v: Vec<PositionId>| v.iter().map(|i| i.get()).collect::<Vec<_>>();
    assert_eq!(ids(missing_holds(&ps, None)), [1, 2]);
    assert_eq!(
        ids(missing_holds(&ps, Some(&s))),
        [1, 2],
        "the seller holds both"
    );
    assert!(
        missing_holds(&ps, Some(&b)).is_empty(),
        "the buyer holds none"
    );
}

#[test]
fn claims_only_for_the_positions_the_claimer_holds() {
    let (s, b) = (person("s"), person("b"));
    let mut ps = vec![thing(2, &b, &s, "fs:Voucher", Role::Reciprocal)];
    let claim = (
        ps[0].id,
        iri("https://market.example/holds/2"),
        Utc::from_millis(5),
    );
    assert!(
        apply_holds(&mut ps, &b, vec![claim.clone()]).is_err(),
        "the buyer provides it, the issuer holds"
    );
    assert!(apply_holds(&mut ps, &s, vec![claim]).is_ok());
    assert!(ps[0].commitment.hold.is_some());
}

#[test]
fn the_issuers_lock_is_no_deadline_of_the_sender() {
    let (s, b) = (person("s"), person("b"));
    let mut ps = vec![thing(2, &b, &s, "fs:Voucher", Role::Reciprocal)];
    ps[0].commitment.hold = Some(iri("https://market.example/holds/2"));
    ps[0].commitment.hold_until = Some(Utc::from_millis(1000));
    assert_eq!(min_unconfirmed_hold_until(&ps, &b), None);
    assert_eq!(
        min_unconfirmed_hold_until(&ps, &s),
        Some(Utc::from_millis(1000))
    );
}
