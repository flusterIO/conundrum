#!/usr/bin/env bash
# Builds conundrum-py and publishes it to PyPI, unless this version is there already.
# In CI, PyPI trusts the publish_python.yml workflow, so there's no token. Elsewhere, set UV_PUBLISH_TOKEN.
#   --dry-run   only build and check it
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../packages/python/conundrum_py"

dry_run=false
case "${1:-}" in
  "") ;;
  --dry-run) dry_run=true ;;
  *) echo "Unknown option: $1" >&2; exit 1 ;;
esac

version="$(uv version --short)"
dist="$(mktemp -d)"
trap 'rm -rf "$dist"' EXIT

if ! $dry_run; then
  status="$(curl --silent --show-error --output /dev/null --write-out '%{http_code}' "https://pypi.org/pypi/conundrum-py/$version/json")"
  case "$status" in
    200) echo "conundrum-py $version is already published; skipping"; exit 0 ;;
    404) ;;
    *) echo "Couldn't check PyPI for conundrum-py $version (HTTP $status)" >&2; exit 1 ;;
  esac
fi

uv build --out-dir "$dist"
# The built package has to import with nothing else around it.
(cd "$dist" && uv run --no-project --isolated --with "$dist"/*.whl python -c \
  'import conundrum_py; print("Built conundrum-py", conundrum_py.__version__)')

if $dry_run; then
  echo "Dry run: nothing published."
else
  uv publish "$dist"/*
fi
