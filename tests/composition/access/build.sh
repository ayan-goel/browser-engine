#!/bin/sh
# Build only. The Python harness owns the endpoints and runs the controls.
set -eu
test "$(uname -s -m)" = "Darwin arm64"
: "${STUDY_ROOT:?}" "${STUDY_PORT:?}"
work=$1
host=crates/platform-macos
testdir=tests/composition/access
src="$host/Renderer"
launcher="$src/Launcher"
broker="$host/Broker"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
out="$CARGO_TARGET_DIR/release"
. "$host/Pages/signing.sh"
# Only the explicitly selected variant may use the approved local
# development identity. Pass its public pin inside the private scratch.
case "${2:-}" in
    "") select_signer --composition ;;
    --signed-bound) select_signer --signed-composition ;;
    *) exit 2 ;;
esac
printf '%s\n' "$identity" > "$work/selection"
target=14.0
sandbox="$host/Bundle/Browser.entitlements"
app="$work/Browser.app"
services="$app/Contents/XPCServices"
build=$(uuidgen)

# Keep each original Swift entry point intact behind the shared access
# guard. No notice protocol, runtime interposition or alternate XPC peer.
stage() {
    bundle=$1
    mkdir -p "$bundle/Contents/MacOS" "$work/$4"
    cp "$2/Info.plist" "$bundle/Contents/"
    plutil -replace CFBundleIdentifier -string "$5" "$bundle/Contents/Info.plist"
    info="$bundle/Contents/Info.plist"
    plutil -replace CompositionAccessRoot -string "$STUDY_ROOT" "$info"
    plutil -replace CompositionAccessPort -string "$STUDY_PORT" "$info"
    cat "$testdir/Guard.swift" "$3/main.swift" > "$work/$4/main.swift"
}
compile() {
    if test "$identity" != -; then set -- -D LOCAL_DEVELOPMENT -D PAGE_COMPOSITION "$@"; fi
    swiftc -swift-version 5 -warnings-as-errors -target "arm64-apple-macosx$target" -O \
        -module-cache-path "$CARGO_TARGET_DIR/access-swift" tests/macos/AccessChecks.swift "$@"
}
service() {
    seal "$bundle/Contents/MacOS/$1" "$2.$3" "$launcher/Raster.entitlements"
    pin_child "$bundle"
    plutil -replace ClientBuild -string "$build" "$info"
    seal "$bundle" "$2" "$sandbox"
    plutil -replace "$4" -string "$hash" "$app/Contents/Info.plist"
}

compile tests/macos/control/main.swift -o "$work/swift-control"
mkdir -p "$app/Contents/Resources" "$work/inputs" "$work/reference"
stage "$app" "$host/Bundle" tests/composition Browser "$identifier"
stage "$services/Launcher.xpc" "$launcher" "$launcher/PageService" Launcher "$identifier.launcher"
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/renderer.wasm"
cargo build --release --offline --locked -p isolator --lib --features embedded \
    --message-format=json > "$work/modules"
# Use the exact Darwin bindings from this build, even in a warm cache.
libc=$(python3 - "$work/modules" <<'PY'
import json
import sys

with open(sys.argv[1]) as file:
    path, = [name for row in map(json.loads, file) if row.get("target", {}).get("name") == "libc"
             for name in row["filenames"] if name.endswith(".rlib")]
print(path)
PY
)
rustc --edition 2024 -O -D warnings "$testdir/raster.rs" -L "dependency=$out/deps" \
    --extern libc="$libc" --extern isolator="$out/libisolator.rlib" -o "$bundle/Contents/MacOS/Raster"
clang -O2 -Wall -Wextra -Werror -fblocks -c "$launcher/PageChild.c" -o "$work/child.o"
# Link exactly one process owner. The instrumented launcher uses the
# same transfer object and the same owner selection as build-pages.sh.
if [ "$identity" = - ]; then
    clang -O2 -Wall -Wextra -Werror -fblocks -c "$launcher/PageSpawn.c" -o "$work/spawn.o"
    set -- -import-objc-header "$launcher/PageChild.h" "$work/spawn.o"
else
    target=14.4
    set -- -import-objc-header "$launcher/PageIO.h" -D BOUND_RASTER \
        "$launcher/BoundHelper.swift" "$launcher/BoundRaster.swift"
fi
compile -D PACKAGED_RENDERER "$@" "$work/child.o" \
    "$src/Identity.swift" "$src/MessagePipe.swift" "$src/PageChannel.swift" "$work/Launcher/main.swift" \
    -o "$bundle/Contents/MacOS/Launcher"
service Raster "$identifier.launcher" raster NestedCDHash
target=14.0

stage "$services/Broker.xpc" "$broker/Service" "$broker/Service" Broker "$identifier.broker"
cargo build --release --locked --offline -p broker -p resources --lib
# Discard all copies of the helper with the compiled ephemeral endpoint.
cargo build --release --locked --offline --target-dir "$work/cargo" -p broker --example checked-public
cp "$work/cargo/release/examples/checked-public" "$work/rust-control"
cp "$work/rust-control" "$bundle/Contents/MacOS/Controlled"
rustc --edition 2024 -O -D warnings "$broker/Service/bridge.rs" --crate-type staticlib \
    -L "dependency=$out/deps" --extern "broker=$out/libbroker.rlib" \
    --extern "resources=$out/libresources.rlib" -o "$work/libservice.a"
compile -D PACKAGED_RENDERER -import-objc-header "$broker/Service/Bridge.h" \
    "$src/Identity.swift" "$broker/Channel.swift" "$broker/BrokerPipe.swift" \
    "$broker/Service/BrokerService.swift" "$broker/Service/Document.swift" \
    "$broker/Service/Lease.swift" "$work/Broker/main.swift" \
    "$work/libservice.a" -o "$bundle/Contents/MacOS/Broker"
service Controlled "$identifier.broker" child BrokerCDHash

# The host alone owns the reference bytes. Preserve the signed child pins
# when assembling its entry point and test-only same-file driver extension.
plutil -replace StudyBuild -string "$build" "$app/Contents/Info.plist"
cargo run --release --offline --locked -p protocol --example launch-page -- "$work/inputs" "$work/reference"
cp "$work/reference/page-3.reply" "$app/Contents/Resources/"
cargo rustc --offline --locked --release -p session --features protocol/page-abi --lib --crate-type staticlib
cat "$host/Pages/Driver.swift" "$testdir/Refusals.swift" > "$work/Driver.swift"
compile -D PACKAGED_RENDERER -D COMPOSITION_ACCESS tests/composition/Caller.swift \
    -import-objc-header "$host/Pages/PagesBridge.h" "$work/Driver.swift" "$host/Pages/Session.swift" \
    "$src/Identity.swift" "$src/MessagePipe.swift" "$src/PageChannel.swift" \
    "$src/PageLease.swift" "$src/PageCall.swift" "$src/PageClient.swift" \
    "$broker/"*.swift "$work/Browser/main.swift" "$out/libsession.a" -o "$app/Contents/MacOS/Browser"
seal "$app" "$identifier" "$sandbox"
sh tests/network-child.sh "$app"
for control in "$work/rust-control" "$work/swift-control"; do
    codesign --force --sign - --options runtime --timestamp=none "$control"
    codesign --verify --strict "$control"
done
