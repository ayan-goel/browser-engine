#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
umask 077
src=tests/launch-binding
work=$(mktemp -d "$(cd "${TMPDIR:-/tmp}" && pwd -P)/launch-binding.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work" MACOSX_DEPLOYMENT_TARGET=14.4
mac="$work/Check.app/Contents/MacOS"
mkdir -p "$mac"
info="$work/Check.app/Contents/Info.plist"
id=local.browser-engine.launch-binding
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Check "$info"
plutil -insert CFBundlePackageType -string APPL "$info"
plutil -insert Malformed -string 0123456789abcdef0123456789abcdef0123456g "$info"

# Seal both expected hashes before the test. No run-time input selects a pin.
for marker in A B; do
    tool="$mac/$marker"
    clang -arch arm64 -O2 -Wall -Wextra -Werror "-DMARKER=\"$marker\"" "$src/Marker.c" -o "$tool"
    codesign --force --sign - --options runtime -i "$id.helper" "$tool"
    codesign --verify --strict "$tool"
    codesign -dvvv "$tool" 2>"$work/signature"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature")
    test "${#hash}" = 40
    plutil -insert "Pin$marker" -string "$hash" "$info"
done
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.4 -O \
    -module-cache-path "$work/swift-cache" crates/platform-macos/Renderer/Identity.swift \
    crates/platform-macos/Renderer/Launcher/BoundHelper.swift "$src/"*.swift -o "$mac/Check"
codesign --force --sign - --options runtime "$work/Check.app"
codesign --verify --deep --strict "$work/Check.app"
cd "$work"
"$mac/Check"
