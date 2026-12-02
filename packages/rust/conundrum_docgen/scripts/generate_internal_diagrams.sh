# Graphs Fluster's build:mac task. Optional: a failure here doesn't stop docgen.
source "$(dirname "$0")/repo_roots.sh"
cd "$FLUSTER_IOS_ROOT"
"$FLUSTER_IOS_ROOT/node_modules/turbo/bin/turbo" build:mac --graph "$FLUSTER_IOS_ROOT/docs/development/build_flow/macos_build.mermaid" \
  || echo "Skipped the internal build diagram: turbo couldn't graph Fluster's build:mac." >&2
