//! `FormSourceFixture`: what a service under test tells the suite (its client, its declared forms and commands, valid calls).
//!
//! Pattern: Template Method (the rules are fixed, the fixture supplies client, declared forms and valid calls).

use fs_interfaces::forms::Art;
use fs_interfaces::formsource_capnp::form_source;

/// Pattern: Template Method – die Regeln der Suite stehen fest, die Fixture liefert nur Client, erklärte Formen und gültige Beispielaufrufe.
pub trait FormSourceFixture {
    /// The service under test.
    fn client(&self) -> form_source::Client;

    /// The level the service speaks (`hello`). Level 1 = the rules L2-* are skipped, never passed; from 2 they run.
    fn level(&self) -> u32 {
        1
    }

    /// A second connection to the SAME module: it stands for another program (`None` = rules L2-8 and L2-11 skipped).
    fn second(&self) -> Option<form_source::Client> {
        None
    }

    /// Whether the service can black out a change (`false` = the rule "gone" of L2-9 is skipped).
    fn can_redact(&self) -> bool {
        false
    }

    /// The `provider` the service must say in `hello` (`None` = any non-empty text).
    fn provider(&self) -> Option<&str> {
        None
    }

    /// The forms the module declares (`forms.json`): key, scope to read, its fields.
    fn forms(&self) -> Vec<DeclaredForm>;

    /// The commands the module declares (`commands.json`).
    fn commands(&self) -> Vec<DeclaredCommand>;

    /// One valid call per command the suite may run (they change data, in this order).
    fn samples(&self) -> Vec<Sample>;

    /// Whether the service refuses a scope it does not know (`false` = rule skipped).
    fn strict_scope(&self) -> bool {
        false
    }

    /// A command and a record the asking person may NOT change (`None` = rule skipped).
    fn forbidden(&self) -> Option<(String, String)> {
        None
    }

    /// A command on the whole set that the asking person may NOT run (not in `RecordPage.may`; `None` = rule skipped).
    fn forbidden_set(&self) -> Option<String> {
        None
    }

    /// Whether some form has an image or file field (`false` = `blob` must say `form-source-unsupported`).
    fn has_blob(&self) -> bool {
        self.blob_sample().is_some()
    }

    /// Fields of art `time` as (form key, path): every value read must be an RFC 3339 `date-time` with an offset or `Z`, never a local time.
    fn time_fields(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// A create without the optional `lane` (`None` = skipped); see [`LaneCase`].
    fn create_without_lane(&self) -> Option<LaneCase> {
        None
    }

    /// One image or file field with content (`None` = rule 20 skipped).
    fn blob_sample(&self) -> Option<BlobSample> {
        None
    }

    /// A move in an ordered set by neighbours (`None` = rule 21 skipped).
    fn ordered(&self) -> Option<Ordered> {
        None
    }

    /// Fields that carry a value in the form of a standard (colour, duration, priority ...): form key, path and kind (empty = rule 22 skipped).
    fn value_fields(&self) -> Vec<ValueField> {
        Vec::new()
    }
}

/// A field with bytes: the record and the field name for `blob`.
#[derive(Clone, Debug)]
pub struct BlobSample {
    /// The record.
    pub record: String,
    /// The field name.
    pub field: String,
}

/// A command that places a record by its neighbours: `args` are the other required arguments (for example the column).
#[derive(Clone, Debug)]
pub struct Ordered {
    /// The contract key of the move command.
    pub command: String,
    /// The form to read the order from.
    pub form: String,
    /// The record that moves.
    pub record: String,
    /// The record it is placed next to (it must exist and differ from `record`).
    pub neighbour: String,
    /// The other required arguments.
    pub args: Vec<(String, String)>,
}

/// A declared form: key `name@x.y.z`, the scope to read it with (empty = all) and the field names (dotted paths) its records may carry.
#[derive(Clone, Debug)]
pub struct DeclaredForm {
    /// `name@x.y.z`.
    pub key: String,
    /// The scope the suite reads with.
    pub scope: String,
    /// The field names of the module.
    pub fields: Vec<String>,
}

/// On what a command works.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandKind {
    /// On one record (listed in `RecordView.may`).
    #[default]
    Record,
    /// On the set (listed in `RecordPage.may`).
    Set,
}

/// The art of a parameter, as `commands.json` writes it (`"type"`): the one list of arts of `forms.txt` ([`fs_interfaces::forms::Art`]; `Art::allowed_basics()` gives the basic types that may fill it).
///
/// Pattern: Value Object – wraps the existing [`Art`] and adds one open case, so a new word in a module never breaks an old reader.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParamKind {
    /// A word of the art list.
    Art(Art),
    /// Any other word; kept as written, never refused.
    Other(String),
}

impl ParamKind {
    /// Reads the word of `"type"` through [`Art::parse`]; an unknown word becomes [`ParamKind::Other`].
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        Art::parse(word).map_or_else(|| Self::Other(word.to_owned()), Self::Art)
    }
}

/// One answer of a choice parameter: the value that goes to the command and the word id of its label.
///
/// Pattern: Value Object – one entry of `choices` in `commands.json` (same idea as `choices` of `fields-in-groups@1.0.0`, JSON Schema `enum`; here with a word for each value).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    /// The text that goes to the command.
    pub value: String,
    /// The word id (MF2) of the label the dialog shows.
    pub label: String,
}

/// One parameter of a command; `required` must be given.
///
/// Pattern: Value Object – one declared field of a command; `kind` is the art the dialog draws (`None` = the module did not say). The dialog fields `min`, `max`, `choices`, `group`, `hint`, `default`, `repeats` and `order` are optional and only appended; build a literal with `..Default::default()`.
#[derive(Clone, Debug, Default)]
pub struct Param {
    /// The field name.
    pub name: String,
    /// Must be given.
    pub required: bool,
    /// The art of the field (`"type"` in `commands.json`); `None` when not declared.
    pub kind: Option<ParamKind>,
    /// The lowest allowed value (`min`, JSON Schema `minimum`, as in `forms.txt`): for a number art the value itself, for a text art the length in characters; `None` = no limit.
    pub min: Option<f64>,
    /// The highest allowed value (`max`, JSON Schema `maximum`): same meaning as `min`; `None` = no limit.
    pub max: Option<f64>,
    /// The answers to pick from (`choices`); empty = free input. The order is the order in the dialog.
    pub choices: Vec<Choice>,
    /// The word id (MF2) of the group title in the dialog; parameters with the same value form one group, the order of `params` is the order in the dialog.
    pub group: Option<String>,
    /// The word id (MF2) of the text of the field (`hint`); `None` when not declared.
    pub hint: Option<String>,
    /// The preset answers (`default`, JSON Schema `default`, as in `fields-in-groups@1.0.0`); empty = none. A list because a repeating field (`repeats`) may start with several values; a single text or number in the file is read as one value. Several values with `repeats = false`: the host decides (open); the reader keeps all.
    pub default: Vec<String>,
    /// The field takes several values (`repeats`, the rule "repeated value" of `single-record@1.2.0`: several e-mails, phones); each value goes to the command as its own argument of the same name. `false` when not declared.
    pub repeats: bool,
    /// The place of the field (`order`, the channel of `fields-in-groups@1.0.0`); `None` = not declared, then the order of `params` counts. A number, not a whole number: `forms.txt` says the place is never an integer (so a field can be put between two others); `3` and `1.5` both read.
    pub order: Option<f64>,
}

/// A declared command by its contract key (`card.move`, not the host id).
///
/// Pattern: Value Object – what a module says about one command (key, on what, fields, title, access, revert, alternatives). The fields after `params` are optional and only appended; build a literal with `..Default::default()`.
#[derive(Clone, Debug, Default)]
pub struct DeclaredCommand {
    /// The contract key.
    pub key: String,
    /// The word id (MF2, e.g. `person.cmd.profile-create`) of the title for menu and dialog (`"label"` in `commands.json`); `None` when not declared.
    pub label: Option<String>,
    /// Record or set.
    pub kind: CommandKind,
    /// Its parameters.
    pub params: Vec<Param>,
    /// What the command does to the data (`"access"` in `commands.json`); `None` when not declared. [`Access::Delete`] is the destructive one for the host.
    pub access: Option<Access>,
    /// The key of the command that takes this one back (`"revert"`, e.g. `task.restore`); `None` = it cannot be taken back, so the host asks before it fires; with a key the host fires and offers "undo".
    pub revert: Option<String>,
    /// Alternatives among the parameters (`"one_of"`: `[["record","id"]]`): from each inner list at least one name must be given. Those names are then not counted as required one by one. Empty = none.
    pub one_of: Vec<Vec<String>>,
}

/// What a command does to the data, as `commands.json` writes it (`"access"`).
///
/// Pattern: Value Object – the closed words of the files (`read`, `write`, `delete`) plus one open case, so a new word never breaks an old reader (same shape as [`ParamKind`]).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Access {
    /// Only reads.
    Read,
    /// Creates or changes.
    Write,
    /// Removes; the host treats it as destructive.
    Delete,
    /// Any other word; kept as written, never refused.
    Other(String),
}

impl Access {
    /// Reads the word of `"access"`; an unknown word becomes [`Access::Other`].
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        match word {
            "read" => Self::Read,
            "write" => Self::Write,
            "delete" => Self::Delete,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// What a read must show after a sample ran.
#[derive(Clone, Debug)]
pub enum Verify {
    /// Nothing to read back.
    None,
    /// The record (`None` = the one named in `result.record`) carries `text` at `path` in the form `form`.
    Value {
        form: String,
        record: Option<String>,
        path: String,
        text: String,
    },
    /// The record is gone from the form.
    Gone { form: String, record: String },
}

/// One valid call and its effect.
#[derive(Clone, Debug)]
pub struct Sample {
    /// The contract key.
    pub command: String,
    /// The record (empty for a set command).
    pub record: String,
    /// The arguments by field name.
    pub args: Vec<(String, String)>,
    /// `true`: `result.record` must be set (not for a delete).
    pub makes_record: bool,
    /// The read-back.
    pub verify: Verify,
}

/// A create command called WITHOUT `lane`. Rule: exactly ONE board = that board (`accepted`); no or several boards = `bad-arguments` 400 with a
/// text for people, never a silent guess.
#[derive(Clone, Debug)]
pub struct LaneCase {
    /// The contract key of the create command.
    pub command: String,
    /// The arguments (no `lane`).
    pub args: Vec<(String, String)>,
    /// `true`: the service has exactly one board, the create is done. `false`: none or several, it is refused.
    pub accepted: bool,
}

/// What a value field carries; each kind names its standard (JSCalendar = RFC 8984).
///
/// Pattern: Strategy (each kind is one check of one standard; rule 22 picks it by the kind). Appended only: `#[non_exhaustive]`, so a match outside this crate needs a fail-closed wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueKind {
    /// Free text (`description`, RFC 8984 section 4.2.2): not empty.
    Description,
    /// `color` (RFC 8984 section 4.2.11): a CSS3 colour name or `#rgb` / `#rrggbb`.
    Color,
    /// `estimatedDuration` (RFC 8984 sections 5.2.3 and 1.4.6): an ISO 8601 duration such as `PT1H`.
    Estimated,
    /// The WIP limit of a column (no standard): a whole number of at least 1; no limit = no value.
    ColumnLimit,
    /// `priority` (RFC 8984 section 4.4.1): an integer 0 to 9.
    Priority,
    /// `progress` (RFC 8984 section 5.2.5): one of `needs-action`, `in-process`, `completed`, `failed`, `cancelled`, as written (lower case), or a vendor word `<domain>:<name>`.
    State,
    /// `timeZone` (RFC 8984 section 4.7.1): an IANA time zone name such as `Europe/Berlin`; no custom `/...` id.
    TimeZone,
    /// A person as reference (an IRI, RFC 3987: `scheme:rest`). The ONLY kind whose value may repeat at one card (one value per person).
    Assignee,
}

impl ValueKind {
    /// Whether one card may carry several values of this kind (only the assignee: one value per person).
    #[must_use]
    pub fn repeats(self) -> bool {
        matches!(self, Self::Assignee)
    }
}

/// One field with a value of a standard: the form, the path of the field and the kind.
#[derive(Clone, Debug)]
pub struct ValueField {
    /// `name@x.y.z`.
    pub form: String,
    /// The field name of the module.
    pub path: String,
    /// What it carries.
    pub kind: ValueKind,
}
