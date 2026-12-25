#!/bin/sh
set -eu
. tests/rust/env.sh
umask 077
version=release
kind=ordinary
case "${1:-}" in debug|release) version=$1; shift ;; esac
if [ "${1:-}" = --paint ]; then kind=paint; shift; fi
test "$#" -le 1
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
host=crates/platform-macos
src="$host/Renderer"
study=tests/launch-pages
mkdir -p target
work=$(mktemp -d "$(pwd -P)/target/launch-pages.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
build=$(sh tests/study-id.sh "launch-pages-$version-$kind${1:-}")
. "$study/profile.sh"
page_profile "$version" "$kind" "$build"
app="$work/Browser.app"
service="$app/Contents/XPCServices/Launcher.xpc"
tool="$service/Contents/MacOS/Raster"
mkdir -p "$app/Contents/MacOS" "$app/Contents/XPCServices" "$app/Contents/Resources"
clang "$cc" -DLAUNCH_COUNTS -Wall -Wextra -Werror -fblocks "$study/Child.c" \
    "$src/Launcher/PageChild.c" "$src/Launcher/PageHeld.c" -o "$work/control"
"$work/control"
clang "$cc" -Wall -Wextra -Werror -fblocks "$study/Wait.c" "$src/Launcher/PageChild.c" -o "$work/wait"
"$work/wait"

case "${1:-}" in
    "") ;;
    --bound-raster)
        if [ "$kind" = ordinary ]; then sh "$study/bound/run.sh"; fi
        ;;
    *) exit 2 ;;
esac
sh "$src/build-pages.sh" "$service" --fixture "$version" "$kind" "$build" "${1:-}"
cargo rustc --offline --locked --profile "$profile" -p protocol --features page-abi --lib --crate-type staticlib
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 "$swift" \
    -D PACKAGED_RENDERER -module-cache-path "$(pwd -P)/target/swift-cache" \
    -import-objc-header "$src/Pages.h" "$identity" "$src/MessagePipe.swift" \
    "$src/PageChannel.swift" "$src/PageLease.swift" "$src/PageCall.swift" "$src/PageClient.swift" \
    "$study/"*.swift "target/$out/libprotocol.a" -o "$app/Contents/MacOS/Browser"
cp "$host/Bundle/Info.plist" "$app/Contents"
cp crates/engine/src/font/fixture/OFL.txt "$app/Contents/Resources"
plutil -replace CFBundleIdentifier -string "$id" "$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$id.launcher" "$service/Contents/Info.plist"
plutil -replace StudyBuild -string "$build" "$app/Contents/Info.plist"
plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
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
python3 -B "$study/verify.py" "$app" "$id" "$kind" "$@"
