//! The pure state functions: R7, R3, R3a, R4, the plans, K4 and K7 (no desk involved).
//!
//! Pattern: none (tests).
mod common;
use common::*;
use fs_agreement_directory::agreements_v1::*;

fn id(n: u16) -> PositionId {
    PositionId::new(n).unwrap()
}

fn fulfilled(mut p: Position, by: &PersonRef) -> Position {
    p.state = PositionState::Fulfilled {
        by: by.clone(),
        evidence: None,
    };
    p
}

fn cancelled(mut p: Position) -> Position {
    p.state = PositionState::Cancelled(CancelReason::HoldLost);
    p
}

/// 1 and 2 primaries, 3 ONE reciprocal for both, 4 voluntary.
fn two(a: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let mut p = sale(a, b);
    p.push(position(
        3,
        Role::Primary,
        Some(Terms::Sell),
        commitment(a, b, Action::Transfer, pieces("1")),
        &[],
    ));
    p[1].for_positions = vec![id(1), id(3)];
    p.push(position(
        4,
        Role::Voluntary,
        None,
        commitment(b, a, Action::Transfer, eur("1.00")),
        &[],
    ));
    p
}

fn agreement(positions: Vec<Position>, a: &PersonRef, b: &PersonRef) -> Agreement {
    Agreement {
        id: Some(iri("https://market.example/offers/o1/agreement")),
        offer: iri("https://market.example/offers/o1"),
        revision: Revision(1),
        by: a.clone(),
        decider: b.clone(),
        positions,
        adjustments: Vec::new(),
        payment_terms: None,
        state: AgreementState::Accepted,
        note: MultilineText::parse("n").unwrap(),
        generator: None,
        asserted: Asserted::LocalUnverified,
        decided: None,
        objections: Vec::new(),
    }
}

#[test]
fn derive_ignores_voluntary_and_needs_one_fulfilled() {
    let (a, b) = (person("a"), person("b"));
    let p = two(&a, &b);
    assert_eq!(derive_state(&p), AgreementState::Accepted);
    let all_gone: Vec<Position> = p.iter().cloned().map(cancelled).collect();
    assert_eq!(derive_state(&all_gone), AgreementState::Cancelled);
    let mut mixed = all_gone.clone();
    mixed[0] = fulfilled(mixed[0].clone(), &b);
    mixed[3].state = PositionState::Active;
    assert_eq!(
        derive_state(&mixed),
        AgreementState::Fulfilled,
        "an active voluntary position never blocks"
    );
    let mut only_tip = all_gone;
    only_tip[3].state = PositionState::Active;
    assert_eq!(
        derive_state(&only_tip),
        AgreementState::Cancelled,
        "and it never makes a fulfilled one"
    );
}

#[test]
fn protection_needs_a_fulfilled_target_and_a_protectable_role() {
    let (a, b) = (person("a"), person("b"));
    let mut p = two(&a, &b);
    assert!(!is_protected(&p[1], &p));
    p[0] = fulfilled(p[0].clone(), &b);
    assert!(is_protected(&p[1], &p));
    assert!(!is_protected(&p[0], &p), "a primary is never protected");
    assert!(
        !is_protected(&p[3], &p),
        "a voluntary position is never protected"
    );
}

#[test]
fn the_cascade_is_a_fixed_point_and_skips_empty_and_protected() {
    let (a, b) = (person("a"), person("b"));
    let mut p = two(&a, &b);
    // 5 hangs on 2 (reciprocal), 2 on 1 and 3.
    p.push(position(
        5,
        Role::Return,
        None,
        commitment(&b, &a, Action::Transfer, eur("1.00")),
        &[2],
    ));
    assert_eq!(
        cascade(&p, &[id(1)]),
        Vec::<PositionId>::new(),
        "one of two is not all"
    );
    assert_eq!(cascade(&p, &[id(1), id(3)]), vec![id(2), id(5)]);
    assert!(
        !cascade(&p, &[id(1), id(3)]).contains(&id(4)),
        "empty for_positions never cascade"
    );
    let mut q = p.clone();
    q[0] = fulfilled(q[0].clone(), &b);
    assert!(
        cascade(&q, &[id(3)]).is_empty(),
        "a fulfilled position holds the chain"
    );
}

#[test]
fn linked_names_the_reciprocal_that_stays_half_cancelled() {
    let (a, b) = (person("a"), person("b"));
    let p = two(&a, &b);
    assert_eq!(linked(&p, &[id(1)]), vec![id(2)]);
    assert_eq!(linked(&p, &[id(1), id(3)]), Vec::<PositionId>::new());
    assert!(
        linked(&p, &[id(1), id(2)]).is_empty(),
        "the reciprocal itself is cancelled too"
    );
    assert_eq!(linked(&p, &[]), Vec::<PositionId>::new());
}

#[test]
fn the_unconfirmed_hold_deadline_is_the_least_of_the_senders_open_locks() {
    let (a, b) = (person("a"), person("b"));
    let mut p = two(&a, &b);
    assert_eq!(
        min_unconfirmed_hold_until(&p, &a, &[]),
        None,
        "no lock, no deadline"
    );
    p[0].commitment.hold = Some(iri("https://market.example/holds/1"));
    p[0].commitment.hold_until = Some(Utc::from_millis(2000));
    p[2].commitment.hold = Some(iri("https://market.example/holds/3"));
    p[2].commitment.hold_until = Some(Utc::from_millis(1000));
    assert_eq!(
        min_unconfirmed_hold_until(&p, &a, &[]),
        Some(Utc::from_millis(1000))
    );
    assert_eq!(
        min_unconfirmed_hold_until(&p, &a, &[id(3)]),
        Some(Utc::from_millis(2000))
    );
    assert_eq!(
        min_unconfirmed_hold_until(&p, &b, &[]),
        None,
        "only the sender's locks count"
    );
}

#[test]
fn plans_refuse_in_the_agreed_order_and_change_nothing() {
    let (a, b) = (person("a"), person("b"));
    let g = agreement(two(&a, &b), &a, &b);
    let why = CancelReason::ByParty(MultilineText::parse("x").unwrap());
    let stranger = person("z");
    assert_eq!(plan_cancel(&g, &stranger, None, &why), Err(Error::NotFound));
    assert_eq!(
        plan_cancel(&g, &a, Some(&[id(1)]), &CancelReason::Cascade(id(1))),
        Err(Error::Invalid(vec![Problem::Field("reason")]))
    );
    assert_eq!(
        plan_cancel(&g, &a, Some(&[id(1)]), &why),
        Err(Error::Conflict(Clash::Linked {
            positions: vec![id(2)]
        }))
    );
    assert_eq!(
        plan_cancel(&g, &a, Some(&[]), &why),
        Err(Error::Invalid(vec![Problem::Field("positions")]))
    );
    let mut offered = g.clone();
    offered.state = AgreementState::Offered;
    assert_eq!(
        plan_fulfil(&offered, &b, &[id(1)], None),
        Err(Error::Conflict(Clash::WrongState))
    );
    assert_eq!(
        plan_object(&g, &b, Some(&[id(1)])),
        Err(Error::Conflict(Clash::WrongState))
    );
}

#[test]
fn apply_derives_the_state_again_and_keeps_the_revision() {
    let (a, b) = (person("a"), person("b"));
    let mut g = agreement(two(&a, &b), &a, &b);
    let why = CancelReason::ByParty(MultilineText::parse("x").unwrap());
    let changes = plan_cancel(&g, &a, None, &why).unwrap();
    apply(&mut g, &changes);
    assert_eq!(g.state, AgreementState::Cancelled);
    assert_eq!(g.revision, Revision(1));
    assert!(
        plan_cancel(&g, &a, None, &why).unwrap().is_empty(),
        "idempotent"
    );
}

#[test]
fn k4_and_k7_are_rules_of_the_draft() {
    let (a, b) = (person("a"), person("b"));
    let mut p = sale(&a, &b);
    p[0].state = PositionState::Fulfilled {
        by: b.clone(),
        evidence: None,
    };
    p[1].commitment.hold_until = Some(Utc::from_millis(1));
    let bad = match check_positions(&p) {
        Err(Error::Invalid(x)) => x,
        other => panic!("{other:?}"),
    };
    assert!(bad.contains(&Problem::Field("state")) && bad.contains(&Problem::Field("hold")));
    let mut open = sale(&a, &b);
    open[0].terms = Some(Terms::Open);
    open[0].commitment.satisfies = Some(iri("https://market.example/intents/i"));
    let min = |_: &Reference| Some(eur("40.00"));
    assert_eq!(
        check_open_minimum(&open, &min),
        vec![Problem::TermsMismatch(id(1))]
    );
    let min = |_: &Reference| Some(eur("30.00"));
    assert_eq!(check_open_minimum(&open, &min), Vec::<Problem>::new());
    let none = |_: &Reference| None;
    assert!(
        check_open_minimum(&open, &none).is_empty(),
        "no minimum, nothing to check"
    );
}
