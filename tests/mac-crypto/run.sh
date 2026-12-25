#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
. tests/rust/env.sh
case "${1:-}" in
    debug) profile=dev; opt=-O0 ;;
    release) profile=release; opt=-O2 ;;
    *) echo 'expected debug or release' >&2; exit 2 ;;
esac
umask 077
export LC_ALL=C CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
src=tests/mac-crypto
work=$(mktemp -d "$(cd "${TMPDIR:-/tmp}" && pwd -P)/checked-crypto.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
export TMPDIR="$work"
for manifest in crates/tls/tests/chains/SHA256SUMS tests/ct-reference/SHA256SUMS "$src/SHA256SUMS"; do
    shasum -a 256 -c "$manifest"
done
sh "$src/prepare.sh" "$work" "$profile"
if test "$(uname -s)" = Linux; then
    echo 'Only the webpki admission controls run on Linux.'
    exit 0
fi
test "$(uname -s -m)" = "Darwin arm64"

# Bind the experiment to the reviewed archive. A Homebrew change requires
# fresh review before linking. The browser never consumes this library.
prefix=/opt/homebrew/opt/openssl@3
archive="$prefix/lib/libcrypto.a"
pin=074d179c9a8361e8f9143eb89a07954f4a251061dfb98a06c53f84153ed8d1b7
printf '%s  %s\n' "$pin" "$archive" | shasum -a 256 -c -
app="$work/Check.app"
bin="$app/Contents/MacOS"
data="$app/Contents/Resources"
mkdir -p "$bin" "$data"
for manifest in crates/tls/tests/chains/SHA256SUMS tests/ct-reference/SHA256SUMS "$src/SHA256SUMS"; do
    while read -r digest file; do
        mkdir -p "$data/$(dirname "$file")"
        cp "$file" "$data/$file"
        printf '%s  %s\n' "$digest" "$data/$file" | shasum -a 256 -c - >/dev/null
    done <"$manifest"
done
info="$app/Contents/Info.plist"
id=local.browser-engine.crypto.$(sh tests/study-id.sh mac-crypto)
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Check "$info"
plutil -insert CFBundlePackageType -string APPL "$info"

# Reuse the six path and twelve SCT refusals from the Linux reference.
# Static linkage avoids loading a mutable dylib from outside the sandbox.
set -- -std=c11 -Wall -Wextra -Werror "$opt" -I"$prefix/include"
cc "$@" -Dmain=historical -c tests/ct-reference/main.c -o "$work/path.o"
cc "$@" "$src/status.c" tests/ct-reference/embedded.c "$work/path.o" "$archive" -o "$bin/Check"
codesign --force --sign - --timestamp=none --options runtime -i "$id" \
    --entitlements crates/platform-macos/Bundle/Browser.entitlements "$app"
codesign --verify --strict "$app"
python3 -B tests/composition/linkage.py crypto "$bin/Check"
codesign -d --entitlements - --xml "$app" >"$work/grants.plist"
python3 -B - "$work/grants.plist" "$bin/Check" <<'PY'
import plistlib
import subprocess
import sys

with open(sys.argv[1], 'rb') as file:
    grants = plistlib.load(file)
if list(grants) != ['com.apple.security.app-sandbox'] or next(iter(grants.values())) is not True:
    raise SystemExit('Unexpected sandbox grants')
lines = subprocess.check_output(['otool', '-L', sys.argv[2]], text=True).splitlines()
if [line.strip().split(' (compatibility')[0] for line in lines[1:]] != ['/usr/lib/libSystem.B.dylib']:
    raise SystemExit('Unexpected direct dependency')
subprocess.run([sys.argv[2]], cwd="/", env={}, stdin=subprocess.DEVNULL,
               timeout=15, check=True)
PY
