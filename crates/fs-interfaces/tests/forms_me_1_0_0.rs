//! `me@1.0.0` is appended: the anchor of the installation (`id`, `type`) and the optional command `create` (`me.create`).
//! Pattern: Projection – the catalog names the channels in standard values; the module maps its fields onto them.

use fs_interfaces::forms::{self, Art};

#[test]
fn me_has_its_four_channels() {
    let me = forms::find_key("me@1.0.0").expect("me@1.0.0 is in the catalog");
    assert_eq!(me.channels.len(), 4);
    for name in ["records", "id", "type"] {
        let c = me.channel(name).unwrap();
        assert!(c.required, "{name}");
        assert_eq!((c.count.min, c.count.max), (1, Some(1)), "{name}");
    }
    assert_eq!(me.channel("id").unwrap().arts, [Art::Reference]);
    let create = me.channel("create").unwrap();
    assert!(!create.required);
    assert_eq!(create.arts, [Art::Command]);
    assert_eq!((create.count.min, create.count.max), (0, Some(1)));
}
