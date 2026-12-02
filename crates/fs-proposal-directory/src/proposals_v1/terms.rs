//! Kind of a proposal and of its transaction.
//!
//! Pattern: Value object (plain enums; the check of a `Terms` against its positions is `Terms::check` and comes
//! with `agreements_v1`).

/// Pattern: Value object - only the KIND of the condition of ONE main position; it decides which positions may
/// hang on it (rules R6 of the draft: Gift without reciprocal, Lend with return, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Terms {
    Gift,
    Lend,
    Rent,
    Sell,
    Swap,
    Service,
    Open,
}

/// Valueflows `purpose`: an offer or a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Purpose {
    Offer,
    Request,
}

/// Valueflows `action`. FEP-0837 knows only `Transfer` and `DeliverService` (`SHOULD`); the other two cannot leave
/// the house in the FEP shape (`crate::fep`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Action {
    Transfer,
    DeliverService,
    TransferCustody,
    Use,
}
