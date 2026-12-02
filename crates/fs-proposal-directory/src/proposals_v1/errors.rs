//! Typed errors of the contract `proposals` AND `agreements` (one type, one place; the cases of the
//! agreements are in from the start because the draft fixes them). Every cause is a variant with typed fields,
//! never a text; `Display` is for developers only (English); the person sees translations through the codes.
//!
//! Pattern: Error enum (typed cause + fields), `Display` for display only.

use super::ids::PositionId;
use std::fmt;

/// Why something is not reachable right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Unreachable {
    Store,
    Server,
    /// The home of the agreement does not answer; the outbox delivers later.
    Home,
}

/// Why a right is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Denied {
    NotDecider,
    NotParty,
    NotHuman,
    NotOperator,
    NotReader,
    NotReceiver,
}

/// Why a limit of the provider is reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnsupportedReason {
    /// The provider does not carry this capability.
    NoCapability,
    /// The positions of one agreement belong to more than one home.
    MultiHome,
    /// A party outside `by` and `decider` (third-party payer, tip).
    ThirdParty,
    /// The shape cannot be written as FEP-0837 (`crate::fep`).
    FepShape,
}

/// Which clash with the current state.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Clash {
    StaleRevision,
    /// Not enough quantity; `positions` are the positions that do not fit (empty for a plain proposal).
    NotEnough {
        positions: Vec<PositionId>,
    },
    WrongState,
    HoldExpired,
    HoldMismatch,
    Linked {
        positions: Vec<PositionId>,
    },
    TokenMismatch,
}

/// What is wrong with an input (a code, never a sentence).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    Field(&'static str),
    NoPrimary,
    ForwardReference,
    TermsMismatch(PositionId),
    VoluntaryWithResource,
    ReturnWithoutSource,
    AdjustmentScope,
    AdjustmentUnit,
    AdjustmentKind,
    MoneyTermsWithoutMoney,
    DuplicatePositionId,
    ReciprocalWithoutTarget,
    UseWithoutEnd,
    /// Tiers are not rising, or their unit differs from the intent's.
    TierOrder,
    /// `suggested` is below `minimum`, or their units differ.
    SuggestedBelowMinimum,
}

/// The one error of the contract.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    Unsupported {
        capability: &'static str,
        reason: UnsupportedReason,
    },
    Forbidden {
        capability: &'static str,
        why: Denied,
    },
    Invalid(Vec<Problem>),
    NotFound,
    Conflict(Clash),
    Unavailable(Unreachable),
}

/// Result of every method of the contract.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// The ordinary answer of a method a provider does not carry (Null object).
    #[must_use]
    pub fn unsupported(capability: &'static str) -> Self {
        Self::Unsupported {
            capability,
            reason: UnsupportedReason::NoCapability,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported { capability, reason } => {
                write!(f, "unsupported {capability}: {reason:?}")
            }
            Self::Forbidden { capability, why } => write!(f, "forbidden {capability}: {why:?}"),
            Self::Invalid(p) => write!(f, "invalid: {p:?}"),
            Self::NotFound => f.write_str("not found"),
            Self::Conflict(c) => write!(f, "conflict: {c:?}"),
            Self::Unavailable(u) => write!(f, "unavailable: {u:?}"),
        }
    }
}

impl std::error::Error for Error {}
