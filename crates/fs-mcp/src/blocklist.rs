//! The fixed list of targets that never become tools, whatever any mark says.
//!
//! Pattern: Specification — a pure predicate (`reason`, `type_reason`) over a fixed table of targets and
//! type names. The table is code, not data in a mark file, so that a forgotten or edited mark cannot lift
//! it. It goes away only when the contracts carry machine-readable exclusion marks (Thread 2).
//! Trait: none (the generator takes it by value so tests can swap it).

use crate::Target;

const SCHEMA: &str = "messenger";
/// The vault (`vault.capnp`): none of its interfaces is ever a tool (ADR 0054 addendum 2 (c)). Test stand-ins must not use the
/// file name "vault" with the interface names below.
const VAULT: &str = "vault";

/// Targets that are never generated.
#[derive(Clone, Debug)]
pub struct Blocklist {
    entries: Vec<(Target, &'static str)>,
    types: Vec<(&'static str, &'static str)>,
}

impl Blocklist {
    /// The list in force.
    #[must_use]
    pub fn standard() -> Self {
        let e = |owner: &str, name: &str, why| (Target::item(SCHEMA, owner, name), why);
        Self {
            entries: vec![
                e(
                    "MessageAction",
                    "decide",
                    "toolcall.decide: only the person's device decides; an accept through the agent's client proves no person (ADR 0054)",
                ),
                e(
                    "MessageAction",
                    "none",
                    "does nothing and is refused; never a tool",
                ),
                (
                    Target::owner(SCHEMA, "Guard"),
                    "the Guard is the brake itself; an agent never reaches it (ADR 0054)",
                ),
                e("Messenger", "guard", "gives access to the Guard"),
                (
                    Target::owner(VAULT, "Vault"),
                    "the vault gives nothing out: no agent reaches, asks for or rotates a secret (ADR 0054 addendum 2 (c))",
                ),
                (
                    Target::owner(VAULT, "Lease"),
                    "a lease carries the value of a secret; it goes to the permitted runner, never through an agent (ADR 0054 addendum 2 (c))",
                ),
                (
                    Target::owner(VAULT, "SecretInput"),
                    "the value goes from the secret field of a form to the vault, never through an agent (ADR 0054 addendum 2 (c))",
                ),
                e(
                    "AccountSetup",
                    "secret",
                    "a secret would pass through the model (ADR 0021)",
                ),
            ],
            types: vec![
                (
                    "ToolCallDecision",
                    "the decision of a person's device (ADR 0054); it may never pass through an agent in any form",
                ),
                (
                    "GuardProof",
                    "proof held by the Guard; an agent never carries it",
                ),
                ("AiGrant", "a grant to an AI is the person's act (ADR 0054)"),
                (
                    "Lease",
                    "the capability to a secret value; an agent never carries it (ADR 0054 addendum 2 (c))",
                ),
                (
                    "SecretInput",
                    "the capability that takes a secret value; an agent never carries it (ADR 0054 addendum 2 (c))",
                ),
                (
                    "Guard",
                    "the Guard is the brake itself; an agent never reaches it (ADR 0054)",
                ),
            ],
        }
    }

    /// An empty list, for tests that must prove the other safeguards hold without it.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            entries: vec![],
            types: vec![],
        }
    }

    /// Why a struct or interface of this name is blocked wherever it appears: as a parameter, a result, a
    /// field, in any schema file. Renaming the method that carries it lifts nothing.
    #[must_use]
    pub fn type_reason(&self, name: &str) -> Option<&'static str> {
        self.types
            .iter()
            .find(|(n, _)| name.split('.').any(|part| part == *n))
            .map(|(_, r)| *r)
    }

    /// Why `target` is blocked, if it is.
    #[must_use]
    pub fn reason(&self, target: &Target) -> Option<&'static str> {
        self.entries
            .iter()
            .find(|(t, _)| t == target)
            .map(|(_, r)| *r)
    }

    /// All blocked targets, for tests that check each one stays out.
    #[must_use]
    pub fn targets(&self) -> Vec<Target> {
        self.entries.iter().map(|(t, _)| t.clone()).collect()
    }
}
