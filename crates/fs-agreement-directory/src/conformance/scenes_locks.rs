//! The position lists of the rules of the locks (`s` = sender and seller, `b` = decider and buyer).
//!
//! Pattern: Object Mother (plain functions that assemble positions with the builders of `sample`).

use super::scenes;
use crate::agreements_v1::{Action, PersonRef, Position, Role, Terms};
use crate::sample::build::{
    commitment, eur, pieces, position, satisfying, span, timed, with_resource,
};

const MONEY: &str = "fs:Money";

fn sell_held(n: u16, s: &PersonRef, b: &PersonRef, thing: &str) -> Position {
    let c = commitment(s, b, Action::Transfer, "fs:Ticket", pieces("1"));
    let c = with_resource(
        c,
        &format!("https://market.example/resources/zzconf-{thing}"),
    );
    position(n, Role::Primary, Some(Terms::Sell), c, &[])
}

fn pay(n: u16, s: &PersonRef, b: &PersonRef, for_: u16) -> Position {
    let c = commitment(b, s, Action::Transfer, MONEY, eur("10.00"));
    position(n, Role::Reciprocal, None, c, &[for_])
}

/// 1 a seat (service with a thing, ends 22:00, `s` holds), 2 its payment (protected once 1 is fulfilled), 3 a
/// ticket with a thing (`s` holds), 4 its payment.
pub(super) fn seat_and_ticket(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let seat = commitment(s, b, Action::DeliverService, "fs:Seat", pieces("1"));
    let seat = with_resource(seat, "https://market.example/resources/zzconf-seat");
    let seat = timed(
        seat,
        span("2026-12-14T18:00:00+01:00", "2026-12-14T22:00:00+01:00"),
    );
    vec![
        position(1, Role::Primary, Some(Terms::Service), seat, &[]),
        pay(2, s, b, 1),
        sell_held(3, s, b, "ticket"),
        pay(4, s, b, 3),
    ]
}

/// A swap: 1 `s` gives a thing (`s` holds), 2 `b` gives a thing back (`b` holds).
pub(super) fn swap(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let give = commitment(s, b, Action::Transfer, "fs:Tool", pieces("1"));
    let give = with_resource(give, "https://market.example/resources/zzconf-saw");
    let back = commitment(b, s, Action::Transfer, "fs:Tool", pieces("1"));
    let back = with_resource(back, "https://market.example/resources/zzconf-plane");
    vec![
        position(1, Role::Primary, Some(Terms::Swap), give, &[]),
        position(2, Role::Reciprocal, None, back, &[1]),
    ]
}

/// A ticket (1), paid with a voucher (2): the voucher record belongs to `s` (the issuer, he holds the lock), but
/// `b` is the provider of the payment.
pub(super) fn voucher(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let pay = commitment(b, s, Action::Transfer, "fs:Voucher", pieces("1"));
    let pay = with_resource(pay, "https://market.example/resources/zzconf-voucher");
    vec![
        scenes::two_tickets(s, b).remove(0),
        position(2, Role::Reciprocal, None, pay, &[1]),
    ]
}

/// `pairs` (1+2, 3+4, a tip 5) with the tickets 1 and 3 booked at the intent.
pub(super) fn booked_pairs(s: &PersonRef, b: &PersonRef, intent: &str) -> Vec<Position> {
    let mut ps = scenes::pairs(s, b);
    for p in ps.iter_mut().filter(|p| p.role == Role::Primary) {
        p.commitment = satisfying(p.commitment.clone(), intent);
    }
    ps
}

/// `two_tickets` (1, 2 and ONE payment 3 for both, a tip 4) with the tickets 1 and 2 booked at the intent.
pub(super) fn booked_tickets(s: &PersonRef, b: &PersonRef, intent: &str) -> Vec<Position> {
    let mut ps = scenes::two_tickets(s, b);
    for p in ps.iter_mut().filter(|p| p.role == Role::Primary) {
        p.commitment = satisfying(p.commitment.clone(), intent);
    }
    ps
}
