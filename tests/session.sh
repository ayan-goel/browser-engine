#!/bin/sh
set -eu
# Check the coordinator with real processes and synthetic responses. The
# two broker examples share controlled in-memory peers on wires 2 and 3.
# This does not establish macOS signing, XPC or sandbox behavior.
cd "$(dirname "$0")/.."
. tests/rust/env.sh
export CARGO_TARGET_DIR="$PWD/target"
SESSION_DEPTH=4 cargo test --locked --offline --release -p session --test interleaving
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/renderer.wasm"
cargo build --locked --offline --release -p isolator --features embedded
cargo build --locked --offline --release -p broker --example controlled-broker --example public-broker
cargo build --locked --offline --release -p session --example session-check
# The browser must gain neither the coordinator nor its services here, and
# the coordinator must not link the network stack.
for package in browser session; do
    cargo tree --locked --offline -p "$package" -e normal --prefix none > "target/$package-tree.txt"
done
if grep -Eq '^(session|protocol|broker|transport|tls) ' target/browser-tree.txt ||
    grep -Eq '^(broker|transport|tls|isolator|browser) ' target/session-tree.txt; then
    echo 'Unexpected coordinator dependency' >&2
    exit 1
fi
release="$CARGO_TARGET_DIR/release"
sh tests/network-child.sh "$release/examples/session-check" "$release/examples/controlled-broker" \
    "$release/examples/public-broker" "$release/isolated-renderer"
"$release/examples/session-check" "$release/examples/controlled-broker" \
    "$release/examples/public-broker" "$release/isolated-renderer"
