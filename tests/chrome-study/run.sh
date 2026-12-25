#!/bin/sh
# This target uses only the bundled reader. Keep the study outside the
# app build and do not activate a window, profile, or network service.
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = 'Darwin arm64'
umask 077
export CARGO_TARGET_DIR="$PWD/target" CARGO_BUILD_JOBS=1
dir="$CARGO_TARGET_DIR/chrome-study"
mkdir -p "$dir"
host=crates/platform-macos
cargo build --offline --locked --release -p browser
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 \
    -module-cache-path "$dir/swift-cache" -import-objc-header "$host/Reader.h" \
    "$host/ReaderBridge.swift" "$host/ReaderQueue.swift" "$host/ReaderDisplay.swift" \
    "$host/ReaderPage.swift" tests/chrome-study/*.swift target/release/libbrowser.a \
    -o "$dir/compare"
"$dir/compare"
