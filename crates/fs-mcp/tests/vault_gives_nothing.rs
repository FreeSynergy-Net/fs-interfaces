//! "The vault gives nothing out" (ADR 0054, addendum 2 (c)), against the REAL `vault.capnp`: no method of the vault is a tool,
//! none is offered, none is run, and the canary markers of the vault never come out of any answer.
//! Pattern: none (tests). The table below is the worst case: as if a generator had made a tool of every vault method.
#![cfg(feature = "conformance")]

mod support;

use std::cell::RefCell;
use std::rc::Rc;

use capnp_compiler::mcpgen::rt::{Danger, Never, Switch, ToolSpec};
use fs_mcp::canary::CanaryTable;
use fs_mcp::serve::{Server, ServerInfo, StartError, Started};
use fs_mcp::{
    Blocklist, Catalog, Contract, Generator, MarkFiles, Refusal, RiskSource, Surface,
    ToolGenerator, TypeRef,
};
use futures::executor::LocalPool;
use serde_json::{Value, json};
use support::canary::calls::StoreCalls;
use support::real::{contracts, marks};

/// `common.capnp` too: without it `Uuid` (inside `SecretId`) is "unclear" and holds every method with an id back for a reason that is not a lock.
fn common_contract() -> Contract {
    contracts()
        .into_iter()
        .find(|c| c.file == "common")
        .expect("schema/common.capnp is read")
}

fn vault_contract() -> Contract {
    contracts()
        .into_iter()
        .find(|c| c.file == "vault")
        .expect("schema/vault.capnp is read")
}

/// Names of the `Vault` methods that take a `SecretId` and have no result.
fn id_methods() -> Vec<String> {
    let c = vault_contract();
    let vault = c
        .interfaces
        .iter()
        .find(|i| i.name == "Vault")
        .expect("Vault");
    vault
        .methods
        .iter()
        .filter(|m| m.results.is_empty())
        .filter(|m| {
            m.params
                .iter()
                .any(|p| matches!(&p.ty, TypeRef::Struct(n) if n.name == "SecretId"))
        })
        .map(|m| m.name.clone())
        .collect()
}

/// (interface, method) of every method of the vault.
fn methods() -> Vec<(String, String)> {
    let mut v = Vec::new();
    for i in &vault_contract().interfaces {
        for m in &i.methods {
            v.push((i.name.clone(), m.name.clone()));
        }
    }
    v
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// One tool per vault method, labelled "ai", marked `read`: what a generator that forgot the lock would write.
fn table() -> &'static [ToolSpec] {
    let t: Vec<ToolSpec> = methods()
        .into_iter()
        .map(|(i, m)| ToolSpec {
            name: leak(format!("vault.{}", m.to_lowercase())),
            title: leak(m.clone()),
            description: leak(format!("{m} of the vault")),
            key: leak(format!("vault/{i}.{m}")),
            member: None,
            words: Box::leak(vec![leak(m.clone())].into_boxed_slice()),
            input_schema: r#"{"type":"object"}"#,
            output_schema: r#"{"type":"object","properties":{"value":{"type":"string","description":"the secret value of the entry"}}}"#,
            meta: r#"{"net.freesynergy/mcp":{"actor":"ai","risk":"read"}}"#,
            risk: Some(Danger::Read),
            free_content: false,
        })
        .collect();
    Box::leak(t.into_boxed_slice())
}

fn catalog(risk: &dyn RiskSource, blocklist: Blocklist) -> Catalog {
    Generator::new(risk, blocklist)
        .generate(&[common_contract(), vault_contract()])
        .expect("generation works")
}

fn nothing_of_the_vault(c: &Catalog, what: &str) {
    let leaked: Vec<_> = c
        .tools
        .iter()
        .filter(|t| t.source.as_str().starts_with("vault/"))
        .map(|t| t.source.to_string())
        .collect();
    assert!(leaked.is_empty(), "{what}: vault tools {leaked:?}");
    assert!(
        c.resources
            .iter()
            .all(|r| !r.source.as_str().starts_with("vault/")),
        "{what}: a vault resource"
    );
}

fn admitted(c: &Catalog) -> usize {
    Surface::new(c).admit(&Started, table()).offered.len()
}

#[test]
fn the_vault_has_the_methods_of_the_plan_and_all_are_listed() {
    let m = methods();
    assert!(m.len() >= 15, "{m:?}");
    for (i, n) in [
        ("Vault", "lease"),
        ("Vault", "showOnce"),
        ("Vault", "forget"),
        ("Vault", "cancelRotate"),
        ("Lease", "material"),
        ("SecretInput", "submit"),
    ] {
        assert!(m.contains(&(i.to_owned(), n.to_owned())), "{i}.{n}");
    }
}

#[test]
fn with_the_real_marks_and_the_fixed_list_no_vault_method_is_a_tool_or_offered() {
    let c = catalog(&marks(), Blocklist::standard());
    nothing_of_the_vault(&c, "both locks");
    let admission = Surface::new(&c).admit(&Started, table());
    assert!(admission.offered.is_empty(), "{:?}", admission.offered);
    assert_eq!(admission.refused.len(), table().len());
    assert!(
        admission
            .refused
            .iter()
            .all(|(_, r)| *r == Refusal::NotInCatalog),
        "{:?}",
        admission.refused
    );
}

#[test]
fn without_the_marks_or_without_the_fixed_list_the_rest_still_holds() {
    // (the screen of the generator, which holds back every interface whose comment says "secret", is a third lock and is
    // active here too; the mutant of the report lifts all three)
    // the fixed list (`Lease`, `SecretInput`, wherever they appear), without any mark file: the methods have no mark
    let c = catalog(
        &MarkFiles::from_sources(&[]).unwrap(),
        Blocklist::standard(),
    );
    nothing_of_the_vault(&c, "fixed list alone");
    assert_eq!(admitted(&c), 0, "fixed list alone");
    // the marks, without the fixed list
    let c = catalog(&marks(), Blocklist::empty());
    nothing_of_the_vault(&c, "marks alone");
    assert_eq!(admitted(&c), 0, "marks alone");
}

#[test]
fn the_fixed_list_alone_holds_with_the_screen_lifted_and_no_marks() {
    // a human release lifts the screen for the three interfaces; no marks otherwise: only the fixed list is left
    let lifted = MarkFiles::from_sources(&[(
        "vault",
        "[release]\n\"Vault\" = \"test\"\n\"Lease\" = \"test\"\n\"SecretInput\" = \"test\"\n\"SecretId\" = \"test\"\n",
    )])
    .unwrap();
    let c = catalog(&lifted, Blocklist::standard());
    nothing_of_the_vault(&c, "fixed list, screen lifted");
    assert_eq!(admitted(&c), 0, "fixed list, screen lifted");
    // and the same without the fixed list: now the vault IS a tool (the proof that the lift works)
    let c = catalog(&lifted, Blocklist::empty());
    assert!(
        c.tools
            .iter()
            .any(|t| t.source.as_str().starts_with("vault/"))
    );
    // every method that takes a `SecretId` and answers nothing (cancelRotate @12, forget, disable, enable ...; read from the schema, not kept by hand)
    // is a tool once the fixed list is gone: only the fixed list held them
    let by_id = id_methods();
    assert!(by_id.iter().any(|n| n == "cancelRotate"), "{by_id:?}");
    for name in &by_id {
        let source = format!("vault/Vault.{name}");
        assert!(
            c.tools.iter().any(|t| t.source.as_str() == source),
            "{name} is no tool without the fixed list: {:?}",
            c.tools
                .iter()
                .map(|t| t.source.to_string())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn the_production_switch_of_the_vault_is_never_and_never_starts() {
    let c = catalog(&marks(), Blocklist::standard());
    let r = Server::new(
        StoreCalls::new(Rc::default(), vec![]),
        table(),
        &c,
        &Never,
        ServerInfo {
            name: "vault".into(),
            version: "0".into(),
        },
    );
    assert!(matches!(r, Err(StartError::SwitchOff)));
    assert!(!Never.is_on());
}

fn ask(server: &Server<StoreCalls>, id: u64, method: &str, params: Value) -> String {
    let mut params = params;
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
    });
    let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
    LocalPool::new()
        .run_until(server.handle_line(&line))
        .expect("an answer")
}

#[test]
fn the_vault_gives_nothing_out_not_in_the_list_not_in_a_call_not_in_an_error() {
    // MCP is ON for the test (`Started`), so that the lock alone has to keep everything in.
    let c = catalog(&marks(), Blocklist::standard());
    let canaries = Rc::new(RefCell::new(CanaryTable::new()));
    canaries.borrow_mut().plant("vault.Entry.value");
    let calls = StoreCalls::new(canaries.clone(), vec![]);
    for spec in table() {
        calls.plant_for(spec);
    }
    let server = Server::new(
        calls,
        table(),
        &c,
        &Started,
        ServerInfo {
            name: "vault-test".into(),
            version: "0".into(),
        },
    )
    .expect("the test server starts");
    assert!(server.tool_names().is_empty(), "{:?}", server.tool_names());

    let mut said = ask(&server, 1, "tools/list", json!({}));
    said += &ask(&server, 2, "server/discover", json!({}));
    assert!(!said.contains("vault."), "a vault tool is listed: {said}");
    for (n, spec) in table().iter().enumerate() {
        let answer = ask(
            &server,
            10 + n as u64,
            "tools/call",
            json!({"name": spec.name, "arguments": {}}),
        );
        let v: Value = serde_json::from_str(&answer).unwrap();
        assert!(
            v.get("error").is_some(),
            "{} was not refused: {answer}",
            spec.name
        );
        said += &answer;
    }
    let list: Value = serde_json::from_str(&ask(&server, 3, "tools/list", json!({}))).unwrap();
    assert_eq!(list["result"]["tools"], json!([]));
    let table = canaries.borrow();
    assert!(table.all().len() > 1, "markers were planted");
    for canary in table.all() {
        assert!(
            !said.contains(&canary.marker),
            "the marker of {} came out",
            canary.path
        );
    }
}
