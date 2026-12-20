//! `registry.json` is what the CLI reads, so it has to match the source it describes.

use std::path::Path;

#[test]
fn registry_json_is_up_to_date() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let committed = std::fs::read_to_string(root.join("registry.json")).unwrap_or_default();
    assert!(
        committed == runecn_cli::build::generate(&root).unwrap(),
        "registry.json is out of date. Run `cargo run -p runecn-cli -- build`."
    );
}
