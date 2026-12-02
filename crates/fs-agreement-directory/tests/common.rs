//! Shared builders of the tests. Pattern: Test data builder.
#![allow(dead_code, clippy::missing_panics_doc, clippy::must_use_candidate)]

use fs_agreement_directory::agreements_v1::*;
use fs_proposal_directory::proposals_v1::shared::{PersonArt, UnitRef};

pub fn iri(s: &str) -> Reference {
    Reference::parse(s).unwrap()
}

pub fn person(name: &str) -> PersonRef {
    PersonRef {
        id: iri(&format!("https://market.example/users/{name}")),
        art: PersonArt::Person,
        abzug: None,
    }
}

pub fn pieces(v: &str) -> Measure {
    Measure::new(Decimal::parse(v).unwrap(), UnitRef::ece("C62").unwrap())
}

pub fn eur(v: &str) -> Measure {
    Measure::new(
        Decimal::parse(v).unwrap(),
        UnitRef::currency("EUR").unwrap(),
    )
}

pub fn commitment(from: &PersonRef, to: &PersonRef, action: Action, amount: Measure) -> Commitment {
    Commitment {
        satisfies: None,
        provider: from.clone(),
        receiver: to.clone(),
        action,
        conforms_to: iri("https://www.wikidata.org/wiki/Q11442"),
        resource: None,
        amount,
        time: None,
        hold: None,
        hold_until: None,
    }
}

pub fn position(n: u16, role: Role, terms: Option<Terms>, c: Commitment, for_: &[u16]) -> Position {
    Position {
        id: PositionId::new(n).unwrap(),
        role,
        terms,
        commitment: c,
        for_positions: for_.iter().map(|x| PositionId::new(*x).unwrap()).collect(),
        attendee: None,
        state: PositionState::Active,
    }
}

pub fn draft(decider: &PersonRef, positions: Vec<Position>) -> AgreementDraft {
    AgreementDraft {
        offer: iri("https://market.example/offers/o1"),
        decider: decider.clone(),
        positions,
        adjustments: Vec::new(),
        payment_terms: None,
        note: MultilineText::parse("note").unwrap(),
    }
}

/// A sale: 2 pieces against 30 EUR (positions 1 and 2).
pub fn sale(seller: &PersonRef, buyer: &PersonRef) -> Vec<Position> {
    vec![
        position(
            1,
            Role::Primary,
            Some(Terms::Sell),
            commitment(seller, buyer, Action::Transfer, pieces("2")),
            &[],
        ),
        position(
            2,
            Role::Reciprocal,
            None,
            commitment(buyer, seller, Action::Transfer, eur("30.00")),
            &[1],
        ),
    ]
}
