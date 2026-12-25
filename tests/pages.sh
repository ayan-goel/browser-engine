#!/bin/sh
set -eu
. tests/rust/env.sh
export CARGO_TARGET_DIR="$PWD/target"
cargo rustc --offline --locked --release -p protocol --features page-abi --lib --crate-type staticlib
cc -std=c11 -Wall -Wextra -Werror -Icrates/platform-macos/Renderer tests/pages.c \
    target/release/libprotocol.a -ldl -lpthread -lm -o target/pages-check
target/pages-check
