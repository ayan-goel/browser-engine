#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$(pwd -P)/target"
mkdir -p "$CARGO_TARGET_DIR"
host=crates/platform-macos
src="$host/Renderer"
mode=${1:---composition}
test "$#" -le 2
unset COMPOSITION_COUNTS
extra=
if test "$#" = 2; then
    test "$mode" = --signed-composition || exit 2
    case "$2" in
        --evidence)
            extra=$(git write-tree)
            git diff --quiet
            test -z "$(git ls-files --others --exclude-standard)" ;;
        --team-seal) extra=team ;;
        *) exit 2 ;;
    esac
fi
. "$host/Pages/signing.sh"
select_signer "$mode"
work=$(mktemp -d "$CARGO_TARGET_DIR/composition.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
# One Rust archive owns the session and both wire validators. The
# reference is external to both services and never used as their input.
mkdir "$work/inputs" "$work/reference"
cargo run --release --offline --locked -p protocol --example launch-page -- "$work/inputs" "$work/reference"
cargo rustc --offline --locked --release -p session --features protocol/page-abi --lib --crate-type staticlib

# Assemble one complete signed bundle in the given new folder.
assemble() {
    app="$1/Browser.app"
    service="$app/Contents/XPCServices/Launcher.xpc"
    tool="$service/Contents/MacOS/Raster"
    mkdir -p "$app/Contents/MacOS" "$app/Contents/XPCServices" "$app/Contents/Resources"
    cp "$work/reference/page-3.reply" "$app/Contents/Resources/"
    cp "$host/Bundle/Info.plist" "$app/Contents"
    plutil -replace CFBundleIdentifier -string "$identifier" "$app/Contents/Info.plist"
    build=$(uuidgen)
    plutil -replace StudyBuild -string "$build" "$app/Contents/Info.plist"
    sh "$src/build-pages.sh" "$service" "$mode"
    plutil -replace CFBundleIdentifier -string "$identifier.launcher" "$service/Contents/Info.plist"
    plutil -replace ClientBuild -string "$build" "$service/Contents/Info.plist"
    sandbox="$host/Bundle/Browser.entitlements"
    seal "$tool" "$identifier.launcher.raster" "$src/Launcher/Raster.entitlements"
    pin_child "$service"
    seal "$service" "$identifier.launcher" "$sandbox"
    plutil -replace NestedCDHash -string "$hash" "$app/Contents/Info.plist"
    sh "$host/Broker/package.sh" "$app" "$build" "$mode"

    set --
    if test "$identity" != -; then set -- -D LOCAL_DEVELOPMENT; fi
    if test "${COMPOSITION_COUNTS:-}" = 1; then set -- "$@" -D LAUNCH_COUNTS; fi
    swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
        -D PACKAGED_RENDERER -D PAGE_COMPOSITION "$@" -module-cache-path "$CARGO_TARGET_DIR/composed-swift" \
        -import-objc-header "$host/Pages/PagesBridge.h" "$host/Pages/"*.swift \
        "$src/Identity.swift" "$src/MessagePipe.swift" "$src/PageChannel.swift" \
        "$src/PageLease.swift" "$src/PageCall.swift" "$src/PageClient.swift" \
        "$host/Broker/"*.swift tests/composition/*.swift tests/launch-pages/Fixture.swift target/release/libsession.a \
        -o "$app/Contents/MacOS/Browser"
    seal "$app" "$identifier" "$sandbox"
    codesign --verify --strict --deep "$app"
    sh tests/network-child.sh "$app"
}
mkdir "$work/ordinary" "$work/counted"
assemble "$work/ordinary"
python3 -B tests/composition/test_pins.py
set --
case "$extra" in
    team) set -- --team-seal ;;
    "") ;;
    *) set -- --evidence "$extra" ;;
esac
printf '%s\n' "$identity" | python3 -B tests/composition/verify.py "$app" "$identifier" "$@"

# A second copy differs only in that both launch owners count their workers.
# Build it last, so its library never stands in for the ordinary one above.
export COMPOSITION_COUNTS=1
assemble "$work/counted"
printf '%s\n' "$identity" | python3 -B tests/composition/verify.py "$app" "$identifier" --counted
