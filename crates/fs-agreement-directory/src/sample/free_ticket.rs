//! Sample "Freikarte": a ticket given away (`Terms::Gift`: no reciprocal at all), with the name at the gate.
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{commitment, draft, iri, person, pieces, position, satisfying};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, Role, Terms};

/// The organiser gives Ben a free ticket; the attendee is the profile "Tom".
pub struct FreeTicket;

impl Scenario for FreeTicket {
    fn name(&self) -> &'static str {
        "free-ticket"
    }

    fn build(&self) -> Sample {
        let (org, ben) = (person("orga"), person("ben"));
        let ticket = commitment(&org, &ben, Action::DeliverService, "fs:Ticket", pieces("1"));
        let ticket = satisfying(ticket, "https://market.example/intents/free-ticket");
        let mut p = position(1, Role::Primary, Some(Terms::Gift), ticket, &[]);
        p.attendee = Some(iri("https://market.example/profiles/tom"));
        Sample {
            name: self.name(),
            by: ben,
            draft: draft("free-ticket", &org, vec![p]),
        }
    }
}
