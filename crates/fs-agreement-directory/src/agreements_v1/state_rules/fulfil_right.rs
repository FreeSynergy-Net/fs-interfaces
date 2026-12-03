//! Who may confirm a position as fulfilled (draft 3.3, row "Active -> Fulfilled").
//!
//! Pattern: Strategy - one object per way to be allowed; a position may be fulfilled when ANY of them allows it.

use super::holder_rule::holder_of;
use crate::agreements_v1::{Action, PersonRef, Position, Reference, Role};

/// May `who` fulfil this position, with this `evidence` (or none)?
pub trait FulfilRight: Send + Sync {
    fn allows(&self, pos: &Position, who: &PersonRef, evidence: Option<&Reference>) -> bool;
}

/// The receiver of the position.
pub struct ByReceiver;

impl FulfilRight for ByReceiver {
    fn allows(&self, pos: &Position, who: &PersonRef, _evidence: Option<&Reference>) -> bool {
        pos.commitment.receiver.id == who.id
    }
}

/// A service or a use of a primary position the provider hands over: only with a piece of `evidence`.
fn provider_with_evidence(pos: &Position, who: &PersonRef, evidence: Option<&Reference>) -> bool {
    evidence.is_some()
        && pos.commitment.provider.id == who.id
        && pos.role == Role::Primary
        && matches!(pos.commitment.action, Action::DeliverService | Action::Use)
}

/// The provider, with evidence, of a service or a use WITHOUT a thing (admission).
pub struct ByProviderService;

impl FulfilRight for ByProviderService {
    fn allows(&self, pos: &Position, who: &PersonRef, evidence: Option<&Reference>) -> bool {
        provider_with_evidence(pos, who, evidence) && pos.commitment.resource.is_none()
    }
}

/// The HOLDER of the lock (`holder_of`), with evidence, of a service or a use WITH a thing, only with a
/// `time.end` (the lock ends there, case 4 of R5).
pub struct ByProviderHolder;

impl FulfilRight for ByProviderHolder {
    fn allows(&self, pos: &Position, who: &PersonRef, evidence: Option<&Reference>) -> bool {
        evidence.is_some()
            && holder_of(pos).id == who.id
            && pos.role == Role::Primary
            && matches!(pos.commitment.action, Action::DeliverService | Action::Use)
            && pos.commitment.resource.is_some()
            && pos.commitment.hold.is_some()
            && pos
                .commitment
                .time
                .as_ref()
                .is_some_and(|t| t.end.is_some())
    }
}

/// ALL ways to be allowed. A reciprocal is never fulfilled by its provider: no object above allows it.
#[must_use]
pub fn all_fulfil_rights() -> Vec<Box<dyn FulfilRight>> {
    vec![
        Box::new(ByReceiver),
        Box::new(ByProviderService),
        Box::new(ByProviderHolder),
    ]
}

/// Does any right allow it?
#[must_use]
pub fn may_fulfil(pos: &Position, who: &PersonRef, evidence: Option<&Reference>) -> bool {
    all_fulfil_rights()
        .iter()
        .any(|r| r.allows(pos, who, evidence))
}
