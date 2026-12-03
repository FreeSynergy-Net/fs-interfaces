//! Sample data of the market contract: nine ready-made drafts (a bike, a repair request, a room, AI work, human
//! work, a ticket order, a free ticket, a deposit and the Helfa repair cafe of draft section 7).
//!
//! Pattern: Object Mother + Registry (`Scenario` objects behind one trait, found by `all` and `by_name`).
//!
//! Test data without a module: they pass `rules::check_draft` (the sample test says so) and are the input of the
//! fake (`crate::fake`). Files (each <= 300 lines): `build.rs` (builders), `scenario.rs` (trait), `registry.rs`,
//! one file per scenario.

pub mod ai_work;
pub mod bike;
pub(crate) mod build;
pub mod deposit;
pub mod free_ticket;
pub mod helfa;
pub mod human_work;
mod registry;
pub mod repair_request;
pub mod room;
mod scenario;
pub mod ticket_order;

pub use build::{iri, person};
pub use registry::{all, by_name};
pub use scenario::{Sample, Scenario};
