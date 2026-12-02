# Conundrum's types for each TypeScript package that uses them.
# webview_utils and fluster_wasm are Fluster packages; conundrum_ts is Conundrum's.
source "$(dirname "$0")/repo_roots.sh"
typeshare $CONUNDRUM_MONOREPO_ROOT/packages/rust/conundrum --lang=typescript --output-folder=$FLUSTER_IOS_ROOT/packages/webview_utils/src/core/code_gen/typeshare
typeshare $CONUNDRUM_MONOREPO_ROOT/packages/rust/conundrum --lang=typescript --output-folder=$FLUSTER_IOS_ROOT/packages/rust/wasm/fluster_wasm/src_typescript/core/code_gen/typeshare
typeshare $CONUNDRUM_MONOREPO_ROOT/packages/rust/conundrum --lang=typescript --output-folder=$CONUNDRUM_MONOREPO_ROOT/packages/typescript/conundrum_ts/src/code_gen/typeshare
