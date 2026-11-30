//! `read_commands`: `label` and `"type"` are read; the old format (neither) stays valid; an unknown art is kept.

use fs_interfaces::forms::Art;
use fs_module::{CommandKind, ParamKind, read_commands};

fn set(_: &str) -> CommandKind {
    CommandKind::Set
}

#[test]
fn label_and_param_type_are_read() {
    let json = r#"{ "module": "person", "commands": [
      { "capability": "person.profile.create", "call": "FormSource.invoke", "access": "write",
        "label": "person.cmd.profile-create", "unknown-future-field": [1, 2],
        "params": [ { "path": "name", "type": "text", "required": true },
                    { "path": "who", "type": "reference" },
                    { "path": "n", "type": "number" } ],
        "help": { "topic": "x" } } ] }"#;
    let c = read_commands(json, set).unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].key, "person.profile.create");
    assert_eq!(c[0].label.as_deref(), Some("person.cmd.profile-create"));
    assert_eq!(c[0].kind, CommandKind::Set);
    assert_eq!(c[0].params[0].name, "name");
    assert!(c[0].params[0].required);
    assert_eq!(c[0].params[0].kind, Some(ParamKind::Art(Art::Text)));
    assert_eq!(c[0].params[1].kind, Some(ParamKind::Art(Art::Reference)));
    assert!(!c[0].params[1].required);
    assert_eq!(c[0].params[2].kind, Some(ParamKind::Art(Art::Number)));
}

#[test]
fn the_old_format_without_label_and_type_stays_valid() {
    let json = r#"{ "commands": [
      { "capability": "me.create", "params": [] },
      { "capability": "task.edit", "params": [ { "path": "id", "required": true } ] },
      { "capability": "x.noparams" } ] }"#;
    let c = read_commands(json, set).unwrap();
    assert_eq!(c.len(), 3);
    assert!(c.iter().all(|c| c.label.is_none()));
    assert_eq!(c[1].params[0].kind, None);
    assert!(c[1].params[0].required);
    assert!(c[2].params.is_empty());
}

#[test]
fn an_unknown_art_is_kept_as_other_and_known_words_map() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [
      { "path": "p", "type": "gadget" }, { "path": "f", "type": "flag" }, { "path": "t", "type": "time" } ] } ] }"#;
    let c = read_commands(json, set).unwrap();
    assert_eq!(c[0].params[0].kind, Some(ParamKind::Other("gadget".into())));
    assert_eq!(c[0].params[1].kind, Some(ParamKind::Art(Art::Flag)));
    assert_eq!(c[0].params[2].kind, Some(ParamKind::Art(Art::Time)));
}

#[test]
fn broken_input_is_an_error_not_a_panic() {
    assert!(read_commands("nope", set).is_err());
    assert!(read_commands(r#"{ "commands": [ { "params": [] } ] }"#, set).is_err());
}
