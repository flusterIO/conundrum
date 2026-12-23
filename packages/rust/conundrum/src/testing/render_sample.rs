use std::{fs, path::Path};

/// Writes the page to `test_output.html` in this crate, which git ignores.
pub fn write_test_sandbox_output_for_dev(content: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_output.html");
    fs::write(path, content).expect("Failed to write test output");
}
