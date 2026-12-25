#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
study=tests/broker-study
cargo build --release --locked --offline -p broker -p resources --lib
sh tests/network-child.sh target/release/libbroker.rlib
grep -E 'tests/fixtures/(color|pattern)\.' tests/fixtures/SHA256SUMS | shasum -a 256 -c -
work=$(mktemp -d "$PWD/target/broker-study.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
template="$work/Host.app"
service="$template/Contents/XPCServices/Broker.xpc"
mkdir -p "$template/Contents/MacOS" "$template/Contents/Resources" "$service/Contents/MacOS"
cp tests/fixtures/color.html tests/fixtures/color.css \
    tests/fixtures/pattern.png tests/fixtures/pattern.jpg tests/fixtures/pattern.gif \
    "$template/Contents/Resources/"
compile_bridge() {
    rustc --edition 2024 -O -D warnings "$study/service/bridge.rs" \
        -L dependency=target/release/deps --extern broker=target/release/libbroker.rlib \
        --extern resources=target/release/libresources.rlib "$@"
}
compile_bridge --test -o "$work/copies"
"$work/copies"
compile_bridge --crate-type staticlib -o "$work/libstudy.a"
compile_study() {
    swiftc -swift-version 5 -warnings-as-errors -O -module-cache-path "$work/cache" \
        "$study/BrokerStudy.swift" crates/platform-macos/Renderer/Identity.swift crates/platform-macos/Renderer/MessagePipe.swift "$@"
}
compile_study "$study/client/"*.swift -o "$template/Contents/MacOS/Host"
compile_study -import-objc-header "$study/service/Study.h" "$study/service/main.swift" "$study/service/Lease.swift" "$study/service/Marker.swift" \
    tests/macos/AccessChecks.swift \
    "$work/libstudy.a" -o "$service/Contents/MacOS/Broker"

swiftc -swift-version 5 -warnings-as-errors -O -module-cache-path "$work/cache" \
    tests/macos/AccessChecks.swift tests/macos/control/main.swift -o "$work/control"
python3 "$study/check.py" "$work"
