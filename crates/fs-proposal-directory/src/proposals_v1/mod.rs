//! Topic `proposals`, version 1 (DRAFT 0.1): offers and requests of the market after Valueflows `Proposal` and
//! `Intent`. Owner: the module `proposal` (source of truth for proposals; quantities are booked only here).
//!
//! Pattern: Repository + Null object (`ProposalSource`: a write method that is not overridden answers
//! `Unsupported`), Capability object (`IntentQuantity`: only the agreement service of the same home gets it),
//! Value object (the types), State (`ProposalState`).
//!
//! Files (each <= 300 lines): `shared.rs` (basic types from `fs-types`), `ids.rs` (`PositionId`, `Key`),
//! `terms.rs` (`Terms`, `Purpose`, `Action`), `intent.rs` (`Intent`, `Tier`), `proposal.rs` (`Proposal` and its
//! parts), `draft.rs` (`ProposalDraft`, `ProposalPatch`, `ProposalQuery`), `errors.rs` (one error type for
//! proposals AND agreements), `api_source.rs`, `api_quantity.rs`.
//!
//! Rules of the contract:
//! - Inside it is `ActivityStreams` 2 (`Proposal` = AS2 object with Valueflows terms); the outer shape of FEP-0837
//!   is in `crate::fep`.
//! - Every write on an existing proposal is compare-and-set against `Revision` (`Clash::StaleRevision`).
//! - Who acts is a property of the provider (the asking person), never a parameter.
//! - Quantities are `fs_types::Measure` (number + unit; money is a unit of ISO 4217): no second amount type.
//! - A key of a lock is `Key { offer, position }`; it lives here because `IntentQuantity` takes it; the
//!   agreements (`agreements_v1`, M1b-2) use the same type.
//! - Not in this file set: `Terms::check` (needs `Position`, comes with `agreements_v1`), `Adjustment` and
//!   `PaymentTerms` (M1b-3, need `Measure` from fs-types T1b).

mod api_quantity;
mod api_source;
mod draft;
mod errors;
mod ids;
mod intent;
mod proposal;
pub mod shared;
mod terms;

pub use api_quantity::*;
pub use api_source::*;
pub use draft::*;
pub use errors::*;
pub use ids::*;
pub use intent::*;
pub use proposal::*;
pub use shared::*;
pub use terms::*;
