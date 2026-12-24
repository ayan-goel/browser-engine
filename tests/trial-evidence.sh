#!/bin/sh
set -eu

# ADR 240 keeps the one-page evidence bundle out of every build. This guard
# checks the sources that could enable or fill it. It builds nothing.
cd "$(dirname "$0")/.."

# INVARIANT: No recipe names either switch, and neither is a default. The
# two manifests declare the feature and this file searches for it. ADR 244
# writes one recipe that names both. It refuses itself while the bundle below
# is empty, and tests/live-path/guard.sh checks that nothing starts it.
if git grep -nE 'trial[-_]evidence' -- \
    '*.sh' '*.py' '*.mk' '*.swift' '*.plist' '*.entitlements' '*Cargo.toml' '*build.rs' '.cargo' Makefile |
    grep -vE '^(tests/(trial-evidence|live-path/guard)\.sh|crates/(tls|broker)/Cargo\.toml|crates/platform-macos/LivePath/activate\.sh):' |
    grep -vE 'sh tests/trial-evidence\.sh'; then
    echo 'A build selects the trial evidence.' >&2
    exit 1
fi
if git grep -nE '^ *default *=' -- crates/tls/Cargo.toml crates/broker/Cargo.toml; then
    echo 'The trial features must never be on by default.' >&2
    exit 1
fi
# An approved bundle changes this line, and that commit must change this check.
if ! grep -qxF 'pub(super) const REVIEWED: Option<Material> = None;' \
    crates/tls/src/certificate/trial/material.rs; then
    echo 'A trial bundle is present without a review of this guard.' >&2
    exit 1
fi
