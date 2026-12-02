//! The contract itself: ids, defaults of the Null object, errors. Pattern: Contract test.
mod common;
use common::*;
use fs_proposal_directory::proposals_v1::*;

struct ReadOnly;

#[async_trait::async_trait]
impl ProposalSource for ReadOnly {
    fn capabilities(&self) -> Capabilities {
        Capabilities(
            CAPABILITIES
                .iter()
                .map(|c| ((*c).to_owned(), *c == "proposal.read"))
                .collect(),
        )
    }
    async fn get(&self, _id: &Reference) -> Result<Proposal> {
        Ok(proposal())
    }
    async fn search(
        &self,
        _q: &ProposalQuery,
        _from: Option<PageCursor>,
        _limit: u32,
    ) -> Result<Page<Proposal>> {
        Ok(Page {
            items: vec![proposal()],
            next: None,
        })
    }
}

#[test]
fn position_numbers_start_at_one() {
    assert!(PositionId::new(0).is_none());
    assert_eq!(PositionId::new(3).unwrap().get(), 3);
    let a = Key {
        offer: iri("https://a.example/o/1"),
        position: PositionId::new(1).unwrap(),
    };
    let b = Key {
        offer: iri("https://a.example/o/1"),
        position: PositionId::new(2).unwrap(),
    };
    assert_ne!(a, b);
}

#[tokio::test]
async fn a_read_only_provider_answers_writes_with_unsupported() {
    let s = ReadOnly;
    let p = s
        .get(&iri("https://market.example/proposals/p1"))
        .await
        .unwrap();
    let un = |e: Error| {
        matches!(
            e,
            Error::Unsupported {
                reason: UnsupportedReason::NoCapability,
                ..
            }
        )
    };
    assert!(un(s
        .set_state(&p.id, p.revision, ProposalState::Paused)
        .await
        .unwrap_err()));
    assert!(un(s.delete_draft(&p.id, p.revision).await.unwrap_err()));
    assert!(un(s
        .edit(&p.id, p.revision, ProposalPatch::default())
        .await
        .unwrap_err()));
    assert_eq!(
        s.search(&ProposalQuery::default(), None, 10)
            .await
            .unwrap()
            .items
            .len(),
        1
    );
    assert!(
        s.capabilities()
            .0
            .iter()
            .any(|(c, on)| c == "proposal.read" && *on)
    );
}

#[test]
fn errors_read_for_developers() {
    assert_eq!(Error::NotFound.to_string(), "not found");
    assert!(
        Error::Conflict(Clash::StaleRevision)
            .to_string()
            .contains("StaleRevision")
    );
}

#[test]
fn defaults_are_the_quiet_ones() {
    assert_eq!(AfterPartialCancel::default(), AfterPartialCancel::Keep);
    let c = CostOptions::default();
    assert!(!c.include_overhead && !c.receipts_visible);
    assert_eq!(c.count_donated_work, DonatedWork::Hidden);
}
