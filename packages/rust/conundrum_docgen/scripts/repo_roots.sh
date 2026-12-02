# Sourced by the docgen scripts. Resolves both repository roots, defaulting to the usual
# side-by-side checkouts: ~/Desktop/rust/projects/conundrum and ~/Desktop/swift/Fluster.
docgen_dir="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/.." && pwd)"
export CONUNDRUM_MONOREPO_ROOT="${CONUNDRUM_MONOREPO_ROOT:-$(cd "$docgen_dir/../../.." && pwd)}"
export FLUSTER_IOS_ROOT="${FLUSTER_IOS_ROOT:-$(cd "$CONUNDRUM_MONOREPO_ROOT/../../../swift/Fluster" 2>/dev/null && pwd)}"
if [ -z "$FLUSTER_IOS_ROOT" ] || [ ! -d "$FLUSTER_IOS_ROOT" ]; then
  echo "Couldn't find the Fluster repository. Set FLUSTER_IOS_ROOT to its path." >&2
  exit 1
fi
