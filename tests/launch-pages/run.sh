#!/bin/sh
set -eu
test "$#" -le 1
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
host=crates/platform-macos
src="$host/Renderer"
study=tests/launch-pages
mkdir -p target
work=$(mktemp -d "$(pwd -P)/target/launch-pages.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/Browser.app"
service="$app/Contents/XPCServices/Launcher.xpc"
tool="$service/Contents/MacOS/Raster"
mkdir -p "$app/Contents/MacOS" "$app/Contents/XPCServices" "$app/Contents/Resources"
clang -O2 -Wall -Wextra -Werror -fblocks "$study/Child.c" \
    "$src/Launcher/PageChild.c" "$src/Launcher/PageSpawn.c" -o "$work/control"
"$work/control"

case "${1:-}" in
    "") ;;
    --bound-raster) sh "$study/bound/run.sh" ;;
    *) exit 2 ;;
esac
sh "$src/build-pages.sh" "$service" "$@"
cargo rustc --offline --locked --release -p protocol --features page-abi --lib --crate-type staticlib
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
    -D PACKAGED_RENDERER -module-cache-path "$(pwd -P)/target/swift-cache" \
    -import-objc-header "$src/Pages.h" "$src/Identity.swift" "$src/MessagePipe.swift" \
    "$src/PageChannel.swift" "$src/PageLease.swift" "$src/PageCall.swift" "$src/PageClient.swift" \
    "$study/"*.swift target/release/libprotocol.a -o "$app/Contents/MacOS/Browser"
cp "$host/Bundle/Info.plist" "$app/Contents"
cp crates/engine/src/font/fixture/OFL.txt "$app/Contents/Resources"
build=$(uuidgen)
plutil -replace StudyBuild -string "$build" "$app/Contents/Info.plist"
plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
id=local.browser-engine.rust
sandbox="$host/Bundle/Browser.entitlements"
sign() {
    codesign --force --sign - --options runtime -i "$2" --entitlements "$3" "$1"
    codesign --verify --strict "$1"
}
pin() {
    codesign -dvvv "$1" 2>"$work/signature"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature")
    test "${#hash}" = 40
    plutil -replace NestedCDHash -string "$hash" "$2/Contents/Info.plist"
}
sign "$tool" "$id.launcher.raster" "$src/Launcher/Raster.entitlements"
pin "$tool" "$service"
sign "$service" "$id.launcher" "$sandbox"
pin "$service" "$app"
sign "$app" "$id" "$sandbox"
codesign --verify --deep --strict "$app"
python3 -B "$study/verify.py" "$app" "$@"
