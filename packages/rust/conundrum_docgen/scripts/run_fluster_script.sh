#!/usr/bin/env bash
# Runs one of Fluster's TypeScript docgen scripts from the Fluster root, the way its justfile
# does. Those scripts read Fluster's docs and write Conundrum's embedded docs to
# CONUNDRUM_MONOREPO_ROOT.
#
#   run_fluster_script.sh scripts/gather_component_docs.ts
set -euo pipefail
source "$(dirname "$0")/repo_roots.sh"
cd "$FLUSTER_IOS_ROOT"
tsx "$1"
