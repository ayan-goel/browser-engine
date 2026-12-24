#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
case "${1:-}" in
    debug) opt=-O0; swift=-Onone ;;
    release) opt=-O2; swift=-O ;;
    *) echo 'expected debug or release' >&2; exit 2 ;;
esac
umask 077
src=tests/atomic-owner
platform=crates/platform-macos
work=$(mktemp -d "$(cd "${TMPDIR:-/private/tmp}" && pwd -P)/atomic-owner.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work" MACOSX_DEPLOYMENT_TARGET=14.4
app="$work/Driver.app"
mac="$app/Contents/MacOS"
mkdir -p "$mac"
id=local.browser-engine.atomic-owner.$(sh tests/study-id.sh atomic-owner)
info="$app/Contents/Info.plist"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Driver "$info"
plutil -insert CFBundlePackageType -string APPL "$info"

sign_fixture() {
    codesign --force --sign - --options runtime --entitlements "$2" -i "$3" "$1"
    codesign --verify --strict "$1"
    codesign -d --entitlements - --xml "$1" > "$work/signed.plist"
    PYTHONPATH=tests python3 -B - "$work/signed.plist" "$3" <<'PY'
import sys
from isolation_roles import check_grants
from pathlib import Path

expected = {"com.apple.security.app-sandbox"}
if sys.argv[2].endswith(".owner"):
    expected.add("com.apple.security.inherit")
check_grants(Path(sys.argv[1]), expected)
PY
}

compile() {
    clang -arch arm64 -std=gnu17 "$opt" -Wall -Wextra -Werror "$@"
}

# Keep the entire child path in a separate object for the import check.
compile -c "$src/worker.c" -o "$work/worker.o"
nm -uj "$work/worker.o" > "$work/imports"
python3 -B "$src/evidence.py" imports < "$work/imports"
compile "$src/owner.c" "$work/worker.o" -o "$mac/Owner"
sign_fixture "$mac/Owner" "$platform/Renderer/Launcher/Raster.entitlements" "$id.owner"
codesign -dvvv "$mac/Owner" 2>"$work/signature"
hash=$(sed -n 's/^CDHash=//p' "$work/signature")
test "${#hash}" = 40
wrong=0000000000000000000000000000000000000000
test "$hash" != "$wrong"
plutil -insert OwnerPin -string "$hash" "$info"
plutil -insert WrongPin -string "$wrong" "$info"
swiftc -swift-version 5 -warnings-as-errors -target arm64-apple-macosx14.4 "$swift" \
    -module-cache-path "$work/swift-cache" "$platform/Renderer/Identity.swift" \
    "$platform/Renderer/Launcher/BoundHelper.swift" "$src/main.swift" -o "$mac/Driver"
sign_fixture "$app" "$platform/Bundle/Browser.entitlements" "$id"
codesign --verify --deep --strict "$app"
(cd / && "$mac/Driver") > "$work/results" || { cat "$work/results"; exit 1; }
cat "$work/results"
python3 -B "$src/evidence.py" receipts < "$work/results"
