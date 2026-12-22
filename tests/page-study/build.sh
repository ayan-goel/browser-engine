#!/bin/sh
set -eu
export CARGO_TARGET_DIR="$PWD/target"
cargo build --locked --offline --release -p protocol -p resources --lib
mkdir -p target/page-study
compile_page() {
    rustc --edition 2024 -O -Dwarnings tests/page-study/bridge.rs \
        -L dependency=target/release/deps --extern protocol=target/release/libprotocol.rlib \
        --extern resources=target/release/libresources.rlib "$@"
}
compile_page --test -o target/page-study/checks
target/page-study/checks >&2
compile_page --crate-type staticlib -o target/page-study/libpage.a
