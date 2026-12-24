#!/bin/sh
set -eu

# Only `make network-child` may compile socket code. This guard checks the
# sources that could enable it and then the artifacts named as arguments.
# It proves absence from those files. Sandbox denial is a separate check.
cd "$(dirname "$0")/.."

# INVARIANT: A shipped, study or test recipe never names the flag, the
# feature or the executable. The exceptions are the one recipe below and the
# two scripts of ADR 244 that package it for the separate trial app.
if git grep -nE 'network[-_]child|network-broker' -- \
    '*.sh' '*.py' '*.mk' '*.swift' '*.plist' '*.entitlements' '*Cargo.toml' '.cargo' Makefile |
    grep -vE '^(tests/network-child\.(sh|mk)|crates/broker/Cargo\.toml):' |
    grep -vE '^(tests/live-path/guard|crates/platform-macos/LivePath/(broker|activate))\.sh:' |
    grep -vE 'sh tests/network-child\.sh|^Makefile:[0-9]+:include tests/network-child\.mk$'; then
    echo 'A build outside tests/network-child.mk selects the network child.' >&2
    exit 1
fi
if git grep -nE '^(broker|transport|tls) *=' -- crates/browser/Cargo.toml crates/engine/Cargo.toml; then
    echo 'The app must not depend on the broker.' >&2
    exit 1
fi
# ADR 244 writes the grant down for the broker service of one trial build.
# No other file may hold one, and no server grant exists anywhere.
held=$(git grep -lE 'com\.apple\.security\.network' -- '*.entitlements' '*.plist' || true)
if [ "$held" != crates/platform-macos/LivePath/Broker.network.entitlements ]; then
    echo "Unexpected network entitlement: $held" >&2
    exit 1
fi
sh tests/live-path/guard.sh
# The claim is the single source of production socket authority.
claims=$(git grep -hE 'Authority::claim\(\)' -- crates | grep -cv '^ *assert' || true)
if [ "$claims" != 2 ]; then
    echo "Expected one entry point and one unit test to claim sockets, found $claims." >&2
    exit 1
fi

# Check transitive dependencies once in the source suite. Artifact scans
# run repeatedly during packaging and have a separate purpose.
if [ "$#" -eq 0 ]; then
    python3 -B tests/isolation_roles.py
fi

# The launch refusal in live.rs is reachable from every linked child, so its
# text survives optimization and stripping. Libraries carry it as well.
mark='browser-engine network child'
for artifact in "$@"; do
    test -e "$artifact" || { echo "Missing artifact $artifact" >&2; exit 1; }
    if found=$(LC_ALL=C grep -arlF "$mark" "$artifact"); then
        echo "The network child is linked into:" >&2
        echo "$found" >&2
        exit 1
    fi
done
