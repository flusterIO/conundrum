# Conundrum in Helix

`just install-helix` (repo root) sets up your own Helix for `.cdrm` notes:

- **Highlighting**: the `tree-sitter-conundrum` grammar and its queries, with Rhai injected into
  `<Logic>` blocks and arrow-function properties (`y={(x) => sin(x) / x}`).
- **Snippets**: served as completions by `conundrum-lsp` (packages/rust/conundrum_lsp). They're the
  same snippets, with the same `context` / `inside` / `outside` rules, as Fluster's editor.

The config goes between marker comments in `~/.config/helix/languages.toml`; running the recipe
again replaces it. `just sync-helix-assets` refreshes the snippets and `queries/rhai` from Fluster,
which is where they're maintained.

## Publishing

Helix has no extension system, so "publishing" means making these pieces installable without this
repo:

1. Publish `tree-sitter-conundrum` (its own git repo, or a subpath Helix can fetch) and
   `conundrum-lsp` (`cargo install conundrum_lsp`).
2. Upstream a language entry to Helix: a `languages.toml` entry pointing at the grammar's git repo
   and revision, `runtime/queries/conundrum/*.scm`, and `conundrum-lsp` as its language server.
   Rhai would need its own upstream entry (grammar + `queries/rhai`) for the injections to work.
