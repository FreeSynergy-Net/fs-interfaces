//! Der Sammelname `Groups` im Ordner `groups/`: Fassade über sechs schmale Traits (`api_records.rs`,
//! `api_nesting.rs`, `api_members.rs`, `api_invites.rs`, `api_rights.rs`, `api_log.rs`).
//!
//! Pattern: Facade (`Groups` bündelt die sechs Role Interfaces; Interface Segregation: ein Anbieter implementiert
//! nur, was er trägt, Aufrufer verlangen nur, was sie brauchen). Abweichung: die Fassade ist ein Supertrait mit
//! Blanket-Impl, kein eigener Typ.

use super::{
    GroupInvitations, GroupLog, GroupMemberships, GroupNestings, GroupRecords, GroupRights,
};

/// Fähigkeitskennungen (Wortlaut für Manifest, Katalog `provides` und `groups.capnp`, ADR 0068). Ein Anbieter
/// bietet alle; was die fragende Person nicht darf, ist `Error::Forbidden` (außer: KI und
/// Admin-/sensible Gruppe, dann `NotFound`, `nesting.rs`). `group.members` = Trait
/// `GroupMembers` (Kalender und Tasks finden den Anbieter darüber), `mirror.read` = Trockenlauf, Stand und
/// Bericht von `Mirroring`, `mirror.write` = `mirror_apply`.
pub const CAPABILITIES: [&str; 12] = [
    "group.read",
    "group.write",
    "group.nest",
    "member.read",
    "member.write",
    "invite.write",
    "invite.answer",
    "right.read",
    "right.write",
    "group.members",
    "mirror.read",
    "mirror.write",
];

/// Alle sechs Teile zusammen: `GroupRecords`, `GroupMemberships`, `GroupNestings`, `GroupInvitations`,
/// `GroupRights`, `GroupLog`. Wird von jedem Typ erfüllt, der alle sechs trägt (Blanket-Impl); wer nur Teile
/// trägt (Stufe 1: `GroupRecords` + `GroupMemberships`), implementiert nur diese und ist kein `Groups`.
/// Wer handelt, ist die fragende Person des Anbieters.
pub trait Groups:
    GroupRecords
    + GroupMemberships
    + GroupNestings
    + GroupInvitations
    + GroupRights
    + GroupLog
    + Send
    + Sync
{
}

impl<T> Groups for T where
    T: GroupRecords
        + GroupMemberships
        + GroupNestings
        + GroupInvitations
        + GroupRights
        + GroupLog
        + Send
        + Sync
        + ?Sized
{
}
