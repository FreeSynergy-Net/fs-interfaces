//! `Invocation::canonical` (the request fingerprint input) and `Refusal::step_reused`.

use fs_interfaces::module::{Invocation, Refusal, StepRef, Value};

fn base() -> Invocation {
    let mut c = Invocation::default();
    c.command = "card.move".into();
    c.record = Some("r1".into());
    c.args = vec![Value::new("a", "1"), Value::new("b", "2")];
    c.expect = Some("rev1".into());
    c
}

#[test]
fn argument_order_and_step_change_nothing() {
    let mut other = base();
    other.args.reverse();
    other.step = Some(StepRef::new("run", "s1"));
    assert_eq!(base().canonical(), other.canonical());
}

#[test]
fn each_asked_part_changes_it() {
    let b = base().canonical();
    let mut c = base();
    c.command = "card.copy".into();
    assert_ne!(b, c.canonical());
    let mut c = base();
    c.record = Some("r2".into());
    assert_ne!(b, c.canonical());
    let mut c = base();
    c.record = None;
    assert_ne!(b, c.canonical());
    let mut c = base();
    c.args[0] = Value::new("a", "9");
    assert_ne!(b, c.canonical());
    let mut c = base();
    c.expect = Some("rev2".into());
    assert_ne!(b, c.canonical());
    let mut c = base();
    c.expect = None;
    assert_ne!(b, c.canonical());
}

#[test]
fn length_prefix_separates_neighbours() {
    let mut x = Invocation::default();
    x.args = vec![Value::new("ab", "c")];
    let mut y = Invocation::default();
    y.args = vec![Value::new("a", "bc")];
    assert_ne!(x.canonical(), y.canonical());
}

#[test]
fn step_reused_is_422() {
    let r = Refusal::step_reused("run/s1");
    assert_eq!(
        (r.kind.as_str(), r.status, r.detail.as_str()),
        ("step-reused", 422, "run/s1")
    );
}
