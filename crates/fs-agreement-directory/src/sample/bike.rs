//! Sample "Fahrrad": a used bike sold for money (`Terms::Sell` with a thing and one reciprocal).
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{commitment, draft, eur, person, pieces, position, satisfying, with_resource};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, Role, Terms};

/// Anna sells a bike to Ben for 150 EUR.
pub struct Bike;

impl Scenario for Bike {
    fn name(&self) -> &'static str {
        "bike"
    }

    fn build(&self) -> Sample {
        let (anna, ben) = (person("anna"), person("ben"));
        let thing = commitment(&anna, &ben, Action::Transfer, "fs:Bike", pieces("1"));
        let thing = with_resource(thing, "https://market.example/resources/bike-1");
        let thing = satisfying(thing, "https://market.example/intents/bike");
        let price = commitment(&ben, &anna, Action::Transfer, "fs:Money", eur("150.00"));
        let positions = vec![
            position(1, Role::Primary, Some(Terms::Sell), thing, &[]),
            position(2, Role::Reciprocal, None, price, &[1]),
        ];
        Sample {
            name: self.name(),
            by: ben.clone(),
            draft: draft("bike", &anna, positions),
        }
    }
}
