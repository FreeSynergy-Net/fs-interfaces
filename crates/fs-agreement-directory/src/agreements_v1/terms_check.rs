//! `Terms::check`: which positions may hang on a main position of a given kind (draft R6).
//!
//! Pattern: Specification - a pure check, no state. It is an extension trait because `Terms` lives in
//! `fs-proposal-directory` and an inherent `impl` would break the orphan rule (deviation from the draft's
//! `impl Terms`, same call shape: `terms.check(primary, linked)`).

use super::{Action, Error, Position, Problem, Result, Role, Terms};

/// Pattern: Specification - see the module.
pub trait TermsCheck {
    /// `linked` are the positions with `primary.id` in their `for_positions`. Voluntary and Security are allowed
    /// everywhere. `Open`: a reciprocal is optional; the check against `minimum` needs the intent and is made
    /// with the proposal, not here.
    ///
    /// # Errors
    /// `Invalid([TermsMismatch(primary.id)])`; a kind this version does not know is rejected (fail closed).
    fn check(&self, primary: &Position, linked: &[&Position]) -> Result<()>;
}

fn count(linked: &[&Position], role: Role) -> usize {
    linked.iter().filter(|p| p.role == role).count()
}

fn is_thing(p: &Position) -> bool {
    p.commitment.resource.is_some() || !p.commitment.amount.is_money()
}

impl TermsCheck for Terms {
    fn check(&self, primary: &Position, linked: &[&Position]) -> Result<()> {
        let action = primary.commitment.action;
        let reciprocals = count(linked, Role::Reciprocal);
        let returns = count(linked, Role::Return);
        let ok = match self {
            Terms::Gift => reciprocals == 0,
            Terms::Lend => action == Action::TransferCustody && returns == 1,
            // A custody needs the thing back; `Use` (a room) does not (K-F4-1).
            Terms::Rent => {
                reciprocals >= 1
                    && match action {
                        Action::TransferCustody => returns == 1,
                        _ => returns == 0,
                    }
            }
            Terms::Sell => reciprocals >= 1,
            Terms::Swap => linked
                .iter()
                .any(|p| p.role == Role::Reciprocal && is_thing(p)),
            Terms::Service => action == Action::DeliverService,
            Terms::Open => true,
            _ => false,
        };
        if ok {
            Ok(())
        } else {
            Err(Error::Invalid(vec![Problem::TermsMismatch(primary.id)]))
        }
    }
}
