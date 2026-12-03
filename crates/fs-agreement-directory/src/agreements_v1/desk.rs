//! Trait `AgreementDesk`: agreements at their home.
//!
//! Pattern: Repository + Null object (every write method has a default that answers `Unsupported`).

use super::{
    Agreement, AgreementDraft, AgreementQuery, CancelReason, Error, GatePosition, Objection,
    OutboxView, PositionId, Result,
};
use async_trait::async_trait;
use fs_proposal_directory::proposals_v1::shared::{
    Capabilities, MultilineText, Page, PageCursor, Reference, Revision, Utc,
};

/// Capability names (manifest, catalog `provides`, ADR 0068). `agreement.gate` is only for the checkin service.
pub const CAPABILITIES: [&str; 8] = [
    "agreement.read",
    "agreement.prepare",
    "agreement.offer",
    "agreement.accept",
    "agreement.cancel",
    "agreement.fulfil",
    "agreement.object",
    "agreement.gate",
];

/// A lock a party holds, handed to `offer` (the sender's) or `accept` (the decider's): position, reservation, until when.
pub type HoldClaim = (PositionId, Reference, Utc);

/// Pattern: Repository + Null object - the agreements of one home. Who acts is the asking person of the provider.
/// Deviation from a plain repository: transitions only through the state function of the module (the table of the
/// draft 3.3), never by writing a field. Reading is required; writing answers `Unsupported` where not overridden.
#[async_trait]
pub trait AgreementDesk: Send + Sync {
    /// What this provider offers, per capability name.
    fn capabilities(&self) -> Capabilities;

    /// One agreement with its `objections`; one the person may not read is `NotFound`. Readers: the parties.
    async fn get(&self, offer: &Reference) -> Result<Agreement>;

    /// The agreements of the asking person, newest first.
    async fn mine(
        &self,
        query: &AgreementQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Agreement>>;

    /// Keep a new offer in the sender's outbox as `Prepared` (nothing is sent). Idempotent over
    /// `(by, home, client_token)`; the same token with another draft is `Conflict(TokenMismatch)`. Runs
    /// `rules::check_draft` first. Answers the `offer` reference.
    async fn prepare(
        &self,
        _home: &Reference,
        _draft: AgreementDraft,
        _client_token: &str,
    ) -> Result<Reference> {
        Err(Error::unsupported("agreement.prepare"))
    }

    /// Send the prepared offer (`Prepared` -> `Sent`). `holds` are the locks the sender took AFTER `prepare` (W1a:
    /// prepare, `reservation.hold(Key{offer,n})`, offer) for the positions it provides; the home needs them for
    /// `HoldExpired` and the `HoldLost` term (only the sender's unconfirmed locks count). A position (except a Return) with a `resource`
    /// and no lock here is `Invalid`.
    async fn offer(&self, _offer: &Reference, _holds: Vec<HoldClaim>) -> Result<()> {
        Err(Error::unsupported("agreement.offer"))
    }

    /// Drop a prepared offer that was never sent (`Prepared` -> `Discarded`), e.g. after a lock of W1a failed
    /// (the sender releases the locks he got with `NotSent`). Only the sender; a second call is a success; a sent
    /// offer is `Conflict(WrongState)`. A new try is a new `prepare` with a new token.
    async fn discard(&self, _offer: &Reference) -> Result<()> {
        Err(Error::unsupported("agreement.offer"))
    }

    /// The sender's outbox state of the offer and the outgoing activities of the agreement, in `seq` order. Both
    /// parties read the entries; `state` is `Some` only for the sender (the home never shows `Prepared`); a stranger
    /// gets `NotFound`.
    async fn outbox(&self, _offer: &Reference) -> Result<OutboxView> {
        Err(Error::unsupported("agreement.read"))
    }

    /// Accept as the decider (only a human, own session): all positions become `Active`. `StaleRevision` on an
    /// outdated revision; `holds` are the locks of the decider's own positions.
    async fn accept(
        &self,
        _offer: &Reference,
        _revision: Revision,
        _holds: Vec<HoldClaim>,
    ) -> Result<Agreement> {
        Err(Error::unsupported("agreement.accept"))
    }

    /// Reject an offered agreement (decider).
    async fn reject(&self, _offer: &Reference, _reason: MultilineText) -> Result<Agreement> {
        Err(Error::unsupported("agreement.accept"))
    }

    /// Withdraw an offered agreement (sender).
    async fn withdraw(&self, _offer: &Reference) -> Result<Agreement> {
        Err(Error::unsupported("agreement.offer"))
    }

    /// Cancel positions of an accepted agreement; `None` = all active, not protected positions. A second cancel
    /// of a cancelled position is a success; on a `Fulfilled` one `WrongState`. `Forbidden(NotReceiver)` for a
    /// provider who lists a reciprocal. Answers the agreement with the new states.
    async fn cancel(
        &self,
        _id: &Reference,
        _positions: Option<Vec<PositionId>>,
        _reason: CancelReason,
    ) -> Result<Agreement> {
        Err(Error::unsupported("agreement.cancel"))
    }

    /// Confirm positions as fulfilled, with an optional reference to an existing activity as `evidence`. A second
    /// `fulfil` of a fulfilled position is a success (the first evidence stays), on a `Cancelled` one `WrongState`.
    async fn fulfil(
        &self,
        _id: &Reference,
        _positions: Vec<PositionId>,
        _evidence: Option<Reference>,
    ) -> Result<Agreement> {
        Err(Error::unsupported("agreement.fulfil"))
    }

    /// Object to positions (the other party's fulfilment or cancellation); the reason is required. Stored as AS2
    /// `Flag`; it changes no state and no lock. `None` = all positions the caller may object to.
    async fn object(
        &self,
        _id: &Reference,
        _positions: Option<Vec<PositionId>>,
        _reason: MultilineText,
    ) -> Result<Vec<Objection>> {
        Err(Error::unsupported("agreement.object"))
    }

    /// The positions of a `context` with state, kind and attendee; ONLY for the checkin service of the same home.
    /// The context comes through `satisfies` -> intent -> proposal; a position without `satisfies` has no gate.
    async fn gate_view(&self, _context: &Reference) -> Result<Vec<GatePosition>> {
        Err(Error::unsupported("agreement.gate"))
    }
}
