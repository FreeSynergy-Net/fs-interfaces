//! `Proposal` and `Intent` in the form of FEP-0837 (typed, before the JSON text).
//!
//! Pattern: Adapter (our `Proposal` -> `FepProposal`; the way back comes with the import in the transport).

use super::vocab;
use crate::proposals_v1::{
    Action, BasicValue, Error, Intent, Measure, Proposal, Purpose, Result, UnitRef,
    UnsupportedReason,
};

/// `{ hasUnit, hasNumericalValue }` of the FEP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FepQuantity {
    pub has_unit: String,
    /// Decimal string.
    pub has_numerical_value: String,
}

/// An `Intent` of the FEP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FepIntent {
    pub id: String,
    pub action: &'static str,
    pub resource_conforms_to: String,
    pub resource_quantity: FepQuantity,
    pub available_quantity: Option<FepQuantity>,
    pub minimum_quantity: Option<FepQuantity>,
}

/// A `Proposal` of the FEP (`to` and the free fields are the business of the transport).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FepProposal {
    pub id: String,
    pub purpose: &'static str,
    pub attributed_to: String,
    pub publishes: FepIntent,
    pub reciprocal: Option<FepIntent>,
    pub unit_based: bool,
}

fn shape_error() -> Error {
    Error::Unsupported {
        capability: "proposal.export",
        reason: UnsupportedReason::FepShape,
    }
}

/// Our `Measure` as FEP quantity. Only the two units of the FEP examples exist there: `C62` (one) and money. A
/// currency code is LOST in the FEP shape (it names only `currencyAmount`); every other unit is refused.
fn quantity(m: &Measure) -> Result<FepQuantity> {
    let unit = match &m.unit {
        UnitRef::Currency(_) => vocab::UNIT_CURRENCY,
        UnitRef::Ece(c) if c.as_str() == "C62" => vocab::UNIT_ONE,
        _ => return Err(shape_error()),
    };
    Ok(FepQuantity {
        has_unit: unit.to_owned(),
        has_numerical_value: m.value.to_string(),
    })
}

fn intent(i: &Intent) -> Result<FepIntent> {
    // Tiers and `suggested` have no place in the FEP; refusing is honest, dropping silently would show a wrong price.
    if !i.tiers.is_empty() || i.suggested.is_some() || i.resource.is_some() {
        return Err(shape_error());
    }
    let action = match i.action {
        Action::Transfer => vocab::ACTION_TRANSFER,
        Action::DeliverService => vocab::ACTION_DELIVER_SERVICE,
        _ => return Err(shape_error()),
    };
    Ok(FepIntent {
        id: i.id.canonical(),
        action,
        resource_conforms_to: i.conforms_to.canonical(),
        resource_quantity: quantity(&i.amount)?,
        available_quantity: i.available.as_ref().map(quantity).transpose()?,
        minimum_quantity: i.minimum.as_ref().map(quantity).transpose()?,
    })
}

/// Our proposal in FEP form.
///
/// # Errors
/// `Unsupported(FepShape)` for what the FEP cannot say: actions `TransferCustody` and `Use`, an intent with a
/// concrete `resource`, tiers or `suggested`, units other than one and money.
pub fn proposal_to_fep(p: &Proposal) -> Result<FepProposal> {
    Ok(FepProposal {
        id: p.id.canonical(),
        purpose: match p.purpose {
            Purpose::Offer => "offer",
            Purpose::Request => "request",
        },
        attributed_to: p.attributed_to.id.canonical(),
        publishes: intent(&p.primary)?,
        reciprocal: p.reciprocal.as_ref().map(intent).transpose()?,
        unit_based: p.unit_based,
    })
}
