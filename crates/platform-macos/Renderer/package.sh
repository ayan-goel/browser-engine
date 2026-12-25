#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
host=crates/platform-macos
src="$host/Renderer"
out=target/isolated
identity=-
identifier=local.browser-engine.rust
case "${1:-}" in
    "") ;;
    --development)
        # Select exactly one existing Apple Development identity. Never
        # enroll, create a key or fall back to ad hoc on a signing failure.
        out=target/development
        identifier=local.browser-engine.rust.signedcheck
        identity=$(security find-identity -v -p codesigning |
            awk '/"Apple Development:/ {print toupper($2)}')
        if ! test "${#identity}" = 40 || ! printf '%s' "$identity" | grep -Eq '^[0-9A-F]{40}$'; then
            echo "Expected one valid Apple Development identity." >&2
            exit 1
        fi
        ;;
    *) exit 2 ;;
esac
mkdir -p "$out"
work=$(mktemp -d "$out/build.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/Browser.app"
service="$app/Contents/XPCServices/Launcher.xpc"
raster="$service/Contents/MacOS/Raster"
mkdir -p "$app/Contents/MacOS" "$service/Contents/MacOS"
mkdir -p "$app/Contents/Resources" "$service/Contents/Resources"

# Build the ordinary tool in a dedicated step. Never copy an interpreter
# left in target by a probe, checkpoint or test-enabled invocation.
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo build --release --offline --locked -p isolator --features embedded --bin isolated-renderer
cp target/release/isolated-renderer "$raster"
cargo build --release --offline --locked -p browser
cargo run --release --offline --locked -p protocol --example launch-page -- \
    "$service/Contents/Resources" "$app/Contents/Resources"
cp crates/engine/src/font/fixture/OFL.txt "$app/Contents/Resources"
cp "$host/Bundle/Info.plist" "$app/Contents"
cp "$src/Launcher/Info.plist" "$service/Contents"

compile() {
    if test "$identity" != -; then set -- -D LOCAL_DEVELOPMENT "$@"; fi
    swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
        -D PACKAGED_RENDERER -module-cache-path "$(pwd -P)/$out/swift-cache" \
        "$src/Channel.swift" "$src/Identity.swift" "$src/MessagePipe.swift" "$@"
}
clang -fblocks -DPACKAGED_RENDERER -O2 -Wall -Wextra -Werror -c "$src/Launcher/Child.c" -o "$work/Child.o"
compile -Xcc -DPACKAGED_RENDERER -import-objc-header "$src/Launcher/Child.h" \
    "$src/Launcher/main.swift" "$work/Child.o" -o "$service/Contents/MacOS/Launcher"
compile -import-objc-header "$host/Reader.h" "$host/"*.swift "$src/Client.swift" "$src/Lease.swift" "$src/PackagedTab.swift" \
    target/release/libbrowser.a -o "$app/Contents/MacOS/Browser"

# Keep development containers separate from the reader and the ad hoc
# diagnostics. Never switch the owner of an existing sandbox directory.
plutil -replace CFBundleIdentifier -string "$identifier" "$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$identifier.launcher" "$service/Contents/Info.plist"

# App Sandbox denies the launcher access to the enclosing executable.
# ADR 050 binds this offline build only, without a publisher identity.
build=$(uuidgen)
plutil -replace StudyBuild -string "$build" "$app/Contents/Info.plist"
plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
sign() {
    codesign --force --timestamp=none --sign "$identity" --options runtime -i "$2" --entitlements "$3" "$1"
    codesign --verify --strict "$1"
}
pin() {
    codesign -dvvv "$1" 2>"$work/signature"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature")
    test "${#hash}" = 40
    plutil -replace NestedCDHash -string "$hash" "$2/Contents/Info.plist"
}
sign "$raster" "$identifier.launcher.raster" "$src/Launcher/Raster.entitlements"
pin "$raster" "$service"
if test "$identity" != -; then
    team=$(sed -n 's/^TeamIdentifier=//p' "$work/signature")
    test "${#team}" = 10 && printf '%s' "$team" | grep -Eq '^[A-Z0-9]{10}$' || exit 1
    grep -q '^Authority=Apple Development:' "$work/signature" || exit 1
    plutil -replace DevelopmentLeaf -string "$identity" "$service/Contents/Info.plist"
    plutil -replace DevelopmentTeam -string "$team" "$service/Contents/Info.plist"
fi
sign "$service" "$identifier.launcher" "$host/Bundle/Browser.entitlements"
pin "$service" "$app"
sign "$app" "$identifier" "$host/Bundle/Browser.entitlements"
codesign --verify --deep --strict "$app"
sh tests/network-child.sh "$app"
if test -e "$out/Browser.app"; then
    mv "$out/Browser.app" "$work/previous.app"
fi
mv "$app" "$out/Browser.app"
