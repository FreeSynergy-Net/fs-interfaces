//! The outer shape of FEP-0837 (federated marketplace, DRAFT of silverpill, Valueflows over ActivityPub): which
//! of our proposals and agreements can be written in it, and the names of the standard.
//!
//! Pattern: Adapter (our types <-> the shape of the FEP; nothing of the FEP leaks into `proposals_v1`).
//! Abweichung: only the typed shape is here; the JSON text (serde) comes with the transport.
//!
//! Source of the findings below: raw text of FEP-0837, `https://codeberg.org/fediverse/fep/raw/branch/main/fep/0837/fep-0837.md`
//! (read 2026-12-02, repository head `b6e892da` of the FEP repo, sha256 of the file
//! `c69245f833b70ca41e6be2ecaabf3950afa6b97cc13f71f128c133317f48cf17`; status DRAFT, `dateReceived` 2023-08-17).
//!
//! Files: `vocab.rs` (names), `shape.rs` (the rule of the shape), `intent.rs` (proposal and intent in FEP form).

mod intent;
mod shape;
pub mod vocab;

pub use intent::*;
pub use shape::*;
