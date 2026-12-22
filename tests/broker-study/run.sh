#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
study=tests/broker-study
cargo build --release --locked --offline -p broker -p resources --lib --example controlled-broker
grep -E 'tests/fixtures/(color|pattern)\.' tests/fixtures/SHA256SUMS | shasum -a 256 -c -
work=$(mktemp -d "$PWD/target/broker-study.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
template="$work/Host.app"
service="$template/Contents/XPCServices/Broker.xpc"
mkdir -p "$template/Contents/MacOS" "$template/Contents/Resources" "$service/Contents/MacOS"
cp tests/fixtures/color.html tests/fixtures/color.css "$template/Contents/Resources/"
cp target/release/examples/controlled-broker "$service/Contents/MacOS/Controlled"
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
        "$study/Study.swift" tests/launch-study/Identity.swift "$@"
}
compile_study "$study/client/"*.swift -o "$template/Contents/MacOS/Host"
compile_study -import-objc-header "$study/service/Study.h" "$study/service/main.swift" \
    "$work/libstudy.a" -o "$service/Contents/MacOS/Broker"

id=local.browser-engine.broker-study
sandbox=crates/protocol/macos/Worker.entitlements
cp crates/protocol/macos/Info.plist "$template/Contents/Info.plist"
cp tests/macos/xpc/Info.plist "$service/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$id" "$template/Contents/Info.plist"
plutil -replace CFBundleExecutable -string Host "$template/Contents/Info.plist"
plutil -replace CFBundleName -string Host "$template/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$id.service" "$service/Contents/Info.plist"
plutil -replace CFBundleExecutable -string Broker "$service/Contents/Info.plist"
cp "$sandbox" "$work/inherit.plist"
/usr/libexec/PlistBuddy -c 'Add :com.apple.security.inherit bool true' "$work/inherit.plist"

sign_bundle() {
    codesign --force --sign - --options runtime -i "$2" --entitlements "$3" "$1"
    codesign --verify --strict "$1"
    codesign -d --entitlements - --xml "$1" > "$work/signed.plist"
    python3 - "$work/signed.plist" "$3" <<'PY'
import plistlib, sys
expected = {"com.apple.security.app-sandbox": True}
if sys.argv[2].endswith("/inherit.plist"):
    expected["com.apple.security.inherit"] = True
with open(sys.argv[1], "rb") as stream:
    actual = plistlib.load(stream)
if actual != expected or any(value is not True for value in actual.values()):
    raise SystemExit("Unexpected sandbox rights")
PY
    codesign -dvvv "$1" 2> "$work/signature.txt"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature.txt")
    test "${#hash}" = 40
}

# Sign inside out. Each negative case changes a single expectation.
sign_bundle "$service/Contents/MacOS/Controlled" "$id.service.controlled" "$work/inherit.plist"
tool_hash=$hash
wrong=0000000000000000000000000000000000000000
build=$(uuidgen)
for case_name in normal client service tool; do
    app="$work/$case_name/Host.app"
    service="$app/Contents/XPCServices/Broker.xpc"
    mkdir "$work/$case_name"
    cp -R "$template" "$app"
    client_build=$build
    if test "$case_name" = client; then client_build=$(uuidgen); fi
    plutil -replace StudyBuild -string "$client_build" "$app/Contents/Info.plist"
    plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
    expected=$tool_hash
    if test "$case_name" = tool; then expected=$wrong; fi
    plutil -replace NestedCDHash -string "$expected" "$service/Contents/Info.plist"
    sign_bundle "$service" "$id.service" "$sandbox"
    if test "$case_name" = normal; then service_hash=$hash; fi
    if test "$case_name" = client; then test "$hash" = "$service_hash"; fi
    if test "$case_name" = service; then hash=$wrong; fi
    plutil -replace NestedCDHash -string "$hash" "$app/Contents/Info.plist"
    sign_bundle "$app" "$id" "$sandbox"
    codesign --verify --deep --strict "$app"
    if test "$case_name" = normal; then
        "$app/Contents/MacOS/Host"
    else
        "$app/Contents/MacOS/Host" "$case_name"
    fi
done
