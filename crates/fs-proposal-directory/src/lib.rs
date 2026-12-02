//! The contract of FreeSynergy proposals and agreements (market contract, DRAFT 0.1). Step M1b-1: the port
//! `proposals_v1` and the frame of the FEP-0837 shape; `agreements_v1`, the fake and the conformance rules follow
//! (M1b-2, M1c).
//!
//! Pattern: Repository per module behind a trait (the contract is the folder [`proposals_v1`]); the transport
//! (socket, later network) is a Remote Proxy per trait. Draft: `.scratch/sonnet/c4/ENTWURF-markt-vertrag.md` (F4h).
//!
//! * [`proposals_v1`]: types and traits of proposals (`ProposalSource`, `IntentQuantity`), the shared error type.
//! * [`pricing_types`]: `Adjustment`, `PaymentTerms`, the catalog of kinds as data (M1b-3), no calculation.
//! * [`fep`]: the outer shape of FEP-0837 (federated marketplace) and the rule which shapes can leave the house.

// Allowed for the whole crate, with the reason: the type names are the contract (`ProposalSource` in `proposals_v1`),
// and every method names its errors in its doc sentence (the causes are typed in `errors.rs`).
#![allow(clippy::module_name_repetitions, clippy::missing_errors_doc)]

pub mod fep;
pub mod pricing_types;
pub mod proposals_v1;
