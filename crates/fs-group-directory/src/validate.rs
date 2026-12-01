//! Input checks of group fields (`Error::Invalid` with the field and the problem).
//!
//! Pattern: Specification (small pure checks; the first problem of each field is reported).
//!
//! Public on purpose: a provider of the contract (`LocalGroups`) uses these very checks and the same trash period,
//! it does not keep a copy (one source of the rules).

use crate::groups::{Field, FieldProblem, ProblemKind};

/// Longest name.
pub const NAME_MAX: usize = 200;
/// Longest description.
pub const TEXT_MAX: usize = 4000;

/// How long a deleted group stays restorable: 30 days (the trash period of the contract).
pub const TRASH_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// A one-line text: not empty, short, no control characters.
pub fn text(field: Field, value: &str, max: usize, out: &mut Vec<FieldProblem>) {
    let problem = if value.trim().is_empty() {
        Some(ProblemKind::Empty)
    } else if value.chars().count() > max {
        Some(ProblemKind::TooLong {
            max: u32::try_from(max).unwrap_or(u32::MAX),
        })
    } else if value.chars().any(|c| c.is_control() && c != '\n') {
        Some(ProblemKind::BadCharacters)
    } else {
        None
    };
    out.extend(problem.map(|problem| FieldProblem { field, problem }));
}

/// `mirror` with `sensitive` is refused.
pub fn mirror(on: bool, sensitive: bool, out: &mut Vec<FieldProblem>) {
    if on && sensitive {
        out.push(FieldProblem {
            field: Field::Mirror,
            problem: ProblemKind::SensitiveNotMirrored,
        });
    }
}

/// A name or kind that only the group of the operators carries is refused.
pub fn reserved(field: Field, value: &str, out: &mut Vec<FieldProblem>) {
    if crate::groups::is_reserved_group_name(value) {
        out.push(FieldProblem {
            field,
            problem: ProblemKind::ReservedName,
        });
    }
}
