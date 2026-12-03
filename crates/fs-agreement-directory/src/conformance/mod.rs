//! Conformance rules of `agreements` (the states, step M1c-2a), runnable against any provider (the fake, later the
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
//! file per group of rules: `rules_draft.rs` (R1, R2, R5, R6, K4, K7), `rules_state.rs` (R7, voluntary),
//! `rules_cancel.rs` (rights per role, R3, R3a, R4, idempotent cancel), `rules_fulfil.rs` (fulfil, objection).
//! Not here: locks (`reservation`), the outbox (M1c-2b).

#![allow(clippy::too_many_lines, clippy::many_single_char_names)]

mod cx;
mod fixture;
mod rules_cancel;
mod rules_draft;
mod rules_fulfil;
mod rules_state;
mod run;
mod scenes;

pub use cx::Report;
pub use fixture::ConformanceFixture;
pub use run::run_conformance;
