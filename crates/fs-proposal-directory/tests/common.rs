//! Shared builders of the tests. Pattern: Test data builder.
// Test builders: panicking on bad fixed input is their job, and not every test binary uses every builder.
#![allow(dead_code, clippy::missing_panics_doc, clippy::must_use_candidate)]

use fs_proposal_directory::proposals_v1::*;

pub fn iri(s: &str) -> Reference {
    Reference::parse(s).unwrap()
}

pub fn eur(v: &str) -> Measure {
    Measure::new(
        Decimal::parse(v).unwrap(),
        UnitRef::currency("EUR").unwrap(),
    )
}

pub fn one(v: &str) -> Measure {
    Measure::new(Decimal::parse(v).unwrap(), UnitRef::ece("C62").unwrap())
}

pub fn intent(id: &str, action: Action, amount: Measure) -> Intent {
    Intent {
        id: iri(id),
        action,
        conforms_to: iri("https://www.wikidata.org/wiki/Q11442"),
        resource: None,
        amount,
        available: None,
        minimum: None,
        suggested: None,
        tiers: Vec::new(),
        window: None,
    }
}

pub fn proposal() -> Proposal {
    Proposal {
        id: iri("https://market.example/proposals/p1"),
        revision: Revision(1),
        purpose: Purpose::Offer,
        name: Text::parse("Bike").unwrap(),
        content: MultilineText::parse("A bike").unwrap(),
        attributed_to: PersonRef {
            id: iri("https://market.example/users/alice"),
            art: PersonArt::Person,
            abzug: None,
        },
        audience: Audience::Public,
        context: None,
        location: None,
        terms: Terms::Sell,
        primary: intent(
            "https://market.example/proposals/p1#primary",
            Action::Transfer,
            one("1"),
        ),
        reciprocal: Some(intent(
            "https://market.example/proposals/p1#reciprocal",
            Action::Transfer,
            eur("30.00"),
        )),
        unit_based: true,
        valid: None,
        cost_options: CostOptions::default(),
        adjustments_after_partial_cancel: AfterPartialCancel::default(),
        state: ProposalState::Open,
        published: None,
        committed: one("0"),
    }
}
