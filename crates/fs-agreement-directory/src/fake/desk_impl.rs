//! The trait `AgreementDesk` for `FakeDesk`: only delegation to the operations.
//!
//! Pattern: Fake behind Repository + Null object (every operation of the trait is carried now).

use super::state::FakeDesk;
use crate::agreements_v1::{
    Agreement, AgreementDesk, AgreementDraft, AgreementQuery, CAPABILITIES, CancelReason,
    Capabilities, GatePosition, HoldClaim, MultilineText, Objection, OutboxView, Page, PageCursor,
    PositionId, Reference, Result, Revision,
};
use async_trait::async_trait;

#[async_trait]
impl AgreementDesk for FakeDesk {
    fn capabilities(&self) -> Capabilities {
        Capabilities(
            CAPABILITIES
                .iter()
                .map(|c| ((*c).to_owned(), true))
                .collect(),
        )
    }

    async fn get(&self, offer: &Reference) -> Result<Agreement> {
        self.do_get(offer)
    }

    async fn mine(
        &self,
        query: &AgreementQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Agreement>> {
        self.do_mine(query, from, limit)
    }

    async fn prepare(
        &self,
        home: &Reference,
        draft: AgreementDraft,
        client_token: &str,
    ) -> Result<Reference> {
        self.do_prepare(home, draft, client_token)
    }

    async fn offer(&self, offer: &Reference, holds: Vec<HoldClaim>) -> Result<()> {
        self.do_offer(offer, holds)
    }

    async fn discard(&self, offer: &Reference) -> Result<()> {
        self.do_discard(offer)
    }

    async fn outbox(&self, offer: &Reference) -> Result<OutboxView> {
        self.do_outbox(offer)
    }

    async fn accept(
        &self,
        offer: &Reference,
        revision: Revision,
        holds: Vec<HoldClaim>,
    ) -> Result<Agreement> {
        self.do_accept(offer, revision, holds)
    }

    async fn reject(&self, offer: &Reference, reason: MultilineText) -> Result<Agreement> {
        self.do_reject(offer, reason)
    }

    async fn withdraw(&self, offer: &Reference) -> Result<Agreement> {
        self.do_withdraw(offer)
    }

    async fn gate_view(&self, context: &Reference) -> Result<Vec<GatePosition>> {
        self.do_gate_view(context)
    }

    async fn cancel(
        &self,
        id: &Reference,
        positions: Option<Vec<PositionId>>,
        reason: CancelReason,
    ) -> Result<Agreement> {
        self.do_cancel(id, positions.as_deref(), &reason)
    }

    async fn fulfil(
        &self,
        id: &Reference,
        positions: Vec<PositionId>,
        evidence: Option<Reference>,
    ) -> Result<Agreement> {
        self.do_fulfil(id, &positions, evidence.as_ref())
    }

    async fn object(
        &self,
        id: &Reference,
        positions: Option<Vec<PositionId>>,
        reason: MultilineText,
    ) -> Result<Vec<Objection>> {
        self.do_object(id, positions.as_deref(), &reason)
    }
}
