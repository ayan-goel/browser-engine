#!/bin/sh
set -eu
test "$(uname -s)" = Darwin && test "$(uname -m)" = arm64
sw_vers -productVersion
rustc --version
shasum -a 256 -c crates/script/fixtures/SHA256SUMS
export CARGO_TARGET_DIR="$PWD/target/script-test"
cargo build --release --offline --locked -p script --features sandbox-test \
    --bin script-worker --example script-check
root=$(mktemp -d /private/tmp/be-script-check.XXXXXXXX)
trap 'rm -rf "$root"' EXIT
app="$root/ScriptWorker.app"
worker="$app/Contents/MacOS/script-worker"
mkdir -p "$app/Contents/MacOS"
cp crates/script/macos/Info.plist "$app/Contents/Info.plist"
cp "$CARGO_TARGET_DIR/release/script-worker" "$worker"
plutil -lint "$app/Contents/Info.plist" crates/script/macos/Worker.entitlements
codesign --force --sign - --entitlements crates/script/macos/Worker.entitlements "$app"
codesign --verify --strict "$app"
codesign -d --entitlements - --xml "$worker" > "$root/actual.plist"
# Fail on any extra entitlement even when the sampled denials still pass.
test "$(plutil -convert json -o - "$root/actual.plist")" = '{"com.apple.security.app-sandbox":true}'
otool -L "$worker" > "$root/frameworks.txt"
cat "$root/frameworks.txt"
if grep -Eq '/(Web[K]it|WebCore|JavaScriptCore)\.framework/' "$root/frameworks.txt"; then
    exit 1
fi
"$CARGO_TARGET_DIR/release/examples/script-check" "$worker" "$root"
