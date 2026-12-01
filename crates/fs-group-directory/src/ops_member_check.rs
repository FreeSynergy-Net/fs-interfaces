//! Checks of a new member: the art, the people book, the AI kind rule and the admin-role rule.
//!
//! Pattern: Specification (small checks every way a member gets in runs: `add_member`, `invite`, accepting).

use crate::groups::shared::{PersonArt, PersonRef, TypeProblem};
use crate::groups::{Error, Field, FieldProblem, Group, Missing, ProblemKind, Result, RoleRef};
use crate::state::State;

impl State {
    /// A group or an organisation is never a person.
    pub(crate) fn check_art(p: &PersonRef) -> Result<()> {
        if matches!(p.art, PersonArt::Group | PersonArt::Organization) {
            return Err(Error::WrongArt {
                field: Field::Person,
                got: p.art,
            });
        }
        Ok(())
    }

    /// The person must be a person or profile and known to people.
    pub(crate) fn check_person(&self, p: &PersonRef) -> Result<()> {
        Self::check_art(p)?;
        if self.people.knows(p) {
            Ok(())
        } else {
            Err(Error::NotFound(Missing::Person(p.id.clone())))
        }
    }

    /// The AI kind rule for a new member (or invitee) and the admin-role rule for the role.
    pub(crate) fn check_kind(
        &self,
        g: &Group,
        p: &PersonRef,
        role: Option<&RoleRef>,
    ) -> Result<()> {
        let status = self.people.status(p);
        // An AI account is never a member (no AI groups, ADR 0091): `AiNotMember` names the refusal.
        if status == Some(true) {
            return Err(Error::AiNotMember { group: g.id });
        }
        if let Some(role) = role {
            let info = self
                .people
                .role_info(role)
                .ok_or(Error::Invalid(vec![FieldProblem {
                    field: Field::Role,
                    problem: ProblemKind::BadReference(TypeProblem::NotInList),
                }]))?;
            match status {
                Some(true) if info.admin => return Err(Error::AgentNotAdmin),
                None if info.admin => return Err(Error::AiStatusUnknown),
                _ => {}
            }
        }
        Ok(())
    }
}
