//! Sample "HumanWork": a service of kind `fs:HumanWork`, paid by the hour.
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{commitment, draft, eur, person, position, satisfying, unit};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::Decimal;
use crate::agreements_v1::{Action, Measure, Role, Terms};

/// Felix works 3 hours for Ben; the price is 45 EUR.
pub struct HumanWork;

impl Scenario for HumanWork {
    fn name(&self) -> &'static str {
        "human-work"
    }

    fn build(&self) -> Sample {
        let (felix, ben) = (person("felix"), person("ben"));
        let hours = Measure::new(Decimal::parse("3").expect("hours"), unit("HUR"));
        let work = commitment(&felix, &ben, Action::DeliverService, "fs:HumanWork", hours);
        let work = satisfying(work, "https://market.example/intents/garden-help");
        let price = commitment(&ben, &felix, Action::Transfer, "fs:Money", eur("45.00"));
        let positions = vec![
            position(1, Role::Primary, Some(Terms::Service), work, &[]),
            position(2, Role::Reciprocal, None, price, &[1]),
        ];
        Sample {
            name: self.name(),
            by: felix,
            draft: draft("human-work", &ben, positions),
        }
    }
}
