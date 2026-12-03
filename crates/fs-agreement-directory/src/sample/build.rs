//! The small builders every sample scenario uses: references, people, quantities, positions.
//!
//! Pattern: Test data builder (plain functions; they only assemble the value objects of `agreements_v1`).
//! Sample data are test data, not a module: nothing here is a source of truth.

use crate::agreements_v1::{
    Action, AgreementDraft, BasicValue, Commitment, Decimal, Measure, MultilineText, PersonArt,
    PersonRef, Position, PositionId, PositionState, Reference, Role, Terms, TimeSpan, TimeSpec,
    UnitRef,
};

/// A reference; the sample strings are valid by construction.
///
/// # Panics
/// On a string that is not a reference (a mistake in the sample, caught by its test).
#[must_use]
pub fn iri(s: &str) -> Reference {
    Reference::parse(s).expect("sample reference")
}

/// A person of the sample home `market.example`, by user name.
#[must_use]
pub fn person(name: &str) -> PersonRef {
    PersonRef {
        id: iri(&format!("https://market.example/users/{name}")),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// A group of the sample home (decides through its manager).
#[must_use]
pub fn group(name: &str) -> PersonRef {
    PersonRef {
        id: iri(&format!("https://market.example/groups/{name}")),
        art: PersonArt::Group,
        abzug: None,
    }
}

/// A multi-line text.
///
/// # Panics
/// On a text that is not valid.
#[must_use]
pub fn note(s: &str) -> MultilineText {
    MultilineText::parse(s).expect("sample note")
}

/// A number of pieces (UN/ECE `C62`).
///
/// # Panics
/// On a malformed number.
#[must_use]
pub fn pieces(v: &str) -> Measure {
    Measure::new(Decimal::parse(v).expect("sample number"), unit("C62"))
}

/// An amount in euro.
///
/// # Panics
/// On a malformed number.
#[must_use]
pub fn eur(v: &str) -> Measure {
    Measure::new(
        Decimal::parse(v).expect("sample number"),
        UnitRef::currency("EUR").expect("EUR"),
    )
}

/// A UN/ECE unit.
///
/// # Panics
/// On a malformed code.
#[must_use]
pub fn unit(code: &str) -> UnitRef {
    UnitRef::ece(code).expect("sample unit")
}

/// An instant by its RFC 3339 text.
///
/// # Panics
/// On a malformed text.
#[must_use]
pub fn at(s: &str) -> TimeSpec {
    TimeSpec::parse(s).expect("sample time")
}

/// A span from `begin` to `end`.
#[must_use]
pub fn span(begin: &str, end: &str) -> TimeSpan {
    TimeSpan {
        begin: Some(at(begin)),
        end: Some(at(end)),
        due: None,
    }
}

/// A commitment `from` -> `to` of a kind (`conforms_to`, e.g. `fs:Platz`), without a lock and a time.
#[must_use]
pub fn commitment(
    from: &PersonRef,
    to: &PersonRef,
    action: Action,
    kind: &str,
    amount: Measure,
) -> Commitment {
    Commitment {
        satisfies: None,
        provider: from.clone(),
        receiver: to.clone(),
        action,
        conforms_to: iri(kind),
        resource: None,
        amount,
        time: None,
        hold: None,
        hold_until: None,
    }
}

/// A position `n` that hangs on `for_` (`Active`, no attendee).
///
/// # Panics
/// On a number below 1.
#[must_use]
pub fn position(n: u16, role: Role, terms: Option<Terms>, c: Commitment, for_: &[u16]) -> Position {
    Position {
        id: PositionId::new(n).expect("position number"),
        role,
        terms,
        commitment: c,
        for_positions: for_
            .iter()
            .map(|x| PositionId::new(*x).expect("position number"))
            .collect(),
        attendee: None,
        state: PositionState::Active,
    }
}

/// The same commitment with a thing (`resource`).
#[must_use]
pub fn with_resource(mut c: Commitment, resource: &str) -> Commitment {
    c.resource = Some(iri(resource));
    c
}

/// The same commitment as the answer to an intent of a proposal.
#[must_use]
pub fn satisfying(mut c: Commitment, intent: &str) -> Commitment {
    c.satisfies = Some(iri(intent));
    c
}

/// The same commitment with a time span.
#[must_use]
pub fn timed(mut c: Commitment, time: TimeSpan) -> Commitment {
    c.time = Some(time);
    c
}

/// A draft with the offer `https://market.example/offers/<slug>`, no adjustments and no payment terms.
#[must_use]
pub fn draft(slug: &str, decider: &PersonRef, positions: Vec<Position>) -> AgreementDraft {
    AgreementDraft {
        offer: iri(&format!("https://market.example/offers/{slug}")),
        decider: decider.clone(),
        positions,
        adjustments: Vec::new(),
        payment_terms: None,
        note: note("sample"),
    }
}
