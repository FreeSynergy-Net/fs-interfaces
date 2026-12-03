//! Sample "Raum": a room rented for an evening (`Rent` + `Use`, a thing with an end, no return).
//!
//! Pattern: Object Mother (one scenario object behind `Scenario`).

use super::build::{
    commitment, draft, eur, person, pieces, position, satisfying, span, timed, with_resource,
};
use super::scenario::{Sample, Scenario};
use crate::agreements_v1::{Action, Role, Terms};

/// Dora rents the club room to Ben for one evening for 60 EUR.
pub struct Room;

impl Scenario for Room {
    fn name(&self) -> &'static str {
        "room"
    }

    fn build(&self) -> Sample {
        let (dora, ben) = (person("dora"), person("ben"));
        let room = commitment(&dora, &ben, Action::Use, "fs:Room", pieces("1"));
        let room = with_resource(room, "https://market.example/resources/club-room");
        let room = timed(
            room,
            span("2026-12-14T18:00:00+01:00", "2026-12-14T22:00:00+01:00"),
        );
        let room = satisfying(room, "https://market.example/intents/club-room");
        let price = commitment(&ben, &dora, Action::Transfer, "fs:Money", eur("60.00"));
        let positions = vec![
            position(1, Role::Primary, Some(Terms::Rent), room, &[]),
            position(2, Role::Reciprocal, None, price, &[1]),
        ];
        Sample {
            name: self.name(),
            by: ben,
            draft: draft("room", &dora, positions),
        }
    }
}
