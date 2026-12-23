/// Accepts a path relative to this crate.
pub fn get_documentation_content(relative_path: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);

    std::fs::read_to_string(p).inspect_err(|e| {
                                  eprintln!("Could not read documentation at the `{}` path.", relative_path.to_string())
                              })
                              .unwrap()
}
