#!/bin/sh
# Build the one Rust archive of the trial app, or run its own tests.
# usage: rust.sh <new archive path> | rust.sh --test
set -eu
. tests/rust/env.sh
test "$#" = 1
out="${CARGO_TARGET_DIR:-target}/release"
cargo build --release --locked --offline -p resources -p browser -p session --features protocol/page-abi --lib
bridge() {
    rustc --edition 2024 -O -D warnings crates/platform-macos/LivePath/bridge.rs \
        -L "dependency=$out/deps" --extern "browser=$out/libbrowser.rlib" \
        --extern "session=$out/libsession.rlib" --extern "resources=$out/libresources.rlib" "$@"
}
if test "$1" = --test; then
    mkdir -p "$out/live-path"
    bridge --test -o "$out/live-path/bridge-tests"
    exec "$out/live-path/bridge-tests"
fi
bridge --crate-type staticlib -o "$1"
