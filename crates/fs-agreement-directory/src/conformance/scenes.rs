//! The position lists the rules work on (`s` = sender and seller, `b` = decider and buyer).
//!
//! Pattern: Object Mother (plain functions that assemble positions with the builders of `sample`).

use crate::agreements_v1::{Action, PersonRef, Position, Role, Terms};
use crate::sample::build::{commitment, eur, iri, pieces, position, span, timed, with_resource};

const MONEY: &str = "fs:Money";
const TICKET: &str = "fs:Ticket";

fn sell(n: u16, s: &PersonRef, b: &PersonRef) -> Position {
    let c = commitment(s, b, Action::Transfer, TICKET, pieces("1"));
    position(n, Role::Primary, Some(Terms::Sell), c, &[])
}

fn pay(n: u16, s: &PersonRef, b: &PersonRef, amount: &str, for_: &[u16]) -> Position {
    let c = commitment(b, s, Action::Transfer, MONEY, eur(amount));
    position(n, Role::Reciprocal, None, c, for_)
}

fn tip(n: u16, s: &PersonRef, b: &PersonRef) -> Position {
    let c = commitment(b, s, Action::Transfer, MONEY, eur("2.00"));
    position(n, Role::Voluntary, None, c, &[])
}

/// 1 and 2 two tickets, 3 ONE payment for both (linked), 4 a tip (voluntary, hangs on nothing).
pub(super) fn two_tickets(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![
        sell(1, s, b),
        sell(2, s, b),
        pay(3, s, b, "20.00", &[1, 2]),
        tip(4, s, b),
    ]
}

/// 1 ticket, 2 its payment, 3 ticket, 4 its payment, 5 a tip.
pub(super) fn pairs(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![
        sell(1, s, b),
        pay(2, s, b, "10.00", &[1]),
        sell(3, s, b),
        pay(4, s, b, "10.00", &[3]),
        tip(5, s, b),
    ]
}

/// 1 a service without a thing (admission), 2 its payment, 3 a tip.
pub(super) fn service(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let c = commitment(s, b, Action::DeliverService, "fs:Admission", pieces("1"));
    vec![
        position(1, Role::Primary, Some(Terms::Service), c, &[]),
        pay(2, s, b, "8.00", &[1]),
        tip(3, s, b),
    ]
}

/// 1 a service WITH a thing (a seat; `s` holds the lock), with or without `time.end`; 2 its payment.
pub(super) fn held_service(s: &PersonRef, b: &PersonRef, with_end: bool) -> Vec<Position> {
    let c = commitment(s, b, Action::DeliverService, "fs:Seat", pieces("1"));
    let mut c = with_resource(c, "https://market.example/resources/zzconf-seat");
    if with_end {
        c = timed(
            c,
            span("2026-12-14T18:00:00+01:00", "2026-12-14T22:00:00+01:00"),
        );
    }
    vec![
        position(1, Role::Primary, Some(Terms::Service), c, &[]),
        pay(2, s, b, "8.00", &[1]),
    ]
}

/// A custody with a deposit: 1 the drill goes to `b` (provider `s`), 2 the rent, 3 the deposit (security for 1),
/// 4 the drill comes back (return of 1), 5 the deposit comes back (return of 3).
pub(super) fn deposit(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let lend = commitment(s, b, Action::TransferCustody, "fs:Tool", pieces("1"));
    let lend = with_resource(lend, "https://market.example/resources/zzconf-drill");
    let back = commitment(b, s, Action::TransferCustody, "fs:Tool", pieces("1"));
    let back = with_resource(back, "https://market.example/resources/zzconf-drill");
    let security = commitment(b, s, Action::Transfer, MONEY, eur("50.00"));
    let money_back = commitment(s, b, Action::Transfer, MONEY, eur("50.00"));
    vec![
        position(1, Role::Primary, Some(Terms::Rent), lend, &[]),
        pay(2, s, b, "5.00", &[1]),
        position(3, Role::Security, None, security, &[1]),
        position(4, Role::Return, None, back, &[1]),
        position(5, Role::Return, None, money_back, &[3]),
    ]
}

/// An open primary (pay what you can) with one reciprocal of `amount`; the intent is `zzconf-open`.
pub(super) fn open(s: &PersonRef, b: &PersonRef, amount: &str) -> Vec<Position> {
    let mut c = commitment(s, b, Action::Transfer, "fs:Course", pieces("1"));
    c.satisfies = Some(iri("https://market.example/intents/zzconf-open"));
    vec![
        position(1, Role::Primary, Some(Terms::Open), c, &[]),
        pay(2, s, b, amount, &[1]),
    ]
}
