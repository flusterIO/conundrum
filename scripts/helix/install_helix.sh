#!/usr/bin/env bash
# Installs Conundrum support into your own Helix (the terminal one, not Fluster's):
#
#   1. builds and installs the `conundrum-lsp` language server (snippet completions)
#   2. links runtime/queries/conundrum and runtime/queries/rhai to this repo's queries
#   3. writes the conundrum + rhai language and grammar config into languages.toml, between
#      marker comments, so re-running replaces it instead of adding a second copy
#   4. builds the grammars (`hx --grammar build`)
#
#   scripts/helix/install_helix.sh          # HELIX_CONFIG_DIR=… to use another config folder
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
config="${HELIX_CONFIG_DIR:-$HOME/.config/helix}"
queries="$config/runtime/queries"

echo "==> Installing conundrum-lsp"
cargo install --path "$root/packages/rust/conundrum_lsp" --bin conundrum-lsp
if ! command -v conundrum-lsp >/dev/null 2>&1; then
  echo "warning: conundrum-lsp isn't on your PATH (cargo installs to ~/.cargo/bin)" >&2
fi

echo "==> Linking queries into $queries"
mkdir -p "$queries"
link() {
  local target="$1" link="$2"
  if [ -L "$link" ]; then
    ln -sfn "$target" "$link"
  elif [ -e "$link" ]; then
    echo "error: $link exists and isn't a link; move it out of the way first" >&2
    exit 1
  else
    ln -s "$target" "$link"
  fi
  echo "    $link -> $target"
}
link "$root/packages/rust/tree_sitter_conundrum/queries" "$queries/conundrum"
link "$root/editors/helix/queries/rhai" "$queries/rhai"

echo "==> Writing $config/languages.toml"
python3 "$root/scripts/helix/write_helix_languages.py" "$config/languages.toml" "$root"

if command -v hx >/dev/null 2>&1; then
  echo "==> Building grammars"
  hx --grammar build
  echo
  hx --health conundrum || true
else
  echo "hx isn't on your PATH: run \`hx --grammar build\` yourself"
fi
