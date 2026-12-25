#!/bin/sh
# Build the real workers, sign them with the existing local development
# identity and run every launch case. No window, network or user data.
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
case "${1:-}" in
    debug) profile=dev; out=debug; cc=-O0; swift=-Onone; rust=-Copt-level=0 ;;
    release) profile=release; out=release; cc=-O2; swift=-O; rust=-O ;;
    *) echo 'expected debug or release' >&2; exit 2 ;;
esac
umask 077
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
study=tests/verified-launch
host=crates/platform-macos
src="$host/Renderer"
launcher="$src/Launcher"
inherit="$launcher/Raster.entitlements"
python3 -B "$study/test_check.py"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/verified-launch.XXXXXXXX")
# The access probe opens only these two empty files and this listener.
root=$(mktemp -d /private/tmp/be-host.verified-launch.XXXXXXXX)
trap 'kill "$listener" 2>/dev/null || true; rm -rf "$work" "$root"' EXIT
mkdir "$root/profile"
: > "$root/document"
: > "$root/profile/history"
python3 -B "$study/listen.py" "$work/port" &
listener=$!
until test -s "$work/port"; do sleep 0.05; done
port=$(cat "$work/port")

app="$work/Verified.app"
mac="$app/Contents/MacOS"
info="$app/Contents/Info.plist"
id=local.browser-engine.verified-launch.$(sh tests/study-id.sh verified-launch)
mkdir -p "$mac"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Verified "$info"
plutil -insert CFBundlePackageType -string APPL "$info"
sed "s/local.browser-engine.rust.signedcheck/$id/" "$src/Identity.swift" > "$work/Identity.swift"
grep -qF "static let client = \"$id\"" "$work/Identity.swift"

sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/renderer.wasm"
build() { cargo build --profile "$profile" --locked --offline "$@"; }
build -p isolator --features embedded --bin isolated-renderer
cp "$CARGO_TARGET_DIR/$out/isolated-renderer" "$work/Raster"
build -p isolator --features launch-faults --bin isolated-renderer
cp "$CARGO_TARGET_DIR/$out/isolated-renderer" "$work/FaultyRaster"
build -p broker --example public-broker
cp "$CARGO_TARGET_DIR/$out/examples/public-broker" "$work/Controlled"
cargo rustc --profile "$profile" --locked --offline -p broker --example public-broker -- --cfg test
cp "$CARGO_TARGET_DIR/$out/examples/public-broker" "$work/FaultyControlled"
STUDY_ROOT="$root" STUDY_PORT="$port" build -p broker --example checked-public
cp "$CARGO_TARGET_DIR/$out/examples/checked-public" "$work/ProbeControlled"
"$work/ProbeControlled" --positive-control
# Neither ordinary worker may contain a deliberate fault.
for name in Raster Controlled; do
    if LC_ALL=C grep -aqE 'V4-fault|BR-fault' "$work/$name"; then exit 1; fi
    LC_ALL=C grep -aqE 'V4-fault|BR-fault' "$work/Faulty$name"
done
build -p broker -p resources -p protocol --features protocol/page-abi --lib
deps="$CARGO_TARGET_DIR/$out"
rustc --edition 2024 "$rust" -D warnings "$study/broker.rs" --crate-type staticlib \
    -L "dependency=$deps/deps" --extern "broker=$deps/libbroker.rlib" \
    --extern "resources=$deps/libresources.rlib" --extern "protocol=$deps/libprotocol.rlib" \
    -o "$work/libstudy.a"

. "$host/Pages/signing.sh"
select_signer --signed-composition
place() { # new name, source, role, pin key
    cp "$work/$2" "$mac/$1"
    seal "$mac/$1" "$3" "$inherit"
    plutil -insert "$4" -string "$hash" "$info"
}
signer=$identity
raster="$id.launcher.raster"
child="$id.broker.child"
place Raster Raster "$raster" Raster
place FaultyRaster FaultyRaster "$raster" FaultyRaster
place MisnamedRaster Raster "$raster.other" MisnamedRaster
place Controlled Controlled "$child" Controlled
place FaultyControlled FaultyControlled "$child" FaultyControlled
place ProbeControlled ProbeControlled "$child" ProbeControlled
place MisnamedControlled Controlled "$child.other" MisnamedControlled
# Each role's wrong image is the other role's real program.
place OtherRaster Controlled "$raster" OtherRaster
place OtherControlled Raster "$child" OtherControlled
identity=-
place LooseRaster Raster "$raster" LooseRaster
place LooseControlled Controlled "$child" LooseControlled
identity=$signer
plutil -insert DevelopmentLeaf -string "$identity" "$info"
plutil -insert DevelopmentTeam -string "$team" "$info"

clang "$cc" -Wall -Wextra -Werror -fblocks -c "$launcher/PageChild.c" -o "$work/child.o"
clang "$cc" -Wall -Wextra -Werror -fblocks -c "$launcher/PageHeld.c" -o "$work/held.o"
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 "$swift" \
    -D PACKAGED_RENDERER -D LOCAL_DEVELOPMENT -module-cache-path "$CARGO_TARGET_DIR/study-swift" \
    -import-objc-header "$study/Harness.h" "$work/Identity.swift" "$src/MessagePipe.swift" \
    "$src/PageChannel.swift" "$src/PageLease.swift" "$src/PageCall.swift" \
    "$host/Broker/Channel.swift" "$host/Broker/BrokerPipe.swift" \
    tests/launch-pages/Fixture.swift "$study/"*.swift \
    "$work/child.o" "$work/held.o" "$work/libstudy.a" -o "$mac/Verified"
seal "$app" "$id" "$host/Bundle/Browser.entitlements"
codesign --verify --deep --strict "$app"
sh tests/network-child.sh "$app"
python3 -B "$study/harness.py" "$mac"
# The listener ends itself with an error on any unexpected connection.
kill -0 "$listener"
test ! -s "$root/document" && test ! -s "$root/profile/history"
