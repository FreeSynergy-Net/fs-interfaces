//! The stand-in for the lock module and the pure rules of the end of a lock, hold-lost and cleaning.
//!
//! Pattern: none (tests). Red when the stand-in breaks a rule of R0 or a pure function changes its answer.
mod common;

use common::*;
use fs_agreement_directory::agreements_v1::*;
use fs_agreement_directory::fake::{FakeReservations, LockState};

fn key(n: u16) -> Key {
    Key {
        offer: iri("https://market.example/offers/o1"),
        position: PositionId::new(n).unwrap(),
    }
}

#[test]
fn hold_is_idempotent_and_other_values_clash() {
    let r = FakeReservations::new();
    let thing = iri("https://market.example/resources/x");
    let t = Utc::from_millis(5_000);
    assert!(r.hold(&key(1), &thing, t).is_ok());
    assert!(r.hold(&key(1), &thing, t).is_ok());
    assert!(matches!(
        r.hold(&key(1), &thing, Utc::from_millis(6_000)),
        Err(Error::Conflict(Clash::HoldMismatch))
    ));
}

#[test]
fn confirm_refuses_an_expired_lock_itself() {
    let r = FakeReservations::new();
    r.hold(
        &key(1),
        &iri("https://market.example/resources/x"),
        Utc::from_millis(5_000),
    )
    .unwrap();
    assert!(matches!(
        r.confirm(&key(1), Utc::from_millis(5_000)),
        Err(Error::Conflict(Clash::HoldExpired))
    ));
    assert_eq!(r.state(&key(1)), Some(LockState::Held));
    assert!(r.confirm(&key(1), Utc::from_millis(4_999)).is_ok());
    assert_eq!(r.state(&key(1)), Some(LockState::Confirmed));
}

#[test]
fn release_never_held_is_success_and_the_first_reason_stays() {
    let r = FakeReservations::new();
    assert!(r.release(&key(9), ReleaseReason::Fulfilled).is_ok());
    assert_eq!(r.state(&key(9)), None);
    r.hold(
        &key(1),
        &iri("https://market.example/resources/x"),
        Utc::from_millis(5_000),
    )
    .unwrap();
    r.release(&key(1), ReleaseReason::Cancelled).unwrap();
    r.release(&key(1), ReleaseReason::Fulfilled).unwrap();
    assert_eq!(
        r.state(&key(1)),
        Some(LockState::Released(ReleaseReason::Cancelled))
    );
}

fn held_ticket(cancelled: Option<CancelReason>) -> Agreement {
    let (s, b) = (person("s"), person("b"));
    let mut c = commitment(&s, &b, Action::Transfer, pieces("1"));
    c.resource = Some(iri("https://market.example/resources/x"));
    c.hold = Some(iri("https://market.example/holds/1"));
    let mut p = position(1, Role::Primary, Some(Terms::Sell), c, &[]);
    if let Some(why) = cancelled {
        p.state = PositionState::Cancelled(why);
    }
    Agreement {
        id: None,
        offer: iri("https://market.example/offers/o1"),
        revision: Revision(1),
        by: s,
        decider: b,
        positions: vec![p],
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

fn ctx(cause: CancelCause, confirmed: bool) -> LockContext {
    LockContext {
        cause,
        confirmed,
        now: Utc::from_millis(1),
    }
}

#[test]
fn the_holder_rule_is_one_function() {
    let one = PositionId::new(1).unwrap();
    let by = Some(CancelReason::ByParty(MultilineText::parse("x").unwrap()));
    let a = held_ticket(by.clone());
    assert_eq!(
        release_decision(&a, one, &ctx(CancelCause::Own, false)),
        Decision::Release(ReleaseReason::PositionCancelled)
    );
    assert_eq!(
        release_decision(&a, one, &ctx(CancelCause::Foreign, false)),
        Decision::AwaitConfirmation
    );
    assert_eq!(
        release_decision(&a, one, &ctx(CancelCause::Foreign, true)),
        Decision::Release(ReleaseReason::HolderConfirmed)
    );
    let lost = held_ticket(Some(CancelReason::HoldLost));
    assert_eq!(
        release_decision(&lost, one, &ctx(CancelCause::Own, false)),
        Decision::AwaitConfirmation
    );
    let active = held_ticket(None);
    assert_eq!(
        release_decision(&active, one, &ctx(CancelCause::Own, true)),
        Decision::Keep
    );
}

#[test]
fn hold_lost_needs_a_deadline_an_undelivered_accept_and_something_to_cancel() {
    let mut a = held_ticket(None);
    a.positions[0].commitment.hold_until = Some(Utc::from_millis(1_000));
    let past = Utc::from_millis(2_000);
    assert!(plan_hold_lost(&a, Utc::from_millis(999), false).is_none());
    assert!(plan_hold_lost(&a, past, true).is_none());
    let plan = plan_hold_lost(&a, past, false).unwrap();
    assert!(plan.drop_undelivered && plan.changes.len() == 1);
    a.positions[0].commitment.hold_until = None;
    assert!(plan_hold_lost(&a, past, false).is_none());
}

#[test]
fn the_hold_window_counts_the_senders_locks_only() {
    let mut a = held_ticket(None);
    a.positions[0].commitment.hold_until = Some(Utc::from_millis(600_000));
    assert!(matches!(
        check_hold_window(&a, Utc::from_millis(0)),
        Err(Error::Conflict(Clash::HoldExpired))
    ));
    a.positions[0].commitment.hold_until = Some(Utc::from_millis(600_001));
    assert!(check_hold_window(&a, Utc::from_millis(0)).is_ok());
}

#[test]
fn stale_bookings_keep_live_keys() {
    let a = held_ticket(None);
    let k = key(1);
    let old = Utc::from_millis(0);
    let now = Utc::from_millis(16 * 60 * 1000);
    assert_eq!(
        stale_bookings(&[(k.clone(), old)], std::slice::from_ref(&a), now),
        Vec::<Key>::new()
    );
    assert_eq!(
        stale_bookings(&[(k.clone(), old)], &[], now),
        vec![k.clone()]
    );
    assert_eq!(
        stale_bookings(&[(k, old)], &[], Utc::from_millis(14 * 60 * 1000)),
        Vec::<Key>::new()
    );
}
