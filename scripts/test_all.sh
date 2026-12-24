#!/usr/bin/env bash
# Runs every test in this repository, then lists what passed and failed. Exits 1 if anything failed.
# Fluster's scripts/test_all.sh runs this one too.
#
#   ./scripts/test_all.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# An active Conda environment puts its own compilers ahead of Apple's, which breaks Rust linking.
PATH="$(printf '%s' "$PATH" | tr ':' '\n' | grep -vE 'anaconda|miniconda|miniforge|mambaforge|/conda/|/envs/[^/]*/bin' | paste -sd: -)"
export PATH
unset CC CXX CPP LD AR AS NM RANLIB STRIP CFLAGS CXXFLAGS CPPFLAGS LDFLAGS SDKROOT

if [ -z "${FLUSTER_IOS_ROOT:-}" ] && [ -d "$ROOT/../../../swift/Fluster" ]; then
  FLUSTER_IOS_ROOT="$(cd "$ROOT/../../../swift/Fluster" && pwd)"
  export FLUSTER_IOS_ROOT
fi

passed=()
failed=()
skipped=()

# run <name> <folder> <command...>: runs one suite and carries on if it fails.
run() {
  local name="$1" folder="$2" started=$SECONDS
  shift 2
  echo ""
  echo "==> $name"
  if (cd "$folder" && "$@"); then
    passed+=("$name ($((SECONDS - started))s)")
  else
    failed+=("$name")
    echo "✗ $name failed" >&2
  fi
}

skip() { skipped+=("$1: $2"); }

# Prints the results. Fails if any suite did.
summarize() {
  echo ""
  echo "==> $1 results"
  for item in ${passed[@]+"${passed[@]}"}; do echo "  ✓ $item"; done
  for item in ${skipped[@]+"${skipped[@]}"}; do echo "  - skipped $item"; done
  for item in ${failed[@]+"${failed[@]}"}; do echo "  ✗ $item"; done
  [ ${#failed[@]} -eq 0 ]
}

trap 'exit 130' INT

# The database tests write to the default database, in ~/Library/Application Support/conundrum. Run
# test programs with a temporary home folder, so they never touch the real one. A Cargo "runner"
# changes only the test programs: Cargo and the build scripts keep the real home and its caches.
TEST_HOME="$(mktemp -d)" || exit 1
trap 'rm -rf "$TEST_HOME"' EXIT
host="$(rustc -vV | sed -n 's/^host: //p')"
if [ -z "$host" ]; then
  echo "Couldn't find rustc, which the Rust tests need." >&2
  exit 1
fi
export "CARGO_TARGET_$(printf '%s' "$host" | tr 'a-z-' 'A-Z_')_RUNNER=env HOME=$TEST_HOME"

run "Conundrum web (Vitest)" "$ROOT/packages/typescript/conundrum_ts" pnpm exec vitest run
run "Conundrum web components (Stencil)" "$ROOT/packages/typescript/conundrum_web_components" pnpm test
run "Tree-sitter grammar" "$ROOT/packages/rust/tree_sitter_conundrum" pnpm exec tree-sitter test
run "Tree-sitter Node binding" "$ROOT/packages/rust/tree_sitter_conundrum" pnpm test

# Creates the tables that the other database tests expect.
run "Database setup" "$ROOT" cargo test -p conundrum_server_rs --test seeds_database
# The dashboard is left out because it has no tests, and needs its web page built first.
run "Rust workspace" "$ROOT" cargo test --workspace --no-fail-fast \
  --exclude conundrum_dashboard
run "Python package" "$ROOT/packages/python/conundrum_py" uv run --locked pytest -q

skip "ConundrumEditorSwift" "only has Xcode's empty example test"
skip "Tree-sitter Python and Go bindings" "each needs its own toolchain set up"

summarize "Conundrum"
