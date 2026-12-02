//! The catalog, `Adjustment` and `PaymentTerms`. Pattern: Contract test.
mod common;
use common::*;
use fs_proposal_directory::pricing_types::*;
use fs_proposal_directory::proposals_v1::*;

fn kind(slug: &str) -> Reference {
    iri(&format!("fs:adjustment/{slug}"))
}

fn rebate(
    rate: &str,
    dir: Direction,
    reason: ReasonCode,
    text: Option<Text>,
) -> Result<Adjustment> {
    Adjustment::new(
        &Catalog::standard(),
        kind("rebate"),
        dir,
        Scope::Agreement,
        AdjustmentValue::Percent {
            rate: Decimal::parse(rate).unwrap(),
            base: None,
        },
        reason,
        text,
        None,
        None,
    )
}

#[test]
fn catalog_has_all_24_kinds_and_only_five_are_adjustments() {
    let c = Catalog::standard();
    assert_eq!(c.all().count(), 24);
    let adj: Vec<_> = c.all().filter(|k| k.effect().is_adjustment()).collect();
    assert_eq!(adj.len(), 5); // #1 #3 #9 #10 #15
    let r = c.get(&kind("early-payment-discount")).unwrap();
    assert_eq!(
        (r.stage(), r.money()),
        (Stage::Agreement, MoneyNeed::Required)
    );
    assert_eq!(
        c.get(&kind("rebate")).unwrap().code(),
        Some(ReasonCode::Uncl5189(95))
    );
    assert!(c.get(&kind("nope")).is_none());
}

#[test]
fn registering_a_new_kind_is_data_and_double_is_refused() {
    let mut c = Catalog::standard();
    let e = KindEntry::new(
        kind("loyalty"),
        Stage::Offer,
        MoneyNeed::Never,
        Effect::ChangesConsideration,
        None,
    );
    assert!(c.register(e.clone()));
    assert!(!c.register(e));
    assert_eq!(c.all().count(), 25);
}

#[test]
fn adjustment_is_valid_on_construction() {
    assert!(rebate("10", Direction::Allowance, ReasonCode::Uncl5189(95), None).is_ok());
    // over 100 percent as an allowance, wrong code type, text missing
    assert_eq!(
        rebate("101", Direction::Allowance, ReasonCode::Uncl5189(95), None),
        Err(Error::Invalid(vec![Problem::Field("rate")]))
    );
    assert_eq!(
        rebate("10", Direction::Charge, ReasonCode::Uncl5189(95), None),
        Err(Error::Invalid(vec![Problem::Field("reason")]))
    );
    assert_eq!(
        rebate("10", Direction::Allowance, ReasonCode::None, None),
        Err(Error::Invalid(vec![Problem::Field("reason_text")]))
    );
    assert!(
        rebate(
            "10",
            Direction::Allowance,
            ReasonCode::None,
            Some(Text::parse("Mitgliederpreis").unwrap())
        )
        .is_ok()
    );
}

#[test]
fn only_changing_kinds_become_adjustments() {
    let r = Adjustment::new(
        &Catalog::standard(),
        kind("early-payment-discount"),
        Direction::Allowance,
        Scope::Agreement,
        AdjustmentValue::Fixed(eur("1")),
        ReasonCode::None,
        Some(Text::parse("x").unwrap()),
        None,
        None,
    );
    assert_eq!(r, Err(Error::Invalid(vec![Problem::AdjustmentKind])));
}

#[test]
fn reason_codes() {
    assert!(ReasonCode::charge("ZZZ").unwrap().needs_text());
    assert!(!ReasonCode::charge("FC").unwrap().needs_text());
    assert!(ReasonCode::charge("fc").is_err());
    assert!(ReasonCode::charge("ABCD").is_err());
}

#[test]
fn payment_terms_know_what_needs_money() {
    assert!(PaymentTerms::default().is_empty());
    let mut t = PaymentTerms::default();
    t.schedule.push(Installment {
        kind: InstallmentKind::Downpayment,
        due: TimeSpec::parse("P14D").unwrap(),
        share: Share::Percent(Decimal::parse("30").unwrap()),
    });
    assert!(!t.needs_money());
    t.early.push(EarlyPayment {
        days: 10,
        rate: Decimal::parse("2").unwrap(),
        base: None,
    });
    assert!(t.needs_money() && !t.is_empty());
}
