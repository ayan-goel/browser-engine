#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
umask 077
export MACOSX_DEPLOYMENT_TARGET=14.0
export CARGO_TARGET_DIR="$(pwd -P)/target/broker-owner"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/check.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
src=tests/broker-owner
host=crates/platform-macos
broker=$host/Broker
app="$work/Browser.app"
service="$app/Contents/XPCServices/Broker.xpc"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$service/Contents/MacOS"
cp "$host/Bundle/Info.plist" "$app/Contents"
cp "$broker/Service/Info.plist" "$service/Contents"
cp tests/fixtures/color.html "$app/Contents/Resources"
# Compile both pinned peers with one fixed role and never edit Renderer.
# Run one copy at a time. Exact hash pins refuse an earlier instance.
id="local.browser-engine.owner.$(sh tests/study-id.sh "broker-owner")"
sed "s/local.browser-engine.rust/$id/g" "$host/Renderer/Identity.swift" >"$work/Identity.swift"
case "${1:-}" in
    debug) set -- ; rust=-Copt-level=0; swift=-Onone; out=debug ;;
    release) set -- --release; rust=-O; swift=-O; out=release ;;
    *) exit 2 ;;
esac
out="$CARGO_TARGET_DIR/$out"
cargo build --locked --offline "$@" -p broker -p resources --lib
# Enable the disposable child's existing stream and SIGTERM controls.
cargo rustc --locked --offline "$@" -p broker --example public-broker -- --cfg test
cp "$out/examples/public-broker" "$service/Contents/MacOS/Controlled"
rustc --edition 2024 "$rust" -D warnings "$broker/Service/bridge.rs" --crate-type staticlib \
    -L "dependency=$out/deps" --extern "broker=$out/libbroker.rlib" \
    --extern "resources=$out/libresources.rlib" -o "$work/libservice.a"
compile() {
    swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 "$swift" \
        -module-cache-path "$CARGO_TARGET_DIR/swift" -D PACKAGED_RENDERER -D BROKER_CHECKS \
        "$work/Identity.swift" "$broker/Channel.swift" "$broker/BrokerPipe.swift" "$@"
}
compile "$src/main.swift" -o "$app/Contents/MacOS/Browser"
# Enable notices without the separate file and loopback access study.
sed 's/^#if BROKER_CHECKS$/#if false/' "$broker/Service/main.swift" >"$work/main.swift"
compile -import-objc-header "$broker/Service/Bridge.h" "$broker/Service/BrokerService.swift" \
    "$broker/Service/Document.swift" "$broker/Service/Lease.swift" "$work/main.swift" \
    "$work/libservice.a" -o "$service/Contents/MacOS/Broker"
python3 -B "$src/seal.py" "$app" "$id"
sh tests/network-child.sh "$app"
"$app/Contents/MacOS/Browser"
