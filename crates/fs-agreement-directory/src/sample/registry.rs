//! The list of ALL sample scenarios.
//!
//! Pattern: Registry - a new scenario is a new file and one line in [`all`].

use super::scenario::{Sample, Scenario};
use super::{
    ai_work, bike, deposit, free_ticket, helfa, human_work, repair_request, room, ticket_order,
};

/// ALL scenarios, in a fixed order.
#[must_use]
pub fn all() -> Vec<Box<dyn Scenario>> {
    vec![
        Box::new(bike::Bike),
        Box::new(repair_request::RepairRequest),
        Box::new(room::Room),
        Box::new(ai_work::AiWork),
        Box::new(human_work::HumanWork),
        Box::new(ticket_order::TicketOrder),
        Box::new(free_ticket::FreeTicket),
        Box::new(deposit::Deposit),
        Box::new(helfa::Helfa),
    ]
}

/// The sample with this name.
#[must_use]
pub fn by_name(name: &str) -> Option<Sample> {
    all().iter().find(|s| s.name() == name).map(|s| s.build())
}
