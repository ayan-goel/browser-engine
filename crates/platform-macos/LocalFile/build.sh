#!/bin/sh
# Package the browser with Open File. Ad hoc signing only.
# usage: build.sh [--checks]
# The ordinary `make browser` package never runs this and has no grant.
set -eu
. tests/rust/env.sh
test "$(uname -s -m)" = "Darwin arm64"
export MACOSX_DEPLOYMENT_TARGET=14.0 CARGO_TARGET_DIR="$PWD/target"
host=crates/platform-macos
src="$host/LocalFile"
out=target/local-file
identifier=local.browser-engine.rust
main="$host/main.swift"
checks=
case "${1:-}" in
    "") ;;
    # Checks use their own container and never open the reader's profile.
    --checks) out=target/local-file-checks identifier=local.browser-engine.localfile
              main= checks="tests/local-file/native/*.swift tests/macos/AccessChecks.swift" ;;
    *) exit 2 ;;
esac
mkdir -p "$out"
work=$(mktemp -d "$out/build.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/Browser.app"
service="$app/Contents/XPCServices/LocalPages.xpc"
worker="$service/Contents/MacOS/LocalPage"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$service/Contents/MacOS"

sh crates/script/reserve/build.sh "$worker" release
cargo build --release --offline --locked -p browser
cp crates/engine/src/font/fixture/OFL.txt "$app/Contents/Resources/"
cp "$host/Bundle/Info.plist" "$app/Contents/"
cp "$src/Service/Info.plist" "$service/Contents/"

compile() {
    swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.0 -O \
        -module-cache-path "$PWD/target/swift-build-cache" "$@"
}
clang -O2 -Wall -Wextra -Werror -mmacosx-version-min=14.0 -c "$src/Service/Spawn.c" -o "$work/Spawn.o"
compile -import-objc-header "$src/Service/Spawn.h" "$src/Channel.swift" "$src/Service/main.swift" \
    "$work/Spawn.o" -o "$service/Contents/MacOS/LocalPages"
sources=
for file in "$host"/*.swift; do
    test "$file" = "$host/main.swift" || sources="$sources $file"
done
# Repository paths have no spaces. Splitting these lists is intended.
# shellcheck disable=SC2086
compile -D LOCAL_FILE -import-objc-header "$host/Reader.h" $sources $main "$src"/*.swift $checks \
    target/release/libbrowser.a -o "$app/Contents/MacOS/Browser"

build=$(uuidgen)
set_key() { plutil -replace "$2" -string "$3" "$1/Contents/Info.plist"; }
set_key "$app" CFBundleIdentifier "$identifier"
set_key "$app" LocalFileBuild "$build"
set_key "$service" CFBundleIdentifier "$identifier.pages"
set_key "$service" ClientIdentifier "$identifier"
set_key "$service" ClientBuild "$build"

seal() {
    codesign --force --timestamp=none --sign - --options runtime -i "$2" --entitlements "$3" "$1"
    codesign --verify --strict "$1"
}
code_hash() { codesign -dvvv "$1" 2>&1 | sed -n 's/^CDHash=//p'; }
# Seal from the inside out. Each parent pins the exact code it may start.
seal "$worker" "$identifier.page" "$host/Renderer/Launcher/Raster.entitlements"
set_key "$service" WorkerIdentifier "$identifier.page"
set_key "$service" WorkerCDHash "$(code_hash "$worker")"
seal "$service" "$identifier.pages" "$host/Bundle/Browser.entitlements"
set_key "$app" PagesIdentifier "$identifier.pages"
set_key "$app" PagesCDHash "$(code_hash "$service")"
seal "$app" "$identifier" "$src/Host.entitlements"
codesign --verify --deep --strict "$app"
sh tests/network-child.sh "$app"
python3 -B tests/local-file/inspect_bundle.py "$app" "$identifier"

if test -e "$out/Browser.app"; then mv "$out/Browser.app" "$work/previous.app"; fi
mv "$app" "$out/Browser.app"
echo "Packaged $out/Browser.app"
