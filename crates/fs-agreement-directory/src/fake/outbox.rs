//! The outbox of the fake: the entries of every agreement, `discard`, `outbox`, and the delivery.
//!
//! Pattern: Fake (the operations of the trait as functions on the state). The delivery is a hook of the fake
//! (`deliver_next`): the real home delivers over the network, strictly in `seq` order, the next after the receipt.

use super::state::FakeDesk;
use super::store::Inner;
use crate::agreements_v1::{
    BasicValue, Clash, Delivery, Error, OutboxEntry, OutboxKind, OutboxState, OutboxView,
    PositionId, Reference, Result,
};

impl Inner {
    /// Queue an activity of the agreement; `seq` counts per agreement.
    pub(crate) fn push_entry(
        &mut self,
        offer: &Reference,
        kind: OutboxKind,
        positions: Vec<PositionId>,
    ) {
        let seq = self.outbox.iter().filter(|(o, _)| o == offer).count() as u64 + 1;
        self.outbox.push((
            offer.clone(),
            OutboxEntry::new(
                Reference::parse(&format!("{}/outbox/{seq}", offer.canonical()))
                    .unwrap_or_else(|_| offer.clone()),
                seq,
                kind,
                positions,
                Delivery::Queued,
            ),
        ));
    }

    pub(crate) fn entries(&self, offer: &Reference) -> Vec<OutboxEntry> {
        self.outbox
            .iter()
            .filter(|(o, _)| o == offer)
            .map(|(_, e)| e.clone())
            .collect()
    }

    pub(crate) fn accept_delivered(&self, offer: &Reference) -> bool {
        self.outbox.iter().any(|(o, e)| {
            o == offer && e.kind == OutboxKind::Accept && e.delivery == Delivery::Delivered
        })
    }
}

impl FakeDesk {
    pub(crate) fn do_discard(&self, offer: &Reference) -> Result<()> {
        let by = self.asker("agreement.offer")?.clone();
        let mut g = self.lock();
        let p = g
            .prepared
            .iter_mut()
            .find(|p| p.draft.offer == *offer && p.by.id == by.id)
            .ok_or(Error::NotFound)?;
        match p.outbox {
            OutboxState::Prepared | OutboxState::Discarded => {
                p.outbox = OutboxState::Discarded;
                Ok(())
            }
            _ => Err(Error::Conflict(Clash::WrongState)),
        }
    }

    /// Both parties read the entries; only the sender gets the state of his `OfferAgreement`.
    pub(crate) fn do_outbox(&self, offer: &Reference) -> Result<OutboxView> {
        let me = self.asker("agreement.read")?.clone();
        let g = self.lock();
        let own = g
            .prepared
            .iter()
            .find(|p| p.draft.offer == *offer && p.by.id == me.id);
        let party = g
            .agreement(offer)
            .is_some_and(|a| me.id == a.by.id || me.id == a.decider.id);
        if own.is_none() && !party {
            return Err(Error::NotFound);
        }
        Ok(OutboxView::new(own.map(|p| p.outbox), g.entries(offer)))
    }

    /// Deliver the next queued entry of the agreement (in `seq` order; a discarded one is skipped). `None` = nothing
    /// is waiting.
    #[must_use]
    pub fn deliver_next(&self, offer: &Reference) -> Option<OutboxEntry> {
        let mut g = self.lock();
        let (_, e) = g
            .outbox
            .iter_mut()
            .filter(|(o, _)| o == offer)
            .find(|(_, e)| e.delivery == Delivery::Queued)?;
        e.delivery = Delivery::Delivered;
        Some(e.clone())
    }
}
