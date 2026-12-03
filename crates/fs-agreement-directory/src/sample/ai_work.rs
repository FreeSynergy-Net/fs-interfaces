//! Sample "AiWork": a service of kind `fs:AiWork`; the giving side is the human with the provider contract.
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{commitment, draft, eur, person, pieces, position, satisfying};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, Role, Terms};

/// Ella (human, holds the provider contract) delivers one AI-made translation to Ben for 12 EUR.
pub struct AiWork;

impl Scenario for AiWork {
    fn name(&self) -> &'static str {
        "ai-work"
    }

    fn build(&self) -> Sample {
        let (ella, ben) = (person("ella"), person("ben"));
        let work = commitment(
            &ella,
            &ben,
            Action::DeliverService,
            "fs:AiWork",
            pieces("1"),
        );
        let work = satisfying(work, "https://market.example/intents/ai-translation");
        let price = commitment(&ben, &ella, Action::Transfer, "fs:Money", eur("12.00"));
        let positions = vec![
            position(1, Role::Primary, Some(Terms::Service), work, &[]),
            position(2, Role::Reciprocal, None, price, &[1]),
        ];
        Sample {
            name: self.name(),
            by: ben,
            draft: draft("ai-work", &ella, positions),
        }
    }
}
