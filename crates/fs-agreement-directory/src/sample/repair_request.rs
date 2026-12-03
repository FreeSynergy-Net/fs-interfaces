//! Sample "Reparatur-Gesuch": a request (purpose `Request`) answered by a service against money.
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{commitment, draft, eur, person, pieces, position, satisfying};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, Role, Terms};

/// Ben asked for a repair of his bike; Clara answers with a service for 40 EUR.
pub struct RepairRequest;

impl Scenario for RepairRequest {
    fn name(&self) -> &'static str {
        "repair-request"
    }

    fn build(&self) -> Sample {
        let (clara, ben) = (person("clara"), person("ben"));
        let service = commitment(
            &clara,
            &ben,
            Action::DeliverService,
            "fs:Repair",
            pieces("1"),
        );
        let service = satisfying(service, "https://market.example/intents/repair-request");
        let price = commitment(&ben, &clara, Action::Transfer, "fs:Money", eur("40.00"));
        let positions = vec![
            position(1, Role::Primary, Some(Terms::Service), service, &[]),
            position(2, Role::Reciprocal, None, price, &[1]),
        ];
        Sample {
            name: self.name(),
            by: clara,
            draft: draft("repair-request", &ben, positions),
        }
    }
}
