//! The names of capabilities (ADR 0068): one list, here. A package in the catalog says what it provides, requires and
//! recommends by these names (`store.capnp`, `CapabilityRef`); the store checks a name against this list, and the catalog
//! generator reads the same file (`data/capabilities.txt`), so there is no second copy. Pattern: Registry (a fixed table).
//!
//! A name that is not in the list is not an error for a reader (a newer catalog may know more): [`is_known`] tells, and the
//! store shows the name as it is. Names are only appended, never renamed or removed.

/// The list as written in `data/capabilities.txt`, for programs and scripts that read the file themselves.
pub const SOURCE: &str = include_str!("../data/capabilities.txt");

/// How far a capability is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Status {
    /// The interface exists.
    Stable,
    /// Named, not built yet (the name may already be used in a catalog).
    Planned,
}

/// A capability: machine key, name for people, status and what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capability {
    /// Lower-case dotted machine key, for example `people.persons`; for a topic it is the schema name.
    pub name: &'static str,
    /// The name shown to people, for example `Boards` for `whiteboard`.
    pub display_name: &'static str,
    /// Whether it is built.
    pub status: Status,
    /// One line for people.
    pub description: &'static str,
}

/// Names the code of this repository refers to.
pub mod name {
    /// A directory of persons (JSContact).
    pub const PEOPLE_PERSONS: &str = "people.persons";
    /// Persons that can sign in.
    pub const PEOPLE_USERS: &str = "people.users";
    /// Groups, membership, delegation.
    pub const GROUPS: &str = "groups";
    /// Comments on any object.
    pub const COMMENTS: &str = "comments";
    /// Readiness of tasks from their dependencies.
    pub const DEPENDENCY_EVALUATE: &str = "dependency.evaluate";
    /// Listing task boards and their layout.
    pub const BOARD_OPEN: &str = "board.open";
    /// Creating a task board.
    pub const BOARD_CREATE: &str = "board.create";
    /// Adding, renaming and removing the columns of a task board.
    pub const COLUMN_CREATE: &str = "column.create";
    /// Setting the limit of cards of a column.
    pub const COLUMN_LIMIT: &str = "column.limit";
    /// Placing a card in a column.
    pub const CARD_MOVE: &str = "card.move";
    /// Creating a task.
    pub const TASK_CREATE: &str = "task.create";
    /// Deleting a task.
    pub const TASK_DELETE: &str = "task.delete";
    /// Claiming a task for at most 24 hours (and releasing the claim).
    pub const TASK_CLAIM: &str = "task.claim";
    /// Reading a typed value (read). The module writes the bare key; the host binds `<module>.value.get` and checks the raw key against the list (`is_known`, files read from disk).
    pub const VALUE_GET: &str = "value.get";
    /// Setting a typed value (write).
    pub const VALUE_SET: &str = "value.set";
    /// Resetting a typed value to its default (write).
    pub const VALUE_RESET: &str = "value.reset";
    /// Locking a typed value (write).
    pub const VALUE_LOCK: &str = "value.lock";
    /// Unlocking a typed value (write).
    pub const VALUE_UNLOCK: &str = "value.unlock";
    /// Reading the log of a typed value (read).
    pub const VALUE_LOG: &str = "value.log";
    /// Installing a package (person only).
    pub const PACKAGE_INSTALL: &str = "package.install";
    /// Updating a package or all (person only).
    pub const PACKAGE_UPDATE: &str = "package.update";
    /// Uninstalling a package (person only).
    pub const PACKAGE_UNINSTALL: &str = "package.uninstall";
    /// Adding a catalog source (person only).
    pub const SOURCE_ADD: &str = "source.add";
    /// Switching a catalog source on or off (person only).
    pub const SOURCE_ENABLE: &str = "source.enable";
    /// Removing a catalog source (person only).
    pub const SOURCE_REMOVE: &str = "source.remove";
    /// Reading a catalog source again (person only).
    pub const SOURCE_REFRESH: &str = "source.refresh";
    /// Cancelling a running job (person only).
    pub const JOB_CANCEL: &str = "job.cancel";
    /// Creating the one person of the installation, the anchor (write, no argument).
    pub const ME_CREATE: &str = "me.create";
    /// Creating a profile, a contact without an account (write).
    pub const PERSON_PROFILE_CREATE: &str = "person.profile.create";
    /// Changing a profile, or the one person without an id (write).
    pub const PERSON_UPDATE: &str = "person.update";
    /// Deleting a profile, never the anchor (delete).
    pub const PERSON_DELETE: &str = "person.delete";
    /// Creating an appointment in the own calendar (write).
    pub const EVENT_CREATE: &str = "event.create";
    /// Changing the given fields of an appointment (write).
    pub const EVENT_UPDATE: &str = "event.update";
    /// Moving an appointment into the trash (delete).
    pub const EVENT_DELETE: &str = "event.delete";
    /// Looking up one appointment by its id (read).
    pub const EVENT_GET: &str = "event.get";
    /// Listing appointments one page at a time (read).
    pub const EVENT_LIST: &str = "event.list";
    /// Searching appointments by text (read).
    pub const EVENT_SEARCH: &str = "event.search";
    /// Creating a calendar (planned).
    pub const CALENDAR_CREATE: &str = "calendar.create";
    /// Listing the calendars (planned).
    pub const CALENDAR_LIST: &str = "calendar.list";
    /// Changing the name of a calendar (planned).
    pub const CALENDAR_RENAME: &str = "calendar.rename";
    /// Moving a calendar into the trash (planned, delete).
    pub const CALENDAR_DELETE: &str = "calendar.delete";
    /// Changing the name of a task board (write).
    pub const BOARD_RENAME: &str = "board.rename";
    /// Deleting a task board (delete).
    pub const BOARD_DELETE: &str = "board.delete";
    /// A storage provider.
    pub const STORAGE_PROVIDER: &str = "storage.provider";
    /// Sign-in with `OpenID` Connect.
    pub const IDENTITY_OIDC: &str = "identity.oidc";
    /// Accounts and credentials.
    pub const IDENTITY_ACCOUNTS: &str = "identity.accounts";
    /// A directory over LDAP.
    pub const IDENTITY_LDAP: &str = "identity.ldap";
    /// Provisioning over SCIM.
    pub const IDENTITY_SCIM: &str = "identity.scim";
    /// System sign-in through PAM.
    pub const IDENTITY_PAM: &str = "identity.pam";
    /// Network access over RADIUS.
    pub const IDENTITY_RADIUS: &str = "identity.radius";
    /// Authorisation with OAuth 2.0.
    pub const IDENTITY_OAUTH2: &str = "identity.oauth2";
    /// Public SSH keys on accounts.
    pub const IDENTITY_SSH_KEYS: &str = "identity.ssh-keys";
    /// Sign-in with `WebAuthn` passkeys.
    pub const IDENTITY_PASSKEYS: &str = "identity.passkeys";
    /// A reverse proxy in front of programs.
    pub const GATEWAY_REVERSE_PROXY: &str = "gateway.reverse-proxy";
    /// A Matrix homeserver.
    pub const MESSAGES_MATRIX: &str = "messages.matrix";
    /// The sign-in server of a Matrix homeserver, for Matrix clients only.
    pub const MESSAGES_MATRIX_OIDC_SERVER: &str = "messages.matrix.oidc-server";
}

/// Every capability of the list, in file order. A line that is not of the form `key | display | status | description`
/// is skipped (the tests refuse such a file).
pub fn all() -> impl Iterator<Item = Capability> {
    SOURCE.lines().filter_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let mut parts = line.splitn(4, '|').map(str::trim);
        let (name, display_name, status, description) =
            (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        let status = match status {
            "stable" => Status::Stable,
            "planned" => Status::Planned,
            _ => return None,
        };
        Some(Capability {
            name,
            display_name,
            status,
            description,
        })
    })
}

/// Whether `name` is on the list (planned ones included).
#[must_use]
pub fn is_known(name: &str) -> bool {
    all().any(|c| c.name == name)
}

/// Whether `name` is on the list but not built yet.
#[must_use]
pub fn is_planned(name: &str) -> bool {
    all().any(|c| c.name == name && c.status == Status::Planned)
}

/// The name for people of the machine key `key` (`whiteboard` gives `Boards`); `None` for a key not on the list.
#[must_use]
pub fn display_name(key: &str) -> Option<&'static str> {
    all().find(|c| c.name == key).map(|c| c.display_name)
}

/// Whether `name` has the form of a capability name: lower-case parts of `a-z`, digits and `-`, joined by dots, each part
/// starting with a letter. Says nothing about the list; for names a catalog brings that this version does not know.
#[must_use]
pub fn is_well_formed(name: &str) -> bool {
    !name.is_empty()
        && name.split('.').all(|part| {
            part.chars().next().is_some_and(|c| c.is_ascii_lowercase())
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}
