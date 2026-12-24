#!/bin/sh
set -eu
test "$(uname -s -m)" = "Darwin arm64"
case "${1:-}" in
    debug) opt=-O0 ;;
    release) opt=-O2 ;;
    *) echo 'expected debug or release' >&2; exit 2 ;;
esac
umask 077
src=tests/owned-admission
platform=crates/platform-macos
work=$(mktemp -d "$(cd "${TMPDIR:-/private/tmp}" && pwd -P)/owned-admission.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
export TMPDIR="$work" MACOSX_DEPLOYMENT_TARGET=14.0
app="$work/Admission.app"
mac="$app/Contents/MacOS"
id=local.browser-engine.owned-admission.$(sh tests/study-id.sh owned-admission)
mkdir -p "$mac"
info="$app/Contents/Info.plist"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Admission "$info"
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

compile "$src/test_gate.c" -o "$work/test_gate"
"$work/test_gate"
python3 -B "$src/test_check.py"

tool="$mac/Fixture"
compile "$src/child.c" -o "$tool"
sign_fixture "$tool" "$platform/Renderer/Launcher/Raster.entitlements" "$id.fixture" child
codesign -dvvv "$tool" 2>"$work/signature"
hash=$(sed -n 's/^CDHash=//p' "$work/signature")
test "${#hash}" = 40
case "$hash" in *[!0-9a-f]*) exit 1 ;; esac
codesign --verify --strict -R="identifier \"$id.fixture\" and cdhash H\"$hash\"" "$tool"
# Seal both the authentic pin and a distinct negative control before
# signing the parent. No runtime caller chooses a role, PID or path.
other=0000000000000000000000000000000000000000
test "$hash" != "$other"
compile "-DROLE=\"$id.fixture\"" "-DPIN=\"$hash\"" "-DOTHER_PIN=\"$other\"" \
    "-DTOOL=\"$tool\"" "$src/owner.c" "$src/exchange.c" tests/owned-launch/identity.c \
    -framework Security -framework CoreFoundation -o "$mac/Admission"
sign_fixture "$app" "$platform/Bundle/Browser.entitlements" "$id" parent
codesign --verify --deep --strict "$app"
(cd / && "$mac/Admission") > "$work/receipts"
cat "$work/receipts"
python3 -B "$src/check.py" < "$work/receipts"
