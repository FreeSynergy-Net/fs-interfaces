//! Reads the commands of a `catalog/commands.json` into [`DeclaredCommand`]s: the key, the optional title `label`, and the
//! parameters with their art (`"type"`) and the optional dialog fields `min`, `max`, `choices`, `group`, `hint`.
//!
//! Pattern: Tolerant Reader – only the fields named here are read; every other field (`help`, `access`, `call`, ...) is ignored, a
//! missing `label`, `type`, `min`, `max`, `group` or `hint` is `None`, missing `choices` is empty, an unknown art is
//! [`ParamKind::Other`]. A field of the wrong type (`min` as text, `choices` not a list) is read as missing, like `label` and `type`; a
//! `choices` entry without text `value` and `label` is skipped. An old `commands.json` stays valid.

use crate::fixture::{Choice, CommandKind, DeclaredCommand, Param, ParamKind};
use serde_json::Value;

/// Why a `commands.json` could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandsJsonError {
    /// The text is no JSON.
    Json(String),
    /// A part the reader needs is missing or has the wrong shape (e.g. a command without `capability`).
    Shape(String),
}

impl std::fmt::Display for CommandsJsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(e) => write!(f, "commands.json is no JSON: {e}"),
            Self::Shape(e) => write!(f, "commands.json has the wrong shape: {e}"),
        }
    }
}

impl std::error::Error for CommandsJsonError {}

/// Reads the `commands` of `text`. `commands.json` does not say on what a command works, so `kind_of(key)` does.
///
/// # Errors
/// [`CommandsJsonError`] when the text is no JSON, or a command has no `capability` or a parameter no `path`.
pub fn read_commands(
    text: &str,
    kind_of: impl Fn(&str) -> CommandKind,
) -> Result<Vec<DeclaredCommand>, CommandsJsonError> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| CommandsJsonError::Json(e.to_string()))?;
    let list = root
        .get("commands")
        .and_then(Value::as_array)
        .ok_or_else(|| CommandsJsonError::Shape("no `commands` list".into()))?;
    list.iter()
        .map(|c| {
            let key = c
                .get("capability")
                .and_then(Value::as_str)
                .ok_or_else(|| CommandsJsonError::Shape("a command without `capability`".into()))?;
            let params = match c.get("params").and_then(Value::as_array) {
                Some(ps) => ps
                    .iter()
                    .map(|p| read_param(key, p))
                    .collect::<Result<_, _>>()?,
                None => Vec::new(),
            };
            Ok(DeclaredCommand {
                key: key.to_owned(),
                label: c.get("label").and_then(Value::as_str).map(str::to_owned),
                kind: kind_of(key),
                params,
            })
        })
        .collect()
}

fn read_param(command: &str, p: &Value) -> Result<Param, CommandsJsonError> {
    let name = p.get("path").and_then(Value::as_str).ok_or_else(|| {
        CommandsJsonError::Shape(format!("{command}: a parameter without `path`"))
    })?;
    Ok(Param {
        name: name.to_owned(),
        required: p.get("required").and_then(Value::as_bool).unwrap_or(false),
        kind: p
            .get("type")
            .and_then(Value::as_str)
            .map(ParamKind::from_word),
        min: p.get("min").and_then(Value::as_f64),
        max: p.get("max").and_then(Value::as_f64),
        choices: read_choices(p),
        group: text_of(p, "group"),
        hint: text_of(p, "hint"),
    })
}

fn text_of(p: &Value, key: &str) -> Option<String> {
    p.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// `choices`: a list of `{ "value", "label" }`; no list = empty, an entry without both texts is skipped (never a panic, never an error).
fn read_choices(p: &Value) -> Vec<Choice> {
    p.get("choices")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|c| {
                    Some(Choice {
                        value: text_of(c, "value")?,
                        label: text_of(c, "label")?,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}
