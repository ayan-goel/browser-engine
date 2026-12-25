#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
. tests/rust/env.sh
case "${1:-}" in
    debug) profile=; opt=-Onone ;;
    release) profile=--release; opt=-O ;;
    *) echo 'expected debug or release' >&2; exit 2 ;;
esac
umask 077
src=tests/offline-trust
work=$(mktemp -d "$(cd "${TMPDIR:-/tmp}" && pwd -P)/offline-trust.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
export TMPDIR="$work" CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
export CHECKED_FIXTURE="$work/Fixture.swift"
shasum -a 256 -c crates/tls/tests/chains/SHA256SUMS
shasum -a 256 -c tests/ct-reference/SHA256SUMS

# Give the test access to the existing private path tests in a disposable
# workspace. No test export, path override or clock hook enters the product.
cp Cargo.toml Cargo.lock "$work/"
mkdir "$work/crates"
for crate in crates/*/Cargo.toml; do
    dir=${crate%/*}
    if test "$dir" != crates/tls; then
        ln -s "$PWD/$dir" "$work/$dir"
    fi
done
cp -R crates/tls "$work/crates/"
roots="$work/crates/tls/src/certificate/roots"
cp "$src/fixture.rs" tests/ct-reference/amazon-root-ca-3.der "$roots/"
printf '\n#[path = "fixture.rs"]\nmod fixture;\n' >> "$roots/paths.rs"
(
    cd "$work"
    cargo test --frozen -p tls --lib $profile certificate::roots::paths::
    test -s "$CHECKED_FIXTURE"
    cargo clippy --frozen -p tls --lib --tests $profile -- -D warnings
)
if test "$(uname -s)" = Linux; then
    echo 'webpki controls only. No platform evaluation on Linux.'
    exit 0
fi
test "$(uname -s -m)" = "Darwin arm64"

export SWIFT_MODULE_CACHE_PATH="$work/swift-cache" CLANG_MODULE_CACHE_PATH="$work/clang-cache"
app="$work/Offline.app"
mac="$app/Contents/MacOS"
mkdir -p "$mac"
id=local.browser-engine.offline-trust.$(sh tests/study-id.sh offline-trust)
info="$app/Contents/Info.plist"
plutil -create xml1 "$info"
plutil -insert CFBundleIdentifier -string "$id" "$info"
plutil -insert CFBundleExecutable -string Offline "$info"
plutil -insert CFBundlePackageType -string APPL "$info"
swiftc -j 1 -warnings-as-errors "$opt" "$CHECKED_FIXTURE" "$src"/*.swift -o "$mac/Offline"
codesign --force --sign - --timestamp=none --options runtime -i "$id" \
    --entitlements crates/platform-macos/Bundle/Browser.entitlements "$app"
codesign --verify --strict "$app"
python3 -B tests/composition/linkage.py apple "$mac/Offline"
codesign -d --entitlements - --xml "$app" > "$work/grants.plist"

# Require the signed grant set before launch. Bound the caller even if
# the system evaluator stalls. This does not impose a deadline on trustd.
python3 -B - "$work/grants.plist" "$mac/Offline" <<'PY'
import plistlib
import subprocess
import sys

with open(sys.argv[1], "rb") as stream:
    grants = plistlib.load(stream)
sandbox = "com.apple.security.app-sandbox"
if list(grants) != [sandbox] or grants[sandbox] is not True:
    raise SystemExit("unexpected signed grants")
subprocess.run([sys.argv[2]], cwd="/", env={}, stdin=subprocess.DEVNULL,
               timeout=15, check=True)
PY
