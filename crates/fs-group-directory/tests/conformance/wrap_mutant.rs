//! The rules a mutant of `Wrap` can break, one at a time.

/// The rule that is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mutant {
    /// Nothing is broken: a plain forward.
    None,
    /// `members` of a hidden group answers `Forbidden` instead of `NotFound` (tells that the group exists).
    MembersLeak,
    /// `nesting_effect` answers `Forbidden` where it must answer `NotFound` (the review finding B1).
    EffectLeak,
    /// `request_nesting` calls a cycle `AlreadyThere`.
    CycleAsAlready,
    /// `update` does not look at the revision.
    NoCompareAndSet,
    /// `request_nesting` swaps `BottomUp` and `TopDown` (the direction of the edge is wrong).
    SwapDirection,
    /// `request_nesting` makes every `Single` edge a `BottomUp` one (a display edge that lets things flow).
    SingleFlows,
    /// `request_nesting` stores a `TopDown` edge as `BottomUp` (the mirror then does not reverse it).
    TopDownNotReversed,
    /// `create` also gives the founder a personal `Manage` grant (the old way): it outlives handing over and leaving.
    CreatorKeepsManage,
    /// `add_member` with the role operator makes an operator (a way to the operator over the contract).
    OperatorViaAddMember,
    /// `create` takes the reserved name of the group Betreiber (made under another name instead).
    ReservedNameFree,
    /// `grant` lets the group Betreiber hold a right (a dummy grant answers the refusal).
    OperatorGroupHoldsGrant,
    /// `update` drops the reserved kind from the patch instead of refusing it.
    ReservedKindUpdateFree,
}
