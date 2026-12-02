//! Trait `ProposalSource`: proposals at their home.
//!
//! Pattern: Repository + Null object (every write method has a default that answers `Unsupported`).

use super::shared::{Capabilities, Page, PageCursor, Reference, Revision};
use super::{Error, Proposal, ProposalDraft, ProposalPatch, ProposalQuery, ProposalState, Result};
use async_trait::async_trait;

/// Capability names (wording for manifest, catalog `provides` and `proposals.capnp`, ADR 0068).
pub const CAPABILITIES: [&str; 3] = ["proposal.read", "proposal.write", "proposal.state"];

/// Pattern: Repository + Null object - the proposals of one home. Who acts is the asking person of the provider.
/// Reading is required; writing is optional and answers `Unsupported` where it is not overridden.
#[async_trait]
pub trait ProposalSource: Send + Sync {
    /// What this provider offers, per capability name.
    fn capabilities(&self) -> Capabilities;

    /// One proposal; a proposal the person may not read is `NotFound`.
    async fn get(&self, id: &Reference) -> Result<Proposal>;

    /// Search, newest first; only what the person may read.
    async fn search(
        &self,
        query: &ProposalQuery,
        from: Option<PageCursor>,
        limit: u32,
    ) -> Result<Page<Proposal>>;

    /// A new proposal in state `Draft`. `Forbidden` unless the person may act for `attributed_to`.
    async fn create(&self, _draft: ProposalDraft) -> Result<Proposal> {
        Err(Error::unsupported("proposal.write"))
    }

    /// Compare-and-set against `base`: `StaleRevision` if it moved.
    async fn edit(
        &self,
        _id: &Reference,
        _base: Revision,
        _patch: ProposalPatch,
    ) -> Result<Proposal> {
        Err(Error::unsupported("proposal.write"))
    }

    /// The transitions of the state table (draft 3.3); a transition that is not in the table is `WrongState`.
    async fn set_state(
        &self,
        _id: &Reference,
        _base: Revision,
        _to: ProposalState,
    ) -> Result<Proposal> {
        Err(Error::unsupported("proposal.state"))
    }

    /// Delete a draft; only without agreements, else `WrongState`.
    async fn delete_draft(&self, _id: &Reference, _base: Revision) -> Result<()> {
        Err(Error::unsupported("proposal.write"))
    }
}
