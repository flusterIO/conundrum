# Conundrum

> If you want to see this language in action, checkout any of the articles in the [Fluster blog](https://flusterapp.com/blog) or the [Fluster application](https://apps.apple.com/us/app/fluster-academic-note-taking/id6782389505?mt=12) itself.

![Screenshot](./docs/doc_assets/mockups/ipad/mockups/welcome_splitview.png)

|                                                                                      |                                                                                         |
| ------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------- |
| ![Orbits & precession](./docs/doc_assets/mockups/ipad/mockups/welcome_splitview.png) | ![Minkowski interval](./docs/doc_assets/mockups/mac/mockups/mac_docs_example-front.png) |
| **iPad:** A simple note demonstrating some components on iPad                        | **Mac:** The embedded documentation shown on MacOS (Fluster)                            |

Conundrum is a modular toolkit for writing, structuring, and working with knowledge. It combines a language for rich documents with Rust libraries, data and search tools, developer interfaces, and a desktop dashboard. It began as part of Fluster and is now developed as an independent project.

The project aims to make knowledge useful to both people and software: documents can contain structured entities and relationships, and applications can parse, render, query, and extend them.

## Repository contents

| Path                                                       | Contents                                                                   |
| ---------------------------------------------------------- | -------------------------------------------------------------------------- |
| `packages/rust/conundrum`                                  | Core Conundrum language, parsing, and rendering library (`conundrum_lang`) |
| `packages/rust/conundrum_db`                               | Data models, local database, and search functionality                      |
| `packages/rust/conundrum_server_rs`                        | Server and tool integrations                                               |
| `packages/rust/conundrum_cli`                              | Command line application (`cdrm`)                                          |
| `packages/rust/conundrum_config`, `conundrum_fs`           | Configuration and filesystem libraries                                     |
| `packages/rust/conundrum_macros`, `conundrum_macro_traits` | Procedural macros and their shared traits                                  |
| `packages/rust/conundrum_tools`                            | Reusable MCP tool definitions and integrations                             |
| `packages/rust/conundrum_lsp`                              | Language Server Protocol support                                           |
| `packages/rust/wasm/conundrum_wasm`                        | WebAssembly bindings                                                       |
| `packages/typescript`                                      | TypeScript API, web assets, and web components                             |
| `packages/swift/conundrum_swift`                           | Swift bindings                                                             |
| `packages/python/conundrum_py`                             | Python bindings                                                            |
| `apps/conundrum_dashboard`                                 | Tauri desktop dashboard                                                    |

The workspace manifest is `cargo.toml` at the repository root.

## Requirements

- Rust toolchain compatible with Rust 1.94 and edition 2024
- `just` to use the repository shortcuts
- Node.js and pnpm for the TypeScript and WebAssembly packages
- Platform-specific native dependencies for database, dashboard, and Swift builds

Some packages build on native libraries and may need extra system dependencies. The dashboard and Swift bindings also require their platform toolchains.

## Getting started

Check the Rust workspace and build the core language crate from the repository root:

```sh
cargo check --workspace
cargo build -p conundrum_lang
```

Useful shortcuts are available through `just`:

```sh
just --list
just fmt
just check
just test
just build-core
```

To build an individual JavaScript package, run its script from that package's directory. For example:

```sh
cd packages/typescript/conundrum_ts
pnpm build
```

The Rust packages can also be checked individually, for example:

```sh
cargo check -p conundrum_lang
cargo check -p conundrum_tools
```

## Using Conundrum

The core Rust library is published as [`conundrum_lang`](https://crates.io/crates/conundrum_lang). The CLI package provides the `cdrm` executable. See the README in each package directory for package-specific guidance and current capabilities.

## Contributing

Changes to Rust packages should preserve the workspace boundaries and WebAssembly compatibility of the core language crate. Database-specific functionality belongs in `conundrum_db`; server transport and registration belong in `conundrum_server_rs`; reusable MCP tool behavior belongs in `conundrum_tools`.

## License

Conundrum is distributed under the [World-Changing Technology License](LICENSE.md). Review the license terms before using or redistributing the project.
