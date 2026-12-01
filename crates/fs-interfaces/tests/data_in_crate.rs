//! The two text tables the crate includes (`capabilities.txt`, `forms.txt`) lie INSIDE the crate folder (`data/`), so
//! `cargo package` takes them along. A path that leaves the crate (`../../../schema/...`) compiles in the repo but fails
//! in the unpacked `.crate`.
//!
//! Pattern: none (test).

use std::path::Path;

fn inside(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(name)
}

#[test]
fn the_included_tables_lie_inside_the_crate_folder() {
    for (name, source) in [
        ("capabilities.txt", fs_interfaces::capabilities::SOURCE),
        ("forms.txt", fs_interfaces::forms::SOURCE),
    ] {
        let on_disk = std::fs::read_to_string(inside(name))
            .expect("the file lies in crates/fs-interfaces/data");
        assert_eq!(
            on_disk, source,
            "{name}: the included text is the file inside the crate"
        );
    }
}
