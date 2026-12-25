#!/bin/sh
set -eu
. tests/rust/env.sh
umask 077
test "$(uname -s -m)" = "Darwin arm64"
test "$#" = 2
case "$1" in debug|release) ;; *) exit 2 ;; esac
case "$2" in *[!0-9A-F]*) exit 2 ;; esac
test "${#2}" = 8
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/service-seal.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
host=crates/platform-macos
src="$host/Renderer"
broker="$host/Broker"
app="$work/Browser.app"
services="$app/Contents/XPCServices"
study=tests/service-seal

# Keep the session prefix and a fixed suffix per profile. The fixture profile
# compiles this same namespace into all three XPC peers.
random=$(sh tests/study-id.sh "service-seal-$1")
build="$2-${random#*-}"
. tests/launch-pages/profile.sh
page_profile "$1" ordinary "$build"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$services/Broker.xpc/Contents/MacOS"
cp "$host/Bundle/Info.plist" "$app/Contents/"
cp "$broker/Service/Info.plist" "$services/Broker.xpc/Contents/"
sh "$src/build-pages.sh" "$services/Launcher.xpc" --fixture "$1" ordinary "$build" ""

compile() {
    swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 "$swift" \
        -module-cache-path "$CARGO_TARGET_DIR/seal-swift" -D PACKAGED_RENDERER "$identity" "$@"
}

# Use the packaged broker's ordinary bridge and controlled Rust example.
# Its default signing recipe has a fixed namespace, so stop at staging here.
# Unoptimized ring emits local OpenSSL-named memory helpers. Keep the
# full linkage check and match the packaged optimization for ring alone.
build_broker() {
    cargo --config 'profile.dev.package.ring.opt-level=3' build \
        --profile "$profile" --locked --offline -p broker "$@"
}
build_broker -p resources --lib
build_broker --example public-broker
cp "target/$out/examples/public-broker" "$services/Broker.xpc/Contents/MacOS/Controlled"
opt=0
if test "$profile" = release; then opt=3; fi
rustc --edition 2024 -C opt-level="$opt" -D warnings "$broker/Service/bridge.rs" --crate-type staticlib \
    -L "dependency=target/$out/deps" --extern "broker=target/$out/libbroker.rlib" \
    --extern "resources=target/$out/libresources.rlib" -o "$work/libservice.a"
compile -import-objc-header "$broker/Service/Bridge.h" "$broker/Channel.swift" "$broker/BrokerPipe.swift" \
    "$broker/Service/"*.swift "$work/libservice.a" -o "$services/Broker.xpc/Contents/MacOS/Broker"

mkdir "$work/inputs" "$work/reference"
cargo run --release --offline --locked -p protocol --example launch-page -- "$work/inputs" "$work/reference"
cp "$work/reference/page-3.reply" crates/engine/src/font/fixture/OFL.txt "$app/Contents/Resources/"
cargo rustc --profile "$profile" --offline --locked -p session --features protocol/page-abi --lib --crate-type staticlib
compile "$study/FixtureIssue.swift" "$study/checks/main.swift" -o "$work/frame-check"
"$work/frame-check"
compile -D PAGE_COMPOSITION -import-objc-header "$host/Pages/PagesBridge.h" "$host/Pages/"*.swift \
    "$src/MessagePipe.swift" "$src/PageChannel.swift" "$src/PageLease.swift" "$src/PageCall.swift" \
    "$src/PageClient.swift" "$broker/"*.swift "$study/FixtureIssue.swift" "$study/main.swift" "target/$out/libsession.a" \
    -o "$app/Contents/MacOS/Browser"

sandbox="$host/Bundle/Browser.entitlements"
sign() {
    path=$1
    identifier=$2
    grants=$3
    shift 3
    if test "$#" = 2; then
        rule="$work/$identifier.coderequirement"
        plutil -create xml1 "$rule"
        plutil -insert signing-identifier -string "$2" "$rule"
        codesign --validate-constraint "$rule"
        set -- "--launch-constraint-$1" "$rule"
    fi
    codesign --force --sign - --options runtime --timestamp=none -i "$identifier" \
        --entitlements "$grants" --enforce-constraint-validity "$@" "$path"
    codesign --verify --strict "$path"
    codesign -dvvv "$path" 2>"$work/signature"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature")
    test "${#hash}" = 40
}

# Seal the exact nested hash in one direction only. Each outer signature
# depends on its inner pins, so reversing the hash dependency creates a cycle.
info="$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$id" "$info"
plutil -replace StudyBuild -string "$build" "$info"
seal_service() {
    service="$services/$1.xpc"
    plist="$service/Contents/Info.plist"
    role="$id.$2"
    plutil -replace CFBundleIdentifier -string "$role" "$plist"
    plutil -replace ClientBuild -string "$build" "$plist"
    sign "$service/Contents/MacOS/$3" "$role.$4" "$src/Launcher/Raster.entitlements" parent "$role"
    plutil -replace NestedCDHash -string "$hash" "$plist"
    sign "$service" "$role" "$sandbox" responsible "$id"
    plutil -replace "$5" -string "$hash" "$info"
}
seal_service Launcher launcher Raster raster NestedCDHash
seal_service Broker broker Controlled child BrokerCDHash
sign "$app" "$id" "$sandbox"
sh tests/network-child.sh "$app"
python3 -B "$study/inspect_bundle.py" "$work" "$build"
(cd / && env -i "$app/Contents/MacOS/Browser" </dev/null)
