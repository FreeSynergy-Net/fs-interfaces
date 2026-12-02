//! Names of FEP-0837. One place, so no program writes them again.
//!
//! Pattern: Value object (constants).

/// JSON-LD context of the FEP, next to `https://www.w3.org/ns/activitystreams`.
pub const CONTEXT: &str = "https://w3id.org/fep/0837";
/// Object types.
pub const PROPOSAL: &str = "Proposal";
pub const INTENT: &str = "Intent";
pub const AGREEMENT: &str = "Agreement";
pub const COMMITMENT: &str = "Commitment";
/// Activity types of the answer to a proposal. `CancelAgreement` and `FulfilAgreement` are OUR extension in the
/// namespace `fs:` (the FEP has only a free-form confirmation, "Confirmations").
pub const OFFER_AGREEMENT: &str = "OfferAgreement";
pub const ACCEPT_AGREEMENT: &str = "AcceptAgreement";
pub const REJECT_AGREEMENT: &str = "RejectAgreement";
/// Properties.
pub const PUBLISHES: &str = "publishes";
pub const RECIPROCAL: &str = "reciprocal";
pub const STIPULATES: &str = "stipulates";
pub const STIPULATES_RECIPROCAL: &str = "stipulatesReciprocal";
/// Fragment ids the FEP recommends for the two intents and the two commitments.
pub const FRAGMENT_PRIMARY: &str = "primary";
pub const FRAGMENT_RECIPROCAL: &str = "reciprocal";
/// Actions the FEP allows (`SHOULD`).
pub const ACTION_TRANSFER: &str = "transfer";
pub const ACTION_DELIVER_SERVICE: &str = "deliverService";
/// Units the FEP shows in its examples (Ontology of units of Measure): countable item, money.
pub const UNIT_ONE: &str = "one";
pub const UNIT_CURRENCY: &str = "currencyAmount";
/// Money in the FEP: the currency is NOT in `hasUnit` (that is only `currencyAmount`) but in `resourceConformsTo`,
/// a Wikidata item of the currency. Source: FEP-0837 raw text (read 2026-12-02), example reciprocal intent:
/// `"resourceConformsTo": "https://www.wikidata.org/wiki/Q4917"` with `"hasUnit": "currencyAmount"`. Q4917 = US dollar,
/// Q4916 = euro (Wikidata). A currency not in this table is refused (`FepShape`), never exported without its code.
pub const CURRENCY_ITEMS: [(&str, &str); 2] = [
    ("EUR", "https://www.wikidata.org/wiki/Q4916"),
    ("USD", "https://www.wikidata.org/wiki/Q4917"),
];
