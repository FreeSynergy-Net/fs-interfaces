//! Sample "Ticket-Bestellung": two tickets (each its own primary with its own reciprocal), an add-on to the first,
//! a fee as a charge and a member rebate as an allowance on both ticket prices.
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{commitment, draft, eur, iri, person, pieces, position, satisfying};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, BasicValue, Decimal, PositionId, Role, Terms, Text};
use fs_proposal_directory::pricing_types::{
    Adjustment, AdjustmentValue, Catalog, Direction, ReasonCode, Scope, uncl5189,
};

/// Ben orders for a concert: ticket 1 (25 EUR) for himself, ticket 3 (25 EUR) for a friend, a parking add-on 5 to
/// ticket 1 (5 EUR); the shop adds a 1.50 EUR fee and gives members 10 percent off both tickets.
pub struct TicketOrder;

fn adjustment(
    kind: &str,
    direction: Direction,
    scope: Scope,
    value: AdjustmentValue,
    reason: ReasonCode,
    text: Option<&str>,
) -> Adjustment {
    Adjustment::new(
        &Catalog::standard(),
        iri(kind),
        direction,
        scope,
        value,
        reason,
        text.map(|t| Text::parse(t).expect("sample text")),
        None,
        None,
    )
    .expect("sample adjustment")
}

impl Scenario for TicketOrder {
    fn name(&self) -> &'static str {
        "ticket-order"
    }

    fn build(&self) -> Sample {
        let (shop, ben) = (person("shop"), person("ben"));
        let offer_of = |what: &str, intent: &str| {
            let c = commitment(&shop, &ben, Action::DeliverService, what, pieces("1"));
            satisfying(c, intent)
        };
        let pay = |v: &str| commitment(&ben, &shop, Action::Transfer, "fs:Money", eur(v));
        let concert = "https://market.example/intents/concert";
        let parking = "https://market.example/intents/parking";
        let mut first = position(
            1,
            Role::Primary,
            Some(Terms::Sell),
            offer_of("fs:Ticket", concert),
            &[],
        );
        first.attendee = Some(iri("https://market.example/profiles/ben"));
        let mut second = position(
            3,
            Role::Primary,
            Some(Terms::Sell),
            offer_of("fs:Ticket", concert),
            &[],
        );
        second.attendee = Some(iri("https://market.example/profiles/friend"));
        let positions = vec![
            first,
            position(2, Role::Reciprocal, None, pay("25.00"), &[1]),
            second,
            position(4, Role::Reciprocal, None, pay("25.00"), &[3]),
            position(
                5,
                Role::Primary,
                Some(Terms::Sell),
                offer_of("fs:Parking", parking),
                &[1],
            ),
            position(6, Role::Reciprocal, None, pay("5.00"), &[5]),
        ];
        let mut d = draft("ticket-order", &shop, positions);
        let rate = || AdjustmentValue::Percent {
            rate: Decimal::parse("10").expect("rate"),
            base: None,
        };
        let line = |n: u16| Scope::Line(PositionId::new(n).expect("number"));
        let member = |n| {
            adjustment(
                "fs:adjustment/rebate",
                Direction::Allowance,
                line(n),
                rate(),
                ReasonCode::Uncl5189(uncl5189::DISCOUNT),
                None,
            )
        };
        d.adjustments = vec![
            member(2),
            member(4),
            adjustment(
                "fs:adjustment/surcharge",
                Direction::Charge,
                Scope::Agreement,
                AdjustmentValue::Fixed(eur("1.50")),
                ReasonCode::charge("ZZZ").expect("code"),
                Some("booking fee"),
            ),
        ];
        Sample {
            name: self.name(),
            by: ben,
            draft: d,
        }
    }
}
