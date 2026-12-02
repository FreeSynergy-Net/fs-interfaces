//! Shared basic types: reuse of `fs-types`, no own copies.
//!
//! Pattern: Value object (basic types from fs-types; entry only through `parse` and constructors).

pub use fs_types::{
    BasicValue, Capabilities, Decimal, Measure, MultilineText, ObjectId, Page, PageCursor,
    PersonArt, PersonRef, Reference, Revision, Text, TimeSpan, TimeSpec, TypeProblem, UnitRef, Utc,
};
