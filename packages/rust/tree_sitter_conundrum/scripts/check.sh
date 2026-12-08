#!/usr/bin/env bash
# Checks the Conundrum grammar end to end and exits non-zero if anything is wrong:
#
#   1. generate    tree-sitter generate (only when grammar.js is newer than src/parser.c, or --force)
#   2. build       compiles the parser and confirms it loads (every later step depends on this)
#   3. test        the corpus tests in test/corpus
#   4. queries     every queries/*.scm compiles against the grammar
#   5. parse       every .cdrm file in the Conundrum and Fluster repos parses without ERROR/MISSING
#   6. fluster     Fluster's copies of parser.c, scanner.c and the queries match this folder
#
# Output is mirrored to check.log next to grammar.js.
#
#   scripts/check.sh                 # everything
#   scripts/check.sh --force         # regenerate even if parser.c looks current
#   scripts/check.sh --skip-parse    # skip step 5 (the slow one)
#   FLUSTER_ROOT=… CONUNDRUM_ROOT=… scripts/check.sh
set -uo pipefail
cd "$(dirname "$0")/.."
here="$PWD"

force=0
skip_parse=0
for arg in "$@"; do
  case "$arg" in
    --force) force=1 ;;
    --skip-parse) skip_parse=1 ;;
    -h | --help)
      sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "unknown option: $arg" >&2
      exit 2
      ;;
  esac
done

conundrum_root="${CONUNDRUM_ROOT:-$(cd ../../.. && pwd)}"
fluster_root="${FLUSTER_ROOT:-$(cd "$conundrum_root/../../../swift/Fluster" 2>/dev/null && pwd || true)}"

if command -v tree-sitter >/dev/null 2>&1; then
  ts=(tree-sitter)
else
  ts=(npx --yes tree-sitter-cli@0.26)
fi

exec > >(tee "$here/check.log") 2>&1

# Compile into a fresh directory each run instead of ~/.cache/tree-sitter/lib: a stale or
# overwritten conundrum.dylib there fails `dlopen` on macOS and keeps failing on every run.
libdir="$(mktemp -d -t cdrm_ts_lib.XXXXXX)"
export TREE_SITTER_LIBDIR="$libdir"

if [ -t 1 ] || [ -n "${FORCE_COLOR:-}" ]; then
  red=$'\e[31m' green=$'\e[32m' yellow=$'\e[33m' bold=$'\e[1m' reset=$'\e[0m'
else
  red='' green='' yellow='' bold='' reset=''
fi

failures=()
step() { printf '\n%s== %s%s\n' "$bold" "$1" "$reset"; }
ok() { printf '%sok%s   %s\n' "$green" "$reset" "$1"; }
fail() {
  printf '%sFAIL%s %s\n' "$red" "$reset" "$1"
  failures+=("$1")
}
warn() { printf '%swarn%s %s\n' "$yellow" "$reset" "$1"; }

summary() {
  printf '\n%s== summary%s\n' "$bold" "$reset"
  if [ ${#failures[@]} -eq 0 ]; then
    printf '%sall checks passed%s\n' "$green" "$reset"
    exit 0
  fi
  for f in "${failures[@]}"; do printf '%sFAIL%s %s\n' "$red" "$reset" "$f"; done
  exit 1
}

echo "$(date) — $("${ts[@]}" --version 2>&1)"

# 1. generate ------------------------------------------------------------------------------------
step "generate"
if [ "$force" = 1 ] || [ ! -f src/parser.c ] || [ grammar.js -nt src/parser.c ]; then
  if "${ts[@]}" generate; then ok "tree-sitter generate"; else fail "tree-sitter generate"; summary; fi
else
  ok "src/parser.c is newer than grammar.js (--force to regenerate)"
fi

# 2. build -------------------------------------------------------------------------------------
# `tree-sitter test` and `parse` report a parser that won't load as an error message, not always
# as a failed exit code, so check that it loads before trusting anything after this.
step "build"
probe="$(mktemp -t cdrm_probe.XXXXXX)"
trap 'rm -rf "$probe" "$libdir"' EXIT
printf '# probe\n' >"$probe"
out="$("${ts[@]}" parse --quiet "$probe" 2>&1)"
status=$?
if [ $status -ne 0 ] || grep -qiE 'error opening dynamic library|dlopen|failed to load|failed to compile|error:' <<<"$out"; then
  printf '%s\n' "$out"
  echo "-- diagnostics"
  echo "machine:     $(uname -m)"
  echo "tree-sitter: $(file -b "$(command -v tree-sitter 2>/dev/null || echo /dev/null)")"
  for lib in "$libdir"/*; do [ -e "$lib" ] && echo "built:       $(file -b "$lib")"; done
  xcrun nm -version >/dev/null 2>&1 || echo "xcrun nm doesn't work: run xcode-select --install"
  fail "the parser doesn't build or load (everything after this would be meaningless)"
  summary
fi
ok "parser builds and loads"

# 3. test ----------------------------------------------------------------------------------------
step "test"
if "${ts[@]}" test; then ok "corpus tests"; else fail "corpus tests (test/corpus)"; fi

# 4. queries -------------------------------------------------------------------------------------
# A query with an unknown node or field fails to compile; Helix then drops that file silently.
step "queries"
for q in queries/*.scm; do
  out="$("${ts[@]}" query "$q" test/sample.cdrm 2>&1 >/dev/null)"
  if [ $? -eq 0 ] && ! grep -qi 'error' <<<"$out"; then
    ok "$q"
  else
    printf '%s\n' "$out"
    fail "$q doesn't compile"
  fi
done

# 5. parse ---------------------------------------------------------------------------------------
step "parse .cdrm files"
if [ "$skip_parse" = 1 ]; then
  warn "skipped (--skip-parse)"
else
  files=()
  while IFS= read -r -d '' f; do files+=("$f"); done < <(
    find "$conundrum_root" ${fluster_root:+"$fluster_root"} -name '*.cdrm' \
      -not -path '*/node_modules/*' -not -path '*/target/*' -not -path '*/.build/*' \
      -not -path '*/DerivedData/*' -print0 2>/dev/null
  )
  bad=0
  for f in "${files[@]}"; do
    out="$("${ts[@]}" parse --quiet "$f" 2>&1)"
    status=$?
    if [ $status -ne 0 ] || grep -qE '\((ERROR|MISSING)|[Ee]rror' <<<"$out"; then
      bad=$((bad + 1))
      echo "--- $f"
      grep -oE '\((ERROR|MISSING)[^)]*\)|[Ee]rror.*' <<<"$out" | head -5
    fi
  done
  if [ ${#files[@]} -eq 0 ]; then
    warn "no .cdrm files found under $conundrum_root${fluster_root:+ or $fluster_root}"
  elif [ $bad -eq 0 ]; then
    ok "${#files[@]} files parse cleanly"
  else
    fail "$bad of ${#files[@]} .cdrm files have parse errors"
  fi
fi

# 6. fluster -------------------------------------------------------------------------------------
# Fluster builds its own copies (scripts/helix/sync_conundrum_grammar.sh); a stale copy means the
# app runs an old grammar or queries no matter what passes above.
step "fluster copies"
if [ -z "$fluster_root" ] || [ ! -d "$fluster_root" ]; then
  warn "Fluster not found (set FLUSTER_ROOT); skipped"
else
  grammar_dest="$fluster_root/packages/rust/conundrum_helix/grammars/conundrum/src"
  query_dest="$fluster_root/packages/swift/ConundrumEditor/Sources/ConundrumEditor/Resources/helix-runtime/queries/conundrum"
  stale=0
  for pair in "src/parser.c:$grammar_dest/parser.c" "src/scanner.c:$grammar_dest/scanner.c" \
    "queries/highlights.scm:$query_dest/highlights.scm" "queries/injections.scm:$query_dest/injections.scm"; do
    src="${pair%%:*}" dest="${pair#*:}"
    if [ ! -f "$dest" ]; then
      echo "missing: $dest"
      stale=1
    elif ! cmp -s "$src" "$dest"; then
      echo "differs: $src -> $dest"
      stale=1
    fi
  done
  if [ $stale -eq 0 ]; then
    ok "Fluster's copies match"
  else
    fail "Fluster's copies are stale; run $fluster_root/scripts/helix/sync_conundrum_grammar.sh"
  fi
fi

summary
