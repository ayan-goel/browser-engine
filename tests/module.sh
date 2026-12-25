#!/bin/sh
set -eu
. tests/rust/env.sh
# Enforce a hard ceiling on the module's linear memory before it starts.
# Interpreter overhead and native copies still need a separate process limit.
cargo rustc --offline --locked -p render-module --release --target wasm32-unknown-unknown -- \
    -C link-arg=--max-memory=201326592
node --wasm-jitless tests/module.mjs
