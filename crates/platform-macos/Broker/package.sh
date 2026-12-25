#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
app=$1
build=$2
host=crates/platform-macos
src=$host/Broker
service="$app/Contents/XPCServices/Broker.xpc"
tool="$service/Contents/MacOS/Controlled"
id=local.browser-engine.rust.broker
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
out="$CARGO_TARGET_DIR/release"
mkdir -p "$service/Contents/MacOS" "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/broker.XXXXXXXX")
trap 'rm -rf "$work"' EXIT

checks=${3:-}
features=
counted=
if test "${COMPOSITION_COUNTS:-}" = 1; then
    # Only the composition's own test copy counts launches. The child stays
    # the ordinary one, since the service alone owns the count.
    case "$checks" in --composition|--signed-composition) ;; *) exit 2 ;; esac
    features=broker/launch-counts
    counted=launch_counts
fi
cargo build --release --locked --offline -p broker --example public-broker
cargo build --release --locked --offline -p broker -p resources --lib --features "$features"
cp "$out/examples/public-broker" "$tool"
cp "$src/Service/Info.plist" "$service/Contents"
plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
rustc --edition 2024 -O -D warnings ${counted:+--cfg "$counted"} "$src/Service/bridge.rs" --crate-type staticlib \
    -L "dependency=$out/deps" --extern "broker=$out/libbroker.rlib" \
    --extern "resources=$out/libresources.rlib" -o "$work/libservice.a"

set --
if test "$checks" = --signed-composition || test "$checks" = --composition; then
    . "$host/Pages/signing.sh"
    select_signer "$checks"
    id="$identifier.broker"
    plutil -replace CFBundleIdentifier -string "$id" "$service/Contents/Info.plist"
    if test "$identity" != -; then set -- -D LOCAL_DEVELOPMENT -D PAGE_COMPOSITION; fi
    if test -n "$counted"; then set -- "$@" -D LAUNCH_COUNTS -Xcc -DLAUNCH_COUNTS; fi
elif test "$checks" = --checks; then
    : "${STUDY_ROOT:?}" "${STUDY_PORT:?}"
    cargo build --release --locked --offline -p broker --example checked-public
    cp "$out/examples/checked-public" "$tool"
    "$tool" --positive-control
    plutil -replace AccessRoot -string "$STUDY_ROOT" "$service/Contents/Info.plist"
    plutil -replace AccessPort -string "$STUDY_PORT" "$service/Contents/Info.plist"
    set -- -D BROKER_CHECKS tests/macos/AccessChecks.swift
elif test -n "$checks"; then
    exit 2
fi
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
    -module-cache-path "$CARGO_TARGET_DIR/broker-swift" -D PACKAGED_RENDERER \
    -import-objc-header "$src/Service/Bridge.h" "$host/Renderer/Identity.swift" \
    "$src/Channel.swift" "$src/BrokerPipe.swift" "$src/Service/"*.swift "$@" \
    "$work/libservice.a" -o "$service/Contents/MacOS/Broker"

if test "$checks" = --signed-composition || test "$checks" = --composition; then
    seal "$tool" "$id.child" "$host/Renderer/Launcher/Raster.entitlements"
    pin_child "$service"
    seal "$service" "$id" "$host/Bundle/Browser.entitlements"
    plutil -replace BrokerCDHash -string "$hash" "$app/Contents/Info.plist"
    sh tests/network-child.sh "$service"
    exit 0
fi

# Local offline builds only. Pin inside out so each seal covers its child.
sign_broker() {
    codesign --force --sign - --options runtime -i "$2" --entitlements "$3" "$1"
    codesign --verify --strict "$1"
    codesign -dvvv "$1" 2>"$work/signature"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature")
    test "${#hash}" = 40
    plutil -replace "$4" -string "$hash" "$5/Contents/Info.plist"
}
sign_broker "$tool" "$id.child" "$host/Renderer/Launcher/Raster.entitlements" NestedCDHash "$service"
sign_broker "$service" "$id" "$host/Bundle/Browser.entitlements" BrokerCDHash "$app"
sh tests/network-child.sh "$service"
