#!/bin/sh
set -eu

# Build only a temporary TLS test crate. The checked fixture paths and
# historical clock must never become inputs to the browser's handshake.
work=$1
profile=$2
sh tests/offline-trust/workspace.sh "$work"
base="$work/crates/tls/src/certificate"
cp tests/mac-crypto/checked.rs "$base/status/crls/"
cp -R tests/mac-crypto/fixtures "$base/status/crls/"
printf '\nmod checked;\n' >> "$base/status/crls.rs"

# The existing exporter writes only after confirming the same selected
# anchor and the wrong-name, wrong-issuer and expiration controls.
cd "$work"
export CHECKED_FIXTURE="$work/Fixture.swift"
cargo test --frozen -p tls --lib --profile "$profile" -- roots::paths::fixture:: status::crls::checked:: >gate.log || {
    tail -24 gate.log
    exit 1
}
test -s "$CHECKED_FIXTURE"
grep -F 'test result: ok. 2 passed; 0 failed; 0 ignored;' gate.log
cargo clippy --frozen -p tls --lib --tests --profile "$profile" -- -D warnings
