//! Sample "Helfa": the repair cafe of draft section 7, without any money. Rita asks for a seat for herself, a seat
//! for Tom (a profile, no account), a soldering station on loan and brings a salad voluntarily.
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{
    commitment, draft, group, iri, person, pieces, position, satisfying, span, timed, with_resource,
};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, Role, Terms};

/// Rita (sender) and the group G (decider; its manager acts): 1 and 2 seats (Gift), 3 the station (Lend), 4 its
/// return, 5 the salad (Voluntary for 1).
pub struct Helfa;

const STATION: &str = "https://market.example/resources/loet-1";

impl Scenario for Helfa {
    fn name(&self) -> &'static str {
        "helfa"
    }

    fn build(&self) -> Sample {
        let (rita, g) = (person("rita"), group("repair-cafe"));
        let day = "https://market.example/intents";
        let seat = || {
            let c = commitment(&g, &rita, Action::DeliverService, "fs:Platz", pieces("1"));
            satisfying(c, &format!("{day}/seat"))
        };
        let mut tom = position(2, Role::Primary, Some(Terms::Gift), seat(), &[]);
        tom.attendee = Some(iri("https://market.example/profiles/tom"));
        let lend = commitment(&g, &rita, Action::TransferCustody, "fs:Tool", pieces("1"));
        let lend = timed(
            with_resource(satisfying(lend, &format!("{day}/station")), STATION),
            span("2026-12-14T14:00:00+01:00", "2026-12-14T17:00:00+01:00"),
        );
        let back = commitment(&rita, &g, Action::TransferCustody, "fs:Tool", pieces("1"));
        let salad = commitment(&rita, &g, Action::Transfer, "fs:Portion", pieces("1"));
        let positions = vec![
            position(1, Role::Primary, Some(Terms::Gift), seat(), &[]),
            tom,
            position(3, Role::Primary, Some(Terms::Lend), lend, &[]),
            position(4, Role::Return, None, with_resource(back, STATION), &[3]),
            position(
                5,
                Role::Voluntary,
                None,
                satisfying(salad, &format!("{day}/buffet")),
                &[1],
            ),
        ];
        Sample {
            name: self.name(),
            by: rita,
            draft: draft("helfa", &g, positions),
        }
    }
}
