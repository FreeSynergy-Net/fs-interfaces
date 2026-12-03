//! Topic `agreements`, version 1 (DRAFT 0.1): what two parties have bindingly agreed, in which positions, with
//! which adjustments and payment terms, and the state of every position. Owner: the module `agreement`.
//!
//! Pattern: Repository + Null object (`AgreementDesk`), Value object (`Position`, `Commitment`, `Objection`),
//! State (`PositionState`, `AgreementState`, `OutboxState`), Specification (the pure checks in `rules`).
//!
//! Files (each <= 300 lines): `position.rs` (Role, Position, states), `agreement.rs` (Agreement, Objection,
//! outbox state), `draft.rs` (what a caller hands over), `release.rs` (`ReleaseReason`), `outbox.rs` (`OutboxEntry`, `OutboxView`), `terms_check.rs`
//! (`TermsCheck`: R6), `rules.rs` (R1, R2, R5 structure, third party), `rules_prices.rs` (adjustments, payment terms), `check_draft` in `rules.rs`, `desk.rs` (the trait), `state_rules/`.
//!
//! Rules of the contract:
//! - v1 is two-sided: every provider and receiver of a position is `by` or `decider` (`Unsupported(ThirdParty)`).
//! - The state of a position is NOT part of the revision; a partial cancellation changes no revision and no key.
//! - `Cancelled`/`Fulfilled` of the agreement are derived from the positions (R7), not a transition.
//! - Objections (per position) change no state; they are stored as AS2 `Flag` and returned by `get`.
//! - Who acts is a property of the provider, never a parameter.
//! - The pure state functions (`state_rules/`: `derive_state` R7, `is_protected` R3a, `cascade` R3, `linked` R4,
//!   `min_unconfirmed_hold_until`, the plans `plan_cancel`/`plan_fulfil`/`plan_object`, rights as objects) are the ONE
//!   implementation of the fake and of the module.
//! - Not here: `Terms::check` as an inherent method (the type belongs to another crate: it is the extension
//!   trait `TermsCheck`), locks (`IntentQuantity` is in `proposals_v1`).

mod agreement;
mod desk;
mod draft;
mod outbox;
mod position;
mod position_rules;
mod release;
mod rules;
mod rules_prices;
mod state_rules;
mod terms_check;

pub use agreement::*;
pub use desk::*;
pub use draft::*;
pub use outbox::*;
pub use position::*;
pub use position_rules::{Rule, all as all_rules};
pub use release::*;
pub use rules::*;
pub use rules_prices::*;
pub use state_rules::*;
pub use terms_check::*;

pub use fs_proposal_directory::proposals_v1::shared::*;
pub use fs_proposal_directory::proposals_v1::{
    Action, Clash, Denied, Error, Key, PositionId, Problem, Result, Terms, Unreachable,
    UnsupportedReason,
};
