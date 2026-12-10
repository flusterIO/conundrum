# tree-sitter-conundrum

A [tree-sitter](https://tree-sitter.github.io/tree-sitter/) grammar for Conundrum, a Rust powered superset of MDX.

```rust
let mut parser = tree_sitter::Parser::new();
parser
    .set_language(&tree_sitter_conundrum::LANGUAGE.into())
    .expect("Error loading the Conundrum grammar");
let tree = parser.parse("# A note\n\n<LinePlot y={(x) => x * x} />\n", None).unwrap();
```

Highlight and injection queries are in `queries/`.
