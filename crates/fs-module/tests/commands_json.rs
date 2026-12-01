//! `read_commands`: `label` and `"type"` are read; the old format (neither) stays valid; an unknown art is kept.

use fs_interfaces::forms::Art;
use fs_module::{Access, Choice, CommandKind, ParamKind, read_commands};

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

#[test]
fn dialog_fields_min_max_choices_group_hint_are_read() {
    let json = r#"{ "commands": [ { "capability": "task.edit", "params": [
      { "path": "percentComplete", "type": "number", "min": 0, "max": 100, "group": "planning.group.progress", "hint": "planning.help.percent" },
      { "path": "priority", "type": "number", "min": 1, "max": 9.5 },
      { "path": "state", "type": "text", "choices": [
          { "value": "needs-action", "label": "planning.state.todo" },
          { "value": "completed", "label": "planning.state.done" } ] } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params;
    assert_eq!(p[0].min, Some(0.0));
    assert_eq!(p[0].max, Some(100.0));
    assert_eq!(p[0].group.as_deref(), Some("planning.group.progress"));
    assert_eq!(p[0].hint.as_deref(), Some("planning.help.percent"));
    assert_eq!((p[1].min, p[1].max), (Some(1.0), Some(9.5)));
    assert_eq!(
        p[2].choices,
        vec![
            Choice {
                value: "needs-action".into(),
                label: "planning.state.todo".into()
            },
            Choice {
                value: "completed".into(),
                label: "planning.state.done".into()
            },
        ]
    );
}

#[test]
fn missing_dialog_fields_are_none_or_empty() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [ { "path": "x", "type": "text" } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params[0];
    assert_eq!((p.min, p.max), (None, None));
    assert_eq!(p.choices.len(), 0);
    assert_eq!((p.group.as_deref(), p.hint.as_deref()), (None, None));
}

#[test]
fn a_broken_type_of_a_dialog_field_is_read_as_missing_without_panic() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [
      { "path": "n", "min": "zero", "max": [1], "group": 7, "hint": {"a": 1}, "choices": "yes" },
      { "path": "c", "choices": [ 5, { "value": "ok" }, { "label": "l" }, { "value": "v", "label": "l" } ] } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params;
    assert_eq!(
        (
            p[0].min,
            p[0].max,
            p[0].group.as_deref(),
            p[0].hint.as_deref()
        ),
        (None, None, None, None)
    );
    assert_eq!(p[0].choices.len(), 0);
    assert_eq!(p[1].choices.len(), 1);
    assert_eq!(p[1].choices[0].value, "v");
}

// Test data: 1:1 copies of `catalog/commands.json` of the module repos: person main 8d7a0341, planning main cfac3888.
#[test]
fn the_current_commands_json_of_person_and_planning_still_read_unchanged() {
    for text in [
        include_str!("data/person-commands.json"),
        include_str!("data/planning-commands.json"),
    ] {
        let v: serde_json::Value = serde_json::from_str(text).unwrap();
        let declared = v["commands"].as_array().unwrap().len();
        let c = read_commands(text, set).unwrap();
        assert_eq!(c.len(), declared);
        assert!(!c.is_empty());
        for (cmd, raw) in c.iter().zip(v["commands"].as_array().unwrap()) {
            // a `hint` at a parameter must not be there in the old files (or the check below would hide a read)
            let raw_params = raw["params"].as_array().map_or(0, Vec::len);
            assert_eq!(cmd.params.len(), raw_params, "{}", cmd.key);
            assert!(cmd.revert.is_none() && cmd.one_of.is_empty(), "{}", cmd.key);
            for p in &cmd.params {
                // nothing of the new fields appears in the old files
                assert!(
                    p.min.is_none() && p.max.is_none() && p.choices.is_empty(),
                    "{}",
                    cmd.key
                );
                assert!(p.group.is_none() && p.hint.is_none(), "{}", cmd.key);
                assert!(
                    p.default.is_empty() && !p.repeats && p.order.is_none(),
                    "{}",
                    cmd.key
                );
            }
        }
    }
}

#[test]
fn the_person_commands_carry_real_parameters_and_read_with_their_art() {
    let c = read_commands(include_str!("data/person-commands.json"), set).unwrap();
    for key in ["person.profile.create", "person.update", "person.delete"] {
        let cmd = c
            .iter()
            .find(|c| c.key == key)
            .unwrap_or_else(|| panic!("{key} missing"));
        assert!(!cmd.params.is_empty(), "{key} has params");
        assert!(cmd.params.iter().all(|p| !p.name.is_empty()));
    }
}

#[test]
fn access_is_read_from_the_real_files_and_delete_is_the_destructive_one() {
    let person = read_commands(include_str!("data/person-commands.json"), set).unwrap();
    let planning = read_commands(include_str!("data/planning-commands.json"), set).unwrap();
    let access = |list: &[fs_module::DeclaredCommand], key: &str| {
        list.iter().find(|c| c.key == key).unwrap().access.clone()
    };
    assert_eq!(access(&person, "person.delete"), Some(Access::Delete));
    assert_eq!(access(&person, "person.update"), Some(Access::Write));
    assert_eq!(access(&planning, "task.delete"), Some(Access::Delete));
    assert_eq!(access(&planning, "card.move"), Some(Access::Write));
}

#[test]
fn access_revert_one_of_and_the_param_words_are_read() {
    let json = r#"{ "commands": [
      { "capability": "task.delete", "access": "delete", "revert": "task.restore",
        "params": [ { "path": "id", "required": true } ] },
      { "capability": "person.update", "access": "write",
        "one_of": [ ["record", "id"], ["a", 5, "b"], "x", [] ],
        "params": [ { "path": "record" }, { "path": "id" },
          { "path": "email", "type": "text", "repeats": true, "order": 3, "default": ["a@b.c", "d@e.f"] },
          { "path": "n", "default": 7, "order": 1 },
          { "path": "one", "default": "x" } ] },
      { "capability": "x.peek", "access": "read" },
      { "capability": "x.future", "access": "teleport" } ] }"#;
    let c = read_commands(json, set).unwrap();
    assert_eq!(c[0].access, Some(Access::Delete));
    assert_eq!(c[0].revert.as_deref(), Some("task.restore"));
    assert_eq!(c[0].one_of.len(), 0);
    assert_eq!(c[1].access, Some(Access::Write));
    assert_eq!(c[1].revert, None);
    assert_eq!(
        c[1].one_of,
        vec![
            vec!["record".to_owned(), "id".to_owned()],
            vec!["a".to_owned(), "b".to_owned()]
        ]
    );
    let p = &c[1].params;
    assert!(p[0].default.is_empty() && !p[0].repeats && p[0].order.is_none());
    assert!(p[2].repeats);
    assert_eq!(p[2].order, Some(3.0));
    assert_eq!(p[2].default, vec!["a@b.c", "d@e.f"]);
    assert_eq!(
        (p[3].default.clone(), p[3].order),
        (vec!["7".to_owned()], Some(1.0))
    );
    assert_eq!(p[4].default, vec!["x"]);
    assert_eq!(c[2].access, Some(Access::Read));
    assert_eq!(c[3].access, Some(Access::Other("teleport".into())));
}

#[test]
fn missing_access_revert_and_one_of_are_none_or_empty() {
    let json = r#"{ "commands": [ { "capability": "a.b" } ] }"#;
    let c = &read_commands(json, set).unwrap()[0];
    assert!(c.access.is_none() && c.revert.is_none() && c.one_of.is_empty());
}

#[test]
fn a_broken_type_of_access_revert_one_of_and_param_words_is_read_as_missing() {
    let json = r#"{ "commands": [ { "capability": "a.b", "access": 3, "revert": ["x"], "one_of": "record",
      "params": [ { "path": "p", "repeats": "yes", "order": "first", "default": {"a": 1} },
                  { "path": "q", "order": 1.5, "default": [1, null, [2], true] } ] } ] }"#;
    let c = &read_commands(json, set).unwrap()[0];
    assert!(c.access.is_none() && c.revert.is_none() && c.one_of.is_empty());
    let p = &c.params;
    assert!(!p[0].repeats && p[0].order.is_none() && p[0].default.is_empty());
    assert_eq!(p[1].order, Some(1.5));
    assert_eq!(p[1].default, vec!["1", "true"]);
}

#[test]
fn param_label_and_command_question_are_read() {
    let json = r#"{ "commands": [ { "capability": "task.delete", "access": "delete",
      "question": "planning.q.task-delete", "label": "planning.cmd.task-delete",
      "params": [ { "path": "title", "label": "planning.task.title", "hint": "planning.hint.title" } ] } ] }"#;
    let c = read_commands(json, set).unwrap();
    assert_eq!(c[0].question.as_deref(), Some("planning.q.task-delete"));
    assert_eq!(c[0].label.as_deref(), Some("planning.cmd.task-delete"));
    assert_eq!(c[0].params[0].label.as_deref(), Some("planning.task.title"));
    assert_eq!(c[0].params[0].hint.as_deref(), Some("planning.hint.title"));
}

#[test]
fn a_question_on_a_param_does_not_count_and_a_label_on_a_command_is_its_title() {
    let json = r#"{ "commands": [ { "capability": "a.b",
      "params": [ { "path": "p", "question": "x.q" } ] } ] }"#;
    let c = read_commands(json, set).unwrap();
    assert_eq!(c[0].question, None);
    assert_eq!(c[0].params[0].label, None);
}

#[test]
fn missing_label_and_question_are_none() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [ { "path": "p" } ] } ] }"#;
    let c = read_commands(json, set).unwrap();
    assert_eq!(c[0].question, None);
    assert_eq!(c[0].params[0].label, None);
}

#[test]
fn a_wrong_type_of_label_and_question_is_read_as_missing_without_panic() {
    let json = r#"{ "commands": [
      { "capability": "a.b", "question": 7, "params": [ { "path": "p", "label": 3 } ] },
      { "capability": "c.d", "question": ["x"], "params": [ { "path": "p", "label": ["y"] } ] } ] }"#;
    let c = read_commands(json, set).unwrap();
    for cmd in &c {
        assert_eq!(cmd.question, None);
        assert_eq!(cmd.params[0].label, None);
    }
}

#[test]
fn context_is_read_kept_and_missing_is_none() {
    let json = r#"{ "commands": [ { "capability": "a.b", "params": [
      { "path": "board", "type": "text", "context": "boards" },
      { "path": "free", "type": "text", "context": "some-future-scope" },
      { "path": "plain", "type": "text" },
      { "path": "wrong", "type": "text", "context": 7 } ] } ] }"#;
    let p = &read_commands(json, set).unwrap()[0].params;
    assert_eq!(p[0].context.as_deref(), Some("boards"));
    assert_eq!(p[1].context.as_deref(), Some("some-future-scope"));
    assert_eq!(p[2].context, None);
    assert_eq!(p[3].context, None, "a wrong type is read as missing");
}

#[test]
fn context_of_the_planning_catalog_round_trips_to_the_same_values() {
    let c = read_commands(include_str!("data/planning-commands.json"), set).unwrap();
    let create = c.iter().find(|c| c.key == "task.create").unwrap();
    let board = create.params.iter().find(|p| p.name == "board").unwrap();
    assert_eq!(board.context.as_deref(), Some("boards"));
    assert!(!board.required);
    // every other parameter of the catalog declares no context
    let others = c
        .iter()
        .flat_map(|c| c.params.iter().map(move |p| (c.key.as_str(), p)))
        .filter(|(k, p)| !(*k == "task.create" && p.name == "board"));
    assert!(others.into_iter().all(|(_, p)| p.context.is_none()));
    // the constructors give the same value as the reader
    let built = fs_module::Param::new("board").with_context("boards");
    assert_eq!(built.name, board.name);
    assert_eq!(built.context, board.context);
    let cmd = fs_module::DeclaredCommand::new("task.create", CommandKind::Set);
    assert_eq!((cmd.key.as_str(), cmd.kind), ("task.create", create.kind));
}
