#!/usr/bin/env bash
# Copies the Helix assets Fluster maintains into this repo, for conundrum-lsp and terminal Helix:
#
#   - Fluster's conundrum_helix/snippets/conundrum{,_math}.json -> packages/rust/conundrum_lsp/snippets
#   - Fluster's helix-runtime/queries/rhai/highlights.scm      -> editors/helix/queries/rhai
#
# (The grammar goes the other way: Fluster's scripts/helix/sync_conundrum_grammar.sh copies it
# from packages/rust/tree_sitter_conundrum.)
#
#   scripts/helix/sync_from_fluster.sh <fluster repo root>
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
fluster="${1:?usage: $0 <fluster repo root>}"
snippets="$fluster/packages/rust/conundrum_helix/snippets"
rhai_query="$fluster/packages/swift/ConundrumEditor/Sources/ConundrumEditor/Resources/helix-runtime/queries/rhai/highlights.scm"

for f in "$snippets/conundrum.json" "$snippets/conundrum_math.json" "$rhai_query"; do
  [ -f "$f" ] || { echo "missing: $f" >&2; exit 1; }
done

cp "$snippets/conundrum.json" "$snippets/conundrum_math.json" "$root/packages/rust/conundrum_lsp/snippets/"
mkdir -p "$root/editors/helix/queries/rhai"
cp "$rhai_query" "$root/editors/helix/queries/rhai/highlights.scm"
echo "Synced snippets and the Rhai highlight query from $fluster"
