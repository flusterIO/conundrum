//! `conundrum-lsp`: the Conundrum language server, over stdin/stdout.

#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() {
    conundrum_lsp::server::run().await;
}

#[cfg(target_arch = "wasm32")]
fn main() {}
