#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s)" = Linux
export CARGO_TARGET_DIR="$PWD/target"
sh tests/page-study/build.sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo build --offline --locked --release -p isolator --features embedded
cargo build --offline --locked --release -p broker -p resources --lib --example controlled-broker
work=$(mktemp -d "$PWD/target/page-study/portable.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/inputs" "$work/outputs"
cargo run --locked --offline --release -p protocol --example launch-page -- "$work/inputs" "$work/outputs"
# Exercise the same C entry points as Swift. Keep the two Rust adapters
# in separate libraries to match their different runtime owners.
rustc -O --edition 2024 -Dwarnings --crate-type cdylib tests/page-study/bridge.rs \
    -L dependency=target/release/deps --extern protocol=target/release/libprotocol.rlib \
    --extern resources=target/release/libresources.rlib -o "$work/page.so"
rustc -O --edition 2024 -Dwarnings --cfg page_study --crate-type cdylib \
    tests/broker-study/service/bridge.rs -L dependency=target/release/deps \
    --extern broker=target/release/libbroker.rlib --extern resources=target/release/libresources.rlib \
    -o "$work/service.so"
python3 tests/page-study/portable.py "$work"
