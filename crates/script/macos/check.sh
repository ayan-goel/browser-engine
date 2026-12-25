#!/bin/sh
set -eu
. tests/rust/env.sh
test "$(uname -s)" = Darwin && test "$(uname -m)" = arm64
sw_vers -productVersion
rustc --version
shasum -a 256 -c crates/script/fixtures/SHA256SUMS
export CARGO_TARGET_DIR="$PWD/target/script-test"
release="$CARGO_TARGET_DIR/release"
root=$(mktemp -d /private/tmp/be-script-check.XXXXXXXX)
trap 'rm -rf "$root"' EXIT

# The ordinary worker has no denial probe. Keep it for observation and the
# native test, where an imported socket function would be a finding.
cargo build --release --offline --locked -p script --bin script-worker
cp "$release/script-worker" "$root/ordinary"
cargo build --release --offline --locked -p script --features sandbox-test \
    --bin script-worker --example script-check
sh crates/script/macos/bundle.sh "$release/script-worker" "$root/ScriptWorker.app"
worker="$root/ScriptWorker.app/Contents/MacOS/script-worker"
otool -L "$worker" > "$root/frameworks.txt"
cat "$root/frameworks.txt"
if grep -Eq '/(Web[K]it|WebCore|JavaScriptCore)\.framework/' "$root/frameworks.txt"; then
    exit 1
fi
"$release/examples/script-check" "$worker" "$root"

clang -O2 -Wall -Wextra -Werror -mmacosx-version-min=14.0 -dynamiclib \
    crates/script/macos/observe.c -o "$root/observe.dylib"
clang -O2 -Wall -Wextra -Werror -mmacosx-version-min=14.0 \
    crates/script/macos/control.c -o "$root/control"
sh crates/script/macos/bundle.sh "$root/ordinary" "$root/Observed.app" "$root/observe.dylib"
python3 -B crates/script/macos/observe.py "$root/Observed.app" "$root/control" "$root/observe.dylib"
