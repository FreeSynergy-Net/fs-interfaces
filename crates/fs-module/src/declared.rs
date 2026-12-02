//! The declarations a module makes in `catalog/commands.json`: commands, parameters, arts, access.
//!
//! Pattern: Value Object – each type is one plain declared fact (`DeclaredCommand`, `Param`, `Choice`, `ParamKind`, `Access`, `CommandKind`); re-exported from `fixture` and the crate root, so the public paths stay unchanged.
use crate::param_source::ParamSource;
use fs_interfaces::forms::Art;

/// On what a command works.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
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

impl Param {
    /// A parameter with a name; optional, no art, nothing else declared.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// The same parameter, filled by the host from the scope `scope` (see [`Param::context`]).
    #[must_use]
    pub fn with_context(mut self, scope: impl Into<String>) -> Self {
        self.context = Some(scope.into());
        self
    }

    /// The same parameter, with its answers read from `source` (see [`Param::source`]).
    #[must_use]
    pub fn with_source(mut self, source: ParamSource) -> Self {
        self.source = Some(source);
        self
    }
}

/// One parameter of a command; `required` must be given.
///
/// Pattern: Value Object (+ Tolerant Reader in the reader) – one declared field of a command; `context` names the scope the host fills the value from, nearest standard HL7 FHIR SDC `launchContext` + `initialExpression` + `questionnaire-hidden`, deviation: a fixed expression ("the chosen record of this scope") instead of `FHIRPath`, and "hidden" follows from "filled" instead of being declared; `kind` is the art the dialog draws (`None` = the module did not say). The dialog fields `min`, `max`, `choices`, `group`, `label`, `hint`, `default`, `repeats` and `order` are optional and only appended; from outside the crate build it with `new(..)` and set the fields (the struct is `#[non_exhaustive]`, so a new field is never a break).
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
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
    /// The word id (MF2) of the field's name in the dialog (`label`, the channel `label` of `fields-in-groups@1.0.0`, JSON Schema `title`, FHIR `item.text`); `None` = not declared, the host shows `name`.
    pub label: Option<String>,
    /// The word id (MF2) of the text of the field (`hint`); `None` when not declared.
    pub hint: Option<String>,
    /// The preset answers (`default`, JSON Schema `default`, as in `fields-in-groups@1.0.0`); empty = none. A list because a repeating field (`repeats`) may start with several values; a single text or number in the file is read as one value. Several values with `repeats = false`: the host decides (open); the reader keeps all.
    pub default: Vec<String>,
    /// The field takes several values (`repeats`, the rule "repeated value" of `single-record@1.2.0`: several e-mails, phones); each value goes to the command as its own argument of the same name. `false` when not declared.
    pub repeats: bool,
    /// The place of the field (`order`, the channel of `fields-in-groups@1.0.0`); `None` = not declared, then the order of `params` counts. A number, not a whole number: `forms.txt` says the place is never an integer (so a field can be put between two others); `3` and `1.5` both read.
    pub order: Option<f64>,
    /// The scope the host fills the value from (`context`): the name of a scope that a source of the same module carries (`"boards"`, `"calendars"`), the same word as the key in the host's page scope. When the host has the chosen record of that scope, it puts its key here and does not show the field; without a choice (or an unknown word) the field stays visible and `required` counts as declared. The module always checks the value itself (existence, rights); hidden is never a security border. `None` = not declared.
    pub context: Option<String>,
    /// Where the answers come from (`source`, a form of the same module plus a scope template with `{param}` of the same command, see [`ParamSource`]), e.g. the columns of the chosen board. A source that answers wins over static `choices`; without a value for a variable, an error or an empty list the field stays free input. `None` = not declared.
    pub source: Option<ParamSource>,
}

/// A declared command by its contract key (`card.move`, not the host id).
///
/// Pattern: Value Object (+ Tolerant Reader in the reader; deviation: `question` holds a message with one variable, `$name`, which the host fills when it asks) – what a module says about one command (key, on what, fields, title, question, access, revert, alternatives). The fields after `params` are optional and only appended; from outside the crate build it with `new(..)` and set the fields (the struct is `#[non_exhaustive]`, so a new field is never a break).
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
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
    /// The word id (MF2) of the question the host asks before the command runs (`question`), only used when it asks (`access = delete` without `revert`, or `confirm` of the description). One variable: `$name` = the value that names the record (the host fills it); `None` = the host asks with its own words.
    pub question: Option<String>,
    /// Alternatives among the parameters (`"one_of"`: `[["record","id"]]`): from each inner list at least one name must be given. Those names are then not counted as required one by one. Empty = none.
    pub one_of: Vec<Vec<String>>,
}

impl DeclaredCommand {
    /// A command with a key and a kind and nothing else declared.
    pub fn new(key: impl Into<String>, kind: CommandKind) -> Self {
        Self {
            key: key.into(),
            kind,
            ..Self::default()
        }
    }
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
