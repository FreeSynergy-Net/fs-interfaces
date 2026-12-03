//! R6 for EVERY kind of primary (`Terms`): what may hang on it. One valid draft and, where the kind can be wrong, one
//! that does not fit (`TermsMismatch`).
//!
//! Pattern: Template method over a table of cases (a new kind is a new row, no new code path).

use super::cx::{Cx, pid};
use super::scenes;
use crate::agreements_v1::{Action, BasicValue, Error, PersonRef, Position, Problem, Role, Terms};
use crate::sample::build::{commitment, eur, iri, person, pieces, position, with_resource};

/// One kind: a valid draft and (maybe) one that does not fit.
struct Case {
    kind: &'static str,
    good: fn(&PersonRef, &PersonRef) -> Vec<Position>,
    bad: Option<fn(&PersonRef, &PersonRef) -> Vec<Position>>,
}

const CASES: [Case; 6] = [
    Case {
        kind: "Gift",
        good: gift,
        bad: Some(gift_paid),
    },
    Case {
        kind: "Lend",
        good: lend,
        bad: Some(lend_no_return),
    },
    Case {
        kind: "Rent",
        good: scenes::deposit,
        bad: Some(rent_no_return),
    },
    Case {
        kind: "Swap",
        good: swap,
        bad: Some(swap_for_money),
    },
    Case {
        kind: "Service",
        good: scenes::service,
        bad: Some(service_of_a_transfer),
    },
    // Open takes anything (its price check is K7).
    Case {
        kind: "Open",
        good: open,
        bad: None,
    },
];

pub(super) async fn rules(cx: &mut Cx<'_>) {
    let (s, b) = (person("zzconf-s"), person("zzconf-b"));
    for case in &CASES {
        let r = prepare(cx, &s, &b, (case.good)(&s, &b)).await;
        cx.ensure(r.is_ok(), &format!("R6: a valid {} is accepted", case.kind));
        if let Some(bad) = case.bad {
            let r = prepare(cx, &s, &b, bad(&s, &b)).await;
            let want = Problem::TermsMismatch(pid(1));
            cx.ensure(
                matches!(r, Err(Error::Invalid(p)) if p.contains(&want)),
                &format!(
                    "R6: a {} that does not fit is Invalid(TermsMismatch)",
                    case.kind
                ),
            );
        }
    }
}

async fn prepare(
    cx: &mut Cx<'_>,
    s: &PersonRef,
    b: &PersonRef,
    ps: Vec<Position>,
) -> Result<(), Error> {
    let d = cx.draft("terms", b, ps);
    let token = d.offer.canonical();
    cx.desk(s)
        .prepare(&iri("https://market.example/"), d, &token)
        .await
        .map(|_| ())
}

fn ticket(s: &PersonRef, b: &PersonRef, terms: Terms) -> Position {
    let c = commitment(s, b, Action::Transfer, "fs:Ticket", pieces("1"));
    position(1, Role::Primary, Some(terms), c, &[])
}

fn pay(s: &PersonRef, b: &PersonRef, n: u16) -> Position {
    let c = commitment(b, s, Action::Transfer, "fs:Money", eur("5.00"));
    position(n, Role::Reciprocal, None, c, &[1])
}

fn gift(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![ticket(s, b, Terms::Gift)]
}

fn gift_paid(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![ticket(s, b, Terms::Gift), pay(s, b, 2)]
}

fn drill(s: &PersonRef, b: &PersonRef, terms: Terms) -> Position {
    let c = commitment(s, b, Action::TransferCustody, "fs:Tool", pieces("1"));
    let c = with_resource(c, "https://market.example/resources/zzconf-drill");
    position(1, Role::Primary, Some(terms), c, &[])
}

fn back(s: &PersonRef, b: &PersonRef) -> Position {
    let c = commitment(b, s, Action::TransferCustody, "fs:Tool", pieces("1"));
    let c = with_resource(c, "https://market.example/resources/zzconf-drill");
    position(2, Role::Return, None, c, &[1])
}

fn lend(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![drill(s, b, Terms::Lend), back(s, b)]
}

fn lend_no_return(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![drill(s, b, Terms::Lend)]
}

/// The deposit scene without the return of the drill (4); the return of the deposit (5) stays.
fn rent_no_return(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let mut p = scenes::deposit(s, b);
    p.retain(|x| x.id != pid(4));
    p
}

fn swap(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    let book = commitment(b, s, Action::Transfer, "fs:Book", pieces("1"));
    vec![
        ticket(s, b, Terms::Swap),
        position(2, Role::Reciprocal, None, book, &[1]),
    ]
}

fn swap_for_money(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![ticket(s, b, Terms::Swap), pay(s, b, 2)]
}

fn service_of_a_transfer(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    vec![ticket(s, b, Terms::Service), pay(s, b, 2)]
}

fn open(s: &PersonRef, b: &PersonRef) -> Vec<Position> {
    scenes::open(s, b, "5.00")
}
