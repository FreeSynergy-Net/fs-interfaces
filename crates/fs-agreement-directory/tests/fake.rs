//! The fake desk: from `prepare` to `accept` on the sample scenarios.
//!
//! Pattern: none (tests). Red when the fake breaks a contract sentence of `AgreementDesk`.
use fs_agreement_directory::agreements_v1::*;
use fs_agreement_directory::fake::FakeDesk;
use fs_agreement_directory::sample::{Sample, all, by_name, iri};

fn home() -> Reference {
    iri("https://market.example/")
}

fn until() -> Utc {
    Utc::from_millis(1_800_000_000_000)
}

/// The locks of the positions `who` provides with a thing (not a Return).
fn holds(a: &[Position], who: &PersonRef) -> Vec<HoldClaim> {
    a.iter()
        .filter(|p| p.role != Role::Return && p.commitment.resource.is_some())
        .filter(|p| p.commitment.provider.id == who.id)
        .map(|p| {
            (
                p.id,
                iri(&format!("https://market.example/holds/{}", p.id.get())),
                until(),
            )
        })
        .collect()
}

async fn offered(desk: &FakeDesk, s: &Sample) -> Reference {
    let sender = desk.acting_as(Some(s.by.clone()));
    let offer = sender
        .prepare(&home(), s.draft.clone(), "t1")
        .await
        .unwrap();
    sender
        .offer(&offer, holds(&s.draft.positions, &s.by))
        .await
        .unwrap();
    offer
}

#[tokio::test]
async fn every_scenario_can_be_accepted_by_its_decider() {
    for s in all() {
        let s = s.build();
        let desk = FakeDesk::new();
        let offer = offered(&desk, &s).await;
        let decider = desk.acting_as(Some(s.draft.decider.clone()));
        let got = decider.get(&offer).await.unwrap();
        assert_eq!(got.state, AgreementState::Offered, "{}", s.name);
        let h = holds(&s.draft.positions, &s.draft.decider);
        let acc = decider.accept(&offer, got.revision, h).await.unwrap();
        assert_eq!(acc.state, AgreementState::Accepted, "{}", s.name);
        assert!(acc.id.is_some());
        assert!(
            acc.positions
                .iter()
                .all(|p| p.state == PositionState::Active)
        );
    }
}

#[tokio::test]
async fn prepare_is_idempotent_over_the_token_and_refuses_another_draft() {
    let s = by_name("bike").unwrap();
    let desk = FakeDesk::new().acting_as(Some(s.by.clone()));
    let a = desk.prepare(&home(), s.draft.clone(), "t").await.unwrap();
    assert_eq!(
        desk.prepare(&home(), s.draft.clone(), "t").await.unwrap(),
        a
    );
    let mut other = s.draft.clone();
    other.note = MultilineText::parse("other").unwrap();
    assert_eq!(
        desk.prepare(&home(), other, "t").await.unwrap_err(),
        Error::Conflict(Clash::TokenMismatch)
    );
}

#[tokio::test]
async fn prepare_runs_the_checks_and_needs_somebody_signed_in() {
    let s = by_name("bike").unwrap();
    let mut bad = s.draft.clone();
    bad.positions.remove(0);
    let desk = FakeDesk::new().acting_as(Some(s.by.clone()));
    assert!(matches!(
        desk.prepare(&home(), bad, "t").await,
        Err(Error::Invalid(_))
    ));
    let nobody = FakeDesk::new();
    assert!(matches!(
        nobody.prepare(&home(), s.draft, "t").await,
        Err(Error::Forbidden { .. })
    ));
}

#[tokio::test]
async fn accept_needs_the_decider_the_revision_and_the_lock() {
    let s = by_name("bike").unwrap();
    let desk = FakeDesk::new();
    let offer = offered(&desk, &s).await;
    let sender = desk.acting_as(Some(s.by.clone()));
    let decider = desk.acting_as(Some(s.draft.decider.clone()));
    let rev = decider.get(&offer).await.unwrap().revision;
    let h = holds(&s.draft.positions, &s.draft.decider);
    assert!(matches!(
        sender.accept(&offer, rev, h.clone()).await,
        Err(Error::Forbidden {
            why: Denied::NotDecider,
            ..
        })
    ));
    assert_eq!(
        decider.accept(&offer, Revision(99), h).await.unwrap_err(),
        Error::Conflict(Clash::StaleRevision)
    );
    assert_eq!(
        decider.accept(&offer, rev, vec![]).await.unwrap_err(),
        Error::Invalid(vec![Problem::Field("hold")])
    );
}

#[tokio::test]
async fn reject_and_withdraw_close_an_offer_once() {
    let desk = FakeDesk::new();
    let a = by_name("repair-request").unwrap();
    let b = by_name("human-work").unwrap();
    let (oa, ob) = (offered(&desk, &a).await, offered(&desk, &b).await);
    let why = MultilineText::parse("no").unwrap();
    let decider = desk.acting_as(Some(a.draft.decider.clone()));
    assert_eq!(
        decider.reject(&oa, why.clone()).await.unwrap().state,
        AgreementState::Rejected
    );
    assert_eq!(
        decider.reject(&oa, why).await.unwrap_err(),
        Error::Conflict(Clash::WrongState)
    );
    let sender = desk.acting_as(Some(b.by.clone()));
    assert_eq!(
        sender.withdraw(&ob).await.unwrap().state,
        AgreementState::Withdrawn
    );
}

#[tokio::test]
async fn a_stranger_does_not_see_the_agreement_and_mine_lists_newest_first() {
    let desk = FakeDesk::new();
    let a = by_name("repair-request").unwrap();
    let b = by_name("human-work").unwrap();
    let (_oa, ob) = (offered(&desk, &a).await, offered(&desk, &b).await);
    let stranger = desk.acting_as(Some(by_name("room").unwrap().draft.decider));
    assert_eq!(stranger.get(&ob).await.unwrap_err(), Error::NotFound);
    let ben = desk.acting_as(Some(a.draft.decider.clone()));
    let page = ben.mine(&AgreementQuery::default(), None, 1).await.unwrap();
    assert_eq!(page.items[0].offer, ob);
    let rest = ben
        .mine(&AgreementQuery::default(), page.next, 5)
        .await
        .unwrap();
    assert_eq!((rest.items.len(), rest.next), (1, None));
}

#[tokio::test]
async fn the_gate_sees_the_positions_of_a_context_with_name_and_state() {
    let s = by_name("helfa").unwrap();
    let desk = FakeDesk::new();
    let offer = offered(&desk, &s).await;
    let day = iri("https://market.example/events/2026-12-14");
    desk.set_context(iri("https://market.example/intents/seat"), day.clone());
    let gate = desk.acting_as(Some(s.draft.decider.clone()));
    let seen = gate.gate_view(&day).await.unwrap();
    assert_eq!(seen.len(), 2, "the two seats of Rita and Tom");
    assert!(seen.iter().any(|g| g.attendee.is_some()));
    assert!(seen.iter().all(|g| g.state == PositionState::Active));
    let _ = offer;
}

#[tokio::test]
async fn every_capability_is_carried() {
    let caps = FakeDesk::new().capabilities().0;
    assert_eq!(caps.len(), CAPABILITIES.len());
    assert!(caps.iter().all(|(_, on)| *on), "{caps:?}");
}

#[tokio::test]
async fn cancel_and_fulfil_need_somebody_signed_in_and_a_known_agreement() {
    let o = iri("https://market.example/offers/x");
    let one = PositionId::new(1).unwrap();
    let nobody = FakeDesk::new();
    assert!(matches!(
        nobody.cancel(&o, None, CancelReason::HoldLost).await,
        Err(Error::Forbidden { .. })
    ));
    let desk = FakeDesk::new().acting_as(Some(by_name("bike").unwrap().by));
    assert_eq!(
        desk.fulfil(&o, vec![one], None).await.unwrap_err(),
        Error::NotFound
    );
}
