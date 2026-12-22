#!/bin/sh
# Bundle and sign one worker binary with only App Sandbox.
# usage: bundle.sh <worker binary> <new app path> [library]
set -eu
app=$2
mkdir -p "$app/Contents/MacOS"
cp crates/script/macos/Info.plist "$app/Contents/Info.plist"
cp "$1" "$app/Contents/MacOS/script-worker"
if [ $# -eq 3 ]; then
    mkdir -p "$app/Contents/Frameworks"
    cp "$3" "$app/Contents/Frameworks/"
    codesign --force --sign - "$app/Contents/Frameworks/$(basename "$3")"
fi
plutil -lint "$app/Contents/Info.plist" crates/script/macos/Worker.entitlements
codesign --force --sign - --entitlements crates/script/macos/Worker.entitlements "$app"
codesign --verify --strict "$app"
# Fail on any extra entitlement even when the sampled denials still pass.
entitlements=$(codesign -d --entitlements - --xml "$app/Contents/MacOS/script-worker" | plutil -convert json -o - -)
test "$entitlements" = '{"com.apple.security.app-sandbox":true}'
