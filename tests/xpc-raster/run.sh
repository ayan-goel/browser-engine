#!/bin/sh
set -eu
. tests/rust/env.sh
umask 077
test "$(uname -s -m)" = "Darwin arm64"
test "$#" = 1 || test "$#" = 2
case "${2:-}" in
    "") development=0 ;;
    --development) development=1 ;;
    *) exit 2 ;;
esac
case "$1" in
    debug) profile=dev; opt=-Onone ;;
    release) profile=release; opt=-O ;;
    *) exit 2 ;;
esac

cd "$(pwd -P)"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target" CARGO_BUILD_JOBS=1
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/xpc-raster.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
study=tests/xpc-raster
app="$work/Study.app"
service="$app/Contents/XPCServices/Renderer.xpc"
mkdir -p "$app/Contents/MacOS" "$service/Contents/MacOS" "$app/Contents/Resources"
cp crates/engine/src/font/fixture/OFL.txt "$app/Contents/Resources/"
cp crates/protocol/macos/Info.plist "$app/Contents/"
cp tests/macos/xpc/Info.plist "$service/Contents/"

# Keep both roles unique per variant. Use the ordinary requirement builders
# with a private compile-time client name, never a runtime selector.
build=$(sh tests/study-id.sh "xpc-raster-$1-$development")
case "$build" in *[!0-9A-F-]*) exit 1 ;; esac
test "${#build}" = 36
client="local.browser-engine.xpc-raster-$build"
original=local.browser-engine.rust
if test "$development" = 1; then original=$original.signedcheck; fi
sed "s/\"$original\"/\"$client\"/" crates/platform-macos/Renderer/Identity.swift \
    > "$work/Identity.swift"
grep -qF "static let client = \"$client\"" "$work/Identity.swift"

sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/renderer.wasm"
cargo build --offline --locked -p isolator --lib --features host-probe --profile "$profile"
compile() {
    if test "$development" = 1; then set -- -D LOCAL_DEVELOPMENT "$@"; fi
    swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 "$opt" \
        -module-cache-path "$work/swift" -D PACKAGED_RENDERER -Xlinker -dead_strip \
        "$work/Identity.swift" tests/macos/FixtureFrame.swift "$study/Study.swift" "$@"
}
compile "$study/client/main.swift" -o "$app/Contents/MacOS/Study"
compile -import-objc-header tests/macos/xpc/Service.h "$study/service/main.swift" \
    "target/$1/libisolator.a" -o "$service/Contents/MacOS/Renderer"

sign() {
    codesign --force --sign - --timestamp=none --options runtime -i "$2" \
        --entitlements crates/platform-macos/Bundle/Browser.entitlements "$1"
}
info="$service/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$client.renderer" "$info"
plutil -insert ClientBuild -string "$build" "$info"
if test "$development" = 1; then
    # The temporary service signature determines the actual selected team.
    # Never choose credentials from the service plist.
    . crates/platform-macos/Pages/signing.sh
    select_signer --signed-composition
    seal "$service" "$client.renderer" crates/platform-macos/Bundle/Browser.entitlements
else
    sign "$service" "$client.renderer"
fi
codesign -dvvv "$service" 2>"$work/signature"
digest=$(sed -n 's/^CDHash=//p' "$work/signature")
test "${#digest}" = 40

# The outer signature covers the inner pin. A reverse CDHash would
# depend on itself, so pair the caller by identifier and signed UUID.
info="$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string "$client" "$info"
plutil -replace CFBundleExecutable -string Study "$info"
plutil -replace CFBundleName -string Study "$info"
plutil -insert StudyBuild -string "$build" "$info"
plutil -insert NestedCDHash -string "$digest" "$info"
if test "$development" = 1; then
    printf '%s\n%s\n' "$identity" "$team" | python3 -B "$study/development.py" "$app" "$build"
else
    sign "$app" "$client"
    python3 -B "$study/evidence.py" "$app" "$build"
fi
sh tests/network-child.sh "$app"
(cd / && env -i "$app/Contents/MacOS/Study" </dev/null)
