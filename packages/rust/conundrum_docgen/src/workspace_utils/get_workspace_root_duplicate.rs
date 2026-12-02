/// The Fluster repository root: `FLUSTER_IOS_ROOT` when set, otherwise the usual checkout
/// beside this one (`~/Desktop/swift/Fluster` next to `~/Desktop/rust/projects/conundrum`).
/// Some generated docs and Swift sources belong to Fluster.
pub(crate) fn get_fluster_root() -> String {
    if let Ok(root) = std::env::var("FLUSTER_IOS_ROOT") {
        if !root.is_empty() {
            return root;
        }
    }
    let conundrum_root = get_workspace_root();
    std::path::Path::new(&conundrum_root).join("../../../swift/Fluster").to_str().unwrap().to_string()
}

pub(crate) fn get_workspace_root() -> String {
    let x = std::env!("CARGO_MANIFEST_DIR");
    let p = std::path::Path::new(x).parent().unwrap().parent().unwrap().parent().unwrap();
    p.to_str().unwrap().to_string()
}
