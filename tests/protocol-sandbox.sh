#!/bin/sh
set -eu
. tests/rust/env.sh

test "$(uname -s)" = Darwin && test "$(uname -m)" = arm64 || {
    echo 'Requires an Apple Silicon Mac.' >&2
    exit 1
}
sw_vers -productVersion
rustc --version
export CARGO_TARGET_DIR="$PWD/target/protocol-test"
cargo build --release --offline --locked -p protocol --features sandbox-test \
    --bin fixture-worker --example sandbox-check

# Sign a private copy so Cargo and concurrent development builds stay untouched.
bundle=$(mktemp -d "$CARGO_TARGET_DIR/worker.XXXXXXXX")
trap 'rm -rf "$bundle"' EXIT
root=$(mktemp -d /private/tmp/be-protocol-check.XXXXXXXX)
trap 'rm -rf "$bundle" "$root"' EXIT
app="$bundle/FixtureWorker.app"
worker="$app/Contents/MacOS/fixture-worker"
mkdir -p "$app/Contents/MacOS"
cp crates/protocol/macos/Info.plist "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist" crates/protocol/macos/Worker.entitlements
test "$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist")" = local.browser-engine.fixture-worker
cp "$CARGO_TARGET_DIR/release/fixture-worker" "$worker"
codesign --force --sign - \
    --entitlements crates/protocol/macos/Worker.entitlements "$app"
codesign --verify --strict "$app"
codesign -d --entitlements - --xml "$worker" > "$bundle/actual.plist"
# Require the exact signed dictionary. A new worker privilege must fail this
# test even if one of the individual denial probes still happens to pass.
plutil -lint "$bundle/actual.plist"
test "$(plutil -convert json -o - "$bundle/actual.plist")" = '{"com.apple.security.app-sandbox":true}'
otool -L "$worker" > "$bundle/frameworks.txt"
cat "$bundle/frameworks.txt"
if grep -Eq '/(Web[K]it|WebCore|JavaScriptCore)\.framework/' "$bundle/frameworks.txt"; then
    exit 1
fi
"$CARGO_TARGET_DIR/release/examples/sandbox-check" "$worker" "$root"

# A fresh driver per sample keeps earlier children and RSS peaks out of rusage.
python3 tests/protocol-images.py "$root"
for case in layout raster; do
    for run in warmup 1 2 3; do
        "$CARGO_TARGET_DIR/release/examples/sandbox-check" "$worker" "$root" "$case" "$run"
    done
done
