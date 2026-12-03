//! The trait `AgreementDesk` for `FakeDesk`: only delegation to the operations.
//!
//! Pattern: Fake behind Repository + Null object (`cancel`, `fulfil`, `object` stay at the trait's default).

use super::state::FakeDesk;
use crate::agreements_v1::{
    Agreement, AgreementDesk, AgreementDraft, AgreementQuery, CAPABILITIES, Capabilities,
    GatePosition, HoldClaim, MultilineText, Page, PageCursor, Reference, Result, Revision,
};
use async_trait::async_trait;

/// What the fake carries; the rest answers `Unsupported` until M1c-2a.
const NOT_YET: [&str; 3] = ["agreement.cancel", "agreement.fulfil", "agreement.object"];

#[async_trait]
impl AgreementDesk for FakeDesk {
    fn capabilities(&self) -> Capabilities {
        Capabilities(
            CAPABILITIES
                .iter()
                .map(|c| ((*c).to_owned(), !NOT_YET.contains(c)))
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
}
