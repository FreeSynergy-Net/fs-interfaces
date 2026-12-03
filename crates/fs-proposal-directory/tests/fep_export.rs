//! Export of a proposal in the shape of FEP-0837. Pattern: Specification test.
mod common;
use common::*;
use fs_proposal_directory::fep::{RoleCount, check_export_shape, proposal_to_fep};
use fs_proposal_directory::proposals_v1::*;

#[test]
fn proposal_goes_out_as_one_primary_and_one_reciprocal() {
    let f = proposal_to_fep(&proposal()).unwrap();
    assert_eq!(f.purpose, "offer");
    assert_eq!(f.publishes.action, "transfer");
    assert_eq!(f.publishes.resource_quantity.has_unit, "one");
    assert_eq!(f.publishes.resource_quantity.has_numerical_value, "1");
    let r = f.reciprocal.unwrap();
    assert_eq!(r.resource_quantity.has_unit, "currencyAmount");
    assert_eq!(r.resource_quantity.has_numerical_value, "30.00");
    // The currency is not lost: it is the kind of the resource (FEP example: Q4917 with currencyAmount).
    assert_eq!(
        r.resource_conforms_to,
        "https://www.wikidata.org/wiki/Q4916"
    );
    assert!(f.unit_based);
}

#[test]
fn what_the_fep_cannot_say_is_refused_not_dropped() {
    let refused = |p: &Proposal| {
        matches!(
            proposal_to_fep(p),
            Err(Error::Unsupported {
                reason: UnsupportedReason::FepShape,
                ..
            })
        )
    };
    let mut p = proposal();
    p.primary.action = Action::TransferCustody;
    assert!(refused(&p));
    let mut p = proposal();
    p.reciprocal.as_mut().unwrap().suggested = Some(eur("20"));
    assert!(refused(&p));
    let mut p = proposal();
    p.primary.tiers.push(Tier {
        from: one("10"),
        price: eur("25"),
    });
    assert!(refused(&p));
    let mut p = proposal();
    p.primary.resource = Some(iri("urn:uuid:0191f6b2-0000-7000-8000-000000000001"));
    assert!(refused(&p));
    let mut p = proposal();
    p.primary.amount = Measure::new(Decimal::parse("2").unwrap(), UnitRef::ece("KGM").unwrap());
    assert!(refused(&p));
    // A currency the table does not know is refused, never exported without its code.
    let mut p = proposal();
    p.reciprocal.as_mut().unwrap().amount = Measure::new(
        Decimal::parse("5").unwrap(),
        UnitRef::currency("CHF").unwrap(),
    );
    assert!(refused(&p));
}

#[test]
fn stipulates_is_one_commitment_not_a_list() {
    let ok = |primary, reciprocal, other| {
        check_export_shape(RoleCount {
            primary,
            reciprocal,
            other,
        })
        .is_ok()
    };
    assert!(ok(1, 0, 0));
    assert!(ok(1, 1, 0));
    assert!(!ok(2, 1, 0));
    assert!(!ok(1, 2, 0));
    assert!(!ok(1, 1, 1));
    assert!(!ok(0, 1, 0));
}
