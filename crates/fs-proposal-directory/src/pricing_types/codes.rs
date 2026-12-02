//! Reason codes of an adjustment. DATA, with sources.
//!
//! Pattern: Value object (a code is valid on construction; the lists are data, not logic).
//!
//! Sources (as named in the cut "Preis-Anpassungen", section 0 and table 1, Q1/Q2/Q4): `UN/CEFACT` UNCL 5189
//! (allowance reason, used for `BT-98`/`BT-140`) and UNCL 7161 (special service / charge reason, `BT-105`/`BT-145`) in
//! the code lists of EN 16931-1 (read via Peppol BIS Billing 3.0). Only codes that the cut names are listed; the code
//! names are NOT copied here (not re-read online in this step). A code that is not in a list is still accepted by
//! `Uncl7161Code::parse` when it has the form of the list (2-3 upper-case letters or digits); the export checks it.

use crate::proposals_v1::{Error, Problem};

/// UNCL 5189 codes named in the cut (allowance reasons).
pub mod uncl5189 {
    /// 64 Special agreement.
    pub const SPECIAL_AGREEMENT: u16 = 64;
    /// 95 Discount.
    pub const DISCOUNT: u16 = 95;
    /// 100 Special rebate.
    pub const SPECIAL_REBATE: u16 = 100;
    /// 103 Temporary.
    pub const TEMPORARY: u16 = 103;
    /// 105 Yearly turnover.
    pub const YEARLY_TURNOVER: u16 = 105;
    /// The list as data.
    pub const NAMED: [u16; 5] = [
        SPECIAL_AGREEMENT,
        DISCOUNT,
        SPECIAL_REBATE,
        TEMPORARY,
        YEARLY_TURNOVER,
    ];
}

/// UNCL 7161 codes named in the cut (charge reasons). `ZZZ` = mutually defined, needs a text.
pub mod uncl7161 {
    pub const FREIGHT: &str = "FC";
    pub const PACKING: &str = "PC";
    pub const HANDLING: &str = "HD";
    pub const AEM: &str = "AEM";
    /// Minimum order surcharge (cut: "Mindermengenzuschlag = DAN").
    pub const DAN: &str = "DAN";
    /// Price escalation clause (cut: "Preisgleitklausel = PRV").
    pub const PRV: &str = "PRV";
    pub const ABK: &str = "ABK";
    /// Nearest to a deposit: returnable container (cut, Q2).
    pub const RETURNABLE_CONTAINER: &str = "RAD";
    /// Multi-buy ("3 for 2").
    pub const MULTI_BUY: &str = "DAK";
    /// Mutually defined: needs a reason text.
    pub const MUTUAL: &str = "ZZZ";
    /// The list as data.
    pub const NAMED: [&str; 10] = [
        FREIGHT,
        PACKING,
        HANDLING,
        AEM,
        DAN,
        PRV,
        ABK,
        RETURNABLE_CONTAINER,
        MULTI_BUY,
        MUTUAL,
    ];
}

/// Pattern: Value object - a code of UNCL 7161, upper case, 2 or 3 letters or digits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Uncl7161Code(String);

impl Uncl7161Code {
    /// Read a code.
    ///
    /// # Errors
    /// `Invalid([Field("uncl7161")])` when it is not 2-3 upper-case letters or digits.
    pub fn parse(code: &str) -> Result<Self, Error> {
        let ok = (2..=3).contains(&code.len())
            && code
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
        if ok {
            Ok(Self(code.to_owned()))
        } else {
            Err(Error::Invalid(vec![Problem::Field("uncl7161")]))
        }
    }

    /// The code.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// True for `ZZZ` (mutually defined).
    #[must_use]
    pub fn is_mutual(&self) -> bool {
        self.0 == uncl7161::MUTUAL
    }
}

/// Pattern: Value object - why an adjustment exists, in the language of EN 16931. `None` means: no e-invoice export.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReasonCode {
    /// UNCL 5189 (only for an allowance).
    Uncl5189(u16),
    /// UNCL 7161 (only for a charge).
    Uncl7161(Uncl7161Code),
    /// No code exists for the kind.
    None,
}

impl ReasonCode {
    /// A code of UNCL 7161 from its text.
    ///
    /// # Errors
    /// See [`Uncl7161Code::parse`].
    pub fn charge(code: &str) -> Result<Self, Error> {
        Uncl7161Code::parse(code).map(Self::Uncl7161)
    }

    /// True when the reason needs a free text (`ZZZ` or no code).
    #[must_use]
    pub fn needs_text(&self) -> bool {
        match self {
            Self::Uncl5189(_) => false,
            Self::Uncl7161(c) => c.is_mutual(),
            Self::None => true,
        }
    }
}
