#!/bin/sh
set -eu

app=target/RecoveryFixture.app
mkdir -p "$app/Contents/MacOS"
cp crates/protocol/macos/Info.plist "$app/Contents/Info.plist"
plutil -replace CFBundleIdentifier -string local.browser-engine.recoveryfixture "$app/Contents/Info.plist"
plutil -replace CFBundleExecutable -string RecoveryFixture "$app/Contents/Info.plist"
plutil -replace CFBundleName -string RecoveryFixture "$app/Contents/Info.plist"
clang -O2 -Wall -Wextra -Werror -I crates/platform-macos tests/macos/recovery/fixture.c \
    target/release/libbrowser.a -o "$app/Contents/MacOS/RecoveryFixture"
codesign --force --sign - --entitlements crates/protocol/macos/Worker.entitlements "$app"
codesign --verify --strict "$app"
codesign -d --entitlements - --xml "$app" > target/recovery-entitlements.plist
test "$(plutil -convert json -o - target/recovery-entitlements.plist)" = '{"com.apple.security.app-sandbox":true}'
