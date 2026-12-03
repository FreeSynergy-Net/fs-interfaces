//! The contract of FreeSynergy agreements (market contract, DRAFT 0.1), step M1b-2: the port `agreements_v1`.
//! Types and traits; the fake (`fake`) and the sample data (`sample`) are M1c-1, the conformance rules of the states (`conformance`) M1c-2a, the locks M1c-2b, storage M4.
//!
//! Pattern: Repository per module behind a trait (`AgreementDesk`) + Null object (a write method not overridden
//! answers `Unsupported`); the transport is a Remote Proxy per trait. Draft: `.scratch/sonnet/c4/ENTWURF-markt-vertrag.md` (F4h).
//!
//! Reuse (no copies): `PositionId`, `Key`, `Terms`, `Action`, the one `Error` and `Adjustment`/`PaymentTerms` come
//! from `fs-proposal-directory`; amounts and times only from `fs-types`.

// Allowed for the whole crate, with the reason: the type names are the contract (`AgreementDesk` in
// `agreements_v1`), and every method names its errors in its doc sentence (the causes are typed in the one error).
#![allow(clippy::module_name_repetitions, clippy::missing_errors_doc)]

pub mod agreements_v1;
pub mod conformance;
pub mod fake;
pub mod sample;
