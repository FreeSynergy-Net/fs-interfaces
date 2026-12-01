//! The parts of the `groups` contract a fixture offers, and the masks that say which part a rule needs.
//!
//! Pattern: Role Interface (a rule asks for the parts it needs; a provider that carries only some of the six traits
//! still runs the rules of those parts, the others are reported as skipped, never as passed).

use super::cx::Cx;
use super::fixture::ConformanceFixture;
use crate::groups::{
    GroupInvitations, GroupLog, GroupMemberships, GroupNestings, GroupRecords, GroupRights,
};

/// A set of parts as a bit mask; one bit per trait, in the order of the trait list.
pub(crate) type Need = u8;
pub(crate) const REC: Need = 1;
pub(crate) const MEM: Need = 2;
pub(crate) const NEST: Need = 4;
pub(crate) const INV: Need = 8;
pub(crate) const RIG: Need = 16;
pub(crate) const LOG: Need = 32;

const NAMES: [(Need, &str); 6] = [
    (REC, "GroupRecords"),
    (MEM, "GroupMemberships"),
    (NEST, "GroupNestings"),
    (INV, "GroupInvitations"),
    (RIG, "GroupRights"),
    (LOG, "GroupLog"),
];

/// The names of the parts in `need`, for a skip message.
pub(crate) fn names(need: Need) -> String {
    let list: Vec<&str> = NAMES
        .iter()
        .filter(|(bit, _)| need & bit != 0)
        .map(|(_, n)| *n)
        .collect();
    list.join(" + ")
}

/// The part a rule is run under: the last trait it needs (it needs the earlier ones to set up its data).
pub(crate) fn entry_of(need: Need) -> Need {
    if need == 0 { REC } else { 1 << need.ilog2() }
}

/// The six views of the provider under test; a part the fixture does not offer is `None`.
pub(crate) struct Parts<'a> {
    pub rec: Option<&'a dyn GroupRecords>,
    pub mem: Option<&'a dyn GroupMemberships>,
    pub nest: Option<&'a dyn GroupNestings>,
    pub inv: Option<&'a dyn GroupInvitations>,
    pub rig: Option<&'a dyn GroupRights>,
    pub log: Option<&'a dyn GroupLog>,
}

impl<'a> Parts<'a> {
    pub(crate) fn of(fx: &'a dyn ConformanceFixture) -> Self {
        Parts {
            rec: fx.records(),
            mem: fx.memberships(),
            nest: fx.nestings(),
            inv: fx.invitations(),
            rig: fx.rights(),
            log: fx.log(),
        }
    }

    /// Which of the parts in `need` are missing.
    pub(crate) fn missing(&self, need: Need) -> Need {
        let have = [
            (REC, self.rec.is_some()),
            (MEM, self.mem.is_some()),
            (NEST, self.nest.is_some()),
            (INV, self.inv.is_some()),
            (RIG, self.rig.is_some()),
            (LOG, self.log.is_some()),
        ];
        have.iter()
            .filter(|(bit, here)| need & bit != 0 && !here)
            .fold(0, |acc, (bit, _)| acc | bit)
    }
}

const GATED: &str = "a rule ran without a part it needs (the need mask in run.rs is too small)";

// The accessors answer a part the run has already checked (`Parts::missing`); a missing one is a bug of the mask.
impl<'a> Cx<'a> {
    pub(crate) fn rec(&self) -> &'a dyn GroupRecords {
        self.parts.rec.expect(GATED)
    }
    pub(crate) fn mem(&self) -> &'a dyn GroupMemberships {
        self.parts.mem.expect(GATED)
    }
    pub(crate) fn nest(&self) -> &'a dyn GroupNestings {
        self.parts.nest.expect(GATED)
    }
    pub(crate) fn inv(&self) -> &'a dyn GroupInvitations {
        self.parts.inv.expect(GATED)
    }
    pub(crate) fn rig(&self) -> &'a dyn GroupRights {
        self.parts.rig.expect(GATED)
    }
    pub(crate) fn log(&self) -> &'a dyn GroupLog {
        self.parts.log.expect(GATED)
    }
}
