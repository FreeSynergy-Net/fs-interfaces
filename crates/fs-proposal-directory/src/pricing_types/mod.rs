//! Types of price adjustments and payment terms (step M1b-3, DRAFT 0.1): the value objects `Adjustment` and
//! `PaymentTerms`, the trait `AdjustmentKind` and the catalog of kinds as DATA. NO calculation lives here
//! (no summing, no rounding): that is the calculator `totals` of the module `pricing` (cut "Preis-Anpassungen" 2.3).
//!
//! Pattern: Value object (`Adjustment`, `PaymentTerms`, valid on construction) + Registry (`AdjustmentKind`,
//! `Catalog`: every kind reports fixed properties; a new kind is a new data row, never a branch in a `match`).
//!
//! Files (each <= 300 lines): `codes.rs` (UNCL 5189 / 7161 reason codes), `kind.rs` (the trait and its property
//! enums), `catalog.rs` (`Catalog`, `KindEntry`), `catalog_data.rs` (the rows), `adjustment.rs`, `payment_terms.rs`.
//!
//! Rules:
//! - Amounts and units are ONLY `fs_types::Measure` / `UnitRef` / `Decimal` (see `proposals_v1::shared`): no own
//!   amount type, and a percentage is a `Decimal`, never `f64`.
//! - Checks that need a `Position` (unit of the base position, scope must be a reciprocal) come with `agreements_v1`
//!   (M1b-2) as `Problem::AdjustmentScope` / `AdjustmentUnit` / `AdjustmentKind`; here only what the value itself
//!   can say.
//! - Valueflows has no price vocabulary (cut 0.4); only its terms (`Measure`, `reciprocal`) are used.

mod adjustment;
mod catalog;
mod catalog_data;
mod codes;
mod kind;
mod payment_terms;

pub use adjustment::*;
pub use catalog::*;
pub use codes::*;
pub use kind::*;
pub use payment_terms::*;
