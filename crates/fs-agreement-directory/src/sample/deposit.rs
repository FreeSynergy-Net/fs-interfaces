//! Sample "Kaution": a tool rented against a money deposit (`Security`) and the returns of the tool and the money.
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{commitment, draft, eur, person, pieces, position, satisfying, with_resource};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, Role, Terms};

/// Gita lends a drill to Ben for 5 EUR and 50 EUR deposit.
/// 1 rent of the drill (custody), 2 the 5 EUR, 3 the deposit (Security for 1), 4 the drill comes back (Return of 1),
/// 5 the 50 EUR come back (Return of 3).
pub struct Deposit;

const DRILL: &str = "https://market.example/resources/drill-1";

impl Scenario for Deposit {
    fn name(&self) -> &'static str {
        "deposit"
    }

    fn build(&self) -> Sample {
        let (gita, ben) = (person("gita"), person("ben"));
        let lend = commitment(&gita, &ben, Action::TransferCustody, "fs:Tool", pieces("1"));
        let lend = satisfying(
            with_resource(lend, DRILL),
            "https://market.example/intents/drill",
        );
        let rent = commitment(&ben, &gita, Action::Transfer, "fs:Money", eur("5.00"));
        let security = commitment(&ben, &gita, Action::Transfer, "fs:Money", eur("50.00"));
        let back = commitment(&ben, &gita, Action::TransferCustody, "fs:Tool", pieces("1"));
        let money_back = commitment(&gita, &ben, Action::Transfer, "fs:Money", eur("50.00"));
        let positions = vec![
            position(1, Role::Primary, Some(Terms::Rent), lend, &[]),
            position(2, Role::Reciprocal, None, rent, &[1]),
            position(3, Role::Security, None, security, &[1]),
            position(4, Role::Return, None, with_resource(back, DRILL), &[1]),
            position(5, Role::Return, None, money_back, &[3]),
        ];
        Sample {
            name: self.name(),
            by: ben,
            draft: draft("deposit", &gita, positions),
        }
    }
}
