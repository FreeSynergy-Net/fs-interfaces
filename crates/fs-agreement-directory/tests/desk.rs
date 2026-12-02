//! The Null object: a desk that only reads answers `Unsupported` to every write.
mod common;
use common::*;
use fs_agreement_directory::agreements_v1::*;

struct ReadOnly;

#[async_trait::async_trait]
impl AgreementDesk for ReadOnly {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }
    async fn get(&self, _offer: &Reference) -> Result<Agreement> {
        Err(Error::NotFound)
    }
    async fn mine(
        &self,
        _q: &AgreementQuery,
        _f: Option<PageCursor>,
        _l: u32,
    ) -> Result<Page<Agreement>> {
        Err(Error::NotFound)
    }
}

#[tokio::test]
async fn writes_are_unsupported_by_default() {
    let d = ReadOnly;
    let o = iri("https://market.example/offers/o1");
    let one = PositionId::new(1).unwrap();
    assert_eq!(
        d.cancel(&o, None, CancelReason::HoldLost)
            .await
            .unwrap_err(),
        Error::unsupported("agreement.cancel")
    );
    assert_eq!(
        d.fulfil(&o, vec![one], None).await.unwrap_err(),
        Error::unsupported("agreement.fulfil")
    );
    assert_eq!(
        d.gate_view(&o).await.unwrap_err(),
        Error::unsupported("agreement.gate")
    );
    let dr = draft(&person("b"), sale(&person("a"), &person("b")));
    assert_eq!(
        d.prepare(&o, dr, "t").await.unwrap_err(),
        Error::unsupported("agreement.prepare")
    );
}

#[test]
fn state_is_not_final_until_cancelled_or_fulfilled() {
    let mut p = sale(&person("a"), &person("b")).remove(0);
    assert!(!p.is_final());
    p.state = PositionState::Cancelled(CancelReason::Cascade(PositionId::new(1).unwrap()));
    assert!(p.is_final());
}
