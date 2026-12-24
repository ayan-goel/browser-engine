#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
umask 077
src=crates/platform-macos/Renderer
launcher="$src/Launcher"
study=tests/launch-pages/bound
export MACOSX_DEPLOYMENT_TARGET=14.4
mkdir -p target
work=$(mktemp -d "$(pwd -P)/target/bound-control.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/Control.app"
mac="$app/Contents/MacOS"
mkdir -p "$mac"
. "$study/../profile.sh"
page_profile release ordinary "$(sh tests/study-id.sh bound-control)"
control="$id.control"
id="$id.launcher.raster"
clang -Wall -Wextra -Werror "$study/Tool.c" -o "$mac/Raster"
codesign --force --sign - --options runtime -i "$id" "$mac/Raster"
codesign -dvvv "$mac/Raster" 2>"$work/signature"
hash=$(sed -n 's/^CDHash=//p' "$work/signature")
test "${#hash}" = 40
info="$app/Contents/Info.plist"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$control" "$info"
plutil -insert CFBundleExecutable -string Control "$info"
plutil -insert CFBundlePackageType -string APPL "$info"
plutil -insert NestedCDHash -string "$hash" "$info"
# Both tools accept the same packet and have the same signing ID. Give
# each a positive run under its own pin on either side of substitution.
clang -O2 -Wall -Wextra -Werror "$study/Tool.c" -o "$mac/Other"
codesign --force --sign - --options runtime -i "$id" "$mac/Other"
codesign -dvvv "$mac/Other" 2>"$work/other"
other=$(sed -n 's/^CDHash=//p' "$work/other")
test "${#other}" = 40
test "$hash" != "$other"
for optimization in -Onone -O; do
    clang -Wall -Wextra -Werror -fblocks -c "$launcher/PageChild.c" -o "$work/child.o"
    swiftc "$optimization" -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.4 \
        -D PACKAGED_RENDERER -module-cache-path "$(pwd -P)/target/swift-cache" \
        -import-objc-header "$launcher/PageIO.h" "$work/child.o" \
        "$identity" "$src/MessagePipe.swift" "$src/PageChannel.swift" \
        "$launcher/BoundHelper.swift" "$launcher/BoundRaster.swift" "$study/main.swift" \
        -o "$mac/Control"
    codesign --force --sign - --options runtime "$app"
    codesign --verify --deep --strict "$app"
    (cd "$work" && BOUND_CONTROL=1 "$mac/Control")
done
(cd "$work" && "$mac/Control" substitute)
cp -p "$mac/Other" "$work/second"
mv "$work/second" "$mac/Raster"
plutil -replace NestedCDHash -string "$other" "$info"
codesign --force --sign - --options runtime "$app"
codesign --verify --deep --strict "$app"
(cd "$work" && BOUND_CONTROL=1 "$mac/Control")
