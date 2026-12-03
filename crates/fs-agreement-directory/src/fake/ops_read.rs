//! `get`, `mine` and `gate_view` of the fake: reading.
//!
//! Pattern: Fake (the operations of the trait as functions on the state).

use super::state::FakeDesk;
use crate::agreements_v1::{
    Agreement, AgreementQuery, Error, GatePosition, Page, PageCursor, Reference, Result,
};

impl FakeDesk {
    fn is_party(&self, a: &Agreement) -> bool {
        self.asker
            .as_ref()
            .is_some_and(|me| me.id == a.by.id || me.id == a.decider.id)
    }

    pub(crate) fn do_get(&self, offer: &Reference) -> Result<Agreement> {
        self.asker("agreement.read")?;
        let g = self.lock();
        g.agreements
            .iter()
            .find(|a| a.offer == *offer && self.is_party(a))
            .cloned()
            .ok_or(Error::NotFound)
    }

    pub(crate) fn do_mine(
        &self,
        q: &AgreementQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Agreement>> {
        self.asker("agreement.read")?;
        let g = self.lock();
        let all: Vec<&Agreement> = g
            .agreements
            .iter()
            .rev()
            .filter(|a| self.is_party(a))
            .filter(|a| q.state.is_none_or(|s| a.state == s))
            .filter(|a| {
                q.satisfies
                    .as_ref()
                    .is_none_or(|r| a.satisfied_intents().contains(&r))
            })
            .collect();
        let start = from.and_then(|c| c.0.parse::<usize>().ok()).unwrap_or(0);
        let take = usize::try_from(limit).unwrap_or(usize::MAX);
        let items: Vec<Agreement> = all
            .iter()
            .skip(start)
            .take(take)
            .map(|a| (*a).clone())
            .collect();
        let end = start.saturating_add(items.len());
        let next = (end < all.len()).then(|| PageCursor(end.to_string()));
        Ok(Page { items, next })
    }

    pub(crate) fn do_gate_view(&self, context: &Reference) -> Result<Vec<GatePosition>> {
        self.asker("agreement.gate")?;
        let g = self.lock();
        let intents: Vec<&Reference> = g
            .contexts
            .iter()
            .filter(|(_, c)| c == context)
            .map(|(i, _)| i)
            .collect();
        let mut out = Vec::new();
        for a in &g.agreements {
            for p in &a.positions {
                let hit = p
                    .commitment
                    .satisfies
                    .as_ref()
                    .is_some_and(|s| intents.contains(&s));
                if hit {
                    out.push(GatePosition {
                        agreement: a.id.clone().unwrap_or_else(|| a.offer.clone()),
                        position: p.id,
                        role: p.role,
                        kind: p.commitment.conforms_to.clone(),
                        state: p.state.clone(),
                        attendee: p.attendee.clone(),
                        receiver: p.commitment.receiver.clone(),
                    });
                }
            }
        }
        Ok(out)
    }
}
