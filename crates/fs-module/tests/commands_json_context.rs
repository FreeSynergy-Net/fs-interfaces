//! `Param.context` (P1 of the decision "parameter from the context"): read by `read_commands` as a Tolerant Reader (missing or
//! wrong type = `None`, an unknown word kept), the planning catalog declares it on `task.create.board` only, and the
//! constructors give the same value as the reader.
//!
//! Pattern: none (test).

use fs_module::{CommandKind, read_commands};

fn set(_: &str) -> CommandKind {
    CommandKind::Set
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
