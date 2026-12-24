#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
case "${1:-}" in
    debug) opt=-O0 ;;
    release) opt=-O2 ;;
    *) echo 'expected debug or release' >&2; exit 2 ;;
esac
umask 077
src=tests/owned-launch
platform=crates/platform-macos
work=$(mktemp -d "$(cd "${TMPDIR:-/private/tmp}" && pwd -P)/owned-launch.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work" MACOSX_DEPLOYMENT_TARGET=14.0
app="$work/Owner.app"
mac="$app/Contents/MacOS"
id=local.browser-engine.owned-launch.$(sh tests/study-id.sh owned-launch)
mkdir -p "$mac"
info="$app/Contents/Info.plist"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Owner "$info"
plutil -insert CFBundlePackageType -string APPL "$info"

compile() {
    clang -arch arm64 -std=gnu17 "$opt" -Wall -Wextra -Werror "$@"
}

sign_fixture() {
    codesign --force --sign - --options runtime --entitlements "$2" -i "$3" "$1"
    codesign --verify --strict "$1"
    codesign -d --entitlements - --xml "$1" > "$work/signed.plist"
    python3 -B - "$work/signed.plist" "$4" <<'PY'
import plistlib
import sys

expected = {"com.apple.security.app-sandbox": True}
if sys.argv[2] == "child":
    expected["com.apple.security.inherit"] = True
with open(sys.argv[1], "rb") as stream:
    grants = plistlib.load(stream)
if grants.keys() != expected.keys() or not all(v is True for v in grants.values()):
    raise SystemExit("unexpected signed entitlements")
PY
}

# Build and verify each pin independently of the running parent. Both
# tools use the same signing identifier so only the hash distinguishes B.
for marker in A B; do
    tool="$mac/$marker"
    compile "-DMARKER=\"$marker\"" "$src/child.c" -o "$tool"
    sign_fixture "$tool" "$platform/Renderer/Launcher/Raster.entitlements" "$id.child" child
    codesign -dvvv "$tool" 2>"$work/signature"
    hash=$(sed -n 's/^CDHash=//p' "$work/signature")
    test "${#hash}" = 40
    case "$hash" in *[!0-9a-f]*) exit 1 ;; esac
    codesign --verify --strict -R="identifier \"$id.child\" and cdhash H\"$hash\"" "$tool"
    if test "$marker" = A; then pin_a=$hash; else pin_b=$hash; fi
done
test "$pin_a" != "$pin_b"
compile "-DROLE=\"$id.child\"" "-DPIN_A=\"$pin_a\"" "-DPIN_B=\"$pin_b\"" \
    "-DTOOLS=\"$mac/\"" "$src/owner.c" "$src/identity.c" "$src/spawn.c" \
    -framework Security -framework CoreFoundation -o "$mac/Owner"
sign_fixture "$app" "$platform/Bundle/Browser.entitlements" "$id" parent
codesign --verify --deep --strict "$app"
(cd / && "$mac/Owner") > "$work/receipts"
cat "$work/receipts"
python3 -B "$src/receipts.py" < "$work/receipts"
