//! `FakeDesk`: an in-memory provider of `AgreementDesk` for tests of the market, the checkin service and the
//! frontends (M1c-1). It keeps drafts, offers, accept, reject, withdraw, `get`, `mine` and `gate_view`.
//!
//! Pattern: Fake (test double) behind the Repository trait. Deviation from a full fake: `cancel`, `fulfil` and
//! `object` are NOT carried yet (Null object: `Unsupported`); they need the pure state functions of `rules`
//! (R7, R3, R3a, R4: review card K1, package M1c-2a) so that the fake and the module share ONE implementation.
//!
//! Files (each <= 300 lines): `state.rs` (the type, the shared state, the clock), `store.rs` (the stored records),
//! `ops_send.rs` (`prepare`, `offer`), `ops_decide.rs` (`accept`, `reject`, `withdraw`), `ops_read.rs` (`get`,
//! `mine`, `gate_view`), `desk_impl.rs` (the trait, only delegation).

mod desk_impl;
mod ops_decide;
mod ops_read;
mod ops_send;
mod state;
mod store;

pub use state::FakeDesk;
pub use store::Prepared;
