//! Conformance rules of `agreements` (the states M1c-2a, the locks M1c-2b), runnable against any provider (the fake, later the
//! module `agreement`).
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the `AgreementDesk` under test).
//!
//! `run_conformance` takes a [`ConformanceFixture`]: the provider as seen by each person, plus the few things the
//! trait cannot do (tell the home the `minimum` of an intent). It seeds its own data through the trait (offers
//! `.../offers/zzconf-...`), so it works on an empty or a filled provider. A thing a fixture cannot offer makes the
//! rules that need it SKIPPED, never passed.
//!
//! Files (each <= 300 lines): `fixture.rs`, `cx.rs` (report, helpers), `scenes.rs` (the position lists), then one
//! file per group of rules: `rules_draft.rs` (R1, R2, R5, R6 for Sell and Gift, K4, K7), `rules_terms.rs` (R6 for every kind), `rules_state.rs` (R7, voluntary),
//! `rules_cancel.rs` (rights per role, R3, R3a, R4, idempotent cancel), `rules_fulfil.rs` (fulfil, objection).
//! M1c-2b: `holder.rs` (the holder side of W1a-W1g, with the stand-in `FakeReservations`), `scenes_locks.rs`, `rules_keys.rs`
//! (keys, all or nothing, window), `rules_outbox.rs` (order, `Discarded`, calls at the same time, cancel against
//! fulfil), `rules_holdlost.rs`, `rules_issuer.rs` (issuer lock, `HoldLost` of the undelivered, the caller, the outbox for both), `rules_holder.rs` (holder rule, voucher, K-F3-2), `rules_r5.rs` (R5 cases 2-4), `rules_cleanup.rs` (2.4).
//! The hooks beyond `desk` are optional in the fixture: a rule that needs one is SKIPPED, never passed.

#![allow(clippy::too_many_lines, clippy::many_single_char_names)]

mod cx;
mod fixture;
mod holder;
mod rules_actor;
mod rules_cancel;
mod rules_cleanup;
mod rules_draft;
mod rules_fulfil;
mod rules_holder;
mod rules_holdlost;
mod rules_issuer;
mod rules_keys;
mod rules_outbox;
mod rules_r5;
mod rules_state;
mod rules_terms;
mod run;
mod scenes;
mod scenes_locks;

pub use cx::Report;
pub use fixture::ConformanceFixture;
pub use run::run_conformance;
