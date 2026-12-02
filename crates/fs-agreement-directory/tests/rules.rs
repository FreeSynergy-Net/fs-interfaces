//! Simple tests of the pure checks (not the conformance of a provider: that is M1c).
#![allow(clippy::many_single_char_names)] // a and b are the two parties of every test
mod common;
use common::*;
use fs_agreement_directory::agreements_v1::*;
use fs_proposal_directory::pricing_types::{Catalog, EarlyPayment, PaymentTerms};

fn problems(r: Result<()>) -> Vec<Problem> {
    match r {
        Err(Error::Invalid(p)) => p,
        other => panic!("expected Invalid, got {other:?}"),
    }
}

fn check(positions: Vec<Position>) -> Result<()> {
    let (a, b) = (person("a"), person("b"));
    check_draft(&a, &draft(&b, positions), &Catalog::standard())
}

#[test]
fn a_sale_is_valid() {
    let (a, b) = (person("a"), person("b"));
    assert_eq!(check(sale(&a, &b)), Ok(()));
}

#[test]
fn needs_a_primary_and_forward_references_fail() {
    let (a, b) = (person("a"), person("b"));
    let mut p = sale(&a, &b);
    p.remove(0);
    assert!(problems(check(p)).contains(&Problem::NoPrimary));
    let mut q = sale(&a, &b);
    q[0].for_positions = vec![PositionId::new(2).unwrap()];
    assert!(problems(check(q)).contains(&Problem::ForwardReference));
}

#[test]
fn reciprocal_without_target_and_terms_mismatch() {
    let (a, b) = (person("a"), person("b"));
    let mut p = sale(&a, &b);
    p[1].for_positions.clear();
    assert!(problems(check(p)).contains(&Problem::ReciprocalWithoutTarget));
    let mut g = sale(&a, &b);
    g[0].terms = Some(Terms::Gift);
    assert_eq!(
        problems(check(g)),
        vec![Problem::TermsMismatch(PositionId::new(1).unwrap())]
    );
}

#[test]
fn use_of_a_thing_needs_an_end_and_voluntary_has_no_thing() {
    let (a, b) = (person("a"), person("b"));
    let mut c = commitment(&a, &b, Action::Use, pieces("1"));
    c.resource = Some(iri("https://market.example/resources/room"));
    let room = position(1, Role::Primary, Some(Terms::Gift), c, &[]);
    assert!(problems(check(vec![room])).contains(&Problem::UseWithoutEnd));
    let mut v = commitment(&b, &a, Action::Transfer, pieces("1"));
    v.resource = Some(iri("https://market.example/resources/x"));
    let mut p = sale(&a, &b);
    p.push(position(3, Role::Voluntary, None, v, &[]));
    assert!(problems(check(p)).contains(&Problem::VoluntaryWithResource));
}

#[test]
fn a_return_names_exactly_one_thing_it_returns() {
    let (a, b) = (person("a"), person("b"));
    let mut c = commitment(&a, &b, Action::TransferCustody, pieces("1"));
    c.resource = Some(iri("https://market.example/resources/saw"));
    let lend = position(1, Role::Primary, Some(Terms::Lend), c.clone(), &[]);
    let back = position(
        2,
        Role::Return,
        None,
        commitment(&b, &a, Action::TransferCustody, pieces("1")),
        &[1],
    );
    assert!(problems(check(vec![lend.clone(), back])).contains(&Problem::ReturnWithoutSource));
    let mut ok = commitment(&b, &a, Action::TransferCustody, pieces("1"));
    ok.resource = c.resource;
    assert_eq!(
        check(vec![lend, position(2, Role::Return, None, ok, &[1])]),
        Ok(())
    );
}

#[test]
fn only_two_parties_in_v1() {
    let (a, b, c) = (person("a"), person("b"), person("c"));
    let r = check_draft(&a, &draft(&b, sale(&a, &c)), &Catalog::standard());
    assert_eq!(
        r,
        Err(Error::Unsupported {
            capability: "agreement.prepare",
            reason: UnsupportedReason::ThirdParty
        })
    );
}

#[test]
fn money_terms_need_a_money_reciprocal() {
    let (a, b) = (person("a"), person("b"));
    let terms = PaymentTerms {
        early: vec![EarlyPayment {
            days: 10,
            rate: Decimal::parse("2").unwrap(),
            base: None,
        }],
        ..PaymentTerms::default()
    };
    let mut d = draft(&b, sale(&a, &b));
    d.payment_terms = Some(terms);
    assert_eq!(check_draft(&a, &d, &Catalog::standard()), Ok(()));
    let mut swap = sale(&a, &b);
    swap[1].commitment.amount = pieces("1");
    d.positions = swap;
    assert!(
        problems(check_draft(&a, &d, &Catalog::standard()))
            .contains(&Problem::MoneyTermsWithoutMoney)
    );
}

#[test]
fn a_money_deposit_and_its_return_are_valid() {
    let (a, b) = (person("a"), person("b"));
    let mut p = vec![position(
        1,
        Role::Primary,
        Some(Terms::Gift),
        commitment(&a, &b, Action::TransferCustody, pieces("1")),
        &[],
    )];
    p.push(position(
        2,
        Role::Security,
        None,
        commitment(&b, &a, Action::Transfer, eur("50")),
        &[1],
    ));
    p.push(position(
        3,
        Role::Return,
        None,
        commitment(&a, &b, Action::Transfer, eur("50")),
        &[2],
    ));
    assert_eq!(check(p), Ok(()));
}

#[test]
fn a_return_of_the_wrong_position_is_refused() {
    let (a, b) = (person("a"), person("b"));
    // Of a sale (Transfer), not of custody or use.
    let mut p = sale(&a, &b);
    p.push(position(
        3,
        Role::Return,
        None,
        commitment(&b, &a, Action::Transfer, pieces("2")),
        &[1],
    ));
    assert!(problems(check(p)).contains(&Problem::ReturnWithoutSource));
    // Of a reciprocal.
    let mut q = sale(&a, &b);
    q.push(position(
        3,
        Role::Return,
        None,
        commitment(&a, &b, Action::Transfer, eur("30.00")),
        &[2],
    ));
    assert!(problems(check(q)).contains(&Problem::ReturnWithoutSource));
}
