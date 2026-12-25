#!/bin/sh
set -eu
. tests/rust/env.sh
out=$1
src=crates/platform-macos/Broker/Service
compile() {
    rustc --edition 2024 -D warnings "$src/bridge.rs" -L "dependency=$out/deps" \
        --extern "broker=$out/libbroker.rlib" --extern "resources=$out/libresources.rlib" "$@"
}
compile --test -o "$out/bridge-tests"
CONTROLLED_CHILD="$out/examples/public-broker" "$out/bridge-tests"
