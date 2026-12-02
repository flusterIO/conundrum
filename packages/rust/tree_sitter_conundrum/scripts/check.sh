#!/usr/bin/env bash
# Generates the parser, runs the corpus tests, and parses every .cdrm file in the Conundrum and
# Fluster repos. Output is mirrored to check.log (next to grammar.js).
#
#   scripts/check.sh            # generate + test + parse
#   FLUSTER_ROOT=… scripts/check.sh
set -uo pipefail
cd "$(dirname "$0")/.."
here="$PWD"
conundrum_root="$(cd ../../.. && pwd)"
fluster_root="${FLUSTER_ROOT:-$(cd "$conundrum_root/../../../swift/Fluster" 2>/dev/null && pwd)}"

if command -v tree-sitter >/dev/null 2>&1; then
  ts=(tree-sitter)
else
  ts=(npx --yes tree-sitter-cli@0.26)
fi

{
  echo "== $(date) — $("${ts[@]}" --version)"
  echo "== generate"
  "${ts[@]}" generate || exit 1
  echo "== test"
  "${ts[@]}" test
  echo "== queries"
  # Fails on unknown node names / captures (Helix would silently drop highlighting).
  for q in queries/highlights.scm queries/injections.scm; do
    if "${ts[@]}" query "$q" test/sample.cdrm >/dev/null; then echo "ok: $q"; else echo "FAILED: $q"; fi
  done
  echo "== parse .cdrm files"
  files=()
  while IFS= read -r -d '' f; do files+=("$f"); done < <(
    find "$conundrum_root" ${fluster_root:+"$fluster_root"} -name '*.cdrm' \
      -not -path '*/node_modules/*' -not -path '*/target/*' -print0
  )
  echo "${#files[@]} files"
  failed=0
  for f in "${files[@]}"; do
    out="$("${ts[@]}" parse --quiet "$f" 2>&1)" || true
    if grep -q "ERROR\|MISSING" <<<"$out"; then
      failed=$((failed + 1))
      echo "--- $f"
      grep -o "(ERROR [^)]*)\|(MISSING [^)]*)" <<<"$out" | head -5
    fi
  done
  echo "== $failed of ${#files[@]} files have parse errors"
} 2>&1 | tee "$here/check.log"
