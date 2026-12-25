#!/bin/sh
set -eu
. tests/rust/env.sh
# Keep the test-only probe separate from the import-free rendering build.
export CARGO_TARGET_DIR="$PWD/target"
guest="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/render_module.wasm"
cargo rustc --offline --locked -p render-module --release --target wasm32-unknown-unknown \
    --features denial-probe -- -C link-arg=--max-memory=201326592
cp "$guest" "$CARGO_TARGET_DIR/probe.wasm"
