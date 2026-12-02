#!/usr/bin/env bash
# Publishes Conundrum's npm packages, in dependency order.
#
#   publish_all_cdrm.sh                 Publish every package whose current version isn't on npm yet.
#   publish_all_cdrm.sh --dry-run       Pack and check everything, publish nothing.
#   publish_all_cdrm.sh --bump patch    Bump every package's version (patch, minor or major) first.
#   publish_all_cdrm.sh --tag next      Publish under a dist-tag other than "latest".
#
# It publishes what's already built, so run the build first. Each package is packed with
# pnpm, which turns workspace:* dependencies into real version numbers. The tarball is then
# checked (verify_tarball.mjs) and that exact tarball is published. A version that's already
# on npm is skipped, so the script can be re-run safely after a failure.
#
# Auth: set CDRM_NPM_TOKEN to an npm token that can publish to the @conundrum scope, or
# run `npm login`. With two-factor authentication, npm opens the browser to approve each
# publish (Touch ID works there); a granular access token with "bypass 2FA" skips that, and
# is needed where there's no browser, such as CI.

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="${CONUNDRUM_MONOREPO_ROOT:-$(cd "$script_dir/../../.." && pwd)}"

# Dependencies come before the packages that depend on them.
packages=(
    packages/rust/conundrum                   # @conundrum/main
    packages/rust/wasm/conundrum_wasm         # @conundrum/wasm
    packages/typescript/conundrum_web_assets  # @conundrum/web-assets
    packages/typescript/conundrum_ts          # @conundrum/ts
)
# Not published: packages/typescript/conundrum_frontend is an app with no library build,
# and packages/typescript/conundrum_web_components is still the Stencil starter.

dry_run=false
bump=""
tag="latest"
while [ $# -gt 0 ]; do
    case "$1" in
        --dry-run) dry_run=true ;;
        --bump) bump="${2:?--bump needs patch, minor or major}"; shift ;;
        --tag) tag="${2:?--tag needs a dist-tag}"; shift ;;
        -h | --help) sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "Unknown option: $1 (see --help)" >&2; exit 1 ;;
    esac
    shift
done
case "$bump" in "" | patch | minor | major) ;; *) echo "--bump must be patch, minor or major" >&2; exit 1 ;; esac

command -v pnpm >/dev/null || { echo "pnpm is required." >&2; exit 1; }

# npm runs from a scratch folder outside the repo: the repo's .npmrc holds pnpm-only settings,
# and npm only reads a project .npmrc from the folder it treats as the project.
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
if [ -n "${CDRM_NPM_TOKEN:-}" ]; then
    # The token itself stays in the environment; the file only refers to it.
    echo '//registry.npmjs.org/:_authToken=${CDRM_NPM_TOKEN}' >"$work/.npmrc"
fi
npm_() { (cd "$work" && npm "$@"); }

if ! $dry_run; then
    if ! user="$(npm_ whoami 2>/dev/null)"; then
        echo "Not logged in to npm. Set CDRM_NPM_TOKEN or run \`npm login\`." >&2
        exit 1
    fi
    echo "Publishing as $user"
fi

field() { node -p "require('$1/package.json').$2"; }

if [ -n "$bump" ]; then
    for dir in "${packages[@]}"; do
        (cd "$root/$dir" && npm version "$bump" --no-git-tag-version --ignore-scripts >/dev/null)
        echo "$(field "$root/$dir" name) -> $(field "$root/$dir" version)"
    done
fi

# Prints "yes" if name@version is on npm, "no" if not, and fails on any other error so a
# network problem isn't mistaken for "not published". Only stdout is compared: npm prints
# warnings to stderr, and mixing them in made published versions look unpublished.
# --prefer-online skips npm's cached copy, which can predate a publish minutes ago.
is_published() {
    local output errors="$work/view-errors.txt"
    if output="$(npm_ view "$1@$2" version --prefer-online 2>"$errors")"; then
        grep -qxF "$2" <<<"$output" && echo yes || echo no
    elif grep -q "E404" "$errors"; then
        echo no
    else
        echo "Couldn't check $1@$2 on npm:" >&2
        cat "$errors" >&2
        return 1
    fi
}

published=()
skipped=()
for dir in "${packages[@]}"; do
    package_dir="$root/$dir"
    name="$(field "$package_dir" name)"
    version="$(field "$package_dir" version)"
    echo
    echo "== $name@$version ($dir)"

    status="$(is_published "$name" "$version")" || exit 1
    if [ "$status" = yes ]; then
        echo "  Already on npm; bump the version to publish changes."
        skipped+=("$name@$version")
        continue
    fi

    # wasm-pack writes a pkg/.gitignore containing "*", which would leave pkg/ out of the tarball.
    rm -f "$package_dir/pkg/.gitignore"

    out="$work/$(echo "$name" | tr '/@' '__')"
    mkdir -p "$out"
    (cd "$package_dir" && pnpm pack --pack-destination "$out" >/dev/null)
    tarball="$(ls "$out"/*.tgz)"
    tar -tzf "$tarball" >"$out/listing.txt"
    tar -xzOf "$tarball" package/package.json >"$out/package.json"
    node "$script_dir/verify_tarball.mjs" "$out/package.json" "$out/listing.txt"
    echo "  $(du -h "$tarball" | cut -f1) packed"

    if $dry_run; then
        echo "  Dry run: not published."
        continue
    fi
    # npm runs attached to the terminal, not through a pipe: with two-factor authentication
    # it opens the browser to approve the publish (Touch ID, a security key or an app code),
    # and it only does that when it has a terminal.
    if npm_ publish "$tarball" --access public --tag "$tag" --auth-type=web; then
        published+=("$name@$version")
    elif [ "$(is_published "$name" "$version")" = yes ]; then
        # The check above can miss a version npm hasn't finished indexing.
        echo "  npm says this version is already published; skipping."
        skipped+=("$name@$version")
    else
        echo "Publishing $name@$version failed. Fix the error above, then run" >&2
        echo "\`just publish_npm_unpublished\` to publish the rest." >&2
        exit 1
    fi
done

echo
if $dry_run; then
    echo "Dry run complete: every package packed and checked."
else
    echo "Published: ${published[*]:-nothing}"
fi
[ ${#skipped[@]} -eq 0 ] || echo "Already on npm: ${skipped[*]}"
