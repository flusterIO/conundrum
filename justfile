set dotenv-load
set dotenv-path := ".env.local"

workspace := justfile_directory()

fluster_repo := env("FLUSTER_IOS_ROOT")

# List available commands.
default:
    @just --list

# Format Rust code in the workspace.
fmt:
    cargo fmt --all

commit_both msg:
    cd {{justfile_directory()}}; git add --all
    cd {{justfile_directory()}}; git commit -m "{{msg}}" || true
    cd {{fluster_repo}}; git add --all
    cd {{fluster_repo}}; git commit -m "{{msg}}"


# Compile currently focused test conundrum from root docs directory.
compile_test_cdrm:
    rm -rf {{justfile_directory()}}/docs/test_conundrum_content/cdrmx/output/
    mkdir {{justfile_directory()}}/docs/test_conundrum_content/cdrmx/output
    cargo run --bin cdrm to-html {{justfile_directory()}}/docs/test_conundrum_content/cdrmx/output/sample_cdrmx_presentation.cdrmx {{justfile_directory()}}/docs/test_conundrum_content/cdrmx/output/sample_cdrmx_presentation.html

generate_readmes:
	cd {{justfile_directory()}}/apps/conundrum_dashboard/src-tauri; cargo readme -o ../README.md
	cd {{justfile_directory()}}/packages/rust/conundrum; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_macro_traits; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_macros; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_workspace; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_docgen; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_fs; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_db; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_lsp; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_cli; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_swift; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_server_rs; cargo readme -o README.md
	cd {{justfile_directory()}}/packages/rust/conundrum_config; cargo readme -o README.md


# Copy the Conundrum License (root LICENSE.md) and soul.md (packages/rust/conundrum/soul.md) to every
# package and to the docgen templates. Edit only those two sources; every other copy is overwritten here.
copy_license:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{justfile_directory()}}"
    for dir in packages \
        packages/rust/cdrm_math \
        packages/rust/conundrum \
        packages/rust/conundrum_cli \
        packages/rust/conundrum_db \
        packages/rust/conundrum_docgen \
        packages/rust/conundrum_fs \
        packages/rust/conundrum_lsp/lezer \
        packages/rust/conundrum_server_rs \
        packages/rust/tree_sitter_conundrum \
        packages/rust/wasm/conundrum_wasm \
        packages/shared_config \
        packages/swift/conundrum_swift \
        packages/typescript/conundrum_frontend \
        packages/typescript/conundrum_ts \
        packages/typescript/conundrum_web_assets \
        packages/typescript/conundrum_web_components; do
        cp LICENSE.md "$dir/LICENSE.md"
    done
    cp LICENSE.md packages/rust/conundrum_docgen/templates/docs/legal/license.cdrm
    cp packages/rust/conundrum/soul.md packages/rust/conundrum_docgen/templates/docs/legal/soul.cdrm

docgen: copy_license
    turbo docgen --force

# Check every Rust package in the workspace.
check:
    cargo check --workspace

# Run the workspace Rust tests.
test:
    cargo test --workspace

# Run the benchmarks, save the results, then plot them. Takes a filter, like `benchmark`.
benchmark_conundrum *filter: (benchmark filter) plot_benchmarks

# Benchmark the compiler, and add the results to Fluster's apps/website/cdrm/benchmark_data.csv.
# Takes the name of a benchmark to run only that one, e.g. `just benchmark full_parse/plots`.
benchmark *filter:
    cargo bench -p conundrum_lang --bench conundrum_full_parse -- {{filter}}

# Plot the saved benchmark results in the browser (uses the `jupyter` conda env). Takes the script's
# options, e.g. `just plot_benchmarks --benchmark get_title --metric median`.
plot_benchmarks *args:
    conda run -n jupyter python {{workspace}}/packages/rust/conundrum/scripts/plot_conundrum_benchmarks.py {{args}}

# Build the Conundrum core crate and its local web assets.
build-core:
    cargo build -p conundrum_lang

# Build the Conundrum WebAssembly package.
build-wasm:
    cd {{workspace}}/packages/rust/wasm/conundrum_wasm && pnpm build

# Build the TypeScript package.
build-typescript:
    cd {{workspace}}/packages/typescript/conundrum_ts && pnpm build

post_codegen_cleanup:
    tsx {{justfile_directory()}}/scripts/post_codegen_cleanup/post_codegen_cleanup.ts


clear_macos_database:
	trash "/Users/bigsexy/Library/Containers/com.fluster.flusterdesktop/Data/Library/Application Support/default.store"

# What it deletes and keeps is explained in Fluster's scripts/clean/clean_both_repos.sh.
# Delete both repos' build files (--dry-run: only list them; --rust-only: only Cargo's)
clean_both_repos *args:
    CONUNDRUM_MONOREPO_ROOT="{{justfile_directory()}}" bash "{{fluster_repo}}/scripts/clean/clean_both_repos.sh" {{args}}

# pnpm, not npm: only pnpm turns workspace:* dependencies into real versions when publishing.
# To publish everything, use scripts/publish/npm/publish_all_cdrm.sh.
publish_npm subpath access="public":
    cd {{join(justfile_directory(), subpath)}}; pnpm publish --access {{access}} --no-git-checks

# Rebuild the npm packages whose output the publish script checks. The wasm binary itself
# (`pnpm build` in packages/rust/wasm/conundrum_wasm) is slow, so it isn't rebuilt here.
build_npm_packages:
    cd {{workspace}}/packages/rust/wasm/conundrum_wasm && pnpm build:ts
    cd {{workspace}}/packages/typescript/conundrum_ts && pnpm build

# Bump every npm package's version (patch, minor or major), then publish them all.
publish_npm_bump level="patch": build_npm_packages
    {{workspace}}/scripts/publish/npm/publish_all_cdrm.sh --bump {{level}}

# Publish only the packages whose current version isn't on npm yet, e.g. to finish a
# publish that failed part way. Never bumps a version.
publish_npm_unpublished: build_npm_packages
    {{workspace}}/scripts/publish/npm/publish_all_cdrm.sh

# Build, pack and check every npm package without publishing anything.
publish_npm_dry_run: build_npm_packages
    {{workspace}}/scripts/publish/npm/publish_all_cdrm.sh --dry-run


# Copy the Helix assets Fluster maintains (snippets, Rhai highlight query) into this repo.
sync-helix-assets:
    {{workspace}}/scripts/helix/sync_from_fluster.sh "{{fluster_repo}}"

# Install Conundrum support into your own Helix (~/.config/helix): the conundrum-lsp server
# (snippets), the Conundrum and Rhai grammars, highlighting and language config.
install-helix: sync-helix-assets
    {{workspace}}/scripts/helix/install_helix.sh

# Regenerate the physical constants Rhai code uses as `Const::c`, `Const::mu_0`, `Const::M_earth`, …
# from scipy and astropy (the `jupyter` conda env). The output is committed, so builds don't need Python.
generate-constants:
    conda run -n jupyter python {{workspace}}/scripts/constants/generate_physical_constants.py

# Generate package documentation from the workspace sources.
docs: copy_license
    cargo run -p conundrum_docgen

# Bump the Rust crates' shared version (patch, minor, major or X.Y.Z), write CHANGELOG.md, and
# commit and tag the release. Push with `git push --follow-tags` to publish.
version_rust level="patch" *flags="": copy_license
    {{workspace}}/scripts/release/version_rust.py {{level}} {{flags}}

# Bump the Python package's version (patch, minor, major or X.Y.Z), write its changelog, and commit
# and tag the release. Push with `git push --follow-tags` to publish.
version_python level="patch" *flags="":
    {{workspace}}/scripts/release/version_python.py {{level}} {{flags}}

# Bump the Rust crates and the Python package together. Checks that both can be bumped first.
version_all level="patch" *flags="": copy_license
    {{workspace}}/scripts/release/version_all.py {{level}} {{flags}}

# Build and publish the Python package, unless this version is on PyPI already. CI does this on a
# push to main. --dry-run: only build and check it.
release_python *flags="":
    {{workspace}}/scripts/release/release_python.sh {{flags}}

# Regenerate the Python package's types from Rust. Needs `cargo install typeshare-cli --features python`.
python_types:
    typeshare {{workspace}}/packages/rust/conundrum/src/ecosystem/python_api --lang=python --output-file={{workspace}}/packages/python/conundrum_py/src/conundrum_py/code_gen/api.py

# Publish a Rust crate after checking its package metadata and dependencies.
publish crate:
    cargo publish --locked -p {{crate}}
