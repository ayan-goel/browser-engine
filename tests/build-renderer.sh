#!/bin/sh
set -eu
. tests/rust/env.sh
export CARGO_TARGET_DIR="$PWD/target"
cargo rustc --offline --locked -p render-module --release --target wasm32-unknown-unknown -- \
    -C link-arg=--max-memory=201326592
cp target/wasm32-unknown-unknown/release/render_module.wasm target/renderer.wasm
