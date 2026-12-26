#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/packaged-broker.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
host=crates/platform-macos
app="$work/Browser.app"
testdir=tests/packaged-broker
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$host/Bundle/Info.plist" "$app/Contents"
cp tests/fixtures/color.html tests/fixtures/color.css tests/fixtures/pattern.png "$app/Contents/Resources"
compile() {
    swiftc -swift-version 5 -warnings-as-errors -O -target arm64-apple-macosx14.0 \
        -module-cache-path "$CARGO_TARGET_DIR/broker-swift" "$@"
}
client() {
    compile -D PACKAGED_RENDERER "$@" "$host/Renderer/Identity.swift" \
    "$host/Broker/"*.swift "$testdir/"*.swift -o "$app/Contents/MacOS/Browser"
}
client
build=$(uuidgen)
plutil -replace StudyBuild -string "$build" "$app/Contents/Info.plist"
sh "$host/Broker/package.sh" "$app" "$build"
codesign --force --sign - --options runtime -i local.browser-engine.rust \
    --entitlements "$host/Bundle/Browser.entitlements" "$app"
codesign --verify --deep --strict "$app"
service="$app/Contents/XPCServices/Broker.xpc/Contents/MacOS"
for role in "$app/Contents/MacOS/Browser" "$service/Broker" "$service/Controlled"; do
    python3 -B tests/composition/linkage.py browser "$role"
done
"$app/Contents/MacOS/Browser"
"$app/Contents/MacOS/Browser" malformed
client -D BROKER_CHECKS
compile tests/macos/AccessChecks.swift tests/macos/control/main.swift -o "$work/control"
python3 "$testdir/check.py" "$work"
sh "$testdir/bridge.sh" "$CARGO_TARGET_DIR/release"
