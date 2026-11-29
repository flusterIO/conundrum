set dotenv-load
set dotenv-path := ".env.local"

workspace := justfile_directory()

# List available commands.
default:
    @just --list

# Format Rust code in the workspace.
fmt:
    cargo fmt --all

# Check every Rust package in the workspace.
check:
    cargo check --workspace

# Run the workspace Rust tests.
test:
    cargo test --workspace

# Build the Conundrum core crate and its local web assets.
build-core:
    cargo build -p conundrum_lang

# Build the Conundrum WebAssembly package.
build-wasm:
    cd {{workspace}}/packages/rust/wasm/conundrum_wasm && pnpm build

# Build the TypeScript package.
build-typescript:
    cd {{workspace}}/packages/typescript/conundrum_ts && pnpm build

post_codegen_cleanup:
    tsx {{justfile_directory()}}/scripts/post_codegen_cleanup/post_codegen_cleanup.ts


clear_macos_database:
	trash "/Users/bigsexy/Library/Containers/com.fluster.flusterdesktop/Data/Library/Application Support/default.store"

# Generate package documentation from the workspace sources.
docs:
    cargo run -p conundrum_docgen

# Publish a Rust crate after checking its package metadata and dependencies.
publish crate:
    cargo publish --locked -p {{crate}}
